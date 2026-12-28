// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_nan
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_nan.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 52
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_nan_is_supported(mut hdd_ctx: *mut hdd_context) -> bool {
    return (((((cfg_nan_get_enable((*(hdd_ctx)).psoc)) as i32)) != 0) && ((((sme_is_feature_supported_by_fw((((11 as i32)) as u32))) as i32)) != 0));
}

// source line 70
unsafe extern "C" fn __wlan_hdd_cfg80211_nan_ext_request(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut ret_val: i32 = 0 as i32;
    let mut hdd_ctx: *mut hdd_context = ((wiphy_priv(wiphy)) as *mut hdd_context);
    let mut dev: *mut net_device = (*(wdev)).netdev;
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    let mut out_reason: u32 = (0 as u32);
    let mut conc_vdev_id: u8 = 0 as u8;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*((*(wdev)).netdev)).name)) as *mut u8));
    ret_val = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_nan_ext_request\0".as_ptr()) as *const u8));
    if (ret_val) != 0 {
        return ret_val;
    }
    if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_nan_ext_request\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((1 as i32)).wrapping_neg();
    }
    if (!(wlan_hdd_nan_is_supported(hdd_ctx))) {
        __qdf_trace_noop_ret((((51 as i32)) as u32), ((b"NAN is not supported\0".as_ptr()) as *const u8));
        return ((1 as i32)).wrapping_neg();
    }
    if hdd_is_connection_in_progress((((&raw mut (conc_vdev_id))) as *mut u8), (((&raw mut (out_reason))) as *mut u32)) {
        if ((out_reason) != ((((3 as i32)) as u32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAN command refused, reason %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_nan_ext_request\0".as_ptr()) as *const u8), out_reason);
            return ((11 as i32)).wrapping_neg();
        }
    }
    return os_if_process_nan_req((*(hdd_ctx)).pdev, (*((*(adapter)).deflink)).vdev_id, data, data_len);
}

// source line 109
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_nan_ext_request(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut errno: i32 = __osif_psoc_sync_op_start(wiphy_dev(wiphy), (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"wlan_hdd_cfg80211_nan_ext_request\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_nan_ext_request(wiphy, wdev, data, data_len);
    __osif_psoc_sync_op_stop(psoc_sync, ((b"wlan_hdd_cfg80211_nan_ext_request\0".as_ptr()) as *const u8));
    return errno;
}

// source line 130
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_nan_concurrency_update() {
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_nan_concurrency_update\0".as_ptr()) as *const u8))) as *mut hdd_context);
    let mut ret: i32 = 0 as i32;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    ret = __wlan_hdd_validate_context(hdd_ctx, ((b"hdd_nan_concurrency_update\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return;
    }
    wlan_twt_concurrency_update(hdd_ctx);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 146
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_nan_sr_concurrency_update(mut nan_evt: *mut nan_event_params) {
    let mut sta_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut conc_vdev_id: u32 = 0 as u32;
    let mut sr_ctrl: u8 = 0 as u8;
    let mut is_sr_enabled: bool = false;
    let mut sta_vdev_id: u32 = 0 as u32;
    let mut sta_cnt: u8 = 0 as u8;
    let mut i: u8 = 0 as u8;
    let mut conn_count: u32 = 0 as u32;
    let mut non_srg_max_pd_offset: u8 = 0 as u8;
    let mut vdev_id_list: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut psoc_obj: *mut nan_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nan_psoc_priv_obj);
    let mut info: [connection_info; 4] = core::mem::zeroed::<[connection_info; 4]>();
    let mut mac_id: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    '__lbl_exit: {
        sta_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
        conc_vdev_id = (((255 as i32)) as u32);
        is_sr_enabled = ((0 as i32)) != 0;
        sta_vdev_id = (((255 as i32)) as u32);
        non_srg_max_pd_offset = (0 as u8);
        vdev_id_list = { let mut __init: [u8; 4] = core::mem::zeroed();
__init[0] = (((255 as i32)) as u8);
__init };
        psoc_obj = nan_get_psoc_priv_obj((*(nan_evt)).psoc);
        info = { let mut __init: [connection_info; 4] = core::mem::zeroed();
__init };
        if (!(!(psoc_obj).is_null())) {
            qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nan psoc priv object is NULL\0".as_ptr()) as *const u8), ((b"hdd_nan_sr_concurrency_update\0".as_ptr()) as *const u8));
            return;
        }
        conn_count = policy_mgr_get_connection_info((*(nan_evt)).psoc, (((&raw mut (info))) as *mut connection_info));
        if (!((conn_count) != 0)) {
            return;
        }
        sta_cnt = ((policy_mgr_get_mode_specific_conn_info((*(nan_evt)).psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32), (((&raw mut (vdev_id_list))) as *mut u8), (0 as u32))) as u8);
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < (((sta_cnt) as i32)))) { break '__kf_loop_1; }
                if (((((*((((&raw mut (vdev_id_list))) as *mut u8)).wrapping_offset((i) as isize))) as i32)) != ((255 as i32))) {
                    sta_vdev = wlan_objmgr_get_vdev_by_id_from_psoc((*(nan_evt)).psoc, (*((((&raw mut (vdev_id_list))) as *mut u8)).wrapping_offset((i) as isize)), (((6 as i32)) as u32));
                    if (!(!(sta_vdev).is_null())) {
                        qdf_trace_msg((((83 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sta vdev invalid for vdev id %d\0".as_ptr()) as *const u8), ((b"hdd_nan_sr_concurrency_update\0".as_ptr()) as *const u8), (((*((((&raw mut (vdev_id_list))) as *mut u8)).wrapping_offset((i) as isize))) as i32));
                        continue '__kf_loop_1;
                    }
                    ucfg_spatial_reuse_get_sr_config(sta_vdev, (((&raw mut (sr_ctrl))) as *mut u8), (((&raw mut (non_srg_max_pd_offset))) as *mut u8), (((&raw mut (is_sr_enabled))) as *mut bool));
                    if is_sr_enabled {
                        sta_vdev_id = (((*((((&raw mut (vdev_id_list))) as *mut u8)).wrapping_offset((i) as isize))) as u32);
                        break '__kf_loop_1;
                    }
                    wlan_objmgr_vdev_release_ref(sta_vdev, (((6 as i32)) as u32));
                }
            }
        }
        if (((((((((sta_cnt) as i32)) != 0) && (!(sta_vdev).is_null()))) && ((((!((((((sr_ctrl) as i32)) & ((2 as i32)))) != 0))) || ((((((sr_ctrl) as i32)) & ((8 as i32)))) != 0))))) && ((((is_sr_enabled) as i32)) != 0)) {
            if (((*(nan_evt)).evt_type) == ((((1 as i32)) as u32))) {
                wlan_vdev_mlme_set_sr_disable_due_conc(sta_vdev, ((1 as i32)) != 0);
                wlan_spatial_reuse_osif_event(sta_vdev, (0 as u32), (((1 as i32)) as u32));
            }
            if (((((*(nan_evt)).evt_type) == ((((2 as i32)) as u32)))) || ((((*(nan_evt)).evt_type) == ((((5 as i32)) as u32))))) {
                if ((conn_count) > ((((2 as i32)) as u32))) {
                    status = policy_mgr_get_mac_id_by_session_id((*(nan_evt)).psoc, ((sta_vdev_id) as u8), (((&raw mut (mac_id))) as *mut u8));
                    if (((0 as u32)) != (status)) {
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get mac id failed\0".as_ptr()) as *const u8), ((b"hdd_nan_sr_concurrency_update\0".as_ptr()) as *const u8));
                        break '__lbl_exit;
                    }
                    conc_vdev_id = policy_mgr_get_conc_vdev_on_same_mac((*(nan_evt)).psoc, sta_vdev_id, mac_id);
                    if ((((conc_vdev_id) != ((((255 as i32)) as u32)))) && ((!(policy_mgr_sr_same_mac_conc_enabled((*(nan_evt)).psoc))))) {
                        __qdf_trace_noop((((51 as i32)) as u32), ((b"don't enable SR in SCC/MCC\0".as_ptr()) as *const u8));
                        break '__lbl_exit;
                    }
                }
                wlan_vdev_mlme_set_sr_disable_due_conc(sta_vdev, ((0 as i32)) != 0);
                wlan_spatial_reuse_osif_event(sta_vdev, (((1 as i32)) as u32), (((1 as i32)) as u32));
            }
        }
    } // label: exit
    if ((!(sta_vdev).is_null()) && ((((is_sr_enabled) as i32)) != 0)) {
        wlan_objmgr_vdev_release_ref(sta_vdev, (((6 as i32)) as u32));
    }
}

