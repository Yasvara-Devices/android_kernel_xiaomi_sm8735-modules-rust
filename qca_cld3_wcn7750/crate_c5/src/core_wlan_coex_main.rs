// ===========================================================================
// LAYER 1: Module Core Logic — wlan_coex_main
// Source: qcom/opensource/wlan/qcacld-3.0/components/coex/core/src/wlan_coex_main.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 26
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_coex_psoc_created_notification(mut psoc: *mut wlan_objmgr_psoc, mut arg_list: *mut core::ffi::c_void) -> u32 {
    let mut psoc_obj: *mut coex_psoc_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut coex_psoc_obj);
    let mut status: u32 = 0 as u32;
    psoc_obj = ((__qdf_mem_malloc((32u64), ((b"wlan_coex_psoc_created_notification\0".as_ptr()) as *const u8), (((32 as i32)) as u32))) as *mut coex_psoc_obj);
    if (!(!(psoc_obj).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(psoc_obj)).btc_chain_mode = (((255 as i32)) as u32);
    status = wlan_objmgr_psoc_component_obj_attach(psoc, (((33 as i32)) as u32), ((psoc_obj) as *mut core::ffi::c_void), (0 as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((112 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to attach psoc coex component\0".as_ptr()) as *const u8), ((b"wlan_coex_psoc_created_notification\0".as_ptr()) as *const u8));
        __qdf_mem_free(((psoc_obj) as *mut core::ffi::c_void));
    } else {
        __qdf_trace_noop((((112 as i32)) as u32), ((b"Coex object attach to psoc successful\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 53
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_coex_psoc_destroyed_notification(mut psoc: *mut wlan_objmgr_psoc, mut arg_list: *mut core::ffi::c_void) -> u32 {
    let mut psoc_obj: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut status: u32 = 0 as u32;
    psoc_obj = ((wlan_psoc_get_coex_obj_fl(psoc, ((b"wlan_coex_psoc_destroyed_notification\0".as_ptr()) as *const u8), (((59 as i32)) as u32))) as *mut core::ffi::c_void);
    if (!(!(psoc_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    status = wlan_objmgr_psoc_component_obj_detach(psoc, (((33 as i32)) as u32), psoc_obj);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((112 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to detach psoc coex component\0".as_ptr()) as *const u8), ((b"wlan_coex_psoc_destroyed_notification\0".as_ptr()) as *const u8));
    }
    __qdf_mem_free(psoc_obj);
    return status;
}

// source line 75
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_coex_psoc_init(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return (0 as u32);
}

// source line 81
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_coex_psoc_deinit(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return (0 as u32);
}

// source line 86
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_coex_config_send(mut vdev: *mut wlan_objmgr_vdev, mut param: *mut coex_config_params) -> u32 {
    let mut status: u32 = tgt_send_coex_config(vdev, param);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((112 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to send coex config\0".as_ptr()) as *const u8), ((b"wlan_coex_config_send\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 98
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_coex_multi_config_send(mut vdev: *mut wlan_objmgr_vdev, mut param: *mut coex_multi_config) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut one_param: coex_config_params = core::mem::zeroed::<coex_config_params>();
    let mut status: u32 = 0 as u32;
    let mut ret: u32 = (0 as u32);
    let mut i: u32 = 0 as u32;
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((112 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Null vdev\0".as_ptr()) as *const u8), ((b"wlan_coex_multi_config_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((112 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get coex_obj\0".as_ptr()) as *const u8), ((b"wlan_coex_multi_config_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if tgt_get_coex_multi_config_support(psoc) {
        return tgt_send_coex_multi_config(vdev, param);
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(param)).num_configs))) { break '__kf_loop_1; }
            (one_param).vdev_id = (*(param)).vdev_id;
            (one_param).config_type = ((*((((&raw mut (*(param)).cfg_items)) as *mut coex_config_item)).wrapping_offset((i) as isize))).config_type;
            (one_param).config_arg1 = ((*((((&raw mut (*(param)).cfg_items)) as *mut coex_config_item)).wrapping_offset((i) as isize))).config_arg1;
            (one_param).config_arg2 = ((*((((&raw mut (*(param)).cfg_items)) as *mut coex_config_item)).wrapping_offset((i) as isize))).config_arg2;
            (one_param).config_arg3 = ((*((((&raw mut (*(param)).cfg_items)) as *mut coex_config_item)).wrapping_offset((i) as isize))).config_arg3;
            (one_param).config_arg4 = ((*((((&raw mut (*(param)).cfg_items)) as *mut coex_config_item)).wrapping_offset((i) as isize))).config_arg4;
            (one_param).config_arg5 = ((*((((&raw mut (*(param)).cfg_items)) as *mut coex_config_item)).wrapping_offset((i) as isize))).config_arg5;
            (one_param).config_arg6 = ((*((((&raw mut (*(param)).cfg_items)) as *mut coex_config_item)).wrapping_offset((i) as isize))).config_arg6;
            status = tgt_send_coex_config(vdev, (((&raw mut (one_param))) as *mut coex_config_params));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((112 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fail to send one coex config\0".as_ptr()) as *const u8), ((b"wlan_coex_multi_config_send\0".as_ptr()) as *const u8));
                ret = status;
            }
        }
    }
    return ret;
}

// source line 140
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_coex_config_updated(mut vdev: *mut wlan_objmgr_vdev, mut r#type: u8) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut coex_obj: *mut coex_psoc_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut coex_psoc_obj);
    let mut status: u32 = (0 as u32);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((112 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL vdev\0".as_ptr()) as *const u8), ((b"wlan_coex_config_updated\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if ((((r#type) as i32)) >= ((1 as i32))) {
        qdf_trace_msg((((112 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: config type out of range: %d\0".as_ptr()) as *const u8), ((b"wlan_coex_config_updated\0".as_ptr()) as *const u8), ((r#type) as i32));
        return (((4 as i32)) as u32);
    }
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((112 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL psoc\0".as_ptr()) as *const u8), ((b"wlan_coex_config_updated\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    coex_obj = wlan_psoc_get_coex_obj_fl(psoc, ((b"wlan_coex_config_updated\0".as_ptr()) as *const u8), (((162 as i32)) as u32));
    if (!(!(coex_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    if ((*((((&raw mut (*(coex_obj)).coex_config_updated)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev) -> u32>)).wrapping_offset((r#type) as isize))).is_some() {
        status = (((*((((&raw mut (*(coex_obj)).coex_config_updated)) as *mut Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev) -> u32>)).wrapping_offset((r#type) as isize))).unwrap_unchecked())(vdev);
    }
    return status;
}

// source line 173
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_coex_psoc_set_btc_chain_mode(mut psoc: *mut wlan_objmgr_psoc, mut val: u32) -> u32 {
    let mut coex_obj: *mut coex_psoc_obj = wlan_psoc_get_coex_obj_fl(psoc, ((b"wlan_coex_psoc_set_btc_chain_mode\0".as_ptr()) as *const u8), (((178 as i32)) as u32));
    if (!(!(coex_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    (*(coex_obj)).btc_chain_mode = val;
    return (0 as u32);
}

// source line 188
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_coex_psoc_get_btc_chain_mode(mut psoc: *mut wlan_objmgr_psoc, mut val: *mut u32) -> u32 {
    let mut coex_obj: *mut coex_psoc_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut coex_psoc_obj);
    if (!(!(val).is_null())) {
        qdf_trace_msg((((112 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid param for getting btc chain mode\0".as_ptr()) as *const u8), ((b"wlan_coex_psoc_get_btc_chain_mode\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    coex_obj = wlan_psoc_get_coex_obj_fl(psoc, ((b"wlan_coex_psoc_get_btc_chain_mode\0".as_ptr()) as *const u8), (((198 as i32)) as u32));
    if (!(!(coex_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    (*(val)) = (*(coex_obj)).btc_chain_mode;
    return (0 as u32);
}

// source line 207
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dbam_config_send(mut vdev: *mut wlan_objmgr_vdev, mut param: *mut coex_dbam_config_params) -> u32 {
    let mut status: u32 = tgt_send_dbam_config(vdev, param);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((112 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to send dbam config\0".as_ptr()) as *const u8), ((b"wlan_dbam_config_send\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 219
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dbam_attach(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut dbam_tx_ops: *mut wlan_lmac_if_dbam_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_dbam_tx_ops);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((112 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is Null\0".as_ptr()) as *const u8), ((b"wlan_dbam_attach\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    dbam_tx_ops = wlan_psoc_get_dbam_tx_ops(psoc);
    if (!(!(dbam_tx_ops).is_null())) {
        qdf_trace_msg((((112 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dbam_tx_ops is Null\0".as_ptr()) as *const u8), ((b"wlan_dbam_attach\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!(((*(dbam_tx_ops)).dbam_event_attach).is_some())) {
        qdf_trace_msg((((112 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dbam_event_attach function is Null\0".as_ptr()) as *const u8), ((b"wlan_dbam_attach\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    return (((*(dbam_tx_ops)).dbam_event_attach).unwrap_unchecked())(psoc);
}

// source line 242
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dbam_detach(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut dbam_tx_ops: *mut wlan_lmac_if_dbam_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_dbam_tx_ops);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((112 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is Null\0".as_ptr()) as *const u8), ((b"wlan_dbam_detach\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    dbam_tx_ops = wlan_psoc_get_dbam_tx_ops(psoc);
    if (!(!(dbam_tx_ops).is_null())) {
        qdf_trace_msg((((112 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dbam_tx_ops is Null\0".as_ptr()) as *const u8), ((b"wlan_dbam_detach\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!(((*(dbam_tx_ops)).dbam_event_detach).is_some())) {
        qdf_trace_msg((((112 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dbam_event_detach function is Null\0".as_ptr()) as *const u8), ((b"wlan_dbam_detach\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    return (((*(dbam_tx_ops)).dbam_event_detach).unwrap_unchecked())(psoc);
}

