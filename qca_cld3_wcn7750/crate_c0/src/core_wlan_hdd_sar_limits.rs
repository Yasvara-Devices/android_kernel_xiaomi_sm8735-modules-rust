// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_sar_limits
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_sar_limits.c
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
    pub static wlan_hdd_sar_limits_policy: [nla_policy; 9] = unsafe { { let mut __init: [nla_policy; 9] = core::mem::zeroed();
__init[1].r#type = (((3 as i32)) as u8);
__init[2].r#type = (((3 as i32)) as u8);
__init[3].r#type = (((8 as i32)) as u8);
__init[4].r#type = (((3 as i32)) as u8);
__init[5].r#type = (((3 as i32)) as u8);
__init[6].r#type = (((3 as i32)) as u8);
__init[7].r#type = (((3 as i32)) as u8);
__init[8].r#type = (((3 as i32)) as u8);
__init } };
}
pub use __globals::wlan_hdd_sar_limits_policy;

// source line 45
unsafe extern "C" fn hdd_sar_wmi_to_nl_enable(mut wmi_value: u32) -> u32 {
    match ((wmi_value) as i128) {
        1 => '__kf_sw_1: {
            return (0 as u32);
        },
        2 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        5 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        7 => '__kf_sw_1: {
            return (((6 as i32)) as u32);
        },
        8 => '__kf_sw_1: {
            return (((7 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 68
unsafe extern "C" fn hdd_sar_wmi_to_nl_band(mut wmi_value: u32) -> u32 {
    match ((wmi_value) as i128) {
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (0 as u32);
        },
    }
    0 as u32
}

// source line 79
unsafe extern "C" fn hdd_sar_wmi_to_nl_modulation(mut wmi_value: u32) -> u32 {
    match ((wmi_value) as i128) {
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (0 as u32);
        },
    }
    0 as u32
}

// source line 97
unsafe extern "C" fn hdd_sar_cb(mut cookie: *mut core::ffi::c_void, mut event: *mut sar_limit_event) {
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut context: *mut hdd_sar_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_sar_context);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    if (!(!(event).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: response is NULL\0".as_ptr()) as *const u8), ((b"hdd_sar_cb\0".as_ptr()) as *const u8));
        return;
    }
    request = osif_request_get(cookie);
    if (!(!(request).is_null())) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Obsolete request\0".as_ptr()) as *const u8));
        return;
    }
    context = ((osif_request_priv(request)) as *mut hdd_sar_context);
    (*(context)).event = (*(event));
    osif_request_complete(request);
    osif_request_put(request);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 124
unsafe extern "C" fn hdd_sar_get_response_len(mut event: *const sar_limit_event) -> u32 {
    let mut len: u32 = 0 as u32;
    let mut row_len: u32 = 0 as u32;
    len = (((((16 as u64)) as i32)) as u32);
    { let __old = len; let __nv = __old.wrapping_add((((8 as u64)) as u32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add((((8 as u64)) as u32)); len = __nv; __nv };
    row_len = (((((4 as u64)) as i32)) as u32);
    { let __old = row_len; let __nv = __old.wrapping_add((((8 as u64)) as u32)); row_len = __nv; __nv };
    { let __old = row_len; let __nv = __old.wrapping_add((((8 as u64)) as u32)); row_len = __nv; __nv };
    { let __old = row_len; let __nv = __old.wrapping_add((((8 as u64)) as u32)); row_len = __nv; __nv };
    { let __old = row_len; let __nv = __old.wrapping_add((((8 as u64)) as u32)); row_len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add((((((((4 as u64)) as i32)) as u32)).wrapping_add(((row_len).wrapping_mul((*(event)).num_limit_rows))))); len = __nv; __nv };
    return len;
}

// source line 152
unsafe extern "C" fn hdd_sar_fill_response(mut skb: *mut sk_buff, mut event: *const sar_limit_event) -> i32 {
    let mut errno: i32 = 0 as i32;
    let mut value: u32 = 0 as u32;
    let mut attr: u32 = 0 as u32;
    let mut nla_spec_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut nla_row_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut row: u32 = 0 as u32;
    let mut event_row: *const sar_limit_event_row = (core::ptr::null_mut::<core::ffi::c_void>() as *const sar_limit_event_row);
    attr = (((1 as i32)) as u32);
    value = hdd_sar_wmi_to_nl_enable((*(event)).sar_enable);
    errno = nla_put_u32(skb, ((attr) as i32), value);
    if (errno) != 0 {
        return errno;
    }
    attr = (((2 as i32)) as u32);
    value = (*(event)).num_limit_rows;
    errno = nla_put_u32(skb, ((attr) as i32), value);
    if (errno) != 0 {
        return errno;
    }
    attr = (((3 as i32)) as u32);
    nla_spec_attr = nla_nest_start(skb, ((attr) as i32));
    if (!(!(nla_spec_attr).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        { { let __v: u32 = (0 as u32); row = __v; __v }; { let __v: *const sar_limit_event_row = (((&raw const (*(event)).sar_limit_row)) as *const sar_limit_event_row); event_row = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __old = row; let __nv = (__old).wrapping_add(1); row = __nv; __old }; { let __old = event_row; let __nv = (__old).wrapping_offset(1); event_row = __nv; __old } }; }
            if !(((row) < ((*(event)).num_limit_rows))) { break '__kf_loop_1; }
            nla_row_attr = nla_nest_start(skb, ((attr) as i32));
            if (!(!(nla_row_attr).is_null())) {
                return ((22 as i32)).wrapping_neg();
            }
            attr = (((4 as i32)) as u32);
            value = hdd_sar_wmi_to_nl_band((*(event_row)).band_id);
            errno = nla_put_u32(skb, ((attr) as i32), value);
            if (errno) != 0 {
                return errno;
            }
            attr = (((5 as i32)) as u32);
            value = (*(event_row)).chain_id;
            errno = nla_put_u32(skb, ((attr) as i32), value);
            if (errno) != 0 {
                return errno;
            }
            attr = (((6 as i32)) as u32);
            value = hdd_sar_wmi_to_nl_modulation((*(event_row)).mod_id);
            errno = nla_put_u32(skb, ((attr) as i32), value);
            if (errno) != 0 {
                return errno;
            }
            attr = (((7 as i32)) as u32);
            value = (*(event_row)).limit_value;
            errno = nla_put_u32(skb, ((attr) as i32), value);
            if (errno) != 0 {
                return errno;
            }
            nla_nest_end(skb, nla_row_attr);
        }
    }
    nla_nest_end(skb, nla_spec_attr);
    return (0 as i32);
}

// source line 218
unsafe extern "C" fn hdd_sar_send_response(mut wiphy: *mut wiphy, mut event: *const sar_limit_event) -> i32 {
    let mut len: u32 = 0 as u32;
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut errno: i32 = 0 as i32;
    len = hdd_sar_get_response_len(event);
    skb = cfg80211_vendor_cmd_alloc_reply_skb(wiphy, ((len) as i32));
    if (!(!(skb).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_cfg80211_vendor_cmd_alloc_reply_skb failed\0".as_ptr()) as *const u8), ((b"hdd_sar_send_response\0".as_ptr()) as *const u8));
        return ((12 as i32)).wrapping_neg();
    }
    errno = hdd_sar_fill_response(skb, event);
    if (errno) != 0 {
        kfree_skb(skb);
        return errno;
    }
    return cfg80211_vendor_cmd_reply(skb);
}

// source line 252
unsafe extern "C" fn __wlan_hdd_get_sar_power_limits(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut context: *mut hdd_sar_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_sar_context);
    let mut mac_handle: *mut opaque_mac_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_mac_handle);
    let mut cookie: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut status: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    static params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (((1032u64)) as u32);
__init.timeout_ms = (((5000 as i32)) as u32);
__init } };
    '__lbl_cleanup: {
        hdd_ctx = ((wiphy_priv(wiphy)) as *mut hdd_context);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        if ((hdd_get_conparam()) == ((((5 as i32)) as u32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_get_sar_power_limits\0".as_ptr()) as *const u8));
            return ((1 as i32)).wrapping_neg();
        }
        if (__wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_get_sar_power_limits\0".as_ptr()) as *const u8))) != 0 {
            return ((22 as i32)).wrapping_neg();
        }
        request = osif_request_alloc((((&raw const (params))) as *const osif_request_params));
        if (!(!(request).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Request allocation failure\0".as_ptr()) as *const u8), ((b"__wlan_hdd_get_sar_power_limits\0".as_ptr()) as *const u8));
            return ((12 as i32)).wrapping_neg();
        }
        cookie = osif_request_cookie(request);
        mac_handle = (*(hdd_ctx)).mac_handle;
        status = sme_get_sar_power_limits(mac_handle, Some(hdd_sar_cb), cookie);
        if (!((((0 as u32)) == (status)))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to post sar message\0".as_ptr()) as *const u8), ((b"__wlan_hdd_get_sar_power_limits\0".as_ptr()) as *const u8));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_cleanup;
        }
        ret = osif_request_wait_for_response(request);
        if (ret) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Target response timed out\0".as_ptr()) as *const u8), ((b"__wlan_hdd_get_sar_power_limits\0".as_ptr()) as *const u8));
            break '__lbl_cleanup;
        }
        context = ((osif_request_priv(request)) as *mut hdd_sar_context);
        ret = hdd_sar_send_response(wiphy, (((((&raw mut (*(context)).event)) as *mut sar_limit_event)) as *const sar_limit_event));
    } // label: cleanup
    osif_request_put(request);
    return ret;
    0 as i32
}

// source line 318
unsafe extern "C" fn hdd_to_nl_sar_version(mut hdd_sar_version: u32) -> u32 {
    match ((hdd_sar_version) as i128) {
        0 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        1 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        5 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unexpected SAR version received :%u, sending default to userspace\0".as_ptr()) as *const u8), ((b"hdd_to_nl_sar_version\0".as_ptr()) as *const u8), hdd_sar_version);
            return (((1 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 350
unsafe extern "C" fn hdd_convert_sar_flag(mut hdd_sar_flag: u32) -> u32 {
    match ((hdd_sar_flag) as i128) {
        1 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (0 as u32);
        },
    }
    0 as u32
}

// source line 371
unsafe extern "C" fn hdd_sar_fill_capability_response(mut skb: *mut sk_buff, mut hdd_ctx: *mut hdd_context) -> i32 {
    let mut errno: i32 = 0 as i32;
    let mut attr: u32 = 0 as u32;
    let mut value: u32 = 0 as u32;
    attr = (((1 as i32)) as u32);
    value = hdd_to_nl_sar_version((*(hdd_ctx)).sar_version);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Sending SAR Version = %u to userspace, fw_sar_version: %d\0".as_ptr()) as *const u8), value, (*(hdd_ctx)).sar_version);
    errno = nla_put_u32(skb, ((attr) as i32), value);
    if (errno) != 0 {
        return errno;
    }
    attr = (((2 as i32)) as u32);
    value = hdd_convert_sar_flag((*(hdd_ctx)).sar_flag);
    errno = nla_put_u32(skb, ((attr) as i32), value);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Sending SAR Flag = %u to userspace\0".as_ptr()) as *const u8), (*(hdd_ctx)).sar_flag);
    return errno;
}

// source line 403
unsafe extern "C" fn hdd_sar_send_capability_response(mut wiphy: *mut wiphy, mut hdd_ctx: *mut hdd_context) -> i32 {
    let mut len: u32 = 0 as u32;
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut errno: i32 = 0 as i32;
    len = (((((16 as u64)) as i32)) as u32);
    { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((4u64)) as i32))) as u32)); len = __nv; __nv };
    { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((4u64)) as i32))) as u32)); len = __nv; __nv };
    skb = cfg80211_vendor_cmd_alloc_reply_skb(wiphy, ((len) as i32));
    if (!(!(skb).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_cfg80211_vendor_cmd_alloc_reply_skb failed\0".as_ptr()) as *const u8), ((b"hdd_sar_send_capability_response\0".as_ptr()) as *const u8));
        return ((12 as i32)).wrapping_neg();
    }
    errno = hdd_sar_fill_capability_response(skb, hdd_ctx);
    if (errno) != 0 {
        kfree_skb(skb);
        return errno;
    }
    return cfg80211_vendor_cmd_reply(skb);
}

// source line 443
unsafe extern "C" fn __wlan_hdd_get_sar_capability(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut hdd_ctx: *mut hdd_context = ((wiphy_priv(wiphy)) as *mut hdd_context);
    let mut ret: i32 = 0 as i32;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    if ((((hdd_get_conparam()) == ((((5 as i32)) as u32)))) || (((hdd_get_conparam()) == ((((4 as i32)) as u32))))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM/MONITOR mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_get_sar_capability\0".as_ptr()) as *const u8));
        return ((1 as i32)).wrapping_neg();
    }
    if (__wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_get_sar_capability\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    ret = hdd_sar_send_capability_response(wiphy, hdd_ctx);
    return ret;
}

// source line 492
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_store_sar_config(mut hdd_ctx: *mut hdd_context, mut sar_limit_cmd: *mut sar_limit_cmd_params) {
    wlan_hdd_free_sar_config(hdd_ctx);
    (*(hdd_ctx)).sar_cmd_params = sar_limit_cmd;
}

// source line 501
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_free_sar_config(mut hdd_ctx: *mut hdd_context) {
    let mut sar_limit_cmd: *mut sar_limit_cmd_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sar_limit_cmd_params);
    if (!(!((*(hdd_ctx)).sar_cmd_params).is_null())) {
        return;
    }
    sar_limit_cmd = (*(hdd_ctx)).sar_cmd_params;
    (*(hdd_ctx)).sar_cmd_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sar_limit_cmd_params);
    __qdf_mem_free((((*(sar_limit_cmd)).sar_limit_row_list) as *mut core::ffi::c_void));
    __qdf_mem_free(((sar_limit_cmd) as *mut core::ffi::c_void));
}

// source line 522
unsafe extern "C" fn wlan_hdd_cfg80211_sar_convert_limit_set(mut nl80211_value: u32, mut wmi_value: *mut u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    match ((nl80211_value) as i128) {
        5 => '__kf_sw_1: {
            (*(wmi_value)) = (0 as u32);
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            (*(wmi_value)) = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (*(wmi_value)) = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            (*(wmi_value)) = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            (*(wmi_value)) = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            (*(wmi_value)) = (((5 as i32)) as u32);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            (*(wmi_value)) = (((7 as i32)) as u32);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            (*(wmi_value)) = (((8 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            ret = ((1 as i32)).wrapping_neg();
        },
    }
    return ret;
}

// source line 581
unsafe extern "C" fn hdd_convert_sarv1_to_sarv2(mut hdd_ctx: *mut hdd_context, mut tb: *mut *mut nlattr, mut sar_limit_cmd: *mut sar_limit_cmd_params) -> bool {
    let mut attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut bdf_index: u32 = 0 as u32;
    let mut set: u32 = 0 as u32;
    let mut row: *mut sar_limit_cmd_row = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sar_limit_cmd_row);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    if (((*(hdd_ctx)).sar_version) == ((0 as u32))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"SAR version: %d\0".as_ptr()) as *const u8), (*(hdd_ctx)).sar_version);
        return ((0 as i32)) != 0;
    }
    attr = (*(tb).wrapping_offset(((1 as i32)) as isize));
    if (!(!(attr).is_null())) {
        return ((0 as i32)) != 0;
    }
    bdf_index = nla_get_u32(((attr) as *const nlattr));
    if ((((bdf_index) >= ((0 as u32)))) && (((bdf_index) <= ((((4 as i32)) as u32))))) {
        set = (((7 as i32)) as u32);
    } else {
        if ((bdf_index) == ((((5 as i32)) as u32))) {
            set = (((5 as i32)) as u32);
            bdf_index = (0 as u32);
        } else {
            return ((0 as i32)) != 0;
        }
    }
    row = ((__qdf_mem_malloc((40 as u64), ((b"hdd_convert_sarv1_to_sarv2\0".as_ptr()) as *const u8), (((615 as i32)) as u32))) as *mut sar_limit_cmd_row);
    if (!(!(row).is_null())) {
        return ((0 as i32)) != 0;
    }
    if (wlan_hdd_cfg80211_sar_convert_limit_set(set, (((&raw mut (*(sar_limit_cmd)).sar_enable)) as *mut u32))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to convert SAR limit to WMI value\0".as_ptr()) as *const u8), ((b"hdd_convert_sarv1_to_sarv2\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    (*(sar_limit_cmd)).commit_limits = (((1 as i32)) as u32);
    (*(sar_limit_cmd)).num_limit_rows = (((2 as i32)) as u32);
    (*(sar_limit_cmd)).sar_limit_row_list = row;
    ((*(row).wrapping_offset(((0 as i32)) as isize))).limit_value = bdf_index;
    ((*(row).wrapping_offset(((1 as i32)) as isize))).limit_value = ((*(row).wrapping_offset(((0 as i32)) as isize))).limit_value;
    ((*(row).wrapping_offset(((0 as i32)) as isize))).chain_id = (0 as u32);
    ((*(row).wrapping_offset(((1 as i32)) as isize))).chain_id = (((1 as i32)) as u32);
    ((*(row).wrapping_offset(((0 as i32)) as isize))).validity_bitmap = (((2 as i32)) as u32);
    ((*(row).wrapping_offset(((1 as i32)) as isize))).validity_bitmap = (((2 as i32)) as u32);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return ((1 as i32)) != 0;
}

// source line 658
unsafe extern "C" fn wlan_hdd_cfg80211_sar_convert_band(mut nl80211_value: u32, mut wmi_value: *mut u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    match ((nl80211_value) as i128) {
        0 => '__kf_sw_1: {
            (*(wmi_value)) = (0 as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (*(wmi_value)) = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            ret = ((1 as i32)).wrapping_neg();
        },
    }
    return ret;
}

// source line 683
unsafe extern "C" fn wlan_hdd_cfg80211_sar_convert_modulation(mut nl80211_value: u32, mut wmi_value: *mut u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    match ((nl80211_value) as i128) {
        0 => '__kf_sw_1: {
            (*(wmi_value)) = (0 as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (*(wmi_value)) = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            ret = ((1 as i32)).wrapping_neg();
        },
    }
    return ret;
}

// source line 713
unsafe extern "C" fn hdd_extract_sar_nested_attrs(mut spec: *mut *mut nlattr, mut row: *mut sar_limit_cmd_row) -> i32 {
    let mut limit: u32 = 0 as u32;
    let mut band: u32 = 0 as u32;
    let mut modulation: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    (*(row)).validity_bitmap = (0 as u32);
    if !((*(spec).wrapping_offset(((7 as i32)) as isize))).is_null() {
        limit = nla_get_u32((((*(spec).wrapping_offset(((7 as i32)) as isize))) as *const nlattr));
        (*(row)).limit_value = limit;
    } else {
        if !((*(spec).wrapping_offset(((8 as i32)) as isize))).is_null() {
            limit = nla_get_u32((((*(spec).wrapping_offset(((8 as i32)) as isize))) as *const nlattr));
            (*(row)).limit_value = limit;
        } else {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SAR Spec does not have power limit or index value\0".as_ptr()) as *const u8), ((b"hdd_extract_sar_nested_attrs\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
    }
    if !((*(spec).wrapping_offset(((4 as i32)) as isize))).is_null() {
        band = nla_get_u32((((*(spec).wrapping_offset(((4 as i32)) as isize))) as *const nlattr));
        ret = wlan_hdd_cfg80211_sar_convert_band(band, (((&raw mut (*(row)).band_id)) as *mut u32));
        if (ret) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid SAR Band attr\0".as_ptr()) as *const u8), ((b"hdd_extract_sar_nested_attrs\0".as_ptr()) as *const u8));
            return ret;
        }
        { let __lp = ((&raw mut (*(row)).validity_bitmap)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if !((*(spec).wrapping_offset(((5 as i32)) as isize))).is_null() {
        (*(row)).chain_id = nla_get_u32((((*(spec).wrapping_offset(((5 as i32)) as isize))) as *const nlattr));
        { let __lp = ((&raw mut (*(row)).validity_bitmap)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if !((*(spec).wrapping_offset(((6 as i32)) as isize))).is_null() {
        modulation = nla_get_u32((((*(spec).wrapping_offset(((6 as i32)) as isize))) as *const nlattr));
        ret = wlan_hdd_cfg80211_sar_convert_modulation(modulation, (((&raw mut (*(row)).mod_id)) as *mut u32));
        if (ret) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid SAR Modulation attr\0".as_ptr()) as *const u8), ((b"hdd_extract_sar_nested_attrs\0".as_ptr()) as *const u8));
            return ret;
        }
        { let __lp = ((&raw mut (*(row)).validity_bitmap)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as i32)) as u32))); *__lp = __nv; __nv };
    }
    return (0 as i32);
}

// source line 776
unsafe extern "C" fn __wlan_hdd_set_sar_power_limits(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut spec: [*mut nlattr; 9] = core::mem::zeroed::<[*mut nlattr; 9]>();
    let mut tb: [*mut nlattr; 9] = core::mem::zeroed::<[*mut nlattr; 9]>();
    let mut spec_list: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut sar_limit_cmd: *mut sar_limit_cmd_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sar_limit_cmd_params);
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut rem: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    let mut num_limit_rows: u32 = 0 as u32;
    let mut row: *mut sar_limit_cmd_row = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sar_limit_cmd_row);
    let mut sar_enable: u32 = 0 as u32;
    let mut sar_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    '__lbl_fail: {
        '__lbl_send_sar_limits: {
            hdd_ctx = ((wiphy_priv(wiphy)) as *mut hdd_context);
            ret = ((22 as i32)).wrapping_neg();
            i = (0 as i32);
            rem = (0 as i32);
            num_limit_rows = (0 as u32);
            __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
            if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_set_sar_power_limits\0".as_ptr()) as *const u8));
                return ((1 as i32)).wrapping_neg();
            }
            if (__wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_set_sar_power_limits\0".as_ptr()) as *const u8))) != 0 {
                return ((22 as i32)).wrapping_neg();
            }
            if (wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (8 as i32), ((data) as *const nlattr), data_len, (((&raw const (wlan_hdd_sar_limits_policy))) as *const nla_policy))) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid SAR attributes\0".as_ptr()) as *const u8), ((b"__wlan_hdd_set_sar_power_limits\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))).is_null() {
                sar_enable = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))) as *const nlattr));
                if ((((((((sar_enable) >= ((0 as u32)))) && (((sar_enable) <= ((((4 as i32)) as u32)))))) && ((((*(hdd_ctx)).sar_version) != ((0 as u32)))))) && ((!(((*((*(hdd_ctx)).config)).enable_sar_conversion) != 0)))) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SARV1 to SARV2 is disabled from ini\0".as_ptr()) as *const u8), ((b"__wlan_hdd_set_sar_power_limits\0".as_ptr()) as *const u8));
                    return ((22 as i32)).wrapping_neg();
                } else {
                    if ((((sar_enable) == ((((7 as i32)) as u32)))) && ((((*(hdd_ctx)).sar_version) == ((0 as u32))))) {
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: FW expects SARV1 given command is SARV2\0".as_ptr()) as *const u8), ((b"__wlan_hdd_set_sar_power_limits\0".as_ptr()) as *const u8));
                        return ((22 as i32)).wrapping_neg();
                    }
                }
            }
            sar_limit_cmd = ((__qdf_mem_malloc((24u64), ((b"__wlan_hdd_set_sar_power_limits\0".as_ptr()) as *const u8), (((826 as i32)) as u32))) as *mut sar_limit_cmd_params);
            if (!(!(sar_limit_cmd).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            wlan_hdd_sar_timers_reset(hdd_ctx);
            if ((((*((*(hdd_ctx)).config)).enable_sar_conversion) != 0) && ((((hdd_convert_sarv1_to_sarv2(hdd_ctx, (((&raw mut (tb))) as *mut *mut nlattr), sar_limit_cmd)) as i32)) != 0)) {
                break '__lbl_send_sar_limits;
            }
            (*(sar_limit_cmd)).commit_limits = (((1 as i32)) as u32);
            (*(sar_limit_cmd)).sar_enable = (((6 as i32)) as u32);
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))).is_null() {
                sar_ptr = (((&raw mut (*(sar_limit_cmd)).sar_enable)) as *mut u32);
                sar_enable = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))) as *const nlattr));
                ret = wlan_hdd_cfg80211_sar_convert_limit_set(sar_enable, sar_ptr);
                if (ret) != 0 {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid SAR Enable attr\0".as_ptr()) as *const u8), ((b"__wlan_hdd_set_sar_power_limits\0".as_ptr()) as *const u8));
                    break '__lbl_fail;
                }
            }
            __qdf_trace_noop((((51 as i32)) as u32), ((b"attr sar sar_enable %d\0".as_ptr()) as *const u8), (*(sar_limit_cmd)).sar_enable);
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))).is_null() {
                num_limit_rows = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))) as *const nlattr));
                __qdf_trace_noop((((51 as i32)) as u32), ((b"attr sar num_limit_rows %u\0".as_ptr()) as *const u8), num_limit_rows);
            }
            if ((num_limit_rows) > ((((64 as i32)) as u32))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SAR Spec list exceed supported size\0".as_ptr()) as *const u8), ((b"__wlan_hdd_set_sar_power_limits\0".as_ptr()) as *const u8));
                break '__lbl_fail;
            }
            if ((num_limit_rows) == ((0 as u32))) {
                break '__lbl_send_sar_limits;
            }
            row = ((__qdf_mem_malloc((((20u64)).wrapping_mul(((num_limit_rows) as u64))), ((b"__wlan_hdd_set_sar_power_limits\0".as_ptr()) as *const u8), (((867 as i32)) as u32))) as *mut sar_limit_cmd_row);
            if (!(!(row).is_null())) {
                break '__lbl_fail;
            }
            (*(sar_limit_cmd)).num_limit_rows = num_limit_rows;
            (*(sar_limit_cmd)).sar_limit_row_list = row;
            if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((3 as i32)) as isize))).is_null())) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid SAR specification list\0".as_ptr()) as *const u8), ((b"__wlan_hdd_set_sar_power_limits\0".as_ptr()) as *const u8));
                break '__lbl_fail;
            }
            {
                { { let __v: *mut nlattr = ((nla_data((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((3 as i32)) as isize))) as *const nlattr))) as *mut nlattr); spec_list = __v; __v }; { let __v: i32 = ((nla_len((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((3 as i32)) as isize))) as *const nlattr))) as i32); rem = __v; __v } };
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut nlattr = nla_next(((spec_list) as *const nlattr), (((&raw mut (rem))) as *mut i32)); spec_list = __v; __v }; }
                    if !((nla_ok(((spec_list) as *const nlattr), rem)) != 0) { break '__kf_loop_1; }
                    if ((((i) as u32)) == (num_limit_rows)) {
                        qdf_trace_msg((((51 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: SAR Cmd has excess SPECs in list\0".as_ptr()) as *const u8), ((b"__wlan_hdd_set_sar_power_limits\0".as_ptr()) as *const u8));
                        break '__kf_loop_1;
                    }
                    if (wlan_cfg80211_nla_parse((((&raw mut (spec))) as *mut *mut nlattr), (8 as i32), ((nla_data(((spec_list) as *const nlattr))) as *const nlattr), ((nla_len(((spec_list) as *const nlattr))) as i32), (((&raw const (wlan_hdd_sar_limits_policy))) as *const nla_policy))) != 0 {
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_parse failed for SAR Spec list\0".as_ptr()) as *const u8), ((b"__wlan_hdd_set_sar_power_limits\0".as_ptr()) as *const u8));
                        break '__lbl_fail;
                    }
                    ret = hdd_extract_sar_nested_attrs((((&raw mut (spec))) as *mut *mut nlattr), row);
                    if (ret) != 0 {
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to extract SAR nested attrs\0".as_ptr()) as *const u8), ((b"__wlan_hdd_set_sar_power_limits\0".as_ptr()) as *const u8));
                        break '__lbl_fail;
                    }
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"Spec_ID: %d, Band: %d Chain: %d Mod: %d POW_Limit: %d Validity_Bitmap: %d\0".as_ptr()) as *const u8), i, (*(row)).band_id, (*(row)).chain_id, (*(row)).mod_id, (*(row)).limit_value, (*(row)).validity_bitmap);
                    { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                    { let __old = row; let __nv = (__old).wrapping_offset(1); row = __nv; __old };
                }
            }
            if ((((i) as u32)) < ((*(sar_limit_cmd)).num_limit_rows)) {
                qdf_trace_msg((((51 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: SAR Cmd has less SPECs in list\0".as_ptr()) as *const u8), ((b"__wlan_hdd_set_sar_power_limits\0".as_ptr()) as *const u8));
                (*(sar_limit_cmd)).num_limit_rows = ((i) as u32);
            }
        } // label: send_sar_limits
        status = sme_set_sar_power_limits((*(hdd_ctx)).mac_handle, sar_limit_cmd);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set sar power limits\0".as_ptr()) as *const u8), ((b"__wlan_hdd_set_sar_power_limits\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        hdd_store_sar_config(hdd_ctx, sar_limit_cmd);
        return (0 as i32);
    } // label: fail
    if !(sar_limit_cmd).is_null() {
        __qdf_mem_free((((*(sar_limit_cmd)).sar_limit_row_list) as *mut core::ffi::c_void));
        __qdf_mem_free(((sar_limit_cmd) as *mut core::ffi::c_void));
    }
    return ret;
    0 as i32
}

// source line 947
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_set_sar_power_limits(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut errno: i32 = __osif_psoc_sync_op_start(wiphy_dev(wiphy), (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"wlan_hdd_cfg80211_set_sar_power_limits\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_set_sar_power_limits(wiphy, wdev, data, data_len);
    __osif_psoc_sync_op_stop(psoc_sync, ((b"wlan_hdd_cfg80211_set_sar_power_limits\0".as_ptr()) as *const u8));
    return errno;
}

// source line 966
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_get_sar_power_limits(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut errno: i32 = __osif_psoc_sync_op_start(wiphy_dev(wiphy), (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"wlan_hdd_cfg80211_get_sar_power_limits\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_get_sar_power_limits(wiphy, wdev, data, data_len);
    __osif_psoc_sync_op_stop(psoc_sync, ((b"wlan_hdd_cfg80211_get_sar_power_limits\0".as_ptr()) as *const u8));
    return errno;
}

// source line 997
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_get_sar_capability(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut errno: i32 = __osif_psoc_sync_op_start(wiphy_dev(wiphy), (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"wlan_hdd_cfg80211_get_sar_capability\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_get_sar_capability(wiphy, wdev, data, data_len);
    __osif_psoc_sync_op_stop(psoc_sync, ((b"wlan_hdd_cfg80211_get_sar_capability\0".as_ptr()) as *const u8));
    return errno;
}

// source line 1017
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_disable_sar(mut hdd_ctx: *mut hdd_context) {
    let mut sar_limit_cmd: *mut sar_limit_cmd_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sar_limit_cmd_params);
    let mut row: *mut sar_limit_cmd_row = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sar_limit_cmd_row);
    let mut status: u32 = 0 as u32;
    '__lbl_config_sar_failed: {
        if (((*(hdd_ctx)).sar_version) == ((0 as u32))) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"FW SAR version: %d\0".as_ptr()) as *const u8), (*(hdd_ctx)).sar_version);
            return;
        }
        sar_limit_cmd = ((__qdf_mem_malloc((24u64), ((b"hdd_disable_sar\0".as_ptr()) as *const u8), (((1028 as i32)) as u32))) as *mut sar_limit_cmd_params);
        if (!(!(sar_limit_cmd).is_null())) {
            return;
        }
        row = ((__qdf_mem_malloc((40 as u64), ((b"hdd_disable_sar\0".as_ptr()) as *const u8), (((1035 as i32)) as u32))) as *mut sar_limit_cmd_row);
        if (!(!(row).is_null())) {
            break '__lbl_config_sar_failed;
        }
        (*(sar_limit_cmd)).sar_enable = (0 as u32);
        (*(sar_limit_cmd)).commit_limits = (((1 as i32)) as u32);
        (*(sar_limit_cmd)).num_limit_rows = (((2 as i32)) as u32);
        (*(sar_limit_cmd)).sar_limit_row_list = row;
        ((*(row).wrapping_offset(((0 as i32)) as isize))).limit_value = (0 as u32);
        ((*(row).wrapping_offset(((1 as i32)) as isize))).limit_value = (0 as u32);
        ((*(row).wrapping_offset(((0 as i32)) as isize))).chain_id = (0 as u32);
        ((*(row).wrapping_offset(((1 as i32)) as isize))).chain_id = (((1 as i32)) as u32);
        ((*(row).wrapping_offset(((0 as i32)) as isize))).validity_bitmap = (((2 as i32)) as u32);
        ((*(row).wrapping_offset(((1 as i32)) as isize))).validity_bitmap = (((2 as i32)) as u32);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Disable the SAR limit index for both the chains\0".as_ptr()) as *const u8));
        status = sme_set_sar_power_limits((*(hdd_ctx)).mac_handle, sar_limit_cmd);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"Failed to set sar power limits\0".as_ptr()) as *const u8));
            break '__lbl_config_sar_failed;
        }
        hdd_store_sar_config(hdd_ctx, sar_limit_cmd);
        return;
    } // label: config_sar_failed
    if !(sar_limit_cmd).is_null() {
        __qdf_mem_free((((*(sar_limit_cmd)).sar_limit_row_list) as *mut core::ffi::c_void));
        __qdf_mem_free(((sar_limit_cmd) as *mut core::ffi::c_void));
    }
}

// source line 1074
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_configure_sar_index(mut hdd_ctx: *mut hdd_context, mut sar_index: u32) {
    let mut sar_limit_cmd: *mut sar_limit_cmd_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sar_limit_cmd_params);
    let mut row: *mut sar_limit_cmd_row = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sar_limit_cmd_row);
    let mut status: u32 = 0 as u32;
    '__lbl_config_sar_failed: {
        if (((*(hdd_ctx)).sar_version) == ((0 as u32))) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"FW SAR version: %d\0".as_ptr()) as *const u8), (*(hdd_ctx)).sar_version);
            return;
        }
        sar_limit_cmd = ((__qdf_mem_malloc((24u64), ((b"hdd_configure_sar_index\0".as_ptr()) as *const u8), (((1085 as i32)) as u32))) as *mut sar_limit_cmd_params);
        if (!(!(sar_limit_cmd).is_null())) {
            return;
        }
        row = ((__qdf_mem_malloc((40 as u64), ((b"hdd_configure_sar_index\0".as_ptr()) as *const u8), (((1092 as i32)) as u32))) as *mut sar_limit_cmd_row);
        if (!(!(row).is_null())) {
            break '__lbl_config_sar_failed;
        }
        (*(sar_limit_cmd)).sar_enable = (((8 as i32)) as u32);
        (*(sar_limit_cmd)).commit_limits = (((1 as i32)) as u32);
        (*(sar_limit_cmd)).num_limit_rows = (((2 as i32)) as u32);
        (*(sar_limit_cmd)).sar_limit_row_list = row;
        ((*(row).wrapping_offset(((0 as i32)) as isize))).limit_value = sar_index;
        ((*(row).wrapping_offset(((1 as i32)) as isize))).limit_value = sar_index;
        ((*(row).wrapping_offset(((0 as i32)) as isize))).chain_id = (0 as u32);
        ((*(row).wrapping_offset(((1 as i32)) as isize))).chain_id = (((1 as i32)) as u32);
        ((*(row).wrapping_offset(((0 as i32)) as isize))).validity_bitmap = (((2 as i32)) as u32);
        ((*(row).wrapping_offset(((1 as i32)) as isize))).validity_bitmap = (((2 as i32)) as u32);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Configure POW_Limit Index: %d for both the chains\0".as_ptr()) as *const u8), (*(row)).limit_value);
        status = sme_set_sar_power_limits((*(hdd_ctx)).mac_handle, sar_limit_cmd);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"Failed to set sar power limits\0".as_ptr()) as *const u8));
            break '__lbl_config_sar_failed;
        }
        hdd_store_sar_config(hdd_ctx, sar_limit_cmd);
        return;
    } // label: config_sar_failed
    if !(sar_limit_cmd).is_null() {
        __qdf_mem_free((((*(sar_limit_cmd)).sar_limit_row_list) as *mut core::ffi::c_void));
        __qdf_mem_free(((sar_limit_cmd) as *mut core::ffi::c_void));
    }
}

// source line 1133
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_configure_sar_sleep_index(mut hdd_ctx: *mut hdd_context) {
    if (!(((((((*((*(hdd_ctx)).config)).enable_sar_safety) as u64)) & ((1 as u64)))) != 0)) {
        return;
    }
    if (*((*(hdd_ctx)).config)).config_sar_safety_sleep_index {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Configure SAR sleep index %d\0".as_ptr()) as *const u8), (*((*(hdd_ctx)).config)).sar_safety_sleep_index);
        hdd_configure_sar_index(hdd_ctx, (*((*(hdd_ctx)).config)).sar_safety_sleep_index);
    } else {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Disable SAR\0".as_ptr()) as *const u8));
        hdd_disable_sar(hdd_ctx);
    }
}

// source line 1150
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_configure_sar_resume_index(mut hdd_ctx: *mut hdd_context) {
    if (!(((((((*((*(hdd_ctx)).config)).enable_sar_safety) as u64)) & ((1 as u64)))) != 0)) {
        return;
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Configure SAR safety index %d on wlan resume\0".as_ptr()) as *const u8), (*((*(hdd_ctx)).config)).sar_safety_index);
    hdd_configure_sar_index(hdd_ctx, (*((*(hdd_ctx)).config)).sar_safety_index);
}

// source line 1161
unsafe extern "C" fn hdd_send_sar_unsolicited_event(mut hdd_ctx: *mut hdd_context) {
    let mut vendor_event: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut len: u32 = 0 as u32;
    if (!(!(hdd_ctx).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd context is null\0".as_ptr()) as *const u8), ((b"hdd_send_sar_unsolicited_event\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return;
    }
    len = (((((16 as u64)) as i32)) as u32);
    vendor_event = cfg80211_vendor_event_alloc((*(hdd_ctx)).wiphy, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wireless_dev), ((len) as i32), (41 as i32), (3264 as u32));
    if (!(!(vendor_event).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_cfg80211_vendor_event_alloc failed\0".as_ptr()) as *const u8), ((b"hdd_send_sar_unsolicited_event\0".as_ptr()) as *const u8));
        return;
    }
    cfg80211_vendor_event(vendor_event, (3264 as u32));
}

// source line 1186
unsafe extern "C" fn hdd_sar_unsolicited_work_cb(mut user_data: *mut core::ffi::c_void) {
    let mut hdd_ctx: *mut hdd_context = ((user_data) as *mut hdd_context);
    let mut i: u8 = (0 as u8);
    let mut status: u32 = 0 as u32;
    let mut errno: i32 = 0 as i32;
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Sar unsolicited timer expired\0".as_ptr()) as *const u8));
    errno = __osif_psoc_sync_op_start(wiphy_dev((*(hdd_ctx)).wiphy), (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"hdd_sar_unsolicited_work_cb\0".as_ptr()) as *const u8));
    if ((errno) == (((11 as i32)).wrapping_neg())) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"rescheduling sar unsolicited work\0".as_ptr()) as *const u8));
        status = __qdf_delayed_work_create((((&raw mut (*(hdd_ctx)).sar_safety_unsolicited_work)) as *mut qdf_delayed_work), Some(hdd_sar_unsolicited_work_cb), ((hdd_ctx) as *mut core::ffi::c_void), ((b"hdd_sar_unsolicited_work_cb\0".as_ptr()) as *const u8), (((1202 as i32)) as u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to create sar safety unsolicited work\0".as_ptr()) as *const u8), ((b"hdd_sar_unsolicited_work_cb\0".as_ptr()) as *const u8));
        }
        return;
    } else {
        if (errno) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cannot handle sar unsolicited work\0".as_ptr()) as *const u8), ((b"hdd_sar_unsolicited_work_cb\0".as_ptr()) as *const u8));
            return;
        }
    }
    qdf_atomic_set((((&raw mut (*(hdd_ctx)).sar_safety_req_resp_event_in_progress)) as *mut atomic_t), (1 as i32));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*((*(hdd_ctx)).config)).sar_safety_req_resp_retry))) { break '__kf_loop_1; }
            qdf_event_reset((((&raw mut (*(hdd_ctx)).sar_safety_req_resp_event)) as *mut qdf_evt));
            hdd_send_sar_unsolicited_event(hdd_ctx);
            status = qdf_wait_for_event_completion((((&raw mut (*(hdd_ctx)).sar_safety_req_resp_event)) as *mut qdf_evt), (*((*(hdd_ctx)).config)).sar_safety_req_resp_timeout);
            if (((0 as u32)) == (status)) {
                break '__kf_loop_1;
            }
        }
    }
    qdf_atomic_set((((&raw mut (*(hdd_ctx)).sar_safety_req_resp_event_in_progress)) as *mut atomic_t), (0 as i32));
    if ((((i) as u32)) >= ((*((*(hdd_ctx)).config)).sar_safety_req_resp_retry)) {
        hdd_configure_sar_index(hdd_ctx, (*((*(hdd_ctx)).config)).sar_safety_index);
    }
    __osif_psoc_sync_op_stop(psoc_sync, ((b"hdd_sar_unsolicited_work_cb\0".as_ptr()) as *const u8));
}

// source line 1231
unsafe extern "C" fn hdd_sar_safety_timer_cb(mut user_data: *mut core::ffi::c_void) {
    let mut hdd_ctx: *mut hdd_context = ((user_data) as *mut hdd_context);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Sar safety timer expires\0".as_ptr()) as *const u8));
    hdd_configure_sar_index(hdd_ctx, (*((*(hdd_ctx)).config)).sar_safety_index);
}

// source line 1239
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_sar_unsolicited_timer_start(mut hdd_ctx: *mut hdd_context) {
    if (!(((((((*((*(hdd_ctx)).config)).enable_sar_safety) as u64)) & ((1 as u64)))) != 0)) {
        return;
    }
    if ((qdf_atomic_read((((&raw mut (*(hdd_ctx)).sar_safety_req_resp_event_in_progress)) as *mut atomic_t))) > ((0 as i32))) {
        return;
    }
    __qdf_delayed_work_start((((&raw mut (*(hdd_ctx)).sar_safety_unsolicited_work)) as *mut qdf_delayed_work), (*((*(hdd_ctx)).config)).sar_safety_unsolicited_timeout);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"sar safety unsolicited work started\0".as_ptr()) as *const u8));
}

// source line 1254
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_sar_timers_reset(mut hdd_ctx: *mut hdd_context) {
    let mut status: u32 = 0 as u32;
    if (!(((((((*((*(hdd_ctx)).config)).enable_sar_safety) as u64)) & ((1 as u64)))) != 0)) {
        return;
    }
    if (((*(hdd_ctx)).sar_version) == ((0 as u32))) {
        return;
    }
    if (((((21 as i32)) as u32)) == (qdf_mc_timer_get_current_state((((&raw mut (*(hdd_ctx)).sar_safety_timer)) as *mut qdf_mc_timer_s)))) {
        status = qdf_mc_timer_stop((((&raw mut (*(hdd_ctx)).sar_safety_timer)) as *mut qdf_mc_timer_s));
        if (((0 as u32)) == (status)) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"sar safety timer stopped\0".as_ptr()) as *const u8));
        }
    }
    status = qdf_mc_timer_start((((&raw mut (*(hdd_ctx)).sar_safety_timer)) as *mut qdf_mc_timer_s), (*((*(hdd_ctx)).config)).sar_safety_timeout);
    if (((0 as u32)) == (status)) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"sar safety timer started\0".as_ptr()) as *const u8));
    }
    qdf_event_set((((&raw mut (*(hdd_ctx)).sar_safety_req_resp_event)) as *mut qdf_evt));
    __qdf_delayed_work_stop_sync((((&raw mut (*(hdd_ctx)).sar_safety_unsolicited_work)) as *mut qdf_delayed_work));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"sar safety unsolicited work stopped\0".as_ptr()) as *const u8));
}

// source line 1283
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_sar_timers_init(mut hdd_ctx: *mut hdd_context) {
    let mut status: u32 = 0 as u32;
    '__lbl_hdd_exit: {
        if (!(((((((*((*(hdd_ctx)).config)).enable_sar_safety) as u64)) & ((1 as u64)))) != 0)) {
            return;
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        qdf_mc_timer_init((((&raw mut (*(hdd_ctx)).sar_safety_timer)) as *mut qdf_mc_timer_s), (0 as u32), Some(hdd_sar_safety_timer_cb), ((hdd_ctx) as *mut core::ffi::c_void));
        status = __qdf_delayed_work_create((((&raw mut (*(hdd_ctx)).sar_safety_unsolicited_work)) as *mut qdf_delayed_work), Some(hdd_sar_unsolicited_work_cb), ((hdd_ctx) as *mut core::ffi::c_void), ((b"wlan_hdd_sar_timers_init\0".as_ptr()) as *const u8), (((1297 as i32)) as u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to create sar safety unsolicited work\0".as_ptr()) as *const u8), ((b"wlan_hdd_sar_timers_init\0".as_ptr()) as *const u8));
            break '__lbl_hdd_exit;
        }
        qdf_atomic_init((((&raw mut (*(hdd_ctx)).sar_safety_req_resp_event_in_progress)) as *mut atomic_t));
        qdf_event_create((((&raw mut (*(hdd_ctx)).sar_safety_req_resp_event)) as *mut qdf_evt));
    } // label: hdd_exit
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 1311
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_sar_timers_deinit(mut hdd_ctx: *mut hdd_context) {
    if (!(((((((*((*(hdd_ctx)).config)).enable_sar_safety) as u64)) & ((1 as u64)))) != 0)) {
        return;
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    if (((((21 as i32)) as u32)) == (qdf_mc_timer_get_current_state((((&raw mut (*(hdd_ctx)).sar_safety_timer)) as *mut qdf_mc_timer_s)))) {
        qdf_mc_timer_stop((((&raw mut (*(hdd_ctx)).sar_safety_timer)) as *mut qdf_mc_timer_s));
    }
    qdf_mc_timer_destroy((((&raw mut (*(hdd_ctx)).sar_safety_timer)) as *mut qdf_mc_timer_s));
    __qdf_delayed_work_destroy((((&raw mut (*(hdd_ctx)).sar_safety_unsolicited_work)) as *mut qdf_delayed_work), ((b"wlan_hdd_sar_timers_deinit\0".as_ptr()) as *const u8), (((1324 as i32)) as u32));
    qdf_event_destroy((((&raw mut (*(hdd_ctx)).sar_safety_req_resp_event)) as *mut qdf_evt));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

