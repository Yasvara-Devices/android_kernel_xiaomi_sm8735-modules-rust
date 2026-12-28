// ===========================================================================
// LAYER 1: Module Core Logic — os_if_dp
// Source: qcom/opensource/wlan/qcacld-3.0/os_if/dp/src/os_if_dp.c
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
    pub static dp_set_nud_stats_policy: [nla_policy; 4] = unsafe { { let mut __init: [nla_policy; 4] = core::mem::zeroed();
__init[1].r#type = (((6 as i32)) as u8);
__init[2].r#type = (((3 as i32)) as u8);
__init[3].r#type = (((8 as i32)) as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static dp_set_connectivity_check_stats: [nla_policy; 7] = unsafe { { let mut __init: [nla_policy; 7] = core::mem::zeroed();
__init[1].r#type = (((3 as i32)) as u8);
__init[2].r#type = (((10 as i32)) as u8);
__init[2].len = (((255 as i32)) as u16);
__init[3].r#type = (((3 as i32)) as u8);
__init[4].r#type = (((3 as i32)) as u8);
__init[5].r#type = (((3 as i32)) as u8);
__init[6].r#type = (((11 as i32)) as u8);
__init[6].len = (((16 as i32)) as u16);
__init } };
    pub static mut wlan_netevent_nb: notifier_block = unsafe { { let mut __init: notifier_block = core::mem::zeroed();
__init.notifier_call = Some(os_if_dp_nud_netevent_cb);
__init } };
    pub static mut dp_lpass_ssr_nb_params: osif_dp_lpass_ssr_nb_params = unsafe { { let mut __init: osif_dp_lpass_ssr_nb_params = core::mem::zeroed();
__init.dp_lpass_ssr_nb.notifier_call = Some(osif_dp_lpass_ssr_cb);
__init } };
}
pub use __globals::dp_set_nud_stats_policy;
pub use __globals::dp_set_connectivity_check_stats;
use __globals::wlan_netevent_nb;
use __globals::dp_lpass_ssr_nb_params;

// source line 164
unsafe extern "C" fn osif_dp_send_tcp_param_update_event(mut psoc: *mut wlan_objmgr_psoc, mut data: *mut wlan_tp_data, mut dir: u8) {
    let mut vendor_event: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut os_priv: *mut pdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_osif_priv);
    let mut event_len: u32 = 0 as u32;
    let mut tcp_limit_output: bool = false;
    let mut tcp_del_ack_ind_enabled: bool = false;
    let mut tcp_adv_win_scl_enabled: bool = false;
    let mut next_tp_level: u32 = 0 as u32;
    let mut index: u32 = 0 as u32;
    let mut tx_tp_data: *mut wlan_tx_tp_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_tx_tp_data);
    let mut rx_tp_data: *mut wlan_rx_tp_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_rx_tp_data);
    '__lbl_tcp_param_change_nla_failed: {
        tcp_limit_output = ((0 as i32)) != 0;
        tcp_del_ack_ind_enabled = ((0 as i32)) != 0;
        tcp_adv_win_scl_enabled = ((0 as i32)) != 0;
        next_tp_level = (0 as u32);
        index = (((35 as i32)) as u32);
        event_len = (((18 as u64)) as u32);
        pdev = wlan_objmgr_get_pdev_by_id(psoc, (0 as u8), (((97 as i32)) as u32));
        if (!(!(pdev).is_null())) {
            return;
        }
        os_priv = wlan_pdev_get_ospriv(pdev);
        if ((((dir) as i32)) == ((0 as i32))) {
            tx_tp_data = ((data) as *mut wlan_tx_tp_data);
            next_tp_level = (*(tx_tp_data)).level;
            if (*(tx_tp_data)).tcp_limit_output {
                { let __old = event_len; let __nv = __old.wrapping_add((((4u64)) as u32)); event_len = __nv; __nv };
                tcp_limit_output = ((1 as i32)) != 0;
            }
        } else {
            if ((((dir) as i32)) == ((1 as i32))) {
                rx_tp_data = ((data) as *mut wlan_rx_tp_data);
                next_tp_level = (*(rx_tp_data)).level;
                if ((((((*(rx_tp_data)).rx_tp_flags) as i32)) & ((1 as i32)))) != 0 {
                    { let __old = event_len; let __nv = __old.wrapping_add((((4u64)) as u32)); event_len = __nv; __nv };
                    tcp_del_ack_ind_enabled = ((1 as i32)) != 0;
                }
                if ((((((*(rx_tp_data)).rx_tp_flags) as i32)) & ((2 as i32)))) != 0 {
                    { let __old = event_len; let __nv = __old.wrapping_add((((4u64)) as u32)); event_len = __nv; __nv };
                    tcp_adv_win_scl_enabled = ((1 as i32)) != 0;
                }
            } else {
                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Direction [%d]\0".as_ptr()) as *const u8), ((b"osif_dp_send_tcp_param_update_event\0".as_ptr()) as *const u8), ((dir) as i32));
                wlan_objmgr_pdev_release_ref(pdev, (((97 as i32)) as u32));
                return;
            }
        }
        vendor_event = cfg80211_vendor_event_alloc((*(os_priv)).wiphy, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wireless_dev), ((event_len) as i32), ((index) as i32), (3264 as u32));
        if (!(!(vendor_event).is_null())) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_cfg80211_vendor_event_alloc failed\0".as_ptr()) as *const u8), ((b"osif_dp_send_tcp_param_update_event\0".as_ptr()) as *const u8));
            wlan_objmgr_pdev_release_ref(pdev, (((97 as i32)) as u32));
            return;
        }
        if (nla_put_u8(vendor_event, (1 as i32), dir)) != 0 {
            break '__lbl_tcp_param_change_nla_failed;
        }
        if (nla_put_u8(vendor_event, (2 as i32), (((if ((next_tp_level) == ((((1 as i32)) as u32))) { (0 as i32) } else { (2 as i32) })) as u8))) != 0 {
            break '__lbl_tcp_param_change_nla_failed;
        }
        if (((((tcp_limit_output) as i32)) != 0) && ((nla_put_u32(vendor_event, (3 as i32), (((if ((next_tp_level) == ((((1 as i32)) as u32))) { (506072 as i32) } else { (4048579 as i32) })) as u32))) != 0)) {
            break '__lbl_tcp_param_change_nla_failed;
        }
        if (((((tcp_del_ack_ind_enabled) as i32)) != 0) && ((nla_put_u32(vendor_event, (5 as i32), (((if ((next_tp_level) == ((((1 as i32)) as u32))) { (0 as i32) } else { (20 as i32) })) as u32))) != 0)) {
            break '__lbl_tcp_param_change_nla_failed;
        }
        if (((((tcp_adv_win_scl_enabled) as i32)) != 0) && ((nla_put_u32(vendor_event, (4 as i32), (((if ((next_tp_level) == ((((1 as i32)) as u32))) { (2 as i32) } else { (1 as i32) })) as u32))) != 0)) {
            break '__lbl_tcp_param_change_nla_failed;
        }
        cfg80211_vendor_event(vendor_event, (3264 as u32));
        wlan_objmgr_pdev_release_ref(pdev, (((97 as i32)) as u32));
        return;
    } // label: tcp_param_change_nla_failed
    wlan_objmgr_pdev_release_ref(pdev, (((97 as i32)) as u32));
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_put api failed\0".as_ptr()) as *const u8), ((b"osif_dp_send_tcp_param_update_event\0".as_ptr()) as *const u8));
    kfree_skb(vendor_event);
}

// source line 291
unsafe extern "C" fn osif_dp_get_net_dev_from_vdev(mut vdev: *mut wlan_objmgr_vdev, mut out_net_dev: *mut *mut net_device) -> i32 {
    let mut r#priv: *mut vdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_osif_priv);
    if (!(!(vdev).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    r#priv = wlan_vdev_get_ospriv(vdev);
    if (((((!(!(r#priv).is_null()))) || ((!(!((*(r#priv)).wdev).is_null()))))) || ((!(!((*((*(r#priv)).wdev)).netdev).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(out_net_dev)) = (*((*(r#priv)).wdev)).netdev;
    return (0 as i32);
}

// source line 316
unsafe extern "C" fn osif_dp_process_mic_error(mut info: *mut dp_mic_error_info, mut vdev: *mut wlan_objmgr_vdev) {
    let mut dev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut errno: i32 = osif_dp_get_net_dev_from_vdev(vdev, (((&raw mut (dev))) as *mut *mut net_device));
    if (errno) != 0 {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get netdev\0".as_ptr()) as *const u8), ((b"osif_dp_process_mic_error\0".as_ptr()) as *const u8));
        return;
    }
    if (__osif_vdev_sync_op_start(dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"osif_dp_process_mic_error\0".as_ptr()) as *const u8))) != 0 {
        return;
    }
    cfg80211_michael_mic_failure(dev, (((((((&raw mut (*(info)).ta_mac_addr)) as *mut qdf_mac_addr)) as *mut u8)) as *const u8), (((if ((((*(info)).multicast) as i32)) != 0 { (0 as i32) } else { (1 as i32) })) as u32), (((*(info)).key_id) as i32), (((((&raw mut (*(info)).tsc)) as *mut u8)) as *const u8), (3264 as u32));
    __osif_vdev_sync_op_stop(vdev_sync, ((b"osif_dp_process_mic_error\0".as_ptr()) as *const u8));
}

// source line 351
unsafe extern "C" fn osif_dp_get_arp_stats_event_handler(mut psoc: *mut wlan_objmgr_psoc, mut rsp: *mut dp_rsp_stats) {
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut context: *mut core::ffi::c_void = ucfg_dp_get_arp_request_ctx(psoc);
    if (!(!(context).is_null())) {
        return;
    }
    request = osif_request_get(context);
    if (!(!(request).is_null())) {
        return;
    }
    ucfg_dp_get_arp_stats_event_handler(psoc, rsp);
    osif_request_complete(request);
    osif_request_put(request);
}

// source line 378
#[inline(always)]
unsafe extern "C" fn nud_state_osif_to_dp(mut curr_state: u8) -> u32 {
    match ((((curr_state) as i32)) as i128) {
        0 => '__kf_sw_1: {
            return (0 as u32);
        },
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        8 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        16 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        32 => '__kf_sw_1: {
            return (((6 as i32)) as u32);
        },
        64 => '__kf_sw_1: {
            return (((7 as i32)) as u32);
        },
        128 => '__kf_sw_1: {
            return (((8 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (((9 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 410
unsafe extern "C" fn os_if_dp_nud_stats_info(mut vdev: *mut wlan_objmgr_vdev) {
    let mut txq: *mut netdev_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut netdev_queue);
    let mut net_dev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut i: i32 = (0 as i32);
    let mut errno: i32 = 0 as i32;
    errno = osif_dp_get_net_dev_from_vdev(vdev, (((&raw mut (net_dev))) as *mut *mut net_device));
    if (errno) != 0 {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get netdev\0".as_ptr()) as *const u8), ((b"os_if_dp_nud_stats_info\0".as_ptr()) as *const u8));
        return;
    }
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: carrier state: %d\0".as_ptr()) as *const u8), ((b"os_if_dp_nud_stats_info\0".as_ptr()) as *const u8), ((netif_carrier_ok(((net_dev) as *const net_device))) as i32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((17 as i32)))) { break '__kf_loop_1; }
            txq = netdev_get_tx_queue(((net_dev) as *const net_device), ((i) as u32));
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Queue: %d status: %d txq->trans_start: %lu\0".as_ptr()) as *const u8), ((b"os_if_dp_nud_stats_info\0".as_ptr()) as *const u8), i, ((netif_tx_queue_stopped(((txq) as *const netdev_queue))) as i32), (*(txq)).trans_start);
        }
    }
}

// source line 440
unsafe extern "C" fn os_if_dp_nud_netevent_cb(mut nb: *mut notifier_block, mut event: u64, mut data: *mut core::ffi::c_void) -> i32 {
    let mut neighbor: *mut neighbour = ((data) as *mut neighbour);
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut netdev: *const net_device = (((*(neighbor)).dev) as *const net_device);
    let mut errno: i32 = __osif_vdev_sync_op_start((*(neighbor)).dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"os_if_dp_nud_netevent_cb\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    match ((event) as i128) {
        1 => '__kf_sw_1: {
            ucfg_dp_nud_event((((*(netdev)).dev_addr) as *mut qdf_mac_addr), (((((((((&raw mut (*(neighbor)).ha)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut qdf_mac_addr), ((nud_state_osif_to_dp((*(neighbor)).nud_state)) as u8));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    __osif_vdev_sync_op_stop(vdev_sync, ((b"os_if_dp_nud_netevent_cb\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 472
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_dp_nud_register_netevent_notifier(mut psoc: *mut wlan_objmgr_psoc) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (ucfg_dp_nud_tracking_enabled(psoc)) != 0 {
        ret = register_netevent_notifier((((&raw mut (wlan_netevent_nb))) as *mut notifier_block));
        if (!((ret) != 0)) {
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Registered netevent notifier\0".as_ptr()) as *const u8), ((b"osif_dp_nud_register_netevent_notifier\0".as_ptr()) as *const u8));
        }
    }
    return ret;
}

// source line 484
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_dp_nud_unregister_netevent_notifier(mut psoc: *mut wlan_objmgr_psoc) {
    let mut ret: i32 = (0 as i32);
    if (ucfg_dp_nud_tracking_enabled(psoc)) != 0 {
        ret = unregister_netevent_notifier((((&raw mut (wlan_netevent_nb))) as *mut notifier_block));
        if (!((ret) != 0)) {
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Unregistered netevent notifier\0".as_ptr()) as *const u8), ((b"osif_dp_nud_unregister_netevent_notifier\0".as_ptr()) as *const u8));
        }
    }
}

// source line 516
#[inline(always)]
unsafe extern "C" fn dp_dns_unmake_name_query(mut name: *mut u8) -> *mut u8 {
    let mut p: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u32 = 0 as u32;
    p = name;
    '__kf_loop_1: while ({ let __v: u32 = (((*(p))) as u32); len = __v; __v }) != 0 {
        (*({ let __old = p; let __nv = (__old).wrapping_offset(1); p = __nv; __old })) = (((46 as i32)) as u8);
        { let __old = p; let __nv = __old.wrapping_offset((len) as isize); p = __nv; __nv };
    }
    return (name).wrapping_offset(((1 as i32)) as isize);
}

// source line 541
unsafe extern "C" fn dp_dns_make_name_query(mut string: *const u8, mut buf: *mut u8, mut len: u8) -> *mut u8 {
    let mut length_byte: *mut u8 = { let __old = buf; let __nv = (__old).wrapping_offset(1); buf = __nv; __old };
    let mut c: u8 = 0 as u8;
    if ((*(string).wrapping_offset((((((len) as i32)).wrapping_sub((1 as i32)))) as isize))) != 0 {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DNS name is not null terminated\0".as_ptr()) as *const u8), ((b"dp_dns_make_name_query\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    '__kf_loop_1: while ({ let __v: u8 = (*({ let __old = string; let __nv = (__old).wrapping_offset(1); string = __nv; __old })); c = __v; __v }) != 0 {
        if ((((c) as i32)) == ((46 as i32))) {
            (*(length_byte)) = ((((((((((buf) as usize as isize).wrapping_sub((length_byte) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)).wrapping_sub((((1 as i32)) as i64)))) as u8);
            length_byte = buf;
        }
        (*({ let __old = buf; let __nv = (__old).wrapping_offset(1); buf = __nv; __old })) = c;
    }
    (*(length_byte)) = ((((((((((buf) as usize as isize).wrapping_sub((length_byte) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)).wrapping_sub((((1 as i32)) as i64)))) as u8);
    (*({ let __old = buf; let __nv = (__old).wrapping_offset(1); buf = __nv; __old })) = (0 as u8);
    return buf;
}

// source line 574
unsafe extern "C" fn osif_dp_set_clear_connectivity_check_stats_info(mut vdev: *mut wlan_objmgr_vdev, mut arp_stats_params: *mut dp_set_arp_stats_params, mut tb: *mut *mut nlattr, mut is_set_stats: bool) -> i32 {
    let mut tb2: [*mut nlattr; 7] = core::mem::zeroed::<[*mut nlattr; 7]>();
    let mut curr_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut err: i32 = 0 as i32;
    let mut pkt_bitmap: u32 = 0 as u32;
    let mut rem: i32 = 0 as i32;
    let mut dns_payload: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
    let mut pkt_type_bitmap: u32 = 0 as u32;
    let mut domain_name: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    '__lbl_end: {
        curr_attr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
        err = (0 as i32);
        pkt_type_bitmap = ucfg_dp_get_pkt_type_bitmap_value(vdev);
        {
            { { let __v: *mut nlattr = ((nla_data((((*(tb).wrapping_offset(((3 as i32)) as isize))) as *const nlattr))) as *mut nlattr); curr_attr = __v; __v }; { let __v: i32 = ((nla_len((((*(tb).wrapping_offset(((3 as i32)) as isize))) as *const nlattr))) as i32); rem = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut nlattr = nla_next(((curr_attr) as *const nlattr), (((&raw mut (rem))) as *mut i32)); curr_attr = __v; __v }; }
                if !((nla_ok(((curr_attr) as *const nlattr), rem)) != 0) { break '__kf_loop_1; }
                if (wlan_cfg80211_nla_parse((((&raw mut (tb2))) as *mut *mut nlattr), (6 as i32), ((nla_data(((curr_attr) as *const nlattr))) as *const nlattr), ((nla_len(((curr_attr) as *const nlattr))) as i32), (((&raw const (dp_set_connectivity_check_stats))) as *const nla_policy))) != 0 {
                    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_parse failed\0".as_ptr()) as *const u8), ((b"osif_dp_set_clear_connectivity_check_stats_info\0".as_ptr()) as *const u8));
                    err = ((22 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                if !((*((((&raw mut (tb2))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))).is_null() {
                    pkt_bitmap = nla_get_u32((((*((((&raw mut (tb2))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))) as *const nlattr));
                    if (!((pkt_bitmap) != 0)) {
                        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pkt tracking bitmap is empty\0".as_ptr()) as *const u8), ((b"osif_dp_set_clear_connectivity_check_stats_info\0".as_ptr()) as *const u8));
                        err = ((22 as i32)).wrapping_neg();
                        break '__lbl_end;
                    }
                    if is_set_stats {
                        (*(arp_stats_params)).pkt_type_bitmap = pkt_bitmap;
                        (*(arp_stats_params)).flag = (((1 as i32)) as u8);
                        { let __old = pkt_type_bitmap; let __nv = (__old | ((*(arp_stats_params)).pkt_type_bitmap)); pkt_type_bitmap = __nv; __nv };
                        ucfg_dp_set_pkt_type_bitmap_value(vdev, pkt_type_bitmap);
                        if (((pkt_bitmap) & ((((1 as i32)) as u32)))) != 0 {
                            if (!(!((*(tb).wrapping_offset(((2 as i32)) as isize))).is_null())) {
                                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: GW ipv4 address is not present\0".as_ptr()) as *const u8), ((b"osif_dp_set_clear_connectivity_check_stats_info\0".as_ptr()) as *const u8));
                                err = ((22 as i32)).wrapping_neg();
                                break '__lbl_end;
                            }
                            (*(arp_stats_params)).ip_addr = nla_get_u32((((*(tb).wrapping_offset(((2 as i32)) as isize))) as *const nlattr));
                            (*(arp_stats_params)).pkt_type = (((1 as i32)) as u8);
                            ucfg_dp_set_track_arp_ip_value(vdev, (*(arp_stats_params)).ip_addr);
                        }
                        if (((pkt_bitmap) & ((((2 as i32)) as u32)))) != 0 {
                            if (!(!((*((((&raw mut (tb2))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))).is_null())) {
                                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DNS domain id is not present\0".as_ptr()) as *const u8), ((b"osif_dp_set_clear_connectivity_check_stats_info\0".as_ptr()) as *const u8));
                                err = ((22 as i32)).wrapping_neg();
                                break '__lbl_end;
                            }
                            domain_name = ((nla_data((((*((((&raw mut (tb2))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))) as *const nlattr))) as *mut u8);
                            ucfg_dp_set_track_dns_domain_len_value(vdev, ((nla_len((((*((((&raw mut (tb2))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))) as *const nlattr))) as u32));
                            ucfg_dp_get_dns_payload_value(vdev, (((&raw mut (dns_payload))) as *mut u8));
                            if (!(!(dp_dns_make_name_query(((domain_name) as *const u8), (((&raw mut (dns_payload))) as *mut u8), ((ucfg_dp_get_track_dns_domain_len_value(vdev)) as u8))).is_null())) {
                                ucfg_dp_set_track_dns_domain_len_value(vdev, (0 as u32));
                            }
                            { let __lp = ((&raw mut (*(arp_stats_params)).pkt_type_bitmap)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((2 as i32)))) as u32))); *__lp = __nv; __nv };
                        }
                        if (((pkt_bitmap) & ((((4 as i32)) as u32)))) != 0 {
                            if (((!(!((*((((&raw mut (tb2))) as *mut *mut nlattr)).wrapping_offset(((3 as i32)) as isize))).is_null()))) || ((!(!((*((((&raw mut (tb2))) as *mut *mut nlattr)).wrapping_offset(((4 as i32)) as isize))).is_null())))) {
                                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Source/Dest port is not present\0".as_ptr()) as *const u8), ((b"osif_dp_set_clear_connectivity_check_stats_info\0".as_ptr()) as *const u8));
                                err = ((22 as i32)).wrapping_neg();
                                break '__lbl_end;
                            }
                            (*(arp_stats_params)).tcp_src_port = nla_get_u32((((*((((&raw mut (tb2))) as *mut *mut nlattr)).wrapping_offset(((3 as i32)) as isize))) as *const nlattr));
                            (*(arp_stats_params)).tcp_dst_port = nla_get_u32((((*((((&raw mut (tb2))) as *mut *mut nlattr)).wrapping_offset(((4 as i32)) as isize))) as *const nlattr));
                            ucfg_dp_set_track_src_port_value(vdev, (*(arp_stats_params)).tcp_src_port);
                            ucfg_dp_set_track_dest_port_value(vdev, (*(arp_stats_params)).tcp_dst_port);
                        }
                        if (((pkt_bitmap) & ((((8 as i32)) as u32)))) != 0 {
                            if (!(!((*((((&raw mut (tb2))) as *mut *mut nlattr)).wrapping_offset(((5 as i32)) as isize))).is_null())) {
                                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: destination ipv4 address to track ping packets is not present\0".as_ptr()) as *const u8), ((b"osif_dp_set_clear_connectivity_check_stats_info\0".as_ptr()) as *const u8));
                                err = ((22 as i32)).wrapping_neg();
                                break '__lbl_end;
                            }
                            (*(arp_stats_params)).icmp_ipv4 = nla_get_u32((((*((((&raw mut (tb2))) as *mut *mut nlattr)).wrapping_offset(((5 as i32)) as isize))) as *const nlattr));
                            ucfg_dp_set_track_dest_ipv4_value(vdev, (*(arp_stats_params)).icmp_ipv4);
                        }
                    } else {
                        (*(arp_stats_params)).pkt_type_bitmap = pkt_bitmap;
                        (*(arp_stats_params)).flag = (0 as u8);
                        { let __old = pkt_type_bitmap; let __nv = (__old & ((!((*(arp_stats_params)).pkt_type_bitmap)))); pkt_type_bitmap = __nv; __nv };
                        ucfg_dp_set_pkt_type_bitmap_value(vdev, pkt_type_bitmap);
                        if (((pkt_bitmap) & ((((1 as i32)) as u32)))) != 0 {
                            (*(arp_stats_params)).pkt_type = (((1 as i32)) as u8);
                            ucfg_dp_clear_arp_stats(vdev);
                            ucfg_dp_set_track_arp_ip_value(vdev, (0 as u32));
                        }
                        if (((pkt_bitmap) & ((((2 as i32)) as u32)))) != 0 {
                            { let __lp = ((&raw mut (*(arp_stats_params)).pkt_type_bitmap)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((2 as i32)))) as u32))); *__lp = __nv; __nv };
                            ucfg_dp_clear_dns_stats(vdev);
                            ucfg_dp_clear_dns_payload_value(vdev);
                            ucfg_dp_set_track_dns_domain_len_value(vdev, (0 as u32));
                        }
                        if (((pkt_bitmap) & ((((4 as i32)) as u32)))) != 0 {
                            ucfg_dp_clear_tcp_stats(vdev);
                            ucfg_dp_set_track_src_port_value(vdev, (0 as u32));
                            ucfg_dp_set_track_dest_port_value(vdev, (0 as u32));
                        }
                        if (((pkt_bitmap) & ((((8 as i32)) as u32)))) != 0 {
                            ucfg_dp_clear_icmpv4_stats(vdev);
                            ucfg_dp_set_track_dest_ipv4_value(vdev, (0 as u32));
                        }
                    }
                } else {
                    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: stats list empty\0".as_ptr()) as *const u8), ((b"osif_dp_set_clear_connectivity_check_stats_info\0".as_ptr()) as *const u8));
                    err = ((22 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
            }
        }
    } // label: end
    return err;
    0 as i32
}

// source line 745
unsafe extern "C" fn osif_dp_populate_dns_stats_info(mut vdev: *mut wlan_objmgr_vdev, mut skb: *mut sk_buff) -> i32 {
    let mut dns_query: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut track_dns_domain_len: u32 = 0 as u32;
    let mut dns_stats: *mut dp_dns_stats = ucfg_dp_get_dns_stats(vdev);
    if (!(!(dns_stats).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DNS stats\0".as_ptr()) as *const u8), ((b"osif_dp_populate_dns_stats_info\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    track_dns_domain_len = ucfg_dp_get_track_dns_domain_len_value(vdev);
    dns_query = ((__qdf_mem_malloc(((((track_dns_domain_len).wrapping_add((((1 as i32)) as u32)))) as u64), ((b"osif_dp_populate_dns_stats_info\0".as_ptr()) as *const u8), (((758 as i32)) as u32))) as *mut u8);
    if (!(!(dns_query).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    ucfg_dp_get_dns_payload_value(vdev, dns_query);
    if (((((((((((((((((nla_put_u16(skb, (1 as i32), (((2 as i32)) as u16))) != 0) || ((nla_put(skb, (2 as i32), ((track_dns_domain_len) as i32), ((dp_dns_unmake_name_query(dns_query)) as *const core::ffi::c_void))) != 0))) || ((nla_put_u16(skb, (7 as i32), (*(dns_stats)).tx_dns_req_count)) != 0))) || ((nla_put_u16(skb, (8 as i32), (*(dns_stats)).tx_host_fw_sent)) != 0))) || ((nla_put_u16(skb, (9 as i32), (*(dns_stats)).tx_host_fw_sent)) != 0))) || ((nla_put_u16(skb, (10 as i32), (*(dns_stats)).tx_ack_cnt)) != 0))) || ((nla_put_u16(skb, (12 as i32), (*(dns_stats)).rx_dns_rsp_count)) != 0))) || ((nla_put_u16(skb, (13 as i32), (*(dns_stats)).rx_delivered)) != 0))) || ((nla_put_u16(skb, (14 as i32), (*(dns_stats)).rx_host_drop)) != 0)) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla put fail\0".as_ptr()) as *const u8), ((b"osif_dp_populate_dns_stats_info\0".as_ptr()) as *const u8));
        __qdf_mem_free(((dns_query) as *mut core::ffi::c_void));
        kfree_skb(skb);
        return ((22 as i32)).wrapping_neg();
    }
    __qdf_mem_free(((dns_query) as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 800
unsafe extern "C" fn osif_dp_populate_tcp_stats_info(mut vdev: *mut wlan_objmgr_vdev, mut skb: *mut sk_buff, mut pkt_type: u8) -> i32 {
    let mut track_src_port: u32 = ucfg_dp_get_track_src_port_value(vdev);
    let mut track_dest_port: u32 = ucfg_dp_get_track_dest_port_value(vdev);
    let mut tcp_stats: *mut dp_tcp_stats = ucfg_dp_get_tcp_stats(vdev);
    if (!(!(tcp_stats).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get TCP stats\0".as_ptr()) as *const u8), ((b"osif_dp_populate_tcp_stats_info\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    match ((((pkt_type) as i32)) as i128) {
        32 => '__kf_sw_1: {
            if (((((((((((((nla_put_u16(skb, (1 as i32), (((32 as i32)) as u16))) != 0) || ((nla_put_u16(skb, (3 as i32), ((track_src_port) as u16))) != 0))) || ((nla_put_u16(skb, (4 as i32), ((track_dest_port) as u16))) != 0))) || ((nla_put_u16(skb, (7 as i32), (*(tcp_stats)).tx_tcp_syn_count)) != 0))) || ((nla_put_u16(skb, (8 as i32), (*(tcp_stats)).tx_tcp_syn_host_fw_sent)) != 0))) || ((nla_put_u16(skb, (9 as i32), (*(tcp_stats)).tx_tcp_syn_host_fw_sent)) != 0))) || ((nla_put_u16(skb, (10 as i32), (*(tcp_stats)).tx_tcp_syn_ack_cnt)) != 0)) {
                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla put fail\0".as_ptr()) as *const u8), ((b"osif_dp_populate_tcp_stats_info\0".as_ptr()) as *const u8));
                kfree_skb(skb);
                return ((22 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        64 => '__kf_sw_1: {
            if (((((((((((((nla_put_u16(skb, (1 as i32), (((64 as i32)) as u16))) != 0) || ((nla_put_u16(skb, (3 as i32), ((track_src_port) as u16))) != 0))) || ((nla_put_u16(skb, (4 as i32), ((track_dest_port) as u16))) != 0))) || ((nla_put_u16(skb, (11 as i32), (*(tcp_stats)).rx_fw_cnt)) != 0))) || ((nla_put_u16(skb, (12 as i32), (*(tcp_stats)).rx_tcp_syn_ack_count)) != 0))) || ((nla_put_u16(skb, (13 as i32), (*(tcp_stats)).rx_delivered)) != 0))) || ((nla_put_u16(skb, (14 as i32), (*(tcp_stats)).rx_host_drop)) != 0)) {
                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla put fail\0".as_ptr()) as *const u8), ((b"osif_dp_populate_tcp_stats_info\0".as_ptr()) as *const u8));
                kfree_skb(skb);
                return ((22 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        128 => '__kf_sw_1: {
            if (((((((((((((nla_put_u16(skb, (1 as i32), (((128 as i32)) as u16))) != 0) || ((nla_put_u16(skb, (3 as i32), ((track_src_port) as u16))) != 0))) || ((nla_put_u16(skb, (4 as i32), ((track_dest_port) as u16))) != 0))) || ((nla_put_u16(skb, (7 as i32), (*(tcp_stats)).tx_tcp_ack_count)) != 0))) || ((nla_put_u16(skb, (8 as i32), (*(tcp_stats)).tx_tcp_ack_host_fw_sent)) != 0))) || ((nla_put_u16(skb, (9 as i32), (*(tcp_stats)).tx_tcp_ack_host_fw_sent)) != 0))) || ((nla_put_u16(skb, (10 as i32), (*(tcp_stats)).tx_tcp_ack_ack_cnt)) != 0)) {
                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla put fail\0".as_ptr()) as *const u8), ((b"osif_dp_populate_tcp_stats_info\0".as_ptr()) as *const u8));
                kfree_skb(skb);
                return ((22 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return (0 as i32);
}

// source line 892
unsafe extern "C" fn osif_dp_populate_icmpv4_stats_info(mut vdev: *mut wlan_objmgr_vdev, mut skb: *mut sk_buff) -> i32 {
    let mut icmpv4_stats: *mut dp_icmpv4_stats = ucfg_dp_get_icmpv4_stats(vdev);
    let mut track_dest_ipv4: u32 = ucfg_dp_get_track_dest_ipv4_value(vdev);
    if (!(!(icmpv4_stats).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get ICMP stats\0".as_ptr()) as *const u8), ((b"osif_dp_populate_icmpv4_stats_info\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (((((((((((((((((((nla_put_u16(skb, (1 as i32), (((8 as i32)) as u16))) != 0) || ((nla_put_u32(skb, (5 as i32), track_dest_ipv4)) != 0))) || ((nla_put_u16(skb, (7 as i32), (*(icmpv4_stats)).tx_icmpv4_req_count)) != 0))) || ((nla_put_u16(skb, (8 as i32), (*(icmpv4_stats)).tx_host_fw_sent)) != 0))) || ((nla_put_u16(skb, (9 as i32), (*(icmpv4_stats)).tx_host_fw_sent)) != 0))) || ((nla_put_u16(skb, (10 as i32), (*(icmpv4_stats)).tx_ack_cnt)) != 0))) || ((nla_put_u16(skb, (11 as i32), (*(icmpv4_stats)).rx_fw_cnt)) != 0))) || ((nla_put_u16(skb, (12 as i32), (*(icmpv4_stats)).rx_icmpv4_rsp_count)) != 0))) || ((nla_put_u16(skb, (13 as i32), (*(icmpv4_stats)).rx_delivered)) != 0))) || ((nla_put_u16(skb, (14 as i32), (*(icmpv4_stats)).rx_host_drop)) != 0)) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla put fail\0".as_ptr()) as *const u8), ((b"osif_dp_populate_icmpv4_stats_info\0".as_ptr()) as *const u8));
        kfree_skb(skb);
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 940
unsafe extern "C" fn osif_dp_populate_connectivity_check_stats_info(mut vdev: *mut wlan_objmgr_vdev, mut skb: *mut sk_buff) -> i32 {
    let mut connect_stats: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut connect_info: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut count: u32 = 0 as u32;
    let mut pkt_type_bitmap: u32 = 0 as u32;
    '__lbl_put_attr_fail: {
        count = (0 as u32);
        pkt_type_bitmap = ucfg_dp_get_pkt_type_bitmap_value(vdev);
        connect_stats = nla_nest_start(skb, (11 as i32));
        if (!(!(connect_stats).is_null())) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_nest_start failed\0".as_ptr()) as *const u8), ((b"osif_dp_populate_connectivity_check_stats_info\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        if (((pkt_type_bitmap) & ((((2 as i32)) as u32)))) != 0 {
            connect_info = nla_nest_start(skb, ((count) as i32));
            if (!(!(connect_info).is_null())) {
                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_nest_start failed count %u\0".as_ptr()) as *const u8), ((b"osif_dp_populate_connectivity_check_stats_info\0".as_ptr()) as *const u8), count);
                return ((22 as i32)).wrapping_neg();
            }
            if (osif_dp_populate_dns_stats_info(vdev, skb)) != 0 {
                break '__lbl_put_attr_fail;
            }
            nla_nest_end(skb, connect_info);
            { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
        }
        if (((pkt_type_bitmap) & ((((4 as i32)) as u32)))) != 0 {
            connect_info = nla_nest_start(skb, ((count) as i32));
            if (!(!(connect_info).is_null())) {
                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_nest_start failed count %u\0".as_ptr()) as *const u8), ((b"osif_dp_populate_connectivity_check_stats_info\0".as_ptr()) as *const u8), count);
                return ((22 as i32)).wrapping_neg();
            }
            if (osif_dp_populate_tcp_stats_info(vdev, skb, (((32 as i32)) as u8))) != 0 {
                break '__lbl_put_attr_fail;
            }
            nla_nest_end(skb, connect_info);
            { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
            connect_info = nla_nest_start(skb, ((count) as i32));
            if (!(!(connect_info).is_null())) {
                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_nest_start failed count %u\0".as_ptr()) as *const u8), ((b"osif_dp_populate_connectivity_check_stats_info\0".as_ptr()) as *const u8), count);
                return ((22 as i32)).wrapping_neg();
            }
            if (osif_dp_populate_tcp_stats_info(vdev, skb, (((64 as i32)) as u8))) != 0 {
                break '__lbl_put_attr_fail;
            }
            nla_nest_end(skb, connect_info);
            { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
            connect_info = nla_nest_start(skb, ((count) as i32));
            if (!(!(connect_info).is_null())) {
                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_nest_start failed count %u\0".as_ptr()) as *const u8), ((b"osif_dp_populate_connectivity_check_stats_info\0".as_ptr()) as *const u8), count);
                return ((22 as i32)).wrapping_neg();
            }
            if (osif_dp_populate_tcp_stats_info(vdev, skb, (((128 as i32)) as u8))) != 0 {
                break '__lbl_put_attr_fail;
            }
            nla_nest_end(skb, connect_info);
            { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
        }
        if (((pkt_type_bitmap) & ((((8 as i32)) as u32)))) != 0 {
            connect_info = nla_nest_start(skb, ((count) as i32));
            if (!(!(connect_info).is_null())) {
                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_nest_start failed count %u\0".as_ptr()) as *const u8), ((b"osif_dp_populate_connectivity_check_stats_info\0".as_ptr()) as *const u8), count);
                return ((22 as i32)).wrapping_neg();
            }
            if (osif_dp_populate_icmpv4_stats_info(vdev, skb)) != 0 {
                break '__lbl_put_attr_fail;
            }
            nla_nest_end(skb, connect_info);
            { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
        }
        nla_nest_end(skb, connect_stats);
        return (0 as i32);
    } // label: put_attr_fail
    qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: QCA_WLAN_VENDOR_ATTR put fail. count %u\0".as_ptr()) as *const u8), ((b"osif_dp_populate_connectivity_check_stats_info\0".as_ptr()) as *const u8), count);
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 1022
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_dp_get_nud_stats(mut wiphy: *mut wiphy, mut vdev: *mut wlan_objmgr_vdev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut err: i32 = 0 as i32;
    let mut arp_stats_params: dp_get_arp_stats_params = core::mem::zeroed::<dp_get_arp_stats_params>();
    let mut soc: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut pkt_type_bitmap: u32 = 0 as u32;
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut request: *mut osif_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
    let mut arp_stats: *mut dp_arp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_arp_stats);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    static params: osif_request_params = unsafe { { let mut __init: osif_request_params = core::mem::zeroed();
__init.priv_size = (0 as u32);
__init.timeout_ms = (((800 as i32)) as u32);
__init } };
    '__lbl_exit: {
        err = (0 as i32);
        soc = __cds_get_context((((71 as i32)) as u32), ((b"osif_dp_get_nud_stats\0".as_ptr()) as *const u8));
        pkt_type_bitmap = ucfg_dp_get_pkt_type_bitmap_value(vdev);
        request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_request);
        psoc = wlan_vdev_get_psoc(vdev);
        request = osif_request_alloc((((&raw const (params))) as *const osif_request_params));
        if (!(!(request).is_null())) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Request allocation failure\0".as_ptr()) as *const u8), ((b"osif_dp_get_nud_stats\0".as_ptr()) as *const u8));
            return ((12 as i32)).wrapping_neg();
        }
        ucfg_dp_set_nud_stats_cb(psoc, osif_request_cookie(request));
        (arp_stats_params).pkt_type = (((1 as i32)) as u8);
        (arp_stats_params).vdev_id = ((ucfg_dp_get_link_id(vdev)) as u32);
        if (((((((ucfg_dp_nud_fail_data_stall_evt_enabled()) as i32)) != 0) && ((!((ucfg_dp_nud_tracking_enabled(psoc)) != 0))))) && ((((pkt_type_bitmap) & ((((1 as i32)) as u32)))) != 0)) {
            qdf_trace_msg((((59 as i32)) as u32), (((2 as i32)) as u32), ((b"Data stall due to NUD failure\0".as_ptr()) as *const u8));
            cdp_post_data_stall_event(((soc) as *mut cdp_soc_t), (((3 as i32)) as u32), (((258 as i32)) as u32), (0 as u32), (((255 as i32)) as u32), (((2 as i32)) as u32));
        }
        if (((0 as u32)) != (ucfg_dp_req_get_arp_stats(psoc, (((&raw mut (arp_stats_params))) as *mut dp_get_arp_stats_params)))) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to sent ARP stats request\0".as_ptr()) as *const u8), ((b"osif_dp_get_nud_stats\0".as_ptr()) as *const u8));
            err = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        err = osif_request_wait_for_response(request);
        if (err) != 0 {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: timedout while retrieving NUD stats\0".as_ptr()) as *const u8), ((b"osif_dp_get_nud_stats\0".as_ptr()) as *const u8));
            err = ((110 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        arp_stats = ucfg_dp_get_arp_stats(vdev);
        if (!(!(arp_stats).is_null())) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get ARP stats\0".as_ptr()) as *const u8), ((b"osif_dp_get_nud_stats\0".as_ptr()) as *const u8));
            err = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        skb = cfg80211_vendor_cmd_alloc_reply_skb(wiphy, (800 as i32));
        if (!(!(skb).is_null())) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_cfg80211_vendor_cmd_alloc_reply_skb failed\0".as_ptr()) as *const u8), ((b"osif_dp_get_nud_stats\0".as_ptr()) as *const u8));
            err = ((12 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        if (((((((((((((((nla_put_u16(skb, (1 as i32), (*(arp_stats)).tx_arp_req_count)) != 0) || ((nla_put_u16(skb, (2 as i32), (*(arp_stats)).tx_host_fw_sent)) != 0))) || ((nla_put_u16(skb, (3 as i32), (*(arp_stats)).tx_host_fw_sent)) != 0))) || ((nla_put_u16(skb, (4 as i32), (*(arp_stats)).tx_ack_cnt)) != 0))) || ((nla_put_u16(skb, (5 as i32), (*(arp_stats)).rx_fw_cnt)) != 0))) || ((nla_put_u16(skb, (6 as i32), (*(arp_stats)).rx_arp_rsp_count)) != 0))) || ((nla_put_u16(skb, (7 as i32), (*(arp_stats)).rx_delivered)) != 0))) || ((nla_put_u16(skb, (8 as i32), (*(arp_stats)).rx_host_drop_reorder)) != 0)) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla put fail\0".as_ptr()) as *const u8), ((b"osif_dp_get_nud_stats\0".as_ptr()) as *const u8));
            kfree_skb(skb);
            err = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        if ucfg_dp_get_con_status_value(vdev) {
            nla_put_flag(skb, (9 as i32));
        }
        if ucfg_dp_get_dad_value(vdev) {
            nla_put_flag(skb, (10 as i32));
        }
        { let __old = pkt_type_bitmap; let __nv = (__old & ((((!((1 as i32)))) as u32))); pkt_type_bitmap = __nv; __nv };
        if (pkt_type_bitmap) != 0 {
            if (osif_dp_populate_connectivity_check_stats_info(vdev, skb)) != 0 {
                err = ((22 as i32)).wrapping_neg();
                break '__lbl_exit;
            }
        }
        cfg80211_vendor_cmd_reply(skb);
    } // label: exit
    ucfg_dp_clear_nud_stats_cb(psoc);
    osif_request_put(request);
    return err;
    0 as i32
}

// source line 1135
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_dp_set_nud_stats(mut wiphy: *mut wiphy, mut vdev: *mut wlan_objmgr_vdev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut tb: [*mut nlattr; 4] = core::mem::zeroed::<[*mut nlattr; 4]>();
    let mut psoc: *mut wlan_objmgr_psoc = wlan_vdev_get_psoc(vdev);
    let mut arp_stats_params: dp_set_arp_stats_params = { let mut __init: dp_set_arp_stats_params = core::mem::zeroed();
__init.vdev_id = (0 as u32);
__init };
    let mut pkt_type_bitmap: u32 = ucfg_dp_get_pkt_type_bitmap_value(vdev);
    let mut err: i32 = (0 as i32);
    err = wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (3 as i32), ((data) as *const nlattr), data_len, (((&raw const (dp_set_nud_stats_policy))) as *const nla_policy));
    if (err) != 0 {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STATS_SET_START ATTR\0".as_ptr()) as *const u8), ((b"osif_dp_set_nud_stats\0".as_ptr()) as *const u8));
        return err;
    }
    if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))).is_null() {
        if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((3 as i32)) as isize))).is_null() {
            err = osif_dp_set_clear_connectivity_check_stats_info(vdev, (((&raw mut (arp_stats_params))) as *mut dp_set_arp_stats_params), (((&raw mut (tb))) as *mut *mut nlattr), ((1 as i32)) != 0);
            if (err) != 0 {
                return ((22 as i32)).wrapping_neg();
            }
            if (!(((arp_stats_params).pkt_type_bitmap) != 0)) {
                return err;
            }
        } else {
            if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))).is_null())) {
                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STATS_SET_START CMD\0".as_ptr()) as *const u8), ((b"osif_dp_set_nud_stats\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            (arp_stats_params).pkt_type_bitmap = (((1 as i32)) as u32);
            { let __old = pkt_type_bitmap; let __nv = (__old | ((arp_stats_params).pkt_type_bitmap)); pkt_type_bitmap = __nv; __nv };
            ucfg_dp_set_pkt_type_bitmap_value(vdev, pkt_type_bitmap);
            (arp_stats_params).flag = (((1 as i32)) as u8);
            (arp_stats_params).ip_addr = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))) as *const nlattr));
            ucfg_dp_set_track_arp_ip_value(vdev, (arp_stats_params).ip_addr);
            (arp_stats_params).pkt_type = (((1 as i32)) as u8);
        }
    } else {
        if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((3 as i32)) as isize))).is_null() {
            err = osif_dp_set_clear_connectivity_check_stats_info(vdev, (((&raw mut (arp_stats_params))) as *mut dp_set_arp_stats_params), (((&raw mut (tb))) as *mut *mut nlattr), ((0 as i32)) != 0);
            if (err) != 0 {
                return ((22 as i32)).wrapping_neg();
            }
            if (!(((arp_stats_params).pkt_type_bitmap) != 0)) {
                return err;
            }
        } else {
            (arp_stats_params).pkt_type_bitmap = (((1 as i32)) as u32);
            { let __old = pkt_type_bitmap; let __nv = (__old & ((!((arp_stats_params).pkt_type_bitmap)))); pkt_type_bitmap = __nv; __nv };
            ucfg_dp_set_pkt_type_bitmap_value(vdev, pkt_type_bitmap);
            (arp_stats_params).flag = (0 as u8);
            ucfg_dp_clear_arp_stats(vdev);
            (arp_stats_params).pkt_type = (((1 as i32)) as u8);
        }
    }
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: STATS_SET_START Received flag %d!\0".as_ptr()) as *const u8), ((b"osif_dp_set_nud_stats\0".as_ptr()) as *const u8), (((arp_stats_params).flag) as i32));
    (arp_stats_params).vdev_id = ((ucfg_dp_get_link_id(vdev)) as u32);
    if (((0 as u32)) != (ucfg_dp_req_set_arp_stats(psoc, (((&raw mut (arp_stats_params))) as *mut dp_set_arp_stats_params)))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to set ARP stats!\0".as_ptr()) as *const u8), ((b"osif_dp_set_nud_stats\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    return err;
}

// source line 1234
unsafe extern "C" fn osif_dp_lpass_ssr_cb(mut nb: *mut notifier_block, mut event: u64, mut data: *mut core::ffi::c_void) -> i32 {
    let mut dp_lpass_ssr_nb_param: *mut osif_dp_lpass_ssr_nb_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_dp_lpass_ssr_nb_params);
    let mut notify_data: *mut qcom_ssr_notify_data = ((data) as *mut qcom_ssr_notify_data);
    let mut qdf_dev: *mut __qdf_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __qdf_device);
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut err: i32 = 0 as i32;
    dp_lpass_ssr_nb_param = { {
}
(((((((nb) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut osif_dp_lpass_ssr_nb_params) };
    qdf_dev = wlan_psoc_get_qdf_dev((*(dp_lpass_ssr_nb_param)).psoc);
    err = __osif_psoc_sync_op_start((*(qdf_dev)).dev, (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"osif_dp_lpass_ssr_cb\0".as_ptr()) as *const u8));
    if (err) != 0 {
        return (0 as i32);
    }
    match ((event) as i128) {
        2 => '__kf_sw_1: {
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: LPASS before shutdown event received - crashed:%u\0".as_ptr()) as *const u8), ((b"osif_dp_lpass_ssr_cb\0".as_ptr()) as *const u8), (((*(notify_data)).crashed) as i32));
            if (*(notify_data)).crashed {
                ucfg_dp_direct_link_handle_lpass_ssr_notif((*(dp_lpass_ssr_nb_param)).psoc);
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    __osif_psoc_sync_op_stop(psoc_sync, ((b"osif_dp_lpass_ssr_cb\0".as_ptr()) as *const u8));
    return (1 as i32);
}

// source line 1283
unsafe extern "C" fn osif_dp_register_lpass_ssr_notifier(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut ssr_notif_handle: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (dp_lpass_ssr_nb_params).psoc = psoc;
    ssr_notif_handle = qcom_register_ssr_notifier(((b"lpass\0".as_ptr()) as *const u8), (((&raw mut (dp_lpass_ssr_nb_params).dp_lpass_ssr_nb)) as *mut notifier_block));
    if IS_ERR_OR_NULL(((ssr_notif_handle) as *const core::ffi::c_void)) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: LPASS SSR notifier registration failed\0".as_ptr()) as *const u8), ((b"osif_dp_register_lpass_ssr_notifier\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return ucfg_dp_set_lpass_ssr_notif_hdl(psoc, ssr_notif_handle);
}

// source line 1312
unsafe extern "C" fn osif_dp_unregister_lpass_ssr_notifier(mut psoc: *mut wlan_objmgr_psoc) {
    let mut ssr_notif_handle: *mut core::ffi::c_void = ucfg_dp_get_lpass_ssr_notif_hdl(psoc);
    let mut ret: i32 = qcom_unregister_ssr_notifier(ssr_notif_handle, (((&raw mut (dp_lpass_ssr_nb_params).dp_lpass_ssr_nb)) as *mut notifier_block));
    if (ret) != 0 {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: LPASS SSR notifier unregister failed %d\0".as_ptr()) as *const u8), ((b"osif_dp_unregister_lpass_ssr_notifier\0".as_ptr()) as *const u8), ret);
    }
    (dp_lpass_ssr_nb_params).psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    ucfg_dp_set_lpass_ssr_notif_hdl(psoc, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 1335
#[inline(always)]
unsafe extern "C" fn osif_dp_register_direct_link_callbacks(mut cb_obj: *mut wlan_dp_psoc_callbacks) {
    (*(cb_obj)).dp_register_lpass_ssr_notifier = Some(osif_dp_register_lpass_ssr_notifier);
    (*(cb_obj)).dp_unregister_lpass_ssr_notifier = Some(osif_dp_unregister_lpass_ssr_notifier);
}

// source line 1367
unsafe extern "C" fn os_if_dp_register_event_handler(mut psoc: *mut wlan_objmgr_psoc) {
    let mut cb_obj: wlan_dp_psoc_nb_ops = { let mut __init: wlan_dp_psoc_nb_ops = core::mem::zeroed();
__init.osif_dp_get_arp_stats_evt = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_psoc, *mut dp_rsp_stats)>::None);
__init };
    (cb_obj).osif_dp_get_arp_stats_evt = Some(osif_dp_get_arp_stats_event_handler);
    ucfg_dp_register_event_handler(psoc, (((&raw mut (cb_obj))) as *mut wlan_dp_psoc_nb_ops));
}

// source line 1377
#[unsafe(no_mangle)]
pub unsafe extern "C" fn os_if_dp_register_hdd_callbacks(mut psoc: *mut wlan_objmgr_psoc, mut cb_obj: *mut wlan_dp_psoc_callbacks) {
    (*(cb_obj)).osif_dp_send_tcp_param_update_event = Some(osif_dp_send_tcp_param_update_event);
    (*(cb_obj)).os_if_dp_nud_stats_info = Some(os_if_dp_nud_stats_info);
    (*(cb_obj)).osif_dp_process_mic_error = Some(osif_dp_process_mic_error);
    os_if_dp_register_txrx_callbacks(cb_obj);
    osif_dp_register_direct_link_callbacks(cb_obj);
    osif_dp_register_stc_callbacks(cb_obj);
    ucfg_dp_register_hdd_callbacks(psoc, cb_obj);
    os_if_dp_register_event_handler(psoc);
}

