// ===========================================================================
// LAYER 1: Module Core Logic — wlan_scan_ucfg_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/scan/dispatcher/src/wlan_scan_ucfg_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 45
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scan_register_bcn_cb(mut psoc: *mut wlan_objmgr_psoc, mut cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut scan_cache_entry)>, mut r#type: u32) -> u32 {
    return scm_scan_register_bcn_cb(psoc, cb, r#type);
}

// source line 51
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scan_get_result(mut pdev: *mut wlan_objmgr_pdev, mut filter: *mut scan_filter) -> *mut qdf_list_s {
    return scm_get_scan_result(pdev, filter);
}

// source line 57
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scan_db_iterate(mut pdev: *mut wlan_objmgr_pdev, mut func: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut scan_cache_entry) -> u32>, mut arg: *mut core::ffi::c_void) -> u32 {
    return scm_iterate_scan_db(pdev, func, arg);
}

// source line 63
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scan_purge_results(mut scan_list: *mut qdf_list_s) -> u32 {
    return scm_purge_scan_results(scan_list);
}

// source line 68
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scan_flush_results(mut pdev: *mut wlan_objmgr_pdev, mut filter: *mut scan_filter) -> u32 {
    return scm_flush_results(pdev, filter);
}

// source line 74
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scan_filter_valid_channel(mut pdev: *mut wlan_objmgr_pdev, mut chan_freq_list: *mut u32, mut num_chan: u32) {
    scm_filter_valid_channel(pdev, chan_freq_list, num_chan);
}

// source line 80
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scan_get_entry_frame_len(mut scan_entry: *mut scan_cache_entry) -> u32 {
    return util_scan_entry_frame_len(scan_entry);
}

// source line 85
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scan_init() -> u32 {
    let mut status: u32 = 0 as u32;
    '__lbl_fail_create_psoc: {
        '__lbl_fail_psoc_destroy: {
            '__lbl_fail_pdev_create: {
                status = wlan_objmgr_register_psoc_create_handler((((3 as i32)) as u32), Some(wlan_scan_psoc_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register psoc create handler\0".as_ptr()) as *const u8), ((b"ucfg_scan_init\0".as_ptr()) as *const u8));
                    break '__lbl_fail_create_psoc;
                }
                status = wlan_objmgr_register_psoc_destroy_handler((((3 as i32)) as u32), Some(wlan_scan_psoc_destroyed_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to create psoc delete handler\0".as_ptr()) as *const u8), ((b"ucfg_scan_init\0".as_ptr()) as *const u8));
                    break '__lbl_fail_psoc_destroy;
                }
                __qdf_trace_noop((((21 as i32)) as u32), ((b"scan psoc create and delete handler registered with objmgr\0".as_ptr()) as *const u8));
                status = wlan_objmgr_register_vdev_create_handler((((3 as i32)) as u32), Some(wlan_scan_vdev_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register vdev create handler\0".as_ptr()) as *const u8), ((b"ucfg_scan_init\0".as_ptr()) as *const u8));
                    break '__lbl_fail_pdev_create;
                }
                status = wlan_objmgr_register_vdev_destroy_handler((((3 as i32)) as u32), Some(wlan_scan_vdev_destroyed_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                if (((0 as u32)) == (status)) {
                    __qdf_trace_noop((((21 as i32)) as u32), ((b"scan vdev create and delete handler registered with objmgr\0".as_ptr()) as *const u8));
                    return (0 as u32);
                }
                qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to destroy vdev delete handler\0".as_ptr()) as *const u8), ((b"ucfg_scan_init\0".as_ptr()) as *const u8));
                wlan_objmgr_unregister_vdev_create_handler((((3 as i32)) as u32), Some(wlan_scan_vdev_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            } // label: fail_pdev_create
            wlan_objmgr_unregister_psoc_destroy_handler((((3 as i32)) as u32), Some(wlan_scan_psoc_destroyed_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        } // label: fail_psoc_destroy
        wlan_objmgr_unregister_psoc_create_handler((((3 as i32)) as u32), Some(wlan_scan_psoc_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    } // label: fail_create_psoc
    return status;
    0 as u32
}

// source line 131
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scan_deinit() -> u32 {
    let mut status: u32 = wlan_objmgr_unregister_psoc_create_handler((((3 as i32)) as u32), Some(wlan_scan_psoc_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister psoc create handler\0".as_ptr()) as *const u8), ((b"ucfg_scan_deinit\0".as_ptr()) as *const u8));
    }
    status = wlan_objmgr_unregister_psoc_destroy_handler((((3 as i32)) as u32), Some(wlan_scan_psoc_destroyed_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister psoc delete handler\0".as_ptr()) as *const u8), ((b"ucfg_scan_deinit\0".as_ptr()) as *const u8));
    }
    status = wlan_objmgr_unregister_vdev_create_handler((((3 as i32)) as u32), Some(wlan_scan_vdev_created_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister vdev create handler\0".as_ptr()) as *const u8), ((b"ucfg_scan_deinit\0".as_ptr()) as *const u8));
    }
    status = wlan_objmgr_unregister_vdev_destroy_handler((((3 as i32)) as u32), Some(wlan_scan_vdev_destroyed_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister vdev delete handler\0".as_ptr()) as *const u8), ((b"ucfg_scan_deinit\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 162
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_is_6ghz_pno_scan_optimization_supported(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return (wlan_psoc_nif_fw_ext_cap_get(psoc, (((1073741824 as i32)) as u32))) != 0;
}

// source line 168
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scan_pno_start(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut pno_scan_req_params) -> u32 {
    let mut scan_vdev_obj: *mut scan_vdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_vdev_obj);
    let mut status: u32 = 0 as u32;
    scan_vdev_obj = wlan_get_vdev_scan_obj(vdev);
    if (!(!(scan_vdev_obj).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null scan_vdev_obj\0".as_ptr()) as *const u8), ((b"ucfg_scan_pno_start\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (*(scan_vdev_obj)).pno_in_progress {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pno already in progress\0".as_ptr()) as *const u8), ((b"ucfg_scan_pno_start\0".as_ptr()) as *const u8));
        return (((6 as i32)) as u32);
    }
    status = tgt_scan_pno_start(vdev, req);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pno start failed\0".as_ptr()) as *const u8), ((b"ucfg_scan_pno_start\0".as_ptr()) as *const u8));
    } else {
        (*(scan_vdev_obj)).pno_in_progress = ((1 as i32)) != 0;
    }
    return status;
}

// source line 193
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scan_add_flags_to_pno_chan_list(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut pno_scan_req_params, mut num_chan: *mut u8, mut short_ssid: u32, mut list_idx: i32) {
    let mut pno_chan_list: *mut chan_list = (((&raw mut ((*((((&raw mut (*(req)).networks_list)) as *mut pno_nw_type)).wrapping_offset((list_idx) as isize))).pno_chan_list)) as *mut chan_list);
    scm_add_channel_flags(vdev, pno_chan_list, num_chan, (*(req)).scan_policy_colocated_6ghz, ((1 as i32)) != 0);
    scm_filter_rnr_flag_pno(vdev, short_ssid, (((&raw mut ((*((((&raw mut (*(req)).networks_list)) as *mut pno_nw_type)).wrapping_offset(((0 as i32)) as isize))).pno_chan_list)) as *mut chan_list));
}

// source line 212
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scan_pno_stop(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut scan_vdev_obj: *mut scan_vdev_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_vdev_obj);
    let mut status: u32 = 0 as u32;
    scan_vdev_obj = wlan_get_vdev_scan_obj(vdev);
    if (!(!(scan_vdev_obj).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null scan_vdev_obj\0".as_ptr()) as *const u8), ((b"ucfg_scan_pno_stop\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!((*(scan_vdev_obj)).pno_in_progress)) {
        __qdf_trace_noop((((21 as i32)) as u32), ((b"pno already stopped\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    status = tgt_scan_pno_stop(vdev, wlan_vdev_get_id(vdev));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pno stop failed\0".as_ptr()) as *const u8), ((b"ucfg_scan_pno_stop\0".as_ptr()) as *const u8));
    } else {
        (*(scan_vdev_obj)).pno_in_progress = ((0 as i32)) != 0;
    }
    return status;
}

// source line 236
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scan_get_pno_in_progress(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut scan_vdev_obj: *mut scan_vdev_obj = wlan_get_vdev_scan_obj(vdev);
    if (!(!(scan_vdev_obj).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null scan_vdev_obj\0".as_ptr()) as *const u8), ((b"ucfg_scan_get_pno_in_progress\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (*(scan_vdev_obj)).pno_in_progress;
}

// source line 249
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scan_get_pno_match(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut scan_vdev_obj: *mut scan_vdev_obj = wlan_get_vdev_scan_obj(vdev);
    if (!(!(scan_vdev_obj).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null scan_vdev_obj\0".as_ptr()) as *const u8), ((b"ucfg_scan_get_pno_match\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (*(scan_vdev_obj)).pno_match_evt_received;
}

// source line 263
unsafe extern "C" fn wlan_pno_global_init(mut psoc: *mut wlan_objmgr_psoc, mut scan_obj: *mut wlan_scan_obj) -> u32 {
    let mut mawc_cfg: *mut nlo_mawc_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlo_mawc_params);
    let mut pno_def: *mut pno_def_config = (((&raw mut (*(scan_obj)).pno_cfg)) as *mut pno_def_config);
    __qdf_wake_lock_create((((&raw mut (*(pno_def)).pno_wake_lock)) as *mut qdf_wake_lock), ((b"wlan_pno_wl\0".as_ptr()) as *const u8), ((b"wlan_pno_global_init\0".as_ptr()) as *const u8), (((270 as i32)) as u32));
    __qdf_runtime_lock_init((((&raw mut (*(pno_def)).pno_runtime_pm_lock)) as *mut qdf_runtime_lock), ((b"&pno_def->pno_runtime_pm_lock\0".as_ptr()) as *const u8));
    mawc_cfg = (((&raw mut (*(pno_def)).mawc_params)) as *mut nlo_mawc_params);
    (*(pno_def)).channel_prediction = (*(cfg_psoc_get_values(psoc))).__CFG_PNO_CHANNEL_PREDICTION_internal;
    (*(pno_def)).top_k_num_of_channels = (((*(cfg_psoc_get_values(psoc))).__CFG_TOP_K_NUM_OF_CHANNELS_internal) as u8);
    (*(pno_def)).stationary_thresh = (((*(cfg_psoc_get_values(psoc))).__CFG_STATIONARY_THRESHOLD_internal) as u8);
    (*(pno_def)).channel_prediction_full_scan = (*(cfg_psoc_get_values(psoc))).__CFG_CHANNEL_PREDICTION_SCAN_TIMER_internal;
    (*(pno_def)).adaptive_dwell_mode = (*(cfg_psoc_get_values(psoc))).__CFG_ADAPTIVE_PNOSCAN_DWELL_MODE_internal;
    (*(pno_def)).dfs_chnl_scan_enabled = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_DFS_PNO_CHNL_SCAN_internal;
    (*(pno_def)).scan_support_enabled = (*(cfg_psoc_get_values(psoc))).__CFG_PNO_SCAN_SUPPORT_internal;
    (*(pno_def)).scan_timer_repeat_value = (*(cfg_psoc_get_values(psoc))).__CFG_PNO_SCAN_TIMER_REPEAT_VALUE_internal;
    (*(pno_def)).slow_scan_multiplier = (*(cfg_psoc_get_values(psoc))).__CFG_PNO_SLOW_SCAN_MULTIPLIER_internal;
    (*(pno_def)).scan_backoff_multiplier = (((*(cfg_psoc_get_values(psoc))).__CFG_SCAN_BACKOFF_MULTIPLIER_internal) as u8);
    (*(pno_def)).max_sched_scan_plan_interval = (*(cfg_psoc_get_values(psoc))).__CFG_MAX_SCHED_SCAN_PLAN_INTERVAL_internal;
    (*(pno_def)).max_sched_scan_plan_iterations = (*(cfg_psoc_get_values(psoc))).__CFG_MAX_SCHED_SCAN_PLAN_ITERATIONS_internal;
    (*(pno_def)).user_config_sched_scan_plan = (*(cfg_psoc_get_values(psoc))).__CFG_USER_CONFIG_SCHED_SCAN_PLAN_internal;
    (*(mawc_cfg)).enable = (*(cfg_psoc_get_values(psoc))).__CFG_MAWC_NLO_ENABLED_internal;
    (*(mawc_cfg)).exp_backoff_ratio = (*(cfg_psoc_get_values(psoc))).__CFG_MAWC_NLO_EXP_BACKOFF_RATIO_internal;
    (*(mawc_cfg)).init_scan_interval = (*(cfg_psoc_get_values(psoc))).__CFG_MAWC_NLO_INIT_SCAN_INTERVAL_internal;
    (*(mawc_cfg)).max_scan_interval = (*(cfg_psoc_get_values(psoc))).__CFG_MAWC_NLO_MAX_SCAN_INTERVAL_internal;
    return (0 as u32);
}

// source line 310
unsafe extern "C" fn wlan_pno_global_deinit(mut scan_obj: *mut wlan_scan_obj) -> u32 {
    qdf_runtime_lock_deinit((((&raw mut ((*(scan_obj)).pno_cfg).pno_runtime_pm_lock)) as *mut qdf_runtime_lock));
    __qdf_wake_lock_destroy((((&raw mut ((*(scan_obj)).pno_cfg).pno_wake_lock)) as *mut qdf_wake_lock), ((b"wlan_pno_global_deinit\0".as_ptr()) as *const u8), (((313 as i32)) as u32));
    return (0 as u32);
}

// source line 319
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scan_get_pno_def_params(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut pno_scan_req_params) -> u32 {
    let mut scan_def: *mut scan_default_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_default_params);
    let mut scan: *mut wlan_scan_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_scan_obj);
    let mut pno_def: *mut pno_def_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pno_def_config);
    if (((!(!(vdev).is_null()))) || ((!(!(req).is_null())))) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev: 0x%pK, req: 0x%pK\0".as_ptr()) as *const u8), ((b"ucfg_scan_get_pno_def_params\0".as_ptr()) as *const u8), vdev, req);
        return (((4 as i32)) as u32);
    }
    scan = wlan_vdev_get_scan_obj(vdev);
    if (!(!(scan).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scan is NULL\0".as_ptr()) as *const u8), ((b"ucfg_scan_get_pno_def_params\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    scan_def = wlan_vdev_get_def_scan_params(vdev);
    if (!(!(scan_def).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_vdev_get_def_scan_params returned NULL\0".as_ptr()) as *const u8), ((b"ucfg_scan_get_pno_def_params\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    pno_def = (((&raw mut (*(scan)).pno_cfg)) as *mut pno_def_config);
    (*(req)).active_dwell_time = (*(scan_def)).active_dwell;
    (*(req)).passive_dwell_time = (*(scan_def)).passive_dwell;
    ((*(req)).scan_random).randomize = (*(scan_def)).enable_mac_spoofing;
    wlan_scan_update_pno_dwell_time(vdev, req, scan_def);
    (*(req)).adaptive_dwell_mode = (*(pno_def)).adaptive_dwell_mode;
    (*(req)).pno_channel_prediction = (((*(pno_def)).channel_prediction) as u32);
    (*(req)).top_k_num_of_channels = (((*(pno_def)).top_k_num_of_channels) as u32);
    (*(req)).stationary_thresh = (((*(pno_def)).stationary_thresh) as u32);
    (*(req)).channel_prediction_full_scan = (*(pno_def)).channel_prediction_full_scan;
    ((*(req)).mawc_params).vdev_id = wlan_vdev_get_id(vdev);
    qdf_mem_copy((((((&raw mut (*(req)).mawc_params)) as *mut nlo_mawc_params)) as *mut core::ffi::c_void), (((((&raw mut (*(pno_def)).mawc_params)) as *mut nlo_mawc_params)) as *const core::ffi::c_void), (((16u64)) as u32));
    return (0 as u32);
}

// source line 367
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scan_register_pno_cb(mut psoc: *mut wlan_objmgr_psoc, mut event_cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut scan_event, *mut core::ffi::c_void)>, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut scan: *mut wlan_scan_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_scan_obj);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"ucfg_scan_register_pno_cb\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    scan = wlan_psoc_get_scan_obj_fl(psoc, ((b"ucfg_scan_register_pno_cb\0".as_ptr()) as *const u8), (((377 as i32)) as u32));
    if (!(!(scan).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scan object null\0".as_ptr()) as *const u8), ((b"ucfg_scan_register_pno_cb\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(scan)).lock)) as *mut qdf_spinlock), ((b"ucfg_scan_register_pno_cb\0".as_ptr()) as *const u8));
    (((*(scan)).pno_cfg).pno_cb).func = event_cb;
    (((*(scan)).pno_cfg).pno_cb).arg = arg;
    qdf_spin_unlock_bh((((&raw mut (*(scan)).lock)) as *mut qdf_spinlock));
    __qdf_trace_noop((((21 as i32)) as u32), ((b"event_cb: 0x%pK, arg: 0x%pK\0".as_ptr()) as *const u8), event_cb, arg);
    return (0 as u32);
}

// source line 410
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scan_set_custom_scan_chan_list(mut pdev: *mut wlan_objmgr_pdev, mut chan_list: *mut chan_list) -> u32 {
    let mut pdev_id: u8 = 0 as u8;
    let mut scan_obj: *mut wlan_scan_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_scan_obj);
    if (((!(!(pdev).is_null()))) || ((!(!(chan_list).is_null())))) {
        qdf_trace_msg((((21 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: pdev: 0x%pK, chan_list: 0x%pK\0".as_ptr()) as *const u8), ((b"ucfg_scan_set_custom_scan_chan_list\0".as_ptr()) as *const u8), pdev, chan_list);
        return (((29 as i32)) as u32);
    }
    pdev_id = wlan_objmgr_pdev_get_pdev_id(pdev);
    scan_obj = wlan_pdev_get_scan_obj(pdev);
    qdf_mem_copy((((((&raw mut ((*((((&raw mut (*(scan_obj)).pdev_info)) as *mut pdev_scan_info)).wrapping_offset((pdev_id) as isize))).custom_chan_list)) as *mut chan_list)) as *mut core::ffi::c_void), ((chan_list) as *const core::ffi::c_void), (((1228u64)) as u32));
    return (0 as u32);
}

// source line 430
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scm_scan_free_scan_request_mem(mut req: *mut scan_start_request) -> u32 {
    return scm_scan_free_scan_request_mem(req);
}

// source line 435
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scan_psoc_set_enable(mut psoc: *mut wlan_objmgr_psoc, mut reason: u32) -> u32 {
    return wlan_scan_psoc_set_enable(psoc, reason);
}

// source line 441
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scan_psoc_set_disable(mut psoc: *mut wlan_objmgr_psoc, mut reason: u32) -> u32 {
    return wlan_scan_psoc_set_disable(psoc, reason);
}

// source line 448
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scan_vdev_set_enable(mut vdev: *mut wlan_objmgr_vdev, mut reason: u32) -> u32 {
    let mut scan_vdev_obj: *mut scan_vdev_obj = wlan_get_vdev_scan_obj(vdev);
    if (!(!(scan_vdev_obj).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null scan_vdev_obj\0".as_ptr()) as *const u8), ((b"ucfg_scan_vdev_set_enable\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    { let __lp = ((&raw mut (*(scan_vdev_obj)).scan_disabled)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!(reason)))); *__lp = __nv; __nv };
    __qdf_trace_noop((((21 as i32)) as u32), ((b"Vdev scan_disabled %x\0".as_ptr()) as *const u8), (*(scan_vdev_obj)).scan_disabled);
    return (0 as u32);
}

// source line 466
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scan_vdev_set_disable(mut vdev: *mut wlan_objmgr_vdev, mut reason: u32) -> u32 {
    let mut scan_vdev_obj: *mut scan_vdev_obj = wlan_get_vdev_scan_obj(vdev);
    if (!(!(scan_vdev_obj).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null scan_vdev_obj\0".as_ptr()) as *const u8), ((b"ucfg_scan_vdev_set_disable\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    { let __lp = ((&raw mut (*(scan_vdev_obj)).scan_disabled)) as *mut u32; let __old = *__lp; let __nv = (__old | (reason)); *__lp = __nv; __nv };
    __qdf_trace_noop((((21 as i32)) as u32), ((b"Vdev scan_disabled %x\0".as_ptr()) as *const u8), (*(scan_vdev_obj)).scan_disabled);
    return (0 as u32);
}

// source line 485
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scan_set_miracast(mut psoc: *mut wlan_objmgr_psoc, mut enable: bool) -> u32 {
    let mut scan_obj: *mut wlan_scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"ucfg_scan_set_miracast\0".as_ptr()) as *const u8), (((490 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get scan object\0".as_ptr()) as *const u8), ((b"ucfg_scan_set_miracast\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    (*(scan_obj)).miracast_enabled = enable;
    __qdf_trace_noop((((21 as i32)) as u32), ((b"set miracast_enable to %d\0".as_ptr()) as *const u8), (((*(scan_obj)).miracast_enabled) as i32));
    return (0 as u32);
}

// source line 502
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scan_set_wide_band_scan(mut pdev: *mut wlan_objmgr_pdev, mut enable: bool) -> u32 {
    let mut pdev_id: u8 = 0 as u8;
    let mut scan_obj: *mut wlan_scan_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_scan_obj);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: null vdev\0".as_ptr()) as *const u8), ((b"ucfg_scan_set_wide_band_scan\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    pdev_id = wlan_objmgr_pdev_get_pdev_id(pdev);
    scan_obj = wlan_pdev_get_scan_obj(pdev);
    if (!(!(scan_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((21 as i32)) as u32), ((b"set wide_band_scan to %d\0".as_ptr()) as *const u8), ((enable) as i32));
    ((*((((&raw mut (*(scan_obj)).pdev_info)) as *mut pdev_scan_info)).wrapping_offset((pdev_id) as isize))).wide_band_scan = enable;
    return (0 as u32);
}

// source line 522
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scan_get_wide_band_scan(mut pdev: *mut wlan_objmgr_pdev) -> bool {
    let mut pdev_id: u8 = 0 as u8;
    let mut scan_obj: *mut wlan_scan_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_scan_obj);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: null vdev\0".as_ptr()) as *const u8), ((b"ucfg_scan_get_wide_band_scan\0".as_ptr()) as *const u8));
        return ((29 as i32)) != 0;
    }
    pdev_id = wlan_objmgr_pdev_get_pdev_id(pdev);
    scan_obj = wlan_pdev_get_scan_obj(pdev);
    if (!(!(scan_obj).is_null())) {
        return ((16 as i32)) != 0;
    }
    return ((*((((&raw mut (*(scan_obj)).pdev_info)) as *mut pdev_scan_info)).wrapping_offset((pdev_id) as isize))).wide_band_scan;
}

// source line 571
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scan_cancel_sync(mut req: *mut scan_cancel_request) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut cancel_vdev: bool = ((0 as i32)) != 0;
    let mut cancel_pdev: bool = ((0 as i32)) != 0;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut max_wait_iterations: u32 = (((600 as i32)) as u32);
    if (((!(!(req).is_null()))) || ((!(!((*(req)).vdev).is_null())))) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: req or vdev within req is NULL\0".as_ptr()) as *const u8), ((b"ucfg_scan_cancel_sync\0".as_ptr()) as *const u8));
        if !(req).is_null() {
            __qdf_mem_free(((req) as *mut core::ffi::c_void));
        }
        return (((29 as i32)) as u32);
    }
    if ((((*(req)).cancel_req).req_type) == ((((3 as i32)) as u32))) {
        cancel_pdev = ((1 as i32)) != 0;
    } else {
        if ((((((*(req)).cancel_req).req_type) == ((((2 as i32)) as u32)))) || (((((*(req)).cancel_req).req_type) == ((((4 as i32)) as u32))))) {
            cancel_vdev = ((1 as i32)) != 0;
        }
    }
    vdev = (*(req)).vdev;
    status = wlan_scan_cancel(req);
    if (((0 as u32)) != (status)) {
        return status;
    }
    if cancel_pdev {
        pdev = wlan_vdev_get_pdev(vdev);
        '__kf_loop_1: while ((((wlan_get_pdev_status(pdev)) != ((0 as u32)))) && ((max_wait_iterations) != 0)) {
            __qdf_trace_noop((((21 as i32)) as u32), ((b"wait for all pdev scan to get complete\0".as_ptr()) as *const u8));
            qdf_sleep((((50 as i32)) as u32));
            { let __old = max_wait_iterations; let __nv = (__old).wrapping_sub(1); max_wait_iterations = __nv; __old };
        }
    } else {
        if cancel_vdev {
            '__kf_loop_2: while ((((wlan_get_vdev_status(vdev)) != ((0 as u32)))) && ((max_wait_iterations) != 0)) {
                __qdf_trace_noop((((21 as i32)) as u32), ((b"wait for all vdev scan to get complete\0".as_ptr()) as *const u8));
                qdf_sleep((((50 as i32)) as u32));
                { let __old = max_wait_iterations; let __nv = (__old).wrapping_sub(1); max_wait_iterations = __nv; __old };
            }
        }
    }
    if (!((max_wait_iterations) != 0)) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to wait for scans to get complete\0".as_ptr()) as *const u8), ((b"ucfg_scan_cancel_sync\0".as_ptr()) as *const u8));
        return (((15 as i32)) as u32);
    }
    return status;
}

// source line 623
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_get_scan_requester_name(mut psoc: *mut wlan_objmgr_psoc, mut requester: u16) -> *mut u8 {
    let mut idx: i32 = ((((requester) as i32)) & ((8191 as i32)));
    let mut scan: *mut wlan_scan_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_scan_obj);
    let mut requesters: *mut scan_requester_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_requester_info);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"ucfg_get_scan_requester_name\0".as_ptr()) as *const u8));
        return ((b"null\0".as_ptr()) as *mut u8);
    }
    scan = wlan_psoc_get_scan_obj_fl(psoc, ((b"ucfg_get_scan_requester_name\0".as_ptr()) as *const u8), (((634 as i32)) as u32));
    if (!(!(scan).is_null())) {
        return ((b"null\0".as_ptr()) as *mut u8);
    }
    requesters = (((&raw mut (*(scan)).requesters)) as *mut scan_requester_info);
    if ((((idx) < ((200 as i32)))) && (((((((*(requesters).wrapping_offset((idx) as isize))).requester) as i32)) == (((requester) as i32))))) {
        return (((&raw mut ((*(requesters).wrapping_offset((idx) as isize))).module)) as *mut u8);
    }
    return ((b"unknown\0".as_ptr()) as *mut u8);
}

// source line 649
unsafe extern "C" fn scm_add_scan_event_handler(mut pdev_ev_handler: *mut pdev_scan_ev_handler, mut event_cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut scan_event, *mut core::ffi::c_void)>, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut cb_handler: *mut cb_handler = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cb_handler);
    let mut handler_cnt: u32 = (*(pdev_ev_handler)).handler_cnt;
    cb_handler = (((((((&raw mut (*(pdev_ev_handler)).cb_handlers)) as *mut cb_handler)).wrapping_offset((handler_cnt) as isize))) as *mut cb_handler);
    (*(cb_handler)).func = event_cb;
    (*(cb_handler)).arg = arg;
    { let __lp = ((&raw mut (*(pdev_ev_handler)).handler_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return (0 as u32);
}

// source line 665
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scan_register_event_handler(mut pdev: *mut wlan_objmgr_pdev, mut event_cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut scan_event, *mut core::ffi::c_void)>, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut idx: u32 = 0 as u32;
    let mut scan: *mut wlan_scan_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_scan_obj);
    let mut pdev_ev_handler: *mut pdev_scan_ev_handler = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_scan_ev_handler);
    let mut cb_handler: *mut cb_handler = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cb_handler);
    if (((!(!(pdev).is_null()))) || ((!((event_cb).is_some())))) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev: %pK, event_cb: %pK\0".as_ptr()) as *const u8), ((b"ucfg_scan_register_event_handler\0".as_ptr()) as *const u8), pdev, event_cb);
        return (((29 as i32)) as u32);
    }
    __qdf_trace_noop((((21 as i32)) as u32), ((b"pdev: %pK, event_cb: %pK, arg: %pK\n\0".as_ptr()) as *const u8), pdev, event_cb, arg);
    scan = wlan_pdev_get_scan_obj(pdev);
    pdev_ev_handler = wlan_pdev_get_pdev_scan_ev_handlers(pdev);
    if (!(!(pdev_ev_handler).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null pdev_ev_handler\0".as_ptr()) as *const u8), ((b"ucfg_scan_register_event_handler\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    cb_handler = (((((((&raw mut (*(pdev_ev_handler)).cb_handlers)) as *mut cb_handler)).wrapping_offset(((0 as i32)) as isize))) as *mut cb_handler);
    qdf_spin_lock_bh((((&raw mut (*(scan)).lock)) as *mut qdf_spinlock), ((b"ucfg_scan_register_event_handler\0".as_ptr()) as *const u8));
    {
        idx = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; { let __old = cb_handler; let __nv = (__old).wrapping_offset(1); cb_handler = __nv; __old } }; }
            if !(((idx) < ((((100 as i32)) as u32)))) { break '__kf_loop_1; }
            if ((((((match ((*(cb_handler)).func) { Some(__f) => __f as usize, None => 0usize }) as u64)) == (((match (event_cb) { Some(__f) => __f as usize, None => 0usize }) as u64)))) && ((((*(cb_handler)).arg) == (arg)))) {
                qdf_spin_unlock_bh((((&raw mut (*(scan)).lock)) as *mut qdf_spinlock));
                __qdf_trace_noop((((21 as i32)) as u32), ((b"func: %pK, arg: %pK already exists\0".as_ptr()) as *const u8), event_cb, arg);
                return (0 as u32);
            }
        }
    }
    {
        if (!((((*(pdev_ev_handler)).handler_cnt) < ((((100 as i32)) as u32))))) {
        }
    }
    if (((*(pdev_ev_handler)).handler_cnt) >= ((((100 as i32)) as u32))) {
        qdf_spin_unlock_bh((((&raw mut (*(scan)).lock)) as *mut qdf_spinlock));
        qdf_trace_msg((((21 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: No more registrations possible\0".as_ptr()) as *const u8), ((b"ucfg_scan_register_event_handler\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    scm_add_scan_event_handler(pdev_ev_handler, event_cb, arg);
    qdf_spin_unlock_bh((((&raw mut (*(scan)).lock)) as *mut qdf_spinlock));
    __qdf_trace_noop((((21 as i32)) as u32), ((b"event_cb: 0x%pK, arg: 0x%pK\0".as_ptr()) as *const u8), event_cb, arg);
    return (0 as u32);
}

// source line 720
unsafe extern "C" fn wlan_scan_global_init(mut psoc: *mut wlan_objmgr_psoc, mut scan_obj: *mut wlan_scan_obj) -> u32 {
    (*(scan_obj)).scan_disabled = (0 as u32);
    (*(scan_obj)).drop_bcn_on_chan_mismatch = (*(cfg_psoc_get_values(psoc))).__CFG_DROP_BCN_ON_CHANNEL_MISMATCH_internal;
    (*(scan_obj)).drop_bcn_on_invalid_freq = (*(cfg_psoc_get_values(psoc))).__CFG_DROP_BCN_ON_INVALID_FREQ_internal;
    (*(scan_obj)).disable_timeout = ((0 as i32)) != 0;
    (*(scan_obj)).obss_scan_offload = ((0 as i32)) != 0;
    ((*(scan_obj)).scan_def).active_dwell = (*(cfg_psoc_get_values(psoc))).__CFG_ACTIVE_MAX_CHANNEL_TIME_internal;
    ((*(scan_obj)).scan_def).allow_dfs_chan_in_first_scan = (!((*(cfg_psoc_get_values(psoc))).__CFG_INITIAL_NO_DFS_SCAN_internal));
    ((*(scan_obj)).scan_def).allow_dfs_chan_in_scan = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_DFS_SCAN_internal;
    ((*(scan_obj)).scan_def).skip_dfs_chan_in_p2p_search = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_SKIP_DFS_IN_P2P_SEARCH_internal;
    ((*(scan_obj)).scan_def).use_wake_lock_in_user_scan = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_WAKE_LOCK_IN_SCAN_internal;
    ((*(scan_obj)).scan_def).active_dwell_2g = (*(cfg_psoc_get_values(psoc))).__CFG_ACTIVE_MAX_2G_CHANNEL_TIME_internal;
    ((*(scan_obj)).scan_def).min_dwell_time_6g = (*(cfg_psoc_get_values(psoc))).__CFG_MIN_6G_CHANNEL_TIME_internal;
    ((*(scan_obj)).scan_def).active_dwell_6g = (*(cfg_psoc_get_values(psoc))).__CFG_ACTIVE_MAX_6G_CHANNEL_TIME_internal;
    ((*(scan_obj)).scan_def).passive_dwell_6g = (*(cfg_psoc_get_values(psoc))).__CFG_PASSIVE_MAX_6G_CHANNEL_TIME_internal;
    ((*(scan_obj)).scan_def).active_dwell_time_6g_conc = (*(cfg_psoc_get_values(psoc))).__CFG_ACTIVE_MAX_6G_CHANNEL_TIME_CONC_internal;
    ((*(scan_obj)).scan_def).passive_dwell_time_6g_conc = (*(cfg_psoc_get_values(psoc))).__CFG_PASSIVE_MAX_6G_CHANNEL_TIME_CONC_internal;
    ((*(scan_obj)).scan_def).passive_dwell = (*(cfg_psoc_get_values(psoc))).__CFG_PASSIVE_MAX_CHANNEL_TIME_internal;
    ((*(scan_obj)).scan_def).max_rest_time = (0 as u32);
    ((*(scan_obj)).scan_def).sta_miracast_mcc_rest_time = (((400 as i32)) as u32);
    ((*(scan_obj)).scan_def).min_rest_time = (0 as u32);
    ((*(scan_obj)).scan_def).conc_active_dwell = (*(cfg_psoc_get_values(psoc))).__CFG_ACTIVE_MAX_CHANNEL_TIME_CONC_internal;
    ((*(scan_obj)).scan_def).conc_passive_dwell = (*(cfg_psoc_get_values(psoc))).__CFG_PASSIVE_MAX_CHANNEL_TIME_CONC_internal;
    ((*(scan_obj)).scan_def).conc_max_rest_time = (*(cfg_psoc_get_values(psoc))).__CFG_MAX_REST_TIME_CONC_internal;
    ((*(scan_obj)).scan_def).conc_min_rest_time = (*(cfg_psoc_get_values(psoc))).__CFG_MIN_REST_TIME_CONC_internal;
    ((*(scan_obj)).scan_def).conc_idle_time = (*(cfg_psoc_get_values(psoc))).__CFG_IDLE_TIME_CONC_internal;
    ((*(scan_obj)).scan_def).conc_chlist_trim = (*(cfg_psoc_get_values(psoc))).__CFG_CHAN_LIST_TRIM_CONC_internal;
    ((*(scan_obj)).scan_def).repeat_probe_time = (*(cfg_psoc_get_values(psoc))).__CFG_SCAN_PROBE_REPEAT_TIME_internal;
    ((*(scan_obj)).scan_def).probe_spacing_time = (0 as u32);
    ((*(scan_obj)).scan_def).probe_delay = (0 as u32);
    ((*(scan_obj)).scan_def).burst_duration = (0 as u32);
    ((*(scan_obj)).scan_def).max_scan_time = (((30000 as i32)) as u32);
    ((*(scan_obj)).scan_def).num_probes = (*(cfg_psoc_get_values(psoc))).__CFG_SCAN_NUM_PROBES_internal;
    ((*(scan_obj)).scan_def).scan_cache_aging_time = (((((*(cfg_psoc_get_values(psoc))).__CFG_SCAN_AGING_TIME_internal).wrapping_mul((((1000 as i32)) as u32)))) as u64);
    ((*(scan_obj)).scan_def).max_bss_per_pdev = (((100 as i32)) as u16);
    ((*(scan_obj)).scan_def).scan_priority = (((1 as i32)) as u32);
    ((*(scan_obj)).scan_def).idle_time = (0 as u32);
    ((*(scan_obj)).scan_def).adaptive_dwell_time_mode = (*(cfg_psoc_get_values(psoc))).__CFG_ADAPTIVE_SCAN_DWELL_MODE_internal;
    ((*(scan_obj)).scan_def).adaptive_dwell_time_mode_nc = (*(cfg_psoc_get_values(psoc))).__CFG_ADAPTIVE_SCAN_DWELL_MODE_NC_internal;
    ((*(scan_obj)).scan_def).honour_nl_scan_policy_flags = (*(cfg_psoc_get_values(psoc))).__CFG_HONOUR_NL_SCAN_POLICY_FLAGS_internal;
    ((*(scan_obj)).scan_def).enable_mac_spoofing = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_MAC_ADDR_SPOOFING_internal;
    ((*(scan_obj)).scan_def).extscan_adaptive_dwell_mode = (*(cfg_psoc_get_values(psoc))).__CFG_ADAPTIVE_EXTSCAN_DWELL_MODE_internal;
    ((*(scan_obj)).scan_def).sta_scan_burst_duration = (((*(cfg_psoc_get_values(psoc))).__CFG_STA_SCAN_BURST_DURATION_internal) as u8);
    ((*(scan_obj)).scan_def).p2p_scan_burst_duration = (((*(cfg_psoc_get_values(psoc))).__CFG_P2P_SCAN_BURST_DURATION_internal) as u8);
    ((*(scan_obj)).scan_def).go_scan_burst_duration = (((*(cfg_psoc_get_values(psoc))).__CFG_GO_SCAN_BURST_DURATION_internal) as u8);
    ((*(scan_obj)).scan_def).ap_scan_burst_duration = (((*(cfg_psoc_get_values(psoc))).__CFG_AP_SCAN_BURST_DURATION_internal) as u8);
    scan_default_params::__bf_set_scan_f_passive((((&raw mut (*(scan_obj)).scan_def)) as *mut scan_default_params), (((1 as i32)) as u32));
    scan_default_params::__bf_set_scan_f_ofdm_rates((((&raw mut (*(scan_obj)).scan_def)) as *mut scan_default_params), (((1 as i32)) as u32));
    scan_default_params::__bf_set_scan_f_2ghz((((&raw mut (*(scan_obj)).scan_def)) as *mut scan_default_params), (((1 as i32)) as u32));
    scan_default_params::__bf_set_scan_f_5ghz((((&raw mut (*(scan_obj)).scan_def)) as *mut scan_default_params), (((1 as i32)) as u32));
    scan_default_params::__bf_set_scan_f_chan_stat_evnt((((&raw mut (*(scan_obj)).scan_def)) as *mut scan_default_params), (((*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_SNR_MONITORING_internal) as u32));
    scan_default_params::__bf_set_scan_ev_started((((&raw mut (*(scan_obj)).scan_def)) as *mut scan_default_params), (((1 as i32)) as u32));
    scan_default_params::__bf_set_scan_ev_completed((((&raw mut (*(scan_obj)).scan_def)) as *mut scan_default_params), (((1 as i32)) as u32));
    scan_default_params::__bf_set_scan_ev_bss_chan((((&raw mut (*(scan_obj)).scan_def)) as *mut scan_default_params), (((1 as i32)) as u32));
    scan_default_params::__bf_set_scan_ev_foreign_chan((((&raw mut (*(scan_obj)).scan_def)) as *mut scan_default_params), (((1 as i32)) as u32));
    scan_default_params::__bf_set_scan_ev_foreign_chn_exit((((&raw mut (*(scan_obj)).scan_def)) as *mut scan_default_params), (((1 as i32)) as u32));
    scan_default_params::__bf_set_scan_ev_dequeued((((&raw mut (*(scan_obj)).scan_def)) as *mut scan_default_params), (((1 as i32)) as u32));
    scan_default_params::__bf_set_scan_ev_preempted((((&raw mut (*(scan_obj)).scan_def)) as *mut scan_default_params), (((1 as i32)) as u32));
    scan_default_params::__bf_set_scan_ev_start_failed((((&raw mut (*(scan_obj)).scan_def)) as *mut scan_default_params), (((1 as i32)) as u32));
    scan_default_params::__bf_set_scan_ev_restarted((((&raw mut (*(scan_obj)).scan_def)) as *mut scan_default_params), (((1 as i32)) as u32));
    ((*(scan_obj)).scan_def).enable_connected_scan = (*(cfg_psoc_get_values(psoc))).__CFG_ENABLE_CONNECTED_SCAN_internal;
    ((*(scan_obj)).scan_def).scan_mode_6g = (*(cfg_psoc_get_values(psoc))).__CFG_6GHZ_SCAN_MODE_internal;
    ((*(scan_obj)).scan_def).duty_cycle_6ghz = (((*(cfg_psoc_get_values(psoc))).__CFG_6GHZ_SCAN_MODE_DUTY_CYCLE_internal) as u8);
    (*(scan_obj)).allow_bss_with_incomplete_ie = (*(cfg_psoc_get_values(psoc))).__CFG_SCAN_ALLOW_BSS_WITH_CORRUPTED_IE_internal;
    ((*(scan_obj)).scan_def).skip_6g_and_indoor_freq = (*(cfg_psoc_get_values(psoc))).__CFG_SKIP_6GHZ_AND_INDOOR_FREQ_SCAN_internal;
    ((*(scan_obj)).scan_def).last_scan_ageout_time = (*(cfg_psoc_get_values(psoc))).__CFG_LAST_SCAN_AGEOUT_TIME_internal;
    (*(scan_obj)).aux_mac_support = ((0 as i32)) != 0;
    ((*(scan_obj)).scan_def).scan_cache_report_max_time_in_sec = (((*(cfg_psoc_get_values(psoc))).__CFG_SCAN_CACHE_REPORT_MAX_TIME_IN_SEC_internal) as u64);
    qdf_atomic_init((((&raw mut (*(scan_obj)).scan_ids)) as *mut atomic_t));
    wlan_extscan_global_init(psoc, scan_obj);
    return wlan_pno_global_init(psoc, scan_obj);
}

// source line 846
unsafe extern "C" fn wlan_scan_global_deinit(mut psoc: *mut wlan_objmgr_psoc) {
    let mut scan_obj: *mut wlan_scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"wlan_scan_global_deinit\0".as_ptr()) as *const u8), (((850 as i32)) as u32));
    wlan_pno_global_deinit(scan_obj);
    wlan_extscan_global_deinit();
}

// source line 856
unsafe extern "C" fn scm_remove_scan_event_handler(mut pdev_ev_handler: *mut pdev_scan_ev_handler, mut entry: *mut cb_handler) -> u32 {
    let mut last_entry: *mut cb_handler = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cb_handler);
    let mut handler_cnt: u32 = (*(pdev_ev_handler)).handler_cnt;
    last_entry = (((((((&raw mut (*(pdev_ev_handler)).cb_handlers)) as *mut cb_handler)).wrapping_offset((((handler_cnt).wrapping_sub((((1 as i32)) as u32)))) as isize))) as *mut cb_handler);
    (*(entry)).func = (*(last_entry)).func;
    (*(entry)).arg = (*(last_entry)).arg;
    (*(last_entry)).func = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut scan_event, *mut core::ffi::c_void)>::None);
    (*(last_entry)).arg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    { let __lp = ((&raw mut (*(pdev_ev_handler)).handler_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    return (0 as u32);
}

// source line 878
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scan_unregister_event_handler(mut pdev: *mut wlan_objmgr_pdev, mut event_cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut scan_event, *mut core::ffi::c_void)>, mut arg: *mut core::ffi::c_void) {
    let mut found: u8 = (0 as u8);
    let mut idx: u32 = 0 as u32;
    let mut handler_cnt: u32 = 0 as u32;
    let mut scan: *mut wlan_scan_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_scan_obj);
    let mut cb_handler: *mut cb_handler = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cb_handler);
    let mut pdev_ev_handler: *mut pdev_scan_ev_handler = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_scan_ev_handler);
    __qdf_trace_noop((((21 as i32)) as u32), ((b"pdev: %pK, event_cb: 0x%pK, arg: 0x%pK\0".as_ptr()) as *const u8), pdev, event_cb, arg);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null pdev\0".as_ptr()) as *const u8), ((b"ucfg_scan_unregister_event_handler\0".as_ptr()) as *const u8));
        return;
    }
    scan = wlan_pdev_get_scan_obj(pdev);
    if (!(!(scan).is_null())) {
        return;
    }
    pdev_ev_handler = wlan_pdev_get_pdev_scan_ev_handlers(pdev);
    if (!(!(pdev_ev_handler).is_null())) {
        return;
    }
    cb_handler = (((((((&raw mut (*(pdev_ev_handler)).cb_handlers)) as *mut cb_handler)).wrapping_offset(((0 as i32)) as isize))) as *mut cb_handler);
    qdf_spin_lock_bh((((&raw mut (*(scan)).lock)) as *mut qdf_spinlock), ((b"ucfg_scan_unregister_event_handler\0".as_ptr()) as *const u8));
    handler_cnt = (*(pdev_ev_handler)).handler_cnt;
    if (!((handler_cnt) != 0)) {
        qdf_spin_unlock_bh((((&raw mut (*(scan)).lock)) as *mut qdf_spinlock));
        qdf_trace_msg((((21 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: No event handlers registered\0".as_ptr()) as *const u8), ((b"ucfg_scan_unregister_event_handler\0".as_ptr()) as *const u8));
        return;
    }
    {
        idx = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; { let __old = cb_handler; let __nv = (__old).wrapping_offset(1); cb_handler = __nv; __old } }; }
            if !(((idx) < ((((100 as i32)) as u32)))) { break '__kf_loop_1; }
            if ((((((match ((*(cb_handler)).func) { Some(__f) => __f as usize, None => 0usize }) as u64)) == (((match (event_cb) { Some(__f) => __f as usize, None => 0usize }) as u64)))) && ((((*(cb_handler)).arg) == (arg)))) {
                found = (((1 as i32)) as u8);
                scm_remove_scan_event_handler(pdev_ev_handler, cb_handler);
                { let __old = handler_cnt; let __nv = (__old).wrapping_sub(1); handler_cnt = __nv; __old };
                break '__kf_loop_1;
            }
        }
    }
    qdf_spin_unlock_bh((((&raw mut (*(scan)).lock)) as *mut qdf_spinlock));
    __qdf_trace_noop((((21 as i32)) as u32), ((b"event handler %s, remaining handlers: %d\0".as_ptr()) as *const u8), (if (((found) as i32)) != 0 { ((b"removed\0".as_ptr()) as *mut u8) } else { ((b"not found\0".as_ptr()) as *mut u8) }), handler_cnt);
}

// source line 933
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scan_init_ssid_params(mut req: *mut scan_start_request, mut num_ssid: u32, mut ssid_list: *mut wlan_ssid) -> u32 {
    let mut max_ssid: u32 = (((16 as u64)) as u32);
    if (!(!(req).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null request\0".as_ptr()) as *const u8), ((b"ucfg_scan_init_ssid_params\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!((num_ssid) != 0)) {
        ((*(req)).scan_req).num_ssids = (0 as u32);
        qdf_mem_zero((((((((((&raw mut ((*(req)).scan_req).ssid)) as *mut wlan_ssid)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_ssid)) as *mut core::ffi::c_void), (((528u64)) as u32));
        return (0 as u32);
    }
    if (!(!(ssid_list).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null ssid_list while num_ssid: %d\0".as_ptr()) as *const u8), ((b"ucfg_scan_init_ssid_params\0".as_ptr()) as *const u8), num_ssid);
        return (((29 as i32)) as u32);
    }
    if ((num_ssid) > (max_ssid)) {
        qdf_trace_msg((((21 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: overflow: received %d, max supported : %d\0".as_ptr()) as *const u8), ((b"ucfg_scan_init_ssid_params\0".as_ptr()) as *const u8), num_ssid, max_ssid);
        return (((18 as i32)) as u32);
    }
    if ((max_ssid) > (num_ssid)) {
        max_ssid = num_ssid;
    }
    ((*(req)).scan_req).num_ssids = max_ssid;
    qdf_mem_copy((((((((((&raw mut ((*(req)).scan_req).ssid)) as *mut wlan_ssid)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_ssid)) as *mut core::ffi::c_void), ((ssid_list) as *const core::ffi::c_void), ((((((((*(req)).scan_req).num_ssids) as u64)).wrapping_mul((33u64)))) as u32));
    return (0 as u32);
}

// source line 972
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scan_init_bssid_params(mut req: *mut scan_start_request, mut num_bssid: u32, mut bssid_list: *mut qdf_mac_addr) -> u32 {
    let mut max_bssid: u32 = (((4 as u64)) as u32);
    if (!(!(req).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null request\0".as_ptr()) as *const u8), ((b"ucfg_scan_init_bssid_params\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    if (!((num_bssid) != 0)) {
        ((*(req)).scan_req).num_bssid = (0 as u32);
        qdf_mem_zero((((((((((&raw mut ((*(req)).scan_req).bssid_list)) as *mut qdf_mac_addr)).wrapping_offset(((0 as i32)) as isize))) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), (((24u64)) as u32));
        return (0 as u32);
    }
    if (!(!(bssid_list).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null bssid_list while num_bssid: %d\0".as_ptr()) as *const u8), ((b"ucfg_scan_init_bssid_params\0".as_ptr()) as *const u8), num_bssid);
        return (((29 as i32)) as u32);
    }
    if ((num_bssid) > (max_bssid)) {
        qdf_trace_msg((((21 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: overflow: received %d, max supported : %d\0".as_ptr()) as *const u8), ((b"ucfg_scan_init_bssid_params\0".as_ptr()) as *const u8), num_bssid, max_bssid);
        return (((18 as i32)) as u32);
    }
    if ((max_bssid) > (num_bssid)) {
        max_bssid = num_bssid;
    }
    ((*(req)).scan_req).num_bssid = max_bssid;
    qdf_mem_copy((((((((((&raw mut ((*(req)).scan_req).bssid_list)) as *mut qdf_mac_addr)).wrapping_offset(((0 as i32)) as isize))) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), ((bssid_list) as *const core::ffi::c_void), ((((((((*(req)).scan_req).num_bssid) as u64)).wrapping_mul((6u64)))) as u32));
    return (0 as u32);
}

// source line 1023
unsafe extern "C" fn is_chan_enabled_for_scan(mut pdev: *mut wlan_objmgr_pdev, mut reg_chan: *mut regulatory_channel, mut low_2g: u32, mut high_2g: u32, mut low_5g: u32, mut high_5g: u32) -> bool {
    if wlan_reg_is_disable_for_pwrmode(pdev, (*(reg_chan)).center_freq, ((-1i128) as i32)) {
        return ((0 as i32)) != 0;
    }
    if (*(reg_chan)).nol_chan {
        return ((0 as i32)) != 0;
    }
    if ((((util_scan_scm_freq_to_band((((*(reg_chan)).center_freq) as u16))) == ((((1 as i32)) as u32)))) && ((((((*(reg_chan)).center_freq) < (low_2g))) || ((((*(reg_chan)).center_freq) > (high_2g)))))) {
        return ((0 as i32)) != 0;
    } else {
        if ((((util_scan_scm_freq_to_band((((*(reg_chan)).center_freq) as u16))) == ((((2 as i32)) as u32)))) && ((((((*(reg_chan)).center_freq) < (low_5g))) || ((((*(reg_chan)).center_freq) > (high_5g)))))) {
            return ((0 as i32)) != 0;
        }
    }
    return ((1 as i32)) != 0;
}

// source line 1052
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scan_init_chanlist_params(mut req: *mut scan_start_request, mut num_chans: u32, mut chan_list: *mut u32, mut phymode: *mut u32) -> u32 {
    let mut idx: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut reg_chan_list: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut low_2g: u32 = 0 as u32;
    let mut high_2g: u32 = 0 as u32;
    let mut low_5g: u32 = 0 as u32;
    let mut high_5g: u32 = 0 as u32;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut scan_freqs: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut max_chans: u32 = 0 as u32;
    '__lbl_end: {
        reg_chan_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
        pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
        scan_freqs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        max_chans = (((102 as u64)) as u32);
        if (!(!(req).is_null())) {
            qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null request\0".as_ptr()) as *const u8), ((b"ucfg_scan_init_chanlist_params\0".as_ptr()) as *const u8));
            return (((29 as i32)) as u32);
        }
        if !((*(req)).vdev).is_null() {
            pdev = wlan_vdev_get_pdev((*(req)).vdev);
        }
        if ((!(pdev).is_null()) && ((!((num_chans) != 0)))) {
            reg_chan_list = ((qdf_mem_malloc_atomic_fl((3672 as u64), ((b"ucfg_scan_init_chanlist_params\0".as_ptr()) as *const u8), (((1081 as i32)) as u32))) as *mut regulatory_channel);
            if (!(!(reg_chan_list).is_null())) {
                status = (((2 as i32)) as u32);
                break '__lbl_end;
            }
            scan_freqs = ((qdf_mem_malloc_atomic_fl((((4u64)).wrapping_mul(((max_chans) as u64))), ((b"ucfg_scan_init_chanlist_params\0".as_ptr()) as *const u8), (((1087 as i32)) as u32))) as *mut u32);
            if (!(!(scan_freqs).is_null())) {
                status = (((2 as i32)) as u32);
                break '__lbl_end;
            }
            status = wlan_reg_get_current_chan_list(pdev, reg_chan_list);
            if (((0 as u32)) != (status)) {
                break '__lbl_end;
            }
            status = wlan_reg_get_freq_range(pdev, (((&raw mut (low_2g))) as *mut u32), (((&raw mut (high_2g))) as *mut u32), (((&raw mut (low_5g))) as *mut u32), (((&raw mut (high_5g))) as *mut u32));
            if (((0 as u32)) != (status)) {
                break '__lbl_end;
            }
            {
                { { let __v: u32 = (0 as u32); idx = __v; __v }; { let __v: u32 = (0 as u32); num_chans = __v; __v } };
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                    if !(((((idx) < ((((102 as i32)) as u32)))) && (((num_chans) < (max_chans))))) { break '__kf_loop_1; }
                    if (((((is_chan_enabled_for_scan(pdev, ((((reg_chan_list).wrapping_offset((idx) as isize))) as *mut regulatory_channel), low_2g, high_2g, low_5g, high_5g)) as i32)) != 0) && ((((((((scan_req_params::__bf_get_scan_f_2ghz((((&raw mut (*(req)).scan_req)) as *const scan_req_params))) as i32)) != 0) && ((((wlan_reg_is_24ghz_ch_freq(((*(reg_chan_list).wrapping_offset((idx) as isize))).center_freq)) as i32)) != 0))) || ((((((scan_req_params::__bf_get_scan_f_5ghz((((&raw mut (*(req)).scan_req)) as *const scan_req_params))) as i32)) != 0) && ((((((((wlan_reg_is_5ghz_ch_freq(((*(reg_chan_list).wrapping_offset((idx) as isize))).center_freq)) as i32)) != 0) || ((((wlan_reg_is_49ghz_freq(((*(reg_chan_list).wrapping_offset((idx) as isize))).center_freq)) as i32)) != 0))) || ((((wlan_reg_is_6ghz_chan_freq(((((*(reg_chan_list).wrapping_offset((idx) as isize))).center_freq) as u16))) as i32)) != 0)))))))) {
                        (*(scan_freqs).wrapping_offset(({ let __old = num_chans; let __nv = (__old).wrapping_add(1); num_chans = __nv; __old }) as isize)) = ((*(reg_chan_list).wrapping_offset((idx) as isize))).center_freq;
                    }
                }
            }
            chan_list = scan_freqs;
        }
        if (!((num_chans) != 0)) {
            qdf_mem_zero((((((&raw mut ((*(req)).scan_req).chan_list)) as *mut chan_list)) as *mut core::ffi::c_void), (((1228u64)) as u32));
            (((*(req)).scan_req).chan_list).num_chan = (0 as u8);
            status = (0 as u32);
            break '__lbl_end;
        }
        if (!(!(chan_list).is_null())) {
            qdf_trace_msg((((21 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: null chan_list while num_chans: %d\0".as_ptr()) as *const u8), ((b"ucfg_scan_init_chanlist_params\0".as_ptr()) as *const u8), num_chans);
            status = (((29 as i32)) as u32);
            break '__lbl_end;
        }
        if ((num_chans) > (max_chans)) {
            qdf_trace_msg((((21 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: overflow: received %d, max supported : %d\0".as_ptr()) as *const u8), ((b"ucfg_scan_init_chanlist_params\0".as_ptr()) as *const u8), num_chans, max_chans);
            status = (((18 as i32)) as u32);
            break '__lbl_end;
        }
        (((*(req)).scan_req).chan_list).num_chan = ((num_chans) as u8);
        {
            idx = (0 as u32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                if !(((idx) < (num_chans))) { break '__kf_loop_2; }
                ((*((((&raw mut (((*(req)).scan_req).chan_list).chan)) as *mut chan_info)).wrapping_offset((idx) as isize))).freq = (if (((*(chan_list).wrapping_offset((idx) as isize))) > ((((2407 as i32)) as u32))) { (*(chan_list).wrapping_offset((idx) as isize)) } else { wlan_reg_legacy_chan_to_freq(pdev, (((*(chan_list).wrapping_offset((idx) as isize))) as u8)) });
                if !(phymode).is_null() {
                    ((*((((&raw mut (((*(req)).scan_req).chan_list).chan)) as *mut chan_info)).wrapping_offset((idx) as isize))).phymode = (*(phymode).wrapping_offset((idx) as isize));
                } else {
                    if ((((*((((&raw mut (((*(req)).scan_req).chan_list).chan)) as *mut chan_info)).wrapping_offset((idx) as isize))).freq) <= ((((2512 as i32)) as u32))) {
                        ((*((((&raw mut (((*(req)).scan_req).chan_list).chan)) as *mut chan_info)).wrapping_offset((idx) as isize))).phymode = (((1 as i32)) as u32);
                    } else {
                        if ((((*((((&raw mut (((*(req)).scan_req).chan_list).chan)) as *mut chan_info)).wrapping_offset((idx) as isize))).freq) <= (wlan_reg_max_5ghz_chan_freq())) {
                            ((*((((&raw mut (((*(req)).scan_req).chan_list).chan)) as *mut chan_info)).wrapping_offset((idx) as isize))).phymode = (0 as u32);
                        } else {
                            ((*((((&raw mut (((*(req)).scan_req).chan_list).chan)) as *mut chan_info)).wrapping_offset((idx) as isize))).phymode = (((16 as i32)) as u32);
                        }
                    }
                }
            }
        }
    } // label: end
    if !(scan_freqs).is_null() {
        __qdf_mem_free(((scan_freqs) as *mut core::ffi::c_void));
    }
    if !(reg_chan_list).is_null() {
        __qdf_mem_free(((reg_chan_list) as *mut core::ffi::c_void));
    }
    return (0 as u32);
    0 as u32
}

// source line 1178
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scan_get_vdev_status(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    return wlan_get_vdev_status(vdev);
}

// source line 1184
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scan_get_pdev_status(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    return wlan_get_pdev_status(pdev);
}

// source line 1190
unsafe extern "C" fn scan_register_unregister_bcn_cb(mut psoc: *mut wlan_objmgr_psoc, mut enable: bool) {
    let mut status: u32 = 0 as u32;
    let mut cb_info: [mgmt_txrx_mgmt_frame_cb_info; 2] = core::mem::zeroed::<[mgmt_txrx_mgmt_frame_cb_info; 2]>();
    ((*((((&raw mut (cb_info))) as *mut mgmt_txrx_mgmt_frame_cb_info)).wrapping_offset(((0 as i32)) as isize))).frm_type = (5 as i32);
    ((*((((&raw mut (cb_info))) as *mut mgmt_txrx_mgmt_frame_cb_info)).wrapping_offset(((0 as i32)) as isize))).mgmt_rx_cb = Some(tgt_scan_bcn_probe_rx_callback);
    ((*((((&raw mut (cb_info))) as *mut mgmt_txrx_mgmt_frame_cb_info)).wrapping_offset(((1 as i32)) as isize))).frm_type = (6 as i32);
    ((*((((&raw mut (cb_info))) as *mut mgmt_txrx_mgmt_frame_cb_info)).wrapping_offset(((1 as i32)) as isize))).mgmt_rx_cb = Some(tgt_scan_bcn_probe_rx_callback);
    if enable {
        status = wlan_mgmt_txrx_register_rx_cb(psoc, (((3 as i32)) as u32), (((&raw mut (cb_info))) as *mut mgmt_txrx_mgmt_frame_cb_info), (((2 as i32)) as u8));
    } else {
        status = wlan_mgmt_txrx_deregister_rx_cb(psoc, (((3 as i32)) as u32), (((&raw mut (cb_info))) as *mut mgmt_txrx_mgmt_frame_cb_info), (((2 as i32)) as u8));
    }
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s the Handle with MGMT TXRX layer has failed\0".as_ptr()) as *const u8), ((b"scan_register_unregister_bcn_cb\0".as_ptr()) as *const u8), (if (((enable) as i32)) != 0 { ((b"Registering\0".as_ptr()) as *mut u8) } else { ((b"Deregistering\0".as_ptr()) as *mut u8) }));
    }
}

// source line 1212
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scan_update_user_config(mut psoc: *mut wlan_objmgr_psoc, mut scan_cfg: *mut scan_user_cfg) -> u32 {
    let mut scan_obj: *mut wlan_scan_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_scan_obj);
    let mut scan_def: *mut scan_default_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_default_params);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"ucfg_scan_update_user_config\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"ucfg_scan_update_user_config\0".as_ptr()) as *const u8), (((1222 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get scan object\0".as_ptr()) as *const u8), ((b"ucfg_scan_update_user_config\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    scan_def = (((&raw mut (*(scan_obj)).scan_def)) as *mut scan_default_params);
    (*(scan_obj)).ie_allowlist = (*(scan_cfg)).ie_allowlist;
    (*(scan_def)).sta_miracast_mcc_rest_time = (*(scan_cfg)).sta_miracast_mcc_rest_time;
    return (0 as u32);
}

// source line 1238
unsafe extern "C" fn scan_cancel_pdev_scan(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut req: *mut scan_cancel_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cancel_request);
    let mut status: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    req = ((qdf_mem_malloc_atomic_fl((32u64), ((b"scan_cancel_pdev_scan\0".as_ptr()) as *const u8), (((1244 as i32)) as u32))) as *mut scan_cancel_request);
    if (!(!(req).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate memory\0".as_ptr()) as *const u8), ((b"scan_cancel_pdev_scan\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    vdev = wlan_objmgr_pdev_get_first_vdev(pdev, (((12 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get vdev\0".as_ptr()) as *const u8), ((b"scan_cancel_pdev_scan\0".as_ptr()) as *const u8));
        __qdf_mem_free(((req) as *mut core::ffi::c_void));
        return (((4 as i32)) as u32);
    }
    (*(req)).vdev = vdev;
    ((*(req)).cancel_req).scan_id = (4294967295 as u32);
    ((*(req)).cancel_req).pdev_id = ((wlan_objmgr_pdev_get_pdev_id(pdev)) as u32);
    ((*(req)).cancel_req).vdev_id = (4294967295 as u32);
    ((*(req)).cancel_req).req_type = (((3 as i32)) as u32);
    status = ucfg_scan_cancel_sync(req);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Cancel scan request failed\0".as_ptr()) as *const u8), ((b"scan_cancel_pdev_scan\0".as_ptr()) as *const u8));
    }
    wlan_objmgr_vdev_release_ref(vdev, (((12 as i32)) as u32));
    return status;
}

// source line 1270
unsafe extern "C" fn ucfg_scan_suspend_handler(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut status: u32 = (0 as u32);
    let mut i: i32 = 0 as i32;
    wlan_scan_psoc_set_disable(psoc, (((1 as i32)) as u32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((1 as i32)))) { break '__kf_loop_1; }
            pdev = wlan_objmgr_get_pdev_by_id(psoc, ((i) as u8), (((12 as i32)) as u32));
            if (!(!(pdev).is_null())) {
                continue '__kf_loop_1;
            }
            if ((wlan_get_pdev_status(pdev)) != ((0 as u32))) {
                status = scan_cancel_pdev_scan(pdev);
            }
            scm_disable_obss_pdev_scan(psoc, pdev);
            wlan_objmgr_pdev_release_ref(pdev, (((12 as i32)) as u32));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to cancel scan for pdev_id %d\0".as_ptr()) as *const u8), ((b"ucfg_scan_suspend_handler\0".as_ptr()) as *const u8), i);
                return status;
            }
        }
    }
    return (0 as u32);
}

// source line 1296
unsafe extern "C" fn ucfg_scan_resume_handler(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    wlan_scan_psoc_set_enable(psoc, (((1 as i32)) as u32));
    return (0 as u32);
}

// source line 1303
#[inline(always)]
unsafe extern "C" fn scan_register_pmo_handler() {
    pmo_register_suspend_handler((((3 as i32)) as u32), Some(ucfg_scan_suspend_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    pmo_register_resume_handler((((3 as i32)) as u32), Some(ucfg_scan_resume_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 1312
#[inline(always)]
unsafe extern "C" fn scan_unregister_pmo_handler() {
    pmo_unregister_suspend_handler((((3 as i32)) as u32), Some(ucfg_scan_suspend_handler));
    pmo_unregister_resume_handler((((3 as i32)) as u32), Some(ucfg_scan_resume_handler));
}

// source line 1332
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scan_psoc_open(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut scan_obj: *mut wlan_scan_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_scan_obj);
    __qdf_trace_noop((((21 as i32)) as u32), ((b"psoc open: 0x%pK\0".as_ptr()) as *const u8), psoc);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"ucfg_scan_psoc_open\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"ucfg_scan_psoc_open\0".as_ptr()) as *const u8), (((1341 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get scan object\0".as_ptr()) as *const u8), ((b"ucfg_scan_psoc_open\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    wlan_scan_global_init(psoc, scan_obj);
    qdf_spinlock_create((((&raw mut (*(scan_obj)).lock)) as *mut qdf_spinlock), ((b"ucfg_scan_psoc_open\0".as_ptr()) as *const u8), (1348 as i32));
    scan_register_pmo_handler();
    scm_db_init(psoc);
    scm_channel_list_db_init(psoc);
    return (0 as u32);
}

// source line 1356
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scan_psoc_close(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut scan_obj: *mut wlan_scan_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_scan_obj);
    __qdf_trace_noop((((21 as i32)) as u32), ((b"psoc close: 0x%pK\0".as_ptr()) as *const u8), psoc);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"ucfg_scan_psoc_close\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    scm_db_deinit(psoc);
    scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"ucfg_scan_psoc_close\0".as_ptr()) as *const u8), (((1366 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get scan object\0".as_ptr()) as *const u8), ((b"ucfg_scan_psoc_close\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    scan_unregister_pmo_handler();
    qdf_spinlock_destroy((((&raw mut (*(scan_obj)).lock)) as *mut qdf_spinlock));
    wlan_scan_global_deinit(psoc);
    scm_channel_list_db_deinit(psoc);
    return (0 as u32);
}

// source line 1379
unsafe extern "C" fn scm_serialization_scan_rules_cb(mut comp_info: *mut wlan_serialization_rules_info, mut comp_id: u8) -> bool {
    match ((((comp_id) as i32)) as i128) {
        10 => '__kf_sw_1: {
            if ((*(comp_info)).scan_info).is_tdls_in_progress {
                __qdf_trace_noop((((21 as i32)) as u32), ((b"Cancel scan. Tdls in progress\0".as_ptr()) as *const u8));
                return ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            if ((*(comp_info)).scan_info).is_cac_in_progress {
                __qdf_trace_noop((((21 as i32)) as u32), ((b"Cancel scan. CAC in progress\0".as_ptr()) as *const u8));
                return ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            if ((*(comp_info)).scan_info).is_scan_for_connect {
                __qdf_trace_noop((((21 as i32)) as u32), ((b"Allow scan request from connect\0".as_ptr()) as *const u8));
                return ((1 as i32)) != 0;
            }
            if ((*(comp_info)).scan_info).is_mlme_op_in_progress {
                __qdf_trace_noop((((21 as i32)) as u32), ((b"Cancel scan. MLME operation in progress\0".as_ptr()) as *const u8));
                return ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __qdf_trace_noop((((21 as i32)) as u32), ((b"not handled comp_id %d\0".as_ptr()) as *const u8), ((comp_id) as i32));
            break '__kf_sw_1;
        },
    }
    return ((1 as i32)) != 0;
}

// source line 1416
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scan_psoc_enable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = 0 as u32;
    __qdf_trace_noop((((21 as i32)) as u32), ((b"psoc enable: 0x%pK\0".as_ptr()) as *const u8), psoc);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"ucfg_scan_psoc_enable\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = tgt_scan_register_ev_handler(psoc);
    {
        if (!(((status) == ((0 as u32))))) {
        }
    }
    if (!(wlan_reg_is_11d_offloaded(psoc))) {
        scm_11d_cc_db_init(psoc);
    }
    scan_register_unregister_bcn_cb(psoc, ((1 as i32)) != 0);
    status = wlan_serialization_register_apply_rules_cb(psoc, (0 as u32), Some(scm_serialization_scan_rules_cb));
    {
        if (!(((status) == ((0 as u32))))) {
        }
    }
    return status;
}

// source line 1439
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scan_psoc_disable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = 0 as u32;
    __qdf_trace_noop((((21 as i32)) as u32), ((b"psoc disable: 0x%pK\0".as_ptr()) as *const u8), psoc);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"ucfg_scan_psoc_disable\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = tgt_scan_unregister_ev_handler(psoc);
    {
        if (!(((status) == ((0 as u32))))) {
        }
    }
    scan_register_unregister_bcn_cb(psoc, ((0 as i32)) != 0);
    if (!(wlan_reg_is_11d_offloaded(psoc))) {
        scm_11d_cc_db_deinit(psoc);
    }
    return status;
}

// source line 1459
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scan_get_max_active_scans(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut scan_params: *mut scan_default_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_default_params);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"ucfg_scan_get_max_active_scans\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    scan_params = wlan_scan_psoc_get_def_params(psoc);
    if (!(!(scan_params).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get scan object\0".as_ptr()) as *const u8), ((b"ucfg_scan_get_max_active_scans\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    return (*(scan_params)).max_active_scans_allowed;
}

// source line 1476
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_copy_ie_allowlist_attrs(mut psoc: *mut wlan_objmgr_psoc, mut ie_allowlist: *mut probe_req_allowlist_attr) -> bool {
    let mut scan_obj: *mut wlan_scan_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_scan_obj);
    scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"ucfg_copy_ie_allowlist_attrs\0".as_ptr()) as *const u8), (((1481 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        return ((0 as i32)) != 0;
    }
    qdf_mem_copy(((ie_allowlist) as *mut core::ffi::c_void), (((((&raw mut (*(scan_obj)).ie_allowlist)) as *mut probe_req_allowlist_attr)) as *const core::ffi::c_void), (((104u64)) as u32));
    return ((1 as i32)) != 0;
}

// source line 1491
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_ie_allowlist_enabled(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut scan_obj: *mut wlan_scan_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_scan_obj);
    scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"ucfg_ie_allowlist_enabled\0".as_ptr()) as *const u8), (((1496 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        return ((0 as i32)) != 0;
    }
    if ((((wlan_vdev_mlme_get_opmode(vdev)) != ((0 as u32)))) || (((wlan_vdev_is_up(vdev)) == ((0 as u32))))) {
        return ((0 as i32)) != 0;
    }
    if (!(((*(scan_obj)).ie_allowlist).allow_list)) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 1510
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scan_set_bt_activity(mut psoc: *mut wlan_objmgr_psoc, mut bt_a2dp_active: bool) {
    let mut scan_obj: *mut wlan_scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"ucfg_scan_set_bt_activity\0".as_ptr()) as *const u8), (((1515 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get scan object\0".as_ptr()) as *const u8), ((b"ucfg_scan_set_bt_activity\0".as_ptr()) as *const u8));
        return;
    }
    (*(scan_obj)).bt_a2dp_enabled = bt_a2dp_active;
}

// source line 1523
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scan_get_bt_activity(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut scan_obj: *mut wlan_scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"ucfg_scan_get_bt_activity\0".as_ptr()) as *const u8), (((1527 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get scan object\0".as_ptr()) as *const u8), ((b"ucfg_scan_get_bt_activity\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (*(scan_obj)).bt_a2dp_enabled;
}

// source line 1536
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scan_wake_lock_in_user_scan(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut scan_obj: *mut wlan_scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"ucfg_scan_wake_lock_in_user_scan\0".as_ptr()) as *const u8), (((1540 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        return ((0 as i32)) != 0;
    }
    return ((*(scan_obj)).scan_def).use_wake_lock_in_user_scan;
}

// source line 1548
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scan_get_scan_cache_report_max_time_in_sec(mut psoc: *mut wlan_objmgr_psoc) -> u64 {
    let mut scan_obj: *mut wlan_scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"ucfg_scan_get_scan_cache_report_max_time_in_sec\0".as_ptr()) as *const u8), (((1552 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL scan obj\0".as_ptr()) as *const u8), ((b"ucfg_scan_get_scan_cache_report_max_time_in_sec\0".as_ptr()) as *const u8));
        return (((60 as i32)) as u64);
    }
    return ((*(scan_obj)).scan_def).scan_cache_report_max_time_in_sec;
}

// source line 1561
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scan_is_connected_scan_enabled(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut scan_obj: *mut wlan_scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"ucfg_scan_is_connected_scan_enabled\0".as_ptr()) as *const u8), (((1565 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get scan object\0".as_ptr()) as *const u8), ((b"ucfg_scan_is_connected_scan_enabled\0".as_ptr()) as *const u8));
        return ((1 as i32)) != 0;
    }
    return ((*(scan_obj)).scan_def).enable_connected_scan;
}

// source line 1574
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scan_is_mac_spoofing_enabled(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut scan_obj: *mut wlan_scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"ucfg_scan_is_mac_spoofing_enabled\0".as_ptr()) as *const u8), (((1578 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get scan object\0".as_ptr()) as *const u8), ((b"ucfg_scan_is_mac_spoofing_enabled\0".as_ptr()) as *const u8));
        return ((1 as i32)) != 0;
    }
    return ((*(scan_obj)).scan_def).enable_mac_spoofing;
}

// source line 1588
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scan_get_extscan_adaptive_dwell_mode(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut scan_obj: *mut wlan_scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"ucfg_scan_get_extscan_adaptive_dwell_mode\0".as_ptr()) as *const u8), (((1592 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get scan object\0".as_ptr()) as *const u8), ((b"ucfg_scan_get_extscan_adaptive_dwell_mode\0".as_ptr()) as *const u8));
        return (((1 as i32)) as u32);
    }
    return ((*(scan_obj)).scan_def).extscan_adaptive_dwell_mode;
}

// source line 1602
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scan_set_global_config(mut psoc: *mut wlan_objmgr_psoc, mut config: u32, mut val: u32) -> u32 {
    let mut scan_obj: *mut wlan_scan_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_scan_obj);
    let mut status: u32 = (0 as u32);
    scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"ucfg_scan_set_global_config\0".as_ptr()) as *const u8), (((1608 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get scan object config:%d, val:%d\0".as_ptr()) as *const u8), ((b"ucfg_scan_set_global_config\0".as_ptr()) as *const u8), config, val);
        return (((4 as i32)) as u32);
    }
    match ((config) as i128) {
        0 => '__kf_sw_1: {
            (*(scan_obj)).disable_timeout = (!((!((val) != 0))));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (*(scan_obj)).drop_bcn_on_chan_mismatch = (!((!((val) != 0))));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            status = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
    }
    return status;
}

// source line 1631
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scan_get_global_config(mut psoc: *mut wlan_objmgr_psoc, mut config: u32, mut val: *mut u32) -> u32 {
    let mut scan_obj: *mut wlan_scan_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_scan_obj);
    let mut status: u32 = (0 as u32);
    scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"ucfg_scan_get_global_config\0".as_ptr()) as *const u8), (((1637 as i32)) as u32));
    if (((!(!(scan_obj).is_null()))) || ((!(!(val).is_null())))) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scan object:%pK config:%d, val:0x%pK\0".as_ptr()) as *const u8), ((b"ucfg_scan_get_global_config\0".as_ptr()) as *const u8), scan_obj, config, val);
        return (((4 as i32)) as u32);
    }
    match ((config) as i128) {
        0 => '__kf_sw_1: {
            (*(val)) = (((*(scan_obj)).disable_timeout) as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (*(val)) = (((*(scan_obj)).drop_bcn_on_chan_mismatch) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            status = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
    }
    return status;
}

// source line 1659
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scan_set_obss_scan_offload(mut psoc: *mut wlan_objmgr_psoc, mut value: bool) {
    let mut scan_obj: *mut wlan_scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"ucfg_scan_set_obss_scan_offload\0".as_ptr()) as *const u8), (((1663 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL scan obj\0".as_ptr()) as *const u8), ((b"ucfg_scan_set_obss_scan_offload\0".as_ptr()) as *const u8));
        return;
    }
    (*(scan_obj)).obss_scan_offload = value;
}

// source line 1673
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scan_is_pno_offload_enabled(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut scan_obj: *mut wlan_scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"ucfg_scan_is_pno_offload_enabled\0".as_ptr()) as *const u8), (((1677 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL scan obj\0".as_ptr()) as *const u8), ((b"ucfg_scan_is_pno_offload_enabled\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return ((*(scan_obj)).pno_cfg).pno_offload_enabled;
}

// source line 1686
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scan_set_pno_offload(mut psoc: *mut wlan_objmgr_psoc, mut value: bool) {
    let mut scan_obj: *mut wlan_scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"ucfg_scan_set_pno_offload\0".as_ptr()) as *const u8), (((1690 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL scan obj\0".as_ptr()) as *const u8), ((b"ucfg_scan_set_pno_offload\0".as_ptr()) as *const u8));
        return;
    }
    ((*(scan_obj)).pno_cfg).pno_offload_enabled = value;
}

// source line 1699
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scan_get_pno_scan_support(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut scan_obj: *mut wlan_scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"ucfg_scan_get_pno_scan_support\0".as_ptr()) as *const u8), (((1703 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL scan obj\0".as_ptr()) as *const u8), ((b"ucfg_scan_get_pno_scan_support\0".as_ptr()) as *const u8));
        return ((1 as i32)) != 0;
    }
    return ((*(scan_obj)).pno_cfg).scan_support_enabled;
}

// source line 1712
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_get_scan_backoff_multiplier(mut psoc: *mut wlan_objmgr_psoc) -> u8 {
    let mut scan_obj: *mut wlan_scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"ucfg_get_scan_backoff_multiplier\0".as_ptr()) as *const u8), (((1716 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL scan obj\0".as_ptr()) as *const u8), ((b"ucfg_get_scan_backoff_multiplier\0".as_ptr()) as *const u8));
        return (0 as u8);
    }
    return ((*(scan_obj)).pno_cfg).scan_backoff_multiplier;
}

// source line 1724
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scan_is_dfs_chnl_scan_enabled(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut scan_obj: *mut wlan_scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"ucfg_scan_is_dfs_chnl_scan_enabled\0".as_ptr()) as *const u8), (((1728 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL scan obj\0".as_ptr()) as *const u8), ((b"ucfg_scan_is_dfs_chnl_scan_enabled\0".as_ptr()) as *const u8));
        return ((1 as i32)) != 0;
    }
    return ((*(scan_obj)).pno_cfg).dfs_chnl_scan_enabled;
}

// source line 1736
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scan_get_scan_timer_repeat_value(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut scan_obj: *mut wlan_scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"ucfg_scan_get_scan_timer_repeat_value\0".as_ptr()) as *const u8), (((1740 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL scan obj\0".as_ptr()) as *const u8), ((b"ucfg_scan_get_scan_timer_repeat_value\0".as_ptr()) as *const u8));
        return (((30 as i32)) as u32);
    }
    return ((*(scan_obj)).pno_cfg).scan_timer_repeat_value;
}

// source line 1748
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scan_get_slow_scan_multiplier(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut scan_obj: *mut wlan_scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"ucfg_scan_get_slow_scan_multiplier\0".as_ptr()) as *const u8), (((1752 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL scan obj\0".as_ptr()) as *const u8), ((b"ucfg_scan_get_slow_scan_multiplier\0".as_ptr()) as *const u8));
        return (((6 as i32)) as u32);
    }
    return ((*(scan_obj)).pno_cfg).slow_scan_multiplier;
}

// source line 1761
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scan_get_max_sched_scan_plan_interval(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut scan_obj: *mut wlan_scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"ucfg_scan_get_max_sched_scan_plan_interval\0".as_ptr()) as *const u8), (((1765 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get scan object\0".as_ptr()) as *const u8), ((b"ucfg_scan_get_max_sched_scan_plan_interval\0".as_ptr()) as *const u8));
        return (((3600 as i32)) as u32);
    }
    return ((*(scan_obj)).pno_cfg).max_sched_scan_plan_interval;
}

// source line 1775
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scan_get_max_sched_scan_plan_iterations(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut scan_obj: *mut wlan_scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"ucfg_scan_get_max_sched_scan_plan_iterations\0".as_ptr()) as *const u8), (((1779 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get scan object\0".as_ptr()) as *const u8), ((b"ucfg_scan_get_max_sched_scan_plan_iterations\0".as_ptr()) as *const u8));
        return (((10 as i32)) as u32);
    }
    return ((*(scan_obj)).pno_cfg).max_sched_scan_plan_iterations;
}

// source line 1789
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_scan_get_user_config_sched_scan_plan(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut scan_obj: *mut wlan_scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"ucfg_scan_get_user_config_sched_scan_plan\0".as_ptr()) as *const u8), (((1793 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get scan object\0".as_ptr()) as *const u8), ((b"ucfg_scan_get_user_config_sched_scan_plan\0".as_ptr()) as *const u8));
        return ((10 as i32)) != 0;
    }
    return ((*(scan_obj)).pno_cfg).user_config_sched_scan_plan;
}

