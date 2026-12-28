// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_concurrency_matrix
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_concurrency_matrix.c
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
    pub static wlan_hdd_get_concurrency_matrix_policy: [nla_policy; 4] = unsafe { { let mut __init: [nla_policy; 4] = core::mem::zeroed();
__init[1].r#type = (((3 as i32)) as u8);
__init } };
}
pub use __globals::wlan_hdd_get_concurrency_matrix_policy;

// source line 58
unsafe extern "C" fn __wlan_hdd_cfg80211_get_concurrency_matrix(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut feature_set_matrix: [u32; 8] = { let mut __init: [u32; 8] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut i: u8 = 0 as u8;
    let mut feature_sets: u8 = 0 as u8;
    let mut max_feature_sets: u8 = 0 as u8;
    let mut tb: [*mut nlattr; 4] = core::mem::zeroed::<[*mut nlattr; 4]>();
    let mut reply_skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut skb_len: u32 = (((((16 as u64)) as i32)) as u32);
    let mut hdd_ctx: *mut hdd_context = ((wiphy_priv(wiphy)) as *mut hdd_context);
    let mut ret: i32 = 0 as i32;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*((*(wdev)).netdev)).name)) as *mut u8));
    if ((hdd_get_conparam()) == ((((5 as i32)) as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_get_concurrency_matrix\0".as_ptr()) as *const u8));
        return ((1 as i32)).wrapping_neg();
    }
    ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_get_concurrency_matrix\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return ret;
    }
    if (wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (3 as i32), ((data) as *const nlattr), data_len, (((&raw const (wlan_hdd_get_concurrency_matrix_policy))) as *const nla_policy))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid ATTR\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_get_concurrency_matrix\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Attr max feature set size failed\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_get_concurrency_matrix\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    max_feature_sets = ((nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))) as *const nlattr))) as u8);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Max feature set size: %d\0".as_ptr()) as *const u8), ((max_feature_sets) as i32));
    feature_sets = (0 as u8);
    (*((((&raw mut (feature_set_matrix))) as *mut u32)).wrapping_offset(({ let __old = feature_sets; let __nv = (__old).wrapping_add(1); feature_sets = __nv; __old }) as isize)) = (((9 as i32)) as u32);
    (*((((&raw mut (feature_set_matrix))) as *mut u32)).wrapping_offset(({ let __old = feature_sets; let __nv = (__old).wrapping_add(1); feature_sets = __nv; __old }) as isize)) = (((65 as i32)) as u32);
    feature_sets = (((if ((((feature_sets) as i32)) < (((max_feature_sets) as i32))) { ((feature_sets) as i32) } else { ((max_feature_sets) as i32) })) as u8);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Number of feature sets: %d\0".as_ptr()) as *const u8), ((feature_sets) as i32));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Feature set matrix\0".as_ptr()) as *const u8));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((feature_sets) as i32)))) { break '__kf_loop_1; }
            __qdf_trace_noop((((51 as i32)) as u32), ((b"[%d] 0x%02X\0".as_ptr()) as *const u8), ((i) as i32), (*((((&raw mut (feature_set_matrix))) as *mut u32)).wrapping_offset((i) as isize)));
        }
    }
    { let __old = skb_len; let __nv = __old.wrapping_add((((((4u64)).wrapping_add((((4u64)).wrapping_mul(((feature_sets) as u64)))))) as u32)); skb_len = __nv; __nv };
    reply_skb = cfg80211_vendor_cmd_alloc_reply_skb(wiphy, ((skb_len) as i32));
    if (!(!(reply_skb).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Feature set matrix: buffer alloc fail\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_get_concurrency_matrix\0".as_ptr()) as *const u8));
        return ((12 as i32)).wrapping_neg();
    }
    if (((nla_put_u32(reply_skb, (2 as i32), ((feature_sets) as u32))) != 0) || ((nla_put(reply_skb, (3 as i32), (((((4u64)).wrapping_mul(((feature_sets) as u64)))) as i32), (((((&raw mut (feature_set_matrix))) as *mut u32)) as *const core::ffi::c_void))) != 0)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla put fail\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_get_concurrency_matrix\0".as_ptr()) as *const u8));
        kfree_skb(reply_skb);
        return ((22 as i32)).wrapping_neg();
    }
    return cfg80211_vendor_cmd_reply(reply_skb);
}

// source line 134
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_get_concurrency_matrix(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut errno: i32 = __osif_psoc_sync_op_start(wiphy_dev(wiphy), (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"wlan_hdd_cfg80211_get_concurrency_matrix\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_get_concurrency_matrix(wiphy, wdev, data, data_len);
    __osif_psoc_sync_op_stop(psoc_sync, ((b"wlan_hdd_cfg80211_get_concurrency_matrix\0".as_ptr()) as *const u8));
    return errno;
}

