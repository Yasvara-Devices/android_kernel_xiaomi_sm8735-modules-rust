// ===========================================================================
// LAYER 1: Module Core Logic — sde_crtc
// Source: qcom/opensource/display-drivers/msm/sde/sde_crtc.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_drm_c0_t36_trace_tracing_mark_write"]
    fn trace_tracing_mark_write(trace_type: u8, task: *const task_struct, name: *const u8, value: i32);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut custom_events: [sde_crtc_custom_events; 16] = unsafe { { let mut __init: [sde_crtc_custom_events; 16] = core::mem::zeroed();
__init[0].event = (2147483649 as u32);
__init[0].func = Some(sde_cp_ad_interrupt);
__init[1].event = (2147483650 as u32);
__init[1].func = Some(sde_crtc_power_interrupt_handler);
__init[2].event = (2147483653 as u32);
__init[2].func = Some(sde_crtc_idle_interrupt_handler);
__init[3].event = (2147483648 as u32);
__init[3].func = Some(sde_cp_hist_interrupt);
__init[4].event = (2147483652 as u32);
__init[4].func = Some(sde_crtc_pm_event_handler);
__init[5].event = (2147483656 as u32);
__init[5].func = Some(sde_cp_ltm_hist_interrupt);
__init[6].event = (2147483657 as u32);
__init[6].func = Some(sde_cp_ltm_wb_pb_interrupt);
__init[7].event = (2147483658 as u32);
__init[7].func = Some(sde_cp_ltm_off_event_handler);
__init[8].event = (2147483659 as u32);
__init[8].func = Some(sde_crtc_mmrm_interrupt_handler);
__init[9].event = (2147483662 as u32);
__init[9].func = Some(sde_crtc_vm_release_handler);
__init[10].event = (2147483660 as u32);
__init[10].func = Some(sde_crtc_frame_data_interrupt_handler);
__init[11].event = (2147483663 as u32);
__init[11].func = Some(sde_crtc_opr_event_handler);
__init[12].event = (((134217745 as i32)) as u32);
__init[12].func = Some(sde_crtc_framedone_event_handler);
__init[13].event = (2147483666 as u32);
__init[13].func = Some(sde_crtc_mdnie_art_event_handler);
__init[14].event = (2147483667 as u32);
__init[14].func = Some(sde_crtc_copr_status_event_handler);
__init[15].event = (2147483668 as u32);
__init[15].func = Some(sde_crtc_vm_reclaim_handler);
__init } };
    pub static mut dev_attr_vsync_event: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"vsync_event\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(vsync_event_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_measured_fps: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"measured_fps\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(measured_fps_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_fps_periodicity_ms: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"fps_periodicity_ms\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(fps_periodicity_ms_show);
__init.store = Some(fps_periodicity_ms_store);
__init } };
    pub static mut dev_attr_retire_frame_event: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"retire_frame_event\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(retire_frame_event_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut sde_crtc_dev_attrs: [*mut attribute; 5] = unsafe { { let mut __init: [*mut attribute; 5] = core::mem::zeroed();
__init[0] = (((&raw mut (dev_attr_vsync_event).attr)) as *mut attribute);
__init[1] = (((&raw mut (dev_attr_measured_fps).attr)) as *mut attribute);
__init[2] = (((&raw mut (dev_attr_fps_periodicity_ms).attr)) as *mut attribute);
__init[3] = (((&raw mut (dev_attr_retire_frame_event).attr)) as *mut attribute);
__init[4] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut attribute);
__init } };
    pub static sde_crtc_attr_group: attribute_group = unsafe { { let mut __init: attribute_group = core::mem::zeroed();
__init.attrs = (((&raw mut (sde_crtc_dev_attrs))) as *mut *mut attribute);
__init } };
    pub static mut sde_crtc_attr_groups: [*const attribute_group; 2] = unsafe { { let mut __init: [*const attribute_group; 2] = core::mem::zeroed();
__init[0] = (((&raw const (sde_crtc_attr_group))) as *const attribute_group);
__init[1] = (core::ptr::null_mut::<core::ffi::c_void>() as *const attribute_group);
__init } };
    pub static sde_crtc_debugfs_state_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(sde_crtc_debugfs_state_open);
__init.release = Some(single_release);
__init.read = Some(seq_read);
__init.llseek = Some(seq_lseek);
__init } };
    pub static sde_crtc_funcs: drm_crtc_funcs = unsafe { { let mut __init: drm_crtc_funcs = core::mem::zeroed();
__init.set_config = Some(drm_atomic_helper_set_config);
__init.destroy = Some(sde_crtc_destroy);
__init.enable_vblank = Some(sde_crtc_enable_vblank);
__init.disable_vblank = Some(sde_crtc_disable_vblank);
__init.page_flip = Some(drm_atomic_helper_page_flip);
__init.atomic_set_property = Some(sde_crtc_atomic_set_property);
__init.atomic_get_property = Some(sde_crtc_atomic_get_property);
__init.atomic_create_state = Some(sde_crtc_create_state);
__init.atomic_duplicate_state = Some(sde_crtc_duplicate_state);
__init.atomic_destroy_state = Some(sde_crtc_destroy_state);
__init.late_register = Some(sde_crtc_late_register);
__init.early_unregister = Some(sde_crtc_early_unregister);
__init } };
    pub static sde_crtc_funcs_v1: drm_crtc_funcs = unsafe { { let mut __init: drm_crtc_funcs = core::mem::zeroed();
__init.set_config = Some(drm_atomic_helper_set_config);
__init.destroy = Some(sde_crtc_destroy);
__init.enable_vblank = Some(sde_crtc_enable_vblank);
__init.disable_vblank = Some(sde_crtc_disable_vblank);
__init.page_flip = Some(drm_atomic_helper_page_flip);
__init.atomic_set_property = Some(sde_crtc_atomic_set_property);
__init.atomic_get_property = Some(sde_crtc_atomic_get_property);
__init.atomic_create_state = Some(sde_crtc_create_state);
__init.atomic_duplicate_state = Some(sde_crtc_duplicate_state);
__init.atomic_destroy_state = Some(sde_crtc_destroy_state);
__init.late_register = Some(sde_crtc_late_register);
__init.early_unregister = Some(sde_crtc_early_unregister);
__init.get_vblank_timestamp = Some(sde_crtc_get_vblank_timestamp);
__init.get_vblank_counter = Some(sde_crtc_get_vblank_counter);
__init } };
    pub static sde_crtc_helper_funcs: drm_crtc_helper_funcs = unsafe { { let mut __init: drm_crtc_helper_funcs = core::mem::zeroed();
__init.mode_fixup = Some(sde_crtc_mode_fixup);
__init.disable = Some(sde_crtc_disable);
__init.atomic_enable = Some(sde_crtc_enable);
__init.atomic_check = Some(sde_crtc_atomic_check);
__init.atomic_begin = Some(sde_crtc_atomic_begin);
__init.atomic_flush = Some(sde_crtc_atomic_flush);
__init } };
}
use __globals::custom_events;
use __globals::dev_attr_vsync_event;
use __globals::dev_attr_measured_fps;
use __globals::dev_attr_fps_periodicity_ms;
use __globals::dev_attr_retire_frame_event;
use __globals::sde_crtc_dev_attrs;
use __globals::sde_crtc_attr_group;
use __globals::sde_crtc_attr_groups;
use __globals::sde_crtc_debugfs_state_fops;
use __globals::sde_crtc_funcs;
use __globals::sde_crtc_funcs_v1;
use __globals::sde_crtc_helper_funcs;

// source line 168
#[inline(always)]
unsafe extern "C" fn _sde_crtc_get_kms(mut crtc: *mut drm_crtc) -> *mut sde_kms {
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    if (((((!(!(crtc).is_null()))) || ((!(!((*(crtc)).dev).is_null()))))) || ((!(!((*((*(crtc)).dev)).dev_private).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid crtc\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_get_kms\0".as_ptr()) as *const u8), (173 as i32)) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    }
    r#priv = (((*((*(crtc)).dev)).dev_private) as *mut msm_drm_private);
    if (((!(!(r#priv).is_null()))) || ((!(!((*(r#priv)).kms).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid kms\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_get_kms\0".as_ptr()) as *const u8), (178 as i32)) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    }
    return { {
}
((((((((*(r#priv)).kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
}

// source line 185
#[inline(always)]
unsafe extern "C" fn sde_crtc_get_num_mixers(mut cstate: *mut sde_crtc_state, mut sde_crtc: *mut sde_crtc) -> i32 {
    if (!(((*(sde_crtc)).num_mixers) != 0)) {
        return (0 as i32);
    }
    return (((if ((((*(cstate)).is_loopback_mode) as i32)) != 0 { (*(cstate)).num_prim_mixers } else { (*(sde_crtc)).num_mixers })) as i32);
}

// source line 195
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_crtc_state_in_lb_mode(mut state: *mut drm_crtc_state) -> bool {
    let mut conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut conn_iter: drm_connector_list_iter = core::mem::zeroed::<drm_connector_list_iter>();
    let mut in_lb_mode: bool = ((0 as i32)) != 0;
    if (((!(!(state).is_null()))) || ((!(!((*(state)).crtc).is_null())))) {
        return ((0 as i32)) != 0;
    }
    drm_connector_list_iter_begin((*((*(state)).crtc)).dev, (((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
    '__kf_loop_1: while !({ let __v: *mut drm_connector = drm_connector_list_iter_next((((&raw mut (conn_iter))) as *mut drm_connector_list_iter)); conn = __v; __v }).is_null() {
        if ((((*(state)).connector_mask) & (drm_connector_mask(((conn) as *const drm_connector))))) != 0 {
            sde_conn = { {
}
(((((((conn) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
            if (*(sde_conn)).is_lb_conn {
                in_lb_mode = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    drm_connector_list_iter_end((((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
    return in_lb_mode;
}

// source line 220
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_crtc_in_lb_transition(mut old_state: *mut drm_crtc_state, mut new_state: *mut drm_crtc_state) -> bool {
    return ((((sde_crtc_state_in_lb_mode(old_state)) as i32)) != (((sde_crtc_state_in_lb_mode(new_state)) as i32)));
}

// source line 227
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_crtc_get_wb_usage_type(mut crtc: *mut drm_crtc) -> u32 {
    let mut conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut conn_iter: drm_connector_list_iter = core::mem::zeroed::<drm_connector_list_iter>();
    let mut usage_type: u32 = (0 as u32);
    drm_connector_list_iter_begin((*(crtc)).dev, (((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
    '__kf_loop_1: while !({ let __v: *mut drm_connector = drm_connector_list_iter_next((((&raw mut (conn_iter))) as *mut drm_connector_list_iter)); conn = __v; __v }).is_null() {
        if ((((!((*(conn)).state).is_null()) && ((((*((*(conn)).state)).crtc) == (crtc))))) && ((((*(conn)).connector_type) == ((15 as i32))))) {
            usage_type = (((if ((!((*(conn)).state).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
((((((((*(conn)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((44 as i32)) as isize))).value } else { (0 as u64) })) as u32);
            break '__kf_loop_1;
        }
    }
    drm_connector_list_iter_end((((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
    return usage_type;
}

// source line 247
unsafe extern "C" fn _sde_crtc_check_loopback_pstates(mut crtc_state: *mut drm_crtc_state) {
    let mut plane: *mut drm_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane);
    let mut plane_state: *mut drm_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane_state);
    let mut pstate: *mut sde_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane_state);
    let mut cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut i: i32 = 0 as i32;
    let mut cac_mode: i32 = 0 as i32;
    cstate = { {
}
(((((((crtc_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
            memset((((((((((&raw mut (*(cstate)).cac_mixer_roi)) as *mut sde_io_res)).wrapping_offset((i) as isize))) as *mut sde_io_res)) as *mut core::ffi::c_void), (0 as i32), (20u64));
        }
    }
    {
        plane = { {
}
((((((((*((((&raw mut ((*((*((*(crtc_state)).state)).dev)).mode_config).plane_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_plane) };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut drm_plane = { {
}
(((((((((*(plane)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_plane) }; plane = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(plane)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*((*(crtc_state)).state)).dev)).mode_config).plane_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            if (!(((((*(crtc_state)).plane_mask) & (drm_plane_mask(((plane) as *const drm_plane))))) != 0)) {
            } else {
                plane_state = drm_atomic_get_new_plane_state((((*(crtc_state)).state) as *const drm_atomic_commit), plane);
                if (!(!(plane_state).is_null())) {
                    continue '__kf_loop_2;
                }
                pstate = { {
}
(((((((plane_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) };
                cac_mode = (((if ((!(pstate).is_null()) && (true)) { ((*((((&raw mut (*(pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((45 as i32)) as isize))).value } else { (0 as u64) })) as i32);
                if ((cac_mode) != ((4 as i32))) {
                    continue '__kf_loop_2;
                }
                ((*((((&raw mut (*(cstate)).cac_mixer_roi)) as *mut sde_io_res)).wrapping_offset(((*(pstate)).pref_lm) as isize))).src_w = { let mut __UNIQUE_ID_x__751: u32 = ((*((((&raw mut (*(cstate)).cac_mixer_roi)) as *mut sde_io_res)).wrapping_offset(((*(pstate)).pref_lm) as isize))).src_w;
let mut __UNIQUE_ID_y__752: u32 = (*(plane_state)).crtc_w;
{
    {
    }
}
(if ((__UNIQUE_ID_x__751) > (__UNIQUE_ID_y__752)) { __UNIQUE_ID_x__751 } else { __UNIQUE_ID_y__752 }) };
                ((*((((&raw mut (*(cstate)).cac_mixer_roi)) as *mut sde_io_res)).wrapping_offset(((*(pstate)).pref_lm) as isize))).src_h = { let mut __UNIQUE_ID_x__754: u32 = ((*((((&raw mut (*(cstate)).cac_mixer_roi)) as *mut sde_io_res)).wrapping_offset(((*(pstate)).pref_lm) as isize))).src_h;
let mut __UNIQUE_ID_y__755: u32 = (*(plane_state)).crtc_h;
{
    {
    }
}
(if ((__UNIQUE_ID_x__754) > (__UNIQUE_ID_y__755)) { __UNIQUE_ID_x__754 } else { __UNIQUE_ID_y__755 }) };
            }
        }
    }
}

// source line 285
unsafe extern "C" fn _sde_crtc_check_loopback_mode(mut crtc: *mut drm_crtc, mut crtc_state: *mut drm_crtc_state) -> i32 {
    let mut cstate: *mut sde_crtc_state = { {
}
(((((((crtc_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    let mut i: i32 = 0 as i32;
    let mut num_lm: i32 = (0 as i32);
    (*(cstate)).is_loopback_mode = sde_crtc_state_in_lb_mode(crtc_state);
    if (((((sde_crtc_in_lb_transition((*(crtc)).state, crtc_state)) as i32)) != 0) && ((!(drm_crtc_state::__bf_get_active_changed(((crtc_state) as *const drm_crtc_state)))))) {
        (*(cstate)).in_loopback_transition = ((1 as i32)) != 0;
    } else {
        (*(cstate)).in_loopback_transition = ((0 as i32)) != 0;
    }
    if (!((*(cstate)).is_loopback_mode)) {
        (*(cstate)).num_prim_mixers = (0 as u32);
        return (0 as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(cstate)).num_connectors))) { break '__kf_loop_1; }
            let mut conn: *mut drm_connector = (*((((&raw mut (*(cstate)).connectors)) as *mut *mut drm_connector)).wrapping_offset((i) as isize));
            if ((!(conn).is_null()) && ((((*(conn)).connector_type) == ((16 as i32))))) {
                num_lm = sde_connector_get_lm_cnt_from_topology(conn, (((((&raw mut (*(crtc_state)).adjusted_mode)) as *mut drm_display_mode)) as *const drm_display_mode));
            }
        }
    }
    if (!((num_lm) != 0)) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Invalid num of mixers\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_check_loopback_mode\0".as_ptr()) as *const u8), (313 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    (*(cstate)).num_prim_mixers = ((num_lm) as u32);
    _sde_crtc_check_loopback_pstates(crtc_state);
    return (0 as i32);
}

// source line 323
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_get_primary_ctl_in_lb(mut crtc_state: *mut drm_crtc_state) -> *mut sde_hw_ctl {
    let mut encoder: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut primary_enc: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut ctl_iter: sde_rm_hw_iter = core::mem::zeroed::<sde_rm_hw_iter>();
    let mut kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    if (!(sde_crtc_state_in_lb_mode(crtc_state))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    }
    {
        encoder = { {
}
((((((((*((((&raw mut ((*((*((*(crtc_state)).crtc)).dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(encoder)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; encoder = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(encoder)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*((*(crtc_state)).crtc)).dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(((((*(crtc_state)).encoder_mask) & (drm_encoder_mask(((encoder) as *const drm_encoder))))) != 0)) {
            } else {
                if sde_encoder_is_loopback_display(encoder) {
                    continue '__kf_loop_1;
                } else {
                    primary_enc = encoder;
                }
            }
        }
    }
    if (!(!(primary_enc).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    }
    kms = sde_encoder_get_kms(primary_enc);
    sde_rm_init_hw_iter((((&raw mut (ctl_iter))) as *mut sde_rm_hw_iter), ((*(primary_enc)).base).id, (((5 as i32)) as u32));
    if sde_rm_get_hw((((&raw mut (*(kms)).rm)) as *mut sde_rm), (((&raw mut (ctl_iter))) as *mut sde_rm_hw_iter)) {
        return to_sde_hw_ctl((ctl_iter).hw);
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
}

// source line 350
#[inline(always)]
unsafe extern "C" fn _sde_crtc_get_virt_conn_state(mut crtc: *mut drm_crtc, mut crtc_state: *mut drm_crtc_state) -> *mut drm_connector_state {
    let mut conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut conn_state: *mut drm_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector_state);
    let mut virt_conn_state: *mut drm_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector_state);
    let mut conn_iter: drm_connector_list_iter = core::mem::zeroed::<drm_connector_list_iter>();
    let mut i: i32 = 0 as i32;
    if !((*(crtc_state)).state).is_null() {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*((*(crtc_state)).state)).num_connector))) { break '__kf_loop_1; }
                if (!(((!(((*((*((*(crtc_state)).state)).connectors).wrapping_offset((i) as isize))).ptr).is_null()) && (({ { { { { let __v: *mut drm_connector = ((*((*((*(crtc_state)).state)).connectors).wrapping_offset((i) as isize))).ptr; conn = __v; __v }; conn }; { let __v: *mut drm_connector_state = ((*((*((*(crtc_state)).state)).connectors).wrapping_offset((i) as isize))).new_state; conn_state = __v; __v } }; conn_state }; (1 as i32) }) != 0)))) {
                } else {
                    if ((((!(conn_state).is_null()) && ((((*(conn_state)).crtc) == (crtc))))) && ((((*(conn)).connector_type) == ((15 as i32))))) {
                        virt_conn_state = conn_state;
                        break '__kf_loop_1;
                    }
                }
            }
        }
    } else {
        drm_connector_list_iter_begin((*(crtc)).dev, (((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
        '__kf_loop_2: while !({ let __v: *mut drm_connector = drm_connector_list_iter_next((((&raw mut (conn_iter))) as *mut drm_connector_list_iter)); conn = __v; __v }).is_null() {
            if ((((!((*(conn)).state).is_null()) && ((((*((*(conn)).state)).crtc) == (crtc))))) && ((((*(conn)).connector_type) == ((15 as i32))))) {
                virt_conn_state = (*(conn)).state;
                break '__kf_loop_2;
            }
        }
        drm_connector_list_iter_end((((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
    }
    return virt_conn_state;
}

// source line 381
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_crtc_get_mixer_resolution(mut crtc: *mut drm_crtc, mut crtc_state: *mut drm_crtc_state, mut mode: *mut drm_display_mode, mut width: *mut u32, mut height: *mut u32) {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut virt_conn_state: *mut drm_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector_state);
    let mut virt_cstate: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    let mut num_mixers: i32 = 0 as i32;
    (*(width)) = (0 as u32);
    (*(height)) = (0 as u32);
    if (((((!(!(crtc).is_null()))) || ((!(!(crtc_state).is_null()))))) || ((!(!(mode).is_null())))) {
        return;
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    cstate = { {
}
(((((((crtc_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    virt_conn_state = _sde_crtc_get_virt_conn_state(crtc, crtc_state);
    virt_cstate = (if !(virt_conn_state).is_null() { { {
}
(((((((virt_conn_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state) });
    sde_crtc_get_ai_scaler_io_res(crtc_state);
    num_mixers = sde_crtc_get_num_mixers(cstate, sde_crtc);
    if ((*(cstate)).num_ds_enabled) != 0 {
        (*(width)) = ((*((((&raw mut (*(cstate)).ds_cfg)) as *mut sde_hw_ds_cfg)).wrapping_offset(((0 as i32)) as isize))).lm_width;
        (*(height)) = ((*((((&raw mut (*(cstate)).ds_cfg)) as *mut sde_hw_ds_cfg)).wrapping_offset(((0 as i32)) as isize))).lm_height;
    } else {
        if ((*(sde_crtc)).ai_scaler_res).enabled {
            (*(width)) = { let __a: u32 = ((*(sde_crtc)).ai_scaler_res).src_w; let __b: u32 = ((num_mixers) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            (*(height)) = ((*(sde_crtc)).ai_scaler_res).src_h;
        } else {
            if ((!(virt_cstate).is_null()) && (((*(virt_cstate)).dnsc_blur_count) != 0)) {
                (*(width)) = { let __a: u32 = ((((*((((&raw mut (*(virt_cstate)).dnsc_blur_cfg)) as *mut sde_drm_dnsc_blur_cfg)).wrapping_offset(((0 as i32)) as isize))).src_width).wrapping_mul((*(virt_cstate)).dnsc_blur_count)); let __b: u32 = ((num_mixers) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                (*(height)) = ((*((((&raw mut (*(virt_cstate)).dnsc_blur_cfg)) as *mut sde_drm_dnsc_blur_cfg)).wrapping_offset(((0 as i32)) as isize))).src_height;
            } else {
                (*(width)) = (({ let __a: i32 = (((*(mode)).hdisplay) as i32); let __b: i32 = num_mixers; if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32);
                (*(height)) = (((*(mode)).vdisplay) as u32);
            }
        }
    }
}

// source line 419
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_crtc_get_lb_layout_split(mut crtc: *mut drm_crtc, mut crtc_state: *mut drm_crtc_state) -> i32 {
    let mut cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut plane: *mut drm_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane);
    let mut plane_state: *mut drm_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane_state);
    let mut pstate: *mut sde_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane_state);
    let mut cac_mode: i32 = 0 as i32;
    let mut layout_split: i32 = (((2147483647 as u32)) as i32);
    cstate = { {
}
(((((((crtc_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    {
        plane = { {
}
((((((((*((((&raw mut ((*((*((*(crtc_state)).state)).dev)).mode_config).plane_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_plane) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_plane = { {
}
(((((((((*(plane)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_plane) }; plane = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(plane)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*((*(crtc_state)).state)).dev)).mode_config).plane_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(((((*(crtc_state)).plane_mask) & (drm_plane_mask(((plane) as *const drm_plane))))) != 0)) {
            } else {
                plane_state = drm_atomic_get_new_plane_state((((*(crtc_state)).state) as *const drm_atomic_commit), plane);
                if (!(!(plane_state).is_null())) {
                    continue '__kf_loop_1;
                }
                pstate = { {
}
(((((((plane_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) };
                cac_mode = (((if ((!(pstate).is_null()) && (true)) { ((*((((&raw mut (*(pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((45 as i32)) as isize))).value } else { (0 as u64) })) as i32);
                if ((((cac_mode) != ((4 as i32)))) || ((((*(pstate)).layout) == ((0 as u32))))) {
                    continue '__kf_loop_1;
                }
                layout_split = { let mut __UNIQUE_ID_x__757: i32 = layout_split;
let mut __UNIQUE_ID_y__758: i32 = (*(plane_state)).crtc_x;
{
    {
    }
}
(if ((__UNIQUE_ID_x__757) < (__UNIQUE_ID_y__758)) { __UNIQUE_ID_x__757 } else { __UNIQUE_ID_y__758 }) };
            }
        }
    }
    return layout_split;
}

// source line 446
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_crtc_get_resolution(mut crtc: *mut drm_crtc, mut crtc_state: *mut drm_crtc_state, mut mode: *mut drm_display_mode, mut width: *mut u32, mut height: *mut u32) {
    let mut num_ds: u32 = (0 as u32);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut virt_conn_state: *mut drm_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector_state);
    let mut virt_cstate: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    (*(width)) = (0 as u32);
    (*(height)) = (0 as u32);
    if (((((!(!(crtc).is_null()))) || ((!(!(crtc_state).is_null()))))) || ((!(!(mode).is_null())))) {
        return;
    }
    sde_crtc_get_ai_scaler_io_res(crtc_state);
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    cstate = { {
}
(((((((crtc_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    virt_conn_state = _sde_crtc_get_virt_conn_state(crtc, crtc_state);
    virt_cstate = (if !(virt_conn_state).is_null() { { {
}
(((((((virt_conn_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state) });
    if ((((*(cstate)).num_ds_enabled) != 0) || ((((((*((((&raw mut (*(cstate)).ds_cfg)) as *mut sde_hw_ds_cfg)).wrapping_offset(((0 as i32)) as isize))).flags) & ((1 as i32)))) != 0)) {
        num_ds = (if ((*(cstate)).num_ds_enabled) != 0 { (*(cstate)).num_ds_enabled } else { (*(cstate)).num_ds });
        (*(width)) = ((((*((((&raw mut (*(cstate)).ds_cfg)) as *mut sde_hw_ds_cfg)).wrapping_offset(((0 as i32)) as isize))).lm_width).wrapping_mul(num_ds));
        (*(height)) = ((*((((&raw mut (*(cstate)).ds_cfg)) as *mut sde_hw_ds_cfg)).wrapping_offset(((0 as i32)) as isize))).lm_height;
    } else {
        if ((*(sde_crtc)).ai_scaler_res).enabled {
            (*(width)) = ((*(sde_crtc)).ai_scaler_res).src_w;
            (*(height)) = ((*(sde_crtc)).ai_scaler_res).src_h;
        } else {
            if ((!(virt_cstate).is_null()) && (((*(virt_cstate)).dnsc_blur_count) != 0)) {
                (*(width)) = ((((*((((&raw mut (*(virt_cstate)).dnsc_blur_cfg)) as *mut sde_drm_dnsc_blur_cfg)).wrapping_offset(((0 as i32)) as isize))).src_width).wrapping_mul((*(virt_cstate)).dnsc_blur_count));
                (*(height)) = ((*((((&raw mut (*(virt_cstate)).dnsc_blur_cfg)) as *mut sde_drm_dnsc_blur_cfg)).wrapping_offset(((0 as i32)) as isize))).src_height;
            } else {
                (*(width)) = (((*(mode)).hdisplay) as u32);
                (*(height)) = (((*(mode)).vdisplay) as u32);
            }
        }
    }
}

// source line 496
unsafe extern "C" fn sde_crtc_calc_fps(mut sde_crtc: *mut sde_crtc) {
    let mut current_time_us: i64 = 0 as i64;
    let mut fps: u64 = 0 as u64;
    let mut diff_us: u64 = 0 as u64;
    current_time_us = ktime_get();
    diff_us = ((ktime_us_delta(current_time_us, ((*(sde_crtc)).fps_info).last_sampled_time_us)) as u64);
    { let __lp = ((&raw mut ((*(sde_crtc)).fps_info).frame_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    if ((diff_us) >= ((((1000000 as i32)) as u64))) {
        fps = ((((((((*(sde_crtc)).fps_info).frame_count) as u64)).wrapping_mul((((1000000 as i32)) as u64)))).wrapping_mul((((10 as i32)) as u64)));
        { let mut __base: u32 = ((diff_us) as u32);
let mut __rem: u32 = (({ let __a: u64 = fps; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
fps = { let __a: u64 = fps; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
        ((*(sde_crtc)).fps_info).measured_fps = ((fps) as u32);
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b" FPS for crtc%d is %d.%d\n\0".as_ptr()) as *const u8), (((*(sde_crtc)).base).base).id, { let __a: u32 = ((fps) as u32); let __b: u32 = (((10 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }, { let __a: u32 = ((fps) as u32); let __b: u32 = (((10 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b });
            } else {
                (0 as i32);
            }
        }
        ((*(sde_crtc)).fps_info).last_sampled_time_us = current_time_us;
        ((*(sde_crtc)).fps_info).frame_count = (0 as u32);
    }
    if (!(!(((*(sde_crtc)).fps_info).time_buf).is_null())) {
        return;
    }
    (*(((*(sde_crtc)).fps_info).time_buf).wrapping_offset(({ let __lp = ((&raw mut ((*(sde_crtc)).fps_info).next_time_index)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = ktime_get();
    { let __lp = ((&raw mut ((*(sde_crtc)).fps_info).next_time_index)) as *mut u32; let __old = *__lp; let __nv = { let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __old % __b }; *__lp = __nv; __nv };
}

// source line 535
unsafe extern "C" fn _sde_crtc_deinit_events(mut sde_crtc: *mut sde_crtc) {
    if (!(!(sde_crtc).is_null())) {
        return;
    }
}

// source line 542
unsafe extern "C" fn _sde_debugfs_fps_status_show(mut s: *mut seq_file, mut data: *mut core::ffi::c_void) -> i32 {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut fps_int: u64 = 0 as u64;
    let mut fps_float: u64 = 0 as u64;
    let mut current_time_us: i64 = 0 as i64;
    let mut fps: u64 = 0 as u64;
    let mut diff_us: u64 = 0 as u64;
    if (((!(!(s).is_null()))) || ((!(!((*(s)).private).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid input param(s)\n\0".as_ptr()) as *const u8), ((b"_sde_debugfs_fps_status_show\0".as_ptr()) as *const u8), (550 as i32)) };
        return ((11 as i32)).wrapping_neg();
    }
    sde_crtc = (((*(s)).private) as *mut sde_crtc);
    current_time_us = ktime_get();
    diff_us = ((ktime_us_delta(current_time_us, ((*(sde_crtc)).fps_info).last_sampled_time_us)) as u64);
    if ((diff_us) >= ((((1000000 as i32)) as u64))) {
        fps = ((((((((*(sde_crtc)).fps_info).frame_count) as u64)).wrapping_mul((((1000000 as i32)) as u64)))).wrapping_mul((((10 as i32)) as u64)));
        { let mut __base: u32 = ((diff_us) as u32);
let mut __rem: u32 = (({ let __a: u64 = fps; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
fps = { let __a: u64 = fps; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
        ((*(sde_crtc)).fps_info).measured_fps = ((fps) as u32);
        ((*(sde_crtc)).fps_info).last_sampled_time_us = current_time_us;
        ((*(sde_crtc)).fps_info).frame_count = (0 as u32);
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"Measured FPS for crtc%d is %d.%d\n\0".as_ptr()) as *const u8), (((*(sde_crtc)).base).base).id, { let __a: u32 = ((fps) as u32); let __b: u32 = (((10 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }, { let __a: u32 = ((fps) as u32); let __b: u32 = (((10 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b });
            } else {
                (0 as i32);
            }
        }
    }
    fps_int = ((((*(sde_crtc)).fps_info).measured_fps) as u64);
    fps_float = (({ let mut __base: u32 = (((10 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = fps_int; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
fps_int = { let __a: u64 = fps_int; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
    seq_printf(s, ((b"fps: %llu.%llu\n\0".as_ptr()) as *const u8), fps_int, fps_float);
    return (0 as i32);
}

// source line 583
unsafe extern "C" fn _sde_debugfs_fps_status(mut inode: *mut inode, mut file: *mut file) -> i32 {
    return single_open(file, Some(_sde_debugfs_fps_status_show), (*(inode)).i_private);
}

// source line 590
unsafe extern "C" fn fps_periodicity_ms_store(mut device: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut res: i32 = 0 as i32;
    let mut cnt: i32 = (10 as i32);
    if (((!(!(device).is_null()))) || ((!(!(buf).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid input param(s)\n\0".as_ptr()) as *const u8), ((b"fps_periodicity_ms_store\0".as_ptr()) as *const u8), (601 as i32)) };
        return ((((11 as i32)).wrapping_neg()) as i64);
    }
    crtc = ((dev_get_drvdata(((device) as *const device))) as *mut drm_crtc);
    if (!(!(crtc).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    res = kstrtou32(buf, ((cnt) as u32), (((&raw mut ((*(sde_crtc)).fps_info).fps_periodic_duration)) as *mut u32));
    if ((res) < ((0 as i32))) {
        return ((res) as i64);
    }
    if ((((*(sde_crtc)).fps_info).fps_periodic_duration) <= ((0 as u32))) {
        ((*(sde_crtc)).fps_info).fps_periodic_duration = (((1000000 as i32)) as u32);
    } else {
        if ((((((*(sde_crtc)).fps_info).fps_periodic_duration).wrapping_mul((((1000 as i32)) as u32)))) > ((((5000000 as i32)) as u32))) {
            ((*(sde_crtc)).fps_info).fps_periodic_duration = (((5000000 as i32)) as u32);
        } else {
            { let __lp = ((&raw mut ((*(sde_crtc)).fps_info).fps_periodic_duration)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_mul((((1000 as i32)) as u32)); *__lp = __nv; __nv };
        }
    }
    return ((count) as i64);
}

// source line 628
unsafe extern "C" fn fps_periodicity_ms_show(mut device: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    if (((!(!(device).is_null()))) || ((!(!(buf).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid input param(s)\n\0".as_ptr()) as *const u8), ((b"fps_periodicity_ms_show\0".as_ptr()) as *const u8), (635 as i32)) };
        return ((((11 as i32)).wrapping_neg()) as i64);
    }
    crtc = ((dev_get_drvdata(((device) as *const device))) as *mut drm_crtc);
    if (!(!(crtc).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    return ((scnprintf(buf, (4096 as u64), ((b"%d\n\0".as_ptr()) as *const u8), { let __a: u32 = ((*(sde_crtc)).fps_info).fps_periodic_duration; let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) as i64);
}

// source line 649
unsafe extern "C" fn measured_fps_show(mut device: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut fps_int: u64 = 0 as u64;
    let mut fps_decimal: u64 = 0 as u64;
    let mut fps: u64 = (0 as u64);
    let mut frame_count: u64 = (0 as u64);
    let mut current_time: i64 = 0 as i64;
    let mut i: i32 = (0 as i32);
    let mut current_time_index: i32 = 0 as i32;
    let mut diff_us: u64 = 0 as u64;
    if (((!(!(device).is_null()))) || ((!(!(buf).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid input param(s)\n\0".as_ptr()) as *const u8), ((b"measured_fps_show\0".as_ptr()) as *const u8), (661 as i32)) };
        return ((((11 as i32)).wrapping_neg()) as i64);
    }
    crtc = ((dev_get_drvdata(((device) as *const device))) as *mut drm_crtc);
    if (!(!(crtc).is_null())) {
        scnprintf(buf, (4096 as u64), ((b"fps information not available\0".as_ptr()) as *const u8));
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    if (!(!(((*(sde_crtc)).fps_info).time_buf).is_null())) {
        scnprintf(buf, (4096 as u64), ((b"timebuf null - fps information not available\0".as_ptr()) as *const u8));
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    current_time_index = (((if ((((*(sde_crtc)).fps_info).next_time_index) == ((0 as u32))) { (((999 as i32)) as u32) } else { ((((*(sde_crtc)).fps_info).next_time_index).wrapping_sub((((1 as i32)) as u32))) })) as i32);
    current_time = ktime_get();
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((1000 as i32)))) { break '__kf_loop_1; }
            let mut ptime: u64 = ((ktime_to_us(current_time)) as u64);
            let mut buftime: u64 = ((ktime_to_us((*(((*(sde_crtc)).fps_info).time_buf).wrapping_offset((current_time_index) as isize)))) as u64);
            diff_us = ((ktime_us_delta(current_time, (*(((*(sde_crtc)).fps_info).time_buf).wrapping_offset((current_time_index) as isize)))) as u64);
            if ((((ptime) > (buftime))) && (((diff_us) >= (((((*(sde_crtc)).fps_info).fps_periodic_duration) as u64))))) {
                fps = ((((frame_count).wrapping_mul((((1000000 as i32)) as u64)))).wrapping_mul((((10 as i32)) as u64)));
                { let mut __base: u32 = ((diff_us) as u32);
let mut __rem: u32 = (({ let __a: u64 = fps; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
fps = { let __a: u64 = fps; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
                ((*(sde_crtc)).fps_info).measured_fps = ((fps) as u32);
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"measured fps: %d\n\0".as_ptr()) as *const u8), ((*(sde_crtc)).fps_info).measured_fps);
                    } else {
                        (0 as i32);
                    }
                }
                break '__kf_loop_1;
            }
            current_time_index = (if ((current_time_index) == ((0 as i32))) { (999 as i32) } else { ((current_time_index).wrapping_sub((1 as i32))) });
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"current time index: %d\n\0".as_ptr()) as *const u8), current_time_index);
                } else {
                    (0 as i32);
                }
            }
            { let __old = frame_count; let __nv = (__old).wrapping_add(1); frame_count = __nv; __old };
        }
    }
    if ((i) == ((1000 as i32))) {
        current_time_index = (((if ((((*(sde_crtc)).fps_info).next_time_index) == ((0 as u32))) { (((999 as i32)) as u32) } else { ((((*(sde_crtc)).fps_info).next_time_index).wrapping_sub((((1 as i32)) as u32))) })) as i32);
        diff_us = ((ktime_us_delta(current_time, (*(((*(sde_crtc)).fps_info).time_buf).wrapping_offset((current_time_index) as isize)))) as u64);
        if ((diff_us) >= (((((*(sde_crtc)).fps_info).fps_periodic_duration) as u64))) {
            fps = ((((frame_count).wrapping_mul((((1000000 as i32)) as u64)))).wrapping_mul((((10 as i32)) as u64)));
            { let mut __base: u32 = ((diff_us) as u32);
let mut __rem: u32 = (({ let __a: u64 = fps; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
fps = { let __a: u64 = fps; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
            ((*(sde_crtc)).fps_info).measured_fps = ((fps) as u32);
        }
    }
    fps_int = ((((*(sde_crtc)).fps_info).measured_fps) as u64);
    fps_decimal = (({ let mut __base: u32 = (((10 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = fps_int; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
fps_int = { let __a: u64 = fps_int; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
    return ((scnprintf(buf, (4096 as u64), ((b"fps: %lld.%lld duration:%d frame_count:%lld\n\0".as_ptr()) as *const u8), fps_int, fps_decimal, ((*(sde_crtc)).fps_info).fps_periodic_duration, frame_count)) as i64);
}

// source line 738
unsafe extern "C" fn vsync_event_show(mut device: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut encoder: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut avr_status: i32 = ((32 as i32)).wrapping_neg();
    if (((!(!(device).is_null()))) || ((!(!(buf).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid input param(s)\n\0".as_ptr()) as *const u8), ((b"vsync_event_show\0".as_ptr()) as *const u8), (747 as i32)) };
        return ((((11 as i32)).wrapping_neg()) as i64);
    }
    crtc = ((dev_get_drvdata(((device) as *const device))) as *mut drm_crtc);
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    mutex_lock((((&raw mut (*(sde_crtc)).crtc_lock)) as *mut mutex));
    if (*(sde_crtc)).enabled {
        {
            encoder = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(encoder)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; encoder = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(encoder)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if (!(((((*((*(crtc)).state)).encoder_mask) & (drm_encoder_mask(((encoder) as *const drm_encoder))))) != 0)) {
                } else {
                    if sde_encoder_in_clone_mode(encoder) {
                        continue '__kf_loop_1;
                    }
                    avr_status = sde_encoder_get_avr_status(encoder);
                    break '__kf_loop_1;
                }
            }
        }
    }
    mutex_unlock((((&raw mut (*(sde_crtc)).crtc_lock)) as *mut mutex));
    return ((scnprintf(buf, (4096 as u64), ((b"VSYNC=%llu\nAVR_STATUS=%d\n\0".as_ptr()) as *const u8), ktime_to_ns((*(sde_crtc)).vblank_last_cb_time), avr_status)) as i64);
}

// source line 770
unsafe extern "C" fn retire_frame_event_show(mut device: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    if (((!(!(device).is_null()))) || ((!(!(buf).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid input param(s)\n\0".as_ptr()) as *const u8), ((b"retire_frame_event_show\0".as_ptr()) as *const u8), (777 as i32)) };
        return ((((11 as i32)).wrapping_neg()) as i64);
    }
    crtc = ((dev_get_drvdata(((device) as *const device))) as *mut drm_crtc);
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    return ((scnprintf(buf, (4096 as u64), ((b"RETIRE_FRAME_TIME=%llu\n\0".as_ptr()) as *const u8), ktime_to_ns((*(sde_crtc)).retire_frame_event_time))) as i64);
}

// source line 809
unsafe extern "C" fn sde_crtc_event_notify(mut crtc: *mut drm_crtc, mut r#type: u32, mut payload: *mut core::ffi::c_void, mut len: u32) {
    let mut event: drm_event = core::mem::zeroed::<drm_event>();
    let mut data: *mut u32 = ((payload) as *mut u32);
    if (!(!(crtc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid crtc\n\0".as_ptr()) as *const u8), ((b"sde_crtc_event_notify\0".as_ptr()) as *const u8), (815 as i32)) };
        return;
    }
    (event).r#type = r#type;
    (event).length = len;
    msm_mode_object_event_notify((((&raw mut (*(crtc)).base)) as *mut drm_mode_object), (*(crtc)).dev, (((&raw mut (event))) as *mut drm_event), ((payload) as *mut u8));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_crtc_event_notify\0".as_ptr()) as *const u8), (824 as i32), ((-1i128) as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), r#type, len, (*(data)), ((((payload) as u64)) >> (((32 as i32)) as u32)), ((((payload) as u64)) & ((((4294967295 as u32)) as u64))), (3235823343 as u32));
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"crtc:%d event(%u) ptr(%pK) value(%u) notified\n\0".as_ptr()) as *const u8), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), r#type, payload, (*(data)));
        } else {
            (0 as i32);
        }
    }
}

// source line 829
unsafe extern "C" fn sde_crtc_destroy(mut crtc: *mut drm_crtc) {
    let mut sde_crtc: *mut sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"\n\0".as_ptr()) as *const u8));
        } else {
            (0 as i32);
        }
    }
    if (!(!(crtc).is_null())) {
        return;
    }
    if !((*(sde_crtc)).vsync_event_sf).is_null() {
        sysfs_put((*(sde_crtc)).vsync_event_sf);
    }
    if !((*(sde_crtc)).retire_frame_event_sf).is_null() {
        sysfs_put((*(sde_crtc)).retire_frame_event_sf);
    }
    if !((*(sde_crtc)).sysfs_dev).is_null() {
        device_unregister((*(sde_crtc)).sysfs_dev);
    }
    if !((*(sde_crtc)).blob_info).is_null() {
        drm_property_blob_put((*(sde_crtc)).blob_info);
    }
    msm_property_destroy((((&raw mut (*(sde_crtc)).property_info)) as *mut msm_property_info));
    sde_cp_crtc_destroy_properties(crtc);
    sde_fence_deinit((*(sde_crtc)).output_fence);
    _sde_crtc_deinit_events(sde_crtc);
    drm_crtc_cleanup(crtc);
    mutex_destroy((((&raw mut (*(sde_crtc)).crtc_lock)) as *mut mutex));
    mutex_destroy((((&raw mut (*(sde_crtc)).crtc_cesta_client_lock)) as *mut mutex));
    kfree(((sde_crtc) as *const core::ffi::c_void));
}

// source line 861
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _sde_crtc_get_sde_connector_state(mut crtc: *mut drm_crtc, mut state: *mut drm_atomic_commit) -> *mut sde_connector_state {
    let mut conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut conn_state: *mut drm_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector_state);
    let mut conn_iter: drm_connector_list_iter = core::mem::zeroed::<drm_connector_list_iter>();
    let mut c_conn_state: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    let mut i: i32 = 0 as i32;
    if !(state).is_null() {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(state)).num_connector))) { break '__kf_loop_1; }
                if (!(((!(((*((*(state)).connectors).wrapping_offset((i) as isize))).ptr).is_null()) && (({ { { { { let __v: *mut drm_connector = ((*((*(state)).connectors).wrapping_offset((i) as isize))).ptr; conn = __v; __v }; conn }; { let __v: *mut drm_connector_state = ((*((*(state)).connectors).wrapping_offset((i) as isize))).new_state; conn_state = __v; __v } }; conn_state }; (1 as i32) }) != 0)))) {
                } else {
                    if (((!(!(conn_state).is_null()))) || ((((*(conn_state)).crtc) != (crtc)))) {
                        continue '__kf_loop_1;
                    }
                    if (((*(conn)).connector_type) == ((15 as i32))) {
                        continue '__kf_loop_1;
                    }
                    c_conn_state = { {
}
(((((((conn_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
                    break '__kf_loop_1;
                }
            }
        }
    } else {
        drm_connector_list_iter_begin((*(crtc)).dev, (((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
        '__kf_loop_2: while !({ let __v: *mut drm_connector = drm_connector_list_iter_next((((&raw mut (conn_iter))) as *mut drm_connector_list_iter)); conn = __v; __v }).is_null() {
            if ((!((*(conn)).state).is_null()) && ((((*((*(conn)).state)).crtc) != (crtc)))) {
                continue '__kf_loop_2;
            }
            if (((*(conn)).connector_type) == ((15 as i32))) {
                continue '__kf_loop_2;
            }
            c_conn_state = { {
}
((((((((*(conn)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
            break '__kf_loop_2;
        }
        drm_connector_list_iter_end((((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
    }
    return c_conn_state;
}

// source line 899
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_crtc_get_msm_mode(mut c_state: *mut drm_crtc_state) -> *mut msm_display_mode {
    let mut connector: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut encoder: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut conn_state: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    let mut encoder_valid: bool = ((0 as i32)) != 0;
    {
        encoder = { {
}
((((((((*((((&raw mut ((*((*((*(c_state)).crtc)).dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(encoder)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; encoder = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(encoder)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*((*(c_state)).crtc)).dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(((((*(c_state)).encoder_mask) & (drm_encoder_mask(((encoder) as *const drm_encoder))))) != 0)) {
            } else {
                if (!(sde_encoder_in_clone_mode(encoder))) {
                    encoder_valid = ((1 as i32)) != 0;
                    break '__kf_loop_1;
                }
            }
        }
    }
    if (!(encoder_valid)) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_display_mode);
    }
    connector = sde_encoder_get_connector((*((*(c_state)).crtc)).dev, encoder);
    if (!(!(connector).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_display_mode);
    }
    conn_state = { {
}
((((((((*(connector)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
    if (!(!(conn_state).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_display_mode);
    }
    return (((&raw mut (*(conn_state)).msm_mode)) as *mut msm_display_mode);
}

// source line 928
unsafe extern "C" fn sde_crtc_mode_fixup(mut crtc: *mut drm_crtc, mut mode: *const drm_display_mode, mut adjusted_mode: *mut drm_display_mode) -> bool {
    let mut msm_mode: *mut msm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_display_mode);
    let mut c_state: *mut drm_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc_state);
    let mut connector: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut encoder: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut new_conn_state: *mut drm_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector_state);
    let mut c_conn_state: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    let mut encoder_valid: bool = ((0 as i32)) != 0;
    let mut i: i32 = 0 as i32;
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"\n\0".as_ptr()) as *const u8));
        } else {
            (0 as i32);
        }
    }
    c_state = { {
}
(((((((adjusted_mode) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_crtc_state) };
    {
        encoder = { {
}
((((((((*((((&raw mut ((*((*((*(c_state)).crtc)).dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(encoder)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; encoder = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(encoder)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*((*(c_state)).crtc)).dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(((((*(c_state)).encoder_mask) & (drm_encoder_mask(((encoder) as *const drm_encoder))))) != 0)) {
            } else {
                if (!(sde_crtc_state_in_clone_mode(encoder, c_state))) {
                    encoder_valid = ((1 as i32)) != 0;
                    break '__kf_loop_1;
                }
            }
        }
    }
    if (!(encoder_valid)) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]encoder not found\n\0".as_ptr()) as *const u8), ((b"sde_crtc_mode_fixup\0".as_ptr()) as *const u8), (955 as i32)) };
        return ((1 as i32)) != 0;
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*((*(c_state)).state)).num_connector))) { break '__kf_loop_2; }
            if (!(((!(((*((*((*(c_state)).state)).connectors).wrapping_offset((i) as isize))).ptr).is_null()) && (({ { { { { let __v: *mut drm_connector = ((*((*((*(c_state)).state)).connectors).wrapping_offset((i) as isize))).ptr; connector = __v; __v }; connector }; { let __v: *mut drm_connector_state = ((*((*((*(c_state)).state)).connectors).wrapping_offset((i) as isize))).new_state; new_conn_state = __v; __v } }; new_conn_state }; (1 as i32) }) != 0)))) {
            } else {
                if (((*(new_conn_state)).best_encoder) == (encoder)) {
                    c_conn_state = { {
}
(((((((new_conn_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
                    break '__kf_loop_2;
                }
            }
        }
    }
    if (!(!(c_conn_state).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]could not get connector state\n\0".as_ptr()) as *const u8), ((b"sde_crtc_mode_fixup\0".as_ptr()) as *const u8), (968 as i32)) };
        return ((1 as i32)) != 0;
    }
    msm_mode = (((&raw mut (*(c_conn_state)).msm_mode)) as *mut msm_display_mode);
    if (((((((msm_is_mode_seamless(((msm_mode) as *const msm_display_mode))) as i32)) != 0) || ((((((msm_is_mode_seamless_vrr(((msm_mode) as *const msm_display_mode))) as i32)) != 0) || ((((msm_is_mode_seamless_dyn_clk(((msm_mode) as *const msm_display_mode))) as i32)) != 0))))) && ((!((*(crtc)).enabled)))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]crtc state prevents seamless transition\n\0".as_ptr()) as *const u8), ((b"sde_crtc_mode_fixup\0".as_ptr()) as *const u8), (977 as i32)) };
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 984
unsafe extern "C" fn _sde_crtc_setup_blend_cfg(mut mixer: *mut sde_crtc_mixer, mut pstate: *mut sde_plane_state, mut format: *mut sde_format) {
    let mut blend_op: u32 = 0 as u32;
    let mut fg_alpha: u32 = 0 as u32;
    let mut bg_alpha: u32 = 0 as u32;
    let mut blend_type: u32 = 0 as u32;
    let mut lm: *mut sde_hw_mixer = (*(mixer)).hw_lm;
    let mut plane_state: *mut drm_plane_state = (((&raw mut (*(pstate)).base)) as *mut drm_plane_state);
    let mut max_alpha: u32 = 0 as u32;
    fg_alpha = (((if ((!(pstate).is_null()) && (true)) { ((*((((&raw mut (*(pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((18 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*((*(lm)).cap)).features)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((12 as i32)) as u64), (((((&raw const (*((*(lm)).cap)).features)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((12 as i32)) as u64), (((((&raw const (*((*(lm)).cap)).features)) as *const u64)) as *const u64))) as i32) })) != 0 {
        fg_alpha = ((fg_alpha) >> (((6 as i32)) as u32));
        max_alpha = (((1023 as i32)) as u32);
    } else {
        max_alpha = (((255 as i32)) as u32);
    }
    bg_alpha = ((max_alpha).wrapping_sub(fg_alpha));
    if (((((sde_plane_property_is_dirty(plane_state, (((37 as i32)) as u32))) as i32)) != 0) || ((((sde_plane_is_cac_enabled(pstate)) as i32)) != 0)) {
        bg_alpha = (((if ((!(pstate).is_null()) && (true)) { ((*((((&raw mut (*(pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((37 as i32)) as isize))).value } else { (0 as u64) })) as u32);
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*((*(lm)).cap)).features)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((12 as i32)) as u64), (((((&raw const (*((*(lm)).cap)).features)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((12 as i32)) as u64), (((((&raw const (*((*(lm)).cap)).features)) as *const u64)) as *const u64))) as i32) })) != 0 {
            bg_alpha = ((bg_alpha) >> (((6 as i32)) as u32));
        }
    }
    blend_op = (((256 as i32)) as u32);
    blend_type = (((if ((!(pstate).is_null()) && (true)) { ((*((((&raw mut (*(pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((39 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"blend_type:0x%x fg_alpha:0x%x bg_alpha:0x%x blend_op:0x%x max_alpha:0x%x\n\0".as_ptr()) as *const u8), blend_type, fg_alpha, bg_alpha, blend_op, max_alpha);
        } else {
            (0 as i32);
        }
    }
    match ((blend_type) as i128) {
        1 => '__kf_sw_1: {
            blend_op = (((256 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            if ((*(format)).alpha_enable) != 0 {
                blend_op = (((512 as i32)) as u32);
                if ((fg_alpha) != (max_alpha)) {
                    bg_alpha = fg_alpha;
                    { let __old = blend_op; let __nv = (__old | ((((6144 as i32)) as u32))); blend_op = __nv; __nv };
                } else {
                    { let __old = blend_op; let __nv = (__old | ((((1024 as i32)) as u32))); blend_op = __nv; __nv };
                }
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            if ((*(format)).alpha_enable) != 0 {
                blend_op = (((514 as i32)) as u32);
                if ((fg_alpha) != (max_alpha)) {
                    bg_alpha = fg_alpha;
                    { let __old = blend_op; let __nv = (__old | ((((6152 as i32)) as u32))); blend_op = __nv; __nv };
                } else {
                    { let __old = blend_op; let __nv = (__old | ((((1024 as i32)) as u32))); blend_op = __nv; __nv };
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    if (((*(lm)).ops).setup_blend_config).is_some() {
        ((((*(lm)).ops).setup_blend_config).unwrap_unchecked())(lm, (*(pstate)).stage, fg_alpha, bg_alpha, blend_op);
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"format:%4.4s, alpha_enable:%u fg_alpha:0x%x bg_alpha:0x%x blend_op:0x%x\n\0".as_ptr()) as *const u8), (((((&raw mut ((*(format)).base).pixel_format)) as *mut u32)) as *mut u8), (((*(format)).alpha_enable) as i32), fg_alpha, bg_alpha, blend_op);
        } else {
            (0 as i32);
        }
    }
}

// source line 1070
unsafe extern "C" fn _sde_crtc_calc_split_dim_layer_yh_param(mut crtc: *mut drm_crtc, mut y: *mut u16, mut h: *mut u16) {
    let mut padding_y: u32 = (0 as u32);
    let mut padding_start: u32 = (0 as u32);
    let mut padding_height: u32 = (0 as u32);
    sde_crtc_calc_vpadding_param((*(crtc)).state, (((*(y))) as u32), (((*(h))) as u32), (((&raw mut (padding_y))) as *mut u32), (((&raw mut (padding_start))) as *mut u32), (((&raw mut (padding_height))) as *mut u32));
    (*(y)) = ((padding_y) as u16);
    (*(h)) = ((padding_height) as u16);
}

// source line 1081
unsafe extern "C" fn _sde_crtc_setup_dim_layer_cfg(mut crtc: *mut drm_crtc, mut sde_crtc: *mut sde_crtc, mut mixer: *mut sde_crtc_mixer, mut dim_layer: *mut sde_hw_dim_layer) {
    let mut cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut lm: *mut sde_hw_mixer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_mixer);
    let mut split_dim_layer: sde_hw_dim_layer = core::mem::zeroed::<sde_hw_dim_layer>();
    let mut i: i32 = 0 as i32;
    if (((!((((*(dim_layer)).rect).w) != 0))) || ((!((((*(dim_layer)).rect).h) != 0)))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"empty dim_layer\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        return;
    }
    cstate = { {
}
((((((((*(crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"dim_layer - flags:%d, stage:%d\n\0".as_ptr()) as *const u8), (*(dim_layer)).flags, (*(dim_layer)).stage);
        } else {
            (0 as i32);
        }
    }
    (split_dim_layer).stage = (*(dim_layer)).stage;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_crtc)).num_mixers))) { break '__kf_loop_1; }
            (split_dim_layer).flags = (*(dim_layer)).flags;
            (split_dim_layer).color_fill = (*(dim_layer)).color_fill;
            sde_kms_rect_intersect((((((((((&raw mut (*(cstate)).lm_roi)) as *mut sde_rect)).wrapping_offset((i) as isize))) as *mut sde_rect)) as *const sde_rect), (((((&raw mut (*(dim_layer)).rect)) as *mut sde_rect)) as *const sde_rect), (((&raw mut (split_dim_layer).rect)) as *mut sde_rect));
            if sde_kms_rect_is_null((((((&raw mut (split_dim_layer).rect)) as *mut sde_rect)) as *const sde_rect)) {
                if ((((split_dim_layer).flags) & ((((1 as i32)) as u32)))) != 0 {
                    continue '__kf_loop_1;
                }
                { let __lp = ((&raw mut (split_dim_layer).flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((2 as i32)))) as u32))); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (split_dim_layer).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
                memcpy((((((&raw mut (split_dim_layer).rect)) as *mut sde_rect)) as *mut core::ffi::c_void), (((((((((&raw mut (*(cstate)).lm_bounds)) as *mut sde_rect)).wrapping_offset((i) as isize))) as *mut sde_rect)) as *const core::ffi::c_void), (8u64));
            } else {
                ((split_dim_layer).rect).x = ((((((((split_dim_layer).rect).x) as i32)).wrapping_sub(((((*((((&raw mut (*(cstate)).lm_roi)) as *mut sde_rect)).wrapping_offset((i) as isize))).x) as i32)))) as u16);
                ((split_dim_layer).rect).y = ((((((((split_dim_layer).rect).y) as i32)).wrapping_sub(((((*((((&raw mut (*(cstate)).lm_roi)) as *mut sde_rect)).wrapping_offset((i) as isize))).y) as i32)))) as u16);
            }
            if (((*(cstate)).line_insertion).padding_height) != 0 {
                _sde_crtc_calc_split_dim_layer_yh_param(crtc, (((&raw mut ((split_dim_layer).rect).y)) as *mut u16), (((&raw mut ((split_dim_layer).rect).h)) as *mut u16));
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_crtc_setup_dim_layer_cfg\0".as_ptr()) as *const u8), (1156 as i32), ((-1i128) as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(dim_layer)).stage, ((((*((((&raw mut (*(cstate)).lm_roi)) as *mut sde_rect)).wrapping_offset((i) as isize))).x) as i32), ((((*((((&raw mut (*(cstate)).lm_roi)) as *mut sde_rect)).wrapping_offset((i) as isize))).y) as i32), ((((*((((&raw mut (*(cstate)).lm_roi)) as *mut sde_rect)).wrapping_offset((i) as isize))).w) as i32), ((((*((((&raw mut (*(cstate)).lm_roi)) as *mut sde_rect)).wrapping_offset((i) as isize))).h) as i32), ((((*(dim_layer)).rect).x) as i32), ((((*(dim_layer)).rect).y) as i32), ((((*(dim_layer)).rect).w) as i32), ((((*(dim_layer)).rect).h) as i32), ((((split_dim_layer).rect).x) as i32), ((((split_dim_layer).rect).y) as i32), ((((split_dim_layer).rect).w) as i32), ((((split_dim_layer).rect).h) as i32), (3235823343 as u32));
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"split_dim_layer - LM:%d, rect:{%d,%d,%d,%d}}\n\0".as_ptr()) as *const u8), i, ((((split_dim_layer).rect).x) as i32), ((((split_dim_layer).rect).y) as i32), ((((split_dim_layer).rect).w) as i32), ((((split_dim_layer).rect).h) as i32));
                } else {
                    (0 as i32);
                }
            }
            lm = ((*(mixer).wrapping_offset((i) as isize))).hw_lm;
            { let __lp = ((&raw mut ((*(mixer).wrapping_offset((i) as isize))).mixer_op_mode)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << (((split_dim_layer).stage) as u32))) as u32))); *__lp = __nv; __nv };
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*((*(lm)).cap)).features)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((13 as i32)) as u64), (((((&raw const (*((*(lm)).cap)).features)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((13 as i32)) as u64), (((((&raw const (*((*(lm)).cap)).features)) as *const u64)) as *const u64))) as i32) })) != 0 {
                ((split_dim_layer).color_fill).color_3 = ((((split_dim_layer).color_fill).color_3) >> (((6 as i32)) as u32));
            }
            ((((*(lm)).ops).setup_dim_layer).unwrap_unchecked())(lm, (((&raw mut (split_dim_layer))) as *mut sde_hw_dim_layer));
        }
    }
}

// source line 1173
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_crtc_get_crtc_roi(mut state: *mut drm_crtc_state, mut crtc_roi: *mut *const sde_rect) {
    let mut crtc_state: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    if (((!(!(state).is_null()))) || ((!(!(crtc_roi).is_null())))) {
        return;
    }
    crtc_state = { {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    (*(crtc_roi)) = (((((&raw mut (*(crtc_state)).crtc_roi)) as *mut sde_rect)) as *const sde_rect);
}

// source line 1185
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_crtc_is_crtc_roi_dirty(mut state: *mut drm_crtc_state) -> bool {
    let mut cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    if (((!(!(state).is_null()))) || ((!(!((*(state)).crtc).is_null())))) {
        return ((0 as i32)) != 0;
    }
    sde_crtc = { {
}
((((((((*(state)).crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    cstate = { {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    return msm_property_is_dirty((((&raw mut (*(sde_crtc)).property_info)) as *mut msm_property_info), (((&raw mut (*(cstate)).property_state)) as *mut msm_property_state), (((18 as i32)) as u32));
}

// source line 1200
unsafe extern "C" fn _sde_crtc_set_roi_v1(mut state: *mut drm_crtc_state, mut usr_ptr: *mut core::ffi::c_void) -> i32 {
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut roi_v1: sde_drm_roi_v1 = core::mem::zeroed::<sde_drm_roi_v1>();
    let mut i: i32 = 0 as i32;
    if (!(!(state).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid args\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_set_roi_v1\0".as_ptr()) as *const u8), (1209 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    cstate = { {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    crtc = ((*(cstate)).base).crtc;
    memset((((((&raw mut (*(cstate)).user_roi_list)) as *mut msm_roi_list)) as *mut core::ffi::c_void), (0 as i32), (72u64));
    if (!(!(usr_ptr).is_null())) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"crtc%d: rois cleared\n\0".as_ptr()) as *const u8), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
            } else {
                (0 as i32);
            }
        }
        return (0 as i32);
    }
    if (copy_from_user((((((&raw mut (roi_v1))) as *mut sde_drm_roi_v1)) as *mut core::ffi::c_void), ((usr_ptr) as *const core::ffi::c_void), (72u64))) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]crtc%d: failed to copy roi_v1 data\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_set_roi_v1\0".as_ptr()) as *const u8), (1224 as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"crtc%d: num_rects %d\n\0".as_ptr()) as *const u8), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (roi_v1).num_rects);
        } else {
            (0 as i32);
        }
    }
    if (((roi_v1).num_rects) == ((0 as u32))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"crtc%d: rois cleared\n\0".as_ptr()) as *const u8), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
            } else {
                (0 as i32);
            }
        }
        return (0 as i32);
    }
    if (((roi_v1).num_rects) > ((((4 as i32)) as u32))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]crtc%d: too many rects specified: %d\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_set_roi_v1\0".as_ptr()) as *const u8), (1237 as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (roi_v1).num_rects) };
        return ((22 as i32)).wrapping_neg();
    }
    ((*(cstate)).user_roi_list).roi_feature_flags = (roi_v1).roi_feature_flags;
    ((*(cstate)).user_roi_list).num_rects = (roi_v1).num_rects;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((((i) as u32)) < ((roi_v1).num_rects))) { break '__kf_loop_1; }
            (*((((&raw mut ((*(cstate)).user_roi_list).roi)) as *mut drm_clip_rect)).wrapping_offset((i) as isize)) = (*((((&raw mut (roi_v1).roi)) as *mut drm_clip_rect)).wrapping_offset((i) as isize));
            if (((((*(cstate)).user_roi_list).roi_feature_flags) & ((((1 as i32)) as u32)))) != 0 {
                (*((((&raw mut ((*(cstate)).user_roi_list).spr_roi)) as *mut drm_clip_rect)).wrapping_offset((i) as isize)) = (*((((&raw mut (roi_v1).spr_roi)) as *mut drm_clip_rect)).wrapping_offset((i) as isize));
            } else {
                (*((((&raw mut ((*(cstate)).user_roi_list).spr_roi)) as *mut drm_clip_rect)).wrapping_offset((i) as isize)) = (*((((&raw mut (roi_v1).roi)) as *mut drm_clip_rect)).wrapping_offset((i) as isize));
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"crtc%d: roi%d: roi (%d,%d) (%d,%d)\n\0".as_ptr()) as *const u8), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), i, ((((*((((&raw mut ((*(cstate)).user_roi_list).roi)) as *mut drm_clip_rect)).wrapping_offset((i) as isize))).x1) as i32), ((((*((((&raw mut ((*(cstate)).user_roi_list).roi)) as *mut drm_clip_rect)).wrapping_offset((i) as isize))).y1) as i32), ((((*((((&raw mut ((*(cstate)).user_roi_list).roi)) as *mut drm_clip_rect)).wrapping_offset((i) as isize))).x2) as i32), ((((*((((&raw mut ((*(cstate)).user_roi_list).roi)) as *mut drm_clip_rect)).wrapping_offset((i) as isize))).y2) as i32));
                } else {
                    (0 as i32);
                }
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_crtc_set_roi_v1\0".as_ptr()) as *const u8), (1263 as i32), (4 as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((((*((((&raw mut ((*(cstate)).user_roi_list).roi)) as *mut drm_clip_rect)).wrapping_offset((i) as isize))).x1) as i32), ((((*((((&raw mut ((*(cstate)).user_roi_list).roi)) as *mut drm_clip_rect)).wrapping_offset((i) as isize))).y1) as i32), ((((*((((&raw mut ((*(cstate)).user_roi_list).roi)) as *mut drm_clip_rect)).wrapping_offset((i) as isize))).x2) as i32), ((((*((((&raw mut ((*(cstate)).user_roi_list).roi)) as *mut drm_clip_rect)).wrapping_offset((i) as isize))).y2) as i32), (3235823343 as u32));
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"crtc%d, roi_feature_flags %d: spr roi%d: spr roi (%d,%d) (%d,%d)\n\0".as_ptr()) as *const u8), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (roi_v1).roi_feature_flags, i, ((((*((((&raw mut (roi_v1).spr_roi)) as *mut drm_clip_rect)).wrapping_offset((i) as isize))).x1) as i32), ((((*((((&raw mut (roi_v1).spr_roi)) as *mut drm_clip_rect)).wrapping_offset((i) as isize))).y1) as i32), ((((*((((&raw mut (roi_v1).spr_roi)) as *mut drm_clip_rect)).wrapping_offset((i) as isize))).x2) as i32), ((((*((((&raw mut (roi_v1).spr_roi)) as *mut drm_clip_rect)).wrapping_offset((i) as isize))).y2) as i32));
                } else {
                    (0 as i32);
                }
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_crtc_set_roi_v1\0".as_ptr()) as *const u8), (1274 as i32), (4 as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (roi_v1).roi_feature_flags, ((((*((((&raw mut (roi_v1).spr_roi)) as *mut drm_clip_rect)).wrapping_offset((i) as isize))).x1) as i32), ((((*((((&raw mut (roi_v1).spr_roi)) as *mut drm_clip_rect)).wrapping_offset((i) as isize))).y1) as i32), ((((*((((&raw mut (roi_v1).spr_roi)) as *mut drm_clip_rect)).wrapping_offset((i) as isize))).x2) as i32), ((((*((((&raw mut (roi_v1).spr_roi)) as *mut drm_clip_rect)).wrapping_offset((i) as isize))).y2) as i32), (3235823343 as u32));
        }
    }
    return (0 as i32);
}

// source line 1280
unsafe extern "C" fn _sde_crtc_set_crtc_roi(mut crtc: *mut drm_crtc, mut state: *mut drm_crtc_state) -> i32 {
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut conn_state: *mut drm_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector_state);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut crtc_state: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut crtc_roi: *mut sde_rect = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rect);
    let mut mode_info: msm_mode_info = core::mem::zeroed::<msm_mode_info>();
    let mut i: i32 = (0 as i32);
    let mut rc: i32 = 0 as i32;
    let mut is_crtc_roi_dirty: bool = false;
    let mut is_conn_roi_dirty: bool = false;
    let mut crtc_width: u32 = 0 as u32;
    let mut crtc_height: u32 = 0 as u32;
    let mut adj_mode: *mut drm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_display_mode);
    if (((!(!(crtc).is_null()))) || ((!(!(state).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    sde_kms = _sde_crtc_get_kms(crtc);
    if (((!(!(sde_kms).is_null()))) || ((!(!((*(sde_kms)).catalog).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid parameters\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_set_crtc_roi\0".as_ptr()) as *const u8), (1300 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    crtc_state = { {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    crtc_roi = (((&raw mut (*(crtc_state)).crtc_roi)) as *mut sde_rect);
    is_crtc_roi_dirty = sde_crtc_is_crtc_roi_dirty(state);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*((*(state)).state)).num_connector))) { break '__kf_loop_1; }
            if (!(((!(((*((*((*(state)).state)).connectors).wrapping_offset((i) as isize))).ptr).is_null()) && (({ { { { { let __v: *mut drm_connector = ((*((*((*(state)).state)).connectors).wrapping_offset((i) as isize))).ptr; conn = __v; __v }; conn }; { let __v: *mut drm_connector_state = ((*((*((*(state)).state)).connectors).wrapping_offset((i) as isize))).new_state; conn_state = __v; __v } }; conn_state }; (1 as i32) }) != 0)))) {
            } else {
                let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
                let mut sde_conn_state: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
                let mut conn_roi: sde_rect = core::mem::zeroed::<sde_rect>();
                if (((!(!(conn_state).is_null()))) || ((((*(conn_state)).crtc) != (crtc)))) {
                    continue '__kf_loop_1;
                }
                rc = sde_connector_state_get_mode_info(conn_state, (((&raw mut (mode_info))) as *mut msm_mode_info));
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to get mode info\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_set_crtc_roi\0".as_ptr()) as *const u8), (1320 as i32)) };
                    return ((22 as i32)).wrapping_neg();
                }
                sde_conn = { {
}
((((((((*(conn_state)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
                sde_conn_state = { {
}
(((((((conn_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
                is_conn_roi_dirty = msm_property_is_dirty((((&raw mut (*(sde_conn)).property_info)) as *mut msm_property_info), (((&raw mut (*(sde_conn_state)).property_state)) as *mut msm_property_state), (((19 as i32)) as u32));
                if (((!(sde_crtc_state_in_clone_mode((*(sde_conn)).encoder, state)))) && (((((is_conn_roi_dirty) as i32)) != (((is_crtc_roi_dirty) as i32))))) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]connector/crtc rois not updated together\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_set_crtc_roi\0".as_ptr()) as *const u8), (1338 as i32)) };
                    return ((22 as i32)).wrapping_neg();
                }
                if (!(((mode_info).roi_caps).enabled)) {
                    continue '__kf_loop_1;
                }
                if (((((((((is_conn_roi_dirty) as i32)) != 0) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(crtc_state)).dirty)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(crtc_state)).dirty)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(crtc_state)).dirty)) as *mut u64)) as *const u64))) as i32) })) != 0))) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((47 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((47 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) })) != 0))) && ((!((((((*(crtc_state)).user_roi_list).roi_feature_flags) & ((((1 as i32)) as u32)))) != 0)))) {
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"%s: crtc -> conn roi scaling DS + PU enabled case\n\0".as_ptr()) as *const u8), (((&raw mut (*(sde_crtc)).name)) as *mut u8));
                        } else {
                            (0 as i32);
                        }
                    }
                    continue '__kf_loop_1;
                }
                if (((memcmp((((((&raw mut ((*(sde_conn_state)).rois).roi)) as *mut [drm_clip_rect; 4])) as *const core::ffi::c_void), (((((&raw mut ((*(crtc_state)).user_roi_list).spr_roi)) as *mut [drm_clip_rect; 4])) as *const core::ffi::c_void), (32u64))) != 0) && (((((*(sde_conn_state)).rois).num_rects) != (((*(crtc_state)).user_roi_list).num_rects)))) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]%s: crtc -> conn roi scaling unsupported\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_set_crtc_roi\0".as_ptr()) as *const u8), (1365 as i32), (((&raw mut (*(sde_crtc)).name)) as *mut u8)) };
                    return ((22 as i32)).wrapping_neg();
                }
                sde_kms_rect_merge_rectangles((((((&raw mut (*(sde_conn_state)).rois)) as *mut msm_roi_list)) as *const msm_roi_list), (((&raw mut (conn_roi))) as *mut sde_rect));
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"conn_roi x:%u, y:%u, w:%u, h:%u\n\0".as_ptr()) as *const u8), (((conn_roi).x) as i32), (((conn_roi).y) as i32), (((conn_roi).w) as i32), (((conn_roi).h) as i32));
                    } else {
                        (0 as i32);
                    }
                }
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_crtc_set_crtc_roi\0".as_ptr()) as *const u8), (1375 as i32), (4 as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(conn).is_null() { ((*(conn)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((conn_roi).x) as i32), (((conn_roi).y) as i32), (((conn_roi).w) as i32), (((conn_roi).h) as i32), (3235823343 as u32));
            }
        }
    }
    sde_kms_rect_merge_rectangles((((((&raw mut (*(crtc_state)).user_roi_list)) as *mut msm_roi_list)) as *const msm_roi_list), crtc_roi);
    adj_mode = (((&raw mut (*(state)).adjusted_mode)) as *mut drm_display_mode);
    sde_crtc_get_resolution(crtc, state, adj_mode, (((&raw mut (crtc_width))) as *mut u32), (((&raw mut (crtc_height))) as *mut u32));
    if (((((((((((*(crtc_roi)).x) as i32)) == ((0 as i32)))) && ((((((*(crtc_roi)).y) as i32)) == ((0 as i32)))))) && ((((((*(crtc_roi)).w) as u32)) == (crtc_width))))) && ((((((*(crtc_roi)).h) as u32)) == (crtc_height)))) {
        memset(((crtc_roi) as *mut core::ffi::c_void), (0 as i32), (8u64));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"%s: crtc roi (%d,%d,%d,%d)\n\0".as_ptr()) as *const u8), (((&raw mut (*(sde_crtc)).name)) as *mut u8), (((*(crtc_roi)).x) as i32), (((*(crtc_roi)).y) as i32), (((*(crtc_roi)).w) as i32), (((*(crtc_roi)).h) as i32));
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_crtc_set_crtc_roi\0".as_ptr()) as *const u8), (1389 as i32), (4 as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*(crtc_roi)).x) as i32), (((*(crtc_roi)).y) as i32), (((*(crtc_roi)).w) as i32), (((*(crtc_roi)).h) as i32), (3235823343 as u32));
    return (0 as i32);
}

// source line 1394
unsafe extern "C" fn _sde_crtc_check_autorefresh(mut crtc: *mut drm_crtc, mut state: *mut drm_crtc_state) -> i32 {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut crtc_state: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut conn_state: *mut drm_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector_state);
    let mut i: i32 = 0 as i32;
    if (((!(!(crtc).is_null()))) || ((!(!(state).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    crtc_state = { {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    if sde_kms_rect_is_null((((((&raw mut (*(crtc_state)).crtc_roi)) as *mut sde_rect)) as *const sde_rect)) {
        return (0 as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*((*(state)).state)).num_connector))) { break '__kf_loop_1; }
            if (!(((!(((*((*((*(state)).state)).connectors).wrapping_offset((i) as isize))).ptr).is_null()) && (({ { { { { let __v: *mut drm_connector = ((*((*((*(state)).state)).connectors).wrapping_offset((i) as isize))).ptr; conn = __v; __v }; conn }; { let __v: *mut drm_connector_state = ((*((*((*(state)).state)).connectors).wrapping_offset((i) as isize))).new_state; conn_state = __v; __v } }; conn_state }; (1 as i32) }) != 0)))) {
            } else {
                let mut autorefresh: u64 = 0 as u64;
                if (((!(!(conn_state).is_null()))) || ((((*(conn_state)).crtc) != (crtc)))) {
                    continue '__kf_loop_1;
                }
                autorefresh = (if ((!(conn_state).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
(((((((conn_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((31 as i32)) as isize))).value } else { (0 as u64) });
                if (autorefresh) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]%s: autorefresh & partial crtc roi incompatible %llu\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_check_autorefresh\0".as_ptr()) as *const u8), (1424 as i32), (((&raw mut (*(sde_crtc)).name)) as *mut u8), autorefresh) };
                    return ((22 as i32)).wrapping_neg();
                }
            }
        }
    }
    return (0 as i32);
}

// source line 1432
unsafe extern "C" fn _sde_crtc_set_lm_roi(mut crtc: *mut drm_crtc, mut state: *mut drm_crtc_state, mut lm_idx: i32) -> i32 {
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut crtc_state: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut crtc_roi: *const sde_rect = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_rect);
    let mut lm_bounds: *const sde_rect = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_rect);
    let mut lm_roi: *mut sde_rect = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rect);
    if (((((!(!(crtc).is_null()))) || ((!(!(state).is_null()))))) || (((((lm_idx) as u64)) >= ((8 as u64))))) {
        return ((22 as i32)).wrapping_neg();
    }
    sde_kms = _sde_crtc_get_kms(crtc);
    if (((!(!(sde_kms).is_null()))) || ((!(!((*(sde_kms)).catalog).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid parameters\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_set_lm_roi\0".as_ptr()) as *const u8), (1447 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    crtc_state = { {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    crtc_roi = (((((&raw mut (*(crtc_state)).crtc_roi)) as *mut sde_rect)) as *const sde_rect);
    lm_bounds = (((((((((&raw mut (*(crtc_state)).lm_bounds)) as *mut sde_rect)).wrapping_offset((lm_idx) as isize))) as *mut sde_rect)) as *const sde_rect);
    lm_roi = (((((((&raw mut (*(crtc_state)).lm_roi)) as *mut sde_rect)).wrapping_offset((lm_idx) as isize))) as *mut sde_rect);
    if sde_kms_rect_is_null(crtc_roi) {
        memcpy(((lm_roi) as *mut core::ffi::c_void), ((lm_bounds) as *const core::ffi::c_void), (8u64));
    } else {
        sde_kms_rect_intersect(crtc_roi, lm_bounds, lm_roi);
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"%s: lm%d roi (%d,%d,%d,%d)\n\0".as_ptr()) as *const u8), (((&raw mut (*(sde_crtc)).name)) as *mut u8), lm_idx, (((*(lm_roi)).x) as i32), (((*(lm_roi)).y) as i32), (((*(lm_roi)).w) as i32), (((*(lm_roi)).h) as i32));
        } else {
            (0 as i32);
        }
    }
    if ((((((*(crtc_state)).num_ds_enabled) != 0) && ((!((((((*((((&raw mut (*(crtc_state)).ds_cfg)) as *mut sde_hw_ds_cfg)).wrapping_offset(((0 as i32)) as isize))).flags) & ((8 as i32)))) != 0))))) || ((((sde_rm_topology_is_group((((&raw mut (*(sde_kms)).rm)) as *mut sde_rm), state, (((5 as i32)) as u32))) as i32)) != 0)) {
        if (memcmp(((lm_roi) as *const core::ffi::c_void), ((lm_bounds) as *const core::ffi::c_void), (8u64))) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Unsupported: 3d mux DSC + PU feature :%ld num_ds:%d top:%d\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_set_lm_roi\0".as_ptr()) as *const u8), (1477 as i32), (*((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)), (*(crtc_state)).num_ds_enabled, ((sde_rm_topology_is_group((((&raw mut (*(sde_kms)).rm)) as *mut sde_rm), state, (((5 as i32)) as u32))) as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
    }
    if sde_kms_rect_is_null(((lm_roi) as *const sde_rect)) {
        memset(((lm_roi) as *mut core::ffi::c_void), (0 as i32), (8u64));
    }
    return (0 as i32);
}

// source line 1489
unsafe extern "C" fn _sde_crtc_get_displays_affected(mut crtc: *mut drm_crtc, mut state: *mut drm_crtc_state) -> u32 {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut crtc_state: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut disp_bitmask: u32 = (0 as u32);
    let mut i: i32 = 0 as i32;
    if (((!(!(crtc).is_null()))) || ((!(!(state).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] Invalid crtc or state\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_get_displays_affected\0".as_ptr()) as *const u8), (1498 as i32)) };
        return (0 as u32);
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    crtc_state = { {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    if (*(crtc_state)).is_ppsplit {
        let mut lm_split_width: u32 = (({ let __a: i32 = ((((*((((&raw mut (*(crtc_state)).lm_bounds)) as *mut sde_rect)).wrapping_offset(((0 as i32)) as isize))).w) as i32); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32);
        let mut roi: *mut sde_rect = (((((((&raw mut (*(crtc_state)).lm_roi)) as *mut sde_rect)).wrapping_offset(((0 as i32)) as isize))) as *mut sde_rect);
        if sde_kms_rect_is_null(((roi) as *const sde_rect)) {
            disp_bitmask = (0 as u32);
        } else {
            if (((((((*(roi)).x) as u32)).wrapping_add((((*(roi)).w) as u32)))) <= (lm_split_width)) {
                disp_bitmask = (((1 as u64)) as u32);
            } else {
                if (((((*(roi)).x) as u32)) >= (lm_split_width)) {
                    disp_bitmask = (((2 as u64)) as u32);
                } else {
                    disp_bitmask = (((3 as u64)) as u32);
                }
            }
        }
    } else {
        if (*(sde_crtc)).mixers_swapped {
            disp_bitmask = (((1 as u64)) as u32);
        } else {
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(sde_crtc)).num_mixers))) { break '__kf_loop_1; }
                    if (!(sde_kms_rect_is_null((((((((((&raw mut (*(crtc_state)).lm_roi)) as *mut sde_rect)).wrapping_offset((i) as isize))) as *mut sde_rect)) as *const sde_rect)))) {
                        { let __old = disp_bitmask; let __nv = (__old | ((((((1 as u64)) << ((i) as u32))) as u32))); disp_bitmask = __nv; __nv };
                    }
                }
            }
        }
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"affected displays 0x%x\n\0".as_ptr()) as *const u8), disp_bitmask);
        } else {
            (0 as i32);
        }
    }
    return disp_bitmask;
}

// source line 1533
unsafe extern "C" fn _sde_crtc_check_rois_centered_and_symmetric(mut crtc: *mut drm_crtc, mut state: *mut drm_crtc_state) -> i32 {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut crtc_state: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut roi: [*const sde_rect; 8] = core::mem::zeroed::<[*const sde_rect; 8]>();
    if (((!(!(crtc).is_null()))) || ((!(!(state).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    crtc_state = { {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    if (((*(sde_crtc)).num_mixers) > ((((8 as i32)) as u32))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]%s: unsupported number of mixers: %d\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_check_rois_centered_and_symmetric\0".as_ptr()) as *const u8), (1548 as i32), (((&raw mut (*(sde_crtc)).name)) as *mut u8), (*(sde_crtc)).num_mixers) };
        return ((22 as i32)).wrapping_neg();
    }
    if (*(crtc_state)).is_ppsplit {
        let mut panel_split_width: u16 = 0 as u16;
        let mut display_mask: u32 = 0 as u32;
        (*((((&raw mut (roi))) as *mut *const sde_rect)).wrapping_offset(((0 as i32)) as isize)) = (((((((((&raw mut (*(crtc_state)).lm_roi)) as *mut sde_rect)).wrapping_offset(((0 as i32)) as isize))) as *mut sde_rect)) as *const sde_rect);
        if sde_kms_rect_is_null((*((((&raw mut (roi))) as *mut *const sde_rect)).wrapping_offset(((0 as i32)) as isize))) {
            return (0 as i32);
        }
        display_mask = _sde_crtc_get_displays_affected(crtc, state);
        if ((((display_mask) as u64)) != ((3 as u64))) {
            return (0 as i32);
        }
        panel_split_width = (({ let __a: i32 = ((((*((((&raw mut (*(crtc_state)).lm_bounds)) as *mut sde_rect)).wrapping_offset(((0 as i32)) as isize))).w) as i32); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u16);
        if (((((((*((*((((&raw mut (roi))) as *mut *const sde_rect)).wrapping_offset(((0 as i32)) as isize)))).x) as i32)).wrapping_add({ let __a: i32 = (((*((*((((&raw mut (roi))) as *mut *const sde_rect)).wrapping_offset(((0 as i32)) as isize)))).w) as i32); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }))) != (((panel_split_width) as i32))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]%s: roi x %d w %d split %d\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_check_rois_centered_and_symmetric\0".as_ptr()) as *const u8), (1574 as i32), (((&raw mut (*(sde_crtc)).name)) as *mut u8), (((*((*((((&raw mut (roi))) as *mut *const sde_rect)).wrapping_offset(((0 as i32)) as isize)))).x) as i32), (((*((*((((&raw mut (roi))) as *mut *const sde_rect)).wrapping_offset(((0 as i32)) as isize)))).w) as i32), ((panel_split_width) as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        return (0 as i32);
    }
    if (((*(sde_crtc)).num_mixers) < ((((2 as i32)) as u32))) {
        return (0 as i32);
    }
    (*((((&raw mut (roi))) as *mut *const sde_rect)).wrapping_offset(((0 as i32)) as isize)) = (((((((((&raw mut (*(crtc_state)).lm_roi)) as *mut sde_rect)).wrapping_offset(((0 as i32)) as isize))) as *mut sde_rect)) as *const sde_rect);
    (*((((&raw mut (roi))) as *mut *const sde_rect)).wrapping_offset(((1 as i32)) as isize)) = (((((((((&raw mut (*(crtc_state)).lm_roi)) as *mut sde_rect)).wrapping_offset(((1 as i32)) as isize))) as *mut sde_rect)) as *const sde_rect);
    if (((((sde_kms_rect_is_null((*((((&raw mut (roi))) as *mut *const sde_rect)).wrapping_offset(((0 as i32)) as isize)))) as i32)) != 0) || ((((sde_kms_rect_is_null((*((((&raw mut (roi))) as *mut *const sde_rect)).wrapping_offset(((1 as i32)) as isize)))) as i32)) != 0)) {
        return (0 as i32);
    }
    if (((((((((*((*((((&raw mut (roi))) as *mut *const sde_rect)).wrapping_offset(((0 as i32)) as isize)))).x) as i32)).wrapping_add((((*((*((((&raw mut (roi))) as *mut *const sde_rect)).wrapping_offset(((0 as i32)) as isize)))).w) as i32)))) != ((((*((*((((&raw mut (roi))) as *mut *const sde_rect)).wrapping_offset(((1 as i32)) as isize)))).x) as i32)))) || ((((((*((*((((&raw mut (roi))) as *mut *const sde_rect)).wrapping_offset(((0 as i32)) as isize)))).w) as i32)) != ((((*((*((((&raw mut (roi))) as *mut *const sde_rect)).wrapping_offset(((1 as i32)) as isize)))).w) as i32))))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]%s: rois not centered and symmetric: roi0 x %d w %d roi1 x %d w %d\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_check_rois_centered_and_symmetric\0".as_ptr()) as *const u8), (1600 as i32), (((&raw mut (*(sde_crtc)).name)) as *mut u8), (((*((*((((&raw mut (roi))) as *mut *const sde_rect)).wrapping_offset(((0 as i32)) as isize)))).x) as i32), (((*((*((((&raw mut (roi))) as *mut *const sde_rect)).wrapping_offset(((0 as i32)) as isize)))).w) as i32), (((*((*((((&raw mut (roi))) as *mut *const sde_rect)).wrapping_offset(((1 as i32)) as isize)))).x) as i32), (((*((*((((&raw mut (roi))) as *mut *const sde_rect)).wrapping_offset(((1 as i32)) as isize)))).w) as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1607
unsafe extern "C" fn _sde_crtc_check_planes_within_crtc_roi(mut crtc: *mut drm_crtc, mut state: *mut drm_crtc_state) -> i32 {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut crtc_state: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut crtc_roi: *const sde_rect = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_rect);
    let mut pstate: *const drm_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *const drm_plane_state);
    let mut plane: *mut drm_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane);
    if (((!(!(crtc).is_null()))) || ((!(!(state).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    crtc_state = { {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    crtc_roi = (((((&raw mut (*(crtc_state)).crtc_roi)) as *mut sde_rect)) as *const sde_rect);
    if sde_kms_rect_is_null(crtc_roi) {
        return (0 as i32);
    }
    {
        plane = { {
}
((((((((*((((&raw mut ((*((*((*(state)).state)).dev)).mode_config).plane_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_plane) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_plane = { {
}
(((((((((*(plane)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_plane) }; plane = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(plane)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*((*(state)).state)).dev)).mode_config).plane_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(((((*(state)).plane_mask) & (drm_plane_mask(((plane) as *const drm_plane))))) != 0)) {
            } else {
                if (!(!({ let __v: *const drm_plane_state = __drm_atomic_get_current_plane_state((((*(state)).state) as *const drm_atomic_commit), plane); pstate = __v; __v }).is_null())) {
                } else {
                    let mut plane_roi: sde_rect = core::mem::zeroed::<sde_rect>();
                    let mut intersection: sde_rect = core::mem::zeroed::<sde_rect>();
                    if IS_ERR_OR_NULL(((pstate) as *const core::ffi::c_void)) {
                        let mut rc: i32 = ((__kforge_ptr_err(((pstate) as *const core::ffi::c_void))) as i32);
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]%s: failed to get plane%d state, %d\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_check_planes_within_crtc_roi\0".as_ptr()) as *const u8), (1639 as i32), (((&raw mut (*(sde_crtc)).name)) as *mut u8), ((*(plane)).base).id, rc) };
                        return rc;
                    }
                    (plane_roi).x = (((*(pstate)).crtc_x) as u16);
                    (plane_roi).y = (((*(pstate)).crtc_y) as u16);
                    (plane_roi).w = (((*(pstate)).crtc_w) as u16);
                    (plane_roi).h = (((*(pstate)).crtc_h) as u16);
                    sde_kms_rect_intersect(crtc_roi, (((((&raw mut (plane_roi))) as *mut sde_rect)) as *const sde_rect), (((&raw mut (intersection))) as *mut sde_rect));
                    if (!(sde_kms_rect_is_equal((((&raw mut (plane_roi))) as *mut sde_rect), (((&raw mut (intersection))) as *mut sde_rect)))) {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]%s: plane%d crtc roi (%d,%d,%d,%d) outside crtc roi (%d,%d,%d,%d)\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_check_planes_within_crtc_roi\0".as_ptr()) as *const u8), (1655 as i32), (((&raw mut (*(sde_crtc)).name)) as *mut u8), ((*(plane)).base).id, (((plane_roi).x) as i32), (((plane_roi).y) as i32), (((plane_roi).w) as i32), (((plane_roi).h) as i32), (((*(crtc_roi)).x) as i32), (((*(crtc_roi)).y) as i32), (((*(crtc_roi)).w) as i32), (((*(crtc_roi)).h) as i32)) };
                        return ((7 as i32)).wrapping_neg();
                    }
                }
            }
        }
    }
    return (0 as i32);
}

// source line 1663
unsafe extern "C" fn _sde_crtc_check_rois(mut crtc: *mut drm_crtc, mut state: *mut drm_crtc_state) -> i32 {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut sde_crtc_state: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut mode_info: *mut msm_mode_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_mode_info);
    let mut crtc_width: u32 = 0 as u32;
    let mut crtc_height: u32 = 0 as u32;
    let mut mixer_width: u32 = 0 as u32;
    let mut mixer_height: u32 = 0 as u32;
    let mut adj_mode: *mut drm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_display_mode);
    let mut rc: i32 = 0 as i32;
    let mut lm_idx: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut num_mixers: i32 = 0 as i32;
    let mut conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut conn_state: *mut drm_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector_state);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut conn__1: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    '__lbl_end: {
        rc = (0 as i32);
        if (((!(!(crtc).is_null()))) || ((!(!(state).is_null())))) {
            return ((22 as i32)).wrapping_neg();
        }
        mode_info = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((928u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((928u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut msm_mode_info);
        if (!(!(mode_info).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
        sde_crtc_state = { {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
        adj_mode = (((&raw mut (*(state)).adjusted_mode)) as *mut drm_display_mode);
        sde_crtc_get_resolution(crtc, state, adj_mode, (((&raw mut (crtc_width))) as *mut u32), (((&raw mut (crtc_height))) as *mut u32));
        sde_crtc_get_mixer_resolution(crtc, state, adj_mode, (((&raw mut (mixer_width))) as *mut u32), (((&raw mut (mixer_height))) as *mut u32));
        num_mixers = sde_crtc_get_num_mixers(sde_crtc_state, sde_crtc);
        if (((((!((*(sde_crtc_state)).is_loopback_mode))) && ((num_mixers) != 0))) && (((((((mixer_width).wrapping_mul(((num_mixers) as u32)))) != (crtc_width))) || (((mixer_height) != (crtc_height)))))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]%s: invalid w/h crtc:%d,%d, mixer:%d,%d, num_mixers:%d\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_check_rois\0".as_ptr()) as *const u8), (1696 as i32), (((&raw mut (*(sde_crtc)).name)) as *mut u8), crtc_width, crtc_height, mixer_width, mixer_height, num_mixers) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        } else {
            if !((*(state)).state).is_null() {
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((*((*(state)).state)).num_connector))) { break '__kf_loop_1; }
                        if (!(((!(((*((*((*(state)).state)).connectors).wrapping_offset((i) as isize))).ptr).is_null()) && (({ { { { { let __v: *mut drm_connector = ((*((*((*(state)).state)).connectors).wrapping_offset((i) as isize))).ptr; conn = __v; __v }; conn }; { let __v: *mut drm_connector_state = ((*((*((*(state)).state)).connectors).wrapping_offset((i) as isize))).new_state; conn_state = __v; __v } }; conn_state }; (1 as i32) }) != 0)))) {
                        } else {
                            if ((((!(conn_state).is_null()) && ((((*(conn_state)).crtc) == (crtc))))) && ((((((((sde_connector_is_dualpipe_3d_merge_enabled(conn_state)) as i32)) != 0) && (({ let __a: u32 = crtc_width; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0))) || ((((((sde_connector_is_quadpipe_3d_merge_enabled(conn_state)) as i32)) != 0) && (({ let __a: u32 = crtc_width; let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0)))))) {
                                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]%s: invalid 3d-merge_w - mixer_w:%d, crtc_w:%d, num_mixers:%d\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_check_rois\0".as_ptr()) as *const u8), (1709 as i32), (((&raw mut (*(sde_crtc)).name)) as *mut u8), mixer_width, crtc_width, num_mixers) };
                                return ((22 as i32)).wrapping_neg();
                            }
                        }
                    }
                }
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(sde_crtc_state)).num_connectors))) { break '__kf_loop_2; }
                conn__1 = (*((((&raw mut (*(sde_crtc_state)).connectors)) as *mut *mut drm_connector)).wrapping_offset((i) as isize));
                if (((!(!(conn__1).is_null()))) || ((!(!((*(conn__1)).state).is_null())))) {
                    continue '__kf_loop_2;
                }
                rc = sde_connector_state_get_mode_info((*(conn__1)).state, mode_info);
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to get mode info\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_check_rois\0".as_ptr()) as *const u8), (1727 as i32)) };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                if (((((sde_connector_is_3d_merge_enabled((*(conn__1)).state)) as i32)) != 0) && (({ let __a: u32 = mixer_width; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0)) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]%s: invalid width w/ 3d-merge - mixer_w:%d, crtc_w:%d, num_mixers:%d\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_check_rois\0".as_ptr()) as *const u8), (1735 as i32), (((&raw mut (*(sde_crtc)).name)) as *mut u8), crtc_width, mixer_width, num_mixers) };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                if (!(((*(mode_info)).roi_caps).enabled)) {
                    continue '__kf_loop_2;
                }
                if ((((*(sde_crtc_state)).user_roi_list).num_rects) > (((*(mode_info)).roi_caps).num_roi)) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]roi count is exceeding limit, %d > %d\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_check_rois\0".as_ptr()) as *const u8), (1747 as i32), ((*(sde_crtc_state)).user_roi_list).num_rects, ((*(mode_info)).roi_caps).num_roi) };
                    rc = ((7 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                rc = _sde_crtc_set_crtc_roi(crtc, state);
                if (rc) != 0 {
                    break '__lbl_end;
                }
                rc = _sde_crtc_check_autorefresh(crtc, state);
                if (rc) != 0 {
                    break '__lbl_end;
                }
                {
                    lm_idx = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = lm_idx; let __nv = (__old).wrapping_add(1); lm_idx = __nv; __old }; }
                        if !(((((lm_idx) as u32)) < ((*(sde_crtc)).num_mixers))) { break '__kf_loop_3; }
                        rc = _sde_crtc_set_lm_roi(crtc, state, lm_idx);
                        if (rc) != 0 {
                            break '__lbl_end;
                        }
                    }
                }
                rc = _sde_crtc_check_rois_centered_and_symmetric(crtc, state);
                if (rc) != 0 {
                    break '__lbl_end;
                }
                rc = _sde_crtc_check_planes_within_crtc_roi(crtc, state);
                if (rc) != 0 {
                    break '__lbl_end;
                }
            }
        }
    } // label: end
    kfree(((mode_info) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 1779
unsafe extern "C" fn _sde_crtc_calc_gcd(mut a: u32, mut b: u32) -> u32 {
    if ((b) == ((0 as u32))) {
        return a;
    }
    return _sde_crtc_calc_gcd(b, { let __a: u32 = a; let __b: u32 = b; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b });
}

// source line 1787
unsafe extern "C" fn _sde_crtc_check_panel_stacking(mut crtc: *mut drm_crtc, mut state: *mut drm_crtc_state) -> i32 {
    let mut kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut sde_crtc_state: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut mode_info: msm_mode_info = core::mem::zeroed::<msm_mode_info>();
    let mut adj_mode: *mut drm_display_mode = (((&raw mut (*(state)).adjusted_mode)) as *mut drm_display_mode);
    let mut sub_mode: msm_sub_mode = core::mem::zeroed::<msm_sub_mode>();
    let mut gcd: u32 = (0 as u32);
    let mut num_of_active_lines: u32 = (0 as u32);
    let mut num_of_dummy_lines: u32 = (0 as u32);
    let mut rc: i32 = 0 as i32;
    kms = _sde_crtc_get_kms(crtc);
    if (((!(!(kms).is_null()))) || ((!(!((*(kms)).catalog).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid kms\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_check_panel_stacking\0".as_ptr()) as *const u8), (1801 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    sde_crtc_state = { {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    if (((*(sde_crtc_state)).num_connectors) != ((1 as i32))) {
        return (0 as i32);
    }
    if (!((*((*(kms)).catalog)).has_line_insertion)) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"no line insertion support mode change %d\n\0".as_ptr()) as *const u8), ((drm_crtc_state::__bf_get_mode_changed(((state) as *const drm_crtc_state))) as i32));
            } else {
                (0 as i32);
            }
        }
        return (0 as i32);
    }
    conn = (*((((&raw mut (*(sde_crtc_state)).connectors)) as *mut *mut drm_connector)).wrapping_offset(((0 as i32)) as isize));
    rc = sde_connector_get_mode_info(conn, ((adj_mode) as *const drm_display_mode), (((&raw mut (sub_mode))) as *mut msm_sub_mode), (((&raw mut (mode_info))) as *mut msm_mode_info));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to get mode info %d\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_check_panel_stacking\0".as_ptr()) as *const u8), (1819 as i32), rc) };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((mode_info).vpadding) != 0)) {
        ((*(sde_crtc_state)).line_insertion).padding_height = (mode_info).vpadding;
        return (0 as i32);
    }
    if (((mode_info).vpadding) < (((((*(state)).mode).vdisplay) as u32))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]padding height %d is less than vdisplay %d\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_check_panel_stacking\0".as_ptr()) as *const u8), (1830 as i32), (mode_info).vpadding, ((((*(state)).mode).vdisplay) as i32)) };
        return ((22 as i32)).wrapping_neg();
    } else {
        if (((mode_info).vpadding) == (((*(sde_crtc_state)).line_insertion).padding_height)) {
            return (0 as i32);
        }
    }
    gcd = _sde_crtc_calc_gcd((mode_info).vpadding, ((((*(state)).mode).vdisplay) as u32));
    if (!((gcd) != 0)) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]zero gcd found for padding height %d %d\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_check_panel_stacking\0".as_ptr()) as *const u8), (1839 as i32), (mode_info).vpadding, ((((*(state)).mode).vdisplay) as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    num_of_active_lines = ((((*(state)).mode).vdisplay) as u32);
    { let mut __base: u32 = gcd;
let mut __rem: u32 = (({ let __a: u64 = ((num_of_active_lines) as u64); let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
num_of_active_lines = (({ let __a: u64 = ((num_of_active_lines) as u64); let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
__rem };
    num_of_dummy_lines = (mode_info).vpadding;
    { let mut __base: u32 = gcd;
let mut __rem: u32 = (({ let __a: u64 = ((num_of_dummy_lines) as u64); let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
num_of_dummy_lines = (({ let __a: u64 = ((num_of_dummy_lines) as u64); let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
__rem };
    num_of_dummy_lines = ((num_of_dummy_lines).wrapping_sub(num_of_active_lines));
    if ((((num_of_active_lines) > ((((63 as i32)) as u32)))) || (((num_of_dummy_lines) > ((((15 as i32)) as u32))))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]unsupported panel stacking pattern %d:%d\0".as_ptr()) as *const u8), ((b"_sde_crtc_check_panel_stacking\0".as_ptr()) as *const u8), (1851 as i32), num_of_active_lines, num_of_dummy_lines) };
        return ((22 as i32)).wrapping_neg();
    }
    ((*(sde_crtc_state)).line_insertion).padding_active = num_of_active_lines;
    ((*(sde_crtc_state)).line_insertion).padding_dummy = num_of_dummy_lines;
    ((*(sde_crtc_state)).line_insertion).padding_height = (mode_info).vpadding;
    return (0 as i32);
}

// source line 1862
unsafe extern "C" fn _sde_crtc_program_lm_output_roi(mut crtc: *mut drm_crtc) {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut lm_roi: *const sde_rect = (core::ptr::null_mut::<core::ffi::c_void>() as *const sde_rect);
    let mut hw_lm: *mut sde_hw_mixer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_mixer);
    let mut right_mixer: bool = ((0 as i32)) != 0;
    let mut lm_updated: bool = ((0 as i32)) != 0;
    let mut lm_idx: i32 = 0 as i32;
    if (!(!(crtc).is_null())) {
        return;
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    cstate = { {
}
((((((((*(crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    {
        lm_idx = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = lm_idx; let __nv = (__old).wrapping_add(1); lm_idx = __nv; __old }; }
            if !(((((lm_idx) as u32)) < ((*(sde_crtc)).num_mixers))) { break '__kf_loop_1; }
            let mut cfg: sde_hw_mixer_cfg = core::mem::zeroed::<sde_hw_mixer_cfg>();
            lm_roi = (((((((((&raw mut (*(cstate)).lm_roi)) as *mut sde_rect)).wrapping_offset((lm_idx) as isize))) as *mut sde_rect)) as *const sde_rect);
            hw_lm = ((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((lm_idx) as isize))).hw_lm;
            if (!((*(sde_crtc)).mixers_swapped)) {
                right_mixer = ({ let __a: i32 = lm_idx; let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) != 0;
            }
            if (((((((((((*(lm_roi)).w) as u32)) != (((*(hw_lm)).cfg).out_width))) || ((((((*(lm_roi)).h) as u32)) != (((*(hw_lm)).cfg).out_height))))) || (((((right_mixer) as i32)) != (((((*(hw_lm)).cfg).right_mixer) as i32)))))) || (((((*(cstate)).in_loopback_transition) as i32)) != 0)) {
                ((*(hw_lm)).cfg).out_width = (((*(lm_roi)).w) as u32);
                ((*(hw_lm)).cfg).out_height = (((*(lm_roi)).h) as u32);
                ((*(hw_lm)).cfg).right_mixer = right_mixer;
                (cfg).out_width = (((*(lm_roi)).w) as u32);
                (cfg).out_height = (((*(lm_roi)).h) as u32);
                (cfg).right_mixer = right_mixer;
                (cfg).flags = (0 as i32);
                if (((*(hw_lm)).ops).setup_mixer_out).is_some() {
                    ((((*(hw_lm)).ops).setup_mixer_out).unwrap_unchecked())(hw_lm, (((&raw mut (cfg))) as *mut sde_hw_mixer_cfg));
                }
                lm_updated = ((1 as i32)) != 0;
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_crtc_program_lm_output_roi\0".as_ptr()) as *const u8), (1905 as i32), ((-1i128) as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), lm_idx, (((*(lm_roi)).x) as i32), (((*(lm_roi)).y) as i32), (((*(lm_roi)).w) as i32), (((*(lm_roi)).h) as i32), ((right_mixer) as i32), ((lm_updated) as i32), (3235823343 as u32));
        }
    }
    if lm_updated {
        sde_cp_crtc_res_change(crtc);
    }
}

// source line 1919
unsafe extern "C" fn crtc_cmp(mut a: *const core::ffi::c_void, mut b: *const core::ffi::c_void) -> i32 {
    let mut mixer_a: *mut sde_crtc_mixer = ((a) as *mut sde_crtc_mixer);
    let mut mixer_b: *mut sde_crtc_mixer = ((b) as *mut sde_crtc_mixer);
    let mut rc: i32 = (0 as i32);
    if (((!(!(mixer_a).is_null()))) || ((!(!(mixer_b).is_null())))) {
        return rc;
    }
    return (((((*((*(mixer_a)).hw_lm)).idx).wrapping_sub((*((*(mixer_b)).hw_lm)).idx))) as i32);
}

// source line 1931
unsafe extern "C" fn pstate_cmp(mut a: *const core::ffi::c_void, mut b: *const core::ffi::c_void) -> i32 {
    let mut pa: *mut plane_state = ((a) as *mut plane_state);
    let mut pb: *mut plane_state = ((b) as *mut plane_state);
    let mut rc: i32 = (0 as i32);
    let mut pa_zpos: i32 = 0 as i32;
    let mut pb_zpos: i32 = 0 as i32;
    let mut pa_layout: u32 = 0 as u32;
    let mut pb_layout: u32 = 0 as u32;
    if (((((!(!(pa).is_null()))) || ((!(!((*(pa)).sde_pstate).is_null()))))) || ((((!(!(pb).is_null()))) || ((!(!((*(pb)).sde_pstate).is_null())))))) {
        return rc;
    }
    pa_zpos = (((if ((!((*(pa)).sde_pstate).is_null()) && (true)) { ((*((((&raw mut (*((*(pa)).sde_pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((17 as i32)) as isize))).value } else { (0 as u64) })) as i32);
    pb_zpos = (((if ((!((*(pb)).sde_pstate).is_null()) && (true)) { ((*((((&raw mut (*((*(pb)).sde_pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((17 as i32)) as isize))).value } else { (0 as u64) })) as i32);
    pa_layout = (*((*(pa)).sde_pstate)).layout;
    pb_layout = (*((*(pb)).sde_pstate)).layout;
    if ((pa_zpos) != (pb_zpos)) {
        rc = ((pa_zpos).wrapping_sub(pb_zpos));
    } else {
        if ((pa_layout) != (pb_layout)) {
            rc = ((((pa_layout).wrapping_sub(pb_layout))) as i32);
        } else {
            rc = (((*((*(pa)).drm_pstate)).crtc_x).wrapping_sub((*((*(pb)).drm_pstate)).crtc_x));
        }
    }
    return rc;
}

// source line 1964
unsafe extern "C" fn _sde_crtc_validate_src_split_order(mut crtc: *mut drm_crtc, mut pstates: *mut plane_state, mut cnt: i32) -> i32 {
    let mut prv_pstate: *mut plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut plane_state);
    let mut cur_pstate: *mut plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut plane_state);
    let mut prev_layout: u32 = 0 as u32;
    let mut cur_layout: u32 = 0 as u32;
    let mut left_rect: sde_rect = core::mem::zeroed::<sde_rect>();
    let mut right_rect: sde_rect = core::mem::zeroed::<sde_rect>();
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut left_pid: i32 = 0 as i32;
    let mut right_pid: i32 = 0 as i32;
    let mut stage: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    sde_kms = _sde_crtc_get_kms(crtc);
    if (((!(!(sde_kms).is_null()))) || ((!(!((*(sde_kms)).catalog).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid parameters\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_validate_src_split_order\0".as_ptr()) as *const u8), (1977 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (1 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (cnt))) { break '__kf_loop_1; }
            prv_pstate = ((((pstates).wrapping_offset((((i).wrapping_sub((1 as i32)))) as isize))) as *mut plane_state);
            cur_pstate = ((((pstates).wrapping_offset((i) as isize))) as *mut plane_state);
            prev_layout = (*((*(prv_pstate)).sde_pstate)).layout;
            cur_layout = (*((*(cur_pstate)).sde_pstate)).layout;
            if (((((((((*(prv_pstate)).stage) != ((*(cur_pstate)).stage))) || (((prev_layout) != (cur_layout))))) || ((((sde_plane_is_cac_enabled((*(prv_pstate)).sde_pstate)) as i32)) != 0))) || ((((sde_plane_is_cac_enabled((*(cur_pstate)).sde_pstate)) as i32)) != 0)) {
                continue '__kf_loop_1;
            }
            stage = (*(cur_pstate)).stage;
            left_pid = ((((*(((*((*(prv_pstate)).sde_pstate)).base).plane)).base).id) as i32);
            {
                (*((((&raw mut (left_rect))) as *mut sde_rect))).x = (((*((*(prv_pstate)).drm_pstate)).crtc_x) as u16);
                (*((((&raw mut (left_rect))) as *mut sde_rect))).y = (((*((*(prv_pstate)).drm_pstate)).crtc_y) as u16);
                (*((((&raw mut (left_rect))) as *mut sde_rect))).w = (((*((*(prv_pstate)).drm_pstate)).crtc_w) as u16);
                (*((((&raw mut (left_rect))) as *mut sde_rect))).h = (((*((*(prv_pstate)).drm_pstate)).crtc_h) as u16);
            }
            right_pid = ((((*(((*((*(cur_pstate)).sde_pstate)).base).plane)).base).id) as i32);
            {
                (*((((&raw mut (right_rect))) as *mut sde_rect))).x = (((*((*(cur_pstate)).drm_pstate)).crtc_x) as u16);
                (*((((&raw mut (right_rect))) as *mut sde_rect))).y = (((*((*(cur_pstate)).drm_pstate)).crtc_y) as u16);
                (*((((&raw mut (right_rect))) as *mut sde_rect))).w = (((*((*(cur_pstate)).drm_pstate)).crtc_w) as u16);
                (*((((&raw mut (right_rect))) as *mut sde_rect))).h = (((*((*(cur_pstate)).drm_pstate)).crtc_h) as u16);
            }
            if (((((right_rect).x) as i32)) < ((((left_rect).x) as i32))) {
                {
                    let mut __tmp: i32 = left_pid;
                    left_pid = right_pid;
                    right_pid = __tmp;
                }
                {
                    let mut __tmp: sde_rect = left_rect;
                    left_rect = right_rect;
                    right_rect = __tmp;
                }
                {
                    let mut __tmp: *mut plane_state = prv_pstate;
                    prv_pstate = cur_pstate;
                    cur_pstate = __tmp;
                }
            }
            if ((((right_pid) < (left_pid))) && ((!(((*((*(sde_kms)).catalog)).pipe_order_type) != 0)))) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid src split cfg, stage:%d left:%d right:%d\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_validate_src_split_order\0".as_ptr()) as *const u8), (2024 as i32), stage, left_pid, right_pid) };
                return ((22 as i32)).wrapping_neg();
            } else {
                if (((((right_rect).x) as i32)) != ((((((left_rect).x) as i32)).wrapping_add((((left_rect).w) as i32))))) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid coordinates, stage:%d l:%d-%d r:%d-%d\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_validate_src_split_order\0".as_ptr()) as *const u8), (2030 as i32), stage, (((left_rect).x) as i32), (((left_rect).w) as i32), (((right_rect).x) as i32), (((right_rect).w) as i32)) };
                    return ((22 as i32)).wrapping_neg();
                } else {
                    if (((((((left_rect).y) as i32)) != ((((right_rect).y) as i32)))) || ((((((left_rect).h) as i32)) != ((((right_rect).h) as i32))))) {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]stage:%d invalid yoff/ht: l_yxh:%dx%d r_yxh:%dx%d\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_validate_src_split_order\0".as_ptr()) as *const u8), (2037 as i32), stage, (((left_rect).y) as i32), (((left_rect).h) as i32), (((right_rect).y) as i32), (((right_rect).h) as i32)) };
                        return ((22 as i32)).wrapping_neg();
                    }
                }
            }
        }
    }
    return rc;
}

// source line 2045
unsafe extern "C" fn _sde_crtc_set_src_split_order(mut crtc: *mut drm_crtc, mut pstates: *mut plane_state, mut cnt: i32) {
    let mut prv_pstate: *mut plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut plane_state);
    let mut cur_pstate: *mut plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut plane_state);
    let mut nxt_pstate: *mut plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut plane_state);
    let mut prev_layout: u32 = 0 as u32;
    let mut cur_layout: u32 = 0 as u32;
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut left_rect: sde_rect = core::mem::zeroed::<sde_rect>();
    let mut right_rect: sde_rect = core::mem::zeroed::<sde_rect>();
    let mut plane: *mut drm_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane);
    let mut sde_crtc: *mut sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    let mut cur_sde_pstate: *mut sde_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane_state);
    let mut stage_cfg: *mut sde_hw_stage_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_stage_cfg);
    let mut left_pid: i32 = 0 as i32;
    let mut right_pid: i32 = 0 as i32;
    let mut stage: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut layout_idx: u32 = 0 as u32;
    let mut cac_mode: u32 = 0 as u32;
    sde_kms = _sde_crtc_get_kms(crtc);
    if (((!(!(sde_kms).is_null()))) || ((!(!((*(sde_kms)).catalog).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid parameters\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_set_src_split_order\0".as_ptr()) as *const u8), (2061 as i32)) };
        return;
    }
    if (!(((*((*(sde_kms)).catalog)).pipe_order_type) != 0)) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (cnt))) { break '__kf_loop_1; }
            prv_pstate = (if ((i) > ((0 as i32))) { ((((pstates).wrapping_offset((((i).wrapping_sub((1 as i32)))) as isize))) as *mut plane_state) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut plane_state) });
            cur_pstate = ((((pstates).wrapping_offset((i) as isize))) as *mut plane_state);
            nxt_pstate = (if ((((i).wrapping_add((1 as i32)))) < (cnt)) { ((((pstates).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))) as *mut plane_state) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut plane_state) });
            prev_layout = (if !(prv_pstate).is_null() { (*((*(prv_pstate)).sde_pstate)).layout } else { (0 as u32) });
            cur_layout = (*((*(cur_pstate)).sde_pstate)).layout;
            if (((((!(!(prv_pstate).is_null()))) || ((((*(prv_pstate)).stage) != ((*(cur_pstate)).stage))))) || (((prev_layout) != (cur_layout)))) {
                if (((((!(!(nxt_pstate).is_null()))) || ((((*(nxt_pstate)).stage) != ((*(cur_pstate)).stage))))) || ((((*((*(nxt_pstate)).sde_pstate)).layout) != ((*((*(cur_pstate)).sde_pstate)).layout)))) {
                    mutex_lock((((&raw mut ((*(sde_crtc)).property_info).property_lock)) as *mut mutex));
                    (*((*(cur_pstate)).sde_pstate)).pipe_order_flags = (0 as u32);
                    mutex_unlock((((&raw mut ((*(sde_crtc)).property_info).property_lock)) as *mut mutex));
                }
                continue '__kf_loop_1;
            }
            stage = (*(cur_pstate)).stage;
            left_pid = ((((*(((*((*(prv_pstate)).sde_pstate)).base).plane)).base).id) as i32);
            {
                (*((((&raw mut (left_rect))) as *mut sde_rect))).x = (((*((*(prv_pstate)).drm_pstate)).crtc_x) as u16);
                (*((((&raw mut (left_rect))) as *mut sde_rect))).y = (((*((*(prv_pstate)).drm_pstate)).crtc_y) as u16);
                (*((((&raw mut (left_rect))) as *mut sde_rect))).w = (((*((*(prv_pstate)).drm_pstate)).crtc_w) as u16);
                (*((((&raw mut (left_rect))) as *mut sde_rect))).h = (((*((*(prv_pstate)).drm_pstate)).crtc_h) as u16);
            }
            right_pid = ((((*(((*((*(cur_pstate)).sde_pstate)).base).plane)).base).id) as i32);
            {
                (*((((&raw mut (right_rect))) as *mut sde_rect))).x = (((*((*(cur_pstate)).drm_pstate)).crtc_x) as u16);
                (*((((&raw mut (right_rect))) as *mut sde_rect))).y = (((*((*(cur_pstate)).drm_pstate)).crtc_y) as u16);
                (*((((&raw mut (right_rect))) as *mut sde_rect))).w = (((*((*(cur_pstate)).drm_pstate)).crtc_w) as u16);
                (*((((&raw mut (right_rect))) as *mut sde_rect))).h = (((*((*(cur_pstate)).drm_pstate)).crtc_h) as u16);
            }
            if (((((right_rect).x) as i32)) < ((((left_rect).x) as i32))) {
                {
                    let mut __tmp: i32 = left_pid;
                    left_pid = right_pid;
                    right_pid = __tmp;
                }
                {
                    let mut __tmp: sde_rect = left_rect;
                    left_rect = right_rect;
                    right_rect = __tmp;
                }
                {
                    let mut __tmp: *mut plane_state = prv_pstate;
                    prv_pstate = cur_pstate;
                    cur_pstate = __tmp;
                }
            }
            mutex_lock((((&raw mut ((*(sde_crtc)).property_info).property_lock)) as *mut mutex));
            (*((*(cur_pstate)).sde_pstate)).pipe_order_flags = (((64 as i32)) as u32);
            (*((*(prv_pstate)).sde_pstate)).pipe_order_flags = (0 as u32);
            mutex_unlock((((&raw mut ((*(sde_crtc)).property_info).property_lock)) as *mut mutex));
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (cnt))) { break '__kf_loop_2; }
            cur_pstate = ((((pstates).wrapping_offset((i) as isize))) as *mut plane_state);
            cur_sde_pstate = (*(cur_pstate)).sde_pstate;
            plane = (*((*(cur_pstate)).drm_pstate)).plane;
            cac_mode = (((if ((!(cur_sde_pstate).is_null()) && (true)) { ((*((((&raw mut (*(cur_sde_pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((45 as i32)) as isize))).value } else { (0 as u64) })) as u32);
            sde_plane_setup_src_split_order(plane, (*(cur_sde_pstate)).multirect_index, ((*(cur_sde_pstate)).pipe_order_flags) != 0);
            layout_idx = (((if (((*(cur_sde_pstate)).layout) <= ((((1 as i32)) as u32))) { (0 as i32) } else { (1 as i32) })) as u32);
            if ((((cac_mode) == ((((4 as i32)) as u32)))) || (((cac_mode) == ((((8 as i32)) as u32))))) {
                layout_idx = (*(cur_sde_pstate)).layout;
            }
            if ((layout_idx) >= ((((4 as i32)) as u32))) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]layout_idx: %d is more than max layouts per crtc\0".as_ptr()) as *const u8), ((b"_sde_crtc_set_src_split_order\0".as_ptr()) as *const u8), (2135 as i32), layout_idx) };
                continue '__kf_loop_2;
            }
            stage_cfg = (((((((&raw mut (*(sde_crtc)).stage_cfg)) as *mut sde_hw_stage_cfg)).wrapping_offset((layout_idx) as isize))) as *mut sde_hw_stage_cfg);
            stage = (((*(cur_sde_pstate)).stage) as i32);
            if ((((((*(cur_sde_pstate)).pipe_order_flags) & ((((64 as i32)) as u32)))) != 0) && (((stage) < ((12 as i32))))) {
                {
                    j = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < ((2 as i32)))) { break '__kf_loop_3; }
                        if (((((*((((((((&raw mut (*(stage_cfg)).stage)) as *mut [u32; 2])).wrapping_offset((stage) as isize))) as *mut u32)).wrapping_offset((j) as isize))) == (sde_plane_pipe(plane)))) && ((((*((((((((&raw mut (*(stage_cfg)).multirect_index)) as *mut [u32; 2])).wrapping_offset((stage) as isize))) as *mut u32)).wrapping_offset((j) as isize))) == ((*(cur_sde_pstate)).multirect_index)))) {
                            sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_crtc_set_src_split_order\0".as_ptr()) as *const u8), (2149 as i32), ((-1i128) as i32), (if !(plane).is_null() { ((*(plane)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), sde_plane_pipe(plane), layout_idx, stage, j, (*(cur_sde_pstate)).multirect_index, (3235823343 as u32));
                            (*((((((((&raw mut (*(stage_cfg)).layout)) as *mut [u32; 2])).wrapping_offset((stage) as isize))) as *mut u32)).wrapping_offset((j) as isize)) = (((1 as i32)) as u32);
                            break '__kf_loop_3;
                        }
                    }
                }
            }
        }
    }
}

// source line 2159
unsafe extern "C" fn _sde_crtc_setup_blend_cfg_by_stage(mut mixer: *mut sde_crtc_mixer, mut num_mixers: i32, mut pstates: *mut plane_state, mut cnt: i32) {
    let mut i: i32 = 0 as i32;
    let mut lm_idx: i32 = 0 as i32;
    let mut format: *mut sde_format = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_format);
    let mut blend_stage: [bool; 12] = { let mut __init: [bool; 12] = core::mem::zeroed();
__init[0] = ((0 as i32)) != 0;
__init };
    let mut blend_type: u32 = 0 as u32;
    let mut cac_mode: u32 = 0 as u32;
    let mut pref_lm: u32 = 0 as u32;
    let mut hw_idx: u32 = 0 as u32;
    let mut crtc_mixer: *mut sde_crtc_mixer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_mixer);
    {
        i = ((cnt).wrapping_sub((1 as i32)));
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
            if !(((i) >= ((0 as i32)))) { break '__kf_loop_1; }
            blend_type = (((if ((!(((*(pstates).wrapping_offset((i) as isize))).sde_pstate).is_null()) && (true)) { ((*((((&raw mut (*(((*(pstates).wrapping_offset((i) as isize))).sde_pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((39 as i32)) as isize))).value } else { (0 as u64) })) as u32);
            cac_mode = (((if ((!(((*(pstates).wrapping_offset((i) as isize))).sde_pstate).is_null()) && (true)) { ((*((((&raw mut (*(((*(pstates).wrapping_offset((i) as isize))).sde_pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((45 as i32)) as isize))).value } else { (0 as u64) })) as u32);
            pref_lm = (((if !(((*(pstates).wrapping_offset((i) as isize))).sde_pstate).is_null() { (*(((*(pstates).wrapping_offset((i) as isize))).sde_pstate)).pref_lm } else { (255 as i32) })) as u32);
            if ((((((cac_mode) == ((0 as u32)))) && (((((*((((&raw mut (blend_stage))) as *mut bool)).wrapping_offset(((*(((*(pstates).wrapping_offset((i) as isize))).sde_pstate)).stage) as isize))) as i32)) != 0))) || (((blend_type) == ((((5 as i32)) as u32))))) {
                continue '__kf_loop_1;
            }
            {
                lm_idx = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = lm_idx; let __nv = (__old).wrapping_add(1); lm_idx = __nv; __old }; }
                    if !(((lm_idx) < (num_mixers))) { break '__kf_loop_2; }
                    format = { {
}
(((((((msm_framebuffer_format(((*(((*(pstates).wrapping_offset((i) as isize))).sde_pstate)).base).fb)) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_format) };
                    if (!(!(format).is_null())) {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid format\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_setup_blend_cfg_by_stage\0".as_ptr()) as *const u8), (2183 as i32)) };
                        return;
                    }
                    crtc_mixer = (mixer).wrapping_offset((lm_idx) as isize);
                    hw_idx = (((*((*(crtc_mixer)).hw_lm)).idx).wrapping_sub((((1 as i32)) as u32)));
                    if ((((((cac_mode) != ((0 as u32)))) && (((pref_lm) != ((((255 as i32)) as u32)))))) && (((pref_lm) != (hw_idx)))) {
                        continue '__kf_loop_2;
                    }
                    _sde_crtc_setup_blend_cfg((mixer).wrapping_offset((lm_idx) as isize), ((*(pstates).wrapping_offset((i) as isize))).sde_pstate, format);
                    (*((((&raw mut (blend_stage))) as *mut bool)).wrapping_offset(((*(((*(pstates).wrapping_offset((i) as isize))).sde_pstate)).stage) as isize)) = ((1 as i32)) != 0;
                }
            }
        }
    }
}

// source line 2199
unsafe extern "C" fn _sde_crtc_blend_setup_mixer(mut crtc: *mut drm_crtc, mut old_state: *mut drm_crtc_state, mut sde_crtc: *mut sde_crtc, mut mixer: *mut sde_crtc_mixer) {
    let mut plane: *mut drm_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane);
    let mut fb: *mut drm_framebuffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_framebuffer);
    let mut state: *mut drm_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane_state);
    let mut cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut pstate: *mut sde_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane_state);
    let mut pstates: *mut plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut plane_state);
    let mut format: *mut sde_format = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_format);
    let mut ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    let mut lm: *mut sde_hw_mixer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_mixer);
    let mut stage_cfg: *mut sde_hw_stage_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_stage_cfg);
    let mut plane_crtc_roi: sde_rect = core::mem::zeroed::<sde_rect>();
    let mut stage_idx: u32 = 0 as u32;
    let mut lm_idx: u32 = 0 as u32;
    let mut layout_idx: u32 = 0 as u32;
    let mut zpos_cnt: [[i32; 13]; 4] = core::mem::zeroed::<[[i32; 13]; 4]>();
    let mut i: i32 = 0 as i32;
    let mut mode: i32 = 0 as i32;
    let mut cnt: i32 = 0 as i32;
    let mut bg_alpha_enable: bool = false;
    let mut blend_type: u32 = 0 as u32;
    let mut cac_mode: u32 = 0 as u32;
    let mut skip_blend_plane: sde_cp_crtc_skip_blend_plane = core::mem::zeroed::<sde_cp_crtc_skip_blend_plane>();
    let mut active_fetch_pipes: [u64; 1] = core::mem::zeroed::<[u64; 1]>();
    let mut active_pipes: [u64; 1] = core::mem::zeroed::<[u64; 1]>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        pstate = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane_state);
        pstates = (core::ptr::null_mut::<core::ffi::c_void>() as *mut plane_state);
        cnt = (0 as i32);
        bg_alpha_enable = ((0 as i32)) != 0;
        if (((((!(!(sde_crtc).is_null()))) || ((!(!((*(crtc)).state).is_null()))))) || ((!(!(mixer).is_null())))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid sde_crtc or mixer\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_blend_setup_mixer\0".as_ptr()) as *const u8), (2224 as i32)) };
            return;
        }
        ctl = (*(mixer)).hw_ctl;
        lm = (*(mixer)).hw_lm;
        cstate = { {
}
((((((((*(crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
        pstates = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof((((48 as i32)) as u64), (24u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof((((48 as i32)) as u64), (24u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut plane_state);
        if (!(!(pstates).is_null())) {
            return;
        }
        memset((((((&raw mut (active_fetch_pipes))) as *mut u64)) as *mut core::ffi::c_void), (0 as i32), (8u64));
        memset((((((&raw mut (active_pipes))) as *mut u64)) as *mut core::ffi::c_void), (0 as i32), (8u64));
        memset((((((&raw mut (zpos_cnt))) as *mut [i32; 13])) as *mut core::ffi::c_void), (0 as i32), (208u64));
        {
            plane = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).plane_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_plane) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_plane = { {
}
(((((((((*(plane)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_plane) }; plane = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(plane)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).plane_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if (!(((((*((*(crtc)).state)).plane_mask) & (drm_plane_mask(((plane) as *const drm_plane))))) != 0)) {
                } else {
                    state = (*(plane)).state;
                    if (!(!(state).is_null())) {
                        continue '__kf_loop_1;
                    }
                    (plane_crtc_roi).x = (((*(state)).crtc_x) as u16);
                    (plane_crtc_roi).y = (((*(state)).crtc_y) as u16);
                    (plane_crtc_roi).w = (((*(state)).crtc_w) as u16);
                    (plane_crtc_roi).h = (((*(state)).crtc_h) as u16);
                    pstate = { {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) };
                    fb = (*(state)).fb;
                    mode = (((if ((!(pstate).is_null()) && (true)) { ((*((((&raw mut (*(pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((41 as i32)) as isize))).value } else { (0 as u64) })) as i32);
                    set_bit(((sde_plane_pipe(plane)) as i64), (((((&raw mut (active_fetch_pipes))) as *mut u64)) as *mut u64));
                    cac_mode = (((if ((!(pstate).is_null()) && (true)) { ((*((((&raw mut (*(pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((45 as i32)) as isize))).value } else { (0 as u64) })) as u32);
                    if ((cac_mode) != ((((1 as i32)) as u32))) {
                        set_bit(((sde_plane_pipe(plane)) as i64), (((((&raw mut (active_pipes))) as *mut u64)) as *mut u64));
                    }
                    sde_plane_ctl_flush(plane, ctl, ((1 as i32)) != 0);
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"crtc %d stage:%d - plane %d sspp %d fb %d\n\0".as_ptr()) as *const u8), ((*(crtc)).base).id, (*(pstate)).stage, ((*(plane)).base).id, ((sde_plane_pipe(plane)).wrapping_sub((((1 as i32)) as u32))), (if !((*(state)).fb).is_null() { ((*((*(state)).fb)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
                        } else {
                            (0 as i32);
                        }
                    }
                    format = { {
}
(((((((msm_framebuffer_format(((*(pstate)).base).fb)) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_format) };
                    if (!(!(format).is_null())) {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid format\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_blend_setup_mixer\0".as_ptr()) as *const u8), (2273 as i32)) };
                        break '__lbl_end;
                    }
                    blend_type = (((if ((!(pstate).is_null()) && (true)) { ((*((((&raw mut (*(pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((39 as i32)) as isize))).value } else { (0 as u64) })) as u32);
                    if ((blend_type) == ((((5 as i32)) as u32))) {
                        (skip_blend_plane).valid_plane = ((1 as i32)) != 0;
                        (skip_blend_plane).plane = sde_plane_pipe(plane);
                        (skip_blend_plane).height = (((plane_crtc_roi).h) as u32);
                        (skip_blend_plane).width = (((plane_crtc_roi).w) as u32);
                        (skip_blend_plane).is_virtual = is_sde_plane_virtual(plane);
                        sde_cp_set_skip_blend_plane_info(crtc, (((&raw mut (skip_blend_plane))) as *mut sde_cp_crtc_skip_blend_plane));
                        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_crtc_blend_setup_mixer\0".as_ptr()) as *const u8), (2290 as i32), ((-1i128) as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(plane).is_null() { ((*(plane)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*(state)).src_x) >> (((16 as i32)) as u32)), (((*(state)).src_y) >> (((16 as i32)) as u32)), (((*(state)).src_w) >> (((16 as i32)) as u32)), (((*(state)).src_h) >> (((16 as i32)) as u32)), (*(state)).crtc_x, (*(state)).crtc_y, (*(state)).crtc_w, (*(state)).crtc_h, (*(pstate)).rotation, (3235823343 as u32));
                    }
                    if ((blend_type) != ((((5 as i32)) as u32))) {
                        if (((((*(pstate)).stage) == ((0 as u32)))) && (((((*(format)).alpha_enable) as i32)) != 0)) {
                            bg_alpha_enable = ((1 as i32)) != 0;
                        }
                        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_crtc_blend_setup_mixer\0".as_ptr()) as *const u8), (2304 as i32), ((-1i128) as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(plane).is_null() { ((*(plane)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !((*(state)).fb).is_null() { ((*((*(state)).fb)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*(state)).src_x) >> (((16 as i32)) as u32)), (((*(state)).src_y) >> (((16 as i32)) as u32)), (((*(state)).src_w) >> (((16 as i32)) as u32)), (((*(state)).src_h) >> (((16 as i32)) as u32)), (*(state)).crtc_x, (*(state)).crtc_y, (*(state)).crtc_w, (*(state)).crtc_h, (*(pstate)).rotation, mode, cac_mode, (3235823343 as u32));
                        if (((*(pstate)).layout) <= ((((1 as i32)) as u32))) {
                            layout_idx = (0 as u32);
                        } else {
                            layout_idx = (((1 as i32)) as u32);
                        }
                        if ((((cac_mode) == ((((8 as i32)) as u32)))) || (((cac_mode) == ((((4 as i32)) as u32))))) {
                            layout_idx = (*(pstate)).layout;
                        }
                        stage_cfg = (((((((&raw mut (*(sde_crtc)).stage_cfg)) as *mut sde_hw_stage_cfg)).wrapping_offset((layout_idx) as isize))) as *mut sde_hw_stage_cfg);
                        stage_idx = (({ let __lp = ((((((((((&raw mut (zpos_cnt))) as *mut [i32; 13])).wrapping_offset((layout_idx) as isize))) as *mut i32)).wrapping_offset(((*(pstate)).stage) as isize))) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as u32);
                        (*((((((((&raw mut (*(stage_cfg)).stage)) as *mut [u32; 2])).wrapping_offset(((*(pstate)).stage) as isize))) as *mut u32)).wrapping_offset((stage_idx) as isize)) = sde_plane_pipe(plane);
                        (*((((((((&raw mut (*(stage_cfg)).multirect_index)) as *mut [u32; 2])).wrapping_offset(((*(pstate)).stage) as isize))) as *mut u32)).wrapping_offset((stage_idx) as isize)) = (*(pstate)).multirect_index;
                        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_crtc_blend_setup_mixer\0".as_ptr()) as *const u8), (2336 as i32), ((-1i128) as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(plane).is_null() { ((*(plane)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), stage_idx, ((sde_plane_pipe(plane)).wrapping_sub((((1 as i32)) as u32))), (*(pstate)).stage, (*(pstate)).multirect_index, (*(pstate)).multirect_mode, ((*(format)).base).pixel_format, (if !(fb).is_null() { (*(fb)).modifier } else { (0 as u64) }), layout_idx, (3235823343 as u32));
                        {
                            lm_idx = (0 as u32);
                            let mut __kf_first_2: bool = true;
                            '__kf_loop_2: loop {
                                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = lm_idx; let __nv = (__old).wrapping_add(1); lm_idx = __nv; __old }; }
                                if !(((lm_idx) < ((*(sde_crtc)).num_mixers))) { break '__kf_loop_2; }
                                if (((((bg_alpha_enable) as i32)) != 0) && ((!(((*(format)).alpha_enable) != 0)))) {
                                    ((*(mixer).wrapping_offset((lm_idx) as isize))).mixer_op_mode = (0 as u32);
                                } else {
                                    { let __lp = ((&raw mut ((*(mixer).wrapping_offset((lm_idx) as isize))).mixer_op_mode)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << (((*(pstate)).stage) as u32))) as u32))); *__lp = __nv; __nv };
                                }
                            }
                        }
                    }
                    if ((((cnt) >= ((48 as i32)))) || (((cac_mode) == ((((1 as i32)) as u32))))) {
                        continue '__kf_loop_1;
                    }
                    ((*(pstates).wrapping_offset((cnt) as isize))).sde_pstate = pstate;
                    ((*(pstates).wrapping_offset((cnt) as isize))).drm_pstate = ((state) as *const drm_plane_state);
                    if ((blend_type) == ((((5 as i32)) as u32))) {
                        ((*(pstates).wrapping_offset((cnt) as isize))).stage = (255 as i32);
                    } else {
                        ((*(pstates).wrapping_offset((cnt) as isize))).stage = (((if ((!(((*(pstates).wrapping_offset((cnt) as isize))).sde_pstate).is_null()) && (true)) { ((*((((&raw mut (*(((*(pstates).wrapping_offset((cnt) as isize))).sde_pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((17 as i32)) as isize))).value } else { (0 as u64) })) as i32);
                    }
                    ((*(pstates).wrapping_offset((cnt) as isize))).pipe_id = sde_plane_pipe(plane);
                    { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old };
                }
            }
        }
        _sde_crtc_setup_blend_cfg_by_stage(mixer, (((*(sde_crtc)).num_mixers) as i32), pstates, cnt);
        if (((*(ctl)).ops).set_active_fetch_pipes).is_some() {
            ((((*(ctl)).ops).set_active_fetch_pipes).unwrap_unchecked())(ctl, (((&raw mut (active_fetch_pipes))) as *mut u64));
        }
        if (((*(ctl)).ops).set_active_pipes).is_some() {
            ((((*(ctl)).ops).set_active_pipes).unwrap_unchecked())(ctl, (((&raw mut (active_pipes))) as *mut u64));
        }
        sort(((pstates) as *mut core::ffi::c_void), ((cnt) as u64), (24u64), Some(pstate_cmp), (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, i32)>::None));
        _sde_crtc_set_src_split_order(crtc, pstates, cnt);
        if ((!(lm).is_null()) && ((((*(lm)).ops).setup_dim_layer).is_some())) {
            cstate = { {
}
((((((((*(crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(cstate)).dirty)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(cstate)).dirty)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(cstate)).dirty)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                {
                    i = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < ((*(cstate)).num_dim_layers))) { break '__kf_loop_3; }
                        _sde_crtc_setup_dim_layer_cfg(crtc, sde_crtc, mixer, (((((((&raw mut (*(cstate)).dim_layer)) as *mut sde_hw_dim_layer)).wrapping_offset((i) as isize))) as *mut sde_hw_dim_layer));
                    }
                }
                clear_bit((((1 as i32)) as i64), (((((&raw mut (*(cstate)).dirty)) as *mut u64)) as *mut u64));
            }
        }
    } // label: end
    kfree(((pstates) as *const core::ffi::c_void));
}

// source line 2389
unsafe extern "C" fn _sde_crtc_swap_mixers_for_right_partial_update(mut crtc: *mut drm_crtc) {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut drm_enc: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut is_right_only: bool = false;
    let mut encoder_in_dsc_merge: bool = ((0 as i32)) != 0;
    if (((!(!(crtc).is_null()))) || ((!(!((*(crtc)).state).is_null())))) {
        return;
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    cstate = { {
}
((((((((*(crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    if (((*(sde_crtc)).num_mixers) != ((((2 as i32)) as u32))) {
        return;
    }
    {
        drm_enc = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(drm_enc)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; drm_enc = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(drm_enc)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(((((*((*(crtc)).state)).encoder_mask) & (drm_encoder_mask(((drm_enc) as *const drm_encoder))))) != 0)) {
            } else {
                if sde_encoder_is_dsc_merge(drm_enc) {
                    encoder_in_dsc_merge = ((1 as i32)) != 0;
                    break '__kf_loop_1;
                }
            }
        }
    }
    if (!(encoder_in_dsc_merge)) {
        if (*(sde_crtc)).mixers_swapped {
            {
                let mut __tmp: sde_crtc_mixer = (*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset(((0 as i32)) as isize));
                (*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset(((1 as i32)) as isize));
                (*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset(((1 as i32)) as isize)) = __tmp;
            }
            (*(sde_crtc)).mixers_swapped = ((0 as i32)) != 0;
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_crtc_swap_mixers_for_right_partial_update\0".as_ptr()) as *const u8), (2431 as i32), ((-1i128) as i32), (13107 as i32), (3235823343 as u32));
        }
        return;
    }
    is_right_only = (((((sde_kms_rect_is_null((((((((((&raw mut (*(cstate)).lm_roi)) as *mut sde_rect)).wrapping_offset(((0 as i32)) as isize))) as *mut sde_rect)) as *const sde_rect))) as i32)) != 0) && ((!(sde_kms_rect_is_null((((((((((&raw mut (*(cstate)).lm_roi)) as *mut sde_rect)).wrapping_offset(((1 as i32)) as isize))) as *mut sde_rect)) as *const sde_rect))))));
    if (((((is_right_only) as i32)) != 0) && ((!((*(sde_crtc)).mixers_swapped)))) {
        {
            let mut __tmp: sde_crtc_mixer = (*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset(((0 as i32)) as isize));
            (*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset(((1 as i32)) as isize));
            (*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset(((1 as i32)) as isize)) = __tmp;
        }
        (*(sde_crtc)).mixers_swapped = ((1 as i32)) != 0;
    } else {
        if (((!(is_right_only))) && (((((*(sde_crtc)).mixers_swapped) as i32)) != 0)) {
            {
                let mut __tmp: sde_crtc_mixer = (*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset(((0 as i32)) as isize));
                (*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset(((1 as i32)) as isize));
                (*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset(((1 as i32)) as isize)) = __tmp;
            }
            (*(sde_crtc)).mixers_swapped = ((0 as i32)) != 0;
        }
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"%s: right_only %d swapped %d, mix0->lm%d, mix1->lm%d\n\0".as_ptr()) as *const u8), (((&raw mut (*(sde_crtc)).name)) as *mut u8), ((is_right_only) as i32), (((*(sde_crtc)).mixers_swapped) as i32), (((*(((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset(((0 as i32)) as isize))).hw_lm)).idx).wrapping_sub((((1 as i32)) as u32))), (((*(((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset(((1 as i32)) as isize))).hw_lm)).idx).wrapping_sub((((1 as i32)) as u32))));
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_crtc_swap_mixers_for_right_partial_update\0".as_ptr()) as *const u8), (2455 as i32), ((-1i128) as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((is_right_only) as i32), (((*(sde_crtc)).mixers_swapped) as i32), (((*(((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset(((0 as i32)) as isize))).hw_lm)).idx).wrapping_sub((((1 as i32)) as u32))), (((*(((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset(((1 as i32)) as isize))).hw_lm)).idx).wrapping_sub((((1 as i32)) as u32))), (3235823343 as u32));
}

// source line 2464
unsafe extern "C" fn _sde_crtc_blend_setup(mut crtc: *mut drm_crtc, mut old_state: *mut drm_crtc_state, mut add_planes: bool) {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut sde_crtc_state: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut mixer: *mut sde_crtc_mixer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_mixer);
    let mut ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    let mut lm: *mut sde_hw_mixer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_mixer);
    let mut cfg: sde_ctl_flush_cfg = { let mut __init: sde_ctl_flush_cfg = core::mem::zeroed();
__init.pending_flush_mask = (0 as u32);
__init };
    let mut active_lms: [u64; 1] = core::mem::zeroed::<[u64; 1]>();
    let mut i: i32 = 0 as i32;
    if (!(!(crtc).is_null())) {
        return;
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    sde_crtc_state = { {
}
((((((((*(crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    mixer = (((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer);
    memset((((((&raw mut (active_lms))) as *mut u64)) as *mut core::ffi::c_void), (0 as i32), (8u64));
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"%s\n\0".as_ptr()) as *const u8), (((&raw mut (*(sde_crtc)).name)) as *mut u8));
        } else {
            (0 as i32);
        }
    }
    if (((*(sde_crtc)).num_mixers) > ((((8 as i32)) as u32))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid number mixers: %d\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_blend_setup\0".as_ptr()) as *const u8), (2488 as i32), (*(sde_crtc)).num_mixers) };
        return;
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_crtc)).revalidate_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(sde_crtc)).revalidate_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(sde_crtc)).revalidate_mask)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        set_bit((((1 as i32)) as i64), (((((&raw mut (*(sde_crtc_state)).dirty)) as *mut u64)) as *mut u64));
        clear_bit((((1 as i32)) as i64), (((((&raw mut (*(sde_crtc)).revalidate_mask)) as *mut u64)) as *mut u64));
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_crtc)).num_mixers))) { break '__kf_loop_1; }
            if (!(!(((*(mixer).wrapping_offset((i) as isize))).hw_lm).is_null())) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid lm or ctl assigned to mixer\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_blend_setup\0".as_ptr()) as *const u8), (2499 as i32)) };
                return;
            }
            ((*(mixer).wrapping_offset((i) as isize))).mixer_op_mode = (0 as u32);
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_crtc_state)).dirty)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(sde_crtc_state)).dirty)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(sde_crtc_state)).dirty)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                lm = ((*(mixer).wrapping_offset((i) as isize))).hw_lm;
                if (((*(lm)).ops).clear_dim_layer).is_some() {
                    ((((*(lm)).ops).clear_dim_layer).unwrap_unchecked())(lm);
                }
            }
        }
    }
    _sde_crtc_swap_mixers_for_right_partial_update(crtc);
    memset((((((&raw mut (*(sde_crtc)).stage_cfg)) as *mut [sde_hw_stage_cfg; 4])) as *mut core::ffi::c_void), (0 as i32), (1152u64));
    if add_planes {
        _sde_crtc_blend_setup_mixer(crtc, old_state, sde_crtc, mixer);
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_crtc)).num_mixers))) { break '__kf_loop_2; }
            let mut lm_roi: *const sde_rect = (((((((((&raw mut (*(sde_crtc_state)).lm_roi)) as *mut sde_rect)).wrapping_offset((i) as isize))) as *mut sde_rect)) as *const sde_rect);
            let mut lm_layout: i32 = { let __a: i32 = i; let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
            ctl = ((*(mixer).wrapping_offset((i) as isize))).hw_ctl;
            lm = ((*(mixer).wrapping_offset((i) as isize))).hw_lm;
            if sde_kms_rect_is_null(lm_roi) {
                ((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).mixer_op_mode = (0 as u32);
            }
            if (((*(lm)).ops).setup_alpha_out).is_some() {
                ((((*(lm)).ops).setup_alpha_out).unwrap_unchecked())(lm, ((*(mixer).wrapping_offset((i) as isize))).mixer_op_mode);
            }
            ((((*(ctl)).ops).update_bitmask_mixer).unwrap_unchecked())(ctl, (*(((*(mixer).wrapping_offset((i) as isize))).hw_lm)).idx, ((1 as i32)) != 0);
            ((((*(ctl)).ops).get_pending_flush).unwrap_unchecked())(ctl, (((&raw mut (cfg))) as *mut sde_ctl_flush_cfg));
            set_bit((((*(lm)).idx) as i64), (((((&raw mut (active_lms))) as *mut u64)) as *mut u64));
            if (((*(ctl)).ops).set_active_lms).is_some() {
                ((((*(ctl)).ops).set_active_lms).unwrap_unchecked())(ctl, (((&raw mut (active_lms))) as *mut u64));
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"lm %d, op_mode 0x%X, ctl %d, flush mask 0x%x\n\0".as_ptr()) as *const u8), (((*(((*(mixer).wrapping_offset((i) as isize))).hw_lm)).idx).wrapping_sub((((1 as i32)) as u32))), ((*(mixer).wrapping_offset((i) as isize))).mixer_op_mode, (((*(ctl)).idx).wrapping_sub((1 as i32))), (cfg).pending_flush_mask);
                } else {
                    (0 as i32);
                }
            }
            if sde_kms_rect_is_null(lm_roi) {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"%s: lm%d leave ctl%d mask 0 since null roi\n\0".as_ptr()) as *const u8), (((&raw mut (*(sde_crtc)).name)) as *mut u8), (((*(lm)).idx).wrapping_sub((((1 as i32)) as u32))), (((*(ctl)).idx).wrapping_sub((1 as i32))));
                    } else {
                        (0 as i32);
                    }
                }
                if (((*(ctl)).ops).setup_blendstage).is_some() {
                    ((((*(ctl)).ops).setup_blendstage).unwrap_unchecked())(ctl, (*(((*(mixer).wrapping_offset((i) as isize))).hw_lm)).idx, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_stage_cfg), ((1 as i32)) != 0);
                }
                if (((*(lm)).ops).setup_blendstage).is_some() {
                    ((((*(lm)).ops).setup_blendstage).unwrap_unchecked())(lm, (*(((*(mixer).wrapping_offset((i) as isize))).hw_lm)).idx, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_stage_cfg), ((1 as i32)) != 0);
                }
            } else {
                if (((*(ctl)).ops).setup_blendstage).is_some() {
                    ((((*(ctl)).ops).setup_blendstage).unwrap_unchecked())(ctl, (*(((*(mixer).wrapping_offset((i) as isize))).hw_lm)).idx, (((((((&raw mut (*(sde_crtc)).stage_cfg)) as *mut sde_hw_stage_cfg)).wrapping_offset((lm_layout) as isize))) as *mut sde_hw_stage_cfg), ((0 as i32)) != 0);
                }
                if (((*(lm)).ops).setup_blendstage).is_some() {
                    ((((*(lm)).ops).setup_blendstage).unwrap_unchecked())(lm, (*(((*(mixer).wrapping_offset((i) as isize))).hw_lm)).idx, (((((((&raw mut (*(sde_crtc)).stage_cfg)) as *mut sde_hw_stage_cfg)).wrapping_offset((lm_layout) as isize))) as *mut sde_hw_stage_cfg), ((0 as i32)) != 0);
                }
            }
        }
    }
    _sde_crtc_program_lm_output_roi(crtc);
}

// source line 2573
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_crtc_find_plane_fb_modes(mut crtc: *mut drm_crtc, mut fb_ns: *mut u32, mut fb_sec: *mut u32, mut fb_sec_dir: *mut u32) -> i32 {
    let mut plane: *mut drm_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane);
    let mut sde_pstate: *mut sde_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane_state);
    let mut mode: u32 = (0 as u32);
    let mut rc: i32 = 0 as i32;
    if (!(!(crtc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid state\n\0".as_ptr()) as *const u8), ((b"sde_crtc_find_plane_fb_modes\0".as_ptr()) as *const u8), (2582 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    (*(fb_ns)) = (0 as u32);
    (*(fb_sec)) = (0 as u32);
    (*(fb_sec_dir)) = (0 as u32);
    {
        plane = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).plane_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_plane) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_plane = { {
}
(((((((((*(plane)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_plane) }; plane = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(plane)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).plane_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(((((*((*(crtc)).state)).plane_mask) & (drm_plane_mask(((plane) as *const drm_plane))))) != 0)) {
            } else {
                if (((((IS_ERR_OR_NULL(((plane) as *const core::ffi::c_void))) as i32)) != 0) || ((((IS_ERR_OR_NULL((((*(plane)).state) as *const core::ffi::c_void))) as i32)) != 0)) {
                    rc = ((__kforge_ptr_err(((plane) as *const core::ffi::c_void))) as i32);
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]crtc%d failed to get plane%d state%d\n\0".as_ptr()) as *const u8), ((b"sde_crtc_find_plane_fb_modes\0".as_ptr()) as *const u8), (2593 as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(plane).is_null() { ((*(plane)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), rc) };
                    return rc;
                }
                sde_pstate = { {
}
((((((((*(plane)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) };
                mode = (((if ((!(sde_pstate).is_null()) && (true)) { ((*((((&raw mut (*(sde_pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((41 as i32)) as isize))).value } else { (0 as u64) })) as u32);
                match ((mode) as i128) {
                    0 => '__kf_sw_2: {
                        { let __lp = (fb_ns) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        break '__kf_sw_2;
                    },
                    1 => '__kf_sw_2: {
                        { let __lp = (fb_sec) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        break '__kf_sw_2;
                    },
                    3 => '__kf_sw_2: {
                        { let __lp = (fb_sec_dir) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        break '__kf_sw_2;
                    },
                    2 => '__kf_sw_2: {
                        break '__kf_sw_2;
                    },
                    _ => '__kf_sw_2: {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Error: Plane[%d], fb_trans_mode:%d\0".as_ptr()) as *const u8), ((b"sde_crtc_find_plane_fb_modes\0".as_ptr()) as *const u8), (2614 as i32), (if !(plane).is_null() { ((*(plane)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), mode) };
                        return ((22 as i32)).wrapping_neg();
                    },
                }
            }
        }
    }
    return (0 as i32);
}

// source line 2621
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_crtc_state_find_plane_fb_modes(mut state: *mut drm_crtc_state, mut fb_ns: *mut u32, mut fb_sec: *mut u32, mut fb_sec_dir: *mut u32) -> i32 {
    let mut plane: *mut drm_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane);
    let mut pstate: *const drm_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *const drm_plane_state);
    let mut sde_pstate: *mut sde_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane_state);
    let mut mode: u32 = (0 as u32);
    let mut rc: i32 = 0 as i32;
    if (!(!(state).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid state\n\0".as_ptr()) as *const u8), ((b"sde_crtc_state_find_plane_fb_modes\0".as_ptr()) as *const u8), (2631 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    (*(fb_ns)) = (0 as u32);
    (*(fb_sec)) = (0 as u32);
    (*(fb_sec_dir)) = (0 as u32);
    {
        plane = { {
}
((((((((*((((&raw mut ((*((*((*(state)).state)).dev)).mode_config).plane_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_plane) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_plane = { {
}
(((((((((*(plane)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_plane) }; plane = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(plane)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*((*(state)).state)).dev)).mode_config).plane_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(((((*(state)).plane_mask) & (drm_plane_mask(((plane) as *const drm_plane))))) != 0)) {
            } else {
                if (!(!({ let __v: *const drm_plane_state = __drm_atomic_get_current_plane_state((((*(state)).state) as *const drm_atomic_commit), plane); pstate = __v; __v }).is_null())) {
                } else {
                    if IS_ERR_OR_NULL(((pstate) as *const core::ffi::c_void)) {
                        rc = ((__kforge_ptr_err(((pstate) as *const core::ffi::c_void))) as i32);
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]crtc%d failed to get plane%d state%d\n\0".as_ptr()) as *const u8), ((b"sde_crtc_state_find_plane_fb_modes\0".as_ptr()) as *const u8), (2642 as i32), (if !((*(state)).crtc).is_null() { ((*((*(state)).crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(plane).is_null() { ((*(plane)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), rc) };
                        return rc;
                    }
                    sde_pstate = { {
}
(((((((pstate) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) };
                    mode = (((if ((!(sde_pstate).is_null()) && (true)) { ((*((((&raw mut (*(sde_pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((41 as i32)) as isize))).value } else { (0 as u64) })) as u32);
                    match ((mode) as i128) {
                        0 => '__kf_sw_2: {
                            { let __lp = (fb_ns) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                            break '__kf_sw_2;
                        },
                        1 => '__kf_sw_2: {
                            { let __lp = (fb_sec) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                            break '__kf_sw_2;
                        },
                        3 => '__kf_sw_2: {
                            { let __lp = (fb_sec_dir) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                            break '__kf_sw_2;
                        },
                        2 => '__kf_sw_2: {
                            break '__kf_sw_2;
                        },
                        _ => '__kf_sw_2: {
                            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Error: Plane[%d], fb_trans_mode:%d\0".as_ptr()) as *const u8), ((b"sde_crtc_state_find_plane_fb_modes\0".as_ptr()) as *const u8), (2663 as i32), (if !(plane).is_null() { ((*(plane)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), mode) };
                            return ((22 as i32)).wrapping_neg();
                        },
                    }
                }
            }
        }
    }
    return (0 as i32);
}

// source line 2670
unsafe extern "C" fn _sde_drm_fb_sec_dir_trans(mut smmu_state: *mut sde_kms_smmu_state_data, mut secure_level: u32, mut catalog: *mut sde_mdss_cfg, mut old_valid_fb: bool, mut ops: *mut i32) {
    if (((((*(smmu_state)).state) == ((0 as u32)))) && (((secure_level) == ((((1 as i32)) as u32))))) {
        (*(smmu_state)).state = (((if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((33 as i32)) as u64), (((((&raw mut (*(catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((33 as i32)) as u64), (((((&raw mut (*(catalog)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 { (5 as i32) } else { (4 as i32) })) as u32);
        (*(smmu_state)).secure_level = secure_level;
        (*(smmu_state)).transition_type = (((1 as i32)) as u32);
        { let __lp = (ops) as *mut i32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as i32))); *__lp = __nv; __nv };
        if old_valid_fb {
            { let __lp = (ops) as *mut i32; let __old = *__lp; let __nv = (__old | ((((6 as u64)) as i32))); *__lp = __nv; __nv };
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((31 as i32)) as u64), (((((&raw mut (*(catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((31 as i32)) as u64), (((((&raw mut (*(catalog)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            (*(smmu_state)).sui_misr_state = (((1 as i32)) as u32);
        }
    } else {
        if (((*(smmu_state)).state) == ((0 as u32))) {
            (*(smmu_state)).state = (((5 as i32)) as u32);
            (*(smmu_state)).secure_level = secure_level;
            (*(smmu_state)).transition_type = (((1 as i32)) as u32);
            { let __lp = (ops) as *mut i32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as i32))); *__lp = __nv; __nv };
            if old_valid_fb {
                { let __lp = (ops) as *mut i32; let __old = *__lp; let __nv = (__old | ((((2 as u64)) as i32))); *__lp = __nv; __nv };
            }
        }
    }
}

// source line 2696
unsafe extern "C" fn _sde_drm_fb_transactions(mut smmu_state: *mut sde_kms_smmu_state_data, mut catalog: *mut sde_mdss_cfg, mut old_valid_fb: bool, mut post_commit: bool, mut ops: *mut i32) {
    if (((((((*(smmu_state)).state) == ((((1 as i32)) as u32)))) || ((((*(smmu_state)).state) == ((((4 as i32)) as u32)))))) || ((((((*(smmu_state)).secure_level) == ((((1 as i32)) as u32)))) && ((((((*(smmu_state)).state) == ((((2 as i32)) as u32)))) || ((((*(smmu_state)).state) == ((((5 as i32)) as u32))))))))) {
        (*(smmu_state)).state = (((if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((33 as i32)) as u64), (((((&raw mut (*(catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((33 as i32)) as u64), (((((&raw mut (*(catalog)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 { (6 as i32) } else { (3 as i32) })) as u32);
        (*(smmu_state)).transition_type = (((if (((post_commit) as i32)) != 0 { (2 as i32) } else { (1 as i32) })) as u32);
        { let __lp = (ops) as *mut i32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as i32))); *__lp = __nv; __nv };
        if old_valid_fb {
            { let __lp = (ops) as *mut i32; let __old = *__lp; let __nv = (__old | ((((2 as u64)) as i32))); *__lp = __nv; __nv };
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((31 as i32)) as u64), (((((&raw mut (*(catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((31 as i32)) as u64), (((((&raw mut (*(catalog)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            (*(smmu_state)).sui_misr_state = (((2 as i32)) as u32);
        }
    } else {
        if (((((*(smmu_state)).state) == ((((2 as i32)) as u32)))) || ((((*(smmu_state)).state) == ((((5 as i32)) as u32))))) {
            (*(smmu_state)).state = (((6 as i32)) as u32);
            (*(smmu_state)).transition_type = (((if (((post_commit) as i32)) != 0 { (2 as i32) } else { (1 as i32) })) as u32);
            { let __lp = (ops) as *mut i32; let __old = *__lp; let __nv = (__old | ((((1 as u64)) as i32))); *__lp = __nv; __nv };
            if old_valid_fb {
                { let __lp = (ops) as *mut i32; let __old = *__lp; let __nv = (__old | ((((2 as u64)) as i32))); *__lp = __nv; __nv };
            }
        }
    }
}

// source line 2734
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_crtc_get_secure_transition_ops(mut crtc: *mut drm_crtc, mut old_crtc_state: *mut drm_crtc_state, mut old_valid_fb: bool) -> i32 {
    let mut plane: *mut drm_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane);
    let mut encoder: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut catalog: *mut sde_mdss_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_mdss_cfg);
    let mut smmu_state: *mut sde_kms_smmu_state_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms_smmu_state_data);
    let mut translation_mode: u32 = (0 as u32);
    let mut secure_level: u32 = 0 as u32;
    let mut ops: i32 = (0 as i32);
    let mut post_commit: bool = ((0 as i32)) != 0;
    if (((!(!(crtc).is_null()))) || ((!(!((*(crtc)).state).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid crtc\n\0".as_ptr()) as *const u8), ((b"sde_crtc_get_secure_transition_ops\0".as_ptr()) as *const u8), (2749 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    sde_kms = _sde_crtc_get_kms(crtc);
    if (!(!(sde_kms).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    smmu_state = (((&raw mut (*(sde_kms)).smmu_state)) as *mut sde_kms_smmu_state_data);
    (*(smmu_state)).prev_state = (*(smmu_state)).state;
    (*(smmu_state)).prev_secure_level = (*(smmu_state)).secure_level;
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    secure_level = ((sde_crtc_get_secure_level(crtc, (*(crtc)).state)) as u32);
    catalog = (*(sde_kms)).catalog;
    {
        encoder = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(encoder)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; encoder = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(encoder)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(((((*((*(crtc)).state)).encoder_mask) & (drm_encoder_mask(((encoder) as *const drm_encoder))))) != 0)) {
            } else {
                if sde_encoder_is_dsi_display(encoder) {
                    { let __old = post_commit; let __nv = (__old | ((((sde_encoder_check_curr_mode(encoder, (((1 as i32)) as u32))) as i32)) != 0)); post_commit = __nv; __nv };
                }
            }
        }
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"crtc%d: secure_level %d old_valid_fb %d post_commit %d\n\0".as_ptr()) as *const u8), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), secure_level, ((old_valid_fb) as i32), ((post_commit) as i32));
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_crtc_get_secure_transition_ops\0".as_ptr()) as *const u8), (2779 as i32), (4 as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), secure_level, (*(smmu_state)).state, ((old_valid_fb) as i32), ((post_commit) as i32), (4369 as i32), (3235823343 as u32));
    {
        plane = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).plane_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_plane) };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut drm_plane = { {
}
(((((((((*(plane)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_plane) }; plane = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(plane)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).plane_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            if (!(((((*((*(crtc)).state)).plane_mask) & (drm_plane_mask(((plane) as *const drm_plane))))) != 0)) {
            } else {
                if (!(!((*(plane)).state).is_null())) {
                    continue '__kf_loop_2;
                }
                translation_mode = (((if ((!({ {
}
((((((((*(plane)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) }).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
((((((((*(plane)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((41 as i32)) as isize))).value } else { (0 as u64) })) as u32);
                if ((translation_mode) > ((((3 as i32)) as u32))) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]crtc%d: invalid translation_mode %d\n\0".as_ptr()) as *const u8), ((b"sde_crtc_get_secure_transition_ops\0".as_ptr()) as *const u8), (2790 as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), translation_mode) };
                    return ((22 as i32)).wrapping_neg();
                }
                if ((translation_mode) == ((((3 as i32)) as u32))) {
                    break '__kf_loop_2;
                }
            }
        }
    }
    mutex_lock((((&raw mut (*(sde_kms)).secure_transition_lock)) as *mut mutex));
    match ((translation_mode) as i128) {
        3 => '__kf_sw_3: {
            _sde_drm_fb_sec_dir_trans(smmu_state, secure_level, catalog, old_valid_fb, (((&raw mut (ops))) as *mut i32));
            break '__kf_sw_3;
        },
        1 | 0 => '__kf_sw_3: {
            _sde_drm_fb_transactions(smmu_state, catalog, old_valid_fb, post_commit, (((&raw mut (ops))) as *mut i32));
            break '__kf_sw_3;
        },
        2 => '__kf_sw_3: {
            ops = (0 as i32);
            break '__kf_sw_3;
        },
        _ => '__kf_sw_3: {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]crtc%d: invalid plane fb_mode %d\n\0".as_ptr()) as *const u8), ((b"sde_crtc_get_secure_transition_ops\0".as_ptr()) as *const u8), (2819 as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), translation_mode) };
            ops = ((22 as i32)).wrapping_neg();
        },
    }
    if (ops) != 0 {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"crtc%d: state%d sec%d sec_lvl%d type%d ops%x\n\0".as_ptr()) as *const u8), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(smmu_state)).state, secure_level, (*(smmu_state)).secure_level, (*(smmu_state)).transition_type, ops);
            } else {
                (0 as i32);
            }
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_crtc_get_secure_transition_ops\0".as_ptr()) as *const u8), (2832 as i32), ((-1i128) as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), secure_level, translation_mode, (*(smmu_state)).state, (*(smmu_state)).transition_type, (*(smmu_state)).secure_level, ((old_valid_fb) as i32), ((post_commit) as i32), ops, (8738 as i32), (3235823343 as u32));
    }
    mutex_unlock((((&raw mut (*(sde_kms)).secure_transition_lock)) as *mut mutex));
    return ops;
}

// source line 2846
unsafe extern "C" fn _sde_crtc_set_dest_scaler_lut(mut sde_crtc: *mut sde_crtc, mut cstate: *mut sde_crtc_state, mut lut_idx: u32) -> i32 {
    let mut cfg: *mut sde_hw_scaler3_lut_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_scaler3_lut_cfg);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut lut_data: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut len: u64 = (0 as u64);
    let mut ret: i32 = (0 as i32);
    if (((!(!(sde_crtc).is_null()))) || ((!(!(cstate).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid args\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_set_dest_scaler_lut\0".as_ptr()) as *const u8), (2856 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    sde_kms = _sde_crtc_get_kms((((&raw mut (*(sde_crtc)).base)) as *mut drm_crtc));
    if (!(!(sde_kms).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if is_qseed3_rev_qseed3lite((*(sde_kms)).catalog) {
        return (0 as i32);
    }
    lut_data = ((msm_property_get_blob((((&raw mut (*(sde_crtc)).property_info)) as *mut msm_property_info), (((&raw mut (*(cstate)).property_state)) as *mut msm_property_state), (((&raw mut (len))) as *mut u64), lut_idx)) as *mut u32);
    if (((!(!(lut_data).is_null()))) || ((!((len) != 0)))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"%s: lut(%d): cleared: %pK, %zu\n\0".as_ptr()) as *const u8), (((&raw mut (*(sde_crtc)).name)) as *mut u8), lut_idx, lut_data, len);
            } else {
                (0 as i32);
            }
        }
        lut_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        len = (0 as u64);
    }
    cfg = (((&raw mut (*(cstate)).scl3_lut_cfg)) as *mut sde_hw_scaler3_lut_cfg);
    match ((lut_idx) as i128) {
        1 => '__kf_sw_1: {
            (*(cfg)).dir_lut = lut_data;
            (*(cfg)).dir_len = len;
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            (*(cfg)).cir_lut = lut_data;
            (*(cfg)).cir_len = len;
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            (*(cfg)).sep_lut = lut_data;
            (*(cfg)).sep_len = len;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            ret = ((22 as i32)).wrapping_neg();
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]%s:invalid LUT idx(%d)\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_set_dest_scaler_lut\0".as_ptr()) as *const u8), (2893 as i32), (((&raw mut (*(sde_crtc)).name)) as *mut u8), lut_idx) };
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_crtc_set_dest_scaler_lut\0".as_ptr()) as *const u8), (2894 as i32), ((-1i128) as i32), (if !((((&raw mut (*(sde_crtc)).base)) as *mut drm_crtc)).is_null() { ((*((((&raw mut (*(sde_crtc)).base)) as *mut drm_crtc))).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), lut_idx, (60333 as i32), (3235823343 as u32));
            break '__kf_sw_1;
        },
    }
    (*(cfg)).is_configured = ((((!((*(cfg)).dir_lut).is_null()) && (!((*(cfg)).cir_lut).is_null()))) && (!((*(cfg)).sep_lut).is_null()));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_crtc_set_dest_scaler_lut\0".as_ptr()) as *const u8), (2901 as i32), (4 as i32), (if !((((&raw mut (*(sde_crtc)).base)) as *mut drm_crtc)).is_null() { ((*((((&raw mut (*(sde_crtc)).base)) as *mut drm_crtc))).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ret, lut_idx, len, (((*(cfg)).is_configured) as i32), (3235823343 as u32));
    return ret;
}

// source line 2905
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_crtc_timeline_status(mut crtc: *mut drm_crtc) {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    if (!(!(crtc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid crtc\n\0".as_ptr()) as *const u8), ((b"sde_crtc_timeline_status\0".as_ptr()) as *const u8), (2910 as i32)) };
        return;
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    sde_fence_timeline_status((*(sde_crtc)).output_fence, (((&raw mut (*(crtc)).base)) as *mut drm_mode_object));
}

// source line 2918
unsafe extern "C" fn _sde_validate_hw_resources(mut sde_crtc: *mut sde_crtc, mut cstate: *mut sde_crtc_state) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut num_mixers: i32 = 0 as i32;
    if (!(!(sde_crtc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument\n\0".as_ptr()) as *const u8), ((b"_sde_validate_hw_resources\0".as_ptr()) as *const u8), (2928 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    num_mixers = sde_crtc_get_num_mixers(cstate, sde_crtc);
    if (((!((num_mixers) != 0))) || (((num_mixers) > ((8 as i32))))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]%s: invalid number mixers: %d\n\0".as_ptr()) as *const u8), ((b"_sde_validate_hw_resources\0".as_ptr()) as *const u8), (2936 as i32), (((&raw mut (*(sde_crtc)).name)) as *mut u8), num_mixers) };
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_validate_hw_resources\0".as_ptr()) as *const u8), (2938 as i32), ((-1i128) as i32), (if !((((&raw mut (*(sde_crtc)).base)) as *mut drm_crtc)).is_null() { ((*((((&raw mut (*(sde_crtc)).base)) as *mut drm_crtc))).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), num_mixers, (60333 as i32), (3235823343 as u32));
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_mixers))) { break '__kf_loop_1; }
            if (((!((*(cstate)).is_loopback_mode))) && ((((((!(!(((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_lm).is_null()))) || ((!(!(((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_ctl).is_null()))))) || ((!(!(((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_ds).is_null())))))) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]%s:insufficient resources for mixer(%d)\n\0".as_ptr()) as *const u8), ((b"_sde_validate_hw_resources\0".as_ptr()) as *const u8), (2947 as i32), (((&raw mut (*(sde_crtc)).name)) as *mut u8), i) };
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_validate_hw_resources\0".as_ptr()) as *const u8), (2951 as i32), ((-1i128) as i32), (if !((((&raw mut (*(sde_crtc)).base)) as *mut drm_crtc)).is_null() { ((*((((&raw mut (*(sde_crtc)).base)) as *mut drm_crtc))).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(sde_crtc)).num_mixers, i, ((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_lm, ((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_ctl, ((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_ds, (60333 as i32), (3235823343 as u32));
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    return (0 as i32);
}

// source line 2963
unsafe extern "C" fn _sde_crtc_dest_scaler_setup(mut crtc: *mut drm_crtc) {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut hw_lm: *mut sde_hw_mixer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_mixer);
    let mut hw_ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    let mut hw_ds: *mut sde_hw_ds = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ds);
    let mut cfg: *mut sde_hw_ds_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ds_cfg);
    let mut kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut op_mode: u32 = (0 as u32);
    let mut lm_idx: u32 = (0 as u32);
    let mut num_mixers: u32 = (0 as u32);
    let mut i: i32 = 0 as i32;
    let mut count: i32 = (0 as i32);
    if (!(!(crtc).is_null())) {
        return;
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    cstate = { {
}
((((((((*(crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    kms = _sde_crtc_get_kms(crtc);
    num_mixers = ((sde_crtc_get_num_mixers(cstate, sde_crtc)) as u32);
    count = (((*(cstate)).num_ds) as i32);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"crtc%d\n\0".as_ptr()) as *const u8), ((*(crtc)).base).id);
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_crtc_dest_scaler_setup\0".as_ptr()) as *const u8), (2987 as i32), ((-1i128) as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), num_mixers, count, (*((((&raw mut (*(cstate)).dirty)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)), (*(cstate)).num_ds_enabled, (3235823343 as u32));
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(cstate)).dirty)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(cstate)).dirty)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(cstate)).dirty)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"no change in settings, skip commit\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
    } else {
        if (((!(!(kms).is_null()))) || ((!(!((*(kms)).catalog).is_null())))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]crtc%d:invalid parameters\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_dest_scaler_setup\0".as_ptr()) as *const u8), (2992 as i32), ((*(crtc)).base).id) };
        } else {
            if (!(((*((((&raw mut (*((*(kms)).catalog)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).has_dest_scaler)) {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"dest scaler feature not supported\n\0".as_ptr()) as *const u8));
                    } else {
                        (0 as i32);
                    }
                }
            } else {
                if (_sde_validate_hw_resources(sde_crtc, cstate)) != 0 {
                } else {
                    if (((!(((*(cstate)).scl3_lut_cfg).is_configured))) && ((!(is_qseed3_rev_qseed3lite((*(kms)).catalog))))) {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]crtc%d:no LUT data available\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_dest_scaler_setup\0".as_ptr()) as *const u8), (2999 as i32), ((*(crtc)).base).id) };
                    } else {
                        {
                            i = (0 as i32);
                            let mut __kf_first_1: bool = true;
                            '__kf_loop_1: loop {
                                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((i) < (count))) { break '__kf_loop_1; }
                                cfg = (((((((&raw mut (*(cstate)).ds_cfg)) as *mut sde_hw_ds_cfg)).wrapping_offset((i) as isize))) as *mut sde_hw_ds_cfg);
                                if (!(((*(cfg)).flags) != 0)) {
                                    continue '__kf_loop_1;
                                }
                                lm_idx = (*(cfg)).idx;
                                hw_lm = ((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((lm_idx) as isize))).hw_lm;
                                hw_ctl = ((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((lm_idx) as isize))).hw_ctl;
                                hw_ds = ((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((lm_idx) as isize))).hw_ds;
                                if ((((*(cfg)).flags) & ((1 as i32)))) != 0 {
                                    { let __old = op_mode; let __nv = (__old | ((((((1 as u64)) << (((((*(hw_ds)).idx).wrapping_sub((((1 as i32)) as u32)))) as u32))) as u32))); op_mode = __nv; __nv };
                                }
                                if (((*(hw_ds)).ops).setup_opmode).is_some() {
                                    { let __old = op_mode; let __nv = (__old | ((((if (((*(cstate)).num_ds_enabled) == ((((2 as i32)) as u32))) { (65536 as u64) } else { (0 as u64) })) as u32))); op_mode = __nv; __nv };
                                    ((((*(hw_ds)).ops).setup_opmode).unwrap_unchecked())(hw_ds, op_mode, (*(cfg)).merge_mode);
                                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_crtc_dest_scaler_setup\0".as_ptr()) as *const u8), (3020 as i32), (4 as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), op_mode, (3235823343 as u32));
                                }
                                if ((((((*(cfg)).flags) & ((2 as i32)))) != 0) || (((((*(cfg)).flags) & ((4 as i32)))) != 0)) {
                                    if (((*(hw_ds)).ops).setup_scaler).is_some() {
                                        ((((*(hw_ds)).ops).setup_scaler).unwrap_unchecked())(hw_ds, (((((&raw mut (*(cfg)).scl3_cfg)) as *mut sde_hw_scaler3_cfg)) as *mut core::ffi::c_void), (((((&raw mut (*(cstate)).scl3_lut_cfg)) as *mut sde_hw_scaler3_lut_cfg)) as *mut core::ffi::c_void));
                                    }
                                }
                                if ((!(hw_ctl).is_null()) && ((((*(hw_ctl)).ops).update_bitmask_mixer).is_some())) {
                                    ((((*(hw_ctl)).ops).update_bitmask_mixer).unwrap_unchecked())(hw_ctl, (*(hw_lm)).idx, ((1 as i32)) != 0);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

// source line 3045
unsafe extern "C" fn _sde_crtc_put_frame_data_buffers_from(mut sde_crtc: *mut sde_crtc, mut start_idx: u32) {
    let mut buf: *mut sde_frame_data_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_frame_data_buffer);
    let mut i: i32 = 0 as i32;
    if ((start_idx) >= ((((3 as i32)) as u32))) {
        return;
    }
    {
        i = ((start_idx) as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((3 as i32)))) { break '__kf_loop_1; }
            buf = (*((((&raw mut ((*(sde_crtc)).frame_data).buf)) as *mut *mut sde_frame_data_buffer)).wrapping_offset((i) as isize));
            if (!(!(buf).is_null())) {
                break '__kf_loop_1;
            }
            if !((*(buf)).fb).is_null() {
                drm_framebuffer_put((*(buf)).fb);
            }
            msm_gem_put_buffer((*(buf)).gem);
            kfree(((buf) as *const core::ffi::c_void));
            (*((((&raw mut ((*(sde_crtc)).frame_data).buf)) as *mut *mut sde_frame_data_buffer)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_frame_data_buffer);
            { let __lp = ((&raw mut ((*(sde_crtc)).frame_data).cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        }
    }
    if ((((*(sde_crtc)).frame_data).idx) >= (((*(sde_crtc)).frame_data).cnt)) {
        ((*(sde_crtc)).frame_data).idx = (0 as u32);
    }
}

// source line 3071
unsafe extern "C" fn _sde_crtc_get_frame_data_buffer(mut crtc: *mut drm_crtc, mut fd: u32) -> i32 {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut buf: *mut sde_frame_data_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_frame_data_buffer);
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((24u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((24u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_frame_data_buffer);
    if (!(!(buf).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*((((&raw mut ((*(sde_crtc)).frame_data).buf)) as *mut *mut sde_frame_data_buffer)).wrapping_offset((((*(sde_crtc)).frame_data).cnt) as isize)) = buf;
    { let __lp = ((&raw mut ((*(sde_crtc)).frame_data).cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    (*(buf)).fd = fd;
    (*(buf)).fb = drm_framebuffer_lookup((*(crtc)).dev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_file), fd);
    if (!(!((*(buf)).fb).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]unable to get fb\0".as_ptr()) as *const u8), ((b"_sde_crtc_get_frame_data_buffer\0".as_ptr()) as *const u8), (3088 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    (*(buf)).gem = msm_framebuffer_bo((*(buf)).fb, (0 as i32));
    if (!(!((*(buf)).gem).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]unable to get drm gem\0".as_ptr()) as *const u8), ((b"_sde_crtc_get_frame_data_buffer\0".as_ptr()) as *const u8), (3094 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    return msm_gem_get_buffer((*(buf)).gem, (*(crtc)).dev, (*(buf)).fb, (((816u64)) as u32));
}

// source line 3102
unsafe extern "C" fn _sde_crtc_set_frame_data_buffers(mut crtc: *mut drm_crtc, mut cstate: *mut sde_crtc_state, mut usr: *mut core::ffi::c_void) {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut ctrl: sde_drm_frame_data_buffers_ctrl = core::mem::zeroed::<sde_drm_frame_data_buffers_ctrl>();
    let mut old_cnt: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    if (((((!(!(crtc).is_null()))) || ((!(!(cstate).is_null()))))) || ((!(!(usr).is_null())))) {
        return;
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    ret = ((copy_from_user((((((&raw mut (ctrl))) as *mut sde_drm_frame_data_buffers_ctrl)) as *mut core::ffi::c_void), ((usr) as *const core::ffi::c_void), (16u64))) as i32);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to copy frame data ctrl, ret %d\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_set_frame_data_buffers\0".as_ptr()) as *const u8), (3117 as i32), ret) };
        return;
    }
    if (!(((ctrl).num_buffers) != 0)) {
        let mut __old_bufs: [*mut sde_frame_data_buffer; 3] = [core::ptr::null_mut(); 3];
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"clearing frame data buffers\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        spin_lock((((&raw mut (*(sde_crtc)).frame_data_lock)) as *mut spinlock));
        let mut __k: usize = 0;
        while __k < 3 {
            __old_bufs[__k] = (*((((&raw mut ((*(sde_crtc)).frame_data).buf)) as *mut *mut sde_frame_data_buffer)).wrapping_offset(__k as isize));
            (*((((&raw mut ((*(sde_crtc)).frame_data).buf)) as *mut *mut sde_frame_data_buffer)).wrapping_offset(__k as isize)) = core::ptr::null_mut();
            __k += 1;
        }
        ((*(sde_crtc)).frame_data).cnt = 0 as u32;
        ((*(sde_crtc)).frame_data).idx = 0 as u32;
        spin_unlock((((&raw mut (*(sde_crtc)).frame_data_lock)) as *mut spinlock));
        __k = 0;
        while __k < 3 {
            let __b = __old_bufs[__k];
            if !__b.is_null() {
                if !(*__b).fb.is_null() {
                    drm_framebuffer_put((*__b).fb);
                }
                if !(*__b).gem.is_null() {
                    msm_gem_put_buffer((*__b).gem);
                }
                kfree(__b as *const core::ffi::c_void);
            }
            __k += 1;
        }
        return;
    }
    if ((ctrl).num_buffers) > (3 as u32) {
        _printk(((b"\x013[drm:%s:%d] [sde error]invalid number of buffers %d, cur num:%d\0".as_ptr()) as *const u8), ((b"_sde_crtc_set_frame_data_buffers\0".as_ptr()) as *const u8), (3131 as i32), (ctrl).num_buffers, ((*(sde_crtc)).frame_data).cnt);
        return;
    }
    let mut __new_bufs: [*mut sde_frame_data_buffer; 3] = [core::ptr::null_mut(); 3];
    let mut __alloc_cnt: usize = 0;
    let mut __failed: bool = false;
    i = 0 as i32;
    while (i as u32) < (ctrl).num_buffers {
        let __fd: u32 = *((((&raw mut (ctrl).fds)) as *mut u32)).wrapping_offset(i as isize);
        let __buf: *mut sde_frame_data_buffer = _kzalloc_noprof(24u64, 3264 as u32, core::mem::zeroed::<kmalloc_token_t>()) as *mut sde_frame_data_buffer;
        if __buf.is_null() {
            __failed = true;
            break;
        }
        (*__buf).fd = __fd;
        (*__buf).fb = drm_framebuffer_lookup((*(crtc)).dev, core::ptr::null_mut::<drm_file>(), __fd);
        if (*__buf).fb.is_null() {
            _printk(((b"\x013[drm:%s:%d] [sde error]unable to get fb\0".as_ptr()) as *const u8), ((b"_sde_crtc_get_frame_data_buffer\0".as_ptr()) as *const u8), (3088 as i32));
            kfree(__buf as *const core::ffi::c_void);
            __failed = true;
            break;
        }
        (*__buf).gem = msm_framebuffer_bo((*__buf).fb, 0 as i32);
        if (*__buf).gem.is_null() {
            _printk(((b"\x013[drm:%s:%d] [sde error]unable to get drm gem\0".as_ptr()) as *const u8), ((b"_sde_crtc_get_frame_data_buffer\0".as_ptr()) as *const u8), (3094 as i32));
            drm_framebuffer_put((*__buf).fb);
            kfree(__buf as *const core::ffi::c_void);
            __failed = true;
            break;
        }
        if msm_gem_get_buffer((*__buf).gem, (*(crtc)).dev, (*__buf).fb, 816u32) != 0 {
            _printk(((b"\x013[drm:%s:%d] [sde error]unable to set buffer for fd %d\0".as_ptr()) as *const u8), ((b"_sde_crtc_set_frame_data_buffers\0".as_ptr()) as *const u8), (3138 as i32), __fd);
            drm_framebuffer_put((*__buf).fb);
            kfree(__buf as *const core::ffi::c_void);
            __failed = true;
            break;
        }
        __new_bufs[__alloc_cnt] = __buf;
        __alloc_cnt += 1;
        i = i.wrapping_add(1);
    }
    if !__failed {
        spin_lock((((&raw mut (*(sde_crtc)).frame_data_lock)) as *mut spinlock));
        old_cnt = ((*(sde_crtc)).frame_data).cnt;
        if ((ctrl).num_buffers).wrapping_add(old_cnt) > (3 as u32) {
            spin_unlock((((&raw mut (*(sde_crtc)).frame_data_lock)) as *mut spinlock));
            _printk(((b"\x013[drm:%s:%d] [sde error]invalid number of buffers %d, cur num:%d\0".as_ptr()) as *const u8), ((b"_sde_crtc_set_frame_data_buffers\0".as_ptr()) as *const u8), (3131 as i32), (ctrl).num_buffers, old_cnt);
            __failed = true;
        } else {
            let mut __k: usize = 0;
            while __k < __alloc_cnt {
                let __dst: usize = (old_cnt as usize) + __k;
                (*((((&raw mut ((*(sde_crtc)).frame_data).buf)) as *mut *mut sde_frame_data_buffer)).wrapping_offset(__dst as isize)) = __new_bufs[__k];
                __k += 1;
            }
            ((*(sde_crtc)).frame_data).cnt = old_cnt.wrapping_add(__alloc_cnt as u32);
            spin_unlock((((&raw mut (*(sde_crtc)).frame_data_lock)) as *mut spinlock));
            return;
        }
    }
    let mut __k: usize = 0;
    while __k < __alloc_cnt {
        let __b = __new_bufs[__k];
        if !__b.is_null() {
            if !(*__b).fb.is_null() {
                drm_framebuffer_put((*__b).fb);
            }
            if !(*__b).gem.is_null() {
                msm_gem_put_buffer((*__b).gem);
            }
            kfree(__b as *const core::ffi::c_void);
        }
        __k += 1;
    }
    return;
}

// source line 3149
unsafe extern "C" fn _sde_crtc_frame_data_notify(mut crtc: *mut drm_crtc, mut frame_data_packet: *mut sde_drm_frame_data_packet) {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut buf: sde_drm_frame_data_buf = core::mem::zeroed::<sde_drm_frame_data_buf>();
    let mut msm_gem: *mut msm_gem_object = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_object);
    let mut cur_buf: u32 = 0 as u32;
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    cur_buf = ((*(sde_crtc)).frame_data).idx;
    msm_gem = { {
}
((((((((*((*((((&raw mut ((*(sde_crtc)).frame_data).buf)) as *mut *mut sde_frame_data_buffer)).wrapping_offset((cur_buf) as isize)))).gem) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_gem_object) };
    (buf).fd = (*((*((((&raw mut ((*(sde_crtc)).frame_data).buf)) as *mut *mut sde_frame_data_buffer)).wrapping_offset((cur_buf) as isize)))).fd;
    (buf).offset = (*(msm_gem)).offset;
    sde_crtc_event_notify(crtc, (2147483660 as u32), (((((&raw mut (buf))) as *mut sde_drm_frame_data_buf)) as *mut core::ffi::c_void), (((12u64)) as u32));
    ((*(sde_crtc)).frame_data).idx = { let __a: u32 = { let __lp = ((&raw mut ((*(sde_crtc)).frame_data).idx)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv }; let __b: u32 = ((*(sde_crtc)).frame_data).cnt; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
}

// source line 3170
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_crtc_get_frame_data(mut crtc: *mut drm_crtc) {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut plane: *mut drm_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane);
    let mut frame_data_packet: sde_drm_frame_data_packet = { let mut __init: sde_drm_frame_data_packet = core::mem::zeroed();
__init.frame_count = (0 as u32);
__init.commit_count = (0 as u64);
__init };
    let mut data: *mut sde_drm_frame_data_packet = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_drm_frame_data_packet);
    let mut frame_data: *mut sde_frame_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_frame_data);
    let mut i: i32 = (0 as i32);
    if (((!(!(crtc).is_null()))) || ((!(!((*(crtc)).state).is_null())))) {
        return;
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    spin_lock((((&raw mut (*(sde_crtc)).frame_data_lock)) as *mut spinlock));
    frame_data = (((&raw mut (*(sde_crtc)).frame_data)) as *mut sde_frame_data);
    if ((*(frame_data)).cnt) != 0 {
        let mut msm_gem: *mut msm_gem_object = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_gem_object);
        msm_gem = { {
}
((((((((*((*((((&raw mut (*(frame_data)).buf)) as *mut *mut sde_frame_data_buffer)).wrapping_offset(((*(frame_data)).idx) as isize)))).gem) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_gem_object) };
        data = ((((((*(msm_gem)).vaddr) as *mut u8)).wrapping_offset(((*(msm_gem)).offset) as isize)) as *mut sde_drm_frame_data_packet);
    } else {
        data = (((&raw mut (frame_data_packet))) as *mut sde_drm_frame_data_packet);
    }
    (*(data)).commit_count = (*(sde_crtc)).play_count;
    (*(data)).frame_count = ((*(sde_crtc)).fps_info).frame_count;
    {
        plane = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).plane_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_plane) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_plane = { {
}
(((((((((*(plane)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_plane) }; plane = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(plane)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).plane_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(((((*(sde_crtc)).plane_mask_old) & (drm_plane_mask(((plane) as *const drm_plane))))) != 0)) {
            } else {
                if ((i) < ((20 as i32))) {
                    sde_plane_get_frame_data(plane, (((((((&raw mut (*(data)).plane_frame_data)) as *mut sde_drm_plane_frame_data)).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize))) as *mut sde_drm_plane_frame_data));
                }
            }
        }
    }
    if ((*(frame_data)).cnt) != 0 {
        _sde_crtc_frame_data_notify(crtc, data);
    }
    spin_unlock((((&raw mut (*(sde_crtc)).frame_data_lock)) as *mut spinlock));
}

// source line 3211
unsafe extern "C" fn sde_crtc_frame_event_cb(mut data: *mut core::ffi::c_void, mut event: u32, mut ts: i64) {
    let mut crtc: *mut drm_crtc = ((data) as *mut drm_crtc);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut fevent: *mut sde_crtc_frame_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_frame_event);
    let mut cb_data: *mut sde_kms_frame_event_cb_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms_frame_event_cb_data);
    let mut flags: u64 = (0 as u64);
    let mut crtc_id: u32 = 0 as u32;
    cb_data = ((data) as *mut sde_kms_frame_event_cb_data);
    if (!(!(data).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid parameters\n\0".as_ptr()) as *const u8), ((b"sde_crtc_frame_event_cb\0".as_ptr()) as *const u8), (3223 as i32)) };
        return;
    }
    crtc = (*(cb_data)).crtc;
    if (((((!(!(crtc).is_null()))) || ((!(!((*(crtc)).dev).is_null()))))) || ((!(!((*((*(crtc)).dev)).dev_private).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid parameters\n\0".as_ptr()) as *const u8), ((b"sde_crtc_frame_event_cb\0".as_ptr()) as *const u8), (3229 as i32)) };
        return;
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    r#priv = (((*((*(crtc)).dev)).dev_private) as *mut msm_drm_private);
    crtc_id = drm_crtc_index(((crtc) as *const drm_crtc));
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"crtc%d\n\0".as_ptr()) as *const u8), ((*(crtc)).base).id);
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_crtc_frame_event_cb\0".as_ptr()) as *const u8), (3237 as i32), (4 as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), event, (3235823343 as u32));
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(sde_crtc)).event_spin_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    fevent = { let mut head__: *mut list_head = (((&raw mut (*(sde_crtc)).frame_event_list)) as *mut list_head);
let mut pos__: *mut list_head = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(head__)).next)) as *mut *mut list_head)) as *const *mut list_head)) as *const *mut list_head) };
(if ((pos__) != (head__)) { { {
}
(((((((pos__) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((56 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_frame_event) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_frame_event) }) };
    if !(fevent).is_null() {
        list_del_init((((&raw mut (*(fevent)).list)) as *mut list_head));
    }
    spin_unlock_irqrestore((((&raw mut (*(sde_crtc)).event_spin_lock)) as *mut spinlock), flags);
    if (!(!(fevent).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"sde_crtc_frame_event_cb\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013[drm:%s:%d] crtc%d event %d overflow\n\0".as_ptr()) as *const u8), ((b"sde_crtc_frame_event_cb\0".as_ptr()) as *const u8), (3247 as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), event) };
}
 };
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_crtc_frame_event_cb\0".as_ptr()) as *const u8), (3248 as i32), ((-1i128) as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), event, (3235823343 as u32));
        return;
    }
    (*(fevent)).event = event;
    (*(fevent)).ts = ts;
    (*(fevent)).crtc = crtc;
    (*(fevent)).connector = (*(cb_data)).connector;
    kthread_queue_work((((&raw mut ((*((((&raw mut (*(r#priv)).event_thread)) as *mut msm_drm_thread)).wrapping_offset((crtc_id) as isize))).worker)) as *mut kthread_worker), (((&raw mut (*(fevent)).work)) as *mut kthread_work));
}

// source line 3259
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_crtc_prepare_commit(mut crtc: *mut drm_crtc, mut old_state: *mut drm_crtc_state) {
    let mut dev: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut encoder: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut conn_iter: drm_connector_list_iter = core::mem::zeroed::<drm_connector_list_iter>();
    if (((!(!(crtc).is_null()))) || ((!(!((*(crtc)).state).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid crtc\n\0".as_ptr()) as *const u8), ((b"sde_crtc_prepare_commit\0".as_ptr()) as *const u8), (3270 as i32)) };
        return;
    }
    dev = (*(crtc)).dev;
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    cstate = { {
}
((((((((*(crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_crtc_prepare_commit\0".as_ptr()) as *const u8), (3277 as i32), (4 as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(cstate)).cwb_enc_mask, (3235823343 as u32));
    trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"sde_crtc_prepare_commit\0".as_ptr()) as *const u8), (0 as i32));
    (*(cstate)).num_connectors = (0 as i32);
    drm_connector_list_iter_begin(dev, (((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
    '__kf_loop_1: while !({ let __v: *mut drm_connector = drm_connector_list_iter_next((((&raw mut (conn_iter))) as *mut drm_connector_list_iter)); conn = __v; __v }).is_null() {
        if ((((!((*(conn)).state).is_null()) && ((((*((*(conn)).state)).crtc) == (crtc))))) && ((((*(cstate)).num_connectors) < ((16 as i32))))) {
            encoder = (*((*(conn)).state)).best_encoder;
            if !(encoder).is_null() {
                sde_encoder_register_frame_event_callback(encoder, Some(sde_crtc_frame_event_cb), crtc);
            }
            (*((((&raw mut (*(cstate)).connectors)) as *mut *mut drm_connector)).wrapping_offset(({ let __lp = ((&raw mut (*(cstate)).num_connectors)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = conn;
            sde_connector_prepare_fence(conn);
            sde_encoder_set_clone_mode(encoder, (*(crtc)).state);
        }
    }
    drm_connector_list_iter_end((((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
    sde_fence_prepare((*(sde_crtc)).output_fence);
    trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"sde_crtc_prepare_commit\0".as_ptr()) as *const u8), (0 as i32));
}

// source line 3317
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_crtc_complete_flip(mut crtc: *mut drm_crtc, mut file: *mut drm_file) {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut dev: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut event: *mut drm_pending_vblank_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_pending_vblank_event);
    let mut flags: u64 = 0 as u64;
    '__lbl_end: {
        sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
        dev = (*(crtc)).dev;
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(dev)).event_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        event = (*(sde_crtc)).event;
        if (!(!(event).is_null())) {
            break '__lbl_end;
        }
        if (((!(!(file).is_null()))) || (((((*(event)).base).file_priv) == (file)))) {
            (*(sde_crtc)).event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_pending_vblank_event);
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((5 as i32)) as u32), ((b"%s: send event: %pK\n\0".as_ptr()) as *const u8), (((&raw mut (*(sde_crtc)).name)) as *mut u8), event);
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_crtc_complete_flip\0".as_ptr()) as *const u8), (3339 as i32), (4 as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (3235823343 as u32));
            drm_crtc_send_vblank_event(crtc, event);
        }
    } // label: end
    spin_unlock_irqrestore((((&raw mut (*(dev)).event_lock)) as *mut spinlock), flags);
}

// source line 3347
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_crtc_get_intf_mode(mut crtc: *mut drm_crtc, mut cstate: *mut drm_crtc_state) -> u32 {
    let mut encoder: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    if (((((!(!(crtc).is_null()))) || ((!(!((*(crtc)).dev).is_null()))))) || ((!(!(cstate).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid crtc\n\0".as_ptr()) as *const u8), ((b"sde_crtc_get_intf_mode\0".as_ptr()) as *const u8), (3353 as i32)) };
        return (0 as u32);
    }
    {
        encoder = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(encoder)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; encoder = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(encoder)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(((((*(cstate)).encoder_mask) & (drm_encoder_mask(((encoder) as *const drm_encoder))))) != 0)) {
            } else {
                if (((((sde_crtc_state_in_clone_mode(encoder, cstate)) as i32)) != 0) || ((((sde_encoder_is_loopback_display(encoder)) as i32)) != 0)) {
                    continue '__kf_loop_1;
                }
                return sde_encoder_get_intf_mode(encoder);
            }
        }
    }
    return (0 as u32);
}

// source line 3370
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_crtc_get_fps_mode(mut crtc: *mut drm_crtc) -> u32 {
    let mut encoder: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    if (((!(!(crtc).is_null()))) || ((!(!((*(crtc)).dev).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid crtc\n\0".as_ptr()) as *const u8), ((b"sde_crtc_get_fps_mode\0".as_ptr()) as *const u8), (3375 as i32)) };
        return (0 as u32);
    }
    {
        encoder = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(encoder)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; encoder = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(encoder)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((*(encoder)).crtc) == (crtc))) && ((!((sde_encoder_in_cont_splash(encoder)) != 0)))) {
                return sde_encoder_get_fps(encoder);
            }
        }
    }
    return (0 as u32);
}

// source line 3387
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_crtc_get_dfps_maxfps(mut crtc: *mut drm_crtc) -> u32 {
    let mut encoder: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    if (((!(!(crtc).is_null()))) || ((!(!((*(crtc)).dev).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid crtc\n\0".as_ptr()) as *const u8), ((b"sde_crtc_get_dfps_maxfps\0".as_ptr()) as *const u8), (3392 as i32)) };
        return (0 as u32);
    }
    {
        encoder = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(encoder)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; encoder = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(encoder)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(((((*((*(crtc)).state)).encoder_mask) & (drm_encoder_mask(((encoder) as *const drm_encoder))))) != 0)) {
            } else {
                if (!((sde_encoder_in_cont_splash(encoder)) != 0)) {
                    return sde_encoder_get_dfps_maxfps(encoder);
                }
            }
        }
    }
    return (0 as u32);
}

// source line 3405
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_crtc_get_src_encoder_of_clone(mut crtc: *mut drm_crtc) -> *mut drm_encoder {
    let mut enc: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    if (((!(!(crtc).is_null()))) || ((!(!((*(crtc)).dev).is_null())))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    {
        enc = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(enc)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; enc = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(enc)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(((((*(sde_crtc)).cached_encoder_mask) & (drm_encoder_mask(((enc) as *const drm_encoder))))) != 0)) {
            } else {
                if sde_encoder_in_clone_mode(enc) {
                    continue '__kf_loop_1;
                }
                return enc;
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
}

// source line 3424
unsafe extern "C" fn sde_crtc_vblank_notify(mut crtc: *mut drm_crtc, mut ts: i64) {
    let mut sde_crtc: *mut sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    if ((ktime_compare((*(sde_crtc)).vblank_cb_time, ktime_set((0 as i64), (0 as u64)))) == ((0 as i32))) {
        (*(sde_crtc)).vblank_cb_time = ts;
    } else {
        { let __lp = ((&raw mut (*(sde_crtc)).vblank_cb_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    (*(sde_crtc)).vblank_last_cb_time = ts;
    sysfs_notify_dirent((*(sde_crtc)).vsync_event_sf);
    drm_crtc_handle_vblank(crtc);
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((5 as i32)) as u32), ((b"crtc%d, ts:%llu\n\0".as_ptr()) as *const u8), ((*(crtc)).base).id, ktime_to_us(ts));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_crtc_vblank_notify\0".as_ptr()) as *const u8), (3439 as i32), ((-1i128) as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ktime_to_us(ts), (3235823343 as u32));
}

// source line 3442
unsafe extern "C" fn sde_crtc_vblank_notify_work(mut work: *mut kthread_work) {
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut vevent: *mut sde_crtc_vblank_event = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_vblank_event) };
    let mut flags: u64 = 0 as u64;
    if (!(!((*(vevent)).crtc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid crtc\n\0".as_ptr()) as *const u8), ((b"sde_crtc_vblank_notify_work\0".as_ptr()) as *const u8), (3451 as i32)) };
        return;
    }
    crtc = (*(vevent)).crtc;
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    sde_crtc_vblank_notify((*(vevent)).crtc, (*(vevent)).ts);
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(sde_crtc)).event_spin_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    list_add_tail((((&raw mut (*(vevent)).list)) as *mut list_head), (((&raw mut (*(sde_crtc)).vblank_event_list)) as *mut list_head));
    spin_unlock_irqrestore((((&raw mut (*(sde_crtc)).event_spin_lock)) as *mut spinlock), flags);
}

// source line 3465
unsafe extern "C" fn sde_crtc_vblank_cb(mut data: *mut core::ffi::c_void, mut ts: i64) {
    let mut crtc: *mut drm_crtc = ((data) as *mut drm_crtc);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut crtc_id: i32 = ((drm_crtc_index(((crtc) as *const drm_crtc))) as i32);
    let mut sde_crtc: *mut sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    let mut vevent: *mut sde_crtc_vblank_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_vblank_event);
    let mut flags: u64 = 0 as u64;
    sde_kms = _sde_crtc_get_kms(crtc);
    if (!(!(sde_kms).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid kms handle\n\0".as_ptr()) as *const u8), ((b"sde_crtc_vblank_cb\0".as_ptr()) as *const u8), (3477 as i32)) };
        return;
    }
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((23 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((23 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        sde_crtc_vblank_notify(crtc, ts);
        return;
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(sde_crtc)).event_spin_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    vevent = { let mut head__: *mut list_head = (((&raw mut (*(sde_crtc)).vblank_event_list)) as *mut list_head);
let mut pos__: *mut list_head = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (*(head__)).next)) as *mut *mut list_head)) as *const *mut list_head)) as *const *mut list_head) };
(if ((pos__) != (head__)) { { {
}
(((((((pos__) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_vblank_event) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_vblank_event) }) };
    if !(vevent).is_null() {
        list_del_init((((&raw mut (*(vevent)).list)) as *mut list_head));
    }
    spin_unlock_irqrestore((((&raw mut (*(sde_crtc)).event_spin_lock)) as *mut spinlock), flags);
    r#priv = (((*((*(sde_kms)).dev)).dev_private) as *mut msm_drm_private);
    if (!(!(vevent).is_null())) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"sde_crtc_vblank_cb\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013[drm:%s:%d] crtc%d vblank event overflow\n\0".as_ptr()) as *const u8), ((b"sde_crtc_vblank_cb\0".as_ptr()) as *const u8), (3502 as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
}
 };
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_crtc_vblank_cb\0".as_ptr()) as *const u8), (3503 as i32), ((-1i128) as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (60333 as i32), (3235823343 as u32));
        return;
    }
    (*(vevent)).ts = ts;
    (*(vevent)).crtc = crtc;
    kthread_queue_work((((&raw mut ((*((((&raw mut (*(r#priv)).event_thread)) as *mut msm_drm_thread)).wrapping_offset((crtc_id) as isize))).worker)) as *mut kthread_worker), (((&raw mut (*(vevent)).work)) as *mut kthread_work));
}

// source line 3512
unsafe extern "C" fn _sde_crtc_retire_event(mut connector: *mut drm_connector, mut ts: i64, mut fence_event: u32) {
    if (!(!(connector).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid param\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_retire_event\0".as_ptr()) as *const u8), (3516 as i32)) };
        return;
    }
    trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"signal_retire_fence\0".as_ptr()) as *const u8), (0 as i32));
    sde_connector_complete_commit(connector, ts, fence_event);
    trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"signal_retire_fence\0".as_ptr()) as *const u8), (0 as i32));
}

// source line 3525
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_crtc_opr_event_notify(mut crtc: *mut drm_crtc) {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut current_opr_value: [u32; 2] = { let mut __init: [u32; 2] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut updated: bool = ((0 as i32)) != 0;
    let mut event: drm_event = core::mem::zeroed::<drm_event>();
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    atomic_set((((&raw mut ((*(sde_crtc)).previous_opr_value).num_valid_opr)) as *mut atomic_t), (0 as i32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_crtc)).num_mixers))) { break '__kf_loop_1; }
            rc = sde_dspp_spr_read_opr_value(((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_dspp, (((((((&raw mut (current_opr_value))) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32));
            if (rc) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to collect OPR idx: %d rc: %d\n\0".as_ptr()) as *const u8), ((b"sde_crtc_opr_event_notify\0".as_ptr()) as *const u8), (3540 as i32), i, rc) };
                continue '__kf_loop_1;
            }
            atomic_inc((((&raw mut ((*(sde_crtc)).previous_opr_value).num_valid_opr)) as *mut atomic_t));
            if (((*((((&raw mut (current_opr_value))) as *mut u32)).wrapping_offset((i) as isize))) == ((*((((&raw mut ((*(sde_crtc)).previous_opr_value).opr_value)) as *mut u32)).wrapping_offset((i) as isize)))) {
                continue '__kf_loop_1;
            }
            (*((((&raw mut ((*(sde_crtc)).previous_opr_value).opr_value)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut (current_opr_value))) as *mut u32)).wrapping_offset((i) as isize));
            updated = ((1 as i32)) != 0;
        }
    }
    if updated {
        (event).r#type = (2147483663 as u32);
        (event).length = (((12u64)) as u32);
        msm_mode_object_event_notify((((&raw mut (*(crtc)).base)) as *mut drm_mode_object), (*(crtc)).dev, (((&raw mut (event))) as *mut drm_event), (((((&raw mut (*(sde_crtc)).previous_opr_value)) as *mut sde_opr_value)) as *mut u8));
    }
}

// source line 3560
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_crtc_mdnie_art_event_notify(mut crtc: *mut drm_crtc) {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut mdnie_art_done: drm_msm_mdnie_art_done = core::mem::zeroed::<drm_msm_mdnie_art_done>();
    let mut event: drm_event = core::mem::zeroed::<drm_event>();
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    (mdnie_art_done).art_done = (((1 as i32)) as u32);
    (event).r#type = (2147483666 as u32);
    (event).length = (((4u64)) as u32);
    msm_mode_object_event_notify((((&raw mut (*(crtc)).base)) as *mut drm_mode_object), (*(crtc)).dev, (((&raw mut (event))) as *mut drm_event), (((((&raw mut (mdnie_art_done))) as *mut drm_msm_mdnie_art_done)) as *mut u8));
}

// source line 3575
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_crtc_copr_status_event_notify(mut crtc: *mut drm_crtc) {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut copr_status: drm_msm_copr_status = core::mem::zeroed::<drm_msm_copr_status>();
    let mut rc: i32 = 0 as i32;
    let mut event: drm_event = core::mem::zeroed::<drm_event>();
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    if (!((*(sde_crtc)).copr_status_event_notify_enabled)) {
        return;
    }
    rc = sde_dspp_copr_read_status(((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset(((0 as i32)) as isize))).hw_dspp, (((&raw mut (copr_status))) as *mut drm_msm_copr_status));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to collect COPR STATUS rc: %d\n\0".as_ptr()) as *const u8), ((b"sde_crtc_copr_status_event_notify\0".as_ptr()) as *const u8), (3589 as i32), rc) };
        return;
    }
    (event).r#type = (2147483667 as u32);
    (event).length = (((40u64)) as u32);
    msm_mode_object_event_notify((((&raw mut (*(crtc)).base)) as *mut drm_mode_object), (*(crtc)).dev, (((&raw mut (event))) as *mut drm_event), (((((&raw mut (copr_status))) as *mut drm_msm_copr_status)) as *mut u8));
}

// source line 3600
unsafe extern "C" fn _sde_crtc_frame_done_notify(mut crtc: *mut drm_crtc, mut fevent: *mut sde_crtc_frame_event) {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut encoder: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut frame_done: u32 = (((1 as i32)) as u32);
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    if (*(sde_crtc)).opr_event_notify_enabled {
        sde_crtc_opr_event_notify(crtc);
    }
    sde_conn = { {
}
((((((((*(fevent)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if ((!(sde_conn).is_null()) && (((((*(sde_conn)).misr_event_notify_enabled) as i32)) != 0)) {
        sde_encoder_misr_sign_event_notify((*((*(fevent)).connector)).encoder);
    }
    if (*(sde_crtc)).framedone_event_notify_enabled {
        sde_crtc_event_notify(crtc, (((134217745 as i32)) as u32), (((((&raw mut (frame_done))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
    }
    {
        encoder = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(encoder)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; encoder = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(encoder)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(encoder)).crtc) == (crtc)) {
                if sde_encoder_copr_allow_notify(encoder) {
                    sde_crtc_copr_status_event_notify(crtc);
                }
            }
        }
    }
}

// source line 3627
unsafe extern "C" fn sde_crtc_frame_event_work(mut work: *mut kthread_work) {
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut fevent: *mut sde_crtc_frame_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_frame_event);
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut flags: u64 = 0 as u64;
    let mut in_clone_mode: bool = ((0 as i32)) != 0;
    let mut ret: i32 = 0 as i32;
    if (!(!(work).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid work handle\n\0".as_ptr()) as *const u8), ((b"sde_crtc_frame_event_work\0".as_ptr()) as *const u8), (3639 as i32)) };
        return;
    }
    fevent = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_frame_event) };
    if (((!(!((*(fevent)).crtc).is_null()))) || ((!(!((*((*(fevent)).crtc)).state).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid crtc\n\0".as_ptr()) as *const u8), ((b"sde_crtc_frame_event_work\0".as_ptr()) as *const u8), (3645 as i32)) };
        return;
    }
    crtc = (*(fevent)).crtc;
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    sde_kms = _sde_crtc_get_kms(crtc);
    if (!(!(sde_kms).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid kms handle\n\0".as_ptr()) as *const u8), ((b"sde_crtc_frame_event_work\0".as_ptr()) as *const u8), (3654 as i32)) };
        return;
    }
    r#priv = (((*((*(sde_kms)).dev)).dev_private) as *mut msm_drm_private);
    trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"crtc_frame_event\0".as_ptr()) as *const u8), (0 as i32));
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"crtc%d event:%u ts:%lld\n\0".as_ptr()) as *const u8), ((*(crtc)).base).id, (*(fevent)).event, ktime_to_ns((*(fevent)).ts));
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_crtc_frame_event_work\0".as_ptr()) as *const u8), (3663 as i32), (4 as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(fevent)).event, (4369 as i32), (3235823343 as u32));
    in_clone_mode = ((if ((((((*(fevent)).event) as u64)) & ((32 as u64)))) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
    if (((!(in_clone_mode))) && (((((((*(fevent)).event) as u64)) & ((7 as u64)))) != 0)) {
        ret = pm_runtime_resume_and_get((*((*(crtc)).dev)).dev);
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to enable power resource %d\n\0".as_ptr()) as *const u8), ((b"sde_crtc_frame_event_work\0".as_ptr()) as *const u8), (3674 as i32), ret) };
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_crtc_frame_event_work\0".as_ptr()) as *const u8), (3675 as i32), ((-1i128) as i32), ret, (60333 as i32), (3235823343 as u32));
        } else {
            sde_crtc_get_frame_data(crtc);
            pm_runtime_put_sync((*((*(crtc)).dev)).dev);
        }
        if ((atomic_read((((((&raw mut (*(sde_crtc)).frame_pending)) as *mut atomic_t)) as *const atomic_t))) < ((1 as i32))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]crtc%d ts:%lld invalid frame_pending:%d\n\0".as_ptr()) as *const u8), ((b"sde_crtc_frame_event_work\0".as_ptr()) as *const u8), (3687 as i32), ((*(crtc)).base).id, ktime_to_ns((*(fevent)).ts), atomic_read((((((&raw mut (*(sde_crtc)).frame_pending)) as *mut atomic_t)) as *const atomic_t))) };
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_crtc_frame_event_work\0".as_ptr()) as *const u8), (3689 as i32), ((-1i128) as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(fevent)).event, (13107 as i32), (3235823343 as u32));
        } else {
            if ((atomic_dec_return((((&raw mut (*(sde_crtc)).frame_pending)) as *mut atomic_t))) == ((0 as i32))) {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"crtc%d ts:%lld last pending\n\0".as_ptr()) as *const u8), ((*(crtc)).base).id, ktime_to_ns((*(fevent)).ts));
                    } else {
                        (0 as i32);
                    }
                }
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_crtc_frame_event_work\0".as_ptr()) as *const u8), (3696 as i32), ((-1i128) as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(fevent)).event, (17476 as i32), (3235823343 as u32));
                sde_core_perf_crtc_release_bw(crtc);
            } else {
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_crtc_frame_event_work\0".as_ptr()) as *const u8), (3700 as i32), (4 as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(fevent)).event, (21845 as i32), (3235823343 as u32));
            }
        }
    }
    if ((((((*(fevent)).event) as u64)) & ((8 as u64)))) != 0 {
        trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"signal_release_fence\0".as_ptr()) as *const u8), (0 as i32));
        sde_fence_signal((*(sde_crtc)).output_fence, (*(fevent)).ts, (((if ((((((*(fevent)).event) as u64)) & ((2 as u64)))) != 0 { (2 as i32) } else { (0 as i32) })) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl));
        _sde_crtc_frame_done_notify(crtc, fevent);
        trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"signal_release_fence\0".as_ptr()) as *const u8), (0 as i32));
    }
    if ((((((*(fevent)).event) as u64)) & ((16 as u64)))) != 0 {
        if !((*(sde_crtc)).retire_frame_event_sf).is_null() {
            (*(sde_crtc)).retire_frame_event_time = (*(fevent)).ts;
            sysfs_notify_dirent((*(sde_crtc)).retire_frame_event_sf);
        }
        _sde_crtc_retire_event((*(fevent)).connector, (*(fevent)).ts, (((if ((((((*(fevent)).event) as u64)) & ((2 as u64)))) != 0 { (2 as i32) } else { (0 as i32) })) as u32));
    }
    if ((((((*(fevent)).event) as u64)) & ((4 as u64)))) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]crtc%d ts:%lld received panel dead event\n\0".as_ptr()) as *const u8), ((b"sde_crtc_frame_event_work\0".as_ptr()) as *const u8), (3727 as i32), ((*(crtc)).base).id, ktime_to_ns((*(fevent)).ts)) };
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(sde_crtc)).event_spin_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    list_add_tail((((&raw mut (*(fevent)).list)) as *mut list_head), (((&raw mut (*(sde_crtc)).frame_event_list)) as *mut list_head));
    spin_unlock_irqrestore((((&raw mut (*(sde_crtc)).event_spin_lock)) as *mut spinlock), flags);
    trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"crtc_frame_event\0".as_ptr()) as *const u8), (0 as i32));
}

// source line 3735
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_crtc_complete_commit(mut crtc: *mut drm_crtc, mut old_state: *mut drm_crtc_state) {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut splash_display: *mut sde_splash_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_splash_display);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut encoder: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut cont_splash_enabled: bool = ((0 as i32)) != 0;
    let mut i: i32 = 0 as i32;
    let mut power_on: u32 = (((1 as i32)) as u32);
    if (((!(!(crtc).is_null()))) || ((!(!((*(crtc)).state).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid crtc\n\0".as_ptr()) as *const u8), ((b"sde_crtc_complete_commit\0".as_ptr()) as *const u8), (3747 as i32)) };
        return;
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_crtc_complete_commit\0".as_ptr()) as *const u8), (3752 as i32), (4 as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (3235823343 as u32));
    sde_kms = _sde_crtc_get_kms(crtc);
    if (!(!(sde_kms).is_null())) {
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            splash_display = (((((((&raw mut ((*(sde_kms)).splash_data).splash_display)) as *mut sde_splash_display)).wrapping_offset((i) as isize))) as *mut sde_splash_display);
            if ((((((((*(splash_display)).cont_splash_enabled) as i32)) != 0) && (!((*(splash_display)).encoder).is_null()))) && (((crtc) == ((*((*(splash_display)).encoder)).crtc)))) {
                cont_splash_enabled = ((1 as i32)) != 0;
            }
        }
    }
    if !((*(sde_crtc)).cesta_client).is_null() {
        {
            encoder = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(encoder)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; encoder = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(encoder)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                if (!(((((*((*(crtc)).state)).encoder_mask) & (drm_encoder_mask(((encoder) as *const drm_encoder))))) != 0)) {
                } else {
                    if sde_encoder_in_clone_mode(encoder) {
                        continue '__kf_loop_2;
                    }
                    sde_encoder_complete_commit(encoder);
                }
            }
        }
    } else {
        sde_core_perf_crtc_update(crtc, (((2 as i32)) as u32));
    }
    if (((((((drm_crtc_state::__bf_get_active_changed((((*(crtc)).state) as *const drm_crtc_state))) as i32)) != 0) || ((((cont_splash_enabled) as i32)) != 0))) && (((((*((*(crtc)).state)).active) as i32)) != 0)) {
        sde_crtc_event_notify(crtc, (2147483650 as u32), (((((&raw mut (power_on))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
    }
    (*(sde_crtc)).kickoff_in_progress = ((0 as i32)) != 0;
}

// source line 3787
unsafe extern "C" fn _sde_crtc_set_input_fence_timeout(mut cstate: *mut sde_crtc_state) {
    if (!(!(cstate).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid cstate\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_set_input_fence_timeout\0".as_ptr()) as *const u8), (3790 as i32)) };
        return;
    }
    (*(cstate)).input_fence_timeout_ns = (if ((!(cstate).is_null()) && (true)) { ((*((((&raw mut (*(cstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((5 as i32)) as isize))).value } else { (0 as u64) });
    { let __lp = ((&raw mut (*(cstate)).input_fence_timeout_ns)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_mul((((1000000 as i64)) as u64)); *__lp = __nv; __nv };
}

// source line 3798
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _sde_crtc_clear_dim_layers_v1(mut state: *mut drm_crtc_state) {
    let mut i: u32 = 0 as u32;
    let mut cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    if (!(!(state).is_null())) {
        return;
    }
    cstate = { {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(cstate)).num_dim_layers))) { break '__kf_loop_1; }
            memset((((((((((&raw mut (*(cstate)).dim_layer)) as *mut sde_hw_dim_layer)).wrapping_offset((i) as isize))) as *mut sde_hw_dim_layer)) as *mut core::ffi::c_void), (0 as i32), (32u64));
        }
    }
    (*(cstate)).num_dim_layers = (0 as u32);
}

// source line 3819
unsafe extern "C" fn _sde_crtc_set_dim_layer_v1(mut crtc: *mut drm_crtc, mut cstate: *mut sde_crtc_state, mut usr_ptr: *mut core::ffi::c_void) {
    let mut dim_layer_v1: sde_drm_dim_layer_v1 = core::mem::zeroed::<sde_drm_dim_layer_v1>();
    let mut user_cfg: *mut sde_drm_dim_layer_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_drm_dim_layer_cfg);
    let mut dim_layer: *mut sde_hw_dim_layer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_dim_layer);
    let mut count: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    '__lbl_clear: {
        if (((!(!(crtc).is_null()))) || ((!(!(cstate).is_null())))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid crtc or cstate\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_set_dim_layer_v1\0".as_ptr()) as *const u8), (3829 as i32)) };
            return;
        }
        dim_layer = (((&raw mut (*(cstate)).dim_layer)) as *mut sde_hw_dim_layer);
        if (!(!(usr_ptr).is_null())) {
            _sde_crtc_clear_dim_layers_v1((((&raw mut (*(cstate)).base)) as *mut drm_crtc_state));
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"dim_layer data removed\n\0".as_ptr()) as *const u8));
                } else {
                    (0 as i32);
                }
            }
            break '__lbl_clear;
        }
        kms = _sde_crtc_get_kms(crtc);
        if (((!(!(kms).is_null()))) || ((!(!((*(kms)).catalog).is_null())))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid kms\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_set_dim_layer_v1\0".as_ptr()) as *const u8), (3843 as i32)) };
            return;
        }
        if (copy_from_user((((((&raw mut (dim_layer_v1))) as *mut sde_drm_dim_layer_v1)) as *mut core::ffi::c_void), ((usr_ptr) as *const core::ffi::c_void), (228u64))) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to copy dim_layer data\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_set_dim_layer_v1\0".as_ptr()) as *const u8), (3848 as i32)) };
            return;
        }
        count = (dim_layer_v1).num_layers;
        if ((count) > ((((7 as i32)) as u32))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid number of dim_layers:%d\0".as_ptr()) as *const u8), ((b"_sde_crtc_set_dim_layer_v1\0".as_ptr()) as *const u8), (3854 as i32), count) };
            return;
        }
        (*(cstate)).num_dim_layers = count;
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (count))) { break '__kf_loop_1; }
                user_cfg = (((((((&raw mut (dim_layer_v1).layer_cfg)) as *mut sde_drm_dim_layer_cfg)).wrapping_offset((i) as isize))) as *mut sde_drm_dim_layer_cfg);
                ((*(dim_layer).wrapping_offset((i) as isize))).flags = (*(user_cfg)).flags;
                ((*(dim_layer).wrapping_offset((i) as isize))).stage = (if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(kms)).catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((13 as i32)) as u64), (((((&raw mut (*((*(kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((13 as i32)) as u64), (((((&raw mut (*((*(kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 { (*(user_cfg)).stage } else { (((*(user_cfg)).stage).wrapping_add((((1 as i32)) as u32))) });
                (((*(dim_layer).wrapping_offset((i) as isize))).rect).x = ((*(user_cfg)).rect).x1;
                (((*(dim_layer).wrapping_offset((i) as isize))).rect).y = ((*(user_cfg)).rect).y1;
                (((*(dim_layer).wrapping_offset((i) as isize))).rect).w = ((((((((*(user_cfg)).rect).x2) as i32)).wrapping_sub(((((*(user_cfg)).rect).x1) as i32)))) as u16);
                (((*(dim_layer).wrapping_offset((i) as isize))).rect).h = ((((((((*(user_cfg)).rect).y2) as i32)).wrapping_sub(((((*(user_cfg)).rect).y1) as i32)))) as u16);
                ((*(dim_layer).wrapping_offset((i) as isize))).color_fill = { let mut __init: sde_mdss_color = core::mem::zeroed();
__init.color_0 = ((*(user_cfg)).color_fill).color_0;
__init.color_1 = ((*(user_cfg)).color_fill).color_1;
__init.color_2 = ((*(user_cfg)).color_fill).color_2;
__init.color_3 = ((*(user_cfg)).color_fill).color_3;
__init };
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"dim_layer[%d] - flags:%d, stage:%d\n\0".as_ptr()) as *const u8), i, ((*(dim_layer).wrapping_offset((i) as isize))).flags, ((*(dim_layer).wrapping_offset((i) as isize))).stage);
                    } else {
                        (0 as i32);
                    }
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b" rect:{%d,%d,%d,%d}, color:{%d,%d,%d,%d}\n\0".as_ptr()) as *const u8), (((((*(dim_layer).wrapping_offset((i) as isize))).rect).x) as i32), (((((*(dim_layer).wrapping_offset((i) as isize))).rect).y) as i32), (((((*(dim_layer).wrapping_offset((i) as isize))).rect).w) as i32), (((((*(dim_layer).wrapping_offset((i) as isize))).rect).h) as i32), (((*(dim_layer).wrapping_offset((i) as isize))).color_fill).color_0, (((*(dim_layer).wrapping_offset((i) as isize))).color_fill).color_1, (((*(dim_layer).wrapping_offset((i) as isize))).color_fill).color_2, (((*(dim_layer).wrapping_offset((i) as isize))).color_fill).color_3);
                    } else {
                        (0 as i32);
                    }
                }
            }
        }
    } // label: clear
    set_bit((((1 as i32)) as i64), (((((&raw mut (*(cstate)).dirty)) as *mut u64)) as *mut u64));
}

// source line 3899
unsafe extern "C" fn _sde_crtc_set_dest_scaler(mut sde_crtc: *mut sde_crtc, mut cstate: *mut sde_crtc_state, mut usr_ptr: *mut core::ffi::c_void) -> i32 {
    let mut ds_data: sde_drm_dest_scaler_data = core::mem::zeroed::<sde_drm_dest_scaler_data>();
    let mut ds_cfg_usr: *mut sde_drm_dest_scaler_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_drm_dest_scaler_cfg);
    let mut scaler_v2: sde_drm_scaler_v2 = core::mem::zeroed::<sde_drm_scaler_v2>();
    let mut scaler_v2_usr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut i: i32 = 0 as i32;
    let mut count: i32 = 0 as i32;
    if (((!(!(sde_crtc).is_null()))) || ((!(!(cstate).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid sde_crtc/state\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_set_dest_scaler\0".as_ptr()) as *const u8), (3910 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"crtc %s\n\0".as_ptr()) as *const u8), (((&raw mut (*(sde_crtc)).name)) as *mut u8));
        } else {
            (0 as i32);
        }
    }
    if (!(!(usr_ptr).is_null())) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"ds data removed\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        return (0 as i32);
    }
    if (copy_from_user((((((&raw mut (ds_data))) as *mut sde_drm_dest_scaler_data)) as *mut core::ffi::c_void), ((usr_ptr) as *const core::ffi::c_void), (136u64))) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]%s:failed to copy dest scaler data from user\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_set_dest_scaler\0".as_ptr()) as *const u8), (3923 as i32), (((&raw mut (*(sde_crtc)).name)) as *mut u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    count = (((ds_data).num_dest_scaler) as i32);
    if (!((count) != 0)) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"no ds data available\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        return (0 as i32);
    }
    if ((count) > ((4 as i32))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]%s: invalid config: num_ds(%d) max(%d)\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_set_dest_scaler\0".as_ptr()) as *const u8), (3935 as i32), (((&raw mut (*(sde_crtc)).name)) as *mut u8), count, (4 as i32)) };
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_crtc_set_dest_scaler\0".as_ptr()) as *const u8), (3936 as i32), ((-1i128) as i32), (if !((((&raw mut (*(sde_crtc)).base)) as *mut drm_crtc)).is_null() { ((*((((&raw mut (*(sde_crtc)).base)) as *mut drm_crtc))).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), count, (60333 as i32), (3235823343 as u32));
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (count))) { break '__kf_loop_1; }
            ds_cfg_usr = (((((((&raw mut (ds_data).ds_cfg)) as *mut sde_drm_dest_scaler_cfg)).wrapping_offset((i) as isize))) as *mut sde_drm_dest_scaler_cfg);
            ((*((((&raw mut (*(cstate)).ds_cfg)) as *mut sde_hw_ds_cfg)).wrapping_offset((i) as isize))).idx = (*(ds_cfg_usr)).index;
            ((*((((&raw mut (*(cstate)).ds_cfg)) as *mut sde_hw_ds_cfg)).wrapping_offset((i) as isize))).flags = (((*(ds_cfg_usr)).flags) as i32);
            ((*((((&raw mut (*(cstate)).ds_cfg)) as *mut sde_hw_ds_cfg)).wrapping_offset((i) as isize))).lm_width = (*(ds_cfg_usr)).lm_width;
            ((*((((&raw mut (*(cstate)).ds_cfg)) as *mut sde_hw_ds_cfg)).wrapping_offset((i) as isize))).lm_height = (*(ds_cfg_usr)).lm_height;
            ((*((((&raw mut (*(cstate)).ds_cfg)) as *mut sde_hw_ds_cfg)).wrapping_offset((i) as isize))).merge_mode = (*(ds_cfg_usr)).merge_mode;
            memset((((((&raw mut (scaler_v2))) as *mut sde_drm_scaler_v2)) as *mut core::ffi::c_void), (0 as i32), (668u64));
            if ((*(ds_cfg_usr)).scaler_cfg) != 0 {
                scaler_v2_usr = (((*(ds_cfg_usr)).scaler_cfg) as *mut core::ffi::c_void);
                if (copy_from_user((((((&raw mut (scaler_v2))) as *mut sde_drm_scaler_v2)) as *mut core::ffi::c_void), ((scaler_v2_usr) as *const core::ffi::c_void), (668u64))) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]%s:scaler: copy from user failed\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_set_dest_scaler\0".as_ptr()) as *const u8), (3958 as i32), (((&raw mut (*(sde_crtc)).name)) as *mut u8)) };
                    return ((22 as i32)).wrapping_neg();
                }
            }
            sde_set_scaler_v2((((&raw mut ((*((((&raw mut (*(cstate)).ds_cfg)) as *mut sde_hw_ds_cfg)).wrapping_offset((i) as isize))).scl3_cfg)) as *mut sde_hw_scaler3_cfg), (((((&raw mut (scaler_v2))) as *mut sde_drm_scaler_v2)) as *const sde_drm_scaler_v2));
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"en(%d)dir(%d)de(%d) src(%dx%d) dst(%dx%d)\n\0".as_ptr()) as *const u8), (scaler_v2).enable, (scaler_v2).dir_en, ((scaler_v2).de).enable, (*((((&raw mut (scaler_v2).src_width)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (scaler_v2).src_height)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (scaler_v2).dst_width, (scaler_v2).dst_height);
                } else {
                    (0 as i32);
                }
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_crtc_set_dest_scaler\0".as_ptr()) as *const u8), (3972 as i32), ((-1i128) as i32), (if !((((&raw mut (*(sde_crtc)).base)) as *mut drm_crtc)).is_null() { ((*((((&raw mut (*(sde_crtc)).base)) as *mut drm_crtc))).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (scaler_v2).enable, (scaler_v2).dir_en, ((scaler_v2).de).enable, (*((((&raw mut (scaler_v2).src_width)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (scaler_v2).src_height)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (scaler_v2).dst_width, (scaler_v2).dst_height, (3235823343 as u32));
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"ds cfg[%d]-ndx(%d) flags(%d) lm(%dx%d) merge_mode(%d)\n\0".as_ptr()) as *const u8), i, (*(ds_cfg_usr)).index, (*(ds_cfg_usr)).flags, (*(ds_cfg_usr)).lm_width, (*(ds_cfg_usr)).lm_height, (*(ds_cfg_usr)).merge_mode);
                } else {
                    (0 as i32);
                }
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_crtc_set_dest_scaler\0".as_ptr()) as *const u8), (3980 as i32), ((-1i128) as i32), (if !((((&raw mut (*(sde_crtc)).base)) as *mut drm_crtc)).is_null() { ((*((((&raw mut (*(sde_crtc)).base)) as *mut drm_crtc))).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), i, (*(ds_cfg_usr)).index, (*(ds_cfg_usr)).flags, (*(ds_cfg_usr)).lm_width, (*(ds_cfg_usr)).lm_height, (*(ds_cfg_usr)).merge_mode, (3235823343 as u32));
        }
    }
    (*(cstate)).num_ds = ((count) as u32);
    set_bit((0 as i64), (((((&raw mut (*(cstate)).dirty)) as *mut u64)) as *mut u64));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_crtc_set_dest_scaler\0".as_ptr()) as *const u8), (3985 as i32), (4 as i32), (if !((((&raw mut (*(sde_crtc)).base)) as *mut drm_crtc)).is_null() { ((*((((&raw mut (*(sde_crtc)).base)) as *mut drm_crtc))).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), count, (3235823343 as u32));
    return (0 as i32);
}

// source line 3990
unsafe extern "C" fn _sde_crtc_check_dest_scaler_lm(mut crtc: *mut drm_crtc, mut mode: *mut drm_display_mode, mut cfg: *mut sde_hw_ds_cfg, mut hdisplay: u32, mut prev_cfg: *mut sde_hw_ds_cfg) -> i32 {
    if (((((((((*(cfg)).lm_width) > (hdisplay))) || ((((*(cfg)).lm_height) > ((((*(mode)).vdisplay) as u32)))))) || ((!(((*(cfg)).lm_width) != 0))))) || ((!(((*(cfg)).lm_height) != 0)))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]crtc%d: lm size[%d,%d] display [%d,%d]\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_check_dest_scaler_lm\0".as_ptr()) as *const u8), (3998 as i32), ((*(crtc)).base).id, (*(cfg)).lm_width, (*(cfg)).lm_height, hdisplay, (((*(mode)).vdisplay) as i32)) };
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_crtc_check_dest_scaler_lm\0".as_ptr()) as *const u8), (4000 as i32), ((-1i128) as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(cfg)).lm_width, (*(cfg)).lm_height, hdisplay, (((*(mode)).vdisplay) as i32), (60333 as i32), (3235823343 as u32));
        return ((7 as i32)).wrapping_neg();
    }
    if ((!(prev_cfg).is_null()) && ((((((*(cfg)).lm_width) != ((*(prev_cfg)).lm_width))) || ((((*(cfg)).lm_height) != ((*(prev_cfg)).lm_height)))))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]crtc%d: uneven lm split [%d,%d], [%d %d]\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_check_dest_scaler_lm\0".as_ptr()) as *const u8), (4009 as i32), ((*(crtc)).base).id, (*(cfg)).lm_width, (*(cfg)).lm_height, (*(prev_cfg)).lm_width, (*(prev_cfg)).lm_height) };
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_crtc_check_dest_scaler_lm\0".as_ptr()) as *const u8), (4012 as i32), ((-1i128) as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(cfg)).lm_width, (*(cfg)).lm_height, (*(prev_cfg)).lm_width, (*(prev_cfg)).lm_height, (60333 as i32), (3235823343 as u32));
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 4019
unsafe extern "C" fn _sde_crtc_check_dest_scaler_cfg(mut crtc: *mut drm_crtc, mut cstate: *mut sde_crtc_state, mut mode: *mut drm_display_mode, mut hw_ds: *mut sde_hw_ds, mut cfg: *mut sde_hw_ds_cfg, mut hdisplay: u32, mut max_in_width: u32, mut max_out_width: u32) -> i32 {
    let mut crtc_state: *mut drm_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc_state);
    let mut c_conn_state: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut conn_roi: sde_rect = { let mut __init: sde_rect = core::mem::zeroed();
__init.x = (0 as u16);
__init };
    let mut crtc_roi: sde_rect = { let mut __init: sde_rect = core::mem::zeroed();
__init.x = (0 as u16);
__init };
    let mut pu_enable: bool = ((0 as i32)) != 0;
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    crtc_state = (((&raw mut (*(cstate)).base)) as *mut drm_crtc_state);
    c_conn_state = _sde_crtc_get_sde_connector_state(crtc, (*(crtc_state)).state);
    if ((c_conn_state) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(c_conn_state)).rois).num_rects) != 0) || ((((*(cstate)).user_roi_list).num_rects) != 0)) {
        sde_kms_rect_merge_rectangles((((((&raw mut (*(c_conn_state)).rois)) as *mut msm_roi_list)) as *const msm_roi_list), (((&raw mut (conn_roi))) as *mut sde_rect));
        sde_kms_rect_merge_rectangles((((((&raw mut (*(cstate)).user_roi_list)) as *mut msm_roi_list)) as *const msm_roi_list), (((&raw mut (crtc_roi))) as *mut sde_rect));
        pu_enable = ((1 as i32)) != 0;
    }
    if ((((((*(cfg)).flags) & ((2 as i32)))) != 0) || (((((*(cfg)).flags) & ((4 as i32)))) != 0)) {
        if (((((((((((((((((*((((&raw mut ((*(cfg)).scl3_cfg).src_width)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) > (max_in_width))) || (((((*(cfg)).scl3_cfg).dst_width) > (max_out_width))))) || ((!(((*((((&raw mut ((*(cfg)).scl3_cfg).src_width)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) != 0))))) || ((!((((*(cfg)).scl3_cfg).dst_width) != 0))))) || ((((((pu_enable) as i32)) != 0) && (((((*(cfg)).scl3_cfg).dst_width) != (hdisplay))))))) || ((((((pu_enable) as i32)) != 0) && (((((*(cfg)).scl3_cfg).dst_height) != ((((conn_roi).h) as u32)))))))) || ((((((pu_enable) as i32)) != 0) && ((((*((((&raw mut ((*(cfg)).scl3_cfg).src_height)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) != ((((crtc_roi).h) as u32)))))))) || ((((!(pu_enable))) && (((((((*(cfg)).scl3_cfg).dst_width) != (hdisplay))) || (((((*(cfg)).scl3_cfg).dst_height) != ((((*(mode)).vdisplay) as u32))))))))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]crtc%d: \0".as_ptr()) as *const u8), ((b"_sde_crtc_check_dest_scaler_cfg\0".as_ptr()) as *const u8), (4065 as i32), ((*(crtc)).base).id) };
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]src_wxh(%dx%d) dst(%dx%d) display(%dx%d)\0".as_ptr()) as *const u8), ((b"_sde_crtc_check_dest_scaler_cfg\0".as_ptr()) as *const u8), (4071 as i32), (*((((&raw mut ((*(cfg)).scl3_cfg).src_width)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut ((*(cfg)).scl3_cfg).src_height)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), ((*(cfg)).scl3_cfg).dst_width, ((*(cfg)).scl3_cfg).dst_height, hdisplay, (((*(mode)).vdisplay) as i32)) };
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]num_mixers(%d) flags(%d) ds-%d: conn_roi(%dx%d)\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_check_dest_scaler_cfg\0".as_ptr()) as *const u8), (4074 as i32), (*(sde_crtc)).num_mixers, (*(cfg)).flags, (((*(hw_ds)).idx).wrapping_sub((((1 as i32)) as u32))), (((conn_roi).w) as i32), (((conn_roi).h) as i32)) };
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]ds_src(%dx%d) crtc_roi (%dx%d) scale_en = %d, DE_en =%d\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_check_dest_scaler_cfg\0".as_ptr()) as *const u8), (4079 as i32), (*(cfg)).lm_width, (*(cfg)).lm_height, (((crtc_roi).w) as i32), (((crtc_roi).h) as i32), ((*(cfg)).scl3_cfg).enable, (((*(cfg)).scl3_cfg).de).enable) };
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_crtc_check_dest_scaler_cfg\0".as_ptr()) as *const u8), (4089 as i32), ((-1i128) as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((*(cfg)).scl3_cfg).enable, (((*(cfg)).scl3_cfg).de).enable, (*(cfg)).flags, max_in_width, max_out_width, (*((((&raw mut ((*(cfg)).scl3_cfg).src_width)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut ((*(cfg)).scl3_cfg).src_height)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), ((*(cfg)).scl3_cfg).dst_width, ((*(cfg)).scl3_cfg).dst_height, hdisplay, (((*(mode)).vdisplay) as i32), (*(sde_crtc)).num_mixers, (((conn_roi).w) as i32), (((conn_roi).h) as i32), (60333 as i32), (3235823343 as u32));
            { let __lp = ((&raw mut (*(cfg)).flags)) as *mut i32; let __old = *__lp; let __nv = (__old & ((!((2 as i32))))); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (*(cfg)).flags)) as *mut i32; let __old = *__lp; let __nv = (__old & ((!((4 as i32))))); *__lp = __nv; __nv };
            return ((22 as i32)).wrapping_neg();
        }
    }
    return (0 as i32);
}

// source line 4102
unsafe extern "C" fn _sde_crtc_check_dest_scaler_validate_ds(mut crtc: *mut drm_crtc, mut sde_crtc: *mut sde_crtc, mut cstate: *mut sde_crtc_state, mut mode: *mut drm_display_mode, mut hw_ds: *mut sde_hw_ds, mut hdisplay: u32, mut num_ds_enable: *mut u32, mut max_in_width: u32, mut max_out_width: u32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut lm_idx: u32 = 0 as u32;
    let mut cfg: *mut sde_hw_ds_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ds_cfg);
    let mut prev_cfg: *mut sde_hw_ds_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ds_cfg);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(cstate)).num_ds))) { break '__kf_loop_1; }
            cfg = (((((((&raw mut (*(cstate)).ds_cfg)) as *mut sde_hw_ds_cfg)).wrapping_offset((i) as isize))) as *mut sde_hw_ds_cfg);
            prev_cfg = (if ((i) > ((0 as i32))) { (((((((&raw mut (*(cstate)).ds_cfg)) as *mut sde_hw_ds_cfg)).wrapping_offset((((i).wrapping_sub((1 as i32)))) as isize))) as *mut sde_hw_ds_cfg) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ds_cfg) });
            lm_idx = (*(cfg)).idx;
            if ((((lm_idx) >= ((*(sde_crtc)).num_mixers))) || (((((i) as u32)) != (lm_idx)))) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]crtc%d: ds_cfg id(%d):idx(%d), flags(%d)\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_check_dest_scaler_validate_ds\0".as_ptr()) as *const u8), (4123 as i32), ((*(crtc)).base).id, i, lm_idx, (*(cfg)).flags) };
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_crtc_check_dest_scaler_validate_ds\0".as_ptr()) as *const u8), (4125 as i32), ((-1i128) as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), i, lm_idx, (*(cfg)).flags, (60333 as i32), (3235823343 as u32));
                return ((22 as i32)).wrapping_neg();
            }
            hw_ds = ((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((lm_idx) as isize))).hw_ds;
            if (((!((max_in_width) != 0))) && ((!((max_out_width) != 0)))) {
                max_in_width = (*((*((*(hw_ds)).scl)).top)).maxinputwidth;
                max_out_width = (*((*((*(hw_ds)).scl)).top)).maxoutputwidth;
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"max DS width [%d,%d] for num_ds = %d\n\0".as_ptr()) as *const u8), max_in_width, max_out_width, (*(cstate)).num_ds);
                    } else {
                        (0 as i32);
                    }
                }
            }
            ret = _sde_crtc_check_dest_scaler_lm(crtc, mode, cfg, hdisplay, prev_cfg);
            if (ret) != 0 {
                return ret;
            }
            ret = _sde_crtc_check_dest_scaler_cfg(crtc, cstate, mode, hw_ds, cfg, hdisplay, max_in_width, max_out_width);
            if (ret) != 0 {
                return ret;
            }
            if ((((*(cfg)).flags) & ((1 as i32)))) != 0 {
                { let __lp = (num_ds_enable) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"ds[%d]: flags[0x%X]\n\0".as_ptr()) as *const u8), (((*(hw_ds)).idx).wrapping_sub((((1 as i32)) as u32))), (*(cfg)).flags);
                } else {
                    (0 as i32);
                }
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_crtc_check_dest_scaler_validate_ds\0".as_ptr()) as *const u8), (4157 as i32), (4 as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*(hw_ds)).idx).wrapping_sub((((1 as i32)) as u32))), (*(cfg)).flags, (3235823343 as u32));
        }
    }
    return (0 as i32);
}

// source line 4163
unsafe extern "C" fn _sde_crtc_check_dest_scaler_data_disable(mut crtc: *mut drm_crtc, mut cstate: *mut sde_crtc_state, mut num_ds_enable: u32) {
    let mut cfg: *mut sde_hw_ds_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ds_cfg);
    let mut i: i32 = 0 as i32;
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"dest scaler status : %d -> %d\n\0".as_ptr()) as *const u8), (*(cstate)).num_ds_enabled, num_ds_enable);
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_crtc_check_dest_scaler_data_disable\0".as_ptr()) as *const u8), (4172 as i32), (4 as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(cstate)).num_ds_enabled, num_ds_enable, (*(cstate)).num_ds, (*((((&raw mut (*(cstate)).dirty)) as *mut u64)).wrapping_offset(((0 as i32)) as isize)), (3235823343 as u32));
    if (((*(cstate)).num_ds_enabled) != (num_ds_enable)) {
        if (!((num_ds_enable) != 0)) {
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(cstate)).num_ds))) { break '__kf_loop_1; }
                    cfg = (((((((&raw mut (*(cstate)).ds_cfg)) as *mut sde_hw_ds_cfg)).wrapping_offset((i) as isize))) as *mut sde_hw_ds_cfg);
                    (*(cfg)).idx = ((i) as u32);
                    (*(cfg)).flags = (2 as i32);
                    ((*(cfg)).scl3_cfg).enable = (0 as u32);
                    (((*(cfg)).scl3_cfg).de).enable = (0 as u32);
                }
            }
        }
        (*(cstate)).num_ds_enabled = num_ds_enable;
        set_bit((0 as i64), (((((&raw mut (*(cstate)).dirty)) as *mut u64)) as *mut u64));
    } else {
        if (!(((*(cstate)).num_ds_enabled) != 0)) {
            clear_bit((0 as i64), (((((&raw mut (*(cstate)).dirty)) as *mut u64)) as *mut u64));
        }
    }
}

// source line 4199
unsafe extern "C" fn _sde_crtc_check_dest_scaler_data(mut crtc: *mut drm_crtc, mut state: *mut drm_crtc_state) -> i32 {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut mode: *mut drm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_display_mode);
    let mut kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut hw_ds: *mut sde_hw_ds = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ds);
    let mut ret: u32 = 0 as u32;
    let mut num_ds_enable: u32 = 0 as u32;
    let mut hdisplay: u32 = 0 as u32;
    let mut num_mixers: u32 = 0 as u32;
    let mut max_in_width: u32 = 0 as u32;
    let mut max_out_width: u32 = 0 as u32;
    '__lbl_end: {
        '__lbl_err: {
            '__lbl_disable: {
                hw_ds = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ds);
                ret = (0 as u32);
                num_ds_enable = (0 as u32);
                hdisplay = (0 as u32);
                max_in_width = (0 as u32);
                max_out_width = (0 as u32);
                if (((!(!(crtc).is_null()))) || ((!(!(state).is_null())))) {
                    return ((22 as i32)).wrapping_neg();
                }
                sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
                cstate = { {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
                kms = _sde_crtc_get_kms(crtc);
                mode = (((&raw mut (*(state)).adjusted_mode)) as *mut drm_display_mode);
                mutex_lock((((&raw mut (*(sde_crtc)).crtc_lock)) as *mut mutex));
                num_mixers = ((sde_crtc_get_num_mixers(cstate, sde_crtc)) as u32);
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"crtc%d\n\0".as_ptr()) as *const u8), ((*(crtc)).base).id);
                    } else {
                        (0 as i32);
                    }
                }
                if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(cstate)).dirty)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(cstate)).dirty)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(cstate)).dirty)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"dest scaler property not set, skip validation\n\0".as_ptr()) as *const u8));
                        } else {
                            (0 as i32);
                        }
                    }
                    break '__lbl_end;
                }
                if (((!(!(kms).is_null()))) || ((!(!((*(kms)).catalog).is_null())))) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]crtc%d: invalid parameters\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_check_dest_scaler_data\0".as_ptr()) as *const u8), (4230 as i32), ((*(crtc)).base).id) };
                    ret = ((((22 as i32)).wrapping_neg()) as u32);
                    break '__lbl_end;
                }
                if (!(((*((((&raw mut (*((*(kms)).catalog)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).has_dest_scaler)) {
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"dest scaler feature not supported\n\0".as_ptr()) as *const u8));
                        } else {
                            (0 as i32);
                        }
                    }
                    break '__lbl_end;
                }
                if (!((num_mixers) != 0)) {
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"mixers not allocated\n\0".as_ptr()) as *const u8));
                        } else {
                            (0 as i32);
                        }
                    }
                    break '__lbl_end;
                }
                ret = ((_sde_validate_hw_resources(sde_crtc, cstate)) as u32);
                if (ret) != 0 {
                    break '__lbl_err;
                }
                if (((((*(cstate)).num_ds) > ((*((*(kms)).catalog)).ds_count))) || ((((((*(cstate)).num_ds) != (num_mixers))) && ((((((*((((&raw mut (*(cstate)).ds_cfg)) as *mut sde_hw_ds_cfg)).wrapping_offset(((0 as i32)) as isize))).flags) & ((1 as i32)))) != 0)))) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]crtc%d: num_ds(%d), hw_ds_cnt(%d) flags(%d)\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_check_dest_scaler_data\0".as_ptr()) as *const u8), (4259 as i32), ((*(crtc)).base).id, (*(cstate)).num_ds, (*((*(kms)).catalog)).ds_count, ((*((((&raw mut (*(cstate)).ds_cfg)) as *mut sde_hw_ds_cfg)).wrapping_offset(((0 as i32)) as isize))).flags) };
                    ret = ((((22 as i32)).wrapping_neg()) as u32);
                    break '__lbl_err;
                }
                if (!((((((*((((&raw mut (*(cstate)).ds_cfg)) as *mut sde_hw_ds_cfg)).wrapping_offset(((0 as i32)) as isize))).flags) & ((1 as i32)))) != 0)) {
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"disable dest scaler, num(%d) flags(%d)\n\0".as_ptr()) as *const u8), (*(cstate)).num_ds, ((*((((&raw mut (*(cstate)).ds_cfg)) as *mut sde_hw_ds_cfg)).wrapping_offset(((0 as i32)) as isize))).flags);
                        } else {
                            (0 as i32);
                        }
                    }
                    break '__lbl_disable;
                }
                hdisplay = { let __a: u32 = (((*(mode)).hdisplay) as u32); let __b: u32 = num_mixers; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                ret = ((_sde_crtc_check_dest_scaler_validate_ds(crtc, sde_crtc, cstate, mode, hw_ds, hdisplay, (((&raw mut (num_ds_enable))) as *mut u32), max_in_width, max_out_width)) as u32);
                if (ret) != 0 {
                    break '__lbl_err;
                }
            } // label: disable
            _sde_crtc_check_dest_scaler_data_disable(crtc, cstate, num_ds_enable);
            break '__lbl_end;
        } // label: err
        clear_bit((0 as i64), (((((&raw mut (*(cstate)).dirty)) as *mut u64)) as *mut u64));
    } // label: end
    mutex_unlock((((&raw mut (*(sde_crtc)).crtc_lock)) as *mut mutex));
    return ((ret) as i32);
    0 as i32
}

// source line 4295
unsafe extern "C" fn _sde_crtc_get_hw_ctl(mut drm_crtc: *mut drm_crtc) -> *mut sde_hw_ctl {
    let mut sde_crtc: *mut sde_crtc = { {
}
(((((((drm_crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    if (((!(!(sde_crtc).is_null()))) || ((!(!(((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset(((0 as i32)) as isize))).hw_ctl).is_null())))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"invalid crtc params %d\n\0".as_ptr()) as *const u8), (((!(!(sde_crtc).is_null()))) as i32));
            } else {
                (0 as i32);
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    }
    return ((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset(((0 as i32)) as isize))).hw_ctl;
}

// source line 4308
unsafe extern "C" fn _sde_plane_get_input_hw_fence(mut plane: *mut drm_plane) -> *mut dma_fence {
    let mut fence: *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    let mut psde: *mut sde_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane);
    let mut pstate: *mut sde_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane_state);
    let mut input_fence: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut input_hw_fence: *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    let mut array: *mut dma_fence_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence_array);
    let mut spec_fence: *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    let mut i: i32 = 0 as i32;
    let mut spec_hw_fence: bool = false;
    '__lbl_exit: {
        input_hw_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
        array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence_array);
        spec_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
        if (((!(!(plane).is_null()))) || ((!(!((*(plane)).state).is_null())))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid input %d\n\0".as_ptr()) as *const u8), ((b"_sde_plane_get_input_hw_fence\0".as_ptr()) as *const u8), (4321 as i32), (((!(!(plane).is_null()))) as i32)) };
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
        }
        psde = { {
}
(((((((plane) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane) };
        pstate = { {
}
((((((((*(plane)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) };
        input_fence = (*(pstate)).input_fence;
        if !(input_fence).is_null() {
            fence = (((*(pstate)).input_fence) as *mut dma_fence);
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(fence)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((16 as i32)) as u64), (((((&raw mut (*(fence)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((16 as i32)) as u64), (((((&raw mut (*(fence)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                spec_hw_fence = ((0 as i32)) != 0;
                array = { {
}
(((((((fence) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dma_fence_array) };
                if IS_ERR_OR_NULL(((array) as *const core::ffi::c_void)) {
                    break '__lbl_exit;
                }
                if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(fence)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((17 as i32)) as u64), (((((&raw mut (*(fence)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((17 as i32)) as u64), (((((&raw mut (*(fence)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                    if ((spec_sync_wait_bind_array(array, (((84 as i32)) as u32))) < ((0 as i32))) {
                        break '__lbl_exit;
                    }
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < ((*(array)).num_fences))) { break '__kf_loop_1; }
                        spec_fence = (*((*(array)).fences).wrapping_offset((i) as isize));
                        if (((!(IS_ERR_OR_NULL(((spec_fence) as *const core::ffi::c_void))))) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(spec_fence)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((31 as i32)) as u64), (((((&raw mut (*(spec_fence)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((31 as i32)) as u64), (((((&raw mut (*(spec_fence)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                            spec_hw_fence = ((1 as i32)) != 0;
                        } else {
                            spec_hw_fence = ((0 as i32)) != 0;
                            break '__kf_loop_1;
                        }
                    }
                }
                if spec_hw_fence {
                    input_hw_fence = fence;
                }
            } else {
                if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(fence)).flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((31 as i32)) as u64), (((((&raw mut (*(fence)).flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((31 as i32)) as u64), (((((&raw mut (*(fence)).flags)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                    input_hw_fence = fence;
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            rcu_read_lock();
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"input hwfence ctx:%llu seqno:%llu f:0x%lx timeline:%s\n\0".as_ptr()) as *const u8), (*(fence)).context, (*(fence)).seqno, (*(fence)).flags, dma_fence_timeline_name(fence));
                            rcu_read_unlock();
                        } else {
                            (0 as i32);
                        }
                    }
                }
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_plane_get_input_hw_fence\0".as_ptr()) as *const u8), (4371 as i32), (4 as i32), (if !(plane).is_null() { ((*(plane)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(fence)).flags, (3235823343 as u32));
        }
    } // label: exit
    return input_hw_fence;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence)
}

// source line 4388
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_crtc_sw_fence_error_handle(mut crtc: *mut drm_crtc, mut err_status: i32) -> i32 {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut drm_encoder: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut handle_sw_fence_error_flag: bool = false;
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut hw_ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut entry: *mut msm_fence_error_client_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_fence_error_client_entry);
    let mut rc: i32 = (0 as i32);
    if (!(!(crtc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid crtc\n\0".as_ptr()) as *const u8), ((b"sde_crtc_sw_fence_error_handle\0".as_ptr()) as *const u8), (4400 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    handle_sw_fence_error_flag = ((if ((!({ {
}
((((((((*(crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) }).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
((((((((*(crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((27 as i32)) as isize))).value } else { (0 as u64) })) != 0;
    if (((!(handle_sw_fence_error_flag))) || (((err_status) >= ((0 as i32))))) {
        return (0 as i32);
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_crtc_sw_fence_error_handle\0".as_ptr()) as *const u8), (4410 as i32), ((-1i128) as i32), ((handle_sw_fence_error_flag) as i32), err_status, (3235823343 as u32));
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    (*(sde_crtc)).input_fence_status = err_status;
    (*(sde_crtc)).handle_fence_error_bw_update = ((1 as i32)) != 0;
    {
        drm_encoder = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(drm_encoder)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; drm_encoder = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(drm_encoder)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(((((*((*(crtc)).state)).encoder_mask) & (drm_encoder_mask(((drm_encoder) as *const drm_encoder))))) != 0)) {
            } else {
                if sde_crtc_state_in_clone_mode(drm_encoder, (*(crtc)).state) {
                    continue '__kf_loop_1;
                }
                rc = sde_encoder_handle_dma_fence_out_of_order(drm_encoder);
                if (rc) != 0 {
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"Dma fence out of order failed, rc = %d\n\0".as_ptr()) as *const u8), rc);
                        } else {
                            (0 as i32);
                        }
                    }
                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_crtc_sw_fence_error_handle\0".as_ptr()) as *const u8), (4424 as i32), ((-1i128) as i32), rc, (60333 as i32), (3235823343 as u32));
                }
            }
        }
    }
    hw_ctl = _sde_crtc_get_hw_ctl(crtc);
    sde_kms = _sde_crtc_get_kms(crtc);
    if (((((!(!(sde_kms).is_null()))) || ((!(!((*(sde_kms)).dev).is_null()))))) || ((!(!((*((*(sde_kms)).dev)).dev_private).is_null())))) {
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_crtc_sw_fence_error_handle\0".as_ptr()) as *const u8), (4431 as i32), ((-1i128) as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (60333 as i32), (3235823343 as u32));
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"invalid parameters\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    r#priv = (((*((*(sde_kms)).dev)).dev_private) as *mut msm_drm_private);
    {
        entry = { {
}
((((((((*((((&raw mut (*(r#priv)).fence_error_client_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_fence_error_client_entry) };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut msm_fence_error_client_entry = { {
}
(((((((((*(entry)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_fence_error_client_entry) }; entry = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(r#priv)).fence_error_client_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            if (!((((*(entry)).ops).fence_error_handle_submodule).is_some())) {
                continue '__kf_loop_2;
            }
            rc = ((((*(entry)).ops).fence_error_handle_submodule).unwrap_unchecked())(((hw_ctl) as *mut core::ffi::c_void), (*(entry)).data);
            if (rc) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]fence_error_handle_submodule failed for device: %d\n\0".as_ptr()) as *const u8), ((b"sde_crtc_sw_fence_error_handle\0".as_ptr()) as *const u8), (4446 as i32), (*((*(entry)).dev)).id) };
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_crtc_sw_fence_error_handle\0".as_ptr()) as *const u8), (4447 as i32), ((-1i128) as i32), (*((*(entry)).dev)).id, rc, (60333 as i32), (3235823343 as u32));
            }
        }
    }
    return rc;
}

// source line 4469
unsafe extern "C" fn _sde_crtc_fences_wait_list(mut crtc: *mut drm_crtc, mut use_hw_fences: bool, mut dma_hw_fences: *mut *mut dma_fence, mut max_hw_fences: i32) -> i32 {
    let mut plane: *mut drm_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane);
    let mut num_hw_fences: u32 = (0 as u32);
    let mut kt_end: i64 = 0 as i64;
    let mut kt_wait: i64 = 0 as i64;
    let mut wait_ms: u32 = (((1 as i32)) as u32);
    let mut msm_mode: *mut msm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_display_mode);
    let mut mode_switch: bool = false;
    let mut i: i32 = 0 as i32;
    let mut status: i32 = (0 as i32);
    let mut rc: i32 = (0 as i32);
    msm_mode = sde_crtc_get_msm_mode((*(crtc)).state);
    mode_switch = msm_is_mode_seamless_poms(((msm_mode) as *const msm_display_mode));
    kt_end = ((((((ktime_get()) as u64)).wrapping_add((*({ {
}
((((((((*(crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) })).input_fence_timeout_ns))) as i64);
    {
        plane = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).plane_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_plane) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_plane = { {
}
(((((((((*(plane)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_plane) }; plane = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(plane)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).plane_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(((((*((*(crtc)).state)).plane_mask) & (drm_plane_mask(((plane) as *const drm_plane))))) != 0)) {
            } else {
                if (((((use_hw_fences) as i32)) != 0) && ((!(mode_switch)))) {
                    (*(dma_hw_fences).wrapping_offset((num_hw_fences) as isize)) = _sde_plane_get_input_hw_fence(plane);
                    if ((!((*(dma_hw_fences).wrapping_offset((num_hw_fences) as isize))).is_null()) && (((num_hw_fences) < (((max_hw_fences) as u32))))) {
                        let mut repeated_fence: bool = ((0 as i32)) != 0;
                        {
                            i = ((((num_hw_fences).wrapping_sub((((1 as i32)) as u32)))) as i32);
                            let mut __kf_first_2: bool = true;
                            '__kf_loop_2: loop {
                                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                                if !(((i) >= ((0 as i32)))) { break '__kf_loop_2; }
                                if (((*(dma_hw_fences).wrapping_offset((i) as isize))) == ((*(dma_hw_fences).wrapping_offset((num_hw_fences) as isize)))) {
                                    repeated_fence = ((1 as i32)) != 0;
                                    break '__kf_loop_2;
                                }
                            }
                        }
                        if repeated_fence {
                            (*(dma_hw_fences).wrapping_offset((num_hw_fences) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
                        } else {
                            { let __old = num_hw_fences; let __nv = (__old).wrapping_add(1); num_hw_fences = __nv; __old };
                        }
                        continue '__kf_loop_1;
                    }
                }
                '__kf_loop_3: loop {
                    '__kf_dw_3: {
                        kt_wait = ((kt_end).wrapping_sub(ktime_get()));
                        if ((ktime_compare(kt_wait, ktime_set((0 as i64), (0 as u64)))) >= ((0 as i32))) {
                            wait_ms = ((ktime_to_ms(kt_wait)) as u32);
                        } else {
                            wait_ms = (0 as u32);
                        }
                        rc = sde_plane_wait_input_fence(plane, wait_ms, (((&raw mut (status))) as *mut i32));
                    }
                    if !((((wait_ms) != 0) && (((rc) == (((512 as i32)).wrapping_neg()))))) { break '__kf_loop_3; }
                }
            }
        }
    }
    sde_crtc_sw_fence_error_handle(crtc, status);
    return ((num_hw_fences) as i32);
}

// source line 4541
#[inline(always)]
unsafe extern "C" fn _is_vid_power_on_frame(mut crtc: *mut drm_crtc) -> bool {
    let mut sde_crtc: *mut sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    let mut is_vid_mode: bool = sde_encoder_check_curr_mode(((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset(((0 as i32)) as isize))).encoder, (((1 as i32)) as u32));
    return (((((is_vid_mode) as i32)) != 0) && ((((sde_crtc_is_power_on_frame(crtc)) as i32)) != 0));
}

// source line 4556
unsafe extern "C" fn _sde_crtc_wait_for_fences(mut crtc: *mut drm_crtc) -> bool {
    let mut sde_crtc: *mut sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    let mut encoder: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut ipcc_input_signal_wait: bool = ((0 as i32)) != 0;
    let mut dma_hw_fences: [*mut dma_fence; 24] = { let mut __init: [*mut dma_fence; 24] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
__init };
    let mut num_hw_fences: i32 = (0 as i32);
    let mut hw_ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    let mut input_hw_fences_enable: bool = false;
    let mut sde_kms: *mut sde_kms = _sde_crtc_get_kms(crtc);
    let mut ret: i32 = 0 as i32;
    let mut vm_req: u32 = 0 as u32;
    let mut disable_hw_fences: bool = ((0 as i32)) != 0;
    let mut trigger_sw_override: bool = ((0 as i32)) != 0;
    let mut video_psr_support: bool = ((0 as i32)) != 0;
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"\n\0".as_ptr()) as *const u8));
        } else {
            (0 as i32);
        }
    }
    if (((((!(!(crtc).is_null()))) || ((!(!((*(crtc)).state).is_null()))))) || ((!(!(sde_kms).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid crtc/state %pK\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_wait_for_fences\0".as_ptr()) as *const u8), (4575 as i32), crtc) };
        return ((0 as i32)) != 0;
    }
    hw_ctl = _sde_crtc_get_hw_ctl(crtc);
    trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"plane_wait_input_fence\0".as_ptr()) as *const u8), (0 as i32));
    trigger_sw_override = ((((((*((*(sde_kms)).catalog)).is_vrr_hw_fence_enable) as i32)) != 0) && ((!(((*((*(sde_kms)).catalog)).hw_fence_rev) != 0))));
    if (((((trigger_sw_override) as i32)) != 0) && ((((((!(!(hw_ctl).is_null()))) || ((!((((*(hw_ctl)).ops).hw_fence_trigger_sw_override).is_some()))))) || (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_crtc)).hwfence_features_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(sde_crtc)).hwfence_features_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(sde_crtc)).hwfence_features_mask)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid trigger_sw_override hw_ctl:0x%pK op:0x%pK mask:0x%lx\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_wait_for_fences\0".as_ptr()) as *const u8), (4588 as i32), hw_ctl, (if !(hw_ctl).is_null() { ((*(hw_ctl)).ops).hw_fence_trigger_sw_override } else { (Option::<unsafe extern "C" fn(*mut sde_hw_ctl)>::None) }), (*((((&raw mut (*(sde_crtc)).hwfence_features_mask)) as *mut u64)))) };
        return ((0 as i32)) != 0;
    }
    {
        encoder = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(encoder)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; encoder = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(encoder)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(((((*((*(crtc)).state)).encoder_mask) & (drm_encoder_mask(((encoder) as *const drm_encoder))))) != 0)) {
            } else {
                if sde_encoder_in_clone_mode(encoder) {
                    continue '__kf_loop_1;
                }
                if sde_encoder_is_built_in_display(encoder) {
                    video_psr_support = sde_encoder_is_psr_supported(encoder);
                    break '__kf_loop_1;
                }
            }
        }
    }
    if (!(video_psr_support)) {
        vm_req = (((if ((!({ {
}
((((((((*(crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) }).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
((((((((*(crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((24 as i32)) as isize))).value } else { (0 as u64) })) as u32);
        if ((vm_req) == ((((1 as i32)) as u32))) {
            disable_hw_fences = ((1 as i32)) != 0;
        }
    }
    if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_crtc)).hwfence_features_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(sde_crtc)).hwfence_features_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(sde_crtc)).hwfence_features_mask)) as *mut u64)) as *const u64))) as i32) })) != 0) || ((((trigger_sw_override) as i32)) != 0)) {
        ret = sde_fence_update_input_hw_fence_signal(hw_ctl, (*(sde_kms)).debugfs_hw_fence, (*(sde_kms)).hw_mdp, disable_hw_fences, trigger_sw_override);
        ipcc_input_signal_wait = ((ret) == ((0 as i32)));
    }
    input_hw_fences_enable = (((((ipcc_input_signal_wait) as i32)) != 0) && ((!(_is_vid_power_on_frame(crtc)))));
    num_hw_fences = _sde_crtc_fences_wait_list(crtc, input_hw_fences_enable, (((((((&raw mut (dma_hw_fences))) as *mut *mut dma_fence)).wrapping_offset(((0 as i32)) as isize))) as *mut *mut dma_fence), (24 as i32));
    if ((((num_hw_fences) > ((0 as i32)))) && (((num_hw_fences) <= ((24 as i32))))) {
        ret = sde_fence_register_hw_fences_wait(hw_ctl, (((&raw mut (dma_hw_fences))) as *mut *mut dma_fence), ((num_hw_fences) as u32));
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to register for hw-fence wait, will wait in sw\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_wait_for_fences\0".as_ptr()) as *const u8), (4630 as i32)) };
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_crtc_wait_for_fences\0".as_ptr()) as *const u8), (4632 as i32), ((-1i128) as i32), (60333 as i32), num_hw_fences, (if !(hw_ctl).is_null() { (((*(hw_ctl)).idx).wrapping_sub((1 as i32))) } else { ((1 as i32)).wrapping_neg() }), (3235823343 as u32));
            num_hw_fences = _sde_crtc_fences_wait_list(crtc, ((0 as i32)) != 0, (((((((&raw mut (dma_hw_fences))) as *mut *mut dma_fence)).wrapping_offset(((0 as i32)) as isize))) as *mut *mut dma_fence), (24 as i32));
        }
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"hfence_enable:%d no_override:%d ctl:%d wait_ipcc:%d num_hfences:%d\n\0".as_ptr()) as *const u8), ((input_hw_fences_enable) as i32), (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_crtc)).hwfence_features_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(sde_crtc)).hwfence_features_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(sde_crtc)).hwfence_features_mask)) as *mut u64)) as *const u64))) as i32) }), (if !(hw_ctl).is_null() { (((*(hw_ctl)).idx).wrapping_sub((1 as i32))) } else { ((1 as i32)).wrapping_neg() }), ((ipcc_input_signal_wait) as i32), num_hw_fences);
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_crtc_wait_for_fences\0".as_ptr()) as *const u8), (4646 as i32), ((-1i128) as i32), ((input_hw_fences_enable) as i32), (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_crtc)).hwfence_features_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(sde_crtc)).hwfence_features_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(sde_crtc)).hwfence_features_mask)) as *mut u64)) as *const u64))) as i32) }), ((ipcc_input_signal_wait) as i32), num_hw_fences, (if !(hw_ctl).is_null() { (((*(hw_ctl)).idx).wrapping_sub((1 as i32))) } else { ((1 as i32)).wrapping_neg() }), (3235823343 as u32));
    { let __old = trigger_sw_override; let __nv = (__old | ((((((((((ipcc_input_signal_wait) as i32)) != 0) && ((!((num_hw_fences) != 0))))) && ((((*(hw_ctl)).ops).hw_fence_trigger_sw_override).is_some()))) && ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_crtc)).hwfence_features_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(sde_crtc)).hwfence_features_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(sde_crtc)).hwfence_features_mask)) as *mut u64)) as *const u64))) as i32) })) != 0)))))); trigger_sw_override = __nv; __nv };
    if trigger_sw_override {
        ((((*(hw_ctl)).ops).hw_fence_trigger_sw_override).unwrap_unchecked())(hw_ctl);
    }
    trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"plane_wait_input_fence\0".as_ptr()) as *const u8), (0 as i32));
    return ((if (num_hw_fences) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
}

// source line 4661
unsafe extern "C" fn _sde_crtc_setup_mixer_for_encoder(mut crtc: *mut drm_crtc, mut enc: *mut drm_encoder) {
    let mut sde_crtc: *mut sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    let mut sde_kms: *mut sde_kms = _sde_crtc_get_kms(crtc);
    let mut rm: *mut sde_rm = (((&raw mut (*(sde_kms)).rm)) as *mut sde_rm);
    let mut mixer: *mut sde_crtc_mixer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_mixer);
    let mut last_valid_ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    let mut i: i32 = 0 as i32;
    let mut lm_iter: sde_rm_hw_iter = core::mem::zeroed::<sde_rm_hw_iter>();
    let mut ctl_iter: sde_rm_hw_iter = core::mem::zeroed::<sde_rm_hw_iter>();
    let mut dspp_iter: sde_rm_hw_iter = core::mem::zeroed::<sde_rm_hw_iter>();
    let mut ds_iter: sde_rm_hw_iter = core::mem::zeroed::<sde_rm_hw_iter>();
    sde_rm_init_hw_iter((((&raw mut (lm_iter))) as *mut sde_rm_hw_iter), ((*(enc)).base).id, (((2 as i32)) as u32));
    sde_rm_init_hw_iter((((&raw mut (ctl_iter))) as *mut sde_rm_hw_iter), ((*(enc)).base).id, (((5 as i32)) as u32));
    sde_rm_init_hw_iter((((&raw mut (dspp_iter))) as *mut sde_rm_hw_iter), ((*(enc)).base).id, (((3 as i32)) as u32));
    sde_rm_init_hw_iter((((&raw mut (ds_iter))) as *mut sde_rm_hw_iter), ((*(enc)).base).id, (((4 as i32)) as u32));
    {
        i = (((*(sde_crtc)).num_mixers) as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((8 as u64)))) { break '__kf_loop_1; }
            mixer = (((((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))) as *mut sde_crtc_mixer);
            if (!(sde_rm_get_hw(rm, (((&raw mut (lm_iter))) as *mut sde_rm_hw_iter)))) {
                break '__kf_loop_1;
            }
            (*(mixer)).hw_lm = to_sde_hw_mixer((lm_iter).hw);
            (*(mixer)).is_lb_mixer = ((0 as i32)) != 0;
            if sde_encoder_is_loopback_display(enc) {
                (*(mixer)).hw_ctl = sde_get_primary_ctl_in_lb((*(crtc)).state);
                last_valid_ctl = (*(mixer)).hw_ctl;
                { let __lp = ((&raw mut (*(sde_crtc)).num_ctls)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                (*(mixer)).is_lb_mixer = ((1 as i32)) != 0;
            } else {
                if (!(sde_rm_get_hw(rm, (((&raw mut (ctl_iter))) as *mut sde_rm_hw_iter)))) {
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"no ctl assigned to lm %d, using previous\n\0".as_ptr()) as *const u8), (((*((*(mixer)).hw_lm)).idx).wrapping_sub((((1 as i32)) as u32))));
                        } else {
                            (0 as i32);
                        }
                    }
                    (*(mixer)).hw_ctl = last_valid_ctl;
                } else {
                    (*(mixer)).hw_ctl = to_sde_hw_ctl((ctl_iter).hw);
                    last_valid_ctl = (*(mixer)).hw_ctl;
                    { let __lp = ((&raw mut (*(sde_crtc)).num_ctls)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                }
            }
            if (!(!((*(mixer)).hw_ctl).is_null())) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]no valid ctls found for lm %d\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_setup_mixer_for_encoder\0".as_ptr()) as *const u8), (4706 as i32), (((*((*(mixer)).hw_lm)).idx).wrapping_sub((((1 as i32)) as u32)))) };
                return;
            }
            sde_rm_get_hw(rm, (((&raw mut (dspp_iter))) as *mut sde_rm_hw_iter));
            (*(mixer)).hw_dspp = to_sde_hw_dspp((dspp_iter).hw);
            sde_rm_get_hw(rm, (((&raw mut (ds_iter))) as *mut sde_rm_hw_iter));
            (*(mixer)).hw_ds = to_sde_hw_ds((ds_iter).hw);
            (*(mixer)).encoder = enc;
            { let __lp = ((&raw mut (*(sde_crtc)).num_mixers)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"setup mixer %d: lm %d\n\0".as_ptr()) as *const u8), i, (((*((*(mixer)).hw_lm)).idx).wrapping_sub((((1 as i32)) as u32))));
                } else {
                    (0 as i32);
                }
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"setup mixer %d: ctl %d\n\0".as_ptr()) as *const u8), i, (((*((*(mixer)).hw_ctl)).idx).wrapping_sub((1 as i32))));
                } else {
                    (0 as i32);
                }
            }
            if !((*(mixer)).hw_ds).is_null() {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"setup mixer %d: ds %d\n\0".as_ptr()) as *const u8), i, (((*((*(mixer)).hw_ds)).idx).wrapping_sub((((1 as i32)) as u32))));
                } else {
                    (0 as i32);
                }
            }
        }
    }
}

// source line 4731
unsafe extern "C" fn _sde_crtc_setup_mixers(mut crtc: *mut drm_crtc) {
    let mut sde_crtc: *mut sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    let mut enc: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    mutex_lock((((&raw mut (*(sde_crtc)).crtc_lock)) as *mut mutex));
    (*(sde_crtc)).num_ctls = (0 as u32);
    (*(sde_crtc)).num_mixers = (0 as u32);
    (*(sde_crtc)).mixers_swapped = ((0 as i32)) != 0;
    memset((((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)) as *mut core::ffi::c_void), (0 as i32), (384u64));
    {
        enc = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(enc)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; enc = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(enc)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(enc)).crtc) != (crtc)) {
                continue '__kf_loop_1;
            }
            if sde_encoder_in_clone_mode(enc) {
                continue '__kf_loop_1;
            }
            _sde_crtc_setup_mixer_for_encoder(crtc, enc);
        }
    }
    mutex_unlock((((&raw mut (*(sde_crtc)).crtc_lock)) as *mut mutex));
    _sde_crtc_check_dest_scaler_data(crtc, (*(crtc)).state);
    cstate = { {
}
((((((((*(crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    if (*(cstate)).is_loopback_mode {
        sort((((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)) as *mut core::ffi::c_void), (((*(sde_crtc)).num_mixers) as u64), (48u64), Some(crtc_cmp), (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, i32)>::None));
    }
}

// source line 4764
unsafe extern "C" fn _sde_crtc_setup_is_ppsplit(mut state: *mut drm_crtc_state) {
    let mut i: i32 = 0 as i32;
    let mut cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    cstate = { {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    (*(cstate)).is_ppsplit = ((0 as i32)) != 0;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(cstate)).num_connectors))) { break '__kf_loop_1; }
            let mut conn: *mut drm_connector = (*((((&raw mut (*(cstate)).connectors)) as *mut *mut drm_connector)).wrapping_offset((i) as isize));
            if ((sde_connector_get_topology_name(conn)) == ((((10 as i32)) as u64))) {
                (*(cstate)).is_ppsplit = ((1 as i32)) != 0;
            }
        }
    }
}

// source line 4781
unsafe extern "C" fn _sde_crtc_setup_lm_bounds(mut crtc: *mut drm_crtc, mut state: *mut drm_crtc_state) {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut adj_mode: *mut drm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_display_mode);
    let mut mixer: *mut sde_crtc_mixer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_mixer);
    let mut mixer_width: u32 = 0 as u32;
    let mut mixer_height: u32 = 0 as u32;
    let mut lb_mixer_width: u32 = 0 as u32;
    let mut lb_mixer_height: u32 = 0 as u32;
    let mut mixer_prev_x: u32 = (0 as u32);
    let mut mixer_prev_w: u32 = (0 as u32);
    let mut i: i32 = 0 as i32;
    let mut mixer_id: i32 = 0 as i32;
    if (((!(!(crtc).is_null()))) || ((!(!(state).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid args\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_setup_lm_bounds\0".as_ptr()) as *const u8), (4792 as i32)) };
        return;
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    cstate = { {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    adj_mode = (((&raw mut (*(state)).adjusted_mode)) as *mut drm_display_mode);
    sde_crtc_get_mixer_resolution(crtc, state, adj_mode, (((&raw mut (mixer_width))) as *mut u32), (((&raw mut (mixer_height))) as *mut u32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_crtc)).num_mixers))) { break '__kf_loop_1; }
            mixer = (((((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))) as *mut sde_crtc_mixer);
            mixer_id = (((((*((*(mixer)).hw_lm)).idx).wrapping_sub((((1 as i32)) as u32)))) as i32);
            if (*(cstate)).is_loopback_mode {
                if ((mixer_id) >= ((8 as i32))) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]mixer_id: %d is greater than max mixers per crtc\0".as_ptr()) as *const u8), ((b"_sde_crtc_setup_lm_bounds\0".as_ptr()) as *const u8), (4808 as i32), mixer_id) };
                    continue '__kf_loop_1;
                }
                lb_mixer_width = ((*((((&raw mut (*(cstate)).cac_mixer_roi)) as *mut sde_io_res)).wrapping_offset((mixer_id) as isize))).src_w;
                lb_mixer_height = ((*((((&raw mut (*(cstate)).cac_mixer_roi)) as *mut sde_io_res)).wrapping_offset((mixer_id) as isize))).src_h;
                mixer_prev_x = (((if ((i) > ((0 as i32))) { ((((*((((&raw mut (*(cstate)).lm_bounds)) as *mut sde_rect)).wrapping_offset((((i).wrapping_sub((1 as i32)))) as isize))).x) as i32) } else { (0 as i32) })) as u32);
                mixer_prev_w = (((if ((i) > ((0 as i32))) { ((((*((((&raw mut (*(cstate)).lm_bounds)) as *mut sde_rect)).wrapping_offset((((i).wrapping_sub((1 as i32)))) as isize))).w) as i32) } else { (0 as i32) })) as u32);
                ((*((((&raw mut (*(cstate)).lm_bounds)) as *mut sde_rect)).wrapping_offset((i) as isize))).x = ((((mixer_prev_x).wrapping_add(mixer_prev_w))) as u16);
                ((*((((&raw mut (*(cstate)).lm_bounds)) as *mut sde_rect)).wrapping_offset((i) as isize))).y = (0 as u16);
                ((*((((&raw mut (*(cstate)).lm_bounds)) as *mut sde_rect)).wrapping_offset((i) as isize))).w = (((if (lb_mixer_width) != 0 { lb_mixer_width } else { mixer_width })) as u16);
                ((*((((&raw mut (*(cstate)).lm_bounds)) as *mut sde_rect)).wrapping_offset((i) as isize))).h = (((if (lb_mixer_height) != 0 { lb_mixer_height } else { mixer_height })) as u16);
            } else {
                ((*((((&raw mut (*(cstate)).lm_bounds)) as *mut sde_rect)).wrapping_offset((i) as isize))).x = ((((mixer_width).wrapping_mul(((i) as u32)))) as u16);
                ((*((((&raw mut (*(cstate)).lm_bounds)) as *mut sde_rect)).wrapping_offset((i) as isize))).y = (0 as u16);
                ((*((((&raw mut (*(cstate)).lm_bounds)) as *mut sde_rect)).wrapping_offset((i) as isize))).w = ((mixer_width) as u16);
                ((*((((&raw mut (*(cstate)).lm_bounds)) as *mut sde_rect)).wrapping_offset((i) as isize))).h = ((mixer_height) as u16);
            }
            memcpy((((((((((&raw mut (*(cstate)).lm_roi)) as *mut sde_rect)).wrapping_offset((i) as isize))) as *mut sde_rect)) as *mut core::ffi::c_void), (((((((((&raw mut (*(cstate)).lm_bounds)) as *mut sde_rect)).wrapping_offset((i) as isize))) as *mut sde_rect)) as *const core::ffi::c_void), (8u64));
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_crtc_setup_lm_bounds\0".as_ptr()) as *const u8), (4828 as i32), (4 as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), i, ((((*((((&raw mut (*(cstate)).lm_bounds)) as *mut sde_rect)).wrapping_offset((i) as isize))).x) as i32), ((((*((((&raw mut (*(cstate)).lm_bounds)) as *mut sde_rect)).wrapping_offset((i) as isize))).y) as i32), ((((*((((&raw mut (*(cstate)).lm_bounds)) as *mut sde_rect)).wrapping_offset((i) as isize))).w) as i32), ((((*((((&raw mut (*(cstate)).lm_bounds)) as *mut sde_rect)).wrapping_offset((i) as isize))).h) as i32), (3235823343 as u32));
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"%s: lm%d bnd&roi (%d,%d,%d,%d)\n\0".as_ptr()) as *const u8), (((&raw mut (*(sde_crtc)).name)) as *mut u8), i, ((((*((((&raw mut (*(cstate)).lm_roi)) as *mut sde_rect)).wrapping_offset((i) as isize))).x) as i32), ((((*((((&raw mut (*(cstate)).lm_roi)) as *mut sde_rect)).wrapping_offset((i) as isize))).y) as i32), ((((*((((&raw mut (*(cstate)).lm_roi)) as *mut sde_rect)).wrapping_offset((i) as isize))).w) as i32), ((((*((((&raw mut (*(cstate)).lm_roi)) as *mut sde_rect)).wrapping_offset((i) as isize))).h) as i32));
                } else {
                    (0 as i32);
                }
            }
        }
    }
    drm_mode_debug_printmodeline(((adj_mode) as *const drm_display_mode));
}

// source line 4837
unsafe extern "C" fn _sde_crtc_clear_all_blend_stages(mut sde_crtc: *mut sde_crtc) {
    let mut mixer: sde_crtc_mixer = core::mem::zeroed::<sde_crtc_mixer>();
    let mut hw_lm: *mut sde_hw_mixer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_mixer);
    let mut i: i32 = 0 as i32;
    if ((*(sde_crtc)).num_mixers) != 0 {
        mixer = (*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset(((0 as i32)) as isize));
        if ((!((mixer).hw_ctl).is_null()) && ((((*((mixer).hw_ctl)).ops).clear_all_blendstages).is_some())) {
            ((((*((mixer).hw_ctl)).ops).clear_all_blendstages).unwrap_unchecked())((mixer).hw_ctl);
        }
        if ((!((mixer).hw_ctl).is_null()) && ((((*((mixer).hw_ctl)).ops).set_active_fetch_pipes).is_some())) {
            ((((*((mixer).hw_ctl)).ops).set_active_fetch_pipes).unwrap_unchecked())((mixer).hw_ctl, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64));
        }
        if ((!((mixer).hw_ctl).is_null()) && ((((*((mixer).hw_ctl)).ops).set_active_pipes).is_some())) {
            ((((*((mixer).hw_ctl)).ops).set_active_pipes).unwrap_unchecked())((mixer).hw_ctl, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64));
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(sde_crtc)).num_mixers))) { break '__kf_loop_1; }
            hw_lm = ((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_lm;
            if ((!(hw_lm).is_null()) && ((((*(hw_lm)).ops).clear_all_blendstages).is_some())) {
                ((((*(hw_lm)).ops).clear_all_blendstages).unwrap_unchecked())(hw_lm);
            }
        }
    }
}

// source line 4866
unsafe extern "C" fn _sde_crtc_atomic_begin(mut crtc: *mut drm_crtc, mut old_state: *mut drm_crtc_state) {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut encoder: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut dev: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut splash_display: *mut sde_splash_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_splash_display);
    let mut cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut cont_splash_enabled: bool = false;
    let mut i: u64 = 0 as u64;
    '__lbl_end: {
        cont_splash_enabled = ((0 as i32)) != 0;
        if (!((*((*(crtc)).state)).enable)) {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"crtc%d -> enable %d, skip atomic_begin\n\0".as_ptr()) as *const u8), ((*(crtc)).base).id, (((*((*(crtc)).state)).enable) as i32));
                } else {
                    (0 as i32);
                }
            }
            return;
        }
        if (!(sde_kms_power_resource_is_enabled((*(crtc)).dev))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]power resource is not enabled\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_atomic_begin\0".as_ptr()) as *const u8), (4886 as i32)) };
            return;
        }
        sde_kms = _sde_crtc_get_kms(crtc);
        if (!(!(sde_kms).is_null())) {
            return;
        }
        trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"crtc_atomic_begin\0".as_ptr()) as *const u8), (0 as i32));
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"crtc%d\n\0".as_ptr()) as *const u8), ((*(crtc)).base).id);
            } else {
                (0 as i32);
            }
        }
        sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
        cstate = { {
}
((((((((*(crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
        dev = (*(crtc)).dev;
        if (((!(((*(sde_crtc)).num_mixers) != 0))) || (((((*(cstate)).in_loopback_transition) as i32)) != 0)) {
            _sde_crtc_setup_mixers(crtc);
            _sde_crtc_setup_is_ppsplit((*(crtc)).state);
            _sde_crtc_setup_lm_bounds(crtc, (*(crtc)).state);
            _sde_crtc_clear_all_blend_stages(sde_crtc);
        } else {
            if ((((*(sde_crtc)).num_mixers) != 0) && (((((*(sde_crtc)).reinit_crtc_mixers) as i32)) != 0)) {
                _sde_crtc_setup_mixers(crtc);
                (*(sde_crtc)).reinit_crtc_mixers = ((0 as i32)) != 0;
            }
        }
        {
            encoder = { {
}
((((((((*((((&raw mut ((*(dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(encoder)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; encoder = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(encoder)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if (((*(encoder)).crtc) != (crtc)) {
                    continue '__kf_loop_1;
                }
                if (!(!((*(sde_crtc)).cesta_client).is_null())) {
                    (*(sde_crtc)).cesta_client = sde_encoder_get_cesta_client(encoder);
                }
                sde_encoder_trigger_kickoff_pending(encoder);
            }
        }
        if (!((*(cstate)).rsc_update)) {
            {
                encoder = { {
}
((((((((*((((&raw mut ((*(dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(encoder)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; encoder = __v; __v }; }
                    if !((!((list_is_head((((((&raw mut (*(encoder)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                    if (!(((((*((*(crtc)).state)).encoder_mask) & (drm_encoder_mask(((encoder) as *const drm_encoder))))) != 0)) {
                    } else {
                        (*(cstate)).rsc_client = sde_encoder_get_rsc_client(encoder);
                    }
                }
            }
            (*(cstate)).rsc_update = ((1 as i32)) != 0;
        }
        if !((*(sde_crtc)).cesta_client).is_null() {
            encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
            {
                encoder = { {
}
((((((((*((((&raw mut ((*(dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(encoder)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; encoder = __v; __v }; }
                    if !((!((list_is_head((((((&raw mut (*(encoder)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
                    if (!(((((*((*(crtc)).state)).encoder_mask) & (drm_encoder_mask(((encoder) as *const drm_encoder))))) != 0)) {
                    } else {
                        if sde_encoder_in_clone_mode(encoder) {
                            continue '__kf_loop_3;
                        }
                        if sde_encoder_check_curr_mode(encoder, (((2 as i32)) as u32)) {
                            continue '__kf_loop_3;
                        }
                        sde_encoder_begin_commit(encoder);
                    }
                }
            }
        } else {
            sde_core_perf_crtc_update(crtc, (((1 as i32)) as u32));
        }
        if core::hint::unlikely((!(((*(sde_crtc)).num_mixers) != 0))) {
            break '__lbl_end;
        }
        _sde_crtc_blend_setup(crtc, old_state, ((1 as i32)) != 0);
        _sde_crtc_dest_scaler_setup(crtc);
        sde_cp_crtc_apply_noise(crtc, old_state);
        if (((((drm_crtc_state::__bf_get_mode_changed((((*(crtc)).state) as *const drm_crtc_state))) as i32)) != 0) || ((((((*(((*(sde_kms)).perf).catalog)).uidle_cfg).dirty) as i32)) != 0)) {
            sde_core_perf_crtc_update_uidle(crtc, ((1 as i32)) != 0);
        }
        if drm_crtc_state::__bf_get_connectors_changed((((*(crtc)).state) as *const drm_crtc_state)) {
            (*(sde_crtc)).cached_encoder_mask = (*((*(crtc)).state)).encoder_mask;
        }
        {
            i = (0 as u64);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((2 as i32)) as u64)))) { break '__kf_loop_4; }
                splash_display = (((((((&raw mut ((*(sde_kms)).splash_data).splash_display)) as *mut sde_splash_display)).wrapping_offset((i) as isize))) as *mut sde_splash_display);
                if ((((((((*(splash_display)).cont_splash_enabled) as i32)) != 0) && (!((*(splash_display)).encoder).is_null()))) && (((crtc) == ((*((*(splash_display)).encoder)).crtc)))) {
                    cont_splash_enabled = ((1 as i32)) != 0;
                }
            }
        }
        if sde_kms_is_cp_operation_allowed(sde_kms) {
            sde_cp_crtc_apply_properties(crtc);
        }
    } // label: end
    trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"crtc_atomic_begin\0".as_ptr()) as *const u8), (0 as i32));
}

// source line 4997
unsafe extern "C" fn sde_crtc_atomic_begin(mut crtc: *mut drm_crtc, mut state: *mut drm_atomic_commit) {
    let mut old_state: *mut drm_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc_state);
    if (!(!(crtc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid crtc\n\0".as_ptr()) as *const u8), ((b"sde_crtc_atomic_begin\0".as_ptr()) as *const u8), (5003 as i32)) };
        return;
    }
    old_state = drm_atomic_get_old_crtc_state(((state) as *const drm_atomic_commit), crtc);
    _sde_crtc_atomic_begin(crtc, old_state);
}

// source line 5022
unsafe extern "C" fn sde_crtc_atomic_flush_common(mut crtc: *mut drm_crtc, mut state: *mut drm_atomic_commit) {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut dev: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut plane: *mut drm_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut conn_state: *mut drm_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector_state);
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut i: i32 = 0 as i32;
    if (((((!(!(crtc).is_null()))) || ((!(!((*(crtc)).dev).is_null()))))) || ((!(!((*((*(crtc)).dev)).dev_private).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid crtc\n\0".as_ptr()) as *const u8), ((b"sde_crtc_atomic_flush_common\0".as_ptr()) as *const u8), (5037 as i32)) };
        return;
    }
    if (!((*((*(crtc)).state)).enable)) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"crtc%d -> enable %d, skip atomic_flush\n\0".as_ptr()) as *const u8), ((*(crtc)).base).id, (((*((*(crtc)).state)).enable) as i32));
            } else {
                (0 as i32);
            }
        }
        return;
    }
    if (!(sde_kms_power_resource_is_enabled((*(crtc)).dev))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]power resource is not enabled\n\0".as_ptr()) as *const u8), ((b"sde_crtc_atomic_flush_common\0".as_ptr()) as *const u8), (5048 as i32)) };
        return;
    }
    sde_kms = _sde_crtc_get_kms(crtc);
    if (!(!(sde_kms).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid kms\n\0".as_ptr()) as *const u8), ((b"sde_crtc_atomic_flush_common\0".as_ptr()) as *const u8), (5054 as i32)) };
        return;
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"crtc%d\n\0".as_ptr()) as *const u8), ((*(crtc)).base).id);
        } else {
            (0 as i32);
        }
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    cstate = { {
}
((((((((*(crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    dev = (*(crtc)).dev;
    r#priv = (((*(dev)).dev_private) as *mut msm_drm_private);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(state)).num_connector))) { break '__kf_loop_1; }
            if (!(((!(((*((*(state)).connectors).wrapping_offset((i) as isize))).ptr).is_null()) && (({ { { { { let __v: *mut drm_connector = ((*((*(state)).connectors).wrapping_offset((i) as isize))).ptr; conn = __v; __v }; conn }; { let __v: *mut drm_connector_state = ((*((*(state)).connectors).wrapping_offset((i) as isize))).new_state; conn_state = __v; __v } }; conn_state }; (1 as i32) }) != 0)))) {
            } else {
                if (((!(!(conn_state).is_null()))) || ((((*(conn_state)).crtc) != (crtc)))) {
                    continue '__kf_loop_1;
                }
                sde_conn = { {
}
((((((((*(conn_state)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
            }
        }
    }
    if ((((!(sde_conn).is_null()) && (((*(sde_conn)).lp_mode) != 0))) && (((if ((!(cstate).is_null()) && (true)) { ((*((((&raw mut (*(cstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((23 as i32)) as isize))).value } else { (0 as u64) })) != 0)) {
        sde_crtc_static_img_control(crtc, (((2 as i32)) as u32), ((0 as i32)) != 0);
    }
    if (((((*(sde_crtc)).cache_state) == ((((2 as i32)) as u32)))) && (((if ((!(cstate).is_null()) && (true)) { ((*((((&raw mut (*(cstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((23 as i32)) as isize))).value } else { (0 as u64) })) != 0)) {
        sde_crtc_static_img_control(crtc, (((4 as i32)) as u32), ((0 as i32)) != 0);
    } else {
        sde_crtc_static_img_control(crtc, (((2 as i32)) as u32), ((0 as i32)) != 0);
    }
    if core::hint::unlikely((!(((*(sde_crtc)).num_mixers) != 0))) {
        return;
    }
    trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"sde_crtc_atomic_flush\0".as_ptr()) as *const u8), (0 as i32));
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((3 as i32)))) { break '__kf_loop_2; }
            (*((((&raw mut ((*(sde_crtc)).new_perf).llcc_active)) as *mut bool)).wrapping_offset((i) as isize)) = ((0 as i32)) != 0;
        }
    }
    {
        plane = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).plane_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_plane) };
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __v: *mut drm_plane = { {
}
(((((((((*(plane)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_plane) }; plane = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(plane)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).plane_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
            if (!(((((*((*(crtc)).state)).plane_mask) & (drm_plane_mask(((plane) as *const drm_plane))))) != 0)) {
            } else {
                sde_plane_restore(plane);
                {
                    i = (0 as i32);
                    let mut __kf_first_4: bool = true;
                    '__kf_loop_4: loop {
                        if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((3 as i32)))) { break '__kf_loop_4; }
                        if sde_plane_is_cache_required(plane, ((i) as u32)) {
                            (*((((&raw mut ((*(sde_crtc)).new_perf).llcc_active)) as *mut bool)).wrapping_offset((i) as isize)) = ((1 as i32)) != 0;
                        }
                    }
                }
            }
        }
    }
    sde_core_perf_crtc_update_llcc(crtc);
    (*(cstate)).hwfence_in_fences_set = _sde_crtc_wait_for_fences(crtc);
    {
        plane = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).plane_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_plane) };
        let mut __kf_first_5: bool = true;
        '__kf_loop_5: loop {
            if __kf_first_5 { __kf_first_5 = false; } else { { let __v: *mut drm_plane = { {
}
(((((((((*(plane)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_plane) }; plane = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(plane)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).plane_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_5; }
            if (!(((((*((*(crtc)).state)).plane_mask) & (drm_plane_mask(((plane) as *const drm_plane))))) != 0)) {
            } else {
                if (((*(sde_kms)).smmu_state).transition_error) != 0 {
                    sde_plane_set_error(plane, ((1 as i32)) != 0);
                }
                sde_plane_flush(plane);
            }
        }
    }
    trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"sde_crtc_atomic_flush\0".as_ptr()) as *const u8), (0 as i32));
}

// source line 5135
unsafe extern "C" fn sde_crtc_atomic_flush(mut crtc: *mut drm_crtc, mut state: *mut drm_atomic_commit) {
    sde_crtc_atomic_flush_common(crtc, state);
    return;
}

// source line 5153
unsafe extern "C" fn sde_crtc_destroy_state(mut crtc: *mut drm_crtc, mut state: *mut drm_crtc_state) {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut enc: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    if (((!(!(crtc).is_null()))) || ((!(!(state).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument(s)\n\0".as_ptr()) as *const u8), ((b"sde_crtc_destroy_state\0".as_ptr()) as *const u8), (5162 as i32)) };
        return;
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    cstate = { {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    sde_kms = _sde_crtc_get_kms(crtc);
    if (!(!(sde_kms).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid sde_kms\n\0".as_ptr()) as *const u8), ((b"sde_crtc_destroy_state\0".as_ptr()) as *const u8), (5171 as i32)) };
        return;
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"crtc%d\n\0".as_ptr()) as *const u8), ((*(crtc)).base).id);
        } else {
            (0 as i32);
        }
    }
    {
        enc = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(enc)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; enc = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(enc)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(((((*(state)).encoder_mask) & (drm_encoder_mask(((enc) as *const drm_encoder))))) != 0)) {
            } else {
                sde_rm_release((((&raw mut (*(sde_kms)).rm)) as *mut sde_rm), enc, ((1 as i32)) != 0);
            }
        }
    }
    sde_cp_clear_state_info(state);
    __drm_atomic_helper_crtc_destroy_state(state);
    msm_property_destroy_state((((&raw mut (*(sde_crtc)).property_info)) as *mut msm_property_info), ((cstate) as *mut core::ffi::c_void), (((&raw mut (*(cstate)).property_state)) as *mut msm_property_state));
}

// source line 5187
unsafe extern "C" fn _sde_crtc_flush_frame_events(mut crtc: *mut drm_crtc) -> i32 {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut i: i32 = 0 as i32;
    if (!(!(crtc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_flush_frame_events\0".as_ptr()) as *const u8), (5193 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    if (!((atomic_read((((((&raw mut (*(sde_crtc)).frame_pending)) as *mut atomic_t)) as *const atomic_t))) != 0)) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"no frames pending\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        return (0 as i32);
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_crtc_flush_frame_events\0".as_ptr()) as *const u8), (5203 as i32), ((-1i128) as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (4369 as i32), (3235823343 as u32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((8 as u64)))) { break '__kf_loop_1; }
            if (list_empty((((((&raw mut ((*((((&raw mut (*(sde_crtc)).frame_events)) as *mut sde_crtc_frame_event)).wrapping_offset((i) as isize))).list)) as *mut list_head)) as *const list_head))) != 0 {
                kthread_flush_work((((&raw mut ((*((((&raw mut (*(sde_crtc)).frame_events)) as *mut sde_crtc_frame_event)).wrapping_offset((i) as isize))).work)) as *mut kthread_work));
            }
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_crtc_flush_frame_events\0".as_ptr()) as *const u8), (5214 as i32), (4 as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (8738 as i32), (3235823343 as u32));
    return (0 as i32);
}

// source line 5219
unsafe extern "C" fn _sde_crtc_flush_vblank_events(mut crtc: *mut drm_crtc) {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut i: i32 = 0 as i32;
    if (!(!(crtc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_flush_vblank_events\0".as_ptr()) as *const u8), (5225 as i32)) };
        return;
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((8 as u64)))) { break '__kf_loop_1; }
            if (list_empty((((((&raw mut ((*((((&raw mut (*(sde_crtc)).vblank_events)) as *mut sde_crtc_vblank_event)).wrapping_offset((i) as isize))).list)) as *mut list_head)) as *const list_head))) != 0 {
                kthread_flush_work((((&raw mut ((*((((&raw mut (*(sde_crtc)).vblank_events)) as *mut sde_crtc_vblank_event)).wrapping_offset((i) as isize))).work)) as *mut kthread_work));
            }
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_crtc_flush_vblank_events\0".as_ptr()) as *const u8), (5235 as i32), ((-1i128) as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (8738 as i32), (3235823343 as u32));
}

// source line 5242
unsafe extern "C" fn _sde_crtc_remove_pipe_flush(mut crtc: *mut drm_crtc) {
    let mut plane: *mut drm_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane);
    let mut state: *mut drm_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane_state);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut mixer: *mut sde_crtc_mixer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_mixer);
    let mut ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    if (!(!(crtc).is_null())) {
        return;
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    mixer = (((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer);
    if (!(!(mixer).is_null())) {
        return;
    }
    ctl = (*(mixer)).hw_ctl;
    {
        plane = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).plane_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_plane) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_plane = { {
}
(((((((((*(plane)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_plane) }; plane = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(plane)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).plane_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(((((*((*(crtc)).state)).plane_mask) & (drm_plane_mask(((plane) as *const drm_plane))))) != 0)) {
            } else {
                state = (*(plane)).state;
                if (!(!(state).is_null())) {
                    continue '__kf_loop_1;
                }
                sde_plane_ctl_flush(plane, ctl, ((0 as i32)) != 0);
            }
        }
    }
}

// source line 5269
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_crtc_dump_fences(mut crtc: *mut drm_crtc) {
    let mut plane: *mut drm_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane);
    {
        plane = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).plane_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_plane) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_plane = { {
}
(((((((((*(plane)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_plane) }; plane = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(plane)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).plane_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(((((*((*(crtc)).state)).plane_mask) & (drm_plane_mask(((plane) as *const drm_plane))))) != 0)) {
            } else {
                sde_plane_dump_input_fence(plane);
            }
        }
    }
}

// source line 5277
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_crtc_is_fence_signaled(mut crtc: *mut drm_crtc) -> bool {
    let mut plane: *mut drm_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane);
    {
        plane = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).plane_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_plane) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_plane = { {
}
(((((((((*(plane)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_plane) }; plane = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(plane)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).plane_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(((((*((*(crtc)).state)).plane_mask) & (drm_plane_mask(((plane) as *const drm_plane))))) != 0)) {
            } else {
                if (!(sde_plane_is_sw_fence_signaled(plane))) {
                    return ((0 as i32)) != 0;
                }
            }
        }
    }
    return ((1 as i32)) != 0;
}

// source line 5296
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_crtc_reset_hw(mut crtc: *mut drm_crtc, mut old_state: *mut drm_crtc_state, mut recovery_events: bool) -> i32 {
    let mut plane_halt: [*mut drm_plane; 32] = core::mem::zeroed::<[*mut drm_plane; 32]>();
    let mut plane: *mut drm_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane);
    let mut encoder: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    let mut i: i32 = 0 as i32;
    let mut plane_count: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut force_hard_reset: bool = ((0 as i32)) != 0;
    if (((((((!(!(crtc).is_null()))) || ((!(!((*(crtc)).dev).is_null()))))) || ((!(!(old_state).is_null()))))) || ((!(!((*(crtc)).state).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    cstate = { {
}
((((((((*(crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_crtc_reset_hw\0".as_ptr()) as *const u8), (5314 as i32), ((-1i128) as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((recovery_events) as i32), (4369 as i32), (3235823343 as u32));
    sde_dbg_ctrl(((b"sde_crtc_reset_hw\0".as_ptr()) as *const u8), ((b"stop_ftrace\0".as_ptr()) as *mut u8), ((b"reset_hw_panic\0".as_ptr()) as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((((i) as u32)) < ((*(sde_crtc)).num_ctls))) { break '__kf_loop_1; }
            ctl = ((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_ctl;
            if (((!(!(ctl).is_null()))) || ((!((((*(ctl)).ops).reset).is_some())))) {
                continue '__kf_loop_1;
            }
            rc = ((((*(ctl)).ops).reset).unwrap_unchecked())(ctl);
            if (rc) != 0 {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"crtc%d: ctl%d reset failure\n\0".as_ptr()) as *const u8), ((*(crtc)).base).id, (((*(ctl)).idx).wrapping_sub((1 as i32))));
                    } else {
                        (0 as i32);
                    }
                }
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_crtc_reset_hw\0".as_ptr()) as *const u8), (5329 as i32), ((-1i128) as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*(ctl)).idx).wrapping_sub((1 as i32))), (60333 as i32), (3235823343 as u32));
                break '__kf_loop_1;
            }
        }
    }
    if ((((((i) as u32)) == ((*(sde_crtc)).num_ctls))) || ((((*(crtc)).state) == (old_state)))) {
        if !((*(sde_crtc)).cesta_client).is_null() {
            force_hard_reset = ((1 as i32)) != 0;
        } else {
            return (0 as i32);
        }
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"crtc%d: issuing hard reset\n\0".as_ptr()) as *const u8), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        } else {
            (0 as i32);
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((((i) as u32)) < ((*(sde_crtc)).num_ctls))) { break '__kf_loop_2; }
            ctl = ((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_ctl;
            if (((!(!(ctl).is_null()))) || ((!((((*(ctl)).ops).hard_reset).is_some())))) {
                continue '__kf_loop_2;
            }
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_crtc_reset_hw\0".as_ptr()) as *const u8), (5354 as i32), ((-1i128) as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*(ctl)).idx).wrapping_sub((1 as i32))), ((force_hard_reset) as i32), (3235823343 as u32));
            ((((*(ctl)).ops).hard_reset).unwrap_unchecked())(ctl, ((1 as i32)) != 0);
            if !((*(sde_crtc)).cesta_client).is_null() {
                sde_cesta_reset_ctrl((*(sde_crtc)).cesta_client, ((1 as i32)) != 0);
                sde_cesta_reset_ctrl((*(sde_crtc)).cesta_client, ((0 as i32)) != 0);
            }
        }
    }
    if force_hard_reset {
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
                if !(((((i) as u32)) < ((*(sde_crtc)).num_ctls))) { break '__kf_loop_3; }
                ctl = ((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_ctl;
                if (((!(!(ctl).is_null()))) || ((!((((*(ctl)).ops).hard_reset).is_some())))) {
                    continue '__kf_loop_3;
                }
                ((((*(ctl)).ops).hard_reset).unwrap_unchecked())(ctl, ((0 as i32)) != 0);
            }
        }
        return (0 as i32);
    }
    plane_count = (0 as i32);
    {
        plane = { {
}
((((((((*((((&raw mut ((*((*((*(old_state)).state)).dev)).mode_config).plane_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_plane) };
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __v: *mut drm_plane = { {
}
(((((((((*(plane)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_plane) }; plane = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(plane)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*((*(old_state)).state)).dev)).mode_config).plane_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_4; }
            if (!(((((*(old_state)).plane_mask) & (drm_plane_mask(((plane) as *const drm_plane))))) != 0)) {
            } else {
                if ((((plane_count) as u64)) >= ((32 as u64))) {
                    break '__kf_loop_4;
                }
                (*((((&raw mut (plane_halt))) as *mut *mut drm_plane)).wrapping_offset(({ let __old = plane_count; let __nv = (__old).wrapping_add(1); plane_count = __nv; __old }) as isize)) = plane;
                sde_plane_halt_requests(plane, ((1 as i32)) != 0);
                sde_plane_set_revalidate(plane, ((1 as i32)) != 0);
            }
        }
    }
    _sde_crtc_remove_pipe_flush(crtc);
    _sde_crtc_blend_setup(crtc, old_state, ((0 as i32)) != 0);
    {
        i = ((plane_count).wrapping_sub((1 as i32)));
        let mut __kf_first_5: bool = true;
        '__kf_loop_5: loop {
            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __nv }; }
            if !(((i) >= ((0 as i32)))) { break '__kf_loop_5; }
            sde_plane_halt_requests((*((((&raw mut (plane_halt))) as *mut *mut drm_plane)).wrapping_offset((i) as isize)), ((0 as i32)) != 0);
        }
    }
    {
        encoder = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
        let mut __kf_first_6: bool = true;
        '__kf_loop_6: loop {
            if __kf_first_6 { __kf_first_6 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(encoder)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; encoder = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(encoder)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_6; }
            if (((*(encoder)).crtc) != (crtc)) {
                continue '__kf_loop_6;
            }
            if ((sde_encoder_get_intf_mode(encoder)) == ((((2 as i32)) as u32))) {
                sde_encoder_poll_line_counts(encoder);
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_7: bool = true;
        '__kf_loop_7: loop {
            if __kf_first_7 { __kf_first_7 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((((i) as u32)) < ((*(sde_crtc)).num_ctls))) { break '__kf_loop_7; }
            ctl = ((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_ctl;
            if (((!(!(ctl).is_null()))) || ((!((((*(ctl)).ops).hard_reset).is_some())))) {
                continue '__kf_loop_7;
            }
            ((((*(ctl)).ops).hard_reset).unwrap_unchecked())(ctl, ((0 as i32)) != 0);
        }
    }
    {
        encoder = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
        let mut __kf_first_8: bool = true;
        '__kf_loop_8: loop {
            if __kf_first_8 { __kf_first_8 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(encoder)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; encoder = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(encoder)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_8; }
            if (((*(encoder)).crtc) != (crtc)) {
                continue '__kf_loop_8;
            }
            if ((sde_encoder_get_intf_mode(encoder)) == ((((2 as i32)) as u32))) {
                sde_encoder_kickoff(encoder, ((1 as i32)) != 0);
            }
        }
    }
    return (if (!(recovery_events)) { (0 as i32) } else { ((11 as i32)).wrapping_neg() });
}

// source line 5424
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_crtc_commit_kickoff(mut crtc: *mut drm_crtc, mut old_state: *mut drm_crtc_state) {
    let mut encoder: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut dev: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut is_error: bool = ((0 as i32)) != 0;
    let mut flags: u64 = 0 as u64;
    let mut idle_pc_state: u32 = 0 as u32;
    let mut params: sde_encoder_kickoff_params = { let mut __init: sde_encoder_kickoff_params = core::mem::zeroed();
__init.affected_displays = (0 as u64);
__init };
    let mut is_vid: bool = ((0 as i32)) != 0;
    if (!(!(crtc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument\n\0".as_ptr()) as *const u8), ((b"sde_crtc_commit_kickoff\0".as_ptr()) as *const u8), (5443 as i32)) };
        return;
    }
    dev = (*(crtc)).dev;
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    sde_kms = _sde_crtc_get_kms(crtc);
    if (((((!(!(sde_kms).is_null()))) || ((!(!((*(sde_kms)).dev).is_null()))))) || ((!(!((*((*(sde_kms)).dev)).dev_private).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument\n\0".as_ptr()) as *const u8), ((b"sde_crtc_commit_kickoff\0".as_ptr()) as *const u8), (5451 as i32)) };
        return;
    }
    cstate = { {
}
((((((((*(crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    if core::hint::unlikely((!(((*(sde_crtc)).num_mixers) != 0))) {
        return;
    }
    trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"crtc_commit\0".as_ptr()) as *const u8), (0 as i32));
    idle_pc_state = (((if ((!(cstate).is_null()) && (true)) { ((*((((&raw mut (*(cstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((22 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    (*(sde_crtc)).kickoff_in_progress = ((1 as i32)) != 0;
    (*(sde_crtc)).handle_fence_error_bw_update = ((0 as i32)) != 0;
    {
        encoder = { {
}
((((((((*((((&raw mut ((*(dev)).mode_config).encoder_list)) as *mut list_head))).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(encoder)).head).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; encoder = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(encoder)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(encoder)).crtc) != (crtc)) {
                continue '__kf_loop_1;
            }
            (params).affected_displays = ((_sde_crtc_get_displays_affected(crtc, (*(crtc)).state)) as u64);
            if (sde_encoder_prepare_for_kickoff(encoder, (((&raw mut (params))) as *mut sde_encoder_kickoff_params))) != 0 {
                (*(sde_crtc)).needs_hw_reset = ((1 as i32)) != 0;
            }
            if ((idle_pc_state) != ((0 as u32))) {
                sde_encoder_control_idle_pc(encoder, ((if ((idle_pc_state) == ((((1 as i32)) as u32))) { (1 as i32) } else { (0 as i32) })) != 0);
            }
            if ((sde_encoder_get_intf_mode(encoder)) == ((((2 as i32)) as u32))) {
                is_vid = ((1 as i32)) != 0;
            }
        }
    }
    if (*(sde_crtc)).needs_hw_reset {
        (*(sde_crtc)).frame_trigger_mode = (params).frame_trigger_mode;
        if (((((*(sde_crtc)).frame_trigger_mode) != ((((2 as i32)) as u32)))) && ((sde_crtc_reset_hw(crtc, old_state, (params).recovery_events_enabled)) != 0)) {
            is_error = ((1 as i32)) != 0;
        }
        (*(sde_crtc)).needs_hw_reset = ((0 as i32)) != 0;
    }
    sde_crtc_calc_fps(sde_crtc);
    trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"flush_event_thread\0".as_ptr()) as *const u8), (0 as i32));
    _sde_crtc_flush_frame_events(crtc);
    trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"flush_event_thread\0".as_ptr()) as *const u8), (0 as i32));
    (*(sde_crtc)).plane_mask_old = (*((*(crtc)).state)).plane_mask;
    if ((atomic_inc_return((((&raw mut (*(sde_crtc)).frame_pending)) as *mut atomic_t))) == ((1 as i32))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"crtc%d first commit\n\0".as_ptr()) as *const u8), ((*(crtc)).base).id);
            } else {
                (0 as i32);
            }
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_crtc_commit_kickoff\0".as_ptr()) as *const u8), (5527 as i32), ((-1i128) as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (13107 as i32), (3235823343 as u32));
    } else {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"crtc%d commit\n\0".as_ptr()) as *const u8), ((*(crtc)).base).id);
            } else {
                (0 as i32);
            }
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_crtc_commit_kickoff\0".as_ptr()) as *const u8), (5530 as i32), ((-1i128) as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (17476 as i32), (3235823343 as u32));
    }
    { let __lp = ((&raw mut (*(sde_crtc)).play_count)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    sde_vbif_clear_errors(sde_kms);
    if is_error {
        _sde_crtc_remove_pipe_flush(crtc);
        _sde_crtc_blend_setup(crtc, old_state, ((0 as i32)) != 0);
    }
    if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_crtc)).hwfence_features_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(sde_crtc)).hwfence_features_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(sde_crtc)).hwfence_features_mask)) as *mut u64)) as *const u64))) as i32) })) != 0) && ((!(is_vid)))) {
        sde_fence_update_hw_fences_txq((*(sde_crtc)).output_fence, ((0 as i32)) != 0, (0 as u32), (*(sde_kms)).debugfs_hw_fence);
    }
    if !((*(sde_crtc)).cesta_client).is_null() {
        encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
        {
            encoder = { {
}
((((((((*((((&raw mut ((*(dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(encoder)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; encoder = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(encoder)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                if (!(((((*((*(crtc)).state)).encoder_mask) & (drm_encoder_mask(((encoder) as *const drm_encoder))))) != 0)) {
                } else {
                    if sde_encoder_in_clone_mode(encoder) {
                        continue '__kf_loop_2;
                    }
                    if sde_encoder_check_curr_mode(encoder, (((1 as i32)) as u32)) {
                        continue '__kf_loop_2;
                    }
                    sde_encoder_begin_commit(encoder);
                }
            }
        }
    }
    {
        encoder = { {
}
((((((((*((((&raw mut ((*(dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(encoder)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; encoder = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(encoder)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
            if (((*(encoder)).crtc) != (crtc)) {
                continue '__kf_loop_3;
            }
            sde_encoder_kickoff(encoder, ((1 as i32)) != 0);
        }
    }
    if !((*(sde_crtc)).event).is_null() {
        { let mut __ret_warn_on: i32 = (((!((!(!((*(sde_crtc)).event).is_null()))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_drm_c0_sde_crtc_9();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    } else {
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(dev)).event_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        (*(sde_crtc)).event = (*((*(crtc)).state)).event;
        spin_unlock_irqrestore((((&raw mut (*(dev)).event_lock)) as *mut spinlock), flags);
    }
    trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"crtc_commit\0".as_ptr()) as *const u8), (0 as i32));
}

// source line 5589
unsafe extern "C" fn _sde_crtc_vblank_enable(mut sde_crtc: *mut sde_crtc, mut enable: bool) -> i32 {
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut enc: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    if (!(!(sde_crtc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid crtc\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_vblank_enable\0".as_ptr()) as *const u8), (5596 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    crtc = (((&raw mut (*(sde_crtc)).base)) as *mut drm_crtc);
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_crtc_vblank_enable\0".as_ptr()) as *const u8), (5603 as i32), ((-1i128) as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((enable) as i32), (((*(sde_crtc)).enabled) as i32), (*((*(crtc)).state)).encoder_mask, (*(sde_crtc)).cached_encoder_mask, (3235823343 as u32));
    if enable {
        let mut ret: i32 = pm_runtime_resume_and_get((*((*(crtc)).dev)).dev);
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to enable power resource %d\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_vblank_enable\0".as_ptr()) as *const u8), (5610 as i32), ret) };
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_crtc_vblank_enable\0".as_ptr()) as *const u8), (5611 as i32), ((-1i128) as i32), ret, (60333 as i32), (3235823343 as u32));
            return ret;
        }
        mutex_lock((((&raw mut (*(sde_crtc)).crtc_lock)) as *mut mutex));
        {
            enc = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(enc)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; enc = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(enc)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if (!(((((*(sde_crtc)).cached_encoder_mask) & (drm_encoder_mask(((enc) as *const drm_encoder))))) != 0)) {
                } else {
                    if sde_encoder_in_clone_mode(enc) {
                        continue '__kf_loop_1;
                    }
                    sde_encoder_register_vblank_callback(enc, Some(sde_crtc_vblank_cb), ((crtc) as *mut core::ffi::c_void));
                }
            }
        }
        mutex_unlock((((&raw mut (*(sde_crtc)).crtc_lock)) as *mut mutex));
    } else {
        mutex_lock((((&raw mut (*(sde_crtc)).crtc_lock)) as *mut mutex));
        {
            enc = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(enc)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; enc = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(enc)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                if (!(((((*(sde_crtc)).cached_encoder_mask) & (drm_encoder_mask(((enc) as *const drm_encoder))))) != 0)) {
                } else {
                    if sde_encoder_in_clone_mode(enc) {
                        continue '__kf_loop_2;
                    }
                    sde_encoder_register_vblank_callback(enc, (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, i64)>::None), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                }
            }
        }
        mutex_unlock((((&raw mut (*(sde_crtc)).crtc_lock)) as *mut mutex));
        pm_runtime_put_sync((*((*(crtc)).dev)).dev);
    }
    return (0 as i32);
}

// source line 5639
unsafe extern "C" fn _sde_crtc_reserve_resource(mut crtc: *mut drm_crtc, mut conn: *mut drm_connector) {
    let mut min_transfer_time: u32 = (0 as u32);
    let mut lm_count: u32 = (((1 as i32)) as u32);
    let mut mode_clock_hz: u64 = (0 as u64);
    let mut updated_fps: u64 = (0 as u64);
    let mut topology_id: u64 = 0 as u64;
    let mut encoder: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    if (((!(!(crtc).is_null()))) || ((!(!(conn).is_null())))) {
        return;
    }
    encoder = (*((*(conn)).state)).best_encoder;
    if (!(sde_encoder_is_built_in_display(encoder))) {
        return;
    }
    if sde_encoder_check_curr_mode(encoder, (((2 as i32)) as u32)) {
        sde_encoder_get_transfer_time(encoder, (((&raw mut (min_transfer_time))) as *mut u32));
    }
    if (min_transfer_time) != 0 {
        updated_fps = (({ let __a: u32 = (((((((1000000 as i32)) as u32)).wrapping_add(min_transfer_time))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = min_transfer_time; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u64);
    } else {
        updated_fps = ((drm_mode_vrefresh((((((&raw mut (*(crtc)).mode)) as *mut drm_display_mode)) as *const drm_display_mode))) as u64);
    }
    topology_id = sde_connector_get_topology_name(conn);
    if ((((((((((((((topology_id) == ((((4 as i32)) as u64)))) || (((topology_id) == ((((5 as i32)) as u64)))))) || (((topology_id) == ((((9 as i32)) as u64)))))) || (((topology_id) == ((((6 as i32)) as u64)))))) || (((topology_id) == ((((8 as i32)) as u64)))))) || (((topology_id) == ((((7 as i32)) as u64)))))) || (((topology_id) == ((((15 as i32)) as u64))))) {
        lm_count = (((2 as i32)) as u32);
    } else {
        if ((((((((((topology_id) == ((((11 as i32)) as u64)))) || (((topology_id) == ((((12 as i32)) as u64)))))) || (((topology_id) == ((((13 as i32)) as u64)))))) || (((topology_id) == ((((14 as i32)) as u64)))))) || (((topology_id) == ((((16 as i32)) as u64))))) {
            lm_count = (((4 as i32)) as u32);
        }
    }
    mode_clock_hz = { let mut x_: u64 = ((((((((((*(crtc)).mode).htotal) as i32)).wrapping_mul(((((*(crtc)).mode).vtotal) as i32)))) as u64)).wrapping_mul(updated_fps));
let mut n_: i32 = (105 as i32);
let mut d_: i32 = (100 as i32);
let mut q: u64 = { let __a: u64 = x_; let __b: u64 = ((d_) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
let mut r: u64 = { let __a: u64 = x_; let __b: u64 = ((d_) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
((((q).wrapping_mul(((n_) as u64)))).wrapping_add({ let __a: u64 = ((r).wrapping_mul(((n_) as u64))); let __b: u64 = ((d_) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) };
    mode_clock_hz = div_u64(mode_clock_hz, lm_count);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[%s] h=%d v=%d fps=%lld lm=%d mode_clk=%llu\n\0".as_ptr()) as *const u8), (((&raw mut ((*(crtc)).mode).name)) as *mut u8), ((((*(crtc)).mode).htotal) as i32), ((((*(crtc)).mode).vtotal) as i32), updated_fps, lm_count, mode_clock_hz);
        } else {
            (0 as i32);
        }
    }
    sde_core_perf_crtc_reserve_res(crtc, mode_clock_hz);
}

// source line 5681
unsafe extern "C" fn sde_crtc_duplicate_state(mut crtc: *mut drm_crtc) -> *mut drm_crtc_state {
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut dev: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut drm_prop: *mut drm_property = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_property);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut old_cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    if (((!(!(crtc).is_null()))) || ((!(!((*(crtc)).state).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument(s)\n\0".as_ptr()) as *const u8), ((b"sde_crtc_duplicate_state\0".as_ptr()) as *const u8), (5690 as i32)) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc_state);
    }
    sde_kms = _sde_crtc_get_kms(crtc);
    if (!(!(sde_kms).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid kms\n\0".as_ptr()) as *const u8), ((b"sde_crtc_duplicate_state\0".as_ptr()) as *const u8), (5696 as i32)) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc_state);
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    old_cstate = { {
}
((((((((*(crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    dev = (*(crtc)).dev;
    if (*(old_cstate)).cont_splash_populated {
        (*((*(crtc)).state)).plane_mask = (0 as u32);
        (*((*(crtc)).state)).connector_mask = (0 as u32);
        (*((*(crtc)).state)).encoder_mask = (0 as u32);
        (*((*(crtc)).state)).enable = ((0 as i32)) != 0;
        (*(old_cstate)).cont_splash_populated = ((0 as i32)) != 0;
    }
    cstate = ((msm_property_alloc_state((((&raw mut (*(sde_crtc)).property_info)) as *mut msm_property_info))) as *mut sde_crtc_state);
    if (!(!(cstate).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to allocate state\n\0".as_ptr()) as *const u8), ((b"sde_crtc_duplicate_state\0".as_ptr()) as *const u8), (5715 as i32)) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc_state);
    }
    msm_property_duplicate_state((((&raw mut (*(sde_crtc)).property_info)) as *mut msm_property_info), ((old_cstate) as *mut core::ffi::c_void), ((cstate) as *mut core::ffi::c_void), (((&raw mut (*(cstate)).property_state)) as *mut msm_property_state), (((&raw mut (*(cstate)).property_values)) as *mut msm_property_value));
    sde_cp_duplicate_state_info((((&raw mut (*(old_cstate)).base)) as *mut drm_crtc_state), (((&raw mut (*(cstate)).base)) as *mut drm_crtc_state));
    if (((((!((atomic_read((((((&raw mut (*(dev)).open_count)) as *mut atomic_t)) as *const atomic_t))) != 0))) && ((((sde_vm_owns_hw(sde_kms)) as i32)) != 0))) && ((((sde_in_trusted_vm(((sde_kms) as *const sde_kms))) as i32)) != 0)) {
        drm_prop = msm_property_index_to_drm_property((((&raw mut (*(sde_crtc)).property_info)) as *mut msm_property_info), (((24 as i32)) as u32));
        sde_crtc_atomic_set_property(crtc, (((&raw mut (*(cstate)).base)) as *mut drm_crtc_state), drm_prop, (((1 as i32)) as u64));
    }
    __drm_atomic_helper_crtc_duplicate_state(crtc, (((&raw mut (*(cstate)).base)) as *mut drm_crtc_state));
    return (((&raw mut (*(cstate)).base)) as *mut drm_crtc_state);
}

// source line 5744
unsafe extern "C" fn sde_crtc_create_state(mut crtc: *mut drm_crtc) -> *mut drm_crtc_state {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    if (!(!(crtc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid crtc\n\0".as_ptr()) as *const u8), ((b"sde_crtc_create_state\0".as_ptr()) as *const u8), (5750 as i32)) };
        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut drm_crtc_state);
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    cstate = ((msm_property_alloc_state((((&raw mut (*(sde_crtc)).property_info)) as *mut msm_property_info))) as *mut sde_crtc_state);
    if (!(!(cstate).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to allocate state\n\0".as_ptr()) as *const u8), ((b"sde_crtc_create_state\0".as_ptr()) as *const u8), (5757 as i32)) };
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut drm_crtc_state);
    }
    msm_property_reset_state((((&raw mut (*(sde_crtc)).property_info)) as *mut msm_property_info), ((cstate) as *mut core::ffi::c_void), (((&raw mut (*(cstate)).property_state)) as *mut msm_property_state), (((&raw mut (*(cstate)).property_values)) as *mut msm_property_value));
    _sde_crtc_set_input_fence_timeout(cstate);
    ((*(cstate)).base).crtc = crtc;
    return (((&raw mut (*(cstate)).base)) as *mut drm_crtc_state);
}

// source line 5771
unsafe extern "C" fn sde_crtc_clear_cached_mixer_cfg(mut crtc: *mut drm_crtc) {
    let mut sde_crtc: *mut sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    let mut hw_lm: *mut sde_hw_mixer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_mixer);
    let mut lm_idx: i32 = 0 as i32;
    {
        lm_idx = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = lm_idx; let __nv = (__old).wrapping_add(1); lm_idx = __nv; __old }; }
            if !(((((lm_idx) as u32)) < ((*(sde_crtc)).num_mixers))) { break '__kf_loop_1; }
            hw_lm = ((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((lm_idx) as isize))).hw_lm;
            ((*(hw_lm)).cfg).out_width = (0 as u32);
            ((*(hw_lm)).cfg).out_height = (0 as u32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_crtc_clear_cached_mixer_cfg\0".as_ptr()) as *const u8), (5784 as i32), ((-1i128) as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (3235823343 as u32));
}

// source line 5787
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_crtc_reset_sw_state(mut crtc: *mut drm_crtc) {
    let mut cstate: *mut sde_crtc_state = { {
}
((((((((*(crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    let mut plane: *mut drm_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane);
    let mut sde_crtc: *mut sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    {
        plane = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).plane_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_plane) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_plane = { {
}
(((((((((*(plane)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_plane) }; plane = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(plane)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).plane_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(((((*((*(crtc)).state)).plane_mask) & (drm_plane_mask(((plane) as *const drm_plane))))) != 0)) {
            } else {
                sde_plane_set_revalidate(plane, ((1 as i32)) != 0);
            }
        }
    }
    sde_crtc_clear_cached_mixer_cfg(crtc);
    set_bit((((1 as i32)) as i64), (((((&raw mut (*(sde_crtc)).revalidate_mask)) as *mut u64)) as *mut u64));
    if ((*(cstate)).num_ds_enabled) != 0 {
        set_bit((0 as i64), (((((&raw mut (*(cstate)).dirty)) as *mut u64)) as *mut u64));
    }
}

// source line 5806
unsafe extern "C" fn sde_crtc_post_ipc(mut crtc: *mut drm_crtc) {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut encoder: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    cstate = { {
}
((((((((*(crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    {
        encoder = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(encoder)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; encoder = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(encoder)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(((((*((*(crtc)).state)).encoder_mask) & (drm_encoder_mask(((encoder) as *const drm_encoder))))) != 0)) {
            } else {
                sde_encoder_virt_restore(encoder);
            }
        }
    }
    sde_core_perf_crtc_update_uidle(crtc, ((1 as i32)) != 0);
    sde_cp_crtc_post_ipc(crtc);
}

// source line 5825
unsafe extern "C" fn sde_crtc_mmrm_cb_notification(mut crtc: *mut drm_crtc) {
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut requested_clk: u64 = 0 as u64;
    let mut kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    if (!(!((*((*(crtc)).dev)).dev_private).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] invalid crtc priv\n\0".as_ptr()) as *const u8), ((b"sde_crtc_mmrm_cb_notification\0".as_ptr()) as *const u8), (5832 as i32)) };
        return;
    }
    r#priv = (((*((*(crtc)).dev)).dev_private) as *mut msm_drm_private);
    kms = { {
}
((((((((*(r#priv)).kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
    if (!(!(kms).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid parameters\n\0".as_ptr()) as *const u8), ((b"sde_crtc_mmrm_cb_notification\0".as_ptr()) as *const u8), (5838 as i32)) };
        return;
    }
    requested_clk = sde_power_mmrm_get_requested_clk((((&raw mut (*(r#priv)).phandle)) as *mut sde_power_handle), ((*(kms)).perf).clk_name);
    sde_crtc_event_notify(crtc, (2147483659 as u32), (((((&raw mut (requested_clk))) as *mut u64)) as *mut core::ffi::c_void), (((8u64)) as u32));
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"crtc[%d]: MMRM cb notified clk:%lu\n\0".as_ptr()) as *const u8), ((*(crtc)).base).id, requested_clk);
        } else {
            (0 as i32);
        }
    }
}

// source line 5852
unsafe extern "C" fn sde_crtc_handle_power_event(mut event_type: u32, mut arg: *mut core::ffi::c_void) {
    let mut crtc: *mut drm_crtc = ((arg) as *mut drm_crtc);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut encoder: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut power_on: u32 = 0 as u32;
    let mut flags: u64 = 0 as u64;
    let mut node: *mut sde_crtc_irq_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_irq_info);
    let mut ret: i32 = (0 as i32);
    if (!(!(crtc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid crtc\n\0".as_ptr()) as *const u8), ((b"sde_crtc_handle_power_event\0".as_ptr()) as *const u8), (5863 as i32)) };
        return;
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    mutex_lock((((&raw mut (*(sde_crtc)).crtc_lock)) as *mut mutex));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_crtc_handle_power_event\0".as_ptr()) as *const u8), (5870 as i32), ((-1i128) as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), event_type, (3235823343 as u32));
    match ((event_type) as i128) {
        8 => '__kf_sw_1: {
            {
                {
                    (1 as i32);
                    flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(sde_crtc)).spin_lock)) as *mut spinlock)));
                }
                {
                }
                {
                }
            }
            {
                node = { {
}
((((((((*((((&raw mut (*(sde_crtc)).user_event_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_irq_info) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut sde_crtc_irq_info = { {
}
(((((((((*(node)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_irq_info) }; node = __v; __v }; }
                    if !((!((list_is_head((((((&raw mut (*(node)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(sde_crtc)).user_event_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                    ret = (0 as i32);
                    if ((*(node)).func).is_some() {
                        ret = (((*(node)).func).unwrap_unchecked())(crtc, ((1 as i32)) != 0, (((&raw mut (*(node)).irq)) as *mut sde_irq_callback));
                    }
                    if (ret) != 0 {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]%s failed to enable event %x\n\0".as_ptr()) as *const u8), ((b"sde_crtc_handle_power_event\0".as_ptr()) as *const u8), (5881 as i32), (((&raw mut (*(sde_crtc)).name)) as *mut u8), (*(node)).event) };
                    }
                }
            }
            spin_unlock_irqrestore((((&raw mut (*(sde_crtc)).spin_lock)) as *mut spinlock), flags);
            sde_crtc_post_ipc(crtc);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            {
                encoder = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(encoder)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; encoder = __v; __v }; }
                    if !((!((list_is_head((((((&raw mut (*(encoder)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
                    if (!(((((*((*(crtc)).state)).encoder_mask) & (drm_encoder_mask(((encoder) as *const drm_encoder))))) != 0)) {
                    } else {
                        sde_encoder_idle_pc_enter(encoder);
                    }
                }
            }
            {
                {
                    (1 as i32);
                    flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(sde_crtc)).spin_lock)) as *mut spinlock)));
                }
                {
                }
                {
                }
            }
            node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_irq_info);
            {
                node = { {
}
((((((((*((((&raw mut (*(sde_crtc)).user_event_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_irq_info) };
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __v: *mut sde_crtc_irq_info = { {
}
(((((((((*(node)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_irq_info) }; node = __v; __v }; }
                    if !((!((list_is_head((((((&raw mut (*(node)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(sde_crtc)).user_event_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_4; }
                    ret = (0 as i32);
                    if ((*(node)).func).is_some() {
                        ret = (((*(node)).func).unwrap_unchecked())(crtc, ((0 as i32)) != 0, (((&raw mut (*(node)).irq)) as *mut sde_irq_callback));
                    }
                    if (ret) != 0 {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]%s failed to disable event %x\n\0".as_ptr()) as *const u8), ((b"sde_crtc_handle_power_event\0".as_ptr()) as *const u8), (5900 as i32), (((&raw mut (*(sde_crtc)).name)) as *mut u8), (*(node)).event) };
                    }
                }
            }
            spin_unlock_irqrestore((((&raw mut (*(sde_crtc)).spin_lock)) as *mut spinlock), flags);
            sde_cp_crtc_pre_ipc(crtc);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            sde_crtc_reset_sw_state(crtc);
            sde_cp_crtc_suspend(crtc);
            power_on = (0 as u32);
            sde_crtc_event_notify(crtc, (2147483652 as u32), (((((&raw mut (power_on))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            sde_crtc_mmrm_cb_notification(crtc);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"event:%d not handled\n\0".as_ptr()) as *const u8), event_type);
                } else {
                    (0 as i32);
                }
            }
            break '__kf_sw_1;
        },
    }
    mutex_unlock((((&raw mut (*(sde_crtc)).crtc_lock)) as *mut mutex));
}

// source line 5924
unsafe extern "C" fn _sde_crtc_reset(mut crtc: *mut drm_crtc) {
    let mut sde_crtc: *mut sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    let mut cstate: *mut sde_crtc_state = { {
}
((((((((*(crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    sde_crtc_clear_cached_mixer_cfg(crtc);
    memset((((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)) as *mut core::ffi::c_void), (0 as i32), (384u64));
    (*(sde_crtc)).num_mixers = (0 as u32);
    (*(sde_crtc)).mixers_swapped = ((0 as i32)) != 0;
    (*(cstate)).bw_control = ((0 as i32)) != 0;
    (*(cstate)).bw_split_vote = ((0 as i32)) != 0;
    (*(cstate)).hwfence_in_fences_set = ((0 as i32)) != 0;
    sde_crtc_static_img_control(crtc, (0 as u32), ((0 as i32)) != 0);
}

// source line 5944
unsafe extern "C" fn sde_crtc_disable(mut crtc: *mut drm_crtc) {
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut encoder: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut flags: u64 = 0 as u64;
    let mut node: *mut sde_crtc_irq_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_irq_info);
    let mut power_on: u32 = 0 as u32;
    let mut in_cont_splash: bool = ((0 as i32)) != 0;
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut intf_mode: u32 = 0 as u32;
    let mut hw_ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    if (((((((!(!(crtc).is_null()))) || ((!(!((*(crtc)).dev).is_null()))))) || ((!(!((*((*(crtc)).dev)).dev_private).is_null()))))) || ((!(!((*(crtc)).state).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid crtc\n\0".as_ptr()) as *const u8), ((b"sde_crtc_disable\0".as_ptr()) as *const u8), (5960 as i32)) };
        return;
    }
    sde_kms = _sde_crtc_get_kms(crtc);
    if (!(!(sde_kms).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid kms\n\0".as_ptr()) as *const u8), ((b"sde_crtc_disable\0".as_ptr()) as *const u8), (5966 as i32)) };
        return;
    }
    if (!(sde_kms_power_resource_is_enabled((*(crtc)).dev))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]power resource is not enabled\n\0".as_ptr()) as *const u8), ((b"sde_crtc_disable\0".as_ptr()) as *const u8), (5971 as i32)) };
        return;
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    cstate = { {
}
((((((((*(crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    r#priv = (((*((*(crtc)).dev)).dev_private) as *mut msm_drm_private);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"crtc%d\n\0".as_ptr()) as *const u8), ((*(crtc)).base).id);
        } else {
            (0 as i32);
        }
    }
    intf_mode = sde_crtc_get_intf_mode(crtc, (*(crtc)).state);
    if ((((intf_mode) != ((((3 as i32)) as u32)))) && (((intf_mode) != ((((4 as i32)) as u32))))) {
        _sde_crtc_flush_vblank_events(crtc);
        drm_crtc_vblank_off(crtc);
    }
    mutex_lock((((&raw mut (*(sde_crtc)).crtc_lock)) as *mut mutex));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_crtc_disable\0".as_ptr()) as *const u8), (5989 as i32), (4 as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (3235823343 as u32));
    sde_cp_crtc_suspend(crtc);
    mutex_unlock((((&raw mut (*(sde_crtc)).crtc_lock)) as *mut mutex));
    kthread_flush_worker((((&raw mut ((*((((&raw mut (*(r#priv)).event_thread)) as *mut msm_drm_thread)).wrapping_offset(((*(crtc)).index) as isize))).worker)) as *mut kthread_worker));
    mutex_lock((((&raw mut (*(sde_crtc)).crtc_lock)) as *mut mutex));
    kthread_cancel_delayed_work_sync((((&raw mut (*(sde_crtc)).static_cache_read_work)) as *mut kthread_delayed_work));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_crtc_disable\0".as_ptr()) as *const u8), (6001 as i32), ((-1i128) as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*(sde_crtc)).enabled) as i32), (((*((*(crtc)).state)).active) as i32), (((*((*(crtc)).state)).enable) as i32), (*(sde_crtc)).cached_encoder_mask, (3235823343 as u32));
    (*(sde_crtc)).enabled = ((0 as i32)) != 0;
    (*(sde_crtc)).cached_encoder_mask = (0 as u32);
    sde_core_perf_crtc_update_uidle(crtc, ((0 as i32)) != 0);
    if (atomic_read((((((&raw mut (*(sde_crtc)).frame_pending)) as *mut atomic_t)) as *const atomic_t))) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]crtc%d frame_pending%d\n\0".as_ptr()) as *const u8), ((b"sde_crtc_disable\0".as_ptr()) as *const u8), (6010 as i32), ((*(crtc)).base).id, atomic_read((((((&raw mut (*(sde_crtc)).frame_pending)) as *mut atomic_t)) as *const atomic_t))) };
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_crtc_disable\0".as_ptr()) as *const u8), (6012 as i32), ((-1i128) as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), atomic_read((((((&raw mut (*(sde_crtc)).frame_pending)) as *mut atomic_t)) as *const atomic_t)), (17476 as i32), (3235823343 as u32));
        sde_core_perf_crtc_release_bw(crtc);
        atomic_set((((&raw mut (*(sde_crtc)).frame_pending)) as *mut atomic_t), (0 as i32));
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(sde_crtc)).spin_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    {
        node = { {
}
((((((((*((((&raw mut (*(sde_crtc)).user_event_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_irq_info) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut sde_crtc_irq_info = { {
}
(((((((((*(node)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_irq_info) }; node = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(node)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(sde_crtc)).user_event_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            ret = (0 as i32);
            if ((*(node)).func).is_some() {
                ret = (((*(node)).func).unwrap_unchecked())(crtc, ((0 as i32)) != 0, (((&raw mut (*(node)).irq)) as *mut sde_irq_callback));
            }
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]%s failed to disable event %x\n\0".as_ptr()) as *const u8), ((b"sde_crtc_disable\0".as_ptr()) as *const u8), (6024 as i32), (((&raw mut (*(sde_crtc)).name)) as *mut u8), (*(node)).event) };
            }
        }
    }
    spin_unlock_irqrestore((((&raw mut (*(sde_crtc)).spin_lock)) as *mut spinlock), flags);
    {
        encoder = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(encoder)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; encoder = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(encoder)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            if (!(((((*((*(crtc)).state)).encoder_mask) & (drm_encoder_mask(((encoder) as *const drm_encoder))))) != 0)) {
            } else {
                if (sde_encoder_in_cont_splash(encoder)) != 0 {
                    in_cont_splash = ((1 as i32)) != 0;
                    break '__kf_loop_2;
                }
            }
        }
    }
    if (((!(in_cont_splash))) && ((!(!((*(sde_crtc)).cesta_client).is_null())))) {
        sde_core_perf_crtc_update(crtc, (((4 as i32)) as u32));
    }
    mutex_lock((((&raw mut (*(sde_crtc)).crtc_cesta_client_lock)) as *mut mutex));
    (*(sde_crtc)).cesta_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cesta_client);
    mutex_unlock((((&raw mut (*(sde_crtc)).crtc_cesta_client_lock)) as *mut mutex));
    {
        encoder = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(encoder)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; encoder = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(encoder)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
            if (!(((((*((*(crtc)).state)).encoder_mask) & (drm_encoder_mask(((encoder) as *const drm_encoder))))) != 0)) {
            } else {
                sde_encoder_register_frame_event_callback(encoder, (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, i64)>::None), (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc));
                (*(cstate)).rsc_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rsc_client);
                (*(cstate)).rsc_update = ((0 as i32)) != 0;
                if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((9 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((9 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                    sde_encoder_control_idle_pc(encoder, ((1 as i32)) != 0);
                }
            }
        }
    }
    if !((*(sde_crtc)).power_event).is_null() {
        sde_power_handle_unregister_event((((&raw mut (*(r#priv)).phandle)) as *mut sde_power_handle), (*(sde_crtc)).power_event);
        (*(sde_crtc)).power_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_power_event);
    }
    if (((!((*((*(crtc)).state)).active))) || ((!((*((*(crtc)).state)).enable)))) {
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_crtc)).hwfence_features_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(sde_crtc)).hwfence_features_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(sde_crtc)).hwfence_features_mask)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            hw_ctl = _sde_crtc_get_hw_ctl(crtc);
        }
        sde_fence_signal((*(sde_crtc)).output_fence, ktime_get(), (((1 as i32)) as u32), hw_ctl);
        {
            i = (0 as i32);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
                if !(((i) < ((*(cstate)).num_connectors))) { break '__kf_loop_4; }
                sde_connector_commit_reset((*((((&raw mut (*(cstate)).connectors)) as *mut *mut drm_connector)).wrapping_offset((i) as isize)), ktime_get());
            }
        }
    }
    _sde_crtc_reset(crtc);
    sde_cp_crtc_disable(crtc);
    power_on = (0 as u32);
    sde_crtc_event_notify(crtc, (2147483650 as u32), (((((&raw mut (power_on))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
    if (*(sde_crtc)).opr_event_notify_enabled {
        memset((((((&raw mut (*(sde_crtc)).previous_opr_value)) as *mut sde_opr_value)) as *mut core::ffi::c_void), (0 as i32), (12u64));
    }
    mutex_unlock((((&raw mut (*(sde_crtc)).crtc_lock)) as *mut mutex));
}

// source line 6099
unsafe extern "C" fn sde_crtc_enable(mut crtc: *mut drm_crtc, mut old_state: *mut drm_atomic_commit) {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut encoder: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut flags: u64 = 0 as u64;
    let mut node: *mut sde_crtc_irq_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_irq_info);
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut msm_mode: *mut msm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_display_mode);
    let mut intf_mode: u32 = 0 as u32;
    let mut kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    if (((((!(!(crtc).is_null()))) || ((!(!((*(crtc)).dev).is_null()))))) || ((!(!((*((*(crtc)).dev)).dev_private).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid crtc\n\0".as_ptr()) as *const u8), ((b"sde_crtc_enable\0".as_ptr()) as *const u8), (6118 as i32)) };
        return;
    }
    kms = _sde_crtc_get_kms(crtc);
    if (((!(!(kms).is_null()))) || ((!(!((*(kms)).catalog).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid kms handle\n\0".as_ptr()) as *const u8), ((b"sde_crtc_enable\0".as_ptr()) as *const u8), (6123 as i32)) };
        return;
    }
    r#priv = (((*((*(crtc)).dev)).dev_private) as *mut msm_drm_private);
    cstate = { {
}
((((((((*(crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    if (!(sde_kms_power_resource_is_enabled((*(crtc)).dev))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]power resource is not enabled\n\0".as_ptr()) as *const u8), ((b"sde_crtc_enable\0".as_ptr()) as *const u8), (6131 as i32)) };
        return;
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"crtc%d\n\0".as_ptr()) as *const u8), ((*(crtc)).base).id);
        } else {
            (0 as i32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_crtc_enable\0".as_ptr()) as *const u8), (6136 as i32), (4 as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (3235823343 as u32));
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    if (!((*(sde_crtc)).enabled)) {
        (*(sde_crtc)).cached_encoder_mask = (*((*(crtc)).state)).encoder_mask;
        intf_mode = sde_crtc_get_intf_mode(crtc, (*(crtc)).state);
        if ((((intf_mode) != ((((3 as i32)) as u32)))) && (((intf_mode) != ((((4 as i32)) as u32))))) {
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(kms)).catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((23 as i32)) as u64), (((((&raw mut (*((*(kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((23 as i32)) as u64), (((((&raw mut (*((*(kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                drm_crtc_set_max_vblank_count(crtc, (((((2147483647 as u32)) as i32)) as u32));
            }
            drm_crtc_vblank_on(crtc);
        }
    }
    mutex_lock((((&raw mut (*(sde_crtc)).crtc_lock)) as *mut mutex));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_crtc_enable\0".as_ptr()) as *const u8), (6158 as i32), ((-1i128) as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*(sde_crtc)).enabled) as i32), (3235823343 as u32));
    sde_core_perf_crtc_update_uidle(crtc, ((1 as i32)) != 0);
    msm_mode = sde_crtc_get_msm_mode((*(crtc)).state);
    if (!(!(msm_mode).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid msm mode, %s\n\0".as_ptr()) as *const u8), ((b"sde_crtc_enable\0".as_ptr()) as *const u8), (6169 as i32), (((&raw mut ((*((*(crtc)).state)).adjusted_mode).name)) as *mut u8)) };
        return;
    }
    if (*(sde_crtc)).enabled {
        if (((((msm_is_mode_seamless_dms(((msm_mode) as *const msm_display_mode))) as i32)) != 0) || ((((msm_is_mode_seamless_dyn_clk(((msm_mode) as *const msm_display_mode))) as i32)) != 0)) {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"%s extra crtc enable expected during DMS\n\0".as_ptr()) as *const u8), (((&raw mut (*(sde_crtc)).name)) as *mut u8));
            } else {
                (0 as i32);
            }
        } else {
            { let mut __ret_warn_on: i32 = ((true) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    {
    }
    __warn_printk(((b"%s unexpected crtc enable\n\0".as_ptr()) as *const u8), (((&raw mut (*(sde_crtc)).name)) as *mut u8));
    __kabi_asm_msm_drm_c0_sde_crtc_10();
    {
    }
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
        }
        mutex_unlock((((&raw mut (*(sde_crtc)).crtc_lock)) as *mut mutex));
        return;
    }
    {
        encoder = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(encoder)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; encoder = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(encoder)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(((((*((*(crtc)).state)).encoder_mask) & (drm_encoder_mask(((encoder) as *const drm_encoder))))) != 0)) {
            } else {
                sde_encoder_register_frame_event_callback(encoder, Some(sde_crtc_frame_event_cb), crtc);
                sde_crtc_static_img_control(crtc, (((2 as i32)) as u32), sde_encoder_check_curr_mode(encoder, (((1 as i32)) as u32)));
            }
        }
    }
    (*(sde_crtc)).enabled = ((1 as i32)) != 0;
    sde_cp_crtc_enable(crtc);
    sde_cp_crtc_resume(crtc);
    mutex_unlock((((&raw mut (*(sde_crtc)).crtc_lock)) as *mut mutex));
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(sde_crtc)).spin_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    {
        node = { {
}
((((((((*((((&raw mut (*(sde_crtc)).user_event_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_irq_info) };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut sde_crtc_irq_info = { {
}
(((((((((*(node)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_irq_info) }; node = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(node)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(sde_crtc)).user_event_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            ret = (0 as i32);
            if ((*(node)).func).is_some() {
                ret = (((*(node)).func).unwrap_unchecked())(crtc, ((1 as i32)) != 0, (((&raw mut (*(node)).irq)) as *mut sde_irq_callback));
            }
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]%s failed to enable event %x\n\0".as_ptr()) as *const u8), ((b"sde_crtc_enable\0".as_ptr()) as *const u8), (6206 as i32), (((&raw mut (*(sde_crtc)).name)) as *mut u8), (*(node)).event) };
            }
        }
    }
    spin_unlock_irqrestore((((&raw mut (*(sde_crtc)).spin_lock)) as *mut spinlock), flags);
    (*(sde_crtc)).power_event = sde_power_handle_register_event((((&raw mut (*(r#priv)).phandle)) as *mut sde_power_handle), (((27 as i32)) as u32), Some(sde_crtc_handle_power_event), ((crtc) as *mut core::ffi::c_void), (((&raw mut (*(sde_crtc)).name)) as *mut u8));
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(cstate)).num_connectors))) { break '__kf_loop_3; }
            sde_connector_schedule_status_work((*((((&raw mut (*(cstate)).connectors)) as *mut *mut drm_connector)).wrapping_offset((i) as isize)), ((1 as i32)) != 0);
            _sde_crtc_reserve_resource(crtc, (*((((&raw mut (*(cstate)).connectors)) as *mut *mut drm_connector)).wrapping_offset((i) as isize)));
        }
    }
}

// source line 6224
unsafe extern "C" fn _sde_crtc_excl_dim_layer_check(mut crtc: *mut drm_crtc, mut state: *mut drm_crtc_state, mut pstates: *mut plane_state, mut cnt: i32) -> i32 {
    let mut cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut mode: *mut drm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_display_mode);
    let mut pstate: *const drm_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *const drm_plane_state);
    let mut sde_pstate: *mut sde_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane_state);
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut rect: *mut sde_rect = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_rect);
    let mut crtc_width: u32 = 0 as u32;
    let mut crtc_height: u32 = 0 as u32;
    '__lbl_end: {
        cstate = { {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
        mode = (((&raw mut (*(state)).adjusted_mode)) as *mut drm_display_mode);
        rc = (0 as i32);
        sde_crtc_get_resolution(crtc, state, mode, (((&raw mut (crtc_width))) as *mut u32), (((&raw mut (crtc_height))) as *mut u32));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(cstate)).num_dim_layers))) { break '__kf_loop_1; }
                rect = (((&raw mut ((*((((&raw mut (*(cstate)).dim_layer)) as *mut sde_hw_dim_layer)).wrapping_offset((i) as isize))).rect)) as *mut sde_rect);
                if (((((((((((((((*(rect)).h) as u32)) > (crtc_height))) || ((((((*(rect)).y) as u32)) > (((crtc_height).wrapping_sub((((*(rect)).h) as u32)))))))) || ((((((((*(rect)).w) as u32)) > (crtc_width))) || ((((((*(rect)).x) as u32)) > (((crtc_width).wrapping_sub((((*(rect)).w) as u32)))))))))) || (((((*((((&raw mut (*(cstate)).dim_layer)) as *mut sde_hw_dim_layer)).wrapping_offset((i) as isize))).stage) >= ((((12 as i32)) as u32)))))) || ((!(((*(rect)).w) != 0))))) || ((!(((*(rect)).h) != 0)))) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]crtc:%d wxh:%dx%d, invalid dim_layer:{%d,%d,%d,%d}, stage:%d\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_excl_dim_layer_check\0".as_ptr()) as *const u8), (6246 as i32), (if !((*(state)).crtc).is_null() { ((*((*(state)).crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), crtc_width, crtc_height, (((*(rect)).x) as i32), (((*(rect)).y) as i32), (((*(rect)).w) as i32), (((*(rect)).h) as i32), ((*((((&raw mut (*(cstate)).dim_layer)) as *mut sde_hw_dim_layer)).wrapping_offset((i) as isize))).stage) };
                    rc = ((7 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (cnt))) { break '__kf_loop_2; }
                pstate = ((*(pstates).wrapping_offset((i) as isize))).drm_pstate;
                sde_pstate = { {
}
(((((((pstate) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) };
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"p %d z %d src{%d,%d,%d,%d} excl_rect{%d,%d,%d,%d}\n\0".as_ptr()) as *const u8), (if !((*(pstate)).plane).is_null() { ((*((*(pstate)).plane)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((*(pstates).wrapping_offset((i) as isize))).stage, (*(pstate)).crtc_x, (*(pstate)).crtc_y, (*(pstate)).crtc_w, (*(pstate)).crtc_h, ((((*(sde_pstate)).excl_rect).x) as i32), ((((*(sde_pstate)).excl_rect).y) as i32), ((((*(sde_pstate)).excl_rect).w) as i32), ((((*(sde_pstate)).excl_rect).h) as i32));
                    } else {
                        (0 as i32);
                    }
                }
            }
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 6267
unsafe extern "C" fn _sde_crtc_check_secure_blend_config(mut crtc: *mut drm_crtc, mut state: *mut drm_crtc_state, mut pstates: *mut plane_state, mut cstate: *mut sde_crtc_state, mut sde_kms: *mut sde_kms, mut cnt: i32, mut secure: i32, mut fb_ns: i32, mut fb_sec: i32, mut fb_sec_dir: i32) -> i32 {
    let mut plane: *mut drm_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane);
    let mut i: i32 = 0 as i32;
    if ((secure) == ((1 as i32))) {
        if (((fb_ns) != 0) || ((fb_sec) != 0)) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]crtc%d: invalid fb_modes Sec:%d, NS:%d, Sec_Dir:%d\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_check_secure_blend_config\0".as_ptr()) as *const u8), (6285 as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), fb_sec, fb_ns, fb_sec_dir) };
            return ((22 as i32)).wrapping_neg();
        }
        {
            i = (1 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (cnt))) { break '__kf_loop_1; }
                if (((!(!(((*(pstates).wrapping_offset((i) as isize))).drm_pstate).is_null()))) || ((!(!((*(((*(pstates).wrapping_offset((i) as isize))).drm_pstate)).plane).is_null())))) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]crtc%d: invalid pstate at i:%d\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_check_secure_blend_config\0".as_ptr()) as *const u8), (6297 as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), i) };
                    return ((22 as i32)).wrapping_neg();
                }
                plane = (*(((*(pstates).wrapping_offset((i) as isize))).drm_pstate)).plane;
                if (!(sde_plane_is_sec_ui_allowed(plane))) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]crtc%d: sec-ui not allowed in p%d\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_check_secure_blend_config\0".as_ptr()) as *const u8), (6304 as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((*(plane)).base).id) };
                    return ((22 as i32)).wrapping_neg();
                } else {
                    if ((((*(pstates).wrapping_offset((i) as isize))).stage) != (((*(pstates).wrapping_offset((((i).wrapping_sub((1 as i32)))) as isize))).stage)) {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]crtc%d: invalid blend stages %d:%d, %d:%d\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_check_secure_blend_config\0".as_ptr()) as *const u8), (6311 as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), i, ((*(pstates).wrapping_offset((i) as isize))).stage, ((i).wrapping_sub((1 as i32))), ((*(pstates).wrapping_offset((((i).wrapping_sub((1 as i32)))) as isize))).stage) };
                        return ((22 as i32)).wrapping_neg();
                    }
                }
            }
        }
        {
            i = (1 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(cstate)).num_dim_layers))) { break '__kf_loop_2; }
                if ((((*((((&raw mut (*(cstate)).dim_layer)) as *mut sde_hw_dim_layer)).wrapping_offset((i) as isize))).stage) != (((*((((&raw mut (*(cstate)).dim_layer)) as *mut sde_hw_dim_layer)).wrapping_offset((((i).wrapping_sub((1 as i32)))) as isize))).stage)) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]crtc%d: invalid dimlayer stage %d:%d, %d:%d\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_check_secure_blend_config\0".as_ptr()) as *const u8), (6324 as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), i, ((*((((&raw mut (*(cstate)).dim_layer)) as *mut sde_hw_dim_layer)).wrapping_offset((i) as isize))).stage, ((i).wrapping_sub((1 as i32))), ((*((((&raw mut (*(cstate)).dim_layer)) as *mut sde_hw_dim_layer)).wrapping_offset((((i).wrapping_sub((1 as i32)))) as isize))).stage) };
                    return ((22 as i32)).wrapping_neg();
                }
            }
        }
        if ((*((*(sde_kms)).catalog)).sui_supported_blendstage) != 0 {
            let mut sec_stage: i32 = (((if (cnt) != 0 { (*(((*(pstates).wrapping_offset(((0 as i32)) as isize))).sde_pstate)).stage } else { ((*((((&raw mut (*(cstate)).dim_layer)) as *mut sde_hw_dim_layer)).wrapping_offset(((0 as i32)) as isize))).stage })) as i32);
            if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((13 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((13 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                { let __old = sec_stage; let __nv = __old.wrapping_sub((1 as i32)); sec_stage = __nv; __nv };
            }
            if (((((!((cnt) != 0))) && ((!(((*(cstate)).num_dim_layers) != 0))))) || ((((*((*(sde_kms)).catalog)).sui_supported_blendstage) != (((sec_stage) as u32))))) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]crtc%d: empty cnt%d/dim%d or bad stage%d\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_check_secure_blend_config\0".as_ptr()) as *const u8), (6348 as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), cnt, (*(cstate)).num_dim_layers, sec_stage) };
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    return (0 as i32);
}

// source line 6357
unsafe extern "C" fn _sde_crtc_check_secure_single_encoder(mut crtc: *mut drm_crtc, mut state: *mut drm_crtc_state, mut fb_sec_dir: i32) -> i32 {
    let mut encoder: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut encoder_cnt: i32 = (0 as i32);
    if (fb_sec_dir) != 0 {
        {
            encoder = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(encoder)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; encoder = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(encoder)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if (!(((((*(state)).encoder_mask) & (drm_encoder_mask(((encoder) as *const drm_encoder))))) != 0)) {
                } else {
                    { let __old = encoder_cnt; let __nv = (__old).wrapping_add(1); encoder_cnt = __nv; __old };
                }
            }
        }
        if ((encoder_cnt) > ((1 as i32))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]crtc:%d invalid number of encoders:%d\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_check_secure_single_encoder\0".as_ptr()) as *const u8), (6370 as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), encoder_cnt) };
            return ((22 as i32)).wrapping_neg();
        }
    }
    return (0 as i32);
}

// source line 6377
unsafe extern "C" fn _sde_crtc_check_secure_state_smmu_translation(mut crtc: *mut drm_crtc, mut state: *mut drm_crtc_state, mut sde_kms: *mut sde_kms, mut secure: i32, mut fb_ns: i32, mut fb_sec: i32, mut fb_sec_dir: i32) -> i32 {
    let mut smmu_state: *mut sde_kms_smmu_state_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms_smmu_state_data);
    let mut encoder: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut is_video_mode: i32 = 0 as i32;
    '__lbl_sec_err: {
        smmu_state = (((&raw mut (*(sde_kms)).smmu_state)) as *mut sde_kms_smmu_state_data);
        is_video_mode = (0 as i32);
        {
            encoder = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(encoder)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; encoder = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(encoder)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if (!(((((*(state)).encoder_mask) & (drm_encoder_mask(((encoder) as *const drm_encoder))))) != 0)) {
                } else {
                    if sde_encoder_is_dsi_display(encoder) {
                        { let __old = is_video_mode; let __nv = (__old | (((sde_encoder_check_curr_mode(encoder, (((1 as i32)) as u32))) as i32))); is_video_mode = __nv; __nv };
                    }
                }
            }
        }
        if (((((((fb_sec_dir) != 0) && (((secure) == ((0 as i32)))))) && ((((*(smmu_state)).state) != ((0 as u32)))))) && ((((*(smmu_state)).secure_level) == ((((1 as i32)) as u32))))) {
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_crtc_check_secure_state_smmu_translation\0".as_ptr()) as *const u8), (6401 as i32), ((-1i128) as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), fb_ns, fb_sec_dir, (*(smmu_state)).state, (*(smmu_state)).secure_level, secure, (3235823343 as u32));
            break '__lbl_sec_err;
        }
        if (((((((((is_video_mode) != 0) && (!(smmu_state).is_null()))) && (((*(state)).plane_mask) != 0))) && (((*((*(crtc)).state)).plane_mask) != 0))) && ((((((((fb_sec_dir) != 0) && ((((((*(smmu_state)).state) == ((0 as u32)))) && (((secure) == ((1 as i32)))))))) || ((((fb_ns) != 0) && ((((((*(smmu_state)).state) == ((((1 as i32)) as u32)))) || ((((*(smmu_state)).state) == ((((4 as i32)) as u32)))))))))) || ((((((fb_ns) != 0) && ((((((*(smmu_state)).state) == ((((2 as i32)) as u32)))) || ((((*(smmu_state)).state) == ((((5 as i32)) as u32)))))))) && ((((*(smmu_state)).secure_level) == ((((1 as i32)) as u32))))))))) {
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_crtc_check_secure_state_smmu_translation\0".as_ptr()) as *const u8), (6421 as i32), ((-1i128) as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), fb_ns, fb_sec_dir, (*(smmu_state)).state, (*(smmu_state)).secure_level, secure, (*((*(crtc)).state)).plane_mask, (*(state)).plane_mask, (3235823343 as u32));
            break '__lbl_sec_err;
        }
        return (0 as i32);
    } // label: sec_err
    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]crtc%d Invalid transition;sec%d state%d slvl%d ns%d sdir%d\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_check_secure_state_smmu_translation\0".as_ptr()) as *const u8), (6431 as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), secure, (*(smmu_state)).state, (*(smmu_state)).secure_level, fb_ns, fb_sec_dir) };
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 6435
unsafe extern "C" fn _sde_crtc_check_secure_conn(mut crtc: *mut drm_crtc, mut state: *mut drm_crtc_state, mut fb_sec: u32) -> i32 {
    let mut conn_secure: bool = ((0 as i32)) != 0;
    let mut is_wb: bool = ((0 as i32)) != 0;
    let mut conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut conn_state: *mut drm_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector_state);
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*((*(state)).state)).num_connector))) { break '__kf_loop_1; }
            if (!(((!(((*((*((*(state)).state)).connectors).wrapping_offset((i) as isize))).ptr).is_null()) && (({ { { { { let __v: *mut drm_connector = ((*((*((*(state)).state)).connectors).wrapping_offset((i) as isize))).ptr; conn = __v; __v }; conn }; { let __v: *mut drm_connector_state = ((*((*((*(state)).state)).connectors).wrapping_offset((i) as isize))).new_state; conn_state = __v; __v } }; conn_state }; (1 as i32) }) != 0)))) {
            } else {
                if ((!(conn_state).is_null()) && ((((*(conn_state)).crtc) == (crtc)))) {
                    if (((*(conn)).connector_type) == ((15 as i32))) {
                        is_wb = ((1 as i32)) != 0;
                    }
                    if (((if ((!(conn_state).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
(((((((conn_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((33 as i32)) as isize))).value } else { (0 as u64) })) == ((((1 as i32)) as u64))) {
                        conn_secure = ((1 as i32)) != 0;
                    }
                }
            }
        }
    }
    if (((((((is_wb) as i32)) != 0) && ((fb_sec) != 0))) && ((!(conn_secure)))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]crtc%d: input fb sec %d, output fb secure %d\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_check_secure_conn\0".as_ptr()) as *const u8), (6462 as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), fb_sec, ((conn_secure) as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 6469
unsafe extern "C" fn _sde_crtc_check_secure_state(mut crtc: *mut drm_crtc, mut state: *mut drm_crtc_state, mut pstates: *mut plane_state, mut cnt: i32) -> i32 {
    let mut cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut secure: u32 = 0 as u32;
    let mut fb_ns: u32 = (0 as u32);
    let mut fb_sec: u32 = (0 as u32);
    let mut fb_sec_dir: u32 = (0 as u32);
    let mut rc: i32 = 0 as i32;
    if (((!(!(crtc).is_null()))) || ((!(!(state).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arguments\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_check_secure_state\0".as_ptr()) as *const u8), (6480 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    sde_kms = _sde_crtc_get_kms(crtc);
    if (((!(!(sde_kms).is_null()))) || ((!(!((*(sde_kms)).catalog).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid kms\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_check_secure_state\0".as_ptr()) as *const u8), (6486 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    cstate = { {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    secure = (((if ((!(cstate).is_null()) && (true)) { ((*((((&raw mut (*(cstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((19 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    rc = sde_crtc_state_find_plane_fb_modes(state, (((&raw mut (fb_ns))) as *mut u32), (((&raw mut (fb_sec))) as *mut u32), (((&raw mut (fb_sec_dir))) as *mut u32));
    if (rc) != 0 {
        return rc;
    }
    rc = _sde_crtc_check_secure_blend_config(crtc, state, pstates, cstate, sde_kms, cnt, ((secure) as i32), ((fb_ns) as i32), ((fb_sec) as i32), ((fb_sec_dir) as i32));
    if (rc) != 0 {
        return rc;
    }
    rc = _sde_crtc_check_secure_conn(crtc, state, fb_sec);
    if (rc) != 0 {
        return rc;
    }
    rc = _sde_crtc_check_secure_single_encoder(crtc, state, ((fb_sec_dir) as i32));
    if (rc) != 0 {
        return rc;
    }
    rc = _sde_crtc_check_secure_state_smmu_translation(crtc, state, sde_kms, ((secure) as i32), ((fb_ns) as i32), ((fb_sec) as i32), ((fb_sec_dir) as i32));
    if (rc) != 0 {
        return rc;
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"crtc:%d Secure validation successful\n\0".as_ptr()) as *const u8), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
        } else {
            (0 as i32);
        }
    }
    return (0 as i32);
}

// source line 6526
unsafe extern "C" fn _sde_crtc_check_get_pstates(mut crtc: *mut drm_crtc, mut state: *mut drm_crtc_state, mut mode: *mut drm_display_mode, mut pstates: *mut plane_state, mut plane: *mut drm_plane, mut multirect_plane: *mut sde_multirect_plane_states, mut cnt: *mut i32) -> i32 {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut pstate: *const drm_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *const drm_plane_state);
    let mut pipe_staged: [*const drm_plane_state; 15] = core::mem::zeroed::<[*const drm_plane_state; 15]>();
    let mut rc: i32 = (0 as i32);
    let mut multirect_count: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut crtc_width: i32 = 0 as i32;
    let mut crtc_height: i32 = 0 as i32;
    let mut inc_sde_stage: i32 = (0 as i32);
    let mut kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut blend_type: u32 = 0 as u32;
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    cstate = { {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    kms = _sde_crtc_get_kms(crtc);
    if (((!(!(kms).is_null()))) || ((!(!((*(kms)).catalog).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid kms\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_check_get_pstates\0".as_ptr()) as *const u8), (6548 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    memset((((((&raw mut (pipe_staged))) as *mut *const drm_plane_state)) as *mut core::ffi::c_void), (0 as i32), (120u64));
    sde_crtc_get_resolution(crtc, state, mode, (((((&raw mut (crtc_width))) as *mut i32)) as *mut u32), (((((&raw mut (crtc_height))) as *mut i32)) as *mut u32));
    {
        plane = { {
}
((((((((*((((&raw mut ((*((*((*(state)).state)).dev)).mode_config).plane_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_plane) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_plane = { {
}
(((((((((*(plane)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_plane) }; plane = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(plane)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*((*(state)).state)).dev)).mode_config).plane_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(((((*(state)).plane_mask) & (drm_plane_mask(((plane) as *const drm_plane))))) != 0)) {
            } else {
                if (!(!({ let __v: *const drm_plane_state = __drm_atomic_get_current_plane_state((((*(state)).state) as *const drm_atomic_commit), plane); pstate = __v; __v }).is_null())) {
                } else {
                    if IS_ERR_OR_NULL(((pstate) as *const core::ffi::c_void)) {
                        rc = ((__kforge_ptr_err(((pstate) as *const core::ffi::c_void))) as i32);
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]%s: failed to get plane%d state, %d\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_check_get_pstates\0".as_ptr()) as *const u8), (6560 as i32), (((&raw mut (*(sde_crtc)).name)) as *mut u8), ((*(plane)).base).id, rc) };
                        return rc;
                    }
                    if (((*(cnt))) >= ((48 as i32))) {
                        continue '__kf_loop_1;
                    }
                    ((*(pstates).wrapping_offset(((*(cnt))) as isize))).sde_pstate = { {
}
(((((((pstate) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) };
                    ((*(pstates).wrapping_offset(((*(cnt))) as isize))).drm_pstate = pstate;
                    ((*(pstates).wrapping_offset(((*(cnt))) as isize))).stage = (((if ((!(((*(pstates).wrapping_offset(((*(cnt))) as isize))).sde_pstate).is_null()) && (true)) { ((*((((&raw mut (*(((*(pstates).wrapping_offset(((*(cnt))) as isize))).sde_pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((17 as i32)) as isize))).value } else { (0 as u64) })) as i32);
                    ((*(pstates).wrapping_offset(((*(cnt))) as isize))).pipe_id = sde_plane_pipe(plane);
                    blend_type = (((if ((!(((*(pstates).wrapping_offset(((*(cnt))) as isize))).sde_pstate).is_null()) && (true)) { ((*((((&raw mut (*(((*(pstates).wrapping_offset(((*(cnt))) as isize))).sde_pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((39 as i32)) as isize))).value } else { (0 as u64) })) as u32);
                    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(kms)).catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((13 as i32)) as u64), (((((&raw mut (*((*(kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((13 as i32)) as u64), (((((&raw mut (*((*(kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                        inc_sde_stage = (1 as i32);
                    }
                    {
                        i = (0 as i32);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as u32)) < ((*(cstate)).num_dim_layers))) { break '__kf_loop_2; }
                            if ((((*((((&raw mut (*(cstate)).dim_layer)) as *mut sde_hw_dim_layer)).wrapping_offset((i) as isize))).stage) == (((((((*(pstates).wrapping_offset(((*(cnt))) as isize))).stage).wrapping_add(inc_sde_stage))) as u32))) {
                                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]plane:%d/dim_layer:%i-same stage:%d\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_check_get_pstates\0".as_ptr()) as *const u8), (6585 as i32), ((*(plane)).base).id, i, ((*((((&raw mut (*(cstate)).dim_layer)) as *mut sde_hw_dim_layer)).wrapping_offset((i) as isize))).stage) };
                                return ((22 as i32)).wrapping_neg();
                            }
                        }
                    }
                    if !((*((((&raw mut (pipe_staged))) as *mut *const drm_plane_state)).wrapping_offset((((*(pstates).wrapping_offset(((*(cnt))) as isize))).pipe_id) as isize))).is_null() {
                        ((*(multirect_plane).wrapping_offset((multirect_count) as isize))).r0 = (*((((&raw mut (pipe_staged))) as *mut *const drm_plane_state)).wrapping_offset((((*(pstates).wrapping_offset(((*(cnt))) as isize))).pipe_id) as isize));
                        ((*(multirect_plane).wrapping_offset((multirect_count) as isize))).r1 = pstate;
                        { let __old = multirect_count; let __nv = (__old).wrapping_add(1); multirect_count = __nv; __old };
                        (*((((&raw mut (pipe_staged))) as *mut *const drm_plane_state)).wrapping_offset((((*(pstates).wrapping_offset(((*(cnt))) as isize))).pipe_id) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *const drm_plane_state);
                    } else {
                        (*((((&raw mut (pipe_staged))) as *mut *const drm_plane_state)).wrapping_offset((((*(pstates).wrapping_offset(((*(cnt))) as isize))).pipe_id) as isize)) = pstate;
                    }
                    { let __lp = (cnt) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    if ((blend_type) == ((((5 as i32)) as u32))) {
                        if (((((((*(pstate)).crtc_h) > ((((*(mode)).vdisplay) as u32)))) || ((((((*(pstate)).crtc_y) as u32)) > ((((((*(mode)).vdisplay) as u32)).wrapping_sub((*(pstate)).crtc_h))))))) || ((((((*(pstate)).crtc_w) > ((((*(mode)).hdisplay) as u32)))) || ((((((*(pstate)).crtc_x) as u32)) > ((((((*(mode)).hdisplay) as u32)).wrapping_sub((*(pstate)).crtc_w)))))))) {
                            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid dest - y:%d h:%d vdisp:%d x:%d w:%d hdisp:%d\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_check_get_pstates\0".as_ptr()) as *const u8), (6609 as i32), (*(pstate)).crtc_y, (*(pstate)).crtc_h, (((*(mode)).vdisplay) as i32), (*(pstate)).crtc_x, (*(pstate)).crtc_w, (((*(mode)).hdisplay) as i32)) };
                            return ((7 as i32)).wrapping_neg();
                        }
                    } else {
                        if (((((((*(pstate)).crtc_h) > (((crtc_height) as u32)))) || ((((((*(pstate)).crtc_y) as u32)) > (((((crtc_height) as u32)).wrapping_sub((*(pstate)).crtc_h))))))) || ((((((*(pstate)).crtc_w) > (((crtc_width) as u32)))) || ((((((*(pstate)).crtc_x) as u32)) > (((((crtc_width) as u32)).wrapping_sub((*(pstate)).crtc_w)))))))) {
                            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid dest - y:%d h:%d crtc_h:%d x:%d w:%d crtc_w:%d\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_check_get_pstates\0".as_ptr()) as *const u8), (6616 as i32), (*(pstate)).crtc_y, (*(pstate)).crtc_h, crtc_height, (*(pstate)).crtc_x, (*(pstate)).crtc_w, crtc_width) };
                            return ((7 as i32)).wrapping_neg();
                        }
                    }
                }
            }
        }
    }
    {
        i = (1 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((15 as i32)))) { break '__kf_loop_3; }
            if !((*((((&raw mut (pipe_staged))) as *mut *const drm_plane_state)).wrapping_offset((i) as isize))).is_null() {
                sde_plane_clear_multirect((*((((&raw mut (pipe_staged))) as *mut *const drm_plane_state)).wrapping_offset((i) as isize)));
                if is_sde_plane_virtual((*((*((((&raw mut (pipe_staged))) as *mut *const drm_plane_state)).wrapping_offset((i) as isize)))).plane) {
                    let mut psde_state: *mut sde_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane_state);
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"r1 only virt plane:%d staged\n\0".as_ptr()) as *const u8), ((*((*((*((((&raw mut (pipe_staged))) as *mut *const drm_plane_state)).wrapping_offset((i) as isize)))).plane)).base).id);
                        } else {
                            (0 as i32);
                        }
                    }
                    psde_state = { {
}
((((((((*((((&raw mut (pipe_staged))) as *mut *const drm_plane_state)).wrapping_offset((i) as isize))) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) };
                    (*(psde_state)).multirect_index = (((2 as i32)) as u32);
                }
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (multirect_count))) { break '__kf_loop_4; }
            if (sde_plane_validate_multirect_v2(((((multirect_plane).wrapping_offset((i) as isize))) as *mut sde_multirect_plane_states))) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]multirect validation failed for planes (%d - %d)\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_check_get_pstates\0".as_ptr()) as *const u8), (6643 as i32), ((*((*(((*(multirect_plane).wrapping_offset((i) as isize))).r0)).plane)).base).id, ((*((*(((*(multirect_plane).wrapping_offset((i) as isize))).r1)).plane)).base).id) };
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    return rc;
}

// source line 6650
unsafe extern "C" fn _sde_crtc_noise_layer_check_zpos(mut cstate: *mut sde_crtc_state, mut zpos: u32) -> i32 {
    if (((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(cstate)).dirty)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(cstate)).dirty)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(cstate)).dirty)) as *mut u64)) as *const u64))) as i32) })) != 0))) || ((!((*(cstate)).noise_layer_en)))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"noise layer not enabled %d\n\0".as_ptr()) as *const u8), (((*(cstate)).noise_layer_en) as i32));
            } else {
                (0 as i32);
            }
        }
        return (0 as i32);
    }
    if ((((((*(cstate)).layer_cfg).zposn) == (zpos))) || (((((*(cstate)).layer_cfg).zposattn) == (zpos)))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid zpos %d zposn %d zposattn %d\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_noise_layer_check_zpos\0".as_ptr()) as *const u8), (6661 as i32), zpos, ((*(cstate)).layer_cfg).zposn, ((*(cstate)).layer_cfg).zposattn) };
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 6667
unsafe extern "C" fn _sde_crtc_check_zpos(mut state: *mut drm_crtc_state, mut sde_crtc: *mut sde_crtc, mut pstates: *mut plane_state, mut cstate: *mut sde_crtc_state, mut mode: *mut drm_display_mode, mut cnt: i32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut z_pos: i32 = 0 as i32;
    let mut zpos_cnt: u32 = (0 as u32);
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut layout: u32 = 0 as u32;
    crtc = (((&raw mut (*(sde_crtc)).base)) as *mut drm_crtc);
    kms = _sde_crtc_get_kms(crtc);
    if (((!(!(kms).is_null()))) || ((!(!((*(kms)).catalog).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Invalid kms\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_check_zpos\0".as_ptr()) as *const u8), (6684 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    sort(((pstates) as *mut core::ffi::c_void), ((cnt) as u64), (24u64), Some(pstate_cmp), (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void, i32)>::None));
    rc = _sde_crtc_excl_dim_layer_check(crtc, state, pstates, cnt);
    if (rc) != 0 {
        return rc;
    }
    if (!(sde_is_custom_client())) {
        let mut stage_old: i32 = ((*(pstates).wrapping_offset(((0 as i32)) as isize))).stage;
        z_pos = (0 as i32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (cnt))) { break '__kf_loop_1; }
                if ((stage_old) != (((*(pstates).wrapping_offset((i) as isize))).stage)) {
                    { let __old = z_pos; let __nv = (__old).wrapping_add(1); z_pos = __nv; __nv };
                }
                stage_old = ((*(pstates).wrapping_offset((i) as isize))).stage;
                ((*(pstates).wrapping_offset((i) as isize))).stage = z_pos;
            }
        }
    }
    z_pos = ((1 as i32)).wrapping_neg();
    layout = (0 as u32);
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (cnt))) { break '__kf_loop_2; }
            if ((((((*(pstates).wrapping_offset((i) as isize))).stage) != (z_pos))) || ((((*(((*(pstates).wrapping_offset((i) as isize))).sde_pstate)).layout) != (layout)))) {
                zpos_cnt = (0 as u32);
                z_pos = ((*(pstates).wrapping_offset((i) as isize))).stage;
                layout = (*(((*(pstates).wrapping_offset((i) as isize))).sde_pstate)).layout;
            }
            if ((z_pos) >= ((11 as i32))) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]> %d plane stages assigned\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_check_zpos\0".as_ptr()) as *const u8), (6720 as i32), (11 as i32)) };
                return ((22 as i32)).wrapping_neg();
            } else {
                if ((zpos_cnt) == ((((2 as i32)) as u32))) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]> 2 planes @ stage %d\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_check_zpos\0".as_ptr()) as *const u8), (6723 as i32), z_pos) };
                    return ((22 as i32)).wrapping_neg();
                } else {
                    { let __old = zpos_cnt; let __nv = (__old).wrapping_add(1); zpos_cnt = __nv; __old };
                }
            }
            rc = _sde_crtc_noise_layer_check_zpos(cstate, ((z_pos) as u32));
            if (rc) != 0 {
                break '__kf_loop_2;
            }
            if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(kms)).catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((13 as i32)) as u64), (((((&raw mut (*((*(kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((13 as i32)) as u64), (((((&raw mut (*((*(kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                (*(((*(pstates).wrapping_offset((i) as isize))).sde_pstate)).stage = ((((z_pos).wrapping_add((1 as i32)))) as u32);
            } else {
                (*(((*(pstates).wrapping_offset((i) as isize))).sde_pstate)).stage = ((z_pos) as u32);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"%s: layout %d, zpos %d\0".as_ptr()) as *const u8), (((&raw mut (*(sde_crtc)).name)) as *mut u8), layout, z_pos);
                } else {
                    (0 as i32);
                }
            }
        }
    }
    return rc;
}

// source line 6742
unsafe extern "C" fn _sde_crtc_atomic_check_pstates(mut crtc: *mut drm_crtc, mut state: *mut drm_crtc_state, mut pstates: *mut plane_state, mut multirect_plane: *mut sde_multirect_plane_states) -> i32 {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut plane: *mut drm_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane);
    let mut mode: *mut drm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_display_mode);
    let mut rc: i32 = (0 as i32);
    let mut cnt: i32 = (0 as i32);
    kms = _sde_crtc_get_kms(crtc);
    if (((!(!(kms).is_null()))) || ((!(!((*(kms)).catalog).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid parameters\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_atomic_check_pstates\0".as_ptr()) as *const u8), (6757 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    cstate = { {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    mode = (((&raw mut (*(state)).adjusted_mode)) as *mut drm_display_mode);
    rc = _sde_crtc_check_get_pstates(crtc, state, mode, pstates, plane, multirect_plane, (((&raw mut (cnt))) as *mut i32));
    if (rc) != 0 {
        return rc;
    }
    rc = _sde_crtc_check_zpos(state, sde_crtc, pstates, cstate, mode, cnt);
    if (rc) != 0 {
        return rc;
    }
    rc = _sde_crtc_check_secure_state(crtc, state, pstates, cnt);
    if (rc) != 0 {
        return rc;
    }
    rc = _sde_crtc_validate_src_split_order(crtc, pstates, cnt);
    if (rc) != 0 {
        return rc;
    }
    return (0 as i32);
}

// source line 6793
unsafe extern "C" fn _sde_crtc_check_plane_layout(mut crtc: *mut drm_crtc, mut crtc_state: *mut drm_crtc_state) -> i32 {
    let mut kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut plane: *mut drm_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane);
    let mut plane_state: *mut drm_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane_state);
    let mut pstate: *mut sde_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane_state);
    let mut mode: *mut drm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_display_mode);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut c_conn_state: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    let mut layout_split: i32 = 0 as i32;
    let mut lb_layout_split: i32 = 0 as i32;
    let mut crtc_width: u32 = 0 as u32;
    let mut crtc_height: u32 = 0 as u32;
    let mut layout: u32 = 0 as u32;
    let mut cac_lb_plane: bool = ((0 as i32)) != 0;
    kms = _sde_crtc_get_kms(crtc);
    if (((!(!(kms).is_null()))) || ((!(!((*(kms)).catalog).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid parameters\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_check_plane_layout\0".as_ptr()) as *const u8), (6811 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    c_conn_state = _sde_crtc_get_sde_connector_state(crtc, (*(crtc_state)).state);
    if ((((!(c_conn_state).is_null()) && ((!(sde_rm_topology_is_group((((&raw mut (*(kms)).rm)) as *mut sde_rm), crtc_state, (((3 as i32)) as u32))))))) || ((((!(!(c_conn_state).is_null()))) && ((((*(sde_crtc)).num_mixers) != ((((4 as i32)) as u32))))))) {
        return (0 as i32);
    }
    mode = (((&raw mut (*(crtc_state)).adjusted_mode)) as *mut drm_display_mode);
    sde_crtc_get_resolution(crtc, crtc_state, mode, (((&raw mut (crtc_width))) as *mut u32), (((&raw mut (crtc_height))) as *mut u32));
    lb_layout_split = sde_crtc_get_lb_layout_split(crtc, crtc_state);
    {
        plane = { {
}
((((((((*((((&raw mut ((*((*((*(crtc_state)).state)).dev)).mode_config).plane_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_plane) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_plane = { {
}
(((((((((*(plane)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_plane) }; plane = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(plane)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*((*(crtc_state)).state)).dev)).mode_config).plane_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(((((*(crtc_state)).plane_mask) & (drm_plane_mask(((plane) as *const drm_plane))))) != 0)) {
            } else {
                plane_state = drm_atomic_get_new_plane_state((((*(crtc_state)).state) as *const drm_atomic_commit), plane);
                if (!(!(plane_state).is_null())) {
                    continue '__kf_loop_1;
                }
                pstate = { {
}
(((((((plane_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) };
                cac_lb_plane = ((if (((if ((!(pstate).is_null()) && (true)) { ((*((((&raw mut (*(pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((45 as i32)) as isize))).value } else { (0 as u64) })) == ((((4 as i32)) as u64))) { (1 as i32) } else { (0 as i32) })) != 0;
                layout_split = (((if (((cac_lb_plane) as i32)) != 0 { ((lb_layout_split) as u32) } else { ((crtc_width) >> (((1 as i32)) as u32)) })) as i32);
                if (((*(plane_state)).crtc_x) >= (layout_split)) {
                    { let __lp = ((&raw mut (*(plane_state)).crtc_x)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_sub(layout_split); *__lp = __nv; __nv };
                    (*(pstate)).layout_offset = layout_split;
                    layout = (((2 as i32)) as u32);
                } else {
                    (*(pstate)).layout_offset = ((1 as i32)).wrapping_neg();
                    layout = (((1 as i32)) as u32);
                }
                if (!(sde_plane_is_cac_enabled(pstate))) {
                    (*(pstate)).layout = layout;
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"plane%d updated: crtc_x=%d layout=%d\n\0".as_ptr()) as *const u8), (if !(plane).is_null() { ((*(plane)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(plane_state)).crtc_x, (*(pstate)).layout);
                    } else {
                        (0 as i32);
                    }
                }
                if (((!(cac_lb_plane))) && ((((((*(plane_state)).crtc_w) > (((layout_split) as u32)))) || ((((((*(plane_state)).crtc_x) as u32)) > (((((layout_split) as u32)).wrapping_sub((*(plane_state)).crtc_w)))))))) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid horizontal destination\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_check_plane_layout\0".as_ptr()) as *const u8), (6864 as i32)) };
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]x:%d w:%d hdisp:%d layout:%d\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_check_plane_layout\0".as_ptr()) as *const u8), (6868 as i32), (*(plane_state)).crtc_x, (*(plane_state)).crtc_w, layout_split, (*(pstate)).layout) };
                    return ((7 as i32)).wrapping_neg();
                }
            }
        }
    }
    return (0 as i32);
}

// source line 6876
unsafe extern "C" fn _sde_crtc_atomic_check(mut crtc: *mut drm_crtc, mut state: *mut drm_crtc_state) -> i32 {
    let mut dev: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut pstates: *mut plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut plane_state);
    let mut cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut mode: *mut drm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_display_mode);
    let mut rc: i32 = 0 as i32;
    let mut multirect_plane: *mut sde_multirect_plane_states = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_multirect_plane_states);
    let mut conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut conn_iter: drm_connector_list_iter = core::mem::zeroed::<drm_connector_list_iter>();
    let mut old_state: *mut drm_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc_state);
    let mut old_cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut plane: *mut drm_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane);
    let mut old_ps: *mut drm_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane_state);
    let mut new_ps: *mut drm_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane_state);
    let mut fast_ok: bool = false;
    let mut pi: i32 = 0 as i32;
    let mut old_pstate: *mut sde_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane_state);
    let mut new_pstate: *mut sde_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane_state);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        pstates = (core::ptr::null_mut::<core::ffi::c_void>() as *mut plane_state);
        rc = (0 as i32);
        multirect_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_multirect_plane_states);
        if (!(!(crtc).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid crtc\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_atomic_check\0".as_ptr()) as *const u8), (6890 as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        dev = (*(crtc)).dev;
        sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
        cstate = { {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
        if (((!((*(state)).enable))) || ((!((*(state)).active)))) {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"crtc%d -> enable %d, active %d, skip atomic_check\n\0".as_ptr()) as *const u8), ((*(crtc)).base).id, (((*(state)).enable) as i32), (((*(state)).active) as i32));
                } else {
                    (0 as i32);
                }
            }
            break '__lbl_end;
        }
        if core::hint::likely(((((((((((((((((((((!((*(state)).state).is_null()) && ((!(drm_crtc_state::__bf_get_mode_changed(((state) as *const drm_crtc_state))))))) && ((!(drm_crtc_state::__bf_get_active_changed(((state) as *const drm_crtc_state))))))) && ((!(drm_crtc_state::__bf_get_connectors_changed(((state) as *const drm_crtc_state))))))) && ((!(((*(cstate)).cwb_enc_mask) != 0))))) && ((!((*(cstate)).is_loopback_mode))))) && ((!((*(cstate)).in_loopback_transition))))) && ((((*(cstate)).num_connectors) > ((0 as i32)))))) && ((((*(sde_crtc)).num_mixers) != ((((4 as i32)) as u32)))))) && ((((bitmap_empty((((((&raw mut (*(cstate)).dirty)) as *mut u64)) as *const u64), (((3 as i32)) as u32))) as i32)) != 0))) && (((((*(cstate)).user_roi_list).num_rects) == ((0 as u32)))))) {
            old_state = drm_atomic_get_old_crtc_state((((*(state)).state) as *const drm_atomic_commit), crtc);
            old_cstate = (if !(old_state).is_null() { { {
}
(((((((old_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state) });
            if ((((((((((((((((((!(old_state).is_null()) && (((((*(old_state)).enable) as i32)) != 0))) && (((((*(old_state)).active) as i32)) != 0))) && ((((*(old_state)).plane_mask) == ((*(state)).plane_mask))))) && ((((*(state)).plane_mask) != ((0 as u32)))))) && ((((*(old_cstate)).cwb_enc_mask) == ((0 as u32)))))) && ((((*(old_cstate)).num_dim_layers) == ((*(cstate)).num_dim_layers))))) && ((((*(old_cstate)).num_ds_enabled) == ((*(cstate)).num_ds_enabled))))) && (((((*(old_cstate)).user_roi_list).num_rects) == ((0 as u32)))))) && ((((if ((!(cstate).is_null()) && (true)) { ((*((((&raw mut (*(cstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((19 as i32)) as isize))).value } else { (0 as u64) })) == ((if ((!(old_cstate).is_null()) && (true)) { ((*((((&raw mut (*(old_cstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((19 as i32)) as isize))).value } else { (0 as u64) }))))) {
                fast_ok = ((1 as i32)) != 0;
                {
                    pi = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = pi; let __nv = (__old).wrapping_add(1); pi = __nv; __old }; }
                        if !(((pi) < (((*((*((*(state)).state)).dev)).mode_config).num_total_plane))) { break '__kf_loop_1; }
                        if (!(((!(((*((*((*(state)).state)).planes).wrapping_offset((pi) as isize))).ptr).is_null()) && (({ { { { { { { let __v: *mut drm_plane = ((*((*((*(state)).state)).planes).wrapping_offset((pi) as isize))).ptr; plane = __v; __v }; plane }; { let __v: *mut drm_plane_state = ((*((*((*(state)).state)).planes).wrapping_offset((pi) as isize))).old_state; old_ps = __v; __v } }; old_ps }; { let __v: *mut drm_plane_state = ((*((*((*(state)).state)).planes).wrapping_offset((pi) as isize))).new_state; new_ps = __v; __v } }; new_ps }; (1 as i32) }) != 0)))) {
                        } else {
                            if (((((*(new_ps)).crtc) != (crtc))) && ((((*(old_ps)).crtc) != (crtc)))) {
                                continue '__kf_loop_1;
                            }
                            if (((((((*(new_ps)).crtc) != ((*(old_ps)).crtc))) || ((!(!((*(new_ps)).fb).is_null()))))) || ((!(!((*(old_ps)).fb).is_null())))) {
                                fast_ok = ((0 as i32)) != 0;
                                break '__kf_loop_1;
                            }
                            old_pstate = { {
}
(((((((old_ps) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) };
                            new_pstate = { {
}
(((((((new_ps) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) };
                            if (((((((((((((((((((((((((((((((((((((((((((((((((((((if ((!(new_pstate).is_null()) && (true)) { ((*((((&raw mut (*(new_pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((17 as i32)) as isize))).value } else { (0 as u64) })) != ((if ((!(old_pstate).is_null()) && (true)) { ((*((((&raw mut (*(old_pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((17 as i32)) as isize))).value } else { (0 as u64) })))) || ((((if ((!(new_pstate).is_null()) && (true)) { ((*((((&raw mut (*(new_pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((18 as i32)) as isize))).value } else { (0 as u64) })) != ((if ((!(old_pstate).is_null()) && (true)) { ((*((((&raw mut (*(old_pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((18 as i32)) as isize))).value } else { (0 as u64) })))))) || ((((if ((!(new_pstate).is_null()) && (true)) { ((*((((&raw mut (*(new_pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((37 as i32)) as isize))).value } else { (0 as u64) })) != ((if ((!(old_pstate).is_null()) && (true)) { ((*((((&raw mut (*(old_pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((37 as i32)) as isize))).value } else { (0 as u64) })))))) || ((((if ((!(new_pstate).is_null()) && (true)) { ((*((((&raw mut (*(new_pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((39 as i32)) as isize))).value } else { (0 as u64) })) != ((if ((!(old_pstate).is_null()) && (true)) { ((*((((&raw mut (*(old_pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((39 as i32)) as isize))).value } else { (0 as u64) })))))) || ((((if ((!(new_pstate).is_null()) && (true)) { ((*((((&raw mut (*(new_pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((41 as i32)) as isize))).value } else { (0 as u64) })) != ((if ((!(old_pstate).is_null()) && (true)) { ((*((((&raw mut (*(old_pstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((41 as i32)) as isize))).value } else { (0 as u64) })))))) || ((((*(new_pstate)).multirect_index) != ((*(old_pstate)).multirect_index))))) || ((((*(new_pstate)).multirect_mode) != ((*(old_pstate)).multirect_mode))))) || ((((*(new_pstate)).stage) != ((*(old_pstate)).stage))))) || ((((((*(new_pstate)).const_alpha_en) as i32)) != ((((*(old_pstate)).const_alpha_en) as i32)))))) || ((((*(new_pstate)).rotation) != ((*(old_pstate)).rotation))))) || ((memcmp((((((&raw mut (*(new_pstate)).excl_rect)) as *mut sde_rect)) as *const core::ffi::c_void), (((((&raw mut (*(old_pstate)).excl_rect)) as *mut sde_rect)) as *const core::ffi::c_void), (8u64))) != 0))) || ((((*(new_ps)).src_x) != ((*(old_ps)).src_x))))) || ((((*(new_ps)).src_y) != ((*(old_ps)).src_y))))) || ((((*(new_ps)).src_w) != ((*(old_ps)).src_w))))) || ((((*(new_ps)).src_h) != ((*(old_ps)).src_h))))) || ((((*(new_ps)).crtc_x) != ((*(old_ps)).crtc_x))))) || ((((*(new_ps)).crtc_y) != ((*(old_ps)).crtc_y))))) || ((((*(new_ps)).crtc_w) != ((*(old_ps)).crtc_w))))) || ((((*(new_ps)).crtc_h) != ((*(old_ps)).crtc_h))))) || ((((*(new_ps)).rotation) != ((*(old_ps)).rotation))))) || ((((*((*((*(new_ps)).fb)).format)).format) != ((*((*((*(old_ps)).fb)).format)).format))))) || ((((*((*(new_ps)).fb)).modifier) != ((*((*(old_ps)).fb)).modifier))))) || ((((*((*(new_ps)).fb)).width) != ((*((*(old_ps)).fb)).width))))) || ((((*((*(new_ps)).fb)).height) != ((*((*(old_ps)).fb)).height))))) || ((memcmp((((((&raw mut (*((*(new_ps)).fb)).pitches)) as *mut u32)) as *const core::ffi::c_void), (((((&raw mut (*((*(old_ps)).fb)).pitches)) as *mut u32)) as *const core::ffi::c_void), (16u64))) != 0))) || ((memcmp((((((&raw mut (*((*(new_ps)).fb)).offsets)) as *mut u32)) as *const core::ffi::c_void), (((((&raw mut (*((*(old_ps)).fb)).offsets)) as *mut u32)) as *const core::ffi::c_void), (16u64))) != 0)) {
                                fast_ok = ((0 as i32)) != 0;
                                break '__kf_loop_1;
                            }
                        }
                    }
                }
                if fast_ok {
                    rc = sde_core_perf_crtc_check(crtc, state);
                    if (rc) != 0 {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]crtc%d failed performance check %d\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_atomic_check\0".as_ptr()) as *const u8), (7005 as i32), ((*(crtc)).base).id, rc) };
                        break '__lbl_end;
                    }
                    rc = sde_cp_crtc_check_properties(crtc, state);
                    if (rc) != 0 {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]crtc%d failed cp properties check %d\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_atomic_check\0".as_ptr()) as *const u8), (7011 as i32), ((*(crtc)).base).id, rc) };
                        break '__lbl_end;
                    }
                    rc = _sde_crtc_check_panel_stacking(crtc, state);
                    if (rc) != 0 {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]crtc%d failed panel stacking check %d\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_atomic_check\0".as_ptr()) as *const u8), (7017 as i32), ((*(crtc)).base).id, rc) };
                    }
                    break '__lbl_end;
                }
            }
        }
        pstates = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof((((48 as i32)) as u64), (24u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof((((48 as i32)) as u64), (24u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut plane_state);
        multirect_plane = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kmalloc_array_noprof((((24 as i32)) as u64), (16u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kmalloc_array_noprof((((24 as i32)) as u64), (16u64), (3520 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut sde_multirect_plane_states);
        if (((!(!(pstates).is_null()))) || ((!(!(multirect_plane).is_null())))) {
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        mode = (((&raw mut (*(state)).adjusted_mode)) as *mut drm_display_mode);
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"%s: check\0".as_ptr()) as *const u8), (((&raw mut (*(sde_crtc)).name)) as *mut u8));
            } else {
                (0 as i32);
            }
        }
        if drm_crtc_state::__bf_get_active_changed(((state) as *const drm_crtc_state)) {
            drm_crtc_state::__bf_set_mode_changed(((state) as *mut drm_crtc_state), ((1 as i32)) != 0);
        }
        (*(cstate)).num_connectors = (0 as i32);
        drm_connector_list_iter_begin(dev, (((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
        '__kf_loop_2: while !({ let __v: *mut drm_connector = drm_connector_list_iter_next((((&raw mut (conn_iter))) as *mut drm_connector_list_iter)); conn = __v; __v }).is_null() {
            if ((((((*(state)).connector_mask) & ((((((1 as i32)) << ((drm_connector_index(((conn) as *const drm_connector))) as u32))) as u32)))) != 0) && ((((*(cstate)).num_connectors) < ((16 as i32))))) {
                (*((((&raw mut (*(cstate)).connectors)) as *mut *mut drm_connector)).wrapping_offset(({ let __lp = ((&raw mut (*(cstate)).num_connectors)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old }) as isize)) = conn;
            }
        }
        drm_connector_list_iter_end((((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
        rc = _sde_crtc_check_loopback_mode(crtc, state);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]crtc%d loopback validation failed rc%d\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_atomic_check\0".as_ptr()) as *const u8), (7056 as i32), ((*(crtc)).base).id, rc) };
            break '__lbl_end;
        }
        rc = _sde_crtc_check_dest_scaler_data(crtc, state);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]crtc%d failed dest scaler check %d\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_atomic_check\0".as_ptr()) as *const u8), (7063 as i32), ((*(crtc)).base).id, rc) };
            break '__lbl_end;
        }
        rc = _sde_crtc_check_plane_layout(crtc, state);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]crtc%d failed plane layout check %d\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_atomic_check\0".as_ptr()) as *const u8), (7070 as i32), ((*(crtc)).base).id, rc) };
            break '__lbl_end;
        }
        _sde_crtc_setup_is_ppsplit(state);
        _sde_crtc_setup_lm_bounds(crtc, state);
        rc = _sde_crtc_atomic_check_pstates(crtc, state, pstates, multirect_plane);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]crtc%d failed pstate check %d\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_atomic_check\0".as_ptr()) as *const u8), (7080 as i32), ((*(crtc)).base).id, rc) };
            break '__lbl_end;
        }
        rc = sde_core_perf_crtc_check(crtc, state);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]crtc%d failed performance check %d\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_atomic_check\0".as_ptr()) as *const u8), (7087 as i32), ((*(crtc)).base).id, rc) };
            break '__lbl_end;
        }
        rc = _sde_crtc_check_rois(crtc, state);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]crtc%d failed roi check %d\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_atomic_check\0".as_ptr()) as *const u8), (7093 as i32), ((*(crtc)).base).id, rc) };
            break '__lbl_end;
        }
        rc = sde_cp_crtc_check_properties(crtc, state);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]crtc%d failed cp properties check %d\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_atomic_check\0".as_ptr()) as *const u8), (7100 as i32), ((*(crtc)).base).id, rc) };
            break '__lbl_end;
        }
        rc = _sde_crtc_check_panel_stacking(crtc, state);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]crtc%d failed panel stacking check %d\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_atomic_check\0".as_ptr()) as *const u8), (7107 as i32), ((*(crtc)).base).id, rc) };
            break '__lbl_end;
        }
    } // label: end
    kfree(((pstates) as *const core::ffi::c_void));
    kfree(((multirect_plane) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 7117
unsafe extern "C" fn sde_crtc_atomic_check(mut crtc: *mut drm_crtc, mut atomic_state: *mut drm_atomic_commit) -> i32 {
    let mut state: *mut drm_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc_state);
    if (!(!(crtc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid crtc\n\0".as_ptr()) as *const u8), ((b"sde_crtc_atomic_check\0".as_ptr()) as *const u8), (7123 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    state = drm_atomic_get_new_crtc_state(((atomic_state) as *const drm_atomic_commit), crtc);
    return _sde_crtc_atomic_check(crtc, state);
}

// source line 7149
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_crtc_get_num_datapath(mut crtc: *mut drm_crtc, mut virtual_conn: *mut drm_connector, mut crtc_state: *mut drm_crtc_state) -> i32 {
    let mut sde_crtc: *mut sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    let mut conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut primary_conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut sde_conn_state: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    let mut conn_iter: drm_connector_list_iter = core::mem::zeroed::<drm_connector_list_iter>();
    let mut cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut num_lm: i32 = (0 as i32);
    let mut num_mixers: i32 = 0 as i32;
    if (((((!(!(sde_crtc).is_null()))) || ((!(!(virtual_conn).is_null()))))) || ((!(!(crtc_state).is_null())))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"Invalid argument\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        return (0 as i32);
    }
    cstate = { {
}
(((((((crtc_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    num_mixers = sde_crtc_get_num_mixers(cstate, sde_crtc);
    if (num_mixers) != 0 {
        return num_mixers;
    }
    drm_connector_list_iter_begin((*(crtc)).dev, (((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
    '__kf_loop_1: while !({ let __v: *mut drm_connector = drm_connector_list_iter_next((((&raw mut (conn_iter))) as *mut drm_connector_list_iter)); conn = __v; __v }).is_null() {
        if (((((drm_connector_mask(((conn) as *const drm_connector))) & ((*(crtc_state)).connector_mask))) != 0) && (((conn) != (virtual_conn)))) {
            sde_conn_state = { {
}
((((((((*(conn)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
            primary_conn = conn;
            break '__kf_loop_1;
        }
    }
    drm_connector_list_iter_end((((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
    if !(sde_conn_state).is_null() {
        num_lm = (((((*(sde_conn_state)).mode_info).topology).num_lm) as i32);
    }
    if ((!(primary_conn).is_null()) && ((!((num_lm) != 0)))) {
        num_lm = sde_connector_get_lm_cnt_from_topology(primary_conn, (((((&raw mut (*(crtc_state)).adjusted_mode)) as *mut drm_display_mode)) as *const drm_display_mode));
        if ((num_lm) < ((0 as i32))) {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"lm cnt fail for conn:%d num_lm:%d\n\0".as_ptr()) as *const u8), ((*(primary_conn)).base).id, num_lm);
                } else {
                    (0 as i32);
                }
            }
            num_lm = (0 as i32);
        }
    }
    return num_lm;
}

// source line 7200
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_crtc_vblank(mut crtc: *mut drm_crtc, mut en: bool) -> i32 {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut ret: i32 = 0 as i32;
    if (!(!(crtc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid crtc\n\0".as_ptr()) as *const u8), ((b"sde_crtc_vblank\0".as_ptr()) as *const u8), (7206 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    ret = _sde_crtc_vblank_enable(sde_crtc, en);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]%s vblank enable failed: %d\n\0".as_ptr()) as *const u8), ((b"sde_crtc_vblank\0".as_ptr()) as *const u8), (7214 as i32), (((&raw mut (*(sde_crtc)).name)) as *mut u8), ret) };
    }
    return (0 as i32);
}

// source line 7219
unsafe extern "C" fn sde_crtc_get_vblank_counter(mut crtc: *mut drm_crtc) -> u32 {
    let mut encoder: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut is_built_in: bool = false;
    let mut vblank_cnt: u32 = 0 as u32;
    if (!(!(crtc).is_null())) {
        return (0 as u32);
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    {
        encoder = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(encoder)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; encoder = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(encoder)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(((((*(sde_crtc)).cached_encoder_mask) & (drm_encoder_mask(((encoder) as *const drm_encoder))))) != 0)) {
            } else {
                if sde_encoder_in_clone_mode(encoder) {
                    continue '__kf_loop_1;
                }
                is_built_in = sde_encoder_is_built_in_display(encoder);
                vblank_cnt = sde_encoder_get_frame_count(encoder);
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"crtc:%d enc:%d is_built_in:%d vblank_cnt:%d\n\0".as_ptr()) as *const u8), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(encoder).is_null() { ((*(encoder)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((is_built_in) as i32), vblank_cnt);
                    } else {
                        (0 as i32);
                    }
                }
                return vblank_cnt;
            }
        }
    }
    return (0 as u32);
}

// source line 7247
unsafe extern "C" fn sde_crtc_get_vblank_timestamp(mut crtc: *mut drm_crtc, mut max_error: *mut i32, mut tvblank: *mut i64, mut in_vblank_irq: bool) -> bool {
    let mut encoder: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    if (!(!(crtc).is_null())) {
        return ((0 as i32)) != 0;
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    {
        encoder = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(encoder)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; encoder = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(encoder)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(((((*(sde_crtc)).cached_encoder_mask) & (drm_encoder_mask(((encoder) as *const drm_encoder))))) != 0)) {
            } else {
                if sde_encoder_in_clone_mode(encoder) {
                    continue '__kf_loop_1;
                }
                return sde_encoder_get_vblank_timestamp(encoder, tvblank);
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 7268
unsafe extern "C" fn sde_crtc_install_dest_scale_properties(mut sde_crtc: *mut sde_crtc, mut catalog: *mut sde_mdss_cfg, mut info: *mut sde_kms_info) {
    sde_kms_info_add_keyint(info, ((b"has_dest_scaler\0".as_ptr()) as *const u8), ((((*((((&raw mut (*(catalog)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).has_dest_scaler) as i64));
    sde_kms_info_add_keyint(info, ((b"dest_scaler_count\0".as_ptr()) as *const u8), (((*(catalog)).ds_count) as i64));
    if !(((*((((&raw mut (*(catalog)).ds)) as *mut sde_ds_cfg)).wrapping_offset(((0 as i32)) as isize))).top).is_null() {
        sde_kms_info_add_keyint(info, ((b"max_dest_scaler_input_width\0".as_ptr()) as *const u8), (((*(((*((((&raw mut (*(catalog)).ds)) as *mut sde_ds_cfg)).wrapping_offset(((0 as i32)) as isize))).top)).maxinputwidth) as i64));
        sde_kms_info_add_keyint(info, ((b"max_dest_scaler_output_width\0".as_ptr()) as *const u8), (((*(((*((((&raw mut (*(catalog)).ds)) as *mut sde_ds_cfg)).wrapping_offset(((0 as i32)) as isize))).top)).maxoutputwidth) as i64));
        sde_kms_info_add_keyint(info, ((b"max_dest_scale_up\0".as_ptr()) as *const u8), (((*(((*((((&raw mut (*(catalog)).ds)) as *mut sde_ds_cfg)).wrapping_offset(((0 as i32)) as isize))).top)).maxupscale) as i64));
    }
    if (((((*((((&raw mut (*(catalog)).ds)) as *mut sde_ds_cfg)).wrapping_offset(((0 as i32)) as isize))).features) & ((8 as u64)))) != 0 {
        msm_property_install_volatile_range((((&raw mut (*(sde_crtc)).property_info)) as *mut msm_property_info), ((b"dest_scaler\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (((!((0 as i32)))) as u64), (0 as u64), (((20 as i32)) as u32));
        msm_property_install_blob((((&raw mut (*(sde_crtc)).property_info)) as *mut msm_property_info), ((b"ds_lut_ed\0".as_ptr()) as *const u8), (0 as i32), (((1 as i32)) as u32));
        msm_property_install_blob((((&raw mut (*(sde_crtc)).property_info)) as *mut msm_property_info), ((b"ds_lut_cir\0".as_ptr()) as *const u8), (0 as i32), (((2 as i32)) as u32));
        msm_property_install_blob((((&raw mut (*(sde_crtc)).property_info)) as *mut msm_property_info), ((b"ds_lut_sep\0".as_ptr()) as *const u8), (0 as i32), (((3 as i32)) as u32));
    } else {
        if (((((*((((&raw mut (*(catalog)).ds)) as *mut sde_ds_cfg)).wrapping_offset(((0 as i32)) as isize))).features) & ((4194304 as u64)))) != 0 {
            msm_property_install_volatile_range((((&raw mut (*(sde_crtc)).property_info)) as *mut msm_property_info), ((b"dest_scaler\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (((!((0 as i32)))) as u64), (0 as u64), (((20 as i32)) as u32));
        }
    }
}

// source line 7308
unsafe extern "C" fn sde_crtc_install_perf_properties(mut sde_crtc: *mut sde_crtc, mut sde_kms: *mut sde_kms, mut catalog: *mut sde_mdss_cfg, mut info: *mut sde_kms_info) {
    msm_property_install_range((((&raw mut (*(sde_crtc)).property_info)) as *mut msm_property_info), ((b"core_clk\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (!((0 as u64))), ((*(sde_kms)).perf).max_core_clk_rate, (((9 as i32)) as u32));
    msm_property_install_range((((&raw mut (*(sde_crtc)).property_info)) as *mut msm_property_info), ((b"core_ab\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (!((0 as u64))), ((((((*(catalog)).perf).max_bw_high) as u64)).wrapping_mul((1000 as u64))), (((10 as i32)) as u32));
    msm_property_install_range((((&raw mut (*(sde_crtc)).property_info)) as *mut msm_property_info), ((b"core_ib\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (!((0 as u64))), ((((((*(catalog)).perf).max_bw_high) as u64)).wrapping_mul((1000 as u64))), (((11 as i32)) as u32));
    msm_property_install_range((((&raw mut (*(sde_crtc)).property_info)) as *mut msm_property_info), ((b"llcc_ab\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (!((0 as u64))), ((((((*(catalog)).perf).max_bw_high) as u64)).wrapping_mul((1000 as u64))), (((12 as i32)) as u32));
    msm_property_install_range((((&raw mut (*(sde_crtc)).property_info)) as *mut msm_property_info), ((b"llcc_ib\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (!((0 as u64))), ((((((*(catalog)).perf).max_bw_high) as u64)).wrapping_mul((1000 as u64))), (((13 as i32)) as u32));
    msm_property_install_range((((&raw mut (*(sde_crtc)).property_info)) as *mut msm_property_info), ((b"dram_ab\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (!((0 as u64))), ((((((*(catalog)).perf).max_bw_high) as u64)).wrapping_mul((1000 as u64))), (((14 as i32)) as u32));
    msm_property_install_range((((&raw mut (*(sde_crtc)).property_info)) as *mut msm_property_info), ((b"dram_ib\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (!((0 as u64))), ((((((*(catalog)).perf).max_bw_high) as u64)).wrapping_mul((1000 as u64))), (((15 as i32)) as u32));
    msm_property_install_range((((&raw mut (*(sde_crtc)).property_info)) as *mut msm_property_info), ((b"rot_prefill_bw\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (!((0 as u64))), ((((((*(catalog)).perf).max_bw_high) as u64)).wrapping_mul((1000 as u64))), (((16 as i32)) as u32));
    msm_property_install_range((((&raw mut (*(sde_crtc)).property_info)) as *mut msm_property_info), ((b"rot_clk\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (!((0 as u64))), ((*(sde_kms)).perf).max_core_clk_rate, (((17 as i32)) as u32));
    if sde_cesta_is_enabled((((*((*((*(sde_kms)).dev)).primary)).index) as u32)) {
        msm_property_install_range((((&raw mut (*(sde_crtc)).property_info)) as *mut msm_property_info), ((b"ubwc_clk\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (!((0 as u64))), ((*(sde_kms)).perf).max_core_clk_rate, (((28 as i32)) as u32));
    }
    if (((*(catalog)).perf).max_bw_low) != 0 {
        sde_kms_info_add_keyint(info, ((b"max_bandwidth_low\0".as_ptr()) as *const u8), ((((((*(catalog)).perf).max_bw_low) as i64)).wrapping_mul((1000 as i64))));
    }
    if (((*(catalog)).perf).max_bw_high) != 0 {
        sde_kms_info_add_keyint(info, ((b"max_bandwidth_high\0".as_ptr()) as *const u8), ((((((*(catalog)).perf).max_bw_high) as i64)).wrapping_mul((1000 as i64))));
    }
    if (((*(catalog)).perf).min_core_ib) != 0 {
        sde_kms_info_add_keyint(info, ((b"min_core_ib\0".as_ptr()) as *const u8), ((((((*(catalog)).perf).min_core_ib) as i64)).wrapping_mul((1000 as i64))));
    }
    if (((*(catalog)).perf).min_llcc_ib) != 0 {
        sde_kms_info_add_keyint(info, ((b"min_llcc_ib\0".as_ptr()) as *const u8), ((((((*(catalog)).perf).min_llcc_ib) as i64)).wrapping_mul((1000 as i64))));
    }
    if (((*(catalog)).perf).min_dram_ib) != 0 {
        sde_kms_info_add_keyint(info, ((b"min_dram_ib\0".as_ptr()) as *const u8), ((((((*(catalog)).perf).min_dram_ib) as i64)).wrapping_mul((1000 as i64))));
    }
    if (((*(sde_kms)).perf).max_core_clk_rate) != 0 {
        sde_kms_info_add_keyint(info, ((b"max_mdp_clk\0".as_ptr()) as *const u8), ((((*(sde_kms)).perf).max_core_clk_rate) as i64));
    }
}

// source line 7375
unsafe extern "C" fn sde_crtc_setup_capabilities_blob(mut info: *mut sde_kms_info, mut catalog: *mut sde_mdss_cfg) {
    sde_kms_info_reset(info);
    sde_kms_info_add_keyint(info, ((b"hw_version\0".as_ptr()) as *const u8), (((*(catalog)).hw_rev) as i64));
    sde_kms_info_add_keyint(info, ((b"max_linewidth\0".as_ptr()) as *const u8), (((*(catalog)).max_mixer_width) as i64));
    sde_kms_info_add_keyint(info, ((b"max_blendstages\0".as_ptr()) as *const u8), (((*(catalog)).max_mixer_blendstages) as i64));
    if (((*(catalog)).qseed_sw_lib_rev) == ((((2 as i32)) as u32))) {
        sde_kms_info_add_keystr(info, ((b"qseed_type\0".as_ptr()) as *const u8), ((b"qseed2\0".as_ptr()) as *const u8));
    }
    if (((*(catalog)).qseed_sw_lib_rev) == ((((3 as i32)) as u32))) {
        sde_kms_info_add_keystr(info, ((b"qseed_type\0".as_ptr()) as *const u8), ((b"qseed3\0".as_ptr()) as *const u8));
    }
    if (((*(catalog)).qseed_sw_lib_rev) == ((((22 as i32)) as u32))) {
        sde_kms_info_add_keystr(info, ((b"qseed_type\0".as_ptr()) as *const u8), ((b"qseed3lite\0".as_ptr()) as *const u8));
    }
    if (((*(catalog)).cac_version) == ((((40 as i32)) as u32))) {
        sde_kms_info_add_keystr(info, ((b"cac_version\0".as_ptr()) as *const u8), ((b"cac_v2\0".as_ptr()) as *const u8));
    }
    if (((*(catalog)).cac_version) == ((((41 as i32)) as u32))) {
        sde_kms_info_add_keystr(info, ((b"cac_version\0".as_ptr()) as *const u8), ((b"cac_loopback\0".as_ptr()) as *const u8));
    }
    if ((*(catalog)).ubwc_rev) != 0 {
        sde_kms_info_add_keyint(info, ((b"UBWC version\0".as_ptr()) as *const u8), (((*(catalog)).ubwc_rev) as i64));
        sde_kms_info_add_keyint(info, ((b"UBWC macrotile_mode\0".as_ptr()) as *const u8), (((*(catalog)).macrotile_mode) as i64));
        sde_kms_info_add_keyint(info, ((b"UBWC highest banking bit\0".as_ptr()) as *const u8), ((((*((((&raw mut (*(catalog)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).highest_bank_bit) as i64));
        sde_kms_info_add_keyint(info, ((b"UBWC swizzle\0".as_ptr()) as *const u8), ((((*((((&raw mut (*(catalog)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).ubwc_swizzle) as i64));
    }
    if ((of_fdt_get_ddrtype()) == ((7 as i32))) {
        sde_kms_info_add_keystr(info, ((b"DDR version\0".as_ptr()) as *const u8), ((b"DDR4\0".as_ptr()) as *const u8));
    } else {
        sde_kms_info_add_keystr(info, ((b"DDR version\0".as_ptr()) as *const u8), ((b"DDR5\0".as_ptr()) as *const u8));
    }
    if sde_is_custom_client() {
        if (((*(catalog)).smart_dma_rev) == ((((11 as i32)) as u32))) {
            sde_kms_info_add_keystr(info, ((b"smart_dma_rev\0".as_ptr()) as *const u8), ((b"smart_dma_v2\0".as_ptr()) as *const u8));
        } else {
            if (((*(catalog)).smart_dma_rev) == ((((12 as i32)) as u32))) {
                sde_kms_info_add_keystr(info, ((b"smart_dma_rev\0".as_ptr()) as *const u8), ((b"smart_dma_v2p5\0".as_ptr()) as *const u8));
            }
        }
    }
    sde_kms_info_add_keyint(info, ((b"has_src_split\0".as_ptr()) as *const u8), (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((15 as i32)) as u64), (((((&raw mut (*(catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((15 as i32)) as u64), (((((&raw mut (*(catalog)).features)) as *mut u64)) as *const u64))) as i32) })) as i64));
    sde_kms_info_add_keyint(info, ((b"has_hdr\0".as_ptr()) as *const u8), (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((18 as i32)) as u64), (((((&raw mut (*(catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((18 as i32)) as u64), (((((&raw mut (*(catalog)).features)) as *mut u64)) as *const u64))) as i32) })) as i64));
    sde_kms_info_add_keyint(info, ((b"has_hdr_plus\0".as_ptr()) as *const u8), (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((19 as i32)) as u64), (((((&raw mut (*(catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((19 as i32)) as u64), (((((&raw mut (*(catalog)).features)) as *mut u64)) as *const u64))) as i32) })) as i64));
    sde_kms_info_add_keyint(info, ((b"skip_inline_rot_threshold\0".as_ptr()) as *const u8), (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((28 as i32)) as u64), (((((&raw mut (*(catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((28 as i32)) as u64), (((((&raw mut (*(catalog)).features)) as *mut u64)) as *const u64))) as i32) })) as i64));
    if ((*(catalog)).allowed_dsc_reservation_switch) != 0 {
        sde_kms_info_add_keyint(info, ((b"allowed_dsc_reservation_switch\0".as_ptr()) as *const u8), (((*(catalog)).allowed_dsc_reservation_switch) as i64));
    }
    if (((*(catalog)).uidle_cfg).uidle_rev) != 0 {
        sde_kms_info_add_keyint(info, ((b"has_uidle\0".as_ptr()) as *const u8), (((1 as i32)) as i64));
    }
    sde_kms_info_add_keystr(info, ((b"core_ib_ff\0".as_ptr()) as *const u8), ((*(catalog)).perf).core_ib_ff);
    sde_kms_info_add_keystr(info, ((b"core_clk_ff\0".as_ptr()) as *const u8), ((*(catalog)).perf).core_clk_ff);
    sde_kms_info_add_keystr(info, ((b"comp_ratio_rt\0".as_ptr()) as *const u8), ((*(catalog)).perf).comp_ratio_rt);
    sde_kms_info_add_keystr(info, ((b"comp_ratio_nrt\0".as_ptr()) as *const u8), ((*(catalog)).perf).comp_ratio_nrt);
    sde_kms_info_add_keyint(info, ((b"dest_scale_prefill_lines\0".as_ptr()) as *const u8), ((((*(catalog)).perf).dest_scale_prefill_lines) as i64));
    sde_kms_info_add_keyint(info, ((b"undersized_prefill_lines\0".as_ptr()) as *const u8), ((((*(catalog)).perf).undersized_prefill_lines) as i64));
    sde_kms_info_add_keyint(info, ((b"macrotile_prefill_lines\0".as_ptr()) as *const u8), ((((*(catalog)).perf).macrotile_prefill_lines) as i64));
    sde_kms_info_add_keyint(info, ((b"yuv_nv12_prefill_lines\0".as_ptr()) as *const u8), ((((*(catalog)).perf).yuv_nv12_prefill_lines) as i64));
    sde_kms_info_add_keyint(info, ((b"linear_prefill_lines\0".as_ptr()) as *const u8), ((((*(catalog)).perf).linear_prefill_lines) as i64));
    sde_kms_info_add_keyint(info, ((b"downscaling_prefill_lines\0".as_ptr()) as *const u8), ((((*(catalog)).perf).downscaling_prefill_lines) as i64));
    sde_kms_info_add_keyint(info, ((b"xtra_prefill_lines\0".as_ptr()) as *const u8), ((((*(catalog)).perf).xtra_prefill_lines) as i64));
    sde_kms_info_add_keyint(info, ((b"amortizable_threshold\0".as_ptr()) as *const u8), ((((*(catalog)).perf).amortizable_threshold) as i64));
    sde_kms_info_add_keyint(info, ((b"min_prefill_lines\0".as_ptr()) as *const u8), ((((*(catalog)).perf).min_prefill_lines) as i64));
    sde_kms_info_add_keyint(info, ((b"num_mnoc_ports\0".as_ptr()) as *const u8), ((((*(catalog)).perf).num_mnoc_ports) as i64));
    sde_kms_info_add_keyint(info, ((b"axi_bus_width\0".as_ptr()) as *const u8), ((((*(catalog)).perf).axi_bus_width) as i64));
    sde_kms_info_add_keyint(info, ((b"sec_ui_blendstage\0".as_ptr()) as *const u8), (((*(catalog)).sui_supported_blendstage) as i64));
    if ((*(catalog)).ubwc_bw_calc_rev) != 0 {
        sde_kms_info_add_keyint(info, ((b"ubwc_bw_calc_ver\0".as_ptr()) as *const u8), (((*(catalog)).ubwc_bw_calc_rev) as i64));
    }
}

// source line 7480
unsafe extern "C" fn sde_crtc_install_properties(mut crtc: *mut drm_crtc, mut catalog: *mut sde_mdss_cfg) {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut info: *mut sde_kms_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms_info);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    static e_secure_level: [drm_prop_enum_list; 2] = unsafe { { let mut __init: [drm_prop_enum_list; 2] = core::mem::zeroed();
__init[0].r#type = (0 as i32);
__init[0].name = ((b"sec_and_non_sec\0".as_ptr()) as *const u8);
__init[1].r#type = (1 as i32);
__init[1].name = ((b"sec_only\0".as_ptr()) as *const u8);
__init } };
    static e_fence_error_handle_flag: [drm_prop_enum_list; 2] = unsafe { { let mut __init: [drm_prop_enum_list; 2] = core::mem::zeroed();
__init[0].r#type = (0 as i32);
__init[0].name = ((b"fence_error_handle_disable\0".as_ptr()) as *const u8);
__init[1].r#type = (1 as i32);
__init[1].name = ((b"fence_error_handle_enable\0".as_ptr()) as *const u8);
__init } };
    static e_cwb_data_points: [drm_prop_enum_list; 2] = unsafe { { let mut __init: [drm_prop_enum_list; 2] = core::mem::zeroed();
__init[0].r#type = (0 as i32);
__init[0].name = ((b"capture_mixer_out\0".as_ptr()) as *const u8);
__init[1].r#type = (1 as i32);
__init[1].name = ((b"capture_pp_out\0".as_ptr()) as *const u8);
__init } };
    static e_dcwb_data_points: [drm_prop_enum_list; 3] = unsafe { { let mut __init: [drm_prop_enum_list; 3] = core::mem::zeroed();
__init[0].r#type = (0 as i32);
__init[0].name = ((b"capture_mixer_out\0".as_ptr()) as *const u8);
__init[1].r#type = (1 as i32);
__init[1].name = ((b"capture_pp_out\0".as_ptr()) as *const u8);
__init[2].r#type = (2 as i32);
__init[2].name = ((b"capture_demura_out\0".as_ptr()) as *const u8);
__init } };
    static e_idle_pc_state: [drm_prop_enum_list; 3] = unsafe { { let mut __init: [drm_prop_enum_list; 3] = core::mem::zeroed();
__init[0].r#type = (0 as i32);
__init[0].name = ((b"idle_pc_none\0".as_ptr()) as *const u8);
__init[1].r#type = (1 as i32);
__init[1].name = ((b"idle_pc_enable\0".as_ptr()) as *const u8);
__init[2].r#type = (2 as i32);
__init[2].name = ((b"idle_pc_disable\0".as_ptr()) as *const u8);
__init } };
    static e_cache_state: [drm_prop_enum_list; 2] = unsafe { { let mut __init: [drm_prop_enum_list; 2] = core::mem::zeroed();
__init[0].r#type = (0 as i32);
__init[0].name = ((b"cache_state_disabled\0".as_ptr()) as *const u8);
__init[1].r#type = (1 as i32);
__init[1].name = ((b"cache_state_enabled\0".as_ptr()) as *const u8);
__init } };
    static e_vm_req_state: [drm_prop_enum_list; 3] = unsafe { { let mut __init: [drm_prop_enum_list; 3] = core::mem::zeroed();
__init[0].r#type = (0 as i32);
__init[0].name = ((b"vm_req_none\0".as_ptr()) as *const u8);
__init[1].r#type = (1 as i32);
__init[1].name = ((b"vm_req_release\0".as_ptr()) as *const u8);
__init[2].r#type = (2 as i32);
__init[2].name = ((b"vm_req_acquire\0".as_ptr()) as *const u8);
__init } };
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"\n\0".as_ptr()) as *const u8));
        } else {
            (0 as i32);
        }
    }
    if (((!(!(crtc).is_null()))) || ((!(!(catalog).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid crtc or catalog\n\0".as_ptr()) as *const u8), ((b"sde_crtc_install_properties\0".as_ptr()) as *const u8), (7528 as i32)) };
        return;
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    sde_kms = _sde_crtc_get_kms(crtc);
    if (!(!(sde_kms).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument\n\0".as_ptr()) as *const u8), ((b"sde_crtc_install_properties\0".as_ptr()) as *const u8), (7535 as i32)) };
        return;
    }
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
_printk(((b"\x013[drm:%s:%d] [sde error]failed to allocate info memory\n\0".as_ptr()) as *const u8), ((b"sde_crtc_install_properties\0".as_ptr()) as *const u8), (7541 as i32)) };
        return;
    }
    sde_crtc_setup_capabilities_blob(info, catalog);
    msm_property_install_range((((&raw mut (*(sde_crtc)).property_info)) as *mut msm_property_info), ((b"input_fence_timeout\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (((10000 as i32)) as u64), (((10000 as i32)) as u64), (((5 as i32)) as u32));
    msm_property_install_volatile_range((((&raw mut (*(sde_crtc)).property_info)) as *mut msm_property_info), ((b"output_fence\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (((!((0 as i32)))) as u64), (0 as u64), (((6 as i32)) as u32));
    msm_property_install_range((((&raw mut (*(sde_crtc)).property_info)) as *mut msm_property_info), ((b"output_fence_offset\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (((1 as i32)) as u64), (0 as u64), (((7 as i32)) as u32));
    sde_crtc_install_perf_properties(sde_crtc, sde_kms, catalog, info);
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((34 as i32)) as u64), (((((&raw mut (*(catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((34 as i32)) as u64), (((((&raw mut (*(catalog)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        let mut init_idx: i32 = (if (((sde_in_trusted_vm(((sde_kms) as *const sde_kms))) as i32)) != 0 { (1 as i32) } else { (0 as i32) });
        msm_property_install_enum((((&raw mut (*(sde_crtc)).property_info)) as *mut msm_property_info), ((b"vm_request_state\0".as_ptr()) as *const u8), (0 as i32), (0 as i32), (((&raw const (e_vm_req_state))) as *const drm_prop_enum_list), (((3 as u64)) as i32), ((init_idx) as u32), (((24 as i32)) as u32));
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((9 as i32)) as u64), (((((&raw mut (*(catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((9 as i32)) as u64), (((((&raw mut (*(catalog)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        msm_property_install_enum((((&raw mut (*(sde_crtc)).property_info)) as *mut msm_property_info), ((b"idle_pc_state\0".as_ptr()) as *const u8), (0 as i32), (0 as i32), (((&raw const (e_idle_pc_state))) as *const drm_prop_enum_list), (((3 as u64)) as i32), (0 as u32), (((22 as i32)) as u32));
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((6 as i32)) as u64), (((((&raw mut (*(catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((6 as i32)) as u64), (((((&raw mut (*(catalog)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        msm_property_install_enum((((&raw mut (*(sde_crtc)).property_info)) as *mut msm_property_info), ((b"capture_mode\0".as_ptr()) as *const u8), (0 as i32), (0 as i32), (((&raw const (e_dcwb_data_points))) as *const drm_prop_enum_list), (((3 as u64)) as i32), (0 as u32), (((21 as i32)) as u32));
    } else {
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (*(catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (*(catalog)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            msm_property_install_enum((((&raw mut (*(sde_crtc)).property_info)) as *mut msm_property_info), ((b"capture_mode\0".as_ptr()) as *const u8), (0 as i32), (0 as i32), (((&raw const (e_cwb_data_points))) as *const drm_prop_enum_list), (((2 as u64)) as i32), (0 as u32), (((21 as i32)) as u32));
        }
    }
    msm_property_install_enum((((&raw mut (*(sde_crtc)).property_info)) as *mut msm_property_info), ((b"fence_error_handle_flag\0".as_ptr()) as *const u8), (0 as i32), (0 as i32), (((&raw const (e_fence_error_handle_flag))) as *const drm_prop_enum_list), (((2 as u64)) as i32), (0 as u32), (((27 as i32)) as u32));
    msm_property_install_volatile_range((((&raw mut (*(sde_crtc)).property_info)) as *mut msm_property_info), ((b"sde_drm_roi_v1\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (((!((0 as i32)))) as u64), (0 as u64), (((18 as i32)) as u32));
    msm_property_install_enum((((&raw mut (*(sde_crtc)).property_info)) as *mut msm_property_info), ((b"security_level\0".as_ptr()) as *const u8), (0 as i32), (0 as i32), (((&raw const (e_secure_level))) as *const drm_prop_enum_list), (((2 as u64)) as i32), (0 as u32), (((19 as i32)) as u32));
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(catalog)).sde_sys_cache_type_map)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(catalog)).sde_sys_cache_type_map)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(catalog)).sde_sys_cache_type_map)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        msm_property_install_enum((((&raw mut (*(sde_crtc)).property_info)) as *mut msm_property_info), ((b"cache_state\0".as_ptr()) as *const u8), (0 as i32), (0 as i32), (((&raw const (e_cache_state))) as *const drm_prop_enum_list), (((2 as u64)) as i32), (0 as u32), (((23 as i32)) as u32));
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(catalog)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        msm_property_install_volatile_range((((&raw mut (*(sde_crtc)).property_info)) as *mut msm_property_info), ((b"dim_layer_v1\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (((!((0 as i32)))) as u64), (0 as u64), (((8 as i32)) as u32));
        sde_kms_info_add_keyint(info, ((b"dim_layer_v1_max_layers\0".as_ptr()) as *const u8), (((7 as i32)) as i64));
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*((((&raw mut (*(catalog)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((14 as i32)) as u64), (((((&raw mut ((*((((&raw mut (*(catalog)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((14 as i32)) as u64), (((((&raw mut ((*((((&raw mut (*(catalog)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        msm_property_install_range((((&raw mut (*(sde_crtc)).property_info)) as *mut msm_property_info), ((b"flush_sync_en\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (((1 as i32)) as u64), (0 as u64), (((29 as i32)) as u32));
    }
    if ((*((((&raw mut (*(catalog)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).has_dest_scaler {
        sde_crtc_install_dest_scale_properties(sde_crtc, catalog, info);
    }
    if ((*(catalog)).dspp_count) != 0 {
        sde_kms_info_add_keyint(info, ((b"dspp_count\0".as_ptr()) as *const u8), (((*(catalog)).dspp_count) as i64));
        if ((*(catalog)).rc_count) != 0 {
            sde_kms_info_add_keyint(info, ((b"rc_count\0".as_ptr()) as *const u8), (((*(catalog)).rc_count) as i64));
            sde_kms_info_add_keyint(info, ((b"rc_mem_size\0".as_ptr()) as *const u8), ((((*(((*((((&raw mut (*(catalog)).dspp)) as *mut sde_dspp_cfg)).wrapping_offset(((0 as i32)) as isize))).sblk)).rc).mem_total_size) as i64));
        }
        if ((*(catalog)).demura_count) != 0 {
            sde_kms_info_add_keyint(info, ((b"demura_count\0".as_ptr()) as *const u8), (((*(catalog)).demura_count) as i64));
        }
        if ((((*(catalog)).ai_scaler_count) != 0) && (((((*(catalog)).ssip_allowed) as i32)) != 0)) {
            sde_kms_info_add_keyint(info, ((b"ai_scaler_count\0".as_ptr()) as *const u8), (((*(catalog)).ai_scaler_count) as i64));
        }
        if ((((*(catalog)).abc_count) != 0) && (((((*(catalog)).ssip_allowed) as i32)) != 0)) {
            sde_kms_info_add_keyint(info, ((b"abc_count\0".as_ptr()) as *const u8), (((*(catalog)).abc_count) as i64));
        }
    }
    sde_kms_info_add_keyint(info, ((b"dsc_block_count\0".as_ptr()) as *const u8), (((*(catalog)).dsc_count) as i64));
    msm_property_install_blob((((&raw mut (*(sde_crtc)).property_info)) as *mut msm_property_info), ((b"capabilities\0".as_ptr()) as *const u8), (4 as i32), (0 as u32));
    sde_kms_info_add_keyint(info, ((b"use_baselayer_for_stage\0".as_ptr()) as *const u8), (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((13 as i32)) as u64), (((((&raw mut (*(catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((13 as i32)) as u64), (((((&raw mut (*(catalog)).features)) as *mut u64)) as *const u64))) as i32) })) as i64));
    msm_property_set_blob((((&raw mut (*(sde_crtc)).property_info)) as *mut msm_property_info), (((&raw mut (*(sde_crtc)).blob_info)) as *mut *mut drm_property_blob), (((((&raw mut (*(info)).data)) as *mut u8)) as *mut core::ffi::c_void), (((if !(info).is_null() { (((*(info)).len).wrapping_add((((1 as i32)) as u32))) } else { (0 as u32) })) as u64), (0 as u32));
    sde_crtc_install_noise_layer_properties(sde_crtc, catalog, info);
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((37 as i32)) as u64), (((((&raw mut (*(catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((37 as i32)) as u64), (((((&raw mut (*(catalog)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        msm_property_install_range((((&raw mut (*(sde_crtc)).property_info)) as *mut msm_property_info), ((b"frame_data\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (((!((0 as i32)))) as u64), (0 as u64), (((26 as i32)) as u32));
    }
    vfree(((info) as *const core::ffi::c_void));
}

// source line 7665
unsafe extern "C" fn _is_crtc_intf_mode_wb(mut crtc: *mut drm_crtc) -> bool {
    let mut intf_mode: u32 = sde_crtc_get_intf_mode(crtc, (*(crtc)).state);
    if ((((intf_mode) != ((((3 as i32)) as u32)))) && (((intf_mode) != ((((4 as i32)) as u32))))) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 7675
unsafe extern "C" fn _sde_crtc_get_output_fence(mut crtc: *mut drm_crtc, mut state: *const drm_crtc_state, mut val: *mut u64) -> i32 {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut offset: u32 = 0 as u32;
    let mut is_vid: bool = ((0 as i32)) != 0;
    let mut is_wb: bool = ((0 as i32)) != 0;
    let mut encoder: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut hw_ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    static mut count: u32 = 0 as u32;
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    cstate = { {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    {
        encoder = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(encoder)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; encoder = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(encoder)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(((((*(state)).encoder_mask) & (drm_encoder_mask(((encoder) as *const drm_encoder))))) != 0)) {
            } else {
                if sde_encoder_check_curr_mode(encoder, (((1 as i32)) as u32)) {
                    is_vid = ((1 as i32)) != 0;
                } else {
                    if _is_crtc_intf_mode_wb(crtc) {
                        is_wb = ((1 as i32)) != 0;
                    }
                }
                if (((((is_vid) as i32)) != 0) || ((((is_wb) as i32)) != 0)) {
                    break '__kf_loop_1;
                }
            }
        }
    }
    if (((((!(is_wb))) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_crtc)).hwfence_features_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(sde_crtc)).hwfence_features_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(sde_crtc)).hwfence_features_mask)) as *mut u64)) as *const u64))) as i32) })) != 0))) && (({ let __a: u32 = { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }; let __b: u32 = (*(sde_crtc)).hwfence_out_fences_skip; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0)) {
        hw_ctl = _sde_crtc_get_hw_ctl(crtc);
    }
    offset = (((if ((!(cstate).is_null()) && (true)) { ((*((((&raw mut (*(cstate)).property_values)) as *mut msm_property_value)).wrapping_offset(((7 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    if is_vid {
        { let __old = offset; let __nv = (__old).wrapping_add(1); offset = __nv; __old };
    }
    { let __old = offset; let __nv = (__old).wrapping_add(1); offset = __nv; __old };
    return sde_fence_create((*(sde_crtc)).output_fence, val, offset, hw_ctl);
}

// source line 7738
unsafe extern "C" fn sde_crtc_atomic_set_property(mut crtc: *mut drm_crtc, mut state: *mut drm_crtc_state, mut property: *mut drm_property, mut val: u64) -> i32 {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut idx: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut fence_user_fd: u64 = 0 as u64;
    let mut prev_user_fd: u64 = 0 as u64;
    '__lbl_exit: {
        if (((((!(!(crtc).is_null()))) || ((!(!(state).is_null()))))) || ((!(!(property).is_null())))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument(s)\n\0".as_ptr()) as *const u8), ((b"sde_crtc_atomic_set_property\0".as_ptr()) as *const u8), (7750 as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
        cstate = { {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
        trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"sde_crtc_atomic_set_property\0".as_ptr()) as *const u8), (0 as i32));
        ret = sde_cp_crtc_set_property(crtc, state, property, val);
        if ((ret) != (((2 as i32)).wrapping_neg())) {
            break '__lbl_exit;
        }
        ret = msm_property_atomic_set((((&raw mut (*(sde_crtc)).property_info)) as *mut msm_property_info), (((&raw mut (*(cstate)).property_state)) as *mut msm_property_state), property, val);
        if (ret) != 0 {
            break '__lbl_exit;
        }
        idx = msm_property_index((((&raw mut (*(sde_crtc)).property_info)) as *mut msm_property_info), property);
        match ((idx) as i128) {
            5 => '__kf_sw_1: {
                _sde_crtc_set_input_fence_timeout(cstate);
                break '__kf_sw_1;
            },
            8 => '__kf_sw_1: {
                _sde_crtc_set_dim_layer_v1(crtc, cstate, ((val) as *mut core::ffi::c_void));
                break '__kf_sw_1;
            },
            18 => '__kf_sw_1: {
                ret = _sde_crtc_set_roi_v1(state, ((val) as *mut core::ffi::c_void));
                break '__kf_sw_1;
            },
            20 => '__kf_sw_1: {
                ret = _sde_crtc_set_dest_scaler(sde_crtc, cstate, ((val) as *mut core::ffi::c_void));
                break '__kf_sw_1;
            },
            1 | 2 | 3 => '__kf_sw_1: {
                ret = _sde_crtc_set_dest_scaler_lut(sde_crtc, cstate, ((idx) as u32));
                break '__kf_sw_1;
            },
            9 | 10 | 11 => '__kf_sw_1: {
                (*(cstate)).bw_control = ((1 as i32)) != 0;
                break '__kf_sw_1;
            },
            12 | 13 | 14 | 15 => '__kf_sw_1: {
                (*(cstate)).bw_control = ((1 as i32)) != 0;
                (*(cstate)).bw_split_vote = ((1 as i32)) != 0;
                break '__kf_sw_1;
            },
            6 => '__kf_sw_1: {
                if (!((val) != 0)) {
                    break '__lbl_exit;
                }
                ret = ((copy_from_user((((((&raw mut (prev_user_fd))) as *mut u64)) as *mut core::ffi::c_void), ((((val) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (8u64))) as i32);
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]copy from user failed rc:%d\n\0".as_ptr()) as *const u8), ((b"sde_crtc_atomic_set_property\0".as_ptr()) as *const u8), (7810 as i32), ret) };
                    ret = ((14 as i32)).wrapping_neg();
                    break '__lbl_exit;
                }
                if ((prev_user_fd) == (((((1 as i32)).wrapping_neg()) as u64))) {
                    ret = _sde_crtc_get_output_fence(crtc, ((state) as *const drm_crtc_state), (((&raw mut (fence_user_fd))) as *mut u64));
                    if (ret) != 0 {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]fence create failed rc:%d\n\0".as_ptr()) as *const u8), ((b"sde_crtc_atomic_set_property\0".as_ptr()) as *const u8), (7823 as i32), ret) };
                        break '__lbl_exit;
                    }
                    ret = ((copy_to_user(((((val) as *mut u64)) as *mut core::ffi::c_void), (((((&raw mut (fence_user_fd))) as *mut u64)) as *const core::ffi::c_void), (8u64))) as i32);
                    if (ret) != 0 {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]copy to user failed rc:%d\n\0".as_ptr()) as *const u8), ((b"sde_crtc_atomic_set_property\0".as_ptr()) as *const u8), (7830 as i32), ret) };
                        put_unused_fd(((fence_user_fd) as u32));
                        ret = ((14 as i32)).wrapping_neg();
                        break '__lbl_exit;
                    }
                }
                break '__kf_sw_1;
            },
            25 => '__kf_sw_1: {
                _sde_crtc_set_noise_layer(sde_crtc, cstate, ((val) as *mut core::ffi::c_void));
                break '__kf_sw_1;
            },
            26 => '__kf_sw_1: {
                _sde_crtc_set_frame_data_buffers(crtc, cstate, ((val) as *mut core::ffi::c_void));
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                break '__kf_sw_1;
            },
        }
    } // label: exit
    if (ret) != 0 {
        if ((ret) != (((1 as i32)).wrapping_neg())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]%s: failed to set property%d %s: %d\n\0".as_ptr()) as *const u8), ((b"sde_crtc_atomic_set_property\0".as_ptr()) as *const u8), (7854 as i32), (*(crtc)).name, (if !(property).is_null() { ((*(property)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((&raw mut (*(property)).name)) as *mut u8), ret) };
        } else {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"%s: failed to set property%d %s: %d\n\0".as_ptr()) as *const u8), (*(crtc)).name, (if !(property).is_null() { ((*(property)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((&raw mut (*(property)).name)) as *mut u8), ret);
            } else {
                (0 as i32);
            }
        }
    } else {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"%s: %s[%d] <= 0x%llx\n\0".as_ptr()) as *const u8), (*(crtc)).name, (((&raw mut (*(property)).name)) as *mut u8), ((*(property)).base).id, val);
            } else {
                (0 as i32);
            }
        }
    }
    trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"sde_crtc_atomic_set_property\0".as_ptr()) as *const u8), (0 as i32));
    return ret;
    0 as i32
}

// source line 7868
unsafe extern "C" fn sde_crtc_update_line_time(mut crtc: *mut drm_crtc) {
    let mut sde_crtc: *mut sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    let mut encoder: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut min_transfer_time: u32 = (0 as u32);
    let mut updated_fps: u32 = (0 as u32);
    {
        encoder = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(encoder)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; encoder = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(encoder)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(((((*((*(crtc)).state)).encoder_mask) & (drm_encoder_mask(((encoder) as *const drm_encoder))))) != 0)) {
            } else {
                if sde_encoder_check_curr_mode(encoder, (((2 as i32)) as u32)) {
                    sde_encoder_get_transfer_time(encoder, (((&raw mut (min_transfer_time))) as *mut u32));
                }
            }
        }
    }
    if (min_transfer_time) != 0 {
        updated_fps = { let __a: u32 = (((((((1000000 as i32)) as u32)).wrapping_add(min_transfer_time))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = min_transfer_time; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        (*(sde_crtc)).line_time_in_ns = { let __a: u32 = (((((((1000000000 as i32)) as u32)).wrapping_add(((updated_fps).wrapping_mul(((((*(crtc)).mode).vdisplay) as u32)))))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = ((updated_fps).wrapping_mul(((((*(crtc)).mode).vdisplay) as u32))); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    } else {
        (*(sde_crtc)).line_time_in_ns = (({ let __a: i32 = (((((1000000000 as i32)).wrapping_add(((drm_mode_vrefresh((((((&raw mut (*(crtc)).mode)) as *mut drm_display_mode)) as *const drm_display_mode))).wrapping_mul(((((*(crtc)).mode).vtotal) as i32)))))).wrapping_sub((1 as i32))); let __b: i32 = ((drm_mode_vrefresh((((((&raw mut (*(crtc)).mode)) as *mut drm_display_mode)) as *const drm_display_mode))).wrapping_mul(((((*(crtc)).mode).vtotal) as i32))); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_crtc_update_line_time\0".as_ptr()) as *const u8), (7892 as i32), ((-1i128) as i32), min_transfer_time, updated_fps, ((((*(crtc)).mode).vdisplay) as i32), ((((*(crtc)).mode).vtotal) as i32), drm_mode_vrefresh((((((&raw mut (*(crtc)).mode)) as *mut drm_display_mode)) as *const drm_display_mode)), (*(sde_crtc)).line_time_in_ns, (3235823343 as u32));
}

// source line 7895
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_crtc_set_qos_dirty(mut crtc: *mut drm_crtc) {
    let mut plane: *mut drm_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane);
    let mut state: *mut drm_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane_state);
    let mut pstate: *mut sde_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane_state);
    let mut plane_mask: u32 = (0 as u32);
    {
        plane = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).plane_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_plane) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_plane = { {
}
(((((((((*(plane)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_plane) }; plane = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(plane)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).plane_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(((((*((*(crtc)).state)).plane_mask) & (drm_plane_mask(((plane) as *const drm_plane))))) != 0)) {
            } else {
                state = (*(plane)).state;
                if (!(!(state).is_null())) {
                    continue '__kf_loop_1;
                }
                pstate = { {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) };
                { let __lp = ((&raw mut (*(pstate)).dirty)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((512 as i32)) as u32))); *__lp = __nv; __nv };
                { let __old = plane_mask; let __nv = (__old | (drm_plane_mask(((plane) as *const drm_plane)))); plane_mask = __nv; __nv };
            }
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_crtc_set_qos_dirty\0".as_ptr()) as *const u8), (7912 as i32), ((-1i128) as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), plane_mask, (3235823343 as u32));
    sde_crtc_update_line_time(crtc);
}

// source line 7917
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_crtc_force_async_mode(mut enc: *mut drm_encoder, mut crtc_state: *mut drm_crtc_state) {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut drm_prop: *mut drm_property = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_property);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    if (((((!(!(enc).is_null()))) || ((!(!(crtc_state).is_null()))))) || ((!(!((*(enc)).crtc).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params\n\0".as_ptr()) as *const u8), ((b"sde_crtc_force_async_mode\0".as_ptr()) as *const u8), (7925 as i32)) };
        return;
    }
    sde_crtc = { {
}
((((((((*(enc)).crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    sde_kms = _sde_crtc_get_kms((*(enc)).crtc);
    if (((!(!(sde_kms).is_null()))) || ((!(!((*(sde_kms)).catalog).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params\n\0".as_ptr()) as *const u8), ((b"sde_crtc_force_async_mode\0".as_ptr()) as *const u8), (7933 as i32)) };
        return;
    }
    if (((!(sde_encoder_has_dpu_ctl_op_sync(enc)))) || ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut ((*((((&raw mut (*((*(sde_kms)).catalog)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((14 as i32)) as u64), (((((&raw mut ((*((((&raw mut (*((*(sde_kms)).catalog)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((14 as i32)) as u64), (((((&raw mut ((*((((&raw mut (*((*(sde_kms)).catalog)).mdp)) as *mut sde_mdp_cfg)).wrapping_offset(((0 as i32)) as isize))).features)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
        return;
    }
    drm_prop = msm_property_index_to_drm_property((((&raw mut (*(sde_crtc)).property_info)) as *mut msm_property_info), (((29 as i32)) as u32));
    sde_crtc_atomic_set_property((*(enc)).crtc, crtc_state, drm_prop, (0 as u64));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_crtc_force_async_mode\0".as_ptr()) as *const u8), (7945 as i32), ((-1i128) as i32), (if !((*(enc)).crtc).is_null() { ((*((*(enc)).crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*((*((*((*(enc)).crtc)).dev)).primary)).index, (3235823343 as u32));
}

// source line 7956
unsafe extern "C" fn sde_crtc_atomic_get_property(mut crtc: *mut drm_crtc, mut state: *const drm_crtc_state, mut property: *mut drm_property, mut val: *mut u64) -> i32 {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    '__lbl_end: {
        ret = ((22 as i32)).wrapping_neg();
        if (((!(!(crtc).is_null()))) || ((!(!(state).is_null())))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument(s)\n\0".as_ptr()) as *const u8), ((b"sde_crtc_atomic_get_property\0".as_ptr()) as *const u8), (7966 as i32)) };
            break '__lbl_end;
        }
        sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
        cstate = { {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
        i = msm_property_index((((&raw mut (*(sde_crtc)).property_info)) as *mut msm_property_info), property);
        if ((i) == ((6 as i32))) {
            (*(val)) = (((!((0 as i32)))) as u64);
            ret = (0 as i32);
        } else {
            ret = msm_property_atomic_get((((&raw mut (*(sde_crtc)).property_info)) as *mut msm_property_info), (((&raw mut (*(cstate)).property_state)) as *mut msm_property_state), property, val);
            if (ret) != 0 {
                ret = sde_cp_crtc_get_property(crtc, property, val);
            }
        }
        if (ret) != 0 {
            __drm_err(((b"get property failed\n\0".as_ptr()) as *const u8));
        }
    } // label: end
    return ret;
    0 as i32
}

// source line 7990
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_crtc_helper_reset_custom_properties(mut crtc: *mut drm_crtc, mut crtc_state: *mut drm_crtc_state) -> i32 {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut drm_prop: *mut drm_property = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_property);
    let mut prop_idx: u32 = 0 as u32;
    if (((!(!(crtc).is_null()))) || ((!(!(crtc_state).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params\n\0".as_ptr()) as *const u8), ((b"sde_crtc_helper_reset_custom_properties\0".as_ptr()) as *const u8), (7999 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    cstate = { {
}
(((((((crtc_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    sde_cp_crtc_clear(crtc);
    {
        prop_idx = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = prop_idx; let __nv = (__old).wrapping_add(1); prop_idx = __nv; __old }; }
            if !(((prop_idx) < ((((30 as i32)) as u32)))) { break '__kf_loop_1; }
            let mut val: u64 = ((*((((&raw mut (*(cstate)).property_values)) as *mut msm_property_value)).wrapping_offset((prop_idx) as isize))).value;
            let mut def: u64 = 0 as u64;
            let mut ret: i32 = 0 as i32;
            drm_prop = msm_property_index_to_drm_property((((&raw mut (*(sde_crtc)).property_info)) as *mut msm_property_info), prop_idx);
            if (!(!(drm_prop).is_null())) {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"%s: invalid property index %d\n\0".as_ptr()) as *const u8), (((&raw mut (*(sde_crtc)).name)) as *mut u8), prop_idx);
                    } else {
                        (0 as i32);
                    }
                }
                continue '__kf_loop_1;
            }
            def = msm_property_get_default((((&raw mut (*(sde_crtc)).property_info)) as *mut msm_property_info), prop_idx);
            if ((val) == (def)) {
                continue '__kf_loop_1;
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"%s: set prop %s idx %d from %llu to %llu\n\0".as_ptr()) as *const u8), (((&raw mut (*(sde_crtc)).name)) as *mut u8), (((&raw mut (*(drm_prop)).name)) as *mut u8), prop_idx, val, def);
                } else {
                    (0 as i32);
                }
            }
            ret = sde_crtc_atomic_set_property(crtc, crtc_state, drm_prop, def);
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]%s: set property failed, idx %d ret %d\n\0".as_ptr()) as *const u8), ((b"sde_crtc_helper_reset_custom_properties\0".as_ptr()) as *const u8), (8035 as i32), (((&raw mut (*(sde_crtc)).name)) as *mut u8), prop_idx, ret) };
                continue '__kf_loop_1;
            }
        }
    }
    (*(cstate)).bw_control = ((0 as i32)) != 0;
    (*(cstate)).bw_split_vote = ((0 as i32)) != 0;
    return (0 as i32);
}

// source line 8046
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_crtc_misr_setup(mut crtc: *mut drm_crtc, mut enable: bool, mut frame_count: u32) {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut m: *mut sde_crtc_mixer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_mixer);
    let mut i: i32 = 0 as i32;
    if (!(!(crtc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument\n\0".as_ptr()) as *const u8), ((b"sde_crtc_misr_setup\0".as_ptr()) as *const u8), (8053 as i32)) };
        return;
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    (*(sde_crtc)).misr_enable_sui = enable;
    (*(sde_crtc)).misr_frame_count = frame_count;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((((i) as u32)) < ((*(sde_crtc)).num_mixers))) { break '__kf_loop_1; }
            m = (((((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))) as *mut sde_crtc_mixer);
            if (((!(!((*(m)).hw_lm).is_null()))) || ((!((((*((*(m)).hw_lm)).ops).setup_misr).is_some())))) {
                continue '__kf_loop_1;
            }
            ((((*((*(m)).hw_lm)).ops).setup_misr).unwrap_unchecked())((*(m)).hw_lm, enable, frame_count);
        }
    }
}

// source line 8069
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_crtc_get_misr_info(mut crtc: *mut drm_crtc, mut crtc_misr_info: *mut sde_crtc_misr_info) {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    if (!(!(crtc_misr_info).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid misr info\n\0".as_ptr()) as *const u8), ((b"sde_crtc_get_misr_info\0".as_ptr()) as *const u8), (8076 as i32)) };
        return;
    }
    (*(crtc_misr_info)).misr_enable = ((0 as i32)) != 0;
    (*(crtc_misr_info)).misr_frame_count = (0 as u32);
    if (!(!(crtc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid crtc\n\0".as_ptr()) as *const u8), ((b"sde_crtc_get_misr_info\0".as_ptr()) as *const u8), (8084 as i32)) };
        return;
    }
    sde_kms = _sde_crtc_get_kms(crtc);
    if (!(!(sde_kms).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid sde_kms\n\0".as_ptr()) as *const u8), ((b"sde_crtc_get_misr_info\0".as_ptr()) as *const u8), (8090 as i32)) };
        return;
    }
    if sde_kms_is_secure_session_inprogress(sde_kms) {
        return;
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    (*(crtc_misr_info)).misr_enable = ((if ((((*(sde_crtc)).misr_enable_debugfs) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
    (*(crtc_misr_info)).misr_frame_count = (*(sde_crtc)).misr_frame_count;
}

// source line 8104
unsafe extern "C" fn _sde_debugfs_status_show(mut s: *mut seq_file, mut data: *mut core::ffi::c_void) -> i32 {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut pstate: *mut sde_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane_state);
    let mut m: *mut sde_crtc_mixer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_mixer);
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut plane: *mut drm_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane);
    let mut mode: *mut drm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_display_mode);
    let mut fb: *mut drm_framebuffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_framebuffer);
    let mut state: *mut drm_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane_state);
    let mut cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut i: i32 = 0 as i32;
    let mut mixer_width: i32 = 0 as i32;
    let mut mixer_height: i32 = 0 as i32;
    if (((!(!(s).is_null()))) || ((!(!((*(s)).private).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    sde_crtc = (((*(s)).private) as *mut sde_crtc);
    crtc = (((&raw mut (*(sde_crtc)).base)) as *mut drm_crtc);
    cstate = { {
}
((((((((*(crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    mutex_lock((((&raw mut (*(sde_crtc)).crtc_lock)) as *mut mutex));
    mode = (((&raw mut (*((*(crtc)).state)).adjusted_mode)) as *mut drm_display_mode);
    sde_crtc_get_mixer_resolution(crtc, (*(crtc)).state, mode, (((((&raw mut (mixer_width))) as *mut i32)) as *mut u32), (((((&raw mut (mixer_height))) as *mut i32)) as *mut u32));
    seq_printf(s, ((b"crtc:%d width:%d height:%d\n\0".as_ptr()) as *const u8), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((((mixer_width) as u32)).wrapping_mul((*(sde_crtc)).num_mixers)), mixer_height);
    seq_puts(s, ((b"\n\0".as_ptr()) as *const u8));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((((i) as u32)) < ((*(sde_crtc)).num_mixers))) { break '__kf_loop_1; }
            m = (((((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))) as *mut sde_crtc_mixer);
            if (!(!((*(m)).hw_lm).is_null())) {
                seq_printf(s, ((b"\tmixer[%d] has no lm\n\0".as_ptr()) as *const u8), i);
            } else {
                if (!(!((*(m)).hw_ctl).is_null())) {
                    seq_printf(s, ((b"\tmixer[%d] has no ctl\n\0".as_ptr()) as *const u8), i);
                } else {
                    seq_printf(s, ((b"\tmixer:%d ctl:%d width:%d height:%d\n\0".as_ptr()) as *const u8), (((*((*(m)).hw_lm)).idx).wrapping_sub((((1 as i32)) as u32))), (((*((*(m)).hw_ctl)).idx).wrapping_sub((1 as i32))), mixer_width, mixer_height);
                }
            }
        }
    }
    seq_puts(s, ((b"\n\0".as_ptr()) as *const u8));
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(cstate)).num_dim_layers))) { break '__kf_loop_2; }
            let mut dim_layer: *mut sde_hw_dim_layer = (((((((&raw mut (*(cstate)).dim_layer)) as *mut sde_hw_dim_layer)).wrapping_offset((i) as isize))) as *mut sde_hw_dim_layer);
            seq_printf(s, ((b"\tdim_layer:%d] stage:%d flags:%d\n\0".as_ptr()) as *const u8), i, (*(dim_layer)).stage, (*(dim_layer)).flags);
            seq_printf(s, ((b"\tdst_x:%d dst_y:%d dst_w:%d dst_h:%d\n\0".as_ptr()) as *const u8), ((((*(dim_layer)).rect).x) as i32), ((((*(dim_layer)).rect).y) as i32), ((((*(dim_layer)).rect).w) as i32), ((((*(dim_layer)).rect).h) as i32));
            seq_printf(s, ((b"\tcolor_0:%d color_1:%d color_2:%d color_3:%d\n\0".as_ptr()) as *const u8), ((*(dim_layer)).color_fill).color_0, ((*(dim_layer)).color_fill).color_1, ((*(dim_layer)).color_fill).color_2, ((*(dim_layer)).color_fill).color_3);
            seq_puts(s, ((b"\n\0".as_ptr()) as *const u8));
        }
    }
    {
        plane = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).plane_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_plane) };
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __v: *mut drm_plane = { {
}
(((((((((*(plane)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_plane) }; plane = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(plane)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).plane_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
            if (!(((((*((*(crtc)).state)).plane_mask) & (drm_plane_mask(((plane) as *const drm_plane))))) != 0)) {
            } else {
                pstate = { {
}
((((((((*(plane)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) };
                state = (*(plane)).state;
                if (((!(!(pstate).is_null()))) || ((!(!(state).is_null())))) {
                    continue '__kf_loop_3;
                }
                seq_printf(s, ((b"\tplane:%u stage:%d rotation:%d\n\0".as_ptr()) as *const u8), ((*(plane)).base).id, (*(pstate)).stage, (*(pstate)).rotation);
                if !((*((*(plane)).state)).fb).is_null() {
                    fb = (*((*(plane)).state)).fb;
                    seq_printf(s, ((b"\tfb:%d image format:%4.4s wxh:%ux%u \0".as_ptr()) as *const u8), ((*(fb)).base).id, (((((&raw const (*((*(fb)).format)).format)) as *const u32)) as *mut u8), (*(fb)).width, (*(fb)).height);
                    {
                        i = (0 as i32);
                        let mut __kf_first_4: bool = true;
                        '__kf_loop_4: loop {
                            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
                            if !(((((i) as u64)) < ((4 as u64)))) { break '__kf_loop_4; }
                            seq_printf(s, ((b"cpp[%d]:%u \0".as_ptr()) as *const u8), i, (((*((((&raw const (*((*(fb)).format)).cpp)) as *const u8)).wrapping_offset((i) as isize))) as i32));
                        }
                    }
                    seq_puts(s, ((b"\n\t\0".as_ptr()) as *const u8));
                    seq_printf(s, ((b"modifier:%8llu \0".as_ptr()) as *const u8), (*(fb)).modifier);
                    seq_puts(s, ((b"\n\0".as_ptr()) as *const u8));
                    seq_puts(s, ((b"\t\0".as_ptr()) as *const u8));
                    {
                        i = (0 as i32);
                        let mut __kf_first_5: bool = true;
                        '__kf_loop_5: loop {
                            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as u64)) < ((4 as u64)))) { break '__kf_loop_5; }
                            seq_printf(s, ((b"pitches[%d]:%8u \0".as_ptr()) as *const u8), i, (*((((&raw mut (*(fb)).pitches)) as *mut u32)).wrapping_offset((i) as isize)));
                        }
                    }
                    seq_puts(s, ((b"\n\0".as_ptr()) as *const u8));
                    seq_puts(s, ((b"\t\0".as_ptr()) as *const u8));
                    {
                        i = (0 as i32);
                        let mut __kf_first_6: bool = true;
                        '__kf_loop_6: loop {
                            if __kf_first_6 { __kf_first_6 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as u64)) < ((4 as u64)))) { break '__kf_loop_6; }
                            seq_printf(s, ((b"offsets[%d]:%8u \0".as_ptr()) as *const u8), i, (*((((&raw mut (*(fb)).offsets)) as *mut u32)).wrapping_offset((i) as isize)));
                        }
                    }
                    seq_puts(s, ((b"\n\0".as_ptr()) as *const u8));
                }
                seq_printf(s, ((b"\tsrc_x:%4d src_y:%4d src_w:%4d src_h:%4d\n\0".as_ptr()) as *const u8), (((*(state)).src_x) >> (((16 as i32)) as u32)), (((*(state)).src_y) >> (((16 as i32)) as u32)), (((*(state)).src_w) >> (((16 as i32)) as u32)), (((*(state)).src_h) >> (((16 as i32)) as u32)));
                seq_printf(s, ((b"\tdst x:%4d dst_y:%4d dst_w:%4d dst_h:%4d\n\0".as_ptr()) as *const u8), (*(state)).crtc_x, (*(state)).crtc_y, (*(state)).crtc_w, (*(state)).crtc_h);
                seq_printf(s, ((b"\tmultirect: mode: %d index: %d\n\0".as_ptr()) as *const u8), (*(pstate)).multirect_mode, (*(pstate)).multirect_index);
                seq_printf(s, ((b"\texcl_rect: x:%4d y:%4d w:%4d h:%4d\n\0".as_ptr()) as *const u8), ((((*(pstate)).excl_rect).x) as i32), ((((*(pstate)).excl_rect).y) as i32), ((((*(pstate)).excl_rect).w) as i32), ((((*(pstate)).excl_rect).h) as i32));
                seq_puts(s, ((b"\n\0".as_ptr()) as *const u8));
            }
        }
    }
    if ((*(sde_crtc)).vblank_cb_count) != 0 {
        let mut diff: i64 = ((ktime_get()).wrapping_sub((*(sde_crtc)).vblank_cb_time));
        let mut diff_ms: u32 = ((ktime_to_ms(diff)) as u32);
        let mut fps: u64 = (((if (diff_ms) != 0 { { let mut __x: u32 = (((*(sde_crtc)).vblank_cb_count).wrapping_mul((((1000 as i32)) as u32)));
let mut __d: u32 = diff_ms;
{ let __a: u32 = ((__x).wrapping_add({ let __a: u32 = __d; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })); let __b: u32 = __d; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b } } } else { (0 as u32) })) as u64);
        seq_printf(s, ((b"vblank fps:%lld count:%u total:%llums total_framecount:%llu\n\0".as_ptr()) as *const u8), fps, (*(sde_crtc)).vblank_cb_count, ktime_to_ms(diff), (*(sde_crtc)).play_count);
        (*(sde_crtc)).vblank_cb_count = (0 as u32);
        (*(sde_crtc)).vblank_cb_time = ktime_set((0 as i64), (0 as u64));
    }
    mutex_unlock((((&raw mut (*(sde_crtc)).crtc_lock)) as *mut mutex));
    return (0 as i32);
}

// source line 8239
unsafe extern "C" fn _sde_debugfs_status_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    return single_open(file, Some(_sde_debugfs_status_show), (*(inode)).i_private);
}

// source line 8244
unsafe extern "C" fn _sde_debugfs_hw_fence_features_mask_wr(mut file: *mut file, mut user_buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut bit: u32 = 0 as u32;
    let mut enable: u32 = 0 as u32;
    let mut buf: [u8; 30] = core::mem::zeroed::<[u8; 30]>();
    if (((!(!(file).is_null()))) || ((!(!((*(file)).private_data).is_null())))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if ((count) >= ((30u64))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (copy_from_user((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), ((user_buf) as *const core::ffi::c_void), count)) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]buffer copy failed\n\0".as_ptr()) as *const u8), ((b"_sde_debugfs_hw_fence_features_mask_wr\0".as_ptr()) as *const u8), (8258 as i32)) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((count) as isize)) = (0 as u8);
    sde_crtc = (((*(file)).private_data) as *mut sde_crtc);
    if ((sscanf((((((&raw mut (buf))) as *mut u8)) as *const u8), ((b"%u %u\0".as_ptr()) as *const u8), (((&raw mut (bit))) as *mut u32), (((&raw mut (enable))) as *mut u32))) != ((2 as i32))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]incorrect usage: expected 2 parameters, bit and enable\n\0".as_ptr()) as *const u8), ((b"_sde_debugfs_hw_fence_features_mask_wr\0".as_ptr()) as *const u8), (8266 as i32)) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (enable) != 0 {
        set_bit(((bit) as i64), (((((&raw mut (*(sde_crtc)).hwfence_features_mask)) as *mut u64)) as *mut u64));
    } else {
        clear_bit(((bit) as i64), (((((&raw mut (*(sde_crtc)).hwfence_features_mask)) as *mut u64)) as *mut u64));
    }
    return ((count) as i64);
}

// source line 8278
unsafe extern "C" fn _sde_debugfs_hw_fence_features_mask_rd(mut file: *mut file, mut user_buff: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut len: i64 = (0 as i64);
    let mut buf: [u8; 256] = { let mut __init: [u8; 256] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut i: i32 = 0 as i32;
    if ((*(ppos))) != 0 {
        return (0 as i64);
    }
    if (((!(!(file).is_null()))) || ((!(!((*(file)).private_data).is_null())))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    sde_crtc = (((*(file)).private_data) as *mut sde_crtc);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((3 as i32)))) { break '__kf_loop_1; }
            { let __old = len; let __nv = __old.wrapping_add(((scnprintf(((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize), (((((((256 as i32)) as i64)).wrapping_sub(len))) as u64), ((b"bit %d: %d\n\0".as_ptr()) as *const u8), i, ((generic_test_bit(((i) as u64), (((((&raw mut (*(sde_crtc)).hwfence_features_mask)) as *mut u64)) as *const u64))) as i32))) as i64)); len = __nv; __nv };
        }
    }
    if ((count) <= (((len) as u64))) {
        return (0 as i64);
    }
    if (copy_to_user(((user_buff) as *mut core::ffi::c_void), (((((&raw mut (buf))) as *mut u8)) as *const core::ffi::c_void), ((len) as u64))) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    { let __lp = (ppos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(len); *__lp = __nv; __nv };
    return len;
}

// source line 8310
unsafe extern "C" fn _sde_crtc_misr_setup(mut file: *mut file, mut user_buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut buf: [u8; 257] = core::mem::zeroed::<[u8; 257]>();
    let mut frame_count: u32 = 0 as u32;
    let mut enable: u32 = 0 as u32;
    let mut buff_copy: u64 = 0 as u64;
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    if (((!(!(file).is_null()))) || ((!(!((*(file)).private_data).is_null())))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    sde_crtc = (((*(file)).private_data) as *mut sde_crtc);
    crtc = (((&raw mut (*(sde_crtc)).base)) as *mut drm_crtc);
    sde_kms = _sde_crtc_get_kms(crtc);
    if (!(!(sde_kms).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid sde_kms\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_misr_setup\0".as_ptr()) as *const u8), (8328 as i32)) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    buff_copy = { let mut __UNIQUE_ID_x__762: u64 = count;
let mut __UNIQUE_ID_y__763: u64 = (((256 as i32)) as u64);
(if ((__UNIQUE_ID_x__762) < (__UNIQUE_ID_y__763)) { __UNIQUE_ID_x__762 } else { __UNIQUE_ID_y__763 }) };
    if (copy_from_user((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), ((user_buf) as *const core::ffi::c_void), buff_copy)) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]buffer copy failed\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_misr_setup\0".as_ptr()) as *const u8), (8334 as i32)) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((buff_copy) as isize)) = (0 as u8);
    if ((sscanf((((((&raw mut (buf))) as *mut u8)) as *const u8), ((b"%u %u\0".as_ptr()) as *const u8), (((&raw mut (enable))) as *mut u32), (((&raw mut (frame_count))) as *mut u32))) != ((2 as i32))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if sde_kms_is_secure_session_inprogress(sde_kms) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"crtc:%d misr enable/disable not allowed\n\0".as_ptr()) as *const u8), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
            } else {
                (0 as i32);
            }
        }
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    (*(sde_crtc)).misr_enable_debugfs = (enable) != 0;
    (*(sde_crtc)).misr_frame_count = frame_count;
    (*(sde_crtc)).misr_reconfigure = ((1 as i32)) != 0;
    return ((count) as i64);
}

// source line 8356
unsafe extern "C" fn _sde_crtc_misr_read(mut file: *mut file, mut user_buff: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut m: *mut sde_crtc_mixer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_mixer);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut len: i64 = 0 as i64;
    let mut buf: [u8; 257] = core::mem::zeroed::<[u8; 257]>();
    let mut misr_value: u32 = 0 as u32;
    '__lbl_end: {
        '__lbl_buff_check: {
            i = (0 as i32);
            len = (0 as i64);
            buf = { let mut __init: [u8; 257] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
            if ((*(ppos))) != 0 {
                return (0 as i64);
            }
            if (((!(!(file).is_null()))) || ((!(!((*(file)).private_data).is_null())))) {
                return ((((22 as i32)).wrapping_neg()) as i64);
            }
            sde_crtc = (((*(file)).private_data) as *mut sde_crtc);
            crtc = (((&raw mut (*(sde_crtc)).base)) as *mut drm_crtc);
            sde_kms = _sde_crtc_get_kms(crtc);
            if (!(!(sde_kms).is_null())) {
                return ((((22 as i32)).wrapping_neg()) as i64);
            }
            rc = pm_runtime_resume_and_get((*((*(crtc)).dev)).dev);
            if ((rc) < ((0 as i32))) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to enable power resource %d\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_misr_read\0".as_ptr()) as *const u8), (8381 as i32), rc) };
                return ((rc) as i64);
            }
            sde_vm_lock(sde_kms);
            if (!(sde_vm_owns_hw(sde_kms))) {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"op not supported due to HW unavailability\n\0".as_ptr()) as *const u8));
                    } else {
                        (0 as i32);
                    }
                }
                rc = ((95 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            if sde_kms_is_secure_session_inprogress(sde_kms) {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"crtc:%d misr read not allowed\n\0".as_ptr()) as *const u8), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
                    } else {
                        (0 as i32);
                    }
                }
                rc = ((95 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            if (!((*(sde_crtc)).misr_enable_debugfs)) {
                { let __old = len; let __nv = __old.wrapping_add(((scnprintf(((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize), (((((((256 as i32)) as i64)).wrapping_sub(len))) as u64), ((b"disabled\n\0".as_ptr()) as *const u8))) as i64)); len = __nv; __nv };
                break '__lbl_buff_check;
            }
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
                    if !(((((i) as u32)) < ((*(sde_crtc)).num_mixers))) { break '__kf_loop_1; }
                    misr_value = (0 as u32);
                    m = (((((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))) as *mut sde_crtc_mixer);
                    if (((!(!((*(m)).hw_lm).is_null()))) || ((!((((*((*(m)).hw_lm)).ops).collect_misr).is_some())))) {
                        if (((!(!((*(m)).hw_lm).is_null()))) || ((!((*((*((*(m)).hw_lm)).cap)).dummy_mixer)))) {
                            { let __old = len; let __nv = __old.wrapping_add(((scnprintf(((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize), (((((((256 as i32)) as i64)).wrapping_sub(len))) as u64), ((b"invalid\n\0".as_ptr()) as *const u8))) as i64)); len = __nv; __nv };
                            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]crtc:%d invalid misr ops\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_misr_read\0".as_ptr()) as *const u8), (8411 as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
                        }
                        continue '__kf_loop_1;
                    }
                    rc = ((((*((*(m)).hw_lm)).ops).collect_misr).unwrap_unchecked())((*(m)).hw_lm, ((0 as i32)) != 0, (((&raw mut (misr_value))) as *mut u32));
                    if (rc) != 0 {
                        { let __old = len; let __nv = __old.wrapping_add(((scnprintf(((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize), (((((((256 as i32)) as i64)).wrapping_sub(len))) as u64), ((b"invalid\n\0".as_ptr()) as *const u8))) as i64)); len = __nv; __nv };
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]crtc:%d failed to collect misr %d\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_misr_read\0".as_ptr()) as *const u8), (8419 as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), rc) };
                        continue '__kf_loop_1;
                    } else {
                        { let __old = len; let __nv = __old.wrapping_add(((scnprintf(((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize), (((((((256 as i32)) as i64)).wrapping_sub(len))) as u64), ((b"lm idx:%d\n\0".as_ptr()) as *const u8), (((*((*(m)).hw_lm)).idx).wrapping_sub((((1 as i32)) as u32))))) as i64)); len = __nv; __nv };
                        { let __old = len; let __nv = __old.wrapping_add(((scnprintf(((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize), (((((((256 as i32)) as i64)).wrapping_sub(len))) as u64), ((b"0x%x\n\0".as_ptr()) as *const u8), misr_value)) as i64)); len = __nv; __nv };
                    }
                }
            }
        } // label: buff_check
        if ((count) <= (((len) as u64))) {
            len = (0 as i64);
            break '__lbl_end;
        }
        if (copy_to_user(((user_buff) as *mut core::ffi::c_void), (((((&raw mut (buf))) as *mut u8)) as *const core::ffi::c_void), ((len) as u64))) != 0 {
            len = ((((14 as i32)).wrapping_neg()) as i64);
            break '__lbl_end;
        }
        { let __lp = (ppos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(len); *__lp = __nv; __nv };
    } // label: end
    sde_vm_unlock(sde_kms);
    pm_runtime_put_sync((*((*(crtc)).dev)).dev);
    return len;
    0 as i64
}

// source line 8460
unsafe extern "C" fn sde_crtc_debugfs_state_show(mut s: *mut seq_file, mut v: *mut core::ffi::c_void) -> i32 {
    let mut crtc: *mut drm_crtc = (((*(s)).private) as *mut drm_crtc);
    let mut sde_crtc: *mut sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    let mut cstate: *mut sde_crtc_state = { {
}
((((((((*(crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    let mut i: i32 = 0 as i32;
    seq_printf(s, ((b"num_connectors: %d\n\0".as_ptr()) as *const u8), (*(cstate)).num_connectors);
    seq_printf(s, ((b"client type: %d\n\0".as_ptr()) as *const u8), sde_crtc_get_client_type(crtc));
    seq_printf(s, ((b"intf_mode: %d\n\0".as_ptr()) as *const u8), sde_crtc_get_intf_mode(crtc, (*(crtc)).state));
    seq_printf(s, ((b"core_clk_rate: %llu\n\0".as_ptr()) as *const u8), ((*(sde_crtc)).cur_perf).core_clk_rate);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            seq_printf(s, ((b"bw_ctl[%s]: %llu\n\0".as_ptr()) as *const u8), sde_power_handle_get_dbus_name(((i) as u32)), (*((((&raw mut ((*(sde_crtc)).cur_perf).bw_ctl)) as *mut u64)).wrapping_offset((i) as isize)));
            seq_printf(s, ((b"max_per_pipe_ib[%s]: %llu\n\0".as_ptr()) as *const u8), sde_power_handle_get_dbus_name(((i) as u32)), (*((((&raw mut ((*(sde_crtc)).cur_perf).max_per_pipe_ib)) as *mut u64)).wrapping_offset((i) as isize)));
        }
    }
    return (0 as i32);
}

// source line 96
unsafe extern "C" fn sde_crtc_debugfs_state_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    return single_open(file, Some(sde_crtc_debugfs_state_show), (*(inode)).i_private);
}

// source line 8487
unsafe extern "C" fn _sde_debugfs_fence_status_show(mut s: *mut seq_file, mut data: *mut core::ffi::c_void) -> i32 {
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut plane: *mut drm_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane);
    let mut conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut drm_obj: *mut drm_mode_object = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_mode_object);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut ctx: *mut sde_fence_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_fence_context);
    let mut conn_iter: drm_connector_list_iter = core::mem::zeroed::<drm_connector_list_iter>();
    let mut dev: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut pstate: *mut sde_plane_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_plane_state);
    let mut fence: *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    '__lbl_skip_input_fence: {
        if (((!(!(s).is_null()))) || ((!(!((*(s)).private).is_null())))) {
            return ((22 as i32)).wrapping_neg();
        }
        sde_crtc = (((*(s)).private) as *mut sde_crtc);
        crtc = (((&raw mut (*(sde_crtc)).base)) as *mut drm_crtc);
        dev = (*(crtc)).dev;
        cstate = { {
}
((((((((*(crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
        if (!((*(sde_crtc)).kickoff_in_progress)) {
            break '__lbl_skip_input_fence;
        }
        seq_puts(s, ((b"===Input fence===\n\0".as_ptr()) as *const u8));
        {
            plane = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).plane_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_plane) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_plane = { {
}
(((((((((*(plane)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_plane) }; plane = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(plane)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).plane_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if (!(((((*((*(crtc)).state)).plane_mask) & (drm_plane_mask(((plane) as *const drm_plane))))) != 0)) {
                } else {
                    pstate = { {
}
((((((((*(plane)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_plane_state) };
                    if (!(!(pstate).is_null())) {
                        continue '__kf_loop_1;
                    }
                    seq_printf(s, ((b"plane:%u stage:%d\n\0".as_ptr()) as *const u8), ((*(plane)).base).id, (*(pstate)).stage);
                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_debugfs_fence_status_show\0".as_ptr()) as *const u8), (8523 as i32), ((-1i128) as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((*(plane)).base).id, (*(pstate)).input_fence, (3235823343 as u32));
                    if !((*(pstate)).input_fence).is_null() {
                        rcu_read_lock();
                        fence = dma_fence_get_rcu((((*(pstate)).input_fence) as *mut dma_fence));
                        rcu_read_unlock();
                        if !(fence).is_null() {
                            sde_fence_list_dump(fence, (((&raw mut (s))) as *mut *mut seq_file));
                            dma_fence_put(fence);
                        }
                    }
                }
            }
        }
    } // label: skip_input_fence
    seq_puts(s, ((b"\n\0".as_ptr()) as *const u8));
    seq_puts(s, ((b"===Release fence===\n\0".as_ptr()) as *const u8));
    ctx = (*(sde_crtc)).output_fence;
    drm_obj = (((&raw mut (*(crtc)).base)) as *mut drm_mode_object);
    sde_debugfs_timeline_dump(ctx, drm_obj, (((&raw mut (s))) as *mut *mut seq_file));
    seq_puts(s, ((b"\n\0".as_ptr()) as *const u8));
    seq_puts(s, ((b"===Retire fence===\n\0".as_ptr()) as *const u8));
    drm_connector_list_iter_begin(dev, (((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
    '__kf_loop_2: while !({ let __v: *mut drm_connector = drm_connector_list_iter_next((((&raw mut (conn_iter))) as *mut drm_connector_list_iter)); conn = __v; __v }).is_null() {
        if ((((!((*(conn)).state).is_null()) && ((((*((*(conn)).state)).crtc) == (crtc))))) && ((((*(cstate)).num_connectors) < ((16 as i32))))) {
            c_conn = { {
}
(((((((conn) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
            ctx = (*(c_conn)).retire_fence;
            drm_obj = (((&raw mut (*(conn)).base)) as *mut drm_mode_object);
            sde_debugfs_timeline_dump(ctx, drm_obj, (((&raw mut (s))) as *mut *mut seq_file));
        }
    }
    drm_connector_list_iter_end((((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
    seq_puts(s, ((b"\n\0".as_ptr()) as *const u8));
    return (0 as i32);
    0 as i32
}

// source line 8565
unsafe extern "C" fn _sde_debugfs_fence_status(mut inode: *mut inode, mut file: *mut file) -> i32 {
    return single_open(file, Some(_sde_debugfs_fence_status_show), (*(inode)).i_private);
}

// source line 8571
unsafe extern "C" fn _sde_crtc_init_debugfs(mut crtc: *mut drm_crtc) -> i32 {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    static debugfs_status_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(_sde_debugfs_status_open);
__init.read = Some(seq_read);
__init.llseek = Some(seq_lseek);
__init.release = Some(single_release);
__init } };
    static debugfs_misr_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.read = Some(_sde_crtc_misr_read);
__init.write = Some(_sde_crtc_misr_setup);
__init } };
    static debugfs_fps_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(_sde_debugfs_fps_status);
__init.read = Some(seq_read);
__init } };
    static debugfs_fence_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(_sde_debugfs_fence_status);
__init.read = Some(seq_read);
__init } };
    static debugfs_hw_fence_features_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.read = Some(_sde_debugfs_hw_fence_features_mask_rd);
__init.write = Some(_sde_debugfs_hw_fence_features_mask_wr);
__init } };
    if (!(!(crtc).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    sde_kms = _sde_crtc_get_kms(crtc);
    if (!(!(sde_kms).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(sde_crtc)).debugfs_root = debugfs_create_dir((((((&raw mut (*(sde_crtc)).name)) as *mut u8)) as *const u8), (*((*((*(crtc)).dev)).primary)).debugfs_root);
    if (!(!((*(sde_crtc)).debugfs_root).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    debugfs_create_file_full(((b"status\0".as_ptr()) as *const u8), (((256 as i32)) as u16), (*(sde_crtc)).debugfs_root, ((sde_crtc) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (debugfs_status_fops))) as *const file_operations));
    debugfs_create_file_full(((b"state\0".as_ptr()) as *const u8), (((256 as i32)) as u16), (*(sde_crtc)).debugfs_root, (((((&raw mut (*(sde_crtc)).base)) as *mut drm_crtc)) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (sde_crtc_debugfs_state_fops))) as *const file_operations));
    debugfs_create_file_full(((b"misr_data\0".as_ptr()) as *const u8), (((384 as i32)) as u16), (*(sde_crtc)).debugfs_root, ((sde_crtc) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (debugfs_misr_fops))) as *const file_operations));
    debugfs_create_file_full(((b"fps\0".as_ptr()) as *const u8), (((256 as i32)) as u16), (*(sde_crtc)).debugfs_root, ((sde_crtc) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (debugfs_fps_fops))) as *const file_operations));
    debugfs_create_file_full(((b"fence_status\0".as_ptr()) as *const u8), (((256 as i32)) as u16), (*(sde_crtc)).debugfs_root, ((sde_crtc) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (debugfs_fence_fops))) as *const file_operations));
    if ((*((*(sde_kms)).catalog)).hw_fence_rev) != 0 {
        debugfs_create_file_full(((b"hwfence_features_mask\0".as_ptr()) as *const u8), (((384 as i32)) as u16), (*(sde_crtc)).debugfs_root, (((((&raw mut (*(sde_crtc)).base)) as *mut drm_crtc)) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (debugfs_hw_fence_features_fops))) as *const file_operations));
        debugfs_create_u32(((b"hwfence_out_fences_skip\0".as_ptr()) as *const u8), (((384 as i32)) as u16), (*(sde_crtc)).debugfs_root, (((&raw mut (*(sde_crtc)).hwfence_out_fences_skip)) as *mut u32));
    }
    return (0 as i32);
}

// source line 8640
unsafe extern "C" fn _sde_crtc_destroy_debugfs(mut crtc: *mut drm_crtc) {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    if (!(!(crtc).is_null())) {
        return;
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    debugfs_remove((*(sde_crtc)).debugfs_root);
}

// source line 8660
unsafe extern "C" fn vblank_ctrl_worker(mut work: *mut kthread_work) {
    let mut cur_work: *mut vblank_work = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut vblank_work) };
    let mut r#priv: *mut msm_drm_private = (*(cur_work)).r#priv;
    sde_crtc_vblank((*((((&raw mut (*(r#priv)).crtcs)) as *mut *mut drm_crtc)).wrapping_offset(((*(cur_work)).crtc_id) as isize)), (*(cur_work)).enable);
    kfree(((cur_work) as *const core::ffi::c_void));
}

// source line 8671
unsafe extern "C" fn vblank_ctrl_queue_work(mut r#priv: *mut msm_drm_private, mut crtc_id: i32, mut enable: bool) -> i32 {
    let mut cur_work: *mut vblank_work = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vblank_work);
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut worker: *mut kthread_worker = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kthread_worker);
    if (((!(!(r#priv).is_null()))) || (((((crtc_id) as u32)) >= ((*(r#priv)).num_crtcs)))) {
        return ((22 as i32)).wrapping_neg();
    }
    cur_work = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((56u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((56u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut vblank_work);
    if (!(!(cur_work).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    crtc = (*((((&raw mut (*(r#priv)).crtcs)) as *mut *mut drm_crtc)).wrapping_offset((crtc_id) as isize));
    {
        memset((((((&raw mut (*(cur_work)).work)) as *mut kthread_work)) as *mut core::ffi::c_void), (0 as i32), (40u64));
        INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(cur_work)).work)) as *mut kthread_work))).node)) as *mut list_head));
        (*((((&raw mut (*(cur_work)).work)) as *mut kthread_work))).func = Some(vblank_ctrl_worker);
    }
    (*(cur_work)).crtc_id = crtc_id;
    (*(cur_work)).enable = enable;
    (*(cur_work)).r#priv = r#priv;
    worker = (((&raw mut ((*((((&raw mut (*(r#priv)).event_thread)) as *mut msm_drm_thread)).wrapping_offset((crtc_id) as isize))).worker)) as *mut kthread_worker);
    kthread_queue_work(worker, (((&raw mut (*(cur_work)).work)) as *mut kthread_work));
    return (0 as i32);
}

// source line 8697
unsafe extern "C" fn sde_crtc_enable_vblank(mut crtc: *mut drm_crtc) -> i32 {
    let mut dev: *mut drm_device = (*(crtc)).dev;
    let mut pipe: u32 = (*(crtc)).index;
    let mut r#priv: *mut msm_drm_private = (((*(dev)).dev_private) as *mut msm_drm_private);
    let mut kms: *mut msm_kms = (*(r#priv)).kms;
    if (!(!(kms).is_null())) {
        return ((6 as i32)).wrapping_neg();
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"dev=%pK, crtc=%u\n\0".as_ptr()) as *const u8), dev, pipe);
    return vblank_ctrl_queue_work(r#priv, ((pipe) as i32), ((1 as i32)) != 0);
}

// source line 8711
unsafe extern "C" fn sde_crtc_disable_vblank(mut crtc: *mut drm_crtc) {
    let mut dev: *mut drm_device = (*(crtc)).dev;
    let mut pipe: u32 = (*(crtc)).index;
    let mut r#priv: *mut msm_drm_private = (((*(dev)).dev_private) as *mut msm_drm_private);
    let mut kms: *mut msm_kms = (*(r#priv)).kms;
    if (!(!(kms).is_null())) {
        return;
    }
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (((1 as i32)) as u32), ((b"dev=%pK, crtc=%u\n\0".as_ptr()) as *const u8), dev, pipe);
    vblank_ctrl_queue_work(r#priv, ((pipe) as i32), ((0 as i32)) != 0);
}

// source line 8725
unsafe extern "C" fn sde_crtc_late_register(mut crtc: *mut drm_crtc) -> i32 {
    return _sde_crtc_init_debugfs(crtc);
}

// source line 8730
unsafe extern "C" fn sde_crtc_early_unregister(mut crtc: *mut drm_crtc) {
    _sde_crtc_destroy_debugfs(crtc);
}

// source line 8776
unsafe extern "C" fn _sde_crtc_event_cb(mut work: *mut kthread_work) {
    let mut event: *mut sde_crtc_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_event);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut irq_flags: u64 = 0 as u64;
    if (!(!(work).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid work item\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_event_cb\0".as_ptr()) as *const u8), (8783 as i32)) };
        return;
    }
    event = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_event) };
    sde_crtc = (((*(event)).sde_crtc) as *mut sde_crtc);
    if (!(!(sde_crtc).is_null())) {
        return;
    }
    if ((*(event)).cb_func).is_some() {
        (((*(event)).cb_func).unwrap_unchecked())((((&raw mut (*(sde_crtc)).base)) as *mut drm_crtc), (*(event)).usr);
    }
    {
        {
            (1 as i32);
            irq_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(sde_crtc)).event_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    list_add_tail((((&raw mut (*(event)).list)) as *mut list_head), (((&raw mut (*(sde_crtc)).event_free_list)) as *mut list_head));
    spin_unlock_irqrestore((((&raw mut (*(sde_crtc)).event_lock)) as *mut spinlock), irq_flags);
}

// source line 8802
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_crtc_event_queue(mut crtc: *mut drm_crtc, mut func: Option<unsafe extern "C" fn(*mut drm_crtc, *mut core::ffi::c_void)>, mut usr: *mut core::ffi::c_void, mut color_processing_event: bool) -> i32 {
    let mut irq_flags: u64 = 0 as u64;
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut event: *mut sde_crtc_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_event);
    let mut crtc_id: u32 = 0 as u32;
    if (((((((!(!(crtc).is_null()))) || ((!(!((*(crtc)).dev).is_null()))))) || ((!(!((*((*(crtc)).dev)).dev_private).is_null()))))) || ((!((func).is_some())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid parameters\n\0".as_ptr()) as *const u8), ((b"sde_crtc_event_queue\0".as_ptr()) as *const u8), (8813 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    r#priv = (((*((*(crtc)).dev)).dev_private) as *mut msm_drm_private);
    crtc_id = drm_crtc_index(((crtc) as *const drm_crtc));
    {
        {
            (1 as i32);
            irq_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(sde_crtc)).event_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if (!((list_empty((((((&raw mut (*(sde_crtc)).event_free_list)) as *mut list_head)) as *const list_head))) != 0)) {
        event = { {
}
((((((((*((((&raw mut (*(sde_crtc)).event_free_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_event) };
        list_del_init((((&raw mut (*(event)).list)) as *mut list_head));
    }
    spin_unlock_irqrestore((((&raw mut (*(sde_crtc)).event_lock)) as *mut spinlock), irq_flags);
    if (!(!(event).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(event)).sde_crtc = ((sde_crtc) as *mut core::ffi::c_void);
    (*(event)).cb_func = func;
    (*(event)).usr = usr;
    {
        memset((((((&raw mut (*(event)).kt_work)) as *mut kthread_work)) as *mut core::ffi::c_void), (0 as i32), (40u64));
        INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(event)).kt_work)) as *mut kthread_work))).node)) as *mut list_head));
        (*((((&raw mut (*(event)).kt_work)) as *mut kthread_work))).func = Some(_sde_crtc_event_cb);
    }
    if color_processing_event {
        kthread_queue_work((((&raw mut (*(r#priv)).pp_event_worker)) as *mut kthread_worker), (((&raw mut (*(event)).kt_work)) as *mut kthread_work));
    } else {
        kthread_queue_work((((&raw mut ((*((((&raw mut (*(r#priv)).event_thread)) as *mut msm_drm_thread)).wrapping_offset((crtc_id) as isize))).worker)) as *mut kthread_worker), (((&raw mut (*(event)).kt_work)) as *mut kthread_work));
    }
    return (0 as i32);
}

// source line 8853
unsafe extern "C" fn _sde_crtc_init_events(mut sde_crtc: *mut sde_crtc) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    if (!(!(sde_crtc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid crtc\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_init_events\0".as_ptr()) as *const u8), (8858 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        spinlock_check((((&raw mut (*(sde_crtc)).event_lock)) as *mut spinlock));
        (*((((&raw mut (*(sde_crtc)).event_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    INIT_LIST_HEAD((((&raw mut (*(sde_crtc)).event_free_list)) as *mut list_head));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((i) < ((16 as i32)))) { break '__kf_loop_1; }
            list_add_tail((((&raw mut ((*((((&raw mut (*(sde_crtc)).event_cache)) as *mut sde_crtc_event)).wrapping_offset((i) as isize))).list)) as *mut list_head), (((&raw mut (*(sde_crtc)).event_free_list)) as *mut list_head));
        }
    }
    return rc;
}

// source line 8872
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_crtc_static_img_control(mut crtc: *mut drm_crtc, mut state: u32, mut is_vidmode: bool) {
    let mut plane: *mut drm_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    if (((!(!(crtc).is_null()))) || ((!(!((*(crtc)).dev).is_null())))) {
        return;
    }
    sde_kms = _sde_crtc_get_kms(crtc);
    if (((!(!(sde_kms).is_null()))) || ((!(!((*(sde_kms)).catalog).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params\n\0".as_ptr()) as *const u8), ((b"sde_crtc_static_img_control\0".as_ptr()) as *const u8), (8885 as i32)) };
        return;
    }
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(sde_kms)).catalog)).sde_sys_cache_type_map)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*((*(sde_kms)).catalog)).sde_sys_cache_type_map)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*((*(sde_kms)).catalog)).sde_sys_cache_type_map)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"DISP syscache not supported\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        return;
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    if (((*(sde_crtc)).cache_state) == (state)) {
        return;
    }
    match ((state) as i128) {
        2 => '__kf_sw_1: {
            if (((((*(sde_crtc)).cache_state) == ((0 as u32)))) && ((!(is_vidmode)))) {
                return;
            }
            kthread_cancel_delayed_work_sync((((&raw mut (*(sde_crtc)).static_cache_read_work)) as *mut kthread_delayed_work));
            sde_core_perf_llcc_stale_frame(crtc, (0 as u32));
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            if (((*(sde_crtc)).cache_state) != ((((2 as i32)) as u32))) {
                return;
            }
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            if (((*(sde_crtc)).cache_state) != ((((4 as i32)) as u32))) {
                return;
            }
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return;
        },
    }
    if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(sde_kms)).catalog)).sde_sys_cache_type_map)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).sde_sys_cache_type_map)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).sde_sys_cache_type_map)) as *mut u64)) as *const u64))) as i32) })) != 0) && ((!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((41 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((41 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) })) != 0)))) {
        if ((state) == ((((4 as i32)) as u32))) {
            (*(sde_crtc)).cache_type = (((if (((*(sde_crtc)).cache_type) == ((0 as u32))) { (1 as i32) } else { (0 as i32) })) as u32);
        }
    } else {
        (*(sde_crtc)).cache_type = (0 as u32);
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_crtc_static_img_control\0".as_ptr()) as *const u8), (8930 as i32), ((-1i128) as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), state, (*(sde_crtc)).cache_state, (*(sde_crtc)).cache_type, (3235823343 as u32));
    (*(sde_crtc)).cache_state = state;
    {
        plane = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).plane_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_plane) };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut drm_plane = { {
}
(((((((((*(plane)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_plane) }; plane = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(plane)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).plane_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            if (!(((((*((*(crtc)).state)).plane_mask) & (drm_plane_mask(((plane) as *const drm_plane))))) != 0)) {
            } else {
                sde_plane_static_img_control(plane, (*(sde_crtc)).cache_state, (*(sde_crtc)).cache_type);
            }
        }
    }
}

// source line 8940
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __sde_crtc_static_cache_read_work(mut work: *mut kthread_work) {
    let mut sde_crtc: *mut sde_crtc = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((7120 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    let mut crtc: *mut drm_crtc = (((&raw mut (*(sde_crtc)).base)) as *mut drm_crtc);
    let mut ctl: *mut sde_hw_ctl = ((*((((&raw mut (*(sde_crtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset(((0 as i32)) as isize))).hw_ctl;
    let mut enc: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut drm_enc: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut plane: *mut drm_plane = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane);
    let mut params: sde_encoder_kickoff_params = { let mut __init: sde_encoder_kickoff_params = core::mem::zeroed();
__init.affected_displays = (0 as u64);
__init };
    if (((*(sde_crtc)).cache_state) != ((((4 as i32)) as u32))) {
        return;
    }
    {
        enc = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_encoder = { {
}
(((((((((*(enc)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_encoder) }; enc = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(enc)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).encoder_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(((((*((*(crtc)).state)).encoder_mask) & (drm_encoder_mask(((enc) as *const drm_encoder))))) != 0)) {
            } else {
                drm_enc = enc;
                if sde_encoder_in_clone_mode(drm_enc) {
                    return;
                }
            }
        }
    }
    if (((((!(!(drm_enc).is_null()))) || ((!(!(ctl).is_null()))))) || ((!(((*(sde_crtc)).num_mixers) != 0)))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid object, drm_enc:%d, ctl:%d\n\0".as_ptr()) as *const u8), ((b"__sde_crtc_static_cache_read_work\0".as_ptr()) as *const u8), (8961 as i32), (((!(!(drm_enc).is_null()))) as i32), (((!(!(ctl).is_null()))) as i32)) };
        return;
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"__sde_crtc_static_cache_read_work\0".as_ptr()) as *const u8), (8965 as i32), ((-1i128) as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (4369 as i32), (3235823343 as u32));
    sde_crtc_static_img_control(crtc, (((5 as i32)) as u32), ((0 as i32)) != 0);
    if (((*(ctl)).ops).clear_pending_flush).is_some() {
        ((((*(ctl)).ops).clear_pending_flush).unwrap_unchecked())(ctl);
    }
    {
        plane = { {
}
((((((((*((((&raw mut ((*((*(crtc)).dev)).mode_config).plane_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_plane) };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut drm_plane = { {
}
(((((((((*(plane)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_plane) }; plane = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(plane)).head)) as *mut list_head)) as *const list_head), (((((&raw mut ((*((*(crtc)).dev)).mode_config).plane_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            if (!(((((*((*(crtc)).state)).plane_mask) & (drm_plane_mask(((plane) as *const drm_plane))))) != 0)) {
            } else {
                sde_plane_ctl_flush(plane, ctl, ((1 as i32)) != 0);
            }
        }
    }
    (params).affected_displays = ((_sde_crtc_get_displays_affected(crtc, (*(crtc)).state)) as u64);
    sde_encoder_prepare_for_kickoff(drm_enc, (((&raw mut (params))) as *mut sde_encoder_kickoff_params));
    sde_encoder_kickoff(drm_enc, ((0 as i32)) != 0);
    sde_encoder_wait_for_event(drm_enc, (((2 as i32)) as u32));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"__sde_crtc_static_cache_read_work\0".as_ptr()) as *const u8), (8982 as i32), ((-1i128) as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (8738 as i32), (3235823343 as u32));
}

// source line 8985
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_crtc_static_cache_read_kickoff(mut crtc: *mut drm_crtc) {
    let mut dev: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut disp_thread: *mut msm_drm_thread = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_thread);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut msecs_fps: u32 = (0 as u32);
    if (!(!(crtc).is_null())) {
        return;
    }
    dev = (*(crtc)).dev;
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    cstate = { {
}
((((((((*(crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    if (((((!(!(dev).is_null()))) || ((!(!((*(dev)).dev_private).is_null()))))) || ((!(!(sde_crtc).is_null())))) {
        return;
    }
    r#priv = (((*(dev)).dev_private) as *mut msm_drm_private);
    disp_thread = (((((((&raw mut (*(r#priv)).disp_thread)) as *mut msm_drm_thread)).wrapping_offset(((*(crtc)).index) as isize))) as *mut msm_drm_thread);
    if (((*(sde_crtc)).cache_state) != ((((4 as i32)) as u32))) {
        return;
    }
    msecs_fps = { let __a: u32 = (((((((1000 as i32)) as u32)).wrapping_add(sde_crtc_get_fps_mode(crtc)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = sde_crtc_get_fps_mode(crtc); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    kthread_queue_delayed_work((((&raw mut (*(disp_thread)).worker)) as *mut kthread_worker), (((&raw mut (*(sde_crtc)).static_cache_read_work)) as *mut kthread_delayed_work), msecs_to_jiffies(msecs_fps));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_crtc_static_cache_read_kickoff\0".as_ptr()) as *const u8), (9017 as i32), ((-1i128) as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(sde_crtc)).cache_state, msecs_fps, (3235823343 as u32));
}

// source line 9020
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_crtc_cancel_delayed_work(mut crtc: *mut drm_crtc) {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut cstate: *mut sde_crtc_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_state);
    let mut cache_status: bool = false;
    if (((!(!(crtc).is_null()))) || ((!(!((*(crtc)).state).is_null())))) {
        return;
    }
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    cstate = { {
}
((((((((*(crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    cache_status = kthread_cancel_delayed_work_sync((((&raw mut (*(sde_crtc)).static_cache_read_work)) as *mut kthread_delayed_work));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_crtc_cancel_delayed_work\0".as_ptr()) as *const u8), (9033 as i32), ((-1i128) as i32), (if !(crtc).is_null() { ((*(crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((cache_status) as i32), (3235823343 as u32));
}

// source line 9037
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_crtc_init(mut dev: *mut drm_device, mut plane: *mut drm_plane) -> *mut drm_crtc {
    let mut crtc: *mut drm_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut crtc_funcs: *const drm_crtc_funcs = (core::ptr::null_mut::<core::ffi::c_void>() as *const drm_crtc_funcs);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    r#priv = (((*(dev)).dev_private) as *mut msm_drm_private);
    kms = { {
}
((((((((*(r#priv)).kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
    sde_crtc = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((7400u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((7400u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_crtc);
    if (!(!(sde_crtc).is_null())) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut drm_crtc);
    }
    crtc = (((&raw mut (*(sde_crtc)).base)) as *mut drm_crtc);
    (*(crtc)).dev = dev;
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(sde_crtc)).crtc_lock)) as *mut mutex), ((b"&sde_crtc->crtc_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(sde_crtc)).crtc_cesta_client_lock)) as *mut mutex), ((b"&sde_crtc->crtc_cesta_client_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    {
        spinlock_check((((&raw mut (*(sde_crtc)).spin_lock)) as *mut spinlock));
        (*((((&raw mut (*(sde_crtc)).spin_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    {
        spinlock_check((((&raw mut (*(sde_crtc)).event_spin_lock)) as *mut spinlock));
        (*((((&raw mut (*(sde_crtc)).event_spin_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    {
        spinlock_check((((&raw mut (*(sde_crtc)).frame_data_lock)) as *mut spinlock));
        (*((((&raw mut (*(sde_crtc)).frame_data_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    atomic_set((((&raw mut (*(sde_crtc)).frame_pending)) as *mut atomic_t), (0 as i32));
    (*(sde_crtc)).enabled = ((0 as i32)) != 0;
    (*(sde_crtc)).kickoff_in_progress = ((0 as i32)) != 0;
    ((*(sde_crtc)).fps_info).fps_periodic_duration = (((1000000 as i32)) as u32);
    ((*(sde_crtc)).fps_info).time_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof((((1000 as i32)) as u64), (8u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof((((1000 as i32)) as u64), (8u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut i64);
    if (!(!(((*(sde_crtc)).fps_info).time_buf).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid buffer\n\0".as_ptr()) as *const u8), ((b"sde_crtc_init\0".as_ptr()) as *const u8), (9074 as i32)) };
    } else {
        memset(((((*(sde_crtc)).fps_info).time_buf) as *mut core::ffi::c_void), (0 as i32), (8u64));
    }
    INIT_LIST_HEAD((((&raw mut (*(sde_crtc)).frame_event_list)) as *mut list_head));
    INIT_LIST_HEAD((((&raw mut (*(sde_crtc)).user_event_list)) as *mut list_head));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((8 as u64)))) { break '__kf_loop_1; }
            INIT_LIST_HEAD((((&raw mut ((*((((&raw mut (*(sde_crtc)).frame_events)) as *mut sde_crtc_frame_event)).wrapping_offset((i) as isize))).list)) as *mut list_head));
            list_add((((&raw mut ((*((((&raw mut (*(sde_crtc)).frame_events)) as *mut sde_crtc_frame_event)).wrapping_offset((i) as isize))).list)) as *mut list_head), (((&raw mut (*(sde_crtc)).frame_event_list)) as *mut list_head));
            {
                memset((((((&raw mut ((*((((&raw mut (*(sde_crtc)).frame_events)) as *mut sde_crtc_frame_event)).wrapping_offset((i) as isize))).work)) as *mut kthread_work)) as *mut core::ffi::c_void), (0 as i32), (40u64));
                INIT_LIST_HEAD((((&raw mut (*((((&raw mut ((*((((&raw mut (*(sde_crtc)).frame_events)) as *mut sde_crtc_frame_event)).wrapping_offset((i) as isize))).work)) as *mut kthread_work))).node)) as *mut list_head));
                (*((((&raw mut ((*((((&raw mut (*(sde_crtc)).frame_events)) as *mut sde_crtc_frame_event)).wrapping_offset((i) as isize))).work)) as *mut kthread_work))).func = Some(sde_crtc_frame_event_work);
            }
        }
    }
    INIT_LIST_HEAD((((&raw mut (*(sde_crtc)).vblank_event_list)) as *mut list_head));
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((8 as u64)))) { break '__kf_loop_2; }
            INIT_LIST_HEAD((((&raw mut ((*((((&raw mut (*(sde_crtc)).vblank_events)) as *mut sde_crtc_vblank_event)).wrapping_offset((i) as isize))).list)) as *mut list_head));
            list_add((((&raw mut ((*((((&raw mut (*(sde_crtc)).vblank_events)) as *mut sde_crtc_vblank_event)).wrapping_offset((i) as isize))).list)) as *mut list_head), (((&raw mut (*(sde_crtc)).vblank_event_list)) as *mut list_head));
            {
                memset((((((&raw mut ((*((((&raw mut (*(sde_crtc)).vblank_events)) as *mut sde_crtc_vblank_event)).wrapping_offset((i) as isize))).work)) as *mut kthread_work)) as *mut core::ffi::c_void), (0 as i32), (40u64));
                INIT_LIST_HEAD((((&raw mut (*((((&raw mut ((*((((&raw mut (*(sde_crtc)).vblank_events)) as *mut sde_crtc_vblank_event)).wrapping_offset((i) as isize))).work)) as *mut kthread_work))).node)) as *mut list_head));
                (*((((&raw mut ((*((((&raw mut (*(sde_crtc)).vblank_events)) as *mut sde_crtc_vblank_event)).wrapping_offset((i) as isize))).work)) as *mut kthread_work))).func = Some(sde_crtc_vblank_notify_work);
            }
        }
    }
    crtc_funcs = (if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(kms)).catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((23 as i32)) as u64), (((((&raw mut (*((*(kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((23 as i32)) as u64), (((((&raw mut (*((*(kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 { (((&raw const (sde_crtc_funcs_v1))) as *const drm_crtc_funcs) } else { (((&raw const (sde_crtc_funcs))) as *const drm_crtc_funcs) });
    drm_crtc_init_with_planes(dev, crtc, plane, (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_plane), crtc_funcs, (core::ptr::null_mut::<core::ffi::c_void>() as *const u8));
    drm_crtc_helper_add(crtc, (((&raw const (sde_crtc_helper_funcs))) as *const drm_crtc_helper_funcs));
    if ((*((*(kms)).catalog)).hw_fence_rev) != 0 {
        set_bit((0 as i64), (((((&raw mut (*(sde_crtc)).hwfence_features_mask)) as *mut u64)) as *mut u64));
        set_bit((((1 as i32)) as i64), (((((&raw mut (*(sde_crtc)).hwfence_features_mask)) as *mut u64)) as *mut u64));
    }
    snprintf((((&raw mut (*(sde_crtc)).name)) as *mut u8), (((12 as i32)) as u64), ((b"crtc%u\0".as_ptr()) as *const u8), ((*(crtc)).base).id);
    rc = _sde_crtc_init_events(sde_crtc);
    if (rc) != 0 {
        drm_crtc_cleanup(crtc);
        kfree(((sde_crtc) as *const core::ffi::c_void));
        return ((__kforge_err_ptr((((rc) as i64)) as i64)) as *mut drm_crtc);
    }
    (*(sde_crtc)).output_fence = sde_fence_init((((((&raw mut (*(sde_crtc)).name)) as *mut u8)) as *const u8), ((*(crtc)).base).id);
    if __kforge_is_err((((*(sde_crtc)).output_fence) as *const core::ffi::c_void)) {
        rc = ((__kforge_ptr_err((((*(sde_crtc)).output_fence) as *const core::ffi::c_void))) as i32);
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to init fence, %d\n\0".as_ptr()) as *const u8), ((b"sde_crtc_init\0".as_ptr()) as *const u8), (9124 as i32), rc) };
        drm_crtc_cleanup(crtc);
        kfree(((sde_crtc) as *const core::ffi::c_void));
        return ((__kforge_err_ptr((((rc) as i64)) as i64)) as *mut drm_crtc);
    }
    msm_property_init((((&raw mut (*(sde_crtc)).property_info)) as *mut msm_property_info), (((&raw mut (*(crtc)).base)) as *mut drm_mode_object), dev, (((&raw mut (*(r#priv)).crtc_property)) as *mut *mut drm_property), (((&raw mut (*(sde_crtc)).property_data)) as *mut msm_property_data), (((30 as i32)) as u32), (((5 as i32)) as u32), (((6824u64)) as u32));
    sde_crtc_install_properties(crtc, (*(kms)).catalog);
    sde_cp_crtc_init(crtc);
    sde_cp_crtc_install_properties(crtc);
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((3 as i32)))) { break '__kf_loop_3; }
            (*((((&raw mut ((*(sde_crtc)).cur_perf).llcc_active)) as *mut bool)).wrapping_offset((i) as isize)) = ((0 as i32)) != 0;
            (*((((&raw mut ((*(sde_crtc)).new_perf).llcc_active)) as *mut bool)).wrapping_offset((i) as isize)) = ((0 as i32)) != 0;
        }
    }
    {
        {
            memset((((((&raw mut (*((((&raw mut (*(sde_crtc)).static_cache_read_work)) as *mut kthread_delayed_work))).work)) as *mut kthread_work)) as *mut core::ffi::c_void), (0 as i32), (40u64));
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (*(sde_crtc)).static_cache_read_work)) as *mut kthread_delayed_work))).work)) as *mut kthread_work))).node)) as *mut list_head));
            (*((((&raw mut (*((((&raw mut (*(sde_crtc)).static_cache_read_work)) as *mut kthread_delayed_work))).work)) as *mut kthread_work))).func = Some(__sde_crtc_static_cache_read_work);
        }
        timer_init_key((((&raw mut (*((((&raw mut (*(sde_crtc)).static_cache_read_work)) as *mut kthread_delayed_work))).timer)) as *mut timer_list), Some(kthread_delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"%s: successfully initialized crtc, hwfence_out:%d, hwfence_in:%d\n\0".as_ptr()) as *const u8), (((&raw mut (*(sde_crtc)).name)) as *mut u8), (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_crtc)).hwfence_features_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((0 as u64), (((((&raw mut (*(sde_crtc)).hwfence_features_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((0 as u64), (((((&raw mut (*(sde_crtc)).hwfence_features_mask)) as *mut u64)) as *const u64))) as i32) }), (if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(sde_crtc)).hwfence_features_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(sde_crtc)).hwfence_features_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(sde_crtc)).hwfence_features_mask)) as *mut u64)) as *const u64))) as i32) }));
        } else {
            (0 as i32);
        }
    }
    return crtc;
}

// source line 9157
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_crtc_post_init(mut dev: *mut drm_device, mut crtc: *mut drm_crtc) -> i32 {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut rc: i32 = 0 as i32;
    '__lbl_end: {
        rc = (0 as i32);
        if (((((((!(!(dev).is_null()))) || ((!(!((*(dev)).primary).is_null()))))) || ((!(!((*((*(dev)).primary)).kdev).is_null()))))) || ((!(!(crtc).is_null())))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid input param(s)\n\0".as_ptr()) as *const u8), ((b"sde_crtc_post_init\0".as_ptr()) as *const u8), (9163 as i32)) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
        (*(sde_crtc)).sysfs_dev = device_create_with_groups((*((*((*(dev)).primary)).kdev)).class, (*((*(dev)).primary)).kdev, (0 as u32), ((crtc) as *mut core::ffi::c_void), (((&raw mut (sde_crtc_attr_groups))) as *mut *const attribute_group), ((b"card%d-sde-crtc-%d\0".as_ptr()) as *const u8), (*((*(dev)).primary)).index, (*(crtc)).index);
        if IS_ERR_OR_NULL((((*(sde_crtc)).sysfs_dev) as *const core::ffi::c_void)) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]crtc:%d sysfs create failed rc:%ld\n\0".as_ptr()) as *const u8), ((b"sde_crtc_post_init\0".as_ptr()) as *const u8), (9174 as i32), (*(crtc)).index, __kforge_ptr_err((((*(sde_crtc)).sysfs_dev) as *const core::ffi::c_void))) };
            if (!(!((*(sde_crtc)).sysfs_dev).is_null())) {
                rc = ((22 as i32)).wrapping_neg();
            } else {
                rc = ((__kforge_ptr_err((((*(sde_crtc)).sysfs_dev) as *const core::ffi::c_void))) as i32);
            }
            break '__lbl_end;
        }
        (*(sde_crtc)).vsync_event_sf = sysfs_get_dirent(((*((*(sde_crtc)).sysfs_dev)).kobj).sd, ((b"vsync_event\0".as_ptr()) as *const u8));
        if (!(!((*(sde_crtc)).vsync_event_sf).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]crtc:%d vsync_event sysfs create failed\n\0".as_ptr()) as *const u8), ((b"sde_crtc_post_init\0".as_ptr()) as *const u8), (9186 as i32), ((*(crtc)).base).id) };
        }
        (*(sde_crtc)).retire_frame_event_sf = sysfs_get_dirent(((*((*(sde_crtc)).sysfs_dev)).kobj).sd, ((b"retire_frame_event\0".as_ptr()) as *const u8));
        if (!(!((*(sde_crtc)).retire_frame_event_sf).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]crtc:%d retire frame event sysfs create failed\n\0".as_ptr()) as *const u8), ((b"sde_crtc_post_init\0".as_ptr()) as *const u8), (9192 as i32), ((*(crtc)).base).id) };
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 9197
unsafe extern "C" fn _sde_crtc_event_enable(mut kms: *mut sde_kms, mut crtc_drm: *mut drm_crtc, mut event: u32) -> i32 {
    let mut crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut node: *mut sde_crtc_irq_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_irq_info);
    let mut flags: u64 = 0 as u64;
    let mut found: bool = ((0 as i32)) != 0;
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = (0 as i32);
    let mut add_event: bool = ((0 as i32)) != 0;
    crtc = { {
}
(((((((crtc_drm) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(crtc)).spin_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    {
        node = { {
}
((((((((*((((&raw mut (*(crtc)).user_event_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_irq_info) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut sde_crtc_irq_info = { {
}
(((((((((*(node)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_irq_info) }; node = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(node)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(crtc)).user_event_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(node)).event) == (event)) {
                found = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    spin_unlock_irqrestore((((&raw mut (*(crtc)).spin_lock)) as *mut spinlock), flags);
    if found {
        return (0 as i32);
    }
    node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_irq_info);
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((16 as u64)))) { break '__kf_loop_2; }
            if ((((((*((((&raw mut (custom_events))) as *mut sde_crtc_custom_events)).wrapping_offset((i) as isize))).event) == (event))) && ((((*((((&raw mut (custom_events))) as *mut sde_crtc_custom_events)).wrapping_offset((i) as isize))).func).is_some())) {
                node = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((72u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((72u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_crtc_irq_info);
                if (!(!(node).is_null())) {
                    return ((12 as i32)).wrapping_neg();
                }
                INIT_LIST_HEAD((((&raw mut (*(node)).list)) as *mut list_head));
                INIT_LIST_HEAD((((&raw mut ((*(node)).irq).list)) as *mut list_head));
                (*(node)).func = ((*((((&raw mut (custom_events))) as *mut sde_crtc_custom_events)).wrapping_offset((i) as isize))).func;
                (*(node)).event = event;
                (*(node)).state = (0 as u32);
                {
                    spinlock_check((((&raw mut (*(node)).state_lock)) as *mut spinlock));
                    (*((((&raw mut (*(node)).state_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
                }
                break '__kf_loop_2;
            }
        }
    }
    if (!(!(node).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]unsupported event %x\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_event_enable\0".as_ptr()) as *const u8), (9239 as i32), event) };
        return ((22 as i32)).wrapping_neg();
    }
    ret = (0 as i32);
    if (*(crtc_drm)).enabled {
        ret = pm_runtime_resume_and_get((*((*(crtc_drm)).dev)).dev);
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to enable power resource %d\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_event_enable\0".as_ptr()) as *const u8), (9247 as i32), ret) };
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_crtc_event_enable\0".as_ptr()) as *const u8), (9248 as i32), ((-1i128) as i32), ret, (60333 as i32), (3235823343 as u32));
            kfree(((node) as *const core::ffi::c_void));
            return ret;
        }
        INIT_LIST_HEAD((((&raw mut ((*(node)).irq).list)) as *mut list_head));
        mutex_lock((((&raw mut (*(crtc)).crtc_lock)) as *mut mutex));
        ret = (((*(node)).func).unwrap_unchecked())(crtc_drm, ((1 as i32)) != 0, (((&raw mut (*(node)).irq)) as *mut sde_irq_callback));
        if (!((ret) != 0)) {
            {
                {
                    (1 as i32);
                    flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(crtc)).spin_lock)) as *mut spinlock)));
                }
                {
                }
                {
                }
            }
            list_add_tail((((&raw mut (*(node)).list)) as *mut list_head), (((&raw mut (*(crtc)).user_event_list)) as *mut list_head));
            add_event = ((1 as i32)) != 0;
            spin_unlock_irqrestore((((&raw mut (*(crtc)).spin_lock)) as *mut spinlock), flags);
        }
        mutex_unlock((((&raw mut (*(crtc)).crtc_lock)) as *mut mutex));
        pm_runtime_put_sync((*((*(crtc_drm)).dev)).dev);
    }
    if add_event {
        return (0 as i32);
    }
    if (!((ret) != 0)) {
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(crtc)).spin_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        list_add_tail((((&raw mut (*(node)).list)) as *mut list_head), (((&raw mut (*(crtc)).user_event_list)) as *mut list_head));
        spin_unlock_irqrestore((((&raw mut (*(crtc)).spin_lock)) as *mut spinlock), flags);
    } else {
        kfree(((node) as *const core::ffi::c_void));
    }
    return ret;
}

// source line 9282
unsafe extern "C" fn _sde_crtc_event_disable(mut kms: *mut sde_kms, mut crtc_drm: *mut drm_crtc, mut event: u32) -> i32 {
    let mut crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut node: *mut sde_crtc_irq_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc_irq_info);
    let mut flags: u64 = 0 as u64;
    let mut found: bool = ((0 as i32)) != 0;
    let mut ret: i32 = 0 as i32;
    crtc = { {
}
(((((((crtc_drm) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(crtc)).spin_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    {
        node = { {
}
((((((((*((((&raw mut (*(crtc)).user_event_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_irq_info) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut sde_crtc_irq_info = { {
}
(((((((((*(node)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((48 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_irq_info) }; node = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(node)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(crtc)).user_event_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(node)).event) == (event)) {
                list_del_init((((&raw mut (*(node)).list)) as *mut list_head));
                found = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    spin_unlock_irqrestore((((&raw mut (*(crtc)).spin_lock)) as *mut spinlock), flags);
    if (!(found)) {
        return (0 as i32);
    }
    if (!((*(crtc_drm)).enabled)) {
        kfree(((node) as *const core::ffi::c_void));
        return (0 as i32);
    }
    ret = pm_runtime_resume_and_get((*((*(crtc_drm)).dev)).dev);
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to enable power resource %d\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_event_disable\0".as_ptr()) as *const u8), (9316 as i32), ret) };
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_crtc_event_disable\0".as_ptr()) as *const u8), (9317 as i32), ((-1i128) as i32), ret, (60333 as i32), (3235823343 as u32));
        kfree(((node) as *const core::ffi::c_void));
        return ret;
    }
    ret = (((*(node)).func).unwrap_unchecked())(crtc_drm, ((0 as i32)) != 0, (((&raw mut (*(node)).irq)) as *mut sde_irq_callback));
    if (ret) != 0 {
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(crtc)).spin_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        list_add_tail((((&raw mut (*(node)).list)) as *mut list_head), (((&raw mut (*(crtc)).user_event_list)) as *mut list_head));
        spin_unlock_irqrestore((((&raw mut (*(crtc)).spin_lock)) as *mut spinlock), flags);
    } else {
        kfree(((node) as *const core::ffi::c_void));
    }
    pm_runtime_put_sync((*((*(crtc_drm)).dev)).dev);
    return ret;
}

// source line 9335
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_crtc_register_custom_event(mut kms: *mut sde_kms, mut crtc_drm: *mut drm_crtc, mut event: u32, mut en: bool) -> i32 {
    let mut crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut ret: i32 = 0 as i32;
    crtc = { {
}
(((((((crtc_drm) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    if (((((!(!(crtc).is_null()))) || ((!(!(kms).is_null()))))) || ((!(!((*(kms)).dev).is_null())))) {
        __drm_err(((b"invalid sde_crtc %pK kms %pK dev %pK\n\0".as_ptr()) as *const u8), crtc, kms, (if !(kms).is_null() { (*(kms)).dev } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device) }));
        return ((22 as i32)).wrapping_neg();
    }
    if en {
        ret = _sde_crtc_event_enable(kms, crtc_drm, event);
    } else {
        ret = _sde_crtc_event_disable(kms, crtc_drm, event);
    }
    return ret;
}

// source line 9356
unsafe extern "C" fn sde_crtc_power_interrupt_handler(mut crtc_drm: *mut drm_crtc, mut en: bool, mut irq: *mut sde_irq_callback) -> i32 {
    return (0 as i32);
}

// source line 9362
unsafe extern "C" fn sde_crtc_pm_event_handler(mut crtc: *mut drm_crtc, mut en: bool, mut noirq: *mut sde_irq_callback) -> i32 {
    return (0 as i32);
}

// source line 9372
unsafe extern "C" fn sde_crtc_idle_interrupt_handler(mut crtc_drm: *mut drm_crtc, mut en: bool, mut irq: *mut sde_irq_callback) -> i32 {
    return (0 as i32);
}

// source line 9378
unsafe extern "C" fn sde_crtc_mmrm_interrupt_handler(mut crtc_drm: *mut drm_crtc, mut en: bool, mut irq: *mut sde_irq_callback) -> i32 {
    return (0 as i32);
}

// source line 9384
unsafe extern "C" fn sde_crtc_opr_event_handler(mut crtc_drm: *mut drm_crtc, mut en: bool, mut irq: *mut sde_irq_callback) -> i32 {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    sde_crtc = { {
}
(((((((crtc_drm) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    if (!(!(sde_crtc).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(sde_crtc)).opr_event_notify_enabled = en;
    return (0 as i32);
}

// source line 9397
unsafe extern "C" fn sde_crtc_framedone_event_handler(mut crtc_drm: *mut drm_crtc, mut en: bool, mut irq: *mut sde_irq_callback) -> i32 {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    sde_crtc = { {
}
(((((((crtc_drm) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    if (!(!(sde_crtc).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(sde_crtc)).framedone_event_notify_enabled = en;
    return (0 as i32);
}

// source line 9410
unsafe extern "C" fn sde_crtc_mdnie_art_event_handler(mut crtc_drm: *mut drm_crtc, mut en: bool, mut irq: *mut sde_irq_callback) -> i32 {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    sde_crtc = { {
}
(((((((crtc_drm) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    if (!(!(sde_crtc).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(sde_crtc)).mdnie_art_event_notify_enabled = en;
    return (0 as i32);
}

// source line 9423
unsafe extern "C" fn sde_crtc_copr_status_event_handler(mut crtc_drm: *mut drm_crtc, mut en: bool, mut irq: *mut sde_irq_callback) -> i32 {
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    sde_crtc = { {
}
(((((((crtc_drm) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    if (!(!(sde_crtc).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(sde_crtc)).copr_status_event_notify_enabled = en;
    return (0 as i32);
}

// source line 9436
unsafe extern "C" fn sde_crtc_vm_release_handler(mut crtc_drm: *mut drm_crtc, mut en: bool, mut irq: *mut sde_irq_callback) -> i32 {
    return (0 as i32);
}

// source line 9442
unsafe extern "C" fn sde_crtc_vm_reclaim_handler(mut crtc_drm: *mut drm_crtc, mut en: bool, mut irq: *mut sde_irq_callback) -> i32 {
    return (0 as i32);
}

// source line 9448
unsafe extern "C" fn sde_crtc_frame_data_interrupt_handler(mut crtc_drm: *mut drm_crtc, mut en: bool, mut irq: *mut sde_irq_callback) -> i32 {
    return (0 as i32);
}

// source line 9459
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_crtc_update_cont_splash_settings(mut crtc: *mut drm_crtc) {
    let mut kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut sde_crtc: *mut sde_crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_crtc);
    let mut rate: u64 = 0 as u64;
    if (((((((!(!(crtc).is_null()))) || ((!(!((*(crtc)).state).is_null()))))) || ((!(!((*(crtc)).dev).is_null()))))) || ((!(!((*((*(crtc)).dev)).dev_private).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid crtc\n\0".as_ptr()) as *const u8), ((b"sde_crtc_update_cont_splash_settings\0".as_ptr()) as *const u8), (9467 as i32)) };
        return;
    }
    r#priv = (((*((*(crtc)).dev)).dev_private) as *mut msm_drm_private);
    kms = { {
}
((((((((*(r#priv)).kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
    if (((!(!(kms).is_null()))) || ((!(!((*(kms)).catalog).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid parameters\n\0".as_ptr()) as *const u8), ((b"sde_crtc_update_cont_splash_settings\0".as_ptr()) as *const u8), (9474 as i32)) };
        return;
    }
    _sde_crtc_setup_mixers(crtc);
    sde_cp_crtc_refresh_status_properties(crtc);
    (*(crtc)).enabled = ((1 as i32)) != 0;
    sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    rate = sde_power_clk_get_rate((((&raw mut (*(r#priv)).phandle)) as *mut sde_power_handle), ((*(kms)).perf).clk_name);
    ((*(sde_crtc)).cur_perf).core_clk_rate = (if ((rate) > ((0 as u64))) { rate } else { ((*(kms)).perf).max_core_clk_rate });
    ((*(sde_crtc)).cur_perf).core_clk_rate = ((*(kms)).perf).max_core_clk_rate;
}

// source line 9490
unsafe extern "C" fn sde_crtc_install_noise_layer_properties(mut sde_crtc: *mut sde_crtc, mut catalog: *mut sde_mdss_cfg, mut info: *mut sde_kms_info) {
    let mut lm: *mut sde_lm_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_lm_cfg);
    let mut feature_name: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
    let mut version: u32 = 0 as u32;
    if (!(((*(catalog)).mixer_count) != 0)) {
        return;
    }
    lm = (((((((&raw mut (*(catalog)).mixer)) as *mut sde_lm_cfg)).wrapping_offset(((0 as i32)) as isize))) as *mut sde_lm_cfg);
    if (!(((((*(lm)).features) & ((1024 as u64)))) != 0)) {
        return;
    }
    version = ((((*((*(lm)).sblk)).nlayer).version) >> (((16 as i32)) as u32));
    snprintf((((&raw mut (feature_name))) as *mut u8), (256 as u64), ((b"%s%d\0".as_ptr()) as *const u8), ((b"noise_layer_v\0".as_ptr()) as *mut u8), version);
    match ((version) as i128) {
        1 => '__kf_sw_1: {
            sde_kms_info_add_keyint(info, ((b"has_noise_layer\0".as_ptr()) as *const u8), (((1 as i32)) as i64));
            msm_property_install_volatile_range((((&raw mut (*(sde_crtc)).property_info)) as *mut msm_property_info), (((((&raw mut (feature_name))) as *mut u8)) as *const u8), (0 as i32), (0 as u64), (((!((0 as i32)))) as u64), (0 as u64), (((25 as i32)) as u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]unsupported noise layer version %d\n\0".as_ptr()) as *const u8), ((b"sde_crtc_install_noise_layer_properties\0".as_ptr()) as *const u8), (9514 as i32), version) };
            break '__kf_sw_1;
        },
    }
}

// source line 9519
unsafe extern "C" fn _sde_crtc_set_noise_layer(mut sde_crtc: *mut sde_crtc, mut cstate: *mut sde_crtc_state, mut usr_ptr: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut alpha_attn_max: i32 = (255 as i32);
    if (((!(!(sde_crtc).is_null()))) || ((!(!(cstate).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid sde_crtc/state\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_set_noise_layer\0".as_ptr()) as *const u8), (9528 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"crtc %s\n\0".as_ptr()) as *const u8), (((&raw mut (*(sde_crtc)).name)) as *mut u8));
        } else {
            (0 as i32);
        }
    }
    if (!(!(usr_ptr).is_null())) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"noise layer removed\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        (*(cstate)).noise_layer_en = ((0 as i32)) != 0;
        set_bit((((2 as i32)) as i64), (((((&raw mut (*(cstate)).dirty)) as *mut u64)) as *mut u64));
        return (0 as i32);
    }
    ret = ((copy_from_user((((((&raw mut (*(cstate)).layer_cfg)) as *mut drm_msm_noise_layer_cfg)) as *mut core::ffi::c_void), ((usr_ptr) as *const core::ffi::c_void), (32u64))) as i32);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to copy noise layer %d\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_set_noise_layer\0".as_ptr()) as *const u8), (9543 as i32), ret) };
        return ((14 as i32)).wrapping_neg();
    }
    kms = _sde_crtc_get_kms((((&raw mut (*(sde_crtc)).base)) as *mut drm_crtc));
    if (((!(!(kms).is_null()))) || ((!(!((*(kms)).catalog).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Invalid kms\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_set_noise_layer\0".as_ptr()) as *const u8), (9548 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(kms)).catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((45 as i32)) as u64), (((((&raw mut (*((*(kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((45 as i32)) as u64), (((((&raw mut (*((*(kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        alpha_attn_max = (65535 as i32);
    }
    if ((((((((((((((((*(cstate)).layer_cfg).zposn) != (((((*(cstate)).layer_cfg).zposattn).wrapping_sub((((1 as i32)) as u32)))))) || (((((*(cstate)).layer_cfg).zposattn) >= ((((12 as i32)) as u32)))))) || ((!((((*(cstate)).layer_cfg).attn_factor) != 0))))) || (((((*(cstate)).layer_cfg).attn_factor) > (((alpha_attn_max) as u32)))))) || (((((*(cstate)).layer_cfg).strength) > ((((6 as i32)) as u32)))))) || ((!((((*(cstate)).layer_cfg).alpha_noise) != 0))))) || (((((*(cstate)).layer_cfg).alpha_noise) > (((alpha_attn_max) as u32))))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid param zposn %d zposattn %d attn_factor %d \t\t\t   strength %d alpha noise %d\n\0".as_ptr()) as *const u8), ((b"_sde_crtc_set_noise_layer\0".as_ptr()) as *const u8), (9566 as i32), ((*(cstate)).layer_cfg).zposn, ((*(cstate)).layer_cfg).zposattn, ((*(cstate)).layer_cfg).attn_factor, ((*(cstate)).layer_cfg).strength, ((*(cstate)).layer_cfg).alpha_noise) };
        return ((22 as i32)).wrapping_neg();
    }
    (*(cstate)).noise_layer_en = ((1 as i32)) != 0;
    set_bit((((2 as i32)) as i64), (((((&raw mut (*(cstate)).dirty)) as *mut u64)) as *mut u64));
    return (0 as i32);
}

// source line 9574
unsafe extern "C" fn sde_cp_crtc_apply_noise(mut crtc: *mut drm_crtc, mut state: *mut drm_crtc_state) {
    let mut scrtc: *mut sde_crtc = { {
}
(((((((crtc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc) };
    let mut cstate: *mut sde_crtc_state = { {
}
((((((((*(crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    let mut lm: *mut sde_hw_mixer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_mixer);
    let mut i: i32 = 0 as i32;
    let mut cfg: sde_hw_noise_layer_cfg = core::mem::zeroed::<sde_hw_noise_layer_cfg>();
    let mut kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(cstate)).dirty)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(cstate)).dirty)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(cstate)).dirty)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        return;
    }
    kms = _sde_crtc_get_kms(crtc);
    if (((!(!(kms).is_null()))) || ((!(!((*(kms)).catalog).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Invalid kms\n\0".as_ptr()) as *const u8), ((b"sde_cp_crtc_apply_noise\0".as_ptr()) as *const u8), (9589 as i32)) };
        return;
    }
    (cfg).flags = ((*(cstate)).layer_cfg).flags;
    (cfg).alpha_noise = ((*(cstate)).layer_cfg).alpha_noise;
    (cfg).attn_factor = ((*(cstate)).layer_cfg).attn_factor;
    (cfg).strength = ((*(cstate)).layer_cfg).strength;
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(kms)).catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((13 as i32)) as u64), (((((&raw mut (*((*(kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((13 as i32)) as u64), (((((&raw mut (*((*(kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        (cfg).noise_blend_stage = ((((*(cstate)).layer_cfg).zposn).wrapping_add((((1 as i32)) as u32)));
        (cfg).attn_blend_stage = ((((*(cstate)).layer_cfg).zposattn).wrapping_add((((1 as i32)) as u32)));
    } else {
        (cfg).noise_blend_stage = ((*(cstate)).layer_cfg).zposn;
        (cfg).attn_blend_stage = ((*(cstate)).layer_cfg).zposattn;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(scrtc)).num_mixers))) { break '__kf_loop_1; }
            lm = ((*((((&raw mut (*(scrtc)).mixers)) as *mut sde_crtc_mixer)).wrapping_offset((i) as isize))).hw_lm;
            if (!((((*(lm)).ops).setup_noise_layer).is_some())) {
                break '__kf_loop_1;
            }
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw const (*((*(lm)).cap)).features)) as *const u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((13 as i32)) as u64), (((((&raw const (*((*(lm)).cap)).features)) as *const u64)) as *const u64))) as i32) } else { ((generic_test_bit((((13 as i32)) as u64), (((((&raw const (*((*(lm)).cap)).features)) as *const u64)) as *const u64))) as i32) })) != 0 {
                (cfg).alpha_noise = ((((*(cstate)).layer_cfg).alpha_noise) >> (((6 as i32)) as u32));
                (cfg).attn_factor = ((((*(cstate)).layer_cfg).attn_factor) >> (((6 as i32)) as u32));
            }
            if (!((*(cstate)).noise_layer_en)) {
                ((((*(lm)).ops).setup_noise_layer).unwrap_unchecked())(lm, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_noise_layer_cfg));
            } else {
                ((((*(lm)).ops).setup_noise_layer).unwrap_unchecked())(lm, (((&raw mut (cfg))) as *mut sde_hw_noise_layer_cfg));
            }
        }
    }
    if (!((*(cstate)).noise_layer_en)) {
        clear_bit((((2 as i32)) as i64), (((((&raw mut (*(cstate)).dirty)) as *mut u64)) as *mut u64));
    }
}

// source line 9624
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_crtc_disable_cp_features(mut crtc: *mut drm_crtc) {
    sde_cp_disable_features(crtc);
}

// source line 9629
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _sde_crtc_vm_release_notify(mut crtc: *mut drm_crtc) {
    let mut val: u32 = (((1 as i32)) as u32);
    sde_crtc_event_notify(crtc, (2147483662 as u32), (((((&raw mut (val))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
}

// source line 9636
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _sde_crtc_vm_reclaim_notify(mut crtc: *mut drm_crtc) {
    let mut val: u32 = (((1 as i32)) as u32);
    sde_crtc_event_notify(crtc, (2147483668 as u32), (((((&raw mut (val))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32));
}

// source line 9643
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_crtc_calc_vpadding_param(mut state: *mut drm_crtc_state, mut crtc_y: u32, mut crtc_h: u32, mut padding_y: *mut u32, mut padding_start: *mut u32, mut padding_height: *mut u32) -> i32 {
    let mut kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut cstate: *mut sde_crtc_state = { {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) };
    let mut y_remain: u32 = 0 as u32;
    let mut y_start: u32 = 0 as u32;
    let mut y_end: u32 = 0 as u32;
    let mut m: u32 = 0 as u32;
    let mut n: u32 = 0 as u32;
    kms = _sde_crtc_get_kms((*(state)).crtc);
    if (((!(!(kms).is_null()))) || ((!(!((*(kms)).catalog).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid kms or catalog\n\0".as_ptr()) as *const u8), ((b"sde_crtc_calc_vpadding_param\0".as_ptr()) as *const u8), (9653 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (!((*((*(kms)).catalog)).has_line_insertion)) {
        return (0 as i32);
    }
    if (!((((*(cstate)).line_insertion).padding_active) != 0)) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]zero padding active value\n\0".as_ptr()) as *const u8), ((b"sde_crtc_calc_vpadding_param\0".as_ptr()) as *const u8), (9661 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    m = ((*(cstate)).line_insertion).padding_active;
    n = ((m).wrapping_add(((*(cstate)).line_insertion).padding_dummy));
    y_remain = { let __a: u32 = crtc_y; let __b: u32 = m; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
    y_start = ((y_remain).wrapping_add((({ let __a: u32 = crtc_y; let __b: u32 = m; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(n))));
    y_end = (((({ let __a: u32 = ((((crtc_y).wrapping_add(crtc_h))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = m; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(n))).wrapping_add({ let __a: u32 = ((((crtc_y).wrapping_add(crtc_h))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = m; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }));
    (*(padding_y)) = y_start;
    (*(padding_start)) = ((m).wrapping_sub(y_remain));
    (*(padding_height)) = ((((y_end).wrapping_sub(y_start))).wrapping_add((((1 as i32)) as u32)));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_crtc_calc_vpadding_param\0".as_ptr()) as *const u8), (9680 as i32), ((-1i128) as i32), (if !(((*(cstate)).base).crtc).is_null() { ((*(((*(cstate)).base).crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), y_remain, y_start, y_end, (*(padding_y)), (*(padding_start)), (*(padding_height)), (3235823343 as u32));
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"crtc:%d padding_y:%d padding_start:%d padding_height:%d\n\0".as_ptr()) as *const u8), (if !(((*(cstate)).base).crtc).is_null() { ((*(((*(cstate)).base).crtc)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(padding_y)), (*(padding_start)), (*(padding_height)));
        } else {
            (0 as i32);
        }
    }
    return (0 as i32);
}

