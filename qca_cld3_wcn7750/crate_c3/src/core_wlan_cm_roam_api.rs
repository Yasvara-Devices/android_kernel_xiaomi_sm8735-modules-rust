// ===========================================================================
// LAYER 1: Module Core Logic — wlan_cm_roam_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/connection_mgr/dispatcher/src/wlan_cm_roam_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 54
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_enable_roaming_on_connected_sta(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8) -> u32 {
    let mut op_ch_freq_list: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut vdev_id_list: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut sta_vdev_id: u32 = (((255 as i32)) as u32);
    let mut count: u32 = 0 as u32;
    let mut idx: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    sta_vdev_id = ((policy_mgr_get_roam_enabled_sta_session_id(psoc, vdev_id)) as u32);
    if ((sta_vdev_id) != ((((255 as i32)) as u32))) {
        return (((16 as i32)) as u32);
    }
    count = policy_mgr_get_mode_specific_conn_info(psoc, (((&raw mut (op_ch_freq_list))) as *mut u32), (((&raw mut (vdev_id_list))) as *mut u8), (0 as u32));
    if (!((count) != 0)) {
        return (((16 as i32)) as u32);
    }
    {
        idx = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((idx) < (count))) { break '__kf_loop_1; }
            if (((((((*((((&raw mut (vdev_id_list))) as *mut u8)).wrapping_offset((idx) as isize))) as i32)) != (((vdev_id) as i32)))) && ((mlme_get_roam_trigger_bitmap(psoc, (*((((&raw mut (vdev_id_list))) as *mut u8)).wrapping_offset((idx) as isize)))) != 0)) {
                sta_vdev_id = (((*((((&raw mut (vdev_id_list))) as *mut u8)).wrapping_offset((idx) as isize))) as u32);
                break '__kf_loop_1;
            }
        }
    }
    if ((sta_vdev_id) == ((((255 as i32)) as u32))) {
        return (((16 as i32)) as u32);
    }
    if mlo_check_is_given_vdevs_on_same_mld(psoc, ((sta_vdev_id) as u8), vdev_id) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"RSO_CFG: vdev:%d , vdev:%d are on same MLD skip RSO enable\0".as_ptr()) as *const u8), sta_vdev_id, ((vdev_id) as i32));
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((104 as i32)) as u32), ((b"ROAM: Enabling roaming on vdev[%d]\0".as_ptr()) as *const u8), sta_vdev_id);
    return cm_roam_state_change(pdev, ((sta_vdev_id) as u8), (((2 as i32)) as u32), (((40 as i32)) as u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut bool), ((0 as i32)) != 0);
}

// source line 106
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_roam_state_change(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut requested_state: u32, mut reason: u8) -> u32 {
    return cm_roam_state_change(pdev, vdev_id, requested_state, reason, (core::ptr::null_mut::<core::ffi::c_void>() as *mut bool), ((0 as i32)) != 0);
}

// source line 115
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_roam_send_rso_cmd(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut rso_command: u8, mut reason: u8) -> u32 {
    return cm_roam_send_rso_cmd(psoc, vdev_id, rso_command, reason);
}

// source line 122
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_handle_sta_sta_roaming_enablement(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) {
    cm_handle_sta_sta_roaming_enablement(psoc, vdev_id);
    return;
}

// source line 129
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_roam_update_cfg(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut reason: u8) -> u32 {
    if (!(((mlme_get_roam_state(psoc, vdev_id)) == ((((2 as i32)) as u32))))) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Update cfg received while ROAM RSO not started\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return cm_roam_send_rso_cmd(psoc, vdev_id, (((4 as i32)) as u8), reason);
}

// source line 144
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_update_associated_ch_info(mut vdev: *mut wlan_objmgr_vdev, mut is_update: bool) {
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    let mut des_chan: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut assoc_chan_info: *mut assoc_channel_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut assoc_channel_info);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut ch_width: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut band_mask: u8 = 0 as u8;
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid pdev\0".as_ptr()) as *const u8), ((b"cm_update_associated_ch_info\0".as_ptr()) as *const u8));
        return;
    }
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        return;
    }
    assoc_chan_info = (((&raw mut ((*(mlme_priv)).connect_info).assoc_chan_info)) as *mut assoc_channel_info);
    if (!(is_update)) {
        (*(assoc_chan_info)).assoc_ch_width = (((8 as i32)) as u32);
        return;
    }
    des_chan = wlan_vdev_mlme_get_des_chan(vdev);
    if (!(!(des_chan).is_null())) {
        return;
    }
    status = wlan_mlme_get_sta_ch_width(vdev, (((&raw mut (ch_width))) as *mut u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32));
    if (((0 as u32)) != (status)) {
        (*(assoc_chan_info)).assoc_ch_width = (*(des_chan)).ch_width;
    } else {
        (*(assoc_chan_info)).assoc_ch_width = ch_width;
    }
    if (((((wlan_reg_is_24ghz_ch_freq((((*(des_chan)).ch_freq) as u32))) as i32)) != 0) && ((((*(des_chan)).ch_width) == ((((1 as i32)) as u32))))) {
        if (((*(des_chan)).ch_cfreq1) == ((((((((*(des_chan)).ch_freq) as i32)).wrapping_add((10 as i32)))) as u32))) {
            (*(assoc_chan_info)).sec_2g_freq = (((((((*(des_chan)).ch_freq) as i32)).wrapping_add((20 as i32)))) as u32);
        }
        if (((*(des_chan)).ch_cfreq1) == ((((((((*(des_chan)).ch_freq) as i32)).wrapping_sub((10 as i32)))) as u32))) {
            (*(assoc_chan_info)).sec_2g_freq = (((((((*(des_chan)).ch_freq) as i32)).wrapping_sub((20 as i32)))) as u32);
        }
    } else {
        if (((*(des_chan)).ch_width) == ((((7 as i32)) as u32))) {
            if wlan_reg_is_6ghz_chan_freq((*(des_chan)).ch_freq) {
                band_mask = (((4 as u64)) as u8);
            } else {
                band_mask = (((2 as u64)) as u8);
            }
            (*(assoc_chan_info)).cen320_freq = wlan_reg_chan_band_to_freq(pdev, (*(des_chan)).ch_freq_seg2, band_mask);
            __qdf_trace_noop((((104 as i32)) as u32), ((b"ch_freq_seg2: %d, cen320_freq: %d\0".as_ptr()) as *const u8), (((*(des_chan)).ch_freq_seg2) as i32), (*(assoc_chan_info)).cen320_freq);
        }
    }
    __qdf_trace_noop((((104 as i32)) as u32), ((b"ch width :%d, ch_freq:%d, ch_cfreq1:%d, sec_2g_freq:%d\0".as_ptr()) as *const u8), (*(assoc_chan_info)).assoc_ch_width, (((*(des_chan)).ch_freq) as i32), (*(des_chan)).ch_cfreq1, (*(assoc_chan_info)).sec_2g_freq);
}

// source line 215
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_roam_get_requestor_string(mut requestor: u32) -> *mut u8 {
    match ((requestor) as i128) {
        1 => '__kf_sw_1: {
            return ((b"SAP start\0".as_ptr()) as *mut u8);
        },
        2 => '__kf_sw_1: {
            return ((b"CSA\0".as_ptr()) as *mut u8);
        },
        4 => '__kf_sw_1: {
            return ((b"STA connection\0".as_ptr()) as *mut u8);
        },
        8 => '__kf_sw_1: {
            return ((b"SAP Ch switch\0".as_ptr()) as *mut u8);
        },
        16 => '__kf_sw_1: {
            return ((b"NDP connection\0".as_ptr()) as *mut u8);
        },
        32 => '__kf_sw_1: {
            return ((b"Set PCL\0".as_ptr()) as *mut u8);
        },
        64 => '__kf_sw_1: {
            return ((b"Set Link\0".as_ptr()) as *mut u8);
        },
        _ => '__kf_sw_1: {
            return ((b"No requestor\0".as_ptr()) as *mut u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)
}

// source line 239
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_rso_set_roam_trigger(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut trigger: *mut wlan_roam_triggers) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    '__lbl_release_ref: {
        vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, vdev_id, (((77 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_rso_set_roam_trigger\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        status = cm_roam_acquire_lock(vdev);
        if (((0 as u32)) != (status)) {
            break '__lbl_release_ref;
        }
        status = cm_rso_set_roam_trigger(pdev, vdev_id, trigger);
        cm_roam_release_lock(vdev);
    } // label: release_ref
    wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
    return status;
    0 as u32
}

// source line 266
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_disable_rso(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut requestor: u32, mut reason: u8) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    let mut status: u32 = 0 as u32;
    let mut disable_reason: u8 = (((48 as i32)) as u8);
    if ((((((reason) as i32)) == ((48 as i32)))) && ((requestor) != 0)) {
        mlme_set_rso_disabled_bitmap(psoc, vdev_id, requestor, ((0 as i32)) != 0);
    }
    if ((((reason) as i32)) == ((56 as i32))) {
        disable_reason = (((56 as i32)) as u8);
    }
    __qdf_trace_noop((((104 as i32)) as u32), ((b"ROAM_CONFIG: vdev[%d] Disable roaming - requestor:%s\0".as_ptr()) as *const u8), ((vdev_id) as i32), cm_roam_get_requestor_string(requestor));
    status = cm_roam_state_change(pdev, vdev_id, (((3 as i32)) as u32), disable_reason, (core::ptr::null_mut::<core::ffi::c_void>() as *mut bool), ((0 as i32)) != 0);
    return status;
}

// source line 289
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_enable_rso(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut requestor: u32, mut reason: u8) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    let mut status: u32 = 0 as u32;
    let mut enable_reason: u8 = (((43 as i32)) as u8);
    if ((((((reason) as i32)) == ((43 as i32)))) && ((requestor) != 0)) {
        mlme_set_rso_disabled_bitmap(psoc, vdev_id, requestor, ((1 as i32)) != 0);
    }
    if ((((reason) as i32)) == ((56 as i32))) {
        enable_reason = (((56 as i32)) as u8);
    }
    __qdf_trace_noop((((104 as i32)) as u32), ((b"ROAM_CONFIG: vdev[%d] Enable roaming - requestor:%s\0".as_ptr()) as *const u8), ((vdev_id) as i32), cm_roam_get_requestor_string(requestor));
    status = cm_roam_state_change(pdev, vdev_id, (((2 as i32)) as u32), enable_reason, (core::ptr::null_mut::<core::ffi::c_void>() as *mut bool), ((0 as i32)) != 0);
    return status;
}

// source line 312
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_host_roam_in_progress(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> bool {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut host_roam_in_progress: bool = ((0 as i32)) != 0;
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((77 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL for vdev %d\0".as_ptr()) as *const u8), ((b"wlan_cm_host_roam_in_progress\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return host_roam_in_progress;
    }
    if (((((wlan_cm_is_vdev_roam_preauth_state(vdev)) as i32)) != 0) || ((((wlan_cm_is_vdev_roam_reassoc_state(vdev)) as i32)) != 0)) {
        host_roam_in_progress = ((1 as i32)) != 0;
    }
    wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
    return host_roam_in_progress;
}

// source line 334
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_roaming_in_progress(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8) -> bool {
    let mut roaming_in_progress: bool = false;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut opmode: u32 = 0 as u32;
    '__lbl_exit: {
        roaming_in_progress = ((0 as i32)) != 0;
        vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, vdev_id, (((77 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            return roaming_in_progress;
        }
        opmode = wlan_vdev_mlme_get_opmode(vdev);
        if ((((opmode) != ((0 as u32)))) && (((opmode) != ((((2 as i32)) as u32))))) {
            break '__lbl_exit;
        }
        roaming_in_progress = wlan_cm_is_vdev_roaming(vdev);
    } // label: exit
    wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
    return roaming_in_progress;
    false
}

// source line 357
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_roam_stop_req(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut reason: u8) -> u32 {
    return cm_roam_stop_req(psoc, vdev_id, reason, (core::ptr::null_mut::<core::ffi::c_void>() as *mut bool), ((0 as i32)) != 0);
}

// source line 363
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_same_band_sta_allowed(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut dual_sta_policy: *mut dual_sta_policy = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dual_sta_policy);
    if (!(wlan_mlme_get_dual_sta_roaming_enabled(psoc))) {
        return ((1 as i32)) != 0;
    }
    mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_cm_same_band_sta_allowed\0".as_ptr()) as *const u8), (((371 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return ((1 as i32)) != 0;
    }
    dual_sta_policy = (((&raw mut (((*(mlme_obj)).cfg).gen).dual_sta_policy)) as *mut dual_sta_policy);
    if (((((((*(dual_sta_policy)).primary_vdev_id) as i32)) != ((255 as i32)))) && ((((((*(dual_sta_policy)).concurrent_sta_policy) as i32)) == ((0 as i32))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 386
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_send_roam_linkspeed_state(mut msg: *mut scheduler_msg) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut link_speed_cfg: *mut roam_link_speed_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut roam_link_speed_cfg);
    let mut roam_link_speed_cfg: roam_disable_cfg = core::mem::zeroed::<roam_disable_cfg>();
    if (((!(!(msg).is_null()))) || ((!(!((*(msg)).bodyptr).is_null())))) {
        return (((16 as i32)) as u32);
    }
    link_speed_cfg = (((*(msg)).bodyptr) as *mut roam_link_speed_cfg);
    (roam_link_speed_cfg).vdev_id = (*(link_speed_cfg)).vdev_id;
    (roam_link_speed_cfg).cfg = (*(link_speed_cfg)).is_link_speed_good;
    status = wlan_cm_tgt_send_roam_linkspeed_state((*(link_speed_cfg)).psoc, (((&raw mut (roam_link_speed_cfg))) as *mut roam_disable_cfg));
    __qdf_mem_free(((link_speed_cfg) as *mut core::ffi::c_void));
    return status;
}

// source line 405
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_roam_link_speed_update(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut is_link_speed_good: bool) {
    let mut qdf_status: u32 = 0 as u32;
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut link_speed_cfg: *mut roam_link_speed_cfg = ((__qdf_mem_malloc((16u64), ((b"wlan_cm_roam_link_speed_update\0".as_ptr()) as *const u8), (((413 as i32)) as u32))) as *mut roam_link_speed_cfg);
    if (!(!(link_speed_cfg).is_null())) {
        return;
    }
    (*(link_speed_cfg)).psoc = psoc;
    (*(link_speed_cfg)).vdev_id = vdev_id;
    (*(link_speed_cfg)).is_link_speed_good = ((is_link_speed_good) as u8);
    (msg).bodyptr = ((link_speed_cfg) as *mut core::ffi::c_void);
    (msg).callback = Some(wlan_cm_send_roam_linkspeed_state);
    qdf_status = scheduler_post_message_debug((((31 as i32)) as u32), (((72 as i32)) as u32), (((72 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (426 as i32), ((b"wlan_cm_roam_link_speed_update\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (qdf_status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: post msg failed\0".as_ptr()) as *const u8), ((b"wlan_cm_roam_link_speed_update\0".as_ptr()) as *const u8));
        __qdf_mem_free(((link_speed_cfg) as *mut core::ffi::c_void));
    }
}

// source line 434
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_is_linkspeed_roam_trigger_supported(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Invalid WMI handle\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return wmi_service_enabled(wmi_handle, (((283 as i32)) as u32));
}

// source line 450
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_fw_roam_abort_req(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    return cm_fw_roam_abort_req(psoc, vdev_id);
}

// source line 455
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_get_roam_band_value(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut config: cm_roam_values_copy = core::mem::zeroed::<cm_roam_values_copy>();
    let mut band_mask: u32 = 0 as u32;
    wlan_cm_roam_cfg_get_value(psoc, wlan_vdev_get_id(vdev), (((27 as i32)) as u32), (((&raw mut (config))) as *mut cm_roam_values_copy));
    band_mask = (config).uint_value;
    __qdf_trace_noop((((104 as i32)) as u32), ((b"[ROAM BAND] band mask:%d\0".as_ptr()) as *const u8), band_mask);
    return band_mask;
}

// source line 469
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_roam_activate_pcl_per_vdev(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut pcl_per_vdev: bool) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((2 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_roam_activate_pcl_per_vdev\0".as_ptr()) as *const u8));
        return;
    }
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_roam_activate_pcl_per_vdev\0".as_ptr()) as *const u8));
        wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
        return;
    }
    wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
    ((*(mlme_priv)).cm_roam).pcl_vdev_cmd_active = pcl_per_vdev;
    __qdf_trace_noop((((104 as i32)) as u32), ((b"CM_ROAM: vdev[%d] SET PCL cmd level - [%s]\0".as_ptr()) as *const u8), ((vdev_id) as i32), (if (((pcl_per_vdev) as i32)) != 0 { ((b"VDEV\0".as_ptr()) as *mut u8) } else { ((b"PDEV\0".as_ptr()) as *mut u8) }));
}

// source line 497
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_roam_is_pcl_per_vdev_active(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> bool {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((2 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_roam_is_pcl_per_vdev_active\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_roam_is_pcl_per_vdev_active\0".as_ptr()) as *const u8));
        wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
        return ((0 as i32)) != 0;
    }
    wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
    return ((*(mlme_priv)).cm_roam).pcl_vdev_cmd_active;
}

// source line 537
unsafe extern "C" fn wlan_cm_dual_sta_is_freq_allowed(mut psoc: *mut wlan_objmgr_psoc, mut freq: u32, mut connected_sta_freq_list: *mut u32, mut sta_count: u32) -> bool {
    let mut i: u8 = 0 as u8;
    if (((((!(!(connected_sta_freq_list).is_null()))) || ((!((sta_count) != 0))))) || ((((wlan_mlme_support_non_dbs_dual_sta_roaming(psoc)) as i32)) != 0)) {
        return ((1 as i32)) != 0;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (sta_count))) { break '__kf_loop_1; }
            if (((*(connected_sta_freq_list).wrapping_offset((i) as isize))) == (freq)) {
                return ((1 as i32)) != 0;
            }
            if (!(policy_mgr_2_freq_always_on_same_mac(psoc, freq, (*(connected_sta_freq_list).wrapping_offset((i) as isize))))) {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 562
unsafe extern "C" fn wlan_cm_get_disable_ml_sta_for_roam_check(mut psoc: *mut wlan_objmgr_psoc, mut op_ch_freq_list: *mut u32, mut vdev_id_list: *mut u8, mut list_max_size: u32) -> u8 {
    let mut disabled_count: u8 = 0 as u8;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut force_state: ml_link_force_state = { let mut __init: ml_link_force_state = core::mem::zeroed();
__init.force_active_bitmap = (0 as u16);
__init };
    let mut disabled_vdev_id: u8 = 0 as u8;
    let mut link_id: u8 = 0 as u8;
    disabled_count = ((policy_mgr_get_disabled_ml_links_count(psoc, op_ch_freq_list, vdev_id_list, list_max_size)) as u8);
    if (!((disabled_count) != 0)) {
        return (0 as u8);
    }
    disabled_vdev_id = (*(vdev_id_list).wrapping_offset(((0 as i32)) as isize));
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, disabled_vdev_id, (((24 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid vdev for id %d\0".as_ptr()) as *const u8), ((b"wlan_cm_get_disable_ml_sta_for_roam_check\0".as_ptr()) as *const u8), ((disabled_vdev_id) as i32));
        return (0 as u8);
    }
    ml_nlink_get_curr_force_state(psoc, vdev, (((&raw mut (force_state))) as *mut ml_link_force_state));
    link_id = wlan_vdev_get_link_id(vdev);
    wlan_objmgr_vdev_release_ref(vdev, (((24 as i32)) as u32));
    if ((((((force_state).force_inactive_bitmap) as i32)) & ((((1 as i32)) << ((((link_id) as i32)) as u32))))) != 0 {
        disabled_count = (0 as u8);
    }
    return disabled_count;
}

// source line 613
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_dual_sta_roam_update_connect_channels(mut psoc: *mut wlan_objmgr_psoc, mut filter: *mut scan_filter) {
    let mut i: u32 = 0 as u32;
    let mut num_channels: u32 = (0 as u32);
    let mut channel_list: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut is_ch_allowed: bool = false;
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut mlme_cfg: *mut wlan_mlme_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_cfg);
    let mut dual_sta_policy: *mut dual_sta_policy = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dual_sta_policy);
    let mut buff_len: u32 = 0 as u32;
    let mut chan_buff: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u32 = (0 as u32);
    let mut sta_count: u32 = 0 as u32;
    let mut disabled_sta_count: u32 = (0 as u32);
    let mut op_ch_freq_list: [u32; 4] = { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut vdev_id_list: [u8; 4] = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    (*(filter)).num_of_channels = (0 as u16);
    sta_count = policy_mgr_get_mode_specific_conn_info(psoc, (((&raw mut (op_ch_freq_list))) as *mut u32), (((&raw mut (vdev_id_list))) as *mut u8), (0 as u32));
    if (((((policy_mgr_is_mlo_sta_present(psoc)) as i32)) != 0) && (((((sta_count) as u64)) < ((4 as u64))))) {
        disabled_sta_count = ((wlan_cm_get_disable_ml_sta_for_roam_check(psoc, (((((((&raw mut (op_ch_freq_list))) as *mut u32)).wrapping_offset((sta_count) as isize))) as *mut u32), (((((((&raw mut (vdev_id_list))) as *mut u8)).wrapping_offset((sta_count) as isize))) as *mut u8), (((((4 as u64)).wrapping_sub(((sta_count) as u64)))) as u32))) as u32);
        { let __old = sta_count; let __nv = __old.wrapping_add(disabled_sta_count); sta_count = __nv; __nv };
    }
    if (!((sta_count) != 0)) {
        return;
    }
    mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_cm_dual_sta_roam_update_connect_channels\0".as_ptr()) as *const u8), (((649 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return;
    }
    dual_sta_policy = (((&raw mut (((*(mlme_obj)).cfg).gen).dual_sta_policy)) as *mut dual_sta_policy);
    mlme_cfg = (((&raw mut (*(mlme_obj)).cfg)) as *mut wlan_mlme_cfg);
    __qdf_trace_noop((((104 as i32)) as u32), ((b"sta_count %d disabled_sta_count %d, primary vdev is %d dual sta roaming enabled %d policy %d\0".as_ptr()) as *const u8), sta_count, disabled_sta_count, (((*(dual_sta_policy)).primary_vdev_id) as i32), ((wlan_mlme_get_dual_sta_roaming_enabled(psoc)) as i32), (((*(dual_sta_policy)).concurrent_sta_policy) as i32));
    if (!(wlan_mlme_get_dual_sta_roaming_enabled(psoc))) {
        return;
    }
    if wlan_mlme_is_primary_interface_configured(psoc) {
        return;
    }
    if (((((policy_mgr_is_mlo_sta_present(psoc)) as i32)) != 0) && (((sta_count) > ((((1 as i32)) as u32))))) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Multi link mlo sta present, freq %d %d\0".as_ptr()) as *const u8), (*((((&raw mut (op_ch_freq_list))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (op_ch_freq_list))) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
        if (!(policy_mgr_2_freq_always_on_same_mac(psoc, (*((((&raw mut (op_ch_freq_list))) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (op_ch_freq_list))) as *mut u32)).wrapping_offset(((1 as i32)) as isize))))) {
            return;
        }
    }
    num_channels = ((*(mlme_cfg)).reg).valid_channel_list_num;
    channel_list = (((&raw mut ((*(mlme_cfg)).reg).valid_channel_freq_list)) as *mut u32);
    buff_len = ((((num_channels).wrapping_mul((((5 as i32)) as u32)))).wrapping_add((((1 as i32)) as u32)));
    chan_buff = ((__qdf_mem_malloc(((buff_len) as u64), ((b"wlan_cm_dual_sta_roam_update_connect_channels\0".as_ptr()) as *const u8), (((720 as i32)) as u32))) as *mut u8);
    if (!(!(chan_buff).is_null())) {
        return;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_channels))) { break '__kf_loop_1; }
            is_ch_allowed = wlan_cm_dual_sta_is_freq_allowed(psoc, (*(channel_list).wrapping_offset((i) as isize)), (((((((&raw mut (op_ch_freq_list))) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32), sta_count);
            if (!(is_ch_allowed)) {
                continue '__kf_loop_1;
            }
            (*((((&raw mut (*(filter)).chan_freq_list)) as *mut u32)).wrapping_offset(((*(filter)).num_of_channels) as isize)) = (*(channel_list).wrapping_offset((i) as isize));
            { let __lp = ((&raw mut (*(filter)).num_of_channels)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            { let __old = len; let __nv = __old.wrapping_add(((scnprintf((chan_buff).wrapping_offset((len) as isize), ((((buff_len).wrapping_sub(len))) as u64), ((b"%d \0".as_ptr()) as *const u8), (*(channel_list).wrapping_offset((i) as isize)))) as u32)); len = __nv; __nv };
        }
    }
    if ((*(filter)).num_of_channels) != 0 {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Freq list (%d): %s\0".as_ptr()) as *const u8), (((*(filter)).num_of_channels) as i32), chan_buff);
    }
    __qdf_mem_free(((chan_buff) as *mut core::ffi::c_void));
}

// source line 748
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_roam_set_vendor_btm_params(mut psoc: *mut wlan_objmgr_psoc, mut param: *mut wlan_cm_roam_vendor_btm_params) {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_cm_roam_set_vendor_btm_params\0".as_ptr()) as *const u8), (((753 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return;
    }
    qdf_mem_copy((((((&raw mut (((*(mlme_obj)).cfg).lfr).vendor_btm_param)) as *mut wlan_cm_roam_vendor_btm_params)) as *mut core::ffi::c_void), ((param) as *const core::ffi::c_void), (((24u64)) as u32));
}

// source line 762
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_roam_get_vendor_btm_params(mut psoc: *mut wlan_objmgr_psoc, mut param: *mut wlan_cm_roam_vendor_btm_params) {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_cm_roam_get_vendor_btm_params\0".as_ptr()) as *const u8), (((767 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return;
    }
    qdf_mem_copy(((param) as *mut core::ffi::c_void), (((((&raw mut (((*(mlme_obj)).cfg).lfr).vendor_btm_param)) as *mut wlan_cm_roam_vendor_btm_params)) as *const core::ffi::c_void), (((24u64)) as u32));
}

// source line 775
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_set_psk_pmk(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut psk_pmk: *mut u8, mut pmk_len: u8) {
    static mut rso_cfg: *mut rso_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_config);
    let mut vdev: *mut wlan_objmgr_vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, vdev_id, (((77 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return;
    }
    rso_cfg = wlan_cm_get_rso_config_fl(vdev, ((b"wlan_cm_set_psk_pmk\0".as_ptr()) as *const u8), (((787 as i32)) as u32));
    if (!(!(rso_cfg).is_null())) {
        wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
        return;
    }
    qdf_mem_zero((((((&raw mut (*(rso_cfg)).psk_pmk)) as *mut u8)) as *mut core::ffi::c_void), (((64u64)) as u32));
    if !(psk_pmk).is_null() {
        qdf_mem_copy((((((&raw mut (*(rso_cfg)).psk_pmk)) as *mut u8)) as *mut core::ffi::c_void), ((psk_pmk) as *const core::ffi::c_void), ((pmk_len) as u32));
    }
    (*(rso_cfg)).pmk_len = pmk_len;
    qdf_trace_hex_dump((((31 as i32)) as u32), (((8 as i32)) as u32), (((((&raw mut (*(rso_cfg)).psk_pmk)) as *mut u8)) as *mut core::ffi::c_void), (2 as i32));
    wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
}

// source line 803
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_get_psk_pmk(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut psk_pmk: *mut u8, mut pmk_len: *mut u8) {
    static mut rso_cfg: *mut rso_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_config);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if (((!(!(psk_pmk).is_null()))) || ((!(!(pmk_len).is_null())))) {
        return;
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, vdev_id, (((77 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_get_psk_pmk\0".as_ptr()) as *const u8));
        return;
    }
    rso_cfg = wlan_cm_get_rso_config_fl(vdev, ((b"wlan_cm_get_psk_pmk\0".as_ptr()) as *const u8), (((818 as i32)) as u32));
    if (!(!(rso_cfg).is_null())) {
        wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
        return;
    }
    qdf_mem_copy(((psk_pmk) as *mut core::ffi::c_void), (((((&raw mut (*(rso_cfg)).psk_pmk)) as *mut u8)) as *const core::ffi::c_void), (((*(rso_cfg)).pmk_len) as u32));
    (*(pmk_len)) = (*(rso_cfg)).pmk_len;
    wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
}

// source line 829
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_roam_get_score_delta_params(mut psoc: *mut wlan_objmgr_psoc, mut params: *mut wlan_roam_triggers) {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut i: u8 = 0 as u8;
    mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_cm_roam_get_score_delta_params\0".as_ptr()) as *const u8), (((835 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((20 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (*(params)).score_delta_param)) as *mut roam_trigger_score_delta)).wrapping_offset((i) as isize)) = (*((((&raw mut ((*(mlme_obj)).cfg).trig_score_delta)) as *mut roam_trigger_score_delta)).wrapping_offset((i) as isize));
        }
    }
}

// source line 845
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_roam_get_min_rssi_params(mut psoc: *mut wlan_objmgr_psoc, mut params: *mut wlan_roam_triggers) {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_cm_roam_get_min_rssi_params\0".as_ptr()) as *const u8), (((850 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return;
    }
    (*((((&raw mut (*(params)).min_rssi_params)) as *mut roam_trigger_min_rssi)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut ((*(mlme_obj)).cfg).trig_min_rssi)) as *mut roam_trigger_min_rssi)).wrapping_offset(((0 as i32)) as isize));
    (*((((&raw mut (*(params)).min_rssi_params)) as *mut roam_trigger_min_rssi)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut ((*(mlme_obj)).cfg).trig_min_rssi)) as *mut roam_trigger_min_rssi)).wrapping_offset(((1 as i32)) as isize));
    (*((((&raw mut (*(params)).min_rssi_params)) as *mut roam_trigger_min_rssi)).wrapping_offset(((2 as i32)) as isize)) = (*((((&raw mut ((*(mlme_obj)).cfg).trig_min_rssi)) as *mut roam_trigger_min_rssi)).wrapping_offset(((2 as i32)) as isize));
}

// source line 863
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_roam_cfg_get_value(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut roam_cfg_type: u32, mut dst_config: *mut cm_roam_values_copy) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = (0 as u32);
    let mut rso_cfg: *mut rso_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_config);
    let mut src_cfg: *mut rso_cfg_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_cfg_params);
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut rso_config: *mut rso_config_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_config_params);
    let mut lfr_cfg: *mut wlan_mlme_lfr_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_lfr_cfg);
    qdf_mem_zero(((dst_config) as *mut core::ffi::c_void), (((32u64)) as u32));
    mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_cm_roam_cfg_get_value\0".as_ptr()) as *const u8), (((877 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    rso_config = (((&raw mut (((*(mlme_obj)).cfg).lfr).rso_user_config)) as *mut rso_config_params);
    lfr_cfg = (((&raw mut ((*(mlme_obj)).cfg).lfr)) as *mut wlan_mlme_lfr_cfg);
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((2 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_roam_cfg_get_value\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    rso_cfg = wlan_cm_get_rso_config_fl(vdev, ((b"wlan_cm_roam_cfg_get_value\0".as_ptr()) as *const u8), (((891 as i32)) as u32));
    if (!(!(rso_cfg).is_null())) {
        wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
        return (((16 as i32)) as u32);
    }
    src_cfg = (((&raw mut (*(rso_cfg)).cfg_param)) as *mut rso_cfg_params);
    match ((roam_cfg_type) as i128) {
        0 => '__kf_sw_1: {
            (*(dst_config)).int_value = (((*(rso_cfg)).rescan_rssi_delta) as i32);
            break '__kf_sw_1;
        },
        31 => '__kf_sw_1: {
            (*(dst_config)).bool_value = (*(rso_cfg)).is_disable_btm;
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (*(dst_config)).uint_value = (((*(rso_cfg)).beacon_rssi_weight) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            (*(dst_config)).uint_value = (*(rso_cfg)).hi_rssi_scan_delay;
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            (*(dst_config)).uint_value = (((*(src_cfg)).empty_scan_refresh_period) as u32);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            (*(dst_config)).uint_value = (*(src_cfg)).min_chan_scan_time;
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            (*(dst_config)).uint_value = (*(src_cfg)).max_chan_scan_time;
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            (*(dst_config)).uint_value = (*(src_cfg)).neighbor_scan_period;
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            (*(dst_config)).uint_value = (*(src_cfg)).full_roam_scan_period;
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            (*(dst_config)).uint_value = (((*(src_cfg)).roam_rssi_diff) as u32);
            break '__kf_sw_1;
        },
        29 => '__kf_sw_1: {
            (*(dst_config)).uint_value = (((*(src_cfg)).roam_rssi_diff_6ghz) as u32);
            break '__kf_sw_1;
        },
        30 => '__kf_sw_1: {
            (*(dst_config)).uint_value = (((*(src_cfg)).roam_rssi_delta_6ghz_to_non_6ghz) as u32);
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            (*(dst_config)).uint_value = (((*(src_cfg)).neighbor_lookup_threshold) as u32);
            break '__kf_sw_1;
        },
        14 => '__kf_sw_1: {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"is_agg: %d, control_enable: %d, alert_rssi_th: %d\0".as_ptr()) as *const u8), (((*(rso_cfg)).is_aggressive_roaming_mode) as i32), (((*(rso_cfg)).roam_control_enable) as i32), (*(rso_config)).alert_rssi_threshold);
            if ((((((*(rso_cfg)).is_aggressive_roaming_mode) as i32)) != 0) && ((!((*(rso_cfg)).roam_control_enable)))) {
                (*(dst_config)).uint_value = (((*(lfr_cfg)).roam_aggre_threshold) as u32);
            } else {
                if ((*(rso_config)).alert_rssi_threshold) != 0 {
                    (*(dst_config)).uint_value = (((*(rso_config)).alert_rssi_threshold) as u32);
                } else {
                    (*(dst_config)).uint_value = (((*(src_cfg)).next_rssi_threshold) as u32);
                }
            }
            break '__kf_sw_1;
        },
        15 => '__kf_sw_1: {
            (*(dst_config)).uint_value = (((*(src_cfg)).roam_scan_n_probes) as u32);
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            (*(dst_config)).uint_value = (((*(src_cfg)).roam_scan_home_away_time) as u32);
            break '__kf_sw_1;
        },
        17 => '__kf_sw_1: {
            (*(dst_config)).uint_value = (((*(src_cfg)).neighbor_results_refresh_period) as u32);
            break '__kf_sw_1;
        },
        18 => '__kf_sw_1: {
            (*(dst_config)).bool_value = (*(rso_cfg)).roam_control_enable;
            break '__kf_sw_1;
        },
        19 => '__kf_sw_1: {
            (*(dst_config)).uint_value = (((*(rso_cfg)).uapsd_mask) as u32);
            break '__kf_sw_1;
        },
        20 => '__kf_sw_1: {
            (*(dst_config)).bool_value = (((*(rso_cfg)).mdid).mdie_present) != 0;
            (*(dst_config)).uint_value = ((((*(rso_cfg)).mdid).mobility_domain) as u32);
            break '__kf_sw_1;
        },
        21 => '__kf_sw_1: {
            (*(dst_config)).bool_value = (*(rso_cfg)).is_11r_assoc;
            break '__kf_sw_1;
        },
        22 => '__kf_sw_1: {
            (*(dst_config)).bool_value = (*(rso_cfg)).is_adaptive_11r_connection;
            break '__kf_sw_1;
        },
        23 => '__kf_sw_1: {
            (*(dst_config)).bool_value = (*(rso_cfg)).hs_20_ap;
            break '__kf_sw_1;
        },
        24 => '__kf_sw_1: {
            (*(dst_config)).uint_value = (*(rso_cfg)).mbo_oce_enabled_ap;
            break '__kf_sw_1;
        },
        25 => '__kf_sw_1: {
            (*(dst_config)).bool_value = (*(rso_cfg)).is_single_pmk;
            break '__kf_sw_1;
        },
        26 => '__kf_sw_1: {
            (*(dst_config)).int_value = (*(rso_cfg)).lost_link_rssi;
            break '__kf_sw_1;
        },
        27 => '__kf_sw_1: {
            (*(dst_config)).uint_value = (*(rso_cfg)).roam_band_bitmask;
            break '__kf_sw_1;
        },
        28 => '__kf_sw_1: {
            (*(dst_config)).uint_value = (*(src_cfg)).hi_rssi_scan_rssi_delta;
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            (*(dst_config)).bool_value = (*(rso_cfg)).roam_control_enable;
            break '__kf_sw_1;
        },
        32 => '__kf_sw_1: {
            (*(dst_config)).bool_value = (*(rso_cfg)).is_aggressive_roaming_mode;
            break '__kf_sw_1;
        },
        33 => '__kf_sw_1: {
            (*(dst_config)).uint_value = (((*(mlme_obj)).cfg).roam_scoring).aggre_min_roam_score_delta;
            break '__kf_sw_1;
        },
        34 => '__kf_sw_1: {
            (*(dst_config)).uint_value = (((*(mlme_obj)).cfg).roam_scoring).roam_aggre_score_delta;
            break '__kf_sw_1;
        },
        35 => '__kf_sw_1: {
            (*(dst_config)).int_value = (((((*(mlme_obj)).cfg).lfr).roam_aggre_scan_step_rssi) as i32);
            break '__kf_sw_1;
        },
        36 => '__kf_sw_1: {
            (*(dst_config)).uint_value = (((((*(mlme_obj)).cfg).lfr).roam_aggre_threshold) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid roam config requested:%d\0".as_ptr()) as *const u8), ((b"wlan_cm_roam_cfg_get_value\0".as_ptr()) as *const u8), roam_cfg_type);
            status = (((16 as i32)) as u32);
            break '__kf_sw_1;
        },
    }
    wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
    return status;
}

// source line 1031
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_set_disable_hi_rssi(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut value: bool) {
    static mut rso_cfg: *mut rso_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_config);
    let mut vdev: *mut wlan_objmgr_vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, vdev_id, (((77 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_set_disable_hi_rssi\0".as_ptr()) as *const u8));
        return;
    }
    rso_cfg = wlan_cm_get_rso_config_fl(vdev, ((b"wlan_cm_set_disable_hi_rssi\0".as_ptr()) as *const u8), (((1043 as i32)) as u32));
    if (!(!(rso_cfg).is_null())) {
        wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
        return;
    }
    (*(rso_cfg)).disable_hi_rssi = value;
    wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
}

// source line 1053
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_set_country_code(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut cc: *mut u8) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    static mut rso_cfg: *mut rso_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_config);
    '__lbl_release_vdev_ref: {
        vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, vdev_id, (((77 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_set_country_code\0".as_ptr()) as *const u8));
            return;
        }
        rso_cfg = wlan_cm_get_rso_config_fl(vdev, ((b"wlan_cm_set_country_code\0".as_ptr()) as *const u8), (((1065 as i32)) as u32));
        if (((!(!(rso_cfg).is_null()))) || ((!(!(cc).is_null())))) {
            break '__lbl_release_vdev_ref;
        }
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Country info from bcn IE:%c%c 0x%x\0".as_ptr()) as *const u8), (((*(cc).wrapping_offset(((0 as i32)) as isize))) as i32), (((*(cc).wrapping_offset(((1 as i32)) as isize))) as i32), (((*(cc).wrapping_offset(((2 as i32)) as isize))) as i32));
        qdf_mem_copy((((((&raw mut (*(rso_cfg)).country_code)) as *mut u8)) as *mut core::ffi::c_void), ((cc) as *const core::ffi::c_void), (((3 as i32)) as u32));
    } // label: release_vdev_ref
    wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
}

// source line 1077
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_get_country_code(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut cc: *mut u8) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = 0 as u32;
    static mut rso_cfg: *mut rso_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_config);
    '__lbl_release_vdev_ref: {
        status = (0 as u32);
        vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, vdev_id, (((77 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_get_country_code\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        rso_cfg = wlan_cm_get_rso_config_fl(vdev, ((b"wlan_cm_get_country_code\0".as_ptr()) as *const u8), (((1090 as i32)) as u32));
        if (((!(!(rso_cfg).is_null()))) || ((!(!(cc).is_null())))) {
            status = (((4 as i32)) as u32);
            break '__lbl_release_vdev_ref;
        }
        qdf_mem_copy(((cc) as *mut core::ffi::c_void), (((((&raw mut (*(rso_cfg)).country_code)) as *mut u8)) as *const core::ffi::c_void), (((3 as i32)) as u32));
    } // label: release_vdev_ref
    wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
    return status;
    0 as u32
}

// source line 1104
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_set_ese_assoc(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut value: bool) {
    static mut rso_cfg: *mut rso_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_config);
    let mut vdev: *mut wlan_objmgr_vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, vdev_id, (((77 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_set_ese_assoc\0".as_ptr()) as *const u8));
        return;
    }
    rso_cfg = wlan_cm_get_rso_config_fl(vdev, ((b"wlan_cm_set_ese_assoc\0".as_ptr()) as *const u8), (((1116 as i32)) as u32));
    if (!(!(rso_cfg).is_null())) {
        wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
        return;
    }
    (*(rso_cfg)).is_ese_assoc = value;
    wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
}

// source line 1126
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_get_ese_assoc(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8) -> bool {
    static mut rso_cfg: *mut rso_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_config);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut ese_assoc: bool = false;
    vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, vdev_id, (((77 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_get_ese_assoc\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    rso_cfg = wlan_cm_get_rso_config_fl(vdev, ((b"wlan_cm_get_ese_assoc\0".as_ptr()) as *const u8), (((1139 as i32)) as u32));
    if (!(!(rso_cfg).is_null())) {
        wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
        return ((0 as i32)) != 0;
    }
    ese_assoc = (*(rso_cfg)).is_ese_assoc;
    wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
    return ese_assoc;
}

// source line 1153
unsafe extern "C" fn cm_roam_update_cfg(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut reason: u8) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    '__lbl_release_ref: {
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((77 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL\0".as_ptr()) as *const u8), ((b"cm_roam_update_cfg\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        status = cm_roam_acquire_lock(vdev);
        if (((0 as u32)) != (status)) {
            break '__lbl_release_ref;
        }
        if (!(((mlme_get_roam_state(psoc, vdev_id)) == ((((2 as i32)) as u32))))) {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"Update cfg received while ROAM RSO not started\0".as_ptr()) as *const u8));
            cm_roam_release_lock(vdev);
            status = (((4 as i32)) as u32);
            break '__lbl_release_ref;
        }
        status = cm_roam_send_rso_cmd(psoc, vdev_id, (((4 as i32)) as u8), reason);
        cm_roam_release_lock(vdev);
    } // label: release_ref
    wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
    return status;
    0 as u32
}

// source line 1186
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_dump_freq_list(mut chan_info: *mut rso_chan_info) {
    let mut channel_list: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut i: u8 = (0 as u8);
    let mut j: u8 = (0 as u8);
    let mut buflen: u32 = (((400 as i32)) as u32);
    channel_list = ((__qdf_mem_malloc(((buflen) as u64), ((b"cm_dump_freq_list\0".as_ptr()) as *const u8), (((1192 as i32)) as u32))) as *mut u8);
    if (!(!(channel_list).is_null())) {
        return;
    }
    if !((*(chan_info)).freq_list).is_null() {
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((((*(chan_info)).num_chan) as i32)))) { break '__kf_loop_1; }
                if ((((j) as u32)) < (buflen)) {
                    { let __old = j; let __nv = __old.wrapping_add(((scnprintf((channel_list).wrapping_offset((((j) as i32)) as isize), ((((buflen).wrapping_sub(((j) as u32)))) as u64), ((b"%d \0".as_ptr()) as *const u8), (*((*(chan_info)).freq_list).wrapping_offset((i) as isize)))) as u8)); j = __nv; __nv };
                } else {
                    break '__kf_loop_1;
                }
            }
        }
    }
    __qdf_trace_noop((((104 as i32)) as u32), ((b"frequency list [%u]: %s\0".as_ptr()) as *const u8), ((i) as i32), channel_list);
    __qdf_mem_free(((channel_list) as *mut core::ffi::c_void));
}

// source line 1212
unsafe extern "C" fn cm_append_pref_chan_list(mut chan_info: *mut rso_chan_info, mut freq_list: *mut u32, mut num_chan: u8) -> u8 {
    let mut i: u8 = (0 as u8);
    let mut j: u8 = (0 as u8);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(chan_info)).num_chan) as i32)))) { break '__kf_loop_1; }
            {
                j = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as i32)) < (((num_chan) as i32)))) { break '__kf_loop_2; }
                    if (((*((*(chan_info)).freq_list).wrapping_offset((i) as isize))) == ((*(freq_list).wrapping_offset((j) as isize)))) {
                        break '__kf_loop_2;
                    }
                }
            }
            if ((((j) as i32)) < (((num_chan) as i32))) {
                continue '__kf_loop_1;
            }
            if ((((num_chan) as i32)) == ((100 as i32))) {
                break '__kf_loop_1;
            }
            (*(freq_list).wrapping_offset(({ let __old = num_chan; let __nv = (__old).wrapping_add(1); num_chan = __nv; __old }) as isize)) = (*((*(chan_info)).freq_list).wrapping_offset((i) as isize));
        }
    }
    return num_chan;
}

// source line 1241
unsafe extern "C" fn cm_modify_chan_list_based_on_band(mut freq_list: *mut u32, mut num_chan: u8, mut band_bitmap: u32) -> u8 {
    let mut i: u8 = (0 as u8);
    let mut valid_chan_num: u8 = (0 as u8);
    if (!((((((band_bitmap) as u64)) & ((1 as u64)))) != 0)) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"disabling 2G\0".as_ptr()) as *const u8));
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < (((num_chan) as i32)))) { break '__kf_loop_1; }
                if wlan_reg_is_24ghz_ch_freq((*(freq_list).wrapping_offset((i) as isize))) {
                    (*(freq_list).wrapping_offset((i) as isize)) = (0 as u32);
                }
            }
        }
    }
    if (!((((((band_bitmap) as u64)) & ((2 as u64)))) != 0)) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"disabling 5G\0".as_ptr()) as *const u8));
        {
            i = (0 as u8);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < (((num_chan) as i32)))) { break '__kf_loop_2; }
                if wlan_reg_is_5ghz_ch_freq((*(freq_list).wrapping_offset((i) as isize))) {
                    (*(freq_list).wrapping_offset((i) as isize)) = (0 as u32);
                }
            }
        }
    }
    if (!((((((band_bitmap) as u64)) & ((4 as u64)))) != 0)) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"disabling 6G\0".as_ptr()) as *const u8));
        {
            i = (0 as u8);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < (((num_chan) as i32)))) { break '__kf_loop_3; }
                if wlan_reg_is_6ghz_chan_freq((((*(freq_list).wrapping_offset((i) as isize))) as u16)) {
                    (*(freq_list).wrapping_offset((i) as isize)) = (0 as u32);
                }
            }
        }
    }
    {
        i = (0 as u8);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((num_chan) as i32)))) { break '__kf_loop_4; }
            if ((*(freq_list).wrapping_offset((i) as isize))) != 0 {
                (*(freq_list).wrapping_offset(({ let __old = valid_chan_num; let __nv = (__old).wrapping_add(1); valid_chan_num = __nv; __old }) as isize)) = (*(freq_list).wrapping_offset((i) as isize));
            }
        }
    }
    return valid_chan_num;
}

// source line 1278
unsafe extern "C" fn cm_create_bg_scan_roam_channel_list(mut chan_info: *mut rso_chan_info, mut chan_freq_lst: *const u32, mut num_chan: u8) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut i: u8 = 0 as u8;
    (*(chan_info)).freq_list = ((__qdf_mem_malloc((((4u64)).wrapping_mul(((num_chan) as u64))), ((b"cm_create_bg_scan_roam_channel_list\0".as_ptr()) as *const u8), (((1285 as i32)) as u32))) as *mut u32);
    if (!(!((*(chan_info)).freq_list).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(chan_info)).num_chan = num_chan;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((num_chan) as i32)))) { break '__kf_loop_1; }
            (*((*(chan_info)).freq_list).wrapping_offset((i) as isize)) = (*(chan_freq_lst).wrapping_offset((i) as isize));
        }
    }
    return status;
}

// source line 1305
unsafe extern "C" fn cm_remove_disabled_channels(mut vdev: *mut wlan_objmgr_vdev, mut freq_list: *mut u32, mut num_chan: u8) -> u32 {
    let mut cur_chan_list: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut pdev: *mut wlan_objmgr_pdev = wlan_vdev_get_pdev(vdev);
    let mut valid_chan_num: u32 = (0 as u32);
    let mut state: u32 = 0 as u32;
    let mut freq: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut filtered_lst: [u32; 102] = { let mut __init: [u32; 102] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    cur_chan_list = ((__qdf_mem_malloc((3672 as u64), ((b"cm_remove_disabled_channels\0".as_ptr()) as *const u8), (((1318 as i32)) as u32))) as *mut regulatory_channel);
    if (!(!(cur_chan_list).is_null())) {
        return (0 as u32);
    }
    status = wlan_reg_get_current_chan_list(pdev, cur_chan_list);
    if (((0 as u32)) != (status)) {
        __qdf_mem_free(((cur_chan_list) as *mut core::ffi::c_void));
        return (0 as u32);
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((102 as i32)) as u32)))) { break '__kf_loop_1; }
            freq = ((*(cur_chan_list).wrapping_offset((i) as isize))).center_freq;
            state = wlan_reg_get_channel_state_for_pwrmode(pdev, freq, (0 as i32));
            if ((((state) != ((0 as u32)))) && (((state) != ((((4 as i32)) as u32))))) {
                {
                    j = (0 as u32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < (((num_chan) as u32)))) { break '__kf_loop_2; }
                        if ((freq) == ((*(freq_list).wrapping_offset((j) as isize)))) {
                            (*((((&raw mut (filtered_lst))) as *mut u32)).wrapping_offset(({ let __old = valid_chan_num; let __nv = (__old).wrapping_add(1); valid_chan_num = __nv; __old }) as isize)) = (*(freq_list).wrapping_offset((j) as isize));
                            break '__kf_loop_2;
                        }
                    }
                }
            }
        }
    }
    __qdf_trace_noop((((104 as i32)) as u32), ((b"[ROAM_BAND]: num channel :%d\0".as_ptr()) as *const u8), valid_chan_num);
    {
        i = (0 as u32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (valid_chan_num))) { break '__kf_loop_3; }
            (*(freq_list).wrapping_offset((i) as isize)) = (*((((&raw mut (filtered_lst))) as *mut u32)).wrapping_offset((i) as isize));
        }
    }
    __qdf_mem_free(((cur_chan_list) as *mut core::ffi::c_void));
    return valid_chan_num;
}

// source line 1369
unsafe extern "C" fn cm_update_roam_scan_channel_list(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut rso_cfg: *mut rso_config, mut vdev_id: u8, mut chan_info: *mut rso_chan_info, mut freq_list: *mut u32, mut num_chan: u8, mut update_preferred_chan: bool) -> u32 {
    let mut pref_chan_cnt: u16 = (0 as u16);
    let mut valid_chan_num: u32 = (0 as u32);
    let mut config: cm_roam_values_copy = core::mem::zeroed::<cm_roam_values_copy>();
    let mut current_band: u32 = 0 as u32;
    if ((*(chan_info)).num_chan) != 0 {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Current channel num: %d\0".as_ptr()) as *const u8), (((*(chan_info)).num_chan) as i32));
        cm_dump_freq_list(chan_info);
    }
    if update_preferred_chan {
        pref_chan_cnt = ((cm_append_pref_chan_list(chan_info, freq_list, num_chan)) as u16);
        num_chan = ((pref_chan_cnt) as u8);
    }
    num_chan = ((cm_remove_disabled_channels(vdev, freq_list, num_chan)) as u8);
    if (!((num_chan) != 0)) {
        return (((16 as i32)) as u32);
    }
    wlan_cm_roam_cfg_get_value(psoc, vdev_id, (((27 as i32)) as u32), (((&raw mut (config))) as *mut cm_roam_values_copy));
    ucfg_reg_get_band(wlan_vdev_get_pdev(vdev), (((&raw mut (current_band))) as *mut u32));
    if (((config).uint_value) != (current_band)) {
        valid_chan_num = ((cm_modify_chan_list_based_on_band(freq_list, num_chan, (config).uint_value)) as u32);
        if (!((valid_chan_num) != 0)) {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"No valid channels left to send to the fw\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        num_chan = ((valid_chan_num) as u8);
    }
    cm_flush_roam_channel_list(chan_info);
    cm_create_bg_scan_roam_channel_list(chan_info, ((freq_list) as *const u32), num_chan);
    __qdf_trace_noop((((104 as i32)) as u32), ((b"New channel num: %d\0".as_ptr()) as *const u8), ((num_chan) as i32));
    cm_dump_freq_list(chan_info);
    return (0 as u32);
}

// source line 1420
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_roam_cfg_set_value(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut roam_cfg_type: u32, mut src_config: *mut cm_roam_values_copy) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut status: u32 = (0 as u32);
    let mut rso_cfg: *mut rso_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_config);
    let mut dst_cfg: *mut rso_cfg_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_cfg_params);
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut chan_info: wlan_roam_scan_channel_list = { let mut __init: wlan_roam_scan_channel_list = core::mem::zeroed();
__init.vdev_id = (0 as u32);
__init };
    mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_cm_roam_cfg_set_value\0".as_ptr()) as *const u8), (((1432 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((16 as i32)) as u32);
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((2 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_roam_cfg_set_value\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
        return (((4 as i32)) as u32);
    }
    rso_cfg = wlan_cm_get_rso_config_fl(vdev, ((b"wlan_cm_roam_cfg_set_value\0".as_ptr()) as *const u8), (((1449 as i32)) as u32));
    if (!(!(rso_cfg).is_null())) {
        wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
        return (((16 as i32)) as u32);
    }
    dst_cfg = (((&raw mut (*(rso_cfg)).cfg_param)) as *mut rso_cfg_params);
    __qdf_trace_noop((((104 as i32)) as u32), ((b"roam_cfg_type %d, uint val %d int val %d bool val %d num chan %d\0".as_ptr()) as *const u8), roam_cfg_type, (*(src_config)).uint_value, (*(src_config)).int_value, (((*(src_config)).bool_value) as i32), ((((*(src_config)).chan_info).num_chan) as i32));
    let __kf_sw_s_1: usize = match ((roam_cfg_type) as i128) {
        0 => 0,
        31 => 1,
        1 => 2,
        2 => 3,
        3 => 4,
        4 => 5,
        5 => 6,
        6 => 7,
        7 => 8,
        8 => 9,
        9 => 10,
        32 => 11,
        33 => 12,
        34 => 13,
        35 => 14,
        36 => 15,
        10 => 16,
        11 => 17,
        12 => 18,
        29 => 19,
        30 => 20,
        13 => 21,
        14 => 22,
        15 => 23,
        16 => 24,
        17 => 25,
        19 => 26,
        20 => 27,
        21 => 28,
        22 => 29,
        23 => 30,
        24 => 31,
        25 => 32,
        26 => 33,
        27 => 34,
        _ => 35,
    };
    '__kf_sw_1: {
        if __kf_sw_s_1 <= 0 {
            (*(rso_cfg)).rescan_rssi_delta = (((*(src_config)).uint_value) as u8);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 1 {
            (*(rso_cfg)).is_disable_btm = (*(src_config)).bool_value;
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 2 {
            (*(rso_cfg)).beacon_rssi_weight = (((*(src_config)).uint_value) as u8);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 3 {
            (*(rso_cfg)).hi_rssi_scan_delay = (*(src_config)).uint_value;
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 4 {
            (*(dst_cfg)).empty_scan_refresh_period = (((*(src_config)).uint_value) as u16);
            if (((*(mlme_obj)).cfg).lfr).roam_scan_offload_enabled {
                cm_roam_update_cfg(psoc, vdev_id, (((10 as i32)) as u8));
            }
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 5 {
            (*(dst_cfg)).full_roam_scan_period = (*(src_config)).uint_value;
            if (((*(mlme_obj)).cfg).lfr).roam_scan_offload_enabled {
                cm_roam_update_cfg(psoc, vdev_id, (((44 as i32)) as u8));
            }
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 6 {
            (*(dst_cfg)).enable_scoring_for_roam = (*(src_config)).bool_value;
            if (((*(mlme_obj)).cfg).lfr).roam_scan_offload_enabled {
                cm_roam_update_cfg(psoc, vdev_id, (((45 as i32)) as u8));
            }
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 7 {
            (((*(mlme_obj)).cfg).lfr).neighbor_scan_min_chan_time = (((*(src_config)).uint_value) as u16);
            (*(dst_cfg)).min_chan_scan_time = (*(src_config)).uint_value;
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 8 {
            (*(dst_cfg)).max_chan_scan_time = (*(src_config)).uint_value;
            if (((*(mlme_obj)).cfg).lfr).roam_scan_offload_enabled {
                cm_roam_update_cfg(psoc, vdev_id, (((16 as i32)) as u8));
            }
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 9 {
            (*(dst_cfg)).neighbor_scan_period = (*(src_config)).uint_value;
            if (((*(mlme_obj)).cfg).lfr).roam_scan_offload_enabled {
                cm_roam_update_cfg(psoc, vdev_id, (((17 as i32)) as u8));
            }
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 10 {
            (*(rso_cfg)).roam_control_enable = (*(src_config)).bool_value;
            if (!((*(rso_cfg)).roam_control_enable)) {
                break '__kf_sw_1;
            }
            (*(dst_cfg)).roam_inactive_data_packet_count = (0 as u32);
            (*(dst_cfg)).roam_scan_inactivity_time = (0 as u32);
            if (((*(mlme_obj)).cfg).lfr).roam_scan_offload_enabled {
                cm_roam_update_cfg(psoc, vdev_id, (((50 as i32)) as u8));
            }
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 11 {
            (*(rso_cfg)).is_aggressive_roaming_mode = (*(src_config)).bool_value;
            if (*(rso_cfg)).roam_control_enable {
                break '__kf_sw_1;
            }
            if ((((((((((*(mlme_obj)).cfg).lfr).roam_scan_offload_enabled) as i32)) != 0) && ((((cm_is_vdevid_active(pdev, vdev_id)) as i32)) != 0))) && (((((*(rso_cfg)).is_aggressive_roaming_mode) as i32)) != 0)) {
                cm_roam_update_cfg(psoc, vdev_id, (((57 as i32)) as u8));
            }
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 12 {
            (((*(mlme_obj)).cfg).roam_scoring).aggre_min_roam_score_delta = (*(src_config)).uint_value;
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 13 {
            (((*(mlme_obj)).cfg).roam_scoring).roam_aggre_score_delta = (*(src_config)).uint_value;
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 14 {
            (((*(mlme_obj)).cfg).lfr).roam_aggre_scan_step_rssi = (((*(src_config)).int_value) as u32);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 15 {
            (((*(mlme_obj)).cfg).lfr).roam_aggre_threshold = (((*(src_config)).uint_value) as u8);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 16 {
            cm_flush_roam_channel_list((((&raw mut (*(dst_cfg)).specific_chan_info)) as *mut rso_chan_info));
            status = cm_update_roam_scan_channel_list(psoc, vdev, rso_cfg, vdev_id, (((&raw mut (*(dst_cfg)).pref_chan_info)) as *mut rso_chan_info), ((*(src_config)).chan_info).freq_list, ((*(src_config)).chan_info).num_chan, ((1 as i32)) != 0);
            if (((0 as u32)) != (status)) {
                break '__kf_sw_1;
            }
            if (!((((*(mlme_obj)).cfg).lfr).roam_scan_offload_enabled)) {
                break '__kf_sw_1;
            }
            (chan_info).vdev_id = ((vdev_id) as u32);
            (chan_info).chan_count = ((*(dst_cfg)).pref_chan_info).num_chan;
            qdf_mem_copy((((((&raw mut (chan_info).chan_freq_list)) as *mut u32)) as *mut core::ffi::c_void), ((((*(dst_cfg)).pref_chan_info).freq_list) as *const core::ffi::c_void), (((((((chan_info).chan_count) as u64)).wrapping_mul((4u64)))) as u32));
            (chan_info).chan_cache_type = (((2 as i32)) as u8);
            status = cm_roam_acquire_lock(vdev);
            if (((0 as u32)) != (status)) {
                break '__kf_sw_1;
            }
            if (!(((mlme_get_roam_state(psoc, vdev_id)) == ((((2 as i32)) as u32))))) {
                __qdf_trace_noop((((104 as i32)) as u32), ((b"PREF_CHAN received while ROAM RSO not started\0".as_ptr()) as *const u8));
                cm_roam_release_lock(vdev);
                status = (((4 as i32)) as u32);
                break '__kf_sw_1;
            }
            cm_fill_rso_channel_list(psoc, vdev, rso_cfg, (((&raw mut (chan_info))) as *mut wlan_roam_scan_channel_list), (((2 as i32)) as u8));
            wlan_cm_tgt_send_roam_freqs(psoc, vdev_id, (((&raw mut (chan_info))) as *mut wlan_roam_scan_channel_list));
            cm_roam_release_lock(vdev);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 17 {
            status = cm_update_roam_scan_channel_list(psoc, vdev, rso_cfg, vdev_id, (((&raw mut (*(dst_cfg)).specific_chan_info)) as *mut rso_chan_info), ((*(src_config)).chan_info).freq_list, ((*(src_config)).chan_info).num_chan, ((0 as i32)) != 0);
            if (((0 as u32)) != (status)) {
                break '__kf_sw_1;
            }
            if (!((((*(mlme_obj)).cfg).lfr).roam_scan_offload_enabled)) {
                break '__kf_sw_1;
            }
            (chan_info).vdev_id = ((vdev_id) as u32);
            (chan_info).chan_count = ((*(dst_cfg)).specific_chan_info).num_chan;
            qdf_mem_copy((((((&raw mut (chan_info).chan_freq_list)) as *mut u32)) as *mut core::ffi::c_void), ((((*(dst_cfg)).specific_chan_info).freq_list) as *const core::ffi::c_void), (((((((chan_info).chan_count) as u64)).wrapping_mul((4u64)))) as u32));
            (chan_info).chan_cache_type = (((2 as i32)) as u8);
            status = cm_roam_acquire_lock(vdev);
            if (((0 as u32)) != (status)) {
                break '__kf_sw_1;
            }
            if (!(((mlme_get_roam_state(psoc, vdev_id)) == ((((2 as i32)) as u32))))) {
                __qdf_trace_noop((((104 as i32)) as u32), ((b"SPECIFIC_CHAN received while ROAM RSO not started\0".as_ptr()) as *const u8));
                cm_roam_release_lock(vdev);
                status = (((4 as i32)) as u32);
                break '__kf_sw_1;
            }
            cm_fill_rso_channel_list(psoc, vdev, rso_cfg, (((&raw mut (chan_info))) as *mut wlan_roam_scan_channel_list), (((2 as i32)) as u8));
            wlan_cm_tgt_send_roam_freqs(psoc, vdev_id, (((&raw mut (chan_info))) as *mut wlan_roam_scan_channel_list));
            cm_roam_release_lock(vdev);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 18 {
            (*(dst_cfg)).roam_rssi_diff = (((*(src_config)).uint_value) as u8);
            if (((*(mlme_obj)).cfg).lfr).roam_scan_offload_enabled {
                cm_roam_update_cfg(psoc, vdev_id, (((5 as i32)) as u8));
            }
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 19 {
            (*(dst_cfg)).roam_rssi_diff_6ghz = (((*(src_config)).uint_value) as u8);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 20 {
            (*(dst_cfg)).roam_rssi_delta_6ghz_to_non_6ghz = (((*(src_config)).uint_value) as u8);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 21 {
            (*(dst_cfg)).neighbor_lookup_threshold = (((*(src_config)).uint_value) as u8);
        }
        if __kf_sw_s_1 <= 22 {
            (*(dst_cfg)).next_rssi_threshold = (((*(src_config)).uint_value) as u8);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 23 {
            (*(dst_cfg)).roam_scan_n_probes = (((*(src_config)).uint_value) as u8);
            if (((*(mlme_obj)).cfg).lfr).roam_scan_offload_enabled {
                cm_roam_update_cfg(psoc, vdev_id, (((13 as i32)) as u8));
            }
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 24 {
            (*(dst_cfg)).roam_scan_home_away_time = (((*(src_config)).uint_value) as u16);
            if ((((((((*(mlme_obj)).cfg).lfr).roam_scan_offload_enabled) as i32)) != 0) && (((((*(src_config)).bool_value) as i32)) != 0)) {
                cm_roam_update_cfg(psoc, vdev_id, (((14 as i32)) as u8));
            }
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 25 {
            (*(dst_cfg)).neighbor_results_refresh_period = (((*(src_config)).uint_value) as u16);
            (((*(mlme_obj)).cfg).lfr).neighbor_scan_results_refresh_period = (*(src_config)).uint_value;
            if (((*(mlme_obj)).cfg).lfr).roam_scan_offload_enabled {
                cm_roam_update_cfg(psoc, vdev_id, (((7 as i32)) as u8));
            }
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 26 {
            (*(rso_cfg)).uapsd_mask = (((*(src_config)).uint_value) as u8);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 27 {
            ((*(rso_cfg)).mdid).mdie_present = (((*(src_config)).bool_value) as u8);
            ((*(rso_cfg)).mdid).mobility_domain = (((*(src_config)).uint_value) as u16);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 28 {
            (*(rso_cfg)).is_11r_assoc = (*(src_config)).bool_value;
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 29 {
            (*(rso_cfg)).is_adaptive_11r_connection = (*(src_config)).bool_value;
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 30 {
            (*(rso_cfg)).hs_20_ap = (*(src_config)).bool_value;
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 31 {
            (*(rso_cfg)).mbo_oce_enabled_ap = (*(src_config)).uint_value;
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 32 {
            (*(rso_cfg)).is_single_pmk = (*(src_config)).bool_value;
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 33 {
            (*(rso_cfg)).lost_link_rssi = (*(src_config)).int_value;
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 34 {
            (*(rso_cfg)).roam_band_bitmask = (*(src_config)).uint_value;
            __qdf_trace_noop((((104 as i32)) as u32), ((b"[ROAM BAND] Set roam band:%d\0".as_ptr()) as *const u8), (*(rso_cfg)).roam_band_bitmask);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 35 {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid roam config requested:%d\0".as_ptr()) as *const u8), ((b"wlan_cm_roam_cfg_set_value\0".as_ptr()) as *const u8), roam_cfg_type);
            status = (((16 as i32)) as u32);
            break '__kf_sw_1;
        }
    }
    wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
    return status;
}

// source line 1695
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_roam_reset_roam_params(mut vdev: *mut wlan_objmgr_vdev) {
    let mut rso_usr_cfg: *mut rso_user_config = wlan_cm_get_rso_user_config_fl(vdev, ((b"wlan_roam_reset_roam_params\0".as_ptr()) as *const u8), (((1699 as i32)) as u32));
    if (!(!(rso_usr_cfg).is_null())) {
        return;
    }
    (*(rso_usr_cfg)).num_ssid_allowed_list = (0 as u8);
    qdf_mem_zero((((((&raw mut (*(rso_usr_cfg)).ssid_allowed_list)) as *mut [wlan_ssid; 8])) as *mut core::ffi::c_void), (((264 as u64)) as u32));
}

// source line 1712
unsafe extern "C" fn cm_rso_chan_to_freq_list(mut pdev: *mut wlan_objmgr_pdev, mut freq_list: *mut u32, mut chan_list: *const u8, mut chan_list_len: u32) {
    let mut count: u32 = 0 as u32;
    {
        count = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }; }
            if !(((count) < (chan_list_len))) { break '__kf_loop_1; }
            (*(freq_list).wrapping_offset((count) as isize)) = wlan_reg_legacy_chan_to_freq(pdev, (*(chan_list).wrapping_offset((count) as isize)));
        }
    }
}

// source line 1748
#[inline(always)]
unsafe extern "C" fn cm_init_reassoc_timer(mut rso_cfg: *mut rso_config) -> u32 {
    return (0 as u32);
}

// source line 1752
#[inline(always)]
unsafe extern "C" fn cm_deinit_reassoc_timer(mut rso_cfg: *mut rso_config) {
}

// source line 1755
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_rso_config_init(mut vdev: *mut wlan_objmgr_vdev, mut rso_cfg: *mut rso_config) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut chan_info: *mut rso_chan_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_chan_info);
    let mut cfg_params: *mut rso_cfg_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_cfg_params);
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut current_band: u32 = (((7 as u64)) as u32);
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        return (((4 as i32)) as u32);
    }
    mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_cm_rso_config_init\0".as_ptr()) as *const u8), (((1774 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    status = cm_init_reassoc_timer(rso_cfg);
    if (((0 as u32)) != (status)) {
        return status;
    }
    qdf_mutex_create((((&raw mut (*(rso_cfg)).cm_rso_lock)) as *mut qdf_lock_s), ((b"wlan_cm_rso_config_init\0".as_ptr()) as *const u8), (1782 as i32));
    cfg_params = (((&raw mut (*(rso_cfg)).cfg_param)) as *mut rso_cfg_params);
    (*(cfg_params)).max_chan_scan_time = (((((*(mlme_obj)).cfg).lfr).neighbor_scan_max_chan_time) as u32);
    (*(cfg_params)).passive_max_chan_time = (((*(mlme_obj)).cfg).lfr).passive_max_channel_time;
    (*(cfg_params)).min_chan_scan_time = (((((*(mlme_obj)).cfg).lfr).neighbor_scan_min_chan_time) as u32);
    (*(cfg_params)).neighbor_lookup_threshold = (((((*(mlme_obj)).cfg).lfr).neighbor_lookup_rssi_threshold) as u8);
    (*(cfg_params)).next_rssi_threshold = (((((*(mlme_obj)).cfg).lfr).neighbor_lookup_rssi_threshold) as u8);
    (*(cfg_params)).rssi_thresh_offset_5g = (((((*(mlme_obj)).cfg).lfr).rssi_threshold_offset_5g) as i8);
    (*(cfg_params)).opportunistic_threshold_diff = (((((*(mlme_obj)).cfg).lfr).opportunistic_scan_threshold_diff) as u8);
    (*(cfg_params)).roam_rescan_rssi_diff = (((((*(mlme_obj)).cfg).lfr).roam_rescan_rssi_diff) as u8);
    (*(cfg_params)).roam_bmiss_first_bcn_cnt = (((*(mlme_obj)).cfg).lfr).roam_bmiss_first_bcnt;
    (*(cfg_params)).roam_bmiss_final_cnt = (((*(mlme_obj)).cfg).lfr).roam_bmiss_final_bcnt;
    (*(cfg_params)).neighbor_scan_period = (((*(mlme_obj)).cfg).lfr).neighbor_scan_timer_period;
    (*(cfg_params)).neighbor_scan_min_period = (((*(mlme_obj)).cfg).lfr).neighbor_scan_min_timer_period;
    (*(cfg_params)).neighbor_results_refresh_period = (((((*(mlme_obj)).cfg).lfr).neighbor_scan_results_refresh_period) as u16);
    (*(cfg_params)).empty_scan_refresh_period = (((((*(mlme_obj)).cfg).lfr).empty_scan_refresh_period) as u16);
    (*(cfg_params)).full_roam_scan_period = (((*(mlme_obj)).cfg).lfr).roam_full_scan_period;
    (*(cfg_params)).enable_scoring_for_roam = (((*(mlme_obj)).cfg).roam_scoring).enable_scoring_for_roam;
    (*(cfg_params)).roam_scan_n_probes = (((((*(mlme_obj)).cfg).lfr).roam_scan_n_probes) as u8);
    (*(cfg_params)).roam_scan_home_away_time = (((*(mlme_obj)).cfg).lfr).roam_scan_home_away_time;
    (*(cfg_params)).roam_scan_inactivity_time = (((*(mlme_obj)).cfg).lfr).roam_scan_inactivity_time;
    (*(cfg_params)).roam_inactive_data_packet_count = (((*(mlme_obj)).cfg).lfr).roam_inactive_data_packet_count;
    chan_info = (((&raw mut (*(cfg_params)).specific_chan_info)) as *mut rso_chan_info);
    (*(chan_info)).num_chan = (((*(mlme_obj)).cfg).lfr).neighbor_scan_channel_list_num;
    __qdf_trace_noop((((104 as i32)) as u32), ((b"number of channels: %u\0".as_ptr()) as *const u8), (((*(chan_info)).num_chan) as i32));
    if ((*(chan_info)).num_chan) != 0 {
        (*(chan_info)).freq_list = ((__qdf_mem_malloc((((4u64)).wrapping_mul((((*(chan_info)).num_chan) as u64))), ((b"wlan_cm_rso_config_init\0".as_ptr()) as *const u8), (((1834 as i32)) as u32))) as *mut u32);
        if (!(!((*(chan_info)).freq_list).is_null())) {
            (*(chan_info)).num_chan = (0 as u8);
            return (((2 as i32)) as u32);
        }
        cm_rso_chan_to_freq_list(pdev, (*(chan_info)).freq_list, (((((&raw mut (((*(mlme_obj)).cfg).lfr).neighbor_scan_channel_list)) as *mut u8)) as *const u8), (((((*(mlme_obj)).cfg).lfr).neighbor_scan_channel_list_num) as u32));
    } else {
        (*(chan_info)).freq_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    }
    (*(cfg_params)).hi_rssi_scan_max_count = (((*(mlme_obj)).cfg).lfr).roam_scan_hi_rssi_maxcount;
    (*(cfg_params)).hi_rssi_scan_rssi_delta = (((*(mlme_obj)).cfg).lfr).roam_scan_hi_rssi_delta;
    (*(cfg_params)).hi_rssi_scan_delay = (((*(mlme_obj)).cfg).lfr).roam_scan_hi_rssi_delay;
    (*(cfg_params)).hi_rssi_scan_rssi_ub = (((((*(mlme_obj)).cfg).lfr).roam_scan_hi_rssi_ub) as i32);
    (*(cfg_params)).roam_rssi_diff = (((*(mlme_obj)).cfg).lfr).roam_rssi_diff;
    (*(cfg_params)).roam_rssi_diff_6ghz = (((*(mlme_obj)).cfg).lfr).roam_rssi_diff_6ghz;
    (*(cfg_params)).roam_rssi_delta_6ghz_to_non_6ghz = (((*(mlme_obj)).cfg).lfr).roam_rssi_delta_6ghz_to_non_6ghz;
    (*(cfg_params)).bg_rssi_threshold = (((*(mlme_obj)).cfg).lfr).bg_rssi_threshold;
    ucfg_reg_get_band(wlan_vdev_get_pdev(vdev), (((&raw mut (current_band))) as *mut u32));
    (*(rso_cfg)).roam_band_bitmask = current_band;
    (*(rso_cfg)).is_disable_btm = (((*(mlme_obj)).cfg).lfr).disable_btm_cfg;
    return status;
}

// source line 1878
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_rso_config_deinit(mut vdev: *mut wlan_objmgr_vdev, mut rso_cfg: *mut rso_config) {
    let mut cfg_params: *mut rso_cfg_params = (((&raw mut (*(rso_cfg)).cfg_param)) as *mut rso_cfg_params);
    if !(((*(rso_cfg)).assoc_ie).ptr).is_null() {
        __qdf_mem_free(((((*(rso_cfg)).assoc_ie).ptr) as *mut core::ffi::c_void));
        ((*(rso_cfg)).assoc_ie).ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        ((*(rso_cfg)).assoc_ie).len = (0 as u32);
    }
    if !(((*(rso_cfg)).prev_ap_bcn_ie).ptr).is_null() {
        __qdf_mem_free(((((*(rso_cfg)).prev_ap_bcn_ie).ptr) as *mut core::ffi::c_void));
        ((*(rso_cfg)).prev_ap_bcn_ie).ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        ((*(rso_cfg)).prev_ap_bcn_ie).len = (0 as u32);
    }
    if !(((*(rso_cfg)).roam_scan_freq_lst).freq_list).is_null() {
        __qdf_mem_free(((((*(rso_cfg)).roam_scan_freq_lst).freq_list) as *mut core::ffi::c_void));
    }
    ((*(rso_cfg)).roam_scan_freq_lst).freq_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    ((*(rso_cfg)).roam_scan_freq_lst).num_chan = (0 as u8);
    cm_flush_roam_channel_list((((&raw mut (*(cfg_params)).specific_chan_info)) as *mut rso_chan_info));
    cm_flush_roam_channel_list((((&raw mut (*(cfg_params)).pref_chan_info)) as *mut rso_chan_info));
    qdf_mutex_destroy((((&raw mut (*(rso_cfg)).cm_rso_lock)) as *mut qdf_lock_s));
    (*(rso_cfg)).is_disable_btm = ((0 as i32)) != 0;
    cm_deinit_reassoc_timer(rso_cfg);
}

// source line 1908
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_get_rso_config_fl(mut vdev: *mut wlan_objmgr_vdev, mut func: *const u8, mut line: u32) -> *mut rso_config {
    let mut cm_ext_obj: *mut cm_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_ext_obj);
    let mut op_mode: u32 = wlan_vdev_mlme_get_opmode(vdev);
    if ((((op_mode) != ((0 as u32)))) && (((op_mode) != ((((2 as i32)) as u32))))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_config);
    }
    cm_ext_obj = cm_get_ext_hdl_fl(vdev, func, line);
    if (!(!(cm_ext_obj).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_config);
    }
    return (((&raw mut (*(cm_ext_obj)).rso_cfg)) as *mut rso_config);
}

// source line 1927
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_get_rso_user_config_fl(mut vdev: *mut wlan_objmgr_vdev, mut func: *const u8, mut line: u32) -> *mut rso_user_config {
    let mut cm_ext_obj: *mut cm_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_ext_obj);
    let mut op_mode: u32 = wlan_vdev_mlme_get_opmode(vdev);
    if ((((op_mode) != ((0 as u32)))) && (((op_mode) != ((((2 as i32)) as u32))))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_user_config);
    }
    cm_ext_obj = cm_get_ext_hdl_fl(vdev, func, line);
    if (!(!(cm_ext_obj).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_user_config);
    }
    return (((&raw mut (*(cm_ext_obj)).rso_usr_cfg)) as *mut rso_user_config);
}

// source line 1944
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_roam_acquire_lock(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    static mut rso_cfg: *mut rso_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_config);
    rso_cfg = wlan_cm_get_rso_config_fl(vdev, ((b"cm_roam_acquire_lock\0".as_ptr()) as *const u8), (((1948 as i32)) as u32));
    if (!(!(rso_cfg).is_null())) {
        return (((4 as i32)) as u32);
    }
    return qdf_mutex_acquire((((&raw mut (*(rso_cfg)).cm_rso_lock)) as *mut qdf_lock_s));
}

// source line 1955
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_roam_release_lock(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    static mut rso_cfg: *mut rso_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_config);
    rso_cfg = wlan_cm_get_rso_config_fl(vdev, ((b"cm_roam_release_lock\0".as_ptr()) as *const u8), (((1959 as i32)) as u32));
    if (!(!(rso_cfg).is_null())) {
        return (((4 as i32)) as u32);
    }
    return qdf_mutex_release((((&raw mut (*(rso_cfg)).cm_rso_lock)) as *mut qdf_lock_s));
}

// source line 1967
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_roam_invoke(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut bssid: *mut qdf_mac_addr, mut chan_freq: u32, mut source: u32) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid psoc\0".as_ptr()) as *const u8), ((b"wlan_cm_roam_invoke\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((2 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_roam_invoke\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev: %d source: %d freq: %d bssid: %pM\0".as_ptr()) as *const u8), ((vdev_id) as i32), source, chan_freq, (((&raw mut (*(bssid)).bytes)) as *mut u8));
    status = cm_start_roam_invoke(psoc, vdev, bssid, chan_freq, source);
    wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
    return status;
}

// source line 1997
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_roam_get_roam_score_algo(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid psoc\0".as_ptr()) as *const u8), ((b"wlan_cm_roam_get_roam_score_algo\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    return cm_roam_get_roam_score_algo(psoc);
}

// source line 2011
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_is_bssid_present_on_any_assoc_link(mut vdev: *mut wlan_objmgr_vdev, mut target_bssid: *mut qdf_mac_addr) -> bool {
    return cm_is_bssid_present_on_any_assoc_link(vdev, target_bssid);
}

// source line 2017
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_roam_reject_reassoc_event(mut pdev: *mut wlan_objmgr_pdev, mut vdev: *mut wlan_objmgr_vdev, mut connected_bssid: *mut qdf_mac_addr) {
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid psoc\0".as_ptr()) as *const u8), ((b"wlan_cm_roam_reject_reassoc_event\0".as_ptr()) as *const u8));
        return;
    }
    cm_roam_reject_reassoc_event(psoc, vdev, connected_bssid);
}

// source line 2032
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_is_fast_roam_enabled(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"cm_is_fast_roam_enabled\0".as_ptr()) as *const u8), (((2036 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return ((0 as i32)) != 0;
    }
    if (!((((*(mlme_obj)).cfg).lfr).lfr_enabled)) {
        return ((0 as i32)) != 0;
    }
    if (((*(mlme_obj)).cfg).lfr).enable_fast_roam_in_concurrency {
        return ((1 as i32)) != 0;
    }
    if ((policy_mgr_get_connection_count(psoc)) < ((((2 as i32)) as u32))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 2052
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_is_rsn_or_8021x_sha256_auth_type(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut akm: i32 = wlan_crypto_get_param(vdev, (((7 as i32)) as u32));
    if (((((akm) & ((128 as i32)))) != 0) || ((((akm) & ((1 as i32)))) != 0)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 2114
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_fill_crypto_filter_from_vdev(mut vdev: *mut wlan_objmgr_vdev, mut filter: *mut scan_filter) {
    let mut rso_cfg: *mut rso_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_config);
    (*(filter)).mgmtcipherset = ((wlan_crypto_get_param(vdev, (((3 as i32)) as u32))) as u32);
    rso_cfg = wlan_cm_get_rso_config_fl(vdev, ((b"wlan_cm_fill_crypto_filter_from_vdev\0".as_ptr()) as *const u8), (((2122 as i32)) as u32));
    if (!(!(rso_cfg).is_null())) {
        return;
    }
    if (((((((*(rso_cfg)).orig_sec_info).rsn_caps) as i32)) & ((64 as i32)))) != 0 {
        (*(filter)).pmf_cap = (((2 as i32)) as u32);
    } else {
        if (((((((*(rso_cfg)).orig_sec_info).rsn_caps) as i32)) & ((128 as i32)))) != 0 {
            (*(filter)).pmf_cap = (((1 as i32)) as u32);
        }
    }
    (*(filter)).authmodeset = ((*(rso_cfg)).orig_sec_info).authmodeset;
    (*(filter)).mcastcipherset = ((*(rso_cfg)).orig_sec_info).mcastcipherset;
    (*(filter)).ucastcipherset = ((*(rso_cfg)).orig_sec_info).ucastcipherset;
    (*(filter)).key_mgmt = ((*(rso_cfg)).orig_sec_info).key_mgmt;
}

// source line 2139
unsafe extern "C" fn cm_dump_occupied_chan_list(mut occupied_ch: *mut wlan_chan_list) {
    let mut idx: u8 = 0 as u8;
    let mut buff_len: u32 = 0 as u32;
    let mut chan_buff: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u32 = (0 as u32);
    buff_len = (((((((((*(occupied_ch)).num_chan) as i32)).wrapping_mul((5 as i32)))).wrapping_add((1 as i32)))) as u32);
    chan_buff = ((__qdf_mem_malloc(((buff_len) as u64), ((b"cm_dump_occupied_chan_list\0".as_ptr()) as *const u8), (((2147 as i32)) as u32))) as *mut u8);
    if (!(!(chan_buff).is_null())) {
        return;
    }
    {
        idx = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((((idx) as i32)) < ((((*(occupied_ch)).num_chan) as i32)))) { break '__kf_loop_1; }
            { let __old = len; let __nv = __old.wrapping_add(((scnprintf((chan_buff).wrapping_offset((len) as isize), ((((buff_len).wrapping_sub(len))) as u64), ((b" %d\0".as_ptr()) as *const u8), (*((((&raw mut (*(occupied_ch)).freq_list)) as *mut u32)).wrapping_offset((idx) as isize)))) as u32)); len = __nv; __nv };
        }
    }
    __qdf_trace_noop((((104 as i32)) as u32), ((b"Occupied chan list[%d]:%s\0".as_ptr()) as *const u8), (((*(occupied_ch)).num_chan) as i32), chan_buff);
    __qdf_mem_free(((chan_buff) as *mut core::ffi::c_void));
}

// source line 2172
unsafe extern "C" fn cm_should_add_to_occupied_channels(mut active_ch_freq: u32, mut cur_node_chan_freq: u32, mut dual_sta_roam_active: bool) -> bool {
    if (!(dual_sta_roam_active)) {
        return ((1 as i32)) != 0;
    }
    if (((((wlan_reg_is_24ghz_ch_freq(active_ch_freq)) as i32)) != 0) && ((((wlan_reg_is_24ghz_ch_freq(cur_node_chan_freq)) as i32)) != 0)) {
        return ((1 as i32)) != 0;
    }
    if (((!(wlan_reg_is_24ghz_ch_freq(active_ch_freq)))) && ((!(wlan_reg_is_24ghz_ch_freq(cur_node_chan_freq))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 2193
unsafe extern "C" fn cm_add_to_freq_list_front(mut ch_freq_lst: *mut u32, mut num_chan: i32, mut chan_freq: u32) -> u32 {
    let mut i: i32 = (0 as i32);
    if (!(!(ch_freq_lst).is_null())) {
        return (((29 as i32)) as u32);
    }
    {
        i = num_chan;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
            if !(((i) > ((0 as i32)))) { break '__kf_loop_1; }
            (*(ch_freq_lst).wrapping_offset((i) as isize)) = (*(ch_freq_lst).wrapping_offset((((i).wrapping_sub((1 as i32)))) as isize));
        }
    }
    (*(ch_freq_lst).wrapping_offset(((0 as i32)) as isize)) = chan_freq;
    return (0 as u32);
}

// source line 2213
unsafe extern "C" fn cm_add_to_occupied_channels(mut ch_freq: u32, mut rso_cfg: *mut rso_config, mut is_init_list: bool) {
    let mut status: u32 = 0 as u32;
    let mut num_occupied_ch: u8 = ((*(rso_cfg)).occupied_chan_lst).num_chan;
    let mut occupied_ch_lst: *mut u32 = (((&raw mut ((*(rso_cfg)).occupied_chan_lst).freq_list)) as *mut u32);
    if is_init_list {
        { let __lp = ((&raw mut (*(rso_cfg)).roam_candidate_count)) as *mut i8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    if wlan_is_channel_present_in_list(occupied_ch_lst, ((num_occupied_ch) as u32), ch_freq) {
        return;
    }
    if ((((num_occupied_ch) as i32)) >= ((100 as i32))) {
        num_occupied_ch = (((99 as i32)) as u8);
    }
    status = cm_add_to_freq_list_front(occupied_ch_lst, ((num_occupied_ch) as i32), ch_freq);
    if (((0 as u32)) == (status)) {
        { let __lp = ((&raw mut ((*(rso_cfg)).occupied_chan_lst).num_chan)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        if ((((((*(rso_cfg)).occupied_chan_lst).num_chan) as i32)) > ((15 as i32))) {
            ((*(rso_cfg)).occupied_chan_lst).num_chan = (((15 as i32)) as u8);
        }
    }
}

// source line 2242
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_init_occupied_ch_freq_list(mut pdev: *mut wlan_objmgr_pdev, mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) {
    let mut list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut cur_lst: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_lst: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut cur_node: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    let mut filter: *mut scan_filter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_filter);
    let mut dual_sta_roam_active: bool = false;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = 0 as u32;
    let mut rso_cfg: *mut rso_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_config);
    let mut cfg_params: *mut rso_cfg_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_cfg_params);
    let mut ssid: wlan_ssid = core::mem::zeroed::<wlan_ssid>();
    let mut op_freq: u32 = 0 as u32;
    let mut freq: u32 = 0 as u32;
    '__lbl_rel_vdev_ref: {
        '__lbl_err: {
            list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
            cur_lst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
            next_lst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
            cur_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
            vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, vdev_id, (((77 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL for vdev %d\0".as_ptr()) as *const u8), ((b"wlan_cm_init_occupied_ch_freq_list\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                return;
            }
            rso_cfg = wlan_cm_get_rso_config_fl(vdev, ((b"wlan_cm_init_occupied_ch_freq_list\0".as_ptr()) as *const u8), (((2265 as i32)) as u32));
            if (!(!(rso_cfg).is_null())) {
                break '__lbl_rel_vdev_ref;
            }
            op_freq = wlan_get_operation_chan_freq(vdev);
            if (!((op_freq) != 0)) {
                __qdf_trace_noop((((104 as i32)) as u32), ((b"failed to get op freq\0".as_ptr()) as *const u8));
                break '__lbl_rel_vdev_ref;
            }
            status = wlan_vdev_mlme_get_ssid(vdev, (((&raw mut (ssid).ssid)) as *mut u8), (((&raw mut (ssid).length)) as *mut u8));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to find SSID for vdev %d\0".as_ptr()) as *const u8), ((b"wlan_cm_init_occupied_ch_freq_list\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                break '__lbl_rel_vdev_ref;
            }
            cfg_params = (((&raw mut (*(rso_cfg)).cfg_param)) as *mut rso_cfg_params);
            if (((*(cfg_params)).specific_chan_info).num_chan) != 0 {
                __qdf_trace_noop((((104 as i32)) as u32), ((b"Ini contains neighbor scan ch list\0".as_ptr()) as *const u8));
                break '__lbl_rel_vdev_ref;
            }
            filter = ((__qdf_mem_malloc((728u64), ((b"wlan_cm_init_occupied_ch_freq_list\0".as_ptr()) as *const u8), (((2290 as i32)) as u32))) as *mut scan_filter);
            if (!(!(filter).is_null())) {
                break '__lbl_rel_vdev_ref;
            }
            wlan_cm_fill_crypto_filter_from_vdev(vdev, filter);
            (*(filter)).num_of_ssid = (((1 as i32)) as u8);
            qdf_mem_copy((((((((((&raw mut (*(filter)).ssid_list)) as *mut wlan_ssid)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_ssid)) as *mut core::ffi::c_void), (((((&raw mut (ssid))) as *mut wlan_ssid)) as *const core::ffi::c_void), (((33u64)) as u32));
            ((*(rso_cfg)).occupied_chan_lst).num_chan = (0 as u8);
            (*(rso_cfg)).roam_candidate_count = (0 as i8);
            cm_add_to_occupied_channels(op_freq, rso_cfg, ((1 as i32)) != 0);
            list = wlan_scan_get_result(pdev, filter);
            __qdf_mem_free(((filter) as *mut core::ffi::c_void));
            if (((!(!(list).is_null()))) || (((!(list).is_null()) && ((!((qdf_list_size(list)) != 0)))))) {
                break '__lbl_err;
            }
            dual_sta_roam_active = wlan_mlme_get_dual_sta_roaming_enabled(psoc);
            dual_sta_roam_active = (((((dual_sta_roam_active) as i32)) != 0) && (((policy_mgr_mode_specific_connection_count(psoc, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) >= ((((2 as i32)) as u32)))));
            qdf_list_peek_front(list, (((&raw mut (cur_lst))) as *mut *mut list_head));
            '__kf_loop_1: while !(cur_lst).is_null() {
                cur_node = { {
}
(((((((cur_lst) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut scan_cache_node) };
                freq = ((*((*(cur_node)).entry)).channel).chan_freq;
                if cm_should_add_to_occupied_channels(op_freq, freq, dual_sta_roam_active) {
                    cm_add_to_occupied_channels(freq, rso_cfg, ((1 as i32)) != 0);
                }
                qdf_list_peek_next(list, cur_lst, (((&raw mut (next_lst))) as *mut *mut list_head));
                cur_lst = next_lst;
                next_lst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
            }
        } // label: err
        cm_dump_occupied_chan_list((((&raw mut (*(rso_cfg)).occupied_chan_lst)) as *mut wlan_chan_list));
        if !(list).is_null() {
            wlan_scan_purge_results(list);
        }
    } // label: rel_vdev_ref
    wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
}

// source line 2337
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_update_mlme_fils_info(mut vdev: *mut wlan_objmgr_vdev, mut src_fils_info: *mut wlan_fils_con_info) -> u32 {
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    let mut tgt_info: *mut wlan_fils_connection_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_fils_connection_info);
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL for vdev %d\0".as_ptr()) as *const u8), ((b"wlan_cm_update_mlme_fils_info\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((16 as i32)) as u32);
    }
    if (!(!(src_fils_info).is_null())) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"FILS: vdev:%d Clear fils info\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        __qdf_mem_free(((((*(mlme_priv)).connect_info).fils_con_info) as *mut core::ffi::c_void));
        ((*(mlme_priv)).connect_info).fils_con_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_fils_connection_info);
        return (0 as u32);
    }
    if !(((*(mlme_priv)).connect_info).fils_con_info).is_null() {
        __qdf_mem_free(((((*(mlme_priv)).connect_info).fils_con_info) as *mut core::ffi::c_void));
    }
    ((*(mlme_priv)).connect_info).fils_con_info = ((__qdf_mem_malloc((792u64), ((b"wlan_cm_update_mlme_fils_info\0".as_ptr()) as *const u8), (((2362 as i32)) as u32))) as *mut wlan_fils_connection_info);
    if (!(!(((*(mlme_priv)).connect_info).fils_con_info).is_null())) {
        return (((2 as i32)) as u32);
    }
    tgt_info = ((*(mlme_priv)).connect_info).fils_con_info;
    __qdf_trace_noop((((104 as i32)) as u32), ((b"FILS: vdev:%d update fils info\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    (*(tgt_info)).is_fils_connection = (*(src_fils_info)).is_fils_connection;
    (*(tgt_info)).key_nai_length = (*(src_fils_info)).username_len;
    qdf_mem_copy((((((&raw mut (*(tgt_info)).keyname_nai)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(src_fils_info)).username)) as *mut u8)) as *const core::ffi::c_void), (*(tgt_info)).key_nai_length);
    (*(tgt_info)).realm_len = (*(src_fils_info)).realm_len;
    qdf_mem_copy((((((&raw mut (*(tgt_info)).realm)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(src_fils_info)).realm)) as *mut u8)) as *const core::ffi::c_void), (*(tgt_info)).realm_len);
    (*(tgt_info)).r_rk_length = (*(src_fils_info)).rrk_len;
    qdf_mem_copy((((((&raw mut (*(tgt_info)).r_rk)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(src_fils_info)).rrk)) as *mut u8)) as *const core::ffi::c_void), (*(tgt_info)).r_rk_length);
    (*(tgt_info)).erp_sequence_number = (((*(src_fils_info)).next_seq_num) as u32);
    (*(tgt_info)).auth_type = (((*(src_fils_info)).auth_type) as u8);
    return (0 as u32);
}

// source line 2386
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_update_hlp_info(mut psoc: *mut wlan_objmgr_psoc, mut gen_ie: *const u8, mut len: u16, mut vdev_id: u8, mut flush: bool) {
    let mut vdev: *mut wlan_objmgr_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((2 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL for vdev_id %d\0".as_ptr()) as *const u8), ((b"wlan_cm_update_hlp_info\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return;
    }
    cm_update_hlp_info(vdev, gen_ie, len, flush);
    wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
}

// source line 2404
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_get_fils_connection_info(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> *mut wlan_fils_connection_info {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    let mut fils_info: *mut wlan_fils_connection_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_fils_connection_info);
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((2 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_get_fils_connection_info\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_fils_connection_info);
    }
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_get_fils_connection_info\0".as_ptr()) as *const u8));
        wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_fils_connection_info);
    }
    fils_info = ((*(mlme_priv)).connect_info).fils_con_info;
    wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
    return fils_info;
}

// source line 2432
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_update_fils_ft(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut fils_ft: *mut u8, mut fils_ft_len: u8) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((2 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_update_fils_ft\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_update_fils_ft\0".as_ptr()) as *const u8));
        wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
        return (((16 as i32)) as u32);
    }
    if (((((((!(!(((*(mlme_priv)).connect_info).fils_con_info).is_null()))) || ((!(!(fils_ft).is_null()))))) || ((!((fils_ft_len) != 0))))) || ((!((*(((*(mlme_priv)).connect_info).fils_con_info)).is_fils_connection)))) {
        wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
        return (((16 as i32)) as u32);
    }
    (*(((*(mlme_priv)).connect_info).fils_con_info)).fils_ft_len = fils_ft_len;
    qdf_mem_copy((((((&raw mut (*(((*(mlme_priv)).connect_info).fils_con_info)).fils_ft)) as *mut u8)) as *mut core::ffi::c_void), ((fils_ft) as *const core::ffi::c_void), ((fils_ft_len) as u32));
    wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
    return (0 as u32);
}

// source line 2471
unsafe extern "C" fn wlan_cm_get_mlo_associated_ch_info(mut vdev: *mut wlan_objmgr_vdev, mut scanned_ch_width: u32, mut assoc_chan_info: *mut assoc_channel_info) {
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    let mut des_chan: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut mlo_dev_ctx: *mut wlan_mlo_dev_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_dev_context);
    let mut sta_ctx: *mut wlan_mlo_sta = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_sta);
    let mut i: u8 = 0 as u8;
    let mut mlo_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut temp_assoc_chan_info: *mut assoc_channel_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut assoc_channel_info);
    mlo_dev_ctx = (*(vdev)).mlo_dev_ctx;
    if (!(!(mlo_dev_ctx).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d :mlo_dev_ctx is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_get_mlo_associated_ch_info\0".as_ptr()) as *const u8), ((((*(vdev)).vdev_objmgr).vdev_id) as i32));
        return;
    }
    sta_ctx = (*(mlo_dev_ctx)).sta_ctx;
    if (!(!(sta_ctx).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d :mlo_dev_ctx is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_get_mlo_associated_ch_info\0".as_ptr()) as *const u8), ((((*(vdev)).vdev_objmgr).vdev_id) as i32));
        return;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            if __qdf_test_bit(((i) as u32), (((&raw mut (*(sta_ctx)).wlan_connected_links)) as *mut u64)) {
                mlo_vdev = (*((((&raw mut (*(mlo_dev_ctx)).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((i) as isize));
                des_chan = wlan_vdev_mlme_get_des_chan(mlo_vdev);
                if (!(!(des_chan).is_null())) {
                    __qdf_trace_noop((((104 as i32)) as u32), ((b"NULL des_chan\0".as_ptr()) as *const u8));
                    return;
                }
                if (((*(des_chan)).ch_width) == (scanned_ch_width)) {
                    mlme_priv = wlan_vdev_mlme_get_ext_hdl(mlo_vdev);
                    if (!(!(mlme_priv).is_null())) {
                        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlme_priv is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_get_mlo_associated_ch_info\0".as_ptr()) as *const u8));
                        return;
                    }
                    temp_assoc_chan_info = (((&raw mut ((*(mlme_priv)).connect_info).assoc_chan_info)) as *mut assoc_channel_info);
                    (*(assoc_chan_info)).sec_2g_freq = (*(temp_assoc_chan_info)).sec_2g_freq;
                    __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d: assoc sec_2g_freq:%d\0".as_ptr()) as *const u8), ((((*(mlo_vdev)).vdev_objmgr).vdev_id) as i32), (*(assoc_chan_info)).sec_2g_freq);
                    break '__kf_loop_1;
                }
            }
        }
    }
}

// source line 2536
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_get_associated_ch_info(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut scanned_ch_width: u32, mut assoc_chan_info: *mut assoc_channel_info) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    '__lbl_release: {
        (*(assoc_chan_info)).assoc_ch_width = (((8 as i32)) as u32);
        (*(assoc_chan_info)).sec_2g_freq = (0 as u32);
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((2 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d: vdev not found\0".as_ptr()) as *const u8), ((b"wlan_cm_get_associated_ch_info\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            return;
        }
        if wlan_vdev_mlme_is_mlo_vdev(vdev) {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d: get assoc chan info for mlo connection\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            wlan_cm_get_mlo_associated_ch_info(vdev, scanned_ch_width, assoc_chan_info);
            break '__lbl_release;
        }
        mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
        if (!(!(mlme_priv).is_null())) {
            qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlme_priv is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_get_associated_ch_info\0".as_ptr()) as *const u8));
            break '__lbl_release;
        }
        (*(assoc_chan_info)).assoc_ch_width = (((*(mlme_priv)).connect_info).assoc_chan_info).assoc_ch_width;
        (*(assoc_chan_info)).sec_2g_freq = (((*(mlme_priv)).connect_info).assoc_chan_info).sec_2g_freq;
        __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d: associated_ch_width:%d, sec_2g_freq:%d\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(assoc_chan_info)).assoc_ch_width, (*(assoc_chan_info)).sec_2g_freq);
    } // label: release
    wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
}

// source line 2583
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_update_roam_scan_scheme_bitmap(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut roam_scan_scheme_bitmap: u32) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut rso_cfg: *mut rso_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_config);
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((2 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev%d: vdev object is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_update_roam_scan_scheme_bitmap\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((16 as i32)) as u32);
    }
    rso_cfg = wlan_cm_get_rso_config_fl(vdev, ((b"wlan_cm_update_roam_scan_scheme_bitmap\0".as_ptr()) as *const u8), (((2598 as i32)) as u32));
    if (!(!(rso_cfg).is_null())) {
        wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
        return (((16 as i32)) as u32);
    }
    (*(rso_cfg)).roam_scan_scheme_bitmap = roam_scan_scheme_bitmap;
    wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
    return (0 as u32);
}

// source line 2609
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_set_roam_band_bitmask(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut roam_band_bitmask: u32) -> u32 {
    let mut src_config: cm_roam_values_copy = core::mem::zeroed::<cm_roam_values_copy>();
    (src_config).uint_value = roam_band_bitmask;
    return wlan_cm_roam_cfg_set_value(psoc, vdev_id, (((27 as i32)) as u32), (((&raw mut (src_config))) as *mut cm_roam_values_copy));
}

// source line 2620
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_set_btm_config(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut is_disable_btm: bool) -> u32 {
    let mut src_config: cm_roam_values_copy = core::mem::zeroed::<cm_roam_values_copy>();
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_cm_set_btm_config\0".as_ptr()) as *const u8), (((2631 as i32)) as u32));
    if !(mlme_obj).is_null() {
        (((*(mlme_obj)).cfg).lfr).disable_btm_cfg = is_disable_btm;
    }
    (src_config).bool_value = is_disable_btm;
    return wlan_cm_roam_cfg_set_value(psoc, vdev_id, (((31 as i32)) as u32), (((&raw mut (src_config))) as *mut cm_roam_values_copy));
}

// source line 2641
unsafe extern "C" fn cm_roam_refine_channels(mut vdev: *mut wlan_objmgr_vdev, mut rso_cfg: *mut rso_config, mut chan_info: *mut wlan_roam_scan_channel_list, mut cached_chan_info: *mut rso_chan_info) -> u32 {
    let mut temp_chan_info: rso_chan_info = core::mem::zeroed::<rso_chan_info>();
    let mut computed_chan_info: rso_chan_info = core::mem::zeroed::<rso_chan_info>();
    let mut status: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    '__lbl_done: {
        temp_chan_info = { let mut __init: rso_chan_info = core::mem::zeroed();
__init.num_chan = (0 as u8);
__init };
        computed_chan_info = { let mut __init: rso_chan_info = core::mem::zeroed();
__init.num_chan = (0 as u8);
__init };
        status = (0 as u32);
        (temp_chan_info).num_chan = (*(cached_chan_info)).num_chan;
        (computed_chan_info).num_chan = (*(cached_chan_info)).num_chan;
        (temp_chan_info).freq_list = ((__qdf_mem_malloc((((((temp_chan_info).num_chan) as u64)).wrapping_mul((4u64))), ((b"cm_roam_refine_channels\0".as_ptr()) as *const u8), (((2653 as i32)) as u32))) as *mut u32);
        if (!(!((temp_chan_info).freq_list).is_null())) {
            break '__lbl_done;
        }
        (computed_chan_info).freq_list = ((__qdf_mem_malloc((((((temp_chan_info).num_chan) as u64)).wrapping_mul((4u64))), ((b"cm_roam_refine_channels\0".as_ptr()) as *const u8), (((2657 as i32)) as u32))) as *mut u32);
        if (!(!((computed_chan_info).freq_list).is_null())) {
            break '__lbl_done;
        }
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((temp_chan_info).num_chan) as u32)))) { break '__kf_loop_1; }
                (*((temp_chan_info).freq_list).wrapping_offset((i) as isize)) = (*((*(cached_chan_info)).freq_list).wrapping_offset((i) as isize));
                (*((computed_chan_info).freq_list).wrapping_offset((i) as isize)) = (*((*(cached_chan_info)).freq_list).wrapping_offset((i) as isize));
            }
        }
        status = cm_update_roam_scan_channel_list(wlan_vdev_get_psoc(vdev), vdev, rso_cfg, wlan_vdev_get_id(vdev), (((&raw mut (computed_chan_info))) as *mut rso_chan_info), (temp_chan_info).freq_list, (temp_chan_info).num_chan, ((0 as i32)) != 0);
        if (((0 as u32)) != (status)) {
            break '__lbl_done;
        }
        (*(chan_info)).chan_count = (computed_chan_info).num_chan;
        {
            i = (0 as u32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(chan_info)).chan_count) as u32)))) { break '__kf_loop_2; }
                (*((((&raw mut (*(chan_info)).chan_freq_list)) as *mut u32)).wrapping_offset((i) as isize)) = (*((computed_chan_info).freq_list).wrapping_offset((i) as isize));
            }
        }
    } // label: done
    __qdf_mem_free((((temp_chan_info).freq_list) as *mut core::ffi::c_void));
    __qdf_mem_free((((computed_chan_info).freq_list) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 2686
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_set_roam_band_update(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = 0 as u32;
    let mut rso_cfg: *mut rso_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_config);
    let mut dst_cfg: *mut rso_cfg_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_cfg_params);
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut chan_info: wlan_roam_scan_channel_list = core::mem::zeroed::<wlan_roam_scan_channel_list>();
    '__lbl_done: {
        status = (0 as u32);
        chan_info = { let mut __init: wlan_roam_scan_channel_list = core::mem::zeroed();
__init.vdev_id = (0 as u32);
__init };
        mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_cm_set_roam_band_update\0".as_ptr()) as *const u8), (((2696 as i32)) as u32));
        if (!(!(mlme_obj).is_null())) {
            return (((16 as i32)) as u32);
        }
        if (!((((*(mlme_obj)).cfg).lfr).roam_scan_offload_enabled)) {
            return (((4 as i32)) as u32);
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((2 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_set_roam_band_update\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        rso_cfg = wlan_cm_get_rso_config_fl(vdev, ((b"wlan_cm_set_roam_band_update\0".as_ptr()) as *const u8), (((2710 as i32)) as u32));
        if (!(!(rso_cfg).is_null())) {
            status = (((16 as i32)) as u32);
            break '__lbl_done;
        }
        dst_cfg = (((&raw mut (*(rso_cfg)).cfg_param)) as *mut rso_cfg_params);
        (chan_info).vdev_id = ((vdev_id) as u32);
        if (((*(dst_cfg)).specific_chan_info).num_chan) != 0 {
            status = cm_roam_refine_channels(vdev, rso_cfg, (((&raw mut (chan_info))) as *mut wlan_roam_scan_channel_list), (((&raw mut (*(dst_cfg)).specific_chan_info)) as *mut rso_chan_info));
            if (((0 as u32)) != (status)) {
                break '__lbl_done;
            }
            (chan_info).chan_cache_type = (((1 as i32)) as u8);
        } else {
            if (((*(dst_cfg)).pref_chan_info).num_chan) != 0 {
                status = cm_roam_refine_channels(vdev, rso_cfg, (((&raw mut (chan_info))) as *mut wlan_roam_scan_channel_list), (((&raw mut (*(dst_cfg)).pref_chan_info)) as *mut rso_chan_info));
                if (((0 as u32)) != (status)) {
                    break '__lbl_done;
                }
                (chan_info).chan_cache_type = (((2 as i32)) as u8);
            } else {
                break '__lbl_done;
            }
        }
        status = cm_roam_acquire_lock(vdev);
        if (((0 as u32)) != (status)) {
            break '__lbl_done;
        }
        if (!(((mlme_get_roam_state(psoc, vdev_id)) == ((((2 as i32)) as u32))))) {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"CHAN update received while ROAM RSO not started\0".as_ptr()) as *const u8));
            cm_roam_release_lock(vdev);
            status = (((4 as i32)) as u32);
            break '__lbl_done;
        }
        wlan_cm_tgt_send_roam_freqs(psoc, vdev_id, (((&raw mut (chan_info))) as *mut wlan_roam_scan_channel_list));
        cm_roam_release_lock(vdev);
    } // label: done
    wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
    return status;
    0 as u32
}

// source line 2753
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_get_roam_scan_scheme_bitmap(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut roam_scan_scheme_bitmap: u32 = 0 as u32;
    let mut rso_cfg: *mut rso_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_config);
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((2 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev%d: vdev object is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_get_roam_scan_scheme_bitmap\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (0 as u32);
    }
    rso_cfg = wlan_cm_get_rso_config_fl(vdev, ((b"wlan_cm_get_roam_scan_scheme_bitmap\0".as_ptr()) as *const u8), (((2768 as i32)) as u32));
    if (!(!(rso_cfg).is_null())) {
        wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
        return (0 as u32);
    }
    roam_scan_scheme_bitmap = (*(rso_cfg)).roam_scan_scheme_bitmap;
    wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
    return roam_scan_scheme_bitmap;
}

// source line 2782
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_update_roam_states(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut value: u32, mut states: u32) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut rso_cfg: *mut rso_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_config);
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((2 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev%d: vdev object is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_update_roam_states\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((16 as i32)) as u32);
    }
    rso_cfg = wlan_cm_get_rso_config_fl(vdev, ((b"wlan_cm_update_roam_states\0".as_ptr()) as *const u8), (((2796 as i32)) as u32));
    if (!(!(rso_cfg).is_null())) {
        wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
        return (((16 as i32)) as u32);
    }
    match ((states) as i128) {
        0 => '__kf_sw_1: {
            (*(rso_cfg)).roam_trigger_reason = value;
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (*(rso_cfg)).roam_invoke_fail_reason = value;
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            (*(rso_cfg)).roam_fail_reason = value;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
    return (0 as u32);
}

// source line 2821
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_get_roam_states(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut states: u32) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut roam_states: u32 = (0 as u32);
    let mut rso_cfg: *mut rso_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_config);
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((2 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev%d: vdev object is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_get_roam_states\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (0 as u32);
    }
    rso_cfg = wlan_cm_get_rso_config_fl(vdev, ((b"wlan_cm_get_roam_states\0".as_ptr()) as *const u8), (((2836 as i32)) as u32));
    if (!(!(rso_cfg).is_null())) {
        wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
        return (0 as u32);
    }
    match ((states) as i128) {
        0 => '__kf_sw_1: {
            roam_states = (*(rso_cfg)).roam_trigger_reason;
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            roam_states = (*(rso_cfg)).roam_invoke_fail_reason;
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            roam_states = (*(rso_cfg)).roam_fail_reason;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
    return roam_states;
}

// source line 2862
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_update_roam_rt_stats(mut psoc: *mut wlan_objmgr_psoc, mut value: u8, mut stats: u32) -> u32 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut roam_rt_stats: *mut wlan_cm_roam_rt_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_roam_rt_stats);
    mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_cm_update_roam_rt_stats\0".as_ptr()) as *const u8), (((2868 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get MLME Obj\0".as_ptr()) as *const u8), ((b"wlan_cm_update_roam_rt_stats\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    roam_rt_stats = (((&raw mut (((*(mlme_obj)).cfg).lfr).roam_rt_stats)) as *mut wlan_cm_roam_rt_stats);
    match ((stats) as i128) {
        0 => '__kf_sw_1: {
            (*(roam_rt_stats)).roam_stats_enabled = value;
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (*(roam_rt_stats)).roam_stats_wow_sent = value;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return (0 as u32);
}

// source line 2890
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_get_roam_rt_stats(mut psoc: *mut wlan_objmgr_psoc, mut stats: u32) -> u8 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut roam_rt_stats: *mut wlan_cm_roam_rt_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_roam_rt_stats);
    let mut rstats_value: u8 = (0 as u8);
    mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_cm_get_roam_rt_stats\0".as_ptr()) as *const u8), (((2897 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get MLME Obj\0".as_ptr()) as *const u8), ((b"wlan_cm_get_roam_rt_stats\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u8);
    }
    roam_rt_stats = (((&raw mut (((*(mlme_obj)).cfg).lfr).roam_rt_stats)) as *mut wlan_cm_roam_rt_stats);
    match ((stats) as i128) {
        0 => '__kf_sw_1: {
            rstats_value = (*(roam_rt_stats)).roam_stats_enabled;
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            rstats_value = (*(roam_rt_stats)).roam_stats_wow_sent;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return rstats_value;
}

// source line 2919
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_get_chan_by_bssid_from_rnr(mut vdev: *mut wlan_objmgr_vdev, mut cm_id: u32, mut link_addr: *mut qdf_mac_addr, mut chan: *mut u8, mut op_class: *mut u8) -> u32 {
    let mut rnr: *mut reduced_neighbor_report = (core::ptr::null_mut::<core::ffi::c_void>() as *mut reduced_neighbor_report);
    let mut i: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    (*(chan)) = (0 as u8);
    rnr = ((__qdf_mem_malloc((1060u64), ((b"wlan_get_chan_by_bssid_from_rnr\0".as_ptr()) as *const u8), (((2929 as i32)) as u32))) as *mut reduced_neighbor_report);
    if (!(!(rnr).is_null())) {
        return (((2 as i32)) as u32);
    }
    status = wlan_cm_get_rnr(vdev, cm_id, rnr);
    if (((0 as u32)) != (status)) {
        __qdf_mem_free(((rnr) as *mut core::ffi::c_void));
        return status;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((33 as i32)))) { break '__kf_loop_1; }
            if (!((((*((((&raw mut (*(rnr)).bss_info)) as *mut rnr_bss_info)).wrapping_offset((i) as isize))).channel_number) != 0)) {
                continue '__kf_loop_1;
            }
            if qdf_is_macaddr_equal(((link_addr) as *const qdf_mac_addr), (((((&raw mut ((*((((&raw mut (*(rnr)).bss_info)) as *mut rnr_bss_info)).wrapping_offset((i) as isize))).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
                (*(chan)) = ((((*((((&raw mut (*(rnr)).bss_info)) as *mut rnr_bss_info)).wrapping_offset((i) as isize))).channel_number) as u8);
                (*(op_class)) = ((((*((((&raw mut (*(rnr)).bss_info)) as *mut rnr_bss_info)).wrapping_offset((i) as isize))).operating_class) as u8);
                break '__kf_loop_1;
            }
        }
    }
    __qdf_mem_free(((rnr) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 2961
unsafe extern "C" fn mlo_rnr_link_id_cmp(mut rnr_bss_info: *mut rnr_bss_info, mut link_id: u8) -> bool {
    if !(rnr_bss_info).is_null() {
        return ((((link_id) as i32)) == (((rnr_mld_info::__bf_get_link_id((((&raw mut (*(rnr_bss_info)).mld_info)) as *const rnr_mld_info))) as i32)));
    }
    return ((0 as i32)) != 0;
}

// source line 2970
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_get_chan_by_link_id_from_rnr(mut vdev: *mut wlan_objmgr_vdev, mut cm_id: u32, mut link_id: u8, mut chan: *mut u8, mut op_class: *mut u8) -> u32 {
    let mut rnr: *mut reduced_neighbor_report = (core::ptr::null_mut::<core::ffi::c_void>() as *mut reduced_neighbor_report);
    let mut i: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    (*(chan)) = (0 as u8);
    rnr = ((__qdf_mem_malloc((1060u64), ((b"wlan_get_chan_by_link_id_from_rnr\0".as_ptr()) as *const u8), (((2980 as i32)) as u32))) as *mut reduced_neighbor_report);
    if (!(!(rnr).is_null())) {
        return (((2 as i32)) as u32);
    }
    status = wlan_cm_get_rnr(vdev, cm_id, rnr);
    if (((0 as u32)) != (status)) {
        __qdf_mem_free(((rnr) as *mut core::ffi::c_void));
        return status;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((33 as i32)))) { break '__kf_loop_1; }
            if (!((((*((((&raw mut (*(rnr)).bss_info)) as *mut rnr_bss_info)).wrapping_offset((i) as isize))).channel_number) != 0)) {
                continue '__kf_loop_1;
            }
            if mlo_rnr_link_id_cmp((((((((&raw mut (*(rnr)).bss_info)) as *mut rnr_bss_info)).wrapping_offset((i) as isize))) as *mut rnr_bss_info), link_id) {
                (*(chan)) = ((((*((((&raw mut (*(rnr)).bss_info)) as *mut rnr_bss_info)).wrapping_offset((i) as isize))).channel_number) as u8);
                (*(op_class)) = ((((*((((&raw mut (*(rnr)).bss_info)) as *mut rnr_bss_info)).wrapping_offset((i) as isize))).operating_class) as u8);
                break '__kf_loop_1;
            }
        }
    }
    __qdf_mem_free(((rnr) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 3005
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_sta_mlme_vdev_roam_notify(mut vdev_mlme: *mut vdev_mlme_obj, mut data_len: u16, mut data: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = (0 as u32);
    status = cm_roam_sync_event_handler_cb((*(vdev_mlme)).vdev, ((data) as *mut u8), ((data_len) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to process roam synch event\0".as_ptr()) as *const u8), ((b"wlan_cm_sta_mlme_vdev_roam_notify\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 3019
unsafe extern "C" fn cm_handle_roam_offload_events(mut roam_event: *mut roam_offload_roam_event) {
    match (((*(roam_event)).reason) as i128) {
        5 => '__kf_sw_1: {
            {
                let mut bssid: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
                (*((((&raw mut (bssid).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*(roam_event)).notif_params) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut (bssid).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*(roam_event)).notif_params) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut (bssid).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*(roam_event)).notif_params) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut (bssid).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*(roam_event)).notif_params) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut (bssid).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((*(roam_event)).notif_params1) & ((((255 as i32)) as u32)))) as u8);
                (*((((&raw mut (bssid).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((((((*(roam_event)).notif_params1) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
                cm_handle_roam_reason_ho_failed((*(roam_event)).vdev_id, bssid, (*(roam_event)).hw_mode_trans_ind);
            }
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            cm_invalid_roam_reason_handler((((*(roam_event)).vdev_id) as u32), (*(roam_event)).notif, (*(roam_event)).notif_params);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
}

// source line 3046
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_vdev_disconnect_event_handler(mut data: *mut vdev_disconnect_event_data) -> u32 {
    return cm_handle_disconnect_reason(data);
}

// source line 3052
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_roam_auth_offload_event_handler(mut auth_event: *mut auth_offload_event) -> u32 {
    return cm_handle_auth_offload(auth_event);
}

// source line 3058
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_roam_pmkid_request_handler(mut data: *mut roam_pmkid_req_event) -> u32 {
    let mut status: u32 = cm_roam_pmkid_req_ind((*(data)).psoc, (*(data)).vdev_id, data);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Pmkid request failed\0".as_ptr()) as *const u8), ((b"cm_roam_pmkid_request_handler\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 3097
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_roam_vendor_handoff_event_handler(mut psoc: *mut wlan_objmgr_psoc, mut data: *mut roam_vendor_handoff_params) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    let mut vendor_handoff_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut status: u32 = 0 as u32;
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (((*(data)).vdev_id) as u8), (((67 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL for vdev %d\0".as_ptr()) as *const u8), ((b"cm_roam_vendor_handoff_event_handler\0".as_ptr()) as *const u8), (*(data)).vdev_id);
        return;
    }
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        return;
    }
    vendor_handoff_context = (((*(mlme_priv)).cm_roam).vendor_handoff_param).vendor_handoff_context;
    wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
    status = cm_roam_update_vendor_handoff_config(psoc, data);
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Failed to update params in rso_config struct\0".as_ptr()) as *const u8));
    }
    status = mlme_cm_osif_get_vendor_handoff_params(psoc, vendor_handoff_context);
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Failed to free vendor handoff request\0".as_ptr()) as *const u8));
        return;
    }
    __qdf_trace_noop((((104 as i32)) as u32), ((b"Reset vendor handoff req in progress context\0".as_ptr()) as *const u8));
    (((*(mlme_priv)).cm_roam).vendor_handoff_param).req_in_progress = ((0 as i32)) != 0;
    (((*(mlme_priv)).cm_roam).vendor_handoff_param).vendor_handoff_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
}

// source line 3139
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_roam_event_handler(mut roam_event: *mut roam_offload_roam_event) -> u32 {
    let __kf_sw_s_1: usize = match (((*(roam_event)).reason) as i128) {
        8 => 0,
        2 => 1,
        1 => 2,
        4 => 3,
        5 => 4,
        0 => 5,
        7 => 6,
        6 => 7,
        9 => 8,
        _ => 9,
    };
    '__kf_sw_1: {
        if __kf_sw_s_1 <= 0 {
            cm_handle_roam_reason_btm((*(roam_event)).vdev_id);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 1 {
            cm_handle_roam_reason_bmiss((*(roam_event)).vdev_id, (*(roam_event)).rssi);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 2 {
            cm_handle_roam_reason_better_ap((*(roam_event)).vdev_id, (*(roam_event)).rssi);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 3 {
            cm_handle_roam_reason_suitable_ap((*(roam_event)).vdev_id, (*(roam_event)).rssi);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 4 {
            if (*(roam_event)).rso_timer_stopped {
                wlan_cm_rso_stop_continue_disconnect((*(roam_event)).psoc, (*(roam_event)).vdev_id, ((1 as i32)) != 0);
            }
        }
        if __kf_sw_s_1 <= 5 {
            cm_handle_roam_offload_events(roam_event);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 6 {
            if ((((((*(roam_event)).rso_timer_stopped) as i32)) != 0) && ((((((*(roam_event)).notif) == ((((4 as i32)) as u32)))) || ((((*(roam_event)).notif) == ((((5 as i32)) as u32))))))) {
                wlan_cm_rso_stop_continue_disconnect((*(roam_event)).psoc, (*(roam_event)).vdev_id, ((0 as i32)) != 0);
            }
            cm_rso_cmd_status_event_handler((*(roam_event)).vdev_id, (*(roam_event)).notif);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 7 {
            cm_handle_roam_reason_invoke_roam_fail((*(roam_event)).vdev_id, (*(roam_event)).notif_params, (*(roam_event)).hw_mode_trans_ind);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 8 {
            cm_handle_roam_reason_deauth((*(roam_event)).vdev_id, (*(roam_event)).notif_params, (*(roam_event)).deauth_disassoc_frame, (*(roam_event)).notif_params1);
            break '__kf_sw_1;
        }
        if __kf_sw_s_1 <= 9 {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"Unhandled roam event with reason 0x%x for vdev_id %u\0".as_ptr()) as *const u8), (*(roam_event)).reason, (((*(roam_event)).vdev_id) as i32));
            break '__kf_sw_1;
        }
    }
    return (0 as u32);
}

// source line 3207
unsafe extern "C" fn cm_btm_update_reject_ml_ap_info(mut entry: *mut sir_rssi_disallow_lst, mut deny_list: *mut roam_denylist_timeout) {
    qdf_copy_macaddr((((&raw mut ((*(entry)).reject_mlo_ap_info).mld_addr)) as *mut qdf_mac_addr), (((((&raw mut ((*(deny_list)).reject_mlo_ap_info).mld_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
    qdf_mem_copy((((((&raw mut ((*(entry)).reject_mlo_ap_info).tried_links)) as *mut [u32; 10])) as *mut core::ffi::c_void), (((((&raw mut ((*(deny_list)).reject_mlo_ap_info).tried_links)) as *mut [u32; 10])) as *const core::ffi::c_void), ((((((((*(deny_list)).reject_mlo_ap_info).tried_link_count) as u64)).wrapping_mul((4u64)))) as u32));
    ((*(entry)).reject_mlo_ap_info).tried_link_count = ((*(deny_list)).reject_mlo_ap_info).tried_link_count;
}

// source line 3221
unsafe extern "C" fn cm_upadte_ap_mlo_info_received_from_fw(mut ap_info: *mut reject_ap_info, mut entry: *mut sir_rssi_disallow_lst) {
    qdf_copy_macaddr((((&raw mut ((*(ap_info)).reject_mlo_ap_info).mld_addr)) as *mut qdf_mac_addr), (((((&raw mut ((*(entry)).reject_mlo_ap_info).mld_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
    qdf_mem_copy((((((&raw mut ((*(ap_info)).reject_mlo_ap_info).tried_links)) as *mut [u32; 10])) as *mut core::ffi::c_void), (((((&raw mut ((*(entry)).reject_mlo_ap_info).tried_links)) as *mut [u32; 10])) as *const core::ffi::c_void), ((((((((*(entry)).reject_mlo_ap_info).tried_link_count) as u64)).wrapping_mul((4u64)))) as u32));
    ((*(ap_info)).reject_mlo_ap_info).tried_link_count = ((*(entry)).reject_mlo_ap_info).tried_link_count;
}

// source line 3246
unsafe extern "C" fn cm_add_bssid_to_reject_list(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut entry: *mut sir_rssi_disallow_lst) {
    let mut ap_info: reject_ap_info = core::mem::zeroed::<reject_ap_info>();
    qdf_mem_zero((((((&raw mut (ap_info))) as *mut reject_ap_info)) as *mut core::ffi::c_void), (((104u64)) as u32));
    (ap_info).bssid = (*(entry)).bssid;
    (ap_info).reject_ap_type = (((4 as i32)) as u32);
    ((ap_info).rssi_reject_params).expected_rssi = (*(entry)).expected_rssi;
    ((ap_info).rssi_reject_params).retry_delay = (*(entry)).retry_delay;
    (ap_info).reject_reason = (*(entry)).reject_reason;
    (ap_info).source = (*(entry)).source;
    ((ap_info).rssi_reject_params).received_time = (*(entry)).received_time;
    ((ap_info).rssi_reject_params).original_timeout = (*(entry)).original_timeout;
    cm_upadte_ap_mlo_info_received_from_fw((((&raw mut (ap_info))) as *mut reject_ap_info), entry);
    wlan_update_mlo_reject_ap_info(pdev, vdev_id, (((&raw mut (ap_info))) as *mut reject_ap_info));
    wlan_dlm_add_bssid_to_reject_list(pdev, (((&raw mut (ap_info))) as *mut reject_ap_info));
}

// source line 3268
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_btm_denylist_event_handler(mut psoc: *mut wlan_objmgr_psoc, mut list: *mut roam_denylist_event) -> u32 {
    let mut i: u32 = 0 as u32;
    let mut pdev_id: u32 = 0 as u32;
    let mut entry: sir_rssi_disallow_lst = core::mem::zeroed::<sir_rssi_disallow_lst>();
    let mut denylist: *mut roam_denylist_timeout = (core::ptr::null_mut::<core::ffi::c_void>() as *mut roam_denylist_timeout);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    pdev_id = wlan_get_pdev_id_from_vdev_id(psoc, (*(list)).vdev_id, (((77 as i32)) as u32));
    if ((pdev_id) == ((4294967295 as u32))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pdev id\0".as_ptr()) as *const u8), ((b"cm_btm_denylist_event_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    pdev = wlan_objmgr_get_pdev_by_id(psoc, ((pdev_id) as u8), (((77 as i32)) as u32));
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pdev\0".as_ptr()) as *const u8), ((b"cm_btm_denylist_event_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    __qdf_trace_noop((((104 as i32)) as u32), ((b"Received Denylist event from FW num entries %d\0".as_ptr()) as *const u8), (*(list)).num_entries);
    denylist = (((((((&raw mut (*(list)).roam_denylist)) as *mut roam_denylist_timeout)).wrapping_offset(((0 as i32)) as isize))) as *mut roam_denylist_timeout);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(list)).num_entries))) { break '__kf_loop_1; }
            qdf_mem_zero((((((&raw mut (entry))) as *mut sir_rssi_disallow_lst)) as *mut core::ffi::c_void), (((120u64)) as u32));
            (entry).bssid = (*(denylist)).bssid;
            (entry).time_during_rejection = (*(denylist)).received_time;
            (entry).reject_reason = (*(denylist)).reject_reason;
            (entry).source = (if ((*(denylist)).source) != 0 { (*(denylist)).source } else { (((2 as i32)) as u32) });
            (entry).original_timeout = (*(denylist)).original_timeout;
            (entry).received_time = (*(denylist)).received_time;
            if (((!(((*(denylist)).timeout) != 0))) && ((!(((*(denylist)).rssi) != 0)))) {
                continue '__kf_loop_1;
            } else {
                if ((*(denylist)).timeout) != 0 {
                    (entry).retry_delay = (*(denylist)).timeout;
                    (entry).expected_rssi = (0 as i8);
                } else {
                    (entry).retry_delay = (*(denylist)).timeout;
                    (entry).expected_rssi = (((*(denylist)).rssi) as i8);
                }
            }
            cm_btm_update_reject_ml_ap_info((((&raw mut (entry))) as *mut sir_rssi_disallow_lst), denylist);
            cm_add_bssid_to_reject_list(pdev, (*(list)).vdev_id, (((&raw mut (entry))) as *mut sir_rssi_disallow_lst));
            { let __old = denylist; let __nv = (__old).wrapping_offset(1); denylist = __nv; __old };
        }
    }
    wlan_objmgr_pdev_release_ref(pdev, (((77 as i32)) as u32));
    return (0 as u32);
}

// source line 3324
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_roam_scan_ch_list_event_handler(mut data: *mut cm_roam_scan_ch_resp) -> u32 {
    return cm_handle_scan_ch_list_data(data);
}

// source line 3342
unsafe extern "C" fn cm_roam_stats_get_trigger_detail_str(mut neigh_rpt: *mut wmi_neighbor_report_data, mut ptr: *mut wmi_roam_trigger_info, mut buf: *mut u8, mut is_full_scan: bool, mut vdev_id: u8) {
    let mut buf_cons: u16 = 0 as u16;
    let mut buf_left: u16 = (((250 as i32)) as u16);
    let mut temp: *mut u8 = buf;
    buf_cons = ((snprintf(temp, ((buf_left) as u64), ((b"Reason: \"%s\" \0".as_ptr()) as *const u8), mlme_get_roam_trigger_str((*(ptr)).trigger_reason))) as u16);
    { let __old = temp; let __nv = __old.wrapping_offset((((buf_cons) as i32)) as isize); temp = __nv; __nv };
    { let __old = buf_left; let __nv = __old.wrapping_sub(((((buf_cons) as i32)) as u16)); buf_left = __nv; __nv };
    if ((*(ptr)).trigger_sub_reason) != 0 {
        buf_cons = ((snprintf(temp, ((buf_left) as u64), ((b"Sub-Reason: %s\0".as_ptr()) as *const u8), mlme_get_sub_reason_str((*(ptr)).trigger_sub_reason))) as u16);
        { let __old = temp; let __nv = __old.wrapping_offset((((buf_cons) as i32)) as isize); temp = __nv; __nv };
        { let __old = buf_left; let __nv = __old.wrapping_sub(((((buf_cons) as i32)) as u16)); buf_left = __nv; __nv };
    }
    match (((*(ptr)).trigger_reason) as i128) {
        1 | 2 | 4 | 6 | 7 | 8 | 14 | 9 | 11 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            cm_roam_btm_req_event(neigh_rpt, (((&raw mut (*(ptr)).btm_trig_data)) as *mut wmi_roam_btm_trigger_data), ptr, vdev_id, ((0 as i32)) != 0);
            buf_cons = ((snprintf(temp, ((buf_left) as u64), ((b"Req_mode: %d Disassoc_timer: %d\0".as_ptr()) as *const u8), ((*(ptr)).btm_trig_data).btm_request_mode, { let __a: u32 = ((*(ptr)).btm_trig_data).disassoc_timer; let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) as u16);
            { let __old = temp; let __nv = __old.wrapping_offset((((buf_cons) as i32)) as isize); temp = __nv; __nv };
            { let __old = buf_left; let __nv = __old.wrapping_sub(((((buf_cons) as i32)) as u16)); buf_left = __nv; __nv };
            buf_cons = ((snprintf(temp, ((buf_left) as u64), ((b"validity_interval: %d candidate_list_cnt: %d resp_status: %d, bss_termination_timeout: %d, mbo_assoc_retry_timeout: %d\0".as_ptr()) as *const u8), { let __a: u32 = ((*(ptr)).btm_trig_data).validity_interval; let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }, ((*(ptr)).btm_trig_data).candidate_list_count, ((*(ptr)).btm_trig_data).btm_resp_status, ((*(ptr)).btm_trig_data).btm_bss_termination_timeout, ((*(ptr)).btm_trig_data).btm_mbo_assoc_retry_timeout)) as u16);
            { let __old = buf_left; let __nv = __old.wrapping_sub(((((buf_cons) as i32)) as u16)); buf_left = __nv; __nv };
            { let __old = temp; let __nv = __old.wrapping_offset((((buf_cons) as i32)) as isize); temp = __nv; __nv };
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            buf_cons = ((snprintf(temp, ((buf_left) as u64), ((b"CU: %d %% \0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_cu_trig_data(((ptr) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_cu_trigger_data)).cu_load)) as *const u32))) as u16);
            { let __old = temp; let __nv = __old.wrapping_offset((((buf_cons) as i32)) as isize); temp = __nv; __nv };
            { let __old = buf_left; let __nv = __old.wrapping_sub(((((buf_cons) as i32)) as u16)); buf_left = __nv; __nv };
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            buf_cons = ((snprintf(temp, ((buf_left) as u64), ((b"Type: %d Reason: %d \0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_deauth_trig_data(((ptr) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_deauth_trigger_data)).r#type)) as *const u32), core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_deauth_trig_data(((ptr) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_deauth_trigger_data)).reason)) as *const u32))) as u16);
            { let __old = temp; let __nv = __old.wrapping_offset((((buf_cons) as i32)) as isize); temp = __nv; __nv };
            { let __old = buf_left; let __nv = __old.wrapping_sub(((((buf_cons) as i32)) as u16)); buf_left = __nv; __nv };
            break '__kf_sw_1;
        },
        3 | 5 => '__kf_sw_1: {
            if (*(ptr)).common_roam {
                buf_cons = ((snprintf(temp, ((buf_left) as u64), ((b"Cur_Rssi threshold:%d Current AP RSSI: %d\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_low_rssi_trig_data(((ptr) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_trigger_low_rssi_data)).roam_rssi_threshold)) as *const u8)) as i32), ((core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_low_rssi_trig_data(((ptr) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_trigger_low_rssi_data)).current_rssi)) as *const u8)) as i32))) as u16);
            } else {
                buf_cons = ((snprintf(temp, ((buf_left) as u64), ((b"Cur_Rssi threshold:%d Current AP RSSI: %d\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_rssi_trig_data(((ptr) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_rssi_trigger_data)).threshold)) as *const u32), (*(ptr)).current_rssi)) as u16);
            }
            { let __old = temp; let __nv = __old.wrapping_offset((((buf_cons) as i32)) as isize); temp = __nv; __nv };
            { let __old = buf_left; let __nv = __old.wrapping_sub(((((buf_cons) as i32)) as u16)); buf_left = __nv; __nv };
            break '__kf_sw_1;
        },
        17 => '__kf_sw_1: {
            cm_roam_btm_resp_event(ptr, (core::ptr::null_mut::<core::ffi::c_void>() as *mut roam_btm_response_data), vdev_id, ((1 as i32)) != 0);
            if (core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_wtc_btm_trig_data(((ptr) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_wtc_btm_trigger_data)).wtc_candi_rssi_ext_present)) as *const u32)) != 0 {
                buf_cons = ((snprintf(temp, ((buf_left) as u64), ((b"Roaming Mode: %d, Trigger Reason: %d, Sub code:%d, wtc mode:%d, wtc scan mode:%d, wtc rssi th:%d, wtc candi rssi th_2g:%d, wtc_candi_rssi_th_5g:%d, wtc_candi_rssi_th_6g:%d\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_wtc_btm_trig_data(((ptr) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_wtc_btm_trigger_data)).roaming_mode)) as *const u32), core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_wtc_btm_trig_data(((ptr) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_wtc_btm_trigger_data)).vsie_trigger_reason)) as *const u32), core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_wtc_btm_trig_data(((ptr) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_wtc_btm_trigger_data)).sub_code)) as *const u32), core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_wtc_btm_trig_data(((ptr) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_wtc_btm_trigger_data)).wtc_mode)) as *const u32), core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_wtc_btm_trig_data(((ptr) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_wtc_btm_trigger_data)).wtc_scan_mode)) as *const u32), core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_wtc_btm_trig_data(((ptr) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_wtc_btm_trigger_data)).wtc_rssi_th)) as *const u32), core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_wtc_btm_trig_data(((ptr) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_wtc_btm_trigger_data)).wtc_candi_rssi_th)) as *const u32), core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_wtc_btm_trig_data(((ptr) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_wtc_btm_trigger_data)).wtc_candi_rssi_th_5g)) as *const u32), core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_wtc_btm_trig_data(((ptr) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_wtc_btm_trigger_data)).wtc_candi_rssi_th_6g)) as *const u32))) as u16);
            } else {
                buf_cons = ((snprintf(temp, ((buf_left) as u64), ((b"Roaming Mode: %d, Trigger Reason: %d, Sub code:%d, wtc mode:%d, wtc scan mode:%d, wtc rssi th:%d, wtc candi rssi th:%d\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_wtc_btm_trig_data(((ptr) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_wtc_btm_trigger_data)).roaming_mode)) as *const u32), core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_wtc_btm_trig_data(((ptr) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_wtc_btm_trigger_data)).vsie_trigger_reason)) as *const u32), core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_wtc_btm_trig_data(((ptr) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_wtc_btm_trigger_data)).sub_code)) as *const u32), core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_wtc_btm_trig_data(((ptr) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_wtc_btm_trigger_data)).wtc_mode)) as *const u32), core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_wtc_btm_trig_data(((ptr) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_wtc_btm_trigger_data)).wtc_scan_mode)) as *const u32), core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_wtc_btm_trig_data(((ptr) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_wtc_btm_trigger_data)).wtc_rssi_th)) as *const u32), core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_wtc_btm_trig_data(((ptr) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_wtc_btm_trigger_data)).wtc_candi_rssi_th)) as *const u32))) as u16);
            }
            { let __old = temp; let __nv = __old.wrapping_offset((((buf_cons) as i32)) as isize); temp = __nv; __nv };
            { let __old = buf_left; let __nv = __old.wrapping_sub(((((buf_cons) as i32)) as u16)); buf_left = __nv; __nv };
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
}

// source line 3479
unsafe extern "C" fn cm_roam_stats_print_trigger_info(mut psoc: *mut wlan_objmgr_psoc, mut neigh_rpt: *mut wmi_neighbor_report_data, mut data: *mut wmi_roam_trigger_info, mut scan_data: *mut wmi_roam_scan_data, mut vdev_id: u8, mut is_full_scan: bool) {
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut time: [u8; 24] = core::mem::zeroed::<[u8; 24]>();
    let mut status: u32 = 0 as u32;
    buf = ((__qdf_mem_malloc((((250 as i32)) as u64), ((b"cm_roam_stats_print_trigger_info\0".as_ptr()) as *const u8), (((3489 as i32)) as u32))) as *mut u8);
    if (!(!(buf).is_null())) {
        return;
    }
    cm_roam_stats_get_trigger_detail_str(neigh_rpt, data, buf, is_full_scan, vdev_id);
    mlme_get_converted_timestamp((*(data)).timestamp, (((&raw mut (time))) as *mut u8));
    cm_roam_trigger_info_event(data, scan_data, vdev_id, is_full_scan);
    qdf_trace_msg((((104 as i32)) as u32), (((4 as i32)) as u32), ((b"%s [ROAM_TRIGGER]: VDEV[%d] %s\0".as_ptr()) as *const u8), (((&raw mut (time))) as *mut u8), ((vdev_id) as i32), buf);
    __qdf_mem_free(((buf) as *mut core::ffi::c_void));
    status = wlan_cm_update_roam_states(psoc, vdev_id, (*(data)).trigger_reason, (0 as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to update rt stats trigger reason\0".as_ptr()) as *const u8), ((b"cm_roam_stats_print_trigger_info\0".as_ptr()) as *const u8));
    }
}

// source line 3522
unsafe extern "C" fn cm_roam_stats_print_btm_rsp_info(mut trigger_info: *mut wmi_roam_trigger_info, mut data: *mut roam_btm_response_data, mut vdev_id: u8, mut is_wtc: bool) {
    let mut time: [u8; 24] = core::mem::zeroed::<[u8; 24]>();
    mlme_get_converted_timestamp((*(data)).timestamp, (((&raw mut (time))) as *mut u8));
    qdf_trace_msg((((104 as i32)) as u32), (((4 as i32)) as u32), ((b"%s [BTM RSP]:VDEV[%d], Status:%d, VSIE reason:%d, BSSID: %pM\0".as_ptr()) as *const u8), (((&raw mut (time))) as *mut u8), ((vdev_id) as i32), (*(data)).btm_status, (*(data)).vsie_reason, (((&raw mut ((*(data)).target_bssid).bytes)) as *mut u8));
    cm_roam_btm_resp_event(trigger_info, data, vdev_id, is_wtc);
}

// source line 3547
unsafe extern "C" fn cm_roam_stats_print_roam_initial_info(mut data: *mut roam_initial_data, mut vdev_id: u8) {
    qdf_trace_msg((((104 as i32)) as u32), (((4 as i32)) as u32), ((b"[ROAM INIT INFO]: VDEV[%d], roam_full_scan_count: %d, rssi_th: %d, cu_th: %d, fw_cancel_timer_bitmap: %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(data)).roam_full_scan_count, (*(data)).rssi_th, (*(data)).cu_th, (*(data)).fw_cancel_timer_bitmap);
}

// source line 3572
unsafe extern "C" fn cm_roam_update_next_rssi_threshold(mut psoc: *mut wlan_objmgr_psoc, mut next_rssi_threshold: u32, mut vdev_id: u8) {
    let mut src_config: cm_roam_values_copy = core::mem::zeroed::<cm_roam_values_copy>();
    (src_config).uint_value = next_rssi_threshold;
    wlan_cm_roam_cfg_set_value(psoc, vdev_id, (((14 as i32)) as u32), (((&raw mut (src_config))) as *mut cm_roam_values_copy));
}

// source line 3593
unsafe extern "C" fn cm_roam_stats_process_roam_msg_info(mut psoc: *mut wlan_objmgr_psoc, mut data: *mut roam_msg_info, mut vdev_id: u8) {
    let mut time: [u8; 24] = core::mem::zeroed::<[u8; 24]>();
    static msg_id1_str: [u8; 19] = [82u8, 111u8, 97u8, 109u8, 32u8, 82u8, 83u8, 83u8, 73u8, 32u8, 84u8, 72u8, 32u8, 82u8, 101u8, 115u8, 101u8, 116u8, 0u8];
    if (((((*(data)).msg_id) == ((((1 as i32)) as u32)))) || ((((*(data)).msg_id) == ((((2 as i32)) as u32))))) {
        mlme_get_converted_timestamp((*(data)).timestamp, (((&raw mut (time))) as *mut u8));
        qdf_trace_msg((((104 as i32)) as u32), (((4 as i32)) as u32), ((b"%s [ROAM MSG INFO]: VDEV[%d] %s, Current rssi: %d dbm, next_rssi_threshold: %d dbm\0".as_ptr()) as *const u8), (((&raw mut (time))) as *mut u8), ((vdev_id) as i32), (((&raw const (msg_id1_str))) as *const u8), (*(data)).msg_param1, (*(data)).msg_param2);
        cm_roam_update_next_rssi_threshold(psoc, (*(data)).msg_param2, vdev_id);
    }
}

// source line 3622
unsafe extern "C" fn cm_stats_log_roam_scan_candidates(mut ap: *mut wmi_roam_candidate_info, mut num_entries: u8) {
    let mut i: u16 = 0 as u16;
    let mut time: [u8; 24] = core::mem::zeroed::<[u8; 24]>();
    let mut time2: [u8; 24] = core::mem::zeroed::<[u8; 24]>();
    qdf_trace_msg((((104 as i32)) as u32), (((4 as i32)) as u32), ((b"%62s%62s\0".as_ptr()) as *const u8), ((b"==============================================================\0".as_ptr()) as *mut u8), ((b"==============================================================\0".as_ptr()) as *mut u8));
    qdf_trace_msg((((104 as i32)) as u32), (((4 as i32)) as u32), ((b"%13s %16s %8s %4s %4s %5s/%3s %3s/%3s %7s %7s %6s %12s %20s\0".as_ptr()) as *const u8), ((b"AP BSSID\0".as_ptr()) as *mut u8), ((b"TSTAMP\0".as_ptr()) as *mut u8), ((b"CH\0".as_ptr()) as *mut u8), ((b"TY\0".as_ptr()) as *mut u8), ((b"ETP\0".as_ptr()) as *mut u8), ((b"RSSI\0".as_ptr()) as *mut u8), ((b"SCR\0".as_ptr()) as *mut u8), ((b"CU%\0".as_ptr()) as *mut u8), ((b"SCR\0".as_ptr()) as *mut u8), ((b"TOT_SCR\0".as_ptr()) as *mut u8), ((b"BL_RSN\0".as_ptr()) as *mut u8), ((b"BL_SRC\0".as_ptr()) as *mut u8), ((b"BL_TSTAMP\0".as_ptr()) as *mut u8), ((b"BL_TIMEOUT(ms)\0".as_ptr()) as *mut u8));
    qdf_trace_msg((((104 as i32)) as u32), (((4 as i32)) as u32), ((b"%62s%62s\0".as_ptr()) as *const u8), ((b"==============================================================\0".as_ptr()) as *mut u8), ((b"==============================================================\0".as_ptr()) as *mut u8));
    if ((((num_entries) as i32)) > ((9 as i32))) {
        num_entries = (((9 as i32)) as u8);
    }
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((num_entries) as i32)))) { break '__kf_loop_1; }
            mlme_get_converted_timestamp((*(ap)).timestamp, (((&raw mut (time))) as *mut u8));
            mlme_get_converted_timestamp((*(ap)).dl_timestamp, (((&raw mut (time2))) as *mut u8));
            qdf_trace_msg((((104 as i32)) as u32), (((4 as i32)) as u32), ((b"%pM %17s %4d %-4s %4d %3d/%-4d %2d/%-4d %5d %7d %7d %17s %9d\0".as_ptr()) as *const u8), (((&raw mut ((*(ap)).bssid).bytes)) as *mut u8), (((&raw mut (time))) as *mut u8), (((*(ap)).freq) as i32), (if (((((*(ap)).r#type) as i32)) == ((0 as i32))) { ((b"C_AP\0".as_ptr()) as *mut u8) } else { (if (((((*(ap)).r#type) as i32)) == ((2 as i32))) { ((b"R_AP\0".as_ptr()) as *mut u8) } else { ((b"P_AP\0".as_ptr()) as *mut u8) }) }), (*(ap)).etp, (*(ap)).rssi, (*(ap)).rssi_score, (*(ap)).cu_load, (*(ap)).cu_score, (*(ap)).total_score, (*(ap)).dl_reason, (*(ap)).dl_source, (((&raw mut (time2))) as *mut u8), (*(ap)).dl_original_timeout);
            cm_roam_candidate_info_event(ap, ((i) as u8));
            { let __old = ap; let __nv = (__old).wrapping_offset(1); ap = __nv; __old };
        }
    }
}

// source line 3663
unsafe extern "C" fn cm_get_roam_scan_type_str(mut roam_scan_type: u32) -> *mut u8 {
    match ((roam_scan_type) as i128) {
        0 => '__kf_sw_1: {
            return ((b"PARTIAL\0".as_ptr()) as *mut u8);
        },
        1 => '__kf_sw_1: {
            return ((b"FULL\0".as_ptr()) as *mut u8);
        },
        2 => '__kf_sw_1: {
            return ((b"NO SCAN\0".as_ptr()) as *mut u8);
        },
        3 => '__kf_sw_1: {
            return ((b"Higher Band: 5 GHz + 6 GHz\0".as_ptr()) as *mut u8);
        },
        4 => '__kf_sw_1: {
            return ((b"Higher Band : 6 GHz\0".as_ptr()) as *mut u8);
        },
        _ => '__kf_sw_1: {
            return ((b"UNKNOWN\0".as_ptr()) as *mut u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)
}

// source line 3696
unsafe extern "C" fn cm_roam_stats_print_scan_info(mut psoc: *mut wlan_objmgr_psoc, mut scan: *mut wmi_roam_scan_data, mut vdev_id: u8, mut trigger: u32, mut timestamp: u32) {
    let mut num_ch: u16 = (*(scan)).num_chan;
    let mut buf_cons: u16 = (0 as u16);
    let mut buf_left: u16 = (((300 as i32)) as u16);
    let mut i: u8 = 0 as u8;
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut buf1: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut tmp: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut time: [u8; 24] = core::mem::zeroed::<[u8; 24]>();
    cm_roam_scan_info_event(psoc, scan, vdev_id);
    buf = ((__qdf_mem_malloc((((300 as i32)) as u64), ((b"cm_roam_stats_print_scan_info\0".as_ptr()) as *const u8), (((3709 as i32)) as u32))) as *mut u8);
    if (!(!(buf).is_null())) {
        return;
    }
    tmp = buf;
    if (((((*(scan)).r#type) as i32)) == ((0 as i32))) {
        buf_cons = ((snprintf(tmp, ((buf_left) as u64), ((b"{\0".as_ptr()) as *const u8))) as u16);
        { let __old = buf_left; let __nv = __old.wrapping_sub(((((buf_cons) as i32)) as u16)); buf_left = __nv; __nv };
        { let __old = tmp; let __nv = __old.wrapping_offset((((buf_cons) as i32)) as isize); tmp = __nv; __nv };
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < (((num_ch) as i32)))) { break '__kf_loop_1; }
                buf_cons = ((snprintf(tmp, ((buf_left) as u64), ((b"%d \0".as_ptr()) as *const u8), (((*((((&raw mut (*(scan)).chan_freq)) as *mut u16)).wrapping_offset((i) as isize))) as i32))) as u16);
                if ((((buf_cons) as i32)) > (((buf_left) as i32))) {
                    qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: buf_left size insufficient\0".as_ptr()) as *const u8), ((b"cm_roam_stats_print_scan_info\0".as_ptr()) as *const u8));
                    __qdf_mem_free(((buf) as *mut core::ffi::c_void));
                    return;
                }
                { let __old = buf_left; let __nv = __old.wrapping_sub(((((buf_cons) as i32)) as u16)); buf_left = __nv; __nv };
                { let __old = tmp; let __nv = __old.wrapping_offset((((buf_cons) as i32)) as isize); tmp = __nv; __nv };
            }
        }
        buf_cons = ((snprintf(tmp, ((buf_left) as u64), ((b"}\0".as_ptr()) as *const u8))) as u16);
        { let __old = buf_left; let __nv = __old.wrapping_sub(((((buf_cons) as i32)) as u16)); buf_left = __nv; __nv };
        { let __old = tmp; let __nv = __old.wrapping_offset((((buf_cons) as i32)) as isize); tmp = __nv; __nv };
    }
    buf1 = ((__qdf_mem_malloc((((60 as i32)) as u64), ((b"cm_roam_stats_print_scan_info\0".as_ptr()) as *const u8), (((3735 as i32)) as u32))) as *mut u8);
    if (!(!(buf1).is_null())) {
        __qdf_mem_free(((buf) as *mut core::ffi::c_void));
        return;
    }
    if ((((trigger) == ((((3 as i32)) as u32)))) || (((trigger) == ((((5 as i32)) as u32))))) {
        snprintf(buf1, (((60 as i32)) as u64), ((b"next_rssi_threshold: %d dBm\0".as_ptr()) as *const u8), (*(scan)).next_rssi_threshold);
    }
    mlme_get_converted_timestamp(timestamp, (((&raw mut (time))) as *mut u8));
    qdf_trace_msg((((104 as i32)) as u32), (((4 as i32)) as u32), ((b"%s [ROAM_SCAN]: VDEV[%d] Scan_type: %s %s %s\0".as_ptr()) as *const u8), (((&raw mut (time))) as *mut u8), ((vdev_id) as i32), cm_get_roam_scan_type_str((((*(scan)).r#type) as u32)), buf1, buf);
    cm_stats_log_roam_scan_candidates((((&raw mut (*(scan)).ap)) as *mut wmi_roam_candidate_info), (((*(scan)).num_ap) as u8));
    __qdf_mem_free(((buf) as *mut core::ffi::c_void));
    __qdf_mem_free(((buf1) as *mut core::ffi::c_void));
}

// source line 3770
unsafe extern "C" fn cm_roam_stats_print_roam_result(mut psoc: *mut wlan_objmgr_psoc, mut trigger: *mut wmi_roam_trigger_info, mut res: *mut wmi_roam_result, mut scan_data: *mut wmi_roam_scan_data, mut vdev_id: u8) {
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut time: [u8; 24] = core::mem::zeroed::<[u8; 24]>();
    let mut status: u32 = 0 as u32;
    cm_roam_result_info_event(psoc, trigger, res, scan_data, vdev_id);
    buf = ((__qdf_mem_malloc((((60 as i32)) as u64), ((b"cm_roam_stats_print_roam_result\0".as_ptr()) as *const u8), (((3783 as i32)) as u32))) as *mut u8);
    if (!(!(buf).is_null())) {
        return;
    }
    if (((*(res)).status) == ((((1 as i32)) as u32))) {
        snprintf(buf, (((60 as i32)) as u64), ((b"Reason: %s\0".as_ptr()) as *const u8), mlme_get_roam_fail_reason_str((*(res)).fail_reason));
    }
    mlme_get_converted_timestamp((*(res)).timestamp, (((&raw mut (time))) as *mut u8));
    if (((*(res)).fail_reason) == ((((35 as i32)) as u32))) {
        qdf_trace_msg((((104 as i32)) as u32), (((4 as i32)) as u32), ((b"%s [ROAM_RESULT]: VDEV[%d] %s\0".as_ptr()) as *const u8), (((&raw mut (time))) as *mut u8), ((vdev_id) as i32), buf);
    } else {
        qdf_trace_msg((((104 as i32)) as u32), (((4 as i32)) as u32), ((b"%s [ROAM_RESULT]: VDEV[%d] %s %s\0".as_ptr()) as *const u8), (((&raw mut (time))) as *mut u8), ((vdev_id) as i32), mlme_get_roam_status_str((*(res)).status), buf);
    }
    __qdf_mem_free(((buf) as *mut core::ffi::c_void));
    status = wlan_cm_update_roam_states(psoc, vdev_id, (*(res)).fail_reason, (((2 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to update rt stats roam fail reason\0".as_ptr()) as *const u8), ((b"cm_roam_stats_print_roam_result\0".as_ptr()) as *const u8));
    }
}

// source line 3823
unsafe extern "C" fn cm_roam_stats_print_11kv_info(mut psoc: *mut wlan_objmgr_psoc, mut neigh_rpt: *mut wmi_neighbor_report_data, mut vdev_id: u8) {
    let mut time: [u8; 24] = core::mem::zeroed::<[u8; 24]>();
    let mut time1: [u8; 24] = core::mem::zeroed::<[u8; 24]>();
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut tmp: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut r#type: u8 = 0 as u8;
    let mut i: u8 = 0 as u8;
    let mut buf_left: u16 = 0 as u16;
    let mut buf_cons: u16 = 0 as u16;
    let mut num_ch: u8 = 0 as u8;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    '__lbl_out: {
        r#type = (*(neigh_rpt)).req_type;
        buf_left = (((300 as i32)) as u16);
        num_ch = (*(neigh_rpt)).num_freq;
        if (!((r#type) != 0)) {
            return;
        }
        buf = ((__qdf_mem_malloc((((300 as i32)) as u64), ((b"cm_roam_stats_print_11kv_info\0".as_ptr()) as *const u8), (((3837 as i32)) as u32))) as *mut u8);
        if (!(!(buf).is_null())) {
            return;
        }
        tmp = buf;
        if (num_ch) != 0 {
            buf_cons = ((snprintf(tmp, ((buf_left) as u64), ((b"{ \0".as_ptr()) as *const u8))) as u16);
            { let __old = buf_left; let __nv = __old.wrapping_sub(((((buf_cons) as i32)) as u16)); buf_left = __nv; __nv };
            { let __old = tmp; let __nv = __old.wrapping_offset((((buf_cons) as i32)) as isize); tmp = __nv; __nv };
            {
                i = (0 as u8);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < (((num_ch) as i32)))) { break '__kf_loop_1; }
                    if (!((buf_left) != 0)) {
                        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: buf_left is empty\0".as_ptr()) as *const u8), ((b"cm_roam_stats_print_11kv_info\0".as_ptr()) as *const u8));
                        __qdf_mem_free(((buf) as *mut core::ffi::c_void));
                        return;
                    }
                    buf_cons = ((snprintf(tmp, ((buf_left) as u64), ((b"%d \0".as_ptr()) as *const u8), (*((((&raw mut (*(neigh_rpt)).freq)) as *mut u32)).wrapping_offset((i) as isize)))) as u16);
                    if (((!((buf_cons) != 0))) || (((((buf_cons) as i32)) > (((buf_left) as i32))))) {
                        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: buf_cons is empty\0".as_ptr()) as *const u8), ((b"cm_roam_stats_print_11kv_info\0".as_ptr()) as *const u8));
                        __qdf_mem_free(((buf) as *mut core::ffi::c_void));
                        return;
                    }
                    { let __old = buf_left; let __nv = __old.wrapping_sub(((((buf_cons) as i32)) as u16)); buf_left = __nv; __nv };
                    { let __old = tmp; let __nv = __old.wrapping_offset((((buf_cons) as i32)) as isize); tmp = __nv; __nv };
                }
            }
            buf_cons = ((snprintf(tmp, ((buf_left) as u64), ((b"}\0".as_ptr()) as *const u8))) as u16);
            { let __old = buf_left; let __nv = __old.wrapping_sub(((((buf_cons) as i32)) as u16)); buf_left = __nv; __nv };
            { let __old = tmp; let __nv = __old.wrapping_offset((((buf_cons) as i32)) as isize); tmp = __nv; __nv };
        }
        mlme_get_converted_timestamp((*(neigh_rpt)).req_time, (((&raw mut (time))) as *mut u8));
        qdf_trace_msg((((104 as i32)) as u32), (((4 as i32)) as u32), ((b"%s [%s] VDEV[%d]\0".as_ptr()) as *const u8), (((&raw mut (time))) as *mut u8), (if ((((r#type) as i32)) == ((1 as i32))) { ((b"BTM_QUERY\0".as_ptr()) as *mut u8) } else { ((b"NEIGH_RPT_REQ\0".as_ptr()) as *mut u8) }), ((vdev_id) as i32));
        if ((((r#type) as i32)) == ((1 as i32))) {
            cm_roam_btm_query_event(neigh_rpt, vdev_id);
        } else {
            if ((((r#type) as i32)) == ((2 as i32))) {
                vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((67 as i32)) as u32));
                if (!(!(vdev).is_null())) {
                    qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev pointer not found\0".as_ptr()) as *const u8), ((b"cm_roam_stats_print_11kv_info\0".as_ptr()) as *const u8));
                    break '__lbl_out;
                }
                cm_roam_neigh_rpt_req_event(neigh_rpt, vdev);
                wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
            }
        }
        if ((*(neigh_rpt)).resp_time) != 0 {
            mlme_get_converted_timestamp((*(neigh_rpt)).resp_time, (((&raw mut (time1))) as *mut u8));
            qdf_trace_msg((((104 as i32)) as u32), (((4 as i32)) as u32), ((b"%s [%s] VDEV[%d] %s\0".as_ptr()) as *const u8), (((&raw mut (time1))) as *mut u8), (if ((((r#type) as i32)) == ((1 as i32))) { ((b"BTM_REQ\0".as_ptr()) as *mut u8) } else { ((b"NEIGH_RPT_RSP\0".as_ptr()) as *mut u8) }), ((vdev_id) as i32), (if ((((num_ch) as i32)) > ((0 as i32))) { buf } else { ((b"NO Ch update\0".as_ptr()) as *mut u8) }));
            if ((((r#type) as i32)) == ((2 as i32))) {
                cm_roam_neigh_rpt_resp_event(neigh_rpt, vdev_id);
            }
        } else {
            qdf_trace_msg((((104 as i32)) as u32), (((4 as i32)) as u32), ((b"%s No response received from AP\0".as_ptr()) as *const u8), (if ((((r#type) as i32)) == ((1 as i32))) { ((b"BTM\0".as_ptr()) as *mut u8) } else { ((b"NEIGH_RPT\0".as_ptr()) as *mut u8) }));
        }
    } // label: out
    __qdf_mem_free(((buf) as *mut core::ffi::c_void));
}

// source line 3910
unsafe extern "C" fn cm_get_frame_subtype_str(mut frame_subtype: u32) -> *mut u8 {
    match ((frame_subtype) as i128) {
        0 => '__kf_sw_1: {
            return ((b"ASSOC\0".as_ptr()) as *mut u8);
        },
        16 => '__kf_sw_1: {
            return ((b"ASSOC\0".as_ptr()) as *mut u8);
        },
        32 => '__kf_sw_1: {
            return ((b"REASSOC\0".as_ptr()) as *mut u8);
        },
        48 => '__kf_sw_1: {
            return ((b"REASSOC\0".as_ptr()) as *mut u8);
        },
        160 => '__kf_sw_1: {
            return ((b"DISASSOC\0".as_ptr()) as *mut u8);
        },
        176 => '__kf_sw_1: {
            return ((b"AUTH\0".as_ptr()) as *mut u8);
        },
        192 => '__kf_sw_1: {
            return ((b"DEAUTH\0".as_ptr()) as *mut u8);
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return ((b"Invalid frm\0".as_ptr()) as *mut u8);
}

// source line 3936
unsafe extern "C" fn cm_roam_print_frame_info(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut frame_data: *mut roam_frame_stats, mut scan_data: *mut wmi_roam_scan_data, mut result: *mut wmi_roam_result) {
    let mut frame_info: *mut roam_frame_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut roam_frame_info);
    let mut time: [u8; 24] = core::mem::zeroed::<[u8; 24]>();
    let mut i: u8 = 0 as u8;
    let mut vdev_id: u8 = 0 as u8;
    let mut cached_vdev_id: u8 = 0 as u8;
    if (!(((*(frame_data)).num_frame) != 0)) {
        return;
    }
    vdev_id = wlan_vdev_get_id(vdev);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(frame_data)).num_frame) as i32)))) { break '__kf_loop_1; }
            cached_vdev_id = vdev_id;
            frame_info = (((((((&raw mut (*(frame_data)).frame_info)) as *mut roam_frame_info)).wrapping_offset((i) as isize))) as *mut roam_frame_info);
            if (((((((*(frame_info)).auth_algo) as i32)) == ((3 as i32)))) && ((((wlan_is_sae_auth_log_present_for_bssid(psoc, (((&raw mut (*(frame_info)).bssid)) as *mut qdf_mac_addr), (((&raw mut (cached_vdev_id))) as *mut u8))) as i32)) != 0)) {
                wlan_print_cached_sae_auth_logs(psoc, (((&raw mut (*(frame_info)).bssid)) as *mut qdf_mac_addr), cached_vdev_id);
                continue '__kf_loop_1;
            }
            qdf_mem_zero((((((&raw mut (time))) as *mut u8)) as *mut core::ffi::c_void), (((24 as i32)) as u32));
            mlme_get_converted_timestamp((*(frame_info)).timestamp, (((&raw mut (time))) as *mut u8));
            if (((((*(frame_info)).r#type) as i32)) != ((3 as i32))) {
                qdf_trace_msg((((104 as i32)) as u32), (((4 as i32)) as u32), ((b"%s [%s%s] VDEV[%d] bssid: %pM status:%d seq_num:%d\0".as_ptr()) as *const u8), (((&raw mut (time))) as *mut u8), cm_get_frame_subtype_str((((*(frame_info)).subtype) as u32)), (if (((((*(frame_info)).subtype) as i32)) == ((176 as i32))) { (if ((((*(frame_info)).is_rsp) as i32)) != 0 { ((b" RX\0".as_ptr()) as *mut u8) } else { ((b" TX\0".as_ptr()) as *mut u8) }) } else { ((b"\0".as_ptr()) as *mut u8) }), ((vdev_id) as i32), (((&raw mut ((*(frame_info)).bssid).bytes)) as *mut u8), (((*(frame_info)).status_code) as i32), (((*(frame_info)).seq_num) as i32));
            }
            cm_roam_mgmt_frame_event(vdev, frame_info, scan_data, result);
        }
    }
}

// source line 3988
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_report_roam_rt_stats(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut events: u32, mut roam_info: *mut roam_stats_event, mut value: u32, mut idx: u8, mut reason: u32) {
    let mut roam_event: *mut roam_stats_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut roam_stats_event);
    if (!((wlan_cm_get_roam_rt_stats(psoc, (0 as u32))) != 0)) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Roam events stats is disabled\0".as_ptr()) as *const u8));
        return;
    }
    match ((events) as i128) {
        0 => '__kf_sw_1: {
            roam_event = ((__qdf_mem_malloc((38224u64), ((b"cm_report_roam_rt_stats\0".as_ptr()) as *const u8), (((4003 as i32)) as u32))) as *mut roam_stats_event);
            if (!(!(roam_event).is_null())) {
                return;
            }
            if ((value) == ((((8 as i32)) as u32))) {
                ((*(roam_event)).roam_event_param).roam_scan_state = (((1 as i32)) as u32);
                if (reason) != 0 {
                    ((*((((&raw mut (*(roam_event)).trigger)) as *mut wmi_roam_trigger_info)).wrapping_offset((idx) as isize))).present = ((1 as i32)) != 0;
                    ((*((((&raw mut (*(roam_event)).trigger)) as *mut wmi_roam_trigger_info)).wrapping_offset((idx) as isize))).trigger_reason = reason;
                }
            } else {
                if ((value) == ((((12 as i32)) as u32))) {
                    ((*(roam_event)).roam_event_param).roam_scan_state = (((2 as i32)) as u32);
                }
            }
            __qdf_trace_noop((((104 as i32)) as u32), ((b"Invoke HDD roam events callback for roam scan notif\0".as_ptr()) as *const u8));
            (*(roam_event)).vdev_id = vdev_id;
            mlme_cm_osif_roam_rt_stats(roam_event, idx);
            __qdf_mem_free(((roam_event) as *mut core::ffi::c_void));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            roam_event = ((__qdf_mem_malloc((38224u64), ((b"cm_report_roam_rt_stats\0".as_ptr()) as *const u8), (((4027 as i32)) as u32))) as *mut roam_stats_event);
            if (!(!(roam_event).is_null())) {
                return;
            }
            ((*(roam_event)).roam_event_param).roam_invoke_fail_reason = value;
            __qdf_trace_noop((((104 as i32)) as u32), ((b"Invoke HDD roam events callback for roam invoke fail\0".as_ptr()) as *const u8));
            (*(roam_event)).vdev_id = vdev_id;
            mlme_cm_osif_roam_rt_stats(roam_event, idx);
            __qdf_mem_free(((roam_event) as *mut core::ffi::c_void));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            if (((((((((*((((&raw mut (*(roam_info)).scan)) as *mut wmi_roam_scan_data)).wrapping_offset((idx) as isize))).present) as i32)) != 0) || ((((((*((((&raw mut (*(roam_info)).trigger)) as *mut wmi_roam_trigger_info)).wrapping_offset((idx) as isize))).present) as i32)) != 0))) || ((((((((*((((&raw mut (*(roam_info)).result)) as *mut wmi_roam_result)).wrapping_offset((idx) as isize))).present) as i32)) != 0) && ((((*((((&raw mut (*(roam_info)).result)) as *mut wmi_roam_result)).wrapping_offset((idx) as isize))).fail_reason) != 0)))) {
                __qdf_trace_noop((((104 as i32)) as u32), ((b"Invoke HDD roam events callback for roam stats event\0".as_ptr()) as *const u8));
                (*(roam_info)).vdev_id = vdev_id;
                mlme_cm_osif_roam_rt_stats(roam_info, idx);
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
}

// source line 4065
unsafe extern "C" fn cm_roam_handle_btm_stats(mut psoc: *mut wlan_objmgr_psoc, mut stats_info: *mut roam_stats_event, mut i: u8, mut rem_tlv_len: *mut u8) {
    let mut log_btm_frames_only: bool = false;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut is_full_scan: bool = false;
    '__lbl_log_btm_frames_only: {
        log_btm_frames_only = ((0 as i32)) != 0;
        if ((*((((&raw mut (*(stats_info)).data_11kv)) as *mut wmi_neighbor_report_data)).wrapping_offset((i) as isize))).present {
            cm_roam_stats_print_11kv_info(psoc, (((((((&raw mut (*(stats_info)).data_11kv)) as *mut wmi_neighbor_report_data)).wrapping_offset((i) as isize))) as *mut wmi_neighbor_report_data), (*(stats_info)).vdev_id);
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (*(stats_info)).vdev_id, (((77 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev: %d vdev not found\0".as_ptr()) as *const u8), ((b"cm_roam_handle_btm_stats\0".as_ptr()) as *const u8), (((*(stats_info)).vdev_id) as i32));
            return;
        }
        if (((((((*((((&raw mut (*(stats_info)).scan)) as *mut wmi_roam_scan_data)).wrapping_offset((i) as isize))).present) as i32)) != 0) && (((((((*((((&raw mut (*(stats_info)).scan)) as *mut wmi_roam_scan_data)).wrapping_offset((i) as isize))).r#type) as i32)) == ((2 as i32))))) {
            cm_roam_btm_req_event((((((((&raw mut (*(stats_info)).data_11kv)) as *mut wmi_neighbor_report_data)).wrapping_offset((i) as isize))) as *mut wmi_neighbor_report_data), (((&raw mut ((*((((&raw mut (*(stats_info)).trigger)) as *mut wmi_roam_trigger_info)).wrapping_offset((i) as isize))).btm_trig_data)) as *mut wmi_roam_btm_trigger_data), (((((((&raw mut (*(stats_info)).trigger)) as *mut wmi_roam_trigger_info)).wrapping_offset((i) as isize))) as *mut wmi_roam_trigger_info), (*(stats_info)).vdev_id, ((0 as i32)) != 0);
            log_btm_frames_only = ((1 as i32)) != 0;
            break '__lbl_log_btm_frames_only;
        }
        if ((*((((&raw mut (*(stats_info)).trigger)) as *mut wmi_roam_trigger_info)).wrapping_offset((i) as isize))).present {
            is_full_scan = (((((((*((((&raw mut (*(stats_info)).scan)) as *mut wmi_roam_scan_data)).wrapping_offset((i) as isize))).present) as i32)) != 0) && ((((((*((((&raw mut (*(stats_info)).scan)) as *mut wmi_roam_scan_data)).wrapping_offset((i) as isize))).r#type) as i32)) != 0));
            cm_roam_stats_print_trigger_info(psoc, (((((((&raw mut (*(stats_info)).data_11kv)) as *mut wmi_neighbor_report_data)).wrapping_offset((i) as isize))) as *mut wmi_neighbor_report_data), (((((((&raw mut (*(stats_info)).trigger)) as *mut wmi_roam_trigger_info)).wrapping_offset((i) as isize))) as *mut wmi_roam_trigger_info), (((((((&raw mut (*(stats_info)).scan)) as *mut wmi_roam_scan_data)).wrapping_offset((i) as isize))) as *mut wmi_roam_scan_data), (*(stats_info)).vdev_id, is_full_scan);
            if ((*((((&raw mut (*(stats_info)).scan)) as *mut wmi_roam_scan_data)).wrapping_offset((i) as isize))).present {
                cm_roam_stats_print_scan_info(psoc, (((((((&raw mut (*(stats_info)).scan)) as *mut wmi_roam_scan_data)).wrapping_offset((i) as isize))) as *mut wmi_roam_scan_data), (*(stats_info)).vdev_id, ((*((((&raw mut (*(stats_info)).trigger)) as *mut wmi_roam_trigger_info)).wrapping_offset((i) as isize))).trigger_reason, ((*((((&raw mut (*(stats_info)).trigger)) as *mut wmi_roam_trigger_info)).wrapping_offset((i) as isize))).timestamp);
            }
        }
        if ((*((((&raw mut (*(stats_info)).result)) as *mut wmi_roam_result)).wrapping_offset((i) as isize))).present {
            cm_roam_stats_print_roam_result(psoc, (((((((&raw mut (*(stats_info)).trigger)) as *mut wmi_roam_trigger_info)).wrapping_offset((i) as isize))) as *mut wmi_roam_trigger_info), (((((((&raw mut (*(stats_info)).result)) as *mut wmi_roam_result)).wrapping_offset((i) as isize))) as *mut wmi_roam_result), (((((((&raw mut (*(stats_info)).scan)) as *mut wmi_roam_scan_data)).wrapping_offset((i) as isize))) as *mut wmi_roam_scan_data), (*(stats_info)).vdev_id);
        }
        if (((*((((&raw mut (*(stats_info)).frame_stats)) as *mut roam_frame_stats)).wrapping_offset((i) as isize))).num_frame) != 0 {
            cm_roam_print_frame_info(psoc, vdev, (((((((&raw mut (*(stats_info)).frame_stats)) as *mut roam_frame_stats)).wrapping_offset((i) as isize))) as *mut roam_frame_stats), (((((((&raw mut (*(stats_info)).scan)) as *mut wmi_roam_scan_data)).wrapping_offset((i) as isize))) as *mut wmi_roam_scan_data), (((((((&raw mut (*(stats_info)).result)) as *mut wmi_roam_result)).wrapping_offset((i) as isize))) as *mut wmi_roam_result));
        }
    } // label: log_btm_frames_only
    wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
    if (((((((((*((((&raw mut (*(stats_info)).btm_rsp)) as *mut roam_btm_response_data)).wrapping_offset((i) as isize))).present) as i32)) != 0) && ((((((*((((&raw mut (*(stats_info)).trigger)) as *mut wmi_roam_trigger_info)).wrapping_offset((i) as isize))).present) as i32)) != 0))) && (((((((*((((&raw mut (*(stats_info)).trigger)) as *mut wmi_roam_trigger_info)).wrapping_offset((i) as isize))).trigger_reason) == ((((10 as i32)) as u32)))) || (((((*((((&raw mut (*(stats_info)).trigger)) as *mut wmi_roam_trigger_info)).wrapping_offset((i) as isize))).trigger_reason) == ((((17 as i32)) as u32))))))) {
        cm_roam_stats_print_btm_rsp_info((((((((&raw mut (*(stats_info)).trigger)) as *mut wmi_roam_trigger_info)).wrapping_offset((i) as isize))) as *mut wmi_roam_trigger_info), (((((((&raw mut (*(stats_info)).btm_rsp)) as *mut roam_btm_response_data)).wrapping_offset((i) as isize))) as *mut roam_btm_response_data), (*(stats_info)).vdev_id, ((0 as i32)) != 0);
    }
    if log_btm_frames_only {
        return;
    }
    if ((*((((&raw mut (*(stats_info)).roam_init_info)) as *mut roam_initial_data)).wrapping_offset((i) as isize))).present {
        cm_roam_stats_print_roam_initial_info((((((((&raw mut (*(stats_info)).roam_init_info)) as *mut roam_initial_data)).wrapping_offset((i) as isize))) as *mut roam_initial_data), (*(stats_info)).vdev_id);
    }
    if ((((!((*(stats_info)).roam_msg_info).is_null()) && ((((((*((*(stats_info)).roam_msg_info).wrapping_offset((i) as isize))).present) as i32)) != 0))) && (((((i) as i32)) < ((((*(stats_info)).num_roam_msg_info) as i32))))) {
        (*(rem_tlv_len)) = (((((((*(rem_tlv_len))) as i32)).wrapping_add((1 as i32)))) as u8);
        cm_roam_stats_process_roam_msg_info(psoc, (((((*(stats_info)).roam_msg_info).wrapping_offset((i) as isize))) as *mut roam_msg_info), (*(stats_info)).vdev_id);
    }
    cm_report_roam_rt_stats(psoc, (*(stats_info)).vdev_id, (((2 as i32)) as u32), stats_info, (0 as u32), i, (0 as u32));
}

// source line 4171
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_cm_free_roam_stats_info(mut ext_hdl: *mut mlme_legacy_priv) {
    let mut roam_cache_num: u32 = (*(ext_hdl)).roam_cache_num;
    if ((roam_cache_num) == ((0 as u32))) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"enhanced roam disable, no need free memory\0".as_ptr()) as *const u8));
        return;
    }
    qdf_mutex_destroy((((&raw mut (*(ext_hdl)).roam_rd_wr_lock)) as *mut qdf_lock_s));
    __qdf_mem_free((((*(ext_hdl)).roam_info) as *mut core::ffi::c_void));
    (*(ext_hdl)).roam_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut enhance_roam_info);
}

// source line 4188
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mlme_cm_alloc_roam_stats_info(mut vdev_mlme: *mut vdev_mlme_obj) {
    let mut cache_num: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut status: u32 = 0 as u32;
    if (!(!((*(vdev_mlme)).ext_vdev_ptr).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"mlme_cm_alloc_roam_stats_info\0".as_ptr()) as *const u8));
        return;
    }
    psoc = wlan_vdev_get_psoc((*(vdev_mlme)).vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid PSOC\0".as_ptr()) as *const u8), ((b"mlme_cm_alloc_roam_stats_info\0".as_ptr()) as *const u8));
        return;
    }
    status = wlan_mlme_get_roam_info_stats_num(psoc, (((&raw mut (cache_num))) as *mut u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get groam_info_stats_num\0".as_ptr()) as *const u8), ((b"mlme_cm_alloc_roam_stats_info\0".as_ptr()) as *const u8));
        return;
    }
    if ((cache_num) == ((0 as u32))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: groam_info_stats_num = 0, not support enhanced roam\0".as_ptr()) as *const u8), ((b"mlme_cm_alloc_roam_stats_info\0".as_ptr()) as *const u8));
        return;
    }
    if !((*((*(vdev_mlme)).ext_vdev_ptr)).roam_info).is_null() {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"mlme_priv->enhance_roam_info already malloced\0".as_ptr()) as *const u8));
        return;
    }
    (*((*(vdev_mlme)).ext_vdev_ptr)).roam_info = ((__qdf_mem_malloc(((((cache_num) as u64)).wrapping_mul((1840u64))), ((b"mlme_cm_alloc_roam_stats_info\0".as_ptr()) as *const u8), (((4221 as i32)) as u32))) as *mut enhance_roam_info);
    if (!(!((*((*(vdev_mlme)).ext_vdev_ptr)).roam_info).is_null())) {
        return;
    }
    (*((*(vdev_mlme)).ext_vdev_ptr)).roam_cache_num = cache_num;
    (*((*(vdev_mlme)).ext_vdev_ptr)).roam_write_index = (0 as u32);
    qdf_mutex_create((((&raw mut (*((*(vdev_mlme)).ext_vdev_ptr)).roam_rd_wr_lock)) as *mut qdf_lock_s), ((b"mlme_cm_alloc_roam_stats_info\0".as_ptr()) as *const u8), (4227 as i32));
}

// source line 4232
unsafe extern "C" fn cm_cp_stats_cstats_log_deauth_evt(mut vdev: *mut wlan_objmgr_vdev, mut dir: u32, mut reason_code: u16) {
    let mut stat: cstats_deauth_mgmt_frm = { let mut __init: cstats_deauth_mgmt_frm = core::mem::zeroed();
__init };
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).evt_id)) as *mut u16, (((5 as i32)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).length)) as *mut u16, (((21 as u64)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).opmode)) as *mut u8, ((wlan_vdev_mlme_get_opmode(vdev)) as u8));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).vdev_id)) as *mut u8, wlan_vdev_get_id(vdev));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).timestamp_us)) as *mut u64, qdf_get_time_of_the_day_us());
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).time_tick)) as *mut u64, qdf_get_log_timestamp());
    core::ptr::write_unaligned(((&raw mut (stat).reason)) as *mut u16, reason_code);
    core::ptr::write_unaligned(((&raw mut (stat).direction)) as *mut u8, ((dir) as u8));
    wlan_cp_stats_cstats_write_to_buff((0 as u32), (((((&raw mut (stat))) as *mut cstats_deauth_mgmt_frm)) as *mut core::ffi::c_void), (((25u64)) as u32));
}

// source line 4252
unsafe extern "C" fn cm_cp_stats_cstats_log_disassoc_evt(mut vdev: *mut wlan_objmgr_vdev, mut dir: u32, mut reason_code: u16) {
    let mut stat: cstats_disassoc_mgmt_frm = { let mut __init: cstats_disassoc_mgmt_frm = core::mem::zeroed();
__init };
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).evt_id)) as *mut u16, (((6 as i32)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).length)) as *mut u16, (((21 as u64)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).opmode)) as *mut u8, ((wlan_vdev_mlme_get_opmode(vdev)) as u8));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).vdev_id)) as *mut u8, wlan_vdev_get_id(vdev));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).timestamp_us)) as *mut u64, qdf_get_time_of_the_day_us());
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).time_tick)) as *mut u64, qdf_get_log_timestamp());
    core::ptr::write_unaligned(((&raw mut (stat).reason)) as *mut u16, reason_code);
    core::ptr::write_unaligned(((&raw mut (stat).direction)) as *mut u8, ((dir) as u8));
    wlan_cp_stats_cstats_write_to_buff((0 as u32), (((((&raw mut (stat))) as *mut cstats_disassoc_mgmt_frm)) as *mut core::ffi::c_void), (((25u64)) as u32));
}

// source line 4296
unsafe extern "C" fn wlan_cm_update_roam_trigger_info(mut vdev: *mut wlan_objmgr_vdev, mut data: *mut wmi_roam_trigger_info) {
    let mut trigger_reason: u32 = 0 as u32;
    let mut index: u32 = 0 as u32;
    let mut info: *mut enhance_roam_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut enhance_roam_info);
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null mlme priv\0".as_ptr()) as *const u8), ((b"wlan_cm_update_roam_trigger_info\0".as_ptr()) as *const u8));
        return;
    }
    index = (*(mlme_priv)).roam_write_index;
    info = (((((*(mlme_priv)).roam_info).wrapping_offset((index) as isize))) as *mut enhance_roam_info);
    ((*(info)).trigger).timestamp = (((*(data)).timestamp) as u64);
    ((*(info)).trigger).trigger_reason = (*(data)).trigger_reason;
    trigger_reason = (*(data)).trigger_reason;
    __qdf_trace_noop((((104 as i32)) as u32), ((b"roam trigger info: timestamp:%llu, reason:%u,index:%u\0".as_ptr()) as *const u8), ((*(info)).trigger).timestamp, ((*(info)).trigger).trigger_reason, index);
    match ((trigger_reason) as i128) {
        1 => '__kf_sw_1: {
            ((((*(info)).trigger).condition).roam_per).tx_rate_thresh_percent = core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_per_trig_data(((data) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_trigger_per_data)).tx_rate_thresh_percent)) as *const u8);
            ((((*(info)).trigger).condition).roam_per).tx_rate_thresh_percent = core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_per_trig_data(((data) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_trigger_per_data)).tx_rate_thresh_percent)) as *const u8);
            __qdf_trace_noop((((104 as i32)) as u32), ((b"roam per: rx:%u, tx:%u\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_per_trig_data(((data) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_trigger_per_data)).rx_rate_thresh_percent)) as *const u8)) as i32), ((core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_per_trig_data(((data) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_trigger_per_data)).tx_rate_thresh_percent)) as *const u8)) as i32));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            ((((*(info)).trigger).condition).roam_bmiss).final_bmiss_cnt = core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_bmiss_trig_data(((data) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_trigger_bmiss_data)).final_bmiss_cnt)) as *const u32);
            ((((*(info)).trigger).condition).roam_bmiss).consecutive_bmiss_cnt = core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_bmiss_trig_data(((data) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_trigger_bmiss_data)).consecutive_bmiss_cnt)) as *const u32);
            ((((*(info)).trigger).condition).roam_bmiss).qos_null_success = (core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_bmiss_trig_data(((data) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_trigger_bmiss_data)).qos_null_success)) as *const u8)) != 0;
            __qdf_trace_noop((((104 as i32)) as u32), ((b"roam bmiss: final:%u, consecutive:%u, qos:%u\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_bmiss_trig_data(((data) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_trigger_bmiss_data)).final_bmiss_cnt)) as *const u32), core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_bmiss_trig_data(((data) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_trigger_bmiss_data)).consecutive_bmiss_cnt)) as *const u32), ((core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_bmiss_trig_data(((data) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_trigger_bmiss_data)).qos_null_success)) as *const u8)) as i32));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            ((((*(info)).trigger).condition).roam_poor_rssi).current_rssi = ((core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_low_rssi_trig_data(((data) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_trigger_low_rssi_data)).current_rssi)) as *const u8)) as i8);
            ((((*(info)).trigger).condition).roam_poor_rssi).roam_rssi_threshold = ((core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_low_rssi_trig_data(((data) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_trigger_low_rssi_data)).roam_rssi_threshold)) as *const u8)) as i8);
            ((((*(info)).trigger).condition).roam_poor_rssi).rx_linkspeed_status = (core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_low_rssi_trig_data(((data) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_trigger_low_rssi_data)).rx_linkspeed_status)) as *const u8)) != 0;
            __qdf_trace_noop((((104 as i32)) as u32), ((b"roam low rssi: rssi:%d, rssi_th:%d, rx_linkspeed:%u\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_low_rssi_trig_data(((data) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_trigger_low_rssi_data)).current_rssi)) as *const u8)) as i32), ((core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_low_rssi_trig_data(((data) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_trigger_low_rssi_data)).roam_rssi_threshold)) as *const u8)) as i32), ((core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_low_rssi_trig_data(((data) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_trigger_low_rssi_data)).rx_linkspeed_status)) as *const u8)) as i32));
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            ((((*(info)).trigger).condition).roam_better_rssi).current_rssi = ((core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_hi_rssi_trig_data(((data) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_trigger_hi_rssi_data)).current_rssi)) as *const u8)) as i8);
            ((((*(info)).trigger).condition).roam_better_rssi).hi_rssi_threshold = ((core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_hi_rssi_trig_data(((data) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_trigger_hi_rssi_data)).hirssi_threshold)) as *const u8)) as i8);
            __qdf_trace_noop((((104 as i32)) as u32), ((b"roam better rssi: cu_rssi:%d, hi_rssi_th:%d\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_hi_rssi_trig_data(((data) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_trigger_hi_rssi_data)).current_rssi)) as *const u8)) as i32), ((core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_hi_rssi_trig_data(((data) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_trigger_hi_rssi_data)).hirssi_threshold)) as *const u8)) as i32));
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            ((((*(info)).trigger).condition).roam_periodic).periodic_timer_ms = core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_periodic_trig_data(((data) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_trigger_periodic_data)).periodic_timer_ms)) as *const u32);
            __qdf_trace_noop((((104 as i32)) as u32), ((b"roam periodic: periodic_timer:%u\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_periodic_trig_data(((data) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_trigger_periodic_data)).periodic_timer_ms)) as *const u32));
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            ((((*(info)).trigger).condition).roam_congestion).rx_tput = core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_congestion_trig_data(((data) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_trigger_congestion_data)).rx_tput)) as *const u32);
            ((((*(info)).trigger).condition).roam_congestion).tx_tput = core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_congestion_trig_data(((data) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_trigger_congestion_data)).tx_tput)) as *const u32);
            ((((*(info)).trigger).condition).roam_congestion).roamable_count = core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_congestion_trig_data(((data) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_trigger_congestion_data)).roamable_count)) as *const u8);
            __qdf_trace_noop((((104 as i32)) as u32), ((b"roam dense: rx_tput:%u, tx_tput:%u, roamable %u\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_congestion_trig_data(((data) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_trigger_congestion_data)).rx_tput)) as *const u32), core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_congestion_trig_data(((data) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_trigger_congestion_data)).tx_tput)) as *const u32), ((core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_congestion_trig_data(((data) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_trigger_congestion_data)).roamable_count)) as *const u8)) as i32));
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            ((((*(info)).trigger).condition).roam_background).current_rssi = ((core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_background_trig_data(((data) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_trigger_background_data)).current_rssi)) as *const u8)) as i8);
            ((((*(info)).trigger).condition).roam_background).data_rssi = ((core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_background_trig_data(((data) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_trigger_background_data)).data_rssi)) as *const u8)) as i8);
            ((((*(info)).trigger).condition).roam_background).data_rssi_threshold = ((core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_background_trig_data(((data) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_trigger_background_data)).data_rssi_threshold)) as *const u8)) as i8);
            __qdf_trace_noop((((104 as i32)) as u32), ((b"roam background: rssi:%d, datarssi:%d, rssi_th %d\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_background_trig_data(((data) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_trigger_background_data)).current_rssi)) as *const u8)) as i32), ((core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_background_trig_data(((data) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_trigger_background_data)).data_rssi)) as *const u8)) as i32), ((core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_background_trig_data(((data) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_trigger_background_data)).data_rssi_threshold)) as *const u8)) as i32));
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            ((((*(info)).trigger).condition).roam_user_trigger).invoke_reason = core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_user_trig_data(((data) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_trigger_user_data)).invoke_reason)) as *const u32);
            __qdf_trace_noop((((104 as i32)) as u32), ((b"roam force: invoke_reason:%u\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_user_trig_data(((data) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_trigger_user_data)).invoke_reason)) as *const u32));
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            ((((*(info)).trigger).condition).roam_btm).btm_request_mode = ((((*(data)).btm_trig_data).btm_request_mode) as u8);
            ((((*(info)).trigger).condition).roam_btm).disassoc_imminent_timer = ((*(data)).btm_trig_data).disassoc_timer;
            ((((*(info)).trigger).condition).roam_btm).validity_internal = ((*(data)).btm_trig_data).validity_interval;
            ((((*(info)).trigger).condition).roam_btm).candidate_list_count = ((((*(data)).btm_trig_data).candidate_list_count) as u8);
            ((((*(info)).trigger).condition).roam_btm).btm_response_status_code = ((((*(data)).btm_trig_data).btm_resp_status) as u8);
            ((((*(info)).trigger).condition).roam_btm).btm_bss_termination_timeout = ((*(data)).btm_trig_data).btm_bss_termination_timeout;
            ((((*(info)).trigger).condition).roam_btm).btm_mbo_assoc_retry_timeout = ((*(data)).btm_trig_data).btm_mbo_assoc_retry_timeout;
            ((((*(info)).trigger).condition).roam_btm).btm_req_dialog_token = ((((*(data)).btm_trig_data).token) as u8);
            __qdf_trace_noop((((104 as i32)) as u32), ((b"roam btm: %u %u %u %u %u %u %u %u\0".as_ptr()) as *const u8), ((*(data)).btm_trig_data).btm_request_mode, ((*(data)).btm_trig_data).disassoc_timer, ((*(data)).btm_trig_data).validity_interval, ((*(data)).btm_trig_data).candidate_list_count, ((*(data)).btm_trig_data).btm_resp_status, ((*(data)).btm_trig_data).btm_bss_termination_timeout, ((*(data)).btm_trig_data).btm_mbo_assoc_retry_timeout, ((((*(data)).btm_trig_data).token) as i32));
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            ((((*(info)).trigger).condition).roam_bss_load).cu_load = ((core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_cu_trig_data(((data) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_cu_trigger_data)).cu_load)) as *const u32)) as u8);
            __qdf_trace_noop((((104 as i32)) as u32), ((b"roam bss_load: cu_load:%u\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_cu_trig_data(((data) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_cu_trigger_data)).cu_load)) as *const u32));
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            ((((*(info)).trigger).condition).roam_disconnection).deauth_type = ((core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_deauth_trig_data(((data) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_deauth_trigger_data)).r#type)) as *const u32)) as u8);
            ((((*(info)).trigger).condition).roam_disconnection).deauth_reason = ((core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_deauth_trig_data(((data) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_deauth_trigger_data)).reason)) as *const u32)) as u16);
            __qdf_trace_noop((((104 as i32)) as u32), ((b"roam disconnection: type:%u reason:%u\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_deauth_trig_data(((data) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_deauth_trigger_data)).r#type)) as *const u32), core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_deauth_trig_data(((data) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_deauth_trigger_data)).reason)) as *const u32));
            if ((core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_deauth_trig_data(((data) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_deauth_trigger_data)).r#type)) as *const u32)) == ((((1 as i32)) as u32))) {
                cm_cp_stats_cstats_log_deauth_evt(vdev, (((1 as i32)) as u32), ((core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_deauth_trig_data(((data) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_deauth_trigger_data)).reason)) as *const u32)) as u16));
            } else {
                if ((core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_deauth_trig_data(((data) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_deauth_trigger_data)).r#type)) as *const u32)) == ((((2 as i32)) as u32))) {
                    cm_cp_stats_cstats_log_disassoc_evt(vdev, (((1 as i32)) as u32), ((core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_deauth_trig_data(((data) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_deauth_trigger_data)).reason)) as *const u32)) as u16));
                }
            }
            break '__kf_sw_1;
        },
        15 => '__kf_sw_1: {
            ((((*(info)).trigger).condition).roam_tx_failures).kickout_threshold = core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_tx_failures_trig_data(((data) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_trigger_tx_failures_data)).kickout_threshold)) as *const u32);
            ((((*(info)).trigger).condition).roam_tx_failures).kickout_reason = core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_tx_failures_trig_data(((data) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_trigger_tx_failures_data)).kickout_reason)) as *const u32);
            __qdf_trace_noop((((104 as i32)) as u32), ((b"roam tx_failures: kickout_th:%u kickout_reason:%u\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_tx_failures_trig_data(((data) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_trigger_tx_failures_data)).kickout_threshold)) as *const u32), core::ptr::read_unaligned(((&raw mut (*((wmi_roam_trigger_info::__fld_ptr_tx_failures_trig_data(((data) as *mut wmi_roam_trigger_info))) as *mut wmi_roam_trigger_tx_failures_data)).kickout_reason)) as *const u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    ((*(info)).trigger).roam_scan_type = (*(data)).scan_type;
    ((*(info)).trigger).roam_status = (((*(data)).roam_status) as u8);
    __qdf_trace_noop((((104 as i32)) as u32), ((b"roam trigger info: scan_type:%u,status:%u\0".as_ptr()) as *const u8), (*(data)).scan_type, (*(data)).roam_status);
    if (((*(info)).trigger).roam_status) != 0 {
        ((*(info)).trigger).roam_fail_reason = (*(data)).fail_reason;
        if (((*(data)).abort_reason).abort_reason_code) != 0 {
            (((*(info)).trigger).abort).abort_reason_code = ((*(data)).abort_reason).abort_reason_code;
            (((*(info)).trigger).abort).data_rssi = ((((*(data)).abort_reason).data_rssi) as i8);
            (((*(info)).trigger).abort).data_rssi_threshold = ((((*(data)).abort_reason).data_rssi_threshold) as i8);
            (((*(info)).trigger).abort).rx_linkspeed_status = (((*(data)).abort_reason).rx_linkspeed_status) != 0;
        }
        __qdf_trace_noop((((104 as i32)) as u32), ((b"abort:reason:%u,rssi:%d,rssit:%d,status:%u,fail:%u\0".as_ptr()) as *const u8), (((*(info)).trigger).abort).abort_reason_code, (((((*(info)).trigger).abort).data_rssi) as i32), (((((*(info)).trigger).abort).data_rssi_threshold) as i32), (((((*(info)).trigger).abort).rx_linkspeed_status) as i32), ((*(info)).trigger).roam_fail_reason);
    }
}

// source line 4496
unsafe extern "C" fn wlan_cm_get_roam_chn_dwell_time(mut vdev: *mut wlan_objmgr_vdev, mut freq: u16, mut dwell_type: u32) -> u32 {
    let mut scan_obj: *mut wlan_scan_obj = wlan_vdev_get_scan_obj(vdev);
    if (!(!(scan_obj).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scan_obj is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_get_roam_chn_dwell_time\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    if wlan_reg_is_24ghz_ch_freq(((freq) as u32)) {
        return ((*(scan_obj)).scan_def).active_dwell_2g;
    } else {
        if wlan_reg_is_5ghz_ch_freq(((freq) as u32)) {
            if ((dwell_type) == ((((2 as i32)) as u32))) {
                return ((*(scan_obj)).scan_def).passive_dwell;
            } else {
                return ((*(scan_obj)).scan_def).active_dwell;
            }
        } else {
            if wlan_reg_is_6ghz_chan_freq(freq) {
                if ((dwell_type) == ((((2 as i32)) as u32))) {
                    return ((*(scan_obj)).scan_def).passive_dwell_6g;
                } else {
                    return ((*(scan_obj)).scan_def).active_dwell_6g;
                }
            }
        }
    }
    return (0 as u32);
}

// source line 4537
unsafe extern "C" fn wlan_cm_update_roam_scan_info(mut vdev: *mut wlan_objmgr_vdev, mut scan: *mut wmi_roam_scan_data) {
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    let mut info: *mut enhance_roam_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut enhance_roam_info);
    let mut freq: u32 = 0 as u32;
    let mut dwell_type: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut index: u32 = 0 as u32;
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_update_roam_scan_info\0".as_ptr()) as *const u8));
        return;
    }
    index = (*(mlme_priv)).roam_write_index;
    info = (((((*(mlme_priv)).roam_info).wrapping_offset((index) as isize))) as *mut enhance_roam_info);
    ((*(info)).scan).num_channels = (((*(scan)).num_chan) as u8);
    if ((*(scan)).num_chan) != 0 {
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(scan)).num_chan) as u32)))) { break '__kf_loop_1; }
                ((*((((&raw mut ((*(info)).scan).roam_chn)) as *mut roam_scan_chn)).wrapping_offset((i) as isize))).chan_freq = (*((((&raw mut (*(scan)).chan_freq)) as *mut u16)).wrapping_offset((i) as isize));
                ((*((((&raw mut ((*(info)).scan).roam_chn)) as *mut roam_scan_chn)).wrapping_offset((i) as isize))).dwell_type = (((*((((&raw mut (*(scan)).dwell_type)) as *mut u8)).wrapping_offset((i) as isize))) as u32);
                freq = (((*((((&raw mut (*(scan)).chan_freq)) as *mut u16)).wrapping_offset((i) as isize))) as u32);
                dwell_type = (((*((((&raw mut (*(scan)).dwell_type)) as *mut u8)).wrapping_offset((i) as isize))) as u32);
                ((*((((&raw mut ((*(info)).scan).roam_chn)) as *mut roam_scan_chn)).wrapping_offset((i) as isize))).max_dwell_time = wlan_cm_get_roam_chn_dwell_time(vdev, ((freq) as u16), dwell_type);
                __qdf_trace_noop((((104 as i32)) as u32), ((b"freq %u dwell_type %u dwell_time:%u\0".as_ptr()) as *const u8), freq, dwell_type, ((*((((&raw mut ((*(info)).scan).roam_chn)) as *mut roam_scan_chn)).wrapping_offset((i) as isize))).max_dwell_time);
            }
        }
        ((*(info)).scan).total_scan_time = (((((((*(scan)).scan_complete_timestamp) as u64)).wrapping_sub(((*(info)).trigger).timestamp))) as u32);
        __qdf_trace_noop((((104 as i32)) as u32), ((b"roam scan:chn_num:%u,com:%u,total_time:%u,index:%u\0".as_ptr()) as *const u8), ((((*(info)).scan).num_channels) as i32), (*(scan)).scan_complete_timestamp, ((*(info)).scan).total_scan_time, index);
    }
}

// source line 4593
unsafe extern "C" fn wlan_cm_roam_frame_subtype(mut frame: *mut roam_frame_info, mut frame_type: u8) -> u32 {
    match ((((frame_type) as i32)) as i128) {
        176 => '__kf_sw_1: {
            if ((*(frame)).is_rsp) != 0 {
                return (((1 as i32)) as u32);
            } else {
                return (((9 as i32)) as u32);
            }
        },
        32 => '__kf_sw_1: {
            return (((10 as i32)) as u32);
        },
        48 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        1 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((6 as i32)) as u32);
        },
        5 => '__kf_sw_1: {
            return (((7 as i32)) as u32);
        },
        6 => '__kf_sw_1: {
            return (((8 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (((9 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 4623
unsafe extern "C" fn wlan_cm_get_valid_frame_type(mut frame: *mut roam_frame_info) -> bool {
    if (((((((((((((((((*(frame)).subtype) as i32)) == ((176 as i32)))) || ((((((*(frame)).subtype) as i32)) == ((32 as i32)))))) || ((((((*(frame)).subtype) as i32)) == ((48 as i32)))))) || ((((((*(frame)).subtype) as i32)) == ((1 as i32)))))) || ((((((*(frame)).subtype) as i32)) == ((2 as i32)))))) || ((((((*(frame)).subtype) as i32)) == ((3 as i32)))))) || ((((((*(frame)).subtype) as i32)) == ((4 as i32))))) {
        return ((1 as i32)) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 4649
unsafe extern "C" fn wlan_cm_update_roam_frame_info(mut mlme_priv: *mut mlme_legacy_priv, mut frame_data: *mut roam_frame_stats) {
    let mut info: *mut enhance_roam_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut enhance_roam_info);
    let mut index: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut j: u32 = (0 as u32);
    let mut subtype: u8 = 0 as u8;
    index = (*(mlme_priv)).roam_write_index;
    info = (((((*(mlme_priv)).roam_info).wrapping_offset((index) as isize))) as *mut enhance_roam_info);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(frame_data)).num_frame) as u32)))) { break '__kf_loop_1; }
            if (!(wlan_cm_get_valid_frame_type((((((((&raw mut (*(frame_data)).frame_info)) as *mut roam_frame_info)).wrapping_offset((i) as isize))) as *mut roam_frame_info)))) {
                continue '__kf_loop_1;
            }
            if ((j) >= ((((54 as i32)) as u32))) {
                break '__kf_loop_1;
            }
            subtype = ((*((((&raw mut (*(frame_data)).frame_info)) as *mut roam_frame_info)).wrapping_offset((i) as isize))).subtype;
            ((*((((&raw mut (*(info)).timestamp)) as *mut eroam_frame_info)).wrapping_offset((j) as isize))).frame_type = wlan_cm_roam_frame_subtype((((((((&raw mut (*(frame_data)).frame_info)) as *mut roam_frame_info)).wrapping_offset((i) as isize))) as *mut roam_frame_info), subtype);
            ((*((((&raw mut (*(info)).timestamp)) as *mut eroam_frame_info)).wrapping_offset((j) as isize))).timestamp = ((((*((((&raw mut (*(frame_data)).frame_info)) as *mut roam_frame_info)).wrapping_offset((i) as isize))).timestamp) as u64);
            ((*((((&raw mut (*(info)).timestamp)) as *mut eroam_frame_info)).wrapping_offset((j) as isize))).status = ((((*((((&raw mut (*(frame_data)).frame_info)) as *mut roam_frame_info)).wrapping_offset((i) as isize))).status_code) as u32);
            qdf_mem_copy((((((&raw mut (((*((((&raw mut (*(info)).timestamp)) as *mut eroam_frame_info)).wrapping_offset((j) as isize))).bssid).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (((*((((&raw mut (*(frame_data)).frame_info)) as *mut roam_frame_info)).wrapping_offset((i) as isize))).bssid).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            __qdf_trace_noop((((104 as i32)) as u32), ((b"frame:idx:%u subtype:%x time:%llu status:%u AP BSSID%pM\0".as_ptr()) as *const u8), j, ((*((((&raw mut (*(info)).timestamp)) as *mut eroam_frame_info)).wrapping_offset((j) as isize))).frame_type, ((*((((&raw mut (*(info)).timestamp)) as *mut eroam_frame_info)).wrapping_offset((j) as isize))).timestamp, ((*((((&raw mut (*(info)).timestamp)) as *mut eroam_frame_info)).wrapping_offset((j) as isize))).status, (((&raw mut (((*((((&raw mut (*(info)).timestamp)) as *mut eroam_frame_info)).wrapping_offset((j) as isize))).bssid).bytes)) as *mut u8));
            { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
        }
    }
}

// source line 4700
unsafe extern "C" fn wlan_cm_clear_current_roam_stats_info(mut mlme_priv: *mut mlme_legacy_priv) {
    let mut index: u32 = (*(mlme_priv)).roam_write_index;
    qdf_mem_set((((((((*(mlme_priv)).roam_info).wrapping_offset((index) as isize))) as *mut enhance_roam_info)) as *mut core::ffi::c_void), (((1840u64)) as u32), (0 as u32));
}

// source line 4719
unsafe extern "C" fn wlan_cm_update_roam_bssid(mut mlme_priv: *mut mlme_legacy_priv, mut scan: *mut wmi_roam_scan_data) {
    let mut info: *mut enhance_roam_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut enhance_roam_info);
    let mut i: i16 = 0 as i16;
    let mut index: u16 = 0 as u16;
    let mut scan_ap_idx: u16 = 0 as u16;
    let mut ap: *mut wmi_roam_candidate_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_candidate_info);
    if (((((*(scan)).num_ap) as i32)) == ((0 as i32))) {
        return;
    }
    scan_ap_idx = (((((((*(scan)).num_ap) as i32)).wrapping_sub((1 as i32)))) as u16);
    ap = (((((((&raw mut (*(scan)).ap)) as *mut wmi_roam_candidate_info)).wrapping_offset((scan_ap_idx) as isize))) as *mut wmi_roam_candidate_info);
    index = (((*(mlme_priv)).roam_write_index) as u16);
    info = (((((*(mlme_priv)).roam_info).wrapping_offset((index) as isize))) as *mut enhance_roam_info);
    {
        i = ((scan_ap_idx) as i16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
            if !(((((i) as i32)) >= ((0 as i32)))) { break '__kf_loop_1; }
            if (((((*(ap)).r#type) as i32)) == ((1 as i32))) {
                qdf_mem_copy((((((&raw mut (((*(info)).scan).original_bssid).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(ap)).bssid).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            } else {
                if (((((*(ap)).r#type) as i32)) == ((2 as i32))) {
                    qdf_mem_copy((((((&raw mut (((*(info)).scan).roamed_bssid).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(ap)).bssid).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
                } else {
                    __qdf_trace_noop((((104 as i32)) as u32), ((b"unknown type:%u of AP\0".as_ptr()) as *const u8), (((*(ap)).r#type) as i32));
                }
            }
            { let __old = ap; let __nv = (__old).wrapping_offset(-1); ap = __nv; __old };
        }
    }
}

// source line 4767
unsafe extern "C" fn wlan_cm_update_roam_stats_info(mut psoc: *mut wlan_objmgr_psoc, mut stats_info: *mut roam_stats_event, mut index: u8) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (*(stats_info)).vdev_id, (((1 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev%d: vdev object is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_update_roam_stats_info\0".as_ptr()) as *const u8), (((*(stats_info)).vdev_id) as i32));
        return;
    }
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_update_roam_stats_info\0".as_ptr()) as *const u8));
        wlan_objmgr_vdev_release_ref(vdev, (((1 as i32)) as u32));
        return;
    }
    if (((*(mlme_priv)).roam_cache_num) == ((0 as u32))) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Enhanced roam stats not supported\0".as_ptr()) as *const u8));
        wlan_objmgr_vdev_release_ref(vdev, (((1 as i32)) as u32));
        return;
    }
    if (!(!((*(mlme_priv)).roam_info).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: enhance_roam_info buffer is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_update_roam_stats_info\0".as_ptr()) as *const u8));
        return;
    }
    qdf_mutex_acquire((((&raw mut (*(mlme_priv)).roam_rd_wr_lock)) as *mut qdf_lock_s));
    if ((*((((&raw mut (*(stats_info)).trigger)) as *mut wmi_roam_trigger_info)).wrapping_offset((index) as isize))).present {
        wlan_cm_clear_current_roam_stats_info(mlme_priv);
        wlan_cm_update_roam_trigger_info(vdev, (((((((&raw mut (*(stats_info)).trigger)) as *mut wmi_roam_trigger_info)).wrapping_offset((index) as isize))) as *mut wmi_roam_trigger_info));
        if ((*((((&raw mut (*(stats_info)).scan)) as *mut wmi_roam_scan_data)).wrapping_offset((index) as isize))).present {
            wlan_cm_update_roam_scan_info(vdev, (((((((&raw mut (*(stats_info)).scan)) as *mut wmi_roam_scan_data)).wrapping_offset((index) as isize))) as *mut wmi_roam_scan_data));
        }
        if (((*((((&raw mut (*(stats_info)).frame_stats)) as *mut roam_frame_stats)).wrapping_offset((index) as isize))).num_frame) != 0 {
            wlan_cm_update_roam_frame_info(mlme_priv, (((((((&raw mut (*(stats_info)).frame_stats)) as *mut roam_frame_stats)).wrapping_offset((index) as isize))) as *mut roam_frame_stats));
        }
        if ((*((((&raw mut (*(stats_info)).scan)) as *mut wmi_roam_scan_data)).wrapping_offset((index) as isize))).present {
            wlan_cm_update_roam_bssid(mlme_priv, (((((((&raw mut (*(stats_info)).scan)) as *mut wmi_roam_scan_data)).wrapping_offset((index) as isize))) as *mut wmi_roam_scan_data));
        }
        (*(stats_info)).enhance_roam_rt_event = ((1 as i32)) != 0;
        mlme_cm_osif_roam_rt_stats(stats_info, (((*(mlme_priv)).roam_write_index) as u8));
        { let __lp = ((&raw mut (*(mlme_priv)).roam_write_index)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
        if (((*(mlme_priv)).roam_write_index) == ((*(mlme_priv)).roam_cache_num)) {
            (*(mlme_priv)).roam_write_index = (0 as u32);
        }
    }
    qdf_mutex_release((((&raw mut (*(mlme_priv)).roam_rd_wr_lock)) as *mut qdf_lock_s));
    wlan_objmgr_vdev_release_ref(vdev, (((1 as i32)) as u32));
}

// source line 4829
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_roam_stats_info_get(mut vdev: *mut wlan_objmgr_vdev, mut roam_info: *mut *mut enhance_roam_info, mut roam_num: *mut u32) -> u32 {
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    let mut i: u32 = 0 as u32;
    let mut src: u32 = 0 as u32;
    let mut dst: u32 = 0 as u32;
    let mut index: u32 = (0 as u32);
    let mut valid_cache_num: u32 = 0 as u32;
    let mut eroam_info: *mut enhance_roam_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut enhance_roam_info);
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_roam_stats_info_get\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (((*(mlme_priv)).roam_cache_num) == ((0 as u32))) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Enhanced roam stats not supported\0".as_ptr()) as *const u8));
        return (((11 as i32)) as u32);
    }
    qdf_mutex_acquire((((&raw mut (*(mlme_priv)).roam_rd_wr_lock)) as *mut qdf_lock_s));
    valid_cache_num = (*(mlme_priv)).roam_cache_num;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(mlme_priv)).roam_cache_num))) { break '__kf_loop_1; }
            if (((((*((*(mlme_priv)).roam_info).wrapping_offset((i) as isize))).trigger).timestamp) == ((0 as u64))) {
                { let __old = valid_cache_num; let __nv = (__old).wrapping_sub(1); valid_cache_num = __nv; __old };
                continue '__kf_loop_1;
            }
            if (((((*((*(mlme_priv)).roam_info).wrapping_offset((i) as isize))).trigger).timestamp) < ((((*((*(mlme_priv)).roam_info).wrapping_offset((index) as isize))).trigger).timestamp)) {
                index = i;
            }
        }
    }
    __qdf_trace_noop((((104 as i32)) as u32), ((b"valid num: %d, start index:%u\0".as_ptr()) as *const u8), valid_cache_num, index);
    if ((valid_cache_num) == ((0 as u32))) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Enhanced roam stats not existed\0".as_ptr()) as *const u8));
        qdf_mutex_release((((&raw mut (*(mlme_priv)).roam_rd_wr_lock)) as *mut qdf_lock_s));
        return (((4 as i32)) as u32);
    }
    eroam_info = ((__qdf_mem_malloc(((((valid_cache_num) as u64)).wrapping_mul((1840u64))), ((b"wlan_cm_roam_stats_info_get\0".as_ptr()) as *const u8), (((4879 as i32)) as u32))) as *mut enhance_roam_info);
    if (!(!(eroam_info).is_null())) {
        qdf_mutex_release((((&raw mut (*(mlme_priv)).roam_rd_wr_lock)) as *mut qdf_lock_s));
        return (((2 as i32)) as u32);
    }
    dst = (0 as u32);
    src = index;
    '__kf_loop_2: while ((dst) < (valid_cache_num)) {
        if (((((*((*(mlme_priv)).roam_info).wrapping_offset((src) as isize))).trigger).timestamp) == ((0 as u64))) {
            { let __old = src; let __nv = (__old).wrapping_add(1); src = __nv; __old };
        } else {
            (*(eroam_info).wrapping_offset((dst) as isize)) = (*((*(mlme_priv)).roam_info).wrapping_offset((src) as isize));
            { let __old = src; let __nv = (__old).wrapping_add(1); src = __nv; __old };
            { let __old = dst; let __nv = (__old).wrapping_add(1); dst = __nv; __old };
        }
        if ((src) == ((*(mlme_priv)).roam_cache_num)) {
            src = (0 as u32);
        }
    }
    (*(roam_num)) = valid_cache_num;
    (*(roam_info)) = eroam_info;
    qdf_mutex_release((((&raw mut (*(mlme_priv)).roam_rd_wr_lock)) as *mut qdf_lock_s));
    return (0 as u32);
}

// source line 4907
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_roam_info_get(mut vdev: *mut wlan_objmgr_vdev, mut roam_info: *mut *mut enhance_roam_info, mut idx: u8) -> u32 {
    let mut mlme_priv: *mut mlme_legacy_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_roam_info_get\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (((*(mlme_priv)).roam_cache_num) == ((0 as u32))) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Enhanced roam stats not supported\0".as_ptr()) as *const u8));
        return (((11 as i32)) as u32);
    }
    (*(roam_info)) = (((((*(mlme_priv)).roam_info).wrapping_offset((idx) as isize))) as *mut enhance_roam_info);
    return (0 as u32);
}

// source line 4938
unsafe extern "C" fn cm_cp_stats_cstats_roam_scan_cancel(mut stat: *mut cstats_sta_roam_scan_cancel, mut abort: *mut wmi_roam_trigger_abort_reason) {
    core::ptr::write_unaligned(((&raw mut (*(stat)).reason_code)) as *mut u32, (*(abort)).abort_reason_code);
    core::ptr::write_unaligned(((&raw mut (*(stat)).data_rssi)) as *mut u8, (*(abort)).data_rssi);
    core::ptr::write_unaligned(((&raw mut (*(stat)).data_rssi_threshold)) as *mut u8, (*(abort)).data_rssi_threshold);
    core::ptr::write_unaligned(((&raw mut (*(stat)).rx_linkspeed_status)) as *mut u8, (*(abort)).rx_linkspeed_status);
}

// source line 4948
unsafe extern "C" fn cm_cp_stats_cstats_roam_scan_start(mut vdev: *mut wlan_objmgr_vdev, mut event: *mut wmi_roam_trigger_info, mut is_full_scan: bool) {
    let mut stat: cstats_sta_roam_scan_start = { let mut __init: cstats_sta_roam_scan_start = core::mem::zeroed();
__init };
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).evt_id)) as *mut u16, (((12 as i32)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).length)) as *mut u16, (((48 as u64)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).opmode)) as *mut u8, ((wlan_vdev_mlme_get_opmode(vdev)) as u8));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).vdev_id)) as *mut u8, wlan_vdev_get_id(vdev));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).timestamp_us)) as *mut u64, qdf_get_time_of_the_day_us());
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).time_tick)) as *mut u64, qdf_get_log_timestamp());
    core::ptr::write_unaligned(((&raw mut (stat).trigger_reason)) as *mut u32, (*(event)).trigger_reason);
    core::ptr::write_unaligned(((&raw mut (stat).trigger_sub_reason)) as *mut u32, (*(event)).trigger_sub_reason);
    core::ptr::write_unaligned(((&raw mut (stat).rssi)) as *mut u32, (*(event)).current_rssi);
    core::ptr::write_unaligned(((&raw mut (stat).timestamp)) as *mut u32, (*(event)).timestamp);
    core::ptr::write_unaligned(((&raw mut (stat).is_full_scan)) as *mut u8, ((is_full_scan) as u8));
    cm_cp_stats_cstats_roam_scan_cancel((((&raw mut (stat).abort_roam)) as *mut cstats_sta_roam_scan_cancel), (((&raw mut (*(event)).abort_reason)) as *mut wmi_roam_trigger_abort_reason));
    wlan_cp_stats_cstats_write_to_buff((0 as u32), (((((&raw mut (stat))) as *mut cstats_sta_roam_scan_start)) as *mut core::ffi::c_void), (((52u64)) as u32));
}

// source line 4975
unsafe extern "C" fn cm_cp_stats_cstats_roam_scan_ap(mut stat: *mut cstats_sta_roam_scan_ap, mut ap: *mut wmi_roam_candidate_info, mut num_ap: u8) {
    let mut i: u8 = 0 as u8;
    if ((((num_ap) as i32)) > ((9 as i32))) {
        num_ap = (((9 as i32)) as u8);
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((num_ap) as i32)))) { break '__kf_loop_1; }
            {
                (*((((&raw mut (*(stat)).bssid)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut ((*(ap)).bssid).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize));
                (*((((&raw mut (*(stat)).bssid)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut ((*(ap)).bssid).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize));
                (*((((&raw mut (*(stat)).bssid)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (*((((&raw mut ((*(ap)).bssid).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize));
                (*((((&raw mut (*(stat)).bssid)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (*((((&raw mut ((*(ap)).bssid).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize));
            }
            core::ptr::write_unaligned(((&raw mut ((*(stat).wrapping_offset((i) as isize))).total_score)) as *mut u32, (*(ap)).total_score);
            core::ptr::write_unaligned(((&raw mut ((*(stat).wrapping_offset((i) as isize))).rssi)) as *mut u32, (*(ap)).rssi);
            core::ptr::write_unaligned(((&raw mut ((*(stat).wrapping_offset((i) as isize))).etp)) as *mut u32, (*(ap)).etp);
            core::ptr::write_unaligned(((&raw mut ((*(stat).wrapping_offset((i) as isize))).freq)) as *mut u16, (*(ap)).freq);
            core::ptr::write_unaligned(((&raw mut ((*(stat).wrapping_offset((i) as isize))).cu_load)) as *mut u16, (((*(ap)).cu_load) as u16));
            core::ptr::write_unaligned(((&raw mut ((*(stat).wrapping_offset((i) as isize))).is_mlo)) as *mut u8, (((*(ap)).is_mlo) as u8));
            core::ptr::write_unaligned(((&raw mut ((*(stat).wrapping_offset((i) as isize))).r#type)) as *mut u8, (*(ap)).r#type);
        }
    }
}

// source line 4996
unsafe extern "C" fn cm_cp_stats_cstats_roam_scan_done(mut vdev: *mut wlan_objmgr_vdev, mut event: *mut wmi_roam_scan_data, mut is_full_scan: bool) {
    let mut stat: cstats_sta_roam_scan_done = { let mut __init: cstats_sta_roam_scan_done = core::mem::zeroed();
__init };
    let mut i: u8 = 0 as u8;
    if (((((((*(event)).num_ap) as i32)) >= ((9 as i32)))) && ((((((*(event)).num_chan) as i32)) > ((38 as i32))))) {
        return;
    }
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).evt_id)) as *mut u16, (((13 as i32)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).length)) as *mut u16, (((301 as u64)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).opmode)) as *mut u8, ((wlan_vdev_mlme_get_opmode(vdev)) as u8));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).vdev_id)) as *mut u8, wlan_vdev_get_id(vdev));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).timestamp_us)) as *mut u64, qdf_get_time_of_the_day_us());
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).time_tick)) as *mut u64, qdf_get_log_timestamp());
    core::ptr::write_unaligned(((&raw mut (stat).cand_ap_count)) as *mut u16, (*(event)).num_ap);
    core::ptr::write_unaligned(((&raw mut (stat).num_scanned_freq)) as *mut u16, (*(event)).num_chan);
    core::ptr::write_unaligned(((&raw mut (stat).timestamp)) as *mut u32, (*(event)).scan_complete_timestamp);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(event)).num_chan) as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (stat).scanned_freq)) as *mut u16)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(event)).chan_freq)) as *mut u16)).wrapping_offset((i) as isize));
        }
    }
    core::ptr::write_unaligned(((&raw mut (stat).is_full_scan)) as *mut u8, ((is_full_scan) as u8));
    cm_cp_stats_cstats_roam_scan_ap((((&raw mut (stat).ap)) as *mut cstats_sta_roam_scan_ap), (((&raw mut (*(event)).ap)) as *mut wmi_roam_candidate_info), ((core::ptr::read_unaligned(((&raw mut (stat).cand_ap_count)) as *const u16)) as u8));
    wlan_cp_stats_cstats_write_to_buff((0 as u32), (((((&raw mut (stat))) as *mut cstats_sta_roam_scan_done)) as *mut core::ffi::c_void), (((305u64)) as u32));
}

// source line 5027
unsafe extern "C" fn cm_cp_stats_cstats_roam_result(mut vdev: *mut wlan_objmgr_vdev, mut event: *mut wmi_roam_result) {
    let mut stat: cstats_sta_roam_result = { let mut __init: cstats_sta_roam_result = core::mem::zeroed();
__init };
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).evt_id)) as *mut u16, (((14 as i32)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).length)) as *mut u16, (((45 as u64)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).opmode)) as *mut u8, ((wlan_vdev_mlme_get_opmode(vdev)) as u8));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).vdev_id)) as *mut u8, wlan_vdev_get_id(vdev));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).timestamp_us)) as *mut u64, qdf_get_time_of_the_day_us());
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).time_tick)) as *mut u64, qdf_get_log_timestamp());
    core::ptr::write_unaligned(((&raw mut (stat).timestamp)) as *mut u32, (*(event)).timestamp);
    core::ptr::write_unaligned(((&raw mut (stat).status)) as *mut u32, (*(event)).status);
    core::ptr::write_unaligned(((&raw mut (stat).fail_reason)) as *mut u32, (*(event)).fail_reason);
    core::ptr::write_unaligned(((&raw mut (stat).roam_cancel_reason)) as *mut u32, (*(event)).roam_abort_reason);
    {
        (*((((&raw mut (stat).bssid)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut ((*(event)).fail_bssid).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize));
        (*((((&raw mut (stat).bssid)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut ((*(event)).fail_bssid).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize));
        (*((((&raw mut (stat).bssid)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (*((((&raw mut ((*(event)).fail_bssid).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize));
        (*((((&raw mut (stat).bssid)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (*((((&raw mut ((*(event)).fail_bssid).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize));
    }
    wlan_cp_stats_cstats_write_to_buff((0 as u32), (((((&raw mut (stat))) as *mut cstats_sta_roam_result)) as *mut core::ffi::c_void), (((49u64)) as u32));
}

// source line 5070
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_roam_stats_event_handler(mut psoc: *mut wlan_objmgr_psoc, mut stats_info: *mut roam_stats_event) -> u32 {
    let mut i: u8 = 0 as u8;
    let mut rem_tlv: u8 = 0 as u8;
    let mut is_wtc: bool = false;
    let mut status: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut trigger: u32 = 0 as u32;
    let mut scan: *mut wmi_roam_scan_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_scan_data);
    let mut is_full_scan: bool = false;
    '__lbl_out: {
        rem_tlv = (0 as u8);
        is_wtc = ((0 as i32)) != 0;
        status = (0 as u32);
        scan = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_roam_scan_data);
        if (!(!(stats_info).is_null())) {
            return (((16 as i32)) as u32);
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (*(stats_info)).vdev_id, (((77 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            status = (((16 as i32)) as u32);
            break '__lbl_out;
        }
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((((*(stats_info)).num_tlv) as i32)))) { break '__kf_loop_1; }
                if ((*((((&raw mut (*(stats_info)).trigger)) as *mut wmi_roam_trigger_info)).wrapping_offset((i) as isize))).present {
                    is_full_scan = (((((((*((((&raw mut (*(stats_info)).scan)) as *mut wmi_roam_scan_data)).wrapping_offset((i) as isize))).present) as i32)) != 0) && (((((((*((((&raw mut (*(stats_info)).scan)) as *mut wmi_roam_scan_data)).wrapping_offset((i) as isize))).r#type) as i32)) == ((1 as i32)))));
                    cm_cp_stats_cstats_roam_scan_start(vdev, (((((((&raw mut (*(stats_info)).trigger)) as *mut wmi_roam_trigger_info)).wrapping_offset((i) as isize))) as *mut wmi_roam_trigger_info), is_full_scan);
                    if ((((*((((&raw mut (*(stats_info)).trigger)) as *mut wmi_roam_trigger_info)).wrapping_offset((i) as isize))).trigger_reason) == ((((10 as i32)) as u32))) {
                        cm_roam_handle_btm_stats(psoc, stats_info, i, (((&raw mut (rem_tlv))) as *mut u8));
                        if (!(((*((((&raw mut (*(stats_info)).trigger)) as *mut wmi_roam_trigger_info)).wrapping_offset((i) as isize))).common_roam)) {
                            continue '__kf_loop_1;
                        }
                        wlan_cm_update_roam_stats_info(psoc, stats_info, i);
                        continue '__kf_loop_1;
                    }
                    cm_roam_stats_print_trigger_info(psoc, (((((((&raw mut (*(stats_info)).data_11kv)) as *mut wmi_neighbor_report_data)).wrapping_offset((i) as isize))) as *mut wmi_neighbor_report_data), (((((((&raw mut (*(stats_info)).trigger)) as *mut wmi_roam_trigger_info)).wrapping_offset((i) as isize))) as *mut wmi_roam_trigger_info), (((((((&raw mut (*(stats_info)).scan)) as *mut wmi_roam_scan_data)).wrapping_offset((i) as isize))) as *mut wmi_roam_scan_data), (*(stats_info)).vdev_id, is_full_scan);
                    if ((*((((&raw mut (*(stats_info)).scan)) as *mut wmi_roam_scan_data)).wrapping_offset((i) as isize))).present {
                        cm_roam_stats_print_scan_info(psoc, (((((((&raw mut (*(stats_info)).scan)) as *mut wmi_roam_scan_data)).wrapping_offset((i) as isize))) as *mut wmi_roam_scan_data), (*(stats_info)).vdev_id, ((*((((&raw mut (*(stats_info)).trigger)) as *mut wmi_roam_trigger_info)).wrapping_offset((i) as isize))).trigger_reason, ((*((((&raw mut (*(stats_info)).trigger)) as *mut wmi_roam_trigger_info)).wrapping_offset((i) as isize))).timestamp);
                        cm_cp_stats_cstats_roam_scan_done(vdev, (((((((&raw mut (*(stats_info)).scan)) as *mut wmi_roam_scan_data)).wrapping_offset((i) as isize))) as *mut wmi_roam_scan_data), is_full_scan);
                        trigger = ((*((((&raw mut (*(stats_info)).trigger)) as *mut wmi_roam_trigger_info)).wrapping_offset((i) as isize))).trigger_reason;
                        scan = (((((((&raw mut (*(stats_info)).scan)) as *mut wmi_roam_scan_data)).wrapping_offset((i) as isize))) as *mut wmi_roam_scan_data);
                        if ((((trigger) == ((((3 as i32)) as u32)))) || (((trigger) == ((((5 as i32)) as u32))))) {
                            cm_roam_update_next_rssi_threshold(psoc, (*(scan)).next_rssi_threshold, (*(stats_info)).vdev_id);
                        }
                    }
                }
                if ((*((((&raw mut (*(stats_info)).result)) as *mut wmi_roam_result)).wrapping_offset((i) as isize))).present {
                    cm_roam_stats_print_roam_result(psoc, (((((((&raw mut (*(stats_info)).trigger)) as *mut wmi_roam_trigger_info)).wrapping_offset((i) as isize))) as *mut wmi_roam_trigger_info), (((((((&raw mut (*(stats_info)).result)) as *mut wmi_roam_result)).wrapping_offset((i) as isize))) as *mut wmi_roam_result), (((((((&raw mut (*(stats_info)).scan)) as *mut wmi_roam_scan_data)).wrapping_offset((i) as isize))) as *mut wmi_roam_scan_data), (*(stats_info)).vdev_id);
                    cm_cp_stats_cstats_roam_result(vdev, (((((((&raw mut (*(stats_info)).result)) as *mut wmi_roam_result)).wrapping_offset((i) as isize))) as *mut wmi_roam_result));
                }
                if (((*((((&raw mut (*(stats_info)).frame_stats)) as *mut roam_frame_stats)).wrapping_offset((i) as isize))).num_frame) != 0 {
                    cm_roam_print_frame_info(psoc, vdev, (((((((&raw mut (*(stats_info)).frame_stats)) as *mut roam_frame_stats)).wrapping_offset((i) as isize))) as *mut roam_frame_stats), (((((((&raw mut (*(stats_info)).scan)) as *mut wmi_roam_scan_data)).wrapping_offset((i) as isize))) as *mut wmi_roam_scan_data), (((((((&raw mut (*(stats_info)).result)) as *mut wmi_roam_result)).wrapping_offset((i) as isize))) as *mut wmi_roam_result));
                }
                wlan_cm_update_roam_stats_info(psoc, stats_info, i);
                if (((((((((*((((&raw mut (*(stats_info)).btm_rsp)) as *mut roam_btm_response_data)).wrapping_offset((i) as isize))).present) as i32)) != 0) && ((((((*((((&raw mut (*(stats_info)).trigger)) as *mut wmi_roam_trigger_info)).wrapping_offset((i) as isize))).present) as i32)) != 0))) && (((((((*((((&raw mut (*(stats_info)).trigger)) as *mut wmi_roam_trigger_info)).wrapping_offset((i) as isize))).trigger_reason) == ((((10 as i32)) as u32)))) || (((((*((((&raw mut (*(stats_info)).trigger)) as *mut wmi_roam_trigger_info)).wrapping_offset((i) as isize))).trigger_reason) == ((((17 as i32)) as u32))))))) {
                    cm_roam_stats_print_btm_rsp_info((((((((&raw mut (*(stats_info)).trigger)) as *mut wmi_roam_trigger_info)).wrapping_offset((i) as isize))) as *mut wmi_roam_trigger_info), (((((((&raw mut (*(stats_info)).btm_rsp)) as *mut roam_btm_response_data)).wrapping_offset((i) as isize))) as *mut roam_btm_response_data), (*(stats_info)).vdev_id, ((0 as i32)) != 0);
                }
                if ((*((((&raw mut (*(stats_info)).roam_init_info)) as *mut roam_initial_data)).wrapping_offset((i) as isize))).present {
                    cm_roam_stats_print_roam_initial_info((((((((&raw mut (*(stats_info)).roam_init_info)) as *mut roam_initial_data)).wrapping_offset((i) as isize))) as *mut roam_initial_data), (*(stats_info)).vdev_id);
                }
                if ((((!((*(stats_info)).roam_msg_info).is_null()) && (((((i) as i32)) < ((((*(stats_info)).num_roam_msg_info) as i32)))))) && ((((((*((*(stats_info)).roam_msg_info).wrapping_offset((i) as isize))).present) as i32)) != 0)) {
                    { let __old = rem_tlv; let __nv = (__old).wrapping_add(1); rem_tlv = __nv; __old };
                    cm_roam_stats_process_roam_msg_info(psoc, (((((*(stats_info)).roam_msg_info).wrapping_offset((i) as isize))) as *mut roam_msg_info), (*(stats_info)).vdev_id);
                }
                cm_report_roam_rt_stats(psoc, (*(stats_info)).vdev_id, (((2 as i32)) as u32), stats_info, (0 as u32), i, (0 as u32));
            }
        }
        wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
        if (!(((*(stats_info)).num_tlv) != 0)) {
            if ((*((((&raw mut (*(stats_info)).data_11kv)) as *mut wmi_neighbor_report_data)).wrapping_offset(((0 as i32)) as isize))).present {
                cm_roam_stats_print_11kv_info(psoc, (((((((&raw mut (*(stats_info)).data_11kv)) as *mut wmi_neighbor_report_data)).wrapping_offset(((0 as i32)) as isize))) as *mut wmi_neighbor_report_data), (*(stats_info)).vdev_id);
            }
            if (((((((*((((&raw mut (*(stats_info)).trigger)) as *mut wmi_roam_trigger_info)).wrapping_offset(((0 as i32)) as isize))).present) as i32)) != 0) && (((((((*((((&raw mut (*(stats_info)).trigger)) as *mut wmi_roam_trigger_info)).wrapping_offset(((0 as i32)) as isize))).trigger_reason) == ((((10 as i32)) as u32)))) || (((((*((((&raw mut (*(stats_info)).trigger)) as *mut wmi_roam_trigger_info)).wrapping_offset(((0 as i32)) as isize))).trigger_reason) == ((((17 as i32)) as u32))))))) {
                if ((((*((((&raw mut (*(stats_info)).trigger)) as *mut wmi_roam_trigger_info)).wrapping_offset(((0 as i32)) as isize))).trigger_reason) == ((((17 as i32)) as u32))) {
                    is_wtc = ((1 as i32)) != 0;
                }
                cm_roam_btm_req_event((((((((&raw mut (*(stats_info)).data_11kv)) as *mut wmi_neighbor_report_data)).wrapping_offset(((0 as i32)) as isize))) as *mut wmi_neighbor_report_data), (((&raw mut ((*((((&raw mut (*(stats_info)).trigger)) as *mut wmi_roam_trigger_info)).wrapping_offset(((0 as i32)) as isize))).btm_trig_data)) as *mut wmi_roam_btm_trigger_data), (((((((&raw mut (*(stats_info)).trigger)) as *mut wmi_roam_trigger_info)).wrapping_offset(((0 as i32)) as isize))) as *mut wmi_roam_trigger_info), (*(stats_info)).vdev_id, is_wtc);
            }
            if (((((((*((((&raw mut (*(stats_info)).scan)) as *mut wmi_roam_scan_data)).wrapping_offset(((0 as i32)) as isize))).present) as i32)) != 0) && ((((((*((((&raw mut (*(stats_info)).trigger)) as *mut wmi_roam_trigger_info)).wrapping_offset(((0 as i32)) as isize))).present) as i32)) != 0)) {
                cm_roam_stats_print_scan_info(psoc, (((((((&raw mut (*(stats_info)).scan)) as *mut wmi_roam_scan_data)).wrapping_offset(((0 as i32)) as isize))) as *mut wmi_roam_scan_data), (*(stats_info)).vdev_id, ((*((((&raw mut (*(stats_info)).trigger)) as *mut wmi_roam_trigger_info)).wrapping_offset(((0 as i32)) as isize))).trigger_reason, ((*((((&raw mut (*(stats_info)).trigger)) as *mut wmi_roam_trigger_info)).wrapping_offset(((0 as i32)) as isize))).timestamp);
            }
            if ((*((((&raw mut (*(stats_info)).btm_rsp)) as *mut roam_btm_response_data)).wrapping_offset(((0 as i32)) as isize))).present {
                cm_roam_stats_print_btm_rsp_info((((((((&raw mut (*(stats_info)).trigger)) as *mut wmi_roam_trigger_info)).wrapping_offset(((0 as i32)) as isize))) as *mut wmi_roam_trigger_info), (((((((&raw mut (*(stats_info)).btm_rsp)) as *mut roam_btm_response_data)).wrapping_offset(((0 as i32)) as isize))) as *mut roam_btm_response_data), (*(stats_info)).vdev_id, ((0 as i32)) != 0);
            }
            if (((((((*((((&raw mut (*(stats_info)).trigger)) as *mut wmi_roam_trigger_info)).wrapping_offset(((0 as i32)) as isize))).present) as i32)) != 0) && (((((*((((&raw mut (*(stats_info)).trigger)) as *mut wmi_roam_trigger_info)).wrapping_offset(((0 as i32)) as isize))).trigger_reason) == ((((17 as i32)) as u32))))) {
                cm_roam_btm_resp_event((((((((&raw mut (*(stats_info)).trigger)) as *mut wmi_roam_trigger_info)).wrapping_offset(((0 as i32)) as isize))) as *mut wmi_roam_trigger_info), (core::ptr::null_mut::<core::ffi::c_void>() as *mut roam_btm_response_data), (*(stats_info)).vdev_id, ((1 as i32)) != 0);
            }
        }
        if ((((!((*(stats_info)).roam_msg_info).is_null()) && (((((*(stats_info)).num_roam_msg_info) as i32)) != 0))) && (((((((*(stats_info)).num_roam_msg_info) as i32)).wrapping_sub(((rem_tlv) as i32)))) != 0)) {
            {
                i = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < ((((((*(stats_info)).num_roam_msg_info) as i32)).wrapping_sub(((rem_tlv) as i32)))))) { break '__kf_loop_2; }
                    if ((*((*(stats_info)).roam_msg_info).wrapping_offset((((((rem_tlv) as i32)).wrapping_add(((i) as i32)))) as isize))).present {
                        cm_roam_stats_process_roam_msg_info(psoc, (((((*(stats_info)).roam_msg_info).wrapping_offset((((((rem_tlv) as i32)).wrapping_add(((i) as i32)))) as isize))) as *mut roam_msg_info), (*(stats_info)).vdev_id);
                    }
                }
            }
        }
    } // label: out
    wlan_clear_sae_auth_logs_cache(psoc, (*(stats_info)).vdev_id);
    __qdf_mem_free((((*(stats_info)).roam_msg_info) as *mut core::ffi::c_void));
    __qdf_mem_free(((stats_info) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 5263
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_is_roam_sync_in_progress(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> bool {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut ret: bool = false;
    let mut opmode: u32 = 0 as u32;
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((77 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return ((0 as i32)) != 0;
    }
    opmode = wlan_vdev_mlme_get_opmode(vdev);
    if ((opmode) != ((0 as u32))) {
        wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
        return ((0 as i32)) != 0;
    }
    ret = cm_is_vdev_roam_sync_inprogress(vdev);
    wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
    return ret;
}

// source line 5291
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_set_roam_offload_bssid(mut vdev: *mut wlan_objmgr_vdev, mut bssid: *mut qdf_mac_addr) {
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    let mut mlme_bssid: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_set_roam_offload_bssid\0".as_ptr()) as *const u8));
        return;
    }
    mlme_bssid = (((&raw mut (((*(mlme_priv)).cm_roam).sae_offload).bssid)) as *mut qdf_mac_addr);
    if (((!(!(bssid).is_null()))) || ((((qdf_is_macaddr_zero(((bssid) as *const qdf_mac_addr))) as i32)) != 0)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL BSSID\0".as_ptr()) as *const u8), ((b"wlan_cm_set_roam_offload_bssid\0".as_ptr()) as *const u8));
        return;
    }
    qdf_mem_copy((((((&raw mut (*(mlme_bssid)).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(bssid)).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
}

// source line 5313
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_get_roam_offload_bssid(mut vdev: *mut wlan_objmgr_vdev, mut bssid: *mut qdf_mac_addr) {
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    let mut mlme_bssid: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_get_roam_offload_bssid\0".as_ptr()) as *const u8));
        return;
    }
    mlme_bssid = (((&raw mut (((*(mlme_priv)).cm_roam).sae_offload).bssid)) as *mut qdf_mac_addr);
    if (!(!(bssid).is_null())) {
        return;
    }
    qdf_mem_copy((((((&raw mut (*(bssid)).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(mlme_bssid)).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
}

// source line 5333
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_clear_roam_offload_bssid(mut vdev: *mut wlan_objmgr_vdev) {
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    let mut mlme_bssid: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    let mut zero_mac_addr: qdf_mac_addr = { let mut __init: qdf_mac_addr = core::mem::zeroed();
__init.bytes[0] = (0 as u8);
__init.bytes[1] = (0 as u8);
__init.bytes[2] = (0 as u8);
__init.bytes[3] = (0 as u8);
__init.bytes[4] = (0 as u8);
__init.bytes[5] = (0 as u8);
__init };
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_clear_roam_offload_bssid\0".as_ptr()) as *const u8));
        return;
    }
    mlme_bssid = (((&raw mut (((*(mlme_priv)).cm_roam).sae_offload).bssid)) as *mut qdf_mac_addr);
    if qdf_is_macaddr_zero(((mlme_bssid) as *const qdf_mac_addr)) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"offolad BSSID already zero\0".as_ptr()) as *const u8));
        return;
    }
    qdf_mem_copy((((((&raw mut (*(mlme_bssid)).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (zero_mac_addr).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    __qdf_trace_noop((((104 as i32)) as u32), ((b"Set offload bssid to zero\0".as_ptr()) as *const u8));
}

// source line 5356
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_set_roam_offload_ssid(mut vdev: *mut wlan_objmgr_vdev, mut ssid: *mut u8, mut len: u8) {
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    let mut mlme_ssid: *mut wlan_ssid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ssid);
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_set_roam_offload_ssid\0".as_ptr()) as *const u8));
        return;
    }
    mlme_ssid = (((&raw mut (((*(mlme_priv)).cm_roam).sae_offload).ssid)) as *mut wlan_ssid);
    if ((((len) as i32)) > ((32 as i32))) {
        len = (((32 as i32)) as u8);
    }
    qdf_mem_zero(((mlme_ssid) as *mut core::ffi::c_void), (((33u64)) as u32));
    qdf_mem_copy((((((((((&raw mut (*(mlme_ssid)).ssid)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), ((ssid) as *const core::ffi::c_void), ((len) as u32));
    (*(mlme_ssid)).length = len;
    __qdf_trace_noop((((104 as i32)) as u32), ((b"Set roam offload ssid: %.*s\0".as_ptr()) as *const u8), (((*(mlme_ssid)).length) as i32), (((&raw mut (*(mlme_ssid)).ssid)) as *mut u8));
}

// source line 5383
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_get_roam_offload_ssid(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut ssid: *mut u8, mut len: *mut u8) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    let mut mlme_ssid: *mut wlan_ssid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ssid);
    '__lbl_ret: {
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((77 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_get_roam_offload_ssid\0".as_ptr()) as *const u8));
            return;
        }
        mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
        if (!(!(mlme_priv).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_get_roam_offload_ssid\0".as_ptr()) as *const u8));
            break '__lbl_ret;
        }
        mlme_ssid = (((&raw mut (((*(mlme_priv)).cm_roam).sae_offload).ssid)) as *mut wlan_ssid);
        qdf_mem_copy(((ssid) as *mut core::ffi::c_void), (((((&raw mut (*(mlme_ssid)).ssid)) as *mut u8)) as *const core::ffi::c_void), (((*(mlme_ssid)).length) as u32));
        (*(len)) = (*(mlme_ssid)).length;
    } // label: ret
    wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
}

// source line 5413
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_roam_set_ho_delay_config(mut psoc: *mut wlan_objmgr_psoc, mut roam_ho_delay: u16) {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_cm_roam_set_ho_delay_config\0".as_ptr()) as *const u8), (((5418 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return;
    }
    (((*(mlme_obj)).cfg).lfr).roam_ho_delay_config = roam_ho_delay;
}

// source line 5426
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_roam_get_ho_delay_config(mut psoc: *mut wlan_objmgr_psoc) -> u16 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_cm_roam_get_ho_delay_config\0".as_ptr()) as *const u8), (((5430 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get MLME Obj\0".as_ptr()) as *const u8), ((b"wlan_cm_roam_get_ho_delay_config\0".as_ptr()) as *const u8));
        return (0 as u16);
    }
    return (((*(mlme_obj)).cfg).lfr).roam_ho_delay_config;
}

// source line 5440
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_set_exclude_rm_partial_scan_freq(mut psoc: *mut wlan_objmgr_psoc, mut exclude_rm_partial_scan_freq: u8) {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_cm_set_exclude_rm_partial_scan_freq\0".as_ptr()) as *const u8), (((5445 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return;
    }
    (((*(mlme_obj)).cfg).lfr).exclude_rm_partial_scan_freq = exclude_rm_partial_scan_freq;
}

// source line 5454
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_get_exclude_rm_partial_scan_freq(mut psoc: *mut wlan_objmgr_psoc) -> u8 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_cm_get_exclude_rm_partial_scan_freq\0".as_ptr()) as *const u8), (((5458 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get MLME Obj\0".as_ptr()) as *const u8), ((b"wlan_cm_get_exclude_rm_partial_scan_freq\0".as_ptr()) as *const u8));
        return (0 as u8);
    }
    return (((*(mlme_obj)).cfg).lfr).exclude_rm_partial_scan_freq;
}

// source line 5468
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_roam_set_full_scan_6ghz_on_disc(mut psoc: *mut wlan_objmgr_psoc, mut roam_full_scan_6ghz_on_disc: u8) {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_cm_roam_set_full_scan_6ghz_on_disc\0".as_ptr()) as *const u8), (((5473 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return;
    }
    (((*(mlme_obj)).cfg).lfr).roam_full_scan_6ghz_on_disc = roam_full_scan_6ghz_on_disc;
}

// source line 5481
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_roam_get_full_scan_6ghz_on_disc(mut psoc: *mut wlan_objmgr_psoc) -> u8 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_cm_roam_get_full_scan_6ghz_on_disc\0".as_ptr()) as *const u8), (((5485 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get MLME Obj\0".as_ptr()) as *const u8), ((b"wlan_cm_roam_get_full_scan_6ghz_on_disc\0".as_ptr()) as *const u8));
        return (0 as u8);
    }
    return (((*(mlme_obj)).cfg).lfr).roam_full_scan_6ghz_on_disc;
}

// source line 5495
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_set_roam_scan_high_rssi_offset(mut psoc: *mut wlan_objmgr_psoc, mut roam_high_rssi_delta: u8) {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_cm_set_roam_scan_high_rssi_offset\0".as_ptr()) as *const u8), (((5500 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return;
    }
    (((*(mlme_obj)).cfg).lfr).roam_high_rssi_delta = roam_high_rssi_delta;
}

// source line 5508
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_get_roam_scan_high_rssi_offset(mut psoc: *mut wlan_objmgr_psoc) -> u8 {
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_cm_get_roam_scan_high_rssi_offset\0".as_ptr()) as *const u8), (((5512 as i32)) as u32));
    if (!(!(mlme_obj).is_null())) {
        return (0 as u8);
    }
    return (((*(mlme_obj)).cfg).lfr).roam_high_rssi_delta;
}

// source line 5519
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_is_mbo_ap_without_pmf(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> bool {
    return cm_is_mbo_ap_without_pmf(psoc, vdev_id);
}

// source line 5526
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_roam_btm_block_event(mut vdev_id: u8, mut token: u8, mut reason: u32) -> u32 {
    return cm_roam_btm_block_event(vdev_id, token, reason);
}

// source line 5541
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_roam_pmkid_req_ind(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut src_lst: *mut roam_pmkid_req_event) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut dst_list: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    let mut num_entries: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    '__lbl_rel_ref: {
        status = (0 as u32);
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((1 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL\0".as_ptr()) as *const u8), ((b"cm_roam_pmkid_req_ind\0".as_ptr()) as *const u8));
            return (((29 as i32)) as u32);
        }
        num_entries = (*(src_lst)).num_entries;
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Num entries %d\0".as_ptr()) as *const u8), num_entries);
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (num_entries))) { break '__kf_loop_1; }
                dst_list = (((((((&raw mut (*(src_lst)).ap_bssid)) as *mut qdf_mac_addr)).wrapping_offset((i) as isize))) as *mut qdf_mac_addr);
                status = mlme_cm_osif_pmksa_candidate_notify(vdev, dst_list, (1 as i32), ((0 as i32)) != 0);
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Number %d Notify failed for %pM\0".as_ptr()) as *const u8), ((b"cm_roam_pmkid_req_ind\0".as_ptr()) as *const u8), i, (((&raw mut (*(dst_list)).bytes)) as *mut u8));
                    break '__lbl_rel_ref;
                }
            }
        }
    } // label: rel_ref
    wlan_objmgr_vdev_release_ref(vdev, (((1 as i32)) as u32));
    return status;
    0 as u32
}

// source line 5578
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_cleanup_mlo_link(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut status: u32 = wlan_cm_disconnect(vdev, (((15 as i32)) as u32), (((65520 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr));
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Failed to post disconnect for link vdev\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 5596
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_is_rso_enabled(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8) -> bool {
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    let mut cur_state: u32 = mlme_get_roam_state(psoc, vdev_id);
    if ((((((((cur_state) == ((((2 as i32)) as u32)))) || (((cur_state) == ((((4 as i32)) as u32)))))) || (((cur_state) == ((((5 as i32)) as u32)))))) || (((cur_state) == ((((6 as i32)) as u32))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 5611
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_is_roaming_enabled(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8) -> bool {
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    if ((mlme_get_roam_state(psoc, vdev_id)) == ((0 as u32))) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 5622
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_set_sae_auth_ta(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut sae_auth_ta: qdf_mac_addr) -> u32 {
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if (!(!(pdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, vdev_id, (((77 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_set_sae_auth_ta\0".as_ptr()) as *const u8));
        wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
        return (((4 as i32)) as u32);
    }
    qdf_mem_copy((((((&raw mut (((*(mlme_priv)).mlme_roam).sae_auth_ta).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (sae_auth_ta).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    ((*(mlme_priv)).mlme_roam).sae_auth_pending = (((1 as i32)) as u8);
    wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
    return (0 as u32);
}

// source line 5652
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_get_sae_auth_ta(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut sae_auth_ta: *mut qdf_mac_addr) -> u32 {
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if (!(!(pdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, vdev_id, (((77 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev legacy private object is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_get_sae_auth_ta\0".as_ptr()) as *const u8));
        wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
        return (((4 as i32)) as u32);
    }
    if (((*(mlme_priv)).mlme_roam).sae_auth_pending) != 0 {
        qdf_mem_copy((((((&raw mut (*(sae_auth_ta)).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (((*(mlme_priv)).mlme_roam).sae_auth_ta).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        ((*(mlme_priv)).mlme_roam).sae_auth_pending = (0 as u8);
        wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
        return (0 as u32);
    }
    wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
    return (((6 as i32)) as u32);
}

// source line 5689
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_set_assoc_btm_cap(mut vdev: *mut wlan_objmgr_vdev, mut val: bool) {
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    if (!(!(vdev).is_null())) {
        return;
    }
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        return;
    }
    ((*(mlme_priv)).connect_info).assoc_btm_cap = val;
}

// source line 5703
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_get_assoc_btm_cap(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> bool {
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut assoc_btm_cap: bool = false;
    '__lbl_release_ref: {
        assoc_btm_cap = ((1 as i32)) != 0;
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((7 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_get_assoc_btm_cap\0".as_ptr()) as *const u8));
            return ((1 as i32)) != 0;
        }
        mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
        if (!(!(mlme_priv).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlme_priv is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_get_assoc_btm_cap\0".as_ptr()) as *const u8));
            break '__lbl_release_ref;
        }
        assoc_btm_cap = ((*(mlme_priv)).connect_info).assoc_btm_cap;
    } // label: release_ref
    wlan_objmgr_vdev_release_ref(vdev, (((7 as i32)) as u32));
    return assoc_btm_cap;
    false
}

// source line 5729
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_is_self_mld_roam_supported(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Invalid WMI handle\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return wmi_service_enabled(wmi_handle, (((290 as i32)) as u32));
}

// source line 5744
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_set_force_20mhz_in_24ghz(mut vdev: *mut wlan_objmgr_vdev, mut is_40mhz_cap: bool) {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut mlme_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    let mut dot11_mode: u16 = 0 as u16;
    let mut send_ie_to_fw: bool = ((0 as i32)) != 0;
    if (!(!(vdev).is_null())) {
        return;
    }
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        return;
    }
    mlme_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wlan_cm_set_force_20mhz_in_24ghz\0".as_ptr()) as *const u8), (((5760 as i32)) as u32));
    if (((!(!(mlme_obj).is_null()))) || ((!((((*(mlme_obj)).cfg).obss_ht40).is_override_ht20_40_24g)))) {
        return;
    }
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        return;
    }
    if ((((((*(mlme_priv)).connect_info).force_20mhz_in_24ghz) as i32)) != ((((!(is_40mhz_cap))) as i32))) {
        send_ie_to_fw = ((1 as i32)) != 0;
    }
    ((*(mlme_priv)).connect_info).force_20mhz_in_24ghz = (!(is_40mhz_cap));
    if (((((cm_is_vdev_connected(vdev)) as i32)) != 0) && ((((send_ie_to_fw) as i32)) != 0)) {
        dot11_mode = cm_csr_get_vdev_dot11_mode(wlan_vdev_get_id(vdev));
        cm_send_ies_for_roam_invoke(vdev, dot11_mode);
    }
}

// source line 5785
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_get_force_20mhz_in_24ghz(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut mlme_priv: *mut mlme_legacy_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_legacy_priv);
    if (!(!(vdev).is_null())) {
        return ((1 as i32)) != 0;
    }
    mlme_priv = wlan_vdev_mlme_get_ext_hdl(vdev);
    if (!(!(mlme_priv).is_null())) {
        return ((1 as i32)) != 0;
    }
    return ((*(mlme_priv)).connect_info).force_20mhz_in_24ghz;
}

// source line 5801
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_update_offload_ssid_from_candidate(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u8, mut ap_bssid: *mut qdf_mac_addr) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut first_node: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    let mut scan_filter: *mut scan_filter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_filter);
    let mut entry: *mut scan_cache_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_entry);
    let mut cache_bssid: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut status: u32 = 0 as u32;
    '__lbl_end: {
        list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
        first_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
        status = (0 as u32);
        psoc = wlan_pdev_get_psoc(pdev);
        if (!(!(psoc).is_null())) {
            return (((29 as i32)) as u32);
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((67 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            return (((29 as i32)) as u32);
        }
        wlan_cm_get_roam_offload_bssid(vdev, (((&raw mut (cache_bssid))) as *mut qdf_mac_addr));
        if (!((qdf_mem_cmp((((((&raw mut (cache_bssid).bytes)) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut (*(ap_bssid)).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0)) {
            break '__lbl_end;
        }
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Update the roam offload ssid from scan cache\0".as_ptr()) as *const u8));
        scan_filter = ((__qdf_mem_malloc((728u64), ((b"wlan_cm_update_offload_ssid_from_candidate\0".as_ptr()) as *const u8), (((5840 as i32)) as u32))) as *mut scan_filter);
        if (!(!(scan_filter).is_null())) {
            status = (((2 as i32)) as u32);
            break '__lbl_end;
        }
        (*(scan_filter)).num_of_bssid = (((1 as i32)) as u8);
        qdf_mem_copy((((((&raw mut ((*((((&raw mut (*(scan_filter)).bssid_list)) as *mut qdf_mac_addr)).wrapping_offset(((0 as i32)) as isize))).bytes)) as *mut u8)) as *mut core::ffi::c_void), ((ap_bssid) as *const core::ffi::c_void), (((6u64)) as u32));
        list = wlan_scan_get_result(pdev, scan_filter);
        __qdf_mem_free(((scan_filter) as *mut core::ffi::c_void));
        if (((!(!(list).is_null()))) || ((!((qdf_list_size(list)) != 0)))) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Scan result is empty, candidate entry not found\0".as_ptr()) as *const u8), ((b"wlan_cm_update_offload_ssid_from_candidate\0".as_ptr()) as *const u8));
            status = (((16 as i32)) as u32);
            break '__lbl_end;
        }
        qdf_list_peek_front(list, (((((&raw mut (first_node))) as *mut *mut scan_cache_node)) as *mut *mut list_head));
        if ((!(first_node).is_null()) && (!((*(first_node)).entry).is_null())) {
            entry = (*(first_node)).entry;
            wlan_cm_set_roam_offload_ssid(vdev, (((((((&raw mut ((*(entry)).ssid).ssid)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), ((*(entry)).ssid).length);
            wlan_cm_set_roam_offload_bssid(vdev, ap_bssid);
        }
    } // label: end
    if !(list).is_null() {
        wlan_scan_purge_results(list);
    }
    wlan_objmgr_vdev_release_ref(vdev, (((67 as i32)) as u32));
    return status;
    0 as u32
}

// source line 5877
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_add_frame_to_scan_db(mut psoc: *mut wlan_objmgr_psoc, mut frame: *mut roam_scan_candidate_frame) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut cm_ctx: *mut cnx_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnx_mgr);
    let mut ie_offset: u32 = 0 as u32;
    let mut ie_len: u32 = 0 as u32;
    let mut ie_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut extracted_ie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut primary_channel: u8 = 0 as u8;
    let mut band: u8 = 0 as u8;
    let mut op_freq: u32 = 0 as u32;
    let mut wh: *mut wlan_frame_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_frame_hdr);
    let mut bssid: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    '__lbl_err: {
        '__lbl_update_beacon: {
            ie_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            extracted_ie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (*(frame)).vdev_id, (((77 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_add_frame_to_scan_db\0".as_ptr()) as *const u8));
                return (((29 as i32)) as u32);
            }
            pdev = wlan_vdev_get_pdev(vdev);
            if (!(!(pdev).is_null())) {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev object is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_add_frame_to_scan_db\0".as_ptr()) as *const u8));
                break '__lbl_err;
            }
            cm_ctx = cm_get_cm_ctx_fl(vdev, ((b"wlan_cm_add_frame_to_scan_db\0".as_ptr()) as *const u8), (((5904 as i32)) as u32));
            if (!(!(cm_ctx).is_null())) {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cm ctx is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_add_frame_to_scan_db\0".as_ptr()) as *const u8));
                break '__lbl_err;
            }
            ie_offset = (((36 as u64)) as u32);
            if (((*(frame)).frame_length) <= (ie_offset)) {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid frame length\0".as_ptr()) as *const u8), ((b"wlan_cm_add_frame_to_scan_db\0".as_ptr()) as *const u8));
                break '__lbl_err;
            }
            ie_ptr = ((*(frame)).frame).wrapping_offset((ie_offset) as isize);
            ie_len = (((*(frame)).frame_length).wrapping_sub(ie_offset));
            extracted_ie = ((wlan_get_ie_ptr_from_eid((0 as u8), ((ie_ptr) as *const u8), ((ie_len) as i32))) as *mut u8);
            if ((((((((*(frame)).roam_offload_candidate_frm) as i32)) != 0) && (!(extracted_ie).is_null()))) && ((((((*(extracted_ie).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((0 as i32))))) {
                wh = (((*(frame)).frame) as *mut wlan_frame_hdr);
                qdf_mem_copy((((((((((&raw mut (bssid).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(wh)).i_addr2)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
                __qdf_trace_noop((((104 as i32)) as u32), ((b"SSID of the candidate is %.*s\0".as_ptr()) as *const u8), (((*(extracted_ie).wrapping_offset(((1 as i32)) as isize))) as i32), ((((extracted_ie).wrapping_offset(((2 as i32)) as isize))) as *mut u8));
                wlan_cm_set_roam_offload_ssid(vdev, ((((extracted_ie).wrapping_offset(((2 as i32)) as isize))) as *mut u8), (*(extracted_ie).wrapping_offset(((1 as i32)) as isize)));
                wlan_cm_set_roam_offload_bssid(vdev, (((&raw mut (bssid))) as *mut qdf_mac_addr));
            }
            extracted_ie = ((wlan_get_ext_ie_ptr_from_ext_id(((b"$\0".as_ptr()) as *const u8), (((1 as i32)) as u8), ((ie_ptr) as *const u8), ((ie_len) as u16))) as *mut u8);
            if ((((!(extracted_ie).is_null()) && ((!((qdf_mem_cmp(((((((extracted_ie).wrapping_offset(((2 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), ((b"$\0".as_ptr()) as *const core::ffi::c_void), (((1 as i32)) as u64))) != 0))))) && ((((((*(extracted_ie).wrapping_offset(((1 as i32)) as isize))) as i32)) <= ((16 as i32))))) {
                band = (((4 as u64)) as u8);
                primary_channel = util_scan_get_6g_oper_channel(extracted_ie);
                if (primary_channel) != 0 {
                    __qdf_trace_noop((((104 as i32)) as u32), ((b"Extracted primary channel from HE OP : %d\0".as_ptr()) as *const u8), ((primary_channel) as i32));
                    break '__lbl_update_beacon;
                }
            }
            extracted_ie = ((wlan_get_ie_ptr_from_eid((((61 as i32)) as u8), ((ie_ptr) as *const u8), ((ie_len) as i32))) as *mut u8);
            if ((((!(extracted_ie).is_null()) && ((((((*(extracted_ie).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((61 as i32)))))) && ((((((*(extracted_ie).wrapping_offset(((1 as i32)) as isize))) as u64)) == ((22u64))))) {
                band = (((3 as u64)) as u8);
                primary_channel = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(((extracted_ie) as *mut wlan_ie_htinfo))).hi_ie)) as *mut wlan_ie_htinfo_cmn)).hi_ctrlchannel)) as *const u8);
                if (primary_channel) != 0 {
                    __qdf_trace_noop((((104 as i32)) as u32), ((b"Extracted primary channel from HT INFO : %d\0".as_ptr()) as *const u8), ((primary_channel) as i32));
                    break '__lbl_update_beacon;
                }
            }
            extracted_ie = ((wlan_get_ie_ptr_from_eid((((3 as i32)) as u8), ((ie_ptr) as *const u8), ((ie_len) as i32))) as *mut u8);
            if ((((!(extracted_ie).is_null()) && ((((((*(extracted_ie).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((3 as i32)))))) && ((((((*(extracted_ie).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((1 as i32))))) {
                band = (((3 as u64)) as u8);
                primary_channel = (*((extracted_ie).wrapping_offset(((2 as i32)) as isize)));
                if (primary_channel) != 0 {
                    __qdf_trace_noop((((104 as i32)) as u32), ((b"Extracted primary channel from DS : %d\0".as_ptr()) as *const u8), ((primary_channel) as i32));
                    break '__lbl_update_beacon;
                }
            }
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Ignore beacon, Primary channel was not found in the candidate frame\0".as_ptr()) as *const u8), ((b"wlan_cm_add_frame_to_scan_db\0".as_ptr()) as *const u8));
            break '__lbl_err;
        } // label: update_beacon
        op_freq = wlan_reg_chan_band_to_freq(pdev, primary_channel, band);
        cm_inform_bcn_probe(cm_ctx, (*(frame)).frame, (*(frame)).frame_length, op_freq, (*(frame)).rssi, (*(cm_ctx)).active_cm_id);
        wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
        return (0 as u32);
    } // label: err
    wlan_objmgr_vdev_release_ref(vdev, (((77 as i32)) as u32));
    return (((16 as i32)) as u32);
    0 as u32
}

// source line 6009
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_is_sae_auth_addr_conversion_required(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    if (!(wlan_vdev_get_mlo_external_sae_auth_conversion(vdev))) {
        return ((0 as i32)) != 0;
    }
    if wlan_cm_is_vdev_roaming(vdev) {
        if (!(wlan_cm_roam_is_mlo_ap(vdev))) {
            return ((0 as i32)) != 0;
        }
    } else {
        if (!(wlan_vdev_mlme_is_mlo_vdev(vdev))) {
            return ((0 as i32)) != 0;
        }
    }
    return ((1 as i32)) != 0;
}

// source line 6033
unsafe extern "C" fn wlan_cm_reset_mlo_roam_peer_address(mut rso_config: *mut rso_config) {
    qdf_mem_zero((((((&raw mut ((*(rso_config)).sae_roam_auth).peer_mldaddr)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), (((6 as i32)) as u32));
    qdf_mem_zero((((((&raw mut ((*(rso_config)).sae_roam_auth).peer_linkaddr)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), (((6 as i32)) as u32));
}

// source line 6041
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_store_mlo_roam_peer_address(mut pdev: *mut wlan_objmgr_pdev, mut auth_event: *mut auth_offload_event) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut rso_config: *mut rso_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rso_config);
    let mut mld_addr: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut status: u32 = 0 as u32;
    '__lbl_rel_ref: {
        if (!(!(pdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_store_mlo_roam_peer_address\0".as_ptr()) as *const u8));
            return;
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, (*(auth_event)).vdev_id, (((7 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d not found\0".as_ptr()) as *const u8), ((b"wlan_cm_store_mlo_roam_peer_address\0".as_ptr()) as *const u8), (((*(auth_event)).vdev_id) as i32));
            return;
        }
        if (!(wlan_vdev_get_mlo_external_sae_auth_conversion(vdev))) {
            break '__lbl_rel_ref;
        }
        if (!(wlan_cm_is_vdev_active(vdev))) {
            break '__lbl_rel_ref;
        }
        rso_config = wlan_cm_get_rso_config_fl(vdev, ((b"wlan_cm_store_mlo_roam_peer_address\0".as_ptr()) as *const u8), (((6067 as i32)) as u32));
        if (!(!(rso_config).is_null())) {
            break '__lbl_rel_ref;
        }
        wlan_cm_reset_mlo_roam_peer_address(rso_config);
        if qdf_is_macaddr_zero((((((&raw mut (*(auth_event)).ta)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
            ((*(rso_config)).sae_roam_auth).is_mlo_ap = ((0 as i32)) != 0;
            break '__lbl_rel_ref;
        }
        status = scm_get_mld_addr_by_link_addr(pdev, (((&raw mut (*(auth_event)).ap_bssid)) as *mut qdf_mac_addr), (((&raw mut (mld_addr))) as *mut qdf_mac_addr));
        if (((0 as u32)) != (status)) {
            break '__lbl_rel_ref;
        }
        ((*(rso_config)).sae_roam_auth).is_mlo_ap = ((1 as i32)) != 0;
        qdf_mem_copy((((((&raw mut (((*(rso_config)).sae_roam_auth).peer_mldaddr).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (mld_addr).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        qdf_mem_copy((((((&raw mut (((*(rso_config)).sae_roam_auth).peer_linkaddr).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(auth_event)).ap_bssid)) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        __qdf_trace_noop((((104 as i32)) as u32), ((b"mld addr %pMlink addr %pM\0".as_ptr()) as *const u8), (((&raw mut (((*(rso_config)).sae_roam_auth).peer_mldaddr).bytes)) as *mut u8), (((&raw mut (((*(rso_config)).sae_roam_auth).peer_linkaddr).bytes)) as *mut u8));
    } // label: rel_ref
    wlan_objmgr_vdev_release_ref(vdev, (((7 as i32)) as u32));
}

// source line 6101
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_roaming_get_peer_mld_addr(mut vdev: *mut wlan_objmgr_vdev) -> *mut qdf_mac_addr {
    let mut rso_config: *mut rso_config = wlan_cm_get_rso_config_fl(vdev, ((b"wlan_cm_roaming_get_peer_mld_addr\0".as_ptr()) as *const u8), (((6105 as i32)) as u32));
    if (!(!(rso_config).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    }
    if qdf_is_macaddr_zero((((((&raw mut ((*(rso_config)).sae_roam_auth).peer_mldaddr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    }
    return (((&raw mut ((*(rso_config)).sae_roam_auth).peer_mldaddr)) as *mut qdf_mac_addr);
}

// source line 6116
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_roaming_get_peer_link_addr(mut vdev: *mut wlan_objmgr_vdev) -> *mut qdf_mac_addr {
    let mut rso_config: *mut rso_config = wlan_cm_get_rso_config_fl(vdev, ((b"wlan_cm_roaming_get_peer_link_addr\0".as_ptr()) as *const u8), (((6120 as i32)) as u32));
    if (!(!(rso_config).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    }
    if qdf_is_macaddr_zero((((((&raw mut ((*(rso_config)).sae_roam_auth).peer_linkaddr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    }
    return (((&raw mut ((*(rso_config)).sae_roam_auth).peer_linkaddr)) as *mut qdf_mac_addr);
}

// source line 6130
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_roam_is_mlo_ap(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut rso_config: *mut rso_config = wlan_cm_get_rso_config_fl(vdev, ((b"wlan_cm_roam_is_mlo_ap\0".as_ptr()) as *const u8), (((6134 as i32)) as u32));
    if (!(!(rso_config).is_null())) {
        return ((0 as i32)) != 0;
    }
    return ((*(rso_config)).sae_roam_auth).is_mlo_ap;
}

// source line 6142
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_roam_candidate_event_handler(mut psoc: *mut wlan_objmgr_psoc, mut candidate: *mut roam_scan_candidate_frame) -> u32 {
    return mlo_add_all_link_probe_rsp_to_scan_db(psoc, candidate);
}

// source line 6149
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_add_all_link_probe_rsp_to_scan_db(mut psoc: *mut wlan_objmgr_psoc, mut candidate: *mut roam_scan_candidate_frame) -> u32 {
    return mlo_add_all_link_probe_rsp_to_scan_db(psoc, candidate);
}

// source line 6173
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_link_switch_notif_cb(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut wlan_mlo_link_switch_req, mut notify_reason: u32) -> u32 {
    let mut status: u32 = (0 as u32);
    if ((notify_reason) != ((0 as u32))) {
        return status;
    }
    if (!(wlan_vdev_mlme_is_mlo_vdev(vdev))) {
        return status;
    }
    if wlan_vdev_mlme_is_mlo_link_vdev(vdev) {
        return status;
    }
    status = cm_roam_state_change(wlan_vdev_get_pdev(vdev), wlan_vdev_get_id(vdev), (((3 as i32)) as u32), (((4 as i32)) as u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut bool), ((0 as i32)) != 0);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev:%d switch to RSO Stop failed\0".as_ptr()) as *const u8), ((b"wlan_cm_link_switch_notif_cb\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
    }
    return status;
}

// source line 6201
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_roam_get_roam_score_algo(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut mlme_psoc_obj: *mut psoc_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_mlme_obj);
    let mut score_config: *mut scoring_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scoring_cfg);
    mlme_psoc_obj = wlan_psoc_mlme_get_cmpt_obj(psoc);
    if (!(!(mlme_psoc_obj).is_null())) {
        return (0 as u32);
    }
    score_config = (((&raw mut ((*(mlme_psoc_obj)).psoc_cfg).score_config)) as *mut scoring_cfg);
    return ((scoring_cfg::__bf_get_vendor_roam_score_algorithm(((score_config) as *const scoring_cfg))) as u32);
}

