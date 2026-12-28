// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_rssi_monitor
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_rssi_monitor.c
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
    #[unsafe(no_mangle)]
    pub static moitor_rssi_policy: [nla_policy; 7] = unsafe { { let mut __init: [nla_policy; 7] = core::mem::zeroed();
__init[2].r#type = (((3 as i32)) as u8);
__init[1].r#type = (((3 as i32)) as u8);
__init[4].r#type = (((12 as i32)) as u8);
__init[3].r#type = (((12 as i32)) as u8);
__init } };
}
pub use __globals::moitor_rssi_policy;

// source line 64
unsafe extern "C" fn __wlan_hdd_cfg80211_monitor_rssi(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut dev: *mut net_device = (*(wdev)).netdev;
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = ((wiphy_priv(wiphy)) as *mut hdd_context);
    let mut tb: [*mut nlattr; 7] = core::mem::zeroed::<[*mut nlattr; 7]>();
    let mut req: rssi_monitor_param = core::mem::zeroed::<rssi_monitor_param>();
    let mut status: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut control: u32 = 0 as u32;
    let mut mac_handle: *mut opaque_mac_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_mac_handle);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*(dev)).name)) as *mut u8));
    if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_monitor_rssi\0".as_ptr()) as *const u8));
        return ((1 as i32)).wrapping_neg();
    }
    if (__wlan_hdd_validate_vdev_id((*((*(adapter)).deflink)).vdev_id, ((b"__wlan_hdd_cfg80211_monitor_rssi\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_monitor_rssi\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return ret;
    }
    if (!(hdd_cm_is_vdev_associated((*(adapter)).deflink))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Not in Connected state!\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_monitor_rssi\0".as_ptr()) as *const u8));
        return ((524 as i32)).wrapping_neg();
    }
    if (wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (6 as i32), ((data) as *const nlattr), data_len, (((&raw const (moitor_rssi_policy))) as *const nla_policy))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid ATTR\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_monitor_rssi\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: attr request id failed\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_monitor_rssi\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: attr control failed\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_monitor_rssi\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (req).request_id = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))) as *const nlattr));
    (req).vdev_id = (((*((*(adapter)).deflink)).vdev_id) as u32);
    control = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))) as *const nlattr));
    if ((control) == ((((1 as i32)) as u32))) {
        (req).control = ((1 as i32)) != 0;
        if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((4 as i32)) as isize))).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: attr min rssi failed\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_monitor_rssi\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((3 as i32)) as isize))).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: attr max rssi failed\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_monitor_rssi\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        (req).min_rssi = nla_get_s8((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((4 as i32)) as isize))) as *const nlattr));
        (req).max_rssi = nla_get_s8((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((3 as i32)) as isize))) as *const nlattr));
        if (!((((((req).min_rssi) as i32)) < ((((req).max_rssi) as i32))))) {
            qdf_trace_msg((((51 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: min_rssi: %d must be less than max_rssi: %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_monitor_rssi\0".as_ptr()) as *const u8), (((req).min_rssi) as i32), (((req).max_rssi) as i32));
            return ((22 as i32)).wrapping_neg();
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Min_rssi: %d Max_rssi: %d\0".as_ptr()) as *const u8), (((req).min_rssi) as i32), (((req).max_rssi) as i32));
    } else {
        if ((control) == ((((2 as i32)) as u32))) {
            (req).control = ((0 as i32)) != 0;
        } else {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid control cmd: %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_monitor_rssi\0".as_ptr()) as *const u8), control);
            return ((22 as i32)).wrapping_neg();
        }
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Request Id: %u vdev id: %d Control: %d\0".as_ptr()) as *const u8), (req).request_id, (req).vdev_id, (((req).control) as i32));
    mac_handle = (*(hdd_ctx)).mac_handle;
    status = sme_set_rssi_monitoring(mac_handle, (((&raw mut (req))) as *mut rssi_monitor_param));
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sme_set_rssi_monitoring failed(err=%d)\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_monitor_rssi\0".as_ptr()) as *const u8), status);
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 171
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_monitor_rssi(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut errno: i32 = __osif_vdev_sync_op_start((*(wdev)).netdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_cfg80211_monitor_rssi\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_monitor_rssi(wiphy, wdev, data, data_len);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_cfg80211_monitor_rssi\0".as_ptr()) as *const u8));
    return errno;
}

// source line 188
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_rssi_threshold_breached(mut hdd_handle: *mut opaque_hdd_handle, mut data: *mut rssi_breach_event) {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut index: u32 = 0 as u32;
    '__lbl_fail: {
        hdd_ctx = hdd_handle_to_context(hdd_handle);
        index = (((19 as i32)) as u32);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        if (__wlan_hdd_validate_context(hdd_ctx, ((b"hdd_rssi_threshold_breached\0".as_ptr()) as *const u8))) != 0 {
            return;
        }
        if (!(!(data).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: data is null\0".as_ptr()) as *const u8), ((b"hdd_rssi_threshold_breached\0".as_ptr()) as *const u8));
            return;
        }
        skb = cfg80211_vendor_event_alloc((*(hdd_ctx)).wiphy, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wireless_dev), (4112 as i32), ((index) as i32), (3264 as u32));
        if (!(!(skb).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mem alloc failed\0".as_ptr()) as *const u8), ((b"hdd_rssi_threshold_breached\0".as_ptr()) as *const u8));
            return;
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Req Id: %u Current rssi: %d\0".as_ptr()) as *const u8), (*(data)).request_id, (((*(data)).curr_rssi) as i32));
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Current BSSID: %pM\0".as_ptr()) as *const u8), (((&raw mut ((*(data)).curr_bssid).bytes)) as *mut u8));
        if (((((nla_put_u32(skb, (2 as i32), (*(data)).request_id)) != 0) || ((nla_put(skb, (5 as i32), (((6u64)) as i32), (((((&raw mut ((*(data)).curr_bssid).bytes)) as *mut u8)) as *const core::ffi::c_void))) != 0))) || ((nla_put_s8(skb, (6 as i32), (*(data)).curr_rssi)) != 0)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla put fail\0".as_ptr()) as *const u8), ((b"hdd_rssi_threshold_breached\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        cfg80211_vendor_event(skb, (3264 as u32));
        return;
    } // label: fail
    kfree_skb(skb);
}

