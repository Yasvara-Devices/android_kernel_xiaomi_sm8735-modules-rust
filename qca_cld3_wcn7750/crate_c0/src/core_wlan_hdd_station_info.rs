// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_station_info
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_station_info.c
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
    pub static hdd_get_station_policy: [nla_policy; 4] = unsafe { { let mut __init: [nla_policy; 4] = core::mem::zeroed();
__init[1].r#type = (((6 as i32)) as u8);
__init[2].r#type = (((6 as i32)) as u8);
__init[3].r#type = (((11 as i32)) as u8);
__init[3].len = (((6 as i32)) as u16);
__init } };
    #[unsafe(no_mangle)]
    pub static hdd_get_sta_policy: [nla_policy; 56] = unsafe { { let mut __init: [nla_policy; 56] = core::mem::zeroed();
__init[1].r#type = (((11 as i32)) as u8);
__init[1].len = (((6 as i32)) as u16);
__init } };
}
pub use __globals::hdd_get_station_policy;
pub use __globals::hdd_get_sta_policy;

// source line 174
unsafe extern "C" fn hdd_get_sta_congestion(mut link_info: *mut wlan_hdd_link_info, mut congestion: *mut u32) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut cca_stats: cca_stats = core::mem::zeroed::<cca_stats>();
    let mut vdev: *mut wlan_objmgr_vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((81 as i32)) as u32), ((b"hdd_get_sta_congestion\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"hdd_get_sta_congestion\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    status = ucfg_mc_cp_stats_cca_stats_get(vdev, (((&raw mut (cca_stats))) as *mut cca_stats));
    __hdd_objmgr_put_vdev_by_user(vdev, (((81 as i32)) as u32), ((b"hdd_get_sta_congestion\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (status)) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(congestion)) = (cca_stats).congestion;
    return (0 as i32);
}

// source line 205
unsafe extern "C" fn hdd_get_station_assoc_fail(mut link_info: *mut wlan_hdd_link_info) -> i32 {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut nl_buf_len: u32 = 0 as u32;
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut hdd_sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut congestion: u32 = 0 as u32;
    '__lbl_fail: {
        skb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        hdd_ctx = (*((*(link_info)).adapter)).hdd_ctx;
        nl_buf_len = (((((16 as u64)) as i32)) as u32);
        { let __old = nl_buf_len; let __nv = __old.wrapping_add((((4u64)) as u32)); nl_buf_len = __nv; __nv };
        skb = cfg80211_vendor_cmd_alloc_reply_skb((*(hdd_ctx)).wiphy, ((nl_buf_len) as i32));
        if (!(!(skb).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_cfg80211_vendor_cmd_alloc_reply_skb failed\0".as_ptr()) as *const u8), ((b"hdd_get_station_assoc_fail\0".as_ptr()) as *const u8));
            return ((12 as i32)).wrapping_neg();
        }
        hdd_sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
        if (nla_put_u32(skb, (9 as i32), ((((*(hdd_sta_ctx)).conn_info).assoc_status_code) as u32))) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: put fail\0".as_ptr()) as *const u8), ((b"hdd_get_station_assoc_fail\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        if (hdd_get_sta_congestion(link_info, (((&raw mut (congestion))) as *mut u32))) != 0 {
            congestion = (0 as u32);
        }
        qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: congestion:%d\0".as_ptr()) as *const u8), ((b"hdd_get_station_assoc_fail\0".as_ptr()) as *const u8), congestion);
        if (nla_put_u32(skb, (5 as i32), congestion)) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: put fail\0".as_ptr()) as *const u8), ((b"hdd_get_station_assoc_fail\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        return cfg80211_vendor_cmd_reply(skb);
    } // label: fail
    kfree_skb(skb);
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 252
unsafe extern "C" fn hdd_convert_auth_type(mut auth_type: u32) -> i32 {
    let mut ret_val: u32 = 0 as u32;
    match ((auth_type) as i128) {
        1 => '__kf_sw_1: {
            ret_val = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            ret_val = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            ret_val = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            ret_val = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            ret_val = (((16 as i32)) as u32);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            ret_val = (((5 as i32)) as u32);
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            ret_val = (((6 as i32)) as u32);
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            ret_val = (((7 as i32)) as u32);
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            ret_val = (((8 as i32)) as u32);
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            ret_val = (((9 as i32)) as u32);
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            ret_val = (((12 as i32)) as u32);
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            ret_val = (((13 as i32)) as u32);
            break '__kf_sw_1;
        },
        14 => '__kf_sw_1: {
            ret_val = (((14 as i32)) as u32);
            break '__kf_sw_1;
        },
        15 => '__kf_sw_1: {
            ret_val = (((15 as i32)) as u32);
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            ret_val = (((11 as i32)) as u32);
            break '__kf_sw_1;
        },
        17 => '__kf_sw_1: {
            ret_val = (((10 as i32)) as u32);
            break '__kf_sw_1;
        },
        30 | 27 => '__kf_sw_1: {
            ret_val = (((17 as i32)) as u32);
            break '__kf_sw_1;
        },
        28 => '__kf_sw_1: {
            ret_val = (((18 as i32)) as u32);
            break '__kf_sw_1;
        },
        29 | 3 => '__kf_sw_1: {
            ret_val = (((19 as i32)) as u32);
            break '__kf_sw_1;
        },
        18 => '__kf_sw_1: {
            ret_val = (((20 as i32)) as u32);
            break '__kf_sw_1;
        },
        19 => '__kf_sw_1: {
            ret_val = (((21 as i32)) as u32);
            break '__kf_sw_1;
        },
        20 => '__kf_sw_1: {
            ret_val = (((22 as i32)) as u32);
            break '__kf_sw_1;
        },
        21 => '__kf_sw_1: {
            ret_val = (((23 as i32)) as u32);
            break '__kf_sw_1;
        },
        22 => '__kf_sw_1: {
            ret_val = (((24 as i32)) as u32);
            break '__kf_sw_1;
        },
        23 => '__kf_sw_1: {
            ret_val = (((25 as i32)) as u32);
            break '__kf_sw_1;
        },
        24 => '__kf_sw_1: {
            ret_val = (((26 as i32)) as u32);
            break '__kf_sw_1;
        },
        25 => '__kf_sw_1: {
            ret_val = (((27 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            ret_val = (0 as u32);
            break '__kf_sw_1;
        },
    }
    return ((ret_val) as i32);
}

// source line 357
unsafe extern "C" fn hdd_convert_dot11mode(mut dot11mode: u32) -> i32 {
    let mut ret_val: u32 = 0 as u32;
    match ((dot11mode) as i128) {
        1 => '__kf_sw_1: {
            ret_val = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            ret_val = (0 as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            ret_val = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            ret_val = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            ret_val = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            ret_val = (((5 as i32)) as u32);
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            ret_val = (((6 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            ret_val = (((7 as i32)) as u32);
        },
    }
    return ((ret_val) as i32);
}

// source line 396
unsafe extern "C" fn hdd_calculate_tx_bitrate_ie_size() -> u32 {
    let mut nl_buf_len: u32 = ((nla_total_size((0 as i32))) as u32);
    { let __old = nl_buf_len; let __nv = __old.wrapping_add(((((((nla_total_size((((4u64)) as i32))).wrapping_add(nla_total_size((((2u64)) as i32))))).wrapping_add(nla_total_size((((1u64)) as i32))))) as u32)); nl_buf_len = __nv; __nv };
    return nl_buf_len;
}

// source line 418
unsafe extern "C" fn hdd_add_tx_bitrate(mut skb: *mut sk_buff, mut link_info: *mut wlan_hdd_link_info, mut idx: i32) -> i32 {
    let mut nla_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut bitrate: u32 = 0 as u32;
    let mut bitrate_compat: u32 = 0 as u32;
    let mut sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    '__lbl_fail: {
        nla_attr = nla_nest_start(skb, idx);
        if (!(!(nla_attr).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_nest_start failed\0".as_ptr()) as *const u8), ((b"hdd_add_tx_bitrate\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
        if hdd_cm_is_vdev_associated(link_info) {
            bitrate = cfg80211_calculate_bitrate((((&raw mut ((*(sta_ctx)).cache_conn_info).max_tx_bitrate)) as *mut rate_info));
        } else {
            bitrate = cfg80211_calculate_bitrate((((&raw mut ((*(sta_ctx)).cache_conn_info).txrate)) as *mut rate_info));
        }
        bitrate_compat = (if ((((bitrate) as u64)) < ((65536 as u64))) { bitrate } else { (0 as u32) });
        if ((bitrate) > ((0 as u32))) {
            if (nla_put_u32(skb, (5 as i32), bitrate)) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: put fail bitrate: %u\0".as_ptr()) as *const u8), ((b"hdd_add_tx_bitrate\0".as_ptr()) as *const u8), bitrate);
                break '__lbl_fail;
            }
        } else {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid bitrate: %u\0".as_ptr()) as *const u8), ((b"hdd_add_tx_bitrate\0".as_ptr()) as *const u8), bitrate);
        }
        if ((bitrate_compat) > ((0 as u32))) {
            if (nla_put_u16(skb, (1 as i32), ((bitrate_compat) as u16))) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: put fail bitrate_compat: %u\0".as_ptr()) as *const u8), ((b"hdd_add_tx_bitrate\0".as_ptr()) as *const u8), bitrate_compat);
                break '__lbl_fail;
            }
        } else {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid bitrate_compat: %u\0".as_ptr()) as *const u8), ((b"hdd_add_tx_bitrate\0".as_ptr()) as *const u8), bitrate_compat);
        }
        if (nla_put_u8(skb, (7 as i32), ((*(sta_ctx)).cache_conn_info).ap_nss)) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: put fail\0".as_ptr()) as *const u8), ((b"hdd_add_tx_bitrate\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        nla_nest_end(skb, nla_attr);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"STA Tx rate info:: bitrate:%d, bitrate_compat:%d, NSS:%d\0".as_ptr()) as *const u8), bitrate, bitrate_compat, ((((*(sta_ctx)).cache_conn_info).ap_nss) as i32));
        return (0 as i32);
    } // label: fail
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 484
unsafe extern "C" fn hdd_calculate_sta_info_ie_size() -> u32 {
    let mut nl_buf_len: u32 = ((nla_total_size((0 as i32))) as u32);
    { let __old = nl_buf_len; let __nv = __old.wrapping_add(((((nla_total_size((((1u64)) as i32))) as u32)).wrapping_add(hdd_calculate_tx_bitrate_ie_size()))); nl_buf_len = __nv; __nv };
    return nl_buf_len;
}

// source line 503
unsafe extern "C" fn hdd_add_sta_info(mut skb: *mut sk_buff, mut link_info: *mut wlan_hdd_link_info, mut idx: i32) -> i32 {
    let mut nla_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut hdd_sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    '__lbl_fail: {
        hdd_sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
        nla_attr = nla_nest_start(skb, idx);
        if (!(!(nla_attr).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_nest_start failed\0".as_ptr()) as *const u8), ((b"hdd_add_sta_info\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        if (nla_put_u8(skb, (7 as i32), ((((((((*(hdd_sta_ctx)).cache_conn_info).signal) as i32)).wrapping_add((100 as i32)))) as u8))) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: put fail\0".as_ptr()) as *const u8), ((b"hdd_add_sta_info\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        if hdd_cm_is_vdev_associated(link_info) {
            hdd_get_max_tx_bitrate(link_info);
        }
        if (hdd_add_tx_bitrate(skb, link_info, (8 as i32))) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd_add_tx_bitrate failed\0".as_ptr()) as *const u8), ((b"hdd_add_sta_info\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        nla_nest_end(skb, nla_attr);
        return (0 as i32);
    } // label: fail
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 542
unsafe extern "C" fn hdd_calculate_survey_info_ie_size() -> u32 {
    let mut nl_buf_len: u32 = ((nla_total_size((0 as i32))) as u32);
    { let __old = nl_buf_len; let __nv = __old.wrapping_add(((((nla_total_size((((4u64)) as i32))).wrapping_add(nla_total_size((((1u64)) as i32))))) as u32)); nl_buf_len = __nv; __nv };
    return nl_buf_len;
}

// source line 562
unsafe extern "C" fn hdd_add_survey_info(mut skb: *mut sk_buff, mut hdd_sta_ctx: *mut hdd_station_ctx, mut idx: i32) -> i32 {
    let mut nla_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    '__lbl_fail: {
        nla_attr = nla_nest_start(skb, idx);
        if (!(!(nla_attr).is_null())) {
            break '__lbl_fail;
        }
        if (((nla_put_u32(skb, (1 as i32), ((*(hdd_sta_ctx)).cache_conn_info).chan_freq)) != 0) || ((nla_put_u8(skb, (2 as i32), ((((((((*(hdd_sta_ctx)).cache_conn_info).noise) as i32)).wrapping_add((100 as i32)))) as u8))) != 0)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: put fail\0".as_ptr()) as *const u8), ((b"hdd_add_survey_info\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        nla_nest_end(skb, nla_attr);
        return (0 as i32);
    } // label: fail
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 589
unsafe extern "C" fn hdd_calculate_link_standard_info_ie_size() -> u32 {
    let mut nl_buf_len: u32 = ((nla_total_size((0 as i32))) as u32);
    { let __old = nl_buf_len; let __nv = __old.wrapping_add(((((((((nla_total_size((33 as i32))).wrapping_add(nla_total_size((6 as i32))))) as u32)).wrapping_add(hdd_calculate_survey_info_ie_size()))).wrapping_add(hdd_calculate_sta_info_ie_size()))); nl_buf_len = __nv; __nv };
    return nl_buf_len;
}

// source line 612
unsafe extern "C" fn hdd_add_link_standard_info(mut skb: *mut sk_buff, mut link_info: *mut wlan_hdd_link_info, mut idx: i32) -> i32 {
    let mut nla_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut hdd_sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    '__lbl_fail: {
        hdd_sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
        if (!(!(hdd_sta_ctx).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid sta ctx\0".as_ptr()) as *const u8), ((b"hdd_add_link_standard_info\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        nla_attr = nla_nest_start(skb, idx);
        if (!(!(nla_attr).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_nest_start failed\0".as_ptr()) as *const u8), ((b"hdd_add_link_standard_info\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        if (nla_put(skb, (52 as i32), ((core::ptr::read_unaligned(((&raw mut ((((*(hdd_sta_ctx)).cache_conn_info).last_ssid).SSID).length)) as *const u8)) as i32), (((((&raw mut ((((*(hdd_sta_ctx)).cache_conn_info).last_ssid).SSID).ssId)) as *mut u8)) as *const core::ffi::c_void))) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: put fail\0".as_ptr()) as *const u8), ((b"hdd_add_link_standard_info\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        if (nla_put(skb, (6 as i32), (6 as i32), (((((&raw mut (((*(hdd_sta_ctx)).cache_conn_info).bssid).bytes)) as *mut u8)) as *const core::ffi::c_void))) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: put bssid failed\0".as_ptr()) as *const u8), ((b"hdd_add_link_standard_info\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        if (hdd_add_survey_info(skb, hdd_sta_ctx, (84 as i32))) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd_add_survey_info failed\0".as_ptr()) as *const u8), ((b"hdd_add_link_standard_info\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        if (hdd_add_sta_info(skb, link_info, (21 as i32))) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd_add_sta_info failed\0".as_ptr()) as *const u8), ((b"hdd_add_link_standard_info\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        nla_nest_end(skb, nla_attr);
        return (0 as i32);
    } // label: fail
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 663
unsafe extern "C" fn hdd_calculate_ap_standard_info_ie_size(mut hdd_sta_ctx: *mut hdd_station_ctx) -> u32 {
    let mut nl_buf_len: u32 = ((nla_total_size((0 as i32))) as u32);
    if (hdd_conn_flag::__bf_get_vht_present((((&raw mut ((*(hdd_sta_ctx)).cache_conn_info).conn_flag)) as *const hdd_conn_flag))) != 0 {
        { let __old = nl_buf_len; let __nv = __old.wrapping_add(((nla_total_size((((12u64)) as i32))) as u32)); nl_buf_len = __nv; __nv };
    }
    if (hdd_conn_flag::__bf_get_ht_present((((&raw mut ((*(hdd_sta_ctx)).cache_conn_info).conn_flag)) as *const hdd_conn_flag))) != 0 {
        { let __old = nl_buf_len; let __nv = __old.wrapping_add(((nla_total_size((((26u64)) as i32))) as u32)); nl_buf_len = __nv; __nv };
    }
    return nl_buf_len;
}

// source line 689
unsafe extern "C" fn hdd_add_ap_standard_info(mut skb: *mut sk_buff, mut hdd_sta_ctx: *mut hdd_station_ctx, mut idx: i32) -> i32 {
    let mut nla_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut conn_info: *mut hdd_connection_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_connection_info);
    '__lbl_fail: {
        conn_info = (((&raw mut (*(hdd_sta_ctx)).cache_conn_info)) as *mut hdd_connection_info);
        nla_attr = nla_nest_start(skb, idx);
        if (!(!(nla_attr).is_null())) {
            break '__lbl_fail;
        }
        if (hdd_conn_flag::__bf_get_vht_present((((&raw mut (*(conn_info)).conn_flag)) as *const hdd_conn_flag))) != 0 {
            if (nla_put(skb, (157 as i32), (((12u64)) as i32), (((((&raw mut (*(conn_info)).vht_caps)) as *mut ieee80211_vht_cap)) as *const core::ffi::c_void))) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: put fail\0".as_ptr()) as *const u8), ((b"hdd_add_ap_standard_info\0".as_ptr()) as *const u8));
                break '__lbl_fail;
            }
            __qdf_trace_noop((((51 as i32)) as u32), ((b"STA VHT capabilities:\0".as_ptr()) as *const u8));
            qdf_trace_hex_dump((((51 as i32)) as u32), (((8 as i32)) as u32), (((((((&raw mut (*(conn_info)).vht_caps)) as *mut ieee80211_vht_cap)) as *mut u8)) as *mut core::ffi::c_void), (((12u64)) as i32));
        }
        if (hdd_conn_flag::__bf_get_ht_present((((&raw mut (*(conn_info)).conn_flag)) as *const hdd_conn_flag))) != 0 {
            if (nla_put(skb, (31 as i32), (((26u64)) as i32), (((((&raw mut (*(conn_info)).ht_caps)) as *mut ieee80211_ht_cap)) as *const core::ffi::c_void))) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: put fail\0".as_ptr()) as *const u8), ((b"hdd_add_ap_standard_info\0".as_ptr()) as *const u8));
                break '__lbl_fail;
            }
            __qdf_trace_noop((((51 as i32)) as u32), ((b"STA HT capabilities:\0".as_ptr()) as *const u8));
            qdf_trace_hex_dump((((51 as i32)) as u32), (((8 as i32)) as u32), (((((((&raw mut (*(conn_info)).ht_caps)) as *mut ieee80211_ht_cap)) as *mut u8)) as *mut core::ffi::c_void), (((26u64)) as i32));
        }
        nla_nest_end(skb, nla_attr);
        return (0 as i32);
    } // label: fail
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 731
unsafe extern "C" fn hdd_add_he_oper_info(mut skb: *mut sk_buff, mut hdd_sta_ctx: *mut hdd_station_ctx) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut conn_info: *mut hdd_connection_info = (((&raw mut (*(hdd_sta_ctx)).cache_conn_info)) as *mut hdd_connection_info);
    if (((!(((*(conn_info)).he_oper_len) != 0))) || ((!(!((*(conn_info)).he_operation).is_null())))) {
        return ret;
    }
    if (nla_put(skb, (39 as i32), (((*(conn_info)).he_oper_len) as i32), (((*(conn_info)).he_operation) as *const core::ffi::c_void))) != 0 {
        ret = ((22 as i32)).wrapping_neg();
    } else {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"STA HE operation:\0".as_ptr()) as *const u8));
        qdf_trace_hex_dump((((51 as i32)) as u32), (((8 as i32)) as u32), (((((((&raw mut (*(conn_info)).he_operation)) as *mut *mut ieee80211_he_operation)) as *mut u8)) as *mut core::ffi::c_void), (((*(conn_info)).he_oper_len) as i32));
    }
    __qdf_mem_free(((((*(hdd_sta_ctx)).cache_conn_info).he_operation) as *mut core::ffi::c_void));
    ((*(hdd_sta_ctx)).cache_conn_info).he_operation = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_he_operation);
    ((*(hdd_sta_ctx)).cache_conn_info).he_oper_len = (0 as u32);
    return ret;
}

// source line 757
unsafe extern "C" fn hdd_get_he_op_len(mut hdd_sta_ctx: *mut hdd_station_ctx) -> i32 {
    return ((((*(hdd_sta_ctx)).cache_conn_info).he_oper_len) as i32);
}

// source line 778
unsafe extern "C" fn hdd_add_eht_oper_info(mut skb: *mut sk_buff, mut hdd_sta_ctx: *mut hdd_station_ctx) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut conn_info: *mut hdd_connection_info = (((&raw mut (*(hdd_sta_ctx)).cache_conn_info)) as *mut hdd_connection_info);
    if (!(((*(conn_info)).eht_oper_len) != 0)) {
        return ((22 as i32)).wrapping_neg();
    }
    if (nla_put(skb, (41 as i32), (((*(conn_info)).eht_oper_len) as i32), (((((&raw mut (*(conn_info)).eht_operation)) as *mut ieee80211_eht_operation)) as *const core::ffi::c_void))) != 0 {
        ret = ((22 as i32)).wrapping_neg();
    } else {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"STA EHT operation:\0".as_ptr()) as *const u8));
        qdf_trace_hex_dump((((51 as i32)) as u32), (((8 as i32)) as u32), (((((((&raw mut (*(conn_info)).eht_operation)) as *mut ieee80211_eht_operation)) as *mut u8)) as *mut core::ffi::c_void), (((*(conn_info)).eht_oper_len) as i32));
    }
    return ret;
}

// source line 809
unsafe extern "C" fn hdd_add_associated_bw(mut skb: *mut sk_buff, mut hdd_sta_ctx: *mut hdd_station_ctx) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut conn_info: *mut hdd_connection_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_connection_info);
    let mut bw: u32 = (0 as u32);
    conn_info = (((&raw mut (*(hdd_sta_ctx)).cache_conn_info)) as *mut hdd_connection_info);
    bw = hdd_convert_phy_bw_to_nl_bw((*(conn_info)).ch_width);
    if (nla_put_u32(skb, (42 as i32), bw)) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to put associated bw\0".as_ptr()) as *const u8), ((b"hdd_add_associated_bw\0".as_ptr()) as *const u8));
        ret = ((22 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 828
unsafe extern "C" fn hdd_get_prev_connected_bss_ies_len(mut hdd_sta_ctx: *mut hdd_station_ctx) -> u32 {
    return (((*(hdd_sta_ctx)).conn_info).prev_ap_bcn_ie).len;
}

// source line 834
unsafe extern "C" fn hdd_add_prev_connected_bss_ies(mut skb: *mut sk_buff, mut hdd_sta_ctx: *mut hdd_station_ctx) -> u32 {
    let mut bcn_ie: *mut element_info = (((&raw mut ((*(hdd_sta_ctx)).conn_info).prev_ap_bcn_ie)) as *mut element_info);
    let mut status: i32 = (0 as i32);
    if ((*(bcn_ie)).len) != 0 {
        if (nla_put(skb, (36 as i32), (((*(bcn_ie)).len) as i32), (((*(bcn_ie)).ptr) as *const core::ffi::c_void))) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to put beacon IEs: bytes left: %d, ie_len: %u \0".as_ptr()) as *const u8), ((b"hdd_add_prev_connected_bss_ies\0".as_ptr()) as *const u8), skb_tailroom(((skb) as *const sk_buff)), (*(bcn_ie)).len);
            status = ((22 as i32)).wrapping_neg();
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Beacon IEs len: %u\0".as_ptr()) as *const u8), (*(bcn_ie)).len);
        __qdf_mem_free((((*(bcn_ie)).ptr) as *mut core::ffi::c_void));
        (*(bcn_ie)).ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        (*(bcn_ie)).len = (0 as u32);
    }
    return ((status) as u32);
}

// source line 864
unsafe extern "C" fn hdd_calculate_station_info_ie_size(mut hdd_sta_ctx: *mut hdd_station_ctx) -> u32 {
    let mut nl_buf_len: u32 = (((((4 as u64)) as i32)) as u32);
    { let __old = nl_buf_len; let __nv = __old.wrapping_add(((hdd_calculate_link_standard_info_ie_size()).wrapping_add(hdd_calculate_ap_standard_info_ie_size(hdd_sta_ctx)))); nl_buf_len = __nv; __nv };
    { let __old = nl_buf_len; let __nv = __old.wrapping_add(((((((nla_total_size((((4u64)) as i32))).wrapping_add(nla_total_size((((4u64)) as i32))))).wrapping_add(nla_total_size((((4u64)) as i32))))) as u32)); nl_buf_len = __nv; __nv };
    if (hdd_conn_flag::__bf_get_ht_op_present((((&raw mut ((*(hdd_sta_ctx)).cache_conn_info).conn_flag)) as *const hdd_conn_flag))) != 0 {
        { let __old = nl_buf_len; let __nv = __old.wrapping_add(((nla_total_size((((22u64)) as i32))) as u32)); nl_buf_len = __nv; __nv };
    }
    if (hdd_conn_flag::__bf_get_vht_op_present((((&raw mut ((*(hdd_sta_ctx)).cache_conn_info).conn_flag)) as *const hdd_conn_flag))) != 0 {
        { let __old = nl_buf_len; let __nv = __old.wrapping_add(((nla_total_size((((5u64)) as i32))) as u32)); nl_buf_len = __nv; __nv };
    }
    { let __old = nl_buf_len; let __nv = __old.wrapping_add(((nla_total_size(hdd_get_he_op_len(hdd_sta_ctx))) as u32)); nl_buf_len = __nv; __nv };
    if (hdd_conn_flag::__bf_get_hs20_present((((&raw mut ((*(hdd_sta_ctx)).cache_conn_info).conn_flag)) as *const hdd_conn_flag))) != 0 {
        { let __old = nl_buf_len; let __nv = __old.wrapping_add(((nla_total_size((((3 as u64)) as i32))) as u32)); nl_buf_len = __nv; __nv };
    }
    { let __old = nl_buf_len; let __nv = __old.wrapping_add(((nla_total_size((((4u64)) as i32))) as u32)); nl_buf_len = __nv; __nv };
    if ((((*(hdd_sta_ctx)).conn_info).prev_ap_bcn_ie).len) != 0 {
        { let __old = nl_buf_len; let __nv = __old.wrapping_add(((nla_total_size(((hdd_get_prev_connected_bss_ies_len(hdd_sta_ctx)) as i32))) as u32)); nl_buf_len = __nv; __nv };
    }
    return nl_buf_len;
}

// source line 917
unsafe extern "C" fn hdd_populate_station_info_skb(mut skb: *mut sk_buff, mut link_info: *mut wlan_hdd_link_info) -> u32 {
    let mut tmp_hs20: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut hdd_sta_ctx: *mut hdd_station_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
    if (hdd_add_link_standard_info(skb, link_info, (1 as i32))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: link_standard_info put fail\0".as_ptr()) as *const u8), ((b"hdd_populate_station_info_skb\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (hdd_add_ap_standard_info(skb, hdd_sta_ctx, (2 as i32))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ap standard info fail\0".as_ptr()) as *const u8), ((b"hdd_populate_station_info_skb\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (((((nla_put_u32(skb, (3 as i32), ((*(hdd_sta_ctx)).cache_conn_info).roam_count)) != 0) || ((nla_put_u32(skb, (4 as i32), ((hdd_convert_auth_type(((*(hdd_sta_ctx)).cache_conn_info).last_auth_type)) as u32))) != 0))) || ((nla_put_u32(skb, (5 as i32), ((hdd_convert_dot11mode(((*(hdd_sta_ctx)).cache_conn_info).dot11mode)) as u32))) != 0)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Roam, AKM, dot11mode put fail\0".as_ptr()) as *const u8), ((b"hdd_populate_station_info_skb\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (hdd_conn_flag::__bf_get_ht_op_present((((&raw mut ((*(hdd_sta_ctx)).cache_conn_info).conn_flag)) as *const hdd_conn_flag))) != 0 {
        if (nla_put(skb, (7 as i32), (((22u64)) as i32), (((((&raw mut ((*(hdd_sta_ctx)).cache_conn_info).ht_operation)) as *mut ieee80211_ht_operation)) as *const core::ffi::c_void))) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ht operation put fail\0".as_ptr()) as *const u8), ((b"hdd_populate_station_info_skb\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"STA HT operation:\0".as_ptr()) as *const u8));
        qdf_trace_hex_dump((((51 as i32)) as u32), (((8 as i32)) as u32), (((((((&raw mut ((*(hdd_sta_ctx)).cache_conn_info).ht_operation)) as *mut ieee80211_ht_operation)) as *mut u8)) as *mut core::ffi::c_void), (((22u64)) as i32));
    }
    if (hdd_conn_flag::__bf_get_vht_op_present((((&raw mut ((*(hdd_sta_ctx)).cache_conn_info).conn_flag)) as *const hdd_conn_flag))) != 0 {
        if (nla_put(skb, (8 as i32), (((5u64)) as i32), (((((&raw mut ((*(hdd_sta_ctx)).cache_conn_info).vht_operation)) as *mut ieee80211_vht_operation)) as *const core::ffi::c_void))) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vht operation put fail\0".as_ptr()) as *const u8), ((b"hdd_populate_station_info_skb\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"STA VHT operation:\0".as_ptr()) as *const u8));
        qdf_trace_hex_dump((((51 as i32)) as u32), (((8 as i32)) as u32), (((((((&raw mut ((*(hdd_sta_ctx)).cache_conn_info).vht_operation)) as *mut ieee80211_vht_operation)) as *mut u8)) as *mut core::ffi::c_void), (((5u64)) as i32));
    }
    if (hdd_add_he_oper_info(skb, hdd_sta_ctx)) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: he operation info put fail\0".as_ptr()) as *const u8), ((b"hdd_populate_station_info_skb\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (hdd_conn_flag::__bf_get_eht_op_present((((&raw mut ((*(hdd_sta_ctx)).cache_conn_info).conn_flag)) as *const hdd_conn_flag))) != 0 {
        if (hdd_add_eht_oper_info(skb, hdd_sta_ctx)) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: eht operation info put fail\0".as_ptr()) as *const u8), ((b"hdd_populate_station_info_skb\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
    }
    if (hdd_conn_flag::__bf_get_hs20_present((((&raw mut ((*(hdd_sta_ctx)).cache_conn_info).conn_flag)) as *const hdd_conn_flag))) != 0 {
        tmp_hs20 = (((((&raw mut ((*(hdd_sta_ctx)).cache_conn_info).hs20vendor_ie)) as *mut sDot11fIEhs20vendor_ie)) as *mut u8);
        if (nla_put(skb, (6 as i32), (((3 as u64)) as i32), (((tmp_hs20).wrapping_offset(((1 as i32)) as isize)) as *const core::ffi::c_void))) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hs20 put fail\0".as_ptr()) as *const u8), ((b"hdd_populate_station_info_skb\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"STA hs20 vendor IE:\0".as_ptr()) as *const u8));
        qdf_trace_hex_dump((((51 as i32)) as u32), (((8 as i32)) as u32), (((tmp_hs20).wrapping_offset(((1 as i32)) as isize)) as *mut core::ffi::c_void), (((3 as u64)) as i32));
    }
    if (nla_put_u32(skb, (37 as i32), (*((*(link_info)).adapter)).last_disconnect_reason)) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to put disconnect reason\0".as_ptr()) as *const u8), ((b"hdd_populate_station_info_skb\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (hdd_add_prev_connected_bss_ies(skb, hdd_sta_ctx)) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: disconnect_reason put fail\0".as_ptr()) as *const u8), ((b"hdd_populate_station_info_skb\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (hdd_add_associated_bw(skb, hdd_sta_ctx)) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: associated bw put fail\0".as_ptr()) as *const u8), ((b"hdd_populate_station_info_skb\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 1030
unsafe extern "C" fn hdd_get_station_info(mut link_info: *mut wlan_hdd_link_info) -> i32 {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut nl_buf_len: u32 = 0 as u32;
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut hdd_sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    '__lbl_fail: {
        skb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        adapter = (*(link_info)).adapter;
        hdd_ctx = (*(adapter)).hdd_ctx;
        hdd_sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
        if (!(wlan_cm_is_vdev_disconnected((*(link_info)).vdev))) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Station is not in disconnect state, command is not supported\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        if qdf_is_macaddr_zero((((((&raw mut ((*(hdd_sta_ctx)).cache_conn_info).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Connection never happened\0".as_ptr()) as *const u8), ((b"hdd_get_station_info\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        nl_buf_len = hdd_calculate_station_info_ie_size(hdd_sta_ctx);
        if (!((nl_buf_len) != 0)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: BSS ie size calculation failed\0".as_ptr()) as *const u8), ((b"hdd_get_station_info\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        skb = cfg80211_vendor_cmd_alloc_reply_skb((*(hdd_ctx)).wiphy, ((nl_buf_len) as i32));
        if (!(!(skb).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_cfg80211_vendor_cmd_alloc_reply_skb failed\0".as_ptr()) as *const u8), ((b"hdd_get_station_info\0".as_ptr()) as *const u8));
            return ((12 as i32)).wrapping_neg();
        }
        if ((hdd_populate_station_info_skb(skb, link_info)) != ((0 as u32))) {
            break '__lbl_fail;
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"STA Info:: SSID:%.*s, BSSID:%pM, freq:%d, Noise:%d, signal:%d, roam_count:%d, last_auth_type:%d, dot11mode:%d, disconnect_reason:%d, \0".as_ptr()) as *const u8), (32 as i32), (((&raw mut ((((*(hdd_sta_ctx)).cache_conn_info).last_ssid).SSID).ssId)) as *mut u8), (((&raw mut (((*(hdd_sta_ctx)).cache_conn_info).bssid).bytes)) as *mut u8), ((*(hdd_sta_ctx)).cache_conn_info).chan_freq, ((((((*(hdd_sta_ctx)).cache_conn_info).noise) as i32)).wrapping_add((100 as i32))), ((((((*(hdd_sta_ctx)).cache_conn_info).signal) as i32)).wrapping_add((100 as i32))), ((*(hdd_sta_ctx)).cache_conn_info).roam_count, hdd_convert_auth_type(((*(hdd_sta_ctx)).cache_conn_info).last_auth_type), hdd_convert_dot11mode(((*(hdd_sta_ctx)).cache_conn_info).dot11mode), (*(adapter)).last_disconnect_reason);
        return cfg80211_vendor_cmd_reply(skb);
    } // label: fail
    kfree_skb(skb);
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 1088
#[inline(always)]
unsafe extern "C" fn remote_station_put_u64(mut skb: *mut sk_buff, mut attrtype: i32, mut value: u64) -> i32 {
    return nla_put_u64_64bit(skb, attrtype, value, (24 as i32));
}

// source line 1111
unsafe extern "C" fn hdd_add_survey_info_sap_get_len() -> u32 {
    return (((12 as u64)) as u32);
}

// source line 1126
unsafe extern "C" fn hdd_add_survey_info_sap(mut skb: *mut sk_buff, mut stainfo: *mut hdd_station_info, mut idx: i32) -> i32 {
    let mut nla_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    '__lbl_fail: {
        nla_attr = nla_nest_start(skb, idx);
        if (!(!(nla_attr).is_null())) {
            break '__lbl_fail;
        }
        if (nla_put_u32(skb, (1 as i32), (*(stainfo)).freq)) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: put fail\0".as_ptr()) as *const u8), ((b"hdd_add_survey_info_sap\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        nla_nest_end(skb, nla_attr);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Remote STA freq: %d\0".as_ptr()) as *const u8), (*(stainfo)).freq);
        return (0 as i32);
    } // label: fail
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 1155
unsafe extern "C" fn hdd_add_tx_bitrate_sap_get_len() -> u32 {
    return (((9 as u64)) as u32);
}

// source line 1160
unsafe extern "C" fn hdd_add_sta_capability_get_len() -> u32 {
    return ((nla_total_size((((2u64)) as i32))) as u32);
}

// source line 1175
unsafe extern "C" fn hdd_add_tx_bitrate_sap(mut skb: *mut sk_buff, mut stainfo: *mut hdd_station_info, mut idx: i32) -> i32 {
    let mut nla_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    '__lbl_fail: {
        nla_attr = nla_nest_start(skb, idx);
        if (!(!(nla_attr).is_null())) {
            break '__lbl_fail;
        }
        if (nla_put_u8(skb, (7 as i32), (*(stainfo)).nss)) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: put fail\0".as_ptr()) as *const u8), ((b"hdd_add_tx_bitrate_sap\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        nla_nest_end(skb, nla_attr);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Remote STA VHT NSS: %d\0".as_ptr()) as *const u8), (((*(stainfo)).nss) as i32));
        return (0 as i32);
    } // label: fail
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 1205
unsafe extern "C" fn hdd_add_sta_info_sap_get_len() -> u32 {
    return (((((((9 as u64)).wrapping_add(((hdd_add_tx_bitrate_sap_get_len()) as u64)))).wrapping_add(((hdd_add_sta_capability_get_len()) as u64)))) as u32);
}

// source line 1223
unsafe extern "C" fn hdd_add_sta_info_sap(mut skb: *mut sk_buff, mut rssi: i8, mut stainfo: *mut hdd_station_info, mut idx: i32) -> i32 {
    let mut nla_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    '__lbl_fail: {
        nla_attr = nla_nest_start(skb, idx);
        if (!(!(nla_attr).is_null())) {
            break '__lbl_fail;
        }
        if (nla_put_u8(skb, (7 as i32), ((rssi) as u8))) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: put fail\0".as_ptr()) as *const u8), ((b"hdd_add_sta_info_sap\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        if (hdd_add_tx_bitrate_sap(skb, stainfo, (8 as i32))) != 0 {
            break '__lbl_fail;
        }
        nla_nest_end(skb, nla_attr);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Remote STA RSSI: %d\0".as_ptr()) as *const u8), ((((rssi) as i32)).wrapping_sub(((96 as i32)).wrapping_neg())));
        return (0 as i32);
    } // label: fail
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 1256
unsafe extern "C" fn hdd_add_link_standard_info_sap_get_len() -> u32 {
    return (((((((((((((((4 as u64)) as i32)) as u32)).wrapping_add(hdd_add_survey_info_sap_get_len()))).wrapping_add(hdd_add_sta_info_sap_get_len()))) as u64)).wrapping_add((8 as u64)))) as u32);
}

// source line 1275
unsafe extern "C" fn hdd_add_link_standard_info_sap(mut skb: *mut sk_buff, mut rssi: i8, mut stainfo: *mut hdd_station_info, mut idx: i32) -> i32 {
    let mut nla_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    '__lbl_fail: {
        nla_attr = nla_nest_start(skb, idx);
        if (!(!(nla_attr).is_null())) {
            break '__lbl_fail;
        }
        if (hdd_add_survey_info_sap(skb, stainfo, (84 as i32))) != 0 {
            break '__lbl_fail;
        }
        if (hdd_add_sta_info_sap(skb, rssi, stainfo, (21 as i32))) != 0 {
            break '__lbl_fail;
        }
        if (nla_put_u32(skb, (54 as i32), (*(stainfo)).reason_code)) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Reason code put fail\0".as_ptr()) as *const u8), ((b"hdd_add_link_standard_info_sap\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        if (nla_put_u16(skb, (171 as i32), (*(stainfo)).capability)) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: put fail\0".as_ptr()) as *const u8), ((b"hdd_add_link_standard_info_sap\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        nla_nest_end(skb, nla_attr);
        return (0 as i32);
    } // label: fail
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 1314
unsafe extern "C" fn hdd_add_ap_standard_info_sap_get_len(mut stainfo: *mut hdd_station_info) -> u32 {
    let mut len: u32 = (((((4 as u64)) as i32)) as u32);
    if (*(stainfo)).vht_present {
        { let __old = len; let __nv = __old.wrapping_add((((16 as u64)) as u32)); len = __nv; __nv };
    }
    if (*(stainfo)).ht_present {
        { let __old = len; let __nv = __old.wrapping_add((((30 as u64)) as u32)); len = __nv; __nv };
    }
    return len;
}

// source line 1338
unsafe extern "C" fn hdd_add_ap_standard_info_sap(mut skb: *mut sk_buff, mut stainfo: *mut hdd_station_info, mut idx: i32) -> i32 {
    let mut nla_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    '__lbl_fail: {
        nla_attr = nla_nest_start(skb, idx);
        if (!(!(nla_attr).is_null())) {
            break '__lbl_fail;
        }
        if (*(stainfo)).vht_present {
            if (nla_put(skb, (157 as i32), (((12u64)) as i32), (((((&raw mut (*(stainfo)).vht_caps)) as *mut ieee80211_vht_cap)) as *const core::ffi::c_void))) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: put fail\0".as_ptr()) as *const u8), ((b"hdd_add_ap_standard_info_sap\0".as_ptr()) as *const u8));
                break '__lbl_fail;
            }
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Remote STA VHT capabilities len:%u\0".as_ptr()) as *const u8), (((12u64)) as u32));
        }
        if (*(stainfo)).ht_present {
            if (nla_put(skb, (31 as i32), (((26u64)) as i32), (((((&raw mut (*(stainfo)).ht_caps)) as *mut ieee80211_ht_cap)) as *const core::ffi::c_void))) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: put fail\0".as_ptr()) as *const u8), ((b"hdd_add_ap_standard_info_sap\0".as_ptr()) as *const u8));
                break '__lbl_fail;
            }
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Remote STA HT capabilities len:%u\0".as_ptr()) as *const u8), (((26u64)) as u32));
        }
        nla_nest_end(skb, nla_attr);
        return (0 as i32);
    } // label: fail
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 1384
unsafe extern "C" fn hdd_decode_ch_width(mut ch_width: u32) -> u16 {
    match ((ch_width) as i128) {
        0 => '__kf_sw_1: {
            return (((20 as i32)) as u16);
        },
        1 => '__kf_sw_1: {
            return (((40 as i32)) as u16);
        },
        2 => '__kf_sw_1: {
            return (((80 as i32)) as u16);
        },
        3 | 4 => '__kf_sw_1: {
            return (((160 as i32)) as u16);
        },
        5 => '__kf_sw_1: {
            return (((320 as i32)) as u16);
        },
        _ => '__kf_sw_1: {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"invalid enum: %d\0".as_ptr()) as *const u8), ch_width);
            return (((20 as i32)) as u16);
        },
    }
    0 as u16
}

// source line 1415
unsafe extern "C" fn hdd_get_cached_station_remote(mut hdd_ctx: *mut hdd_context, mut adapter: *mut hdd_adapter, mut mac_addr: qdf_mac_addr) -> i32 {
    let mut stainfo: *mut hdd_station_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_info);
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut nl_buf_len: u32 = 0 as u32;
    let mut channel_width: u8 = 0 as u8;
    let mut channel_width_v2: u16 = 0 as u16;
    '__lbl_fail: {
        skb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        nl_buf_len = (((((16 as u64)) as i32)) as u32);
        stainfo = hdd_get_sta_info_by_mac((((&raw mut (*(adapter)).cache_sta_info_list)) as *mut hdd_sta_info_obj), (((((&raw mut (mac_addr).bytes)) as *mut u8)) as *const u8), (((9 as i32)) as u32), (((3 as i32)) as u32));
        if (!(!(stainfo).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer %pM not found\0".as_ptr()) as *const u8), ((b"hdd_get_cached_station_remote\0".as_ptr()) as *const u8), (((&raw mut (mac_addr).bytes)) as *mut u8));
            return ((22 as i32)).wrapping_neg();
        }
        { let __old = nl_buf_len; let __nv = __old.wrapping_add(((((((((((((((((((((hdd_add_link_standard_info_sap_get_len()).wrapping_add(hdd_add_ap_standard_info_sap_get_len(stainfo)))) as u64)).wrapping_add((5 as u64)))).wrapping_add((8 as u64)))).wrapping_add((8 as u64)))).wrapping_add((8 as u64)))).wrapping_add((5 as u64)))).wrapping_add((8 as u64)))).wrapping_add((8 as u64)))) as u32)); nl_buf_len = __nv; __nv };
        if (((*(stainfo)).assoc_req_ies).len) != 0 {
            { let __old = nl_buf_len; let __nv = __old.wrapping_add(((((*(stainfo)).assoc_req_ies).len).wrapping_add((((((4 as u64)) as i32)) as u32)))); nl_buf_len = __nv; __nv };
        }
        skb = cfg80211_vendor_cmd_alloc_reply_skb((*(hdd_ctx)).wiphy, ((nl_buf_len) as i32));
        if (!(!(skb).is_null())) {
            hdd_put_sta_info_ref((((&raw mut (*(adapter)).cache_sta_info_list)) as *mut hdd_sta_info_obj), (((&raw mut (stainfo))) as *mut *mut hdd_station_info), ((1 as i32)) != 0, (((9 as i32)) as u32));
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_cfg80211_vendor_cmd_alloc_reply_skb failed\0".as_ptr()) as *const u8), ((b"hdd_get_cached_station_remote\0".as_ptr()) as *const u8));
            return ((12 as i32)).wrapping_neg();
        }
        if (hdd_add_link_standard_info_sap(skb, (*(stainfo)).rssi, stainfo, (1 as i32))) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: link standard put fail\0".as_ptr()) as *const u8), ((b"hdd_get_cached_station_remote\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        if (hdd_add_ap_standard_info_sap(skb, stainfo, (2 as i32))) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ap standard put fail\0".as_ptr()) as *const u8), ((b"hdd_get_cached_station_remote\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        channel_width_v2 = hdd_decode_ch_width((*(stainfo)).ch_width);
        if ((((channel_width_v2) as i32)) > ((160 as i32))) {
            channel_width = (((160 as i32)) as u8);
        } else {
            channel_width = ((channel_width_v2) as u8);
        }
        if (((((nla_put_u32(skb, (18 as i32), (((*(stainfo)).support_mode) as u32))) != 0) || ((nla_put_u8(skb, (22 as i32), channel_width)) != 0))) || ((nla_put_u16(skb, (40 as i32), channel_width_v2)) != 0)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: remote ch put fail\0".as_ptr()) as *const u8), ((b"hdd_get_cached_station_remote\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        if (nla_put_u32(skb, (15 as i32), { let __a: u32 = (*(stainfo)).tx_rate; let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tx rate put fail\0".as_ptr()) as *const u8), ((b"hdd_get_cached_station_remote\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        if (nla_put_u32(skb, (16 as i32), { let __a: u32 = (*(stainfo)).rx_rate; let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: rx rate put fail\0".as_ptr()) as *const u8), ((b"hdd_get_cached_station_remote\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        if (nla_put_u32(skb, (5 as i32), (((*(stainfo)).dot11_mode) as u32))) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dot11 mode put fail\0".as_ptr()) as *const u8), ((b"hdd_get_cached_station_remote\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        if (!(((((*(stainfo)).rx_mc_bc_cnt) & (((((-2147483648i128) as i32)) as u32)))) != 0)) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"rx mc bc count is not supported by FW\0".as_ptr()) as *const u8));
        } else {
            if (nla_put_u32(skb, (26 as i32), (((*(stainfo)).rx_mc_bc_cnt) & ((((!(((-2147483648i128) as i32)))) as u32))))) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: rx mc bc put fail\0".as_ptr()) as *const u8), ((b"hdd_get_cached_station_remote\0".as_ptr()) as *const u8));
                break '__lbl_fail;
            } else {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"Remote STA RX mc_bc_count: %d\0".as_ptr()) as *const u8), (((*(stainfo)).rx_mc_bc_cnt) & ((((!(((-2147483648i128) as i32)))) as u32))));
            }
        }
        if ((*(stainfo)).rx_retry_cnt) != 0 {
            if (nla_put_u32(skb, (25 as i32), (*(stainfo)).rx_retry_cnt)) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: rx retry count put fail\0".as_ptr()) as *const u8), ((b"hdd_get_cached_station_remote\0".as_ptr()) as *const u8));
                break '__lbl_fail;
            }
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Remote STA retry count: %d\0".as_ptr()) as *const u8), (*(stainfo)).rx_retry_cnt);
        }
        if (((*(stainfo)).assoc_req_ies).len) != 0 {
            if (nla_put(skb, (38 as i32), ((((*(stainfo)).assoc_req_ies).len) as i32), ((((*(stainfo)).assoc_req_ies).ptr) as *const core::ffi::c_void))) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to put assoc req IEs\0".as_ptr()) as *const u8), ((b"hdd_get_cached_station_remote\0".as_ptr()) as *const u8));
                break '__lbl_fail;
            }
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Remote STA assoc req IE len: %d\0".as_ptr()) as *const u8), ((*(stainfo)).assoc_req_ies).len);
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Remote STA Info:: freq:%d, RSSI:%d, Tx NSS:%d, Reason code:%d,capability:0x%x, Supported mode:%d, chan_width:%d, Tx rate:%d,Rx rate:%d, dot11mode:%d\0".as_ptr()) as *const u8), (*(stainfo)).freq, (((*(stainfo)).rssi) as i32), (((*(stainfo)).nss) as i32), (*(stainfo)).reason_code, (((*(stainfo)).capability) as i32), (((*(stainfo)).support_mode) as i32), ((channel_width) as i32), (*(stainfo)).tx_rate, (*(stainfo)).rx_rate, (((*(stainfo)).dot11_mode) as i32));
        hdd_sta_info_detach((((&raw mut (*(adapter)).cache_sta_info_list)) as *mut hdd_sta_info_obj), (((&raw mut (stainfo))) as *mut *mut hdd_station_info));
        hdd_put_sta_info_ref((((&raw mut (*(adapter)).cache_sta_info_list)) as *mut hdd_sta_info_obj), (((&raw mut (stainfo))) as *mut *mut hdd_station_info), ((1 as i32)) != 0, (((9 as i32)) as u32));
        qdf_atomic_dec((((&raw mut (*(adapter)).cache_sta_count)) as *mut atomic_t));
        return cfg80211_vendor_cmd_reply(skb);
    } // label: fail
    hdd_put_sta_info_ref((((&raw mut (*(adapter)).cache_sta_info_list)) as *mut hdd_sta_info_obj), (((&raw mut (stainfo))) as *mut *mut hdd_station_info), ((1 as i32)) != 0, (((9 as i32)) as u32));
    kfree_skb(skb);
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 1565
unsafe extern "C" fn hdd_get_connected_station_info(mut link_info: *mut wlan_hdd_link_info, mut mac_addr: qdf_mac_addr, mut stainfo: *mut hdd_station_info) -> i32 {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut nl_buf_len: u32 = 0 as u32;
    let mut stats: *mut stats_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut stats_event);
    let mut txrx_rate: bool = false;
    let mut value: bool = false;
    let mut status: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    '__lbl_fail: {
        skb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        txrx_rate = ((0 as i32)) != 0;
        hdd_ctx = (*((*(link_info)).adapter)).hdd_ctx;
        nl_buf_len = (((((16 as u64)) as i32)) as u32);
        { let __old = nl_buf_len; let __nv = __old.wrapping_add((((58 as u64)) as u32)); nl_buf_len = __nv; __nv };
        status = ucfg_mlme_get_sap_get_peer_info((*(hdd_ctx)).psoc, (((&raw mut (value))) as *mut bool));
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to fetch sap ger peer info\0".as_ptr()) as *const u8), ((b"hdd_get_connected_station_info\0".as_ptr()) as *const u8));
        }
        if value {
            stats = wlan_cfg80211_mc_cp_stats_get_peer_stats((*(link_info)).vdev, (((((&raw mut (mac_addr).bytes)) as *mut u8)) as *const u8), (((&raw mut (ret))) as *mut i32));
            if (((ret) != 0) || ((!(!(stats).is_null())))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fail to get tx/rx rate\0".as_ptr()) as *const u8), ((b"hdd_get_connected_station_info\0".as_ptr()) as *const u8));
                wlan_cfg80211_mc_cp_stats_free_stats_event(stats);
            } else {
                txrx_rate = ((1 as i32)) != 0;
            }
        }
        if txrx_rate {
            (*(stainfo)).tx_rate = (*((*(stats)).peer_stats_info_ext)).tx_rate;
            (*(stainfo)).rx_rate = (*((*(stats)).peer_stats_info_ext)).rx_rate;
            (*(stainfo)).tx_packets = (*((*(stats)).peer_stats_info_ext)).tx_packets;
            (*(stainfo)).tx_bytes = (*((*(stats)).peer_stats_info_ext)).tx_bytes;
            (*(stainfo)).rx_packets = (*((*(stats)).peer_stats_info_ext)).rx_packets;
            (*(stainfo)).rx_bytes = (*((*(stats)).peer_stats_info_ext)).rx_bytes;
            { let __old = nl_buf_len; let __nv = __old.wrapping_add((((16 as u64)) as u32)); nl_buf_len = __nv; __nv };
            wlan_cfg80211_mc_cp_stats_free_stats_event(stats);
        }
        if (((((*(stainfo)).mode) as i32)) > ((0 as i32))) {
            { let __old = nl_buf_len; let __nv = __old.wrapping_add((((28 as u64)) as u32)); nl_buf_len = __nv; __nv };
        }
        qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: buflen %d hdrlen %d\0".as_ptr()) as *const u8), ((b"hdd_get_connected_station_info\0".as_ptr()) as *const u8), nl_buf_len, (((16 as u64)) as i32));
        skb = cfg80211_vendor_cmd_alloc_reply_skb((*(hdd_ctx)).wiphy, ((nl_buf_len) as i32));
        if (!(!(skb).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_cfg80211_vendor_cmd_alloc_reply_skb failed\0".as_ptr()) as *const u8), ((b"hdd_get_connected_station_info\0".as_ptr()) as *const u8));
            return ((12 as i32)).wrapping_neg();
        }
        qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: stainfo\0".as_ptr()) as *const u8), ((b"hdd_get_connected_station_info\0".as_ptr()) as *const u8));
        qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: maxrate %x tx_pkts %x tx_bytes %llx\0".as_ptr()) as *const u8), ((b"hdd_get_connected_station_info\0".as_ptr()) as *const u8), (*(stainfo)).max_phy_rate, (*(stainfo)).tx_packets, (*(stainfo)).tx_bytes);
        qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: rx_pkts %x rx_bytes %llx mode %x\0".as_ptr()) as *const u8), ((b"hdd_get_connected_station_info\0".as_ptr()) as *const u8), (*(stainfo)).rx_packets, (*(stainfo)).rx_bytes, (((*(stainfo)).mode) as i32));
        if (((((*(stainfo)).mode) as i32)) > ((0 as i32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: ampdu %d tx_stbc %d rx_stbc %d\0".as_ptr()) as *const u8), ((b"hdd_get_connected_station_info\0".as_ptr()) as *const u8), (((*(stainfo)).ampdu) as i32), (((*(stainfo)).tx_stbc) as i32), (((*(stainfo)).rx_stbc) as i32));
            qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: wmm %d chwidth %d sgi %d\0".as_ptr()) as *const u8), ((b"hdd_get_connected_station_info\0".as_ptr()) as *const u8), (((*(stainfo)).is_qos_enabled) as i32), (*(stainfo)).ch_width, (((*(stainfo)).sgi_enable) as i32));
        }
        if (((((((((((((nla_put_u32(skb, (10 as i32), (*(stainfo)).max_phy_rate)) != 0) || ((nla_put_u32(skb, (11 as i32), (*(stainfo)).tx_packets)) != 0))) || ((remote_station_put_u64(skb, (12 as i32), (*(stainfo)).tx_bytes)) != 0))) || ((nla_put_u32(skb, (13 as i32), (*(stainfo)).rx_packets)) != 0))) || ((remote_station_put_u64(skb, (14 as i32), (*(stainfo)).rx_bytes)) != 0))) || ((nla_put_u8(skb, (17 as i32), (((*(stainfo)).is_qos_enabled) as u8))) != 0))) || ((nla_put_u8(skb, (18 as i32), (*(stainfo)).mode)) != 0)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: put fail\0".as_ptr()) as *const u8), ((b"hdd_get_connected_station_info\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        if txrx_rate {
            if (((nla_put_u32(skb, (15 as i32), (*(stainfo)).tx_rate)) != 0) || ((nla_put_u32(skb, (16 as i32), (*(stainfo)).rx_rate)) != 0)) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: put fail\0".as_ptr()) as *const u8), ((b"hdd_get_connected_station_info\0".as_ptr()) as *const u8));
                break '__lbl_fail;
            } else {
                qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: tx_rate %x rx_rate %x\0".as_ptr()) as *const u8), ((b"hdd_get_connected_station_info\0".as_ptr()) as *const u8), (*(stainfo)).tx_rate, (*(stainfo)).rx_rate);
            }
        }
        if (((((*(stainfo)).mode) as i32)) > ((0 as i32))) {
            if (((((((((nla_put_u8(skb, (19 as i32), (((*(stainfo)).ampdu) as u8))) != 0) || ((nla_put_u8(skb, (20 as i32), (((*(stainfo)).tx_stbc) as u8))) != 0))) || ((nla_put_u8(skb, (21 as i32), (((*(stainfo)).rx_stbc) as u8))) != 0))) || ((nla_put_u8(skb, (22 as i32), (((*(stainfo)).ch_width) as u8))) != 0))) || ((nla_put_u8(skb, (23 as i32), (((*(stainfo)).sgi_enable) as u8))) != 0)) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: put fail\0".as_ptr()) as *const u8), ((b"hdd_get_connected_station_info\0".as_ptr()) as *const u8));
                break '__lbl_fail;
            }
        }
        return cfg80211_vendor_cmd_reply(skb);
    } // label: fail
    kfree_skb(skb);
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 1692
unsafe extern "C" fn hdd_get_station_remote(mut link_info: *mut wlan_hdd_link_info, mut mac_addr: qdf_mac_addr) -> i32 {
    let mut status: i32 = (0 as i32);
    let mut adapter: *mut hdd_adapter = (*(link_info)).adapter;
    let mut hdd_ctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    let mut stainfo: *mut hdd_station_info = hdd_get_sta_info_by_mac((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), (((((&raw mut (mac_addr).bytes)) as *mut u8)) as *const u8), (((10 as i32)) as u32), (((3 as i32)) as u32));
    if (!(!(stainfo).is_null())) {
        status = hdd_get_cached_station_remote(hdd_ctx, adapter, mac_addr);
        return status;
    }
    status = hdd_get_connected_station_info(link_info, mac_addr, stainfo);
    hdd_put_sta_info_ref((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), (((&raw mut (stainfo))) as *mut *mut hdd_station_info), ((1 as i32)) != 0, (((10 as i32)) as u32));
    return status;
}

// source line 1728
#[inline(always)]
unsafe extern "C" fn hdd_get_link_info_disconnect_receive(mut adapter: *mut hdd_adapter) -> *mut wlan_hdd_link_info {
    return (*(adapter)).discon_link_info;
}

// source line 1746
unsafe extern "C" fn __hdd_cfg80211_get_station_cmd(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut dev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut tb: [*mut nlattr; 4] = core::mem::zeroed::<[*mut nlattr; 4]>();
    let mut status: i32 = 0 as i32;
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut mac_addr: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    '__lbl_out: {
        hdd_ctx = ((wiphy_priv(wiphy)) as *mut hdd_context);
        dev = (*(wdev)).netdev;
        adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*(dev)).name)) as *mut u8));
        if ((hdd_get_conparam()) == ((((5 as i32)) as u32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__hdd_cfg80211_get_station_cmd\0".as_ptr()) as *const u8));
            status = ((1 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        status = __wlan_hdd_validate_context(hdd_ctx, ((b"__hdd_cfg80211_get_station_cmd\0".as_ptr()) as *const u8));
        if ((status) != ((0 as i32))) {
            break '__lbl_out;
        }
        status = wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (3 as i32), ((data) as *const nlattr), data_len, (((&raw const (hdd_get_station_policy))) as *const nla_policy));
        if (status) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid ATTR\0".as_ptr()) as *const u8), ((b"__hdd_cfg80211_get_station_cmd\0".as_ptr()) as *const u8));
            break '__lbl_out;
        }
        if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))).is_null() {
            link_info = hdd_get_link_info_disconnect_receive(adapter);
            if (!(!(link_info).is_null())) {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"link_info NULL\0".as_ptr()) as *const u8));
                status = ((22 as i32)).wrapping_neg();
                break '__lbl_out;
            }
            status = hdd_get_station_info(link_info);
        } else {
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))).is_null() {
                status = hdd_get_station_assoc_fail((*(adapter)).deflink);
            } else {
                if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((3 as i32)) as isize))).is_null() {
                    if (((((*(adapter)).device_mode) != ((((1 as i32)) as u32)))) && ((((*(adapter)).device_mode) != ((((3 as i32)) as u32))))) {
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid device_mode:%d\0".as_ptr()) as *const u8), ((b"__hdd_cfg80211_get_station_cmd\0".as_ptr()) as *const u8), (*(adapter)).device_mode);
                        status = ((22 as i32)).wrapping_neg();
                        break '__lbl_out;
                    }
                    nla_memcpy((((((&raw mut (mac_addr).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((3 as i32)) as isize))) as *const nlattr), (6 as i32));
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"STATION_REMOTE %pM\0".as_ptr()) as *const u8), (((&raw mut (mac_addr).bytes)) as *mut u8));
                    status = hdd_get_station_remote((*(adapter)).deflink, mac_addr);
                } else {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get station info cmd type failed\0".as_ptr()) as *const u8), ((b"__hdd_cfg80211_get_station_cmd\0".as_ptr()) as *const u8));
                    status = ((22 as i32)).wrapping_neg();
                    break '__lbl_out;
                }
            }
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    } // label: out
    return status;
    0 as i32
}

// source line 1816
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_cfg80211_get_station_cmd(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut errno: i32 = __osif_vdev_sync_op_start((*(wdev)).netdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"hdd_cfg80211_get_station_cmd\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __hdd_cfg80211_get_station_cmd(wiphy, wdev, data, data_len);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"hdd_cfg80211_get_station_cmd\0".as_ptr()) as *const u8));
    return errno;
}

// source line 1849
unsafe extern "C" fn hdd_get_peer_stats(mut adapter: *mut hdd_adapter, mut stainfo: *mut hdd_station_info) -> i32 {
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"hdd_get_peer_stats\0".as_ptr()) as *const u8));
    let mut peer_stats: *mut cdp_peer_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_peer_stats);
    let mut dp_stats: cds_vdev_dp_stats = core::mem::zeroed::<cds_vdev_dp_stats>();
    let mut stats: *mut stats_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut stats_event);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = (0 as i32);
    peer = wlan_objmgr_get_peer_by_mac((*((*(adapter)).hdd_ctx)).psoc, (((&raw mut ((*(stainfo)).sta_mac).bytes)) as *mut u8), (((81 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer not found with MAC %pM\0".as_ptr()) as *const u8), ((b"hdd_get_peer_stats\0".as_ptr()) as *const u8), (((&raw mut ((*(stainfo)).sta_mac).bytes)) as *mut u8));
        return ((22 as i32)).wrapping_neg();
    }
    vdev = wlan_peer_get_vdev(peer);
    if (!(!(vdev).is_null())) {
        wlan_objmgr_peer_release_ref(peer, (((81 as i32)) as u32));
        return ((22 as i32)).wrapping_neg();
    }
    wlan_objmgr_peer_release_ref(peer, (((81 as i32)) as u32));
    peer_stats = ((__qdf_mem_malloc((4032u64), ((b"hdd_get_peer_stats\0".as_ptr()) as *const u8), (((1878 as i32)) as u32))) as *mut cdp_peer_stats);
    if (!(!(peer_stats).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    status = cdp_host_get_peer_stats(((soc) as *mut cdp_soc_t), wlan_vdev_get_id(vdev), (((&raw mut ((*(stainfo)).sta_mac).bytes)) as *mut u8), peer_stats);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cdp_host_get_peer_stats failed\0".as_ptr()) as *const u8), ((b"hdd_get_peer_stats\0".as_ptr()) as *const u8));
        __qdf_mem_free(((peer_stats) as *mut core::ffi::c_void));
        return ((22 as i32)).wrapping_neg();
    }
    (*(stainfo)).rx_retry_cnt = ((*(peer_stats)).rx).rx_retries;
    if (!(ucfg_ipa_is_enabled())) {
        (*(stainfo)).rx_mc_bc_cnt = (((((((*(peer_stats)).rx).multicast).num).wrapping_add((((*(peer_stats)).rx).bcast).num))) as u32);
    } else {
        { let __lp = ((&raw mut (*(stainfo)).rx_mc_bc_cnt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((((((*(peer_stats)).rx).multicast).num).wrapping_add((((*(peer_stats)).rx).bcast).num))) as u32)); *__lp = __nv; __nv };
    }
    __qdf_mem_free(((peer_stats) as *mut core::ffi::c_void));
    peer_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_peer_stats);
    stats = wlan_cfg80211_mc_cp_stats_get_peer_stats(vdev, (((((&raw mut ((*(stainfo)).sta_mac).bytes)) as *mut u8)) as *const u8), (((&raw mut (ret))) as *mut i32));
    if (((ret) != 0) || ((!(!(stats).is_null())))) {
        wlan_cfg80211_mc_cp_stats_free_stats_event(stats);
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get peer stats info\0".as_ptr()) as *const u8), ((b"hdd_get_peer_stats\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if cds_dp_get_vdev_stats(wlan_vdev_get_id(vdev), (((&raw mut (dp_stats))) as *mut cds_vdev_dp_stats)) {
        (*(stainfo)).tx_retry_succeed = (dp_stats).tx_mpdu_success_with_retries;
    } else {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get dp vdev stats\0".as_ptr()) as *const u8), ((b"hdd_get_peer_stats\0".as_ptr()) as *const u8));
    }
    (*(stainfo)).tx_retry_exhaust = (0 as u32);
    (*(stainfo)).tx_total_fw = (*((*(stats)).peer_stats_info_ext)).tx_packets;
    (*(stainfo)).tx_retry_fw = (*((*(stats)).peer_stats_info_ext)).tx_retries;
    (*(stainfo)).tx_retry_exhaust_fw = (*((*(stats)).peer_stats_info_ext)).tx_failed;
    if ((*((*(stats)).peer_stats_info_ext)).num_tx_rate_counts) != 0 {
        (*(stainfo)).tx_pkt_per_mcs = ((__qdf_mem_malloc((((((*((*(stats)).peer_stats_info_ext)).num_tx_rate_counts) as u64)).wrapping_mul((4u64))), ((b"hdd_get_peer_stats\0".as_ptr()) as *const u8), (((1927 as i32)) as u32))) as *mut u32);
        if !((*(stainfo)).tx_pkt_per_mcs).is_null() {
            (*(stainfo)).num_tx_rate_count = (*((*(stats)).peer_stats_info_ext)).num_tx_rate_counts;
            qdf_mem_copy((((*(stainfo)).tx_pkt_per_mcs) as *mut core::ffi::c_void), (((*((*(stats)).peer_stats_info_ext)).tx_pkt_per_mcs) as *const core::ffi::c_void), (((((((*(stainfo)).num_tx_rate_count) as u64)).wrapping_mul((4u64)))) as u32));
        }
    }
    if ((*((*(stats)).peer_stats_info_ext)).num_rx_rate_counts) != 0 {
        (*(stainfo)).rx_pkt_per_mcs = ((__qdf_mem_malloc((((((*((*(stats)).peer_stats_info_ext)).num_rx_rate_counts) as u64)).wrapping_mul((4u64))), ((b"hdd_get_peer_stats\0".as_ptr()) as *const u8), (((1940 as i32)) as u32))) as *mut u32);
        if !((*(stainfo)).rx_pkt_per_mcs).is_null() {
            (*(stainfo)).num_rx_rate_count = (*((*(stats)).peer_stats_info_ext)).num_rx_rate_counts;
            qdf_mem_copy((((*(stainfo)).rx_pkt_per_mcs) as *mut core::ffi::c_void), (((*((*(stats)).peer_stats_info_ext)).rx_pkt_per_mcs) as *const core::ffi::c_void), (((((((*(stainfo)).num_rx_rate_count) as u64)).wrapping_mul((4u64)))) as u32));
        }
    }
    if (!(((*(stats)).num_peer_adv_stats) != 0)) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Failed to get peer adv stats info\0".as_ptr()) as *const u8));
        (*(stainfo)).rx_fcs_count = (0 as u32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(stats)).num_peer_adv_stats))) { break '__kf_loop_1; }
            if (!((qdf_mem_cmp((((((&raw mut ((*(stainfo)).sta_mac).bytes)) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut ((*((*(stats)).peer_adv_stats).wrapping_offset((i) as isize))).peer_macaddr)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0)) {
                (*(stainfo)).rx_fcs_count = ((*((*(stats)).peer_adv_stats).wrapping_offset((i) as isize))).fcs_count;
                break '__kf_loop_1;
            }
        }
    }
    wlan_cfg80211_mc_cp_stats_free_stats_event(stats);
    return ret;
}

// source line 1979
unsafe extern "C" fn hdd_free_tx_rx_pkts_per_mcs(mut stainfo: *mut hdd_station_info) {
    if !((*(stainfo)).tx_pkt_per_mcs).is_null() {
        __qdf_mem_free((((*(stainfo)).tx_pkt_per_mcs) as *mut core::ffi::c_void));
        (*(stainfo)).tx_pkt_per_mcs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    }
    if !((*(stainfo)).rx_pkt_per_mcs).is_null() {
        __qdf_mem_free((((*(stainfo)).rx_pkt_per_mcs) as *mut core::ffi::c_void));
        (*(stainfo)).rx_pkt_per_mcs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    }
}

// source line 2002
unsafe extern "C" fn hdd_add_peer_stats_get_len(mut stainfo: *mut hdd_station_info) -> u32 {
    let mut tx_count_size: u32 = (0 as u32);
    let mut rx_count_size: u32 = (0 as u32);
    let mut i: u16 = 0 as u16;
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(stainfo)).num_tx_rate_count))) { break '__kf_loop_1; }
            { let __old = tx_count_size; let __nv = __old.wrapping_add(((nla_attr_size((((4u64)) as i32))) as u32)); tx_count_size = __nv; __nv };
        }
    }
    {
        i = (0 as u16);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(stainfo)).num_rx_rate_count))) { break '__kf_loop_2; }
            { let __old = rx_count_size; let __nv = __old.wrapping_add(((nla_attr_size((((4u64)) as i32))) as u32)); rx_count_size = __nv; __nv };
        }
    }
    return ((((((((((((((((((((nla_attr_size((((4u64)) as i32))).wrapping_add(nla_attr_size((((4u64)) as i32))))).wrapping_add(nla_attr_size((((4u64)) as i32))))).wrapping_add(nla_attr_size((((4u64)) as i32))))).wrapping_add(nla_attr_size((((4u64)) as i32))))).wrapping_add(nla_attr_size((((4u64)) as i32))))).wrapping_add(nla_attr_size((((4u64)) as i32))))).wrapping_add(nla_attr_size((((4u64)) as i32))))) as u32)).wrapping_add(tx_count_size))).wrapping_add(rx_count_size));
}

// source line 2033
unsafe extern "C" fn hdd_get_pmf_bcn_protect_stats_len(mut link_info: *mut wlan_hdd_link_info) -> u32 {
    if (!((((*(link_info)).hdd_stats).bcn_protect_stats).pmf_bcn_stats_valid)) {
        return (0 as u32);
    }
    return ((((nla_total_size((((4u64)) as i32))).wrapping_mul((4 as i32)))) as u32);
}

// source line 2043
unsafe extern "C" fn hdd_get_connect_fail_reason_code_len(mut adapter: *mut hdd_adapter) -> u32 {
    if (((*(adapter)).connect_req_status) == ((0 as u32))) {
        return (0 as u32);
    }
    return ((nla_total_size((((4u64)) as i32))) as u32);
}

// source line 2061
unsafe extern "C" fn hdd_add_pmf_bcn_protect_stats(mut skb: *mut sk_buff, mut link_info: *mut wlan_hdd_link_info) -> i32 {
    let mut hdd_stats: *mut hdd_stats = (((&raw mut (*(link_info)).hdd_stats)) as *mut hdd_stats);
    if (!(((*(hdd_stats)).bcn_protect_stats).pmf_bcn_stats_valid)) {
        return (0 as i32);
    }
    ((*(hdd_stats)).bcn_protect_stats).pmf_bcn_stats_valid = ((0 as i32)) != 0;
    if (((((((nla_put_u32(skb, (39 as i32), ((*(hdd_stats)).bcn_protect_stats).igtk_mic_fail_cnt)) != 0) || ((nla_put_u32(skb, (40 as i32), ((*(hdd_stats)).bcn_protect_stats).igtk_replay_cnt)) != 0))) || ((nla_put_u32(skb, (41 as i32), ((*(hdd_stats)).bcn_protect_stats).bcn_mic_fail_cnt)) != 0))) || ((nla_put_u32(skb, (42 as i32), ((*(hdd_stats)).bcn_protect_stats).bcn_replay_cnt)) != 0)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: put fail\0".as_ptr()) as *const u8), ((b"hdd_add_pmf_bcn_protect_stats\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 2097
unsafe extern "C" fn hdd_get_big_data_stats_len(mut link_info: *mut wlan_hdd_link_info) -> u32 {
    let mut len: u32 = 0 as u32;
    let mut big_data_stats: *mut big_data_stats_event = (((&raw mut (*(link_info)).big_data_stats)) as *mut big_data_stats_event);
    len = ((((((((((((((nla_total_size((((4u64)) as i32))).wrapping_add(nla_total_size((((4u64)) as i32))))).wrapping_add(nla_total_size((((4u64)) as i32))))).wrapping_add(nla_total_size((((4u64)) as i32))))).wrapping_add(nla_total_size((((4u64)) as i32))))).wrapping_add(nla_total_size((((4u64)) as i32))))).wrapping_add(nla_total_size((((4u64)) as i32))))) as u32);
    { let __old = len; let __nv = __old.wrapping_add(((((nla_total_size((((4u64)) as i32))).wrapping_mul((3 as i32)))) as u32)); len = __nv; __nv };
    return len;
}

// source line 2126
unsafe extern "C" fn hdd_big_data_pack_resp_nlmsg(mut skb: *mut sk_buff, mut link_info: *mut wlan_hdd_link_info) -> i32 {
    let mut hdd_sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut hdd_ctx: *mut hdd_context = (*((*(link_info)).adapter)).hdd_ctx;
    let mut big_data_stats: *mut big_data_stats_event = (((&raw mut (*(link_info)).big_data_stats)) as *mut big_data_stats_event);
    hdd_sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
    if (!(!(hdd_sta_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid station context\0".as_ptr()) as *const u8), ((b"hdd_big_data_pack_resp_nlmsg\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (nla_put_u32(skb, (44 as i32), (*(big_data_stats)).last_tx_data_rate_kbps)) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: latest tx rate put fail\0".as_ptr()) as *const u8), ((b"hdd_big_data_pack_resp_nlmsg\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if wlan_reg_is_5ghz_ch_freq(((*(hdd_sta_ctx)).cache_conn_info).chan_freq) {
        if (nla_put_u32(skb, (30 as i32), (*(big_data_stats)).target_power_ofdm)) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: 5G ofdm power put fail\0".as_ptr()) as *const u8), ((b"hdd_big_data_pack_resp_nlmsg\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
    } else {
        if wlan_reg_is_24ghz_ch_freq(((*(hdd_sta_ctx)).cache_conn_info).chan_freq) {
            if (nla_put_u32(skb, (28 as i32), (*(big_data_stats)).target_power_ofdm)) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: 2.4G ofdm power put fail\0".as_ptr()) as *const u8), ((b"hdd_big_data_pack_resp_nlmsg\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            if (nla_put_u32(skb, (27 as i32), (*(big_data_stats)).target_power_dsss)) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target power dsss put fail\0".as_ptr()) as *const u8), ((b"hdd_big_data_pack_resp_nlmsg\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    if (nla_put_u32(skb, (45 as i32), (*(big_data_stats)).last_tx_data_rix)) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: last rix rate put fail\0".as_ptr()) as *const u8), ((b"hdd_big_data_pack_resp_nlmsg\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (nla_put_u32(skb, (46 as i32), (*(big_data_stats)).tsf_out_of_sync)) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tsf out of sync put fail\0".as_ptr()) as *const u8), ((b"hdd_big_data_pack_resp_nlmsg\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (nla_put_u32(skb, (35 as i32), (((*(big_data_stats)).ani_level) as u32))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ani level put fail\0".as_ptr()) as *const u8), ((b"hdd_big_data_pack_resp_nlmsg\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (nla_put_u32(skb, (34 as i32), (*(big_data_stats)).last_data_tx_pwr)) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: last data tx power put fail\0".as_ptr()) as *const u8), ((b"hdd_big_data_pack_resp_nlmsg\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (nla_put_u32(skb, (47 as i32), wlan_cm_get_roam_states((*(hdd_ctx)).psoc, (*(link_info)).vdev_id, (0 as u32)))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roam trigger reason put fail\0".as_ptr()) as *const u8), ((b"hdd_big_data_pack_resp_nlmsg\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (nla_put_u32(skb, (48 as i32), wlan_cm_get_roam_states((*(hdd_ctx)).psoc, (*(link_info)).vdev_id, (((2 as i32)) as u32)))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roam fail reason put fail\0".as_ptr()) as *const u8), ((b"hdd_big_data_pack_resp_nlmsg\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (nla_put_u32(skb, (49 as i32), wlan_cm_get_roam_states((*(hdd_ctx)).psoc, (*(link_info)).vdev_id, (((1 as i32)) as u32)))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roam invoke fail reason put fail\0".as_ptr()) as *const u8), ((b"hdd_big_data_pack_resp_nlmsg\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 2230
unsafe extern "C" fn hdd_reset_roam_params(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) {
    wlan_cm_update_roam_states(psoc, vdev_id, (0 as u32), (0 as u32));
    wlan_cm_update_roam_states(psoc, vdev_id, (0 as u32), (((2 as i32)) as u32));
    wlan_cm_update_roam_states(psoc, vdev_id, (0 as u32), (((1 as i32)) as u32));
}

// source line 2265
unsafe extern "C" fn hdd_add_connect_fail_reason_code(mut skb: *mut sk_buff, mut adapter: *mut hdd_adapter) -> i32 {
    let mut reason: u32 = osif_cm_mac_to_qca_connect_fail_reason((*(adapter)).connect_req_status);
    if (!((reason) != 0)) {
        return (0 as i32);
    }
    if (nla_put_u32(skb, (43 as i32), reason)) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: put fail\0".as_ptr()) as *const u8), ((b"hdd_add_connect_fail_reason_code\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 2292
unsafe extern "C" fn hdd_add_peer_stats(mut skb: *mut sk_buff, mut stainfo: *mut hdd_station_info) -> i32 {
    let mut nla_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut i: u8 = 0 as u8;
    '__lbl_fail: {
        if (nla_put_u32(skb, (4 as i32), (*(stainfo)).rx_retry_cnt)) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to put rx_retry_cnt\0".as_ptr()) as *const u8), ((b"hdd_add_peer_stats\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        if (nla_put_u32(skb, (5 as i32), (*(stainfo)).rx_mc_bc_cnt)) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to put rx_mc_bc_cnt\0".as_ptr()) as *const u8), ((b"hdd_add_peer_stats\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        if (nla_put_u32(skb, (6 as i32), (*(stainfo)).tx_retry_succeed)) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to put tx_retry_succeed\0".as_ptr()) as *const u8), ((b"hdd_add_peer_stats\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        if (nla_put_u32(skb, (7 as i32), (*(stainfo)).tx_retry_exhaust)) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to put tx_retry_exhaust\0".as_ptr()) as *const u8), ((b"hdd_add_peer_stats\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        if (nla_put_u32(skb, (8 as i32), (*(stainfo)).tx_total_fw)) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to put tx_total_fw\0".as_ptr()) as *const u8), ((b"hdd_add_peer_stats\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        if (nla_put_u32(skb, (9 as i32), (*(stainfo)).tx_retry_fw)) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to put tx_retry_fw\0".as_ptr()) as *const u8), ((b"hdd_add_peer_stats\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        if (nla_put_u32(skb, (10 as i32), (*(stainfo)).tx_retry_exhaust_fw)) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to put tx_retry_exhaust_fw\0".as_ptr()) as *const u8), ((b"hdd_add_peer_stats\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        if (nla_put_u32(skb, (20 as i32), (*(stainfo)).rx_fcs_count)) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to put rx_fcs_count\0".as_ptr()) as *const u8), ((b"hdd_add_peer_stats\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        nla_attr = nla_nest_start(skb, (51 as i32));
        if (!(!(nla_attr).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla nest start for tx packets fail\0".as_ptr()) as *const u8), ((b"hdd_add_peer_stats\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(stainfo)).num_tx_rate_count))) { break '__kf_loop_1; }
                if (nla_put_u32(skb, (51 as i32), (*((*(stainfo)).tx_pkt_per_mcs).wrapping_offset((i) as isize)))) != 0 {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to put tx_rate_count for MCS[%d]\0".as_ptr()) as *const u8), ((b"hdd_add_peer_stats\0".as_ptr()) as *const u8), ((i) as i32));
                    break '__lbl_fail;
                }
            }
        }
        nla_nest_end(skb, nla_attr);
        nla_attr = nla_nest_start(skb, (52 as i32));
        if (!(!(nla_attr).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla nest start for rx packets fail\0".as_ptr()) as *const u8), ((b"hdd_add_peer_stats\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        {
            i = (0 as u8);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(stainfo)).num_rx_rate_count))) { break '__kf_loop_2; }
                if (nla_put_u32(skb, (51 as i32), (*((*(stainfo)).rx_pkt_per_mcs).wrapping_offset((i) as isize)))) != 0 {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to put rx_rate_count for MCS[%d]\0".as_ptr()) as *const u8), ((b"hdd_add_peer_stats\0".as_ptr()) as *const u8), ((i) as i32));
                    break '__lbl_fail;
                }
            }
        }
        nla_nest_end(skb, nla_attr);
        hdd_free_tx_rx_pkts_per_mcs(stainfo);
        return (0 as i32);
    } // label: fail
    hdd_free_tx_rx_pkts_per_mcs(stainfo);
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 2398
unsafe extern "C" fn hdd_get_connected_station_info_ex(mut hdd_ctx: *mut hdd_context, mut adapter: *mut hdd_adapter, mut stainfo: *mut hdd_station_info) -> i32 {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut nl_buf_len: u32 = 0 as u32;
    let mut guard_interval: u32 = 0 as u32;
    let mut sap_get_peer_info: bool = false;
    let mut sta_flags: nl80211_sta_flag_update = core::mem::zeroed::<nl80211_sta_flag_update>();
    let mut mac_addr: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut status: u32 = 0 as u32;
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    let mut __ticks__2: u64 = 0 as u64;
    let mut rate_limited__3: bool = false;
    let mut __ticks__5: u64 = 0 as u64;
    let mut rate_limited__6: bool = false;
    let mut __ticks__8: u64 = 0 as u64;
    let mut rate_limited__9: bool = false;
    let mut __ticks__11: u64 = 0 as u64;
    let mut rate_limited__12: bool = false;
    let mut __ticks__14: u64 = 0 as u64;
    let mut rate_limited__15: bool = false;
    let mut __ticks__17: u64 = 0 as u64;
    let mut rate_limited__18: bool = false;
    let mut __ticks__20: u64 = 0 as u64;
    let mut rate_limited__21: bool = false;
    '__lbl_fail: {
        skb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        sta_flags = { let mut __init: nl80211_sta_flag_update = core::mem::zeroed();
__init.mask = (0 as u32);
__init };
        if (hdd_get_peer_stats(adapter, stainfo)) != 0 {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd_get_peer_stats fail\0".as_ptr()) as *const u8), ((b"hdd_get_connected_station_info_ex\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return ((22 as i32)).wrapping_neg();
        }
        nl_buf_len = (((((16 as u64)) as i32)) as u32);
        { let __old = nl_buf_len; let __nv = __old.wrapping_add(((nla_attr_size((6 as i32))) as u32)); nl_buf_len = __nv; __nv };
        status = ucfg_mlme_get_sap_get_peer_info((*(hdd_ctx)).psoc, (((&raw mut (sap_get_peer_info))) as *mut bool));
        if ((status) != ((0 as u32))) {
            { static mut __last_ticks__1: u64 = 0 as u64;
let mut __ticks__2: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__3: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__1).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__2))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to fetch sap ger peer info\0".as_ptr()) as *const u8), ((b"hdd_get_connected_station_info_ex\0".as_ptr()) as *const u8));
    __last_ticks__1 = __ticks__2;
    rate_limited__3 = ((0 as i32)) != 0;
}
rate_limited__3 };
        }
        if sap_get_peer_info {
            { let __old = nl_buf_len; let __nv = __old.wrapping_add(hdd_add_peer_stats_get_len(stainfo)); nl_buf_len = __nv; __nv };
        }
        if (((((*(stainfo)).mode) as i32)) > ((0 as i32))) {
            { let __old = nl_buf_len; let __nv = __old.wrapping_add(((((nla_attr_size((((8u64)) as i32))).wrapping_add(nla_attr_size((((4u64)) as i32))))) as u32)); nl_buf_len = __nv; __nv };
        }
        skb = cfg80211_vendor_cmd_alloc_reply_skb((*(hdd_ctx)).wiphy, ((nl_buf_len) as i32));
        if (!(!(skb).is_null())) {
            { static mut __last_ticks__4: u64 = 0 as u64;
let mut __ticks__5: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__6: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__4).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__5))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_cfg80211_vendor_cmd_alloc_reply_skb failed\0".as_ptr()) as *const u8), ((b"hdd_get_connected_station_info_ex\0".as_ptr()) as *const u8));
    __last_ticks__4 = __ticks__5;
    rate_limited__6 = ((0 as i32)) != 0;
}
rate_limited__6 };
            return ((12 as i32)).wrapping_neg();
        }
        if qdf_is_macaddr_zero((((((&raw mut (*(stainfo)).mld_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
            mac_addr = (((((((((&raw mut ((*(stainfo)).sta_mac).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const u8);
        } else {
            mac_addr = (((((((((&raw mut ((*(stainfo)).mld_addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const u8);
        }
        if (nla_put(skb, (1 as i32), (6 as i32), ((mac_addr) as *const core::ffi::c_void))) != 0 {
            { static mut __last_ticks__7: u64 = 0 as u64;
let mut __ticks__8: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__9: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__7).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__8))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to put MAC address\0".as_ptr()) as *const u8), ((b"hdd_get_connected_station_info_ex\0".as_ptr()) as *const u8));
    __last_ticks__7 = __ticks__8;
    rate_limited__9 = ((0 as i32)) != 0;
}
rate_limited__9 };
            break '__lbl_fail;
        }
        if (((((sap_get_peer_info) as i32)) != 0) && ((hdd_add_peer_stats(skb, stainfo)) != 0)) {
            { static mut __last_ticks__10: u64 = 0 as u64;
let mut __ticks__11: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__12: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__10).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__11))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd_add_peer_stats fail\0".as_ptr()) as *const u8), ((b"hdd_get_connected_station_info_ex\0".as_ptr()) as *const u8));
    __last_ticks__10 = __ticks__11;
    rate_limited__12 = ((0 as i32)) != 0;
}
rate_limited__12 };
            break '__lbl_fail;
        }
        if (((((*(stainfo)).mode) as i32)) > ((0 as i32))) {
            core::ptr::write_unaligned(((&raw mut (sta_flags).mask)) as *mut u32, (((7 as i32)) as u32));
            if (*(stainfo)).ampdu {
                { let __up = ((&raw mut (sta_flags).set)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((1 as i32)) as u32))); core::ptr::write_unaligned(__up, __nv); __nv };
            }
            if (*(stainfo)).tx_stbc {
                { let __up = ((&raw mut (sta_flags).set)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((2 as i32)) as u32))); core::ptr::write_unaligned(__up, __nv); __nv };
            }
            if (*(stainfo)).rx_stbc {
                { let __up = ((&raw mut (sta_flags).set)) as *mut u32; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((4 as i32)) as u32))); core::ptr::write_unaligned(__up, __nv); __nv };
            }
            if (nla_put(skb, (2 as i32), (((8u64)) as i32), (((((&raw mut (sta_flags))) as *mut nl80211_sta_flag_update)) as *const core::ffi::c_void))) != 0 {
                { static mut __last_ticks__13: u64 = 0 as u64;
let mut __ticks__14: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__15: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__13).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__14))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to put STA flags\0".as_ptr()) as *const u8), ((b"hdd_get_connected_station_info_ex\0".as_ptr()) as *const u8));
    __last_ticks__13 = __ticks__14;
    rate_limited__15 = ((0 as i32)) != 0;
}
rate_limited__15 };
                break '__lbl_fail;
            }
            match (((*(stainfo)).guard_interval) as i128) {
                0 => '__kf_sw_1: {
                    guard_interval = (0 as u32);
                    break '__kf_sw_1;
                },
                1 => '__kf_sw_1: {
                    guard_interval = (((1 as i32)) as u32);
                    break '__kf_sw_1;
                },
                2 => '__kf_sw_1: {
                    guard_interval = (((2 as i32)) as u32);
                    break '__kf_sw_1;
                },
                3 => '__kf_sw_1: {
                    guard_interval = (((3 as i32)) as u32);
                    break '__kf_sw_1;
                },
                _ => '__kf_sw_1: {
                    { static mut __last_ticks__16: u64 = 0 as u64;
let mut __ticks__17: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__18: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__16).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__17))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid guard_interval %d\0".as_ptr()) as *const u8), ((b"hdd_get_connected_station_info_ex\0".as_ptr()) as *const u8), (*(stainfo)).guard_interval);
    __last_ticks__16 = __ticks__17;
    rate_limited__18 = ((0 as i32)) != 0;
}
rate_limited__18 };
                    break '__lbl_fail;
                },
            }
            if (nla_put_u32(skb, (3 as i32), guard_interval)) != 0 {
                { static mut __last_ticks__19: u64 = 0 as u64;
let mut __ticks__20: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__21: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__19).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__20))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to put guard_interval\0".as_ptr()) as *const u8), ((b"hdd_get_connected_station_info_ex\0".as_ptr()) as *const u8));
    __last_ticks__19 = __ticks__20;
    rate_limited__21 = ((0 as i32)) != 0;
}
rate_limited__21 };
                break '__lbl_fail;
            }
        }
        return cfg80211_vendor_cmd_reply(skb);
    } // label: fail
    kfree_skb(skb);
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 2513
unsafe extern "C" fn hdd_get_station_remote_ex(mut hdd_ctx: *mut hdd_context, mut adapter: *mut hdd_adapter, mut mac_addr: qdf_mac_addr) -> i32 {
    let mut stainfo: *mut hdd_station_info = hdd_get_sta_info_by_mac((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), (((((&raw mut (mac_addr).bytes)) as *mut u8)) as *const u8), (((10 as i32)) as u32), (((3 as i32)) as u32));
    let mut status: i32 = 0 as i32;
    if (!(!(stainfo).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get peer STA %pM\0".as_ptr()) as *const u8), ((b"hdd_get_station_remote_ex\0".as_ptr()) as *const u8), (((&raw mut (mac_addr).bytes)) as *mut u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((6 as i32)).wrapping_neg();
    }
    status = hdd_get_connected_station_info_ex(hdd_ctx, adapter, stainfo);
    hdd_put_sta_info_ref((((&raw mut (*(adapter)).sta_info_list)) as *mut hdd_sta_info_obj), (((&raw mut (stainfo))) as *mut *mut hdd_station_info), ((1 as i32)) != 0, (((10 as i32)) as u32));
    return status;
}

// source line 2544
unsafe extern "C" fn hdd_get_station_info_ex(mut link_info: *mut wlan_hdd_link_info) -> i32 {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut nl_buf_len: u32 = 0 as u32;
    let mut connect_fail_rsn_len: u32 = 0 as u32;
    let mut hdd_sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut big_data_stats_req: bool = false;
    let mut big_data_fw_support: bool = false;
    let mut ret: i32 = 0 as i32;
    let mut stainfo: *mut hdd_station_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_info);
    let mut peer_mac_addr: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    let mut __ticks__2: u64 = 0 as u64;
    let mut rate_limited__3: bool = false;
    let mut __ticks__5: u64 = 0 as u64;
    let mut rate_limited__6: bool = false;
    let mut __ticks__8: u64 = 0 as u64;
    let mut rate_limited__9: bool = false;
    let mut __ticks__11: u64 = 0 as u64;
    let mut rate_limited__12: bool = false;
    let mut __ticks__14: u64 = 0 as u64;
    let mut rate_limited__15: bool = false;
    let mut __ticks__17: u64 = 0 as u64;
    let mut rate_limited__18: bool = false;
    let mut __ticks__20: u64 = 0 as u64;
    let mut rate_limited__21: bool = false;
    let mut __ticks__23: u64 = 0 as u64;
    let mut rate_limited__24: bool = false;
    let mut __ticks__26: u64 = 0 as u64;
    let mut rate_limited__27: bool = false;
    let mut __ticks__29: u64 = 0 as u64;
    let mut rate_limited__30: bool = false;
    '__lbl_free_sta_info: {
        '__lbl_error: {
            adapter = (*(link_info)).adapter;
            hdd_ctx = (*(adapter)).hdd_ctx;
            nl_buf_len = (0 as u32);
            big_data_stats_req = ((0 as i32)) != 0;
            big_data_fw_support = ((0 as i32)) != 0;
            stainfo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_info);
            hdd_sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
            ucfg_mc_cp_get_big_data_fw_support((*(hdd_ctx)).psoc, (((&raw mut (big_data_fw_support))) as *mut bool));
            if (((((hdd_cm_is_disconnected(link_info)) as i32)) != 0) && ((((big_data_fw_support) as i32)) != 0)) {
                big_data_stats_req = ((1 as i32)) != 0;
            }
            if (wlan_hdd_get_station_stats(link_info)) != 0 {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_hdd_get_station_stats fail\0".as_ptr()) as *const u8), ((b"hdd_get_station_info_ex\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            }
            wlan_hdd_get_peer_rx_rate_stats(link_info);
            if hdd_cm_is_vdev_connected(link_info) {
                peer_mac_addr = (((&raw mut ((((*(link_info)).session).station).conn_info).bssid)) as *mut qdf_mac_addr);
                stainfo = ((__qdf_mem_malloc((512u64), ((b"hdd_get_station_info_ex\0".as_ptr()) as *const u8), (((2570 as i32)) as u32))) as *mut hdd_station_info);
                if !(stainfo).is_null() {
                    qdf_mem_copy((((((&raw mut (*(stainfo)).sta_mac)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), ((peer_mac_addr) as *const core::ffi::c_void), (((6 as i32)) as u32));
                    if (hdd_get_peer_stats(adapter, stainfo)) != 0 {
                        { static mut __last_ticks__1: u64 = 0 as u64;
let mut __ticks__2: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__3: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__1).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__2))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd_get_peer_stats fail\0".as_ptr()) as *const u8), ((b"hdd_get_station_info_ex\0".as_ptr()) as *const u8));
    __last_ticks__1 = __ticks__2;
    rate_limited__3 = ((0 as i32)) != 0;
}
rate_limited__3 };
                    }
                }
            }
            if big_data_stats_req {
                if (wlan_hdd_get_big_data_station_stats(link_info)) != 0 {
                    { static mut __last_ticks__4: u64 = 0 as u64;
let mut __ticks__5: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__6: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__4).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__5))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_hdd_get_big_data_station_stats fail\0".as_ptr()) as *const u8), ((b"hdd_get_station_info_ex\0".as_ptr()) as *const u8));
    __last_ticks__4 = __ticks__5;
    rate_limited__6 = ((0 as i32)) != 0;
}
rate_limited__6 };
                    break '__lbl_free_sta_info;
                }
                nl_buf_len = hdd_get_big_data_stats_len(link_info);
            }
            { let __old = nl_buf_len; let __nv = __old.wrapping_add(hdd_get_pmf_bcn_protect_stats_len(link_info)); nl_buf_len = __nv; __nv };
            connect_fail_rsn_len = hdd_get_connect_fail_reason_code_len(adapter);
            { let __old = nl_buf_len; let __nv = __old.wrapping_add(connect_fail_rsn_len); nl_buf_len = __nv; __nv };
            { let __old = nl_buf_len; let __nv = __old.wrapping_add(hdd_get_uplink_delay_len(adapter)); nl_buf_len = __nv; __nv };
            if !(stainfo).is_null() {
                { let __old = nl_buf_len; let __nv = __old.wrapping_add(hdd_add_peer_stats_get_len(stainfo)); nl_buf_len = __nv; __nv };
            }
            if (!((nl_buf_len) != 0)) {
                { static mut __last_ticks__7: u64 = 0 as u64;
let mut __ticks__8: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__9: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__7).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__8))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get bcn pmf stats\0".as_ptr()) as *const u8), ((b"hdd_get_station_info_ex\0".as_ptr()) as *const u8));
    __last_ticks__7 = __ticks__8;
    rate_limited__9 = ((0 as i32)) != 0;
}
rate_limited__9 };
                break '__lbl_free_sta_info;
            }
            { let __old = nl_buf_len; let __nv = __old.wrapping_add((((((16 as u64)) as i32)) as u32)); nl_buf_len = __nv; __nv };
            skb = cfg80211_vendor_cmd_alloc_reply_skb((*(hdd_ctx)).wiphy, ((nl_buf_len) as i32));
            if (!(!(skb).is_null())) {
                { static mut __last_ticks__10: u64 = 0 as u64;
let mut __ticks__11: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__12: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__10).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__11))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_cfg80211_vendor_cmd_alloc_reply_skb failed\0".as_ptr()) as *const u8), ((b"hdd_get_station_info_ex\0".as_ptr()) as *const u8));
    __last_ticks__10 = __ticks__11;
    rate_limited__12 = ((0 as i32)) != 0;
}
rate_limited__12 };
                break '__lbl_free_sta_info;
            }
            if (hdd_add_pmf_bcn_protect_stats(skb, link_info)) != 0 {
                { static mut __last_ticks__13: u64 = 0 as u64;
let mut __ticks__14: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__15: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__13).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__14))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd_add_pmf_bcn_protect_stats fail\0".as_ptr()) as *const u8), ((b"hdd_get_station_info_ex\0".as_ptr()) as *const u8));
    __last_ticks__13 = __ticks__14;
    rate_limited__15 = ((0 as i32)) != 0;
}
rate_limited__15 };
                break '__lbl_error;
            }
            if (connect_fail_rsn_len) != 0 {
                if (hdd_add_connect_fail_reason_code(skb, adapter)) != 0 {
                    { static mut __last_ticks__16: u64 = 0 as u64;
let mut __ticks__17: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__18: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__16).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__17))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd_add_connect_fail_reason_code fail\0".as_ptr()) as *const u8), ((b"hdd_get_station_info_ex\0".as_ptr()) as *const u8));
    __last_ticks__16 = __ticks__17;
    rate_limited__18 = ((0 as i32)) != 0;
}
rate_limited__18 };
                    break '__lbl_error;
                }
            }
            if big_data_stats_req {
                if (hdd_big_data_pack_resp_nlmsg(skb, link_info)) != 0 {
                    break '__lbl_error;
                }
            }
            if (((0 as u32)) != (hdd_get_txrx_nss(adapter, skb))) {
                { static mut __last_ticks__19: u64 = 0 as u64;
let mut __ticks__20: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__21: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__19).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__20))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd_get txrx nss fail\0".as_ptr()) as *const u8), ((b"hdd_get_station_info_ex\0".as_ptr()) as *const u8));
    __last_ticks__19 = __ticks__20;
    rate_limited__21 = ((0 as i32)) != 0;
}
rate_limited__21 };
                break '__lbl_error;
            }
            if (((0 as u32)) != (hdd_add_uplink_delay(adapter, skb))) {
                { static mut __last_ticks__22: u64 = 0 as u64;
let mut __ticks__23: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__24: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__22).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__23))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd_add_uplink_delay fail\0".as_ptr()) as *const u8), ((b"hdd_get_station_info_ex\0".as_ptr()) as *const u8));
    __last_ticks__22 = __ticks__23;
    rate_limited__24 = ((0 as i32)) != 0;
}
rate_limited__24 };
                break '__lbl_error;
            }
            if ((!(stainfo).is_null()) && ((((0 as i32)) != (hdd_add_peer_stats(skb, stainfo))))) {
                { static mut __last_ticks__25: u64 = 0 as u64;
let mut __ticks__26: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__27: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__25).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__26))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd_add_peer_stats fail\0".as_ptr()) as *const u8), ((b"hdd_get_station_info_ex\0".as_ptr()) as *const u8));
    __last_ticks__25 = __ticks__26;
    rate_limited__27 = ((0 as i32)) != 0;
}
rate_limited__27 };
                break '__lbl_error;
            }
            if (((0 as u32)) != (hdd_add_uplink_jitter(adapter, skb))) {
                { static mut __last_ticks__28: u64 = 0 as u64;
let mut __ticks__29: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__30: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__28).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__29))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd_add_uplink_jitter fail\0".as_ptr()) as *const u8), ((b"hdd_get_station_info_ex\0".as_ptr()) as *const u8));
    __last_ticks__28 = __ticks__29;
    rate_limited__30 = ((0 as i32)) != 0;
}
rate_limited__30 };
                break '__lbl_error;
            }
            ret = cfg80211_vendor_cmd_reply(skb);
            hdd_reset_roam_params((*(hdd_ctx)).psoc, (*(link_info)).vdev_id);
            if !(stainfo).is_null() {
                __qdf_mem_free(((stainfo) as *mut core::ffi::c_void));
            }
            return ret;
        } // label: error
        kfree_skb(skb);
    } // label: free_sta_info
    if !(stainfo).is_null() {
        hdd_free_tx_rx_pkts_per_mcs(stainfo);
        __qdf_mem_free(((stainfo) as *mut core::ffi::c_void));
    }
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 2676
unsafe extern "C" fn __hdd_cfg80211_get_sta_info_cmd(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut dev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut tb: [*mut nlattr; 56] = core::mem::zeroed::<[*mut nlattr; 56]>();
    let mut mac_addr: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut status: i32 = 0 as i32;
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    let mut __ticks__2: u64 = 0 as u64;
    let mut rate_limited__3: bool = false;
    let mut __ticks__5: u64 = 0 as u64;
    let mut rate_limited__6: bool = false;
    let mut __ticks__8: u64 = 0 as u64;
    let mut rate_limited__9: bool = false;
    '__lbl_out: {
        hdd_ctx = ((wiphy_priv(wiphy)) as *mut hdd_context);
        dev = (*(wdev)).netdev;
        adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*(dev)).name)) as *mut u8));
        if ((((hdd_get_conparam()) == ((((5 as i32)) as u32)))) || (((hdd_get_conparam()) == ((((4 as i32)) as u32))))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM / Monitor mode\0".as_ptr()) as *const u8), ((b"__hdd_cfg80211_get_sta_info_cmd\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            status = ((1 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        status = __wlan_hdd_validate_context(hdd_ctx, ((b"__hdd_cfg80211_get_sta_info_cmd\0".as_ptr()) as *const u8));
        if ((status) != ((0 as i32))) {
            break '__lbl_out;
        }
        status = wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (55 as i32), ((data) as *const nlattr), data_len, (((&raw const (hdd_get_sta_policy))) as *const nla_policy));
        if (status) != 0 {
            { static mut __last_ticks__1: u64 = 0 as u64;
let mut __ticks__2: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__3: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__1).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__2))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid ATTR\0".as_ptr()) as *const u8), ((b"__hdd_cfg80211_get_sta_info_cmd\0".as_ptr()) as *const u8));
    __last_ticks__1 = __ticks__2;
    rate_limited__3 = ((0 as i32)) != 0;
}
rate_limited__3 };
            break '__lbl_out;
        }
        match (((*(adapter)).device_mode) as i128) {
            0 | 2 => '__kf_sw_1: {
                status = hdd_get_station_info_ex((*(adapter)).deflink);
                break '__kf_sw_1;
            },
            1 | 3 => '__kf_sw_1: {
                if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))).is_null())) {
                    { static mut __last_ticks__4: u64 = 0 as u64;
let mut __ticks__5: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__6: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__4).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__5))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MAC address is not present\0".as_ptr()) as *const u8), ((b"__hdd_cfg80211_get_sta_info_cmd\0".as_ptr()) as *const u8));
    __last_ticks__4 = __ticks__5;
    rate_limited__6 = ((0 as i32)) != 0;
}
rate_limited__6 };
                    status = ((22 as i32)).wrapping_neg();
                    break '__lbl_out;
                }
                nla_memcpy((((((&raw mut (mac_addr).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))) as *const nlattr), (6 as i32));
                __qdf_trace_noop((((51 as i32)) as u32), ((b"STA %pM\0".as_ptr()) as *const u8), (((&raw mut (mac_addr).bytes)) as *mut u8));
                status = hdd_get_station_remote_ex(hdd_ctx, adapter, mac_addr);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                { static mut __last_ticks__7: u64 = 0 as u64;
let mut __ticks__8: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__9: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__7).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__8))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid device_mode: %d\0".as_ptr()) as *const u8), ((b"__hdd_cfg80211_get_sta_info_cmd\0".as_ptr()) as *const u8), (*(adapter)).device_mode);
    __last_ticks__7 = __ticks__8;
    rate_limited__9 = ((0 as i32)) != 0;
}
rate_limited__9 };
                status = ((22 as i32)).wrapping_neg();
                break '__lbl_out;
            },
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    } // label: out
    return status;
    0 as i32
}

// source line 2741
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_cfg80211_get_sta_info_cmd(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut errno: i32 = 0 as i32;
    '__lbl_end: {
        errno = __osif_vdev_sync_op_start((*(wdev)).netdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"hdd_cfg80211_get_sta_info_cmd\0".as_ptr()) as *const u8));
        if (errno) != 0 {
            return errno;
        }
        errno = wlan_hdd_qmi_get_sync_resume();
        if (errno) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: qmi sync resume failed: %d\0".as_ptr()) as *const u8), ((b"hdd_cfg80211_get_sta_info_cmd\0".as_ptr()) as *const u8), errno);
            break '__lbl_end;
        }
        errno = __hdd_cfg80211_get_sta_info_cmd(wiphy, wdev, data, data_len);
        wlan_hdd_qmi_put_suspend();
    } // label: end
    __osif_vdev_sync_op_stop(vdev_sync, ((b"hdd_cfg80211_get_sta_info_cmd\0".as_ptr()) as *const u8));
    return errno;
    0 as i32
}

