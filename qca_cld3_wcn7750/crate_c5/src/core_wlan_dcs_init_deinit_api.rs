// ===========================================================================
// LAYER 1: Module Core Logic — wlan_dcs_init_deinit_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/dcs/dispatcher/src/wlan_dcs_init_deinit_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 36
unsafe extern "C" fn wlan_dcs_psoc_obj_create_notification(mut psoc: *mut wlan_objmgr_psoc, mut arg_list: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut dcs_psoc_obj: *mut dcs_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dcs_psoc_priv_obj);
    let mut r#loop: u8 = 0 as u8;
    dcs_psoc_obj = ((__qdf_mem_malloc((1192u64), ((b"wlan_dcs_psoc_obj_create_notification\0".as_ptr()) as *const u8), (((43 as i32)) as u32))) as *mut dcs_psoc_priv_obj);
    if (!(!(dcs_psoc_obj).is_null())) {
        return (((2 as i32)) as u32);
    }
    {
        r#loop = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = r#loop; let __nv = (__old).wrapping_add(1); r#loop = __nv; __old }; }
            if !(((((r#loop) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
            qdf_spinlock_create((((&raw mut ((*((((&raw mut (*(dcs_psoc_obj)).dcs_pdev_priv)) as *mut dcs_pdev_priv_obj)).wrapping_offset((r#loop) as isize))).lock)) as *mut qdf_spinlock), ((b"wlan_dcs_psoc_obj_create_notification\0".as_ptr()) as *const u8), (49 as i32));
            qdf_timer_init((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut ((*((((&raw mut (*(dcs_psoc_obj)).dcs_pdev_priv)) as *mut dcs_pdev_priv_obj)).wrapping_offset((r#loop) as isize))).dcs_disable_timer)) as *mut __qdf_timer_t), Some(wlan_dcs_disable_timer_fn), (((((&raw mut ((*((((&raw mut (*(dcs_psoc_obj)).dcs_pdev_priv)) as *mut dcs_pdev_priv_obj)).wrapping_offset((r#loop) as isize))).dcs_timer_args)) as *mut pdev_dcs_timer_args)) as *mut core::ffi::c_void), (((1 as i32)) as u32));
        }
    }
    status = wlan_objmgr_psoc_component_obj_attach(psoc, (((36 as i32)) as u32), ((dcs_psoc_obj) as *mut core::ffi::c_void), (0 as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((116 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dcs pdev obj attach failed\0".as_ptr()) as *const u8), ((b"wlan_dcs_psoc_obj_create_notification\0".as_ptr()) as *const u8));
        __qdf_mem_free(((dcs_psoc_obj) as *mut core::ffi::c_void));
        return status;
    }
    qdf_trace_msg((((116 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: dcs psoc object attached\0".as_ptr()) as *const u8), ((b"wlan_dcs_psoc_obj_create_notification\0".as_ptr()) as *const u8));
    return status;
}

// source line 81
unsafe extern "C" fn wlan_dcs_psoc_obj_destroy_notification(mut psoc: *mut wlan_objmgr_psoc, mut arg_list: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut r#loop: u8 = 0 as u8;
    let mut dcs_psoc_obj: *mut dcs_psoc_priv_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((36 as i32)) as u32))) as *mut dcs_psoc_priv_obj);
    if (!(!(dcs_psoc_obj).is_null())) {
        qdf_trace_msg((((116 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid wifi dcs obj\0".as_ptr()) as *const u8), ((b"wlan_dcs_psoc_obj_destroy_notification\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    status = wlan_objmgr_psoc_component_obj_detach(psoc, (((36 as i32)) as u32), ((dcs_psoc_obj) as *mut core::ffi::c_void));
    {
        r#loop = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = r#loop; let __nv = (__old).wrapping_add(1); r#loop = __nv; __old }; }
            if !(((((r#loop) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
            qdf_timer_free((((&raw mut ((*((((&raw mut (*(dcs_psoc_obj)).dcs_pdev_priv)) as *mut dcs_pdev_priv_obj)).wrapping_offset((r#loop) as isize))).dcs_disable_timer)) as *mut __qdf_timer_t));
            qdf_spinlock_destroy((((&raw mut ((*((((&raw mut (*(dcs_psoc_obj)).dcs_pdev_priv)) as *mut dcs_pdev_priv_obj)).wrapping_offset((r#loop) as isize))).lock)) as *mut qdf_spinlock));
        }
    }
    __qdf_mem_free(((dcs_psoc_obj) as *mut core::ffi::c_void));
    return status;
}

// source line 107
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dcs_init() -> u32 {
    let mut status: u32 = 0 as u32;
    '__lbl_err_psoc_create: {
        '__lbl_err_psoc_delete: {
            status = (0 as u32);
            status = wlan_objmgr_register_psoc_create_handler((((36 as i32)) as u32), Some(wlan_dcs_psoc_obj_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            if (((0 as u32)) != (status)) {
                break '__lbl_err_psoc_create;
            }
            status = wlan_objmgr_register_psoc_destroy_handler((((36 as i32)) as u32), Some(wlan_dcs_psoc_obj_destroy_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            if (((0 as u32)) != (status)) {
                break '__lbl_err_psoc_delete;
            }
            return (0 as u32);
        } // label: err_psoc_delete
        wlan_objmgr_unregister_psoc_create_handler((((36 as i32)) as u32), Some(wlan_dcs_psoc_obj_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    } // label: err_psoc_create
    return status;
    0 as u32
}

// source line 138
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dcs_deinit() -> u32 {
    let mut status: u32 = (0 as u32);
    status = wlan_objmgr_unregister_psoc_create_handler((((36 as i32)) as u32), Some(wlan_dcs_psoc_obj_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        return (((16 as i32)) as u32);
    }
    status = wlan_objmgr_unregister_psoc_destroy_handler((((36 as i32)) as u32), Some(wlan_dcs_psoc_obj_destroy_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 161
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dcs_enable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return wlan_dcs_attach(psoc);
}

// source line 166
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dcs_disable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return wlan_dcs_detach(psoc);
}

// source line 173
unsafe extern "C" fn wlan_dcs_psoc_int_vdev(mut psoc: *mut wlan_objmgr_psoc, mut dcs_pdev_priv: *mut dcs_pdev_priv_obj) {
    let mut mode: u8 = 0 as u8;
    let mut ini_val: u32 = 0 as u32;
    {
        mode = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = mode; let __nv = (__old).wrapping_add(1); mode = __nv; __old }; }
            if !(((((mode) as i32)) < ((4 as i32)))) { break '__kf_loop_1; }
            ini_val = (*(cfg_psoc_get_values(psoc))).__CFG_DCS_ENABLE_PER_MODE_internal;
            ((*((((&raw mut ((*(dcs_pdev_priv)).dcs_host_params).dcs_enable_cfg_per_mode)) as *mut wlan_dcs_cfg)).wrapping_offset((mode) as isize))).val = ((((((ini_val) >> ((((((mode) as i32)).wrapping_mul((8 as i32)))) as u32))) & ((((255 as i32)) as u32)))) as u8);
            ini_val = (*(cfg_psoc_get_values(psoc))).__CFG_DCS_INTFR_DETECTION_THRESHOLD_PER_MODE_internal;
            (*((((&raw mut ((*(dcs_pdev_priv)).dcs_host_params).intfr_detection_threshold_per_mode)) as *mut u8)).wrapping_offset((mode) as isize)) = ((((((ini_val) >> ((((((mode) as i32)).wrapping_mul((8 as i32)))) as u32))) & ((((255 as i32)) as u32)))) as u8);
        }
    }
}

// source line 196
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dcs_psoc_open(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut dcs_psoc_obj: *mut dcs_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dcs_psoc_priv_obj);
    let mut dcs_pdev_priv: *mut dcs_pdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dcs_pdev_priv_obj);
    let mut r#loop: u8 = 0 as u8;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((116 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"wlan_dcs_psoc_open\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    dcs_psoc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((36 as i32)) as u32))) as *mut dcs_psoc_priv_obj);
    if (!(!(dcs_psoc_obj).is_null())) {
        qdf_trace_msg((((116 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dcs psoc private object is NULL\0".as_ptr()) as *const u8), ((b"wlan_dcs_psoc_open\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    {
        r#loop = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = r#loop; let __nv = (__old).wrapping_add(1); r#loop = __nv; __old }; }
            if !(((((r#loop) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
            dcs_pdev_priv = (((((((&raw mut (*(dcs_psoc_obj)).dcs_pdev_priv)) as *mut dcs_pdev_priv_obj)).wrapping_offset((r#loop) as isize))) as *mut dcs_pdev_priv_obj);
            ((*(dcs_pdev_priv)).dcs_host_params).dcs_enable_cfg = (((*(cfg_psoc_get_values(psoc))).__CFG_DCS_ENABLE_internal) as u8);
            ((*(dcs_pdev_priv)).dcs_host_params).dcs_algorithm_process = ((0 as i32)) != 0;
            ((*(dcs_pdev_priv)).dcs_host_params).dcs_debug = (*(cfg_psoc_get_values(psoc))).__CFG_DCS_DEBUG_internal;
            ((*(dcs_pdev_priv)).dcs_host_params).phy_err_penalty = (*(cfg_psoc_get_values(psoc))).__CFG_DCS_PHY_ERR_PENALTY_internal;
            ((*(dcs_pdev_priv)).dcs_host_params).phy_err_threshold = (*(cfg_psoc_get_values(psoc))).__CFG_DCS_PHY_ERR_THRESHOLD_internal;
            ((*(dcs_pdev_priv)).dcs_host_params).radar_err_threshold = (*(cfg_psoc_get_values(psoc))).__CFG_DCS_RADAR_ERR_THRESHOLD_internal;
            ((*(dcs_pdev_priv)).dcs_host_params).coch_intfr_threshold = (*(cfg_psoc_get_values(psoc))).__CFG_DCS_COCH_INTFR_THRESHOLD_internal;
            ((*(dcs_pdev_priv)).dcs_host_params).dcs_trnsprt_rjt_threshold_cu = (*(cfg_psoc_get_values(psoc))).__CFG_DCS_TRANSPORT_SWITCH_RJT_TH_CU_internal;
            ((*(dcs_pdev_priv)).dcs_host_params).user_max_cu = (*(cfg_psoc_get_values(psoc))).__CFG_DCS_USER_MAX_CU_internal;
            ((*(dcs_pdev_priv)).dcs_host_params).intfr_detection_threshold = (*(cfg_psoc_get_values(psoc))).__CFG_DCS_INTFR_DETECTION_THRESHOLD_internal;
            ((*(dcs_pdev_priv)).dcs_host_params).intfr_detection_window = (*(cfg_psoc_get_values(psoc))).__CFG_DCS_INTFR_DETECTION_WINDOW_internal;
            ((*(dcs_pdev_priv)).dcs_host_params).tx_err_threshold = (*(cfg_psoc_get_values(psoc))).__CFG_DCS_TX_ERR_THRESHOLD_internal;
            ((*(dcs_pdev_priv)).dcs_host_params).force_disable_algorithm = (*(cfg_psoc_get_values(psoc))).__CFG_DCS_DISABLE_ALGORITHM_internal;
            ((*(dcs_pdev_priv)).dcs_freq_ctrl_params).disable_threshold_per_5mins = (((*(cfg_psoc_get_values(psoc))).__CFG_DCS_DISABLE_THRESHOLD_PER_5MINS_internal) as u8);
            ((*(dcs_pdev_priv)).dcs_freq_ctrl_params).restart_delay = (*(cfg_psoc_get_values(psoc))).__CFG_DCS_RESTART_DELAY_internal;
            wlan_dcs_psoc_int_vdev(psoc, dcs_pdev_priv);
        }
    }
    return (0 as u32);
}

