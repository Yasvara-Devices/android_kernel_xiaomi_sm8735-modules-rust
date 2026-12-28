// ===========================================================================
// LAYER 1: Module Core Logic — sde_connector
// Source: qcom/opensource/display-drivers/msm/sde/sde_connector.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_drm_c0_t48_trace_tracing_mark_write"]
    fn trace_tracing_mark_write(trace_type: u8, task: *const task_struct, name: *const u8, value: i32);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static e_topology_name: [drm_prop_enum_list; 17] = unsafe { { let mut __init: [drm_prop_enum_list; 17] = core::mem::zeroed();
__init[0].r#type = (0 as i32);
__init[0].name = ((b"sde_none\0".as_ptr()) as *const u8);
__init[1].r#type = (1 as i32);
__init[1].name = ((b"sde_singlepipe\0".as_ptr()) as *const u8);
__init[2].r#type = (2 as i32);
__init[2].name = ((b"sde_singlepipe_dsc\0".as_ptr()) as *const u8);
__init[3].r#type = (3 as i32);
__init[3].name = ((b"sde_singlepipe_vdc\0".as_ptr()) as *const u8);
__init[4].r#type = (4 as i32);
__init[4].name = ((b"sde_dualpipe\0".as_ptr()) as *const u8);
__init[5].r#type = (5 as i32);
__init[5].name = ((b"sde_dualpipe_dsc\0".as_ptr()) as *const u8);
__init[6].r#type = (6 as i32);
__init[6].name = ((b"sde_dualpipemerge\0".as_ptr()) as *const u8);
__init[7].r#type = (7 as i32);
__init[7].name = ((b"sde_dualpipemerge_dsc\0".as_ptr()) as *const u8);
__init[8].r#type = (8 as i32);
__init[8].name = ((b"sde_dualpipemerge_vdc\0".as_ptr()) as *const u8);
__init[9].r#type = (9 as i32);
__init[9].name = ((b"sde_dualpipe_dscmerge\0".as_ptr()) as *const u8);
__init[10].r#type = (10 as i32);
__init[10].name = ((b"sde_ppsplit\0".as_ptr()) as *const u8);
__init[11].r#type = (11 as i32);
__init[11].name = ((b"sde_quadpipemerge\0".as_ptr()) as *const u8);
__init[12].r#type = (12 as i32);
__init[12].name = ((b"sde_quadpipe_3dmerge_dsc\0".as_ptr()) as *const u8);
__init[13].r#type = (13 as i32);
__init[13].name = ((b"sde_quadpipe_dscmerge\0".as_ptr()) as *const u8);
__init[14].r#type = (14 as i32);
__init[14].name = ((b"sde_quadpipe_dsc4hsmerge\0".as_ptr()) as *const u8);
__init[15].r#type = (15 as i32);
__init[15].name = ((b"sde_dualpipe_loopback\0".as_ptr()) as *const u8);
__init[16].r#type = (16 as i32);
__init[16].name = ((b"sde_quadpipe_loopback\0".as_ptr()) as *const u8);
__init } };
    pub static e_topology_control: [drm_prop_enum_list; 6] = unsafe { { let mut __init: [drm_prop_enum_list; 6] = core::mem::zeroed();
__init[0].r#type = (0 as i32);
__init[0].name = ((b"reserve_lock\0".as_ptr()) as *const u8);
__init[1].r#type = (1 as i32);
__init[1].name = ((b"reserve_clear\0".as_ptr()) as *const u8);
__init[2].r#type = (2 as i32);
__init[2].name = ((b"dspp\0".as_ptr()) as *const u8);
__init[3].r#type = (3 as i32);
__init[3].name = ((b"ds\0".as_ptr()) as *const u8);
__init[4].r#type = (6 as i32);
__init[4].name = ((b"dnsc_blur\0".as_ptr()) as *const u8);
__init[5].r#type = (7 as i32);
__init[5].name = ((b"cdm\0".as_ptr()) as *const u8);
__init } };
    pub static e_power_mode: [drm_prop_enum_list; 4] = unsafe { { let mut __init: [drm_prop_enum_list; 4] = core::mem::zeroed();
__init[0].r#type = (0 as i32);
__init[0].name = ((b"ON\0".as_ptr()) as *const u8);
__init[1].r#type = (1 as i32);
__init[1].name = ((b"LP1\0".as_ptr()) as *const u8);
__init[2].r#type = (2 as i32);
__init[2].name = ((b"LP2\0".as_ptr()) as *const u8);
__init[3].r#type = (5 as i32);
__init[3].name = ((b"OFF\0".as_ptr()) as *const u8);
__init } };
    pub static e_qsync_mode: [drm_prop_enum_list; 3] = unsafe { { let mut __init: [drm_prop_enum_list; 3] = core::mem::zeroed();
__init[0].r#type = (0 as i32);
__init[0].name = ((b"none\0".as_ptr()) as *const u8);
__init[1].r#type = (1 as i32);
__init[1].name = ((b"continuous\0".as_ptr()) as *const u8);
__init[2].r#type = (2 as i32);
__init[2].name = ((b"one_shot\0".as_ptr()) as *const u8);
__init } };
    pub static e_dsc_mode: [drm_prop_enum_list; 3] = unsafe { { let mut __init: [drm_prop_enum_list; 3] = core::mem::zeroed();
__init[0].r#type = (0 as i32);
__init[0].name = ((b"none\0".as_ptr()) as *const u8);
__init[1].r#type = (1 as i32);
__init[1].name = ((b"dsc_enabled\0".as_ptr()) as *const u8);
__init[2].r#type = (2 as i32);
__init[2].name = ((b"dsc_disabled\0".as_ptr()) as *const u8);
__init } };
    pub static e_frame_trigger_mode: [drm_prop_enum_list; 3] = unsafe { { let mut __init: [drm_prop_enum_list; 3] = core::mem::zeroed();
__init[0].r#type = (0 as i32);
__init[0].name = ((b"default\0".as_ptr()) as *const u8);
__init[1].r#type = (1 as i32);
__init[1].name = ((b"serialize_frame_trigger\0".as_ptr()) as *const u8);
__init[2].r#type = (2 as i32);
__init[2].name = ((b"posted_start\0".as_ptr()) as *const u8);
__init } };
    pub static e_panel_mode: [drm_prop_enum_list; 3] = unsafe { { let mut __init: [drm_prop_enum_list; 3] = core::mem::zeroed();
__init[0].r#type = (1 as i32);
__init[0].name = ((b"video_mode\0".as_ptr()) as *const u8);
__init[1].r#type = (2 as i32);
__init[1].name = ((b"command_mode\0".as_ptr()) as *const u8);
__init[2].r#type = (4 as i32);
__init[2].name = ((b"none\0".as_ptr()) as *const u8);
__init } };
    pub static e_bpp_mode: [drm_prop_enum_list; 3] = unsafe { { let mut __init: [drm_prop_enum_list; 3] = core::mem::zeroed();
__init[0].r#type = (0 as i32);
__init[0].name = ((b"none\0".as_ptr()) as *const u8);
__init[1].r#type = (1 as i32);
__init[1].name = ((b"dsi_24bpp\0".as_ptr()) as *const u8);
__init[2].r#type = (2 as i32);
__init[2].name = ((b"dsi_30bpp\0".as_ptr()) as *const u8);
__init } };
    pub static sde_backlight_device_ops: backlight_ops = unsafe { { let mut __init: backlight_ops = core::mem::zeroed();
__init.update_status = Some(sde_backlight_device_update_status);
__init.get_brightness = Some(sde_backlight_device_get_brightness);
__init } };
    pub static conn_cmd_tx_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(_sde_debugfs_conn_cmd_tx_open);
__init.read = Some(_sde_debugfs_conn_cmd_tx_sts_read);
__init.write = Some(_sde_debugfs_conn_cmd_tx_write);
__init } };
    pub static conn_cmd_rx_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(_sde_debugfs_conn_cmd_rx_open);
__init.read = Some(_sde_debugfs_conn_cmd_rx_read);
__init.write = Some(_sde_debugfs_conn_cmd_rx_write);
__init } };
    pub static sde_connector_ops: drm_connector_funcs = unsafe { { let mut __init: drm_connector_funcs = core::mem::zeroed();
__init.reset = Some(sde_connector_atomic_reset);
__init.destroy = Some(sde_connector_destroy);
__init.fill_modes = Some(sde_connector_fill_modes);
__init.atomic_duplicate_state = Some(sde_connector_atomic_duplicate_state);
__init.atomic_destroy_state = Some(sde_connector_atomic_destroy_state);
__init.atomic_set_property = Some(sde_connector_atomic_set_property);
__init.atomic_get_property = Some(sde_connector_atomic_get_property);
__init.late_register = Some(sde_connector_late_register);
__init.early_unregister = Some(sde_connector_early_unregister);
__init } };
    pub static sde_connector_helper_ops: drm_connector_helper_funcs = unsafe { { let mut __init: drm_connector_helper_funcs = core::mem::zeroed();
__init.get_modes = Some(sde_connector_get_modes);
__init.detect_ctx = Some(sde_connector_detect_ctx);
__init.mode_valid = Some(sde_connector_mode_valid);
__init.best_encoder = Some(sde_connector_best_encoder);
__init.atomic_check = Some(sde_connector_atomic_check);
__init } };
    pub static sde_connector_helper_ops_v2: drm_connector_helper_funcs = unsafe { { let mut __init: drm_connector_helper_funcs = core::mem::zeroed();
__init.get_modes = Some(sde_connector_get_modes);
__init.detect_ctx = Some(sde_connector_detect_ctx);
__init.mode_valid = Some(sde_connector_mode_valid);
__init.best_encoder = Some(sde_connector_best_encoder);
__init.atomic_best_encoder = Some(sde_connector_atomic_best_encoder);
__init.atomic_check = Some(sde_connector_atomic_check);
__init } };
    pub static mut dev_attr_panel_power_state: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"panel_power_state\0".as_ptr()) as *const u8);
__init.attr.mode = (((292 as i32)) as u16);
__init.show = Some(panel_power_state_show);
__init.store = core::mem::transmute::<*const (), Option<unsafe extern "C" fn(*mut device, *mut device_attribute, *const u8, u64) -> i64>>(((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)) as *const ());
__init } };
    pub static mut dev_attr_twm_enable: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"twm_enable\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(twm_enable_show);
__init.store = Some(twm_enable_store);
__init } };
    pub static mut sde_connector_dev_attrs: [*mut attribute; 3] = unsafe { { let mut __init: [*mut attribute; 3] = core::mem::zeroed();
__init[0] = (((&raw mut (dev_attr_panel_power_state).attr)) as *mut attribute);
__init[1] = (((&raw mut (dev_attr_twm_enable).attr)) as *mut attribute);
__init[2] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut attribute);
__init } };
    pub static sde_connector_attr_group: attribute_group = unsafe { { let mut __init: attribute_group = core::mem::zeroed();
__init.attrs = (((&raw mut (sde_connector_dev_attrs))) as *mut *mut attribute);
__init } };
    pub static mut sde_connector_attr_groups: [*const attribute_group; 2] = unsafe { { let mut __init: [*const attribute_group; 2] = core::mem::zeroed();
__init[0] = (((&raw const (sde_connector_attr_group))) as *const attribute_group);
__init[1] = (core::ptr::null_mut::<core::ffi::c_void>() as *const attribute_group);
__init } };
}
use __globals::e_topology_name;
use __globals::e_topology_control;
use __globals::e_power_mode;
use __globals::e_qsync_mode;
use __globals::e_dsc_mode;
use __globals::e_frame_trigger_mode;
use __globals::e_panel_mode;
use __globals::e_bpp_mode;
use __globals::sde_backlight_device_ops;
use __globals::conn_cmd_tx_fops;
use __globals::conn_cmd_rx_fops;
use __globals::sde_connector_ops;
use __globals::sde_connector_helper_ops;
use __globals::sde_connector_helper_ops_v2;
use __globals::dev_attr_panel_power_state;
use __globals::dev_attr_twm_enable;
use __globals::sde_connector_dev_attrs;
use __globals::sde_connector_attr_group;
use __globals::sde_connector_attr_groups;

// source line 112
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _sde_connector_get_display(mut c_conn: *mut sde_connector) -> *mut dsi_display {
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut shd_display: *mut shd_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut shd_display);
    if (!(!(c_conn).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    }
    if (*(c_conn)).shared {
        shd_display = (((*(c_conn)).display) as *mut shd_display);
        display = (*(shd_display)).dsi_base;
    } else {
        display = (((*(c_conn)).display) as *mut dsi_display);
    }
    return display;
}

// source line 130
unsafe extern "C" fn sde_dimming_bl_notify(mut conn: *mut sde_connector, mut config: *mut dsi_backlight_config) {
    let mut event: drm_event = core::mem::zeroed::<drm_event>();
    let mut bl_info: drm_msm_backlight_info = core::mem::zeroed::<drm_msm_backlight_info>();
    if (((!(!(conn).is_null()))) || ((!(!(config).is_null())))) {
        return;
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"bl_config.dimming_status 0x%x user_disable_notify %d\n\0".as_ptr()) as *const u8), (*(config)).dimming_status, (((*(config)).user_disable_notification) as i32));
        } else {
            (0 as i32);
        }
    }
    if (((!((*(conn)).dimming_bl_notify_enabled))) || (((((*(config)).user_disable_notification) as i32)) != 0)) {
        return;
    }
    (bl_info).brightness_max = (*(config)).brightness_max_level;
    (bl_info).brightness = (*(config)).brightness;
    (bl_info).bl_level_max = (*(config)).bl_max_level;
    (bl_info).bl_level = (*(config)).bl_level;
    (bl_info).bl_scale = (*(config)).bl_scale;
    (bl_info).bl_scale_sv = (*(config)).bl_scale_sv;
    (bl_info).status = (*(config)).dimming_status;
    (bl_info).min_bl = (*(config)).dimming_min_bl;
    (bl_info).bl_scale_max = (((1024 as i32)) as u32);
    (bl_info).bl_scale_sv_max = (((262140 as i32)) as u32);
    (event).r#type = (2147483661 as u32);
    (event).length = (((40u64)) as u32);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"dimming BL event bl_level %d bl_scale %d, bl_scale_sv = %d min_bl %d status 0x%x\n\0".as_ptr()) as *const u8), (bl_info).bl_level, (bl_info).bl_scale, (bl_info).bl_scale_sv, (bl_info).min_bl, (bl_info).status);
        } else {
            (0 as i32);
        }
    }
    msm_mode_object_event_notify((((&raw mut ((*(conn)).base).base)) as *mut drm_mode_object), ((*(conn)).base).dev, (((&raw mut (event))) as *mut drm_event), (((((&raw mut (bl_info))) as *mut drm_msm_backlight_info)) as *mut u8));
}

// source line 161
unsafe extern "C" fn sde_backlight_set_notify(mut c_conn: *mut sde_connector, mut brightness: i32, mut bl_lvl: u32) -> i32 {
    let mut event: drm_event = core::mem::zeroed::<drm_event>();
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut rc: i32 = (0 as i32);
    if (!(!(c_conn).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid connector\n\0".as_ptr()) as *const u8), ((b"sde_backlight_set_notify\0".as_ptr()) as *const u8), (168 as i32)) };
        return ((22 as i32)).wrapping_neg();
    } else {
        if ((brightness) != ((0 as i32))) {
            (event).r#type = (2147483651 as u32);
            (event).length = (((4u64)) as u32);
            msm_mode_object_event_notify((((&raw mut ((*(c_conn)).base).base)) as *mut drm_mode_object), ((*(c_conn)).base).dev, (((&raw mut (event))) as *mut drm_event), (((((&raw mut (brightness))) as *mut i32)) as *mut u8));
        }
    }
    display = (((*(c_conn)).display) as *mut dsi_display);
    rc = ((((*(c_conn)).ops).set_backlight).unwrap_unchecked())((((&raw mut (*(c_conn)).base)) as *mut drm_connector), (*(c_conn)).display, bl_lvl);
    if (!((rc) != 0)) {
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_backlight_set_notify\0".as_ptr()) as *const u8), (180 as i32), ((-1i128) as i32), (if !((((&raw mut (*(c_conn)).base)) as *mut drm_connector)).is_null() { ((*((((&raw mut (*(c_conn)).base)) as *mut drm_connector))).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), bl_lvl, (3235823343 as u32));
        if ((*(c_conn)).num_bl_frames) != 0 {
            ((*((*(display)).panel)).bl_config).brightness = ((brightness) as u32);
        }
        sde_dimming_bl_notify(c_conn, (((&raw mut (*((*(display)).panel)).bl_config)) as *mut dsi_backlight_config));
    }
    return rc;
}

// source line 189
unsafe extern "C" fn sde_connector_apply_incremental_bl(mut c_conn: *mut sde_connector) -> i32 {
    let mut diff_brighness: i32 = (0 as i32);
    let mut prev_brightness: i32 = 0 as i32;
    let mut updated_brightness: i32 = 0 as i32;
    let mut new_brightness: i32 = 0 as i32;
    let mut diff_bl_lvl: i32 = 0 as i32;
    let mut prev_bl_lvl: i32 = 0 as i32;
    let mut updated_bl_lvl: i32 = 0 as i32;
    let mut new_bl_lvl: i32 = 0 as i32;
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut drm_enc: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut connector: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut rc: i32 = (0 as i32);
    if (!(!(c_conn).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] invalid params\n\0".as_ptr()) as *const u8), ((b"sde_connector_apply_incremental_bl\0".as_ptr()) as *const u8), (200 as i32)) };
        return ((22 as i32)).wrapping_neg();
    } else {
        if (!(((*(c_conn)).bl_vrr).bl_increment_in_progress)) {
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_connector_apply_incremental_bl\0".as_ptr()) as *const u8), (203 as i32), ((-1i128) as i32), (13107 as i32), (3235823343 as u32));
            return (0 as i32);
        }
    }
    sde_kms = sde_connector_get_kms((((&raw mut (*(c_conn)).base)) as *mut drm_connector));
    if (!(!(sde_kms).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid kms\n\0".as_ptr()) as *const u8), ((b"sde_connector_apply_incremental_bl\0".as_ptr()) as *const u8), (209 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    connector = (((&raw mut (*(c_conn)).base)) as *mut drm_connector);
    if ((!((*(connector)).state).is_null()) && (!((*((*(connector)).state)).best_encoder).is_null())) {
        drm_enc = (*((*(connector)).state)).best_encoder;
    } else {
        drm_enc = (*(connector)).encoder;
    }
    sde_enc = { {
}
(((((((drm_enc) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    if ((!(sde_enc).is_null()) && (((((*(sde_enc)).vrr_info).vhm_cmd_in_progress) == ((((1 as i32)) as u32))))) {
        sde_encoder_handle_next_backlight_update(drm_enc);
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_connector_apply_incremental_bl\0".as_ptr()) as *const u8), (223 as i32), ((-1i128) as i32), ((*(sde_enc)).vrr_info).vhm_cmd_in_progress, (3235823343 as u32));
        return (0 as i32);
    }
    { let __lp = ((&raw mut ((*(c_conn)).bl_vrr).bl_frame_idx)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    new_brightness = ((*(c_conn)).bl_vrr).new_brightness;
    prev_brightness = ((*(c_conn)).bl_vrr).prev_brightness;
    new_bl_lvl = ((((*(c_conn)).bl_vrr).new_bl_lvl) as i32);
    prev_bl_lvl = ((((*(c_conn)).bl_vrr).prev_bl_lvl) as i32);
    if ((((*(c_conn)).bl_vrr).bl_frame_idx) == ((*(c_conn)).num_bl_frames)) {
        updated_brightness = new_brightness;
        updated_bl_lvl = new_bl_lvl;
    } else {
        if ((new_brightness) > (prev_brightness)) {
            diff_brighness = (({ let mut x_: u32 = ((((new_brightness).wrapping_sub(prev_brightness))) as u32);
let mut n_: u32 = ((*(c_conn)).bl_vrr).bl_frame_idx;
let mut d_: u32 = (*(c_conn)).num_bl_frames;
let mut q: u32 = { let __a: u32 = x_; let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
let mut r: u32 = { let __a: u32 = x_; let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
((((q).wrapping_mul(n_))).wrapping_add({ let __a: u32 = ((r).wrapping_mul(n_)); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) }) as i32);
            updated_brightness = ((prev_brightness).wrapping_add(diff_brighness));
            diff_bl_lvl = (({ let mut x_: u32 = ((((new_bl_lvl).wrapping_sub(prev_bl_lvl))) as u32);
let mut n_: u32 = ((*(c_conn)).bl_vrr).bl_frame_idx;
let mut d_: u32 = (*(c_conn)).num_bl_frames;
let mut q: u32 = { let __a: u32 = x_; let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
let mut r: u32 = { let __a: u32 = x_; let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
((((q).wrapping_mul(n_))).wrapping_add({ let __a: u32 = ((r).wrapping_mul(n_)); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) }) as i32);
            updated_bl_lvl = ((prev_bl_lvl).wrapping_add(diff_bl_lvl));
        } else {
            diff_brighness = (({ let mut x_: u32 = ((((prev_brightness).wrapping_sub(new_brightness))) as u32);
let mut n_: u32 = ((*(c_conn)).bl_vrr).bl_frame_idx;
let mut d_: u32 = (*(c_conn)).num_bl_frames;
let mut q: u32 = { let __a: u32 = x_; let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
let mut r: u32 = { let __a: u32 = x_; let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
((((q).wrapping_mul(n_))).wrapping_add({ let __a: u32 = ((r).wrapping_mul(n_)); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) }) as i32);
            updated_brightness = ((prev_brightness).wrapping_sub(diff_brighness));
            diff_bl_lvl = (({ let mut x_: u32 = ((((prev_bl_lvl).wrapping_sub(new_bl_lvl))) as u32);
let mut n_: u32 = ((*(c_conn)).bl_vrr).bl_frame_idx;
let mut d_: u32 = (*(c_conn)).num_bl_frames;
let mut q: u32 = { let __a: u32 = x_; let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
let mut r: u32 = { let __a: u32 = x_; let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
((((q).wrapping_mul(n_))).wrapping_add({ let __a: u32 = ((r).wrapping_mul(n_)); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) }) as i32);
            updated_bl_lvl = ((prev_bl_lvl).wrapping_sub(diff_bl_lvl));
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_connector_apply_incremental_bl\0".as_ptr()) as *const u8), (255 as i32), ((-1i128) as i32), (if !((((&raw mut (*(c_conn)).base)) as *mut drm_connector)).is_null() { ((*((((&raw mut (*(c_conn)).base)) as *mut drm_connector))).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), new_brightness, prev_brightness, new_bl_lvl, prev_bl_lvl, ((*(c_conn)).bl_vrr).bl_frame_idx, updated_brightness, updated_bl_lvl, diff_brighness, (*(c_conn)).num_bl_frames, (3235823343 as u32));
    rc = sde_backlight_set_notify(c_conn, updated_brightness, ((updated_bl_lvl) as u32));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Backlight set notify failed\n\0".as_ptr()) as *const u8), ((b"sde_connector_apply_incremental_bl\0".as_ptr()) as *const u8), (258 as i32)) };
        return rc;
    }
    ((*(c_conn)).bl_vrr).curr_brightness = updated_brightness;
    ((*(c_conn)).bl_vrr).curr_bl_lvl = ((updated_bl_lvl) as u32);
    if ((((*(c_conn)).bl_vrr).bl_frame_idx) >= ((*(c_conn)).num_bl_frames)) {
        ((*(c_conn)).bl_vrr).bl_frame_idx = (0 as u32);
        ((*(c_conn)).bl_vrr).bl_increment_in_progress = ((0 as i32)) != 0;
        ((*(c_conn)).bl_vrr).prev_brightness = new_brightness;
        ((*(c_conn)).bl_vrr).prev_bl_lvl = ((new_bl_lvl) as u32);
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_connector_apply_incremental_bl\0".as_ptr()) as *const u8), (270 as i32), ((-1i128) as i32), (17476 as i32), (3235823343 as u32));
    } else {
        if ((*(c_conn)).bl_vrr).bl_increment_in_progress {
            sde_encoder_handle_next_backlight_update(drm_enc);
        }
    }
    return rc;
}

// source line 278
unsafe extern "C" fn sde_connector_is_cont_bl_updates(mut c_conn: *mut sde_connector) -> bool {
    let mut rc: bool = ((0 as i32)) != 0;
    let mut curr_time: u64 = 0 as u64;
    let mut nominal_vsync_ns: u64 = 0 as u64;
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    sde_enc = { {
}
((((((((*(c_conn)).encoder) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    curr_time = ((ktime_get()) as u64);
    if (((((!(!((*(c_conn)).encoder).is_null()))) || ((!((((*(sde_enc)).mode_info).frame_rate) != 0))))) || ((!((((*(c_conn)).bl_vrr).prev_bl_time_ns) != 0)))) {
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_connector_is_cont_bl_updates\0".as_ptr()) as *const u8), (289 as i32), ((-1i128) as i32), (13107 as i32), (((!(!((*(c_conn)).encoder).is_null()))) as i32), (((!((((*(sde_enc)).mode_info).frame_rate) != 0))) as i32), (((!((((*(c_conn)).bl_vrr).prev_bl_time_ns) != 0))) as i32), (3235823343 as u32));
        ((*(c_conn)).bl_vrr).prev_bl_time_ns = curr_time;
        return ((1 as i32)) != 0;
    }
    sde_kms = sde_connector_get_kms((((&raw mut (*(c_conn)).base)) as *mut drm_connector));
    nominal_vsync_ns = (({ let __a: u32 = (((1000000000 as i32)) as u32); let __b: u32 = ((*(sde_enc)).mode_info).frame_rate; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u64);
    if ((((curr_time).wrapping_sub(((*(c_conn)).bl_vrr).prev_bl_time_ns))) < ((((((*(c_conn)).num_bl_frames) as u64)).wrapping_mul(nominal_vsync_ns)))) {
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_connector_is_cont_bl_updates\0".as_ptr()) as *const u8), (299 as i32), ((-1i128) as i32), ktime_to_us(((curr_time) as i64)), ktime_to_us(((((*(c_conn)).bl_vrr).prev_bl_time_ns) as i64)), ktime_to_us(((nominal_vsync_ns) as i64)), (3235823343 as u32));
        rc = ((1 as i32)) != 0;
    }
    ((*(c_conn)).bl_vrr).prev_bl_time_ns = curr_time;
    return rc;
}

// source line 307
unsafe extern "C" fn sde_connector_begin_incremental_bl(mut c_conn: *mut sde_connector, mut brightness: i32, mut bl_lvl: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut drm_enc: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut connector: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    '__lbl_skip_incremental_update: {
        rc = (0 as i32);
        connector = (((&raw mut (*(c_conn)).base)) as *mut drm_connector);
        if ((!((*(connector)).state).is_null()) && (!((*((*(connector)).state)).best_encoder).is_null())) {
            drm_enc = (*((*(connector)).state)).best_encoder;
        } else {
            drm_enc = (*(connector)).encoder;
        }
        mutex_lock((((&raw mut ((*(c_conn)).bl_vrr).bl_lock)) as *mut mutex));
        if ((((((*(c_conn)).bl_vrr).prev_brightness) == ((0 as i32)))) || ((((*(c_conn)).last_panel_power_mode) == ((5 as i32))))) {
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_connector_begin_incremental_bl\0".as_ptr()) as *const u8), (325 as i32), ((-1i128) as i32), (13107 as i32), ((*(c_conn)).bl_vrr).prev_brightness, (*(c_conn)).last_panel_power_mode, (3235823343 as u32));
            break '__lbl_skip_incremental_update;
        } else {
            if sde_connector_is_cont_bl_updates(c_conn) {
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_connector_begin_incremental_bl\0".as_ptr()) as *const u8), (329 as i32), ((-1i128) as i32), (17476 as i32), ((*(c_conn)).bl_vrr).curr_brightness, ((*(c_conn)).bl_vrr).curr_bl_lvl, (3235823343 as u32));
                ((*(c_conn)).bl_vrr).prev_brightness = ((*(c_conn)).bl_vrr).curr_brightness;
                ((*(c_conn)).bl_vrr).prev_bl_lvl = ((*(c_conn)).bl_vrr).curr_bl_lvl;
            }
        }
        ((*(c_conn)).bl_vrr).new_brightness = brightness;
        ((*(c_conn)).bl_vrr).new_bl_lvl = bl_lvl;
        ((*(c_conn)).bl_vrr).bl_increment_in_progress = ((1 as i32)) != 0;
        ((*(c_conn)).bl_vrr).bl_frame_idx = (0 as u32);
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_connector_begin_incremental_bl\0".as_ptr()) as *const u8), (338 as i32), ((-1i128) as i32), bl_lvl, brightness, (3235823343 as u32));
        sde_encoder_handle_next_backlight_update(drm_enc);
        mutex_unlock((((&raw mut ((*(c_conn)).bl_vrr).bl_lock)) as *mut mutex));
        return rc;
    } // label: skip_incremental_update
    sde_encoder_phys_cancel_backlight_timer(drm_enc);
    ((*(c_conn)).bl_vrr).bl_increment_in_progress = ((0 as i32)) != 0;
    rc = sde_backlight_set_notify(c_conn, brightness, bl_lvl);
    if (!((rc) != 0)) {
        ((*(c_conn)).bl_vrr).bl_frame_idx = (0 as u32);
        ((*(c_conn)).bl_vrr).prev_brightness = brightness;
        ((*(c_conn)).bl_vrr).prev_bl_lvl = bl_lvl;
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_connector_begin_incremental_bl\0".as_ptr()) as *const u8), (354 as i32), ((-1i128) as i32), brightness, bl_lvl, (3235823343 as u32));
    }
    mutex_unlock((((&raw mut ((*(c_conn)).bl_vrr).bl_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 360
unsafe extern "C" fn sde_backlight_device_update_status(mut bd: *mut backlight_device) -> i32 {
    let mut brightness: i32 = 0 as i32;
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut bl_lvl: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut start_ktime: i64 = 0 as i64;
    let mut elapsed_us: i64 = 0 as i64;
    let mut trace_buf: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    let mut notification: panel_event_notification = core::mem::zeroed::<panel_event_notification>();
    let mut panel_type: u32 = 0 as u32;
    let mut x_: i32 = 0 as i32;
    let mut n_: u32 = 0 as u32;
    let mut d_: u32 = 0 as u32;
    let mut q: i32 = 0 as i32;
    let mut r: i32 = 0 as i32;
    '__lbl_done: {
        c_conn = ((bl_get_data(bd)) as *mut sde_connector);
        rc = (0 as i32);
        sde_kms = sde_connector_get_kms((((&raw mut (*(c_conn)).base)) as *mut drm_connector));
        if (!(!(sde_kms).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid kms\n\0".as_ptr()) as *const u8), ((b"sde_backlight_device_update_status\0".as_ptr()) as *const u8), (378 as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        brightness = ((*(bd)).props).brightness;
        if (((mi_get_register_log_mask((((81 as i32)) as u8))) & ((((1 as i32)) as u32)))) != 0 {
            (0 as i32);
        }
        if ((((((((*(bd)).props).power) != ((0 as i32)))) || ((((((*(bd)).props).state) & ((((2 as i32)) as u32)))) != 0))) || ((((((*(bd)).props).state) & ((((1 as i32)) as u32)))) != 0)) {
            brightness = (0 as i32);
        }
        display = _sde_connector_get_display(c_conn);
        if (!(!(display).is_null())) {
            return (0 as i32);
        }
        if ((((brightness) as u32)) > (((*((*(display)).panel)).bl_config).brightness_max_level)) {
            brightness = ((((*((*(display)).panel)).bl_config).brightness_max_level) as i32);
        }
        if ((((brightness) as u64)) > ((*(c_conn)).thermal_max_brightness)) {
            brightness = (((*(c_conn)).thermal_max_brightness) as i32);
        }
        ((*((*(display)).panel)).bl_config).brightness = ((brightness) as u32);
        bl_lvl = (({ let mut x_: i32 = brightness;
let mut n_: u32 = ((*((*(display)).panel)).bl_config).bl_max_level;
let mut d_: u32 = ((*((*(display)).panel)).bl_config).brightness_max_level;
let mut q: i32 = (({ let __a: u32 = ((x_) as u32); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
let mut r: i32 = (({ let __a: u32 = ((x_) as u32); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as i32);
((((((q) as u32)).wrapping_mul(n_))).wrapping_add({ let __a: u32 = ((((r) as u32)).wrapping_mul(n_)); let __b: u32 = d_; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) }) as i32);
        if (((!((bl_lvl) != 0))) && ((brightness) != 0)) {
            bl_lvl = (1 as i32);
        }
        if (!((*(c_conn)).allow_bl_update)) {
            (*(c_conn)).unset_bl_level = ((bl_lvl) as u32);
            if (((mi_get_register_log_mask((((81 as i32)) as u8))) & ((((1 as i32)) as u32)))) != 0 {
                (0 as i32);
            }
            return (0 as i32);
        }
        start_ktime = ktime_get();
        snprintf((((&raw mut (trace_buf))) as *mut u8), (64u64), ((b"backlight_brightness:%d\0".as_ptr()) as *const u8), bl_lvl);
        trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), (((((&raw mut (trace_buf))) as *mut u8)) as *const u8), (0 as i32));
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_backlight_device_update_status\0".as_ptr()) as *const u8), (423 as i32), ((-1i128) as i32), bl_lvl, brightness, (3235823343 as u32));
        sde_vm_lock(sde_kms);
        if (!(sde_vm_owns_hw(sde_kms))) {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"skipping bl update due to HW unavailablity\n\0".as_ptr()) as *const u8));
                } else {
                    (0 as i32);
                }
            }
            break '__lbl_done;
        }
        if (((*(c_conn)).ops).set_backlight).is_some() {
            panel_type = (((if (((sde_encoder_is_primary_display(((*(c_conn)).base).encoder)) as i32)) != 0 { (1 as i32) } else { (2 as i32) })) as u32);
            if (((((((*((*(display)).panel)).bl_config).bl_normal_max) != 0) && (((((bl_lvl) as u32)) > (((*((*(display)).panel)).bl_config).bl_normal_max))))) && (((((*((*(display)).panel)).bl_config).bl_level) <= (((*((*(display)).panel)).bl_config).bl_normal_max)))) {
                (notification).notif_type = (((5 as i32)) as u32);
                (notification).panel = (*(c_conn)).panel;
                ((notification).notif_data).old_fps = (0 as u32);
                ((notification).notif_data).new_fps = (0 as u32);
                ((notification).notif_data).early_trigger = ((1 as i32)) != 0;
                panel_event_notification_trigger(panel_type, (((&raw mut (notification))) as *mut panel_event_notification));
            } else {
                if (((((((*((*(display)).panel)).bl_config).bl_normal_max) != 0) && (((((bl_lvl) as u32)) <= (((*((*(display)).panel)).bl_config).bl_normal_max))))) && (((((*((*(display)).panel)).bl_config).bl_level) > (((*((*(display)).panel)).bl_config).bl_normal_max)))) {
                    (notification).notif_type = (((6 as i32)) as u32);
                    (notification).panel = (*(c_conn)).panel;
                    ((notification).notif_data).old_fps = (0 as u32);
                    ((notification).notif_data).new_fps = (0 as u32);
                    ((notification).notif_data).early_trigger = ((1 as i32)) != 0;
                    panel_event_notification_trigger(panel_type, (((&raw mut (notification))) as *mut panel_event_notification));
                }
            }
            mi_disp_feature_event_notify_by_type(mi_get_disp_id((*(display)).display_type), (((1 as i32)) as u32), (((4u64)) as u32), ((brightness) as u64));
            ((*((*(display)).panel)).bl_config).bl_level = ((bl_lvl) as u32);
            trace_tracing_mark_write((((67 as i32)) as u8), ((get_current()) as *const task_struct), ((b"backlight_brightness\0".as_ptr()) as *const u8), bl_lvl);
            if ((((*(c_conn)).num_bl_frames) != 0) && (((*(c_conn)).frame_interval) != 0)) {
                sde_connector_begin_incremental_bl(c_conn, brightness, ((bl_lvl) as u32));
            } else {
                sde_backlight_set_notify(c_conn, brightness, ((bl_lvl) as u32));
                mutex_lock((((&raw mut ((*(c_conn)).bl_vrr).bl_lock)) as *mut mutex));
                ((*(c_conn)).bl_vrr).curr_brightness = brightness;
                ((*(c_conn)).bl_vrr).curr_bl_lvl = ((bl_lvl) as u32);
                ((*(c_conn)).bl_vrr).prev_brightness = brightness;
                ((*(c_conn)).bl_vrr).prev_bl_lvl = ((bl_lvl) as u32);
                mutex_unlock((((&raw mut ((*(c_conn)).bl_vrr).bl_lock)) as *mut mutex));
            }
            (*(c_conn)).unset_bl_level = (0 as u32);
        }
    } // label: done
    sde_vm_unlock(sde_kms);
    trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), (((((&raw mut (trace_buf))) as *mut u8)) as *const u8), (0 as i32));
    elapsed_us = ktime_us_delta(ktime_get(), start_ktime);
    (0 as i32);
    return rc;
    0 as i32
}

// source line 492
unsafe extern "C" fn sde_backlight_device_get_brightness(mut bd: *mut backlight_device) -> i32 {
    return (0 as i32);
}

// source line 502
unsafe extern "C" fn sde_backlight_cooling_cb(mut nb: *mut notifier_block, mut val: u64, mut data: *mut core::ffi::c_void) -> i32 {
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut bd: *mut backlight_device = ((data) as *mut backlight_device);
    c_conn = ((bl_get_data(bd)) as *mut sde_connector);
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"bl: thermal max brightness cap:%lu\n\0".as_ptr()) as *const u8), val);
        } else {
            (0 as i32);
        }
    }
    (*(c_conn)).thermal_max_brightness = val;
    sde_backlight_device_update_status(bd);
    return (0 as i32);
}

// source line 516
unsafe extern "C" fn sde_backlight_setup(mut c_conn: *mut sde_connector, mut dev: *mut drm_device) -> i32 {
    let mut props: backlight_properties = core::mem::zeroed::<backlight_properties>();
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut bl_config: *mut dsi_backlight_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_backlight_config);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut bl_node_name: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    static mut display_count: i32 = 0 as i32;
    '__lbl_done: {
        sde_kms = sde_connector_get_kms((((&raw mut (*(c_conn)).base)) as *mut drm_connector));
        if (!(!(sde_kms).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid kms\n\0".as_ptr()) as *const u8), ((b"sde_backlight_setup\0".as_ptr()) as *const u8), (529 as i32)) };
            return ((22 as i32)).wrapping_neg();
        } else {
            if (!((((*(c_conn)).ops).set_backlight).is_some())) {
                return (0 as i32);
            }
        }
        display = _sde_connector_get_display(c_conn);
        if (!(!(display).is_null())) {
            return (0 as i32);
        }
        bl_config = (((&raw mut (*((*(display)).panel)).bl_config)) as *mut dsi_backlight_config);
        if (((((*(bl_config)).r#type) != ((((2 as i32)) as u32)))) && ((((sde_in_trusted_vm(((sde_kms) as *const sde_kms))) as i32)) != 0)) {
            return (0 as i32);
        }
        memset((((((&raw mut (props))) as *mut backlight_properties)) as *mut core::ffi::c_void), (0 as i32), (24u64));
        (props).r#type = (((1 as i32)) as u32);
        (props).power = (0 as i32);
        (props).max_brightness = (((*(bl_config)).brightness_max_level) as i32);
        (props).brightness = (((*(bl_config)).brightness_init_level) as i32);
        snprintf((((&raw mut (bl_node_name))) as *mut u8), (((32 as i32)) as u64), ((b"panel%u-backlight\0".as_ptr()) as *const u8), display_count);
        (*(c_conn)).bl_device = backlight_device_register((((((&raw mut (bl_node_name))) as *mut u8)) as *const u8), (*(dev)).dev, ((c_conn) as *mut core::ffi::c_void), (((&raw const (sde_backlight_device_ops))) as *const backlight_ops), (((((&raw mut (props))) as *mut backlight_properties)) as *const backlight_properties));
        if IS_ERR_OR_NULL((((*(c_conn)).bl_device) as *const core::ffi::c_void)) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Failed to register backlight: %ld\n\0".as_ptr()) as *const u8), ((b"sde_backlight_setup\0".as_ptr()) as *const u8), (560 as i32), __kforge_ptr_err((((*(c_conn)).bl_device) as *const core::ffi::c_void))) };
            (*(c_conn)).bl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut backlight_device);
            return ((19 as i32)).wrapping_neg();
        }
        (*(c_conn)).thermal_max_brightness = (((*(bl_config)).brightness_max_level) as u64);
        if sde_in_trusted_vm(((sde_kms) as *const sde_kms)) {
            break '__lbl_done;
        }
        ((*(c_conn)).n).notifier_call = Some(sde_backlight_cooling_cb);
        (*(c_conn)).cdev = backlight_cdev_register((*(dev)).dev, (*(c_conn)).bl_device, (((&raw mut (*(c_conn)).n)) as *mut notifier_block));
        if IS_ERR_OR_NULL((((*(c_conn)).cdev) as *const core::ffi::c_void)) {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    { {
}
_printk(((b"\x016[drm] Failed to register backlight cdev: %ld\n\0".as_ptr()) as *const u8), __kforge_ptr_err((((*(c_conn)).cdev) as *const core::ffi::c_void))) };
                } else {
                    { {
}
_printk(((b"\x016[drm:%s:%d] Failed to register backlight cdev: %ld\n\0".as_ptr()) as *const u8), ((b"sde_backlight_setup\0".as_ptr()) as *const u8), (578 as i32), __kforge_ptr_err((((*(c_conn)).cdev) as *const core::ffi::c_void))) };
                }
            }
            (*(c_conn)).cdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_cdev);
        }
    } // label: done
    { let __old = display_count; let __nv = (__old).wrapping_add(1); display_count = __nv; __old };
    return (0 as i32);
    0 as i32
}

// source line 587
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_connector_trigger_event(mut drm_connector: *mut core::ffi::c_void, mut event_idx: u32, mut instance_idx: u32, mut data0: u32, mut data1: u32, mut data2: u32, mut data3: u32) -> i32 {
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut irq_flags: u64 = 0 as u64;
    let mut cb_func: Option<unsafe extern "C" fn(u32, u32, *mut core::ffi::c_void, u32, u32, u32, u32) -> i32> = (Option::<unsafe extern "C" fn(u32, u32, *mut core::ffi::c_void, u32, u32, u32, u32) -> i32>::None);
    let mut usr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut rc: i32 = (0 as i32);
    if (!(!(drm_connector).is_null())) {
        return ((22 as i32)).wrapping_neg();
    } else {
        if ((event_idx) >= ((((5 as i32)) as u32))) {
            return ((22 as i32)).wrapping_neg();
        }
    }
    c_conn = { {
}
(((((drm_connector) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    {
        {
            (1 as i32);
            irq_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(c_conn)).event_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    cb_func = ((*((((&raw mut (*(c_conn)).event_table)) as *mut sde_connector_evt)).wrapping_offset((event_idx) as isize))).cb_func;
    usr = ((*((((&raw mut (*(c_conn)).event_table)) as *mut sde_connector_evt)).wrapping_offset((event_idx) as isize))).usr;
    spin_unlock_irqrestore((((&raw mut (*(c_conn)).event_lock)) as *mut spinlock), irq_flags);
    if (cb_func).is_some() {
        rc = ((cb_func).unwrap_unchecked())(event_idx, instance_idx, usr, data0, data1, data2, data3);
    } else {
        rc = ((11 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 625
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_connector_register_event(mut connector: *mut drm_connector, mut event_idx: u32, mut cb_func: Option<unsafe extern "C" fn(u32, u32, *mut core::ffi::c_void, u32, u32, u32, u32) -> i32>, mut usr: *mut core::ffi::c_void) -> i32 {
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut irq_flags: u64 = 0 as u64;
    if (!(!(connector).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid connector\n\0".as_ptr()) as *const u8), ((b"sde_connector_register_event\0".as_ptr()) as *const u8), (637 as i32)) };
        return ((22 as i32)).wrapping_neg();
    } else {
        if ((event_idx) >= ((((5 as i32)) as u32))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]conn%d, invalid event %d\n\0".as_ptr()) as *const u8), ((b"sde_connector_register_event\0".as_ptr()) as *const u8), (641 as i32), ((*(connector)).base).id, event_idx) };
            return ((22 as i32)).wrapping_neg();
        }
    }
    c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    {
        {
            (1 as i32);
            irq_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(c_conn)).event_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    ((*((((&raw mut (*(c_conn)).event_table)) as *mut sde_connector_evt)).wrapping_offset((event_idx) as isize))).cb_func = cb_func;
    ((*((((&raw mut (*(c_conn)).event_table)) as *mut sde_connector_evt)).wrapping_offset((event_idx) as isize))).usr = usr;
    spin_unlock_irqrestore((((&raw mut (*(c_conn)).event_lock)) as *mut spinlock), irq_flags);
    if (((((*(c_conn)).ops).enable_event).is_some()) && (!((*(c_conn)).display).is_null())) {
        ((((*(c_conn)).ops).enable_event).unwrap_unchecked())(connector, event_idx, ((((match (cb_func) { Some(__f) => __f as usize, None => 0usize }) as u64)) != ((0 as u64))), ((_sde_connector_get_display(c_conn)) as *mut core::ffi::c_void));
    }
    return (0 as i32);
}

// source line 658
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_connector_unregister_event(mut connector: *mut drm_connector, mut event_idx: u32) {
    sde_connector_register_event(connector, event_idx, (Option::<unsafe extern "C" fn(u32, u32, *mut core::ffi::c_void, u32, u32, u32, u32) -> i32>::None), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 664
unsafe extern "C" fn _sde_connector_install_dither_property(mut dev: *mut drm_device, mut sde_kms: *mut sde_kms, mut c_conn: *mut sde_connector) {
    let mut prop_name: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut catalog: *mut sde_mdss_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_mdss_cfg);
    let mut version: u32 = (0 as u32);
    if (((((!(!(dev).is_null()))) || ((!(!(sde_kms).is_null()))))) || ((!(!(c_conn).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invld args (s), dev %pK, sde_kms %pK, c_conn %pK\n\0".as_ptr()) as *const u8), ((b"_sde_connector_install_dither_property\0".as_ptr()) as *const u8), (673 as i32), dev, sde_kms, c_conn) };
        return;
    }
    catalog = (*(sde_kms)).catalog;
    version = ((((((*(((*((((&raw mut (*(catalog)).pingpong)) as *mut sde_pingpong_cfg)).wrapping_offset(((0 as i32)) as isize))).sblk)).dither).version) & ((4294901760 as u32)))) >> (((16 as i32)) as u32));
    snprintf((((&raw mut (prop_name))) as *mut u8), (32 as u64), ((b"%s%d\0".as_ptr()) as *const u8), ((b"SDE_PP_DITHER_V\0".as_ptr()) as *mut u8), version);
    match ((version) as i128) {
        1 | 2 => '__kf_sw_1: {
            msm_property_install_blob((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), (((((&raw mut (prop_name))) as *mut u8)) as *const u8), (16 as i32), (((4 as i32)) as u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]unsupported dither version %d\n\0".as_ptr()) as *const u8), ((b"_sde_connector_install_dither_property\0".as_ptr()) as *const u8), (690 as i32), version) };
            return;
        },
    }
}

// source line 695
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_connector_get_dither_cfg(mut conn: *mut drm_connector, mut state: *mut drm_connector_state, mut cfg: *mut *mut core::ffi::c_void, mut len: *mut u64, mut idle_pc: bool) -> i32 {
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut c_state: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    let mut dither_sz: u64 = (0 as u64);
    let mut is_dirty: bool = false;
    let mut p: *mut u32 = ((cfg) as *mut u32);
    if (((((!(!(conn).is_null()))) || ((!(!(state).is_null()))))) || ((!(!(p).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arguments\n\0".as_ptr()) as *const u8), ((b"sde_connector_get_dither_cfg\0".as_ptr()) as *const u8), (706 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    c_conn = { {
}
(((((((conn) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    c_state = { {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
    is_dirty = msm_property_is_dirty((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), (((&raw mut (*(c_state)).property_state)) as *mut msm_property_state), (((4 as i32)) as u32));
    if (((!(is_dirty))) && ((!(idle_pc)))) {
        return ((61 as i32)).wrapping_neg();
    } else {
        if (((((is_dirty) as i32)) != 0) || ((((idle_pc) as i32)) != 0)) {
            (*(cfg)) = msm_property_get_blob((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), (((&raw mut (*(c_state)).property_state)) as *mut msm_property_state), (((&raw mut (dither_sz))) as *mut u64), (((4 as i32)) as u32));
            if (((((idle_pc) as i32)) != 0) && ((((*(cfg))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))))) {
                return ((61 as i32)).wrapping_neg();
            } else {
                if (((*(cfg))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
                    return (0 as i32);
                }
            }
        }
    }
    (*(len)) = dither_sz;
    return (0 as i32);
}

// source line 738
unsafe extern "C" fn sde_connector_get_avail_res_info(mut conn: *mut drm_connector, mut avail_res: *mut msm_resource_caps_info) {
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut drm_enc: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    sde_kms = sde_connector_get_kms(conn);
    if (!(!(sde_kms).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid kms\n\0".as_ptr()) as *const u8), ((b"sde_connector_get_avail_res_info\0".as_ptr()) as *const u8), (747 as i32)) };
        return;
    }
    sde_conn = { {
}
(((((((conn) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if ((!((*(conn)).state).is_null()) && (!((*((*(conn)).state)).best_encoder).is_null())) {
        drm_enc = (*((*(conn)).state)).best_encoder;
    } else {
        drm_enc = (*(conn)).encoder;
    }
    sde_rm_get_resource_info((((&raw mut (*(sde_kms)).rm)) as *mut sde_rm), drm_enc, avail_res);
    if ((((((*((*(sde_kms)).catalog)).allowed_dsc_reservation_switch) & ((((1 as i32)) as u32)))) != 0) && ((((*(sde_conn)).connector_type) == ((10 as i32))))) {
        (*(avail_res)).num_dsc = (*((*(sde_kms)).catalog)).dsc_count;
    }
    (*(avail_res)).max_mixer_width = (*((*(sde_kms)).catalog)).max_mixer_width;
}

// source line 766
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_connector_get_avail_res_info_shd(mut conn: *mut drm_connector, mut avail_res: *mut msm_resource_caps_info) {
    sde_connector_get_avail_res_info(conn, avail_res);
}

// source line 772
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_connector_set_msm_mode(mut conn_state: *mut drm_connector_state, mut adj_mode: *mut drm_display_mode) -> i32 {
    let mut c_state: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    c_state = { {
}
(((((((conn_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
    if (((!(!(c_state).is_null()))) || ((!(!(adj_mode).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params c_state: %d, adj_mode %d\n\0".as_ptr()) as *const u8), ((b"sde_connector_set_msm_mode\0".as_ptr()) as *const u8), (780 as i32), ((((c_state) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state)))) as i32), ((((adj_mode) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_display_mode)))) as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    ((*(c_state)).msm_mode).base = adj_mode;
    return (0 as i32);
}

// source line 788
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_connector_get_lm_cnt_from_topology(mut conn: *mut drm_connector, mut drm_mode: *const drm_display_mode) -> i32 {
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    c_conn = { {
}
(((((((conn) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if (((((!(!(c_conn).is_null()))) || ((((*(c_conn)).connector_type) != ((16 as i32)))))) || ((!((((*(c_conn)).ops).get_num_lm_from_mode).is_some())))) {
        return ((22 as i32)).wrapping_neg();
    }
    return ((((*(c_conn)).ops).get_num_lm_from_mode).unwrap_unchecked())((*(c_conn)).display, drm_mode);
}

// source line 802
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_connector_get_mode_info(mut conn: *mut drm_connector, mut drm_mode: *const drm_display_mode, mut sub_mode: *mut msm_sub_mode, mut mode_info: *mut msm_mode_info) -> i32 {
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut avail_res: msm_resource_caps_info = core::mem::zeroed::<msm_resource_caps_info>();
    memset((((((&raw mut (avail_res))) as *mut msm_resource_caps_info)) as *mut core::ffi::c_void), (0 as i32), (40u64));
    sde_conn = { {
}
(((((((conn) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if (!(!(sde_conn).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    sde_connector_get_avail_res_info(conn, (((&raw mut (avail_res))) as *mut msm_resource_caps_info));
    return ((((*(sde_conn)).ops).get_mode_info).unwrap_unchecked())(conn, drm_mode, sub_mode, mode_info, (*(sde_conn)).display, (((((&raw mut (avail_res))) as *mut msm_resource_caps_info)) as *const msm_resource_caps_info));
}

// source line 823
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_connector_state_get_mode_info(mut conn_state: *mut drm_connector_state, mut mode_info: *mut msm_mode_info) -> i32 {
    let mut sde_conn_state: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    if (((!(!(conn_state).is_null()))) || ((!(!(mode_info).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Invalid arguments\n\0".as_ptr()) as *const u8), ((b"sde_connector_state_get_mode_info\0".as_ptr()) as *const u8), (829 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    sde_conn_state = { {
}
(((((((conn_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
    memcpy(((mode_info) as *mut core::ffi::c_void), (((((&raw mut (*(sde_conn_state)).mode_info)) as *mut msm_mode_info)) as *const core::ffi::c_void), (928u64));
    return (0 as i32);
}

// source line 840
unsafe extern "C" fn sde_connector_handle_panel_id(mut event_idx: u32, mut instance_idx: u32, mut usr: *mut core::ffi::c_void, mut data0: u32, mut data1: u32, mut data2: u32, mut data3: u32) -> i32 {
    let mut c_conn: *mut sde_connector = ((usr) as *mut sde_connector);
    let mut i: i32 = 0 as i32;
    let mut panel_id: u64 = 0 as u64;
    let mut msb_arr: [u8; 8] = core::mem::zeroed::<[u8; 8]>();
    if (!(!(c_conn).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    panel_id = ((((((data0) as u64)) << (((32 as i32)) as u32))) | (((data1) as u64)));
    if ((panel_id) == ((((!((0 as i32)))) as u64))) {
        return (0 as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (msb_arr))) as *mut u8)).wrapping_offset((i) as isize)) = ((((panel_id) >> (((((8 as i32)).wrapping_mul((((7 as i32)).wrapping_sub(i))))) as u32))) as u8);
        }
    }
    msm_property_set_blob((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), (((&raw mut (*(c_conn)).blob_panel_id)) as *mut *mut drm_property_blob), (((((&raw mut (msb_arr))) as *mut [u8; 8])) as *mut core::ffi::c_void), (8u64), (((7 as i32)) as u32));
    sde_connector_register_event((((&raw mut (*(c_conn)).base)) as *mut drm_connector), (((4 as i32)) as u32), (Option::<unsafe extern "C" fn(u32, u32, *mut core::ffi::c_void, u32, u32, u32, u32) -> i32>::None), ((c_conn) as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 869
unsafe extern "C" fn sde_connector_handle_disp_recovery(mut event_idx: u32, mut instance_idx: u32, mut usr: *mut core::ffi::c_void, mut data0: u32, mut data1: u32, mut data2: u32, mut data3: u32) -> i32 {
    let mut c_conn: *mut sde_connector = ((usr) as *mut sde_connector);
    let mut rc: i32 = (0 as i32);
    if (!(!(c_conn).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    rc = sde_kms_handle_recovery((*(c_conn)).encoder);
    return rc;
}

// source line 885
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_connector_get_info(mut connector: *mut drm_connector, mut info: *mut msm_display_info) -> i32 {
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    if (((!(!(connector).is_null()))) || ((!(!(info).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument(s), conn %pK, info %pK\n\0".as_ptr()) as *const u8), ((b"sde_connector_get_info\0".as_ptr()) as *const u8), (892 as i32), connector, info) };
        return ((22 as i32)).wrapping_neg();
    }
    c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if (((!(!((*(c_conn)).display).is_null()))) || ((!((((*(c_conn)).ops).get_info).is_some())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]display info not supported for %pK\n\0".as_ptr()) as *const u8), ((b"sde_connector_get_info\0".as_ptr()) as *const u8), (900 as i32), (*(c_conn)).display) };
        return ((22 as i32)).wrapping_neg();
    }
    return ((((*(c_conn)).ops).get_info).unwrap_unchecked())((((&raw mut (*(c_conn)).base)) as *mut drm_connector), info, (*(c_conn)).display);
}

// source line 907
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_connector_schedule_status_work(mut connector: *mut drm_connector, mut en: bool) {
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut info: msm_display_info = core::mem::zeroed::<msm_display_info>();
    c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if (!(!(c_conn).is_null())) {
        return;
    }
    if ((((en) as i32)) == ((((*(c_conn)).esd_status_check) as i32))) {
        return;
    }
    sde_connector_get_info(connector, (((&raw mut (info))) as *mut msm_display_info));
    if (((((*(c_conn)).ops).check_status).is_some()) && (((((info).capabilities) & ((((16 as i32)) as u32)))) != 0)) {
        if en {
            let mut interval: u32 = 0 as u32;
            let mut dsi_display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
            let mut esd_config: *mut drm_panel_esd_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_panel_esd_config);
            if (((*(c_conn)).connector_type) == ((16 as i32))) {
                dsi_display = (((*(c_conn)).display) as *mut dsi_display);
                if ((!(dsi_display).is_null()) && (!((*(dsi_display)).panel).is_null())) {
                    esd_config = (((&raw mut (*((*(dsi_display)).panel)).esd_config)) as *mut drm_panel_esd_config);
                }
            }
            if !(esd_config).is_null() {
                interval = (if ((*(esd_config)).esd_status_interval) != 0 { (*(esd_config)).esd_status_interval } else { (((5000 as i32)) as u32) });
            } else {
                interval = (if ((*(c_conn)).esd_status_interval) != 0 { (*(c_conn)).esd_status_interval } else { (((5000 as i32)) as u32) });
            }
            schedule_delayed_work((((&raw mut (*(c_conn)).status_work)) as *mut delayed_work), msecs_to_jiffies(interval));
            (*(c_conn)).esd_status_check = ((1 as i32)) != 0;
        } else {
            cancel_delayed_work_sync((((&raw mut (*(c_conn)).status_work)) as *mut delayed_work));
            (*(c_conn)).esd_status_check = ((0 as i32)) != 0;
        }
    }
}

// source line 967
unsafe extern "C" fn _sde_connector_update_power_locked(mut c_conn: *mut sde_connector) -> i32 {
    let mut connector: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut display: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut set_power: Option<unsafe extern "C" fn(*mut drm_connector, i32, *mut core::ffi::c_void) -> i32> = (Option::<unsafe extern "C" fn(*mut drm_connector, i32, *mut core::ffi::c_void) -> i32>::None);
    let mut mode: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    let mut trace_buf: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    if (!(!(c_conn).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    connector = (((&raw mut (*(c_conn)).base)) as *mut drm_connector);
    match (((*(c_conn)).dpms_mode) as i128) {
        0 => '__kf_sw_1: {
            mode = (*(c_conn)).lp_mode;
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            mode = (3 as i32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            mode = (4 as i32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            mode = (5 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            mode = (*(c_conn)).lp_mode;
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]conn %d dpms set to unrecognized mode %d\n\0".as_ptr()) as *const u8), ((b"_sde_connector_update_power_locked\0".as_ptr()) as *const u8), (997 as i32), ((*(connector)).base).id, mode) };
            break '__kf_sw_1;
        },
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_connector_update_power_locked\0".as_ptr()) as *const u8), (1001 as i32), ((-1i128) as i32), ((*(connector)).base).id, (*(c_conn)).dpms_mode, (*(c_conn)).lp_mode, mode, (3235823343 as u32));
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"conn %d - dpms %d, lp %d, panel %d\n\0".as_ptr()) as *const u8), ((*(connector)).base).id, (*(c_conn)).dpms_mode, (*(c_conn)).lp_mode, mode);
        } else {
            (0 as i32);
        }
    }
    snprintf((((&raw mut (trace_buf))) as *mut u8), (64u64), ((b"set_power:%s\0".as_ptr()) as *const u8), get_display_power_mode_name(mode));
    trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), (((((&raw mut (trace_buf))) as *mut u8)) as *const u8), (0 as i32));
    if ((((mode) != ((*(c_conn)).last_panel_power_mode))) && ((((*(c_conn)).ops).set_power).is_some())) {
        display = (*(c_conn)).display;
        set_power = ((*(c_conn)).ops).set_power;
        mutex_unlock((((&raw mut (*(c_conn)).lock)) as *mut mutex));
        rc = ((set_power).unwrap_unchecked())(connector, mode, display);
        mutex_lock((((&raw mut (*(c_conn)).lock)) as *mut mutex));
    }
    (*(c_conn)).last_panel_power_mode = mode;
    if ((mode) == ((0 as i32))) {
        (*(c_conn)).vrr_cmd_state = (((1 as i32)) as u32);
    } else {
        if ((mode) == ((5 as i32))) {
            (*(c_conn)).vrr_cmd_state = (((2 as i32)) as u32);
        }
    }
    mutex_unlock((((&raw mut (*(c_conn)).lock)) as *mut mutex));
    if ((mode) != ((0 as i32))) {
        sde_connector_schedule_status_work(connector, ((0 as i32)) != 0);
    } else {
        sde_connector_schedule_status_work(connector, ((1 as i32)) != 0);
    }
    mutex_lock((((&raw mut (*(c_conn)).lock)) as *mut mutex));
    trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), (((((&raw mut (trace_buf))) as *mut u8)) as *const u8), (0 as i32));
    return rc;
}

// source line 1038
unsafe extern "C" fn _sde_connector_update_dimming_bl_lut(mut c_conn: *mut sde_connector, mut c_state: *mut sde_connector_state) -> i32 {
    let mut is_dirty: bool = false;
    let mut sz: u64 = (0 as u64);
    let mut dsi_display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut bl_config: *mut dsi_backlight_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_backlight_config);
    let mut rc: i32 = (0 as i32);
    if (((!(!(c_conn).is_null()))) || ((!(!(c_state).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arguments\n\0".as_ptr()) as *const u8), ((b"_sde_connector_update_dimming_bl_lut\0".as_ptr()) as *const u8), (1048 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    dsi_display = _sde_connector_get_display(c_conn);
    if (!(!(dsi_display).is_null())) {
        return (0 as i32);
    }
    if (((!(!(dsi_display).is_null()))) || ((!(!((*(dsi_display)).panel).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Invalid params(s) dsi_display %pK, panel %pK\n\0".as_ptr()) as *const u8), ((b"_sde_connector_update_dimming_bl_lut\0".as_ptr()) as *const u8), (1059 as i32), dsi_display, (if !(dsi_display).is_null() { (*(dsi_display)).panel } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_panel) })) };
        return ((22 as i32)).wrapping_neg();
    }
    is_dirty = msm_property_is_dirty((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), (((&raw mut (*(c_state)).property_state)) as *mut msm_property_state), (((8 as i32)) as u32));
    if (!(is_dirty)) {
        return ((61 as i32)).wrapping_neg();
    }
    bl_config = (((&raw mut (*((*(dsi_display)).panel)).bl_config)) as *mut dsi_backlight_config);
    (*(bl_config)).dimming_bl_lut = ((msm_property_get_blob((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), (((&raw mut (*(c_state)).property_state)) as *mut msm_property_state), (((&raw mut (sz))) as *mut u64), (((8 as i32)) as u32))) as *mut drm_msm_dimming_bl_lut);
    rc = ((((*(c_conn)).ops).set_backlight).unwrap_unchecked())((((&raw mut (*(c_conn)).base)) as *mut drm_connector), ((dsi_display) as *mut core::ffi::c_void), (*(bl_config)).bl_level);
    if (!((rc) != 0)) {
        (*(c_conn)).unset_bl_level = (0 as u32);
    }
    return (0 as i32);
}

// source line 1080
unsafe extern "C" fn _sde_connector_update_dimming_ctrl(mut c_conn: *mut sde_connector, mut c_state: *mut sde_connector_state, mut val: u64) -> i32 {
    let mut dsi_display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut bl_config: *mut dsi_backlight_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_backlight_config);
    let mut prev: bool = false;
    let mut curr: bool = (val) != 0;
    if (((!(!(c_conn).is_null()))) || ((!(!(c_state).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arguments\n\0".as_ptr()) as *const u8), ((b"_sde_connector_update_dimming_ctrl\0".as_ptr()) as *const u8), (1088 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    dsi_display = _sde_connector_get_display(c_conn);
    if (!(!(dsi_display).is_null())) {
        return (0 as i32);
    }
    if (((!(!(dsi_display).is_null()))) || ((!(!((*(dsi_display)).panel).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Invalid params(s) dsi_display %pK, panel %pK\n\0".as_ptr()) as *const u8), ((b"_sde_connector_update_dimming_ctrl\0".as_ptr()) as *const u8), (1099 as i32), dsi_display, (if !(dsi_display).is_null() { (*(dsi_display)).panel } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_panel) })) };
        return ((22 as i32)).wrapping_neg();
    }
    bl_config = (((&raw mut (*((*(dsi_display)).panel)).bl_config)) as *mut dsi_backlight_config);
    prev = ((((*(bl_config)).dimming_status) & ((((1 as i32)) as u32)))) != 0;
    if ((((curr) as i32)) == (((prev) as i32))) {
        return (0 as i32);
    }
    if (val) != 0 {
        { let __lp = ((&raw mut (*(bl_config)).dimming_status)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
    } else {
        { let __lp = ((&raw mut (*(bl_config)).dimming_status)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((1 as i32)))) as u32))); *__lp = __nv; __nv };
    }
    (*(bl_config)).user_disable_notification = ((0 as i32)) != 0;
    sde_dimming_bl_notify(c_conn, bl_config);
    if (!((val) != 0)) {
        (*(bl_config)).user_disable_notification = ((1 as i32)) != 0;
    }
    return (0 as i32);
}

// source line 1121
unsafe extern "C" fn _sde_connector_update_dimming_min_bl(mut c_conn: *mut sde_connector, mut c_state: *mut sde_connector_state, mut val: u64) -> i32 {
    let mut dsi_display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut bl_config: *mut dsi_backlight_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_backlight_config);
    let mut tmp: u32 = (0 as u32);
    if (((!(!(c_conn).is_null()))) || ((!(!(c_state).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arguments\n\0".as_ptr()) as *const u8), ((b"_sde_connector_update_dimming_min_bl\0".as_ptr()) as *const u8), (1129 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    dsi_display = _sde_connector_get_display(c_conn);
    if (!(!(dsi_display).is_null())) {
        return (0 as i32);
    }
    if (((!(!(dsi_display).is_null()))) || ((!(!((*(dsi_display)).panel).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Invalid params(s) dsi_display %pK, panel %pK\n\0".as_ptr()) as *const u8), ((b"_sde_connector_update_dimming_min_bl\0".as_ptr()) as *const u8), (1140 as i32), dsi_display, (if !(dsi_display).is_null() { (*(dsi_display)).panel } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_panel) })) };
        return ((22 as i32)).wrapping_neg();
    }
    bl_config = (((&raw mut (*((*(dsi_display)).panel)).bl_config)) as *mut dsi_backlight_config);
    tmp = ((val) as u32);
    if ((tmp) == ((*(bl_config)).dimming_min_bl)) {
        return (0 as i32);
    }
    (*(bl_config)).dimming_min_bl = tmp;
    { let __lp = ((&raw mut (*(bl_config)).dimming_status)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
    sde_dimming_bl_notify(c_conn, bl_config);
    { let __lp = ((&raw mut (*(bl_config)).dimming_status)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((2 as i32)))) as u32))); *__lp = __nv; __nv };
    return (0 as i32);
}

// source line 1156
unsafe extern "C" fn _sde_connector_update_bl_scale(mut c_conn: *mut sde_connector) -> i32 {
    let mut dsi_display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut bl_config: *mut dsi_backlight_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_backlight_config);
    let mut rc: i32 = (0 as i32);
    if (!(!(c_conn).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Invalid params sde_connector null\n\0".as_ptr()) as *const u8), ((b"_sde_connector_update_bl_scale\0".as_ptr()) as *const u8), (1163 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    dsi_display = _sde_connector_get_display(c_conn);
    if (!(!(dsi_display).is_null())) {
        return (0 as i32);
    }
    if (((!(!(dsi_display).is_null()))) || ((!(!((*(dsi_display)).panel).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Invalid params(s) dsi_display %pK, panel %pK\n\0".as_ptr()) as *const u8), ((b"_sde_connector_update_bl_scale\0".as_ptr()) as *const u8), (1174 as i32), dsi_display, (if !(dsi_display).is_null() { (*(dsi_display)).panel } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_panel) })) };
        return ((22 as i32)).wrapping_neg();
    }
    bl_config = (((&raw mut (*((*(dsi_display)).panel)).bl_config)) as *mut dsi_backlight_config);
    (*(bl_config)).bl_scale = (if (((*(c_conn)).bl_scale) > ((((1024 as i32)) as u32))) { (((1024 as i32)) as u32) } else { (*(c_conn)).bl_scale });
    (*(bl_config)).bl_scale_sv = (if (((*(c_conn)).bl_scale_sv) > ((((65535 as i32)) as u32))) { (((65535 as i32)) as u32) } else { (*(c_conn)).bl_scale_sv });
    (0 as i32);
    if (!((*(c_conn)).allow_bl_update)) {
        (*(c_conn)).unset_bl_level = (*(bl_config)).bl_level;
        return (0 as i32);
    }
    if ((*(c_conn)).unset_bl_level) != 0 {
        (*(bl_config)).bl_level = (*(c_conn)).unset_bl_level;
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"bl_scale = %u, bl_scale_sv = %u, bl_level = %u\n\0".as_ptr()) as *const u8), (*(bl_config)).bl_scale, (*(bl_config)).bl_scale_sv, (*(bl_config)).bl_level);
        } else {
            (0 as i32);
        }
    }
    rc = ((((*(c_conn)).ops).set_backlight).unwrap_unchecked())((((&raw mut (*(c_conn)).base)) as *mut drm_connector), ((dsi_display) as *mut core::ffi::c_void), (*(bl_config)).bl_level);
    if (!((rc) != 0)) {
        sde_dimming_bl_notify(c_conn, bl_config);
    }
    (*(c_conn)).unset_bl_level = (0 as u32);
    return rc;
}

// source line 1214
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_connector_set_colorspace(mut c_conn: *mut sde_connector) {
    let mut rc: i32 = (0 as i32);
    if (((*(c_conn)).ops).set_colorspace).is_some() {
        rc = ((((*(c_conn)).ops).set_colorspace).unwrap_unchecked())((((&raw mut (*(c_conn)).base)) as *mut drm_connector), (*(c_conn)).display);
    }
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]conn%d cannot apply new colorspace %d\n\0".as_ptr()) as *const u8), ((b"sde_connector_set_colorspace\0".as_ptr()) as *const u8), (1223 as i32), (if !(c_conn).is_null() { (((*(c_conn)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), rc) };
    }
}

// source line 1227
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_connector_set_vrr_params(mut connector: *mut drm_connector) {
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut c_state: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    let mut drm_enc: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut frame_interval: u32 = (0 as u32);
    let mut usecase_idx: u32 = (0 as u32);
    let mut frame_interval_ns: u64 = (0 as u64);
    let mut frame_interval_updated: bool = ((0 as i32)) != 0;
    let mut usecase_idx_updated: bool = ((0 as i32)) != 0;
    let mut new_freq_pattern: *mut msm_freq_step_pattern = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_freq_step_pattern);
    let mut old_freq_pattern: *mut msm_freq_step_pattern = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_freq_step_pattern);
    if (!(!(connector).is_null())) {
        return;
    }
    c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if (!(((*(c_conn)).vrr_caps).vrr_support)) {
        return;
    }
    c_state = { {
}
((((((((*(connector)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
    if ((!((*(connector)).state).is_null()) && (!((*((*(connector)).state)).best_encoder).is_null())) {
        drm_enc = (*((*(connector)).state)).best_encoder;
    } else {
        drm_enc = (*(connector)).encoder;
    }
    if (((((((*(c_conn)).vrr_caps).video_mrr_support) as i32)) != 0) && ((!((drm_mode_vrefresh(((((*(c_state)).msm_mode).base) as *const drm_display_mode))) != 0)))) {
        frame_interval_ns = (({ let __a: i64 = (1000000000 as i64); let __b: i64 = ((drm_mode_vrefresh(((((*(c_state)).msm_mode).base) as *const drm_display_mode))) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
    } else {
        frame_interval_ns = (if ((!(((*(c_conn)).base).state).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
(((((((((*(c_conn)).base).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((40 as i32)) as isize))).value } else { (0 as u64) });
    }
    if (((!(((*(c_conn)).apply_vrr) != 0))) && ((frame_interval_ns) != 0)) {
        (*(c_conn)).apply_vrr = (((1 as i32)) as u32);
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_connector_set_vrr_params\0".as_ptr()) as *const u8), (1260 as i32), ((-1i128) as i32), (13107 as i32), (*(c_conn)).apply_vrr, (3235823343 as u32));
    }
    if (!((frame_interval_ns) != 0)) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"VRR not supported\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        return;
    }
    frame_interval = (((({ let __a: u64 = (((1000000000 as i64)) as u64); let __b: u64 = frame_interval_ns; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((1000 as i32)) as u64)))) as u32);
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_connector_set_vrr_params\0".as_ptr()) as *const u8), (1269 as i32), ((-1i128) as i32), frame_interval, (3235823343 as u32));
    if ((frame_interval) != ((*(c_conn)).frame_interval)) {
        frame_interval_updated = ((1 as i32)) != 0;
        (*(c_conn)).frame_interval = frame_interval;
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"frame_interval%d\n\0".as_ptr()) as *const u8), (*(c_conn)).frame_interval);
            } else {
                (0 as i32);
            }
        }
    }
    usecase_idx = (((if ((!(((*(c_conn)).base).state).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
(((((((((*(c_conn)).base).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((41 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    if ((usecase_idx) != ((*(c_conn)).usecase_idx)) {
        usecase_idx_updated = ((1 as i32)) != 0;
        (*(c_conn)).usecase_idx = usecase_idx;
    }
    (*(c_conn)).freq_pattern_updated = ((0 as i32)) != 0;
    (*(c_conn)).freq_pattern_type_changed = ((0 as i32)) != 0;
    if (((((((usecase_idx_updated) as i32)) != 0) || ((((frame_interval_updated) as i32)) != 0))) || ((!(!((*(c_conn)).freq_pattern).is_null())))) {
        new_freq_pattern = sde_encoder_get_freq_pattern(drm_enc, (*(c_conn)).frame_interval, (*(c_conn)).usecase_idx);
        if (!(!(new_freq_pattern).is_null())) {
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_connector_set_vrr_params\0".as_ptr()) as *const u8), (1289 as i32), ((-1i128) as i32), (60333 as i32), frame_interval_ns, ((frame_interval_ns) >> (((32 as i32)) as u32)), (3235823343 as u32));
            return;
        }
        old_freq_pattern = (*(c_conn)).freq_pattern;
        if (!(!(old_freq_pattern).is_null())) {
            (*(c_conn)).freq_pattern = new_freq_pattern;
            (*(c_conn)).freq_pattern_updated = ((1 as i32)) != 0;
            (*(c_conn)).freq_pattern_type_changed = ((1 as i32)) != 0;
        } else {
            if (((((*(new_freq_pattern)).frame_interval) != ((*(old_freq_pattern)).frame_interval))) || ((((*(new_freq_pattern)).usecase_idx) != ((*(old_freq_pattern)).usecase_idx)))) {
                (*(c_conn)).freq_pattern = new_freq_pattern;
                (*(c_conn)).freq_pattern_updated = ((1 as i32)) != 0;
                if (((((*(new_freq_pattern)).needs_ap_refresh) as i32)) != ((((*(old_freq_pattern)).needs_ap_refresh) as i32))) {
                    (*(c_conn)).freq_pattern_type_changed = ((1 as i32)) != 0;
                }
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_connector_set_vrr_params\0".as_ptr()) as *const u8), (1308 as i32), ((-1i128) as i32), (*(new_freq_pattern)).frame_interval, (*(old_freq_pattern)).frame_interval, (*(new_freq_pattern)).usecase_idx, (*(old_freq_pattern)).usecase_idx, (3235823343 as u32));
            }
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_connector_set_vrr_params\0".as_ptr()) as *const u8), (1314 as i32), ((-1i128) as i32), ((*(connector)).base).id, frame_interval_ns, ((frame_interval_ns) >> (((32 as i32)) as u32)), ((usecase_idx_updated) as i32), ((frame_interval_updated) as i32), (((*(c_conn)).freq_pattern_updated) as i32), (((*(c_conn)).freq_pattern_type_changed) as i32), (*(c_conn)).apply_vrr, (3235823343 as u32));
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"usecase_update:%d FI_updated:%d usecase:%d FI:%d pattern_updated %d %d\n\0".as_ptr()) as *const u8), ((usecase_idx_updated) as i32), ((frame_interval_updated) as i32), usecase_idx, frame_interval, (((*(c_conn)).freq_pattern_updated) as i32), (((*(c_conn)).freq_pattern_type_changed) as i32));
        } else {
            (0 as i32);
        }
    }
}

// source line 1321
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_connector_set_qsync_params(mut connector: *mut drm_connector) {
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut c_state: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    let mut qsync_propval: u32 = (0 as u32);
    let mut ept_fps: u32 = (0 as u32);
    let mut prop_dirty: bool = false;
    if (!(!(connector).is_null())) {
        return;
    }
    c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    c_state = { {
}
((((((((*(connector)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
    (*(c_conn)).qsync_updated = ((0 as i32)) != 0;
    prop_dirty = msm_property_is_dirty((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), (((&raw mut (*(c_state)).property_state)) as *mut msm_property_state), (((34 as i32)) as u32));
    if prop_dirty {
        qsync_propval = (((if ((!(((*(c_conn)).base).state).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
(((((((((*(c_conn)).base).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((34 as i32)) as isize))).value } else { (0 as u64) })) as u32);
        if ((qsync_propval) != ((*(c_conn)).qsync_mode)) {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"updated qsync mode %d -> %d\n\0".as_ptr()) as *const u8), (*(c_conn)).qsync_mode, qsync_propval);
                } else {
                    (0 as i32);
                }
            }
            (*(c_conn)).qsync_updated = ((1 as i32)) != 0;
            (*(c_conn)).qsync_mode = qsync_propval;
        }
    }
    prop_dirty = msm_property_is_dirty((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), (((&raw mut (*(c_state)).property_state)) as *mut msm_property_state), (((37 as i32)) as u32));
    if prop_dirty {
        (*(c_conn)).qsync_updated = ((1 as i32)) != 0;
    }
    prop_dirty = msm_property_is_dirty((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), (((&raw mut (*(c_state)).property_state)) as *mut msm_property_state), (((39 as i32)) as u32));
    if prop_dirty {
        ept_fps = (((if ((!(((*(c_conn)).base).state).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
(((((((((*(c_conn)).base).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((39 as i32)) as isize))).value } else { (0 as u64) })) as u32);
        if ((ept_fps) != ((*(c_conn)).ept_fps)) {
            (*(c_conn)).qsync_updated = ((1 as i32)) != 0;
            (*(c_conn)).ept_fps = ept_fps;
        }
    }
    if (((((((((*(c_conn)).vrr_caps).arp_support) as i32)) != 0) || ((((((*(c_conn)).vrr_caps).video_psr_support) as i32)) != 0))) && ((((*(c_conn)).qsync_mode) != ((((1 as i32)) as u32))))) {
        (*(c_conn)).qsync_mode = (((1 as i32)) as u32);
        (*(c_conn)).qsync_updated = ((1 as i32)) != 0;
    }
}

// source line 1372
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_connector_complete_qsync_commit(mut conn: *mut drm_connector, mut params: *mut msm_display_conn_params) {
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    if (((!(!(conn).is_null()))) || ((!(!(params).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params\n\0".as_ptr()) as *const u8), ((b"sde_connector_complete_qsync_commit\0".as_ptr()) as *const u8), (1378 as i32)) };
        return;
    }
    c_conn = { {
}
(((((((conn) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if ((((!(c_conn).is_null()) && (((((*(c_conn)).qsync_updated) as i32)) != 0))) && ((((*(c_conn)).qsync_mode) == ((((2 as i32)) as u32))))) {
        (*(params)).qsync_mode = { let __lp = ((&raw mut (*(c_conn)).qsync_mode)) as *mut u32; let __v: u32 = (0 as u32); *__lp = __v; __v };
        (*(params)).qsync_update = ((1 as i32)) != 0;
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_connector_complete_qsync_commit\0".as_ptr()) as *const u8), (1389 as i32), ((-1i128) as i32), ((*(conn)).base).id, (*(c_conn)).qsync_mode, (3235823343 as u32));
    }
}

// source line 1393
unsafe extern "C" fn _sde_connector_update_hdr_metadata(mut c_conn: *mut sde_connector, mut c_state: *mut sde_connector_state) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((*(c_conn)).ops).config_hdr).is_some() {
        rc = ((((*(c_conn)).ops).config_hdr).unwrap_unchecked())((((&raw mut (*(c_conn)).base)) as *mut drm_connector), (*(c_conn)).display, c_state);
    }
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]conn%d cannot apply hdr metadata %d\n\0".as_ptr()) as *const u8), ((b"_sde_connector_update_hdr_metadata\0".as_ptr()) as *const u8), (1403 as i32), (if !(c_conn).is_null() { (((*(c_conn)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), rc) };
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"conn%d updated hdr metadata: %d\n\0".as_ptr()) as *const u8), (if !(c_conn).is_null() { (((*(c_conn)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), rc);
        } else {
            (0 as i32);
        }
    }
    return rc;
}

// source line 1409
unsafe extern "C" fn _sde_connector_update_dirty_properties(mut connector: *mut drm_connector) -> i32 {
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut c_state: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    let mut idx: i32 = 0 as i32;
    let mut b_lvl: u32 = 0 as u32;
    if (!(!(connector).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument\n\0".as_ptr()) as *const u8), ((b"_sde_connector_update_dirty_properties\0".as_ptr()) as *const u8), (1418 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    c_state = { {
}
((((((((*(connector)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
    mutex_lock((((&raw mut ((*(c_conn)).property_info).property_lock)) as *mut mutex));
    '__kf_loop_1: while (({ let __v: i32 = msm_property_pop_dirty((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), (((&raw mut (*(c_state)).property_state)) as *mut msm_property_state)); idx = __v; __v }) >= ((0 as i32))) {
        match ((idx) as i128) {
            32 => '__kf_sw_2: {
                mutex_lock((((&raw mut (*(c_conn)).lock)) as *mut mutex));
                (*(c_conn)).lp_mode = (((if ((!((*(connector)).state).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
((((((((*(connector)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((32 as i32)) as isize))).value } else { (0 as u64) })) as i32);
                _sde_connector_update_power_locked(c_conn);
                mutex_unlock((((&raw mut (*(c_conn)).lock)) as *mut mutex));
                break '__kf_sw_2;
            },
            6 => '__kf_sw_2: {
                _sde_connector_update_hdr_metadata(c_conn, c_state);
                break '__kf_sw_2;
            },
            28 => '__kf_sw_2: {
                b_lvl = (((if ((!((*(connector)).state).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
((((((((*(connector)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((28 as i32)) as isize))).value } else { (0 as u64) })) as u32);
                backlight_device_set_brightness((*(c_conn)).bl_device, ((b_lvl) as u64));
                break '__kf_sw_2;
            },
            _ => '__kf_sw_2: {
                break '__kf_sw_2;
            },
        }
    }
    mutex_unlock((((&raw mut ((*(c_conn)).property_info).property_lock)) as *mut mutex));
    if (*(c_conn)).colorspace_updated {
        (*(c_conn)).colorspace_updated = ((0 as i32)) != 0;
        sde_connector_set_colorspace(c_conn);
    }
    if ((((((*(c_conn)).bl_scale_dirty) as i32)) != 0) || (((*(c_conn)).unset_bl_level) != 0)) {
        _sde_connector_update_bl_scale(c_conn);
        (*(c_conn)).bl_scale_dirty = ((0 as i32)) != 0;
    }
    return (0 as i32);
}

// source line 1469
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_connector_get_dyn_hdr_meta(mut connector: *mut drm_connector) -> *mut sde_connector_dyn_hdr_metadata {
    let mut c_state: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    if (!(!(connector).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_dyn_hdr_metadata);
    }
    c_state = { {
}
((((((((*(connector)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
    return (((&raw mut (*(c_state)).dyn_hdr_meta)) as *mut sde_connector_dyn_hdr_metadata);
}

// source line 1481
unsafe extern "C" fn sde_connector_power_on_off_frame(mut connector: *mut drm_connector) -> bool {
    let mut lp_mode: i32 = 0 as i32;
    lp_mode = (((if ((!((*(connector)).state).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
((((((((*(connector)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((32 as i32)) as isize))).value } else { (0 as u64) })) as i32);
    if ((lp_mode) == ((5 as i32))) {
        return ((1 as i32)) != 0;
    }
    if ((((!((*(connector)).state).is_null()) && (!((*((*(connector)).state)).crtc).is_null()))) && ((((sde_crtc_is_power_on_frame((*((*(connector)).state)).crtc)) as i32)) != 0)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1496
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_connector_check_update_vhm_cmd(mut connector: *mut drm_connector) -> i32 {
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut freq_pattern: *mut msm_freq_step_pattern = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_freq_step_pattern);
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    let mut vm_req: u32 = 0 as u32;
    let mut cmd_bit_mask: u64 = (0 as u64);
    let mut rc: i32 = (0 as i32);
    if (!(!(connector).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument, conn %d\n\0".as_ptr()) as *const u8), ((b"sde_connector_check_update_vhm_cmd\0".as_ptr()) as *const u8), (1506 as i32), ((((connector) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector)))) as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    sde_enc = { {
}
((((((((*(c_conn)).encoder) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    if !(sde_enc).is_null() {
        ((*(sde_enc)).vrr_info).vhm_cmd_in_progress = (0 as u32);
    }
    vm_req = (((if ((!({ {
}
((((((((*((*(sde_enc)).crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) }).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
((((((((*((*(sde_enc)).crtc)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_crtc_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((24 as i32)) as isize))).value } else { (0 as u64) })) as u32);
    if ((vm_req) == ((((1 as i32)) as u32))) {
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_connector_check_update_vhm_cmd\0".as_ptr()) as *const u8), (1519 as i32), ((-1i128) as i32), vm_req, (3235823343 as u32));
        return (0 as i32);
    }
    if (sde_encoder_in_cont_splash((*(connector)).encoder)) != 0 {
        return (0 as i32);
    }
    if (!(!((*(c_conn)).freq_pattern).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]frequency pattern is NULL but update is true\n\0".as_ptr()) as *const u8), ((b"sde_connector_check_update_vhm_cmd\0".as_ptr()) as *const u8), (1527 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_connector_check_update_vhm_cmd\0".as_ptr()) as *const u8), (1532 as i32), ((-1i128) as i32), (*(c_conn)).vrr_cmd_state, (((*(c_conn)).freq_pattern_updated) as i32), (13107 as i32), (3235823343 as u32));
    mutex_lock((((&raw mut ((*(c_conn)).bl_vrr).bl_lock)) as *mut mutex));
    freq_pattern = (*(c_conn)).freq_pattern;
    if (((((((*(c_conn)).vrr_cmd_state) == ((((1 as i32)) as u32)))) || ((((*(c_conn)).vrr_cmd_state) == ((((5 as i32)) as u32)))))) || ((((sde_encoder_is_self_refresh_completed(sde_enc)) as i32)) != 0)) {
        if (!(sde_connector_power_on_off_frame(connector))) {
            (*(c_conn)).freq_pattern_updated = ((1 as i32)) != 0;
            (*(c_conn)).freq_pattern_type_changed = ((1 as i32)) != 0;
            (*(c_conn)).vrr_cmd_state = (0 as u32);
        }
    }
    if (*(c_conn)).freq_pattern_updated {
        { let __old = cmd_bit_mask; let __nv = (__old | ((((1 as u64)) << (((((((28 as i32)) as u32)).wrapping_add((*(freq_pattern)).frame_pattern_seq_idx))) as u32)))); cmd_bit_mask = __nv; __nv };
    }
    if ((((((*(c_conn)).freq_pattern_type_changed) as i32)) != 0) && (((((*(freq_pattern)).needs_ap_refresh) as i32)) != 0)) {
        { let __old = cmd_bit_mask; let __nv = (__old | ((137438953472 as u64))); cmd_bit_mask = __nv; __nv };
    } else {
        if ((((((*(c_conn)).freq_pattern_type_changed) as i32)) != 0) && ((!((*(freq_pattern)).needs_ap_refresh)))) {
            { let __old = cmd_bit_mask; let __nv = (__old | ((68719476736 as u64))); cmd_bit_mask = __nv; __nv };
        }
    }
    if (cmd_bit_mask) != 0 {
        rc = sde_connector_update_cmd(connector, cmd_bit_mask, ((1 as i32)) != 0);
        if !(sde_enc).is_null() {
            ((*(sde_enc)).vrr_info).vhm_cmd_in_progress = (((1 as i32)) as u32);
        }
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_connector_check_update_vhm_cmd\0".as_ptr()) as *const u8), (1564 as i32), ((-1i128) as i32), (17476 as i32), rc, ((cmd_bit_mask) >> (((32 as i32)) as u32)), cmd_bit_mask, (*(freq_pattern)).frame_pattern_seq_idx, (*(freq_pattern)).frame_interval, (((*(c_conn)).freq_pattern_type_changed) as i32), (((*(freq_pattern)).needs_ap_refresh) as i32), (*(c_conn)).vrr_cmd_state, (((*(c_conn)).freq_pattern_updated) as i32), (3235823343 as u32));
    (*(c_conn)).freq_pattern_updated = ((0 as i32)) != 0;
    (*(c_conn)).freq_pattern_type_changed = ((0 as i32)) != 0;
    mutex_unlock((((&raw mut ((*(c_conn)).bl_vrr).bl_lock)) as *mut mutex));
    return rc;
}

// source line 1573
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_connector_pre_kickoff(mut connector: *mut drm_connector) -> i32 {
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut c_state: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    let mut params: msm_display_kickoff_params = core::mem::zeroed::<msm_display_kickoff_params>();
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut rc: i32 = 0 as i32;
    '__lbl_end: {
        if (!(!(connector).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument\n\0".as_ptr()) as *const u8), ((b"sde_connector_pre_kickoff\0".as_ptr()) as *const u8), (1582 as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
        c_state = { {
}
((((((((*(connector)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
        if (!(!((*(c_conn)).display).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid connector display\n\0".as_ptr()) as *const u8), ((b"sde_connector_pre_kickoff\0".as_ptr()) as *const u8), (1589 as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        display = _sde_connector_get_display(c_conn);
        if (!(!(display).is_null())) {
            return (0 as i32);
        }
        if (((*(c_conn)).connector_type) == ((16 as i32))) {
            (*(display)).queue_cmd_waits = ((1 as i32)) != 0;
        }
        rc = _sde_connector_update_dirty_properties(connector);
        if (rc) != 0 {
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_connector_pre_kickoff\0".as_ptr()) as *const u8), (1607 as i32), ((-1i128) as i32), ((*(connector)).base).id, (60333 as i32), (3235823343 as u32));
            break '__lbl_end;
        }
        if ((*(c_conn)).vrr_caps).video_psr_support {
            rc = sde_connector_check_update_vhm_cmd(connector);
            if (rc) != 0 {
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_connector_pre_kickoff\0".as_ptr()) as *const u8), (1615 as i32), ((-1i128) as i32), ((*(connector)).base).id, (60333 as i32), (3235823343 as u32));
            }
        }
        if (((((((msm_is_mode_seamless_vrr((((((&raw mut (*(c_state)).msm_mode)) as *mut msm_display_mode)) as *const msm_display_mode))) as i32)) != 0) && ((((((((*(c_conn)).ops).check_cmd_defined).unwrap_unchecked())((*(c_conn)).display, (((40 as i32)) as u32))) as i32)) != 0))) && ((!(((*(c_conn)).vrr_caps).video_psr_support)))) {
            rc = sde_connector_update_cmd(connector, (1099511627776 as u64), ((1 as i32)) != 0);
            if (rc) != 0 {
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_connector_pre_kickoff\0".as_ptr()) as *const u8), (1624 as i32), ((-1i128) as i32), ((*(connector)).base).id, (60333 as i32), (3235823343 as u32));
            }
        }
        if (!((((*(c_conn)).ops).pre_kickoff).is_some())) {
            return (0 as i32);
        }
        (params).rois = (((&raw mut (*(c_state)).rois)) as *mut msm_roi_list);
        (params).hdr_meta = (((&raw mut (*(c_state)).hdr_meta)) as *mut drm_msm_ext_hdr_metadata);
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_connector_pre_kickoff\0".as_ptr()) as *const u8), (1633 as i32), (4 as i32), ((*(connector)).base).id, (3235823343 as u32));
        rc = ((((*(c_conn)).ops).pre_kickoff).unwrap_unchecked())(connector, (*(c_conn)).display, (((&raw mut (params))) as *mut msm_display_kickoff_params));
        mi_sde_connector_flat_fence(connector);
    } // label: end
    if (((*(c_conn)).connector_type) == ((16 as i32))) {
        (*(display)).queue_cmd_waits = ((0 as i32)) != 0;
    }
    return rc;
    0 as i32
}

// source line 1650
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_connector_prepare_commit(mut connector: *mut drm_connector) -> i32 {
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut c_state: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    let mut params: msm_display_conn_params = core::mem::zeroed::<msm_display_conn_params>();
    let mut drm_enc: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut rc: i32 = 0 as i32;
    if (!(!(connector).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument\n\0".as_ptr()) as *const u8), ((b"sde_connector_prepare_commit\0".as_ptr()) as *const u8), (1660 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    c_state = { {
}
((((((((*(connector)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
    drm_enc = (*(c_conn)).encoder;
    if (!(!((*(c_conn)).display).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid connector display\n\0".as_ptr()) as *const u8), ((b"sde_connector_prepare_commit\0".as_ptr()) as *const u8), (1668 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (!((((*(c_conn)).ops).prepare_commit).is_some())) {
        return (0 as i32);
    }
    memset((((((&raw mut (params))) as *mut msm_display_conn_params)) as *mut core::ffi::c_void), (0 as i32), (40u64));
    if (*(c_conn)).qsync_updated {
        (params).qsync_mode = (*(c_conn)).qsync_mode;
        (params).qsync_update = ((1 as i32)) != 0;
    }
    display = (((*(c_conn)).display) as *mut dsi_display);
    rc = ((((*(c_conn)).ops).prepare_commit).unwrap_unchecked())((*(c_conn)).display, (((&raw mut (params))) as *mut msm_display_conn_params));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_connector_prepare_commit\0".as_ptr()) as *const u8), (1692 as i32), ((-1i128) as i32), ((*(connector)).base).id, (params).qsync_mode, (((params).qsync_update) as i32), rc, (3235823343 as u32));
    return rc;
}

// source line 1697
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_connector_trigger_cmd_self_refresh(mut connector: *mut drm_connector) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut sde_enc: *mut sde_encoder_virt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt);
    if (!(!(connector).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument, conn %d\n\0".as_ptr()) as *const u8), ((b"sde_connector_trigger_cmd_self_refresh\0".as_ptr()) as *const u8), (1704 as i32), ((((connector) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector)))) as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    sde_enc = { {
}
((((((((*(c_conn)).encoder) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_encoder_virt) };
    if (!(!(sde_enc).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid encoder, sde_enc %d\n\0".as_ptr()) as *const u8), ((b"sde_connector_trigger_cmd_self_refresh\0".as_ptr()) as *const u8), (1711 as i32), ((((sde_enc) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_encoder_virt)))) as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_connector_trigger_cmd_self_refresh\0".as_ptr()) as *const u8), (1715 as i32), ((-1i128) as i32), ((*(connector)).base).id, (3235823343 as u32));
    trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"cmd_self_refresh\0".as_ptr()) as *const u8), (0 as i32));
    if (((((((*(c_conn)).vrr_caps).video_psr_support) as i32)) != 0) && ((!(((((*(c_conn)).ops).check_cmd_defined).unwrap_unchecked())((*(c_conn)).display, (((39 as i32)) as u32)))))) {
        if (((*(sde_enc)).rc_state) != ((((4 as i32)) as u32))) {
            sde_encoder_handle_video_psr_self_refresh(sde_enc, ((0 as i32)) != 0);
        }
    } else {
        rc = sde_connector_update_cmd(connector, (549755813888 as u64), ((1 as i32)) != 0);
    }
    trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"cmd_self_refresh\0".as_ptr()) as *const u8), (0 as i32));
    return rc;
}

// source line 1732
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_connector_trigger_cmd_backlight_update(mut connector: *mut drm_connector) -> i32 {
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut rc: i32 = 0 as i32;
    '__lbl_end: {
        c_conn = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
        rc = (0 as i32);
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_connector_trigger_cmd_backlight_update\0".as_ptr()) as *const u8), (1737 as i32), ((-1i128) as i32), (4369 as i32), (3235823343 as u32));
        if (!(!(connector).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument, conn %d\n\0".as_ptr()) as *const u8), ((b"sde_connector_trigger_cmd_backlight_update\0".as_ptr()) as *const u8), (1739 as i32), ((((connector) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector)))) as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
        mutex_lock((((&raw mut ((*(c_conn)).bl_vrr).bl_lock)) as *mut mutex));
        rc = sde_connector_apply_incremental_bl(c_conn);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Incremental backlight apply failed\n\0".as_ptr()) as *const u8), ((b"sde_connector_trigger_cmd_backlight_update\0".as_ptr()) as *const u8), (1747 as i32)) };
            break '__lbl_end;
        }
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_connector_trigger_cmd_backlight_update\0".as_ptr()) as *const u8), (1751 as i32), ((-1i128) as i32), (8738 as i32), (if !((((&raw mut (*(c_conn)).base)) as *mut drm_connector)).is_null() { ((*((((&raw mut (*(c_conn)).base)) as *mut drm_connector))).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (3235823343 as u32));
    } // label: end
    mutex_unlock((((&raw mut ((*(c_conn)).bl_vrr).bl_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 1758
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_connector_trigger_cmd_backlight_sr(mut connector: *mut drm_connector) -> i32 {
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut rc: i32 = (0 as i32);
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_connector_trigger_cmd_backlight_sr\0".as_ptr()) as *const u8), (1763 as i32), ((-1i128) as i32), (4369 as i32), (3235823343 as u32));
    if (!(!(connector).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument, conn %d\n\0".as_ptr()) as *const u8), ((b"sde_connector_trigger_cmd_backlight_sr\0".as_ptr()) as *const u8), (1765 as i32), ((((connector) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector)))) as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if ((((((!(connector).is_null()) && (!((*(connector)).state).is_null()))) && (!((*((*(connector)).state)).crtc).is_null()))) && ((((sde_crtc_no_frame_in_progress((*((*(connector)).state)).crtc)) as i32)) != 0)) {
        rc = sde_connector_trigger_cmd_self_refresh(connector);
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_connector_trigger_cmd_backlight_sr\0".as_ptr()) as *const u8), (1774 as i32), ((-1i128) as i32), (13107 as i32), rc, (3235823343 as u32));
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_connector_trigger_cmd_backlight_sr\0".as_ptr()) as *const u8), (1777 as i32), ((-1i128) as i32), (8738 as i32), (if !((((&raw mut (*(c_conn)).base)) as *mut drm_connector)).is_null() { ((*((((&raw mut (*(c_conn)).base)) as *mut drm_connector))).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (3235823343 as u32));
    return rc;
}

// source line 1782
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_connector_update_cmd(mut connector: *mut drm_connector, mut cmd_bit_mask: u64, mut peripheral_flush: bool) -> i32 {
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut c_state: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    let mut params: msm_display_conn_params = core::mem::zeroed::<msm_display_conn_params>();
    let mut drm_enc: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut rc: i32 = 0 as i32;
    if (!(!(connector).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument\n\0".as_ptr()) as *const u8), ((b"sde_connector_update_cmd\0".as_ptr()) as *const u8), (1792 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    c_state = { {
}
((((((((*(connector)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
    drm_enc = (*(c_conn)).encoder;
    if (!(!((*(c_conn)).display).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid connector display\n\0".as_ptr()) as *const u8), ((b"sde_connector_update_cmd\0".as_ptr()) as *const u8), (1801 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (!((((*(c_conn)).ops).prepare_commit).is_some())) {
        return (0 as i32);
    }
    memset((((((&raw mut (params))) as *mut msm_display_conn_params)) as *mut core::ffi::c_void), (0 as i32), (40u64));
    if peripheral_flush {
        sde_encoder_update_periph_flush(drm_enc);
    }
    (params).cmd_bit_mask = cmd_bit_mask;
    (params).peripheral_flush = peripheral_flush;
    rc = ((((*(c_conn)).ops).process_dcs_cmd_bitmask).unwrap_unchecked())((*(c_conn)).display, (((&raw mut (params))) as *mut msm_display_conn_params));
    (*(c_conn)).last_vhm_cmd = cmd_bit_mask;
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_connector_update_cmd\0".as_ptr()) as *const u8), (1820 as i32), ((-1i128) as i32), ((*(connector)).base).id, (((params).cmd_bit_mask) >> (((32 as i32)) as u32)), (params).cmd_bit_mask, (((params).peripheral_flush) as i32), rc, (3235823343 as u32));
    return rc;
}

// source line 1825
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_connector_helper_bridge_disable(mut connector: *mut drm_connector) {
    let mut rc: i32 = 0 as i32;
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut poms_pending: bool = ((0 as i32)) != 0;
    let mut sde_kms: *mut sde_kms = sde_connector_get_kms(connector);
    if (!(!(sde_kms).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid kms\n\0".as_ptr()) as *const u8), ((b"sde_connector_helper_bridge_disable\0".as_ptr()) as *const u8), (1835 as i32)) };
        return;
    }
    trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"bridge_disable\0".as_ptr()) as *const u8), (0 as i32));
    c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if (((*(c_conn)).connector_type) == ((16 as i32))) {
        display = _sde_connector_get_display(c_conn);
        if (!(!(display).is_null())) {
            return;
        }
        poms_pending = (*(display)).poms_pending;
    }
    if (!(poms_pending)) {
        rc = _sde_connector_update_dirty_properties(connector);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]conn %d final pre kickoff failed %d\n\0".as_ptr()) as *const u8), ((b"sde_connector_helper_bridge_disable\0".as_ptr()) as *const u8), (1854 as i32), ((*(connector)).base).id, rc) };
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_connector_helper_bridge_disable\0".as_ptr()) as *const u8), (1855 as i32), ((-1i128) as i32), ((*(connector)).base).id, (60333 as i32), (3235823343 as u32));
        }
    }
    sde_connector_schedule_status_work(connector, ((0 as i32)) != 0);
    if (((((!(sde_in_trusted_vm(((sde_kms) as *const sde_kms))))) && (!((*(c_conn)).bl_device).is_null()))) && ((!(poms_pending)))) {
        ((*((*(c_conn)).bl_device)).props).power = (4 as i32);
        { let __lp = ((&raw mut ((*((*(c_conn)).bl_device)).props).state)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
        backlight_update_status((*(c_conn)).bl_device);
    }
    (*(c_conn)).allow_bl_update = ((0 as i32)) != 0;
    trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"bridge_disable\0".as_ptr()) as *const u8), (0 as i32));
    if (((((((*(c_conn)).vrr_caps).video_psr_support) as i32)) != 0) || ((((((*(c_conn)).vrr_caps).arp_support) as i32)) != 0)) {
        (*(c_conn)).qsync_mode = (0 as u32);
    }
}

// source line 1876
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_connector_helper_bridge_enable(mut connector: *mut drm_connector) {
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut sde_kms: *mut sde_kms = sde_connector_get_kms(connector);
    if (!(!(sde_kms).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid kms\n\0".as_ptr()) as *const u8), ((b"sde_connector_helper_bridge_enable\0".as_ptr()) as *const u8), (1884 as i32)) };
        return;
    }
    trace_tracing_mark_write((((66 as i32)) as u8), ((get_current()) as *const task_struct), ((b"bridge_enable\0".as_ptr()) as *const u8), (0 as i32));
    c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    display = _sde_connector_get_display(c_conn);
    if (!(!(display).is_null())) {
        return;
    }
    let mut initial_bl_handoff: bool = (!((*(c_conn)).initial_bl_restored));
    if ((((*((*(display)).panel)).bl_config).bl_update) == ((0 as u32))) {
        if (!((*(c_conn)).allow_bl_update)) {
            sde_encoder_wait_for_event((*(c_conn)).encoder, (((1 as i32)) as u32));
        }
    }
    (*(c_conn)).allow_bl_update = ((1 as i32)) != 0;
    (*(c_conn)).initial_bl_restored = ((1 as i32)) != 0;
    if (((((!(sde_in_trusted_vm(((sde_kms) as *const sde_kms))))) && (!((*(c_conn)).bl_device).is_null()))) && ((!((*(display)).poms_pending)))) {
        if (((!(initial_bl_handoff))) && (((((*((*((*(display)).panel)).cur_mode)).dsi_mode_flags) & ((((8 as i32)) as u32)))) != 0)) {
            (0 as i32);
        } else {
            if (((((((initial_bl_handoff) as i32)) != 0) && (((((*((*(c_conn)).bl_device)).props).brightness) == ((0 as i32)))))) && (((((*((*(display)).panel)).bl_config).brightness_init_level) > ((0 as u32))))) {
                ((*((*(c_conn)).bl_device)).props).brightness = ((((*((*(display)).panel)).bl_config).brightness_init_level) as i32);
            }
            ((*((*(c_conn)).bl_device)).props).power = (0 as i32);
            { let __lp = ((&raw mut ((*((*(c_conn)).bl_device)).props).state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((2 as i32)))) as u32))); *__lp = __nv; __nv };
            backlight_update_status((*(c_conn)).bl_device);
            if (((((((initial_bl_handoff) as i32)) != 0) && (((((*((*(c_conn)).bl_device)).props).brightness) > ((0 as i32)))))) && (((atomic_read((((((&raw mut ((*((*(display)).panel)).mi_cfg).brightness_clone)) as *mut atomic_t)) as *const atomic_t))) == ((0 as i32))))) {
                mi_dsi_panel_set_brightness_clone((*(display)).panel, ((((*((*(c_conn)).bl_device)).props).brightness) as u32));
            }
        }
    }
    if ((!(display).is_null()) && ((((mi_disp_lhbm_fod_enabled((*(display)).panel)) as i32)) != 0)) {
        mi_disp_lhbm_fod_allow_tx_lhbm(display, ((1 as i32)) != 0);
    }
    mi_dsi_display_wakeup_pending_doze_work(display);
    trace_tracing_mark_write((((69 as i32)) as u8), ((get_current()) as *const task_struct), ((b"bridge_enable\0".as_ptr()) as *const u8), (0 as i32));
}

// source line 1944
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_connector_helper_bridge_post_disable(mut connector: *mut drm_connector) {
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    (*(c_conn)).panel_dead = ((0 as i32)) != 0;
}

// source line 1989
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_connector_clk_ctrl(mut connector: *mut drm_connector, mut enable: bool, mut idle_pc: bool) -> i32 {
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut state: u32 = (((if (((enable) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u32);
    let mut rc: i32 = (0 as i32);
    if (!(!(connector).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid connector\n\0".as_ptr()) as *const u8), ((b"sde_connector_clk_ctrl\0".as_ptr()) as *const u8), (1997 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    display = _sde_connector_get_display(c_conn);
    if (!(!(display).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]null display\n\0".as_ptr()) as *const u8), ((b"sde_connector_clk_ctrl\0".as_ptr()) as *const u8), (2004 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(c_conn)).ops).idle_pc_ctrl).is_some() {
        ((((*(c_conn)).ops).idle_pc_ctrl).unwrap_unchecked())(((display) as *mut core::ffi::c_void), idle_pc);
    }
    if (((*(c_conn)).ops).clk_ctrl).is_some() {
        rc = ((((*(c_conn)).ops).clk_ctrl).unwrap_unchecked())(((display) as *mut core::ffi::c_void), (((3 as i32)) as u32), state);
    }
    return rc;
}

// source line 2017
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_connector_esync_clk_ctrl(mut connector: *mut drm_connector, mut enable: bool) -> i32 {
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut state: u32 = (((if (((enable) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u32);
    let mut rc: i32 = (0 as i32);
    if (!(!(connector).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid connector\n\0".as_ptr()) as *const u8), ((b"sde_connector_esync_clk_ctrl\0".as_ptr()) as *const u8), (2025 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    display = (((*(c_conn)).display) as *mut dsi_display);
    if ((!(display).is_null()) && ((((*(c_conn)).ops).clk_ctrl).is_some())) {
        rc = ((((*(c_conn)).ops).clk_ctrl).unwrap_unchecked())(((display) as *mut core::ffi::c_void), (((4 as i32)) as u32), state);
    }
    return rc;
}

// source line 2038
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_connector_osc_clk_ctrl(mut connector: *mut drm_connector, mut enable: bool) -> i32 {
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut state: u32 = (((if (((enable) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u32);
    let mut rc: i32 = (0 as i32);
    if (!(!(connector).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid connector\n\0".as_ptr()) as *const u8), ((b"sde_connector_osc_clk_ctrl\0".as_ptr()) as *const u8), (2046 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    display = (((*(c_conn)).display) as *mut dsi_display);
    if ((!(display).is_null()) && ((((*(c_conn)).ops).clk_ctrl).is_some())) {
        rc = ((((*(c_conn)).ops).clk_ctrl).unwrap_unchecked())(((display) as *mut core::ffi::c_void), (((8 as i32)) as u32), state);
    }
    return rc;
}

// source line 2059
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_connector_clk_get_rate_esync(mut connector: *mut drm_connector, mut intf_idx: u32, mut rate: *mut u64) -> i32 {
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut rc: i32 = (0 as i32);
    if (!(!(connector).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid connector\n\0".as_ptr()) as *const u8), ((b"sde_connector_clk_get_rate_esync\0".as_ptr()) as *const u8), (2067 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    display = (((*(c_conn)).display) as *mut dsi_display);
    if ((!(display).is_null()) && ((((*(c_conn)).ops).clk_get_rate).is_some())) {
        rc = ((((*(c_conn)).ops).clk_get_rate).unwrap_unchecked())(((display) as *mut core::ffi::c_void), (*(display)).clk_master_idx, (((4 as i32)) as u32), rate);
    }
    return rc;
}

// source line 2081
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_connector_destroy(mut connector: *mut drm_connector) {
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    if (!(!(connector).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid connector\n\0".as_ptr()) as *const u8), ((b"sde_connector_destroy\0".as_ptr()) as *const u8), (2086 as i32)) };
        return;
    }
    c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if !((*(c_conn)).sysfs_dev).is_null() {
        device_unregister((*(c_conn)).sysfs_dev);
    }
    sde_connector_schedule_status_work(connector, ((0 as i32)) != 0);
    if (((*(c_conn)).ops).pre_destroy).is_some() {
        ((((*(c_conn)).ops).pre_destroy).unwrap_unchecked())(connector, (*(c_conn)).display);
    }
    if !((*(c_conn)).blob_caps).is_null() {
        drm_property_blob_put((*(c_conn)).blob_caps);
    }
    if !((*(c_conn)).blob_hdr).is_null() {
        drm_property_blob_put((*(c_conn)).blob_hdr);
    }
    if !((*(c_conn)).blob_dither).is_null() {
        drm_property_blob_put((*(c_conn)).blob_dither);
    }
    if !((*(c_conn)).blob_mode_info).is_null() {
        drm_property_blob_put((*(c_conn)).blob_mode_info);
    }
    if !((*(c_conn)).blob_ext_hdr).is_null() {
        drm_property_blob_put((*(c_conn)).blob_ext_hdr);
    }
    if !((*(c_conn)).blob_mi_mode_info).is_null() {
        drm_property_blob_put((*(c_conn)).blob_mi_mode_info);
    }
    if !((*(c_conn)).cdev).is_null() {
        backlight_cdev_unregister((*(c_conn)).cdev);
    }
    if !((*(c_conn)).bl_device).is_null() {
        backlight_device_unregister((*(c_conn)).bl_device);
    }
    drm_connector_unregister(connector);
    mutex_destroy((((&raw mut (*(c_conn)).lock)) as *mut mutex));
    sde_fence_deinit((*(c_conn)).retire_fence);
    drm_connector_cleanup(connector);
    msm_property_destroy((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info));
    kfree(((c_conn) as *const core::ffi::c_void));
}

// source line 2133
unsafe extern "C" fn _sde_connector_destroy_fb(mut c_conn: *mut sde_connector, mut c_state: *mut sde_connector_state) {
    if (((!(!(c_state).is_null()))) || ((!(!((*(c_state)).out_fb).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid state %pK\n\0".as_ptr()) as *const u8), ((b"_sde_connector_destroy_fb\0".as_ptr()) as *const u8), (2137 as i32), c_state) };
        return;
    }
    drm_framebuffer_put((*(c_state)).out_fb);
    (*(c_state)).out_fb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_framebuffer);
    if !(c_conn).is_null() {
        ((*((((&raw mut (*(c_state)).property_values)) as *mut msm_property_value)).wrapping_offset(((12 as i32)) as isize))).value = msm_property_get_default((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), (((12 as i32)) as u32));
    } else {
        ((*((((&raw mut (*(c_state)).property_values)) as *mut msm_property_value)).wrapping_offset(((12 as i32)) as isize))).value = (((!((0 as i32)))) as u64);
    }
}

// source line 2152
unsafe extern "C" fn sde_connector_atomic_destroy_state(mut connector: *mut drm_connector, mut state: *mut drm_connector_state) {
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut c_state: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    if (!(!(state).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid state\n\0".as_ptr()) as *const u8), ((b"sde_connector_atomic_destroy_state\0".as_ptr()) as *const u8), (2159 as i32)) };
        return;
    }
    if !(connector).is_null() {
        c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    }
    c_state = { {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
    if !((*(c_state)).out_fb).is_null() {
        _sde_connector_destroy_fb(c_conn, c_state);
    }
    __drm_atomic_helper_connector_destroy_state((((&raw mut (*(c_state)).base)) as *mut drm_connector_state));
    if (!(!(c_conn).is_null())) {
        kfree(((c_state) as *const core::ffi::c_void));
    } else {
        msm_property_destroy_state((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), ((c_state) as *mut core::ffi::c_void), (((&raw mut (*(c_state)).property_state)) as *mut msm_property_state));
    }
}

// source line 2186
unsafe extern "C" fn sde_connector_atomic_reset(mut connector: *mut drm_connector) {
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut c_state: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    if (!(!(connector).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid connector\n\0".as_ptr()) as *const u8), ((b"sde_connector_atomic_reset\0".as_ptr()) as *const u8), (2192 as i32)) };
        return;
    }
    c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if ((!((*(connector)).state).is_null()) && ((!(sde_crtc_is_reset_required((*((*(connector)).state)).crtc))))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"conn%d avoid reset for connector\n\0".as_ptr()) as *const u8), (if !(c_conn).is_null() { (((*(c_conn)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
            } else {
                (0 as i32);
            }
        }
        return;
    }
    if !((*(connector)).state).is_null() {
        sde_connector_atomic_destroy_state(connector, (*(connector)).state);
        (*(connector)).state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector_state);
    }
    c_state = ((msm_property_alloc_state((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info))) as *mut sde_connector_state);
    if (!(!(c_state).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]state alloc failed\n\0".as_ptr()) as *const u8), ((b"sde_connector_atomic_reset\0".as_ptr()) as *const u8), (2211 as i32)) };
        return;
    }
    msm_property_reset_state((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), ((c_state) as *mut core::ffi::c_void), (((&raw mut (*(c_state)).property_state)) as *mut msm_property_state), (((&raw mut (*(c_state)).property_values)) as *mut msm_property_value));
    __drm_atomic_helper_connector_reset(connector, (((&raw mut (*(c_state)).base)) as *mut drm_connector_state));
}

// source line 2224
unsafe extern "C" fn sde_connector_atomic_duplicate_state(mut connector: *mut drm_connector) -> *mut drm_connector_state {
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut c_state: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    let mut c_oldstate: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    if (((!(!(connector).is_null()))) || ((!(!((*(connector)).state).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid connector %pK\n\0".as_ptr()) as *const u8), ((b"sde_connector_atomic_duplicate_state\0".as_ptr()) as *const u8), (2230 as i32), connector) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector_state);
    }
    c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    c_oldstate = { {
}
((((((((*(connector)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
    if (*(c_oldstate)).cont_splash_populated {
        (*((*(connector)).state)).crtc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_crtc);
        (*(c_oldstate)).cont_splash_populated = ((0 as i32)) != 0;
    }
    c_state = ((msm_property_alloc_state((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info))) as *mut sde_connector_state);
    if (!(!(c_state).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]state alloc failed\n\0".as_ptr()) as *const u8), ((b"sde_connector_atomic_duplicate_state\0".as_ptr()) as *const u8), (2243 as i32)) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector_state);
    }
    msm_property_duplicate_state((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), ((c_oldstate) as *mut core::ffi::c_void), ((c_state) as *mut core::ffi::c_void), (((&raw mut (*(c_state)).property_state)) as *mut msm_property_state), (((&raw mut (*(c_state)).property_values)) as *mut msm_property_value));
    __drm_atomic_helper_connector_duplicate_state(connector, (((&raw mut (*(c_state)).base)) as *mut drm_connector_state));
    if !((*(c_state)).out_fb).is_null() {
        drm_framebuffer_get((*(c_state)).out_fb);
    }
    if ((*(c_state)).dyn_hdr_meta).dynamic_hdr_update {
        ((*(c_state)).dyn_hdr_meta).dynamic_hdr_update = ((0 as i32)) != 0;
        ((*(c_state)).dyn_hdr_meta).dynamic_hdr_payload_size = (0 as i32);
    }
    return (((&raw mut (*(c_state)).base)) as *mut drm_connector_state);
}

// source line 2268
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_connector_roi_v1_check_roi(mut conn_state: *mut drm_connector_state) -> i32 {
    let mut align: *const msm_roi_alignment = (core::ptr::null_mut::<core::ffi::c_void>() as *const msm_roi_alignment);
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut mode_info: msm_mode_info = core::mem::zeroed::<msm_mode_info>();
    let mut c_state: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    let mut i: i32 = 0 as i32;
    let mut w: i32 = 0 as i32;
    let mut h: i32 = 0 as i32;
    if (!(!(conn_state).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    memset((((((&raw mut (mode_info))) as *mut msm_mode_info)) as *mut core::ffi::c_void), (0 as i32), (928u64));
    c_state = { {
}
(((((((conn_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
    c_conn = { {
}
((((((((*(conn_state)).connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    memcpy((((((&raw mut (mode_info))) as *mut msm_mode_info)) as *mut core::ffi::c_void), (((((&raw mut (*(c_state)).mode_info)) as *mut msm_mode_info)) as *const core::ffi::c_void), (928u64));
    if (!(((mode_info).roi_caps).enabled)) {
        return (0 as i32);
    }
    if ((((*(c_state)).rois).num_rects) > (((mode_info).roi_caps).num_roi)) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]conn%d too many rects specified: %d > %d\n\0".as_ptr()) as *const u8), ((b"sde_connector_roi_v1_check_roi\0".as_ptr()) as *const u8), (2292 as i32), (if !(c_conn).is_null() { (((*(c_conn)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), ((*(c_state)).rois).num_rects, ((mode_info).roi_caps).num_roi) };
        return ((7 as i32)).wrapping_neg();
    }
    align = (((((&raw mut ((mode_info).roi_caps).align)) as *mut msm_roi_alignment)) as *const msm_roi_alignment);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((((i) as u32)) < (((*(c_state)).rois).num_rects))) { break '__kf_loop_1; }
            let mut roi_conn: *mut drm_clip_rect = (((((((&raw mut ((*(c_state)).rois).roi)) as *mut drm_clip_rect)).wrapping_offset((i) as isize))) as *mut drm_clip_rect);
            w = (((((*(roi_conn)).x2) as i32)).wrapping_sub((((*(roi_conn)).x1) as i32)));
            h = (((((*(roi_conn)).y2) as i32)).wrapping_sub((((*(roi_conn)).y1) as i32)));
            sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_connector_roi_v1_check_roi\0".as_ptr()) as *const u8), (2306 as i32), (4 as i32), (if !((((&raw mut (*(c_conn)).base)) as *mut drm_connector)).is_null() { ((*((((&raw mut (*(c_conn)).base)) as *mut drm_connector))).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*(roi_conn)).x1) as i32), (((*(roi_conn)).y1) as i32), (((*(roi_conn)).x2) as i32), (((*(roi_conn)).y2) as i32), (3235823343 as u32));
            if ((((w) <= ((0 as i32)))) || (((h) <= ((0 as i32))))) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]conn%d invalid conn roi w %d h %d\n\0".as_ptr()) as *const u8), ((b"sde_connector_roi_v1_check_roi\0".as_ptr()) as *const u8), (2310 as i32), (if !(c_conn).is_null() { (((*(c_conn)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), w, h) };
                return ((22 as i32)).wrapping_neg();
            }
            if ((((((w) as u32)) < ((*(align)).min_width))) || (({ let __a: u32 = ((w) as u32); let __b: u32 = (*(align)).width_pix_align; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0)) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]conn%d invalid conn roi width %d min %d align %d\n\0".as_ptr()) as *const u8), ((b"sde_connector_roi_v1_check_roi\0".as_ptr()) as *const u8), (2318 as i32), (if !(c_conn).is_null() { (((*(c_conn)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), w, (*(align)).min_width, (*(align)).width_pix_align) };
                return ((22 as i32)).wrapping_neg();
            }
            if ((((((h) as u32)) < ((*(align)).min_height))) || (({ let __a: u32 = ((h) as u32); let __b: u32 = (*(align)).height_pix_align; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0)) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]conn%d invalid conn roi height %d min %d align %d\n\0".as_ptr()) as *const u8), ((b"sde_connector_roi_v1_check_roi\0".as_ptr()) as *const u8), (2326 as i32), (if !(c_conn).is_null() { (((*(c_conn)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), h, (*(align)).min_height, (*(align)).height_pix_align) };
                return ((22 as i32)).wrapping_neg();
            }
            if ({ let __a: u32 = (((*(roi_conn)).x1) as u32); let __b: u32 = (*(align)).xstart_pix_align; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]conn%d invalid conn roi x1 %d align %d\n\0".as_ptr()) as *const u8), ((b"sde_connector_roi_v1_check_roi\0".as_ptr()) as *const u8), (2333 as i32), (if !(c_conn).is_null() { (((*(c_conn)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*(roi_conn)).x1) as i32), (*(align)).xstart_pix_align) };
                return ((22 as i32)).wrapping_neg();
            }
            if ({ let __a: u32 = (((*(roi_conn)).y1) as u32); let __b: u32 = (*(align)).ystart_pix_align; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]conn%d invalid conn roi y1 %d align %d\n\0".as_ptr()) as *const u8), ((b"sde_connector_roi_v1_check_roi\0".as_ptr()) as *const u8), (2340 as i32), (if !(c_conn).is_null() { (((*(c_conn)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*(roi_conn)).y1) as i32), (*(align)).ystart_pix_align) };
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    return (0 as i32);
}

// source line 2348
unsafe extern "C" fn _sde_connector_set_roi_v1(mut c_conn: *mut sde_connector, mut c_state: *mut sde_connector_state, mut usr_ptr: *mut core::ffi::c_void) -> i32 {
    let mut roi_v1: sde_drm_roi_v1 = core::mem::zeroed::<sde_drm_roi_v1>();
    let mut i: i32 = 0 as i32;
    if (((!(!(c_conn).is_null()))) || ((!(!(c_state).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid args\n\0".as_ptr()) as *const u8), ((b"_sde_connector_set_roi_v1\0".as_ptr()) as *const u8), (2357 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    memset((((((&raw mut (*(c_state)).rois)) as *mut msm_roi_list)) as *mut core::ffi::c_void), (0 as i32), (72u64));
    if (!(!(usr_ptr).is_null())) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"conn%d rois cleared\n\0".as_ptr()) as *const u8), (if !(c_conn).is_null() { (((*(c_conn)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
            } else {
                (0 as i32);
            }
        }
        return (0 as i32);
    }
    if (copy_from_user((((((&raw mut (roi_v1))) as *mut sde_drm_roi_v1)) as *mut core::ffi::c_void), ((usr_ptr) as *const core::ffi::c_void), (72u64))) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]conn%d failed to copy roi_v1 data\n\0".as_ptr()) as *const u8), ((b"_sde_connector_set_roi_v1\0".as_ptr()) as *const u8), (2369 as i32), (if !(c_conn).is_null() { (((*(c_conn)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"conn%d num_rects %d\n\0".as_ptr()) as *const u8), (if !(c_conn).is_null() { (((*(c_conn)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (roi_v1).num_rects);
        } else {
            (0 as i32);
        }
    }
    if (((roi_v1).num_rects) == ((0 as u32))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"conn%d rois cleared\n\0".as_ptr()) as *const u8), (if !(c_conn).is_null() { (((*(c_conn)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
            } else {
                (0 as i32);
            }
        }
        return (0 as i32);
    }
    if (((roi_v1).num_rects) > ((((4 as i32)) as u32))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]conn%d num roi rects more than supported: %d\0".as_ptr()) as *const u8), ((b"_sde_connector_set_roi_v1\0".as_ptr()) as *const u8), (2382 as i32), (if !(c_conn).is_null() { (((*(c_conn)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (roi_v1).num_rects) };
        return ((22 as i32)).wrapping_neg();
    }
    ((*(c_state)).rois).num_rects = (roi_v1).num_rects;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((((i) as u32)) < ((roi_v1).num_rects))) { break '__kf_loop_1; }
            (*((((&raw mut ((*(c_state)).rois).roi)) as *mut drm_clip_rect)).wrapping_offset((i) as isize)) = (*((((&raw mut (roi_v1).roi)) as *mut drm_clip_rect)).wrapping_offset((i) as isize));
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"conn%d roi%d: roi (%d,%d) (%d,%d)\n\0".as_ptr()) as *const u8), (if !(c_conn).is_null() { (((*(c_conn)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), i, ((((*((((&raw mut ((*(c_state)).rois).roi)) as *mut drm_clip_rect)).wrapping_offset((i) as isize))).x1) as i32), ((((*((((&raw mut ((*(c_state)).rois).roi)) as *mut drm_clip_rect)).wrapping_offset((i) as isize))).y1) as i32), ((((*((((&raw mut ((*(c_state)).rois).roi)) as *mut drm_clip_rect)).wrapping_offset((i) as isize))).x2) as i32), ((((*((((&raw mut ((*(c_state)).rois).roi)) as *mut drm_clip_rect)).wrapping_offset((i) as isize))).y2) as i32));
                } else {
                    (0 as i32);
                }
            }
        }
    }
    return (0 as i32);
}

// source line 2399
unsafe extern "C" fn _sde_connector_set_ext_hdr_info(mut c_conn: *mut sde_connector, mut c_state: *mut sde_connector_state, mut usr_ptr: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut hdr_meta: *mut drm_msm_ext_hdr_metadata = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_msm_ext_hdr_metadata);
    let mut payload_size: u64 = 0 as u64;
    let mut payload: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut i: i32 = 0 as i32;
    '__lbl_end: {
        '__lbl_skip_dhdr: {
            rc = (0 as i32);
            payload_size = (0 as u64);
            payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            if (((!(!(c_conn).is_null()))) || ((!(!(c_state).is_null())))) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]conn%d invalid args\n\0".as_ptr()) as *const u8), ((b"_sde_connector_set_ext_hdr_info\0".as_ptr()) as *const u8), (2411 as i32), (if !(c_conn).is_null() { (((*(c_conn)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            memset((((((&raw mut (*(c_state)).hdr_meta)) as *mut drm_msm_ext_hdr_metadata)) as *mut core::ffi::c_void), (0 as i32), (80u64));
            if (!(!(usr_ptr).is_null())) {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"conn%d hdr metadata cleared\n\0".as_ptr()) as *const u8), (if !(c_conn).is_null() { (((*(c_conn)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
                    } else {
                        (0 as i32);
                    }
                }
                break '__lbl_end;
            }
            if (!((*(c_conn)).hdr_supported)) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]conn%d sink doesn't support HDR\n\0".as_ptr()) as *const u8), ((b"_sde_connector_set_ext_hdr_info\0".as_ptr()) as *const u8), (2424 as i32), (if !(c_conn).is_null() { (((*(c_conn)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
                rc = ((524 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            if (copy_from_user((((((&raw mut (*(c_state)).hdr_meta)) as *mut drm_msm_ext_hdr_metadata)) as *mut core::ffi::c_void), ((usr_ptr) as *const core::ffi::c_void), (80u64))) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]conn%d failed to copy hdr metadata\n\0".as_ptr()) as *const u8), ((b"_sde_connector_set_ext_hdr_info\0".as_ptr()) as *const u8), (2432 as i32), (if !(c_conn).is_null() { (((*(c_conn)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
                rc = ((14 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            hdr_meta = (((&raw mut (*(c_state)).hdr_meta)) as *mut drm_msm_ext_hdr_metadata);
            if (((!(((*(hdr_meta)).hdr_plus_payload_size) != 0))) || ((!(((*(hdr_meta)).hdr_plus_payload) != 0)))) {
                break '__lbl_skip_dhdr;
            }
            if (!(((*(c_conn)).hdr_plus_app_ver) != 0)) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]conn%d sink doesn't support dynamic HDR\n\0".as_ptr()) as *const u8), ((b"_sde_connector_set_ext_hdr_info\0".as_ptr()) as *const u8), (2444 as i32), (if !(c_conn).is_null() { (((*(c_conn)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
                rc = ((524 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            payload_size = (((*(hdr_meta)).hdr_plus_payload_size) as u64);
            if ((payload_size) > ((32u64))) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]conn%d payload size exceeds limit\n\0".as_ptr()) as *const u8), ((b"_sde_connector_set_ext_hdr_info\0".as_ptr()) as *const u8), (2451 as i32), (if !(c_conn).is_null() { (((*(c_conn)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            payload = (((&raw mut ((*(c_state)).dyn_hdr_meta).dynamic_hdr_payload)) as *mut u8);
            if (copy_from_user(((payload) as *mut core::ffi::c_void), ((((((*(c_state)).hdr_meta).hdr_plus_payload) as *mut core::ffi::c_void)) as *const core::ffi::c_void), payload_size)) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]conn%d failed to copy dhdr metadata\n\0".as_ptr()) as *const u8), ((b"_sde_connector_set_ext_hdr_info\0".as_ptr()) as *const u8), (2460 as i32), (if !(c_conn).is_null() { (((*(c_conn)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
                rc = ((14 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            if ((((payload_size) < ((((1 as i32)) as u64)))) || ((((((*(payload).wrapping_offset(((0 as i32)) as isize))) as i32)) != ((129 as i32))))) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]conn%d invalid payload detected, size: %zd\n\0".as_ptr()) as *const u8), ((b"_sde_connector_set_ext_hdr_info\0".as_ptr()) as *const u8), (2468 as i32), (if !(c_conn).is_null() { (((*(c_conn)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), payload_size) };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            ((*(c_state)).dyn_hdr_meta).dynamic_hdr_update = ((1 as i32)) != 0;
        } // label: skip_dhdr
        ((*(c_state)).dyn_hdr_meta).dynamic_hdr_payload_size = ((payload_size) as i32);
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"conn%d hdr_state %d\n\0".as_ptr()) as *const u8), (if !(c_conn).is_null() { (((*(c_conn)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(hdr_meta)).hdr_state);
            } else {
                (0 as i32);
            }
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"conn%d hdr_supported %d\n\0".as_ptr()) as *const u8), (if !(c_conn).is_null() { (((*(c_conn)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(hdr_meta)).hdr_supported);
            } else {
                (0 as i32);
            }
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"conn%d eotf %d\n\0".as_ptr()) as *const u8), (if !(c_conn).is_null() { (((*(c_conn)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(hdr_meta)).eotf);
            } else {
                (0 as i32);
            }
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"conn%d white_point_x %d\n\0".as_ptr()) as *const u8), (if !(c_conn).is_null() { (((*(c_conn)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(hdr_meta)).white_point_x);
            } else {
                (0 as i32);
            }
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"conn%d white_point_y %d\n\0".as_ptr()) as *const u8), (if !(c_conn).is_null() { (((*(c_conn)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(hdr_meta)).white_point_y);
            } else {
                (0 as i32);
            }
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"conn%d max_luminance %d\n\0".as_ptr()) as *const u8), (if !(c_conn).is_null() { (((*(c_conn)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(hdr_meta)).max_luminance);
            } else {
                (0 as i32);
            }
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"conn%d max_content_light_level %d\n\0".as_ptr()) as *const u8), (if !(c_conn).is_null() { (((*(c_conn)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(hdr_meta)).max_content_light_level);
            } else {
                (0 as i32);
            }
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"conn%d max_average_light_level %d\n\0".as_ptr()) as *const u8), (if !(c_conn).is_null() { (((*(c_conn)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*(hdr_meta)).max_average_light_level);
            } else {
                (0 as i32);
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((3 as i32)))) { break '__kf_loop_1; }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"conn%d display_primaries_x [%d]\n\0".as_ptr()) as *const u8), (if !(c_conn).is_null() { (((*(c_conn)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*((((&raw mut (*(hdr_meta)).display_primaries_x)) as *mut u32)).wrapping_offset((i) as isize)));
                    } else {
                        (0 as i32);
                    }
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"conn%d display_primaries_y [%d]\n\0".as_ptr()) as *const u8), (if !(c_conn).is_null() { (((*(c_conn)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (*((((&raw mut (*(hdr_meta)).display_primaries_y)) as *mut u32)).wrapping_offset((i) as isize)));
                    } else {
                        (0 as i32);
                    }
                }
            }
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"conn%d hdr_plus payload%s updated, size %d\n\0".as_ptr()) as *const u8), (if !(c_conn).is_null() { (((*(c_conn)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if (((((*(c_state)).dyn_hdr_meta).dynamic_hdr_update) as i32)) != 0 { ((b"\0".as_ptr()) as *mut u8) } else { ((b" NOT\0".as_ptr()) as *mut u8) }), ((*(c_state)).dyn_hdr_meta).dynamic_hdr_payload_size);
            } else {
                (0 as i32);
            }
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 2503
unsafe extern "C" fn _sde_connector_set_prop_out_fb(mut connector: *mut drm_connector, mut state: *mut drm_connector_state, mut val: u64) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut c_state: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    c_state = { {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
    if !((*(c_state)).out_fb).is_null() {
        _sde_connector_destroy_fb(c_conn, c_state);
    }
    (*(c_state)).out_fb = drm_framebuffer_lookup((*(connector)).dev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_file), ((val) as u32));
    if (((!(!((*(c_state)).out_fb).is_null()))) && ((val) != 0)) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to look up fb %lld\n\0".as_ptr()) as *const u8), ((b"_sde_connector_set_prop_out_fb\0".as_ptr()) as *const u8), (2522 as i32), val) };
        rc = ((14 as i32)).wrapping_neg();
    } else {
        if (((!(!((*(c_state)).out_fb).is_null()))) && ((!((val) != 0)))) {
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"cleared fb_id\n\0".as_ptr()) as *const u8));
                } else {
                    (0 as i32);
                }
            }
            rc = (0 as i32);
        }
    }
    return rc;
}

// source line 2533
unsafe extern "C" fn sde_connector_best_encoder(mut connector: *mut drm_connector) -> *mut drm_encoder {
    let mut c_conn: *mut sde_connector = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if (!(!(connector).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid connector\n\0".as_ptr()) as *const u8), ((b"sde_connector_best_encoder\0".as_ptr()) as *const u8), (2538 as i32)) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    }
    return (*(c_conn)).encoder;
}

// source line 2549
unsafe extern "C" fn _sde_connector_set_prop_retire_fence(mut connector: *mut drm_connector, mut state: *mut drm_connector_state, mut val: u64) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut fence_user_fd: u64 = 0 as u64;
    let mut prev_user_fd: u64 = 0 as u64;
    let mut hw_ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    let mut offset: u32 = 0 as u32;
    let mut drm_enc: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    '__lbl_end: {
        rc = (0 as i32);
        hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
        c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
        rc = ((copy_from_user((((((&raw mut (prev_user_fd))) as *mut u64)) as *mut core::ffi::c_void), ((((val) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (8u64))) as i32);
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]copy from user failed rc:%d\n\0".as_ptr()) as *const u8), ((b"_sde_connector_set_prop_retire_fence\0".as_ptr()) as *const u8), (2564 as i32), rc) };
            rc = ((14 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if ((prev_user_fd) == (((((1 as i32)).wrapping_neg()) as u64))) {
            offset = (((if ((!(state).is_null()) && (true)) { ((*((((&raw mut (*({ {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_values)) as *mut msm_property_value)).wrapping_offset(((14 as i32)) as isize))).value } else { (0 as u64) })) as u32);
            { let __old = offset; let __nv = (__old).wrapping_add(1); offset = __nv; __old };
            if (((*(c_conn)).connector_type) == ((15 as i32))) {
                drm_enc = sde_connector_best_encoder(connector);
                if ((!(drm_enc).is_null()) && ((!(sde_encoder_in_clone_mode(drm_enc))))) {
                    hw_ctl = sde_encoder_get_hw_ctl(c_conn);
                }
            }
            rc = sde_fence_create((*(c_conn)).retire_fence, (((&raw mut (fence_user_fd))) as *mut u64), offset, hw_ctl);
            if (rc) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]fence create failed rc:%d\n\0".as_ptr()) as *const u8), ((b"_sde_connector_set_prop_retire_fence\0".as_ptr()) as *const u8), (2595 as i32), rc) };
                break '__lbl_end;
            }
            rc = ((copy_to_user(((((val) as *mut u64)) as *mut core::ffi::c_void), (((((&raw mut (fence_user_fd))) as *mut u64)) as *const core::ffi::c_void), (8u64))) as i32);
            if (rc) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]copy to user failed rc:%d\n\0".as_ptr()) as *const u8), ((b"_sde_connector_set_prop_retire_fence\0".as_ptr()) as *const u8), (2602 as i32), rc) };
                put_unused_fd(((fence_user_fd) as u32));
                rc = ((14 as i32)).wrapping_neg();
                break '__lbl_end;
            }
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 2616
unsafe extern "C" fn _sde_connector_set_prop_dyn_transfer_time(mut c_conn: *mut sde_connector, mut val: u64) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!((((*(c_conn)).ops).update_transfer_time).is_some())) {
        return rc;
    }
    rc = ((((*(c_conn)).ops).update_transfer_time).unwrap_unchecked())((*(c_conn)).display, ((val) as u32));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]conn%d transfer time update failed, val: %llu, rc %d\n\0".as_ptr()) as *const u8), ((b"_sde_connector_set_prop_dyn_transfer_time\0".as_ptr()) as *const u8), (2625 as i32), (if !(c_conn).is_null() { (((*(c_conn)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), val, rc) };
    }
    return rc;
}

// source line 2630
unsafe extern "C" fn sde_connector_atomic_set_property(mut connector: *mut drm_connector, mut state: *mut drm_connector_state, mut property: *mut drm_property, mut val: u64) -> i32 {
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut c_state: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    let mut idx: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    '__lbl_end: {
        if (((((!(!(connector).is_null()))) || ((!(!(state).is_null()))))) || ((!(!(property).is_null())))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument(s), conn %pK, state %pK, prp %pK\n\0".as_ptr()) as *const u8), ((b"sde_connector_atomic_set_property\0".as_ptr()) as *const u8), (2641 as i32), connector, state, property) };
            return ((22 as i32)).wrapping_neg();
        }
        c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
        c_state = { {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
        rc = msm_property_atomic_set((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), (((&raw mut (*(c_state)).property_state)) as *mut msm_property_state), property, val);
        if (rc) != 0 {
            break '__lbl_end;
        }
        idx = msm_property_index((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), property);
        match ((idx) as i128) {
            12 => '__kf_sw_1: {
                rc = _sde_connector_set_prop_out_fb(connector, state, val);
                break '__kf_sw_1;
            },
            13 => '__kf_sw_1: {
                if (!((val) != 0)) {
                    break '__lbl_end;
                }
                rc = _sde_connector_set_prop_retire_fence(connector, state, val);
                break '__kf_sw_1;
            },
            19 => '__kf_sw_1: {
                rc = _sde_connector_set_roi_v1(c_conn, c_state, ((val) as *mut core::ffi::c_void));
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]conn%d invalid roi_v1, rc: %d\n\0".as_ptr()) as *const u8), ((b"sde_connector_atomic_set_property\0".as_ptr()) as *const u8), (2670 as i32), (if !(c_conn).is_null() { (((*(c_conn)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), rc) };
                }
                break '__kf_sw_1;
            },
            20 => '__kf_sw_1: {
                (*(c_conn)).bl_scale = ((val) as u32);
                (*(c_conn)).bl_scale_dirty = ((1 as i32)) != 0;
                break '__kf_sw_1;
            },
            21 => '__kf_sw_1: {
                (*(c_conn)).bl_scale_sv = ((val) as u32);
                (*(c_conn)).bl_scale_dirty = ((1 as i32)) != 0;
                break '__kf_sw_1;
            },
            8 => '__kf_sw_1: {
                rc = _sde_connector_update_dimming_bl_lut(c_conn, c_state);
                break '__kf_sw_1;
            },
            24 => '__kf_sw_1: {
                rc = _sde_connector_update_dimming_ctrl(c_conn, c_state, val);
                break '__kf_sw_1;
            },
            25 => '__kf_sw_1: {
                rc = _sde_connector_update_dimming_min_bl(c_conn, c_state, val);
                break '__kf_sw_1;
            },
            6 => '__kf_sw_1: {
                rc = _sde_connector_set_ext_hdr_info(c_conn, c_state, ((val) as *mut core::ffi::c_void));
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]conn%d cannot set hdr info %d\n\0".as_ptr()) as *const u8), ((b"sde_connector_atomic_set_property\0".as_ptr()) as *const u8), (2698 as i32), (if !(c_conn).is_null() { (((*(c_conn)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), rc) };
                }
                break '__kf_sw_1;
            },
            34 | 37 | 39 => '__kf_sw_1: {
                msm_property_set_dirty((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), (((&raw mut (*(c_state)).property_state)) as *mut msm_property_state), idx);
                break '__kf_sw_1;
            },
            36 => '__kf_sw_1: {
                if ((val) == ((((1 as i32)) as u64))) {
                    (*(c_conn)).expected_panel_mode = (((1 as i32)) as u32);
                } else {
                    if ((val) == ((((2 as i32)) as u64))) {
                        (*(c_conn)).expected_panel_mode = (((2 as i32)) as u32);
                    }
                }
                break '__kf_sw_1;
            },
            23 => '__kf_sw_1: {
                if (!((((*(c_conn)).ops).set_dyn_bit_clk).is_some())) {
                    break '__kf_sw_1;
                }
                rc = ((((*(c_conn)).ops).set_dyn_bit_clk).unwrap_unchecked())(connector, val);
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]conn%d dynamic bit clock set failed, rc: %d\0".as_ptr()) as *const u8), ((b"sde_connector_atomic_set_property\0".as_ptr()) as *const u8), (2720 as i32), (if !(c_conn).is_null() { (((*(c_conn)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), rc) };
                }
                break '__kf_sw_1;
            },
            27 => '__kf_sw_1: {
                _sde_connector_set_prop_dyn_transfer_time(c_conn, val);
                break '__kf_sw_1;
            },
            32 => '__kf_sw_1: {
                if ((val) == ((((5 as i32)) as u64))) {
                    memset((((((&raw mut (*(c_conn)).previous_misr_sign)) as *mut sde_misr_sign)) as *mut core::ffi::c_void), (0 as i32), (96u64));
                    if (((*(c_conn)).bl_scale_sv) != ((((65535 as i32)) as u32))) {
                        (*(c_conn)).bl_scale_sv = (((65535 as i32)) as u32);
                        (*(c_conn)).bl_scale_dirty = ((1 as i32)) != 0;
                    }
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                break '__kf_sw_1;
            },
        }
        if (((!((rc) != 0))) && ((((*(c_conn)).ops).set_property).is_some())) {
            rc = ((((*(c_conn)).ops).set_property).unwrap_unchecked())(connector, state, idx, val, (*(c_conn)).display);
            if ((((idx) == ((12 as i32)))) && ((rc) != 0)) {
                _sde_connector_destroy_fb(c_conn, c_state);
            }
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 2757
unsafe extern "C" fn sde_connector_atomic_get_property(mut connector: *mut drm_connector, mut state: *const drm_connector_state, mut property: *mut drm_property, mut val: *mut u64) -> i32 {
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut c_state: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    let mut idx: i32 = 0 as i32;
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    if (((!(!(connector).is_null()))) || ((!(!(state).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument(s), conn %pK, state %pK\n\0".as_ptr()) as *const u8), ((b"sde_connector_atomic_get_property\0".as_ptr()) as *const u8), (2768 as i32), connector, state) };
        return ((22 as i32)).wrapping_neg();
    }
    c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    c_state = { {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
    idx = msm_property_index((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), property);
    if ((idx) == ((13 as i32))) {
        (*(val)) = (((!((0 as i32)))) as u64);
        rc = (0 as i32);
    } else {
        rc = msm_property_atomic_get((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), (((&raw mut (*(c_state)).property_state)) as *mut msm_property_state), property, val);
    }
    if (((*(c_conn)).ops).get_property).is_some() {
        rc = ((((*(c_conn)).ops).get_property).unwrap_unchecked())(connector, ((state) as *mut drm_connector_state), idx, val, (*(c_conn)).display);
    }
    return rc;
}

// source line 2795
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_conn_timeline_status(mut conn: *mut drm_connector) {
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    if (!(!(conn).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid connector\n\0".as_ptr()) as *const u8), ((b"sde_conn_timeline_status\0".as_ptr()) as *const u8), (2800 as i32)) };
        return;
    }
    c_conn = { {
}
(((((((conn) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    sde_fence_timeline_status((*(c_conn)).retire_fence, (((&raw mut (*(conn)).base)) as *mut drm_mode_object));
}

// source line 2808
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_connector_fence_error_ctx_signal(mut conn: *mut drm_connector, mut input_fence_status: i32, mut is_vid: bool) {
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut ctx: *mut sde_fence_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_fence_context);
    let mut time_stamp: i64 = 0 as i64;
    sde_conn = { {
}
(((((((conn) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if (((!(!(sde_conn).is_null()))) || (((((*(sde_conn)).is_lb_conn) as i32)) != 0)) {
        return;
    }
    ctx = (*(sde_conn)).retire_fence;
    sde_fence_error_ctx_update(ctx, input_fence_status, (((if (((is_vid) as i32)) != 0 { (3 as i32) } else { (2 as i32) })) as u32));
    time_stamp = ktime_get();
    sde_fence_signal(ctx, time_stamp, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl));
    sde_fence_error_ctx_update(ctx, (0 as i32), (0 as u32));
}

// source line 2828
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_connector_prepare_fence(mut connector: *mut drm_connector) {
    if (!(!(connector).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid connector\n\0".as_ptr()) as *const u8), ((b"sde_connector_prepare_fence\0".as_ptr()) as *const u8), (2831 as i32)) };
        return;
    }
    if (*({ {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) })).is_lb_conn {
        return;
    }
    sde_fence_prepare((*({ {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) })).retire_fence);
}

// source line 2841
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_connector_complete_commit(mut connector: *mut drm_connector, mut ts: i64, mut fence_event: u32) {
    if (!(!(connector).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid connector\n\0".as_ptr()) as *const u8), ((b"sde_connector_complete_commit\0".as_ptr()) as *const u8), (2845 as i32)) };
        return;
    }
    if (*({ {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) })).is_lb_conn {
        return;
    }
    sde_fence_signal((*({ {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) })).retire_fence, ts, fence_event, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl));
}

// source line 2857
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_connector_commit_reset(mut connector: *mut drm_connector, mut ts: i64) {
    let mut hw_ctl: *mut sde_hw_ctl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hw_ctl);
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    if (!(!(connector).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid connector\n\0".as_ptr()) as *const u8), ((b"sde_connector_commit_reset\0".as_ptr()) as *const u8), (2863 as i32)) };
        return;
    }
    c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if (*(c_conn)).is_lb_conn {
        return;
    }
    if (((*(c_conn)).connector_type) == ((15 as i32))) {
        hw_ctl = sde_encoder_get_hw_ctl(c_conn);
    }
    sde_fence_signal((*(c_conn)).retire_fence, ts, (((1 as i32)) as u32), hw_ctl);
}

// source line 2879
unsafe extern "C" fn sde_connector_update_hdr_props(mut connector: *mut drm_connector) {
    let mut c_conn: *mut sde_connector = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    let mut hdr: drm_msm_ext_hdr_properties = { let mut __init: drm_msm_ext_hdr_properties = core::mem::zeroed();
__init.hdr_metadata_type_one = (0 as u8);
__init };
    (hdr).hdr_metadata_type_one = (((if ((((*(c_conn)).hdr_metadata_type_one) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u8);
    (hdr).hdr_supported = (((if ((((*(c_conn)).hdr_supported) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u32);
    (hdr).hdr_eotf = (*(c_conn)).hdr_eotf;
    (hdr).hdr_max_luminance = (*(c_conn)).hdr_max_luminance;
    (hdr).hdr_avg_luminance = (*(c_conn)).hdr_avg_luminance;
    (hdr).hdr_min_luminance = (*(c_conn)).hdr_min_luminance;
    (hdr).hdr_plus_supported = (((*(c_conn)).hdr_plus_app_ver) as u32);
    msm_property_set_blob((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), (((&raw mut (*(c_conn)).blob_ext_hdr)) as *mut *mut drm_property_blob), (((((&raw mut (hdr))) as *mut drm_msm_ext_hdr_properties)) as *mut core::ffi::c_void), (28u64), (((3 as i32)) as u32));
}

// source line 2896
unsafe extern "C" fn sde_connector_update_colorspace(mut connector: *mut drm_connector) {
    let mut ret: i32 = 0 as i32;
    let mut c_conn: *mut sde_connector = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    ret = msm_property_set_property((if !(connector).is_null() { (((&raw mut (*({ {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) })).property_info)) as *mut msm_property_info) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_property_info) }), (if !((*(connector)).state).is_null() { (((&raw mut (*({ {
}
((((((((*(connector)).state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) })).property_state)) as *mut msm_property_state) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_property_state) }), (((22 as i32)) as u32), (((*(c_conn)).color_enc_fmt) as u64));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to set colorspace property for connector\n\0".as_ptr()) as *const u8), ((b"sde_connector_update_colorspace\0".as_ptr()) as *const u8), (2908 as i32)) };
    }
}

// source line 2912
unsafe extern "C" fn sde_connector_detect_ctx(mut connector: *mut drm_connector, mut ctx: *mut drm_modeset_acquire_ctx, mut force: bool) -> i32 {
    let mut status: u32 = (((3 as i32)) as u32);
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    if (!(!(connector).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid connector\n\0".as_ptr()) as *const u8), ((b"sde_connector_detect_ctx\0".as_ptr()) as *const u8), (2920 as i32)) };
        return ((status) as i32);
    }
    c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if (((*(c_conn)).ops).detect_ctx).is_some() {
        status = ((((((*(c_conn)).ops).detect_ctx).unwrap_unchecked())(connector, ctx, force, (*(c_conn)).display)) as u32);
    } else {
        if (((*(c_conn)).ops).detect).is_some() {
            status = ((((*(c_conn)).ops).detect).unwrap_unchecked())(connector, force, (*(c_conn)).display);
        }
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"connector id: %d, connection status: %d\n\0".as_ptr()) as *const u8), ((*(connector)).base).id, status);
        } else {
            (0 as i32);
        }
    }
    return ((status) as i32);
}

// source line 2936
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_connector_get_dpms(mut connector: *mut drm_connector) -> i32 {
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut rc: i32 = 0 as i32;
    if (!(!(connector).is_null())) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"invalid connector\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        return (3 as i32);
    }
    c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    mutex_lock((((&raw mut (*(c_conn)).lock)) as *mut mutex));
    rc = (*(c_conn)).dpms_mode;
    mutex_unlock((((&raw mut (*(c_conn)).lock)) as *mut mutex));
    return rc;
}

// source line 2955
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_connector_set_property_for_commit(mut connector: *mut drm_connector, mut atomic_state: *mut drm_atomic_commit, mut property_idx: u32, mut value: u64) -> i32 {
    let mut state: *mut drm_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector_state);
    let mut property: *mut drm_property = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_property);
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    if (((!(!(connector).is_null()))) || ((!(!(atomic_state).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument(s), conn %d, state %d\n\0".as_ptr()) as *const u8), ((b"sde_connector_set_property_for_commit\0".as_ptr()) as *const u8), (2965 as i32), ((((connector) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector)))) as i32), ((((atomic_state) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_atomic_commit)))) as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    property = msm_property_index_to_drm_property((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), property_idx);
    if (!(!(property).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid property index %d\n\0".as_ptr()) as *const u8), ((b"sde_connector_set_property_for_commit\0".as_ptr()) as *const u8), (2973 as i32), property_idx) };
        return ((22 as i32)).wrapping_neg();
    }
    state = drm_atomic_get_connector_state(atomic_state, connector);
    if IS_ERR_OR_NULL(((state) as *const core::ffi::c_void)) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to get conn %d state\n\0".as_ptr()) as *const u8), ((b"sde_connector_set_property_for_commit\0".as_ptr()) as *const u8), (2980 as i32), ((*(connector)).base).id) };
        return ((22 as i32)).wrapping_neg();
    }
    return sde_connector_atomic_set_property(connector, state, property, value);
}

// source line 2988
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_connector_helper_reset_custom_properties(mut connector: *mut drm_connector, mut connector_state: *mut drm_connector_state) -> i32 {
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut c_state: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    let mut drm_prop: *mut drm_property = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_property);
    let mut prop_idx: u32 = 0 as u32;
    if (((!(!(connector).is_null()))) || ((!(!(connector_state).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid params\n\0".as_ptr()) as *const u8), ((b"sde_connector_helper_reset_custom_properties\0".as_ptr()) as *const u8), (2998 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    c_state = { {
}
(((((((connector_state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
    {
        prop_idx = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = prop_idx; let __nv = (__old).wrapping_add(1); prop_idx = __nv; __old }; }
            if !(((prop_idx) < ((((49 as i32)) as u32)))) { break '__kf_loop_1; }
            let mut val: u64 = ((*((((&raw mut (*(c_state)).property_values)) as *mut msm_property_value)).wrapping_offset((prop_idx) as isize))).value;
            let mut def: u64 = 0 as u64;
            let mut ret: i32 = 0 as i32;
            drm_prop = msm_property_index_to_drm_property((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), prop_idx);
            if (!(!(drm_prop).is_null())) {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"conn%d invalid property index %d\n\0".as_ptr()) as *const u8), (if !(c_conn).is_null() { (((*(c_conn)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), prop_idx);
                    } else {
                        (0 as i32);
                    }
                }
                continue '__kf_loop_1;
            }
            def = msm_property_get_default((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), prop_idx);
            if ((val) == (def)) {
                continue '__kf_loop_1;
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"conn%d set prop %s idx %d from %llu to %llu\n\0".as_ptr()) as *const u8), (if !(c_conn).is_null() { (((*(c_conn)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((&raw mut (*(drm_prop)).name)) as *mut u8), prop_idx, val, def);
                } else {
                    (0 as i32);
                }
            }
            ret = sde_connector_atomic_set_property(connector, connector_state, drm_prop, def);
            if (ret) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]conn%d set property failed, idx %d ret %d\n\0".as_ptr()) as *const u8), ((b"sde_connector_helper_reset_custom_properties\0".as_ptr()) as *const u8), (3032 as i32), (if !(c_conn).is_null() { (((*(c_conn)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), prop_idx, ret) };
                continue '__kf_loop_1;
            }
        }
    }
    return (0 as i32);
}

// source line 3040
unsafe extern "C" fn _sde_connector_lm_preference(mut sde_conn: *mut sde_connector, mut sde_kms: *mut sde_kms, mut disp_type: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut num_lm: u32 = (0 as u32);
    if (((((!(!(sde_conn).is_null()))) || ((!(!(sde_kms).is_null()))))) || ((!((((*(sde_conn)).ops).get_default_lms).is_some())))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"invalid input params\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((!((disp_type) != 0))) || (((disp_type) >= ((((3 as i32)) as u32))))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"invalid display_type\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    ret = ((((*(sde_conn)).ops).get_default_lms).unwrap_unchecked())((*(sde_conn)).display, (((&raw mut (num_lm))) as *mut u32));
    if (((ret) != 0) || ((!((num_lm) != 0)))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"failed to get default lm count\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        return ret;
    }
    if ((num_lm) > ((*((*(sde_kms)).catalog)).mixer_count)) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"topology requesting more lms [%d] than hw exists [%d]\0".as_ptr()) as *const u8), num_lm, (*((*(sde_kms)).catalog)).mixer_count);
            } else {
                (0 as i32);
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*(sde_conn)).lm_mask = sde_hw_mixer_set_preference((*(sde_kms)).catalog, num_lm, disp_type);
    return ret;
}

// source line 3075
unsafe extern "C" fn _sde_connector_init_hw_fence(mut c_conn: *mut sde_connector, mut display_info: *mut msm_display_info, mut sde_kms: *mut sde_kms) {
    if (((((((((*(display_info)).vrr_caps).video_psr_support) as i32)) != 0) || ((((((*(display_info)).vrr_caps).arp_support) as i32)) != 0))) || (((*((*(sde_kms)).catalog)).hw_fence_rev) != 0)) {
        (*((*(sde_kms)).catalog)).is_vrr_hw_fence_enable = ((1 as i32)) != 0;
    }
    if (((((*(c_conn)).connector_type) == ((15 as i32)))) && (((*((*(sde_kms)).catalog)).hw_fence_rev) != 0)) {
        (*(c_conn)).hwfence_wb_retire_fences_enable = ((1 as i32)) != 0;
    }
}

// source line 3088
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_connector_get_panel_vfp(mut connector: *mut drm_connector, mut mode: *mut drm_display_mode) -> i32 {
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut vfp: i32 = ((22 as i32)).wrapping_neg();
    if (((!(!(connector).is_null()))) || ((!(!(mode).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid connector\n\0".as_ptr()) as *const u8), ((b"sde_connector_get_panel_vfp\0".as_ptr()) as *const u8), (3095 as i32)) };
        return vfp;
    }
    c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if (!((((*(c_conn)).ops).get_panel_vfp).is_some())) {
        return vfp;
    }
    vfp = ((((*(c_conn)).ops).get_panel_vfp).unwrap_unchecked())((*(c_conn)).display, (((*(mode)).hdisplay) as i32), (((*(mode)).vdisplay) as i32));
    if ((vfp) <= ((0 as i32))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]Failed get_panel_vfp %d\n\0".as_ptr()) as *const u8), ((b"sde_connector_get_panel_vfp\0".as_ptr()) as *const u8), (3105 as i32), vfp) };
    }
    return vfp;
}

// source line 3110
unsafe extern "C" fn _sde_debugfs_conn_cmd_tx_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    (*(file)).private_data = (*(inode)).i_private;
    return nonseekable_open(inode, file);
}

// source line 3117
unsafe extern "C" fn _sde_debugfs_conn_cmd_tx_sts_read(mut file: *mut file, mut buf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut connector: *mut drm_connector = (((*(file)).private_data) as *mut drm_connector);
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut buffer: [u8; 256] = { let mut __init: [u8; 256] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut blen: i32 = (0 as i32);
    if ((*(ppos))) != 0 {
        return (0 as i64);
    }
    if (!(!(connector).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument, conn is NULL\n\0".as_ptr()) as *const u8), ((b"_sde_debugfs_conn_cmd_tx_sts_read\0".as_ptr()) as *const u8), (3129 as i32)) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    mutex_lock((((&raw mut (*(c_conn)).lock)) as *mut mutex));
    blen = snprintf((((&raw mut (buffer))) as *mut u8), (((256 as i32)) as u64), ((b"last_cmd_tx_sts:0x%x\0".as_ptr()) as *const u8), (((*(c_conn)).last_cmd_tx_sts) as i32));
    mutex_unlock((((&raw mut (*(c_conn)).lock)) as *mut mutex));
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"output: %s\n\0".as_ptr()) as *const u8), (((&raw mut (buffer))) as *mut u8));
        } else {
            (0 as i32);
        }
    }
    if ((blen) <= ((0 as i32))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]snprintf failed, blen %d\n\0".as_ptr()) as *const u8), ((b"_sde_debugfs_conn_cmd_tx_sts_read\0".as_ptr()) as *const u8), (3143 as i32), blen) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if ((((blen) as u64)) > (count)) {
        blen = ((count) as i32);
    }
    blen = (({ let mut __UNIQUE_ID_x__751: u64 = ((blen) as u64);
let mut __UNIQUE_ID_y__752: u64 = (((256 as i32)) as u64);
(if ((__UNIQUE_ID_x__751) < (__UNIQUE_ID_y__752)) { __UNIQUE_ID_x__751 } else { __UNIQUE_ID_y__752 }) }) as i32);
    if (copy_to_user(((buf) as *mut core::ffi::c_void), (((((&raw mut (buffer))) as *mut u8)) as *const core::ffi::c_void), ((blen) as u64))) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]copy to user buffer failed\n\0".as_ptr()) as *const u8), ((b"_sde_debugfs_conn_cmd_tx_sts_read\0".as_ptr()) as *const u8), (3152 as i32)) };
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    { let __lp = (ppos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((blen) as i64)); *__lp = __nv; __nv };
    return ((blen) as i64);
}

// source line 3160
unsafe extern "C" fn _sde_debugfs_conn_cmd_tx_write(mut file: *mut file, mut p: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut connector: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut input: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut token: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut input_copy: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut input_dup: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut delim: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut buffer: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
    let mut rc: i32 = 0 as i32;
    let mut strtoint: i32 = 0 as i32;
    let mut buf_size: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        '__lbl_end1: {
            connector = (((*(file)).private_data) as *mut drm_connector);
            c_conn = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
            input_dup = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            delim = ((b" \0".as_ptr()) as *const u8);
            buffer = { let mut __init: [u8; 256] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
            rc = (0 as i32);
            strtoint = (0 as i32);
            buf_size = (0 as u32);
            if ((((*(ppos))) != 0) || ((!(!(connector).is_null())))) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument(s), conn %d\n\0".as_ptr()) as *const u8), ((b"_sde_debugfs_conn_cmd_tx_write\0".as_ptr()) as *const u8), (3173 as i32), ((((connector) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector)))) as i32)) };
                return ((((22 as i32)).wrapping_neg()) as i64);
            }
            c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
            sde_kms = sde_connector_get_kms((((&raw mut (*(c_conn)).base)) as *mut drm_connector));
            if (!(!(sde_kms).is_null())) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid kms\n\0".as_ptr()) as *const u8), ((b"_sde_debugfs_conn_cmd_tx_write\0".as_ptr()) as *const u8), (3180 as i32)) };
                return ((((22 as i32)).wrapping_neg()) as i64);
            }
            if (!((((*(c_conn)).ops).cmd_transfer).is_some())) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]no cmd transfer support for connector name %s\n\0".as_ptr()) as *const u8), ((b"_sde_debugfs_conn_cmd_tx_write\0".as_ptr()) as *const u8), (3186 as i32), (((&raw mut (*(c_conn)).name)) as *mut u8)) };
                return ((((22 as i32)).wrapping_neg()) as i64);
            }
            input = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((count).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((count).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
            if (!(!(input).is_null())) {
                return ((((12 as i32)).wrapping_neg()) as i64);
            }
            sde_vm_lock(sde_kms);
            if (!(sde_vm_owns_hw(sde_kms))) {
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"op not supported due to HW unavailablity\n\0".as_ptr()) as *const u8));
                    } else {
                        (0 as i32);
                    }
                }
                rc = ((95 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            if (copy_from_user(((input) as *mut core::ffi::c_void), ((p) as *const core::ffi::c_void), count)) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]copy from user failed\n\0".as_ptr()) as *const u8), ((b"_sde_debugfs_conn_cmd_tx_write\0".as_ptr()) as *const u8), (3202 as i32)) };
                rc = ((14 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            (*(input).wrapping_offset((count) as isize)) = (0 as u8);
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    { {
}
_printk(((b"\x016[drm] Command requested for transfer to panel: %s\n\0".as_ptr()) as *const u8), input) };
                } else {
                    { {
}
_printk(((b"\x016[drm:%s:%d] Command requested for transfer to panel: %s\n\0".as_ptr()) as *const u8), ((b"_sde_debugfs_conn_cmd_tx_write\0".as_ptr()) as *const u8), (3208 as i32), input) };
                }
            }
            input_copy = kstrdup(((input) as *const u8), (3264 as u32));
            if (!(!(input_copy).is_null())) {
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            input_dup = input_copy;
            token = strsep((((&raw mut (input_copy))) as *mut *mut u8), delim);
            '__kf_loop_1: while !(token).is_null() {
                rc = kstrtoint(((token) as *const u8), (0 as u32), (((&raw mut (strtoint))) as *mut i32));
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]input buffer conversion failed\n\0".as_ptr()) as *const u8), ((b"_sde_debugfs_conn_cmd_tx_write\0".as_ptr()) as *const u8), (3221 as i32)) };
                    break '__lbl_end1;
                }
                (*((((&raw mut (buffer))) as *mut u8)).wrapping_offset(({ let __old = buf_size; let __nv = (__old).wrapping_add(1); buf_size = __nv; __old }) as isize)) = ((((strtoint) & ((255 as i32)))) as u8);
                if ((buf_size) >= ((((256 as i32)) as u32))) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]buffer size exceeding the limit %d\n\0".as_ptr()) as *const u8), ((b"_sde_debugfs_conn_cmd_tx_write\0".as_ptr()) as *const u8), (3228 as i32), (256 as i32)) };
                    rc = ((14 as i32)).wrapping_neg();
                    break '__lbl_end1;
                }
                token = strsep((((&raw mut (input_copy))) as *mut *mut u8), delim);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"command packet size in bytes: %u\n\0".as_ptr()) as *const u8), buf_size);
                } else {
                    (0 as i32);
                }
            }
            if (!((buf_size) != 0)) {
                rc = ((14 as i32)).wrapping_neg();
                break '__lbl_end1;
            }
            mutex_lock((((&raw mut (*(c_conn)).lock)) as *mut mutex));
            rc = ((((*(c_conn)).ops).cmd_transfer).unwrap_unchecked())((((&raw mut (*(c_conn)).base)) as *mut drm_connector), (*(c_conn)).display, (((((&raw mut (buffer))) as *mut u8)) as *const u8), buf_size, ((0 as i32)) != 0);
            (*(c_conn)).last_cmd_tx_sts = ((if (!((rc) != 0)) { (1 as i32) } else { (0 as i32) })) != 0;
            mutex_unlock((((&raw mut (*(c_conn)).lock)) as *mut mutex));
            rc = ((count) as i32);
        } // label: end1
        kfree(((input_dup) as *const core::ffi::c_void));
    } // label: end
    sde_vm_unlock(sde_kms);
    kfree(((input) as *const core::ffi::c_void));
    return ((rc) as i64);
    0 as i64
}

// source line 3261
unsafe extern "C" fn _sde_debugfs_conn_cmd_rx_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    (*(file)).private_data = (*(inode)).i_private;
    return nonseekable_open(inode, file);
}

// source line 3268
unsafe extern "C" fn _sde_debugfs_conn_cmd_rx_read(mut file: *mut file, mut buf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut connector: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut strs: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut strs_temp: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut blen: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut n: i32 = 0 as i32;
    let mut left_size: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err: {
        connector = (((*(file)).private_data) as *mut drm_connector);
        c_conn = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
        strs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        strs_temp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        blen = (0 as i32);
        i = (0 as i32);
        n = (0 as i32);
        left_size = (0 as i32);
        if ((*(ppos))) != 0 {
            return (0 as i64);
        }
        if (!(!(connector).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument, conn is NULL\n\0".as_ptr()) as *const u8), ((b"_sde_debugfs_conn_cmd_rx_read\0".as_ptr()) as *const u8), (3281 as i32)) };
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
        if (((((*(c_conn)).rx_len) <= ((0 as i32)))) || ((((*(c_conn)).rx_len) > ((256 as i32))))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]no valid data from panel\n\0".as_ptr()) as *const u8), ((b"_sde_debugfs_conn_cmd_rx_read\0".as_ptr()) as *const u8), (3287 as i32)) };
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        left_size = (((((*(c_conn)).rx_len).wrapping_mul((5 as i32)))).wrapping_add((1 as i32)));
        strs = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((left_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((left_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (!(!(strs).is_null())) {
            return ((((12 as i32)).wrapping_neg()) as i64);
        }
        strs_temp = strs;
        mutex_lock((((&raw mut (*(c_conn)).lock)) as *mut mutex));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(c_conn)).rx_len))) { break '__kf_loop_1; }
                n = scnprintf(strs_temp, ((left_size) as u64), ((b"0x%.2x \0".as_ptr()) as *const u8), (((*((((&raw mut (*(c_conn)).cmd_rx_buf)) as *mut u8)).wrapping_offset((i) as isize))) as i32));
                { let __old = strs_temp; let __nv = __old.wrapping_offset((n) as isize); strs_temp = __nv; __nv };
                { let __old = left_size; let __nv = __old.wrapping_sub(n); left_size = __nv; __nv };
            }
        }
        mutex_unlock((((&raw mut (*(c_conn)).lock)) as *mut mutex));
        blen = ((strlen(((strs) as *const u8))) as i32);
        if ((blen) <= ((0 as i32))) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]snprintf failed, blen %d\n\0".as_ptr()) as *const u8), ((b"_sde_debugfs_conn_cmd_rx_read\0".as_ptr()) as *const u8), (3314 as i32), blen) };
            blen = ((14 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        if (copy_to_user(((buf) as *mut core::ffi::c_void), ((strs) as *const core::ffi::c_void), ((blen) as u64))) != 0 {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]copy to user buffer failed\n\0".as_ptr()) as *const u8), ((b"_sde_debugfs_conn_cmd_rx_read\0".as_ptr()) as *const u8), (3320 as i32)) };
            blen = ((14 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        { let __lp = (ppos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((blen) as i64)); *__lp = __nv; __nv };
    } // label: err
    kfree(((strs) as *const core::ffi::c_void));
    return ((blen) as i64);
    0 as i64
}

// source line 3333
unsafe extern "C" fn _sde_debugfs_conn_cmd_rx_write(mut file: *mut file, mut p: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut connector: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut input: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut token: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut input_copy: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut input_dup: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut delim: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut buffer: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
    let mut rc: i32 = 0 as i32;
    let mut strtoint: i32 = 0 as i32;
    let mut buf_size: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        '__lbl_end1: {
            connector = (((*(file)).private_data) as *mut drm_connector);
            c_conn = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
            input_dup = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            delim = ((b" \0".as_ptr()) as *const u8);
            buffer = { let mut __init: [u8; 256] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
            rc = (0 as i32);
            strtoint = (0 as i32);
            buf_size = (0 as u32);
            if ((((*(ppos))) != 0) || ((!(!(connector).is_null())))) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument(s), conn %d\n\0".as_ptr()) as *const u8), ((b"_sde_debugfs_conn_cmd_rx_write\0".as_ptr()) as *const u8), (3345 as i32), ((((connector) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector)))) as i32)) };
                return ((((22 as i32)).wrapping_neg()) as i64);
            }
            c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
            if (!((((*(c_conn)).ops).cmd_receive).is_some())) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]no cmd receive support for connector name %s\n\0".as_ptr()) as *const u8), ((b"_sde_debugfs_conn_cmd_rx_write\0".as_ptr()) as *const u8), (3352 as i32), (((&raw mut (*(c_conn)).name)) as *mut u8)) };
                return ((((22 as i32)).wrapping_neg()) as i64);
            }
            memset((((((&raw mut (*(c_conn)).cmd_rx_buf)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((256 as i32)) as u64));
            (*(c_conn)).rx_len = (0 as i32);
            input = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((count).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((count).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
            if (!(!(input).is_null())) {
                return ((((12 as i32)).wrapping_neg()) as i64);
            }
            if (copy_from_user(((input) as *mut core::ffi::c_void), ((p) as *const core::ffi::c_void), count)) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]copy from user failed\n\0".as_ptr()) as *const u8), ((b"_sde_debugfs_conn_cmd_rx_write\0".as_ptr()) as *const u8), (3364 as i32)) };
                rc = ((14 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            (*(input).wrapping_offset((count) as isize)) = (0 as u8);
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    { {
}
_printk(((b"\x016[drm] Command requested for rx from panel: %s\n\0".as_ptr()) as *const u8), input) };
                } else {
                    { {
}
_printk(((b"\x016[drm:%s:%d] Command requested for rx from panel: %s\n\0".as_ptr()) as *const u8), ((b"_sde_debugfs_conn_cmd_rx_write\0".as_ptr()) as *const u8), (3370 as i32), input) };
                }
            }
            input_copy = kstrdup(((input) as *const u8), (3264 as u32));
            if (!(!(input_copy).is_null())) {
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            input_dup = input_copy;
            token = strsep((((&raw mut (input_copy))) as *mut *mut u8), delim);
            '__kf_loop_1: while !(token).is_null() {
                rc = kstrtoint(((token) as *const u8), (0 as u32), (((&raw mut (strtoint))) as *mut i32));
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]input buffer conversion failed\n\0".as_ptr()) as *const u8), ((b"_sde_debugfs_conn_cmd_rx_write\0".as_ptr()) as *const u8), (3383 as i32)) };
                    break '__lbl_end1;
                }
                (*((((&raw mut (buffer))) as *mut u8)).wrapping_offset(({ let __old = buf_size; let __nv = (__old).wrapping_add(1); buf_size = __nv; __old }) as isize)) = ((((strtoint) & ((255 as i32)))) as u8);
                if ((buf_size) >= ((((256 as i32)) as u32))) {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]buffer size = %d exceeding the limit %d\n\0".as_ptr()) as *const u8), ((b"_sde_debugfs_conn_cmd_rx_write\0".as_ptr()) as *const u8), (3390 as i32), buf_size, (256 as i32)) };
                    rc = ((14 as i32)).wrapping_neg();
                    break '__lbl_end1;
                }
                token = strsep((((&raw mut (input_copy))) as *mut *mut u8), delim);
            }
            if (((!(((*((((&raw mut (buffer))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) != 0))) || ((((((*((((&raw mut (buffer))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) > ((256 as i32))))) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid rx length\n\0".as_ptr()) as *const u8), ((b"_sde_debugfs_conn_cmd_rx_write\0".as_ptr()) as *const u8), (3398 as i32)) };
                rc = ((14 as i32)).wrapping_neg();
                break '__lbl_end1;
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"command packet size in bytes: %u, rx len: %u\n\0".as_ptr()) as *const u8), buf_size, (((*((((&raw mut (buffer))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32));
                } else {
                    (0 as i32);
                }
            }
            if (!((buf_size) != 0)) {
                rc = ((14 as i32)).wrapping_neg();
                break '__lbl_end1;
            }
            mutex_lock((((&raw mut (*(c_conn)).lock)) as *mut mutex));
            (*(c_conn)).rx_len = ((((*(c_conn)).ops).cmd_receive).unwrap_unchecked())((*(c_conn)).display, ((((((&raw mut (buffer))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) as *const u8), ((buf_size).wrapping_sub((((1 as i32)) as u32))), (((&raw mut (*(c_conn)).cmd_rx_buf)) as *mut u8), (((*((((&raw mut (buffer))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i64));
            mutex_unlock((((&raw mut (*(c_conn)).lock)) as *mut mutex));
            if (((*(c_conn)).rx_len) <= ((0 as i32))) {
                rc = ((22 as i32)).wrapping_neg();
            } else {
                rc = ((count) as i32);
            }
        } // label: end1
        kfree(((input_dup) as *const core::ffi::c_void));
    } // label: end
    kfree(((input) as *const core::ffi::c_void));
    return ((rc) as i64);
    0 as i64
}

// source line 3437
unsafe extern "C" fn sde_connector_init_debugfs(mut connector: *mut drm_connector) -> i32 {
    let mut sde_connector: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut info: msm_display_info = core::mem::zeroed::<msm_display_info>();
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    if (((!(!(connector).is_null()))) || ((!(!((*(connector)).debugfs_entry).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid connector\n\0".as_ptr()) as *const u8), ((b"sde_connector_init_debugfs\0".as_ptr()) as *const u8), (3444 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    sde_kms = sde_connector_get_kms(connector);
    if (!(!(sde_kms).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid kms\n\0".as_ptr()) as *const u8), ((b"sde_connector_init_debugfs\0".as_ptr()) as *const u8), (3450 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    sde_connector = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    sde_connector_get_info(connector, (((&raw mut (info))) as *mut msm_display_info));
    if (((((*(sde_connector)).ops).check_status).is_some()) && (((((info).capabilities) & ((((16 as i32)) as u32)))) != 0)) {
        debugfs_create_u32(((b"esd_status_interval\0".as_ptr()) as *const u8), (((384 as i32)) as u16), (*(connector)).debugfs_entry, (((&raw mut (*(sde_connector)).esd_status_interval)) as *mut u32));
    }
    if (((*(sde_connector)).ops).cmd_transfer).is_some() {
        if (!(!(debugfs_create_file_full(((b"tx_cmd\0".as_ptr()) as *const u8), (((384 as i32)) as u16), (*(connector)).debugfs_entry, ((connector) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (conn_cmd_tx_fops))) as *const file_operations))).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to create connector cmd_tx\n\0".as_ptr()) as *const u8), ((b"sde_connector_init_debugfs\0".as_ptr()) as *const u8), (3468 as i32)) };
            return ((12 as i32)).wrapping_neg();
        }
    }
    if (((*(sde_connector)).ops).cmd_receive).is_some() {
        if (!(!(debugfs_create_file_full(((b"rx_cmd\0".as_ptr()) as *const u8), (((384 as i32)) as u16), (*(connector)).debugfs_entry, ((connector) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (conn_cmd_rx_fops))) as *const file_operations))).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to create connector cmd_rx\n\0".as_ptr()) as *const u8), ((b"sde_connector_init_debugfs\0".as_ptr()) as *const u8), (3477 as i32)) };
            return ((12 as i32)).wrapping_neg();
        }
    }
    if (((((*(sde_connector)).connector_type) == ((15 as i32)))) && (((*((*(sde_kms)).catalog)).hw_fence_rev) != 0)) {
        debugfs_create_bool(((b"wb_hw_fence_enable\0".as_ptr()) as *const u8), (((384 as i32)) as u16), (*(connector)).debugfs_entry, (((&raw mut (*(sde_connector)).hwfence_wb_retire_fences_enable)) as *mut bool));
    }
    if (((*(sde_connector)).connector_type) == ((16 as i32))) {
        debugfs_create_u32(((b"num_bl_frames\0".as_ptr()) as *const u8), (((384 as i32)) as u16), (*(connector)).debugfs_entry, (((&raw mut (*(sde_connector)).num_bl_frames)) as *mut u32));
    }
    return (0 as i32);
}

// source line 3500
unsafe extern "C" fn sde_connector_late_register(mut connector: *mut drm_connector) -> i32 {
    return sde_connector_init_debugfs(connector);
}

// source line 3505
unsafe extern "C" fn sde_connector_early_unregister(mut connector: *mut drm_connector) {
}

// source line 3510
unsafe extern "C" fn sde_connector_fill_modes(mut connector: *mut drm_connector, mut max_width: u32, mut max_height: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut mode_count: i32 = (0 as i32);
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    sde_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if (!(!(sde_conn).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid arguments\n\0".as_ptr()) as *const u8), ((b"sde_connector_fill_modes\0".as_ptr()) as *const u8), (3518 as i32)) };
        return (0 as i32);
    }
    mode_count = drm_helper_probe_single_connector_modes(connector, max_width, max_height);
    (*(sde_conn)).max_mode_width = sde_conn_get_max_mode_width(connector);
    if (((*(sde_conn)).ops).set_allowed_mode_switch).is_some() {
        ((((*(sde_conn)).ops).set_allowed_mode_switch).unwrap_unchecked())(connector, (*(sde_conn)).display);
    }
    rc = sde_connector_set_blob_data(connector, (*(connector)).state, (((1 as i32)) as u32));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]conn%d failed to setup mode info prop, rc = %d\n\0".as_ptr()) as *const u8), ((b"sde_connector_fill_modes\0".as_ptr()) as *const u8), (3536 as i32), (if !(sde_conn).is_null() { (((*(sde_conn)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), rc) };
        return (0 as i32);
    }
    return mode_count;
}

// source line 3555
unsafe extern "C" fn sde_connector_get_modes(mut connector: *mut drm_connector) -> i32 {
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut avail_res: msm_resource_caps_info = core::mem::zeroed::<msm_resource_caps_info>();
    let mut mode_count: i32 = (0 as i32);
    if (!(!(connector).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid connector\n\0".as_ptr()) as *const u8), ((b"sde_connector_get_modes\0".as_ptr()) as *const u8), (3562 as i32)) };
        return (0 as i32);
    }
    c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if (!((((*(c_conn)).ops).get_modes).is_some())) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"missing get_modes callback\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        return (0 as i32);
    }
    memset((((((&raw mut (avail_res))) as *mut msm_resource_caps_info)) as *mut core::ffi::c_void), (0 as i32), (40u64));
    sde_connector_get_avail_res_info(connector, (((&raw mut (avail_res))) as *mut msm_resource_caps_info));
    mode_count = ((((*(c_conn)).ops).get_modes).unwrap_unchecked())(connector, (*(c_conn)).display, (((((&raw mut (avail_res))) as *mut msm_resource_caps_info)) as *const msm_resource_caps_info));
    if (!((mode_count) != 0)) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]conn%d failed to get modes\n\0".as_ptr()) as *const u8), ((b"sde_connector_get_modes\0".as_ptr()) as *const u8), (3578 as i32), (if !(c_conn).is_null() { (((*(c_conn)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return (0 as i32);
    }
    if (*(c_conn)).hdr_capable {
        sde_connector_update_hdr_props(connector);
    }
    if (((*(c_conn)).connector_type) == ((10 as i32))) {
        sde_connector_update_colorspace(connector);
    }
    return mode_count;
}

// source line 3592
unsafe extern "C" fn sde_connector_mode_valid(mut connector: *mut drm_connector, mut mode: *const drm_display_mode) -> i32 {
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut avail_res: msm_resource_caps_info = core::mem::zeroed::<msm_resource_caps_info>();
    if (((!(!(connector).is_null()))) || ((!(!(mode).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument(s), conn %pK, mode %pK\n\0".as_ptr()) as *const u8), ((b"sde_connector_mode_valid\0".as_ptr()) as *const u8), (3600 as i32), connector, mode) };
        return ((-1i128) as i32);
    }
    c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    memset((((((&raw mut (avail_res))) as *mut msm_resource_caps_info)) as *mut core::ffi::c_void), (0 as i32), (40u64));
    sde_connector_get_avail_res_info(connector, (((&raw mut (avail_res))) as *mut msm_resource_caps_info));
    if (((*(c_conn)).ops).mode_valid).is_some() {
        return ((((*(c_conn)).ops).mode_valid).unwrap_unchecked())(connector, ((mode) as *mut drm_display_mode), (*(c_conn)).display, (((((&raw mut (avail_res))) as *mut msm_resource_caps_info)) as *const msm_resource_caps_info));
    }
    return (0 as i32);
}

// source line 3620
unsafe extern "C" fn sde_connector_atomic_best_encoder(mut connector: *mut drm_connector, mut state: *mut drm_atomic_commit) -> *mut drm_encoder {
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut encoder: *mut drm_encoder = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    let mut connector_state: *mut drm_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector_state);
    if (!(!(connector).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid connector\n\0".as_ptr()) as *const u8), ((b"sde_connector_atomic_best_encoder\0".as_ptr()) as *const u8), (3628 as i32)) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_encoder);
    }
    connector_state = drm_atomic_get_new_connector_state(((state) as *const drm_atomic_commit), connector);
    c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if (((*(c_conn)).ops).atomic_best_encoder).is_some() {
        encoder = ((((*(c_conn)).ops).atomic_best_encoder).unwrap_unchecked())(connector, (*(c_conn)).display, connector_state);
    }
    return encoder;
}

// source line 3664
unsafe extern "C" fn sde_connector_atomic_check(mut connector: *mut drm_connector, mut state: *mut drm_atomic_commit) -> i32 {
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    if (!(!(connector).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid connector\n\0".as_ptr()) as *const u8), ((b"sde_connector_atomic_check\0".as_ptr()) as *const u8), (3670 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if (((*(c_conn)).ops).atomic_check).is_some() {
        return ((((*(c_conn)).ops).atomic_check).unwrap_unchecked())(connector, (*(c_conn)).display, state);
    }
    return (0 as i32);
}

// source line 3683
#[unsafe(no_mangle)]
pub unsafe extern "C" fn _sde_connector_report_panel_dead(mut conn: *mut sde_connector, mut skip_pre_kickoff: bool) {
    let mut event: drm_event = core::mem::zeroed::<drm_event>();
    let mut display: *mut dsi_display = (((*(conn)).display) as *mut dsi_display);
    if (!(!(conn).is_null())) {
        return;
    }
    if (*(conn)).panel_dead {
        return;
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"_sde_connector_report_panel_dead\0".as_ptr()) as *const u8), (3705 as i32), ((-1i128) as i32), (60333 as i32), (3235823343 as u32));
    (*(conn)).panel_dead = ((1 as i32)) != 0;
    ((*((*(display)).panel)).mi_cfg).panel_dead_flag = ((1 as i32)) != 0;
    sde_encoder_display_failure_notification((*(conn)).encoder, skip_pre_kickoff);
    (event).r#type = (2147483654 as u32);
    (event).length = (((1u64)) as u32);
    msm_mode_object_event_notify((((&raw mut ((*(conn)).base).base)) as *mut drm_mode_object), ((*(conn)).base).dev, (((&raw mut (event))) as *mut drm_event), (((((&raw mut (*(conn)).panel_dead)) as *mut bool)) as *mut u8));
    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]esd check failed report PANEL_DEAD conn_id: %d enc_id: %d\n\0".as_ptr()) as *const u8), ((b"_sde_connector_report_panel_dead\0".as_ptr()) as *const u8), (3718 as i32), (((*(conn)).base).base).id, ((*((*(conn)).encoder)).base).id) };
}

// source line 3722
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_connector_update_panel_dead(mut conn: *mut drm_connector, mut is_dead: bool) {
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    c_conn = { {
}
(((((((conn) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    (*(c_conn)).panel_dead = is_dead;
}

// source line 3731
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_conn_get_topology_name(mut conn: *mut drm_connector, mut topology: msm_display_topology) -> *const u8 {
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut topology_idx: i32 = (0 as i32);
    sde_kms = sde_connector_get_kms(conn);
    if (!(!(sde_kms).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid kms\n\0".as_ptr()) as *const u8), ((b"sde_conn_get_topology_name\0".as_ptr()) as *const u8), (3739 as i32)) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    }
    topology_idx = ((sde_rm_get_topology_name((((&raw mut (*(sde_kms)).rm)) as *mut sde_rm), topology)) as i32);
    if ((topology_idx) >= ((17 as i32))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid topology\n\0".as_ptr()) as *const u8), ((b"sde_conn_get_topology_name\0".as_ptr()) as *const u8), (3747 as i32)) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    }
    return ((*((((&raw const (e_topology_name))) as *const drm_prop_enum_list)).wrapping_offset((topology_idx) as isize))).name;
}

// source line 3754
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_connector_esd_status(mut conn: *mut drm_connector) -> i32 {
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut ret: i32 = (0 as i32);
    if (!(!(conn).is_null())) {
        return ret;
    }
    sde_conn = { {
}
(((((((conn) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if (((!(!(sde_conn).is_null()))) || ((!((((*(sde_conn)).ops).check_status).is_some())))) {
        return ret;
    }
    display = _sde_connector_get_display(sde_conn);
    if (!(!(display).is_null())) {
        return (0 as i32);
    }
    mutex_lock((((&raw mut (*(sde_conn)).lock)) as *mut mutex));
    if (atomic_read((((((&raw mut (*((*(display)).panel)).esd_recovery_pending)) as *mut atomic_t)) as *const atomic_t))) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]ESD recovery already pending\n\0".as_ptr()) as *const u8), ((b"sde_connector_esd_status\0".as_ptr()) as *const u8), (3774 as i32)) };
        mutex_unlock((((&raw mut (*(sde_conn)).lock)) as *mut mutex));
        return ((110 as i32)).wrapping_neg();
    }
    ret = ((((*(sde_conn)).ops).check_status).unwrap_unchecked())((((&raw mut (*(sde_conn)).base)) as *mut drm_connector), (*(sde_conn)).display, ((1 as i32)) != 0);
    mutex_unlock((((&raw mut (*(sde_conn)).lock)) as *mut mutex));
    if ((ret) <= ((0 as i32))) {
        sde_connector_schedule_status_work(conn, ((0 as i32)) != 0);
        _sde_connector_report_panel_dead(sde_conn, ((1 as i32)) != 0);
        ret = ((110 as i32)).wrapping_neg();
    } else {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"Successfully received TE from panel\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        ret = (0 as i32);
    }
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_connector_esd_status\0".as_ptr()) as *const u8), (3797 as i32), ((-1i128) as i32), ret, (3235823343 as u32));
    return ret;
}

// source line 3802
unsafe extern "C" fn sde_connector_check_status_work(mut work: *mut work_struct) {
    let mut conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut rc: i32 = (0 as i32);
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut dsi_display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut esd_config: *mut drm_panel_esd_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_panel_esd_config);
    conn = { {
}
(((((((to_delayed_work(work)) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((3992 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if (!(!(conn).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]not able to get connector object\n\0".as_ptr()) as *const u8), ((b"sde_connector_check_status_work\0".as_ptr()) as *const u8), (3815 as i32)) };
        return;
    }
    mutex_lock((((&raw mut (*(conn)).lock)) as *mut mutex));
    dev = (*(((*(conn)).base).dev)).dev;
    if (((((((!((((*(conn)).ops).check_status).is_some()))) || ((((dev_pm_info::__bf_get_is_suspended((((&raw mut (*(dev)).power)) as *const dev_pm_info))) as i32)) != 0))) || ((((*(conn)).lp_mode) == ((5 as i32)))))) || ((((*(conn)).lp_mode) == ((2 as i32))))) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"dpms mode: %d\n\0".as_ptr()) as *const u8), (*(conn)).dpms_mode);
            } else {
                (0 as i32);
            }
        }
        mutex_unlock((((&raw mut (*(conn)).lock)) as *mut mutex));
        return;
    }
    if (((*(conn)).connector_type) == ((16 as i32))) {
        dsi_display = (((*(conn)).display) as *mut dsi_display);
    }
    rc = ((((*(conn)).ops).check_status).unwrap_unchecked())((((&raw mut (*(conn)).base)) as *mut drm_connector), (*(conn)).display, ((0 as i32)) != 0);
    mutex_unlock((((&raw mut (*(conn)).lock)) as *mut mutex));
    if ((rc) > ((0 as i32))) {
        let mut interval: u32 = 0 as u32;
        if ((!(dsi_display).is_null()) && (!((*(dsi_display)).panel).is_null())) {
            esd_config = (((&raw mut (*((*(dsi_display)).panel)).esd_config)) as *mut drm_panel_esd_config);
        }
        if !(esd_config).is_null() {
            interval = (if ((*(esd_config)).esd_status_interval) != 0 { (*(esd_config)).esd_status_interval } else { (((5000 as i32)) as u32) });
        } else {
            interval = (if ((*(conn)).esd_status_interval) != 0 { (*(conn)).esd_status_interval } else { (((5000 as i32)) as u32) });
        }
        schedule_delayed_work((((&raw mut (*(conn)).status_work)) as *mut delayed_work), msecs_to_jiffies(interval));
        return;
    }
    _sde_connector_report_panel_dead(conn, ((0 as i32)) != 0);
}

// source line 3891
unsafe extern "C" fn sde_connector_populate_mode_info(mut conn: *mut drm_connector, mut info: *mut sde_kms_info) -> i32 {
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut mode: *mut drm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_display_mode);
    let mut mode_info: msm_mode_info = core::mem::zeroed::<msm_mode_info>();
    let mut freq_step_list: *mut msm_freq_step_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_freq_step_list);
    let mut topo_name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    sde_kms = sde_connector_get_kms(conn);
    if (!(!(sde_kms).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid kms\n\0".as_ptr()) as *const u8), ((b"sde_connector_populate_mode_info\0".as_ptr()) as *const u8), (3904 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    c_conn = { {
}
(((((((conn) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if (!((((*(c_conn)).ops).get_mode_info).is_some())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]conn%d get_mode_info not defined\n\0".as_ptr()) as *const u8), ((b"sde_connector_populate_mode_info\0".as_ptr()) as *const u8), (3910 as i32), (if !(c_conn).is_null() { (((*(c_conn)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) })) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        mode = { {
}
((((((((*((((&raw mut (*(conn)).modes)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_display_mode) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_display_mode = { {
}
(((((((((*(mode)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_display_mode) }; mode = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(mode)).head)) as *mut list_head)) as *const list_head), (((((&raw mut (*(conn)).modes)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            memset((((((&raw mut (mode_info))) as *mut msm_mode_info)) as *mut core::ffi::c_void), (0 as i32), (928u64));
            rc = sde_connector_get_mode_info((((&raw mut (*(c_conn)).base)) as *mut drm_connector), ((mode) as *const drm_display_mode), (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_sub_mode), (((&raw mut (mode_info))) as *mut msm_mode_info));
            if (rc) != 0 {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]conn%d failed to get mode info for mode %s\n\0".as_ptr()) as *const u8), ((b"sde_connector_populate_mode_info\0".as_ptr()) as *const u8), (3923 as i32), (if !(c_conn).is_null() { (((*(c_conn)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((&raw mut (*(mode)).name)) as *mut u8)) };
                continue '__kf_loop_1;
            }
            sde_kms_info_add_keystr(info, ((b"mode_name\0".as_ptr()) as *const u8), (((((&raw mut (*(mode)).name)) as *mut u8)) as *const u8));
            sde_kms_info_add_keyint(info, ((b"bit_clk_rate\0".as_ptr()) as *const u8), (((mode_info).clk_rate) as i64));
            if (((*(c_conn)).ops).set_submode_info).is_some() {
                ((((*(c_conn)).ops).set_submode_info).unwrap_unchecked())(conn, ((info) as *mut core::ffi::c_void), (*(c_conn)).display, mode);
            } else {
                topo_name = sde_conn_get_topology_name(conn, (mode_info).topology);
                if !(topo_name).is_null() {
                    sde_kms_info_add_keystr(info, ((b"topology\0".as_ptr()) as *const u8), topo_name);
                }
            }
            sde_kms_info_add_keyint(info, ((b"qsync_min_fps\0".as_ptr()) as *const u8), (((mode_info).qsync_min_fps) as i64));
            if (!(((*(c_conn)).vrr_caps).video_mrr_support)) {
                sde_kms_info_add_keyint(info, ((b"avr_step_fps\0".as_ptr()) as *const u8), (((mode_info).avr_step_fps) as i64));
            }
            if !((mode_info).freq_step_list).is_null() {
                freq_step_list = (mode_info).freq_step_list;
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < ((*(freq_step_list)).count))) { break '__kf_loop_2; }
                        sde_kms_info_add_keyint(info, ((b"Frame_interval:\0".as_ptr()) as *const u8), ((((*((*(freq_step_list)).freq_pattern).wrapping_offset((i) as isize))).frame_interval) as i64));
                        sde_kms_info_add_keyint(info, ((b"usecase:\0".as_ptr()) as *const u8), ((((*((*(freq_step_list)).freq_pattern).wrapping_offset((i) as isize))).usecase_idx) as i64));
                        sde_kms_info_add_list(info, ((b"Pattern:\0".as_ptr()) as *const u8), ((*((*(freq_step_list)).freq_pattern).wrapping_offset((i) as isize))).freq_stepping_seq, ((((*((*(freq_step_list)).freq_pattern).wrapping_offset((i) as isize))).length) as u64));
                    }
                }
            }
            if ((*(c_conn)).vrr_caps).video_psr_support {
                sde_kms_info_add_keyint(info, ((b"has_vhm_support\0".as_ptr()) as *const u8), (((1 as i32)) as i64));
            }
            if ((*(c_conn)).vrr_caps).vrr_support {
                sde_kms_info_add_keyint(info, ((b"early_ept_timeout\0".as_ptr()) as *const u8), (58000000 as i64));
            }
            sde_kms_info_add_keyint(info, ((b"has_cwb_crop\0".as_ptr()) as *const u8), (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((4 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((4 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) })) as i64));
            sde_kms_info_add_keyint(info, ((b"has_dedicated_cwb_support\0".as_ptr()) as *const u8), (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((6 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((6 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) })) as i64));
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((7 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((7 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
                sde_kms_info_add_keyint(info, ((b"max_cwb\0".as_ptr()) as *const u8), (((2 as i32)) as i64));
            } else {
                sde_kms_info_add_keyint(info, ((b"max_cwb\0".as_ptr()) as *const u8), (((1 as i32)) as i64));
            }
            sde_kms_info_add_keyint(info, ((b"mdp_transfer_time_us\0".as_ptr()) as *const u8), (((mode_info).mdp_transfer_time_us) as i64));
            if ((((mode_info).mdp_transfer_time_us_min) != 0) && (((mode_info).mdp_transfer_time_us_max) != 0)) {
                sde_kms_info_add_keyint(info, ((b"mdp_transfer_time_us_min\0".as_ptr()) as *const u8), (((mode_info).mdp_transfer_time_us_min) as i64));
                sde_kms_info_add_keyint(info, ((b"mdp_transfer_time_us_max\0".as_ptr()) as *const u8), (((mode_info).mdp_transfer_time_us_max) as i64));
            }
            sde_kms_info_add_keyint(info, ((b"allowed_mode_switch\0".as_ptr()) as *const u8), (((mode_info).allowed_mode_switches) as i64));
            if (!((((mode_info).roi_caps).num_roi) != 0)) {
                continue '__kf_loop_1;
            }
            sde_kms_info_add_keyint(info, ((b"partial_update_num_roi\0".as_ptr()) as *const u8), ((((mode_info).roi_caps).num_roi) as i64));
            sde_kms_info_add_keyint(info, ((b"partial_update_xstart\0".as_ptr()) as *const u8), (((((mode_info).roi_caps).align).xstart_pix_align) as i64));
            sde_kms_info_add_keyint(info, ((b"partial_update_walign\0".as_ptr()) as *const u8), (((((mode_info).roi_caps).align).width_pix_align) as i64));
            sde_kms_info_add_keyint(info, ((b"partial_update_wmin\0".as_ptr()) as *const u8), (((((mode_info).roi_caps).align).min_width) as i64));
            sde_kms_info_add_keyint(info, ((b"partial_update_ystart\0".as_ptr()) as *const u8), (((((mode_info).roi_caps).align).ystart_pix_align) as i64));
            sde_kms_info_add_keyint(info, ((b"partial_update_halign\0".as_ptr()) as *const u8), (((((mode_info).roi_caps).align).height_pix_align) as i64));
            sde_kms_info_add_keyint(info, ((b"partial_update_hmin\0".as_ptr()) as *const u8), (((((mode_info).roi_caps).align).min_height) as i64));
            sde_kms_info_add_keyint(info, ((b"partial_update_roimerge\0".as_ptr()) as *const u8), ((((mode_info).roi_caps).merge_rois) as i64));
        }
    }
    return rc;
}

// source line 4010
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_connector_set_blob_data(mut conn: *mut drm_connector, mut state: *mut drm_connector_state, mut prop_id: u32) -> i32 {
    let mut info: *mut sde_kms_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms_info);
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut sde_conn_state: *mut sde_connector_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
    let mut mode_info: msm_mode_info = core::mem::zeroed::<msm_mode_info>();
    let mut blob: *mut *mut drm_property_blob = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut drm_property_blob);
    let mut rc: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit: {
        c_conn = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
        sde_conn_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector_state);
        blob = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut drm_property_blob);
        rc = (0 as i32);
        c_conn = { {
}
(((((((conn) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
        if (!(!(c_conn).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument\n\0".as_ptr()) as *const u8), ((b"sde_connector_set_blob_data\0".as_ptr()) as *const u8), (4023 as i32)) };
            return ((22 as i32)).wrapping_neg();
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
            return ((12 as i32)).wrapping_neg();
        }
        sde_kms_info_reset(info);
        match ((prop_id) as i128) {
            0 => '__kf_sw_1: {
                memset((((((&raw mut (mode_info))) as *mut msm_mode_info)) as *mut core::ffi::c_void), (0 as i32), (928u64));
                if !(state).is_null() {
                    sde_conn_state = { {
}
(((((((state) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector_state) };
                    memcpy((((((&raw mut (mode_info))) as *mut msm_mode_info)) as *mut core::ffi::c_void), (((((&raw mut (*(sde_conn_state)).mode_info)) as *mut msm_mode_info)) as *const core::ffi::c_void), (928u64));
                } else {
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"conn%d invalid connector state\n\0".as_ptr()) as *const u8), (if !(c_conn).is_null() { (((*(c_conn)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }));
                        } else {
                            (0 as i32);
                        }
                    }
                }
                if (((*(c_conn)).ops).set_info_blob).is_some() {
                    rc = ((((*(c_conn)).ops).set_info_blob).unwrap_unchecked())(conn, ((info) as *mut core::ffi::c_void), (*(c_conn)).display, (((&raw mut (mode_info))) as *mut msm_mode_info));
                    if (rc) != 0 {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]conn%d set_info_blob failed, %d\n\0".as_ptr()) as *const u8), ((b"sde_connector_set_blob_data\0".as_ptr()) as *const u8), (4057 as i32), (if !(c_conn).is_null() { (((*(c_conn)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), rc) };
                        break '__lbl_exit;
                    }
                }
                blob = (((&raw mut (*(c_conn)).blob_caps)) as *mut *mut drm_property_blob);
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                rc = sde_connector_populate_mode_info(conn, info);
                if (rc) != 0 {
                    { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]conn%d mode info population failed, %d\n\0".as_ptr()) as *const u8), ((b"sde_connector_set_blob_data\0".as_ptr()) as *const u8), (4069 as i32), (if !(c_conn).is_null() { (((*(c_conn)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), rc) };
                    break '__lbl_exit;
                }
                blob = (((&raw mut (*(c_conn)).blob_mode_info)) as *mut *mut drm_property_blob);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]conn%d invalid prop_id: %d\n\0".as_ptr()) as *const u8), ((b"sde_connector_set_blob_data\0".as_ptr()) as *const u8), (4075 as i32), (if !(c_conn).is_null() { (((*(c_conn)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), prop_id) };
                break '__lbl_exit;
            },
        }
        msm_property_set_blob((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), blob, (((if !(info).is_null() { (((&raw mut (*(info)).data)) as *mut u8) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8) })) as *mut core::ffi::c_void), (((if !(info).is_null() { (((*(info)).len).wrapping_add((((1 as i32)) as u32))) } else { (0 as u32) })) as u64), prop_id);
    } // label: exit
    vfree(((info) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 4090
unsafe extern "C" fn _sde_connector_install_qsync_properties(mut sde_kms: *mut sde_kms, mut c_conn: *mut sde_connector, mut dsi_display: *mut dsi_display, mut display_info: *mut msm_display_info) {
    static e_avr_step_state: [drm_prop_enum_list; 3] = unsafe { { let mut __init: [drm_prop_enum_list; 3] = core::mem::zeroed();
__init[0].r#type = (0 as i32);
__init[0].name = ((b"avr_step_none\0".as_ptr()) as *const u8);
__init[1].r#type = (1 as i32);
__init[1].name = ((b"avr_step_enable\0".as_ptr()) as *const u8);
__init[2].r#type = (2 as i32);
__init[2].name = ((b"avr_step_disable\0".as_ptr()) as *const u8);
__init } };
    if ((((((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((20 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((20 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) })) != 0) && (!(dsi_display).is_null()))) && (!((*(dsi_display)).panel).is_null()))) && ((((((*((*(dsi_display)).panel)).qsync_caps).qsync_support) as i32)) != 0)) {
        msm_property_install_enum((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), ((b"qsync_mode\0".as_ptr()) as *const u8), (0 as i32), (0 as i32), (((&raw const (e_qsync_mode))) as *const drm_prop_enum_list), (((3 as u64)) as i32), (0 as u32), (((34 as i32)) as u32));
        if ((((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((36 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((36 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) })) != 0) && (((((*(display_info)).capabilities) & ((((2 as i32)) as u32)))) != 0)) {
            msm_property_install_range((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), ((b"EPT_FPS\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (((!((0 as u32)))) as u64), (0 as u64), (((39 as i32)) as u32));
        }
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((21 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((21 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
        msm_property_install_enum((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), ((b"avr_step_state\0".as_ptr()) as *const u8), (0 as i32), (0 as i32), (((&raw const (e_avr_step_state))) as *const drm_prop_enum_list), (((3 as u64)) as i32), (0 as u32), (((37 as i32)) as u32));
    }
}

// source line 4117
unsafe extern "C" fn _sde_connector_install_properties(mut dev: *mut drm_device, mut sde_kms: *mut sde_kms, mut c_conn: *mut sde_connector, mut connector_type: i32, mut display: *mut core::ffi::c_void, mut display_info: *mut msm_display_info) -> i32 {
    let mut dsi_display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut rc: i32 = 0 as i32;
    let mut connector: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut panel_id: u64 = (((!((0 as i32)))) as u64);
    msm_property_install_blob((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), ((b"capabilities\0".as_ptr()) as *const u8), (4 as i32), (0 as u32));
    rc = sde_connector_set_blob_data((((&raw mut (*(c_conn)).base)) as *mut drm_connector), (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector_state), (0 as u32));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]conn%d failed to setup connector info, rc = %d\n\0".as_ptr()) as *const u8), ((b"_sde_connector_install_properties\0".as_ptr()) as *const u8), (4134 as i32), (if !(c_conn).is_null() { (((*(c_conn)).base).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), rc) };
        return rc;
    }
    connector = (((&raw mut (*(c_conn)).base)) as *mut drm_connector);
    msm_property_install_blob((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), ((b"mode_properties\0".as_ptr()) as *const u8), (4 as i32), (((1 as i32)) as u32));
    if ((connector_type) == ((16 as i32))) {
        dsi_display = _sde_connector_get_display(c_conn);
        if ((!(dsi_display).is_null()) && (!((*(dsi_display)).panel).is_null())) {
            msm_property_install_blob((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), ((b"dimming_bl_lut\0".as_ptr()) as *const u8), (16 as i32), (((8 as i32)) as u32));
            msm_property_install_range((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), ((b"dimming_dyn_ctrl\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (((!((0 as i32)))) as u64), (0 as u64), (((24 as i32)) as u32));
            msm_property_install_range((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), ((b"dimming_min_bl\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), ((((*((*(dsi_display)).panel)).bl_config).brightness_max_level) as u64), (0 as u64), (((25 as i32)) as u32));
        }
        if ((((!(dsi_display).is_null()) && (!((*(dsi_display)).panel).is_null()))) && (((((*((*(dsi_display)).panel)).hdr_props).hdr_enabled) == ((((1 as i32)) as u32))))) {
            msm_property_install_blob((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), ((b"hdr_properties\0".as_ptr()) as *const u8), (4 as i32), (((2 as i32)) as u32));
            msm_property_set_blob((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), (((&raw mut (*(c_conn)).blob_hdr)) as *mut *mut drm_property_blob), (((((&raw mut (*((*(dsi_display)).panel)).hdr_props)) as *mut drm_panel_hdr_properties)) as *mut core::ffi::c_void), (44u64), (((2 as i32)) as u32));
        }
        if ((((!(dsi_display).is_null()) && (!((*(dsi_display)).panel).is_null()))) && ((((((*((*(dsi_display)).panel)).dyn_clk_caps).dyn_clk_support) as i32)) != 0)) {
            msm_property_install_range((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), ((b"dyn_bit_clk\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (((!((0 as i32)))) as u64), (0 as u64), (((23 as i32)) as u32));
        }
        msm_property_install_range((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), ((b"dyn_transfer_time\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (((1000000 as i32)) as u64), (0 as u64), (((27 as i32)) as u32));
        mutex_lock((((&raw mut ((*(((*(c_conn)).base).dev)).mode_config).mutex)) as *mut mutex));
        sde_connector_fill_modes((((&raw mut (*(c_conn)).base)) as *mut drm_connector), ((*(dev)).mode_config).max_width, ((*(dev)).mode_config).max_height);
        mutex_unlock((((&raw mut ((*(((*(c_conn)).base).dev)).mode_config).mutex)) as *mut mutex));
    }
    msm_property_install_volatile_range((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), ((b"sde_drm_roi_v1\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (((!((0 as i32)))) as u64), (0 as u64), (((19 as i32)) as u32));
    _sde_connector_install_dither_property(dev, sde_kms, c_conn);
    if ((connector_type) == ((10 as i32))) {
        let mut hdr: drm_msm_ext_hdr_properties = { let mut __init: drm_msm_ext_hdr_properties = core::mem::zeroed();
__init.hdr_metadata_type_one = (0 as u8);
__init };
        (*(c_conn)).hdr_capable = ((1 as i32)) != 0;
        msm_property_install_blob((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), ((b"ext_hdr_properties\0".as_ptr()) as *const u8), (4 as i32), (((3 as i32)) as u32));
        msm_property_set_blob((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), (((&raw mut (*(c_conn)).blob_ext_hdr)) as *mut *mut drm_property_blob), (((((&raw mut (hdr))) as *mut drm_msm_ext_hdr_properties)) as *mut core::ffi::c_void), (28u64), (((3 as i32)) as u32));
        if (((*(c_conn)).ops).install_properties).is_some() {
            ((((*(c_conn)).ops).install_properties).unwrap_unchecked())(display, connector);
        }
    }
    msm_property_install_volatile_range((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), ((b"hdr_metadata\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (((!((0 as i32)))) as u64), (0 as u64), (((6 as i32)) as u32));
    if (!(sde_encoder_is_loopback_display((*(c_conn)).encoder))) {
        msm_property_install_volatile_range((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), ((b"RETIRE_FENCE\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (((!((0 as i32)))) as u64), (0 as u64), (((13 as i32)) as u32));
        msm_property_install_volatile_range((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), ((b"RETIRE_FENCE_OFFSET\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (((!((0 as i32)))) as u64), (0 as u64), (((14 as i32)) as u32));
    }
    msm_property_install_range((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), ((b"autorefresh\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (((6 as i32)) as u64), (0 as u64), (((31 as i32)) as u32));
    (*(c_conn)).vrr_caps = (*(display_info)).vrr_caps;
    if (((((((*(c_conn)).vrr_caps).vrr_support) as i32)) != 0) && ((!(((*(c_conn)).vrr_caps).video_mrr_support)))) {
        msm_property_install_range((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), ((b"frame_interval\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (!((0 as u64))), (0 as u64), (((40 as i32)) as u32));
        msm_property_install_range((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), ((b"usecase_idx\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (!((0 as u64))), (0 as u64), (((41 as i32)) as u32));
    }
    if ((connector_type) == ((16 as i32))) {
        _sde_connector_install_qsync_properties(sde_kms, c_conn, dsi_display, display_info);
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((35 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((35 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            msm_property_install_range((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), ((b"EPT\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (!((0 as u64))), (0 as u64), (((38 as i32)) as u32));
        }
        msm_property_install_enum((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), ((b"dsc_mode\0".as_ptr()) as *const u8), (0 as i32), (0 as i32), (((&raw const (e_dsc_mode))) as *const drm_prop_enum_list), (((3 as u64)) as i32), (0 as u32), (((43 as i32)) as u32));
        if ((((((!(dsi_display).is_null()) && (!((*(dsi_display)).panel).is_null()))) && (((((*(display_info)).capabilities) & ((((2 as i32)) as u32)))) != 0))) && (((((*(display_info)).capabilities) & ((((1 as i32)) as u32)))) != 0)) {
            msm_property_install_enum((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), ((b"panel_mode\0".as_ptr()) as *const u8), (0 as i32), (0 as i32), (((&raw const (e_panel_mode))) as *const drm_prop_enum_list), (((3 as u64)) as i32), (((if (((*((*(dsi_display)).panel)).panel_mode) == ((((1 as i32)) as u32))) { (0 as i32) } else { (1 as i32) })) as u32), (((36 as i32)) as u32));
        }
        msm_property_install_enum((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), ((b"bpp_mode\0".as_ptr()) as *const u8), (0 as i32), (0 as i32), (((&raw const (e_bpp_mode))) as *const drm_prop_enum_list), (((3 as u64)) as i32), (0 as u32), (((47 as i32)) as u32));
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((22 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((22 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            msm_property_install_blob((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), ((b"DEMURA_PANEL_ID\0".as_ptr()) as *const u8), (4 as i32), (((7 as i32)) as u32));
            msm_property_set_blob((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), (((&raw mut (*(c_conn)).blob_panel_id)) as *mut *mut drm_property_blob), (((((&raw mut (panel_id))) as *mut u64)) as *mut core::ffi::c_void), (8u64), (((7 as i32)) as u32));
        }
    }
    if ((((((*(display_info)).capabilities) & ((((2 as i32)) as u32)))) != 0) || (((connector_type) == ((15 as i32))))) {
        msm_property_install_enum((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), ((b"frame_trigger_mode\0".as_ptr()) as *const u8), (0 as i32), (0 as i32), (((&raw const (e_frame_trigger_mode))) as *const drm_prop_enum_list), (((3 as u64)) as i32), (0 as u32), (((35 as i32)) as u32));
    }
    msm_property_install_range((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), ((b"bl_scale\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (((1024 as i32)) as u64), (((1024 as i32)) as u64), (((20 as i32)) as u32));
    msm_property_install_range((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), ((b"sv_bl_scale\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), (((!((0 as u32)))) as u64), (((65535 as i32)) as u64), (((21 as i32)) as u32));
    (*(c_conn)).bl_scale_dirty = ((0 as i32)) != 0;
    (*(c_conn)).bl_scale = (((1024 as i32)) as u32);
    (*(c_conn)).bl_scale_sv = (((65535 as i32)) as u32);
    if ((connector_type) == ((10 as i32))) {
        msm_property_install_range((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), ((b"supported_colorspaces\0".as_ptr()) as *const u8), (4 as i32), (0 as u64), (((65535 as i32)) as u64), (0 as u64), (((22 as i32)) as u32));
    }
    msm_property_install_enum((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), ((b"topology_name\0".as_ptr()) as *const u8), (4 as i32), (0 as i32), (((&raw const (e_topology_name))) as *const drm_prop_enum_list), (((17 as u64)) as i32), (0 as u32), (((29 as i32)) as u32));
    msm_property_install_enum((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), ((b"topology_control\0".as_ptr()) as *const u8), (0 as i32), (1 as i32), (((&raw const (e_topology_control))) as *const drm_prop_enum_list), (((6 as u64)) as i32), (0 as u32), (((30 as i32)) as u32));
    if (!(sde_encoder_is_loopback_display((*(c_conn)).encoder))) {
        msm_property_install_enum((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), ((b"LP\0".as_ptr()) as *const u8), (0 as i32), (0 as i32), (((&raw const (e_power_mode))) as *const drm_prop_enum_list), (((4 as u64)) as i32), (0 as u32), (((32 as i32)) as u32));
    }
    mi_sde_connector_install_properties(c_conn);
    if ((connector_type) == ((16 as i32))) {
        dsi_display = ((display) as *mut dsi_display);
        if ((!(dsi_display).is_null()) && (!((*(dsi_display)).panel).is_null())) {
            msm_property_install_range((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), ((b"brightness\0".as_ptr()) as *const u8), (0 as i32), (0 as u64), ((((*((*(dsi_display)).panel)).bl_config).brightness_max_level) as u64), (0 as u64), (((28 as i32)) as u32));
        }
    }
    return (0 as i32);
}

// source line 4330
unsafe extern "C" fn panel_power_state_show(mut device: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    conn = ((dev_get_drvdata(((device) as *const device))) as *mut drm_connector);
    sde_conn = { {
}
(((((((conn) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    return ((scnprintf(buf, (4096 as u64), ((b"%d\n\0".as_ptr()) as *const u8), (*(sde_conn)).last_panel_power_mode)) as i64);
}

// source line 4342
unsafe extern "C" fn twm_enable_store(mut device: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut dsi_display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut rc: i32 = 0 as i32;
    let mut data: i32 = 0 as i32;
    conn = ((dev_get_drvdata(((device) as *const device))) as *mut drm_connector);
    sde_conn = { {
}
(((((((conn) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    dsi_display = (((*(sde_conn)).display) as *mut dsi_display);
    rc = kstrtoint(buf, (((10 as i32)) as u32), (((&raw mut (data))) as *mut i32));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]kstrtoint failed, rc = %d\n\0".as_ptr()) as *const u8), ((b"twm_enable_store\0".as_ptr()) as *const u8), (4356 as i32), rc) };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    (*(sde_conn)).twm_en = ((if (data) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
    (*(dsi_display)).twm_enabled = (*(sde_conn)).twm_en;
    (*(sde_conn)).allow_bl_update = ((if (data) != 0 { (0 as i32) } else { (1 as i32) })) != 0;
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"TWM: %s\n\0".as_ptr()) as *const u8), (if ((((*(sde_conn)).twm_en) as i32)) != 0 { ((b"ENABLED\0".as_ptr()) as *mut u8) } else { ((b"DISABLED\0".as_ptr()) as *mut u8) }));
        } else {
            (0 as i32);
        }
    }
    return ((count) as i64);
}

// source line 4367
unsafe extern "C" fn twm_enable_show(mut device: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    conn = ((dev_get_drvdata(((device) as *const device))) as *mut drm_connector);
    sde_conn = { {
}
(((((((conn) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"TWM: %s\n\0".as_ptr()) as *const u8), (if ((((*(sde_conn)).twm_en) as i32)) != 0 { ((b"ENABLED\0".as_ptr()) as *mut u8) } else { ((b"DISABLED\0".as_ptr()) as *mut u8) }));
        } else {
            (0 as i32);
        }
    }
    return ((scnprintf(buf, (4096 as u64), ((b"%d\n\0".as_ptr()) as *const u8), (((*(sde_conn)).twm_en) as i32))) as i64);
}

// source line 4397
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_connector_post_init(mut dev: *mut drm_device, mut conn: *mut drm_connector) -> i32 {
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut rc: i32 = (0 as i32);
    if (((((((!(!(dev).is_null()))) || ((!(!((*(dev)).primary).is_null()))))) || ((!(!((*((*(dev)).primary)).kdev).is_null()))))) || ((!(!(conn).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid input param(s)\n\0".as_ptr()) as *const u8), ((b"sde_connector_post_init\0".as_ptr()) as *const u8), (4403 as i32)) };
        rc = ((22 as i32)).wrapping_neg();
        return rc;
    }
    c_conn = { {
}
(((((((conn) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if (((*(conn)).connector_type) != ((16 as i32))) {
        return rc;
    }
    (*(c_conn)).sysfs_dev = device_create_with_groups((*((*((*(dev)).primary)).kdev)).class, (*((*(dev)).primary)).kdev, (0 as u32), ((conn) as *mut core::ffi::c_void), (((&raw mut (sde_connector_attr_groups))) as *mut *const attribute_group), ((b"sde-conn-%d-%s\0".as_ptr()) as *const u8), (*(conn)).index, (*(conn)).name);
    if IS_ERR_OR_NULL((((*(c_conn)).sysfs_dev) as *const core::ffi::c_void)) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]connector:%u sysfs create failed rc:%ld\n\0".as_ptr()) as *const u8), ((b"sde_connector_post_init\0".as_ptr()) as *const u8), (4419 as i32), ((*(c_conn)).base).index, __kforge_ptr_err((((*(c_conn)).sysfs_dev) as *const core::ffi::c_void))) };
        if (!(!((*(c_conn)).sysfs_dev).is_null())) {
            rc = ((22 as i32)).wrapping_neg();
        } else {
            rc = ((__kforge_ptr_err((((*(c_conn)).sysfs_dev) as *const core::ffi::c_void))) as i32);
        }
    }
    return rc;
}

// source line 4429
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_connector_init(mut dev: *mut drm_device, mut encoder: *mut drm_encoder, mut panel: *mut drm_panel, mut display: *mut core::ffi::c_void, mut ops: *const sde_connector_ops, mut connector_poll: i32, mut connector_type: i32, mut shared: bool) -> *mut drm_connector {
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut dsi_display: *mut dsi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dsi_display);
    let mut display_info: msm_display_info = core::mem::zeroed::<msm_display_info>();
    let mut rc: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__1: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__2: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_error_free_conn: {
        '__lbl_error_cleanup_conn: {
            '__lbl_error_cleanup_fence: {
                '__lbl_error_destroy_property: {
                    c_conn = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
                    if (((((!(!(dev).is_null()))) || ((!(!((*(dev)).dev_private).is_null()))))) || ((!(!(encoder).is_null())))) {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid argument(s), dev %pK, enc %pK\n\0".as_ptr()) as *const u8), ((b"sde_connector_init\0".as_ptr()) as *const u8), (4448 as i32), dev, encoder) };
                        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut drm_connector);
                    }
                    r#priv = (((*(dev)).dev_private) as *mut msm_drm_private);
                    if (!(!((*(r#priv)).kms).is_null())) {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid kms reference\n\0".as_ptr()) as *const u8), ((b"sde_connector_init\0".as_ptr()) as *const u8), (4454 as i32)) };
                        return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut drm_connector);
                    }
                    c_conn = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((4664u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((4664u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_connector);
                    if (!(!(c_conn).is_null())) {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to alloc sde connector\n\0".as_ptr()) as *const u8), ((b"sde_connector_init\0".as_ptr()) as *const u8), (4460 as i32)) };
                        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut drm_connector);
                    }
                    memset((((((&raw mut (display_info))) as *mut msm_display_info)) as *mut core::ffi::c_void), (0 as i32), (152u64));
                    rc = drm_connector_init(dev, (((&raw mut (*(c_conn)).base)) as *mut drm_connector), (((&raw const (sde_connector_ops))) as *const drm_connector_funcs), connector_type);
                    if (rc) != 0 {
                        break '__lbl_error_free_conn;
                    }
                    {
                        spinlock_check((((&raw mut (*(c_conn)).event_lock)) as *mut spinlock));
                        (*((((&raw mut (*(c_conn)).event_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
                    }
                    (*(c_conn)).shared = shared;
                    (*(c_conn)).panel = panel;
                    (*(c_conn)).connector_type = connector_type;
                    (*(c_conn)).encoder = encoder;
                    (*(c_conn)).display = display;
                    (*(c_conn)).dpms_mode = (0 as i32);
                    (*(c_conn)).lp_mode = (0 as i32);
                    (*(c_conn)).last_panel_power_mode = (0 as i32);
                    (*(c_conn)).max_esd_check_power_mode = (0 as i32);
                    (*(c_conn)).twm_en = ((0 as i32)) != 0;
                    sde_kms = { {
}
((((((((*(r#priv)).kms) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_kms) };
                    if !((*((((&raw mut (*(sde_kms)).vbif)) as *mut *mut core::ffi::c_void)).wrapping_offset(((1 as i32)) as isize))).is_null() {
                        (*((((&raw mut (*(c_conn)).aspace)) as *mut *mut msm_gem_address_space)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut (*(sde_kms)).aspace)) as *mut *mut msm_gem_address_space)).wrapping_offset(((1 as i32)) as isize));
                        (*((((&raw mut (*(c_conn)).aspace)) as *mut *mut msm_gem_address_space)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut (*(sde_kms)).aspace)) as *mut *mut msm_gem_address_space)).wrapping_offset(((3 as i32)) as isize));
                    } else {
                        (*((((&raw mut (*(c_conn)).aspace)) as *mut *mut msm_gem_address_space)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut (*(sde_kms)).aspace)) as *mut *mut msm_gem_address_space)).wrapping_offset(((0 as i32)) as isize));
                        (*((((&raw mut (*(c_conn)).aspace)) as *mut *mut msm_gem_address_space)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut (*(sde_kms)).aspace)) as *mut *mut msm_gem_address_space)).wrapping_offset(((2 as i32)) as isize));
                    }
                    if !(ops).is_null() {
                        (*(c_conn)).ops = (*(ops));
                    }
                    if ((((!(ops).is_null()) && (((*(ops)).atomic_best_encoder).is_some()))) && (((*(ops)).atomic_check).is_some())) {
                        ((*(c_conn)).base).helper_private = (((&raw const (sde_connector_helper_ops_v2))) as *const drm_connector_helper_funcs);
                    } else {
                        ((*(c_conn)).base).helper_private = (((&raw const (sde_connector_helper_ops))) as *const drm_connector_helper_funcs);
                    }
                    ((*(c_conn)).base).polled = ((connector_poll) as u8);
                    ((*(c_conn)).base).interlace_allowed = ((0 as i32)) != 0;
                    ((*(c_conn)).base).doublescan_allowed = ((0 as i32)) != 0;
                    snprintf((((&raw mut (*(c_conn)).name)) as *mut u8), (((16 as i32)) as u64), ((b"conn%u\0".as_ptr()) as *const u8), (((*(c_conn)).base).base).id);
                    rc = sde_connector_get_info((((&raw mut (*(c_conn)).base)) as *mut drm_connector), (((&raw mut (display_info))) as *mut msm_display_info));
                    if (rc) != 0 {
                        return ((__kforge_err_ptr((((rc) as i64)) as i64)) as *mut drm_connector);
                    }
                    if sde_encoder_is_loopback_display(encoder) {
                        (*(c_conn)).is_lb_conn = ((1 as i32)) != 0;
                    }
                    if (!((*(c_conn)).is_lb_conn)) {
                        (*(c_conn)).retire_fence = sde_fence_init((((((&raw mut (*(c_conn)).name)) as *mut u8)) as *const u8), (((*(c_conn)).base).base).id);
                        if __kforge_is_err((((*(c_conn)).retire_fence) as *const core::ffi::c_void)) {
                            rc = ((__kforge_ptr_err((((*(c_conn)).retire_fence) as *const core::ffi::c_void))) as i32);
                            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to init fence, %d\n\0".as_ptr()) as *const u8), ((b"sde_connector_init\0".as_ptr()) as *const u8), (4531 as i32), rc) };
                            break '__lbl_error_cleanup_conn;
                        }
                    }
                    {
                        __mutex_init((((&raw mut (*(c_conn)).lock)) as *mut mutex), ((b"&c_conn->lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                    }
                    {
                        __mutex_init((((&raw mut ((*(c_conn)).bl_vrr).bl_lock)) as *mut mutex), ((b"&c_conn->bl_vrr.bl_lock\0".as_ptr()) as *const u8), (((&raw mut (__key__1))) as *mut lock_class_key));
                    }
                    rc = drm_connector_attach_encoder((((&raw mut (*(c_conn)).base)) as *mut drm_connector), encoder);
                    if (rc) != 0 {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to attach encoder to connector, %d\n\0".as_ptr()) as *const u8), ((b"sde_connector_init\0".as_ptr()) as *const u8), (4541 as i32), rc) };
                        break '__lbl_error_cleanup_fence;
                    }
                    rc = sde_backlight_setup(c_conn, dev);
                    if (rc) != 0 {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to setup backlight, rc=%d\n\0".as_ptr()) as *const u8), ((b"sde_connector_init\0".as_ptr()) as *const u8), (4547 as i32), rc) };
                        break '__lbl_error_cleanup_fence;
                    }
                    msm_property_init((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info), (((&raw mut ((*(c_conn)).base).base)) as *mut drm_mode_object), dev, (((&raw mut (*(r#priv)).conn_property)) as *mut *mut drm_property), (((&raw mut (*(c_conn)).property_data)) as *mut msm_property_data), (((49 as i32)) as u32), (((12 as i32)) as u32), (((4000u64)) as u32));
                    if (((*(c_conn)).ops).post_init).is_some() {
                        rc = ((((*(c_conn)).ops).post_init).unwrap_unchecked())((((&raw mut (*(c_conn)).base)) as *mut drm_connector), display);
                        if (rc) != 0 {
                            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]post-init failed, %d\n\0".as_ptr()) as *const u8), ((b"sde_connector_init\0".as_ptr()) as *const u8), (4560 as i32), rc) };
                            break '__lbl_error_cleanup_fence;
                        }
                    }
                    if ((((connector_type) == ((16 as i32)))) && (((((display_info).capabilities) & ((((1 as i32)) as u32)))) != 0)) {
                        sde_connector_register_event((((&raw mut (*(c_conn)).base)) as *mut drm_connector), (((2 as i32)) as u32), Some(sde_connector_handle_disp_recovery), ((c_conn) as *mut core::ffi::c_void));
                    }
                    rc = _sde_connector_install_properties(dev, sde_kms, c_conn, connector_type, display, (((&raw mut (display_info))) as *mut msm_display_info));
                    if (rc) != 0 {
                        break '__lbl_error_cleanup_fence;
                    }
                    if ((((connector_type) == ((16 as i32)))) && (((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((22 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((22 as i32)) as u64), (((((&raw mut (*((*(sde_kms)).catalog)).features)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                        rc = sde_connector_register_event((((&raw mut (*(c_conn)).base)) as *mut drm_connector), (((4 as i32)) as u32), Some(sde_connector_handle_panel_id), ((c_conn) as *mut core::ffi::c_void));
                        if (rc) != 0 {
                            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]register panel id event err %d\n\0".as_ptr()) as *const u8), ((b"sde_connector_init\0".as_ptr()) as *const u8), (4584 as i32), rc) };
                        }
                    }
                    dsi_display = ((display) as *mut dsi_display);
                    if ((((((((connector_type) == ((16 as i32)))) && (!(dsi_display).is_null()))) && (!((*(dsi_display)).panel).is_null()))) && ((((((*((*(dsi_display)).panel)).esd_config).esd_aod_enabled) as i32)) != 0)) {
                        (*(c_conn)).max_esd_check_power_mode = (2 as i32);
                    }
                    rc = msm_property_install_get_status((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info));
                    if (rc) != 0 {
                        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]failed to create one or more properties\n\0".as_ptr()) as *const u8), ((b"sde_connector_init\0".as_ptr()) as *const u8), (4597 as i32)) };
                        break '__lbl_error_destroy_property;
                    }
                    _sde_connector_lm_preference(c_conn, sde_kms, (display_info).display_type);
                    if (!((*(c_conn)).is_lb_conn)) {
                        _sde_connector_init_hw_fence(c_conn, (((&raw mut (display_info))) as *mut msm_display_info), sde_kms);
                        {
                            {
                                {
                                    __init_work((((&raw mut (*((((&raw mut (*(c_conn)).status_work)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                                    (*((((&raw mut (*((((&raw mut (*(c_conn)).status_work)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                                    INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (*(c_conn)).status_work)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                                    (*((((&raw mut (*((((&raw mut (*(c_conn)).status_work)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(sde_connector_check_status_work);
                                }
                            }
                            timer_init_key((((&raw mut (*((((&raw mut (*(c_conn)).status_work)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
                        }
                    }
                    {
                        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"connector %d attach encoder %d, wb hwfences:%d\n\0".as_ptr()) as *const u8), (if !((((&raw mut (*(c_conn)).base)) as *mut drm_connector)).is_null() { ((*((((&raw mut (*(c_conn)).base)) as *mut drm_connector))).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (if !(encoder).is_null() { ((*(encoder)).base).id } else { ((((1 as i32)).wrapping_neg()) as u32) }), (((*(c_conn)).hwfence_wb_retire_fences_enable) as i32));
                        } else {
                            (0 as i32);
                        }
                    }
                    mi_sde_connector_register_esd_irq(c_conn);
                    return (((&raw mut (*(c_conn)).base)) as *mut drm_connector);
                } // label: error_destroy_property
                if !((*(c_conn)).blob_caps).is_null() {
                    drm_property_blob_put((*(c_conn)).blob_caps);
                }
                if !((*(c_conn)).blob_hdr).is_null() {
                    drm_property_blob_put((*(c_conn)).blob_hdr);
                }
                if !((*(c_conn)).blob_dither).is_null() {
                    drm_property_blob_put((*(c_conn)).blob_dither);
                }
                if !((*(c_conn)).blob_mode_info).is_null() {
                    drm_property_blob_put((*(c_conn)).blob_mode_info);
                }
                if !((*(c_conn)).blob_ext_hdr).is_null() {
                    drm_property_blob_put((*(c_conn)).blob_ext_hdr);
                }
                if !((*(c_conn)).blob_mi_mode_info).is_null() {
                    drm_property_blob_put((*(c_conn)).blob_mi_mode_info);
                }
                msm_property_destroy((((&raw mut (*(c_conn)).property_info)) as *mut msm_property_info));
            } // label: error_cleanup_fence
            mutex_destroy((((&raw mut (*(c_conn)).lock)) as *mut mutex));
            sde_fence_deinit((*(c_conn)).retire_fence);
        } // label: error_cleanup_conn
        drm_connector_cleanup((((&raw mut (*(c_conn)).base)) as *mut drm_connector));
    } // label: error_free_conn
    kfree(((c_conn) as *const core::ffi::c_void));
    return ((__kforge_err_ptr((((rc) as i64)) as i64)) as *mut drm_connector);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector)
}

// source line 4648
unsafe extern "C" fn _sde_conn_enable_hw_recovery(mut connector: *mut drm_connector) -> i32 {
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    if (!(!(connector).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid connector\n\0".as_ptr()) as *const u8), ((b"_sde_conn_enable_hw_recovery\0".as_ptr()) as *const u8), (4653 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    c_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if !((*(c_conn)).encoder).is_null() {
        sde_encoder_enable_recovery_event((*(c_conn)).encoder);
    }
    return (0 as i32);
}

// source line 4664
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_connector_register_custom_event(mut kms: *mut sde_kms, mut conn_drm: *mut drm_connector, mut event: u32, mut val: bool) -> i32 {
    let mut ret: i32 = ((22 as i32)).wrapping_neg();
    let mut c_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    match ((event) as i128) {
        2147483651 => '__kf_sw_1: {
            ret = (0 as i32);
            break '__kf_sw_1;
        },
        2147483661 => '__kf_sw_1: {
            if (!(!(conn_drm).is_null())) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid connector\n\0".as_ptr()) as *const u8), ((b"sde_connector_register_custom_event\0".as_ptr()) as *const u8), (4676 as i32)) };
                return ((22 as i32)).wrapping_neg();
            }
            c_conn = { {
}
(((((((conn_drm) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
            (*(c_conn)).dimming_bl_notify_enabled = val;
            ret = (0 as i32);
            break '__kf_sw_1;
        },
        2147483664 => '__kf_sw_1: {
            if (!(!(conn_drm).is_null())) {
                { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid connector\n\0".as_ptr()) as *const u8), ((b"sde_connector_register_custom_event\0".as_ptr()) as *const u8), (4685 as i32)) };
                return ((22 as i32)).wrapping_neg();
            }
            c_conn = { {
}
(((((((conn_drm) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
            (*(c_conn)).misr_event_notify_enabled = val;
            ret = sde_encoder_register_misr_event((*(c_conn)).encoder, val);
            break '__kf_sw_1;
        },
        2147483654 => '__kf_sw_1: {
            ret = (0 as i32);
            break '__kf_sw_1;
        },
        2147483655 => '__kf_sw_1: {
            ret = _sde_conn_enable_hw_recovery(conn_drm);
            sde_dbg_update_dump_mode(val);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return ret;
}

// source line 4705
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_connector_event_notify(mut connector: *mut drm_connector, mut r#type: u32, mut len: u32, mut val: u32) -> i32 {
    let mut event: drm_event = core::mem::zeroed::<drm_event>();
    let mut ret: i32 = 0 as i32;
    if (!(!(connector).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]invalid connector\n\0".as_ptr()) as *const u8), ((b"sde_connector_event_notify\0".as_ptr()) as *const u8), (4712 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    match ((r#type) as i128) {
        2147483651 | 2147483661 | 2147483654 | 2147483655 | 2147483664 => '__kf_sw_1: {
            ret = (0 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { {
}
_printk(((b"\x013[drm:%s:%d] [sde error]connector %d, Unsupported event %d\n\0".as_ptr()) as *const u8), ((b"sde_connector_event_notify\0".as_ptr()) as *const u8), (4726 as i32), ((*(connector)).base).id, r#type) };
            return ((22 as i32)).wrapping_neg();
        },
    }
    (event).r#type = r#type;
    (event).length = len;
    msm_mode_object_event_notify((((&raw mut (*(connector)).base)) as *mut drm_mode_object), (*(connector)).dev, (((&raw mut (event))) as *mut drm_event), (((((&raw mut (val))) as *mut u32)) as *mut u8));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"sde_connector_event_notify\0".as_ptr()) as *const u8), (4735 as i32), ((-1i128) as i32), ((*(connector)).base).id, r#type, len, val, (3235823343 as u32));
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"connector:%d hw recovery event(%d) value (%d) notified\n\0".as_ptr()) as *const u8), ((*(connector)).base).id, r#type, val);
        } else {
            (0 as i32);
        }
    }
    return ret;
}

