// ===========================================================================
// LAYER 1: Module Core Logic — hdmi_drm
// Source: qcom/opensource/display-drivers/msm/hdmi/hdmi_drm.c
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
    pub static hdmi_bridge_ops: drm_bridge_funcs = unsafe { { let mut __init: drm_bridge_funcs = core::mem::zeroed();
__init.attach = Some(hdmi_bridge_attach);
__init.mode_fixup = Some(hdmi_bridge_mode_fixup);
__init.atomic_pre_enable = Some(hdmi_bridge_pre_enable);
__init.atomic_enable = Some(hdmi_bridge_enable);
__init.atomic_disable = Some(hdmi_bridge_disable);
__init.atomic_post_disable = Some(hdmi_bridge_post_disable);
__init.atomic_create_state = Some(drm_atomic_helper_bridge_create_state);
__init.atomic_duplicate_state = Some(drm_atomic_helper_bridge_duplicate_state);
__init.atomic_destroy_state = Some(drm_atomic_helper_bridge_destroy_state);
__init.mode_set = Some(hdmi_bridge_mode_set);
__init } };
}
use __globals::hdmi_bridge_ops;

// source line 17
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdmi_connector_set_info_blob(mut connector: *mut drm_connector, mut info: *mut core::ffi::c_void, mut display: *mut core::ffi::c_void, mut mode_info: *mut msm_mode_info) -> i32 {
    let mut hdmi_display: *mut hdmi_display = ((display) as *mut hdmi_display);
    let mut display_type: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    (((*(hdmi_display)).get_display_type).unwrap_unchecked())(hdmi_display, (((&raw mut (display_type))) as *mut *const u8));
    sde_kms_info_add_keystr(((info) as *mut sde_kms_info), ((b"display type\0".as_ptr()) as *const u8), display_type);
    return (0 as i32);
}

// source line 29
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdmi_connector_post_init(mut connector: *mut drm_connector, mut display: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut hdmi_display: *mut hdmi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_display);
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    '__lbl_end: {
        rc = (0 as i32);
        hdmi_display = ((display) as *mut hdmi_display);
        if (((!(!(hdmi_display).is_null()))) || ((!(!(connector).is_null())))) {
            return ((22 as i32)).wrapping_neg();
        }
        (*(hdmi_display)).base_connector = connector;
        (*((*(hdmi_display)).bridge)).connector = connector;
        if ((*(hdmi_display)).post_init).is_some() {
            rc = (((*(hdmi_display)).post_init).unwrap_unchecked())(hdmi_display);
            if (rc) != 0 {
                break '__lbl_end;
            }
        }
        sde_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
        (*((*(hdmi_display)).bridge)).hdmi_panel = (*(sde_conn)).drv_panel;
        if (*(hdmi_display)).dsc_cont_pps {
            ((*(sde_conn)).ops).update_pps = (Option::<unsafe extern "C" fn(*mut drm_connector, *mut u8, *mut core::ffi::c_void) -> i32>::None);
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 58
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdmi_connector_get_info(mut connector: *mut drm_connector, mut info: *mut msm_display_info, mut data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut display: *mut hdmi_display = ((data) as *mut hdmi_display);
    if (((((!(!(display).is_null()))) || ((!(!(info).is_null()))))) || ((!(!((*(display)).drm_dev).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid params\n\0".as_ptr()) as *const u8), ((b"hdmi_connector_get_info\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return ((22 as i32)).wrapping_neg();
    }
    (*(info)).intf_type = (11 as i32);
    (*(info)).num_of_h_tiles = (((1 as i32)) as u32);
    (*((((&raw mut (*(info)).h_tile_instance)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (0 as u32);
    if (*(display)).non_pluggable {
        (*(info)).capabilities = (((1 as i32)) as u32);
        (*(display)).connected = ((1 as i32)) != 0;
    } else {
        (*(info)).capabilities = (((13 as i32)) as u32);
    }
    (*(info)).is_connected = (*(display)).connected;
    (*(info)).curr_panel_mode = (((1 as i32)) as u32);
    (*(info)).max_width = (((4096 as i32)) as u32);
    (*(info)).max_height = (((2160 as i32)) as u32);
    return rc;
}

// source line 87
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdmi_connector_detect(mut conn: *mut drm_connector, mut force: bool, mut display: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = (((3 as i32)) as u32);
    let mut info: msm_display_info = core::mem::zeroed::<msm_display_info>();
    let mut hdmi_disp: *mut hdmi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_display);
    let mut rc: i32 = 0 as i32;
    if (((!(!(conn).is_null()))) || ((!(!(display).is_null())))) {
        return status;
    }
    hdmi_disp = ((display) as *mut hdmi_display);
    memset((((((&raw mut (info))) as *mut msm_display_info)) as *mut core::ffi::c_void), (0 as i32), (152u64));
    rc = hdmi_connector_get_info(conn, (((&raw mut (info))) as *mut msm_display_info), display);
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]failed to get display info, rc=%d\n\0".as_ptr()) as *const u8), ((b"hdmi_connector_detect\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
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

// source line 120
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdmi_connector_atomic_check(mut connector: *mut drm_connector, mut display: *mut core::ffi::c_void, mut a_state: *mut drm_atomic_commit) -> i32 {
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
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]colorspace has been updated\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            } else {
                (0 as i32);
            }
        }
        (*(sde_conn)).colorspace_updated = ((1 as i32)) != 0;
    }
    return (0 as i32);
}

// source line 153
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdmi_connector_get_modes(mut connector: *mut drm_connector, mut display: *mut core::ffi::c_void, mut avail_res: *const msm_resource_caps_info) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut hdmi: *mut hdmi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_display);
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    if (((!(!(connector).is_null()))) || ((!(!(display).is_null())))) {
        return (0 as i32);
    }
    sde_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if (!(!((*(sde_conn)).drv_panel).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid hdmi panel\n\0".as_ptr()) as *const u8), ((b"hdmi_connector_get_modes\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return (0 as i32);
    }
    hdmi = ((display) as *mut hdmi_display);
    if (*(hdmi)).connected {
        rc = (((*(hdmi)).get_modes).unwrap_unchecked())(hdmi, (*(sde_conn)).drv_panel);
        if (!((rc) != 0)) {
            { {
}
_printk(((b"\x014[drm:%s][msm-hdmi-warn][%-4d]failed to get HDMI sink modes, adding failsafe\0".as_ptr()) as *const u8), ((b"hdmi_connector_get_modes\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
    } else {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]No sink connected\n\0".as_ptr()) as *const u8), ((b"hdmi_connector_get_modes\0".as_ptr()) as *const u8), (*(get_current())).pid) };
    }
    return rc;
}

// source line 183
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdmi_connector_mode_valid(mut connector: *mut drm_connector, mut mode: *mut drm_display_mode, mut display: *mut core::ffi::c_void, mut avail_res: *const msm_resource_caps_info) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut vrefresh: i32 = 0 as i32;
    let mut hdmi_disp: *mut hdmi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_display);
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut avail_hdmi_res: msm_resource_caps_info = core::mem::zeroed::<msm_resource_caps_info>();
    let mut hdmi_panel: *mut hdmi_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_panel);
    '__lbl_validate_mode: {
        rc = (0 as i32);
        if (((((!(!(mode).is_null()))) || ((!(!(display).is_null()))))) || ((!(!(connector).is_null())))) {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid params\n\0".as_ptr()) as *const u8), ((b"hdmi_connector_mode_valid\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            return ((-1i128) as i32);
        }
        sde_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
        if (!(!((*(sde_conn)).drv_panel).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid hdmi panel\n\0".as_ptr()) as *const u8), ((b"hdmi_connector_mode_valid\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            return ((-1i128) as i32);
        }
        hdmi_disp = ((display) as *mut hdmi_display);
        hdmi_panel = (((*(sde_conn)).drv_panel) as *mut hdmi_panel);
        vrefresh = drm_mode_vrefresh(((mode) as *const drm_display_mode));
        rc = (((*(hdmi_disp)).get_available_hdmi_resources).unwrap_unchecked())(hdmi_disp, avail_res, (((&raw mut (avail_hdmi_res))) as *mut msm_resource_caps_info));
        if (rc) != 0 {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]error getting max hdmi resources. rc:%d\n\0".as_ptr()) as *const u8), ((b"hdmi_connector_mode_valid\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
            return ((-1i128) as i32);
        }
        if (((((((((*(mode)).hdisplay) as i32)) == ((640 as i32)))) && ((((((*(mode)).vdisplay) as i32)) == ((480 as i32)))))) && ((((*(mode)).clock) == ((25175 as i32))))) {
            break '__lbl_validate_mode;
        }
        if ((((((*(hdmi_panel)).mode_override) as i32)) != 0) && ((((((((((*(mode)).hdisplay) as i32)) != ((*(hdmi_panel)).hdisplay))) || ((((((*(mode)).vdisplay) as i32)) != ((*(hdmi_panel)).vdisplay))))) || (((vrefresh) != ((*(hdmi_panel)).vrefresh)))))) {
            return ((-2i128) as i32);
        } else {
            if (*(hdmi_panel)).mode_override {
                { let __lp = ((&raw mut (*(mode)).r#type)) as *mut u8; let __old = *__lp; let __nv = (__old | ((((8 as i32)) as u8))); *__lp = __nv; __nv };
            }
        }
    } // label: validate_mode
    return (((*(hdmi_disp)).validate_mode).unwrap_unchecked())(hdmi_disp, (*(sde_conn)).drv_panel, mode, (((((&raw mut (avail_hdmi_res))) as *mut msm_resource_caps_info)) as *const msm_resource_caps_info));
    0 as i32
}

// source line 235
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdmi_connector_get_mode_info(mut connector: *mut drm_connector, mut drm_mode: *const drm_display_mode, mut sub_mode: *mut msm_sub_mode, mut mode_info: *mut msm_mode_info, mut display: *mut core::ffi::c_void, mut avail_res: *const msm_resource_caps_info) -> i32 {
    let mut single_intf: u32 = (((1 as i32)) as u32);
    let mut no_enc: u32 = (0 as u32);
    let mut topology: *mut msm_display_topology = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_display_topology);
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    let mut hdmi_panel: *mut hdmi_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_panel);
    let mut hdmi_disp: *mut hdmi_display = ((display) as *mut hdmi_display);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    let mut avail_hdmi_res: msm_resource_caps_info = core::mem::zeroed::<msm_resource_caps_info>();
    let mut rc: i32 = (0 as i32);
    if (((((((((((((((!(!(drm_mode).is_null()))) || ((!(!(mode_info).is_null()))))) || ((!(!(avail_res).is_null()))))) || ((!(((*(avail_res)).max_mixer_width) != 0))))) || ((!(!(connector).is_null()))))) || ((!(!(display).is_null()))))) || ((!(!((*(connector)).dev).is_null()))))) || ((!(!((*((*(connector)).dev)).dev_private).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid params\n\0".as_ptr()) as *const u8), ((b"hdmi_connector_get_mode_info\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return ((22 as i32)).wrapping_neg();
    }
    memset(((mode_info) as *mut core::ffi::c_void), (0 as i32), (928u64));
    sde_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    hdmi_panel = (((*(sde_conn)).drv_panel) as *mut hdmi_panel);
    r#priv = (((*((*(connector)).dev)).dev_private) as *mut msm_drm_private);
    topology = (((&raw mut (*(mode_info)).topology)) as *mut msm_display_topology);
    rc = (((*(hdmi_disp)).get_available_hdmi_resources).unwrap_unchecked())(hdmi_disp, avail_res, (((&raw mut (avail_hdmi_res))) as *mut msm_resource_caps_info));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]error getting max hdmi resources. rc:%d\n\0".as_ptr()) as *const u8), ((b"hdmi_connector_get_mode_info\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
        return rc;
    }
    rc = msm_get_mixer_count(r#priv, drm_mode, (((((&raw mut (avail_hdmi_res))) as *mut msm_resource_caps_info)) as *const msm_resource_caps_info), (((&raw mut (*(topology)).num_lm)) as *mut u32));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]error getting mixer count. rc:%d\n\0".as_ptr()) as *const u8), ((b"hdmi_connector_get_mode_info\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
        return rc;
    }
    (*(sde_conn)).lm_mask = (0 as u32);
    (*(topology)).num_enc = no_enc;
    (*(topology)).num_intf = single_intf;
    (*(mode_info)).frame_rate = ((drm_mode_vrefresh(drm_mode)) as u32);
    (*(mode_info)).vtotal = (((*(drm_mode)).vtotal) as u32);
    (*(mode_info)).pclk_factor = (*(hdmi_panel)).pclk_factor;
    return (0 as i32);
}

// source line 296
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdmi_connector_post_open(mut connector: *mut drm_connector, mut display: *mut core::ffi::c_void) {
    let mut hdmi: *mut hdmi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_display);
    if (!(!(display).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"hdmi_connector_post_open\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return;
    }
    hdmi = ((display) as *mut hdmi_display);
    if ((*(hdmi)).post_open).is_some() {
        (((*(hdmi)).post_open).unwrap_unchecked())(hdmi);
    }
}

// source line 311
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdmi_connector_set_colorspace(mut connector: *mut drm_connector, mut display: *mut core::ffi::c_void) -> i32 {
    let mut hdmi_display: *mut hdmi_display = ((display) as *mut hdmi_display);
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    if (((!(!(hdmi_display).is_null()))) || ((!(!(connector).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    sde_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if (!(!((*(sde_conn)).drv_panel).is_null())) {
        { {
}
_printk(((b"\x013invalid hdmi panel\n\0".as_ptr()) as *const u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    return (((*(hdmi_display)).set_colorspace).unwrap_unchecked())(hdmi_display, (*(sde_conn)).drv_panel, (*((*(connector)).state)).colorspace);
}

// source line 330
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdmi_connector_config_hdr(mut connector: *mut drm_connector, mut display: *mut core::ffi::c_void, mut c_state: *mut sde_connector_state) -> i32 {
    let mut hdmi: *mut hdmi_display = ((display) as *mut hdmi_display);
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    if (((((!(!(display).is_null()))) || ((!(!(c_state).is_null()))))) || ((!(!(connector).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid params\n\0".as_ptr()) as *const u8), ((b"hdmi_connector_config_hdr\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return ((22 as i32)).wrapping_neg();
    }
    sde_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if (!(!((*(sde_conn)).drv_panel).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid hdmi panel\n\0".as_ptr()) as *const u8), ((b"hdmi_connector_config_hdr\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return ((22 as i32)).wrapping_neg();
    }
    return (((*(hdmi)).config_hdr).unwrap_unchecked())(hdmi, (*(sde_conn)).drv_panel, (((&raw mut (*(c_state)).hdr_meta)) as *mut drm_msm_ext_hdr_metadata), ((*(c_state)).dyn_hdr_meta).dynamic_hdr_update);
}

// source line 351
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdmi_connector_update_pps(mut connector: *mut drm_connector, mut pps_cmd: *mut u8, mut display: *mut core::ffi::c_void) -> i32 {
    let mut hdmi_disp: *mut hdmi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_display);
    let mut sde_conn: *mut sde_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_connector);
    if (((!(!(display).is_null()))) || ((!(!(connector).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid params\n\0".as_ptr()) as *const u8), ((b"hdmi_connector_update_pps\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return ((22 as i32)).wrapping_neg();
    }
    sde_conn = { {
}
(((((((connector) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_connector) };
    if (!(!((*(sde_conn)).drv_panel).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid hdmi panel\n\0".as_ptr()) as *const u8), ((b"hdmi_connector_update_pps\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return ((-1i128) as i32);
    }
    hdmi_disp = ((display) as *mut hdmi_display);
    return (((*(hdmi_disp)).update_pps).unwrap_unchecked())(hdmi_disp, connector, pps_cmd);
}

// source line 373
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdmi_connector_install_properties(mut display: *mut core::ffi::c_void, mut conn: *mut drm_connector) -> i32 {
    let mut hdmi_display: *mut hdmi_display = ((display) as *mut hdmi_display);
    let mut base_conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut rc: i32 = 0 as i32;
    if (((!(!(display).is_null()))) || ((!(!(conn).is_null())))) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid params\n\0".as_ptr()) as *const u8), ((b"hdmi_connector_install_properties\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return ((22 as i32)).wrapping_neg();
    }
    base_conn = (*(hdmi_display)).base_connector;
    if (!(!((*(base_conn)).colorspace_property).is_null())) {
        rc = drm_mode_create_hdmi_colorspace_property(base_conn, (0 as u32));
        if (rc) != 0 {
            return rc;
        }
    } else {
        (*(conn)).colorspace_property = (*(base_conn)).colorspace_property;
    }
    drm_object_attach_property((((&raw mut (*(conn)).base)) as *mut drm_mode_object), (*(conn)).colorspace_property, (0 as u64));
    return (0 as i32);
}

// source line 404
unsafe extern "C" fn hdmi_bridge_attach(mut hdmi_bridge: *mut drm_bridge, mut encoder: *mut drm_encoder, mut flags: u32) -> i32 {
    let mut bridge: *mut hdmi_bridge = { {
}
(((((((hdmi_bridge) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdmi_bridge) };
    if (!(!(hdmi_bridge).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]Invalid params\n\0".as_ptr()) as *const u8), ((b"hdmi_bridge_attach\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d][%d] attached\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id);
        } else {
            (0 as i32);
        }
    }
    return (0 as i32);
}

// source line 421
unsafe extern "C" fn hdmi_bridge_pre_enable(mut drm_bridge: *mut drm_bridge, mut state: *mut drm_atomic_commit) {
    let mut rc: i32 = (0 as i32);
    let mut bridge: *mut hdmi_bridge = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_bridge);
    let mut hdmi: *mut hdmi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_display);
    if (!(!(drm_bridge).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]Invalid params\n\0".as_ptr()) as *const u8), ((b"hdmi_bridge_pre_enable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return;
    }
    bridge = { {
}
(((((((drm_bridge) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdmi_bridge) };
    hdmi = (*(bridge)).display;
    if (!(!((*(bridge)).connector).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]Invalid connector\n\0".as_ptr()) as *const u8), ((b"hdmi_bridge_pre_enable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return;
    }
    if (!(!((*(bridge)).hdmi_panel).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]Invalid hdmi_panel\n\0".as_ptr()) as *const u8), ((b"hdmi_bridge_pre_enable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return;
    }
    rc = (((*(hdmi)).prepare).unwrap_unchecked())(hdmi, (*(bridge)).hdmi_panel);
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d][%d] HDMI display prepare failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"hdmi_bridge_pre_enable\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id, rc) };
        return;
    }
    rc = (((*(hdmi)).enable).unwrap_unchecked())(hdmi, (*(bridge)).hdmi_panel);
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d][%d] HDMI display enable failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"hdmi_bridge_pre_enable\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id, rc) };
    }
}

// source line 459
unsafe extern "C" fn hdmi_bridge_enable(mut drm_bridge: *mut drm_bridge, mut state: *mut drm_atomic_commit) {
    let mut rc: i32 = (0 as i32);
    let mut bridge: *mut hdmi_bridge = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_bridge);
    let mut hdmi: *mut hdmi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_display);
    if (!(!(drm_bridge).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]Invalid params\n\0".as_ptr()) as *const u8), ((b"hdmi_bridge_enable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return;
    }
    bridge = { {
}
(((((((drm_bridge) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdmi_bridge) };
    if (!(!((*(bridge)).connector).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]Invalid connector\n\0".as_ptr()) as *const u8), ((b"hdmi_bridge_enable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return;
    }
    if (!(!((*(bridge)).hdmi_panel).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]Invalid hdmi_panel\n\0".as_ptr()) as *const u8), ((b"hdmi_bridge_enable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return;
    }
    hdmi = (*(bridge)).display;
    rc = (((*(hdmi)).post_enable).unwrap_unchecked())(hdmi, (*(bridge)).hdmi_panel);
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d][%d] HDMI display post enable failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"hdmi_bridge_enable\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id, rc) };
    }
}

// source line 490
unsafe extern "C" fn hdmi_bridge_disable(mut drm_bridge: *mut drm_bridge, mut state: *mut drm_atomic_commit) {
    let mut rc: i32 = (0 as i32);
    let mut bridge: *mut hdmi_bridge = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_bridge);
    let mut hdmi: *mut hdmi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_display);
    if (!(!(drm_bridge).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]Invalid params\n\0".as_ptr()) as *const u8), ((b"hdmi_bridge_disable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return;
    }
    bridge = { {
}
(((((((drm_bridge) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdmi_bridge) };
    if (!(!((*(bridge)).connector).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]Invalid connector\n\0".as_ptr()) as *const u8), ((b"hdmi_bridge_disable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return;
    }
    if (!(!((*(bridge)).hdmi_panel).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]Invalid hdmi_panel\n\0".as_ptr()) as *const u8), ((b"hdmi_bridge_disable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return;
    }
    hdmi = (*(bridge)).display;
    if (!(!(hdmi).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]hdmi is null\n\0".as_ptr()) as *const u8), ((b"hdmi_bridge_disable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return;
    }
    sde_connector_helper_bridge_disable((*(bridge)).connector);
    rc = (((*(hdmi)).pre_disable).unwrap_unchecked())(hdmi, (*(bridge)).hdmi_panel);
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d][%d] HDMI display pre disable failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"hdmi_bridge_disable\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id, rc) };
    }
}

// source line 528
unsafe extern "C" fn hdmi_bridge_post_disable(mut drm_bridge: *mut drm_bridge, mut state: *mut drm_atomic_commit) {
    let mut rc: i32 = (0 as i32);
    let mut bridge: *mut hdmi_bridge = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_bridge);
    let mut hdmi: *mut hdmi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_display);
    if (!(!(drm_bridge).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]Invalid params\n\0".as_ptr()) as *const u8), ((b"hdmi_bridge_post_disable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return;
    }
    bridge = { {
}
(((((((drm_bridge) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdmi_bridge) };
    if (!(!((*(bridge)).connector).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]Invalid connector\n\0".as_ptr()) as *const u8), ((b"hdmi_bridge_post_disable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return;
    }
    if (!(!((*(bridge)).hdmi_panel).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]Invalid hdmi_panel\n\0".as_ptr()) as *const u8), ((b"hdmi_bridge_post_disable\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return;
    }
    hdmi = (*(bridge)).display;
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"power down\0".as_ptr()) as *const u8));
    rc = (((*(hdmi)).disable).unwrap_unchecked())(hdmi, (*(bridge)).hdmi_panel);
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d][%d] HDMI display disable failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"hdmi_bridge_post_disable\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id, rc) };
        return;
    }
    rc = (((*(hdmi)).unprepare).unwrap_unchecked())(hdmi, (*(bridge)).hdmi_panel);
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d][%d] HDMI display unprepare failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"hdmi_bridge_post_disable\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id, rc) };
        return;
    }
}

// source line 570
unsafe extern "C" fn hdmi_bridge_mode_set(mut drm_bridge: *mut drm_bridge, mut mode: *const drm_display_mode, mut adjusted_mode: *const drm_display_mode) {
    let mut rc: i32 = (0 as i32);
    let mut bridge: *mut hdmi_bridge = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_bridge);
    let mut hdmi: *mut hdmi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_display);
    if (!(!(drm_bridge).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]Invalid params\n\0".as_ptr()) as *const u8), ((b"hdmi_bridge_mode_set\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return;
    }
    bridge = { {
}
(((((((drm_bridge) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdmi_bridge) };
    if (!(!((*(bridge)).connector).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]Invalid connector\n\0".as_ptr()) as *const u8), ((b"hdmi_bridge_mode_set\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return;
    }
    if (!(!((*(bridge)).hdmi_panel).is_null())) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]Invalid hdmi_panel\n\0".as_ptr()) as *const u8), ((b"hdmi_bridge_mode_set\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return;
    }
    hdmi = (*(bridge)).display;
    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"mode set\0".as_ptr()) as *const u8));
    rc = (((*(hdmi)).set_mode).unwrap_unchecked())(hdmi, (*(bridge)).hdmi_panel, mode);
    if (rc) != 0 {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d][%d] failed to perform a mode set, rc=%d\n\0".as_ptr()) as *const u8), ((b"hdmi_bridge_mode_set\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(bridge)).id, rc) };
    }
    return;
}

// source line 608
unsafe extern "C" fn hdmi_bridge_mode_fixup(mut drm_bridge: *mut drm_bridge, mut mode: *const drm_display_mode, mut adjusted_mode: *mut drm_display_mode) -> bool {
    let mut ret: bool = false;
    let mut bridge: *mut hdmi_bridge = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_bridge);
    let mut hdmi: *mut hdmi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_display);
    '__lbl_end: {
        ret = ((1 as i32)) != 0;
        if (((((!(!(drm_bridge).is_null()))) || ((!(!(mode).is_null()))))) || ((!(!(adjusted_mode).is_null())))) {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]Invalid params\n\0".as_ptr()) as *const u8), ((b"hdmi_bridge_mode_fixup\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            ret = ((0 as i32)) != 0;
            break '__lbl_end;
        }
        bridge = { {
}
(((((((drm_bridge) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdmi_bridge) };
        if (!(!((*(bridge)).connector).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]Invalid connector\n\0".as_ptr()) as *const u8), ((b"hdmi_bridge_mode_fixup\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            ret = ((0 as i32)) != 0;
            break '__lbl_end;
        }
        if (!(!((*(bridge)).hdmi_panel).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]Invalid hdmi_panel\n\0".as_ptr()) as *const u8), ((b"hdmi_bridge_mode_fixup\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            ret = ((0 as i32)) != 0;
            break '__lbl_end;
        }
        hdmi = (*(bridge)).display;
    } // label: end
    return ret;
    false
}

// source line 657
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdmi_drm_bridge_init(mut data: *mut core::ffi::c_void, mut encoder: *mut drm_encoder, mut max_mixer_count: u32, mut max_dsc_count: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut bridge: *mut hdmi_bridge = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_bridge);
    let mut dev: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut display: *mut hdmi_display = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_display);
    let mut r#priv: *mut msm_drm_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
    '__lbl_error: {
        '__lbl_error_remove_bridge: {
            rc = (0 as i32);
            display = ((data) as *mut hdmi_display);
            r#priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_drm_private);
            dev = (*(display)).drm_dev;
            bridge = ((__devm_drm_bridge_alloc((*(dev)).dev, (528u64), (0 as u64), (((&raw const (hdmi_bridge_ops))) as *const drm_bridge_funcs))) as *mut hdmi_bridge);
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
                { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]failed to attach bridge, rc=%d\n\0".as_ptr()) as *const u8), ((b"hdmi_drm_bridge_init\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
                break '__lbl_error_remove_bridge;
            }
            rc = (((*(display)).request_irq).unwrap_unchecked())(display);
            if (rc) != 0 {
                { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]request_irq failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"hdmi_drm_bridge_init\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
                break '__lbl_error_remove_bridge;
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

// source line 707
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdmi_drm_bridge_deinit(mut data: *mut core::ffi::c_void) {
    let mut display: *mut hdmi_display = ((data) as *mut hdmi_display);
    let mut bridge: *mut hdmi_bridge = (*(display)).bridge;
    if !(bridge).is_null() {
        drm_bridge_remove((((&raw mut (*(bridge)).base)) as *mut drm_bridge));
    }
}

