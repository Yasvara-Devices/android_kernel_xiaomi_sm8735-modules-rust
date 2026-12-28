// ===========================================================================
// LAYER 1: Module Core Logic — wlan_dp_nud_tracking
// Source: qcom/opensource/wlan/qcacld-3.0/components/dp/core/src/wlan_dp_nud_tracking.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 40
unsafe extern "C" fn dp_txrx_get_tx_ack_count(mut dp_intf: *mut wlan_dp_intf) -> u32 {
    let mut soc: *mut cdp_soc_t = ((__cds_get_context((((71 as i32)) as u32), ((b"dp_txrx_get_tx_ack_count\0".as_ptr()) as *const u8))) as *mut cdp_soc_t);
    let mut dp_link: *mut wlan_dp_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link);
    let mut dp_link_next: *mut wlan_dp_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link);
    let mut ack_count: u32 = (0 as u32);
    {
        { { { qdf_spin_lock_bh((((&raw mut (*(dp_intf)).dp_link_list_lock)) as *mut qdf_spinlock), ((b"dp_txrx_get_tx_ack_count\0".as_ptr()) as *const u8)); dp_get_front_link_no_lock(dp_intf, (((&raw mut (dp_link))) as *mut *mut wlan_dp_link)) }; dp_get_next_link_no_lock(dp_intf, dp_link, (((&raw mut (dp_link_next))) as *mut *mut wlan_dp_link)) }; qdf_spin_unlock_bh((((&raw mut (*(dp_intf)).dp_link_list_lock)) as *mut qdf_spinlock)) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { { qdf_spin_lock_bh((((&raw mut (*(dp_intf)).dp_link_list_lock)) as *mut qdf_spinlock), ((b"dp_txrx_get_tx_ack_count\0".as_ptr()) as *const u8)); { let __v: *mut wlan_dp_link = dp_link_next; dp_link = __v; __v } }; dp_get_next_link_no_lock(dp_intf, dp_link, (((&raw mut (dp_link_next))) as *mut *mut wlan_dp_link)) }; qdf_spin_unlock_bh((((&raw mut (*(dp_intf)).dp_link_list_lock)) as *mut qdf_spinlock)) }; }
            if !((!((!(!(dp_link).is_null()))))) { break '__kf_loop_1; }
            { let __old = ack_count; let __nv = __old.wrapping_add(cdp_get_tx_ack_stats(soc, (*(dp_link)).link_id)); ack_count = __nv; __nv };
        }
    }
    return ack_count;
}

// source line 54
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_nud_set_gateway_addr(mut vdev: *mut wlan_objmgr_vdev, mut gw_mac_addr: qdf_mac_addr) {
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    if (!(!(dp_link).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP link\0".as_ptr()) as *const u8), ((b"dp_nud_set_gateway_addr\0".as_ptr()) as *const u8));
        return;
    }
    dp_intf = (*(dp_link)).dp_intf;
    qdf_mem_copy((((((&raw mut (((*(dp_intf)).nud_tracking).gw_mac_addr).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (gw_mac_addr).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6u64)) as u32));
    ((*(dp_intf)).nud_tracking).is_gw_updated = ((1 as i32)) != 0;
}

// source line 72
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_nud_incr_gw_rx_pkt_cnt(mut dp_intf: *mut wlan_dp_intf, mut mac_addr: *mut qdf_mac_addr) {
    let mut nud_tracking: *mut dp_nud_tracking_info = (((&raw mut (*(dp_intf)).nud_tracking)) as *mut dp_nud_tracking_info);
    if (!((*(nud_tracking)).is_gw_rx_pkt_track_enabled)) {
        return;
    }
    if (!((*(nud_tracking)).is_gw_updated)) {
        return;
    }
    if qdf_is_macaddr_equal((((((&raw mut (*(nud_tracking)).gw_mac_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr), ((mac_addr) as *const qdf_mac_addr)) {
        qdf_atomic_inc((((&raw mut ((*(nud_tracking)).tx_rx_stats).gw_rx_packets)) as *mut atomic_t));
    }
}

// source line 88
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_nud_flush_work(mut dp_intf: *mut wlan_dp_intf) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = (*(dp_intf)).dp_ctx;
    if (((((*(dp_intf)).device_mode) == ((0 as u32)))) && ((((((*(dp_ctx)).dp_cfg).enable_nud_tracking) as i32)) != 0)) {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Flush the NUD work\0".as_ptr()) as *const u8), ((b"dp_nud_flush_work\0".as_ptr()) as *const u8));
        qdf_disable_work((((&raw mut ((*(dp_intf)).nud_tracking).nud_event_work)) as *mut __qdf_work_t));
    }
}

// source line 99
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_nud_deinit_tracking(mut dp_intf: *mut wlan_dp_intf) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = (*(dp_intf)).dp_ctx;
    if (((((*(dp_intf)).device_mode) == ((0 as u32)))) && ((((((*(dp_ctx)).dp_cfg).enable_nud_tracking) as i32)) != 0)) {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: DeInitialize the NUD tracking\0".as_ptr()) as *const u8), ((b"dp_nud_deinit_tracking\0".as_ptr()) as *const u8));
        qdf_destroy_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut ((*(dp_intf)).nud_tracking).nud_event_work)) as *mut __qdf_work_t));
    }
}

// source line 110
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_nud_ignore_tracking(mut dp_intf: *mut wlan_dp_intf, mut ignoring: bool) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = (*(dp_intf)).dp_ctx;
    if (((((*(dp_intf)).device_mode) == ((0 as u32)))) && ((((((*(dp_ctx)).dp_cfg).enable_nud_tracking) as i32)) != 0)) {
        ((*(dp_intf)).nud_tracking).ignore_nud_tracking = ignoring;
    }
}

// source line 119
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_nud_reset_tracking(mut dp_intf: *mut wlan_dp_intf) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = (*(dp_intf)).dp_ctx;
    if (((((*(dp_intf)).device_mode) == ((0 as u32)))) && ((((((*(dp_ctx)).dp_cfg).enable_nud_tracking) as i32)) != 0)) {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Reset the NUD tracking\0".as_ptr()) as *const u8), ((b"dp_nud_reset_tracking\0".as_ptr()) as *const u8));
        qdf_zero_macaddr((((&raw mut ((*(dp_intf)).nud_tracking).gw_mac_addr)) as *mut qdf_mac_addr));
        ((*(dp_intf)).nud_tracking).is_gw_updated = ((0 as i32)) != 0;
        qdf_mem_zero((((((&raw mut ((*(dp_intf)).nud_tracking).tx_rx_stats)) as *mut dp_nud_tx_rx_stats)) as *mut core::ffi::c_void), (((28u64)) as u32));
        ((*(dp_intf)).nud_tracking).curr_state = (0 as u8);
        qdf_atomic_set((((&raw mut (((*(dp_intf)).nud_tracking).tx_rx_stats).gw_rx_packets)) as *mut atomic_t), (0 as i32));
    }
}

// source line 144
unsafe extern "C" fn dp_nud_stats_info(mut dp_intf: *mut wlan_dp_intf) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut tx_rx_stats: *mut dp_nud_tx_rx_stats = (((&raw mut ((*(dp_intf)).nud_tracking).tx_rx_stats)) as *mut dp_nud_tx_rx_stats);
    let mut cb: *mut wlan_dp_psoc_callbacks = (((&raw mut (*((*(dp_intf)).dp_ctx)).dp_ops)) as *mut wlan_dp_psoc_callbacks);
    let mut pause_map: u32 = 0 as u32;
    vdev = __dp_objmgr_get_vdev_by_user((*(dp_intf)).def_link, (((97 as i32)) as u32), ((b"dp_nud_stats_info\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        return;
    }
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: **** NUD STATS: ****\0".as_ptr()) as *const u8), ((b"dp_nud_stats_info\0".as_ptr()) as *const u8));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: NUD Probe Tx  : %d\0".as_ptr()) as *const u8), ((b"dp_nud_stats_info\0".as_ptr()) as *const u8), (*(tx_rx_stats)).pre_tx_packets);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: NUD Probe Ack : %d\0".as_ptr()) as *const u8), ((b"dp_nud_stats_info\0".as_ptr()) as *const u8), (*(tx_rx_stats)).pre_tx_acked);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: NUD Probe Rx  : %d\0".as_ptr()) as *const u8), ((b"dp_nud_stats_info\0".as_ptr()) as *const u8), (*(tx_rx_stats)).pre_rx_packets);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: NUD Failure Tx  : %d\0".as_ptr()) as *const u8), ((b"dp_nud_stats_info\0".as_ptr()) as *const u8), (*(tx_rx_stats)).post_tx_packets);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: NUD Failure Ack : %d\0".as_ptr()) as *const u8), ((b"dp_nud_stats_info\0".as_ptr()) as *const u8), (*(tx_rx_stats)).post_tx_acked);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: NUD Failure Rx  : %d\0".as_ptr()) as *const u8), ((b"dp_nud_stats_info\0".as_ptr()) as *const u8), (*(tx_rx_stats)).post_rx_packets);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: NUD Gateway Rx  : %d\0".as_ptr()) as *const u8), ((b"dp_nud_stats_info\0".as_ptr()) as *const u8), qdf_atomic_read((((&raw mut (*(tx_rx_stats)).gw_rx_packets)) as *mut atomic_t)));
    (((*(cb)).os_if_dp_nud_stats_info).unwrap_unchecked())(vdev);
    pause_map = (((*(cb)).dp_get_pause_map).unwrap_unchecked())((*(cb)).callback_ctx, (*(dp_intf)).dev);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Current pause_map value %x\0".as_ptr()) as *const u8), ((b"dp_nud_stats_info\0".as_ptr()) as *const u8), pause_map);
    __dp_objmgr_put_vdev_by_user(vdev, (((97 as i32)) as u32), ((b"dp_nud_stats_info\0".as_ptr()) as *const u8));
}

// source line 182
unsafe extern "C" fn dp_nud_capture_stats(mut dp_intf: *mut wlan_dp_intf, mut nud_state: u8) {
    match ((((nud_state) as i32)) as i128) {
        1 | 5 => '__kf_sw_1: {
            (((*(dp_intf)).nud_tracking).tx_rx_stats).pre_tx_packets = ((((*(dp_intf)).stats).tx_packets) as u32);
            (((*(dp_intf)).nud_tracking).tx_rx_stats).pre_rx_packets = ((((*(dp_intf)).stats).rx_packets) as u32);
            (((*(dp_intf)).nud_tracking).tx_rx_stats).pre_tx_acked = dp_txrx_get_tx_ack_count(dp_intf);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            (((*(dp_intf)).nud_tracking).tx_rx_stats).post_tx_packets = ((((*(dp_intf)).stats).tx_packets) as u32);
            (((*(dp_intf)).nud_tracking).tx_rx_stats).post_rx_packets = ((((*(dp_intf)).stats).rx_packets) as u32);
            (((*(dp_intf)).nud_tracking).tx_rx_stats).post_tx_acked = dp_txrx_get_tx_ack_count(dp_intf);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
}

// source line 214
unsafe extern "C" fn dp_nud_honour_failure(mut dp_intf: *mut wlan_dp_intf) -> bool {
    let mut tx_transmitted: u32 = 0 as u32;
    let mut tx_acked: u32 = 0 as u32;
    let mut gw_rx_pkt: u32 = 0 as u32;
    let mut rx_received: u32 = 0 as u32;
    let mut nud_tracking: *mut dp_nud_tracking_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_nud_tracking_info);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut bssid: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    let mut ap_is_gateway: bool = false;
    '__lbl_fail: {
        nud_tracking = (((&raw mut (*(dp_intf)).nud_tracking)) as *mut dp_nud_tracking_info);
        vdev = __dp_objmgr_get_vdev_by_user((*(dp_intf)).def_link, (((97 as i32)) as u32), ((b"dp_nud_honour_failure\0".as_ptr()) as *const u8));
        if (!(!(vdev).is_null())) {
            break '__lbl_fail;
        }
        wlan_vdev_mgr_get_param_bssid(vdev, (((&raw mut (bssid))) as *mut u8));
        __dp_objmgr_put_vdev_by_user(vdev, (((97 as i32)) as u32), ((b"dp_nud_honour_failure\0".as_ptr()) as *const u8));
        tx_transmitted = ((((*(nud_tracking)).tx_rx_stats).post_tx_packets).wrapping_sub(((*(nud_tracking)).tx_rx_stats).pre_tx_packets));
        tx_acked = ((((*(nud_tracking)).tx_rx_stats).post_tx_acked).wrapping_sub(((*(nud_tracking)).tx_rx_stats).pre_tx_acked));
        gw_rx_pkt = ((qdf_atomic_read((((&raw mut ((*(nud_tracking)).tx_rx_stats).gw_rx_packets)) as *mut atomic_t))) as u32);
        rx_received = ((((*(nud_tracking)).tx_rx_stats).post_rx_packets).wrapping_sub(((*(nud_tracking)).tx_rx_stats).pre_rx_packets));
        ap_is_gateway = qdf_is_macaddr_equal((((((&raw mut ((*(dp_intf)).nud_tracking).gw_mac_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr), (((((((&raw mut (bssid))) as *mut u8)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
        if (((((!((tx_transmitted) != 0))) || ((!((tx_acked) != 0))))) || ((!((((gw_rx_pkt) != 0) || ((((((ap_is_gateway) as i32)) != 0) && ((rx_received) != 0)))))))) {
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: NUD_FAILURE_HONORED [mac:%pM]\0".as_ptr()) as *const u8), ((b"dp_nud_honour_failure\0".as_ptr()) as *const u8), (((&raw mut ((*(nud_tracking)).gw_mac_addr).bytes)) as *mut u8));
            dp_nud_stats_info(dp_intf);
            return ((1 as i32)) != 0;
        }
    } // label: fail
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: NUD_FAILURE_NOT_HONORED [mac:%pM]\0".as_ptr()) as *const u8), ((b"dp_nud_honour_failure\0".as_ptr()) as *const u8), (((&raw mut ((*(nud_tracking)).gw_mac_addr).bytes)) as *mut u8));
    dp_nud_stats_info(dp_intf);
    return ((0 as i32)) != 0;
    false
}

// source line 262
unsafe extern "C" fn dp_nud_set_tracking(mut dp_intf: *mut wlan_dp_intf, mut nud_state: u8, mut capture_enabled: bool) {
    ((*(dp_intf)).nud_tracking).curr_state = nud_state;
    qdf_atomic_set((((&raw mut (((*(dp_intf)).nud_tracking).tx_rx_stats).gw_rx_packets)) as *mut atomic_t), (0 as i32));
    ((*(dp_intf)).nud_tracking).is_gw_rx_pkt_track_enabled = capture_enabled;
}

// source line 277
unsafe extern "C" fn dp_nud_failure_work(mut data: *mut core::ffi::c_void) {
    let mut dp_intf: *mut wlan_dp_intf = ((data) as *mut wlan_dp_intf);
    let mut dp_ctx: *mut wlan_dp_psoc_context = (*(dp_intf)).dp_ctx;
    if ((((((*(dp_intf)).nud_tracking).curr_state) as i32)) != ((6 as i32))) {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Not in NUD_FAILED state\0".as_ptr()) as *const u8), ((b"dp_nud_failure_work\0".as_ptr()) as *const u8));
        return;
    }
    ((((*(dp_ctx)).dp_ops).dp_nud_failure_work).unwrap_unchecked())(((*(dp_ctx)).dp_ops).callback_ctx, (*(dp_intf)).dev);
}

// source line 291
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_nud_init_tracking(mut dp_intf: *mut wlan_dp_intf) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = (*(dp_intf)).dp_ctx;
    if (((((*(dp_intf)).device_mode) == ((0 as u32)))) && ((((((*(dp_ctx)).dp_cfg).enable_nud_tracking) as i32)) != 0)) {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Initialize the NUD tracking\0".as_ptr()) as *const u8), ((b"dp_nud_init_tracking\0".as_ptr()) as *const u8));
        qdf_zero_macaddr((((&raw mut ((*(dp_intf)).nud_tracking).gw_mac_addr)) as *mut qdf_mac_addr));
        qdf_mem_zero((((((&raw mut ((*(dp_intf)).nud_tracking).tx_rx_stats)) as *mut dp_nud_tx_rx_stats)) as *mut core::ffi::c_void), (((28u64)) as u32));
        ((*(dp_intf)).nud_tracking).curr_state = (0 as u8);
        ((*(dp_intf)).nud_tracking).ignore_nud_tracking = ((0 as i32)) != 0;
        ((*(dp_intf)).nud_tracking).is_gw_updated = ((0 as i32)) != 0;
        qdf_atomic_init((((&raw mut (((*(dp_intf)).nud_tracking).tx_rx_stats).gw_rx_packets)) as *mut atomic_t));
        qdf_create_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut ((*(dp_intf)).nud_tracking).nud_event_work)) as *mut __qdf_work_t), Some(dp_nud_failure_work), ((dp_intf) as *mut core::ffi::c_void));
    }
}

// source line 320
unsafe extern "C" fn dp_nud_process_failure_event(mut dp_intf: *mut wlan_dp_intf) {
    let mut curr_state: u8 = ((*(dp_intf)).nud_tracking).curr_state;
    if ((((((curr_state) as i32)) == ((5 as i32)))) || (((((curr_state) as i32)) == ((1 as i32))))) {
        dp_nud_capture_stats(dp_intf, (((6 as i32)) as u8));
        if dp_nud_honour_failure(dp_intf) {
            ((*(dp_intf)).nud_tracking).curr_state = (((6 as i32)) as u8);
            qdf_sched_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut ((*(dp_intf)).nud_tracking).nud_event_work)) as *mut __qdf_work_t));
        } else {
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: NUD_START [0x%x]\0".as_ptr()) as *const u8), ((b"dp_nud_process_failure_event\0".as_ptr()) as *const u8), (1 as i32));
            dp_nud_capture_stats(dp_intf, (((1 as i32)) as u8));
            dp_nud_set_tracking(dp_intf, (((1 as i32)) as u8), ((1 as i32)) != 0);
        }
    } else {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: NUD FAILED -> Current State [0x%x]\0".as_ptr()) as *const u8), ((b"dp_nud_process_failure_event\0".as_ptr()) as *const u8), ((curr_state) as i32));
    }
}

// source line 349
unsafe extern "C" fn dp_nud_filter_netevent(mut netdev_addr: *mut qdf_mac_addr, mut gw_mac_addr: *mut qdf_mac_addr, mut nud_state: u8) {
    let mut status: i32 = 0 as i32;
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut dp_link: *mut wlan_dp_link = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_link);
    let mut dp_ctx: *mut wlan_dp_psoc_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_context);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    __qdf_trace_noop((((69 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    dp_ctx = dp_get_context();
    if (!(!(dp_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to get DP context\0".as_ptr()) as *const u8), ((b"dp_nud_filter_netevent\0".as_ptr()) as *const u8));
        return;
    }
    dp_intf = dp_get_intf_by_macaddr(dp_ctx, netdev_addr);
    if (!(!(dp_intf).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP intf for MAC %pM\0".as_ptr()) as *const u8), ((b"dp_nud_filter_netevent\0".as_ptr()) as *const u8), (((&raw mut (*(netdev_addr)).bytes)) as *mut u8));
        return;
    }
    status = is_dp_intf_valid(dp_intf);
    if (status) != 0 {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid dp_intf\0".as_ptr()) as *const u8), ((b"dp_nud_filter_netevent\0".as_ptr()) as *const u8));
        return;
    }
    if (((*(dp_intf)).device_mode) != ((0 as u32))) {
        return;
    }
    if ((*(dp_intf)).nud_tracking).ignore_nud_tracking {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: NUD Tracking is Disabled\0".as_ptr()) as *const u8), ((b"dp_nud_filter_netevent\0".as_ptr()) as *const u8));
        return;
    }
    if (!(((*(dp_intf)).nud_tracking).is_gw_updated)) {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: GW is not updated\0".as_ptr()) as *const u8), ((b"dp_nud_filter_netevent\0".as_ptr()) as *const u8));
        return;
    }
    dp_link = (*(dp_intf)).def_link;
    vdev = __dp_objmgr_get_vdev_by_user(dp_link, (((97 as i32)) as u32), ((b"dp_nud_filter_netevent\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        return;
    }
    if (!(wlan_cm_is_vdev_active(vdev))) {
        __dp_objmgr_put_vdev_by_user(vdev, (((97 as i32)) as u32), ((b"dp_nud_filter_netevent\0".as_ptr()) as *const u8));
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Not in Connected State\0".as_ptr()) as *const u8), ((b"dp_nud_filter_netevent\0".as_ptr()) as *const u8));
        return;
    }
    __dp_objmgr_put_vdev_by_user(vdev, (((97 as i32)) as u32), ((b"dp_nud_filter_netevent\0".as_ptr()) as *const u8));
    if (!((((*(dp_link)).conn_info).is_authenticated) != 0)) {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: client %pM is in the middle of WPS/EAPOL exchange.\0".as_ptr()) as *const u8), ((b"dp_nud_filter_netevent\0".as_ptr()) as *const u8), (((&raw mut ((*(dp_intf)).mac_addr).bytes)) as *mut u8));
        return;
    }
    if (!(qdf_is_macaddr_equal((((((&raw mut ((*(dp_intf)).nud_tracking).gw_mac_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr), ((gw_mac_addr) as *const qdf_mac_addr)))) {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: MAC mismatch NUD state %d GW MAC %pM Event MAC %pM\0".as_ptr()) as *const u8), ((b"dp_nud_filter_netevent\0".as_ptr()) as *const u8), ((nud_state) as i32), (((&raw mut (((*(dp_intf)).nud_tracking).gw_mac_addr).bytes)) as *mut u8), (((&raw mut (*(gw_mac_addr)).bytes)) as *mut u8));
        return;
    }
    if (*(dp_ctx)).is_wiphy_suspended {
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: wlan is suspended, ignore NUD event\0".as_ptr()) as *const u8), ((b"dp_nud_filter_netevent\0".as_ptr()) as *const u8));
        return;
    }
    match ((((nud_state) as i32)) as i128) {
        5 | 1 => '__kf_sw_1: {
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: DP_NUD_START [0x%x]\0".as_ptr()) as *const u8), ((b"dp_nud_filter_netevent\0".as_ptr()) as *const u8), ((nud_state) as i32));
            dp_nud_capture_stats(dp_intf, nud_state);
            dp_nud_set_tracking(dp_intf, nud_state, ((1 as i32)) != 0);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: DP_NUD_REACHABLE [0x%x]\0".as_ptr()) as *const u8), ((b"dp_nud_filter_netevent\0".as_ptr()) as *const u8), ((nud_state) as i32));
            dp_nud_set_tracking(dp_intf, (0 as u8), ((0 as i32)) != 0);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: DP_NUD_FAILED [0x%x]\0".as_ptr()) as *const u8), ((b"dp_nud_filter_netevent\0".as_ptr()) as *const u8), ((nud_state) as i32));
            if ((((((*(dp_intf)).nud_tracking).curr_state) as i32)) == ((0 as i32))) {
                dp_nud_capture_stats(dp_intf, (((5 as i32)) as u8));
                dp_nud_set_tracking(dp_intf, (((5 as i32)) as u8), ((1 as i32)) != 0);
            } else {
                dp_nud_process_failure_event(dp_intf);
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: NUD Event For Other State [0x%x]\0".as_ptr()) as *const u8), ((b"dp_nud_filter_netevent\0".as_ptr()) as *const u8), ((nud_state) as i32));
            break '__kf_sw_1;
        },
    }
    __qdf_trace_noop((((69 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 470
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_nud_netevent_cb(mut netdev_addr: *mut qdf_mac_addr, mut gw_mac_addr: *mut qdf_mac_addr, mut nud_state: u8) {
    __qdf_trace_noop((((69 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    dp_nud_filter_netevent(netdev_addr, gw_mac_addr, nud_state);
    __qdf_trace_noop((((69 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 478
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_nud_indicate_roam(mut vdev: *mut wlan_objmgr_vdev) {
    let mut dp_link: *mut wlan_dp_link = dp_get_vdev_priv_obj(vdev);
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    if (!(!(dp_link).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get DP link\0".as_ptr()) as *const u8), ((b"dp_nud_indicate_roam\0".as_ptr()) as *const u8));
        return;
    }
    dp_intf = (*(dp_link)).dp_intf;
    dp_nud_set_tracking(dp_intf, (0 as u8), ((0 as i32)) != 0);
}

