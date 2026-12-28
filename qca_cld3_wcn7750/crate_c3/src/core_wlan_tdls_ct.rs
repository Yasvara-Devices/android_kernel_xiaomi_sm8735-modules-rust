// ===========================================================================
// LAYER 1: Module Core Logic — wlan_tdls_ct
// Source: qcom/opensource/wlan/qcacld-3.0/components/tdls/core/src/wlan_tdls_ct.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 37
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_is_vdev_authenticated(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut is_authenticated: bool = ((0 as i32)) != 0;
    peer = wlan_objmgr_vdev_try_get_bsspeer(vdev, (((17 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: BSS peer for vdev %d is null\0".as_ptr()) as *const u8), ((b"tdls_is_vdev_authenticated\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        return ((0 as i32)) != 0;
    }
    is_authenticated = wlan_peer_mlme_get_auth_state(peer);
    wlan_objmgr_peer_release_ref(peer, (((17 as i32)) as u32));
    return is_authenticated;
}

// source line 55
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_is_vdev_allowed_to_tx(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    return ((((wlan_vdev_is_up(vdev)) == ((0 as u32)))) && ((((tdls_is_vdev_authenticated(vdev)) as i32)) != 0));
}

// source line 71
unsafe extern "C" fn tdls_peer_reset_discovery_processed(mut tdls_vdev: *mut tdls_vdev_priv_obj) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut head: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut p_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut peer: *mut tdls_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
    let mut status: u32 = 0 as u32;
    (*(tdls_vdev)).discovery_peer_cnt = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((16 as i32)))) { break '__kf_loop_1; }
            head = (((((((&raw mut (*(tdls_vdev)).peer_list)) as *mut qdf_list_s)).wrapping_offset((i) as isize))) as *mut qdf_list_s);
            status = qdf_list_peek_front(head, (((&raw mut (p_node))) as *mut *mut list_head));
            '__kf_loop_2: while (((0 as u32)) == (status)) {
                peer = { {
}
(((((((p_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut tdls_peer) };
                (*(peer)).discovery_processed = (0 as u8);
                status = qdf_list_peek_next(head, p_node, (((&raw mut (p_node))) as *mut *mut list_head));
            }
        }
    }
    return (0 as i32);
}

// source line 95
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_discovery_timeout_peer_cb(mut user_data: *mut core::ffi::c_void) {
    let mut i: i32 = 0 as i32;
    let mut head: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut p_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut peer: *mut tdls_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
    let mut status: u32 = 0 as u32;
    let mut tdls_vdev: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    let mut tdls_soc: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut select_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut tdls_link_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut rx_mgmt: *mut tdls_rx_mgmt_frame = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_rx_mgmt_frame);
    let mut mac: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut unforce: bool = false;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                unforce = ((1 as i32)) != 0;
                vdev = ((user_data) as *mut wlan_objmgr_vdev);
                if (!(!(vdev).is_null())) {
                    qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: discovery time out vdev is null\0".as_ptr()) as *const u8), ((b"tdls_discovery_timeout_peer_cb\0".as_ptr()) as *const u8));
                    return;
                }
                tdls_soc = wlan_vdev_get_tdls_soc_obj(vdev);
                if (!(!(tdls_soc).is_null())) {
                    return;
                }
                if (((((wlan_vdev_mlme_is_mlo_vdev(vdev)) as i32)) != 0) && (((qdf_atomic_read((((&raw mut (*(tdls_soc)).timer_cnt)) as *mut atomic_t))) == ((0 as i32))))) {
                    tdls_vdev = wlan_vdev_get_tdls_vdev_obj(vdev);
                    if !(tdls_vdev).is_null() {
                        __qdf_mem_free((((*(tdls_vdev)).rx_mgmt) as *mut core::ffi::c_void));
                        (*(tdls_vdev)).rx_mgmt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_rx_mgmt_frame);
                    }
                    return;
                }
                if (!((((((wlan_vdev_mlme_is_mlo_vdev(vdev)) as i32)) != 0) && ((qdf_atomic_dec_and_test((((&raw mut (*(tdls_soc)).timer_cnt)) as *mut atomic_t))) != 0)))) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                tdls_process_mlo_cal_tdls_link_score(vdev);
                select_vdev = tdls_process_mlo_choice_tdls_vdev(vdev);
                tdls_link_vdev = tdls_mlo_get_tdls_link_vdev(vdev);
                if (!(!(select_vdev).is_null())) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                tdls_vdev = wlan_vdev_get_tdls_vdev_obj(select_vdev);
                if (!(!(tdls_vdev).is_null())) {
                    return;
                }
                if ((!(tdls_link_vdev).is_null()) && (((tdls_link_vdev) != (select_vdev)))) {
                    __qdf_trace_noop((0 as u32), ((b"tdls link created on vdev %d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(tdls_link_vdev)) as i32));
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                if (!(!((*(tdls_vdev)).rx_mgmt).is_null())) {
                    __qdf_trace_noop((0 as u32), ((b"vdev %d doesn't have discovery response cached\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(tdls_link_vdev)) as i32));
                    return;
                }
                rx_mgmt = (*(tdls_vdev)).rx_mgmt;
                mac = (((((((&raw mut (*(rx_mgmt)).buf)) as *mut u8)).wrapping_offset(((10 as i32)) as isize))) as *mut u8);
                qdf_trace_msg((0 as u32), (((4 as i32)) as u32), ((b"%s: [TDLS] vdev:%d TDLS Discovery Response, %pM RSSI[%d]<---OTA\0".as_ptr()) as *const u8), ((b"tdls_discovery_timeout_peer_cb\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(tdls_vdev)).vdev)) as i32), mac, (*(rx_mgmt)).rx_rssi);
                if ((!(tdls_soc).is_null()) && (((*(tdls_soc)).tdls_rx_cb).is_some())) {
                    (((*(tdls_soc)).tdls_rx_cb).unwrap_unchecked())((*(tdls_soc)).tdls_rx_cb_data, rx_mgmt);
                }
                tdls_recv_discovery_resp(tdls_vdev, ((mac) as *const u8));
                tdls_set_rssi((*(tdls_vdev)).vdev, mac, (((*(rx_mgmt)).rx_rssi) as i8));
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: exit
            1 => {
                __qdf_mem_free((((*(tdls_vdev)).rx_mgmt) as *mut core::ffi::c_void));
                (*(tdls_vdev)).rx_mgmt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_rx_mgmt_frame);
                (*(tdls_vdev)).link_score = (0 as u32);
                return;
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: __kf_if_end_1
            2 => {
                __qdf_trace_noop((0 as u32), ((b"no discovery response\0".as_ptr()) as *const u8));
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_if_end_0
            3 => {
                tdls_vdev = wlan_vdev_get_tdls_vdev_obj(vdev);
                if (!(!(tdls_vdev).is_null())) {
                    return;
                }
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((16 as i32)))) { break '__kf_loop_1; }
                        head = (((((((&raw mut (*(tdls_vdev)).peer_list)) as *mut qdf_list_s)).wrapping_offset((i) as isize))) as *mut qdf_list_s);
                        status = qdf_list_peek_front(head, (((&raw mut (p_node))) as *mut *mut list_head));
                        '__kf_loop_2: while (((0 as u32)) == (status)) {
                            peer = { {
}
(((((((p_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut tdls_peer) };
                            __qdf_trace_noop((0 as u32), ((b"Peer: %pM link status %d, vdev id %d\0".as_ptr()) as *const u8), (((&raw mut ((*(peer)).peer_mac).bytes)) as *mut u8), (*(peer)).link_status, ((wlan_vdev_get_id(vdev)) as i32));
                            if (((((*(peer)).link_status) != ((((1 as i32)) as u32)))) && ((((*(peer)).link_status) != ((0 as u32))))) {
                                unforce = ((0 as i32)) != 0;
                            }
                            if (((((1 as i32)) as u32)) != ((*(peer)).link_status)) {
                                status = qdf_list_peek_next(head, p_node, (((&raw mut (p_node))) as *mut *mut list_head));
                                continue '__kf_loop_2;
                            }
                            __qdf_trace_noop((0 as u32), ((b"%pM to idle state\0".as_ptr()) as *const u8), (((&raw mut ((*(peer)).peer_mac).bytes)) as *mut u8));
                            tdls_set_peer_link_status(peer, (0 as u32), ((-2i128) as i32));
                        }
                    }
                }
                if (((((wlan_vdev_mlme_is_mlo_vdev(vdev)) as i32)) != 0) && ((((unforce) as i32)) != 0)) {
                    __qdf_trace_noop((0 as u32), ((b"try to set vdev %d to unforce\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
                    tdls_set_link_unforce(vdev);
                }
                (*(tdls_vdev)).discovery_sent_cnt = (0 as u32);
                return;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 230
unsafe extern "C" fn tdls_reset_tx_rx(mut tdls_vdev: *mut tdls_vdev_priv_obj) {
    let mut i: i32 = 0 as i32;
    let mut head: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut p_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut peer: *mut tdls_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
    let mut status: u32 = 0 as u32;
    let mut tdls_soc: *mut tdls_soc_priv_obj = wlan_vdev_get_tdls_soc_obj((*(tdls_vdev)).vdev);
    if (!(!(tdls_soc).is_null())) {
        return;
    }
    qdf_spin_lock_bh((((&raw mut (*(tdls_soc)).tdls_ct_spinlock)) as *mut qdf_spinlock), ((b"tdls_reset_tx_rx\0".as_ptr()) as *const u8));
    (*(tdls_vdev)).valid_mac_entries = (0 as u8);
    qdf_spin_unlock_bh((((&raw mut (*(tdls_soc)).tdls_ct_spinlock)) as *mut qdf_spinlock));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((16 as i32)))) { break '__kf_loop_1; }
            head = (((((((&raw mut (*(tdls_vdev)).peer_list)) as *mut qdf_list_s)).wrapping_offset((i) as isize))) as *mut qdf_list_s);
            status = qdf_list_peek_front(head, (((&raw mut (p_node))) as *mut *mut list_head));
            '__kf_loop_2: while (((0 as u32)) == (status)) {
                peer = { {
}
(((((((p_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut tdls_peer) };
                (*(peer)).tx_pkt = (0 as u16);
                (*(peer)).rx_pkt = (0 as u16);
                status = qdf_list_peek_next(head, p_node, (((&raw mut (p_node))) as *mut *mut list_head));
            }
        }
    }
    return;
}

// source line 261
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_implicit_disable(mut tdls_vdev: *mut tdls_vdev_priv_obj) {
    __qdf_trace_noop((0 as u32), ((b"Disable Implicit TDLS\0".as_ptr()) as *const u8));
    tdls_timers_stop(tdls_vdev);
}

// source line 273
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_implicit_enable(mut tdls_vdev: *mut tdls_vdev_priv_obj) {
    if (!(!(tdls_vdev).is_null())) {
        return;
    }
    __qdf_trace_noop((0 as u32), ((b"vdev:%d Enable Implicit TDLS\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(tdls_vdev)).vdev)) as i32));
    tdls_peer_reset_discovery_processed(tdls_vdev);
    tdls_reset_tx_rx(tdls_vdev);
    tdls_timer_restart((*(tdls_vdev)).vdev, (((&raw mut (*(tdls_vdev)).peer_update_timer)) as *mut qdf_mc_timer_s), ((*(tdls_vdev)).threshold_config).tx_period_t);
}

// source line 300
unsafe extern "C" fn tdls_ct_sampling_tx_rx(mut tdls_vdev: *mut tdls_vdev_priv_obj, mut tdls_soc: *mut tdls_soc_priv_obj) {
    let mut curr_peer: *mut tdls_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
    let mut mac: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    let mut mac_cnt: u8 = 0 as u8;
    let mut mac_entries: u8 = 0 as u8;
    let mut mac_table: [tdls_conn_tracker_mac_table; 8] = core::mem::zeroed::<[tdls_conn_tracker_mac_table; 8]>();
    qdf_spin_lock_bh((((&raw mut (*(tdls_soc)).tdls_ct_spinlock)) as *mut qdf_spinlock), ((b"tdls_ct_sampling_tx_rx\0".as_ptr()) as *const u8));
    if (!(((*(tdls_vdev)).valid_mac_entries) != 0)) {
        qdf_spin_unlock_bh((((&raw mut (*(tdls_soc)).tdls_ct_spinlock)) as *mut qdf_spinlock));
        return;
    }
    mac_entries = (((if (((((*(tdls_vdev)).valid_mac_entries) as i32)) < ((8 as i32))) { (((*(tdls_vdev)).valid_mac_entries) as i32) } else { (8 as i32) })) as u8);
    qdf_mem_copy((((((&raw mut (mac_table))) as *mut tdls_conn_tracker_mac_table)) as *mut core::ffi::c_void), (((((&raw mut (*(tdls_vdev)).ct_peer_table)) as *mut tdls_conn_tracker_mac_table)) as *const core::ffi::c_void), (((((20u64)).wrapping_mul(((mac_entries) as u64)))) as u32));
    qdf_mem_zero((((((&raw mut (*(tdls_vdev)).ct_peer_table)) as *mut tdls_conn_tracker_mac_table)) as *mut core::ffi::c_void), (((((20u64)).wrapping_mul(((mac_entries) as u64)))) as u32));
    (*(tdls_vdev)).valid_mac_entries = (0 as u8);
    qdf_spin_unlock_bh((((&raw mut (*(tdls_soc)).tdls_ct_spinlock)) as *mut qdf_spinlock));
    {
        mac_cnt = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = mac_cnt; let __nv = (__old).wrapping_add(1); mac_cnt = __nv; __old }; }
            if !(((((mac_cnt) as i32)) < (((mac_entries) as i32)))) { break '__kf_loop_1; }
            qdf_mem_copy((((((&raw mut (mac))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (((*((((&raw mut (mac_table))) as *mut tdls_conn_tracker_mac_table)).wrapping_offset((mac_cnt) as isize))).mac_address).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            curr_peer = tdls_find_peer(tdls_vdev, (((((&raw mut (mac))) as *mut u8)) as *const u8));
            if !(curr_peer).is_null() {
                (*(curr_peer)).tx_pkt = ((((*((((&raw mut (mac_table))) as *mut tdls_conn_tracker_mac_table)).wrapping_offset((mac_cnt) as isize))).tx_packet_cnt) as u16);
                (*(curr_peer)).rx_pkt = ((((*((((&raw mut (mac_table))) as *mut tdls_conn_tracker_mac_table)).wrapping_offset((mac_cnt) as isize))).rx_packet_cnt) as u16);
            } else {
                if (((((((*((((&raw mut (mac_table))) as *mut tdls_conn_tracker_mac_table)).wrapping_offset((mac_cnt) as isize))).tx_packet_cnt) != 0) && ((((*((((&raw mut (mac_table))) as *mut tdls_conn_tracker_mac_table)).wrapping_offset((mac_cnt) as isize))).rx_packet_cnt) != 0))) && (((((((*((((&raw mut (mac_table))) as *mut tdls_conn_tracker_mac_table)).wrapping_offset((mac_cnt) as isize))).tx_packet_cnt).wrapping_add(((*((((&raw mut (mac_table))) as *mut tdls_conn_tracker_mac_table)).wrapping_offset((mac_cnt) as isize))).rx_packet_cnt))) >= (((*(tdls_vdev)).threshold_config).tx_packet_n)))) {
                    curr_peer = tdls_add_peer(tdls_vdev, (((((&raw mut (mac))) as *mut u8)) as *const u8));
                    if (!(!(curr_peer).is_null())) {
                        __qdf_trace_noop((0 as u32), ((b"Unable to add peer for mac: %pM\0".as_ptr()) as *const u8), (((&raw mut (mac))) as *mut u8));
                    }
                }
            }
        }
    }
}

// source line 348
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_update_rx_pkt_cnt(mut vdev: *mut wlan_objmgr_vdev, mut mac_addr: *mut qdf_mac_addr, mut dest_mac_addr: *mut qdf_mac_addr) {
    let mut tdls_vdev_obj: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    let mut tdls_soc_obj: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut mac_cnt: u8 = 0 as u8;
    let mut valid_mac_entries: u8 = 0 as u8;
    let mut mac_table: *mut tdls_conn_tracker_mac_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_conn_tracker_mac_table);
    let mut bss_peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    if (((0 as u32)) != (tdls_get_vdev_objects(vdev, (((&raw mut (tdls_vdev_obj))) as *mut *mut tdls_vdev_priv_obj), (((&raw mut (tdls_soc_obj))) as *mut *mut tdls_soc_priv_obj)))) {
        return;
    }
    if (!((*(tdls_soc_obj)).enable_tdls_connection_tracker)) {
        return;
    }
    valid_mac_entries = (*(tdls_vdev_obj)).valid_mac_entries;
    mac_table = (((&raw mut (*(tdls_vdev_obj)).ct_peer_table)) as *mut tdls_conn_tracker_mac_table);
    {
        mac_cnt = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = mac_cnt; let __nv = (__old).wrapping_add(1); mac_cnt = __nv; __old }; }
            if !(((((mac_cnt) as i32)) < (((valid_mac_entries) as i32)))) { break '__kf_loop_1; }
            if ((qdf_mem_cmp((((((&raw mut (((*(mac_table).wrapping_offset((mac_cnt) as isize))).mac_address).bytes)) as *mut u8)) as *const core::ffi::c_void), ((mac_addr) as *const core::ffi::c_void), (((6 as i32)) as u64))) == ((0 as i32))) {
                { let __lp = ((&raw mut ((*(mac_table).wrapping_offset((mac_cnt) as isize))).rx_packet_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                return;
            }
        }
    }
    if qdf_is_macaddr_group(mac_addr) {
        return;
    }
    if qdf_is_macaddr_group(dest_mac_addr) {
        return;
    }
    if (!((qdf_mem_cmp((((((&raw mut ((*(vdev)).vdev_mlme).macaddr)) as *mut u8)) as *const core::ffi::c_void), ((mac_addr) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0)) {
        return;
    }
    bss_peer = wlan_objmgr_vdev_try_get_bsspeer(vdev, (((17 as i32)) as u32));
    if !(bss_peer).is_null() {
        if (!((qdf_mem_cmp((((((&raw mut (*(bss_peer)).macaddr)) as *mut u8)) as *const core::ffi::c_void), ((mac_addr) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0)) {
            wlan_objmgr_peer_release_ref(bss_peer, (((17 as i32)) as u32));
            return;
        }
        wlan_objmgr_peer_release_ref(bss_peer, (((17 as i32)) as u32));
    }
    qdf_spin_lock_bh((((&raw mut (*(tdls_soc_obj)).tdls_ct_spinlock)) as *mut qdf_spinlock), ((b"tdls_update_rx_pkt_cnt\0".as_ptr()) as *const u8));
    valid_mac_entries = (*(tdls_vdev_obj)).valid_mac_entries;
    if (!((valid_mac_entries) != 0)) {
        mac_cnt = (0 as u8);
    }
    if ((((mac_cnt) as i32)) < ((8 as i32))) {
        qdf_mem_copy((((((&raw mut (((*(mac_table).wrapping_offset((mac_cnt) as isize))).mac_address).bytes)) as *mut u8)) as *mut core::ffi::c_void), ((mac_addr) as *const core::ffi::c_void), (((6 as i32)) as u32));
        (*(tdls_vdev_obj)).valid_mac_entries = ((((((mac_cnt) as i32)).wrapping_add((1 as i32)))) as u8);
        ((*(mac_table).wrapping_offset((mac_cnt) as isize))).rx_packet_cnt = (((1 as i32)) as u32);
    }
    qdf_spin_unlock_bh((((&raw mut (*(tdls_soc_obj)).tdls_ct_spinlock)) as *mut qdf_spinlock));
    return;
}

// source line 428
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_update_tx_pkt_cnt(mut vdev: *mut wlan_objmgr_vdev, mut mac_addr: *mut qdf_mac_addr) {
    let mut tdls_vdev_obj: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    let mut tdls_soc_obj: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut mac_cnt: u8 = 0 as u8;
    let mut valid_mac_entries: u8 = 0 as u8;
    let mut mac_table: *mut tdls_conn_tracker_mac_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_conn_tracker_mac_table);
    let mut bss_peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    if (((0 as u32)) != (tdls_get_vdev_objects(vdev, (((&raw mut (tdls_vdev_obj))) as *mut *mut tdls_vdev_priv_obj), (((&raw mut (tdls_soc_obj))) as *mut *mut tdls_soc_priv_obj)))) {
        return;
    }
    if (!((*(tdls_soc_obj)).enable_tdls_connection_tracker)) {
        return;
    }
    mac_table = (((&raw mut (*(tdls_vdev_obj)).ct_peer_table)) as *mut tdls_conn_tracker_mac_table);
    valid_mac_entries = (*(tdls_vdev_obj)).valid_mac_entries;
    {
        mac_cnt = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = mac_cnt; let __nv = (__old).wrapping_add(1); mac_cnt = __nv; __old }; }
            if !(((((mac_cnt) as i32)) < (((valid_mac_entries) as i32)))) { break '__kf_loop_1; }
            if ((qdf_mem_cmp((((((&raw mut (((*(mac_table).wrapping_offset((mac_cnt) as isize))).mac_address).bytes)) as *mut u8)) as *const core::ffi::c_void), ((mac_addr) as *const core::ffi::c_void), (((6 as i32)) as u64))) == ((0 as i32))) {
                { let __lp = ((&raw mut ((*(mac_table).wrapping_offset((mac_cnt) as isize))).tx_packet_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                return;
            }
        }
    }
    if qdf_is_macaddr_group(mac_addr) {
        return;
    }
    if (!((qdf_mem_cmp((((((&raw mut ((*(vdev)).vdev_mlme).macaddr)) as *mut u8)) as *const core::ffi::c_void), ((mac_addr) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0)) {
        return;
    }
    bss_peer = wlan_objmgr_vdev_try_get_bsspeer(vdev, (((17 as i32)) as u32));
    if !(bss_peer).is_null() {
        if (!((qdf_mem_cmp((((((&raw mut (*(bss_peer)).macaddr)) as *mut u8)) as *const core::ffi::c_void), ((mac_addr) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0)) {
            wlan_objmgr_peer_release_ref(bss_peer, (((17 as i32)) as u32));
            return;
        }
        wlan_objmgr_peer_release_ref(bss_peer, (((17 as i32)) as u32));
    }
    qdf_spin_lock_bh((((&raw mut (*(tdls_soc_obj)).tdls_ct_spinlock)) as *mut qdf_spinlock), ((b"tdls_update_tx_pkt_cnt\0".as_ptr()) as *const u8));
    valid_mac_entries = (*(tdls_vdev_obj)).valid_mac_entries;
    if (!((valid_mac_entries) != 0)) {
        mac_cnt = (0 as u8);
    }
    if ((((mac_cnt) as i32)) < ((8 as i32))) {
        qdf_mem_copy((((((&raw mut (((*(mac_table).wrapping_offset((mac_cnt) as isize))).mac_address).bytes)) as *mut u8)) as *mut core::ffi::c_void), ((mac_addr) as *const core::ffi::c_void), (((6 as i32)) as u32));
        ((*(mac_table).wrapping_offset((mac_cnt) as isize))).tx_packet_cnt = (((1 as i32)) as u32);
        { let __lp = ((&raw mut (*(tdls_vdev_obj)).valid_mac_entries)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    qdf_spin_unlock_bh((((&raw mut (*(tdls_soc_obj)).tdls_ct_spinlock)) as *mut qdf_spinlock));
    return;
}

// source line 505
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_implicit_send_discovery_request(mut tdls_vdev_obj: *mut tdls_vdev_priv_obj) {
    let mut curr_peer: *mut tdls_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
    let mut temp_peer: *mut tdls_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
    let mut tdls_psoc: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut tdls_ind: tdls_osif_indication = core::mem::zeroed::<tdls_osif_indication>();
    '__lbl_done: {
        tdls_psoc = wlan_vdev_get_tdls_soc_obj((*(tdls_vdev_obj)).vdev);
        if (!(!(tdls_psoc).is_null())) {
            qdf_trace_msg((0 as u32), (((4 as i32)) as u32), ((b"%s: tdls_psoc_obj is NULL\0".as_ptr()) as *const u8), ((b"tdls_implicit_send_discovery_request\0".as_ptr()) as *const u8));
            return;
        }
        if mlo_mgr_is_link_switch_in_progress((*(tdls_vdev_obj)).vdev) {
            qdf_trace_msg((0 as u32), (((4 as i32)) as u32), ((b"%s: vdev:%d Link Switch in progress. TDLS discovery not allowed\0".as_ptr()) as *const u8), ((b"tdls_implicit_send_discovery_request\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(tdls_vdev_obj)).vdev)) as i32));
            return;
        }
        curr_peer = (*(tdls_vdev_obj)).curr_candidate;
        if (!(!(curr_peer).is_null())) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: curr_peer is NULL\0".as_ptr()) as *const u8), ((b"tdls_implicit_send_discovery_request\0".as_ptr()) as *const u8));
            return;
        }
        temp_peer = tdls_is_progress(tdls_vdev_obj, (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (0 as u8));
        if !(temp_peer).is_null() {
            qdf_trace_msg((0 as u32), (((4 as i32)) as u32), ((b"%s: %pM ongoing. pre_setup ignored\0".as_ptr()) as *const u8), ((b"tdls_implicit_send_discovery_request\0".as_ptr()) as *const u8), (((&raw mut ((*(temp_peer)).peer_mac).bytes)) as *mut u8));
            break '__lbl_done;
        }
        if (((0 as i32)) != ((*(curr_peer)).tdls_support)) {
            tdls_set_peer_link_status(curr_peer, (((1 as i32)) as u32), (0 as i32));
        }
        qdf_mem_copy((((((&raw mut (tdls_ind).peer_mac)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(curr_peer)).peer_mac).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        (tdls_ind).vdev = (*(tdls_vdev_obj)).vdev;
        __qdf_trace_noop((0 as u32), ((b"Implicit TDLS, Send Discovery request event\0".as_ptr()) as *const u8));
        (((*(tdls_psoc)).tdls_event_cb).unwrap_unchecked())((*(tdls_psoc)).tdls_evt_cb_data, (((5 as i32)) as u32), (((&raw mut (tdls_ind))) as *mut tdls_osif_indication));
        if (!(wlan_vdev_mlme_is_mlo_vdev((*(tdls_vdev_obj)).vdev))) {
            { let __lp = ((&raw mut (*(tdls_vdev_obj)).discovery_sent_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            tdls_timer_restart((*(tdls_vdev_obj)).vdev, (((&raw mut (*(tdls_vdev_obj)).peer_discovery_timer)) as *mut qdf_mc_timer_s), ((((*(tdls_vdev_obj)).threshold_config).tx_period_t).wrapping_sub((((1000 as i32)) as u32))));
            __qdf_trace_noop((0 as u32), ((b"discovery count %u timeout %u msec\0".as_ptr()) as *const u8), (*(tdls_vdev_obj)).discovery_sent_cnt, ((((*(tdls_vdev_obj)).threshold_config).tx_period_t).wrapping_sub((((1000 as i32)) as u32))));
        }
    } // label: done
    (*(tdls_vdev_obj)).curr_candidate = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
    (*(tdls_vdev_obj)).magic = (0 as u32);
    return;
}

// source line 571
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_recv_discovery_resp(mut tdls_vdev: *mut tdls_vdev_priv_obj, mut mac: *const u8) -> i32 {
    let mut curr_peer: *mut tdls_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
    let mut tdls_soc: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut indication: tdls_osif_indication = core::mem::zeroed::<tdls_osif_indication>();
    let mut tdls_cfg: *mut tdls_config_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_config_params);
    let mut status: i32 = (0 as i32);
    if (!(!(tdls_vdev).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    tdls_soc = wlan_vdev_get_tdls_soc_obj((*(tdls_vdev)).vdev);
    if (!(!(tdls_soc).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: tdls soc is NULL\0".as_ptr()) as *const u8), ((b"tdls_recv_discovery_resp\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    curr_peer = tdls_get_peer(tdls_vdev, mac);
    if (!(!(curr_peer).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: curr_peer is NULL\0".as_ptr()) as *const u8), ((b"tdls_recv_discovery_resp\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(wlan_vdev_mlme_is_mlo_vdev((*(tdls_vdev)).vdev))) {
        if ((*(tdls_vdev)).discovery_sent_cnt) != 0 {
            { let __lp = ((&raw mut (*(tdls_vdev)).discovery_sent_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        }
        if (!(((*(tdls_vdev)).discovery_sent_cnt) != 0)) {
            qdf_mc_timer_stop((((&raw mut (*(tdls_vdev)).peer_discovery_timer)) as *mut qdf_mc_timer_s));
        }
    }
    __qdf_trace_noop((0 as u32), ((b"[TDLS] vdev:%d action:%d (%s) sent_count:%u from peer=%pM link_status %d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(tdls_vdev)).vdev)) as i32), (14 as i32), ((b"TDLS_DISCOVERY_RESPONSE\0".as_ptr()) as *mut u8), (*(tdls_vdev)).discovery_sent_cnt, (((&raw mut ((*(curr_peer)).peer_mac).bytes)) as *mut u8), (*(curr_peer)).link_status);
    if (((((wlan_vdev_mlme_is_mlo_vdev((*(tdls_vdev)).vdev)) as i32)) != 0) && ((((*(curr_peer)).link_status) == ((0 as u32))))) {
        tdls_set_peer_link_status(curr_peer, (((1 as i32)) as u32), (0 as i32));
    }
    (*(curr_peer)).tdls_support = (1 as i32);
    if (((((1 as i32)) as u32)) != ((*(curr_peer)).link_status)) {
        return status;
    }
    tdls_cfg = (((&raw mut (*(tdls_vdev)).threshold_config)) as *mut tdls_config_params);
    if (((((*(curr_peer)).rssi) as i32)) > ((*(tdls_cfg)).rssi_trigger_threshold)) {
        tdls_set_peer_link_status(curr_peer, (((2 as i32)) as u32), (0 as i32));
        __qdf_trace_noop((0 as u32), ((b"Rssi Threshold met: %pM rssi = %d threshold= %d\0".as_ptr()) as *const u8), (((&raw mut ((*(curr_peer)).peer_mac).bytes)) as *mut u8), (((*(curr_peer)).rssi) as i32), (*(tdls_cfg)).rssi_trigger_threshold);
        qdf_mem_copy((((((&raw mut (indication).peer_mac)) as *mut u8)) as *mut core::ffi::c_void), ((mac) as *const core::ffi::c_void), (((6 as i32)) as u32));
        (indication).vdev = (*(tdls_vdev)).vdev;
        (((*(tdls_soc)).tdls_event_cb).unwrap_unchecked())((*(tdls_soc)).tdls_evt_cb_data, (((7 as i32)) as u32), (((&raw mut (indication))) as *mut tdls_osif_indication));
    } else {
        __qdf_trace_noop((0 as u32), ((b"Rssi Threshold not met: %pM rssi = %d threshold = %d \0".as_ptr()) as *const u8), (((&raw mut ((*(curr_peer)).peer_mac).bytes)) as *mut u8), (((*(curr_peer)).rssi) as i32), (*(tdls_cfg)).rssi_trigger_threshold);
        tdls_set_peer_link_status(curr_peer, (0 as u32), ((-1i128) as i32));
        if ((*(curr_peer)).discovery_attempt) != 0 {
            { let __lp = ((&raw mut (*(curr_peer)).discovery_attempt)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        }
    }
    return status;
}

// source line 666
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_indicate_teardown(mut tdls_vdev: *mut tdls_vdev_priv_obj, mut curr_peer: *mut tdls_peer, mut reason: u16) -> u32 {
    let mut tdls_soc: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut indication: tdls_osif_indication = core::mem::zeroed::<tdls_osif_indication>();
    if (((!(!(tdls_vdev).is_null()))) || ((!(!(curr_peer).is_null())))) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: %s is NULL\0".as_ptr()) as *const u8), ((b"tdls_indicate_teardown\0".as_ptr()) as *const u8), (if (!(!(tdls_vdev).is_null())) { ((b"tdls_vdev\0".as_ptr()) as *mut u8) } else { ((b"curr_peer\0".as_ptr()) as *mut u8) }));
        return (((16 as i32)) as u32);
    }
    tdls_soc = wlan_vdev_get_tdls_soc_obj((*(tdls_vdev)).vdev);
    if (!(!(tdls_soc).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: vdev:%d tdls_soc: is NULL\0".as_ptr()) as *const u8), ((b"tdls_indicate_teardown\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(tdls_vdev)).vdev)) as i32));
        return (((14 as i32)) as u32);
    }
    if (((*(curr_peer)).link_status) != ((((4 as i32)) as u32))) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: vdev:%d link state %d peer:%pM\0".as_ptr()) as *const u8), ((b"tdls_indicate_teardown\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(tdls_vdev)).vdev)) as i32), (*(curr_peer)).link_status, (((&raw mut ((*(curr_peer)).peer_mac).bytes)) as *mut u8));
        return (((4 as i32)) as u32);
    }
    tdls_set_peer_link_status(curr_peer, (((5 as i32)) as u32), ((-1i128) as i32));
    qdf_trace_msg((0 as u32), (((4 as i32)) as u32), ((b"%s: vdev:%d Teardown reason %d peer:%pM\0".as_ptr()) as *const u8), ((b"tdls_indicate_teardown\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(tdls_vdev)).vdev)) as i32), ((reason) as i32), (((&raw mut ((*(curr_peer)).peer_mac).bytes)) as *mut u8));
    if ((*(tdls_soc)).tdls_dp_vdev_update).is_some() {
        (((*(tdls_soc)).tdls_dp_vdev_update).unwrap_unchecked())((((((&raw mut (*(tdls_soc)).soc)) as *mut *mut wlan_objmgr_psoc)) as *mut core::ffi::c_void), wlan_vdev_get_id((*(tdls_vdev)).vdev), (*(tdls_soc)).tdls_update_dp_vdev_flags, ((0 as i32)) != 0);
    }
    (indication).reason = reason;
    (indication).vdev = (*(tdls_vdev)).vdev;
    qdf_mem_copy((((((&raw mut (indication).peer_mac)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(curr_peer)).peer_mac).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    if ((*(tdls_soc)).tdls_event_cb).is_some() {
        (((*(tdls_soc)).tdls_event_cb).unwrap_unchecked())((*(tdls_soc)).tdls_evt_cb_data, (((6 as i32)) as u32), (((&raw mut (indication))) as *mut tdls_osif_indication));
    }
    return (0 as u32);
}

// source line 729
unsafe extern "C" fn tdls_get_conn_info(mut tdls_soc: *mut tdls_soc_priv_obj, mut peer_mac: *mut qdf_mac_addr) -> *mut tdls_conn_info {
    let mut sta_idx: u8 = 0 as u8;
    {
        sta_idx = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = sta_idx; let __nv = (__old).wrapping_add(1); sta_idx = __nv; __old }; }
            if !(((((sta_idx) as i32)) < ((8 as i32)))) { break '__kf_loop_1; }
            if (!((qdf_mem_cmp((((((&raw mut (((*((((&raw mut (*(tdls_soc)).tdls_conn_info)) as *mut tdls_conn_info)).wrapping_offset((sta_idx) as isize))).peer_mac).bytes)) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut (*(peer_mac)).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0)) {
                __qdf_trace_noop((0 as u32), ((b"tdls peer exists idx %d %pM\0".as_ptr()) as *const u8), ((sta_idx) as i32), (((&raw mut (*(peer_mac)).bytes)) as *mut u8));
                ((*((((&raw mut (*(tdls_soc)).tdls_conn_info)) as *mut tdls_conn_info)).wrapping_offset((sta_idx) as isize))).index = sta_idx;
                return (((((((&raw mut (*(tdls_soc)).tdls_conn_info)) as *mut tdls_conn_info)).wrapping_offset((sta_idx) as isize))) as *mut tdls_conn_info);
            }
        }
    }
    qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: tdls peer does not exists\0".as_ptr()) as *const u8), ((b"tdls_get_conn_info\0".as_ptr()) as *const u8));
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_conn_info);
}

// source line 751
unsafe extern "C" fn tdls_ct_process_idle_handler(mut vdev: *mut wlan_objmgr_vdev, mut tdls_info: *mut tdls_conn_info) {
    let mut curr_peer: *mut tdls_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
    let mut tdls_vdev_obj: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    let mut tdls_soc_obj: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    if (((0 as u32)) != (tdls_get_vdev_objects(vdev, (((&raw mut (tdls_vdev_obj))) as *mut *mut tdls_vdev_priv_obj), (((&raw mut (tdls_soc_obj))) as *mut *mut tdls_soc_priv_obj)))) {
        return;
    }
    if (!((*(tdls_info)).valid_entry)) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: peer doesn't exists\0".as_ptr()) as *const u8), ((b"tdls_ct_process_idle_handler\0".as_ptr()) as *const u8));
        return;
    }
    curr_peer = tdls_find_peer(tdls_vdev_obj, (((((((((&raw mut ((*(tdls_info)).peer_mac).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const u8));
    if (!(!(curr_peer).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Invalid tdls idle timer expired\0".as_ptr()) as *const u8), ((b"tdls_ct_process_idle_handler\0".as_ptr()) as *const u8));
        return;
    }
    __qdf_trace_noop((0 as u32), ((b"%pM tx_pkt: %d, rx_pkt: %d, idle_packet_n: %d\0".as_ptr()) as *const u8), (((&raw mut ((*(curr_peer)).peer_mac).bytes)) as *mut u8), (((*(curr_peer)).tx_pkt) as i32), (((*(curr_peer)).rx_pkt) as i32), ((*(tdls_vdev_obj)).threshold_config).idle_packet_n);
    if (((((((*(curr_peer)).tx_pkt) as u32)) >= (((*(tdls_vdev_obj)).threshold_config).idle_packet_n))) || ((((((*(curr_peer)).rx_pkt) as u32)) >= (((*(tdls_vdev_obj)).threshold_config).idle_packet_n)))) {
        __qdf_trace_noop((0 as u32), ((b"tdls link to %pM back to normal, will stay\0".as_ptr()) as *const u8), (((&raw mut ((*(curr_peer)).peer_mac).bytes)) as *mut u8));
    } else {
        qdf_trace_msg((0 as u32), (((4 as i32)) as u32), ((b"%s: trigger tdls link to %pM down\0".as_ptr()) as *const u8), ((b"tdls_ct_process_idle_handler\0".as_ptr()) as *const u8), (((&raw mut ((*(curr_peer)).peer_mac).bytes)) as *mut u8));
        tdls_indicate_teardown(tdls_vdev_obj, curr_peer, (((26 as i32)) as u16));
    }
    return;
}

// source line 805
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_ct_idle_handler(mut user_data: *mut core::ffi::c_void) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut tdls_info: *mut tdls_conn_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_conn_info);
    let mut tdls_soc_obj: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut idx: u32 = 0 as u32;
    tdls_info = ((user_data) as *mut tdls_conn_info);
    if (!(!(tdls_info).is_null())) {
        return;
    }
    idx = (((*(tdls_info)).index) as u32);
    if ((((idx) == ((((255 as i32)) as u32)))) || (((idx) >= ((((8 as i32)) as u32))))) {
        __qdf_trace_noop((0 as u32), ((b"invalid peer index %d%pM\0".as_ptr()) as *const u8), idx, (((&raw mut ((*(tdls_info)).peer_mac).bytes)) as *mut u8));
        return;
    }
    tdls_soc_obj = { {
}
(((((((tdls_info) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((((32 as u64)).wrapping_add(((((idx) as u64)).wrapping_mul((9 as u64)))))) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut tdls_soc_priv_obj) };
    vdev = tdls_get_vdev((*(tdls_soc_obj)).soc, (((17 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Unable to fetch the vdev\0".as_ptr()) as *const u8), ((b"tdls_ct_idle_handler\0".as_ptr()) as *const u8));
        return;
    }
    tdls_ct_process_idle_handler(vdev, tdls_info);
    wlan_objmgr_vdev_release_ref(vdev, (((17 as i32)) as u32));
}

// source line 849
unsafe extern "C" fn tdls_ct_process_idle_and_discovery(mut curr_peer: *mut tdls_peer, mut tdls_vdev_obj: *mut tdls_vdev_priv_obj, mut tdls_soc_obj: *mut tdls_soc_priv_obj) {
    let mut valid_peers: u16 = (*(tdls_soc_obj)).connected_peer_count;
    if (((((((((*(curr_peer)).tx_pkt) as i32)).wrapping_add((((*(curr_peer)).rx_pkt) as i32)))) as u32)) < (((*(tdls_vdev_obj)).threshold_config).tx_packet_n)) {
        return;
    }
    if ((((valid_peers) as i32)) > ((8 as i32))) {
        qdf_trace_msg((0 as u32), (((4 as i32)) as u32), ((b"%s: Maximum peers connected already! %d\0".as_ptr()) as *const u8), ((b"tdls_ct_process_idle_and_discovery\0".as_ptr()) as *const u8), ((valid_peers) as i32));
        return;
    }
    qdf_trace_msg((0 as u32), (((4 as i32)) as u32), ((b"%s: vdev:%d Throughput trigger TDLS discovery\0".as_ptr()) as *const u8), ((b"tdls_ct_process_idle_and_discovery\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(tdls_vdev_obj)).vdev)) as i32));
    (*(tdls_vdev_obj)).curr_candidate = curr_peer;
    tdls_implicit_send_discovery_request(tdls_vdev_obj);
}

// source line 882
unsafe extern "C" fn tdls_ct_process_connected_link(mut curr_peer: *mut tdls_peer, mut tdls_vdev: *mut tdls_vdev_priv_obj, mut tdls_soc: *mut tdls_soc_priv_obj) {
    __qdf_trace_noop((0 as u32), ((b"Peer: %pM idle_packet_n:%d tx_pkt:%d rx_pkt:%d idle_timer_initialised:%d\0".as_ptr()) as *const u8), (((&raw mut ((*(curr_peer)).peer_mac).bytes)) as *mut u8), ((*(tdls_vdev)).threshold_config).idle_packet_n, (((*(curr_peer)).tx_pkt) as i32), (((*(curr_peer)).rx_pkt) as i32), (((*(curr_peer)).is_peer_idle_timer_initialised) as i32));
    if (((((*(tdls_vdev)).threshold_config).idle_packet_n) != 0) && ((((((((*(curr_peer)).tx_pkt) as u32)) < (((*(tdls_vdev)).threshold_config).idle_packet_n))) && ((((((*(curr_peer)).rx_pkt) as u32)) < (((*(tdls_vdev)).threshold_config).idle_packet_n)))))) {
        if (!((*(curr_peer)).is_peer_idle_timer_initialised)) {
            let mut tdls_info: *mut tdls_conn_info = tdls_get_conn_info(tdls_soc, (((&raw mut (*(curr_peer)).peer_mac)) as *mut qdf_mac_addr));
            qdf_mc_timer_init((((&raw mut (*(curr_peer)).peer_idle_timer)) as *mut qdf_mc_timer_s), (0 as u32), Some(tdls_ct_idle_handler), ((tdls_info) as *mut core::ffi::c_void));
            (*(curr_peer)).is_peer_idle_timer_initialised = ((1 as i32)) != 0;
        }
        if (((((21 as i32)) as u32)) != (((*(curr_peer)).peer_idle_timer).state)) {
            qdf_trace_msg((0 as u32), (((3 as i32)) as u32), ((b"%s: Tx/Rx Idle timer start: %pM\0".as_ptr()) as *const u8), ((b"tdls_ct_process_connected_link\0".as_ptr()) as *const u8), (((&raw mut ((*(curr_peer)).peer_mac).bytes)) as *mut u8));
            tdls_timer_restart((*(tdls_vdev)).vdev, (((&raw mut (*(curr_peer)).peer_idle_timer)) as *mut qdf_mc_timer_s), ((*(tdls_vdev)).threshold_config).idle_timeout_t);
        }
    } else {
        if (((((21 as i32)) as u32)) == (((*(curr_peer)).peer_idle_timer).state)) {
            qdf_trace_msg((0 as u32), (((3 as i32)) as u32), ((b"%s: Tx/Rx Idle timer stop: %pM\0".as_ptr()) as *const u8), ((b"tdls_ct_process_connected_link\0".as_ptr()) as *const u8), (((&raw mut ((*(curr_peer)).peer_mac).bytes)) as *mut u8));
            qdf_mc_timer_stop((((&raw mut (*(curr_peer)).peer_idle_timer)) as *mut qdf_mc_timer_s));
        }
    }
}

// source line 940
unsafe extern "C" fn tdls_ct_process_cap_supported(mut curr_peer: *mut tdls_peer, mut tdls_vdev: *mut tdls_vdev_priv_obj, mut tdls_soc_obj: *mut tdls_soc_priv_obj) {
    if ((((((*(curr_peer)).rx_pkt) as i32)) != 0) || (((((*(curr_peer)).tx_pkt) as i32)) != 0)) {
        __qdf_trace_noop((0 as u32), ((b"%pMlink_status %d tdls_support %d tx %d rx %d rssi %d vdev %d\0".as_ptr()) as *const u8), (((&raw mut ((*(curr_peer)).peer_mac).bytes)) as *mut u8), (*(curr_peer)).link_status, (*(curr_peer)).tdls_support, (((*(curr_peer)).tx_pkt) as i32), (((*(curr_peer)).rx_pkt) as i32), (((*(curr_peer)).rssi) as i32), ((wlan_vdev_get_id((*(tdls_vdev)).vdev)) as i32));
    }
    match (((*(curr_peer)).link_status) as i128) {
        0 | 1 => '__kf_sw_1: {
            if (((!((*(curr_peer)).is_forced_peer))) && ((((((*(tdls_soc_obj)).tdls_configs).tdls_feature_flags) & ((((128 as i32)) as u32)))) != 0)) {
                break '__kf_sw_1;
            }
            tdls_ct_process_idle_and_discovery(curr_peer, tdls_vdev, tdls_soc_obj);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            tdls_ct_process_connected_link(curr_peer, tdls_vdev, tdls_soc_obj);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
}

// source line 981
unsafe extern "C" fn tdls_ct_process_cap_unknown(mut curr_peer: *mut tdls_peer, mut tdls_vdev: *mut tdls_vdev_priv_obj, mut tdls_soc: *mut tdls_soc_priv_obj) {
    if (((!((*(curr_peer)).is_forced_peer))) && ((((((*(tdls_soc)).tdls_configs).tdls_feature_flags) & ((((128 as i32)) as u32)))) != 0)) {
        return;
    }
    if ((((((*(curr_peer)).rx_pkt) as i32)) != 0) || (((((*(curr_peer)).tx_pkt) as i32)) != 0)) {
        __qdf_trace_noop((0 as u32), ((b"%pM link_status %d tdls_support %d tx %d rx %d vdev %d\0".as_ptr()) as *const u8), (((&raw mut ((*(curr_peer)).peer_mac).bytes)) as *mut u8), (*(curr_peer)).link_status, (*(curr_peer)).tdls_support, (((*(curr_peer)).tx_pkt) as i32), (((*(curr_peer)).rx_pkt) as i32), ((wlan_vdev_get_id((*(tdls_vdev)).vdev)) as i32));
    }
    if (((((((4 as i32)) as u32)) == ((*(curr_peer)).link_status))) || ((((((5 as i32)) as u32)) == ((*(curr_peer)).link_status)))) {
        return;
    }
    if ((((((*(curr_peer)).is_forced_peer) as i32)) != 0) || ((((((*(curr_peer)).discovery_attempt) as u32)) < (((*(tdls_vdev)).threshold_config).discovery_tries_n)))) {
        __qdf_trace_noop((0 as u32), ((b"TDLS initiate discovery is_forced_peer:%d disc_attempts:%d\0".as_ptr()) as *const u8), (((*(curr_peer)).is_forced_peer) as i32), (((*(curr_peer)).discovery_attempt) as i32));
        (*(tdls_vdev)).curr_candidate = curr_peer;
        tdls_implicit_send_discovery_request(tdls_vdev);
        return;
    }
    if (((*(curr_peer)).link_status) != ((((3 as i32)) as u32))) {
        __qdf_trace_noop((0 as u32), ((b"vdev:%d %pM set link not supported \0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(tdls_vdev)).vdev)) as i32), (((&raw mut ((*(curr_peer)).peer_mac).bytes)) as *mut u8));
        (*(curr_peer)).tdls_support = ((-1i128) as i32);
        tdls_set_peer_link_status(curr_peer, (0 as u32), ((-2i128) as i32));
    }
}

// source line 1037
unsafe extern "C" fn tdls_ct_process_peers(mut curr_peer: *mut tdls_peer, mut tdls_vdev_obj: *mut tdls_vdev_priv_obj, mut tdls_soc_obj: *mut tdls_soc_priv_obj) {
    match (((*(curr_peer)).tdls_support) as i128) {
        1 => '__kf_sw_1: {
            tdls_ct_process_cap_supported(curr_peer, tdls_vdev_obj, tdls_soc_obj);
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            tdls_ct_process_cap_unknown(curr_peer, tdls_vdev_obj, tdls_soc_obj);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
}

// source line 1055
unsafe extern "C" fn tdls_ct_process_handler(mut vdev: *mut wlan_objmgr_vdev) {
    let mut i: i32 = 0 as i32;
    let mut head: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut list_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut curr_peer: *mut tdls_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
    let mut status: u32 = 0 as u32;
    let mut tdls_vdev_obj: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    let mut tdls_soc_obj: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    status = tdls_get_vdev_objects(vdev, (((&raw mut (tdls_vdev_obj))) as *mut *mut tdls_vdev_priv_obj), (((&raw mut (tdls_soc_obj))) as *mut *mut tdls_soc_priv_obj));
    if (((0 as u32)) != (status)) {
        return;
    }
    if (!((*(tdls_soc_obj)).enable_tdls_connection_tracker)) {
        qdf_trace_msg((0 as u32), (((4 as i32)) as u32), ((b"%s: vdev:%d Connection tracker is disabled\0".as_ptr()) as *const u8), ((b"tdls_ct_process_handler\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        return;
    }
    tdls_ct_sampling_tx_rx(tdls_vdev_obj, tdls_soc_obj);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((16 as i32)))) { break '__kf_loop_1; }
            head = (((((((&raw mut (*(tdls_vdev_obj)).peer_list)) as *mut qdf_list_s)).wrapping_offset((i) as isize))) as *mut qdf_list_s);
            status = qdf_list_peek_front(head, (((&raw mut (list_node))) as *mut *mut list_head));
            '__kf_loop_2: while (((0 as u32)) == (status)) {
                curr_peer = { {
}
(((((((list_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut tdls_peer) };
                tdls_ct_process_peers(curr_peer, tdls_vdev_obj, tdls_soc_obj);
                (*(curr_peer)).tx_pkt = (0 as u16);
                (*(curr_peer)).rx_pkt = (0 as u16);
                status = qdf_list_peek_next(head, list_node, (((&raw mut (list_node))) as *mut *mut list_head));
            }
        }
    }
    tdls_timer_restart((*(tdls_vdev_obj)).vdev, (((&raw mut (*(tdls_vdev_obj)).peer_update_timer)) as *mut qdf_mc_timer_s), ((*(tdls_vdev_obj)).threshold_config).tx_period_t);
}

// source line 1099
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_ct_handler(mut user_data: *mut core::ffi::c_void) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut link_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = 0 as u32;
    if (!(!(user_data).is_null())) {
        return;
    }
    vdev = ((user_data) as *mut wlan_objmgr_vdev);
    if (!(!(vdev).is_null())) {
        return;
    }
    link_vdev = tdls_mlo_get_tdls_link_vdev(vdev);
    if !(link_vdev).is_null() {
        status = wlan_objmgr_vdev_try_get_ref(link_vdev, (((17 as i32)) as u32));
        if (((0 as u32)) == (status)) {
            tdls_ct_process_handler(link_vdev);
            wlan_objmgr_vdev_release_ref(link_vdev, (((17 as i32)) as u32));
        }
    } else {
        tdls_ct_process_handler(vdev);
    }
}

// source line 1126
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_set_tdls_offchannel(mut tdls_soc: *mut tdls_soc_priv_obj, mut offchannel: i32) -> i32 {
    let mut tdls_feature_flags: u32 = ((*(tdls_soc)).tdls_configs).tdls_feature_flags;
    if (((((tdls_feature_flags) & ((((1 as i32)) as u32)))) != 0) && ((((((((((2 as i32)) as u32)) == ((*(tdls_soc)).tdls_current_mode))) || ((((((3 as i32)) as u32)) == ((*(tdls_soc)).tdls_current_mode))))) || ((((((4 as i32)) as u32)) == ((*(tdls_soc)).tdls_current_mode)))))) {
        if ((((offchannel) < ((1 as i32)))) || (((offchannel) > ((165 as i32))))) {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Invalid tdls off channel %u\0".as_ptr()) as *const u8), ((b"tdls_set_tdls_offchannel\0".as_ptr()) as *const u8), offchannel);
            return ((22 as i32)).wrapping_neg();
        }
    } else {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Either TDLS or TDLS Off-channel is not enabled\0".as_ptr()) as *const u8), ((b"tdls_set_tdls_offchannel\0".as_ptr()) as *const u8));
        return ((524 as i32)).wrapping_neg();
    }
    qdf_trace_msg((0 as u32), (((4 as i32)) as u32), ((b"%s: change tdls off channel from %d to %d\0".as_ptr()) as *const u8), ((b"tdls_set_tdls_offchannel\0".as_ptr()) as *const u8), (((*(tdls_soc)).tdls_off_channel) as i32), offchannel);
    (*(tdls_soc)).tdls_off_channel = ((offchannel) as u8);
    return (0 as i32);
}

// source line 1152
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_set_tdls_secoffchanneloffset(mut tdls_soc: *mut tdls_soc_priv_obj, mut offchanoffset: i32) -> i32 {
    let mut tdls_feature_flags: u32 = ((*(tdls_soc)).tdls_configs).tdls_feature_flags;
    if (((!((((tdls_feature_flags) & ((((1 as i32)) as u32)))) != 0))) || ((((((1 as i32)) as u32)) >= ((*(tdls_soc)).tdls_current_mode)))) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Either TDLS or TDLS Off-channel is not enabled\0".as_ptr()) as *const u8), ((b"tdls_set_tdls_secoffchanneloffset\0".as_ptr()) as *const u8));
        return ((524 as i32)).wrapping_neg();
    }
    (*(tdls_soc)).tdls_channel_offset = (((255 as i32)) as u16);
    match ((offchanoffset) as i128) {
        0 => '__kf_sw_1: {
            (*(tdls_soc)).tdls_channel_offset = (0 as u16);
            break '__kf_sw_1;
        },
        40 => '__kf_sw_1: {
            (*(tdls_soc)).tdls_channel_offset = (((3 as i32)) as u16);
            break '__kf_sw_1;
        },
        -40 => '__kf_sw_1: {
            (*(tdls_soc)).tdls_channel_offset = (((1 as i32)) as u16);
            break '__kf_sw_1;
        },
        80 => '__kf_sw_1: {
            (*(tdls_soc)).tdls_channel_offset = (((4 as i32)) as u16);
            break '__kf_sw_1;
        },
        160 => '__kf_sw_1: {
            (*(tdls_soc)).tdls_channel_offset = (((5 as i32)) as u16);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Invalid tdls secondary off channel offset %d\0".as_ptr()) as *const u8), ((b"tdls_set_tdls_secoffchanneloffset\0".as_ptr()) as *const u8), offchanoffset);
            return ((22 as i32)).wrapping_neg();
        },
    }
    qdf_trace_msg((0 as u32), (((4 as i32)) as u32), ((b"%s: change tdls secondary off channel offset to 0x%x\0".as_ptr()) as *const u8), ((b"tdls_set_tdls_secoffchanneloffset\0".as_ptr()) as *const u8), (((*(tdls_soc)).tdls_channel_offset) as i32));
    return (0 as i32);
}

// source line 1195
#[inline(always)]
unsafe extern "C" fn tdls_update_opclass(mut psoc: *mut wlan_objmgr_psoc, mut params: *mut tdls_channel_switch_params) {
    (*(params)).oper_class = tdls_find_opclass(psoc, (*(params)).tdls_off_ch, (*(params)).tdls_off_ch_bw_offset);
    if ((*(params)).oper_class) != 0 {
        return;
    }
    if (((((*(params)).tdls_off_ch_bw_offset) as i32)) == ((3 as i32))) {
        (*(params)).oper_class = tdls_find_opclass(psoc, (*(params)).tdls_off_ch, (((1 as i32)) as u8));
    } else {
        if (((((*(params)).tdls_off_ch_bw_offset) as i32)) == ((1 as i32))) {
            (*(params)).oper_class = tdls_find_opclass(psoc, (*(params)).tdls_off_ch, (((3 as i32)) as u8));
        }
    }
}

// source line 1215
#[inline(always)]
unsafe extern "C" fn tdls_update_peer_off_channel_list(mut pdev: *mut wlan_objmgr_pdev, mut tdls_soc: *mut tdls_soc_priv_obj, mut vdev: *mut wlan_objmgr_vdev, mut peer: *mut tdls_peer, mut params: *mut tdls_channel_switch_params) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    let mut peer_info: *mut tdls_peer_update_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer_update_state);
    let mut off_channels: *mut tdls_ch_params = (((&raw mut (*(params)).allowed_off_channels)) as *mut tdls_ch_params);
    let mut i: u16 = 0 as u16;
    let mut freq: u32 = 0 as u32;
    let mut peer_freq: u32 = 0 as u32;
    if (!((wlan_psoc_nif_fw_ext2_cap_get(psoc, (((256 as i32)) as u32))) != 0)) {
        __qdf_trace_noop((0 as u32), ((b"TDLS Concurrencies FW cap is not supported\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    if (!(policy_mgr_get_allowed_tdls_offchannel_freq(psoc, vdev, (((&raw mut (freq))) as *mut u32)))) {
        __qdf_trace_noop((0 as u32), ((b"off channel not allowed for current concurrency\0".as_ptr()) as *const u8));
        return (((11 as i32)) as u32);
    }
    if (freq) != 0 {
        (*(params)).tdls_off_ch = wlan_reg_freq_to_chan(pdev, freq);
        (*(params)).tdls_off_chan_freq = freq;
        if ((((((*(tdls_soc)).tdls_off_channel) as i32)) != 0) && ((((((*(tdls_soc)).tdls_channel_offset) as i32)) != ((255 as i32))))) {
            tdls_update_opclass(psoc, params);
        } else {
            if ((((((*(peer)).off_channel_capable) as i32)) != 0) && (((*(peer)).pref_off_chan_freq) != 0)) {
                (*(params)).oper_class = tdls_get_opclass_from_bandwidth(vdev, (*(params)).tdls_off_chan_freq, (*(peer)).pref_off_chan_width, (((&raw mut (*(params)).tdls_off_ch_bw_offset)) as *mut u8));
            }
        }
    }
    peer_info = ((__qdf_mem_malloc((1092u64), ((b"tdls_update_peer_off_channel_list\0".as_ptr()) as *const u8), (((1261 as i32)) as u32))) as *mut tdls_peer_update_state);
    if (!(!(peer_info).is_null())) {
        return (((2 as i32)) as u32);
    }
    tdls_extract_peer_state_param(peer_info, peer);
    (*(params)).num_off_channels = (0 as u16);
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((((*(peer_info)).peer_cap).peer_chanlen) as i32)))) { break '__kf_loop_1; }
            peer_freq = ((*((((&raw mut ((*(peer_info)).peer_cap).peer_chan)) as *mut tdls_ch_params)).wrapping_offset((i) as isize))).ch_freq;
            if (((((!((freq) != 0))) || (((freq) == (peer_freq))))) && ((((!(wlan_reg_is_24ghz_ch_freq(peer_freq)))) || ((((((wlan_reg_is_6ghz_chan_freq(((peer_freq) as u16))) as i32)) != 0) && ((((tdls_is_6g_freq_allowed(pdev, peer_freq)) as i32)) != 0)))))) {
                (*(off_channels).wrapping_offset(((*(params)).num_off_channels) as isize)) = (*((((&raw mut ((*(peer_info)).peer_cap).peer_chan)) as *mut tdls_ch_params)).wrapping_offset((i) as isize));
                __qdf_trace_noop((0 as u32), ((b"allowd_chan:%d idx:%d\0".as_ptr()) as *const u8), ((*(off_channels).wrapping_offset(((*(params)).num_off_channels) as isize))).ch_freq, (((*(params)).num_off_channels) as i32));
                { let __lp = ((&raw mut (*(params)).num_off_channels)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
        }
    }
    __qdf_trace_noop((0 as u32), ((b"Num allowed off channels:%d freq:%u\0".as_ptr()) as *const u8), (((*(params)).num_off_channels) as i32), freq);
    __qdf_mem_free(((peer_info) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 1306
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_set_tdls_offchannelmode(mut vdev: *mut wlan_objmgr_vdev, mut offchanmode: i32) -> i32 {
    let mut conn_peer: *mut tdls_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
    let mut chan_switch_params: *mut tdls_channel_switch_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_channel_switch_params);
    let mut status: u32 = (((16 as i32)) as u32);
    let mut ret_value: i32 = (0 as i32);
    let mut tdls_vdev: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    let mut tdls_soc: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut tdls_feature_flags: u32 = 0 as u32;
    let mut pdev: *mut wlan_objmgr_pdev = wlan_vdev_get_pdev(vdev);
    status = tdls_get_vdev_objects(vdev, (((&raw mut (tdls_vdev))) as *mut *mut tdls_vdev_priv_obj), (((&raw mut (tdls_soc))) as *mut *mut tdls_soc_priv_obj));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: vdev:%d Unable to fetch vdev objects\0".as_ptr()) as *const u8), ((b"tdls_set_tdls_offchannelmode\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        return ((22 as i32)).wrapping_neg();
    }
    if ((((offchanmode) < ((1 as i32)))) || (((offchanmode) > ((3 as i32))))) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: vdev:%d Invalid tdls off channel mode %d\0".as_ptr()) as *const u8), ((b"tdls_set_tdls_offchannelmode\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), offchanmode);
        return ((22 as i32)).wrapping_neg();
    }
    if ((wlan_vdev_is_up(vdev)) != ((0 as u32))) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: vdev:%d tdls off channel req in not associated state %d\0".as_ptr()) as *const u8), ((b"tdls_set_tdls_offchannelmode\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), offchanmode);
        return ((1 as i32)).wrapping_neg();
    }
    tdls_feature_flags = ((*(tdls_soc)).tdls_configs).tdls_feature_flags;
    if (((!((((tdls_feature_flags) & ((((1 as i32)) as u32)))) != 0))) || ((((((1 as i32)) as u32)) >= ((*(tdls_soc)).tdls_current_mode)))) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: vdev:%d TDLS %sis not enabled. current_mode:%d\0".as_ptr()) as *const u8), ((b"tdls_set_tdls_offchannelmode\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), (if (!((((tdls_feature_flags) & ((((1 as i32)) as u32)))) != 0)) { ((b"Off-Channel \0".as_ptr()) as *mut u8) } else { ((b"\0".as_ptr()) as *mut u8) }), (*(tdls_soc)).tdls_current_mode);
        return ((524 as i32)).wrapping_neg();
    }
    conn_peer = tdls_find_first_connected_peer(tdls_vdev);
    if (!(!(conn_peer).is_null())) {
        __qdf_trace_noop((0 as u32), ((b"vdev:%d No TDLS Connected Peer\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        return ((1 as i32)).wrapping_neg();
    }
    qdf_trace_msg((0 as u32), (((4 as i32)) as u32), ((b"%s: vdev:%d TDLS off_chan_mode=%d tdls_off_channel %d offchanoffset %d peer_off_chan_cap:%d peer_pref_off_chan_freq:%d\0".as_ptr()) as *const u8), ((b"tdls_set_tdls_offchannelmode\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), offchanmode, (((*(tdls_soc)).tdls_off_channel) as i32), (((*(tdls_soc)).tdls_channel_offset) as i32), (((*(conn_peer)).off_channel_capable) as i32), (*(conn_peer)).pref_off_chan_freq);
    chan_switch_params = ((__qdf_mem_malloc((1048u64), ((b"tdls_set_tdls_offchannelmode\0".as_ptr()) as *const u8), (((1362 as i32)) as u32))) as *mut tdls_channel_switch_params);
    if (!(!(chan_switch_params).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    match ((offchanmode) as i128) {
        1 => '__kf_sw_1: {
            if ((((((*(tdls_soc)).tdls_off_channel) as i32)) != 0) && ((((((*(tdls_soc)).tdls_channel_offset) as i32)) != ((255 as i32))))) {
                (*(chan_switch_params)).tdls_off_ch = (*(tdls_soc)).tdls_off_channel;
                (*(chan_switch_params)).tdls_off_ch_bw_offset = (((*(tdls_soc)).tdls_channel_offset) as u8);
                tdls_update_opclass(wlan_pdev_get_psoc(pdev), chan_switch_params);
            } else {
                if ((((((*(conn_peer)).off_channel_capable) as i32)) != 0) && (((*(conn_peer)).pref_off_chan_freq) != 0)) {
                    (*(chan_switch_params)).tdls_off_ch = wlan_reg_freq_to_chan(pdev, (*(conn_peer)).pref_off_chan_freq);
                    (*(chan_switch_params)).oper_class = tdls_get_opclass_from_bandwidth(vdev, (*(conn_peer)).pref_off_chan_freq, (*(conn_peer)).pref_off_chan_width, (((&raw mut (*(chan_switch_params)).tdls_off_ch_bw_offset)) as *mut u8));
                    (*(chan_switch_params)).tdls_off_chan_freq = (*(conn_peer)).pref_off_chan_freq;
                } else {
                    qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: vdev:%d TDLS off-channel params are not set yet\0".as_ptr()) as *const u8), ((b"tdls_set_tdls_offchannelmode\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
                    __qdf_mem_free(((chan_switch_params) as *mut core::ffi::c_void));
                    return ((22 as i32)).wrapping_neg();
                }
            }
            (*(conn_peer)).pref_off_chan_freq = ((wlan_reg_chan_opclass_to_freq((*(chan_switch_params)).tdls_off_ch, (*(chan_switch_params)).oper_class, ((0 as i32)) != 0)) as u32);
            if (!(((*(conn_peer)).pref_off_chan_freq) != 0)) {
                __qdf_trace_noop_ret((0 as u32), ((b"Invalid op_class %d\0".as_ptr()) as *const u8), (((*(chan_switch_params)).oper_class) as i32));
            }
            (*(conn_peer)).op_class_for_pref_off_chan = (*(chan_switch_params)).oper_class;
            status = tdls_update_peer_off_channel_list(pdev, tdls_soc, vdev, conn_peer, chan_switch_params);
            if (((0 as u32)) != (status)) {
                __qdf_mem_free(((chan_switch_params) as *mut core::ffi::c_void));
                return ((22 as i32)).wrapping_neg();
            }
            break '__kf_sw_1;
        },
        2 | 3 => '__kf_sw_1: {
            (*(chan_switch_params)).tdls_off_ch = (0 as u8);
            (*(chan_switch_params)).tdls_off_ch_bw_offset = (0 as u8);
            (*(chan_switch_params)).oper_class = (0 as u8);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Incorrect Parameters mode: %d tdls_off_channel: %d offchanoffset: %d\0".as_ptr()) as *const u8), ((b"tdls_set_tdls_offchannelmode\0".as_ptr()) as *const u8), offchanmode, (((*(tdls_soc)).tdls_off_channel) as i32), (((*(tdls_soc)).tdls_channel_offset) as i32));
            __qdf_mem_free(((chan_switch_params) as *mut core::ffi::c_void));
            return ((22 as i32)).wrapping_neg();
        },
    }
    (*(chan_switch_params)).vdev_id = (((*(tdls_vdev)).session_id) as u32);
    (*(chan_switch_params)).tdls_sw_mode = ((offchanmode) as u8);
    (*(chan_switch_params)).is_responder = (*(conn_peer)).is_responder;
    qdf_mem_copy((((((&raw mut (*(chan_switch_params)).peer_mac_addr)) as *mut [u8; 6])) as *mut core::ffi::c_void), (((((&raw mut ((*(conn_peer)).peer_mac).bytes)) as *mut [u8; 6])) as *const core::ffi::c_void), (((6 as i32)) as u32));
    qdf_trace_msg((0 as u32), (((4 as i32)) as u32), ((b"%s: Peer %pM vdevId: %d, off channel: %d, offset: %d, num_allowed_off_chan:%d mode: %d, is_responder: %d\0".as_ptr()) as *const u8), ((b"tdls_set_tdls_offchannelmode\0".as_ptr()) as *const u8), (((&raw mut (*(chan_switch_params)).peer_mac_addr)) as *mut u8), (*(chan_switch_params)).vdev_id, (((*(chan_switch_params)).tdls_off_ch) as i32), (((*(chan_switch_params)).tdls_off_ch_bw_offset) as i32), (((*(chan_switch_params)).num_off_channels) as i32), (((*(chan_switch_params)).tdls_sw_mode) as i32), (((*(chan_switch_params)).is_responder) as i32));
    status = tgt_tdls_set_offchan_mode((*(tdls_soc)).soc, chan_switch_params);
    if (((0 as u32)) != (status)) {
        __qdf_mem_free(((chan_switch_params) as *mut core::ffi::c_void));
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Failed to send channel switch request to wmi\0".as_ptr()) as *const u8), ((b"tdls_set_tdls_offchannelmode\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (*(tdls_soc)).tdls_fw_off_chan_mode = offchanmode;
    __qdf_mem_free(((chan_switch_params) as *mut core::ffi::c_void));
    return ret_value;
}

// source line 1464
unsafe extern "C" fn tdls_delete_all_tdls_peers_flush_cb(mut msg: *mut scheduler_msg) -> u32 {
    if ((!(msg).is_null()) && (!((*(msg)).bodyptr).is_null())) {
        __qdf_mem_free((*(msg)).bodyptr);
        (*(msg)).bodyptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    return (0 as u32);
}

// source line 1482
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_delete_all_tdls_peers(mut vdev: *mut wlan_objmgr_vdev, mut tdls_soc: *mut tdls_soc_priv_obj) -> u32 {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut del_msg: *mut tdls_del_all_tdls_peers = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_del_all_tdls_peers);
    let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut status: u32 = 0 as u32;
    peer = wlan_objmgr_vdev_try_get_bsspeer(vdev, (((16 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: bss peer is null\0".as_ptr()) as *const u8), ((b"tdls_delete_all_tdls_peers\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    del_msg = ((__qdf_mem_malloc((10u64), ((b"tdls_delete_all_tdls_peers\0".as_ptr()) as *const u8), (((1496 as i32)) as u32))) as *mut tdls_del_all_tdls_peers);
    if (!(!(del_msg).is_null())) {
        wlan_objmgr_peer_release_ref(peer, (((16 as i32)) as u32));
        return (((16 as i32)) as u32);
    }
    qdf_mem_copy((((((&raw mut ((*(del_msg)).bssid).bytes)) as *mut u8)) as *mut core::ffi::c_void), ((wlan_peer_get_macaddr(peer)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    wlan_objmgr_peer_release_ref(peer, (((16 as i32)) as u32));
    (*(del_msg)).msg_type = (*(tdls_soc)).tdls_del_all_peers;
    (*(del_msg)).msg_len = (((10u64)) as u16);
    qdf_mem_zero((((((&raw mut (msg))) as *mut scheduler_msg)) as *mut core::ffi::c_void), (((48u64)) as u32));
    __qdf_trace_noop((0 as u32), ((b"vdev %d sending delete all peers req to PE\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
    (msg).r#type = (*(del_msg)).msg_type;
    (msg).bodyptr = ((del_msg) as *mut core::ffi::c_void);
    (msg).flush_callback = Some(tdls_delete_all_tdls_peers_flush_cb);
    status = scheduler_post_message_debug((0 as u32), (((53 as i32)) as u32), (((53 as i32)) as u32), (((&raw mut (msg))) as *mut scheduler_msg), (1522 as i32), ((b"tdls_delete_all_tdls_peers\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: post delete all peer req failed, status %d\0".as_ptr()) as *const u8), ((b"tdls_delete_all_tdls_peers\0".as_ptr()) as *const u8), status);
        __qdf_mem_free(((del_msg) as *mut core::ffi::c_void));
    }
    return status;
}

// source line 1531
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_disable_offchan_and_teardown_links(mut vdev: *mut wlan_objmgr_vdev) {
    let mut connected_tdls_peers: u16 = (0 as u16);
    let mut staidx: u8 = 0 as u8;
    let mut curr_peer: *mut tdls_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer);
    let mut tdls_vdev: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    let mut tdls_soc: *mut tdls_soc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_soc_priv_obj);
    let mut status: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    let mut tdls_in_progress: bool = ((0 as i32)) != 0;
    let mut is_mlo_vdev: bool = wlan_vdev_mlme_is_mlo_vdev(vdev);
    if is_mlo_vdev {
        __qdf_trace_noop((0 as u32), ((b"try to set ml vdev %d to unforce\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        tdls_set_link_unforce(vdev);
    }
    status = tdls_get_vdev_objects(vdev, (((&raw mut (tdls_vdev))) as *mut *mut tdls_vdev_priv_obj), (((&raw mut (tdls_soc))) as *mut *mut tdls_soc_priv_obj));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: tdls objects are NULL \0".as_ptr()) as *const u8), ((b"tdls_disable_offchan_and_teardown_links\0".as_ptr()) as *const u8));
        return;
    }
    connected_tdls_peers = (*(tdls_soc)).connected_peer_count;
    if !(tdls_is_progress(tdls_vdev, (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (0 as u8))).is_null() {
        tdls_in_progress = ((1 as i32)) != 0;
    }
    if (!((((((connected_tdls_peers) as i32)) != 0) || ((((tdls_in_progress) as i32)) != 0)))) {
        vdev_id = wlan_vdev_get_id(vdev);
        __qdf_trace_noop((0 as u32), ((b"vdev:%d is_ml_vdev:%d tdls_in_prog:%d conn_peers:%d Disable tdls at FW as second interface is coming up\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((is_mlo_vdev) as i32), ((tdls_in_progress) as i32), ((connected_tdls_peers) as i32));
        tdls_send_update_to_fw(tdls_vdev, tdls_soc, ((1 as i32)) != 0, ((1 as i32)) != 0, ((0 as i32)) != 0, vdev_id);
        return;
    }
    tdls_set_tdls_offchannel(tdls_soc, ((((*(tdls_soc)).tdls_configs).tdls_pre_off_chan_num) as i32));
    tdls_set_tdls_secoffchanneloffset(tdls_soc, (40 as i32));
    tdls_set_tdls_offchannelmode(vdev, (3 as i32));
    tdls_delete_all_tdls_peers(vdev, tdls_soc);
    {
        staidx = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = staidx; let __nv = (__old).wrapping_add(1); staidx = __nv; __old }; }
            if !(((((staidx) as i32)) < ((((*(tdls_soc)).max_num_tdls_sta) as i32)))) { break '__kf_loop_1; }
            if (!(((*((((&raw mut (*(tdls_soc)).tdls_conn_info)) as *mut tdls_conn_info)).wrapping_offset((staidx) as isize))).valid_entry)) {
                continue '__kf_loop_1;
            }
            if ((((((*((((&raw mut (*(tdls_soc)).tdls_conn_info)) as *mut tdls_conn_info)).wrapping_offset((staidx) as isize))).session_id) as i32)) != (((wlan_vdev_get_id(vdev)) as i32))) {
                continue '__kf_loop_1;
            }
            curr_peer = tdls_find_all_peer(tdls_soc, (((((&raw mut (((*((((&raw mut (*(tdls_soc)).tdls_conn_info)) as *mut tdls_conn_info)).wrapping_offset((staidx) as isize))).peer_mac).bytes)) as *mut u8)) as *const u8));
            if (!(!(curr_peer).is_null())) {
                continue '__kf_loop_1;
            }
            qdf_trace_msg((0 as u32), (((4 as i32)) as u32), ((b"%s: vdev %d indicate TDLS teardown %pM\0".as_ptr()) as *const u8), ((b"tdls_disable_offchan_and_teardown_links\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(tdls_vdev)).vdev)) as i32), (((&raw mut ((*(curr_peer)).peer_mac).bytes)) as *mut u8));
            status = tdls_indicate_teardown(tdls_vdev, curr_peer, (((26 as i32)) as u16));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: vdev %d teardown indication failed for peer %pM\0".as_ptr()) as *const u8), ((b"tdls_disable_offchan_and_teardown_links\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(tdls_vdev)).vdev)) as i32), (((&raw mut ((*(curr_peer)).peer_mac).bytes)) as *mut u8));
                continue '__kf_loop_1;
            }
            tdls_decrement_peer_count(vdev, tdls_soc);
            tdls_reset_peer(tdls_vdev, (((((&raw mut ((*(curr_peer)).peer_mac).bytes)) as *mut u8)) as *const u8));
            ((*((((&raw mut (*(tdls_soc)).tdls_conn_info)) as *mut tdls_conn_info)).wrapping_offset((staidx) as isize))).valid_entry = ((0 as i32)) != 0;
            ((*((((&raw mut (*(tdls_soc)).tdls_conn_info)) as *mut tdls_conn_info)).wrapping_offset((staidx) as isize))).session_id = (((255 as i32)) as u8);
            ((*((((&raw mut (*(tdls_soc)).tdls_conn_info)) as *mut tdls_conn_info)).wrapping_offset((staidx) as isize))).index = (((255 as i32)) as u8);
            qdf_mem_zero((((((&raw mut ((*((((&raw mut (*(tdls_soc)).tdls_conn_info)) as *mut tdls_conn_info)).wrapping_offset((staidx) as isize))).peer_mac)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), (((6u64)) as u32));
        }
    }
}

// source line 1638
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tdls_teardown_connections(mut tdls_teardown: *mut tdls_link_teardown) {
    let mut tdls_vdev_obj: *mut tdls_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_vdev_priv_obj);
    let mut tdls_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    '__lbl_fail_vdev: {
        '__lbl_fail_tdls_vdev: {
            tdls_vdev = tdls_get_vdev((*(tdls_teardown)).psoc, (((16 as i32)) as u32));
            if (!(!(tdls_vdev).is_null())) {
                qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: Unable get the vdev\0".as_ptr()) as *const u8), ((b"tdls_teardown_connections\0".as_ptr()) as *const u8));
                break '__lbl_fail_vdev;
            }
            tdls_vdev_obj = wlan_vdev_get_tdls_vdev_obj(tdls_vdev);
            if (!(!(tdls_vdev_obj).is_null())) {
                qdf_trace_msg((0 as u32), (((2 as i32)) as u32), ((b"%s: vdev priv is NULL\0".as_ptr()) as *const u8), ((b"tdls_teardown_connections\0".as_ptr()) as *const u8));
                break '__lbl_fail_tdls_vdev;
            }
            __qdf_trace_noop((0 as u32), ((b"tdls teardown connections\0".as_ptr()) as *const u8));
            wlan_vdev_mlme_feat_ext2_cap_clear(tdls_vdev, (((16 as i32)) as u32));
            tdls_disable_offchan_and_teardown_links(tdls_vdev);
            tdls_timers_stop(tdls_vdev_obj);
            qdf_event_set((((&raw mut (*(tdls_vdev_obj)).tdls_teardown_comp)) as *mut qdf_evt));
        } // label: fail_tdls_vdev
        wlan_objmgr_vdev_release_ref(tdls_vdev, (((16 as i32)) as u32));
    } // label: fail_vdev
    wlan_objmgr_psoc_release_ref((*(tdls_teardown)).psoc, (((16 as i32)) as u32));
    __qdf_mem_free(((tdls_teardown) as *mut core::ffi::c_void));
}

