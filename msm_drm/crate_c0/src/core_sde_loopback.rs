// ===========================================================================
// LAYER 1: Module Core Logic — sde_loopback
// Source: qcom/opensource/display-drivers/msm/sde/sde_loopback.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 9
unsafe extern "C" fn sde_get_primary_conn(mut dev: *mut drm_device) -> *mut drm_connector {
    let mut conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut prim_conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut conn_iter: drm_connector_list_iter = core::mem::zeroed::<drm_connector_list_iter>();
    if (!(!(dev).is_null())) {
        { {
}
_printk(((b"\x013[sde error]Invalid drm device\n\0".as_ptr()) as *const u8)) };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    }
    drm_connector_list_iter_begin(dev, (((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
    '__kf_loop_1: while !({ let __v: *mut drm_connector = drm_connector_list_iter_next((((&raw mut (conn_iter))) as *mut drm_connector_list_iter)); conn = __v; __v }).is_null() {
        if ((!(conn).is_null()) && ((((*(conn)).connector_type) == ((16 as i32))))) {
            prim_conn = conn;
            break '__kf_loop_1;
        }
    }
    drm_connector_list_iter_end((((&raw mut (conn_iter))) as *mut drm_connector_list_iter));
    return prim_conn;
}

// source line 31
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_lb_detect(mut connector: *mut drm_connector, mut force: bool, mut display: *mut core::ffi::c_void) -> u32 {
    return (((1 as i32)) as u32);
}

// source line 37
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_lb_set_info_blob(mut connector: *mut drm_connector, mut info: *mut core::ffi::c_void, mut display: *mut core::ffi::c_void, mut mode_info: *mut msm_mode_info) -> i32 {
    let mut sde_kms: *mut sde_kms = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_kms);
    if (((!(!(info).is_null()))) || ((!(!(connector).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    sde_kms = sde_connector_get_kms(connector);
    if (((!(!(sde_kms).is_null()))) || ((!(!((*(sde_kms)).catalog).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((*((*(sde_kms)).catalog)).cac_version) != ((((41 as i32)) as u32))) {
        return (0 as i32);
    }
    sde_kms_info_add_keyint(((info) as *mut sde_kms_info), ((b"has_cac_loopback\0".as_ptr()) as *const u8), (((1 as i32)) as i64));
    return (0 as i32);
}

// source line 57
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_lb_display_get_info(mut connector: *mut drm_connector, mut info: *mut msm_display_info, mut display: *mut core::ffi::c_void) -> i32 {
    if (!(!(info).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    memset(((info) as *mut core::ffi::c_void), (0 as i32), (152u64));
    (*(info)).intf_type = (15 as i32);
    (*(info)).num_of_h_tiles = (((1 as i32)) as u32);
    (*((((&raw mut (*(info)).h_tile_instance)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (0 as u32);
    (*(info)).is_connected = ((1 as i32)) != 0;
    (*(info)).capabilities = (((128 as i32)) as u32);
    return (0 as i32);
}

// source line 73
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_lb_get_mode_info(mut connector: *mut drm_connector, mut drm_mode: *const drm_display_mode, mut sub_mode: *mut msm_sub_mode, mut mode_info: *mut msm_mode_info, mut display: *mut core::ffi::c_void, mut avail_res: *const msm_resource_caps_info) -> i32 {
    let mut prim_conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut prim_mode_info: msm_mode_info = core::mem::zeroed::<msm_mode_info>();
    let mut rc: i32 = (0 as i32);
    if (((((!(!(drm_mode).is_null()))) || ((!(!(mode_info).is_null()))))) || ((!(!(avail_res).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    prim_conn = sde_get_primary_conn((*(connector)).dev);
    if (!(!(prim_conn).is_null())) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"primary connector is not created yet\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    memset(((mode_info) as *mut core::ffi::c_void), (0 as i32), (928u64));
    rc = sde_connector_get_mode_info(prim_conn, drm_mode, (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_sub_mode), (((&raw mut (prim_mode_info))) as *mut msm_mode_info));
    if (rc) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    ((*(mode_info)).topology).num_lm = ((prim_mode_info).topology).num_lm;
    ((*(mode_info)).comp_info).comp_type = (0 as u32);
    (*(mode_info)).wide_bus_en = ((0 as i32)) != 0;
    ((*(mode_info)).comp_info).comp_ratio = (((100 as i32)) as u32);
    return rc;
}

// source line 104
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_lb_connector_get_modes(mut connector: *mut drm_connector, mut display: *mut core::ffi::c_void, mut avail_res: *const msm_resource_caps_info) -> i32 {
    let mut prim_conn: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut dev: *mut drm_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_device);
    let mut mode: *mut drm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_display_mode);
    let mut m: *mut drm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_display_mode);
    let mut num_modes: i32 = (0 as i32);
    if (!(!(connector).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    dev = (*(connector)).dev;
    prim_conn = sde_get_primary_conn(dev);
    if (!(!(prim_conn).is_null())) {
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"primary connector is not created yet\n\0".as_ptr()) as *const u8));
            } else {
                (0 as i32);
            }
        }
        return (0 as i32);
    }
    {
        mode = { {
}
((((((((*((((&raw mut (*(prim_conn)).modes)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_display_mode) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_display_mode = { {
}
(((((((((*(mode)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_display_mode) }; mode = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(mode)).head)) as *mut list_head)) as *const list_head), (((((&raw mut (*(prim_conn)).modes)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            m = drm_mode_duplicate((*(connector)).dev, ((mode) as *const drm_display_mode));
            drm_mode_probed_add(connector, m);
            { let __old = num_modes; let __nv = (__old).wrapping_add(1); num_modes = __nv; __old };
        }
    }
    return num_modes;
}

