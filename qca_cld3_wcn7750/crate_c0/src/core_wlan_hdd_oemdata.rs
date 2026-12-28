// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_oemdata
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_oemdata.c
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
    pub static oem_data_attr_policy: [nla_policy; 4] = unsafe { { let mut __init: [nla_policy; 4] = core::mem::zeroed();
__init[1].r#type = (((11 as i32)) as u8);
__init[1].len = (((1500 as i32)) as u16);
__init[2].r#type = (((1 as i32)) as u8);
__init[3].r#type = (((6 as i32)) as u8);
__init } };
}
pub use __globals::oem_data_attr_policy;

// source line 1149
unsafe extern "C" fn hdd_copy_file_name_and_oem_data(mut hdd_ctx: *mut hdd_context, mut oem_event_data: *const oem_data) {
    if (((!(((*(oem_event_data)).data_len) != 0))) || ((!(((*(oem_event_data)).file_name_len) != 0)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid file name or data length\0".as_ptr()) as *const u8), ((b"hdd_copy_file_name_and_oem_data\0".as_ptr()) as *const u8));
        return;
    }
    if (((((*(oem_event_data)).data_len) > ((((1024 as i32)) as u64)))) || ((((*(oem_event_data)).file_name_len) > ((((64 as i32)) as u32))))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid oem data len %zu or file name len %d\0".as_ptr()) as *const u8), ((b"hdd_copy_file_name_and_oem_data\0".as_ptr()) as *const u8), (*(oem_event_data)).data_len, (*(oem_event_data)).file_name_len);
        return;
    }
    qdf_mem_zero((((((&raw mut (*(hdd_ctx)).oem_data)) as *mut u8)) as *mut core::ffi::c_void), (((1024 as i32)) as u32));
    qdf_mem_zero((((((&raw mut (*(hdd_ctx)).file_name)) as *mut u8)) as *mut core::ffi::c_void), (((64 as i32)) as u32));
    qdf_mem_copy((((((&raw mut (*(hdd_ctx)).oem_data)) as *mut u8)) as *mut core::ffi::c_void), (((*(oem_event_data)).data) as *const core::ffi::c_void), (((*(oem_event_data)).data_len) as u32));
    (*(hdd_ctx)).oem_data_len = (((*(oem_event_data)).data_len) as u8);
    qdf_mem_copy((((((&raw mut (*(hdd_ctx)).file_name)) as *mut u8)) as *mut core::ffi::c_void), (((*(oem_event_data)).file_name) as *const core::ffi::c_void), (*(oem_event_data)).file_name_len);
}

// source line 1176
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_oem_event_async_cb(mut oem_event_data: *const oem_data) {
    let mut vendor_event: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut len: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_oem_event_async_cb\0".as_ptr()) as *const u8))) as *mut hdd_context);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut wdev: *mut wireless_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wireless_dev);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    if (!(!(hdd_ctx).is_null())) {
        return;
    }
    if !((*(oem_event_data)).file_name).is_null() {
        hdd_copy_file_name_and_oem_data(hdd_ctx, oem_event_data);
        return;
    }
    link_info = hdd_get_link_info_by_vdev(hdd_ctx, (((*(oem_event_data)).vdev_id) as u32));
    if !(link_info).is_null() {
        wdev = (((&raw mut (*((*(link_info)).adapter)).wdev)) as *mut wireless_dev);
    }
    len = ((((nla_total_size((((*(oem_event_data)).data_len) as i32))).wrapping_add((((16 as u64)) as i32)))) as u32);
    vendor_event = cfg80211_vendor_event_alloc((*(hdd_ctx)).wiphy, wdev, ((len) as i32), (40 as i32), (3264 as u32));
    if (!(!(vendor_event).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_cfg80211_vendor_event_alloc failed\0".as_ptr()) as *const u8), ((b"hdd_oem_event_async_cb\0".as_ptr()) as *const u8));
        return;
    }
    ret = nla_put(vendor_event, (1 as i32), (((*(oem_event_data)).data_len) as i32), (((*(oem_event_data)).data) as *const core::ffi::c_void));
    if (ret) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: OEM event put fails status %d\0".as_ptr()) as *const u8), ((b"hdd_oem_event_async_cb\0".as_ptr()) as *const u8), ret);
        kfree_skb(vendor_event);
        return;
    }
    cfg80211_vendor_event(vendor_event, (3264 as u32));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 1222
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_oem_event_handler_cb(mut oem_event_data: *const oem_data, mut vdev_id: u8) {
    let mut vendor_event: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut len: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut oem_data: *mut oem_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut oem_data);
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_oem_event_handler_cb\0".as_ptr()) as *const u8))) as *mut hdd_context);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut hdd_adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut wdev: *mut wireless_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wireless_dev);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    ret = __wlan_hdd_validate_context(hdd_ctx, ((b"hdd_oem_event_handler_cb\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return;
    }
    if (((!(!(oem_event_data).is_null()))) || ((!(!((*(oem_event_data)).data).is_null())))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid oem event data\0".as_ptr()) as *const u8), ((b"hdd_oem_event_handler_cb\0".as_ptr()) as *const u8));
        return;
    }
    link_info = hdd_get_link_info_by_vdev(hdd_ctx, ((vdev_id) as u32));
    if (((!(!(link_info).is_null()))) || ((__hdd_validate_adapter((*(link_info)).adapter, ((b"hdd_oem_event_handler_cb\0".as_ptr()) as *const u8))) != 0)) {
        return;
    }
    hdd_adapter = (*(link_info)).adapter;
    if (*(hdd_adapter)).response_expected {
        request = osif_request_get((*(hdd_adapter)).cookie);
        if (!(!(request).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid request\0".as_ptr()) as *const u8), ((b"hdd_oem_event_handler_cb\0".as_ptr()) as *const u8));
            return;
        }
        oem_data = ((osif_request_priv(request)) as *mut oem_data);
        (*(oem_data)).data_len = (*(oem_event_data)).data_len;
        (*(oem_data)).data = ((__qdf_mem_malloc((*(oem_data)).data_len, ((b"hdd_oem_event_handler_cb\0".as_ptr()) as *const u8), (((1260 as i32)) as u32))) as *mut u8);
        if (!(!((*(oem_data)).data).is_null())) {
            osif_request_put(request);
            return;
        }
        qdf_mem_copy((((*(oem_data)).data) as *mut core::ffi::c_void), (((*(oem_event_data)).data) as *const core::ffi::c_void), (((*(oem_data)).data_len) as u32));
        (*(oem_data)).vdev_id = (*(link_info)).vdev_id;
        osif_request_complete(request);
        osif_request_put(request);
    } else {
        wdev = (((&raw mut (*(hdd_adapter)).wdev)) as *mut wireless_dev);
        len = ((((nla_total_size((((*(oem_event_data)).data_len) as i32))).wrapping_add((((16 as u64)) as i32)))) as u32);
        vendor_event = cfg80211_vendor_event_alloc((*(hdd_ctx)).wiphy, wdev, ((len) as i32), (40 as i32), (3264 as u32));
        if (!(!(vendor_event).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_cfg80211_vendor_event_alloc failed\0".as_ptr()) as *const u8), ((b"hdd_oem_event_handler_cb\0".as_ptr()) as *const u8));
            return;
        }
        ret = nla_put(vendor_event, (1 as i32), (((*(oem_event_data)).data_len) as i32), (((*(oem_event_data)).data) as *const core::ffi::c_void));
        if (ret) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: OEM event put fails status %d\0".as_ptr()) as *const u8), ((b"hdd_oem_event_handler_cb\0".as_ptr()) as *const u8), ret);
            kfree_skb(vendor_event);
            return;
        }
        cfg80211_vendor_event(vendor_event, (3264 as u32));
    }
    sme_oem_event_deinit((*(hdd_ctx)).mac_handle);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 1307
unsafe extern "C" fn wlan_hdd_free_oem_data(mut r#priv: *mut core::ffi::c_void) {
    let mut local_priv: *mut oem_data = ((r#priv) as *mut oem_data);
    if (!(!(local_priv).is_null())) {
        return;
    }
    if !((*(local_priv)).data).is_null() {
        __qdf_mem_free((((*(local_priv)).data) as *mut core::ffi::c_void));
        (*(local_priv)).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
}

// source line 1330
unsafe extern "C" fn __wlan_hdd_cfg80211_oem_data_handler(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut dev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut status: u32 = 0 as u32;
    let mut mac_id: u8 = 0 as u8;
    let mut ret: i32 = 0 as i32;
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut oem_data: oem_data = core::mem::zeroed::<oem_data>();
    let mut get_oem_data: *mut oem_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut oem_data);
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut tb: [*mut nlattr; 4] = core::mem::zeroed::<[*mut nlattr; 4]>();
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut r#priv: *mut oem_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut oem_data);
    let mut skb_len: i32 = 0 as i32;
    static params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (((48u64)) as u32);
__init.timeout_ms = (((1000 as i32)) as u32);
__init.dealloc = Some(wlan_hdd_free_oem_data);
__init } };
    '__lbl_err: {
        dev = (*(wdev)).netdev;
        status = (0 as u32);
        skb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        oem_data = { let mut __init: oem_data = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
        get_oem_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut oem_data);
        adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
        hdd_ctx = (*(adapter)).hdd_ctx;
        request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
        if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_oem_data_handler\0".as_ptr()) as *const u8));
            return ((1 as i32)).wrapping_neg();
        }
        ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_oem_data_handler\0".as_ptr()) as *const u8));
        if (ret) != 0 {
            return ret;
        }
        if (__hdd_validate_adapter(adapter, ((b"__wlan_hdd_cfg80211_oem_data_handler\0".as_ptr()) as *const u8))) != 0 {
            return ((22 as i32)).wrapping_neg();
        }
        if (*(adapter)).oem_data_in_progress {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: oem request already in progress\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_oem_data_handler\0".as_ptr()) as *const u8));
            return ((16 as i32)).wrapping_neg();
        }
        if (wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (3 as i32), ((data) as *const nlattr), data_len, (((&raw const (oem_data_attr_policy))) as *const nla_policy))) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid attributes\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_oem_data_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: oem data is missing!\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_oem_data_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))).is_null() {
            (oem_data).pdev_vdev_flag = (nla_get_u8((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))) as *const nlattr))) != 0;
        }
        if (oem_data).pdev_vdev_flag {
            status = policy_mgr_get_mac_id_by_session_id((*(hdd_ctx)).psoc, (*((*(adapter)).deflink)).vdev_id, (((&raw mut (mac_id))) as *mut u8));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get mac id failed\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_oem_data_handler\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            (oem_data).pdev_id = mac_id;
            (oem_data).is_host_pdev_id = ((1 as i32)) != 0;
        }
        (oem_data).data_len = ((nla_len((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))) as *const nlattr))) as u64);
        if (!(((oem_data).data_len) != 0)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: oem data len is 0!\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_oem_data_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        (oem_data).vdev_id = (*((*(adapter)).deflink)).vdev_id;
        (oem_data).data = ((nla_data((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))) as *const nlattr))) as *mut u8);
        if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((3 as i32)) as isize))).is_null() {
            (*(adapter)).response_expected = (nla_get_flag((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((3 as i32)) as isize))) as *const nlattr))) != 0;
        }
        if (*(adapter)).response_expected {
            skb_len = (0 as i32);
            (*(adapter)).oem_data_in_progress = ((1 as i32)) != 0;
            qdf_runtime_pm_prevent_suspend((((&raw mut ((*(hdd_ctx)).runtime_context).oem_data_cmd)) as *mut qdf_runtime_lock));
            request = osif_request_alloc((((&raw const (params))) as *const osif_request_params));
            if (!(!(request).is_null())) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: request allocation failure\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_oem_data_handler\0".as_ptr()) as *const u8));
                ret = ((12 as i32)).wrapping_neg();
                break '__lbl_err;
            }
            (*(adapter)).cookie = osif_request_cookie(request);
            status = sme_oem_data_cmd((*(hdd_ctx)).mac_handle, Some(hdd_oem_event_handler_cb), (((&raw mut (oem_data))) as *mut oem_data), (*((*(adapter)).deflink)).vdev_id);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failure while sending command to fw\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_oem_data_handler\0".as_ptr()) as *const u8));
                ret = ((11 as i32)).wrapping_neg();
                break '__lbl_err;
            }
            ret = osif_request_wait_for_response(request);
            if (ret) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Timedout while retrieving oem get data\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_oem_data_handler\0".as_ptr()) as *const u8));
                break '__lbl_err;
            }
            get_oem_data = ((osif_request_priv(request)) as *mut oem_data);
            if (((!(!(get_oem_data).is_null()))) || ((!(!((*(get_oem_data)).data).is_null())))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid get_oem_data\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_oem_data_handler\0".as_ptr()) as *const u8));
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_err;
            }
            skb_len = (((((16 as u64)) as i32)).wrapping_add(nla_total_size((((*(get_oem_data)).data_len) as i32))));
            skb = cfg80211_vendor_cmd_alloc_reply_skb(wiphy, skb_len);
            if (!(!(skb).is_null())) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_cfg80211_vendor_cmd_alloc_reply_skb failed\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_oem_data_handler\0".as_ptr()) as *const u8));
                ret = ((12 as i32)).wrapping_neg();
                break '__lbl_err;
            }
            if (nla_put(skb, (1 as i32), (((*(get_oem_data)).data_len) as i32), (((*(get_oem_data)).data) as *const core::ffi::c_void))) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla put failure\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_oem_data_handler\0".as_ptr()) as *const u8));
                kfree_skb(skb);
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_err;
            }
            cfg80211_vendor_cmd_reply(skb);
        } else {
            status = sme_oem_data_cmd((*(hdd_ctx)).mac_handle, Some(hdd_oem_event_handler_cb), (((&raw mut (oem_data))) as *mut oem_data), (*((*(adapter)).deflink)).vdev_id);
            return qdf_status_to_os_return(status);
        }
    } // label: err
    if !(request).is_null() {
        osif_request_put(request);
    }
    (*(adapter)).oem_data_in_progress = ((0 as i32)) != 0;
    (*(adapter)).response_expected = ((0 as i32)) != 0;
    qdf_runtime_pm_allow_suspend((((&raw mut ((*(hdd_ctx)).runtime_context).oem_data_cmd)) as *mut qdf_runtime_lock));
    return ret;
    0 as i32
}

// source line 1482
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_oem_data_handler(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut ret: i32 = __osif_vdev_sync_op_start((*(wdev)).netdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_cfg80211_oem_data_handler\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return ret;
    }
    ret = __wlan_hdd_cfg80211_oem_data_handler(wiphy, wdev, data, data_len);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_cfg80211_oem_data_handler\0".as_ptr()) as *const u8));
    return ret;
}

// source line 1502
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_oem_event_smem_cb(mut oem_event_data: *const oem_data) {
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_oem_event_smem_cb\0".as_ptr()) as *const u8))) as *mut hdd_context);
    let mut qdf_dev: *mut __qdf_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __qdf_device);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut wdev: *mut wireless_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wireless_dev);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    if (!(!(hdd_ctx).is_null())) {
        return;
    }
    qdf_dev = ((__cds_get_context((((64 as i32)) as u32), ((b"hdd_oem_event_smem_cb\0".as_ptr()) as *const u8))) as *mut __qdf_device);
    if (!(!(qdf_dev).is_null())) {
        return;
    }
    if !((*(oem_event_data)).file_name).is_null() {
        hdd_copy_file_name_and_oem_data(hdd_ctx, oem_event_data);
        return;
    }
    link_info = hdd_get_link_info_by_vdev(hdd_ctx, (((*(oem_event_data)).vdev_id) as u32));
    if !(link_info).is_null() {
        wdev = (((&raw mut (*((*(link_info)).adapter)).wdev)) as *mut wireless_dev);
    }
    pld_oem_event_smem_write((*(qdf_dev)).dev, (1 as i32), (((*(oem_event_data)).data) as *const u8), (((*(oem_event_data)).data_len) as u32));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

