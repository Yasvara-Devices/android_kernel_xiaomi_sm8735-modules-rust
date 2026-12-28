// ===========================================================================
// LAYER 1: Module Core Logic — wlan_cfg80211_interop_issues_ap
// Source: qcom/opensource/wlan/qcacld-3.0/os_if/interop_issues_ap/src/wlan_cfg80211_interop_issues_ap.c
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
    pub static interop_issues_ap_policy: [nla_policy; 4] = unsafe { { let mut __init: [nla_policy; 4] = core::mem::zeroed();
__init[1].r#type = (((3 as i32)) as u8);
__init[1].len = (((4u64)) as u16);
__init[2].r#type = (((3 as i32)) as u8);
__init[2].len = (((4u64)) as u16);
__init[3].r#type = (((11 as i32)) as u8);
__init[3].validation_type = (((1 as i32)) as u8);
nla_policy::__fld_set_min(&raw mut __init[3], (((6 as i32)) as i16));
nla_policy::__fld_set_max(&raw mut __init[3], (((6 as i32)) as i16));
__init } };
}
pub use __globals::interop_issues_ap_policy;

// source line 61
unsafe extern "C" fn wlan_cfg80211_send_interop_issues_ap_cb(mut data: *mut wlan_interop_issues_ap_event) {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut os_priv: *mut pdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_osif_priv);
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut index: u32 = 0 as u32;
    let mut len: u32 = 0 as u32;
    if (!(!(data).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid result.\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_send_interop_issues_ap_cb\0".as_ptr()) as *const u8));
        return;
    }
    pdev = (*(data)).pdev;
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is null.\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_send_interop_issues_ap_cb\0".as_ptr()) as *const u8));
        return;
    }
    os_priv = wlan_pdev_get_ospriv(pdev);
    if (!(!(os_priv).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: os_priv is null.\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_send_interop_issues_ap_cb\0".as_ptr()) as *const u8));
        return;
    }
    index = (((24 as i32)) as u32);
    len = ((nla_total_size((22 as i32))) as u32);
    skb = cfg80211_vendor_event_alloc((*(os_priv)).wiphy, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wireless_dev), ((len) as i32), ((index) as i32), (3264 as u32));
    if (!(!(skb).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: skb alloc failed\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_send_interop_issues_ap_cb\0".as_ptr()) as *const u8));
        return;
    }
    __qdf_trace_noop((((72 as i32)) as u32), ((b"interop issues ap mac:%pM\0".as_ptr()) as *const u8), (((&raw mut ((*(data)).rap_addr).bytes)) as *mut u8));
    if (nla_put(skb, (3 as i32), (6 as i32), (((((&raw mut ((*(data)).rap_addr).bytes)) as *mut u8)) as *const core::ffi::c_void))) != 0 {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla put fail\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_send_interop_issues_ap_cb\0".as_ptr()) as *const u8));
        kfree_skb(skb);
        return;
    }
    cfg80211_vendor_event(skb, (3264 as u32));
}

// source line 108
unsafe extern "C" fn wlan_interop_issues_ap_register_cbk(mut pdev: *mut wlan_objmgr_pdev) {
    let mut cb: wlan_interop_issues_ap_callbacks = core::mem::zeroed::<wlan_interop_issues_ap_callbacks>();
    (cb).os_if_interop_issues_ap_event_handler = Some(wlan_cfg80211_send_interop_issues_ap_cb);
    ucfg_register_interop_issues_ap_callback(pdev, (((&raw mut (cb))) as *mut wlan_interop_issues_ap_callbacks));
}

// source line 125
unsafe extern "C" fn wlan_parse_interop_issues_ap(mut interop_issues_ap: *mut qdf_mac_addr, mut attr: *mut nlattr) -> i32 {
    let mut tb2: [*mut nlattr; 4] = core::mem::zeroed::<[*mut nlattr; 4]>();
    let mut curr_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut rem: u32 = 0 as u32;
    let mut i: u64 = (0 as u64);
    {
        { { let __v: *mut nlattr = ((nla_data(((attr) as *const nlattr))) as *mut nlattr); curr_attr = __v; __v }; { let __v: u32 = ((nla_len(((attr) as *const nlattr))) as u32); rem = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut nlattr = nla_next(((curr_attr) as *const nlattr), (((((&raw mut (rem))) as *mut u32)) as *mut i32)); curr_attr = __v; __v }; }
            if !((nla_ok(((curr_attr) as *const nlattr), ((rem) as i32))) != 0) { break '__kf_loop_1; }
            if ((i) == ((((20 as i32)) as u64))) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Ignoring excess\0".as_ptr()) as *const u8), ((b"wlan_parse_interop_issues_ap\0".as_ptr()) as *const u8));
                break '__kf_loop_1;
            }
            if (wlan_cfg80211_nla_parse((((&raw mut (tb2))) as *mut *mut nlattr), (3 as i32), ((nla_data(((curr_attr) as *const nlattr))) as *const nlattr), ((nla_len(((curr_attr) as *const nlattr))) as i32), (((&raw const (interop_issues_ap_policy))) as *const nla_policy))) != 0 {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_parse failed\0".as_ptr()) as *const u8), ((b"wlan_parse_interop_issues_ap\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            if (!(!((*((((&raw mut (tb2))) as *mut *mut nlattr)).wrapping_offset(((3 as i32)) as isize))).is_null())) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: attr addr failed\0".as_ptr()) as *const u8), ((b"wlan_parse_interop_issues_ap\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            nla_memcpy((((((&raw mut ((*(interop_issues_ap).wrapping_offset((i) as isize))).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((*((((&raw mut (tb2))) as *mut *mut nlattr)).wrapping_offset(((3 as i32)) as isize))) as *const nlattr), (6 as i32));
            __qdf_trace_noop((((72 as i32)) as u32), ((b"%pM\0".as_ptr()) as *const u8), (((&raw mut ((*(interop_issues_ap).wrapping_offset((i) as isize))).bytes)) as *mut u8));
            { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
        }
    }
    return ((i) as i32);
}

// source line 172
unsafe extern "C" fn __wlan_cfg80211_set_interop_issues_ap_config(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut dev: *mut net_device = (*(wdev)).netdev;
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    let mut tb: [*mut nlattr; 4] = core::mem::zeroed::<[*mut nlattr; 4]>();
    let mut attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut count: u32 = (0 as u32);
    let mut interop_issues_ap: wlan_interop_issues_ap_info = { let mut __init: wlan_interop_issues_ap_info = core::mem::zeroed();
__init.detect_enable = ((0 as i32)) != 0;
__init };
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_cfg80211_set_interop_issues_ap_config\0".as_ptr()) as *const u8));
        return ((1 as i32)).wrapping_neg();
    }
    vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((51 as i32)) as u32), ((b"__wlan_cfg80211_set_interop_issues_ap_config\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev\0".as_ptr()) as *const u8), ((b"__wlan_cfg80211_set_interop_issues_ap_config\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    psoc = wlan_vdev_get_psoc(vdev);
    __hdd_objmgr_put_vdev_by_user(vdev, (((51 as i32)) as u32), ((b"__wlan_cfg80211_set_interop_issues_ap_config\0".as_ptr()) as *const u8));
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid psoc\0".as_ptr()) as *const u8), ((b"__wlan_cfg80211_set_interop_issues_ap_config\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (3 as i32), ((data) as *const nlattr), data_len, (((&raw const (interop_issues_ap_policy))) as *const nla_policy))) != 0 {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid ATTR\0".as_ptr()) as *const u8), ((b"__wlan_cfg80211_set_interop_issues_ap_config\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    attr = (*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize));
    if !(attr).is_null() {
        count = ((wlan_parse_interop_issues_ap((((&raw mut (interop_issues_ap).rap_items)) as *mut qdf_mac_addr), attr)) as u32);
        if ((count) < ((0 as u32))) {
            return ((22 as i32)).wrapping_neg();
        }
    }
    __qdf_trace_noop((((72 as i32)) as u32), ((b"Num of interop issues ap: %d\0".as_ptr()) as *const u8), count);
    (interop_issues_ap).count = count;
    (interop_issues_ap).detect_enable = ((1 as i32)) != 0;
    ucfg_set_interop_issues_ap_config(psoc, (((&raw mut (interop_issues_ap))) as *mut wlan_interop_issues_ap_info));
    return (0 as i32);
}

// source line 234
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_set_interop_issues_ap_config(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut ret: i32 = __osif_psoc_sync_op_start(wiphy_dev(wiphy), (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"wlan_cfg80211_set_interop_issues_ap_config\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return ret;
    }
    ret = __wlan_cfg80211_set_interop_issues_ap_config(wiphy, wdev, data, data_len);
    __osif_psoc_sync_op_stop(psoc_sync, ((b"wlan_cfg80211_set_interop_issues_ap_config\0".as_ptr()) as *const u8));
    return ret;
}

// source line 252
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_init_interop_issues_ap(mut pdev: *mut wlan_objmgr_pdev) {
    let mut fmac: [u8; 6] = { let mut __init: [u8; 6] = core::mem::zeroed();
__init[0] = (((255 as i32)) as u8);
__init[1] = (((255 as i32)) as u8);
__init[2] = (((255 as i32)) as u8);
__init[3] = (((255 as i32)) as u8);
__init[4] = (((255 as i32)) as u8);
__init[5] = (((255 as i32)) as u8);
__init };
    let mut interop_issues_ap: wlan_interop_issues_ap_info = { let mut __init: wlan_interop_issues_ap_info = core::mem::zeroed();
__init.detect_enable = ((0 as i32)) != 0;
__init };
    let mut data: wlan_interop_issues_ap_event = core::mem::zeroed::<wlan_interop_issues_ap_event>();
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Operation not supported in FTM mode\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_init_interop_issues_ap\0".as_ptr()) as *const u8));
        return;
    }
    wlan_interop_issues_ap_register_cbk(pdev);
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid psoc\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_init_interop_issues_ap\0".as_ptr()) as *const u8));
        return;
    }
    (interop_issues_ap).detect_enable = ((1 as i32)) != 0;
    ucfg_set_interop_issues_ap_config(psoc, (((&raw mut (interop_issues_ap))) as *mut wlan_interop_issues_ap_info));
    (data).pdev = pdev;
    qdf_mem_copy((((((&raw mut ((data).rap_addr).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (fmac))) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    wlan_cfg80211_send_interop_issues_ap_cb((((&raw mut (data))) as *mut wlan_interop_issues_ap_event));
}

