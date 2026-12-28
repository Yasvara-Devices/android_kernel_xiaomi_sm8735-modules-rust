// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_coap
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_coap.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 40
unsafe extern "C" fn __wlan_hdd_cfg80211_coap_offload(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut adapter: *mut hdd_adapter = ((netdev_priv((((*(wdev)).netdev) as *const net_device))) as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = ((wiphy_priv(wiphy)) as *mut hdd_context);
    let mut errno: i32 = 0 as i32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*((*(wdev)).netdev)).name)) as *mut u8));
    if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_coap_offload\0".as_ptr()) as *const u8));
        return ((1 as i32)).wrapping_neg();
    }
    errno = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_coap_offload\0".as_ptr()) as *const u8));
    if ((errno) != ((0 as i32))) {
        return errno;
    }
    if (((*(adapter)).device_mode) != ((0 as u32))) {
        return ((524 as i32)).wrapping_neg();
    }
    vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((99 as i32)) as u32), ((b"__wlan_hdd_cfg80211_coap_offload\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    errno = wlan_cfg80211_coap_offload(wiphy, vdev, data, data_len);
    __hdd_objmgr_put_vdev_by_user(vdev, (((99 as i32)) as u32), ((b"__wlan_hdd_cfg80211_coap_offload\0".as_ptr()) as *const u8));
    return errno;
}

// source line 72
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_coap_offload(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut errno: i32 = 0 as i32;
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    errno = __osif_vdev_sync_op_start((*(wdev)).netdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_cfg80211_coap_offload\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_coap_offload(wiphy, wdev, data, data_len);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_cfg80211_coap_offload\0".as_ptr()) as *const u8));
    return errno;
}

