// ===========================================================================
// LAYER 1: Module Core Logic — osif_cm_util
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/mlme/src/osif_cm_util.c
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
    pub static mut osif_cm_legacy_ops: *mut osif_cm_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_cm_ops);
    pub static mut cm_ops: mlme_cm_ops = unsafe { { let mut __init: mlme_cm_ops = core::mem::zeroed();
__init.mlme_cm_connect_active_notify_cb = Some(osif_cm_connect_active_notify);
__init.mlme_cm_connect_complete_cb = Some(osif_cm_connect_complete_cb);
__init.mlme_cm_failed_candidate_cb = Some(osif_cm_failed_candidate_cb);
__init.mlme_cm_update_id_and_src_cb = Some(osif_cm_update_id_and_src_cb);
__init.mlme_cm_disconnect_complete_cb = Some(osif_cm_disconnect_complete_cb);
__init.mlme_cm_disconnect_start_cb = Some(osif_cm_disconnect_start_cb);
__init.mlme_cm_roam_sync_cb = Some(osif_cm_roam_sync_cb);
__init.mlme_cm_pmksa_candidate_notify_cb = Some(osif_pmksa_candidate_notify_cb);
__init.mlme_cm_send_keys_cb = Some(osif_cm_send_keys_cb);
__init.mlme_cm_link_reconfig_notify_cb = Some(osif_link_reconfig_notify_cb);
__init.mlme_cm_roam_start_cb = Some(osif_cm_roam_start_cb);
__init.mlme_cm_roam_abort_cb = Some(osif_cm_roam_abort_cb);
__init.mlme_cm_roam_cmpl_cb = Some(osif_cm_roam_cmpl_cb);
__init.mlme_cm_roam_get_scan_ie_cb = Some(osif_cm_get_scan_ie_info_cb);
__init.mlme_cm_roam_rt_stats_cb = Some(osif_cm_roam_rt_stats_evt_cb);
__init.mlme_cm_get_vendor_handoff_params_cb = Some(osif_cm_vendor_handoff_params_cb);
__init } };
}
use __globals::osif_cm_legacy_ops;
use __globals::cm_ops;

// source line 33
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_cm_mac_to_qca_connect_fail_reason(mut internal_reason: u32) -> u32 {
    let mut reason: u32 = (0 as u32);
    if ((internal_reason) < ((((65528 as i32)) as u32))) {
        return reason;
    }
    match ((internal_reason) as i128) {
        65528 => '__kf_sw_1: {
            reason = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        65529 => '__kf_sw_1: {
            reason = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        65530 => '__kf_sw_1: {
            reason = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        65531 => '__kf_sw_1: {
            reason = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
        65532 => '__kf_sw_1: {
            reason = (((5 as i32)) as u32);
            break '__kf_sw_1;
        },
        65533 => '__kf_sw_1: {
            reason = (((6 as i32)) as u32);
            break '__kf_sw_1;
        },
        65534 => '__kf_sw_1: {
            reason = (((7 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __qdf_trace_noop((((72 as i32)) as u32), ((b"QCA code not present for internal status code %d\0".as_ptr()) as *const u8), internal_reason);
        },
    }
    return reason;
}

// source line 71
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_cm_qca_reason_to_str(mut reason: u32) -> *const u8 {
    match ((reason) as i128) {
        1 => '__kf_sw_1: {
            return ((b"QCA_DISCONNECT_REASON_INTERNAL_ROAM_FAILURE\0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"QCA_DISCONNECT_REASON_EXTERNAL_ROAM_FAILURE\0".as_ptr()) as *const u8);
        },
        3 => '__kf_sw_1: {
            return ((b"QCA_DISCONNECT_REASON_GATEWAY_REACHABILITY_FAILURE\0".as_ptr()) as *const u8);
        },
        4 => '__kf_sw_1: {
            return ((b"QCA_DISCONNECT_REASON_UNSUPPORTED_CHANNEL_CSA\0".as_ptr()) as *const u8);
        },
        5 => '__kf_sw_1: {
            return ((b"QCA_DISCONNECT_REASON_OPER_CHANNEL_DISABLED_INDOOR\0".as_ptr()) as *const u8);
        },
        6 => '__kf_sw_1: {
            return ((b"QCA_DISCONNECT_REASON_OPER_CHANNEL_USER_DISABLED\0".as_ptr()) as *const u8);
        },
        7 => '__kf_sw_1: {
            return ((b"QCA_DISCONNECT_REASON_DEVICE_RECOVERY\0".as_ptr()) as *const u8);
        },
        8 => '__kf_sw_1: {
            return ((b"QCA_DISCONNECT_REASON_KEY_TIMEOUT\0".as_ptr()) as *const u8);
        },
        9 => '__kf_sw_1: {
            return ((b"QCA_DISCONNECT_REASON_OPER_CHANNEL_BAND_CHANGE\0".as_ptr()) as *const u8);
        },
        10 => '__kf_sw_1: {
            return ((b"QCA_DISCONNECT_REASON_IFACE_DOWN\0".as_ptr()) as *const u8);
        },
        11 => '__kf_sw_1: {
            return ((b"QCA_DISCONNECT_REASON_PEER_XRETRY_FAIL\0".as_ptr()) as *const u8);
        },
        12 => '__kf_sw_1: {
            return ((b"QCA_DISCONNECT_REASON_PEER_INACTIVITY\0".as_ptr()) as *const u8);
        },
        13 => '__kf_sw_1: {
            return ((b"QCA_DISCONNECT_REASON_SA_QUERY_TIMEOUT\0".as_ptr()) as *const u8);
        },
        14 => '__kf_sw_1: {
            return ((b"QCA_DISCONNECT_REASON_BEACON_MISS_FAILURE\0".as_ptr()) as *const u8);
        },
        15 => '__kf_sw_1: {
            return ((b"QCA_DISCONNECT_REASON_CHANNEL_SWITCH_FAILURE\0".as_ptr()) as *const u8);
        },
        16 => '__kf_sw_1: {
            return ((b"QCA_DISCONNECT_REASON_USER_TRIGGERED\0".as_ptr()) as *const u8);
        },
        0 => '__kf_sw_1: {
            return ((b"\0".as_ptr()) as *const u8);
        },
        _ => '__kf_sw_1: {
            return ((b"Unknown\0".as_ptr()) as *const u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 98
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_cm_mac_to_qca_reason(mut internal_reason: u32) -> u32 {
    let mut reason: u32 = (0 as u32);
    if ((internal_reason) < ((((65515 as i32)) as u32))) {
        return reason;
    }
    match ((internal_reason) as i128) {
        65519 | 65520 => '__kf_sw_1: {
            reason = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        65534 => '__kf_sw_1: {
            reason = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        65521 => '__kf_sw_1: {
            reason = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        65522 => '__kf_sw_1: {
            reason = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
        65523 => '__kf_sw_1: {
            reason = (((5 as i32)) as u32);
            break '__kf_sw_1;
        },
        65524 => '__kf_sw_1: {
            reason = (((6 as i32)) as u32);
            break '__kf_sw_1;
        },
        65525 => '__kf_sw_1: {
            reason = (((7 as i32)) as u32);
            break '__kf_sw_1;
        },
        65526 => '__kf_sw_1: {
            reason = (((8 as i32)) as u32);
            break '__kf_sw_1;
        },
        65527 => '__kf_sw_1: {
            reason = (((9 as i32)) as u32);
            break '__kf_sw_1;
        },
        65528 => '__kf_sw_1: {
            reason = (((10 as i32)) as u32);
            break '__kf_sw_1;
        },
        65529 => '__kf_sw_1: {
            reason = (((11 as i32)) as u32);
            break '__kf_sw_1;
        },
        65530 => '__kf_sw_1: {
            reason = (((12 as i32)) as u32);
            break '__kf_sw_1;
        },
        65531 => '__kf_sw_1: {
            reason = (((13 as i32)) as u32);
            break '__kf_sw_1;
        },
        65532 => '__kf_sw_1: {
            reason = (((15 as i32)) as u32);
            break '__kf_sw_1;
        },
        65533 => '__kf_sw_1: {
            reason = (((14 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __qdf_trace_noop((((72 as i32)) as u32), ((b"No QCA reason code for mac reason: %u\0".as_ptr()) as *const u8), internal_reason);
        },
    }
    return reason;
}

// source line 167
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_cm_reset_id_and_src_no_lock(mut osif_priv: *mut vdev_osif_priv) {
    ((*(osif_priv)).cm_info).last_id = (4294967295 as u32);
    ((*(osif_priv)).cm_info).last_source = (((20 as i32)) as u32);
}

// source line 173
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_cm_reset_id_and_src(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut osif_priv: *mut vdev_osif_priv = wlan_vdev_get_ospriv(vdev);
    if (!(!(osif_priv).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev osif priv\0".as_ptr()) as *const u8), ((b"osif_cm_reset_id_and_src\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    qdf_spinlock_acquire((((&raw mut ((*(osif_priv)).cm_info).cmd_id_lock)) as *mut qdf_spinlock));
    osif_cm_reset_id_and_src_no_lock(osif_priv);
    qdf_spinlock_release((((&raw mut ((*(osif_priv)).cm_info).cmd_id_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 196
unsafe extern "C" fn osif_cm_connect_complete_cb(mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut wlan_cm_connect_resp) -> u32 {
    return osif_connect_handler(vdev, rsp);
}

// source line 210
unsafe extern "C" fn osif_cm_failed_candidate_cb(mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut wlan_cm_connect_resp) -> u32 {
    return osif_failed_candidate_handler(vdev, rsp);
}

// source line 227
unsafe extern "C" fn osif_cm_update_id_and_src_cb(mut vdev: *mut wlan_objmgr_vdev, mut source: u32, mut cm_id: u32) -> u32 {
    let mut osif_priv: *mut vdev_osif_priv = wlan_vdev_get_ospriv(vdev);
    if (!(!(osif_priv).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev osif priv\0".as_ptr()) as *const u8), ((b"osif_cm_update_id_and_src_cb\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    qdf_spinlock_acquire((((&raw mut ((*(osif_priv)).cm_info).cmd_id_lock)) as *mut qdf_spinlock));
    ((*(osif_priv)).cm_info).last_id = cm_id;
    ((*(osif_priv)).cm_info).last_source = source;
    qdf_spinlock_release((((&raw mut ((*(osif_priv)).cm_info).cmd_id_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 255
unsafe extern "C" fn osif_cm_disconnect_complete_cb(mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut wlan_cm_discon_rsp) -> u32 {
    return osif_disconnect_handler(vdev, rsp);
}

// source line 262
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_cm_unlink_bss(mut vdev: *mut wlan_objmgr_vdev, mut bssid: *mut qdf_mac_addr) {
    let mut filter: *mut scan_filter = ((__qdf_mem_malloc((728u64), ((b"osif_cm_unlink_bss\0".as_ptr()) as *const u8), (((267 as i32)) as u32))) as *mut scan_filter);
    if (!(!(filter).is_null())) {
        return;
    }
    (*(filter)).num_of_bssid = (((1 as i32)) as u8);
    qdf_copy_macaddr((((((((&raw mut (*(filter)).bssid_list)) as *mut qdf_mac_addr)).wrapping_offset(((0 as i32)) as isize))) as *mut qdf_mac_addr), ((bssid) as *const qdf_mac_addr));
    ucfg_scan_flush_results(wlan_vdev_get_pdev(vdev), filter);
    __qdf_mem_free(((filter) as *mut core::ffi::c_void));
}

// source line 278
unsafe extern "C" fn osif_cm_disable_netif_queue(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    return osif_cm_netif_queue_ind(vdev, (((4 as i32)) as u32), (((1 as i32)) as u32));
}

// source line 295
unsafe extern "C" fn osif_cm_roam_sync_cb(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    osif_cm_napi_serialize(((1 as i32)) != 0);
    return osif_cm_netif_queue_ind(vdev, (((1 as i32)) as u32), (((1 as i32)) as u32));
}

// source line 313
unsafe extern "C" fn osif_pmksa_candidate_notify_cb(mut vdev: *mut wlan_objmgr_vdev, mut bssid: *mut qdf_mac_addr, mut index: i32, mut preauth: bool) -> u32 {
    return osif_pmksa_candidate_notify(vdev, bssid, index, preauth);
}

// source line 333
unsafe extern "C" fn osif_cm_send_keys_cb(mut vdev: *mut wlan_objmgr_vdev, mut key_index: u8, mut pairwise: bool, mut cipher_type: u32) -> u32 {
    return osif_cm_send_vdev_keys(vdev, key_index, pairwise, cipher_type);
}

// source line 357
unsafe extern "C" fn osif_link_reconfig_notify_cb(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut osif_priv: *mut vdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_osif_priv);
    let mut assoc_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut wdev: *mut wireless_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wireless_dev);
    let mut link_id: u8 = 0 as u8;
    let mut link_mask: u16 = 0 as u16;
    let mut pdev_osif_priv: *mut pdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_osif_priv);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut data_len: u32 = 0 as u32;
    let mut vendor_event: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut ap_mld_mac: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut status: u32 = 0 as u32;
    assoc_vdev = ucfg_mlo_get_assoc_link_vdev(vdev);
    if (!(!(assoc_vdev).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get assoc vdev\0".as_ptr()) as *const u8), ((b"osif_link_reconfig_notify_cb\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    osif_priv = wlan_vdev_get_ospriv(assoc_vdev);
    if (!(!(osif_priv).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev osif priv\0".as_ptr()) as *const u8), ((b"osif_link_reconfig_notify_cb\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wdev = (*(osif_priv)).wdev;
    if (!(!(wdev).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wdev is null\0".as_ptr()) as *const u8), ((b"osif_link_reconfig_notify_cb\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    pdev = wlan_vdev_get_pdev(assoc_vdev);
    if (!(!(pdev).is_null())) {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"null pdev\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    pdev_osif_priv = wlan_pdev_get_ospriv(pdev);
    if (((!(!(pdev_osif_priv).is_null()))) || ((!(!((*(pdev_osif_priv)).wiphy).is_null())))) {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"null wiphy\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    link_id = wlan_vdev_get_link_id(vdev);
    link_mask = (((((1 as i32)) << ((((link_id) as i32)) as u32))) as u16);
    __qdf_trace_noop((((72 as i32)) as u32), ((b"link reconfig on vdev %d with link id %d mask 0x%x\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), ((link_id) as i32), ((link_mask) as i32));
    status = wlan_vdev_get_bss_peer_mld_mac(vdev, (((&raw mut (ap_mld_mac))) as *mut qdf_mac_addr));
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"get peer mld failed, vdev %d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        return status;
    }
    __qdf_trace_noop((((72 as i32)) as u32), ((b"ap mld addr: %pM\0".as_ptr()) as *const u8), (((&raw mut (ap_mld_mac).bytes)) as *mut u8));
    data_len = ((((((nla_total_size((6 as i32))).wrapping_add(nla_total_size((((2u64)) as i32))))).wrapping_add((((16 as u64)) as i32)))) as u32);
    vendor_event = cfg80211_vendor_event_alloc((*(pdev_osif_priv)).wiphy, wdev, ((data_len) as i32), (63 as i32), (3264 as u32));
    if (!(!(vendor_event).is_null())) {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"wlan_cfg80211_vendor_event_alloc failed\0".as_ptr()) as *const u8));
        return (((2 as i32)) as u32);
    }
    if (((nla_put(vendor_event, (1 as i32), (6 as i32), (((((((((&raw mut (ap_mld_mac).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void))) != 0) || ((nla_put_u16(vendor_event, (2 as i32), link_mask)) != 0)) {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"QCA_WLAN_VENDOR_ATTR put fail\0".as_ptr()) as *const u8));
        kfree_skb(vendor_event);
        return (((4 as i32)) as u32);
    }
    cfg80211_vendor_event(vendor_event, (3264 as u32));
    return (0 as u32);
}

// source line 460
unsafe extern "C" fn osif_cm_disconnect_start_cb(mut vdev: *mut wlan_objmgr_vdev, mut source: u32) -> u32 {
    if ((((source) == ((((17 as i32)) as u32)))) || (((source) == ((((15 as i32)) as u32))))) {
        return (0 as u32);
    }
    return osif_cm_disable_netif_queue(vdev);
}

// source line 483
unsafe extern "C" fn osif_cm_roam_start_cb(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    osif_cm_perfd_set_cpufreq(((1 as i32)) != 0);
    return osif_cm_netif_queue_ind(vdev, (((1 as i32)) as u32), (((1 as i32)) as u32));
}

// source line 501
unsafe extern "C" fn osif_cm_roam_abort_cb(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    osif_cm_perfd_set_cpufreq(((0 as i32)) != 0);
    osif_cm_napi_serialize(((0 as i32)) != 0);
    return osif_cm_netif_queue_ind(vdev, (((3 as i32)) as u32), (((1 as i32)) as u32));
}

// source line 521
unsafe extern "C" fn osif_cm_roam_cmpl_cb(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    osif_cm_perfd_set_cpufreq(((0 as i32)) != 0);
    return osif_cm_napi_serialize(((0 as i32)) != 0);
}

// source line 538
unsafe extern "C" fn osif_cm_get_scan_ie_params(mut vdev: *mut wlan_objmgr_vdev, mut scan_ie: *mut element_info, mut dot11mode_filter: *mut u32) -> u32 {
    let mut cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut element_info, *mut u32) -> u32> = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut element_info, *mut u32) -> u32>::None);
    if !(osif_cm_legacy_ops).is_null() {
        cb = (*(osif_cm_legacy_ops)).get_scan_ie_params_cb;
    }
    if (cb).is_some() {
        return ((cb).unwrap_unchecked())(vdev, scan_ie, dot11mode_filter);
    }
    return (((16 as i32)) as u32);
}

// source line 564
unsafe extern "C" fn osif_cm_get_scan_ie_info_cb(mut vdev: *mut wlan_objmgr_vdev, mut scan_ie: *mut element_info, mut dot11mode_filter: *mut u32) -> u32 {
    return osif_cm_get_scan_ie_params(vdev, scan_ie, dot11mode_filter);
}

// source line 583
unsafe extern "C" fn osif_cm_roam_rt_stats_evt_cb(mut roam_stats: *mut roam_stats_event, mut idx: u8) {
    if ((!(osif_cm_legacy_ops).is_null()) && (((*(osif_cm_legacy_ops)).roam_rt_stats_event_cb).is_some())) {
        (((*(osif_cm_legacy_ops)).roam_rt_stats_event_cb).unwrap_unchecked())(roam_stats, idx);
    }
}

// source line 707
unsafe extern "C" fn osif_cm_get_global_ops() -> *mut mlme_cm_ops {
    return (((&raw mut (cm_ops))) as *mut mlme_cm_ops);
}

// source line 712
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_cm_register_cb() -> u32 {
    mlme_set_osif_cm_cb(Some(osif_cm_get_global_ops));
    return (0 as u32);
}

// source line 719
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_cm_osif_priv_init(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut osif_priv: *mut vdev_osif_priv = wlan_vdev_get_ospriv(vdev);
    let mut mode: u32 = wlan_vdev_mlme_get_opmode(vdev);
    if ((((mode) != ((0 as u32)))) && (((mode) != ((((2 as i32)) as u32))))) {
        return (0 as u32);
    }
    if (!(!(osif_priv).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev osif priv\0".as_ptr()) as *const u8), ((b"osif_cm_osif_priv_init\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    qdf_spinlock_create((((&raw mut ((*(osif_priv)).cm_info).cmd_id_lock)) as *mut qdf_spinlock), ((b"osif_cm_osif_priv_init\0".as_ptr()) as *const u8), (732 as i32));
    return (0 as u32);
}

// source line 737
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_cm_osif_priv_deinit(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut osif_priv: *mut vdev_osif_priv = wlan_vdev_get_ospriv(vdev);
    let mut mode: u32 = wlan_vdev_mlme_get_opmode(vdev);
    if ((((mode) != ((0 as u32)))) && (((mode) != ((((2 as i32)) as u32))))) {
        return (0 as u32);
    }
    if (!(!(osif_priv).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev osif priv\0".as_ptr()) as *const u8), ((b"osif_cm_osif_priv_deinit\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    qdf_spinlock_destroy((((&raw mut ((*(osif_priv)).cm_info).cmd_id_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 755
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_cm_connect_active_notify(mut vdev_id: u8) {
    if ((!(osif_cm_legacy_ops).is_null()) && (((*(osif_cm_legacy_ops)).connect_active_notify_cb).is_some())) {
        (((*(osif_cm_legacy_ops)).connect_active_notify_cb).unwrap_unchecked())(vdev_id);
    }
}

// source line 762
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_cm_connect_comp_ind(mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut wlan_cm_connect_resp, mut r#type: u32) -> u32 {
    let mut cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut wlan_cm_connect_resp, u32) -> u32> = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut wlan_cm_connect_resp, u32) -> u32>::None);
    let mut ret: u32 = (0 as u32);
    if !(osif_cm_legacy_ops).is_null() {
        cb = (*(osif_cm_legacy_ops)).connect_complete_cb;
    }
    if (cb).is_some() {
        ret = ((cb).unwrap_unchecked())(vdev, rsp, r#type);
    }
    return ret;
}

// source line 793
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_cm_vendor_handoff_params_cb(mut psoc: *mut wlan_objmgr_psoc, mut vendor_handoff_context: *mut core::ffi::c_void) -> u32 {
    let mut cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32> = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut core::ffi::c_void) -> u32>::None);
    if !(osif_cm_legacy_ops).is_null() {
        cb = (*(osif_cm_legacy_ops)).vendor_handoff_params_cb;
    }
    if (cb).is_some() {
        return ((cb).unwrap_unchecked())(psoc, vendor_handoff_context);
    }
    return (((16 as i32)) as u32);
}

// source line 807
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_cm_disconnect_comp_ind(mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut wlan_cm_discon_rsp, mut r#type: u32) -> u32 {
    let mut cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut wlan_cm_discon_rsp, u32) -> u32> = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut wlan_cm_discon_rsp, u32) -> u32>::None);
    let mut ret: u32 = (0 as u32);
    if !(osif_cm_legacy_ops).is_null() {
        cb = (*(osif_cm_legacy_ops)).disconnect_complete_cb;
    }
    if (cb).is_some() {
        ret = ((cb).unwrap_unchecked())(vdev, rsp, r#type);
    }
    return ret;
}

// source line 823
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_cm_netif_queue_ind(mut vdev: *mut wlan_objmgr_vdev, mut action: u32, mut reason: u32) -> u32 {
    let mut cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, u32, u32) -> u32> = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_vdev, u32, u32) -> u32>::None);
    let mut ret: u32 = (0 as u32);
    if !(osif_cm_legacy_ops).is_null() {
        cb = (*(osif_cm_legacy_ops)).netif_queue_control_cb;
    }
    if (cb).is_some() {
        ret = ((cb).unwrap_unchecked())(vdev, action, reason);
    }
    return ret;
}

// source line 838
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_cm_napi_serialize(mut action: bool) -> u32 {
    let mut cb: Option<unsafe extern "C" fn(bool) -> u32> = (Option::<unsafe extern "C" fn(bool) -> u32>::None);
    let mut ret: u32 = (0 as u32);
    if !(osif_cm_legacy_ops).is_null() {
        cb = (*(osif_cm_legacy_ops)).napi_serialize_control_cb;
    }
    if (cb).is_some() {
        ret = ((cb).unwrap_unchecked())(action);
    }
    return ret;
}

// source line 851
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_cm_save_gtk(mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut wlan_cm_connect_resp) -> u32 {
    let mut cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut wlan_cm_connect_resp) -> u32> = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_vdev, *mut wlan_cm_connect_resp) -> u32>::None);
    let mut ret: u32 = (0 as u32);
    if !(osif_cm_legacy_ops).is_null() {
        cb = (*(osif_cm_legacy_ops)).save_gtk_cb;
    }
    if (cb).is_some() {
        ret = ((cb).unwrap_unchecked())(vdev, rsp);
    }
    return ret;
}

// source line 866
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_cm_send_vdev_keys(mut vdev: *mut wlan_objmgr_vdev, mut key_index: u8, mut pairwise: bool, mut cipher_type: u32) -> u32 {
    let mut cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, u8, bool, u32) -> u32> = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_vdev, u8, bool, u32) -> u32>::None);
    if !(osif_cm_legacy_ops).is_null() {
        cb = (*(osif_cm_legacy_ops)).send_vdev_keys_cb;
    }
    if (cb).is_some() {
        return ((cb).unwrap_unchecked())(vdev, key_index, pairwise, cipher_type);
    }
    return (((16 as i32)) as u32);
}

// source line 883
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_cm_set_hlp_data(mut dev: *mut net_device, mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut wlan_cm_connect_resp) -> u32 {
    let mut cb: Option<unsafe extern "C" fn(*mut net_device, *mut wlan_objmgr_vdev, *mut wlan_cm_connect_resp) -> u32> = (Option::<unsafe extern "C" fn(*mut net_device, *mut wlan_objmgr_vdev, *mut wlan_cm_connect_resp) -> u32>::None);
    let mut ret: u32 = (0 as u32);
    if !(osif_cm_legacy_ops).is_null() {
        cb = (*(osif_cm_legacy_ops)).set_hlp_data_cb;
    }
    if (cb).is_some() {
        ret = ((cb).unwrap_unchecked())(dev, vdev, rsp);
    }
    return ret;
}

// source line 899
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_cm_set_legacy_cb(mut osif_legacy_ops: *mut osif_cm_ops) {
    osif_cm_legacy_ops = osif_legacy_ops;
}

// source line 904
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_cm_reset_legacy_cb() {
    osif_cm_legacy_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_cm_ops);
}

