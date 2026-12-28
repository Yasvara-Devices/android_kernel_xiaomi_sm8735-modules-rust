// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_scan
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_scan.c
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
    pub static scan_policy: [nla_policy; 17] = unsafe { { let mut __init: [nla_policy; 17] = core::mem::zeroed();
__init[6].r#type = (((3 as i32)) as u8);
__init[5].r#type = (((6 as i32)) as u8);
__init[7].r#type = (((4 as i32)) as u8);
__init[1].r#type = (((11 as i32)) as u8);
__init[1].len = (((2048 as i32)) as u16);
__init[9].r#type = (((11 as i32)) as u8);
__init[9].validation_type = (((1 as i32)) as u8);
nla_policy::__fld_set_min(&raw mut __init[9], (((6 as i32)) as i16));
nla_policy::__fld_set_max(&raw mut __init[9], (((6 as i32)) as i16));
__init[10].r#type = (((11 as i32)) as u8);
__init[10].validation_type = (((1 as i32)) as u8);
nla_policy::__fld_set_min(&raw mut __init[10], (((6 as i32)) as i16));
nla_policy::__fld_set_max(&raw mut __init[10], (((6 as i32)) as i16));
__init[2].r#type = (((8 as i32)) as u8);
__init[3].r#type = (((8 as i32)) as u8);
__init[4].r#type = (((8 as i32)) as u8);
__init[11].r#type = (((11 as i32)) as u8);
__init[15].r#type = (((1 as i32)) as u8);
__init } };
}
pub use __globals::scan_policy;

// source line 66
unsafe extern "C" fn hdd_vendor_scan_callback(mut adapter: *mut hdd_adapter, mut req: *mut cfg80211_scan_request, mut aborted: bool) {
    let mut hddctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut i: i32 = 0 as i32;
    let mut scan_status: u8 = 0 as u8;
    let mut cookie: u64 = 0 as u64;
    let mut index: u32 = 0 as u32;
    '__lbl_nla_put_failure: {
        hddctx = (*(adapter)).hdd_ctx;
        index = (((22 as i32)) as u32);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        if (((((if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((0 as i32))) { (1464615246 as i32) } else { (if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((0 as i32))) { (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32)) } else { (if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((0 as i32))) { (((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32)))) } else { (((((((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32))) }) }) })) as u32)) != ((*(adapter)).magic)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid adapter magic\0".as_ptr()) as *const u8), ((b"hdd_vendor_scan_callback\0".as_ptr()) as *const u8));
            __qdf_mem_free(((req) as *mut core::ffi::c_void));
            return;
        }
        skb = cfg80211_vendor_event_alloc((*(hddctx)).wiphy, (((&raw mut (*(adapter)).wdev)) as *mut wireless_dev), (4116 as i32), ((index) as i32), (3264 as u32));
        if (!(!(skb).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: skb alloc failed\0".as_ptr()) as *const u8), ((b"hdd_vendor_scan_callback\0".as_ptr()) as *const u8));
            __qdf_mem_free(((req) as *mut core::ffi::c_void));
            return;
        }
        cookie = ((req) as u64);
        attr = nla_nest_start(skb, (3 as i32));
        if (!(!(attr).is_null())) {
            break '__lbl_nla_put_failure;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(req)).n_ssids))) { break '__kf_loop_1; }
                if (nla_put(skb, i, ((((*((*(req)).ssids).wrapping_offset((i) as isize))).ssid_len) as i32), (((((&raw mut ((*((*(req)).ssids).wrapping_offset((i) as isize))).ssid)) as *mut u8)) as *const core::ffi::c_void))) != 0 {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to add ssid\0".as_ptr()) as *const u8), ((b"hdd_vendor_scan_callback\0".as_ptr()) as *const u8));
                    break '__lbl_nla_put_failure;
                }
            }
        }
        nla_nest_end(skb, attr);
        attr = nla_nest_start(skb, (2 as i32));
        if (!(!(attr).is_null())) {
            break '__lbl_nla_put_failure;
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(req)).n_channels))) { break '__kf_loop_2; }
                if (nla_put_u32(skb, i, (*((*((((&raw mut (*(req)).channels)) as *mut *mut ieee80211_channel)).wrapping_offset((i) as isize)))).center_freq)) != 0 {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to add channel\0".as_ptr()) as *const u8), ((b"hdd_vendor_scan_callback\0".as_ptr()) as *const u8));
                    break '__lbl_nla_put_failure;
                }
            }
        }
        nla_nest_end(skb, attr);
        if ((!((*(req)).ie).is_null()) && ((nla_put(skb, (1 as i32), (((*(req)).ie_len) as i32), (((*(req)).ie) as *const core::ffi::c_void))) != 0)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to add scan ie\0".as_ptr()) as *const u8), ((b"hdd_vendor_scan_callback\0".as_ptr()) as *const u8));
            break '__lbl_nla_put_failure;
        }
        if ((((*(req)).flags) != 0) && ((nla_put_u32(skb, (6 as i32), (*(req)).flags)) != 0)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to add scan flags\0".as_ptr()) as *const u8), ((b"hdd_vendor_scan_callback\0".as_ptr()) as *const u8));
            break '__lbl_nla_put_failure;
        }
        if (hdd_wlan_nla_put_u64(skb, (7 as i32), cookie)) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to add scan cookie\0".as_ptr()) as *const u8), ((b"hdd_vendor_scan_callback\0".as_ptr()) as *const u8));
            break '__lbl_nla_put_failure;
        }
        scan_status = (((if ((((aborted) as i32)) == ((1 as i32))) { (1 as i32) } else { (0 as i32) })) as u8);
        if (nla_put_u8(skb, (8 as i32), scan_status)) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to add scan status\0".as_ptr()) as *const u8), ((b"hdd_vendor_scan_callback\0".as_ptr()) as *const u8));
            break '__lbl_nla_put_failure;
        }
        cfg80211_vendor_event(skb, (3264 as u32));
        qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: scan complete event sent to NL\0".as_ptr()) as *const u8), ((b"hdd_vendor_scan_callback\0".as_ptr()) as *const u8));
        __qdf_mem_free(((req) as *mut core::ffi::c_void));
        return;
    } // label: nla_put_failure
    kfree_skb(skb);
    __qdf_mem_free(((req) as *mut core::ffi::c_void));
}

// source line 163
unsafe extern "C" fn hdd_cfg80211_scan_done(mut adapter: *mut hdd_adapter, mut req: *mut cfg80211_scan_request, mut aborted: bool) {
    let mut info: cfg80211_scan_info = { let mut __init: cfg80211_scan_info = core::mem::zeroed();
__init.aborted = aborted;
__init };
    if ((((*((*(adapter)).dev)).flags) & ((((1 as i32)) as u32)))) != 0 {
        cfg80211_scan_done(req, (((&raw mut (info))) as *mut cfg80211_scan_info));
    }
}

// source line 265
unsafe extern "C" fn wlan_hdd_sap_skip_scan_check(mut hdd_ctx: *mut hdd_context, mut request: *mut cfg80211_scan_request) -> bool {
    return ((0 as i32)) != 0;
}

// source line 272
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_scan_block(mut adapter: *mut hdd_adapter) {
    let mut request: *mut cfg80211_scan_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cfg80211_scan_request);
    let mut blocked_scan_req: *mut scan_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_req);
    let mut node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    if (((*(adapter)).magic) != ((((if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((0 as i32))) { (1464615246 as i32) } else { (if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((0 as i32))) { (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32)) } else { (if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((0 as i32))) { (((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32)))) } else { (((((((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32))) }) }) })) as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HDD adapter context is invalid\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_scan_block\0".as_ptr()) as *const u8));
        return;
    }
    qdf_mutex_acquire((((&raw mut (*(adapter)).blocked_scan_request_q_lock)) as *mut qdf_lock_s));
    '__kf_loop_1: while (!(qdf_list_empty((((&raw mut (*(adapter)).blocked_scan_request_q)) as *mut qdf_list_s)))) {
        qdf_list_remove_front((((&raw mut (*(adapter)).blocked_scan_request_q)) as *mut qdf_list_s), (((&raw mut (node))) as *mut *mut list_head));
        blocked_scan_req = { {
}
(((((((node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut scan_req) };
        request = (*(blocked_scan_req)).scan_request;
        (*(request)).n_ssids = (0 as i32);
        (*(request)).n_channels = (0 as u32);
        if (((((*(blocked_scan_req)).source) as i32)) == ((0 as i32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Scan aborted. Null result sent\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_scan_block\0".as_ptr()) as *const u8));
            hdd_cfg80211_scan_done(adapter, request, ((1 as i32)) != 0);
        } else {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Vendor scan aborted. Null result sent\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_scan_block\0".as_ptr()) as *const u8));
            hdd_vendor_scan_callback(adapter, request, ((1 as i32)) != 0);
        }
        __qdf_mem_free(((blocked_scan_req) as *mut core::ffi::c_void));
    }
    qdf_mutex_release((((&raw mut (*(adapter)).blocked_scan_request_q_lock)) as *mut qdf_lock_s));
}

// source line 306
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_init_scan_reject_params(mut hdd_ctx: *mut hdd_context) {
    if !(hdd_ctx).is_null() {
        (*(hdd_ctx)).last_scan_reject_timestamp = (0 as u64);
        (*(hdd_ctx)).last_scan_reject_vdev_id = (((255 as i32)) as u8);
        (*(hdd_ctx)).last_scan_reject_reason = (0 as u32);
        (*(hdd_ctx)).scan_reject_cnt = (0 as u8);
    }
}

// source line 327
unsafe extern "C" fn wlan_hdd_update_scan_ies(mut adapter: *mut hdd_adapter, mut scan_info: *mut hdd_scan_info, mut scan_ie: *mut u8, mut scan_ie_len: *mut u16) -> i32 {
    let mut rem_len: u16 = (*(scan_info)).default_scan_ies_len;
    let mut temp_ie: *mut u8 = (*(scan_info)).default_scan_ies;
    let mut current_ie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut mbo_ie: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut elem_id: u8 = 0 as u8;
    let mut elem_len: u16 = 0 as u16;
    let mut add_ie: bool = ((0 as i32)) != 0;
    if (((!(((*(scan_info)).default_scan_ies_len) != 0))) || ((!(!((*(scan_info)).default_scan_ies).is_null())))) {
        return (0 as i32);
    }
    mbo_ie = wlan_get_vendor_ie_ptr_from_oui(((b"Po\xef\xbf\xbd\x16\0".as_ptr()) as *const u8), (((4 as i32)) as u8), ((scan_ie) as *const u8), (*(scan_ie_len)));
    '__kf_loop_1: while ((((rem_len) as i32)) >= ((2 as i32))) {
        current_ie = temp_ie;
        elem_id = (*({ let __old = temp_ie; let __nv = (__old).wrapping_offset(1); temp_ie = __nv; __old }));
        elem_len = (((*({ let __old = temp_ie; let __nv = (__old).wrapping_offset(1); temp_ie = __nv; __old }))) as u16);
        { let __old = rem_len; let __nv = __old.wrapping_sub((((2 as i32)) as u16)); rem_len = __nv; __nv };
        if ((((elem_len) as i32)) > (((rem_len) as i32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid element len %d for elem %d\0".as_ptr()) as *const u8), ((b"wlan_hdd_update_scan_ies\0".as_ptr()) as *const u8), ((elem_len) as i32), ((elem_id) as i32));
            return (0 as i32);
        }
        match ((((elem_id) as i32)) as i128) {
            127 => '__kf_sw_2: {
                if (!(!(wlan_get_ie_ptr_from_eid((((127 as i32)) as u8), ((scan_ie) as *const u8), (((*(scan_ie_len))) as i32))).is_null())) {
                    add_ie = ((1 as i32)) != 0;
                }
                break '__kf_sw_2;
            },
            221 => '__kf_sw_2: {
                if (((((!(!(mbo_ie).is_null()))) && ((((0 as i32)) == (qdf_mem_cmp(((((((temp_ie).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), ((b"Po\xef\xbf\xbd\x16\0".as_ptr()) as *const core::ffi::c_void), (((4 as i32)) as u64))))))) || ((((0 as i32)) == (qdf_mem_cmp(((((((temp_ie).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), ((b"\xef\xbf\xbd\xef\xbf\xbd\xef\xbf\xbd\x01\0".as_ptr()) as *const core::ffi::c_void), (((4 as i32)) as u64)))))) {
                    add_ie = ((1 as i32)) != 0;
                }
                break '__kf_sw_2;
            },
            _ => {}
        }
        if (((((add_ie) as i32)) != 0) && ((((((((*(scan_ie_len))) as i32)).wrapping_add(((elem_len) as i32)))) > ((2048 as i32))))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Not enough buffer to save default scan IE's\0".as_ptr()) as *const u8), ((b"wlan_hdd_update_scan_ies\0".as_ptr()) as *const u8));
            return (0 as i32);
        }
        if add_ie {
            qdf_mem_copy((((scan_ie).wrapping_offset(((((*(scan_ie_len))) as i32)) as isize)) as *mut core::ffi::c_void), ((current_ie) as *const core::ffi::c_void), ((((((elem_len) as i32)).wrapping_add((2 as i32)))) as u32));
            { let __lp = (scan_ie_len) as *mut u16; let __old = *__lp; let __nv = __old.wrapping_add(((((((elem_len) as i32)).wrapping_add((2 as i32)))) as u16)); *__lp = __nv; __nv };
            add_ie = ((0 as i32)) != 0;
        }
        { let __old = temp_ie; let __nv = __old.wrapping_offset((((elem_len) as i32)) as isize); temp_ie = __nv; __nv };
        { let __old = rem_len; let __nv = __old.wrapping_sub(((((elem_len) as i32)) as u16)); rem_len = __nv; __nv };
    }
    return (0 as i32);
}

// source line 394
unsafe extern "C" fn wlan_hdd_enqueue_blocked_scan_request(mut dev: *mut net_device, mut request: *mut cfg80211_scan_request, mut source: u8) -> i32 {
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    let mut blocked_scan_req: *mut scan_req = ((__qdf_mem_malloc((48u64), ((b"wlan_hdd_enqueue_blocked_scan_request\0".as_ptr()) as *const u8), (((400 as i32)) as u32))) as *mut scan_req);
    let mut ret: i32 = (0 as i32);
    if (!(!(blocked_scan_req).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(blocked_scan_req)).dev = dev;
    (*(blocked_scan_req)).scan_request = request;
    (*(blocked_scan_req)).source = source;
    (*(blocked_scan_req)).scan_id = (0 as u32);
    qdf_mutex_acquire((((&raw mut (*(adapter)).blocked_scan_request_q_lock)) as *mut qdf_lock_s));
    if ((qdf_list_size((((&raw mut (*(adapter)).blocked_scan_request_q)) as *mut qdf_list_s))) < ((((8 as i32)) as u32))) {
        qdf_list_insert_back((((&raw mut (*(adapter)).blocked_scan_request_q)) as *mut qdf_list_s), (((&raw mut (*(blocked_scan_req)).node)) as *mut list_head));
    } else {
        ret = ((22 as i32)).wrapping_neg();
    }
    qdf_mutex_release((((&raw mut (*(adapter)).blocked_scan_request_q_lock)) as *mut qdf_lock_s));
    if (ret) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Maximum number of block scan request reached!\0".as_ptr()) as *const u8), ((b"wlan_hdd_enqueue_blocked_scan_request\0".as_ptr()) as *const u8));
        __qdf_mem_free(((blocked_scan_req) as *mut core::ffi::c_void));
    }
    return ret;
}

// source line 443
unsafe extern "C" fn __wlan_hdd_cfg80211_scan(mut link_info: *mut wlan_hdd_link_info, mut wiphy: *mut wiphy, mut request: *mut cfg80211_scan_request, mut source: u8) -> i32 {
    let mut dev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut status: i32 = 0 as i32;
    let mut scan_info: *mut hdd_scan_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_scan_info);
    let mut con_sap_adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut ap_ctx: *mut hdd_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_ap_ctx);
    let mut con_dfs_ch_freq: u32 = 0 as u32;
    let mut curr_vdev_id: u8 = 0 as u8;
    let mut curr_reason: u32 = 0 as u32;
    let mut params: scan_params = core::mem::zeroed::<scan_params>();
    let mut self_recovery: bool = false;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut qdf_status: u32 = 0 as u32;
    let mut enable_connected_scan: bool = false;
    let mut con_dfs_ch_width: u32 = 0 as u32;
    let mut sta_vdev_id: u8 = 0 as u8;
    let mut dfs_sta_vdev_id: u8 = 0 as u8;
    let mut dfs_sta_ch_width: u32 = 0 as u32;
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    static mut scan_ebusy_cnt: u32 = 0 as u32;
    '__lbl_error: {
        dev = (*((*(request)).wdev)).netdev;
        adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
        hdd_ctx = (*(adapter)).hdd_ctx;
        scan_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_scan_info);
        params = { let mut __init: scan_params = core::mem::zeroed();
__init.source = (0 as u8);
__init };
        sta_vdev_id = (((255 as i32)) as u8);
        if cds_is_fw_down() {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: firmware is down, scan cmd cannot be processed\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_scan\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_scan\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        if (__wlan_hdd_validate_vdev_id((*(link_info)).vdev_id, ((b"__wlan_hdd_cfg80211_scan\0".as_ptr()) as *const u8))) != 0 {
            return ((22 as i32)).wrapping_neg();
        }
        status = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_scan\0".as_ptr()) as *const u8));
        if (((0 as i32)) != (status)) {
            return status;
        }
        qdf_mtrace((((51 as i32)) as u32), (((51 as i32)) as u32), (((44 as i32)) as u16), (*(link_info)).vdev_id, (*(request)).n_channels);
        if (!(sme_is_session_id_valid((*(hdd_ctx)).mac_handle, (((*(link_info)).vdev_id) as u32)))) {
            return ((22 as i32)).wrapping_neg();
        }
        qdf_status = ucfg_mlme_get_self_recovery((*(hdd_ctx)).psoc, (((&raw mut (self_recovery))) as *mut bool));
        if (((0 as u32)) != (qdf_status)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get self recovery ini config\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_scan\0".as_ptr()) as *const u8));
            return ((5 as i32)).wrapping_neg();
        }
        if (((!(wlan_dp_is_local_pkt_capture_active((*(hdd_ctx)).psoc)))) && ((((policy_mgr_is_sta_mon_concurrency((*(hdd_ctx)).psoc)) as i32)) != 0)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STA + MON exist, STA scan is not allowed\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_scan\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        enable_connected_scan = ucfg_scan_is_connected_scan_enabled((*(hdd_ctx)).psoc);
        if (((!(enable_connected_scan))) && ((((hdd_cm_is_vdev_associated(link_info)) as i32)) != 0)) {
            qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: enable_connected_scan is false, Aborting scan\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_scan\0".as_ptr()) as *const u8));
            if (wlan_hdd_enqueue_blocked_scan_request(dev, request, source)) != 0 {
                return ((11 as i32)).wrapping_neg();
            }
            schedule_work((((&raw mut (*(adapter)).scan_block_work)) as *mut work_struct));
            return (0 as i32);
        }
        if (((((((((11 as i32)) as u32)) == ((*(adapter)).device_mode))) || ((((((6 as i32)) as u32)) == ((*(adapter)).device_mode))))) || ((((((17 as i32)) as u32)) == ((*(adapter)).device_mode)))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Scan not supported for %s\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_scan\0".as_ptr()) as *const u8), qdf_opmode_str((*(adapter)).device_mode));
            return ((22 as i32)).wrapping_neg();
        }
        scan_info = (((&raw mut (*(adapter)).scan_info)) as *mut hdd_scan_info);
        con_sap_adapter = hdd_get_con_sap_adapter(adapter, ((1 as i32)) != 0);
        if !(con_sap_adapter).is_null() {
            ap_ctx = (((&raw mut ((*((*(con_sap_adapter)).deflink)).session).ap)) as *mut hdd_ap_ctx);
            con_dfs_ch_freq = ((*(ap_ctx)).sap_config).chan_freq;
            con_dfs_ch_width = (((*(ap_ctx)).sap_config).ch_params).ch_width;
            if ((con_dfs_ch_freq) == ((0 as u32))) {
                con_dfs_ch_freq = (*(ap_ctx)).operating_chan_freq;
            }
            if (((((!(policy_mgr_is_hw_dbs_capable((*(hdd_ctx)).psoc)))) && ((!(policy_mgr_is_sta_present_on_freq((*(hdd_ctx)).psoc, (((&raw mut (dfs_sta_vdev_id))) as *mut u8), con_dfs_ch_freq, (((&raw mut (dfs_sta_ch_width))) as *mut u32))))))) && ((((((wlan_reg_is_dfs_for_freq((*(hdd_ctx)).pdev, con_dfs_ch_freq)) as i32)) != 0) || ((((((wlan_reg_is_5ghz_ch_freq(con_dfs_ch_freq)) as i32)) != 0) && (((con_dfs_ch_width) == ((((3 as i32)) as u32))))))))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ##In DFS Master mode. Scan aborted\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_scan\0".as_ptr()) as *const u8));
                if (wlan_hdd_enqueue_blocked_scan_request(dev, request, source)) != 0 {
                    return ((11 as i32)).wrapping_neg();
                }
                schedule_work((((&raw mut (*(adapter)).scan_block_work)) as *mut work_struct));
                return (0 as i32);
            }
        }
        if hdd_is_connection_in_progress((((&raw mut (curr_vdev_id))) as *mut u8), (((&raw mut (curr_reason))) as *mut u32)) {
            { let __old = scan_ebusy_cnt; let __nv = (__old).wrapping_add(1); scan_ebusy_cnt = __nv; __old };
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Scan not allowed. scan_ebusy_cnt: %d Session %d Reason %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_scan\0".as_ptr()) as *const u8), scan_ebusy_cnt, ((curr_vdev_id) as i32), curr_reason);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            if (((((((((*(hdd_ctx)).last_scan_reject_vdev_id) as i32)) != (((curr_vdev_id) as i32)))) || ((((*(hdd_ctx)).last_scan_reject_reason) != (curr_reason))))) || ((!(((*(hdd_ctx)).last_scan_reject_timestamp) != 0)))) {
                (*(hdd_ctx)).last_scan_reject_vdev_id = curr_vdev_id;
                (*(hdd_ctx)).last_scan_reject_reason = curr_reason;
                (*(hdd_ctx)).last_scan_reject_timestamp = ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add(msecs_to_jiffies((((300000 as i32)) as u32))));
                (*(hdd_ctx)).scan_reject_cnt = (0 as u8);
            } else {
                { let __lp = ((&raw mut (*(hdd_ctx)).scan_reject_cnt)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                if (((((((*(hdd_ctx)).scan_reject_cnt) as i32)) >= ((15 as i32)))) && ((((qdf_system_time_after(core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64), (*(hdd_ctx)).last_scan_reject_timestamp)) as i32)) != 0)) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scan reject threshold reached Session %d Reason %d count %d reject timestamp %lu jiffies %lu\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_scan\0".as_ptr()) as *const u8), ((curr_vdev_id) as i32), curr_reason, (((*(hdd_ctx)).scan_reject_cnt) as i32), (*(hdd_ctx)).last_scan_reject_timestamp, core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64));
                    (*(hdd_ctx)).last_scan_reject_timestamp = (0 as u64);
                    (*(hdd_ctx)).scan_reject_cnt = (0 as u8);
                    if cds_is_fatal_event_enabled() {
                        cds_flush_logs((((1 as i32)) as u32), (((2 as i32)) as u32), (((11 as i32)) as u32), ((0 as i32)) != 0, self_recovery);
                    } else {
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Triggering SSR due to scan stuck\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_scan\0".as_ptr()) as *const u8));
                        __cds_trigger_recovery((((5 as i32)) as u32), ((b"__wlan_hdd_cfg80211_scan\0".as_ptr()) as *const u8), (((603 as i32)) as u32));
                    }
                }
            }
            return ((16 as i32)).wrapping_neg();
        }
        hdd_init_scan_reject_params(hdd_ctx);
        if (((((*(adapter)).device_mode) == ((((1 as i32)) as u32)))) && ((((wlan_hdd_sap_skip_scan_check(hdd_ctx, request)) as i32)) != 0)) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"sap scan skipped\0".as_ptr()) as *const u8));
            if (wlan_hdd_enqueue_blocked_scan_request(dev, request, source)) != 0 {
                return ((11 as i32)).wrapping_neg();
            }
            schedule_work((((&raw mut (*(adapter)).scan_block_work)) as *mut work_struct));
            return (0 as i32);
        }
        (params).source = source;
        ((params).default_ie).len = (0 as u32);
        if ((*(request)).ie_len) != 0 {
            if (((*(request)).ie_len) > ((((2048 as i32)) as u64))) {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"Invalid ie_len: %zu\0".as_ptr()) as *const u8), (*(request)).ie_len);
                return ((22 as i32)).wrapping_neg();
            }
            memset((((((&raw mut (*(scan_info)).scan_add_ie)) as *mut sSirAddie)) as *mut core::ffi::c_void), (0 as i32), (2052u64));
            memcpy((((((&raw mut ((*(scan_info)).scan_add_ie).addIEdata)) as *mut u8)) as *mut core::ffi::c_void), (((*(request)).ie) as *const core::ffi::c_void), (*(request)).ie_len);
            ((*(scan_info)).scan_add_ie).length = (((*(request)).ie_len) as u16);
            wlan_hdd_update_scan_ies(adapter, scan_info, (((&raw mut ((*(scan_info)).scan_add_ie).addIEdata)) as *mut u8), (((&raw mut ((*(scan_info)).scan_add_ie).length)) as *mut u16));
        } else {
            if ((!((*(scan_info)).default_scan_ies).is_null()) && (((((*(scan_info)).default_scan_ies_len) as i32)) != 0)) {
                qdf_mem_copy((((((&raw mut ((*(scan_info)).scan_add_ie).addIEdata)) as *mut u8)) as *mut core::ffi::c_void), (((*(scan_info)).default_scan_ies) as *const core::ffi::c_void), (((*(scan_info)).default_scan_ies_len) as u32));
                ((*(scan_info)).scan_add_ie).length = (*(scan_info)).default_scan_ies_len;
                ((params).default_ie).ptr = ((__qdf_mem_malloc((((*(scan_info)).default_scan_ies_len) as u64), ((b"__wlan_hdd_cfg80211_scan\0".as_ptr()) as *const u8), (((649 as i32)) as u32))) as *mut u8);
                if !(((params).default_ie).ptr).is_null() {
                    qdf_mem_copy(((((params).default_ie).ptr) as *mut core::ffi::c_void), (((*(scan_info)).default_scan_ies) as *const core::ffi::c_void), (((*(scan_info)).default_scan_ies_len) as u32));
                    ((params).default_ie).len = (((*(scan_info)).default_scan_ies_len) as u32);
                }
            }
        }
        if (((((((((2 as i32)) as u32)) == ((*(adapter)).device_mode))) || ((((((7 as i32)) as u32)) == ((*(adapter)).device_mode))))) && ((!(ucfg_nan_is_sta_p2p_ndp_supported((*(hdd_ctx)).psoc))))) {
            ucfg_nan_disable_concurrency((*(hdd_ctx)).psoc);
        }
        if (((((*(adapter)).device_mode) == ((((7 as i32)) as u32)))) && ((((ucfg_p2p_is_sta_vdev_usage_allowed_for_p2p_dev((*(hdd_ctx)).psoc)) as i32)) != 0)) {
            (params).opmode = (((7 as i32)) as u32);
            sta_vdev_id = ucfg_p2p_psoc_priv_get_sta_vdev_id((*(hdd_ctx)).psoc);
            vdev = wlan_hdd_get_sta_vdev_for_p2p_dev((*(hdd_ctx)).psoc, sta_vdev_id, (((79 as i32)) as u32));
        } else {
            vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((79 as i32)) as u32), ((b"__wlan_hdd_cfg80211_scan\0".as_ptr()) as *const u8));
        }
        if (!(!(vdev).is_null())) {
            status = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        if (((((((((*(request)).n_ssids) == ((1 as i32)))) && (!((*(request)).ssids).is_null()))) && (((((((*((*(request)).ssids).wrapping_offset(((0 as i32)) as isize))).ssid_len) as i32)) > ((7 as i32)))))) && ((!((qdf_mem_cmp((((((((*(request)).ssids).wrapping_offset(((0 as i32)) as isize))) as *mut cfg80211_ssid)) as *const core::ffi::c_void), ((b"DIRECT-\0".as_ptr()) as *const core::ffi::c_void), (((7 as i32)) as u64))) != 0)))) {
            ucfg_p2p_status_scan(vdev);
        }
        if (((*(adapter)).device_mode) == ((((1 as i32)) as u32))) {
            (params).priority = (((3 as i32)) as u32);
        } else {
            (params).priority = (((5 as i32)) as u32);
        }
        status = ((ucfg_mlme_get_scan_probe_unicast_ra((*(hdd_ctx)).psoc, (((&raw mut (params).scan_probe_unicast_ra)) as *mut bool))) as i32);
        if (((0 as i32)) != (status)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get unicast probe req ra cfg\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_scan\0".as_ptr()) as *const u8));
        }
        (params).mld_id = ucfg_mlme_get_eht_mld_id((*(hdd_ctx)).psoc);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"MLD ID: %d\0".as_ptr()) as *const u8), (((params).mld_id) as i32));
        if cds_is_10_mhz_enabled() {
            (params).half_rate = ((1 as i32)) != 0;
        }
        if cds_is_5_mhz_enabled() {
            (params).quarter_rate = ((1 as i32)) != 0;
        }
        status = wlan_cfg80211_scan(vdev, request, (((&raw mut (params))) as *mut scan_params));
        __hdd_objmgr_put_vdev_by_user(vdev, (((79 as i32)) as u32), ((b"__wlan_hdd_cfg80211_scan\0".as_ptr()) as *const u8));
    } // label: error
    if !(((params).default_ie).ptr).is_null() {
        __qdf_mem_free(((((params).default_ie).ptr) as *mut core::ffi::c_void));
    }
    return status;
    0 as i32
}

// source line 733
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_scan(mut wiphy: *mut wiphy, mut request: *mut cfg80211_scan_request) -> i32 {
    let mut errno: i32 = 0 as i32;
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut dev: *mut net_device = (*((*(request)).wdev)).netdev;
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    errno = __osif_vdev_sync_op_start((*((*(request)).wdev)).netdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_cfg80211_scan\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_scan((*(adapter)).deflink, wiphy, request, (0 as u8));
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_cfg80211_scan\0".as_ptr()) as *const u8));
    return errno;
}

// source line 762
unsafe extern "C" fn wlan_hdd_get_rates(mut wiphy: *mut wiphy, mut band: u32, mut rates: *const u8, mut rate_count: u32) -> u32 {
    let mut j: u32 = 0 as u32;
    let mut count: u32 = 0 as u32;
    let mut rate_bitmap: u32 = (0 as u32);
    let mut rate: u32 = 0 as u32;
    let mut found: bool = false;
    {
        count = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }; }
            if !(((count) < (rate_count))) { break '__kf_loop_1; }
            rate = (((((((((*(rates).wrapping_offset((count) as isize))) as i32)) & ((127 as i32)))).wrapping_mul((5 as i32)))) as u32);
            found = ((0 as i32)) != 0;
            {
                j = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((((*((*((((&raw mut (*(wiphy)).bands)) as *mut *mut ieee80211_supported_band)).wrapping_offset((band) as isize)))).n_bitrates) as u32)))) { break '__kf_loop_2; }
                    if ((((((*((*((*((((&raw mut (*(wiphy)).bands)) as *mut *mut ieee80211_supported_band)).wrapping_offset((band) as isize)))).bitrates).wrapping_offset((j) as isize))).bitrate) as u32)) == (rate)) {
                        found = ((1 as i32)) != 0;
                        { let __old = rate_bitmap; let __nv = (__old | ((((((1 as i32)) << ((j) as u32))) as u32))); rate_bitmap = __nv; __nv };
                        break '__kf_loop_2;
                    }
                }
            }
            if (!(found)) {
                return (0 as u32);
            }
        }
    }
    return rate_bitmap;
}

// source line 794
unsafe extern "C" fn wlan_hdd_send_scan_start_event(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut cookie: u64) -> i32 {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut ret: i32 = 0 as i32;
    let mut index: u32 = (((21 as i32)) as u32);
    skb = cfg80211_vendor_cmd_alloc_reply_skb(wiphy, (((28 as u64)) as i32));
    if (!(!(skb).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  reply skb alloc failed\0".as_ptr()) as *const u8), ((b"wlan_hdd_send_scan_start_event\0".as_ptr()) as *const u8));
        return ((12 as i32)).wrapping_neg();
    }
    if (hdd_wlan_nla_put_u64(skb, (7 as i32), cookie)) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla put fail\0".as_ptr()) as *const u8), ((b"wlan_hdd_send_scan_start_event\0".as_ptr()) as *const u8));
        kfree_skb(skb);
        return ((22 as i32)).wrapping_neg();
    }
    ret = cfg80211_vendor_cmd_reply(skb);
    skb = cfg80211_vendor_event_alloc(wiphy, wdev, (((28 as u64)) as i32), ((index) as i32), (3264 as u32));
    if (!(!(skb).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: skb alloc failed\0".as_ptr()) as *const u8), ((b"wlan_hdd_send_scan_start_event\0".as_ptr()) as *const u8));
        return ((12 as i32)).wrapping_neg();
    }
    if (hdd_wlan_nla_put_u64(skb, (7 as i32), cookie)) != 0 {
        kfree_skb(skb);
        return ((22 as i32)).wrapping_neg();
    }
    cfg80211_vendor_event(skb, (3264 as u32));
    return ret;
}

// source line 849
#[inline(always)]
unsafe extern "C" fn wlan_hdd_copy_bssid(mut request: *mut cfg80211_scan_request, mut bssid: *mut u8) {
    qdf_mem_copy((((((&raw mut (*(request)).bssid)) as *mut u8)) as *mut core::ffi::c_void), ((bssid) as *const core::ffi::c_void), (((6 as i32)) as u32));
}

// source line 861
unsafe extern "C" fn hdd_process_vendor_acs_response(mut adapter: *mut hdd_adapter) {
    let mut vendor_acs_timer: *mut qdf_mc_timer_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mc_timer_s);
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*((*(adapter)).deflink)).link_flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (*((*(adapter)).deflink)).link_flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (*((*(adapter)).deflink)).link_flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        return;
    }
    vendor_acs_timer = (((&raw mut (((*((*(adapter)).deflink)).session).ap).vendor_acs_timer)) as *mut qdf_mc_timer_s);
    if (((((21 as i32)) as u32)) == (qdf_mc_timer_get_current_state(vendor_acs_timer))) {
        qdf_mc_timer_stop(vendor_acs_timer);
    }
}

// source line 892
unsafe extern "C" fn wlan_hdd_vendor_scan_random_attr(mut wiphy: *mut wiphy, mut request: *mut cfg80211_scan_request, mut adapter: *mut hdd_adapter, mut tb: *mut *mut nlattr) -> i32 {
    let mut i: u32 = 0 as u32;
    let mut len: i32 = (6 as i32);
    if (!(((((*(request)).flags) & ((((8 as i32)) as u32)))) != 0)) {
        return (0 as i32);
    }
    if (((!(((((*(wiphy)).features) & ((536870912 as u32)))) != 0))) || ((((hdd_cm_is_vdev_connected((*(adapter)).deflink)) as i32)) != 0)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SCAN RANDOMIZATION not supported\0".as_ptr()) as *const u8), ((b"wlan_hdd_vendor_scan_random_attr\0".as_ptr()) as *const u8));
        return ((95 as i32)).wrapping_neg();
    }
    if (((!(!((*(tb).wrapping_offset(((9 as i32)) as isize))).is_null()))) && ((!(!((*(tb).wrapping_offset(((10 as i32)) as isize))).is_null())))) {
        qdf_mem_zero((((((&raw mut (*(request)).mac_addr)) as *mut u8)) as *mut core::ffi::c_void), ((len) as u32));
        qdf_mem_zero((((((&raw mut (*(request)).mac_addr_mask)) as *mut u8)) as *mut core::ffi::c_void), ((len) as u32));
        (*((((&raw mut (*(request)).mac_addr)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((2 as i32)) as u8);
        (*((((&raw mut (*(request)).mac_addr_mask)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((3 as i32)) as u8);
        return (0 as i32);
    }
    if (((!(!((*(tb).wrapping_offset(((9 as i32)) as isize))).is_null()))) || ((!(!((*(tb).wrapping_offset(((10 as i32)) as isize))).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((((((nla_len((((*(tb).wrapping_offset(((9 as i32)) as isize))) as *const nlattr))) as i32)) != (len))) || (((((nla_len((((*(tb).wrapping_offset(((10 as i32)) as isize))) as *const nlattr))) as i32)) != (len)))) {
        return ((22 as i32)).wrapping_neg();
    }
    qdf_mem_copy((((((&raw mut (*(request)).mac_addr)) as *mut u8)) as *mut core::ffi::c_void), ((nla_data((((*(tb).wrapping_offset(((9 as i32)) as isize))) as *const nlattr))) as *const core::ffi::c_void), ((len) as u32));
    qdf_mem_copy((((((&raw mut (*(request)).mac_addr_mask)) as *mut u8)) as *mut core::ffi::c_void), ((nla_data((((*(tb).wrapping_offset(((10 as i32)) as isize))) as *const nlattr))) as *const core::ffi::c_void), ((len) as u32));
    if (((!(cds_is_group_addr((((&raw mut (*(request)).mac_addr_mask)) as *mut u8))))) || ((((cds_is_group_addr((((&raw mut (*(request)).mac_addr)) as *mut u8))) as i32)) != 0)) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((6 as i32)) as u32)))) { break '__kf_loop_1; }
            { let __lp = ((((((&raw mut (*(request)).mac_addr)) as *mut u8)).wrapping_offset((i) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old & ((((((*((((&raw mut (*(request)).mac_addr_mask)) as *mut u8)).wrapping_offset((i) as isize))) as i32)) as u8))); *__lp = __nv; __nv };
        }
    }
    return (0 as i32);
}

// source line 980
unsafe extern "C" fn __wlan_hdd_cfg80211_vendor_scan(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut tb: [*mut nlattr; 17] = core::mem::zeroed::<[*mut nlattr; 17]>();
    let mut request: *mut cfg80211_scan_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cfg80211_scan_request);
    let mut attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut band: u32 = 0 as u32;
    let mut n_channels: u32 = 0 as u32;
    let mut n_ssid: u32 = 0 as u32;
    let mut count: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut tmp: i32 = 0 as i32;
    let mut len: u64 = 0 as u64;
    let mut ie_len: u64 = 0 as u64;
    let mut chan: *mut ieee80211_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_channel);
    let mut chan_ptr: *mut *mut ieee80211_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut ieee80211_channel);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut ret: i32 = 0 as i32;
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut link_id: i32 = 0 as i32;
    let mut ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ssid_length: i32 = 0 as i32;
    '__lbl_error: {
        request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cfg80211_scan_request);
        n_channels = (0 as u32);
        n_ssid = (0 as u32);
        ie_len = (0 as u64);
        hdd_ctx = ((wiphy_priv(wiphy)) as *mut hdd_context);
        adapter = ((netdev_priv((((*(wdev)).netdev) as *const net_device))) as *mut hdd_adapter);
        link_id = ((1 as i32)).wrapping_neg();
        ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*((*(wdev)).netdev)).name)) as *mut u8));
        if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_vendor_scan\0".as_ptr()) as *const u8));
            return ((1 as i32)).wrapping_neg();
        }
        ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_vendor_scan\0".as_ptr()) as *const u8));
        if (ret) != 0 {
            if ((ret) == (((11 as i32)).wrapping_neg())) {
                return ((16 as i32)).wrapping_neg();
            }
            return ret;
        }
        if (wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (16 as i32), ((data) as *const nlattr), data_len, (((&raw const (scan_policy))) as *const nla_policy))) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid ATTR\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_vendor_scan\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))).is_null() {
            {
                { { let __v: *mut nlattr = ((nla_data((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))) as *const nlattr))) as *mut nlattr); attr = __v; __v }; { let __v: i32 = ((nla_len((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))) as *const nlattr))) as i32); tmp = __v; __v } };
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut nlattr = nla_next(((attr) as *const nlattr), (((&raw mut (tmp))) as *mut i32)); attr = __v; __v }; }
                    if !((nla_ok(((attr) as *const nlattr), tmp)) != 0) { break '__kf_loop_1; }
                    { let __old = n_channels; let __nv = (__old).wrapping_add(1); n_channels = __nv; __old };
                }
            }
        } else {
            {
                band = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = band; let __nv = (__old).wrapping_add(1); band = __nv; __old }; }
                    if !(((band) < ((((6 as i32)) as u32)))) { break '__kf_loop_2; }
                    if !((*((((&raw mut (*(wiphy)).bands)) as *mut *mut ieee80211_supported_band)).wrapping_offset((band) as isize))).is_null() {
                        { let __old = n_channels; let __nv = __old.wrapping_add((((*((*((((&raw mut (*(wiphy)).bands)) as *mut *mut ieee80211_supported_band)).wrapping_offset((band) as isize)))).n_channels) as u32)); n_channels = __nv; __nv };
                    }
                }
            }
        }
        if ((n_channels) > ((((102 as i32)) as u32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Exceed max number of channels: %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_vendor_scan\0".as_ptr()) as *const u8), n_channels);
            return ((22 as i32)).wrapping_neg();
        }
        if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((3 as i32)) as isize))).is_null() {
            {
                { { let __v: *mut nlattr = ((nla_data((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((3 as i32)) as isize))) as *const nlattr))) as *mut nlattr); attr = __v; __v }; { let __v: i32 = ((nla_len((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((3 as i32)) as isize))) as *const nlattr))) as i32); tmp = __v; __v } };
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __v: *mut nlattr = nla_next(((attr) as *const nlattr), (((&raw mut (tmp))) as *mut i32)); attr = __v; __v }; }
                    if !((nla_ok(((attr) as *const nlattr), tmp)) != 0) { break '__kf_loop_3; }
                    { let __old = n_ssid; let __nv = (__old).wrapping_add(1); n_ssid = __nv; __old };
                }
            }
        }
        if (((((10 as i32)) as u32)) < (n_ssid)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Exceed max number of SSID: %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_vendor_scan\0".as_ptr()) as *const u8), n_ssid);
            return ((22 as i32)).wrapping_neg();
        }
        if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))).is_null() {
            ie_len = ((nla_len((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))) as *const nlattr))) as u64);
        }
        len = (((((((136u64)).wrapping_add((((33u64)).wrapping_mul(((n_ssid) as u64)))))).wrapping_add((((8u64)).wrapping_mul(((n_channels) as u64)))))).wrapping_add(ie_len));
        request = ((__qdf_mem_malloc(len, ((b"__wlan_hdd_cfg80211_vendor_scan\0".as_ptr()) as *const u8), (((1055 as i32)) as u32))) as *mut cfg80211_scan_request);
        if (!(!(request).is_null())) {
            break '__lbl_error;
        }
        ptr = (((request) as *mut u8)).wrapping_offset(((136 as u64)) as isize);
        chan_ptr = ((ptr) as *mut *mut ieee80211_channel);
        if (n_ssid) != 0 {
            (*(request)).ssids = (((ptr).wrapping_offset(((((8u64)).wrapping_mul(((n_channels) as u64)))) as isize)) as *mut cfg80211_ssid);
        }
        (*(request)).n_ssids = ((n_ssid) as i32);
        if (ie_len) != 0 {
            if !((*(request)).ssids).is_null() {
                (*(request)).ie = ((((((*(request)).ssids) as *mut u8)).wrapping_offset(((((33u64)).wrapping_mul(((n_ssid) as u64)))) as isize)) as *const u8);
            } else {
                (*(request)).ie = (((ptr).wrapping_offset(((((8u64)).wrapping_mul(((n_channels) as u64)))) as isize)) as *const u8);
            }
        }
        (*(request)).ie_len = ie_len;
        count = (0 as u32);
        if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))).is_null() {
            {
                { { let __v: *mut nlattr = ((nla_data((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))) as *const nlattr))) as *mut nlattr); attr = __v; __v }; { let __v: i32 = ((nla_len((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))) as *const nlattr))) as i32); tmp = __v; __v } };
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __v: *mut nlattr = nla_next(((attr) as *const nlattr), (((&raw mut (tmp))) as *mut i32)); attr = __v; __v }; }
                    if !((nla_ok(((attr) as *const nlattr), tmp)) != 0) { break '__kf_loop_4; }
                    if ((((nla_len(((attr) as *const nlattr))) as u64)) != ((4u64))) {
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: len is not correct for frequency %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_vendor_scan\0".as_ptr()) as *const u8), count);
                        break '__lbl_error;
                    }
                    chan = ieee80211_get_channel(wiphy, ((nla_get_u32(((attr) as *const nlattr))) as i32));
                    if (!(!(chan).is_null())) {
                        break '__lbl_error;
                    }
                    if ((((*(chan)).flags) & ((((1 as i32)) as u32)))) != 0 {
                        continue '__kf_loop_4;
                    }
                    (*((chan_ptr).wrapping_offset((count) as isize))) = chan;
                    { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
                }
            }
        } else {
            {
                band = (0 as u32);
                let mut __kf_first_5: bool = true;
                '__kf_loop_5: loop {
                    if __kf_first_5 { __kf_first_5 = false; } else { { let __old = band; let __nv = (__old).wrapping_add(1); band = __nv; __old }; }
                    if !(((band) < ((((6 as i32)) as u32)))) { break '__kf_loop_5; }
                    if (!(!((*((((&raw mut (*(wiphy)).bands)) as *mut *mut ieee80211_supported_band)).wrapping_offset((band) as isize))).is_null())) {
                        continue '__kf_loop_5;
                    }
                    {
                        j = (0 as u32);
                        let mut __kf_first_6: bool = true;
                        '__kf_loop_6: loop {
                            if __kf_first_6 { __kf_first_6 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                            if !(((j) < ((((*((*((((&raw mut (*(wiphy)).bands)) as *mut *mut ieee80211_supported_band)).wrapping_offset((band) as isize)))).n_channels) as u32)))) { break '__kf_loop_6; }
                            chan = (((((*((*((((&raw mut (*(wiphy)).bands)) as *mut *mut ieee80211_supported_band)).wrapping_offset((band) as isize)))).channels).wrapping_offset((j) as isize))) as *mut ieee80211_channel);
                            if ((((*(chan)).flags) & ((((1 as i32)) as u32)))) != 0 {
                                continue '__kf_loop_6;
                            }
                            (*((chan_ptr).wrapping_offset((count) as isize))) = chan;
                            { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
                        }
                    }
                }
            }
        }
        if (!((count) != 0)) {
            break '__lbl_error;
        }
        (*(request)).n_channels = count;
        count = (0 as u32);
        if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((3 as i32)) as isize))).is_null() {
            {
                { { let __v: *mut nlattr = ((nla_data((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((3 as i32)) as isize))) as *const nlattr))) as *mut nlattr); attr = __v; __v }; { let __v: i32 = ((nla_len((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((3 as i32)) as isize))) as *const nlattr))) as i32); tmp = __v; __v } };
                let mut __kf_first_7: bool = true;
                '__kf_loop_7: loop {
                    if __kf_first_7 { __kf_first_7 = false; } else { { let __v: *mut nlattr = nla_next(((attr) as *const nlattr), (((&raw mut (tmp))) as *mut i32)); attr = __v; __v }; }
                    if !((nla_ok(((attr) as *const nlattr), tmp)) != 0) { break '__kf_loop_7; }
                    ssid_length = ((nla_len(((attr) as *const nlattr))) as i32);
                    if ((((ssid_length) > ((32 as i32)))) || (((ssid_length) < ((0 as i32))))) {
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SSID Len %d is not correct for network %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_vendor_scan\0".as_ptr()) as *const u8), ssid_length, count);
                        break '__lbl_error;
                    }
                    ((*((*(request)).ssids).wrapping_offset((count) as isize))).ssid_len = ((ssid_length) as u8);
                    memcpy((((((&raw mut ((*((*(request)).ssids).wrapping_offset((count) as isize))).ssid)) as *mut u8)) as *mut core::ffi::c_void), ((nla_data(((attr) as *const nlattr))) as *const core::ffi::c_void), ((ssid_length) as u64));
                    { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
                }
            }
        }
        if (ie_len) != 0 {
            nla_memcpy((((*(request)).ie) as *mut core::ffi::c_void), (((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))) as *const nlattr), ((ie_len) as i32));
        }
        {
            count = (0 as u32);
            let mut __kf_first_8: bool = true;
            '__kf_loop_8: loop {
                if __kf_first_8 { __kf_first_8 = false; } else { { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }; }
                if !(((count) < ((((6 as i32)) as u32)))) { break '__kf_loop_8; }
                if !((*((((&raw mut (*(wiphy)).bands)) as *mut *mut ieee80211_supported_band)).wrapping_offset((count) as isize))).is_null() {
                    (*((((&raw mut (*(request)).rates)) as *mut u32)).wrapping_offset((count) as isize)) = (((((((1 as i32)) << (((*((*((((&raw mut (*(wiphy)).bands)) as *mut *mut ieee80211_supported_band)).wrapping_offset((count) as isize)))).n_bitrates) as u32))).wrapping_sub((1 as i32)))) as u32);
                }
            }
        }
        if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((4 as i32)) as isize))).is_null() {
            {
                { { let __v: *mut nlattr = ((nla_data((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((4 as i32)) as isize))) as *const nlattr))) as *mut nlattr); attr = __v; __v }; { let __v: i32 = ((nla_len((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((4 as i32)) as isize))) as *const nlattr))) as i32); tmp = __v; __v } };
                let mut __kf_first_9: bool = true;
                '__kf_loop_9: loop {
                    if __kf_first_9 { __kf_first_9 = false; } else { { let __v: *mut nlattr = nla_next(((attr) as *const nlattr), (((&raw mut (tmp))) as *mut i32)); attr = __v; __v }; }
                    if !((nla_ok(((attr) as *const nlattr), tmp)) != 0) { break '__kf_loop_9; }
                    band = ((nla_type(((attr) as *const nlattr))) as u32);
                    if ((band) >= ((((6 as i32)) as u32))) {
                        continue '__kf_loop_9;
                    }
                    if (!(!((*((((&raw mut (*(wiphy)).bands)) as *mut *mut ieee80211_supported_band)).wrapping_offset((band) as isize))).is_null())) {
                        continue '__kf_loop_9;
                    }
                    (*((((&raw mut (*(request)).rates)) as *mut u32)).wrapping_offset((band) as isize)) = wlan_hdd_get_rates(wiphy, band, ((nla_data(((attr) as *const nlattr))) as *const u8), ((nla_len(((attr) as *const nlattr))) as u32));
                }
            }
        }
        if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((6 as i32)) as isize))).is_null() {
            (*(request)).flags = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((6 as i32)) as isize))) as *const nlattr));
            if ((((((*(request)).flags) & ((((1 as i32)) as u32)))) != 0) && ((!(((((*(wiphy)).features) & ((64 as u32)))) != 0)))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: LOW PRIORITY SCAN not supported\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_vendor_scan\0".as_ptr()) as *const u8));
                break '__lbl_error;
            }
            if (wlan_hdd_vendor_scan_random_attr(wiphy, request, adapter, (((&raw mut (tb))) as *mut *mut nlattr))) != 0 {
                break '__lbl_error;
            }
        }
        if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((11 as i32)) as isize))).is_null() {
            if ((((nla_len((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((11 as i32)) as isize))) as *const nlattr))) as i32)) < ((6 as i32))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid bssid length\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_vendor_scan\0".as_ptr()) as *const u8));
                break '__lbl_error;
            }
            wlan_hdd_copy_bssid(request, ((nla_data((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((11 as i32)) as isize))) as *const nlattr))) as *mut u8));
        }
        if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((15 as i32)) as isize))).is_null() {
            link_id = ((nla_get_u8((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((15 as i32)) as isize))) as *const nlattr))) as i32);
        }
        link_info = hdd_get_link_info_by_link_id(adapter, link_id);
        if (!(!(link_info).is_null())) {
            break '__lbl_error;
        }
        hdd_process_vendor_acs_response(adapter);
        if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((5 as i32)) as isize))).is_null() {
            (*(request)).no_cck = (nla_get_flag((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((5 as i32)) as isize))) as *const nlattr))) != 0;
        }
        (*(request)).wdev = wdev;
        (*(request)).wiphy = wiphy;
        (*(request)).scan_start = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
        ret = __wlan_hdd_cfg80211_scan(link_info, wiphy, request, (((1 as i32)) as u8));
        if (((0 as i32)) != (ret)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Scan Failed. Ret = %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_vendor_scan\0".as_ptr()) as *const u8), ret);
            __qdf_mem_free(((request) as *mut core::ffi::c_void));
            return ret;
        }
        ret = wlan_hdd_send_scan_start_event(wiphy, wdev, ((request) as u64));
        return ret;
    } // label: error
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Scan Request Failed\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_vendor_scan\0".as_ptr()) as *const u8));
    __qdf_mem_free(((request) as *mut core::ffi::c_void));
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 1227
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_vendor_scan(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut errno: i32 = 0 as i32;
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    errno = __osif_vdev_sync_op_start((*(wdev)).netdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_cfg80211_vendor_scan\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_vendor_scan(wiphy, wdev, data, data_len);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_cfg80211_vendor_scan\0".as_ptr()) as *const u8));
    return errno;
}

// source line 1256
unsafe extern "C" fn __wlan_hdd_vendor_abort_scan(mut wiphy: *mut wiphy, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut hdd_ctx: *mut hdd_context = ((wiphy_priv(wiphy)) as *mut hdd_context);
    let mut ret: i32 = 0 as i32;
    if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_vendor_abort_scan\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_vendor_abort_scan\0".as_ptr()) as *const u8));
    if (((0 as i32)) != (ret)) {
        return ret;
    }
    return wlan_vendor_abort_scan((*(hdd_ctx)).pdev, data, data_len);
}

// source line 1288
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_vendor_abort_scan(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut errno: i32 = 0 as i32;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*((*(wdev)).netdev)).name)) as *mut u8));
    errno = __osif_vdev_sync_op_start((*(wdev)).netdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_vendor_abort_scan\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_vendor_abort_scan(wiphy, data, data_len);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_vendor_abort_scan\0".as_ptr()) as *const u8));
    return errno;
}

// source line 1307
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_scan_abort(mut link_info: *mut wlan_hdd_link_info) -> i32 {
    let mut hdd_ctx: *mut hdd_context = (*((*(link_info)).adapter)).hdd_ctx;
    wlan_abort_scan((*(hdd_ctx)).pdev, (4294967295 as u32), (((*(link_info)).vdev_id) as u32), (4294967295 as u32), ((1 as i32)) != 0);
    return (0 as i32);
}

// source line 1319
unsafe extern "C" fn __wlan_hdd_cfg80211_fetch_zero_power_scan_report(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut hdd_ctx: *mut hdd_context = ((wiphy_priv(wiphy)) as *mut hdd_context);
    if (((((((5 as i32)) as u32)) == (hdd_get_conparam()))) || ((((((4 as i32)) as u32)) == (hdd_get_conparam())))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM/Monitor mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_fetch_zero_power_scan_report\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((22 as i32)).wrapping_neg();
    }
    if (__wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_fetch_zero_power_scan_report\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    status = wlan_cfg80211_scan_request_cached_scan_report(wiphy, wdev, (*(hdd_ctx)).pdev);
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Failed to get scan report %d\0".as_ptr()) as *const u8), status);
    }
    return qdf_status_to_os_return(status);
}

// source line 1342
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_fetch_zero_power_scan_report(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut errno: i32 = 0 as i32;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*((*(wdev)).netdev)).name)) as *mut u8));
    errno = __osif_vdev_sync_op_start((*(wdev)).netdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_cfg80211_fetch_zero_power_scan_report\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_fetch_zero_power_scan_report(wiphy, wdev);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_cfg80211_fetch_zero_power_scan_report\0".as_ptr()) as *const u8));
    return errno;
}

// source line 1373
unsafe extern "C" fn __wlan_hdd_cfg80211_sched_scan_start(mut wiphy: *mut wiphy, mut dev: *mut net_device, mut request: *mut cfg80211_sched_scan_request) -> i32 {
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut ret: i32 = 0 as i32;
    let mut pno_offload_enabled: bool = false;
    let mut scan_backoff_multiplier: u8 = 0 as u8;
    let mut enable_connected_scan: bool = false;
    let mut curr_mode: u32 = hdd_get_conparam();
    if (((((((5 as i32)) as u32)) == (curr_mode))) || ((((((4 as i32)) as u32)) == (curr_mode)))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM/Monitor mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_sched_scan_start\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((22 as i32)).wrapping_neg();
    }
    if (__wlan_hdd_validate_vdev_id((*((*(adapter)).deflink)).vdev_id, ((b"__wlan_hdd_cfg80211_sched_scan_start\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(adapter)).device_mode) != ((0 as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Sched scans only supported on STA ifaces\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_sched_scan_start\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    hdd_ctx = (*(adapter)).hdd_ctx;
    ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_sched_scan_start\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return ret;
    }
    pno_offload_enabled = ucfg_scan_is_pno_offload_enabled((*(hdd_ctx)).psoc);
    if (!(pno_offload_enabled)) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Pno Offload is not enabled\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    enable_connected_scan = ucfg_scan_is_connected_scan_enabled((*(hdd_ctx)).psoc);
    if (((!(enable_connected_scan))) && ((((hdd_cm_is_vdev_associated((*(adapter)).deflink)) as i32)) != 0)) {
        qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: enable_connected_scan is false, Aborting scan\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_sched_scan_start\0".as_ptr()) as *const u8));
        return ((16 as i32)).wrapping_neg();
    }
    vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((79 as i32)) as u32), ((b"__wlan_hdd_cfg80211_sched_scan_start\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    scan_backoff_multiplier = ucfg_get_scan_backoff_multiplier((*(hdd_ctx)).psoc);
    ret = wlan_cfg80211_sched_scan_start(vdev, request, scan_backoff_multiplier);
    __hdd_objmgr_put_vdev_by_user(vdev, (((79 as i32)) as u32), ((b"__wlan_hdd_cfg80211_sched_scan_start\0".as_ptr()) as *const u8));
    return ret;
}

// source line 1444
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_sched_scan_start(mut wiphy: *mut wiphy, mut dev: *mut net_device, mut request: *mut cfg80211_sched_scan_request) -> i32 {
    let mut errno: i32 = 0 as i32;
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    errno = __osif_vdev_sync_op_start(dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_cfg80211_sched_scan_start\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_sched_scan_start(wiphy, dev, request);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_cfg80211_sched_scan_start\0".as_ptr()) as *const u8));
    return errno;
}

// source line 1463
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_sched_scan_stop(mut dev: *mut net_device) -> i32 {
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut ret: i32 = 0 as i32;
    let mut pno_offload_enabled: bool = false;
    if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"wlan_hdd_sched_scan_stop\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (__wlan_hdd_validate_vdev_id((*((*(adapter)).deflink)).vdev_id, ((b"wlan_hdd_sched_scan_stop\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    hdd_ctx = (*(adapter)).hdd_ctx;
    if (!(!(hdd_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HDD context is Null\0".as_ptr()) as *const u8), ((b"wlan_hdd_sched_scan_stop\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    pno_offload_enabled = ucfg_scan_is_pno_offload_enabled((*(hdd_ctx)).psoc);
    if (!(pno_offload_enabled)) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"PnoOffload is not enabled!!!\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((79 as i32)) as u32), ((b"wlan_hdd_sched_scan_stop\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    ret = wlan_cfg80211_sched_scan_stop(vdev);
    __hdd_objmgr_put_vdev_by_user(vdev, (((79 as i32)) as u32), ((b"wlan_hdd_sched_scan_stop\0".as_ptr()) as *const u8));
    return ret;
}

// source line 1511
unsafe extern "C" fn __wlan_hdd_cfg80211_sched_scan_stop(mut dev: *mut net_device) -> i32 {
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    let mut errno: i32 = 0 as i32;
    let mut curr_mode: u32 = hdd_get_conparam();
    if (((((((5 as i32)) as u32)) == (curr_mode))) || ((((((4 as i32)) as u32)) == (curr_mode)))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM/Monitor mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_sched_scan_stop\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((cds_is_driver_recovering()) as i32)) != 0) || ((((cds_is_driver_in_bad_state()) as i32)) != 0)) {
        qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Recovery in Progress. State: 0x%x Ignore!!!\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_sched_scan_stop\0".as_ptr()) as *const u8), cds_get_driver_state());
        return (0 as i32);
    }
    if cds_is_load_or_unload_in_progress() {
        qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Unload/Load in Progress, state: 0x%x.  Ignore!!!\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_sched_scan_stop\0".as_ptr()) as *const u8), cds_get_driver_state());
        return (0 as i32);
    }
    errno = __hdd_validate_adapter(adapter, ((b"__wlan_hdd_cfg80211_sched_scan_stop\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    if (((*(adapter)).device_mode) != ((0 as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Sched scans only supported on STA ifaces\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_sched_scan_stop\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    errno = __wlan_hdd_validate_context((*(adapter)).hdd_ctx, ((b"__wlan_hdd_cfg80211_sched_scan_stop\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = wlan_hdd_sched_scan_stop(dev);
    return errno;
}

// source line 1592
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_sched_scan_stop(mut wiphy: *mut wiphy, mut dev: *mut net_device, mut reqid: u64) -> i32 {
    let mut errno: i32 = 0 as i32;
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    errno = __osif_vdev_sync_op_start(dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_cfg80211_sched_scan_stop\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_sched_scan_stop(dev);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_cfg80211_sched_scan_stop\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 1632
unsafe extern "C" fn __wlan_hdd_cfg80211_abort_scan(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev) {
    let mut dev: *mut net_device = (*(wdev)).netdev;
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = ((wiphy_priv(wiphy)) as *mut hdd_context);
    let mut ret: i32 = 0 as i32;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*(dev)).name)) as *mut u8));
    if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_abort_scan\0".as_ptr()) as *const u8));
        return;
    }
    if (__wlan_hdd_validate_vdev_id((*((*(adapter)).deflink)).vdev_id, ((b"__wlan_hdd_cfg80211_abort_scan\0".as_ptr()) as *const u8))) != 0 {
        return;
    }
    ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_abort_scan\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return;
    }
    wlan_cfg80211_abort_scan((*(hdd_ctx)).pdev);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 1669
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_abort_scan(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev) {
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut errno: i32 = __osif_psoc_sync_op_start(wiphy_dev(wiphy), (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"wlan_hdd_cfg80211_abort_scan\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return;
    }
    __wlan_hdd_cfg80211_abort_scan(wiphy, wdev);
    __osif_psoc_sync_op_stop(psoc_sync, ((b"wlan_hdd_cfg80211_abort_scan\0".as_ptr()) as *const u8));
}

// source line 1685
unsafe extern "C" fn hdd_scan_flush_cds_recovery_handler() {
    let mut hdd_ctx: *mut hdd_context = ((__cds_get_context((((51 as i32)) as u32), ((b"hdd_scan_flush_cds_recovery_handler\0".as_ptr()) as *const u8))) as *mut hdd_context);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    if (__wlan_hdd_validate_context(hdd_ctx, ((b"hdd_scan_flush_cds_recovery_handler\0".as_ptr()) as *const u8))) != 0 {
        return;
    }
    if (((((*(hdd_ctx)).driver_status) != ((((1 as i32)) as u32)))) || ((!(!((*(hdd_ctx)).psoc).is_null())))) {
        return;
    }
    pdev = wlan_objmgr_get_pdev_by_id((*(hdd_ctx)).psoc, (0 as u8), (((12 as i32)) as u32));
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"hdd_scan_flush_cds_recovery_handler\0".as_ptr()) as *const u8));
        return;
    }
    wlan_cfg80211_cleanup_scan_queue(pdev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device));
    if !(pdev).is_null() {
        wlan_objmgr_pdev_release_ref(pdev, (((12 as i32)) as u32));
    }
}

// source line 1718
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_scan_context_destroy(mut hdd_ctx: *mut hdd_context) {
    cds_unregister_scan_flush_recovery_callback();
}

// source line 1731
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_scan_context_init(mut hdd_ctx: *mut hdd_context) -> i32 {
    cds_register_scan_flush_recovery_callback(Some(hdd_scan_flush_cds_recovery_handler));
    return (0 as i32);
}

