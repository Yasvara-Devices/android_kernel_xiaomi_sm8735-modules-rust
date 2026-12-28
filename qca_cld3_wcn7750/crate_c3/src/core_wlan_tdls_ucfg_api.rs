// ===========================================================================
// LAYER 1: Module Core Logic — wlan_tdls_ucfg_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/tdls/dispatcher/src/wlan_tdls_ucfg_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 41
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_tdls_init() -> u32 {
    let mut status: u32 = 0 as u32;
    '__lbl_fail_delete_psoc: {
        '__lbl_fail_create_vdev: {
            '__lbl_fail_delete_vdev: {
                qdf_trace_msg((0 as u32), (((4 as i32)) as u32), ((b"%s: tdls module dispatcher init\0".as_ptr()) as *const u8), ((b"ucfg_tdls_init\0".as_ptr()) as *const u8));
                status = wlan_objmgr_register_psoc_create_handler((((10 as i32)) as u32), Some(tdls_psoc_obj_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Failed to register psoc create handler for tdls\0".as_ptr()) as *const u8), ((b"ucfg_tdls_init\0".as_ptr()) as *const u8));
                    return status;
                }
                status = wlan_objmgr_register_psoc_destroy_handler((((10 as i32)) as u32), Some(tdls_psoc_obj_destroy_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Failed to register psoc delete handler for tdls\0".as_ptr()) as *const u8), ((b"ucfg_tdls_init\0".as_ptr()) as *const u8));
                    break '__lbl_fail_delete_psoc;
                }
                status = wlan_objmgr_register_vdev_create_handler((((10 as i32)) as u32), Some(tdls_vdev_obj_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Failed to register vdev create handler for tdls\0".as_ptr()) as *const u8), ((b"ucfg_tdls_init\0".as_ptr()) as *const u8));
                    break '__lbl_fail_create_vdev;
                }
                status = wlan_objmgr_register_vdev_destroy_handler((((10 as i32)) as u32), Some(tdls_vdev_obj_destroy_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Failed to register vdev create handler for tdls\0".as_ptr()) as *const u8), ((b"ucfg_tdls_init\0".as_ptr()) as *const u8));
                    break '__lbl_fail_delete_vdev;
                }
                qdf_trace_msg((0 as u32), (((4 as i32)) as u32), ((b"%s: tdls module dispatcher init done\0".as_ptr()) as *const u8), ((b"ucfg_tdls_init\0".as_ptr()) as *const u8));
                return status;
            } // label: fail_delete_vdev
            wlan_objmgr_unregister_vdev_create_handler((((10 as i32)) as u32), Some(tdls_vdev_obj_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        } // label: fail_create_vdev
        wlan_objmgr_unregister_psoc_destroy_handler((((10 as i32)) as u32), Some(tdls_psoc_obj_destroy_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    } // label: fail_delete_psoc
    wlan_objmgr_unregister_psoc_create_handler((((10 as i32)) as u32), Some(tdls_psoc_obj_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 95
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_tdls_deinit() -> u32 {
    let mut ret: u32 = 0 as u32;
    qdf_trace_msg((0 as u32), (((4 as i32)) as u32), ((b"%s: tdls module dispatcher deinit\0".as_ptr()) as *const u8), ((b"ucfg_tdls_deinit\0".as_ptr()) as *const u8));
    ret = wlan_objmgr_unregister_psoc_create_handler((((10 as i32)) as u32), Some(tdls_psoc_obj_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister psoc create handler\0".as_ptr()) as *const u8), ((b"ucfg_tdls_deinit\0".as_ptr()) as *const u8));
    }
    ret = wlan_objmgr_unregister_psoc_destroy_handler((((10 as i32)) as u32), Some(tdls_psoc_obj_destroy_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister psoc delete handler\0".as_ptr()) as *const u8), ((b"ucfg_tdls_deinit\0".as_ptr()) as *const u8));
    }
    ret = wlan_objmgr_unregister_vdev_create_handler((((10 as i32)) as u32), Some(tdls_vdev_obj_create_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister vdev create handler\0".as_ptr()) as *const u8), ((b"ucfg_tdls_deinit\0".as_ptr()) as *const u8));
    }
    ret = wlan_objmgr_unregister_vdev_destroy_handler((((10 as i32)) as u32), Some(tdls_vdev_obj_destroy_notification), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister vdev delete handler\0".as_ptr()) as *const u8), ((b"ucfg_tdls_deinit\0".as_ptr()) as *const u8));
    }
    return ret;
}

// source line 131
unsafe extern "C" fn tdls_update_feature_flag(mut tdls_soc_obj: *mut tdls_soc_priv_obj) {
    ((*(tdls_soc_obj)).tdls_configs).tdls_feature_flags = (((((((((((((((((((if (((((*(tdls_soc_obj)).tdls_configs).tdls_off_chan_enable) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) | ((if (((((*(tdls_soc_obj)).tdls_configs).tdls_wmm_mode_enable) as i32)) != 0 { (2 as i32) } else { (0 as i32) })))) | ((if (((((*(tdls_soc_obj)).tdls_configs).tdls_buffer_sta_enable) as i32)) != 0 { (4 as i32) } else { (0 as i32) })))) | ((if (((((*(tdls_soc_obj)).tdls_configs).tdls_sleep_sta_enable) as i32)) != 0 { (8 as i32) } else { (0 as i32) })))) | ((if (((((*(tdls_soc_obj)).tdls_configs).tdls_scan_enable) as i32)) != 0 { (16 as i32) } else { (0 as i32) })))) | ((if (((((*(tdls_soc_obj)).tdls_configs).tdls_support_enable) as i32)) != 0 { (32 as i32) } else { (0 as i32) })))) | ((if (((((*(tdls_soc_obj)).tdls_configs).tdls_implicit_trigger_enable) as i32)) != 0 { (64 as i32) } else { (0 as i32) })))) | ((if (((((((*(tdls_soc_obj)).tdls_configs).tdls_external_control) as i32)) & ((1 as i32)))) != 0 { (128 as i32) } else { (0 as i32) })))) | ((if (((((((*(tdls_soc_obj)).tdls_configs).tdls_external_control) as i32)) & ((2 as i32)))) != 0 { (256 as i32) } else { (0 as i32) })))) as u32);
}

// source line 162
unsafe extern "C" fn tdls_object_init_params(mut tdls_soc_obj: *mut tdls_soc_priv_obj) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    if (!(!(tdls_soc_obj).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: invalid param\0".as_ptr()) as *const u8), ((b"tdls_object_init_params\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = (*(tdls_soc_obj)).soc;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: invalid psoc object\0".as_ptr()) as *const u8), ((b"tdls_object_init_params\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ((*(tdls_soc_obj)).tdls_configs).tdls_tx_states_period = (*(cfg_psoc_get_values(psoc))).__CFG_TDLS_TX_STATS_PERIOD_internal;
    ((*(tdls_soc_obj)).tdls_configs).tdls_tx_pkt_threshold = (*(cfg_psoc_get_values(psoc))).__CFG_TDLS_TX_PACKET_THRESHOLD_internal;
    ((*(tdls_soc_obj)).tdls_configs).tdls_rx_pkt_threshold = (*(cfg_psoc_get_values(psoc))).__CFG_TDLS_RX_FRAME_THRESHOLD_internal;
    ((*(tdls_soc_obj)).tdls_configs).tdls_max_discovery_attempt = (*(cfg_psoc_get_values(psoc))).__CFG_TDLS_MAX_DISCOVERY_ATTEMPT_internal;
    ((*(tdls_soc_obj)).tdls_configs).tdls_idle_timeout = (*(cfg_psoc_get_values(psoc))).__CFG_TDLS_IDLE_TIMEOUT_internal;
    ((*(tdls_soc_obj)).tdls_configs).tdls_idle_pkt_threshold = (*(cfg_psoc_get_values(psoc))).__CFG_TDLS_IDLE_PACKET_THRESHOLD_internal;
    ((*(tdls_soc_obj)).tdls_configs).tdls_rssi_trigger_threshold = (*(cfg_psoc_get_values(psoc))).__CFG_TDLS_RSSI_TRIGGER_THRESHOLD_internal;
    ((*(tdls_soc_obj)).tdls_configs).tdls_rssi_teardown_threshold = (*(cfg_psoc_get_values(psoc))).__CFG_TDLS_RSSI_TEARDOWN_THRESHOLD_internal;
    ((*(tdls_soc_obj)).tdls_configs).tdls_rssi_delta = (((*(cfg_psoc_get_values(psoc))).__CFG_TDLS_RSSI_DELTA_internal) as u32);
    ((*(tdls_soc_obj)).tdls_configs).tdls_uapsd_mask = (*(cfg_psoc_get_values(psoc))).__CFG_TDLS_QOS_WMM_UAPSD_MASK_internal;
    ((*(tdls_soc_obj)).tdls_configs).tdls_uapsd_inactivity_time = (*(cfg_psoc_get_values(psoc))).__CFG_TDLS_PUAPSD_INACT_TIME_internal;
    ((*(tdls_soc_obj)).tdls_configs).tdls_uapsd_pti_window = (*(cfg_psoc_get_values(psoc))).__CFG_TDLS_PUAPSD_PEER_TRAFFIC_IND_WINDOW_internal;
    ((*(tdls_soc_obj)).tdls_configs).tdls_uapsd_ptr_timeout = (*(cfg_psoc_get_values(psoc))).__CFG_TDLS_PUAPSD_PEER_TRAFFIC_RSP_TIMEOUT_internal;
    ((*(tdls_soc_obj)).tdls_configs).tdls_pre_off_chan_num = (*(cfg_psoc_get_values(psoc))).__CFG_TDLS_PREFERRED_OFF_CHANNEL_NUM_internal;
    ((*(tdls_soc_obj)).tdls_configs).tdls_pre_off_chan_freq_6g = (*(cfg_psoc_get_values(psoc))).__CFG_TDLS_PREFERRED_OFF_CHANNEL_FREQ_6G_internal;
    ((*(tdls_soc_obj)).tdls_configs).tdls_pre_off_chan_bw = (*(cfg_psoc_get_values(psoc))).__CFG_TDLS_PREFERRED_OFF_CHANNEL_BW_internal;
    ((*(tdls_soc_obj)).tdls_configs).tdls_peer_kickout_threshold = (*(cfg_psoc_get_values(psoc))).__CFG_TDLS_PEER_KICKOUT_THRESHOLD_internal;
    ((*(tdls_soc_obj)).tdls_configs).tdls_discovery_wake_timeout = (*(cfg_psoc_get_values(psoc))).__CFG_TDLS_DISCOVERY_WAKE_TIMEOUT_internal;
    ((*(tdls_soc_obj)).tdls_configs).delayed_trig_framint = (*(cfg_psoc_get_values(psoc))).__CFG_TL_DELAYED_TRGR_FRM_INTERVAL_internal;
    ((*(tdls_soc_obj)).tdls_configs).tdls_wmm_mode_enable = (*(cfg_psoc_get_values(psoc))).__CFG_TDLS_WMM_MODE_ENABLE_internal;
    ((*(tdls_soc_obj)).tdls_configs).tdls_off_chan_enable = (*(cfg_psoc_get_values(psoc))).__CFG_TDLS_OFF_CHANNEL_ENABLED_internal;
    ((*(tdls_soc_obj)).tdls_configs).tdls_buffer_sta_enable = (*(cfg_psoc_get_values(psoc))).__CFG_TDLS_BUF_STA_ENABLED_internal;
    ((*(tdls_soc_obj)).tdls_configs).tdls_scan_enable = (*(cfg_psoc_get_values(psoc))).__CFG_TDLS_SCAN_ENABLE_internal;
    ((*(tdls_soc_obj)).tdls_configs).tdls_support_enable = (((*(cfg_psoc_get_values(psoc))).__CFG_TDLS_SUPPORT_ENABLE_internal) as u8);
    ((*(tdls_soc_obj)).tdls_configs).tdls_implicit_trigger_enable = (*(cfg_psoc_get_values(psoc))).__CFG_TDLS_IMPLICIT_TRIGGER_internal;
    ((*(tdls_soc_obj)).tdls_configs).tdls_external_control = (((*(cfg_psoc_get_values(psoc))).__CFG_TDLS_EXTERNAL_CONTROL_internal) as u8);
    (*(tdls_soc_obj)).max_num_tdls_sta = (((*(cfg_psoc_get_values(psoc))).__CFG_TDLS_MAX_PEER_COUNT_internal) as u16);
    tdls_update_feature_flag(tdls_soc_obj);
    return (0 as u32);
}

// source line 247
unsafe extern "C" fn tdls_wow_init(mut soc_obj: *mut tdls_soc_priv_obj) {
    (*(soc_obj)).is_prevent_suspend = ((0 as i32)) != 0;
    (*(soc_obj)).is_drv_supported = qdf_is_drv_supported();
    if (!((*(soc_obj)).is_drv_supported)) {
        __qdf_wake_lock_create((((&raw mut (*(soc_obj)).wake_lock)) as *mut qdf_wake_lock), ((b"wlan_tdls\0".as_ptr()) as *const u8), ((b"tdls_wow_init\0".as_ptr()) as *const u8), (((252 as i32)) as u32));
        __qdf_runtime_lock_init((((&raw mut (*(soc_obj)).runtime_lock)) as *mut qdf_runtime_lock), ((b"&soc_obj->runtime_lock\0".as_ptr()) as *const u8));
    }
}

// source line 265
unsafe extern "C" fn tdls_wow_deinit(mut soc_obj: *mut tdls_soc_priv_obj) {
    if (!((*(soc_obj)).is_drv_supported)) {
        qdf_runtime_lock_deinit((((&raw mut (*(soc_obj)).runtime_lock)) as *mut qdf_runtime_lock));
        __qdf_wake_lock_destroy((((&raw mut (*(soc_obj)).wake_lock)) as *mut qdf_wake_lock), ((b"tdls_wow_deinit\0".as_ptr()) as *const u8), (((269 as i32)) as u32));
    }
}

// source line 282
unsafe extern "C" fn tdls_global_init(mut soc_obj: *mut tdls_soc_priv_obj) -> u32 {
    tdls_object_init_params(soc_obj);
    (*(soc_obj)).connected_peer_count = (0 as u16);
    (*(soc_obj)).tdls_nss_switch_in_progress = ((0 as i32)) != 0;
    (*(soc_obj)).tdls_teardown_peers_cnt = (0 as i32);
    (*(soc_obj)).tdls_nss_teardown_complete = ((0 as i32)) != 0;
    (*(soc_obj)).tdls_nss_transition_mode = (0 as u32);
    (*(soc_obj)).enable_tdls_connection_tracker = ((0 as i32)) != 0;
    (*(soc_obj)).tdls_external_peer_count = (0 as u8);
    (*(soc_obj)).is_user_tdls_enable = ((1 as i32)) != 0;
    qdf_spinlock_create((((&raw mut (*(soc_obj)).tdls_ct_spinlock)) as *mut qdf_spinlock), ((b"tdls_global_init\0".as_ptr()) as *const u8), (294 as i32));
    tdls_wow_init(soc_obj);
    return (0 as u32);
}

// source line 300
unsafe extern "C" fn tdls_global_deinit(mut soc_obj: *mut tdls_soc_priv_obj) -> u32 {
    tdls_wow_deinit(soc_obj);
    qdf_spinlock_destroy((((&raw mut (*(soc_obj)).tdls_ct_spinlock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 308
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_tdls_psoc_open(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut soc_obj: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    __qdf_trace_noop((0 as u32), ((b"tdls psoc open\0".as_ptr()) as *const u8));
    soc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((10 as i32)) as u32))) as *mut tdls_soc_priv_obj);
    if (!(!(soc_obj).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Failed to get tdls psoc component\0".as_ptr()) as *const u8), ((b"ucfg_tdls_psoc_open\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = tdls_global_init(soc_obj);
    return status;
}

// source line 326
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_tdls_update_fw_wideband_capability(mut psoc: *mut wlan_objmgr_psoc, mut is_fw_tdls_wideband_capable: bool) {
    let mut soc_obj: *mut tdls_soc_priv_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((10 as i32)) as u32))) as *mut tdls_soc_priv_obj);
    if (!(!(soc_obj).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Failed to get tdls psoc component\0".as_ptr()) as *const u8), ((b"ucfg_tdls_update_fw_wideband_capability\0".as_ptr()) as *const u8));
        return;
    }
    (*(soc_obj)).fw_tdls_wideband_capability = is_fw_tdls_wideband_capable;
}

// source line 341
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_tdls_is_fw_wideband_capable(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut soc_obj: *mut tdls_soc_priv_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((10 as i32)) as u32))) as *mut tdls_soc_priv_obj);
    if (!(!(soc_obj).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Failed to get tdls psoc component\0".as_ptr()) as *const u8), ((b"ucfg_tdls_is_fw_wideband_capable\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    __qdf_trace_noop((0 as u32), ((b"FW wideband capability %d\0".as_ptr()) as *const u8), (((*(soc_obj)).fw_tdls_wideband_capability) as i32));
    return (*(soc_obj)).fw_tdls_wideband_capability;
}

// source line 359
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_tdls_update_fw_mlo_capability(mut psoc: *mut wlan_objmgr_psoc, mut is_fw_tdls_mlo_capable: bool) {
    let mut soc_obj: *mut tdls_soc_priv_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((10 as i32)) as u32))) as *mut tdls_soc_priv_obj);
    if (!(!(soc_obj).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Failed to get tdls psoc component\0".as_ptr()) as *const u8), ((b"ucfg_tdls_update_fw_mlo_capability\0".as_ptr()) as *const u8));
        return;
    }
    (*(soc_obj)).fw_tdls_mlo_capable = is_fw_tdls_mlo_capable;
}

// source line 376
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_tdls_update_fw_11ax_capability(mut psoc: *mut wlan_objmgr_psoc, mut is_fw_tdls_11ax_capable: bool) {
    let mut soc_obj: *mut tdls_soc_priv_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((10 as i32)) as u32))) as *mut tdls_soc_priv_obj);
    if (!(!(soc_obj).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Failed to get tdls psoc component\0".as_ptr()) as *const u8), ((b"ucfg_tdls_update_fw_11ax_capability\0".as_ptr()) as *const u8));
        return;
    }
    (*(soc_obj)).fw_tdls_11ax_capability = is_fw_tdls_11ax_capable;
}

// source line 391
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_update_fw_tdls_6g_capability(mut psoc: *mut wlan_objmgr_psoc, mut is_fw_tdls_6g_capable: bool) {
    let mut soc_obj: *mut tdls_soc_priv_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((10 as i32)) as u32))) as *mut tdls_soc_priv_obj);
    if (!(!(soc_obj).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Failed to get tdls psoc component\0".as_ptr()) as *const u8), ((b"ucfg_update_fw_tdls_6g_capability\0".as_ptr()) as *const u8));
        return;
    }
    (*(soc_obj)).fw_tdls_6g_capability = is_fw_tdls_6g_capable;
}

// source line 406
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_tdls_is_fw_11ax_capable(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut soc_obj: *mut tdls_soc_priv_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((10 as i32)) as u32))) as *mut tdls_soc_priv_obj);
    if (!(!(soc_obj).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Failed to get tdls psoc component\0".as_ptr()) as *const u8), ((b"ucfg_tdls_is_fw_11ax_capable\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    __qdf_trace_noop((0 as u32), ((b"FW 11AX capability %d\0".as_ptr()) as *const u8), (((*(soc_obj)).fw_tdls_11ax_capability) as i32));
    return (*(soc_obj)).fw_tdls_11ax_capability;
}

// source line 421
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_tdls_is_fw_6g_capable(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut soc_obj: *mut tdls_soc_priv_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((10 as i32)) as u32))) as *mut tdls_soc_priv_obj);
    if (!(!(soc_obj).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Failed to get tdls psoc component\0".as_ptr()) as *const u8), ((b"ucfg_tdls_is_fw_6g_capable\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    __qdf_trace_noop((0 as u32), ((b"FW 6g capability %d\0".as_ptr()) as *const u8), (((*(soc_obj)).fw_tdls_6g_capability) as i32));
    return (*(soc_obj)).fw_tdls_6g_capability;
}

// source line 438
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_tdls_get_current_mode(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut soc_obj: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"psoc invalid\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    soc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((10 as i32)) as u32))) as *mut tdls_soc_priv_obj);
    if (!(!(soc_obj).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"Failed to get tdls psoc component\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    return (*(soc_obj)).tdls_current_mode;
}

// source line 457
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_tdls_update_config(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut tdls_start_params) -> u32 {
    let mut soc_obj: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut tdls_feature_flags: u32 = 0 as u32;
    let mut tdls_pm_call_backs: policy_mgr_tdls_cbacks = core::mem::zeroed::<policy_mgr_tdls_cbacks>();
    let mut sta_idx: u8 = 0 as u8;
    __qdf_trace_noop((0 as u32), ((b"tdls update config \0".as_ptr()) as *const u8));
    if (((!(!(psoc).is_null()))) || ((!(!(req).is_null())))) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: psoc: 0x%pK, req: 0x%pK\0".as_ptr()) as *const u8), ((b"ucfg_tdls_update_config\0".as_ptr()) as *const u8), psoc, req);
        return (((16 as i32)) as u32);
    }
    soc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((10 as i32)) as u32))) as *mut tdls_soc_priv_obj);
    if (!(!(soc_obj).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Failed to get tdls psoc component\0".as_ptr()) as *const u8), ((b"ucfg_tdls_update_config\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(soc_obj)).tdls_rx_cb = (*(req)).tdls_rx_cb;
    (*(soc_obj)).tdls_rx_cb_data = (*(req)).tdls_rx_cb_data;
    (*(soc_obj)).tdls_wmm_cb = (*(req)).tdls_wmm_cb;
    (*(soc_obj)).tdls_wmm_cb_data = (*(req)).tdls_wmm_cb_data;
    (*(soc_obj)).tdls_event_cb = (*(req)).tdls_event_cb;
    (*(soc_obj)).tdls_evt_cb_data = (*(req)).tdls_evt_cb_data;
    (*(soc_obj)).tdls_reg_peer = (*(req)).tdls_reg_peer;
    (*(soc_obj)).tdls_peer_context = (*(req)).tdls_peer_context;
    (*(soc_obj)).tdls_send_mgmt_req = (*(req)).tdls_send_mgmt_req;
    (*(soc_obj)).tdls_add_sta_req = (*(req)).tdls_add_sta_req;
    (*(soc_obj)).tdls_del_sta_req = (*(req)).tdls_del_sta_req;
    (*(soc_obj)).tdls_update_peer_state = (*(req)).tdls_update_peer_state;
    (*(soc_obj)).tdls_del_all_peers = (*(req)).tdls_del_all_peers;
    (*(soc_obj)).tdls_update_dp_vdev_flags = (*(req)).tdls_update_dp_vdev_flags;
    (*(soc_obj)).tdls_dp_vdev_update = (*(req)).tdls_dp_vdev_update;
    (*(soc_obj)).tdls_osif_init_cb = (*(req)).tdls_osif_init_cb;
    (*(soc_obj)).tdls_osif_deinit_cb = (*(req)).tdls_osif_deinit_cb;
    ((*(soc_obj)).tdls_osif_update_cb).tdls_osif_conn_update = ((*(req)).tdls_osif_update_cb).tdls_osif_conn_update;
    ((*(soc_obj)).tdls_osif_update_cb).tdls_osif_disconn_update = ((*(req)).tdls_osif_update_cb).tdls_osif_disconn_update;
    (tdls_pm_call_backs).tdls_notify_increment_session = Some(tdls_notify_increment_session);
    (tdls_pm_call_backs).tdls_notify_decrement_session = Some(tdls_notify_decrement_session);
    if (((0 as u32)) != (policy_mgr_register_tdls_cb(psoc, (((&raw mut (tdls_pm_call_backs))) as *mut policy_mgr_tdls_cbacks)))) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: policy manager callback registration failed \0".as_ptr()) as *const u8), ((b"ucfg_tdls_update_config\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    tdls_update_feature_flag(soc_obj);
    tdls_feature_flags = ((*(soc_obj)).tdls_configs).tdls_feature_flags;
    if (!((((tdls_feature_flags) & ((((64 as i32)) as u32)))) != 0)) {
        (*(soc_obj)).tdls_current_mode = (((2 as i32)) as u32);
    } else {
        if (((tdls_feature_flags) & ((((128 as i32)) as u32)))) != 0 {
            (*(soc_obj)).tdls_current_mode = (((4 as i32)) as u32);
        } else {
            (*(soc_obj)).tdls_current_mode = (((3 as i32)) as u32);
        }
    }
    (*(soc_obj)).tdls_last_mode = (*(soc_obj)).tdls_current_mode;
    if (((((tdls_feature_flags) & ((((4 as i32)) as u32)))) != 0) || ((((tdls_feature_flags) & ((((8 as i32)) as u32)))) != 0)) {
        (*(soc_obj)).max_num_tdls_sta = (((1 as i32)) as u16);
    }
    {
        sta_idx = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = sta_idx; let __nv = (__old).wrapping_add(1); sta_idx = __nv; __old }; }
            if !(((((sta_idx) as i32)) < ((((*(soc_obj)).max_num_tdls_sta) as i32)))) { break '__kf_loop_1; }
            ((*((((&raw mut (*(soc_obj)).tdls_conn_info)) as *mut tdls_conn_info)).wrapping_offset((sta_idx) as isize))).valid_entry = ((0 as i32)) != 0;
            ((*((((&raw mut (*(soc_obj)).tdls_conn_info)) as *mut tdls_conn_info)).wrapping_offset((sta_idx) as isize))).index = (((255 as i32)) as u8);
            ((*((((&raw mut (*(soc_obj)).tdls_conn_info)) as *mut tdls_conn_info)).wrapping_offset((sta_idx) as isize))).session_id = (((255 as i32)) as u8);
            qdf_mem_zero((((((&raw mut ((*((((&raw mut (*(soc_obj)).tdls_conn_info)) as *mut tdls_conn_info)).wrapping_offset((sta_idx) as isize))).peer_mac)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), (((6 as i32)) as u32));
        }
    }
    return (0 as u32);
}

// source line 543
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_tdls_link_vdev_is_matching(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut tdls_link_vdev: *mut wlan_objmgr_vdev = tdls_mlo_get_tdls_link_vdev(vdev);
    if (!(!(tdls_link_vdev).is_null())) {
        wlan_vdev_mlme_feat_ext2_cap_set(vdev, (((16 as i32)) as u32));
        tdls_set_remain_links_unforce(vdev);
        return ((1 as i32)) != 0;
    }
    if ((!(tdls_link_vdev).is_null()) && (((tdls_link_vdev) != (vdev)))) {
        __qdf_trace_noop((0 as u32), ((b"tdls vdev has been created on vdev %d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(tdls_link_vdev)) as i32));
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 565
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_tdls_get_tdls_link_vdev(mut vdev: *mut wlan_objmgr_vdev, mut dbg_id: u32) -> *mut wlan_objmgr_vdev {
    let mut link_vdev: *mut wlan_objmgr_vdev = tdls_mlo_get_tdls_link_vdev(vdev);
    if (!(!(link_vdev).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    if ((wlan_objmgr_vdev_try_get_ref(link_vdev, dbg_id)) != ((0 as u32))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    return link_vdev;
}

// source line 581
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_tdls_put_tdls_link_vdev(mut vdev: *mut wlan_objmgr_vdev, mut dbg_id: u32) {
    wlan_objmgr_vdev_release_ref(vdev, dbg_id);
}

// source line 587
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_tdls_psoc_enable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = 0 as u32;
    __qdf_trace_noop((0 as u32), ((b"psoc tdls enable: 0x%pK\0".as_ptr()) as *const u8), psoc);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: NULL psoc\0".as_ptr()) as *const u8), ((b"ucfg_tdls_psoc_enable\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = tgt_tdls_register_ev_handler(psoc);
    if ((status) != ((0 as u32))) {
        return status;
    }
    status = wlan_serialization_register_comp_info_cb(psoc, (((10 as i32)) as u32), (0 as u32), Some(tdls_scan_serialization_comp_info_cb));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Serialize scan cmd register failed \0".as_ptr()) as *const u8), ((b"ucfg_tdls_psoc_enable\0".as_ptr()) as *const u8));
        return status;
    }
    status = tdls_mgmt_rx_ops(psoc, ((1 as i32)) != 0);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Failed to register mgmt rx callback, status:%d\0".as_ptr()) as *const u8), ((b"ucfg_tdls_psoc_enable\0".as_ptr()) as *const u8), status);
    }
    return status;
}

// source line 619
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_tdls_psoc_disable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut soc_obj: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    __qdf_trace_noop((0 as u32), ((b"psoc tdls disable: 0x%pK\0".as_ptr()) as *const u8), psoc);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: NULL psoc\0".as_ptr()) as *const u8), ((b"ucfg_tdls_psoc_disable\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = tgt_tdls_unregister_ev_handler(psoc);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister tdls event handler\0".as_ptr()) as *const u8), ((b"ucfg_tdls_psoc_disable\0".as_ptr()) as *const u8));
    }
    status = tdls_mgmt_rx_ops(psoc, ((0 as i32)) != 0);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Failed to unregister mgmt rx callback\0".as_ptr()) as *const u8), ((b"ucfg_tdls_psoc_disable\0".as_ptr()) as *const u8));
    }
    soc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((10 as i32)) as u32))) as *mut tdls_soc_priv_obj);
    if (!(!(soc_obj).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Failed to get tdls psoc component\0".as_ptr()) as *const u8), ((b"ucfg_tdls_psoc_disable\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(soc_obj)).tdls_event_cb = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u32, *mut tdls_osif_indication)>::None);
    (*(soc_obj)).tdls_evt_cb_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    return status;
}

// source line 651
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_tdls_psoc_close(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut tdls_soc: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    __qdf_trace_noop((0 as u32), ((b"tdls psoc close\0".as_ptr()) as *const u8));
    tdls_soc = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((10 as i32)) as u32))) as *mut tdls_soc_priv_obj);
    if (!(!(tdls_soc).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Failed to get tdls psoc component\0".as_ptr()) as *const u8), ((b"ucfg_tdls_psoc_close\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = tdls_global_deinit(tdls_soc);
    return status;
}

// source line 669
unsafe extern "C" fn ucfg_tdls_post_msg_flush_cb(mut msg: *mut scheduler_msg) -> u32 {
    let mut ptr: *mut core::ffi::c_void = (*(msg)).bodyptr;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    match (((((*(msg)).r#type) as i32)) as i128) {
        18 => '__kf_sw_1: {
            ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            break '__kf_sw_1;
        },
        14 => '__kf_sw_1: {
            vdev = (*(((ptr) as *mut tdls_set_mode_params))).vdev;
            break '__kf_sw_1;
        },
        1 | 11 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            vdev = (*(((ptr) as *mut tdls_add_peer_request))).vdev;
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            vdev = (*(((ptr) as *mut tdls_update_peer_request))).vdev;
            break '__kf_sw_1;
        },
        4 | 5 | 7 | 6 => '__kf_sw_1: {
            vdev = (*(((ptr) as *mut tdls_oper_request))).vdev;
            break '__kf_sw_1;
        },
        21 => '__kf_sw_1: {
            vdev = (*(((ptr) as *mut tdls_set_offchannel))).vdev;
            break '__kf_sw_1;
        },
        22 => '__kf_sw_1: {
            vdev = (*(((ptr) as *mut tdls_set_offchanmode))).vdev;
            break '__kf_sw_1;
        },
        23 => '__kf_sw_1: {
            vdev = (*(((ptr) as *mut tdls_set_secoffchanneloffset))).vdev;
            break '__kf_sw_1;
        },
        _ => {}
    }
    if !(vdev).is_null() {
        wlan_objmgr_vdev_release_ref(vdev, (((17 as i32)) as u32));
    }
    if !(ptr).is_null() {
        __qdf_mem_free(ptr);
    }
    (*(msg)).bodyptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    return (0 as u32);
}

// source line 718
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_tdls_add_peer(mut vdev: *mut wlan_objmgr_vdev, mut add_peer_req: *mut tdls_add_peer_params) -> u32 {
    let mut msg: scheduler_msg = core::mem::zeroed::<scheduler_msg>();
    let mut req: *mut tdls_add_peer_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_add_peer_request);
    let mut status: u32 = 0 as u32;
    '__lbl_dec_ref: {
        msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
        if (((!(!(vdev).is_null()))) || ((!(!(add_peer_req).is_null())))) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: vdev: %pK, req %pK\0".as_ptr()) as *const u8), ((b"ucfg_tdls_add_peer\0".as_ptr()) as *const u8), vdev, add_peer_req);
            return (((29 as i32)) as u32);
        }
        __qdf_trace_noop((0 as u32), ((b"vdevid: %d, peertype: %d\0".as_ptr()) as *const u8), (*(add_peer_req)).vdev_id, (*(add_peer_req)).peer_type);
        status = wlan_objmgr_vdev_try_get_ref(vdev, (((17 as i32)) as u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: can't get vdev\0".as_ptr()) as *const u8), ((b"ucfg_tdls_add_peer\0".as_ptr()) as *const u8));
            return status;
        }
        req = ((__qdf_mem_malloc((24u64), ((b"ucfg_tdls_add_peer\0".as_ptr()) as *const u8), (((738 as i32)) as u32))) as *mut tdls_add_peer_request);
        if (!(!(req).is_null())) {
            status = (((2 as i32)) as u32);
            break '__lbl_dec_ref;
        }
        qdf_mem_copy((((((&raw mut (*(req)).add_peer_req)) as *mut tdls_add_peer_params)) as *mut core::ffi::c_void), ((add_peer_req) as *const core::ffi::c_void), (((16u64)) as u32));
        (*(req)).vdev = vdev;
        (msg).bodyptr = ((req) as *mut core::ffi::c_void);
        (msg).callback = Some(tdls_process_cmd);
        (msg).r#type = (((2 as i32)) as u16);
        (msg).flush_callback = Some(ucfg_tdls_post_msg_flush_cb);
        status = scheduler_post_message_debug((((51 as i32)) as u32), (0 as u32), (((72 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (753 as i32), ((b"ucfg_tdls_add_peer\0".as_ptr()) as *const u8));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: post add peer msg fail\0".as_ptr()) as *const u8), ((b"ucfg_tdls_add_peer\0".as_ptr()) as *const u8));
            __qdf_mem_free(((req) as *mut core::ffi::c_void));
            break '__lbl_dec_ref;
        }
        return status;
    } // label: dec_ref
    wlan_objmgr_vdev_release_ref(vdev, (((17 as i32)) as u32));
    return status;
    0 as u32
}

// source line 766
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_tdls_update_peer(mut vdev: *mut wlan_objmgr_vdev, mut update_peer: *mut tdls_update_peer_params) -> u32 {
    let mut msg: scheduler_msg = core::mem::zeroed::<scheduler_msg>();
    let mut req: *mut tdls_update_peer_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_update_peer_request);
    let mut status: u32 = 0 as u32;
    '__lbl_dec_ref: {
        msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
        if (((!(!(vdev).is_null()))) || ((!(!(update_peer).is_null())))) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: vdev: %pK, update_peer: %pK\0".as_ptr()) as *const u8), ((b"ucfg_tdls_update_peer\0".as_ptr()) as *const u8), vdev, update_peer);
            return (((29 as i32)) as u32);
        }
        __qdf_trace_noop((0 as u32), ((b"vdev_id: %d, peertype: %d\0".as_ptr()) as *const u8), (*(update_peer)).vdev_id, (*(update_peer)).peer_type);
        status = wlan_objmgr_vdev_try_get_ref(vdev, (((17 as i32)) as u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: can't get vdev\0".as_ptr()) as *const u8), ((b"ucfg_tdls_update_peer\0".as_ptr()) as *const u8));
            return status;
        }
        req = ((__qdf_mem_malloc((592u64), ((b"ucfg_tdls_update_peer\0".as_ptr()) as *const u8), (((785 as i32)) as u32))) as *mut tdls_update_peer_request);
        if (!(!(req).is_null())) {
            status = (((2 as i32)) as u32);
            break '__lbl_dec_ref;
        }
        qdf_mem_copy((((((&raw mut (*(req)).update_peer_req)) as *mut tdls_update_peer_params)) as *mut core::ffi::c_void), ((update_peer) as *const core::ffi::c_void), (((584u64)) as u32));
        (*(req)).vdev = vdev;
        (msg).bodyptr = ((req) as *mut core::ffi::c_void);
        (msg).callback = Some(tdls_process_cmd);
        (msg).r#type = (((3 as i32)) as u16);
        (msg).flush_callback = Some(ucfg_tdls_post_msg_flush_cb);
        status = scheduler_post_message_debug((((51 as i32)) as u32), (0 as u32), (((72 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (799 as i32), ((b"ucfg_tdls_update_peer\0".as_ptr()) as *const u8));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: post update peer msg fail\0".as_ptr()) as *const u8), ((b"ucfg_tdls_update_peer\0".as_ptr()) as *const u8));
            __qdf_mem_free(((req) as *mut core::ffi::c_void));
            break '__lbl_dec_ref;
        }
        return status;
    } // label: dec_ref
    wlan_objmgr_vdev_release_ref(vdev, (((17 as i32)) as u32));
    return status;
    0 as u32
}

// source line 812
unsafe extern "C" fn tdls_get_oper_str(mut cmd_type: u32) -> *mut u8 {
    match ((cmd_type) as i128) {
        4 => '__kf_sw_1: {
            return ((b"Enable_TDLS_LINK\0".as_ptr()) as *mut u8);
        },
        5 => '__kf_sw_1: {
            return ((b"DISABLE_TDLS_LINK\0".as_ptr()) as *mut u8);
        },
        7 => '__kf_sw_1: {
            return ((b"REMOVE_FORCE_PEER\0".as_ptr()) as *mut u8);
        },
        6 => '__kf_sw_1: {
            return ((b"CONFIG_FORCE_PEER\0".as_ptr()) as *mut u8);
        },
        _ => '__kf_sw_1: {
            return ((b"ERR:UNKNOWN OPER\0".as_ptr()) as *mut u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)
}

// source line 828
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_tdls_oper(mut vdev: *mut wlan_objmgr_vdev, mut macaddr: *const u8, mut cmd: u32) -> u32 {
    let mut msg: scheduler_msg = core::mem::zeroed::<scheduler_msg>();
    let mut req: *mut tdls_oper_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_oper_request);
    let mut status: u32 = 0 as u32;
    '__lbl_error: {
        '__lbl_dec_ref: {
            msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
            if (((!(!(vdev).is_null()))) || ((!(!(macaddr).is_null())))) {
                qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: vdev: %pK, mac %pK\0".as_ptr()) as *const u8), ((b"ucfg_tdls_oper\0".as_ptr()) as *const u8), vdev, macaddr);
                return (((29 as i32)) as u32);
            }
            __qdf_trace_noop((0 as u32), ((b"%s for peer %pM\0".as_ptr()) as *const u8), tdls_get_oper_str(cmd), macaddr);
            req = ((__qdf_mem_malloc((16u64), ((b"ucfg_tdls_oper\0".as_ptr()) as *const u8), (((844 as i32)) as u32))) as *mut tdls_oper_request);
            if (!(!(req).is_null())) {
                return (((2 as i32)) as u32);
            }
            status = wlan_objmgr_vdev_try_get_ref(vdev, (((17 as i32)) as u32));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: can't get vdev\0".as_ptr()) as *const u8), ((b"ucfg_tdls_oper\0".as_ptr()) as *const u8));
                break '__lbl_error;
            }
            qdf_mem_copy((((((&raw mut (*(req)).peer_addr)) as *mut u8)) as *mut core::ffi::c_void), ((macaddr) as *const core::ffi::c_void), (((6 as i32)) as u32));
            (*(req)).vdev = vdev;
            (msg).bodyptr = ((req) as *mut core::ffi::c_void);
            (msg).callback = Some(tdls_process_cmd);
            (msg).r#type = ((cmd) as u16);
            (msg).flush_callback = Some(ucfg_tdls_post_msg_flush_cb);
            status = scheduler_post_message_debug((((51 as i32)) as u32), (0 as u32), (((72 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (863 as i32), ((b"ucfg_tdls_oper\0".as_ptr()) as *const u8));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: post msg for %s fail\0".as_ptr()) as *const u8), ((b"ucfg_tdls_oper\0".as_ptr()) as *const u8), tdls_get_oper_str(cmd));
                break '__lbl_dec_ref;
            }
            return status;
        } // label: dec_ref
        wlan_objmgr_vdev_release_ref(vdev, (((17 as i32)) as u32));
    } // label: error
    __qdf_mem_free(((req) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 877
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_tdls_get_all_peers(mut vdev: *mut wlan_objmgr_vdev, mut buf: *mut u8, mut buflen: i32) -> u32 {
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut tdls_peers: *mut tdls_get_all_peers = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_get_all_peers);
    let mut status: u32 = 0 as u32;
    if (((((!(!(vdev).is_null()))) || ((!(!(buf).is_null()))))) || (((buflen) <= ((0 as i32))))) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Invalid parameters: vdev=%pK, buf=%pK, buflen=%d\0".as_ptr()) as *const u8), ((b"ucfg_tdls_get_all_peers\0".as_ptr()) as *const u8), vdev, buf, buflen);
        return (((4 as i32)) as u32);
    }
    tdls_peers = ((__qdf_mem_malloc((24u64), ((b"ucfg_tdls_get_all_peers\0".as_ptr()) as *const u8), (((890 as i32)) as u32))) as *mut tdls_get_all_peers);
    if (!(!(tdls_peers).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(tdls_peers)).vdev = vdev;
    (*(tdls_peers)).buf_len = buflen;
    (*(tdls_peers)).buf = buf;
    (msg).bodyptr = ((tdls_peers) as *mut core::ffi::c_void);
    (msg).callback = Some(tdls_process_cmd);
    (msg).r#type = (((19 as i32)) as u16);
    status = scheduler_post_message_debug((((51 as i32)) as u32), (0 as u32), (((72 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (903 as i32), ((b"ucfg_tdls_get_all_peers\0".as_ptr()) as *const u8));
    if ((status) != ((0 as u32))) {
        __qdf_mem_free(((tdls_peers) as *mut core::ffi::c_void));
    }
    return status;
}

// source line 911
unsafe extern "C" fn tdls_send_mgmt_frame_flush_callback(mut msg: *mut scheduler_msg) -> u32 {
    let mut req: *mut tdls_action_frame_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_action_frame_request);
    if (((!(!(msg).is_null()))) || ((!(!((*(msg)).bodyptr).is_null())))) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: msg or msg->bodyptr is NULL\0".as_ptr()) as *const u8), ((b"tdls_send_mgmt_frame_flush_callback\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    req = (((*(msg)).bodyptr) as *mut tdls_action_frame_request);
    if !((*(req)).vdev).is_null() {
        wlan_objmgr_vdev_release_ref((*(req)).vdev, (((17 as i32)) as u32));
    }
    __qdf_mem_free(((req) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 927
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_tdls_send_mgmt_frame(mut req: *mut tdls_action_frame_request) -> u32 {
    let mut msg: scheduler_msg = core::mem::zeroed::<scheduler_msg>();
    let mut mgmt_req: *mut tdls_action_frame_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_action_frame_request);
    let mut status: u32 = 0 as u32;
    '__lbl_mem_free: {
        '__lbl_release_ref: {
            msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
            if (((!(!(req).is_null()))) || ((!(!((*(req)).vdev).is_null())))) {
                qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Invalid mgmt req params %pK\0".as_ptr()) as *const u8), ((b"ucfg_tdls_send_mgmt_frame\0".as_ptr()) as *const u8), req);
                return (((29 as i32)) as u32);
            }
            mgmt_req = ((__qdf_mem_malloc((((80u64)).wrapping_add((((*(req)).len) as u64))), ((b"ucfg_tdls_send_mgmt_frame\0".as_ptr()) as *const u8), (((940 as i32)) as u32))) as *mut tdls_action_frame_request);
            if (!(!(mgmt_req).is_null())) {
                return (((2 as i32)) as u32);
            }
            qdf_mem_copy(((mgmt_req) as *mut core::ffi::c_void), ((req) as *const core::ffi::c_void), (((80u64)) as u32));
            if (((((0 as i32)) != ((((*(req)).len) as i32)))) && (!((*(req)).cmd_buf).is_null())) {
                qdf_mem_copy((((((&raw mut ((*(mgmt_req)).tdls_mgmt).buf)) as *mut u8)) as *mut core::ffi::c_void), (((*(req)).cmd_buf) as *const core::ffi::c_void), (((*(req)).len) as u32));
                ((*(mgmt_req)).tdls_mgmt).len = (*(req)).len;
            } else {
                ((*(mgmt_req)).tdls_mgmt).len = (0 as u8);
            }
            __qdf_trace_noop((0 as u32), ((b"vdev id: %d, session id : %d, action %d\0".as_ptr()) as *const u8), (((*(mgmt_req)).vdev_id) as i32), (((*(mgmt_req)).session_id) as i32), ((((*(req)).chk_frame).action_code) as i32));
            status = wlan_objmgr_vdev_try_get_ref((*(req)).vdev, (((17 as i32)) as u32));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Unable to get vdev reference for tdls module\0".as_ptr()) as *const u8), ((b"ucfg_tdls_send_mgmt_frame\0".as_ptr()) as *const u8));
                break '__lbl_mem_free;
            }
            (msg).bodyptr = ((mgmt_req) as *mut core::ffi::c_void);
            (msg).callback = Some(tdls_process_cmd);
            (msg).flush_callback = Some(tdls_send_mgmt_frame_flush_callback);
            (msg).r#type = (((1 as i32)) as u16);
            status = scheduler_post_message_debug((((51 as i32)) as u32), (0 as u32), (((72 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (970 as i32), ((b"ucfg_tdls_send_mgmt_frame\0".as_ptr()) as *const u8));
            if (((0 as u32)) != (status)) {
                break '__lbl_release_ref;
            }
            return status;
        } // label: release_ref
        wlan_objmgr_vdev_release_ref((*(req)).vdev, (((17 as i32)) as u32));
    } // label: mem_free
    __qdf_mem_free(((mgmt_req) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 983
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_tdls_responder(mut req: *mut tdls_set_responder_req) -> u32 {
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut msg_req: *mut tdls_set_responder_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_set_responder_req);
    let mut status: u32 = 0 as u32;
    if (((!(!(req).is_null()))) || ((!(!((*(req)).vdev).is_null())))) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: invalid input %pK\0".as_ptr()) as *const u8), ((b"ucfg_tdls_responder\0".as_ptr()) as *const u8), req);
        return (((29 as i32)) as u32);
    }
    msg_req = ((__qdf_mem_malloc((16u64), ((b"ucfg_tdls_responder\0".as_ptr()) as *const u8), (((994 as i32)) as u32))) as *mut tdls_set_responder_req);
    if (!(!(msg_req).is_null())) {
        return (((29 as i32)) as u32);
    }
    (*(msg_req)).responder = (*(req)).responder;
    (*(msg_req)).vdev = (*(req)).vdev;
    qdf_mem_copy((((((&raw mut (*(msg_req)).peer_mac)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(req)).peer_mac)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    (msg).bodyptr = ((msg_req) as *mut core::ffi::c_void);
    (msg).callback = Some(tdls_process_cmd);
    (msg).flush_callback = Some(ucfg_tdls_post_msg_flush_cb);
    (msg).r#type = (((11 as i32)) as u16);
    status = scheduler_post_message_debug((((51 as i32)) as u32), (0 as u32), (((72 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (1008 as i32), ((b"ucfg_tdls_responder\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (status)) {
        __qdf_mem_free(((msg_req) as *mut core::ffi::c_void));
    }
    return status;
}

// source line 1015
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_tdls_teardown_links_sync(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev) {
    wlan_tdls_check_and_teardown_links_sync(psoc, vdev);
    return;
}

// source line 1021
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_tdls_teardown_links(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    return wlan_tdls_teardown_links(psoc);
}

// source line 1026
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_tdls_notify_reset_adapter(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL \0".as_ptr()) as *const u8), ((b"ucfg_tdls_notify_reset_adapter\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    __qdf_trace_noop((0 as u32), ((b"Enter \0".as_ptr()) as *const u8));
    (msg).bodyptr = ((vdev) as *mut core::ffi::c_void);
    (msg).callback = Some(tdls_process_cmd);
    (msg).flush_callback = Some(ucfg_tdls_post_msg_flush_cb);
    (msg).r#type = (((18 as i32)) as u16);
    status = scheduler_post_message_debug((((51 as i32)) as u32), (0 as u32), (((72 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (1042 as i32), ((b"ucfg_tdls_notify_reset_adapter\0".as_ptr()) as *const u8));
    return status;
}

// source line 1046
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_tdls_set_operating_mode(mut set_mode_params: *mut tdls_set_mode_params) -> u32 {
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut set_mode: *mut tdls_set_mode_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_set_mode_params);
    let mut status: u32 = 0 as u32;
    if (((!(!(set_mode_params).is_null()))) || ((!(!((*(set_mode_params)).vdev).is_null())))) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: set_mode_params %pK\0".as_ptr()) as *const u8), ((b"ucfg_tdls_set_operating_mode\0".as_ptr()) as *const u8), set_mode_params);
        return (((29 as i32)) as u32);
    }
    __qdf_trace_noop((0 as u32), ((b"Enter \0".as_ptr()) as *const u8));
    set_mode = ((__qdf_mem_malloc((24u64), ((b"ucfg_tdls_set_operating_mode\0".as_ptr()) as *const u8), (((1060 as i32)) as u32))) as *mut tdls_set_mode_params);
    if (!(!(set_mode).is_null())) {
        return (((29 as i32)) as u32);
    }
    status = wlan_objmgr_vdev_try_get_ref((*(set_mode)).vdev, (((17 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: failed to get vdev ref\0".as_ptr()) as *const u8), ((b"ucfg_tdls_set_operating_mode\0".as_ptr()) as *const u8));
        __qdf_mem_free(((set_mode) as *mut core::ffi::c_void));
        return status;
    }
    (*(set_mode)).source = (*(set_mode_params)).source;
    (*(set_mode)).tdls_mode = (*(set_mode_params)).tdls_mode;
    (*(set_mode)).update_last = (*(set_mode_params)).update_last;
    (*(set_mode)).vdev = (*(set_mode_params)).vdev;
    (msg).bodyptr = ((set_mode) as *mut core::ffi::c_void);
    (msg).callback = Some(tdls_process_cmd);
    (msg).r#type = (((14 as i32)) as u16);
    (msg).flush_callback = Some(ucfg_tdls_post_msg_flush_cb);
    status = scheduler_post_message_debug((((51 as i32)) as u32), (0 as u32), (((72 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (1082 as i32), ((b"ucfg_tdls_set_operating_mode\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (status)) {
        wlan_objmgr_vdev_release_ref((*(set_mode)).vdev, (((17 as i32)) as u32));
        __qdf_mem_free(((set_mode) as *mut core::ffi::c_void));
    }
    __qdf_trace_noop((0 as u32), ((b"Exit \0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 1093
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_tdls_antenna_switch(mut vdev: *mut wlan_objmgr_vdev, mut mode: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut req: *mut tdls_antenna_switch_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_antenna_switch_request);
    let mut msg: scheduler_msg = core::mem::zeroed::<scheduler_msg>();
    '__lbl_error: {
        '__lbl_dec_ref: {
            msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
            req = ((__qdf_mem_malloc((16u64), ((b"ucfg_tdls_antenna_switch\0".as_ptr()) as *const u8), (((1100 as i32)) as u32))) as *mut tdls_antenna_switch_request);
            if (!(!(req).is_null())) {
                return (((2 as i32)) as u32);
            }
            status = wlan_objmgr_vdev_try_get_ref(vdev, (((17 as i32)) as u32));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: can't get vdev\0".as_ptr()) as *const u8), ((b"ucfg_tdls_antenna_switch\0".as_ptr()) as *const u8));
                break '__lbl_error;
            }
            (*(req)).vdev = vdev;
            (*(req)).mode = mode;
            (msg).bodyptr = ((req) as *mut core::ffi::c_void);
            (msg).callback = Some(tdls_process_cmd);
            (msg).flush_callback = Some(tdls_antenna_switch_flush_callback);
            (msg).r#type = (((20 as i32)) as u16);
            status = scheduler_post_message_debug((((51 as i32)) as u32), (0 as u32), (((72 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (1119 as i32), ((b"ucfg_tdls_antenna_switch\0".as_ptr()) as *const u8));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: post antenna switch msg fail\0".as_ptr()) as *const u8), ((b"ucfg_tdls_antenna_switch\0".as_ptr()) as *const u8));
                break '__lbl_dec_ref;
            }
            return status;
        } // label: dec_ref
        wlan_objmgr_vdev_release_ref(vdev, (((17 as i32)) as u32));
    } // label: error
    __qdf_mem_free(((req) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 1134
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_set_tdls_offchannel(mut vdev: *mut wlan_objmgr_vdev, mut offchannel: i32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut msg: scheduler_msg = core::mem::zeroed::<scheduler_msg>();
    let mut req: *mut tdls_set_offchannel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_set_offchannel);
    '__lbl_free: {
        '__lbl_dec_ref: {
            status = (0 as u32);
            msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
            req = ((__qdf_mem_malloc((24u64), ((b"ucfg_set_tdls_offchannel\0".as_ptr()) as *const u8), (((1141 as i32)) as u32))) as *mut tdls_set_offchannel);
            if (!(!(req).is_null())) {
                return (((2 as i32)) as u32);
            }
            status = wlan_objmgr_vdev_try_get_ref(vdev, (((17 as i32)) as u32));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: can't get vdev\0".as_ptr()) as *const u8), ((b"ucfg_set_tdls_offchannel\0".as_ptr()) as *const u8));
                break '__lbl_free;
            }
            (*(req)).offchannel = ((offchannel) as u16);
            (*(req)).vdev = vdev;
            (*(req)).callback = Some(wlan_tdls_offchan_parms_callback);
            (msg).bodyptr = ((req) as *mut core::ffi::c_void);
            (msg).callback = Some(tdls_process_cmd);
            (msg).r#type = (((21 as i32)) as u16);
            (msg).flush_callback = Some(ucfg_tdls_post_msg_flush_cb);
            status = scheduler_post_message_debug((((51 as i32)) as u32), (0 as u32), (((72 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (1159 as i32), ((b"ucfg_set_tdls_offchannel\0".as_ptr()) as *const u8));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: post set tdls offchannel msg fail\0".as_ptr()) as *const u8), ((b"ucfg_set_tdls_offchannel\0".as_ptr()) as *const u8));
                break '__lbl_dec_ref;
            }
            return status;
        } // label: dec_ref
        wlan_objmgr_vdev_release_ref(vdev, (((17 as i32)) as u32));
    } // label: free
    __qdf_mem_free(((req) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 1175
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_set_tdls_offchan_mode(mut vdev: *mut wlan_objmgr_vdev, mut offchanmode: i32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut msg: scheduler_msg = core::mem::zeroed::<scheduler_msg>();
    let mut req: *mut tdls_set_offchanmode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_set_offchanmode);
    '__lbl_free: {
        '__lbl_dec_ref: {
            status = (0 as u32);
            msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
            req = ((__qdf_mem_malloc((24u64), ((b"ucfg_set_tdls_offchan_mode\0".as_ptr()) as *const u8), (((1182 as i32)) as u32))) as *mut tdls_set_offchanmode);
            if (!(!(req).is_null())) {
                return (((2 as i32)) as u32);
            }
            status = wlan_objmgr_vdev_try_get_ref(vdev, (((17 as i32)) as u32));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: can't get vdev\0".as_ptr()) as *const u8), ((b"ucfg_set_tdls_offchan_mode\0".as_ptr()) as *const u8));
                break '__lbl_free;
            }
            (*(req)).offchan_mode = ((offchanmode) as u8);
            (*(req)).vdev = vdev;
            (*(req)).callback = Some(wlan_tdls_offchan_parms_callback);
            (msg).bodyptr = ((req) as *mut core::ffi::c_void);
            (msg).callback = Some(tdls_process_cmd);
            (msg).r#type = (((22 as i32)) as u16);
            (msg).flush_callback = Some(ucfg_tdls_post_msg_flush_cb);
            status = scheduler_post_message_debug((((51 as i32)) as u32), (0 as u32), (((72 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (1200 as i32), ((b"ucfg_set_tdls_offchan_mode\0".as_ptr()) as *const u8));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: post set offchanmode msg fail\0".as_ptr()) as *const u8), ((b"ucfg_set_tdls_offchan_mode\0".as_ptr()) as *const u8));
                break '__lbl_dec_ref;
            }
            return status;
        } // label: dec_ref
        wlan_objmgr_vdev_release_ref(vdev, (((17 as i32)) as u32));
    } // label: free
    __qdf_mem_free(((req) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 1216
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_set_tdls_secoffchanneloffset(mut vdev: *mut wlan_objmgr_vdev, mut offchanoffset: i32) -> u32 {
    let mut status: i32 = 0 as i32;
    let mut msg: scheduler_msg = core::mem::zeroed::<scheduler_msg>();
    let mut req: *mut tdls_set_secoffchanneloffset = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_set_secoffchanneloffset);
    '__lbl_free: {
        '__lbl_dec_ref: {
            status = (0 as i32);
            msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
            req = ((__qdf_mem_malloc((24u64), ((b"ucfg_set_tdls_secoffchanneloffset\0".as_ptr()) as *const u8), (((1223 as i32)) as u32))) as *mut tdls_set_secoffchanneloffset);
            if (!(!(req).is_null())) {
                return (((2 as i32)) as u32);
            }
            status = ((wlan_objmgr_vdev_try_get_ref(vdev, (((17 as i32)) as u32))) as i32);
            if (((0 as i32)) != (status)) {
                qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: can't get vdev\0".as_ptr()) as *const u8), ((b"ucfg_set_tdls_secoffchanneloffset\0".as_ptr()) as *const u8));
                break '__lbl_free;
            }
            (*(req)).offchan_offset = offchanoffset;
            (*(req)).vdev = vdev;
            (*(req)).callback = Some(wlan_tdls_offchan_parms_callback);
            (msg).bodyptr = ((req) as *mut core::ffi::c_void);
            (msg).callback = Some(tdls_process_cmd);
            (msg).r#type = (((23 as i32)) as u16);
            (msg).flush_callback = Some(ucfg_tdls_post_msg_flush_cb);
            status = ((scheduler_post_message_debug((((51 as i32)) as u32), (0 as u32), (((72 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (1241 as i32), ((b"ucfg_set_tdls_secoffchanneloffset\0".as_ptr()) as *const u8))) as i32);
            if (((0 as i32)) != (status)) {
                qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: post set secoffchan offset msg fail\0".as_ptr()) as *const u8), ((b"ucfg_set_tdls_secoffchanneloffset\0".as_ptr()) as *const u8));
                break '__lbl_dec_ref;
            }
            return ((status) as u32);
        } // label: dec_ref
        wlan_objmgr_vdev_release_ref(vdev, (((17 as i32)) as u32));
    } // label: free
    __qdf_mem_free(((req) as *mut core::ffi::c_void));
    return ((status) as u32);
    0 as u32
}

// source line 1256
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_tdls_get_mlo_vdev(mut vdev: *mut wlan_objmgr_vdev, mut index: u8, mut dbg_id: u32) -> *mut wlan_objmgr_vdev {
    return wlan_tdls_get_mlo_vdev(vdev, index, dbg_id);
}

// source line 1263
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_tdls_release_mlo_vdev(mut vdev: *mut wlan_objmgr_vdev, mut dbg_id: u32) {
    wlan_tdls_release_mlo_vdev(vdev, dbg_id);
    return;
}

// source line 1269
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_tdls_discovery_on_going(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut tdls_soc: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut count: u8 = 0 as u8;
    tdls_soc = wlan_vdev_get_tdls_soc_obj(vdev);
    if (!(!(tdls_soc).is_null())) {
        return ((0 as i32)) != 0;
    }
    count = ((qdf_atomic_read((((&raw mut (*(tdls_soc)).timer_cnt)) as *mut atomic_t))) as u8);
    __qdf_trace_noop((0 as u32), ((b"discovery req timer count %d\0".as_ptr()) as *const u8), ((count) as i32));
    return ((if (((count) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
}

// source line 1283
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_tdls_set_rssi(mut vdev: *mut wlan_objmgr_vdev, mut mac: *mut u8, mut rssi: i8) -> u32 {
    return tdls_set_rssi(vdev, mac, rssi);
}

// source line 1289
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_tdls_notify_connect_failure(mut psoc: *mut wlan_objmgr_psoc) {
    tdls_notify_decrement_session(psoc);
    return;
}

// source line 1294
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_get_tdls_conn_peer_count(mut vdev: *mut wlan_objmgr_vdev) -> u16 {
    return tdls_get_connected_peer_count_from_vdev(vdev);
}

// source line 1299
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_get_tdls_vdev(mut psoc: *mut wlan_objmgr_psoc, mut dbg_id: u32) -> *mut wlan_objmgr_vdev {
    return tdls_get_vdev(psoc, dbg_id);
}

// source line 1305
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_tdls_check_is_tdls_allowed(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    return tdls_check_is_tdls_allowed(vdev);
}

// source line 1310
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_tdls_set_user_tdls_enable(mut vdev: *mut wlan_objmgr_vdev, mut is_user_tdls_enable: bool) {
    tdls_set_user_tdls_enable(vdev, is_user_tdls_enable);
    return;
}

// source line 1316
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_tdls_is_vdev_allowed_to_tx(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    return tdls_is_vdev_allowed_to_tx(vdev);
}

// source line 1321
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ucfg_tdls_is_key_install_allowed(mut vdev: *mut wlan_objmgr_vdev, mut mac_addr: *mut qdf_mac_addr) -> bool {
    return wlan_tdls_is_key_install_allowed(vdev, mac_addr);
}

