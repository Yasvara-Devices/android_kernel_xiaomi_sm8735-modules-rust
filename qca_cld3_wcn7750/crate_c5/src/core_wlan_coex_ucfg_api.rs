// ===========================================================================
// LAYER 1: Module Core Logic — wlan_coex_ucfg_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/coex/dispatcher/src/wlan_coex_ucfg_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 29
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_coex_register_cfg_updated_handler(mut psoc: *mut wlan_objmgr_psoc, mut r#type: u32, mut handler: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev) -> u32>) -> u32 {
    let mut coex_obj: *mut coex_psoc_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut coex_psoc_obj);
    if ((r#type) >= ((((1 as i32)) as u32))) {
        qdf_trace_msg((((112 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid coex type: %d\0".as_ptr()) as *const u8), ((b"ucfg_coex_register_cfg_updated_handler\0".as_ptr()) as *const u8), r#type);
        return (((4 as i32)) as u32);
    }
    coex_obj = wlan_psoc_get_coex_obj_fl(psoc, ((b"ucfg_coex_register_cfg_updated_handler\0".as_ptr()) as *const u8), (((40 as i32)) as u32));
    if (!(!(coex_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    (*((((&raw mut (*(coex_obj)).coex_config_updated)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev) -> u32>)).wrapping_offset((r#type) as isize)) = handler;
    return (0 as u32);
}

// source line 50
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_coex_psoc_set_btc_chain_mode(mut psoc: *mut wlan_objmgr_psoc, mut val: u32) -> u32 {
    return wlan_coex_psoc_set_btc_chain_mode(psoc, val);
}

// source line 57
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_coex_psoc_get_btc_chain_mode(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut u32) -> u32 {
    return wlan_coex_psoc_get_btc_chain_mode(psoc, val);
}

// source line 64
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_coex_send_btc_chain_mode(mut vdev: *mut wlan_objmgr_vdev, mut mode: u32) -> u32 {
    let mut param: coex_config_params = { let mut __init: coex_config_params = core::mem::zeroed();
__init.vdev_id = (0 as u32);
__init };
    if ((mode) > ((((2 as i32)) as u32))) {
        return (((4 as i32)) as u32);
    }
    (param).vdev_id = ((wlan_vdev_get_id(vdev)) as u32);
    (param).config_type = (((44 as i32)) as u32);
    (param).config_arg1 = mode;
    __qdf_trace_noop((((112 as i32)) as u32), ((b"send btc chain mode %d for vdev %d\0".as_ptr()) as *const u8), mode, (param).vdev_id);
    return wlan_coex_config_send(vdev, (((&raw mut (param))) as *mut coex_config_params));
}

// source line 82
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_coex_send_multi_config(mut vdev: *mut wlan_objmgr_vdev, mut param: *mut coex_multi_config) -> u32 {
    return wlan_coex_multi_config_send(vdev, param);
}

// source line 90
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_coex_send_dbam_config(mut vdev: *mut wlan_objmgr_vdev, mut param: *mut coex_dbam_config_params, mut clbk: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut u32)>, mut context: *mut core::ffi::c_void) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut coex_obj: *mut coex_psoc_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut coex_psoc_obj);
    let mut cbk: *mut wlan_coex_callback = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_coex_callback);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((112 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Null vdev\0".as_ptr()) as *const u8), ((b"ucfg_coex_send_dbam_config\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((112 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"ucfg_coex_send_dbam_config\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    coex_obj = wlan_psoc_get_coex_obj_fl(psoc, ((b"ucfg_coex_send_dbam_config\0".as_ptr()) as *const u8), (((111 as i32)) as u32));
    if (!(!(coex_obj).is_null())) {
        qdf_trace_msg((((112 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get coex_obj\0".as_ptr()) as *const u8), ((b"ucfg_coex_send_dbam_config\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    cbk = (((&raw mut (*(coex_obj)).cb)) as *mut wlan_coex_callback);
    (*(cbk)).set_dbam_config_cb = clbk;
    (*(cbk)).set_dbam_config_ctx = context;
    __qdf_trace_noop((((112 as i32)) as u32), ((b"send dbam config mode %d for vdev_id %d\0".as_ptr()) as *const u8), (*(param)).dbam_mode, (*(param)).vdev_id);
    return wlan_dbam_config_send(vdev, param);
}

// source line 131
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_coex_send_logging_config(mut psoc: *mut wlan_objmgr_psoc, mut apps_args: *mut u32) -> u32 {
    let mut param: coex_config_params = { let mut __init: coex_config_params = core::mem::zeroed();
__init.vdev_id = (0 as u32);
__init };
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = 0 as u32;
    if (((*(apps_args).wrapping_offset(((0 as i32)) as isize))) != ((((12 as i32)) as u32))) {
        qdf_trace_msg((((112 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid cmd %d\0".as_ptr()) as *const u8), ((b"ucfg_coex_send_logging_config\0".as_ptr()) as *const u8), (*(apps_args).wrapping_offset(((0 as i32)) as isize)));
        return (((16 as i32)) as u32);
    }
    vdev = wlan_objmgr_get_vdev_by_opmode_from_psoc(psoc, (0 as u32), (((106 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((112 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"ucfg_coex_send_logging_config\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (param).vdev_id = ((wlan_vdev_get_id(vdev)) as u32);
    (param).config_type = (((51 as i32)) as u32);
    (param).config_arg1 = (*(apps_args).wrapping_offset(((1 as i32)) as isize));
    (param).config_arg2 = (*(apps_args).wrapping_offset(((2 as i32)) as isize));
    (param).config_arg3 = (*(apps_args).wrapping_offset(((3 as i32)) as isize));
    (param).config_arg4 = (*(apps_args).wrapping_offset(((4 as i32)) as isize));
    (param).config_arg5 = (*(apps_args).wrapping_offset(((5 as i32)) as isize));
    (param).config_arg6 = (*(apps_args).wrapping_offset(((6 as i32)) as isize));
    __qdf_trace_noop((((112 as i32)) as u32), ((b"send logging_config arg: %u for vdev %d\0".as_ptr()) as *const u8), (*(apps_args)), (param).vdev_id);
    status = wlan_coex_config_send(vdev, (((&raw mut (param))) as *mut coex_config_params));
    wlan_objmgr_vdev_release_ref(vdev, (((106 as i32)) as u32));
    return status;
}

