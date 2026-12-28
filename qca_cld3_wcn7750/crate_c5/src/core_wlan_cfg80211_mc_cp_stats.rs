// ===========================================================================
// LAYER 1: Module Core Logic — wlan_cfg80211_mc_cp_stats
// Source: qcom/opensource/wlan/qcacld-3.0/os_if/cp_stats/src/wlan_cfg80211_mc_cp_stats.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 50
unsafe extern "C" fn wlan_free_mib_stats(mut stats: *mut stats_event) {
    __qdf_mem_free((((*(stats)).mib_stats) as *mut core::ffi::c_void));
    (*(stats)).mib_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mib_stats_metrics);
}

// source line 63
unsafe extern "C" fn wlan_cfg80211_infra_cp_stats_twt_dealloc(mut r#priv: *mut core::ffi::c_void) {
    let mut stats: *mut infra_cp_stats_event = ((r#priv) as *mut infra_cp_stats_event);
    __qdf_mem_free((((*(stats)).twt_infra_cp_stats) as *mut core::ffi::c_void));
    (*(stats)).twt_infra_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_infra_cp_stats_event);
}

// source line 77
unsafe extern "C" fn wlan_cfg80211_infra_cp_stats_bmiss_dealloc(mut r#priv: *mut core::ffi::c_void) {
    let mut stats: *mut infra_cp_stats_event = ((r#priv) as *mut infra_cp_stats_event);
    __qdf_mem_free((((*(stats)).bmiss_infra_cp_stats) as *mut core::ffi::c_void));
    (*(stats)).bmiss_infra_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bmiss_infra_cp_stats_event);
}

// source line 97
#[inline(always)]
unsafe extern "C" fn wlan_cfg80211_mc_infra_cp_stats_dealloc(mut r#priv: *mut core::ffi::c_void) {
    let mut stats: *mut infra_cp_stats_event = ((r#priv) as *mut infra_cp_stats_event);
    if (!(!(stats).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: infar_cp_stats is NULL\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_mc_infra_cp_stats_dealloc\0".as_ptr()) as *const u8));
        return;
    }
    wlan_cfg80211_infra_cp_stats_twt_dealloc(r#priv);
    wlan_cfg80211_infra_cp_stats_bmiss_dealloc(r#priv);
}

// source line 117
unsafe extern "C" fn wlan_cfg80211_mc_cp_stats_free_peer_stats_info_ext(mut ev: *mut stats_event) {
    let mut peer_stats_info: *mut peer_stats_info_ext_event = (*(ev)).peer_stats_info_ext;
    let mut i: u16 = 0 as u16;
    if (!(!((*(ev)).peer_stats_info_ext).is_null())) {
        (*(ev)).num_peer_stats_info_ext = (0 as u32);
        return;
    }
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(ev)).num_peer_stats_info_ext))) { break '__kf_loop_1; }
            __qdf_mem_free((((*(peer_stats_info)).tx_pkt_per_mcs) as *mut core::ffi::c_void));
            (*(peer_stats_info)).tx_pkt_per_mcs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
            __qdf_mem_free((((*(peer_stats_info)).rx_pkt_per_mcs) as *mut core::ffi::c_void));
            (*(peer_stats_info)).tx_pkt_per_mcs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
            { let __old = peer_stats_info; let __nv = (__old).wrapping_offset(1); peer_stats_info = __nv; __old };
        }
    }
    __qdf_mem_free((((*(ev)).peer_stats_info_ext) as *mut core::ffi::c_void));
    (*(ev)).peer_stats_info_ext = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_stats_info_ext_event);
    (*(ev)).num_peer_stats_info_ext = (0 as u32);
}

// source line 148
unsafe extern "C" fn wlan_cfg80211_mc_cp_stats_dealloc(mut r#priv: *mut core::ffi::c_void) {
    let mut stats: *mut stats_event = ((r#priv) as *mut stats_event);
    if (!(!(stats).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: stats is NULL\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_mc_cp_stats_dealloc\0".as_ptr()) as *const u8));
        return;
    }
    __qdf_mem_free((((*(stats)).pdev_stats) as *mut core::ffi::c_void));
    __qdf_mem_free((((*(stats)).pdev_extd_stats) as *mut core::ffi::c_void));
    __qdf_mem_free((((*(stats)).peer_stats) as *mut core::ffi::c_void));
    __qdf_mem_free((((*(stats)).cca_stats) as *mut core::ffi::c_void));
    __qdf_mem_free((((*(stats)).vdev_summary_stats) as *mut core::ffi::c_void));
    __qdf_mem_free((((*(stats)).vdev_chain_rssi) as *mut core::ffi::c_void));
    __qdf_mem_free((((*(stats)).peer_adv_stats) as *mut core::ffi::c_void));
    wlan_cfg80211_mc_cp_stats_free_peer_stats_info_ext(stats);
    wlan_free_mib_stats(stats);
    __qdf_mem_free((((*(stats)).vdev_extd_stats) as *mut core::ffi::c_void));
    __qdf_mem_free((((*(stats)).bcn_stats) as *mut core::ffi::c_void));
}

// source line 184
unsafe extern "C" fn wlan_cfg80211_mc_cp_stats_send_wake_lock_stats(mut wiphy: *mut wiphy, mut stats: *mut wake_lock_stats) -> i32 {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut nl_buf_len: u32 = 0 as u32;
    let mut icmpv6_cnt: u32 = 0 as u32;
    let mut ipv6_rx_multicast_addr_cnt: u32 = 0 as u32;
    let mut total_rx_data_wake: u32 = 0 as u32;
    let mut rx_multicast_cnt: u32 = 0 as u32;
    '__lbl_nla_put_failure: {
        nl_buf_len = (((((16 as u64)) as i32)) as u32);
        { let __old = nl_buf_len; let __nv = __old.wrapping_add((((460 as u64)) as u32)); nl_buf_len = __nv; __nv };
        skb = cfg80211_vendor_cmd_alloc_reply_skb(wiphy, ((nl_buf_len) as i32));
        if (!(!(skb).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_cfg80211_vendor_cmd_alloc_reply_skb failed\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_mc_cp_stats_send_wake_lock_stats\0".as_ptr()) as *const u8));
            return ((12 as i32)).wrapping_neg();
        }
        __qdf_trace_noop((((72 as i32)) as u32), ((b"wow_ucast_wake_up_count %d\0".as_ptr()) as *const u8), (*(stats)).ucast_wake_up_count);
        __qdf_trace_noop((((72 as i32)) as u32), ((b"wow_bcast_wake_up_count %d\0".as_ptr()) as *const u8), (*(stats)).bcast_wake_up_count);
        __qdf_trace_noop((((72 as i32)) as u32), ((b"wow_ipv4_mcast_wake_up_count %d\0".as_ptr()) as *const u8), (*(stats)).ipv4_mcast_wake_up_count);
        __qdf_trace_noop((((72 as i32)) as u32), ((b"wow_ipv6_mcast_wake_up_count %d\0".as_ptr()) as *const u8), (*(stats)).ipv6_mcast_wake_up_count);
        __qdf_trace_noop((((72 as i32)) as u32), ((b"wow_ipv6_mcast_ra_stats %d\0".as_ptr()) as *const u8), (*(stats)).ipv6_mcast_ra_stats);
        __qdf_trace_noop((((72 as i32)) as u32), ((b"wow_ipv6_mcast_ns_stats %d\0".as_ptr()) as *const u8), (*(stats)).ipv6_mcast_ns_stats);
        __qdf_trace_noop((((72 as i32)) as u32), ((b"wow_ipv6_mcast_na_stats %d\0".as_ptr()) as *const u8), (*(stats)).ipv6_mcast_na_stats);
        __qdf_trace_noop((((72 as i32)) as u32), ((b"wow_icmpv4_count %d\0".as_ptr()) as *const u8), (*(stats)).icmpv4_count);
        __qdf_trace_noop((((72 as i32)) as u32), ((b"wow_icmpv6_count %d\0".as_ptr()) as *const u8), (*(stats)).icmpv6_count);
        __qdf_trace_noop((((72 as i32)) as u32), ((b"wow_rssi_breach_wake_up_count %d\0".as_ptr()) as *const u8), (*(stats)).rssi_breach_wake_up_count);
        __qdf_trace_noop((((72 as i32)) as u32), ((b"wow_low_rssi_wake_up_count %d\0".as_ptr()) as *const u8), (*(stats)).low_rssi_wake_up_count);
        __qdf_trace_noop((((72 as i32)) as u32), ((b"wow_gscan_wake_up_count %d\0".as_ptr()) as *const u8), (*(stats)).gscan_wake_up_count);
        __qdf_trace_noop((((72 as i32)) as u32), ((b"wow_pno_complete_wake_up_count %d\0".as_ptr()) as *const u8), (*(stats)).pno_complete_wake_up_count);
        __qdf_trace_noop((((72 as i32)) as u32), ((b"wow_pno_match_wake_up_count %d\0".as_ptr()) as *const u8), (*(stats)).pno_match_wake_up_count);
        ipv6_rx_multicast_addr_cnt = (*(stats)).ipv6_mcast_wake_up_count;
        icmpv6_cnt = (*(stats)).icmpv6_count;
        rx_multicast_cnt = (((*(stats)).ipv4_mcast_wake_up_count).wrapping_add(ipv6_rx_multicast_addr_cnt));
        total_rx_data_wake = (((((*(stats)).ucast_wake_up_count).wrapping_add((*(stats)).bcast_wake_up_count))).wrapping_add(rx_multicast_cnt));
        if (((((((((((((((((((((((((((((((((((((((((((nla_put_u32(skb, (1 as i32), (0 as u32))) != 0) || ((nla_put_u32(skb, (2 as i32), (0 as u32))) != 0))) || ((nla_put_u32(skb, (3 as i32), (0 as u32))) != 0))) || ((nla_put_u32(skb, (4 as i32), (0 as u32))) != 0))) || ((nla_put_u32(skb, (5 as i32), (0 as u32))) != 0))) || ((nla_put_u32(skb, (6 as i32), (0 as u32))) != 0))) || ((nla_put_u32(skb, (7 as i32), total_rx_data_wake)) != 0))) || ((nla_put_u32(skb, (8 as i32), (*(stats)).ucast_wake_up_count)) != 0))) || ((nla_put_u32(skb, (9 as i32), rx_multicast_cnt)) != 0))) || ((nla_put_u32(skb, (10 as i32), (*(stats)).bcast_wake_up_count)) != 0))) || ((nla_put_u32(skb, (11 as i32), (*(stats)).icmpv4_count)) != 0))) || ((nla_put_u32(skb, (12 as i32), icmpv6_cnt)) != 0))) || ((nla_put_u32(skb, (13 as i32), (*(stats)).ipv6_mcast_ra_stats)) != 0))) || ((nla_put_u32(skb, (14 as i32), (*(stats)).ipv6_mcast_na_stats)) != 0))) || ((nla_put_u32(skb, (15 as i32), (*(stats)).ipv6_mcast_ns_stats)) != 0))) || ((nla_put_u32(skb, (16 as i32), (*(stats)).ipv4_mcast_wake_up_count)) != 0))) || ((nla_put_u32(skb, (17 as i32), ipv6_rx_multicast_addr_cnt)) != 0))) || ((nla_put_u32(skb, (19 as i32), (*(stats)).rssi_breach_wake_up_count)) != 0))) || ((nla_put_u32(skb, (20 as i32), (*(stats)).low_rssi_wake_up_count)) != 0))) || ((nla_put_u32(skb, (21 as i32), (*(stats)).gscan_wake_up_count)) != 0))) || ((nla_put_u32(skb, (22 as i32), (*(stats)).pno_complete_wake_up_count)) != 0))) || ((nla_put_u32(skb, (23 as i32), (*(stats)).pno_match_wake_up_count)) != 0)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla put fail\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_mc_cp_stats_send_wake_lock_stats\0".as_ptr()) as *const u8));
            break '__lbl_nla_put_failure;
        }
        cfg80211_vendor_cmd_reply(skb);
        return (0 as i32);
    } // label: nla_put_failure
    kfree_skb(skb);
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 322
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_mc_cp_stats_get_wakelock_stats(mut psoc: *mut wlan_objmgr_psoc, mut wiphy: *mut wiphy) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut stats: wake_lock_stats = { let mut __init: wake_lock_stats = core::mem::zeroed();
__init.ucast_wake_up_count = (0 as u32);
__init };
    status = ucfg_mc_cp_stats_get_psoc_wake_lock_stats(psoc, (((&raw mut (stats))) as *mut wake_lock_stats));
    if (((0 as u32)) != (status)) {
        return qdf_status_to_os_return(status);
    }
    return wlan_cfg80211_mc_cp_stats_send_wake_lock_stats(wiphy, (((&raw mut (stats))) as *mut wake_lock_stats));
}

// source line 347
unsafe extern "C" fn get_tx_power_cb(mut tx_power: i32, mut cookie: *mut core::ffi::c_void) {
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut r#priv: *mut tx_power_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tx_power_priv);
    request = osif_request_get(cookie);
    if (!(!(request).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Obsolete request\0".as_ptr()) as *const u8), ((b"get_tx_power_cb\0".as_ptr()) as *const u8));
        return;
    }
    r#priv = ((osif_request_priv(request)) as *mut tx_power_priv);
    (*(r#priv)).dbm = tx_power;
    osif_request_complete(request);
    osif_request_put(request);
}

// source line 364
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_mc_cp_stats_get_tx_power(mut vdev: *mut wlan_objmgr_vdev, mut dbm: *mut i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut cookie: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut status: u32 = 0 as u32;
    let mut info: request_info = core::mem::zeroed::<request_info>();
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut r#priv: *mut tx_power_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tx_power_priv);
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    static params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (((4u64)) as u32);
__init.timeout_ms = (((800 as i32)) as u32);
__init } };
    '__lbl_peer_is_null: {
        '__lbl_fetch_tx_power: {
            ret = (0 as i32);
            info = { let mut __init: request_info = core::mem::zeroed();
__init.cookie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
            r#priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tx_power_priv);
            request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
            request = osif_request_alloc((((&raw const (params))) as *const osif_request_params));
            if (!(!(request).is_null())) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Request allocation failure, return cached value\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_mc_cp_stats_get_tx_power\0".as_ptr()) as *const u8));
                break '__lbl_fetch_tx_power;
            }
            cookie = osif_request_cookie(request);
            (info).cookie = cookie;
            ((info).u).get_tx_power_cb = Some(get_tx_power_cb);
            (info).vdev_id = ((wlan_vdev_get_id(vdev)) as u32);
            (info).pdev_id = ((wlan_objmgr_pdev_get_pdev_id(wlan_vdev_get_pdev(vdev))) as u32);
            peer = wlan_objmgr_vdev_try_get_bsspeer(vdev, (((38 as i32)) as u32));
            if (!(!(peer).is_null())) {
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_peer_is_null;
            }
            qdf_mem_copy((((((&raw mut (info).peer_mac_addr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(peer)).macaddr)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            wlan_objmgr_peer_release_ref(peer, (((38 as i32)) as u32));
            status = ucfg_mc_cp_stats_send_stats_request(vdev, (0 as u32), (((&raw mut (info))) as *mut request_info));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_mc_cp_stats_request_tx_power status: %d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_mc_cp_stats_get_tx_power\0".as_ptr()) as *const u8), status);
                ret = qdf_status_to_os_return(status);
            } else {
                ret = osif_request_wait_for_response(request);
                if (ret) != 0 {
                    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wait failed or timed out ret: %d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_mc_cp_stats_get_tx_power\0".as_ptr()) as *const u8), ret);
                } else {
                    r#priv = ((osif_request_priv(request)) as *mut tx_power_priv);
                }
            }
        } // label: fetch_tx_power
        if !(r#priv).is_null() {
            (*(dbm)) = (*(r#priv)).dbm;
        } else {
            status = ucfg_mc_cp_stats_get_tx_power(vdev, dbm);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ucfg_mc_cp_stats_get_tx_power status: %d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_mc_cp_stats_get_tx_power\0".as_ptr()) as *const u8), status);
                ret = qdf_status_to_os_return(status);
            }
        }
    } // label: peer_is_null
    if !(request).is_null() {
        osif_request_put(request);
    }
    return ret;
    0 as i32
}

// source line 445
unsafe extern "C" fn get_peer_rssi_cb(mut ev: *mut stats_event, mut cookie: *mut core::ffi::c_void) {
    let mut r#priv: *mut stats_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut stats_event);
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut rssi_size: u32 = 0 as u32;
    '__lbl_get_peer_rssi_cb_fail: {
        request = osif_request_get(cookie);
        if (!(!(request).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Obsolete request\0".as_ptr()) as *const u8), ((b"get_peer_rssi_cb\0".as_ptr()) as *const u8));
            return;
        }
        if (!(!((*(ev)).peer_stats).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: no peer stats\0".as_ptr()) as *const u8), ((b"get_peer_rssi_cb\0".as_ptr()) as *const u8));
            break '__lbl_get_peer_rssi_cb_fail;
        }
        r#priv = ((osif_request_priv(request)) as *mut stats_event);
        rssi_size = (((((88u64)).wrapping_mul((((*(ev)).num_peer_stats) as u64)))) as u32);
        if ((rssi_size) == ((0 as u32))) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid rssi stats\0".as_ptr()) as *const u8), ((b"get_peer_rssi_cb\0".as_ptr()) as *const u8));
            break '__lbl_get_peer_rssi_cb_fail;
        }
        (*(r#priv)).peer_stats = ((__qdf_mem_malloc(((rssi_size) as u64), ((b"get_peer_rssi_cb\0".as_ptr()) as *const u8), (((469 as i32)) as u32))) as *mut peer_mc_cp_stats);
        if (!(!((*(r#priv)).peer_stats).is_null())) {
            break '__lbl_get_peer_rssi_cb_fail;
        }
        (*(r#priv)).num_peer_stats = (*(ev)).num_peer_stats;
        qdf_mem_copy((((*(r#priv)).peer_stats) as *mut core::ffi::c_void), (((*(ev)).peer_stats) as *const core::ffi::c_void), rssi_size);
    } // label: get_peer_rssi_cb_fail
    osif_request_complete(request);
    osif_request_put(request);
}

// source line 482
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_mc_cp_stats_get_peer_rssi(mut vdev: *mut wlan_objmgr_vdev, mut mac_addr: *mut u8, mut errno: *mut i32) -> *mut stats_event {
    let mut cookie: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut status: u32 = 0 as u32;
    let mut r#priv: *mut stats_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut stats_event);
    let mut out: *mut stats_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut stats_event);
    let mut info: request_info = core::mem::zeroed::<request_info>();
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    static params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (((216u64)) as u32);
__init.timeout_ms = (((800 as i32)) as u32);
__init.dealloc = Some(wlan_cfg80211_mc_cp_stats_dealloc);
__init } };
    '__lbl_get_peer_rssi_fail: {
        info = { let mut __init: request_info = core::mem::zeroed();
__init.cookie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
        request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
        out = ((__qdf_mem_malloc((216u64), ((b"wlan_cfg80211_mc_cp_stats_get_peer_rssi\0".as_ptr()) as *const u8), (((497 as i32)) as u32))) as *mut stats_event);
        if (!(!(out).is_null())) {
            (*(errno)) = ((12 as i32)).wrapping_neg();
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut stats_event);
        }
        request = osif_request_alloc((((&raw const (params))) as *const osif_request_params));
        if (!(!(request).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Request allocation failure, return cached value\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_mc_cp_stats_get_peer_rssi\0".as_ptr()) as *const u8));
            (*(errno)) = ((12 as i32)).wrapping_neg();
            __qdf_mem_free(((out) as *mut core::ffi::c_void));
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut stats_event);
        }
        cookie = osif_request_cookie(request);
        r#priv = ((osif_request_priv(request)) as *mut stats_event);
        (info).cookie = cookie;
        ((info).u).get_peer_rssi_cb = Some(get_peer_rssi_cb);
        (info).vdev_id = ((wlan_vdev_get_id(vdev)) as u32);
        (info).pdev_id = ((wlan_objmgr_pdev_get_pdev_id(wlan_vdev_get_pdev(vdev))) as u32);
        qdf_mem_copy((((((&raw mut (info).peer_mac_addr)) as *mut u8)) as *mut core::ffi::c_void), ((mac_addr) as *const core::ffi::c_void), (((6 as i32)) as u32));
        status = ucfg_mc_cp_stats_send_stats_request(vdev, (((2 as i32)) as u32), (((&raw mut (info))) as *mut request_info));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: stats req failed: %d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_mc_cp_stats_get_peer_rssi\0".as_ptr()) as *const u8), status);
            (*(errno)) = qdf_status_to_os_return(status);
            break '__lbl_get_peer_rssi_fail;
        }
        (*(errno)) = osif_request_wait_for_response(request);
        if ((*(errno))) != 0 {
            __qdf_trace_noop((((72 as i32)) as u32), ((b"wait failed or timed out ret: %d\0".as_ptr()) as *const u8), (*(errno)));
            break '__lbl_get_peer_rssi_fail;
        }
        if (((!(!((*(r#priv)).peer_stats).is_null()))) || ((((*(r#priv)).num_peer_stats) == ((0 as u32))))) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid peer stats, count %d, data %pK\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_mc_cp_stats_get_peer_rssi\0".as_ptr()) as *const u8), (*(r#priv)).num_peer_stats, (*(r#priv)).peer_stats);
            (*(errno)) = ((22 as i32)).wrapping_neg();
            break '__lbl_get_peer_rssi_fail;
        }
        (*(out)).num_peer_stats = (*(r#priv)).num_peer_stats;
        (*(out)).peer_stats = (*(r#priv)).peer_stats;
        (*(r#priv)).peer_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_mc_cp_stats);
        osif_request_put(request);
        return out;
    } // label: get_peer_rssi_fail
    osif_request_put(request);
    wlan_cfg80211_mc_cp_stats_free_stats_event(out);
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut stats_event);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut stats_event)
}

// source line 553
unsafe extern "C" fn get_big_data_stats_cb(mut ev: *mut big_data_stats_event, mut cookie: *mut core::ffi::c_void) {
    let mut r#priv: *mut big_data_stats_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut big_data_stats_event);
    let mut request: *mut osif_request = osif_request_get(cookie);
    if (!(!(request).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Obsolete request\0".as_ptr()) as *const u8), ((b"get_big_data_stats_cb\0".as_ptr()) as *const u8));
        return;
    }
    r#priv = ((osif_request_priv(request)) as *mut big_data_stats_event);
    (*(r#priv)).tsf_out_of_sync = (*(ev)).tsf_out_of_sync;
    (*(r#priv)).vdev_id = (*(ev)).vdev_id;
    (*(r#priv)).ani_level = (*(ev)).ani_level;
    (*(r#priv)).last_data_tx_pwr = (*(ev)).last_data_tx_pwr;
    (*(r#priv)).target_power_dsss = (*(ev)).target_power_dsss;
    (*(r#priv)).target_power_ofdm = (*(ev)).target_power_ofdm;
    (*(r#priv)).last_tx_data_rix = (*(ev)).last_tx_data_rix;
    (*(r#priv)).last_tx_data_rate_kbps = (*(ev)).last_tx_data_rate_kbps;
    osif_request_complete(request);
    osif_request_put(request);
}

// source line 587
unsafe extern "C" fn get_station_stats_cb(mut ev: *mut stats_event, mut cookie: *mut core::ffi::c_void) {
    let mut r#priv: *mut stats_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut stats_event);
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut summary_size: u32 = 0 as u32;
    let mut rssi_size: u32 = 0 as u32;
    let mut peer_adv_size: u32 = 0 as u32;
    let mut pdev_size: u32 = 0 as u32;
    let mut vdev_extd_size: u32 = 0 as u32;
    let mut recv_bcn_size: u32 = 0 as u32;
    '__lbl_station_stats_cb_fail: {
        peer_adv_size = (0 as u32);
        request = osif_request_get(cookie);
        if (!(!(request).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Obsolete request\0".as_ptr()) as *const u8), ((b"get_station_stats_cb\0".as_ptr()) as *const u8));
            return;
        }
        r#priv = ((osif_request_priv(request)) as *mut stats_event);
        if (((!(!((*(ev)).vdev_summary_stats).is_null()))) || ((!(!((*(ev)).vdev_chain_rssi).is_null())))) {
            __qdf_trace_noop((((72 as i32)) as u32), ((b"Invalid stats\0".as_ptr()) as *const u8));
            break '__lbl_station_stats_cb_fail;
        }
        summary_size = (((((104u64)).wrapping_mul((((*(ev)).num_summary_stats) as u64)))) as u32);
        rssi_size = (((((3u64)).wrapping_mul((((*(ev)).num_chain_rssi_stats) as u64)))) as u32);
        if ((!((*(ev)).peer_adv_stats).is_null()) && (((*(ev)).num_peer_adv_stats) != 0)) {
            peer_adv_size = (((((24u64)).wrapping_mul((((*(ev)).num_peer_adv_stats) as u64)))) as u32);
        }
        if ((((summary_size) == ((0 as u32)))) || (((rssi_size) == ((0 as u32))))) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid stats, summary %d rssi %d\0".as_ptr()) as *const u8), ((b"get_station_stats_cb\0".as_ptr()) as *const u8), summary_size, rssi_size);
            break '__lbl_station_stats_cb_fail;
        }
        if ((((!((*(r#priv)).vdev_summary_stats).is_null()) || (!((*(r#priv)).vdev_chain_rssi).is_null()))) || (!((*(r#priv)).peer_adv_stats).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid context cookie %pK request %pK\0".as_ptr()) as *const u8), ((b"get_station_stats_cb\0".as_ptr()) as *const u8), cookie, request);
            break '__lbl_station_stats_cb_fail;
        }
        (*(r#priv)).vdev_summary_stats = ((__qdf_mem_malloc(((summary_size) as u64), ((b"get_station_stats_cb\0".as_ptr()) as *const u8), (((625 as i32)) as u32))) as *mut summary_stats_event);
        if (!(!((*(r#priv)).vdev_summary_stats).is_null())) {
            break '__lbl_station_stats_cb_fail;
        }
        (*(r#priv)).vdev_chain_rssi = ((__qdf_mem_malloc(((rssi_size) as u64), ((b"get_station_stats_cb\0".as_ptr()) as *const u8), (((629 as i32)) as u32))) as *mut chain_rssi_event);
        if (!(!((*(r#priv)).vdev_chain_rssi).is_null())) {
            break '__lbl_station_stats_cb_fail;
        }
        if (peer_adv_size) != 0 {
            (*(r#priv)).peer_adv_stats = ((__qdf_mem_malloc(((peer_adv_size) as u64), ((b"get_station_stats_cb\0".as_ptr()) as *const u8), (((634 as i32)) as u32))) as *mut peer_adv_mc_cp_stats);
            if (!(!((*(r#priv)).peer_adv_stats).is_null())) {
                break '__lbl_station_stats_cb_fail;
            }
            qdf_mem_copy((((*(r#priv)).peer_adv_stats) as *mut core::ffi::c_void), (((*(ev)).peer_adv_stats) as *const core::ffi::c_void), peer_adv_size);
        }
        if ((((*(ev)).num_pdev_stats) != 0) && (!((*(ev)).pdev_stats).is_null())) {
            pdev_size = (((((12672u64)).wrapping_mul((((*(ev)).num_pdev_stats) as u64)))) as u32);
            (*(r#priv)).pdev_stats = ((__qdf_mem_malloc(((pdev_size) as u64), ((b"get_station_stats_cb\0".as_ptr()) as *const u8), (((644 as i32)) as u32))) as *mut pdev_mc_cp_stats);
            if (!(!((*(r#priv)).pdev_stats).is_null())) {
                break '__lbl_station_stats_cb_fail;
            }
            qdf_mem_copy((((*(r#priv)).pdev_stats) as *mut core::ffi::c_void), (((*(ev)).pdev_stats) as *const core::ffi::c_void), pdev_size);
        }
        if ((((*(ev)).num_vdev_extd_stats) != 0) && (!((*(ev)).vdev_extd_stats).is_null())) {
            vdev_extd_size = (((((8u64)).wrapping_mul((((*(ev)).num_vdev_extd_stats) as u64)))) as u32);
            (*(r#priv)).vdev_extd_stats = ((__qdf_mem_malloc(((vdev_extd_size) as u64), ((b"get_station_stats_cb\0".as_ptr()) as *const u8), (((654 as i32)) as u32))) as *mut vdev_summary_extd_stats);
            if (!(!((*(r#priv)).vdev_extd_stats).is_null())) {
                break '__lbl_station_stats_cb_fail;
            }
            qdf_mem_copy((((*(r#priv)).vdev_extd_stats) as *mut core::ffi::c_void), (((*(ev)).vdev_extd_stats) as *const core::ffi::c_void), vdev_extd_size);
        }
        if ((((*(ev)).num_recv_bcn_stats) != 0) && (!((*(ev)).bcn_stats).is_null())) {
            recv_bcn_size = (((((84u64)).wrapping_mul((((*(ev)).num_recv_bcn_stats) as u64)))) as u32);
            (*(r#priv)).bcn_stats = ((__qdf_mem_malloc(((recv_bcn_size) as u64), ((b"get_station_stats_cb\0".as_ptr()) as *const u8), (((664 as i32)) as u32))) as *mut recv_bcn_stats);
            if (!(!((*(r#priv)).bcn_stats).is_null())) {
                break '__lbl_station_stats_cb_fail;
            }
            (*(r#priv)).num_recv_bcn_stats = (*(ev)).num_recv_bcn_stats;
            qdf_mem_copy((((*(r#priv)).bcn_stats) as *mut core::ffi::c_void), (((*(ev)).bcn_stats) as *const core::ffi::c_void), recv_bcn_size);
        }
        (*(r#priv)).num_summary_stats = (*(ev)).num_summary_stats;
        (*(r#priv)).num_chain_rssi_stats = (*(ev)).num_chain_rssi_stats;
        (*(r#priv)).tx_rate = (*(ev)).tx_rate;
        (*(r#priv)).rx_rate = (*(ev)).rx_rate;
        (*(r#priv)).tx_rate_flags = (*(ev)).tx_rate_flags;
        (*(r#priv)).num_peer_adv_stats = (*(ev)).num_peer_adv_stats;
        qdf_mem_copy((((*(r#priv)).vdev_chain_rssi) as *mut core::ffi::c_void), (((*(ev)).vdev_chain_rssi) as *const core::ffi::c_void), rssi_size);
        qdf_mem_copy((((*(r#priv)).vdev_summary_stats) as *mut core::ffi::c_void), (((*(ev)).vdev_summary_stats) as *const core::ffi::c_void), summary_size);
        (*(r#priv)).bcn_protect_stats = (*(ev)).bcn_protect_stats;
    } // label: station_stats_cb_fail
    osif_request_complete(request);
    osif_request_put(request);
}

// source line 691
unsafe extern "C" fn get_twt_infra_cp_stats(mut ev: *mut infra_cp_stats_event, mut r#priv: *mut infra_cp_stats_event) {
    (*(r#priv)).num_twt_infra_cp_stats = (*(ev)).num_twt_infra_cp_stats;
    (*((*(r#priv)).twt_infra_cp_stats)).dialog_id = (*((*(ev)).twt_infra_cp_stats)).dialog_id;
    (*((*(r#priv)).twt_infra_cp_stats)).status = (*((*(ev)).twt_infra_cp_stats)).status;
    (*((*(r#priv)).twt_infra_cp_stats)).num_sp_cycles = (*((*(ev)).twt_infra_cp_stats)).num_sp_cycles;
    (*((*(r#priv)).twt_infra_cp_stats)).avg_sp_dur_us = (*((*(ev)).twt_infra_cp_stats)).avg_sp_dur_us;
    (*((*(r#priv)).twt_infra_cp_stats)).min_sp_dur_us = (*((*(ev)).twt_infra_cp_stats)).min_sp_dur_us;
    (*((*(r#priv)).twt_infra_cp_stats)).max_sp_dur_us = (*((*(ev)).twt_infra_cp_stats)).max_sp_dur_us;
    (*((*(r#priv)).twt_infra_cp_stats)).tx_mpdu_per_sp = (*((*(ev)).twt_infra_cp_stats)).tx_mpdu_per_sp;
    (*((*(r#priv)).twt_infra_cp_stats)).rx_mpdu_per_sp = (*((*(ev)).twt_infra_cp_stats)).rx_mpdu_per_sp;
    (*((*(r#priv)).twt_infra_cp_stats)).tx_bytes_per_sp = (*((*(ev)).twt_infra_cp_stats)).tx_bytes_per_sp;
    (*((*(r#priv)).twt_infra_cp_stats)).rx_bytes_per_sp = (*((*(ev)).twt_infra_cp_stats)).rx_bytes_per_sp;
    (*((*(r#priv)).twt_infra_cp_stats)).avg_eosp_sp_dur_us = (*((*(ev)).twt_infra_cp_stats)).avg_eosp_sp_dur_us;
    (*((*(r#priv)).twt_infra_cp_stats)).eosp_sp_count = (*((*(ev)).twt_infra_cp_stats)).eosp_sp_count;
}

// source line 721
unsafe extern "C" fn wlan_cfg80211_mc_infra_cp_free_twt_stats(mut stats: *mut infra_cp_stats_event) {
    __qdf_mem_free((((*(stats)).twt_infra_cp_stats) as *mut core::ffi::c_void));
}

// source line 739
unsafe extern "C" fn wlan_cfg80211_mc_infra_cp_free_bmiss_stats(mut stats: *mut infra_cp_stats_event) {
    if !((*(stats)).bmiss_infra_cp_stats).is_null() {
        __qdf_mem_free((((*(stats)).bmiss_infra_cp_stats) as *mut core::ffi::c_void));
        (*(stats)).bmiss_infra_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bmiss_infra_cp_stats_event);
    }
}

// source line 753
#[inline(always)]
unsafe extern "C" fn wlan_cfg80211_mc_infra_cp_stats_free_stats_event(mut stats: *mut infra_cp_stats_event) {
    if (!(!(stats).is_null())) {
        return;
    }
    wlan_cfg80211_mc_infra_cp_free_twt_stats(stats);
    wlan_cfg80211_mc_infra_cp_free_bmiss_stats(stats);
    __qdf_mem_free(((stats) as *mut core::ffi::c_void));
}

// source line 771
#[inline(always)]
unsafe extern "C" fn infra_cp_stats_response_cb(mut ev: *mut infra_cp_stats_event, mut cookie: *mut core::ffi::c_void) {
    let mut r#priv: *mut infra_cp_stats_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut infra_cp_stats_event);
    let mut request: *mut osif_request = osif_request_get(cookie);
    if (!(!(request).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Obsolete request\0".as_ptr()) as *const u8), ((b"infra_cp_stats_response_cb\0".as_ptr()) as *const u8));
        return;
    }
    r#priv = ((osif_request_priv(request)) as *mut infra_cp_stats_event);
    (*(r#priv)).action = (*(ev)).action;
    (*(r#priv)).request_id = (*(ev)).request_id;
    (*(r#priv)).status = (*(ev)).status;
    get_twt_infra_cp_stats(ev, r#priv);
    osif_request_complete(request);
    osif_request_put(request);
}

// source line 799
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_mc_twt_get_infra_cp_stats(mut vdev: *mut wlan_objmgr_vdev, mut dialog_id: u32, mut twt_peer_mac: *mut u8, mut errno: *mut i32) -> *mut infra_cp_stats_event {
    let mut cookie: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut status: u32 = 0 as u32;
    let mut r#priv: *mut infra_cp_stats_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut infra_cp_stats_event);
    let mut out: *mut infra_cp_stats_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut infra_cp_stats_event);
    let mut twt_event: *mut twt_infra_cp_stats_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut twt_infra_cp_stats_event);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut info: infra_cp_stats_cmd_info = core::mem::zeroed::<infra_cp_stats_cmd_info>();
    let mut resp_cb: Option<unsafe extern "C" fn(*mut infra_cp_stats_event, *mut core::ffi::c_void)> = (Option::<unsafe extern "C" fn(*mut infra_cp_stats_event, *mut core::ffi::c_void)>::None);
    let mut context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    static params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (((40u64)) as u32);
__init.timeout_ms = (((1600 as i32)) as u32);
__init.dealloc = Some(wlan_cfg80211_mc_infra_cp_stats_dealloc);
__init } };
    '__lbl_free_stats_event: {
        '__lbl_get_twt_stats_fail: {
            info = { let mut __init: infra_cp_stats_cmd_info = core::mem::zeroed();
__init.stats_id = (0 as u32);
__init };
            resp_cb = (Option::<unsafe extern "C" fn(*mut infra_cp_stats_event, *mut core::ffi::c_void)>::None);
            context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            __qdf_trace_noop((((72 as i32)) as u32), ((b"Enter\0".as_ptr()) as *const u8));
            status = wlan_cp_stats_infra_cp_get_context(wlan_vdev_get_psoc(vdev), (((&raw mut (resp_cb))) as *mut Option<unsafe extern "C" fn(*mut infra_cp_stats_event, *mut core::ffi::c_void)>), (((&raw mut (context))) as *mut *mut core::ffi::c_void));
            if (((0 as u32)) != (status)) {
                (*(errno)) = ((14 as i32)).wrapping_neg();
                return (core::ptr::null_mut::<core::ffi::c_void>() as *mut infra_cp_stats_event);
            }
            if (resp_cb).is_some() {
                __qdf_trace_noop((((72 as i32)) as u32), ((b"another request already in progress\0".as_ptr()) as *const u8));
                (*(errno)) = ((16 as i32)).wrapping_neg();
                return (core::ptr::null_mut::<core::ffi::c_void>() as *mut infra_cp_stats_event);
            }
            out = ((__qdf_mem_malloc((40u64), ((b"wlan_cfg80211_mc_twt_get_infra_cp_stats\0".as_ptr()) as *const u8), (((831 as i32)) as u32))) as *mut infra_cp_stats_event);
            if (!(!(out).is_null())) {
                (*(errno)) = ((12 as i32)).wrapping_neg();
                return (core::ptr::null_mut::<core::ffi::c_void>() as *mut infra_cp_stats_event);
            }
            (*(out)).twt_infra_cp_stats = ((__qdf_mem_malloc((56u64), ((b"wlan_cfg80211_mc_twt_get_infra_cp_stats\0".as_ptr()) as *const u8), (((837 as i32)) as u32))) as *mut twt_infra_cp_stats_event);
            if (!(!((*(out)).twt_infra_cp_stats).is_null())) {
                __qdf_mem_free(((out) as *mut core::ffi::c_void));
                (*(errno)) = ((12 as i32)).wrapping_neg();
                return (core::ptr::null_mut::<core::ffi::c_void>() as *mut infra_cp_stats_event);
            }
            request = osif_request_alloc((((&raw const (params))) as *const osif_request_params));
            if (!(!(request).is_null())) {
                (*(errno)) = ((12 as i32)).wrapping_neg();
                wlan_cfg80211_mc_infra_cp_stats_free_stats_event(out);
                return (core::ptr::null_mut::<core::ffi::c_void>() as *mut infra_cp_stats_event);
            }
            cookie = osif_request_cookie(request);
            r#priv = ((osif_request_priv(request)) as *mut infra_cp_stats_event);
            (*(r#priv)).twt_infra_cp_stats = ((__qdf_mem_malloc((56u64), ((b"wlan_cfg80211_mc_twt_get_infra_cp_stats\0".as_ptr()) as *const u8), (((855 as i32)) as u32))) as *mut twt_infra_cp_stats_event);
            if (!(!((*(r#priv)).twt_infra_cp_stats).is_null())) {
                (*(errno)) = ((12 as i32)).wrapping_neg();
                break '__lbl_free_stats_event;
            }
            twt_event = (*(r#priv)).twt_infra_cp_stats;
            (info).request_cookie = cookie;
            (info).stats_id = (((3 as i32)) as u32);
            (info).action = (0 as u32);
            (info).infra_cp_stats_resp_cb = Some(infra_cp_stats_response_cb);
            (info).num_pdev_ids = (0 as u32);
            (info).num_vdev_ids = (((1 as i32)) as u32);
            (*((((&raw mut (info).vdev_id)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((wlan_vdev_get_id(vdev)) as u32);
            (info).num_mac_addr_list = (((1 as i32)) as u32);
            qdf_mem_copy((((((((((&raw mut (info).peer_mac_addr)) as *mut [u8; 6])).wrapping_offset(((0 as i32)) as isize))) as *mut [u8; 6])) as *mut core::ffi::c_void), ((twt_peer_mac) as *const core::ffi::c_void), (((6 as i32)) as u32));
            (info).dialog_id = dialog_id;
            (info).num_pdev_ids = (0 as u32);
            peer = wlan_objmgr_vdev_try_get_bsspeer(vdev, (((38 as i32)) as u32));
            if (!(!(peer).is_null())) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer is null\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_mc_twt_get_infra_cp_stats\0".as_ptr()) as *const u8));
                (*(errno)) = ((22 as i32)).wrapping_neg();
                break '__lbl_free_stats_event;
            }
            wlan_objmgr_peer_release_ref(peer, (((38 as i32)) as u32));
            status = ucfg_infra_cp_stats_register_resp_cb(wlan_vdev_get_psoc(vdev), (((&raw mut (info))) as *mut infra_cp_stats_cmd_info));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register resp callback: %d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_mc_twt_get_infra_cp_stats\0".as_ptr()) as *const u8), status);
                (*(errno)) = qdf_status_to_os_return(status);
                break '__lbl_free_stats_event;
            }
            status = ucfg_send_infra_cp_stats_request(vdev, (((&raw mut (info))) as *mut infra_cp_stats_cmd_info));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send twt stats request status: %d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_mc_twt_get_infra_cp_stats\0".as_ptr()) as *const u8), status);
                (*(errno)) = qdf_status_to_os_return(status);
                break '__lbl_get_twt_stats_fail;
            }
            (*(errno)) = osif_request_wait_for_response(request);
            if ((*(errno))) != 0 {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wait failed or timed out ret: %d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_mc_twt_get_infra_cp_stats\0".as_ptr()) as *const u8), (*(errno)));
                break '__lbl_get_twt_stats_fail;
            }
            (*(out)).num_twt_infra_cp_stats = (*(r#priv)).num_twt_infra_cp_stats;
            (*(out)).request_id = (*(r#priv)).request_id;
            (*((*(out)).twt_infra_cp_stats)).dialog_id = (*(twt_event)).dialog_id;
            (*((*(out)).twt_infra_cp_stats)).status = (*(twt_event)).status;
            (*((*(out)).twt_infra_cp_stats)).num_sp_cycles = (*(twt_event)).num_sp_cycles;
            (*((*(out)).twt_infra_cp_stats)).avg_sp_dur_us = (*(twt_event)).avg_sp_dur_us;
            (*((*(out)).twt_infra_cp_stats)).min_sp_dur_us = (*(twt_event)).min_sp_dur_us;
            (*((*(out)).twt_infra_cp_stats)).max_sp_dur_us = (*(twt_event)).max_sp_dur_us;
            (*((*(out)).twt_infra_cp_stats)).tx_mpdu_per_sp = (*(twt_event)).tx_mpdu_per_sp;
            (*((*(out)).twt_infra_cp_stats)).rx_mpdu_per_sp = (*(twt_event)).rx_mpdu_per_sp;
            (*((*(out)).twt_infra_cp_stats)).tx_bytes_per_sp = (*(twt_event)).tx_bytes_per_sp;
            (*((*(out)).twt_infra_cp_stats)).rx_bytes_per_sp = (*(twt_event)).rx_bytes_per_sp;
            (*((*(out)).twt_infra_cp_stats)).avg_eosp_sp_dur_us = (*(twt_event)).avg_eosp_sp_dur_us;
            (*((*(out)).twt_infra_cp_stats)).eosp_sp_count = (*(twt_event)).eosp_sp_count;
            qdf_mem_copy((((((&raw mut (*((*(out)).twt_infra_cp_stats)).peer_macaddr)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), ((twt_peer_mac) as *const core::ffi::c_void), (((6 as i32)) as u32));
            osif_request_put(request);
            status = ucfg_infra_cp_stats_deregister_resp_cb(wlan_vdev_get_psoc(vdev));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to deregister resp callback: %d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_mc_twt_get_infra_cp_stats\0".as_ptr()) as *const u8), status);
            }
            __qdf_trace_noop((((72 as i32)) as u32), ((b"Exit\0".as_ptr()) as *const u8));
            return out;
        } // label: get_twt_stats_fail
        status = ucfg_infra_cp_stats_deregister_resp_cb(wlan_vdev_get_psoc(vdev));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to deregister resp callback: %d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_mc_twt_get_infra_cp_stats\0".as_ptr()) as *const u8), status);
        }
    } // label: free_stats_event
    osif_request_put(request);
    wlan_cfg80211_mc_infra_cp_stats_free_stats_event(out);
    __qdf_trace_noop((((72 as i32)) as u32), ((b"Exit\0".as_ptr()) as *const u8));
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut infra_cp_stats_event);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut infra_cp_stats_event)
}

// source line 955
unsafe extern "C" fn infra_cp_stats_reset_cb(mut ev: *mut infra_cp_stats_event, mut cookie: *mut core::ffi::c_void) {
    let mut r#priv: *mut infra_cp_stats_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut infra_cp_stats_event);
    let mut request: *mut osif_request = osif_request_get(cookie);
    if (!(!(request).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Obsolete request\0".as_ptr()) as *const u8), ((b"infra_cp_stats_reset_cb\0".as_ptr()) as *const u8));
        return;
    }
    r#priv = ((osif_request_priv(request)) as *mut infra_cp_stats_event);
    __qdf_trace_noop((((72 as i32)) as u32), ((b"clear stats action %d req_id %d, status %d num_cp_stats %d\0".as_ptr()) as *const u8), (*(ev)).action, (*(ev)).request_id, (*(ev)).status, (*(ev)).num_twt_infra_cp_stats);
    osif_request_complete(request);
    osif_request_put(request);
}

// source line 987
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_mc_twt_clear_infra_cp_stats(mut vdev: *mut wlan_objmgr_vdev, mut dialog_id: u32, mut twt_peer_mac: *mut u8) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut cookie: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut status: u32 = 0 as u32;
    let mut r#priv: *mut infra_cp_stats_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut infra_cp_stats_event);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut info: infra_cp_stats_cmd_info = core::mem::zeroed::<infra_cp_stats_cmd_info>();
    let mut resp_cb: Option<unsafe extern "C" fn(*mut infra_cp_stats_event, *mut core::ffi::c_void)> = (Option::<unsafe extern "C" fn(*mut infra_cp_stats_event, *mut core::ffi::c_void)>::None);
    let mut context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    static params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (((40u64)) as u32);
__init.timeout_ms = (((1600 as i32)) as u32);
__init.dealloc = Some(wlan_cfg80211_mc_infra_cp_stats_dealloc);
__init } };
    '__lbl_clear_twt_stats_fail: {
        '__lbl_deregister_cb: {
            info = { let mut __init: infra_cp_stats_cmd_info = core::mem::zeroed();
__init.stats_id = (0 as u32);
__init };
            resp_cb = (Option::<unsafe extern "C" fn(*mut infra_cp_stats_event, *mut core::ffi::c_void)>::None);
            context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            __qdf_trace_noop((((72 as i32)) as u32), ((b"Enter\0".as_ptr()) as *const u8));
            psoc = wlan_vdev_get_psoc(vdev);
            if (!(!(psoc).is_null())) {
                return ((22 as i32)).wrapping_neg();
            }
            status = wlan_cp_stats_infra_cp_get_context(psoc, (((&raw mut (resp_cb))) as *mut Option<unsafe extern "C" fn(*mut infra_cp_stats_event, *mut core::ffi::c_void)>), (((&raw mut (context))) as *mut *mut core::ffi::c_void));
            if (((0 as u32)) != (status)) {
                return ((22 as i32)).wrapping_neg();
            }
            if (resp_cb).is_some() {
                __qdf_trace_noop((((72 as i32)) as u32), ((b"another request already in progress\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            request = osif_request_alloc((((&raw const (params))) as *const osif_request_params));
            if (!(!(request).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            ucfg_mlme_set_twt_command_in_progress(psoc, ((twt_peer_mac) as *mut qdf_mac_addr), ((dialog_id) as u8), (((64 as i32)) as u32));
            cookie = osif_request_cookie(request);
            r#priv = ((osif_request_priv(request)) as *mut infra_cp_stats_event);
            (*(r#priv)).twt_infra_cp_stats = ((__qdf_mem_malloc((56u64), ((b"wlan_cfg80211_mc_twt_clear_infra_cp_stats\0".as_ptr()) as *const u8), (((1035 as i32)) as u32))) as *mut twt_infra_cp_stats_event);
            if (!(!((*(r#priv)).twt_infra_cp_stats).is_null())) {
                ret = ((12 as i32)).wrapping_neg();
                break '__lbl_clear_twt_stats_fail;
            }
            (info).request_cookie = cookie;
            (info).stats_id = (((3 as i32)) as u32);
            (info).action = (((1 as i32)) as u32);
            (info).infra_cp_stats_resp_cb = Some(infra_cp_stats_reset_cb);
            (info).num_pdev_ids = (0 as u32);
            (info).num_vdev_ids = (((1 as i32)) as u32);
            (*((((&raw mut (info).vdev_id)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((wlan_vdev_get_id(vdev)) as u32);
            (info).num_mac_addr_list = (((1 as i32)) as u32);
            qdf_mem_copy((((((((((&raw mut (info).peer_mac_addr)) as *mut [u8; 6])).wrapping_offset(((0 as i32)) as isize))) as *mut [u8; 6])) as *mut core::ffi::c_void), ((twt_peer_mac) as *const core::ffi::c_void), (((6 as i32)) as u32));
            (info).dialog_id = dialog_id;
            (info).num_pdev_ids = (0 as u32);
            peer = wlan_objmgr_vdev_try_get_bsspeer(vdev, (((38 as i32)) as u32));
            if (!(!(peer).is_null())) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer is null\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_mc_twt_clear_infra_cp_stats\0".as_ptr()) as *const u8));
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_clear_twt_stats_fail;
            }
            wlan_objmgr_peer_release_ref(peer, (((38 as i32)) as u32));
            status = ucfg_infra_cp_stats_register_resp_cb(psoc, (((&raw mut (info))) as *mut infra_cp_stats_cmd_info));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register resp callback: %d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_mc_twt_clear_infra_cp_stats\0".as_ptr()) as *const u8), status);
                ret = qdf_status_to_os_return(status);
                break '__lbl_clear_twt_stats_fail;
            }
            status = ucfg_send_infra_cp_stats_request(vdev, (((&raw mut (info))) as *mut infra_cp_stats_cmd_info));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send twt stats request status: %d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_mc_twt_clear_infra_cp_stats\0".as_ptr()) as *const u8), status);
                ret = qdf_status_to_os_return(status);
                break '__lbl_deregister_cb;
            }
            ret = osif_request_wait_for_response(request);
            if (ret) != 0 {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wait failed or timed out ret: %d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_mc_twt_clear_infra_cp_stats\0".as_ptr()) as *const u8), ret);
            }
        } // label: deregister_cb
        status = ucfg_infra_cp_stats_deregister_resp_cb(wlan_vdev_get_psoc(vdev));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to deregister resp callback: %d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_mc_twt_clear_infra_cp_stats\0".as_ptr()) as *const u8), status);
        }
    } // label: clear_twt_stats_fail
    ucfg_mlme_set_twt_command_in_progress(psoc, ((twt_peer_mac) as *mut qdf_mac_addr), ((dialog_id) as u8), (0 as u32));
    osif_request_put(request);
    __qdf_trace_noop((((72 as i32)) as u32), ((b"Exit\0".as_ptr()) as *const u8));
    return ret;
    0 as i32
}

// source line 1102
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_mc_cp_stats_get_station_stats(mut vdev: *mut wlan_objmgr_vdev, mut errno: *mut i32) -> *mut stats_event {
    let mut cookie: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut status: u32 = 0 as u32;
    let mut r#priv: *mut stats_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut stats_event);
    let mut out: *mut stats_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut stats_event);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut info: request_info = core::mem::zeroed::<request_info>();
    static params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (((216u64)) as u32);
__init.timeout_ms = (((1600 as i32)) as u32);
__init.dealloc = Some(wlan_cfg80211_mc_cp_stats_dealloc);
__init } };
    '__lbl_get_station_stats_fail: {
        info = { let mut __init: request_info = core::mem::zeroed();
__init.cookie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
        __qdf_trace_noop((((72 as i32)) as u32), ((b"Enter\0".as_ptr()) as *const u8));
        out = ((__qdf_mem_malloc((216u64), ((b"wlan_cfg80211_mc_cp_stats_get_station_stats\0".as_ptr()) as *const u8), (((1119 as i32)) as u32))) as *mut stats_event);
        if (!(!(out).is_null())) {
            (*(errno)) = ((12 as i32)).wrapping_neg();
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut stats_event);
        }
        request = osif_request_alloc((((&raw const (params))) as *const osif_request_params));
        if (!(!(request).is_null())) {
            __qdf_mem_free(((out) as *mut core::ffi::c_void));
            (*(errno)) = ((12 as i32)).wrapping_neg();
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut stats_event);
        }
        cookie = osif_request_cookie(request);
        r#priv = ((osif_request_priv(request)) as *mut stats_event);
        (info).cookie = cookie;
        ((info).u).get_station_stats_cb = Some(get_station_stats_cb);
        (info).vdev_id = ((wlan_vdev_get_id(vdev)) as u32);
        (info).pdev_id = ((wlan_objmgr_pdev_get_pdev_id(wlan_vdev_get_pdev(vdev))) as u32);
        peer = wlan_objmgr_vdev_try_get_bsspeer(vdev, (((38 as i32)) as u32));
        if (!(!(peer).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer is null\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_mc_cp_stats_get_station_stats\0".as_ptr()) as *const u8));
            (*(errno)) = ((22 as i32)).wrapping_neg();
            break '__lbl_get_station_stats_fail;
        }
        qdf_mem_copy((((((&raw mut (info).peer_mac_addr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(peer)).macaddr)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        wlan_objmgr_peer_release_ref(peer, (((38 as i32)) as u32));
        status = ucfg_mc_cp_stats_send_stats_request(vdev, (((1 as i32)) as u32), (((&raw mut (info))) as *mut request_info));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send stats request status: %d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_mc_cp_stats_get_station_stats\0".as_ptr()) as *const u8), status);
            (*(errno)) = qdf_status_to_os_return(status);
            break '__lbl_get_station_stats_fail;
        }
        (*(errno)) = osif_request_wait_for_response(request);
        if ((*(errno))) != 0 {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wait failed or timed out ret: %d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_mc_cp_stats_get_station_stats\0".as_ptr()) as *const u8), (*(errno)));
            break '__lbl_get_station_stats_fail;
        }
        if (((((((!(!((*(r#priv)).vdev_summary_stats).is_null()))) || ((!(!((*(r#priv)).vdev_chain_rssi).is_null()))))) || ((((*(r#priv)).num_summary_stats) == ((0 as u32)))))) || ((((*(r#priv)).num_chain_rssi_stats) == ((0 as u32))))) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid stats\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_mc_cp_stats_get_station_stats\0".as_ptr()) as *const u8));
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: summary %d:%pK, rssi %d:%pK\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_mc_cp_stats_get_station_stats\0".as_ptr()) as *const u8), (*(r#priv)).num_summary_stats, (*(r#priv)).vdev_summary_stats, (*(r#priv)).num_chain_rssi_stats, (*(r#priv)).vdev_chain_rssi);
            (*(errno)) = ((22 as i32)).wrapping_neg();
            break '__lbl_get_station_stats_fail;
        }
        (*(out)).tx_rate = (*(r#priv)).tx_rate;
        (*(out)).rx_rate = (*(r#priv)).rx_rate;
        (*(out)).tx_rate_flags = (*(r#priv)).tx_rate_flags;
        (*(out)).num_summary_stats = (*(r#priv)).num_summary_stats;
        (*(out)).num_chain_rssi_stats = (*(r#priv)).num_chain_rssi_stats;
        (*(out)).vdev_summary_stats = (*(r#priv)).vdev_summary_stats;
        (*(r#priv)).vdev_summary_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut summary_stats_event);
        (*(out)).vdev_chain_rssi = (*(r#priv)).vdev_chain_rssi;
        (*(r#priv)).vdev_chain_rssi = (core::ptr::null_mut::<core::ffi::c_void>() as *mut chain_rssi_event);
        (*(out)).num_peer_adv_stats = (*(r#priv)).num_peer_adv_stats;
        if !((*(r#priv)).peer_adv_stats).is_null() {
            (*(out)).peer_adv_stats = (*(r#priv)).peer_adv_stats;
        }
        (*(r#priv)).peer_adv_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_adv_mc_cp_stats);
        if !((*(r#priv)).pdev_stats).is_null() {
            (*(out)).pdev_stats = (*(r#priv)).pdev_stats;
        }
        (*(r#priv)).pdev_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_mc_cp_stats);
        if !((*(r#priv)).vdev_extd_stats).is_null() {
            (*(out)).vdev_extd_stats = (*(r#priv)).vdev_extd_stats;
        }
        (*(r#priv)).vdev_extd_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_summary_extd_stats);
        (*(out)).bcn_protect_stats = (*(r#priv)).bcn_protect_stats;
        (*(out)).num_recv_bcn_stats = (*(r#priv)).num_recv_bcn_stats;
        (*(out)).bcn_stats = (*(r#priv)).bcn_stats;
        (*(r#priv)).bcn_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut recv_bcn_stats);
        osif_request_put(request);
        __qdf_trace_noop((((72 as i32)) as u32), ((b"Exit\0".as_ptr()) as *const u8));
        return out;
    } // label: get_station_stats_fail
    osif_request_put(request);
    wlan_cfg80211_mc_cp_stats_free_stats_event(out);
    __qdf_trace_noop((((72 as i32)) as u32), ((b"Exit\0".as_ptr()) as *const u8));
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut stats_event);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut stats_event)
}

// source line 1213
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_mc_cp_get_big_data_stats(mut vdev: *mut wlan_objmgr_vdev, mut errno: *mut i32) -> *mut big_data_stats_event {
    let mut cookie: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut status: u32 = 0 as u32;
    let mut r#priv: *mut big_data_stats_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut big_data_stats_event);
    let mut out: *mut big_data_stats_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut big_data_stats_event);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut info: request_info = core::mem::zeroed::<request_info>();
    let mut last_req: request_info = core::mem::zeroed::<request_info>();
    let mut pending: bool = false;
    static params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (((32u64)) as u32);
__init.timeout_ms = (((1600 as i32)) as u32);
__init } };
    '__lbl_get_station_stats_fail: {
        hdd_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
        info = { let mut __init: request_info = core::mem::zeroed();
__init.cookie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
        last_req = { let mut __init: request_info = core::mem::zeroed();
__init.cookie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
        pending = ((0 as i32)) != 0;
        __qdf_trace_noop((((72 as i32)) as u32), ((b"Enter\0".as_ptr()) as *const u8));
        hdd_ctx = ((__cds_get_context((((51 as i32)) as u32), ((b"wlan_cfg80211_mc_cp_get_big_data_stats\0".as_ptr()) as *const u8))) as *mut hdd_context);
        if (__wlan_hdd_validate_context(hdd_ctx, ((b"wlan_cfg80211_mc_cp_get_big_data_stats\0".as_ptr()) as *const u8))) != 0 {
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut big_data_stats_event);
        }
        out = ((__qdf_mem_malloc((32u64), ((b"wlan_cfg80211_mc_cp_get_big_data_stats\0".as_ptr()) as *const u8), (((1236 as i32)) as u32))) as *mut big_data_stats_event);
        if (!(!(out).is_null())) {
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut big_data_stats_event);
        }
        request = osif_request_alloc((((&raw const (params))) as *const osif_request_params));
        if (!(!(request).is_null())) {
            __qdf_mem_free(((out) as *mut core::ffi::c_void));
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut big_data_stats_event);
        }
        cookie = osif_request_cookie(request);
        r#priv = ((osif_request_priv(request)) as *mut big_data_stats_event);
        (info).cookie = cookie;
        ((info).u).get_big_data_stats_cb = Some(get_big_data_stats_cb);
        (info).vdev_id = ((wlan_vdev_get_id(vdev)) as u32);
        (info).pdev_id = ((wlan_objmgr_pdev_get_pdev_id(wlan_vdev_get_pdev(vdev))) as u32);
        status = ucfg_send_big_data_stats_request(vdev, (((6 as i32)) as u32), (((&raw mut (info))) as *mut request_info));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send stats request status: %d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_mc_cp_get_big_data_stats\0".as_ptr()) as *const u8), status);
            (*(errno)) = qdf_status_to_os_return(status);
            break '__lbl_get_station_stats_fail;
        }
        (*(errno)) = osif_request_wait_for_response(request);
        if ((*(errno))) != 0 {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wait failed or timed out ret: %d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_mc_cp_get_big_data_stats\0".as_ptr()) as *const u8), (*(errno)));
            ucfg_mc_cp_stats_reset_pending_req((*(hdd_ctx)).psoc, (((6 as i32)) as u32), (((&raw mut (last_req))) as *mut request_info), (((&raw mut (pending))) as *mut bool));
            break '__lbl_get_station_stats_fail;
        }
        __qdf_trace_noop((((72 as i32)) as u32), ((b"vdev_id: %d tsf_out_of_sync: %d ani_level: %d tx_pwr_last_data_frm: %d target_power_dsss: %d target_power_ofdm: %d rix_last_data_frm: %d tx_rate_last_data_frm: %d\0".as_ptr()) as *const u8), (*(r#priv)).vdev_id, (*(r#priv)).tsf_out_of_sync, (*(r#priv)).ani_level, (*(r#priv)).last_data_tx_pwr, (*(r#priv)).target_power_dsss, (*(r#priv)).target_power_ofdm, (*(r#priv)).last_tx_data_rix, (*(r#priv)).last_tx_data_rate_kbps);
        (*(out)).vdev_id = (*(r#priv)).vdev_id;
        (*(out)).tsf_out_of_sync = (*(r#priv)).tsf_out_of_sync;
        (*(out)).ani_level = (*(r#priv)).ani_level;
        (*(out)).last_data_tx_pwr = (*(r#priv)).last_data_tx_pwr;
        (*(out)).target_power_dsss = (*(r#priv)).target_power_dsss;
        (*(out)).target_power_ofdm = (*(r#priv)).target_power_ofdm;
        (*(out)).last_tx_data_rix = (*(r#priv)).last_tx_data_rix;
        (*(out)).last_tx_data_rate_kbps = (*(r#priv)).last_tx_data_rate_kbps;
        osif_request_put(request);
        __qdf_trace_noop((((72 as i32)) as u32), ((b"Exit\0".as_ptr()) as *const u8));
        return out;
    } // label: get_station_stats_fail
    osif_request_put(request);
    wlan_cfg80211_mc_cp_stats_free_big_data_stats_event(out);
    __qdf_trace_noop((((72 as i32)) as u32), ((b"Exit\0".as_ptr()) as *const u8));
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut big_data_stats_event);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut big_data_stats_event)
}

// source line 1310
unsafe extern "C" fn get_mib_stats_cb(mut ev: *mut stats_event, mut cookie: *mut core::ffi::c_void) {
    let mut r#priv: *mut stats_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut stats_event);
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    '__lbl_get_mib_stats_cb_fail: {
        request = osif_request_get(cookie);
        if (!(!(request).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Obsolete request\0".as_ptr()) as *const u8), ((b"get_mib_stats_cb\0".as_ptr()) as *const u8));
            return;
        }
        r#priv = ((osif_request_priv(request)) as *mut stats_event);
        (*(r#priv)).mib_stats = ((__qdf_mem_malloc((176u64), ((b"get_mib_stats_cb\0".as_ptr()) as *const u8), (((1323 as i32)) as u32))) as *mut mib_stats_metrics);
        if (!(!((*(r#priv)).mib_stats).is_null())) {
            break '__lbl_get_mib_stats_cb_fail;
        }
        (*(r#priv)).num_mib_stats = (*(ev)).num_mib_stats;
        qdf_mem_copy((((*(r#priv)).mib_stats) as *mut core::ffi::c_void), (((*(ev)).mib_stats) as *const core::ffi::c_void), (((176u64)) as u32));
    } // label: get_mib_stats_cb_fail
    osif_request_complete(request);
    osif_request_put(request);
}

// source line 1336
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_mc_cp_stats_get_mib_stats(mut vdev: *mut wlan_objmgr_vdev, mut errno: *mut i32) -> *mut stats_event {
    let mut cookie: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut status: u32 = 0 as u32;
    let mut r#priv: *mut stats_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut stats_event);
    let mut out: *mut stats_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut stats_event);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut info: request_info = core::mem::zeroed::<request_info>();
    static params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (((216u64)) as u32);
__init.timeout_ms = (((1600 as i32)) as u32);
__init.dealloc = Some(wlan_cfg80211_mc_cp_stats_dealloc);
__init } };
    '__lbl_get_mib_stats_fail: {
        info = { let mut __init: request_info = core::mem::zeroed();
__init.cookie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
        out = ((__qdf_mem_malloc((216u64), ((b"wlan_cfg80211_mc_cp_stats_get_mib_stats\0".as_ptr()) as *const u8), (((1351 as i32)) as u32))) as *mut stats_event);
        if (!(!(out).is_null())) {
            (*(errno)) = ((12 as i32)).wrapping_neg();
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut stats_event);
        }
        request = osif_request_alloc((((&raw const (params))) as *const osif_request_params));
        if (!(!(request).is_null())) {
            __qdf_mem_free(((out) as *mut core::ffi::c_void));
            (*(errno)) = ((12 as i32)).wrapping_neg();
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut stats_event);
        }
        cookie = osif_request_cookie(request);
        r#priv = ((osif_request_priv(request)) as *mut stats_event);
        (info).cookie = cookie;
        ((info).u).get_mib_stats_cb = Some(get_mib_stats_cb);
        (info).vdev_id = ((wlan_vdev_get_id(vdev)) as u32);
        (info).pdev_id = ((wlan_objmgr_pdev_get_pdev_id(wlan_vdev_get_pdev(vdev))) as u32);
        peer = wlan_objmgr_vdev_try_get_bsspeer(vdev, (((38 as i32)) as u32));
        if (!(!(peer).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer is null\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_mc_cp_stats_get_mib_stats\0".as_ptr()) as *const u8));
            (*(errno)) = ((22 as i32)).wrapping_neg();
            break '__lbl_get_mib_stats_fail;
        }
        qdf_mem_copy((((((&raw mut (info).peer_mac_addr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(peer)).macaddr)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        __qdf_trace_noop((((72 as i32)) as u32), ((b"vdev id %d, pdev id %d, peer %pM\0".as_ptr()) as *const u8), (info).vdev_id, (info).pdev_id, (((&raw mut (info).peer_mac_addr)) as *mut u8));
        wlan_objmgr_peer_release_ref(peer, (((38 as i32)) as u32));
        status = ucfg_mc_cp_stats_send_stats_request(vdev, (((3 as i32)) as u32), (((&raw mut (info))) as *mut request_info));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send stats request status: %d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_mc_cp_stats_get_mib_stats\0".as_ptr()) as *const u8), status);
            (*(errno)) = qdf_status_to_os_return(status);
            break '__lbl_get_mib_stats_fail;
        }
        (*(errno)) = osif_request_wait_for_response(request);
        if ((*(errno))) != 0 {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wait failed or timed out ret: %d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_mc_cp_stats_get_mib_stats\0".as_ptr()) as *const u8), (*(errno)));
            break '__lbl_get_mib_stats_fail;
        }
        if (((!(!((*(r#priv)).mib_stats).is_null()))) || ((((*(r#priv)).num_mib_stats) == ((0 as u32))))) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid mib stats %d:%pK\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_mc_cp_stats_get_mib_stats\0".as_ptr()) as *const u8), (*(r#priv)).num_mib_stats, (*(r#priv)).mib_stats);
            (*(errno)) = ((22 as i32)).wrapping_neg();
            break '__lbl_get_mib_stats_fail;
        }
        (*(out)).num_mib_stats = (*(r#priv)).num_mib_stats;
        (*(out)).mib_stats = (*(r#priv)).mib_stats;
        (*(r#priv)).mib_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mib_stats_metrics);
        osif_request_put(request);
        return out;
    } // label: get_mib_stats_fail
    osif_request_put(request);
    wlan_cfg80211_mc_cp_stats_free_stats_event(out);
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut stats_event);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut stats_event)
}

// source line 1431
unsafe extern "C" fn copy_peer_stats_info_ext(mut dst_peer_stats_info: *mut peer_stats_info_ext_event, mut ev: *mut stats_event) {
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut src_peer_stats_info: *mut peer_stats_info_ext_event = (*(ev)).peer_stats_info_ext;
    let mut peer_stats_info: *mut peer_stats_info_ext_event = dst_peer_stats_info;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(ev)).num_peer_stats_info_ext))) { break '__kf_loop_1; }
            qdf_mem_copy((((((&raw mut (*(peer_stats_info)).peer_macaddr)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), (((((&raw mut (*(src_peer_stats_info)).peer_macaddr)) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (((6u64)) as u32));
            (*(peer_stats_info)).tx_packets = (*(src_peer_stats_info)).tx_packets;
            (*(peer_stats_info)).tx_bytes = (*(src_peer_stats_info)).tx_bytes;
            (*(peer_stats_info)).rx_packets = (*(src_peer_stats_info)).rx_packets;
            (*(peer_stats_info)).rx_bytes = (*(src_peer_stats_info)).rx_bytes;
            (*(peer_stats_info)).tx_retries = (*(src_peer_stats_info)).tx_retries;
            (*(peer_stats_info)).tx_failed = (*(src_peer_stats_info)).tx_failed;
            (*(peer_stats_info)).tx_succeed = (*(src_peer_stats_info)).tx_succeed;
            (*(peer_stats_info)).rssi = (*(src_peer_stats_info)).rssi;
            (*(peer_stats_info)).tx_rate = (*(src_peer_stats_info)).tx_rate;
            (*(peer_stats_info)).tx_rate_code = (*(src_peer_stats_info)).tx_rate_code;
            (*(peer_stats_info)).rx_rate = (*(src_peer_stats_info)).rx_rate;
            (*(peer_stats_info)).rx_rate_code = (*(src_peer_stats_info)).rx_rate_code;
            {
                j = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((((8 as i32)) as u32)))) { break '__kf_loop_2; }
                    (*((((&raw mut (*(peer_stats_info)).peer_rssi_per_chain)) as *mut i32)).wrapping_offset((j) as isize)) = (*((((&raw mut (*(src_peer_stats_info)).peer_rssi_per_chain)) as *mut i32)).wrapping_offset((j) as isize));
                }
            }
            if ((*(src_peer_stats_info)).num_tx_rate_counts) != 0 {
                (*(peer_stats_info)).tx_pkt_per_mcs = ((__qdf_mem_malloc((((((*(src_peer_stats_info)).num_tx_rate_counts) as u64)).wrapping_mul((4u64))), ((b"copy_peer_stats_info_ext\0".as_ptr()) as *const u8), (((1465 as i32)) as u32))) as *mut u32);
                if (!(!((*(peer_stats_info)).tx_pkt_per_mcs).is_null())) {
                    return;
                }
                (*(peer_stats_info)).num_tx_rate_counts = (*(src_peer_stats_info)).num_tx_rate_counts;
                qdf_mem_copy((((*(peer_stats_info)).tx_pkt_per_mcs) as *mut core::ffi::c_void), (((*(src_peer_stats_info)).tx_pkt_per_mcs) as *const core::ffi::c_void), (((((((*(peer_stats_info)).num_tx_rate_counts) as u64)).wrapping_mul((4u64)))) as u32));
            }
            if ((*(src_peer_stats_info)).num_rx_rate_counts) != 0 {
                (*(peer_stats_info)).rx_pkt_per_mcs = ((__qdf_mem_malloc((((((*(src_peer_stats_info)).num_rx_rate_counts) as u64)).wrapping_mul((4u64))), ((b"copy_peer_stats_info_ext\0".as_ptr()) as *const u8), (((1480 as i32)) as u32))) as *mut u32);
                if (!(!((*(peer_stats_info)).rx_pkt_per_mcs).is_null())) {
                    return;
                }
                (*(peer_stats_info)).num_rx_rate_counts = (*(src_peer_stats_info)).num_rx_rate_counts;
                qdf_mem_copy((((*(peer_stats_info)).rx_pkt_per_mcs) as *mut core::ffi::c_void), (((*(src_peer_stats_info)).rx_pkt_per_mcs) as *const core::ffi::c_void), (((((((*(peer_stats_info)).num_rx_rate_counts) as u64)).wrapping_mul((4u64)))) as u32));
            }
            { let __old = src_peer_stats_info; let __nv = (__old).wrapping_offset(1); src_peer_stats_info = __nv; __old };
            { let __old = peer_stats_info; let __nv = (__old).wrapping_offset(1); peer_stats_info = __nv; __old };
        }
    }
}

// source line 1503
unsafe extern "C" fn get_peer_stats_cb(mut ev: *mut stats_event, mut cookie: *mut core::ffi::c_void) {
    let mut r#priv: *mut stats_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut stats_event);
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut peer_stats_info_size: u32 = 0 as u32;
    '__lbl_peer_stats_cb_fail: {
        request = osif_request_get(cookie);
        if (!(!(request).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Obsolete request\0".as_ptr()) as *const u8), ((b"get_peer_stats_cb\0".as_ptr()) as *const u8));
            return;
        }
        r#priv = ((osif_request_priv(request)) as *mut stats_event);
        peer_stats_info_size = (((((128u64)).wrapping_mul((((*(ev)).num_peer_stats_info_ext) as u64)))) as u32);
        if !((*(r#priv)).peer_stats_info_ext).is_null() {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid context cookie %pK request %pK\0".as_ptr()) as *const u8), ((b"get_peer_stats_cb\0".as_ptr()) as *const u8), cookie, request);
            break '__lbl_peer_stats_cb_fail;
        }
        (*(r#priv)).peer_stats_info_ext = ((__qdf_mem_malloc(((peer_stats_info_size) as u64), ((b"get_peer_stats_cb\0".as_ptr()) as *const u8), (((1525 as i32)) as u32))) as *mut peer_stats_info_ext_event);
        if (!(!((*(r#priv)).peer_stats_info_ext).is_null())) {
            break '__lbl_peer_stats_cb_fail;
        }
        copy_peer_stats_info_ext((*(r#priv)).peer_stats_info_ext, ev);
        (*(r#priv)).num_peer_stats_info_ext = (*(ev)).num_peer_stats_info_ext;
    } // label: peer_stats_cb_fail
    osif_request_complete(request);
    osif_request_put(request);
}

// source line 1545
unsafe extern "C" fn get_station_adv_stats_cb(mut ev: *mut stats_event, mut cookie: *mut core::ffi::c_void) {
    let mut r#priv: *mut stats_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut stats_event);
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut peer_adv_size: u32 = 0 as u32;
    '__lbl_station_adv_stats_cb_fail: {
        request = osif_request_get(cookie);
        if (!(!(request).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Obsolete request\0".as_ptr()) as *const u8), ((b"get_station_adv_stats_cb\0".as_ptr()) as *const u8));
            return;
        }
        r#priv = ((osif_request_priv(request)) as *mut stats_event);
        if (((!(!((*(ev)).peer_adv_stats).is_null()))) || ((((*(ev)).num_peer_adv_stats) == ((0 as u32))))) {
            __qdf_trace_noop((((72 as i32)) as u32), ((b"Invalid stats\0".as_ptr()) as *const u8));
            break '__lbl_station_adv_stats_cb_fail;
        }
        peer_adv_size = (((((24u64)).wrapping_mul((((*(ev)).num_peer_adv_stats) as u64)))) as u32);
        if (peer_adv_size) != 0 {
            (*(r#priv)).peer_adv_stats = ((__qdf_mem_malloc(((peer_adv_size) as u64), ((b"get_station_adv_stats_cb\0".as_ptr()) as *const u8), (((1566 as i32)) as u32))) as *mut peer_adv_mc_cp_stats);
            if (!(!((*(r#priv)).peer_adv_stats).is_null())) {
                break '__lbl_station_adv_stats_cb_fail;
            }
            qdf_mem_copy((((*(r#priv)).peer_adv_stats) as *mut core::ffi::c_void), (((*(ev)).peer_adv_stats) as *const core::ffi::c_void), peer_adv_size);
        }
        (*(r#priv)).num_peer_adv_stats = (*(ev)).num_peer_adv_stats;
    } // label: station_adv_stats_cb_fail
    osif_request_complete(request);
    osif_request_put(request);
}

// source line 1581
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_mc_cp_stats_get_peer_stats_ext(mut vdev: *mut wlan_objmgr_vdev, mut mac_addr: *const u8, mut errno: *mut i32) -> *mut stats_event {
    let mut cookie: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut status: u32 = 0 as u32;
    let mut r#priv: *mut stats_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut stats_event);
    let mut out: *mut stats_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut stats_event);
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut info: request_info = core::mem::zeroed::<request_info>();
    let mut pending: bool = false;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    static params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (((216u64)) as u32);
__init.timeout_ms = (((1600 as i32)) as u32);
__init.dealloc = Some(wlan_cfg80211_mc_cp_stats_dealloc);
__init } };
    '__lbl_get_peer_stats_fail: {
        info = { let mut __init: request_info = core::mem::zeroed();
__init.cookie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
        psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
        psoc = wlan_vdev_get_psoc(vdev);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get psoc\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_mc_cp_stats_get_peer_stats_ext\0".as_ptr()) as *const u8));
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut stats_event);
        }
        out = ((__qdf_mem_malloc((216u64), ((b"wlan_cfg80211_mc_cp_stats_get_peer_stats_ext\0".as_ptr()) as *const u8), (((1604 as i32)) as u32))) as *mut stats_event);
        if (!(!(out).is_null())) {
            (*(errno)) = ((12 as i32)).wrapping_neg();
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut stats_event);
        }
        request = osif_request_alloc((((&raw const (params))) as *const osif_request_params));
        if (!(!(request).is_null())) {
            __qdf_mem_free(((out) as *mut core::ffi::c_void));
            (*(errno)) = ((12 as i32)).wrapping_neg();
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut stats_event);
        }
        cookie = osif_request_cookie(request);
        r#priv = ((osif_request_priv(request)) as *mut stats_event);
        (info).cookie = cookie;
        ((info).u).get_peer_stats_cb = Some(get_peer_stats_cb);
        (info).vdev_id = ((wlan_vdev_get_id(vdev)) as u32);
        (info).pdev_id = ((wlan_objmgr_pdev_get_pdev_id(wlan_vdev_get_pdev(vdev))) as u32);
        qdf_mem_copy((((((&raw mut (info).peer_mac_addr)) as *mut u8)) as *mut core::ffi::c_void), ((mac_addr) as *const core::ffi::c_void), (((6 as i32)) as u32));
        status = ucfg_mc_cp_stats_send_stats_request(vdev, (((4 as i32)) as u32), (((&raw mut (info))) as *mut request_info));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send stats request status: %d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_mc_cp_stats_get_peer_stats_ext\0".as_ptr()) as *const u8), status);
            (*(errno)) = qdf_status_to_os_return(status);
            break '__lbl_get_peer_stats_fail;
        }
        (*(errno)) = osif_request_wait_for_response(request);
        if ((*(errno))) != 0 {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wait failed or timed out ret: %d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_mc_cp_stats_get_peer_stats_ext\0".as_ptr()) as *const u8), (*(errno)));
            ucfg_mc_cp_stats_reset_pending_req(psoc, (((4 as i32)) as u32), (((&raw mut (info))) as *mut request_info), (((&raw mut (pending))) as *mut bool));
            break '__lbl_get_peer_stats_fail;
        }
        if (((!(!((*(r#priv)).peer_stats_info_ext).is_null()))) || ((((*(r#priv)).num_peer_stats_info_ext) == ((0 as u32))))) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid stats\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_mc_cp_stats_get_peer_stats_ext\0".as_ptr()) as *const u8));
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer stats info ext %d:%pK\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_mc_cp_stats_get_peer_stats_ext\0".as_ptr()) as *const u8), (*(r#priv)).num_peer_stats_info_ext, (*(r#priv)).peer_stats_info_ext);
            (*(errno)) = ((22 as i32)).wrapping_neg();
            break '__lbl_get_peer_stats_fail;
        }
        (*(out)).num_peer_stats_info_ext = (*(r#priv)).num_peer_stats_info_ext;
        (*(out)).peer_stats_info_ext = (*(r#priv)).peer_stats_info_ext;
        (*(r#priv)).peer_stats_info_ext = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_stats_info_ext_event);
        osif_request_put(request);
        return out;
    } // label: get_peer_stats_fail
    osif_request_put(request);
    wlan_cfg80211_mc_cp_stats_free_stats_event(out);
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut stats_event);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut stats_event)
}

// source line 1664
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_mc_cp_stats_get_peer_stats(mut vdev: *mut wlan_objmgr_vdev, mut mac_addr: *const u8, mut errno: *mut i32) -> *mut stats_event {
    let mut cookie: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut status: u32 = 0 as u32;
    let mut r#priv: *mut stats_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut stats_event);
    let mut out: *mut stats_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut stats_event);
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut info: request_info = core::mem::zeroed::<request_info>();
    static params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (((216u64)) as u32);
__init.timeout_ms = (((1600 as i32)) as u32);
__init.dealloc = Some(wlan_cfg80211_mc_cp_stats_dealloc);
__init } };
    '__lbl_get_peer_stats_fail: {
        info = { let mut __init: request_info = core::mem::zeroed();
__init.cookie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
        out = wlan_cfg80211_mc_cp_stats_get_peer_stats_ext(vdev, mac_addr, errno);
        if ((*(errno))) != 0 {
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut stats_event);
        }
        request = osif_request_alloc((((&raw const (params))) as *const osif_request_params));
        if (!(!(request).is_null())) {
            wlan_cfg80211_mc_cp_stats_free_stats_event(out);
            (*(errno)) = ((12 as i32)).wrapping_neg();
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut stats_event);
        }
        cookie = osif_request_cookie(request);
        r#priv = ((osif_request_priv(request)) as *mut stats_event);
        (info).cookie = cookie;
        ((info).u).get_station_stats_cb = Some(get_station_adv_stats_cb);
        qdf_mem_copy((((((&raw mut (info).peer_mac_addr)) as *mut u8)) as *mut core::ffi::c_void), ((mac_addr) as *const core::ffi::c_void), (((6 as i32)) as u32));
        status = ucfg_mc_cp_stats_send_stats_request(vdev, (((1 as i32)) as u32), (((&raw mut (info))) as *mut request_info));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send stats request status: %d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_mc_cp_stats_get_peer_stats\0".as_ptr()) as *const u8), status);
            (*(errno)) = qdf_status_to_os_return(status);
            break '__lbl_get_peer_stats_fail;
        }
        (*(errno)) = osif_request_wait_for_response(request);
        if ((*(errno))) != 0 {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wait failed or timed out ret: %d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_mc_cp_stats_get_peer_stats\0".as_ptr()) as *const u8), (*(errno)));
            break '__lbl_get_peer_stats_fail;
        }
        if (((!(!((*(r#priv)).peer_adv_stats).is_null()))) || ((((*(r#priv)).num_peer_adv_stats) == ((0 as u32))))) {
            __qdf_trace_noop((((72 as i32)) as u32), ((b"Invalid stats\0".as_ptr()) as *const u8));
            break '__lbl_get_peer_stats_fail;
        }
        (*(out)).num_peer_adv_stats = (*(r#priv)).num_peer_adv_stats;
        (*(out)).peer_adv_stats = (*(r#priv)).peer_adv_stats;
        (*(r#priv)).peer_adv_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_adv_mc_cp_stats);
        osif_request_put(request);
        return out;
    } // label: get_peer_stats_fail
    osif_request_put(request);
    wlan_cfg80211_mc_cp_stats_free_stats_event(out);
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut stats_event);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut stats_event)
}

// source line 1729
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_mc_cp_stats_free_stats_event(mut stats: *mut stats_event) {
    if (!(!(stats).is_null())) {
        return;
    }
    __qdf_mem_free((((*(stats)).pdev_stats) as *mut core::ffi::c_void));
    __qdf_mem_free((((*(stats)).peer_stats) as *mut core::ffi::c_void));
    __qdf_mem_free((((*(stats)).cca_stats) as *mut core::ffi::c_void));
    __qdf_mem_free((((*(stats)).vdev_summary_stats) as *mut core::ffi::c_void));
    __qdf_mem_free((((*(stats)).vdev_chain_rssi) as *mut core::ffi::c_void));
    __qdf_mem_free((((*(stats)).peer_adv_stats) as *mut core::ffi::c_void));
    wlan_free_mib_stats(stats);
    wlan_cfg80211_mc_cp_stats_free_peer_stats_info_ext(stats);
    __qdf_mem_free((((*(stats)).vdev_extd_stats) as *mut core::ffi::c_void));
    __qdf_mem_free((((*(stats)).bcn_stats) as *mut core::ffi::c_void));
    __qdf_mem_free(((stats) as *mut core::ffi::c_void));
}

// source line 1749
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_mc_cp_stats_free_big_data_stats_event(mut stats: *mut big_data_stats_event) {
    if (!(!(stats).is_null())) {
        return;
    }
    __qdf_mem_free(((stats) as *mut core::ffi::c_void));
}

// source line 1760
unsafe extern "C" fn get_bmiss_infra_cp_stats(mut ev: *mut infra_cp_stats_event, mut r#priv: *mut infra_cp_stats_event) {
    let mut idx: i32 = (0 as i32);
    if (((!(!(ev).is_null()))) || ((!(!((*(ev)).bmiss_infra_cp_stats).is_null())))) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: got bmiss_infra_cp_stats as NULL\0".as_ptr()) as *const u8), ((b"get_bmiss_infra_cp_stats\0".as_ptr()) as *const u8));
        return;
    }
    (*((*(r#priv)).bmiss_infra_cp_stats)).num_pre_bmiss = (*((*(ev)).bmiss_infra_cp_stats)).num_pre_bmiss;
    {
        idx = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((idx) < ((10 as i32)))) { break '__kf_loop_1; }
            ((*((((&raw mut (*((*(r#priv)).bmiss_infra_cp_stats)).rssi_samples)) as *mut bmiss_stats_rssi_samples)).wrapping_offset((idx) as isize))).rssi = ((*((((&raw mut (*((*(ev)).bmiss_infra_cp_stats)).rssi_samples)) as *mut bmiss_stats_rssi_samples)).wrapping_offset((idx) as isize))).rssi;
            ((*((((&raw mut (*((*(r#priv)).bmiss_infra_cp_stats)).rssi_samples)) as *mut bmiss_stats_rssi_samples)).wrapping_offset((idx) as isize))).sample_time = ((*((((&raw mut (*((*(ev)).bmiss_infra_cp_stats)).rssi_samples)) as *mut bmiss_stats_rssi_samples)).wrapping_offset((idx) as isize))).sample_time;
        }
    }
    (*((*(r#priv)).bmiss_infra_cp_stats)).rssi_sample_curr_index = (*((*(ev)).bmiss_infra_cp_stats)).rssi_sample_curr_index;
    (*((*(r#priv)).bmiss_infra_cp_stats)).num_first_bmiss = (*((*(ev)).bmiss_infra_cp_stats)).num_first_bmiss;
    (*((*(r#priv)).bmiss_infra_cp_stats)).num_final_bmiss = (*((*(ev)).bmiss_infra_cp_stats)).num_final_bmiss;
    (*((*(r#priv)).bmiss_infra_cp_stats)).num_null_sent_in_first_bmiss = (*((*(ev)).bmiss_infra_cp_stats)).num_null_sent_in_first_bmiss;
    (*((*(r#priv)).bmiss_infra_cp_stats)).num_null_failed_in_first_bmiss = (*((*(ev)).bmiss_infra_cp_stats)).num_null_failed_in_first_bmiss;
    (*((*(r#priv)).bmiss_infra_cp_stats)).num_null_sent_in_final_bmiss = (*((*(ev)).bmiss_infra_cp_stats)).num_null_sent_in_final_bmiss;
    (*((*(r#priv)).bmiss_infra_cp_stats)).num_null_failed_in_final_bmiss = (*((*(ev)).bmiss_infra_cp_stats)).num_null_failed_in_final_bmiss;
    ((*((*(r#priv)).bmiss_infra_cp_stats)).cons_bmiss_stats).num_of_bmiss_sequences = ((*((*(ev)).bmiss_infra_cp_stats)).cons_bmiss_stats).num_of_bmiss_sequences;
    ((*((*(r#priv)).bmiss_infra_cp_stats)).cons_bmiss_stats).num_bitmask_wraparound = ((*((*(ev)).bmiss_infra_cp_stats)).cons_bmiss_stats).num_bitmask_wraparound;
    ((*((*(r#priv)).bmiss_infra_cp_stats)).cons_bmiss_stats).num_bcn_hist_lost = ((*((*(ev)).bmiss_infra_cp_stats)).cons_bmiss_stats).num_bcn_hist_lost;
}

// source line 1808
#[inline(always)]
unsafe extern "C" fn infra_cp_stats_bmiss_response_cb(mut ev: *mut infra_cp_stats_event, mut cookie: *mut core::ffi::c_void) {
    let mut r#priv: *mut infra_cp_stats_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut infra_cp_stats_event);
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    __qdf_trace_noop((((72 as i32)) as u32), ((b"Enter\0".as_ptr()) as *const u8));
    request = osif_request_get(cookie);
    if (!(!(request).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Obsolete request\0".as_ptr()) as *const u8), ((b"infra_cp_stats_bmiss_response_cb\0".as_ptr()) as *const u8));
        return;
    }
    r#priv = ((osif_request_priv(request)) as *mut infra_cp_stats_event);
    (*(r#priv)).action = (*(ev)).action;
    (*(r#priv)).request_id = (*(ev)).request_id;
    (*(r#priv)).status = (*(ev)).status;
    get_bmiss_infra_cp_stats(ev, r#priv);
    osif_request_complete(request);
    osif_request_put(request);
}

// source line 1837
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_mc_bmiss_get_infra_cp_stats(mut vdev: *mut wlan_objmgr_vdev, mut mac: *mut u8, mut errno: *mut i32) -> *mut infra_cp_stats_event {
    let mut cookie: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut idx: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    let mut r#priv: *mut infra_cp_stats_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut infra_cp_stats_event);
    let mut out: *mut infra_cp_stats_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut infra_cp_stats_event);
    let mut bmiss_event: *mut bmiss_infra_cp_stats_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bmiss_infra_cp_stats_event);
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut info: infra_cp_stats_cmd_info = core::mem::zeroed::<infra_cp_stats_cmd_info>();
    let mut resp_cb: Option<unsafe extern "C" fn(*mut infra_cp_stats_event, *mut core::ffi::c_void)> = (Option::<unsafe extern "C" fn(*mut infra_cp_stats_event, *mut core::ffi::c_void)>::None);
    let mut context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    static params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (((40u64)) as u32);
__init.timeout_ms = (((1600 as i32)) as u32);
__init.dealloc = Some(wlan_cfg80211_mc_infra_cp_stats_dealloc);
__init } };
    '__lbl_free_stats: {
        '__lbl_get_bmiss_stats_fail: {
            idx = (0 as i32);
            info = { let mut __init: infra_cp_stats_cmd_info = core::mem::zeroed();
__init.stats_id = (0 as u32);
__init };
            resp_cb = (Option::<unsafe extern "C" fn(*mut infra_cp_stats_event, *mut core::ffi::c_void)>::None);
            context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            __qdf_trace_noop((((72 as i32)) as u32), ((b"Enter\0".as_ptr()) as *const u8));
            status = wlan_cp_stats_infra_cp_get_context(wlan_vdev_get_psoc(vdev), (((&raw mut (resp_cb))) as *mut Option<unsafe extern "C" fn(*mut infra_cp_stats_event, *mut core::ffi::c_void)>), (((&raw mut (context))) as *mut *mut core::ffi::c_void));
            if (((0 as u32)) != (status)) {
                (*(errno)) = ((14 as i32)).wrapping_neg();
                return (core::ptr::null_mut::<core::ffi::c_void>() as *mut infra_cp_stats_event);
            }
            if (resp_cb).is_some() {
                __qdf_trace_noop((((72 as i32)) as u32), ((b"another request already in progress\0".as_ptr()) as *const u8));
                (*(errno)) = ((16 as i32)).wrapping_neg();
                return (core::ptr::null_mut::<core::ffi::c_void>() as *mut infra_cp_stats_event);
            }
            out = ((__qdf_mem_malloc((40u64), ((b"wlan_cfg80211_mc_bmiss_get_infra_cp_stats\0".as_ptr()) as *const u8), (((1869 as i32)) as u32))) as *mut infra_cp_stats_event);
            if (!(!(out).is_null())) {
                (*(errno)) = ((12 as i32)).wrapping_neg();
                return (core::ptr::null_mut::<core::ffi::c_void>() as *mut infra_cp_stats_event);
            }
            (*(out)).bmiss_infra_cp_stats = ((__qdf_mem_malloc((132u64), ((b"wlan_cfg80211_mc_bmiss_get_infra_cp_stats\0".as_ptr()) as *const u8), (((1876 as i32)) as u32))) as *mut bmiss_infra_cp_stats_event);
            if (!(!((*(out)).bmiss_infra_cp_stats).is_null())) {
                __qdf_mem_free(((out) as *mut core::ffi::c_void));
                (*(errno)) = ((12 as i32)).wrapping_neg();
                return (core::ptr::null_mut::<core::ffi::c_void>() as *mut infra_cp_stats_event);
            }
            request = osif_request_alloc((((&raw const (params))) as *const osif_request_params));
            if (!(!(request).is_null())) {
                __qdf_mem_free((((*(out)).bmiss_infra_cp_stats) as *mut core::ffi::c_void));
                __qdf_mem_free(((out) as *mut core::ffi::c_void));
                (*(errno)) = ((12 as i32)).wrapping_neg();
                return (core::ptr::null_mut::<core::ffi::c_void>() as *mut infra_cp_stats_event);
            }
            cookie = osif_request_cookie(request);
            r#priv = ((osif_request_priv(request)) as *mut infra_cp_stats_event);
            (*(r#priv)).bmiss_infra_cp_stats = ((__qdf_mem_malloc((132u64), ((b"wlan_cfg80211_mc_bmiss_get_infra_cp_stats\0".as_ptr()) as *const u8), (((1895 as i32)) as u32))) as *mut bmiss_infra_cp_stats_event);
            if (!(!((*(r#priv)).bmiss_infra_cp_stats).is_null())) {
                __qdf_mem_free((((*(out)).bmiss_infra_cp_stats) as *mut core::ffi::c_void));
                __qdf_mem_free(((out) as *mut core::ffi::c_void));
                (*(errno)) = ((12 as i32)).wrapping_neg();
                return (core::ptr::null_mut::<core::ffi::c_void>() as *mut infra_cp_stats_event);
            }
            bmiss_event = (*(r#priv)).bmiss_infra_cp_stats;
            (info).request_cookie = cookie;
            (info).stats_id = (((4 as i32)) as u32);
            (info).action = (0 as u32);
            (info).infra_cp_stats_resp_cb = Some(infra_cp_stats_bmiss_response_cb);
            (info).num_pdev_ids = (0 as u32);
            (info).num_vdev_ids = (((1 as i32)) as u32);
            (*((((&raw mut (info).vdev_id)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((wlan_vdev_get_id(vdev)) as u32);
            (info).num_mac_addr_list = (((1 as i32)) as u32);
            (info).num_pdev_ids = (0 as u32);
            qdf_mem_copy((((((((((&raw mut (info).peer_mac_addr)) as *mut [u8; 6])).wrapping_offset(((0 as i32)) as isize))) as *mut [u8; 6])) as *mut core::ffi::c_void), ((mac) as *const core::ffi::c_void), (((6 as i32)) as u32));
            status = ucfg_infra_cp_stats_register_resp_cb(wlan_vdev_get_psoc(vdev), (((&raw mut (info))) as *mut infra_cp_stats_cmd_info));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register resp callback: %d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_mc_bmiss_get_infra_cp_stats\0".as_ptr()) as *const u8), status);
                (*(errno)) = qdf_status_to_os_return(status);
                break '__lbl_free_stats;
            }
            status = ucfg_send_infra_cp_stats_request(vdev, (((&raw mut (info))) as *mut infra_cp_stats_cmd_info));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send bmiss stats request status: %d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_mc_bmiss_get_infra_cp_stats\0".as_ptr()) as *const u8), status);
                (*(errno)) = qdf_status_to_os_return(status);
                break '__lbl_get_bmiss_stats_fail;
            }
            (*(errno)) = osif_request_wait_for_response(request);
            if ((*(errno))) != 0 {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wait failed or timed out ret: %d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_mc_bmiss_get_infra_cp_stats\0".as_ptr()) as *const u8), (*(errno)));
                break '__lbl_get_bmiss_stats_fail;
            }
            (*(out)).request_id = (*(r#priv)).request_id;
            (*((*(out)).bmiss_infra_cp_stats)).num_pre_bmiss = (*(bmiss_event)).num_pre_bmiss;
            (*((*(out)).bmiss_infra_cp_stats)).num_pre_bmiss = (*(bmiss_event)).num_pre_bmiss;
            {
                idx = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                    if !(((idx) < ((10 as i32)))) { break '__kf_loop_1; }
                    ((*((((&raw mut (*((*(out)).bmiss_infra_cp_stats)).rssi_samples)) as *mut bmiss_stats_rssi_samples)).wrapping_offset((idx) as isize))).rssi = ((*((((&raw mut (*(bmiss_event)).rssi_samples)) as *mut bmiss_stats_rssi_samples)).wrapping_offset((idx) as isize))).rssi;
                    ((*((((&raw mut (*((*(out)).bmiss_infra_cp_stats)).rssi_samples)) as *mut bmiss_stats_rssi_samples)).wrapping_offset((idx) as isize))).sample_time = ((*((((&raw mut (*(bmiss_event)).rssi_samples)) as *mut bmiss_stats_rssi_samples)).wrapping_offset((idx) as isize))).sample_time;
                }
            }
            (*((*(out)).bmiss_infra_cp_stats)).rssi_sample_curr_index = (*(bmiss_event)).rssi_sample_curr_index;
            (*((*(out)).bmiss_infra_cp_stats)).num_first_bmiss = (*(bmiss_event)).num_first_bmiss;
            (*((*(out)).bmiss_infra_cp_stats)).num_null_sent_in_first_bmiss = (*(bmiss_event)).num_null_sent_in_first_bmiss;
            (*((*(out)).bmiss_infra_cp_stats)).num_null_failed_in_first_bmiss = (*(bmiss_event)).num_null_failed_in_first_bmiss;
            (*((*(out)).bmiss_infra_cp_stats)).num_null_sent_in_final_bmiss = (*(bmiss_event)).num_null_sent_in_final_bmiss;
            (*((*(out)).bmiss_infra_cp_stats)).num_null_failed_in_final_bmiss = (*(bmiss_event)).num_null_failed_in_final_bmiss;
            ((*((*(out)).bmiss_infra_cp_stats)).cons_bmiss_stats).num_of_bmiss_sequences = ((*(bmiss_event)).cons_bmiss_stats).num_of_bmiss_sequences;
            ((*((*(out)).bmiss_infra_cp_stats)).cons_bmiss_stats).num_bitmask_wraparound = ((*(bmiss_event)).cons_bmiss_stats).num_bitmask_wraparound;
            ((*((*(out)).bmiss_infra_cp_stats)).cons_bmiss_stats).num_bcn_hist_lost = ((*(bmiss_event)).cons_bmiss_stats).num_bcn_hist_lost;
            qdf_mem_copy((((((&raw mut (*((*(out)).bmiss_infra_cp_stats)).peer_macaddr)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), ((mac) as *const core::ffi::c_void), (((6 as i32)) as u32));
            osif_request_put(request);
            status = ucfg_infra_cp_stats_deregister_resp_cb(wlan_vdev_get_psoc(vdev));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to deregister resp callback: %d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_mc_bmiss_get_infra_cp_stats\0".as_ptr()) as *const u8), status);
            }
            __qdf_trace_noop((((72 as i32)) as u32), ((b"Exit\0".as_ptr()) as *const u8));
            return out;
        } // label: get_bmiss_stats_fail
        status = ucfg_infra_cp_stats_deregister_resp_cb(wlan_vdev_get_psoc(vdev));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to deregister resp callback: %d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_mc_bmiss_get_infra_cp_stats\0".as_ptr()) as *const u8), status);
        }
    } // label: free_stats
    osif_request_put(request);
    wlan_cfg80211_mc_infra_cp_stats_free_stats_event(out);
    __qdf_trace_noop((((72 as i32)) as u32), ((b"Exit\0".as_ptr()) as *const u8));
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut infra_cp_stats_event);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut infra_cp_stats_event)
}

