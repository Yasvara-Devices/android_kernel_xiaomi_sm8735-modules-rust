// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_fw_state
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_fw_state.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 48
unsafe extern "C" fn hdd_get_fw_state_cb(mut context: *mut core::ffi::c_void) {
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut r#priv: *mut fw_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fw_state);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    request = osif_request_get(context);
    if (!(!(request).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Obsolete request\0".as_ptr()) as *const u8), ((b"hdd_get_fw_state_cb\0".as_ptr()) as *const u8));
        return;
    }
    r#priv = ((osif_request_priv(request)) as *mut fw_state);
    (*(r#priv)).fw_active = ((1 as i32)) != 0;
    osif_request_complete(request);
    osif_request_put(request);
}

// source line 74
unsafe extern "C" fn hdd_post_get_fw_state_rsp(mut hdd_ctx: *mut hdd_context, mut state: bool) -> i32 {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut fw_state: u32 = 0 as u32;
    '__lbl_nla_put_failure: {
        skb = cfg80211_vendor_cmd_alloc_reply_skb((*(hdd_ctx)).wiphy, (((21 as u64)) as i32));
        if (!(!(skb).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_cfg80211_vendor_event_alloc failed\0".as_ptr()) as *const u8), ((b"hdd_post_get_fw_state_rsp\0".as_ptr()) as *const u8));
            return ((12 as i32)).wrapping_neg();
        }
        if state {
            fw_state = (((1 as i32)) as u32);
        } else {
            fw_state = (0 as u32);
        }
        if (nla_put_u8(skb, (42 as i32), ((fw_state) as u8))) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: put fail\0".as_ptr()) as *const u8), ((b"hdd_post_get_fw_state_rsp\0".as_ptr()) as *const u8));
            break '__lbl_nla_put_failure;
        }
        cfg80211_vendor_cmd_reply(skb);
        return (0 as i32);
    } // label: nla_put_failure
    kfree_skb(skb);
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 121
unsafe extern "C" fn __wlan_hdd_cfg80211_get_fw_state(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut hdd_ctx: *mut hdd_context = ((wiphy_priv(wiphy)) as *mut hdd_context);
    let mut mac_handle: *mut opaque_mac_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_mac_handle);
    let mut status: u32 = 0 as u32;
    let mut retval: i32 = 0 as i32;
    let mut cookie: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut r#priv: *mut fw_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fw_state);
    static params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (((1u64)) as u32);
__init.timeout_ms = (((800 as i32)) as u32);
__init } };
    let mut state: bool = ((0 as i32)) != 0;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*((*(wdev)).netdev)).name)) as *mut u8));
    retval = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_get_fw_state\0".as_ptr()) as *const u8));
    if (retval) != 0 {
        return retval;
    }
    if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_get_fw_state\0".as_ptr()) as *const u8));
        return ((1 as i32)).wrapping_neg();
    }
    request = osif_request_alloc((((&raw const (params))) as *const osif_request_params));
    if (!(!(request).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Request allocation failure\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_get_fw_state\0".as_ptr()) as *const u8));
        return ((12 as i32)).wrapping_neg();
    }
    cookie = osif_request_cookie(request);
    mac_handle = (*(hdd_ctx)).mac_handle;
    status = sme_get_fw_state(mac_handle, Some(hdd_get_fw_state_cb), cookie);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get fw state\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_get_fw_state\0".as_ptr()) as *const u8));
        retval = qdf_status_to_os_return(status);
    } else {
        retval = osif_request_wait_for_response(request);
        if (retval) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Target response timed out\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_get_fw_state\0".as_ptr()) as *const u8));
            state = ((0 as i32)) != 0;
        } else {
            r#priv = ((osif_request_priv(request)) as *mut fw_state);
            state = (*(r#priv)).fw_active;
        }
    }
    retval = hdd_post_get_fw_state_rsp(hdd_ctx, state);
    if (retval) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to post fw state\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_get_fw_state\0".as_ptr()) as *const u8));
    }
    osif_request_put(request);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return retval;
}

// source line 193
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_get_fw_state(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut errno: i32 = __osif_psoc_sync_op_start(wiphy_dev(wiphy), (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"wlan_hdd_cfg80211_get_fw_state\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_get_fw_state(wiphy, wdev, data, data_len);
    __osif_psoc_sync_op_stop(psoc_sync, ((b"wlan_hdd_cfg80211_get_fw_state\0".as_ptr()) as *const u8));
    return errno;
}

