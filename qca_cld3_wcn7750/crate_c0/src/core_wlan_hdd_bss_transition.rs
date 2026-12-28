// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_bss_transition
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_bss_transition.c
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
    pub static btm_params_policy: [nla_policy; 46] = unsafe { { let mut __init: [nla_policy; 46] = core::mem::zeroed();
__init[36].r#type = (((1 as i32)) as u8);
__init[37].r#type = (((8 as i32)) as u8);
__init[37].nested_policy = (((&raw const (btm_cand_list_policy))) as *const nla_policy);
__init[37].len = (((2 as u64)) as u16);
__init } };
    #[unsafe(no_mangle)]
    pub static btm_cand_list_policy: [nla_policy; 3] = unsafe { { let mut __init: [nla_policy; 3] = core::mem::zeroed();
__init[1].len = (((6 as i32)) as u16);
__init[2].r#type = (((3 as i32)) as u8);
__init } };
}
pub use __globals::btm_params_policy;
pub use __globals::btm_cand_list_policy;

// source line 41
unsafe extern "C" fn wlan_hdd_is_bt_in_progress(mut hdd_ctx: *mut hdd_context) -> bool {
    if (((((hdd_context::__bf_get_bt_a2dp_active(((hdd_ctx) as *const hdd_context))) as i32)) != 0) || ((((hdd_context::__bf_get_bt_vo_active(((hdd_ctx) as *const hdd_context))) as i32)) != 0)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 57
unsafe extern "C" fn wlan_hdd_fill_btm_resp(mut reply_skb: *mut sk_buff, mut info: *mut bss_candidate_info, mut index: i32) -> i32 {
    let mut attr: *mut nlattr = nla_nest_start(reply_skb, index);
    if (!(!(attr).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_nest_start failed\0".as_ptr()) as *const u8), ((b"wlan_hdd_fill_btm_resp\0".as_ptr()) as *const u8));
        kfree_skb(reply_skb);
        return ((22 as i32)).wrapping_neg();
    }
    if (((nla_put(reply_skb, (1 as i32), (6 as i32), (((((&raw mut ((*(info)).bssid).bytes)) as *mut u8)) as *const core::ffi::c_void))) != 0) || ((nla_put_u32(reply_skb, (2 as i32), (*(info)).status)) != 0)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_put failed\0".as_ptr()) as *const u8), ((b"wlan_hdd_fill_btm_resp\0".as_ptr()) as *const u8));
        kfree_skb(reply_skb);
        return ((22 as i32)).wrapping_neg();
    }
    nla_nest_end(reply_skb, attr);
    return (0 as i32);
}

// source line 116
unsafe extern "C" fn __wlan_hdd_cfg80211_fetch_bss_transition_status(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut tb: [*mut nlattr; 46] = core::mem::zeroed::<[*mut nlattr; 46]>();
    let mut tb_msg: [*mut nlattr; 3] = core::mem::zeroed::<[*mut nlattr; 3]>();
    let mut transition_reason: u8 = 0 as u8;
    let mut attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut rem: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut is_bt_in_progress: bool = false;
    let mut candidate_info: [bss_candidate_info; 10] = core::mem::zeroed::<[bss_candidate_info; 10]>();
    let mut nof_candidates: u16 = 0 as u16;
    let mut i: u16 = (0 as u16);
    let mut hdd_ctx: *mut hdd_context = ((wiphy_priv(wiphy)) as *mut hdd_context);
    let mut dev: *mut net_device = (*(wdev)).netdev;
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    let mut hdd_sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut mac_handle: *mut opaque_mac_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_mac_handle);
    let mut status: u32 = 0 as u32;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    if ((hdd_get_conparam()) == ((((5 as i32)) as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_fetch_bss_transition_status\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_fetch_bss_transition_status\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return ret;
    }
    hdd_sta_ctx = (((&raw mut ((*((*(adapter)).deflink)).session).station)) as *mut hdd_station_ctx);
    if (((((*(adapter)).device_mode) != ((0 as u32)))) || ((!(hdd_cm_is_vdev_associated((*(adapter)).deflink))))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command is either not invoked for STA mode (device mode: %d) or STA is not associated (Connection state: %d)\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_fetch_bss_transition_status\0".as_ptr()) as *const u8), (*(adapter)).device_mode, ((*(hdd_sta_ctx)).conn_info).conn_state);
        return ((22 as i32)).wrapping_neg();
    }
    ret = wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (45 as i32), ((data) as *const nlattr), data_len, (((&raw const (btm_params_policy))) as *const nla_policy));
    if (ret) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Attribute parse failed\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_fetch_bss_transition_status\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((36 as i32)) as isize))).is_null()))) || ((!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((37 as i32)) as isize))).is_null())))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Missing attributes\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_fetch_bss_transition_status\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    transition_reason = nla_get_u8((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((36 as i32)) as isize))) as *const nlattr));
    {
        { { let __v: *mut nlattr = ((nla_data((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((37 as i32)) as isize))) as *const nlattr))) as *mut nlattr); attr = __v; __v }; { let __v: i32 = ((nla_len((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((37 as i32)) as isize))) as *const nlattr))) as i32); rem = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut nlattr = nla_next(((attr) as *const nlattr), (((&raw mut (rem))) as *mut i32)); attr = __v; __v }; }
            if !((nla_ok(((attr) as *const nlattr), rem)) != 0) { break '__kf_loop_1; }
            ret = wlan_cfg80211_nla_parse_nested((((&raw mut (tb_msg))) as *mut *mut nlattr), (2 as i32), ((attr) as *const nlattr), (((&raw const (btm_cand_list_policy))) as *const nla_policy));
            if (ret) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Attribute parse failed\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_fetch_bss_transition_status\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            if (!(!((*((((&raw mut (tb_msg))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))).is_null())) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Missing BSSID attribute\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_fetch_bss_transition_status\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            qdf_mem_copy((((((&raw mut (((*((((&raw mut (candidate_info))) as *mut bss_candidate_info)).wrapping_offset((i) as isize))).bssid).bytes)) as *mut u8)) as *mut core::ffi::c_void), ((nla_data((((*((((&raw mut (tb_msg))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))) as *const nlattr))) as *const core::ffi::c_void), (((6 as i32)) as u32));
            { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
            if ((((i) as i32)) == ((10 as i32))) {
                break '__kf_loop_1;
            }
        }
    }
    nof_candidates = i;
    is_bt_in_progress = wlan_hdd_is_bt_in_progress(hdd_ctx);
    mac_handle = (*(hdd_ctx)).mac_handle;
    status = sme_get_bss_transition_status(mac_handle, transition_reason, (((&raw mut ((*(hdd_sta_ctx)).conn_info).bssid)) as *mut qdf_mac_addr), (((&raw mut (candidate_info))) as *mut bss_candidate_info), nof_candidates, is_bt_in_progress);
    if (((0 as u32)) != (status)) {
        return ((22 as i32)).wrapping_neg();
    }
    skb = cfg80211_vendor_cmd_alloc_reply_skb(wiphy, (((((((10 as u64)).wrapping_mul(((nof_candidates) as u64)))).wrapping_add((((((16 as u64)) as i32)) as u64)))) as i32));
    if (!(!(skb).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reply buffer alloc failed\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_fetch_bss_transition_status\0".as_ptr()) as *const u8));
        return ((12 as i32)).wrapping_neg();
    }
    attr = nla_nest_start(skb, (37 as i32));
    if (!(!(attr).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_nest_start failed\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_fetch_bss_transition_status\0".as_ptr()) as *const u8));
        kfree_skb(skb);
        return ((22 as i32)).wrapping_neg();
    }
    {
        { { let __v: u16 = (0 as u16); i = __v; __v }; { let __v: i32 = (0 as i32); j = __v; __v } };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((nof_candidates) as i32)))) { break '__kf_loop_2; }
            if ((((*((((&raw mut (candidate_info))) as *mut bss_candidate_info)).wrapping_offset((i) as isize))).status) == ((0 as u32))) {
                if (wlan_hdd_fill_btm_resp(skb, (((((((&raw mut (candidate_info))) as *mut bss_candidate_info)).wrapping_offset((i) as isize))) as *mut bss_candidate_info), j)) != 0 {
                    return ((22 as i32)).wrapping_neg();
                }
                { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
            }
        }
    }
    {
        i = (0 as u16);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((nof_candidates) as i32)))) { break '__kf_loop_3; }
            if ((((*((((&raw mut (candidate_info))) as *mut bss_candidate_info)).wrapping_offset((i) as isize))).status) != ((0 as u32))) {
                if (wlan_hdd_fill_btm_resp(skb, (((((((&raw mut (candidate_info))) as *mut bss_candidate_info)).wrapping_offset((i) as isize))) as *mut bss_candidate_info), j)) != 0 {
                    return ((22 as i32)).wrapping_neg();
                }
                { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
            }
        }
    }
    nla_nest_end(skb, attr);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return cfg80211_vendor_cmd_reply(skb);
}

// source line 262
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_fetch_bss_transition_status(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut errno: i32 = __osif_vdev_sync_op_start((*(wdev)).netdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_cfg80211_fetch_bss_transition_status\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_fetch_bss_transition_status(wiphy, wdev, data, data_len);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_cfg80211_fetch_bss_transition_status\0".as_ptr()) as *const u8));
    return errno;
}

