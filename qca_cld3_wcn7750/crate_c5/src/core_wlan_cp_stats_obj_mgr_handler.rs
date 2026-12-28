// ===========================================================================
// LAYER 1: Module Core Logic — wlan_cp_stats_obj_mgr_handler
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/cp_stats/core/src/wlan_cp_stats_obj_mgr_handler.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 39
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_cstats_qmi_event_handler(mut cb_ctx: *mut core::ffi::c_void, mut r#type: u16, mut event: *mut core::ffi::c_void, mut event_len: i32) -> i32 {
    if ((((r#type) as i32)) == ((1 as i32))) {
        wlan_cp_stats_cstats_write_to_buff((((1 as i32)) as u32), event, ((event_len) as u32));
    }
    return (0 as i32);
}

// source line 49
unsafe extern "C" fn wlan_cp_stats_cstats_register_qmi_event_handler(mut csc: *mut cp_stats_context) {
    let mut status: u32 = qdf_reg_qmi_indication(((csc) as *mut core::ffi::c_void), Some(wlan_cp_stats_cstats_qmi_event_handler));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cstats QMI evt handler registration failed\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_cstats_register_qmi_event_handler\0".as_ptr()) as *const u8));
    }
}

// source line 60
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_init_cfg(mut psoc: *mut wlan_objmgr_psoc, mut csc: *mut cp_stats_context) {
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_init_cfg\0".as_ptr()) as *const u8));
        return;
    }
    ((*(csc)).host_params).chipset_stats_enable = (*(cfg_psoc_get_values(psoc))).__CHIPSET_STATS_ENABLE_internal;
    ((*(csc)).host_params).is_cp_stats_logging_enabled = (*(cfg_psoc_get_values(psoc))).__CHIPSET_STATS_DEBUG_LOGGING_ENABLE_internal;
}

// source line 74
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_init_user_delay_value_ms_cfg(mut psoc: *mut wlan_objmgr_psoc, mut csc: *mut cp_stats_context) {
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_init_user_delay_value_ms_cfg\0".as_ptr()) as *const u8));
        return;
    }
    ((*(csc)).host_params).chipset_stats_push_rbs_delay_val_ms = (((*(cfg_psoc_get_values(psoc))).__CFG_CHIPSET_STATS_PUSH_RBS_DELAY_VAL_MS_internal) as u64);
}

// source line 86
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_init_user_delay_interval_cfg(mut psoc: *mut wlan_objmgr_psoc, mut csc: *mut cp_stats_context) {
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_init_user_delay_interval_cfg\0".as_ptr()) as *const u8));
        return;
    }
    ((*(csc)).host_params).chipset_stats_push_rbs_delay_interval = (((*(cfg_psoc_get_values(psoc))).__CFG_CHIPSET_STATS_PUSH_RBS_DELAY_VAL_MS_internal) as u64);
}

// source line 98
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_get_chipset_stats_enable(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut csc: *mut cp_stats_context = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((27 as i32)) as u32))) as *mut cp_stats_context);
    if (!(!(csc).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CP Stats Context is NULL\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_get_chipset_stats_enable\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return ((*(csc)).host_params).chipset_stats_enable;
}

// source line 112
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_is_debug_logging_enabled(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut csc: *mut cp_stats_context = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((27 as i32)) as u32))) as *mut cp_stats_context);
    if (!(!(csc).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CP Stats Context is NULL\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_is_debug_logging_enabled\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return ((*(csc)).host_params).is_cp_stats_logging_enabled;
}

// source line 126
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_get_user_delay_value_ms(mut psoc: *mut wlan_objmgr_psoc) -> u64 {
    let mut csc: *mut cp_stats_context = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((27 as i32)) as u32))) as *mut cp_stats_context);
    if (!(!(csc).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CP Stats Context is NULL\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_get_user_delay_value_ms\0".as_ptr()) as *const u8));
        return (0 as u64);
    }
    return ((*(csc)).host_params).chipset_stats_push_rbs_delay_val_ms;
}

// source line 140
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_get_user_delay_interval(mut psoc: *mut wlan_objmgr_psoc) -> u64 {
    let mut csc: *mut cp_stats_context = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((27 as i32)) as u32))) as *mut cp_stats_context);
    if (!(!(csc).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CP Stats Context is NULL\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_get_user_delay_interval\0".as_ptr()) as *const u8));
        return (0 as u64);
    }
    return ((*(csc)).host_params).chipset_stats_push_rbs_delay_interval;
}

// source line 154
unsafe extern "C" fn wlan_cp_stats_enable_init_cstats(mut pdev: *mut wlan_objmgr_pdev) {
    let mut fw_support: bool = ((0 as i32)) != 0;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut tx_ops: *mut wlan_lmac_if_cp_stats_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_cp_stats_tx_ops);
    let mut csc: *mut cp_stats_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cp_stats_context);
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_enable_init_cstats\0".as_ptr()) as *const u8));
        return;
    }
    csc = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((27 as i32)) as u32))) as *mut cp_stats_context);
    if (!(!(csc).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CP Stats Context is NULL\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_enable_init_cstats\0".as_ptr()) as *const u8));
        return;
    }
    target_if_cp_stats_is_service_cstats_enabled(psoc, (((&raw mut (fw_support))) as *mut bool));
    if (((!(fw_support))) || ((!(wlan_cp_stats_get_chipset_stats_enable(psoc))))) {
        __qdf_trace_noop((((98 as i32)) as u32), ((b"Chipset Stats is disabled\0".as_ptr()) as *const u8));
        return;
    }
    tx_ops = target_if_cp_stats_get_tx_ops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not get tx_ops\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_enable_init_cstats\0".as_ptr()) as *const u8));
        return;
    }
    if (!(((*(tx_ops)).send_cstats_enable).is_some())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not get send_cstats_enable\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_enable_init_cstats\0".as_ptr()) as *const u8));
        return;
    }
    wlan_cp_stats_cstats_register_qmi_event_handler(csc);
    (((*(tx_ops)).send_cstats_enable).unwrap_unchecked())(psoc, (((1 as i32)) as u32), (0 as u8));
}

// source line 221
unsafe extern "C" fn wlan_cp_stats_init_bcn_histroy_report_cfg(mut psoc: *mut wlan_objmgr_psoc, mut csc: *mut cp_stats_context) {
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_init_bcn_histroy_report_cfg\0".as_ptr()) as *const u8));
        return;
    }
    ((*(csc)).host_params).bcn_rssi_history_report_enable = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_BCN_RSSI_HISTORY_REPORT_internal;
}

// source line 235
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_psoc_obj_create_handler(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut dev_type: u32 = 0 as u32;
    let mut csc: *mut cp_stats_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cp_stats_context);
    let mut psoc_cs: *mut psoc_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_cp_stats);
    let mut status: u32 = 0 as u32;
    '__lbl_wlan_cp_stats_psoc_obj_create_handler_return: {
        csc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cp_stats_context);
        psoc_cs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_cp_stats);
        status = (((16 as i32)) as u32);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_psoc_obj_create_handler\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_wlan_cp_stats_psoc_obj_create_handler_return;
        }
        csc = ((__qdf_mem_malloc((184u64), ((b"wlan_cp_stats_psoc_obj_create_handler\0".as_ptr()) as *const u8), (((248 as i32)) as u32))) as *mut cp_stats_context);
        if (!(!(csc).is_null())) {
            status = (((2 as i32)) as u32);
            break '__lbl_wlan_cp_stats_psoc_obj_create_handler_return;
        }
        (*(csc)).psoc_obj = psoc;
        dev_type = wlan_objmgr_psoc_get_dev_type((*(csc)).psoc_obj);
        if ((dev_type) == ((((3 as i32)) as u32))) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to init cp stats ctx, bad device type\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_psoc_obj_create_handler\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_wlan_cp_stats_psoc_obj_create_handler_return;
        } else {
            if (((((1 as i32)) as u32)) == (dev_type)) {
                (*(csc)).cp_stats_ctx_init = Some(wlan_cp_stats_ctx_init_ol);
                (*(csc)).cp_stats_ctx_deinit = Some(wlan_cp_stats_ctx_deinit_ol);
            }
        }
        if (((0 as u32)) != ((((*(csc)).cp_stats_ctx_init).unwrap_unchecked())(csc))) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to init global ctx call back handlers\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_psoc_obj_create_handler\0".as_ptr()) as *const u8));
            break '__lbl_wlan_cp_stats_psoc_obj_create_handler_return;
        }
        psoc_cs = ((__qdf_mem_malloc((72u64), ((b"wlan_cp_stats_psoc_obj_create_handler\0".as_ptr()) as *const u8), (((270 as i32)) as u32))) as *mut psoc_cp_stats);
        if (!(!(psoc_cs).is_null())) {
            status = (((2 as i32)) as u32);
            break '__lbl_wlan_cp_stats_psoc_obj_create_handler_return;
        }
        (*(psoc_cs)).psoc_obj = psoc;
        (*(csc)).psoc_cs = psoc_cs;
        if ((*(csc)).cp_stats_psoc_obj_init).is_some() {
            if (((0 as u32)) != ((((*(csc)).cp_stats_psoc_obj_init).unwrap_unchecked())(psoc_cs))) {
                qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to initialize psoc handlers\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_psoc_obj_create_handler\0".as_ptr()) as *const u8));
                break '__lbl_wlan_cp_stats_psoc_obj_create_handler_return;
            }
        }
        status = wlan_objmgr_psoc_component_obj_attach(psoc, (((27 as i32)) as u32), ((csc) as *mut core::ffi::c_void), (0 as u32));
        if (((0 as u32)) == (status)) {
            wlan_cp_stats_init_cfg(psoc, csc);
            wlan_cp_stats_init_user_delay_value_ms_cfg(psoc, csc);
            wlan_cp_stats_init_user_delay_interval_cfg(psoc, csc);
            wlan_cp_stats_cstats_init(psoc);
            wlan_cp_stats_init_bcn_histroy_report_cfg(psoc, csc);
        }
    } // label: wlan_cp_stats_psoc_obj_create_handler_return
    if (((0 as u32)) != (status)) {
        if !(csc).is_null() {
            if ((((*(csc)).cp_stats_psoc_obj_deinit).is_some()) && (!(psoc_cs).is_null())) {
                (((*(csc)).cp_stats_psoc_obj_deinit).unwrap_unchecked())(psoc_cs);
            }
            if !((*(csc)).psoc_cs).is_null() {
                __qdf_mem_free((((*(csc)).psoc_cs) as *mut core::ffi::c_void));
                (*(csc)).psoc_cs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_cp_stats);
            }
            if ((*(csc)).cp_stats_ctx_deinit).is_some() {
                (((*(csc)).cp_stats_ctx_deinit).unwrap_unchecked())(csc);
            }
            __qdf_mem_free(((csc) as *mut core::ffi::c_void));
            csc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cp_stats_context);
        }
        return status;
    }
    __qdf_trace_noop((((98 as i32)) as u32), ((b"cp stats context attach at psoc\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

// source line 323
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_psoc_obj_destroy_handler(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut csc: *mut cp_stats_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cp_stats_context);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_psoc_obj_destroy_handler\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    csc = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((27 as i32)) as u32))) as *mut cp_stats_context);
    if (!(!(csc).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cp_stats context is NULL!\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_psoc_obj_destroy_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wlan_cp_stats_cstats_deinit();
    wlan_objmgr_psoc_component_obj_detach(psoc, (((27 as i32)) as u32), ((csc) as *mut core::ffi::c_void));
    if ((*(csc)).cp_stats_psoc_obj_deinit).is_some() {
        (((*(csc)).cp_stats_psoc_obj_deinit).unwrap_unchecked())((*(csc)).psoc_cs);
    }
    __qdf_mem_free((((*(csc)).psoc_cs) as *mut core::ffi::c_void));
    if ((*(csc)).cp_stats_ctx_deinit).is_some() {
        (((*(csc)).cp_stats_ctx_deinit).unwrap_unchecked())(csc);
    }
    __qdf_mem_free(((csc) as *mut core::ffi::c_void));
    __qdf_trace_noop((((98 as i32)) as u32), ((b"cp stats context detached at psoc\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 354
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_pdev_obj_create_handler(mut pdev: *mut wlan_objmgr_pdev, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut csc: *mut cp_stats_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cp_stats_context);
    let mut pdev_cs: *mut pdev_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cp_stats);
    let mut status: u32 = 0 as u32;
    '__lbl_wlan_cp_stats_pdev_obj_create_handler_return: {
        csc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cp_stats_context);
        pdev_cs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cp_stats);
        status = (((16 as i32)) as u32);
        if (!(!(pdev).is_null())) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PDEV is NULL\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_pdev_obj_create_handler\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_wlan_cp_stats_pdev_obj_create_handler_return;
        }
        pdev_cs = ((__qdf_mem_malloc((40u64), ((b"wlan_cp_stats_pdev_obj_create_handler\0".as_ptr()) as *const u8), (((366 as i32)) as u32))) as *mut pdev_cp_stats);
        if (!(!(pdev_cs).is_null())) {
            status = (((2 as i32)) as u32);
            break '__lbl_wlan_cp_stats_pdev_obj_create_handler_return;
        }
        csc = wlan_cp_stats_ctx_get_from_pdev(pdev);
        if (!(!(csc).is_null())) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cp_stats context is NULL!\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_pdev_obj_create_handler\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_wlan_cp_stats_pdev_obj_create_handler_return;
        }
        (*(pdev_cs)).pdev_obj = pdev;
        if ((*(csc)).cp_stats_pdev_obj_init).is_some() {
            if (((0 as u32)) != ((((*(csc)).cp_stats_pdev_obj_init).unwrap_unchecked())(pdev_cs))) {
                qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to initialize pdev handlers\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_pdev_obj_create_handler\0".as_ptr()) as *const u8));
                break '__lbl_wlan_cp_stats_pdev_obj_create_handler_return;
            }
        }
        status = wlan_objmgr_pdev_component_obj_attach(pdev, (((27 as i32)) as u32), ((pdev_cs) as *mut core::ffi::c_void), (0 as u32));
        wlan_cp_stats_enable_init_cstats(pdev);
        __qdf_trace_noop((((98 as i32)) as u32), ((b"pdev cp stats object attached\0".as_ptr()) as *const u8));
    } // label: wlan_cp_stats_pdev_obj_create_handler_return
    if (((0 as u32)) != (status)) {
        if !(csc).is_null() {
            if ((*(csc)).cp_stats_pdev_obj_deinit).is_some() {
                (((*(csc)).cp_stats_pdev_obj_deinit).unwrap_unchecked())(pdev_cs);
            }
        }
        if !(pdev_cs).is_null() {
            __qdf_mem_free(((pdev_cs) as *mut core::ffi::c_void));
        }
    }
    return status;
    0 as u32
}

// source line 408
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_pdev_obj_destroy_handler(mut pdev: *mut wlan_objmgr_pdev, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut pdev_cs: *mut pdev_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cp_stats);
    let mut csc: *mut cp_stats_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cp_stats_context);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_pdev_obj_destroy_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    pdev_cs = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((27 as i32)) as u32))) as *mut pdev_cp_stats);
    if (!(!(pdev_cs).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_pdev_obj_destroy_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    csc = wlan_cp_stats_ctx_get_from_pdev(pdev);
    if (!(!(csc).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cp_stats context is NULL!\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_pdev_obj_destroy_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if ((*(csc)).cp_stats_pdev_obj_deinit).is_some() {
        (((*(csc)).cp_stats_pdev_obj_deinit).unwrap_unchecked())(pdev_cs);
    }
    wlan_objmgr_pdev_component_obj_detach(pdev, (((27 as i32)) as u32), ((pdev_cs) as *mut core::ffi::c_void));
    __qdf_mem_free(((pdev_cs) as *mut core::ffi::c_void));
    __qdf_trace_noop((((98 as i32)) as u32), ((b"pdev cp stats object detached\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 442
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_vdev_obj_create_handler(mut vdev: *mut wlan_objmgr_vdev, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut csc: *mut cp_stats_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cp_stats_context);
    let mut vdev_cs: *mut vdev_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_cp_stats);
    let mut status: u32 = 0 as u32;
    let mut i: u8 = 0 as u8;
    '__lbl_wlan_cp_stats_vdev_obj_create_handler_return: {
        csc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cp_stats_context);
        vdev_cs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_cp_stats);
        status = (((16 as i32)) as u32);
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_vdev_obj_create_handler\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_wlan_cp_stats_vdev_obj_create_handler_return;
        }
        vdev_cs = ((__qdf_mem_malloc((48u64), ((b"wlan_cp_stats_vdev_obj_create_handler\0".as_ptr()) as *const u8), (((455 as i32)) as u32))) as *mut vdev_cp_stats);
        if (!(!(vdev_cs).is_null())) {
            status = (((2 as i32)) as u32);
            break '__lbl_wlan_cp_stats_vdev_obj_create_handler_return;
        }
        csc = wlan_cp_stats_ctx_get_from_vdev(vdev);
        if (!(!(csc).is_null())) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cp_stats context is NULL!\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_vdev_obj_create_handler\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_wlan_cp_stats_vdev_obj_create_handler_return;
        }
        (*(vdev_cs)).vdev_obj = vdev;
        if ((*(csc)).cp_stats_vdev_obj_init).is_some() {
            if (((0 as u32)) != ((((*(csc)).cp_stats_vdev_obj_init).unwrap_unchecked())(vdev_cs))) {
                qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to initialize vdev handlers\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_vdev_obj_create_handler\0".as_ptr()) as *const u8));
                break '__lbl_wlan_cp_stats_vdev_obj_create_handler_return;
            }
        }
        status = wlan_objmgr_vdev_component_obj_attach(vdev, (((27 as i32)) as u32), ((vdev_cs) as *mut core::ffi::c_void), (0 as u32));
    } // label: wlan_cp_stats_vdev_obj_create_handler_return
    if (((0 as u32)) != (status)) {
        if !(csc).is_null() {
            if ((*(csc)).cp_stats_vdev_obj_deinit).is_some() {
                (((*(csc)).cp_stats_vdev_obj_deinit).unwrap_unchecked())(vdev_cs);
            }
        }
        if !(vdev_cs).is_null() {
            __qdf_mem_free(((vdev_cs) as *mut core::ffi::c_void));
        }
    } else {
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
                ((*((((&raw mut (*((*(vdev_cs)).vdev_stats)).bcn_stats)) as *mut recv_bcn_stats)).wrapping_offset((i) as isize))).vdev_id = (((255 as i32)) as u8);
            }
        }
    }
    __qdf_trace_noop((((98 as i32)) as u32), ((b"vdev cp stats object attach\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

// source line 500
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_vdev_obj_destroy_handler(mut vdev: *mut wlan_objmgr_vdev, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut vdev_cs: *mut vdev_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_cp_stats);
    let mut csc: *mut cp_stats_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cp_stats_context);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_vdev_obj_destroy_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    vdev_cs = ((wlan_objmgr_vdev_get_comp_private_obj(vdev, (((27 as i32)) as u32))) as *mut vdev_cp_stats);
    if (!(!(vdev_cs).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_vdev_obj_destroy_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    csc = wlan_cp_stats_ctx_get_from_vdev(vdev);
    if (!(!(csc).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cp_stats context is NULL!\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_vdev_obj_destroy_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if ((*(csc)).cp_stats_vdev_obj_deinit).is_some() {
        (((*(csc)).cp_stats_vdev_obj_deinit).unwrap_unchecked())(vdev_cs);
    }
    wlan_objmgr_vdev_component_obj_detach(vdev, (((27 as i32)) as u32), ((vdev_cs) as *mut core::ffi::c_void));
    __qdf_mem_free(((vdev_cs) as *mut core::ffi::c_void));
    __qdf_trace_noop((((98 as i32)) as u32), ((b"vdev cp stats object detach\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 534
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_peer_obj_create_handler(mut peer: *mut wlan_objmgr_peer, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut csc: *mut cp_stats_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cp_stats_context);
    let mut peer_cs: *mut peer_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_cp_stats);
    let mut status: u32 = 0 as u32;
    '__lbl_wlan_cp_stats_peer_obj_create_handler_return: {
        csc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cp_stats_context);
        peer_cs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_cp_stats);
        status = (((16 as i32)) as u32);
        if (!(!(peer).is_null())) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer is NULL\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_peer_obj_create_handler\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_wlan_cp_stats_peer_obj_create_handler_return;
        }
        peer_cs = ((__qdf_mem_malloc((104u64), ((b"wlan_cp_stats_peer_obj_create_handler\0".as_ptr()) as *const u8), (((546 as i32)) as u32))) as *mut peer_cp_stats);
        if (!(!(peer_cs).is_null())) {
            status = (((2 as i32)) as u32);
            break '__lbl_wlan_cp_stats_peer_obj_create_handler_return;
        }
        csc = wlan_cp_stats_ctx_get_from_peer(peer);
        if (!(!(csc).is_null())) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cp_stats context is NULL!\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_peer_obj_create_handler\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_wlan_cp_stats_peer_obj_create_handler_return;
        }
        (*(peer_cs)).peer_obj = peer;
        if ((*(csc)).cp_stats_peer_obj_init).is_some() {
            if (((0 as u32)) != ((((*(csc)).cp_stats_peer_obj_init).unwrap_unchecked())(peer_cs))) {
                qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to initialize peer handlers\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_peer_obj_create_handler\0".as_ptr()) as *const u8));
                break '__lbl_wlan_cp_stats_peer_obj_create_handler_return;
            }
        }
        status = wlan_objmgr_peer_component_obj_attach(peer, (((27 as i32)) as u32), ((peer_cs) as *mut core::ffi::c_void), (0 as u32));
    } // label: wlan_cp_stats_peer_obj_create_handler_return
    if (((0 as u32)) != (status)) {
        if !(csc).is_null() {
            if ((*(csc)).cp_stats_peer_obj_deinit).is_some() {
                (((*(csc)).cp_stats_peer_obj_deinit).unwrap_unchecked())(peer_cs);
            }
        }
        if !(peer_cs).is_null() {
            __qdf_mem_free(((peer_cs) as *mut core::ffi::c_void));
        }
    }
    __qdf_trace_noop((((98 as i32)) as u32), ((b"peer cp stats object attach\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

// source line 587
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_peer_obj_destroy_handler(mut peer: *mut wlan_objmgr_peer, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut peer_cs: *mut peer_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_cp_stats);
    let mut csc: *mut cp_stats_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cp_stats_context);
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer is NULL\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_peer_obj_destroy_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    peer_cs = ((wlan_objmgr_peer_get_comp_private_obj(peer, (((27 as i32)) as u32))) as *mut peer_cp_stats);
    if (!(!(peer_cs).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer is NULL\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_peer_obj_destroy_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    csc = wlan_cp_stats_ctx_get_from_peer(peer);
    if (!(!(csc).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cp_stats context is NULL!\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_peer_obj_destroy_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if ((*(csc)).cp_stats_peer_obj_deinit).is_some() {
        (((*(csc)).cp_stats_peer_obj_deinit).unwrap_unchecked())(peer_cs);
    }
    wlan_objmgr_peer_component_obj_detach(peer, (((27 as i32)) as u32), ((peer_cs) as *mut core::ffi::c_void));
    __qdf_mem_free(((peer_cs) as *mut core::ffi::c_void));
    __qdf_trace_noop((((98 as i32)) as u32), ((b"peer cp stats object detached\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 622
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_infra_cp_register_resp_cb(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut infra_cp_stats_cmd_info) -> u32 {
    let mut psoc_cp_stats_priv: *mut psoc_cp_stats = wlan_cp_stats_get_psoc_stats_obj(psoc);
    if (!(!(psoc_cp_stats_priv).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc cp stats object is null\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_infra_cp_register_resp_cb\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    wlan_cp_stats_psoc_obj_lock(psoc_cp_stats_priv);
    (*(psoc_cp_stats_priv)).get_infra_cp_stats = (*(req)).infra_cp_stats_resp_cb;
    (*(psoc_cp_stats_priv)).infra_cp_stats_req_context = (*(req)).request_cookie;
    wlan_cp_stats_psoc_obj_unlock(psoc_cp_stats_priv);
    return (0 as u32);
}

// source line 642
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_infra_cp_deregister_resp_cb(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut psoc_cp_stats_priv: *mut psoc_cp_stats = wlan_cp_stats_get_psoc_stats_obj(psoc);
    if (!(!(psoc_cp_stats_priv).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc cp stats object is null\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_infra_cp_deregister_resp_cb\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    wlan_cp_stats_psoc_obj_lock(psoc_cp_stats_priv);
    if ((*(psoc_cp_stats_priv)).get_infra_cp_stats).is_some() {
        (*(psoc_cp_stats_priv)).get_infra_cp_stats = (Option::<unsafe extern "C" fn(*mut infra_cp_stats_event, *mut core::ffi::c_void)>::None);
    }
    wlan_cp_stats_psoc_obj_unlock(psoc_cp_stats_priv);
    return (0 as u32);
}

// source line 661
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_infra_cp_get_context(mut psoc: *mut wlan_objmgr_psoc, mut resp_cb: *mut Option<unsafe extern "C" fn(*mut infra_cp_stats_event, *mut core::ffi::c_void)>, mut context: *mut *mut core::ffi::c_void) -> u32 {
    let mut psoc_cp_stats_priv: *mut psoc_cp_stats = wlan_cp_stats_get_psoc_stats_obj(psoc);
    if (!(!(psoc_cp_stats_priv).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc cp stats object is null\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_infra_cp_get_context\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    wlan_cp_stats_psoc_obj_lock(psoc_cp_stats_priv);
    if ((*(psoc_cp_stats_priv)).get_infra_cp_stats).is_some() {
        (*(resp_cb)) = (*(psoc_cp_stats_priv)).get_infra_cp_stats;
    }
    if !((*(psoc_cp_stats_priv)).infra_cp_stats_req_context).is_null() {
        (*(context)) = (*(psoc_cp_stats_priv)).infra_cp_stats_req_context;
    }
    wlan_cp_stats_psoc_obj_unlock(psoc_cp_stats_priv);
    return (0 as u32);
}

// source line 684
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_send_infra_cp_req(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut infra_cp_stats_cmd_info) -> u32 {
    let mut tx_ops: *mut wlan_lmac_if_cp_stats_tx_ops = target_if_cp_stats_get_tx_ops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not get tx_ops\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_send_infra_cp_req\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!(((*(tx_ops)).send_req_infra_cp_stats).is_some())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not get send_req_infra_twt_stats\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_send_infra_cp_req\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    return (((*(tx_ops)).send_req_infra_cp_stats).unwrap_unchecked())(psoc, req);
}

// source line 736
unsafe extern "C" fn wlan_cp_stats_twt_get_peer_session_param(mut peer_cp_stat_prv: *mut peer_cp_stats, mut params: *mut twt_session_stats_info, mut num_twt_session: *mut i32) -> u32 {
    let mut twt_params: *mut twt_session_stats_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_session_stats_info);
    let mut qdf_status: u32 = (((4 as i32)) as u32);
    let mut event_type: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    if (((!(!(peer_cp_stat_prv).is_null()))) || ((!(!(params).is_null())))) {
        return qdf_status;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((1 as i32)))) { break '__kf_loop_1; }
            twt_params = (((((((&raw mut (*(peer_cp_stat_prv)).twt_param)) as *mut twt_session_stats_info)).wrapping_offset((i) as isize))) as *mut twt_session_stats_info);
            event_type = ((*((((&raw mut (*(peer_cp_stat_prv)).twt_param)) as *mut twt_session_stats_info)).wrapping_offset((i) as isize))).event_type;
            if ((((event_type) == ((((1 as i32)) as u32)))) || (((event_type) == ((((3 as i32)) as u32))))) {
                qdf_mem_copy(((((((params).wrapping_offset(((*(num_twt_session))) as isize))) as *mut twt_session_stats_info)) as *mut core::ffi::c_void), ((twt_params) as *const core::ffi::c_void), (((52u64)) as u32));
                qdf_status = (0 as u32);
                { let __lp = (num_twt_session) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add((1 as i32)); *__lp = __nv; __nv };
            }
        }
    }
    return qdf_status;
}

// source line 776
unsafe extern "C" fn wlan_cp_stats_twt_get_all_peer_session_params(mut psoc_obj: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut params: *mut twt_session_stats_info) -> i32 {
    let mut peer_list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_next: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut cp_stats_peer_obj: *mut peer_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_cp_stats);
    let mut peer_cp_stat_prv: *mut peer_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_cp_stats);
    let mut num_twt_session: i32 = 0 as i32;
    let mut opmode: u32 = 0 as u32;
    let mut sap_num_peer: u16 = 0 as u16;
    '__lbl_done: {
        num_twt_session = (0 as i32);
        if (!(!(psoc_obj).is_null())) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_twt_get_all_peer_session_params\0".as_ptr()) as *const u8));
            return num_twt_session;
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc_obj, vdev_id, (((38 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL, vdev_id: %d\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_twt_get_all_peer_session_params\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            return num_twt_session;
        }
        sap_num_peer = wlan_vdev_get_peer_count(vdev);
        opmode = wlan_vdev_mlme_get_opmode(vdev);
        peer_list = (((&raw mut ((*(vdev)).vdev_objmgr).wlan_peer_list)) as *mut qdf_list_s);
        if (!(!(peer_list).is_null())) {
            wlan_objmgr_vdev_release_ref(vdev, (((38 as i32)) as u32));
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer list for vdev obj is NULL\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_twt_get_all_peer_session_params\0".as_ptr()) as *const u8));
            return num_twt_session;
        }
        peer = wlan_vdev_peer_list_peek_active_head(vdev, peer_list, (((38 as i32)) as u32));
        '__kf_loop_1: while !(peer).is_null() {
            cp_stats_peer_obj = ((wlan_objmgr_peer_get_comp_private_obj(peer, (((27 as i32)) as u32))) as *mut peer_cp_stats);
            peer_cp_stat_prv = wlan_cp_stats_get_peer_stats_obj(peer);
            if !(peer_cp_stat_prv).is_null() {
                wlan_cp_stats_peer_obj_lock(peer_cp_stat_prv);
                wlan_cp_stats_twt_get_peer_session_param(peer_cp_stat_prv, params, (((&raw mut (num_twt_session))) as *mut i32));
                wlan_cp_stats_peer_obj_unlock(peer_cp_stat_prv);
            }
            if ((((opmode) == ((0 as u32)))) && (((num_twt_session) >= ((1 as i32))))) {
                wlan_objmgr_peer_release_ref(peer, (((38 as i32)) as u32));
                break '__lbl_done;
            }
            if ((((opmode) == ((((1 as i32)) as u32)))) && (((num_twt_session) >= (((sap_num_peer) as i32))))) {
                wlan_objmgr_peer_release_ref(peer, (((38 as i32)) as u32));
                break '__lbl_done;
            }
            peer_next = wlan_peer_get_next_active_peer_of_vdev(vdev, peer_list, peer, (((38 as i32)) as u32));
            wlan_objmgr_peer_release_ref(peer, (((38 as i32)) as u32));
            peer = peer_next;
        }
    } // label: done
    if (!((num_twt_session) != 0)) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to find a peer with twt session established\0".as_ptr()) as *const u8), ((b"wlan_cp_stats_twt_get_all_peer_session_params\0".as_ptr()) as *const u8));
    }
    wlan_objmgr_vdev_release_ref(vdev, (((38 as i32)) as u32));
    return num_twt_session;
    0 as i32
}

// source line 867
unsafe extern "C" fn wlan_cp_stats_twt_get_peer_session_param_by_dlg_id(mut peer_cp_stats_priv: *mut peer_cp_stats, mut input_dialog_id: u32, mut dest_param: *mut twt_session_stats_info, mut num_twt_session: *mut i32) -> u32 {
    let mut src_param: *mut twt_session_stats_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_session_stats_info);
    let mut event_type: u32 = 0 as u32;
    let mut i: i32 = (0 as i32);
    let mut qdf_status: u32 = (((4 as i32)) as u32);
    if (((!(!(peer_cp_stats_priv).is_null()))) || ((!(!(dest_param).is_null())))) {
        return qdf_status;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((1 as i32)))) { break '__kf_loop_1; }
            event_type = ((*((((&raw mut (*(peer_cp_stats_priv)).twt_param)) as *mut twt_session_stats_info)).wrapping_offset((i) as isize))).event_type;
            src_param = (((((((&raw mut (*(peer_cp_stats_priv)).twt_param)) as *mut twt_session_stats_info)).wrapping_offset((i) as isize))) as *mut twt_session_stats_info);
            if (((!((event_type) != 0))) || ((((((*(src_param)).dialog_id) != (input_dialog_id))) && (((input_dialog_id) != ((((255 as i32)) as u32))))))) {
                continue '__kf_loop_1;
            }
            if ((((event_type) == ((((1 as i32)) as u32)))) || (((event_type) == ((((3 as i32)) as u32))))) {
                qdf_mem_copy(((((((dest_param).wrapping_offset(((*(num_twt_session))) as isize))) as *mut twt_session_stats_info)) as *mut core::ffi::c_void), ((src_param) as *const core::ffi::c_void), (((52u64)) as u32));
                qdf_status = (0 as u32);
                { let __lp = (num_twt_session) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add((1 as i32)); *__lp = __nv; __nv };
                if (((*(num_twt_session))) >= ((1 as i32))) {
                    break '__kf_loop_1;
                }
            }
        }
    }
    return qdf_status;
}

// source line 914
unsafe extern "C" fn wlan_cp_stats_twt_get_single_peer_session_params(mut psoc_obj: *mut wlan_objmgr_psoc, mut mac_addr: *mut u8, mut dialog_id: u32, mut params: *mut twt_session_stats_info) -> i32 {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_cp_stats_priv: *mut peer_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_cp_stats);
    let mut qdf_status: u32 = (((4 as i32)) as u32);
    let mut num_twt_session: i32 = (0 as i32);
    if (((!(!(psoc_obj).is_null()))) || ((!(!(params).is_null())))) {
        return num_twt_session;
    }
    peer = wlan_objmgr_get_peer_by_mac(psoc_obj, mac_addr, (((38 as i32)) as u32));
    if (!(!(peer).is_null())) {
        return num_twt_session;
    }
    peer_cp_stats_priv = wlan_cp_stats_get_peer_stats_obj(peer);
    if (!(!(peer_cp_stats_priv).is_null())) {
        wlan_objmgr_peer_release_ref(peer, (((38 as i32)) as u32));
        return num_twt_session;
    }
    wlan_cp_stats_peer_obj_lock(peer_cp_stats_priv);
    qdf_status = wlan_cp_stats_twt_get_peer_session_param_by_dlg_id(peer_cp_stats_priv, dialog_id, params, (((&raw mut (num_twt_session))) as *mut i32));
    if (((0 as u32)) != (qdf_status)) {
        __qdf_trace_noop((((98 as i32)) as u32), ((b"No TWT session for %pM dialog_id %d\0".as_ptr()) as *const u8), mac_addr, dialog_id);
    }
    wlan_cp_stats_peer_obj_unlock(peer_cp_stats_priv);
    wlan_objmgr_peer_release_ref(peer, (((38 as i32)) as u32));
    return num_twt_session;
}

// source line 957
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cp_stats_twt_get_peer_session_params(mut psoc: *mut wlan_objmgr_psoc, mut params: *mut twt_session_stats_info) -> i32 {
    let mut mac_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut dialog_id: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    let mut num_twt_session: i32 = (0 as i32);
    if (((!(!(psoc).is_null()))) || ((!(!(params).is_null())))) {
        return num_twt_session;
    }
    mac_addr = (((&raw mut (((*(params).wrapping_offset(((0 as i32)) as isize))).peer_mac).bytes)) as *mut u8);
    dialog_id = ((*(params).wrapping_offset(((0 as i32)) as isize))).dialog_id;
    vdev_id = ((((*(params).wrapping_offset(((0 as i32)) as isize))).vdev_id) as u8);
    if (!((((((((((((((((*(mac_addr).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((255 as i32)))) && ((((((*(mac_addr).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*(mac_addr).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*(mac_addr).wrapping_offset(((3 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*(mac_addr).wrapping_offset(((4 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*(mac_addr).wrapping_offset(((5 as i32)) as isize))) as i32)) == ((255 as i32))))))) {
        num_twt_session = wlan_cp_stats_twt_get_single_peer_session_params(psoc, mac_addr, dialog_id, params);
    } else {
        num_twt_session = wlan_cp_stats_twt_get_all_peer_session_params(psoc, vdev_id, params);
    }
    return num_twt_session;
}

