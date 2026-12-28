// ===========================================================================
// LAYER 1: Module Core Logic — wlan_cp_stats_mc_tgt_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/cp_stats/dispatcher/src/wlan_cp_stats_mc_tgt_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 38
unsafe extern "C" fn tgt_mc_cp_stats_is_last_event(mut ev: *mut stats_event, mut stats_type: u32) -> bool {
    let mut is_last_event: bool = false;
    if ((((((*(ev)).last_event) as u64)) & ((2147483648 as u64)))) != 0 {
        is_last_event = ((((((*(ev)).last_event) as u64)) & ((1 as u64)))) != 0;
    } else {
        if ((stats_type) == ((0 as u32))) {
            is_last_event = ((1 as i32)) != 0;
        } else {
            is_last_event = (!((!(!((*(ev)).peer_stats).is_null()))));
        }
    }
    if is_last_event {
        __qdf_trace_noop((((98 as i32)) as u32), ((b"Last stats event\0".as_ptr()) as *const u8));
    }
    return is_last_event;
}

// source line 60
unsafe extern "C" fn tgt_cp_stats_register_infra_cp_stats_rx_ops(mut rx_ops: *mut wlan_lmac_if_rx_ops) {
    ((*(rx_ops)).cp_stats_rx_ops).process_infra_stats_event = Some(tgt_mc_cp_stats_process_infra_stats_event);
}

// source line 74
unsafe extern "C" fn tgt_cp_stats_register_big_data_rx_ops(mut rx_ops: *mut wlan_lmac_if_rx_ops) {
    ((*(rx_ops)).cp_stats_rx_ops).process_big_data_stats_event = Some(tgt_mc_cp_stats_process_big_data_stats_event);
}

// source line 81
unsafe extern "C" fn send_big_data_stats_req(mut tx_ops: *mut wlan_lmac_if_cp_stats_tx_ops, mut psoc: *mut wlan_objmgr_psoc, mut req: *mut request_info) -> u32 {
    if (!(((*(tx_ops)).send_req_big_data_stats).is_some())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not get send_req_big_data_stats\0".as_ptr()) as *const u8), ((b"send_big_data_stats_req\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    return (((*(tx_ops)).send_req_big_data_stats).unwrap_unchecked())(psoc, req);
}

// source line 106
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_cp_stats_register_rx_ops(mut rx_ops: *mut wlan_lmac_if_rx_ops) {
    ((*(rx_ops)).cp_stats_rx_ops).process_stats_event = Some(tgt_mc_cp_stats_process_stats_event);
    tgt_cp_stats_register_infra_cp_stats_rx_ops(rx_ops);
    tgt_cp_stats_register_big_data_rx_ops(rx_ops);
}

// source line 114
unsafe extern "C" fn tgt_mc_cp_stats_extract_tx_power(mut psoc: *mut wlan_objmgr_psoc, mut ev: *mut stats_event, mut is_station_stats: bool) {
    let mut max_pwr: i32 = 0 as i32;
    let mut pdev_id: u8 = 0 as u8;
    let mut mac_id: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut last_req: request_info = core::mem::zeroed::<request_info>();
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut pdev_mc_stats: *mut pdev_mc_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_mc_cp_stats);
    let mut pdev_cp_stats_priv: *mut pdev_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cp_stats);
    '__lbl_end: {
        max_pwr = (0 as i32);
        mac_id = (0 as u8);
        last_req = { let mut __init: request_info = core::mem::zeroed();
__init.cookie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
        vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
        if (!(!((*(ev)).pdev_stats).is_null())) {
            return;
        }
        if (((((*(ev)).mac_seq_num) as i32)) >= ((2 as i32))) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid mac seq num\0".as_ptr()) as *const u8), ((b"tgt_mc_cp_stats_extract_tx_power\0".as_ptr()) as *const u8));
            return;
        }
        if is_station_stats {
            status = ucfg_mc_cp_stats_get_pending_req(psoc, (((1 as i32)) as u32), (((&raw mut (last_req))) as *mut request_info));
        } else {
            status = ucfg_mc_cp_stats_get_pending_req(psoc, (0 as u32), (((&raw mut (last_req))) as *mut request_info));
        }
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ucfg_mc_cp_stats_get_pending_req failed\0".as_ptr()) as *const u8), ((b"tgt_mc_cp_stats_extract_tx_power\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (((last_req).vdev_id) as u8), (((38 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"tgt_mc_cp_stats_extract_tx_power\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        pdev = wlan_vdev_get_pdev(vdev);
        if (!(!(pdev).is_null())) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is null\0".as_ptr()) as *const u8), ((b"tgt_mc_cp_stats_extract_tx_power\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        pdev_id = wlan_objmgr_pdev_get_pdev_id(pdev);
        if ((((pdev_id) as u32)) >= ((*(ev)).num_pdev_stats)) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev_id: %d invalid\0".as_ptr()) as *const u8), ((b"tgt_mc_cp_stats_extract_tx_power\0".as_ptr()) as *const u8), ((pdev_id) as i32));
            break '__lbl_end;
        }
        pdev_cp_stats_priv = wlan_cp_stats_get_pdev_stats_obj(pdev);
        if (!(!(pdev_cp_stats_priv).is_null())) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev_cp_stats_priv is null\0".as_ptr()) as *const u8), ((b"tgt_mc_cp_stats_extract_tx_power\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        mac_id = ((policy_mgr_mode_get_macid_by_vdev_id(psoc, (last_req).vdev_id)) as u8);
        wlan_cp_stats_pdev_obj_lock(pdev_cp_stats_priv);
        pdev_mc_stats = (((((*(pdev_cp_stats_priv)).pdev_stats).wrapping_offset(((*(ev)).mac_seq_num) as isize))) as *mut pdev_mc_cp_stats);
        if ((((mac_id) as i32)) == ((((*(ev)).mac_seq_num) as i32))) {
            max_pwr = { let __lp = ((&raw mut (*(pdev_mc_stats)).max_pwr)) as *mut i32; let __v: i32 = ((*((*(ev)).pdev_stats).wrapping_offset((pdev_id) as isize))).max_pwr; *__lp = __v; __v };
        }
        wlan_cp_stats_pdev_obj_unlock(pdev_cp_stats_priv);
    } // label: end
    if !(vdev).is_null() {
        wlan_objmgr_vdev_release_ref(vdev, (((38 as i32)) as u32));
    }
}

// source line 188
unsafe extern "C" fn peer_rssi_iterator(mut pdev: *mut wlan_objmgr_pdev, mut peer: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    let mut ev: *mut stats_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut stats_event);
    let mut peer_mc_stats: *mut peer_mc_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_mc_cp_stats);
    let mut peer_cp_stats_priv: *mut peer_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_cp_stats);
    let mut peer_extd_mc_stats: *mut peer_extd_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_extd_stats);
    if (((((1 as i32)) as u32)) == (wlan_peer_get_peer_type(((peer) as *mut wlan_objmgr_peer)))) {
        __qdf_trace_noop((((98 as i32)) as u32), ((b"ignore self peer: %pM\0".as_ptr()) as *const u8), wlan_peer_get_macaddr(((peer) as *mut wlan_objmgr_peer)));
        return;
    }
    peer_cp_stats_priv = wlan_cp_stats_get_peer_stats_obj(((peer) as *mut wlan_objmgr_peer));
    if (!(!(peer_cp_stats_priv).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer cp stats object is null\0".as_ptr()) as *const u8), ((b"peer_rssi_iterator\0".as_ptr()) as *const u8));
        return;
    }
    wlan_cp_stats_peer_obj_lock(peer_cp_stats_priv);
    peer_mc_stats = (*(peer_cp_stats_priv)).peer_stats;
    ev = ((arg) as *mut stats_event);
    (*((*(ev)).peer_stats).wrapping_offset(((*(ev)).num_peer_stats) as isize)) = (*(peer_mc_stats));
    { let __lp = ((&raw mut (*(ev)).num_peer_stats)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    peer_extd_mc_stats = (*(peer_mc_stats)).extd_stats;
    (*((*(ev)).peer_extended_stats).wrapping_offset(((*(ev)).num_peer_extd_stats) as isize)) = (*(peer_extd_mc_stats));
    { let __lp = ((&raw mut (*(ev)).num_peer_extd_stats)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    wlan_cp_stats_peer_obj_unlock(peer_cp_stats_priv);
}

// source line 221
unsafe extern "C" fn tgt_mc_cp_stats_prepare_raw_peer_rssi(mut psoc: *mut wlan_objmgr_psoc, mut last_req: *mut request_info) {
    let mut mac_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut peer_count: u16 = 0 as u16;
    let mut ev: stats_event = core::mem::zeroed::<stats_event>();
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_mc_stats: *mut peer_mc_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_mc_cp_stats);
    let mut peer_mc_extd_stats: *mut peer_extd_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_extd_stats);
    let mut peer_cp_stats_priv: *mut peer_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_cp_stats);
    let mut get_peer_rssi_cb: Option<unsafe extern "C" fn(*mut stats_event, *mut core::ffi::c_void)> = (Option::<unsafe extern "C" fn(*mut stats_event, *mut core::ffi::c_void)>::None);
    '__lbl_end: {
        ev = { let mut __init: stats_event = core::mem::zeroed();
__init.num_pdev_stats = (0 as u32);
__init };
        peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
        get_peer_rssi_cb = ((*(last_req)).u).get_peer_rssi_cb;
        if (!((get_peer_rssi_cb).is_some())) {
            __qdf_trace_noop((((98 as i32)) as u32), ((b"get_peer_rssi_cb is null\0".as_ptr()) as *const u8));
            return;
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (((*(last_req)).vdev_id) as u8), (((38 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"tgt_mc_cp_stats_prepare_raw_peer_rssi\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        mac_addr = (((&raw mut (*(last_req)).peer_mac_addr)) as *mut u8);
        if (((((((((((((((*(mac_addr).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((255 as i32)))) && ((((((*(mac_addr).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*(mac_addr).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*(mac_addr).wrapping_offset(((3 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*(mac_addr).wrapping_offset(((4 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*(mac_addr).wrapping_offset(((5 as i32)) as isize))) as i32)) == ((255 as i32))))) {
            pdev = wlan_vdev_get_pdev(vdev);
            peer_count = wlan_pdev_get_peer_count(pdev);
            (ev).peer_stats = ((__qdf_mem_malloc((((88u64)).wrapping_mul(((peer_count) as u64))), ((b"tgt_mc_cp_stats_prepare_raw_peer_rssi\0".as_ptr()) as *const u8), (((253 as i32)) as u32))) as *mut peer_mc_cp_stats);
            if (!(!((ev).peer_stats).is_null())) {
                break '__lbl_end;
            }
            (ev).peer_extended_stats = ((__qdf_mem_malloc((((32u64)).wrapping_mul(((peer_count) as u64))), ((b"tgt_mc_cp_stats_prepare_raw_peer_rssi\0".as_ptr()) as *const u8), (((259 as i32)) as u32))) as *mut peer_extd_stats);
            if (!(!((ev).peer_extended_stats).is_null())) {
                break '__lbl_end;
            }
            wlan_objmgr_pdev_iterate_obj_list(pdev, (((3 as i32)) as u32), Some(peer_rssi_iterator), (((((&raw mut (ev))) as *mut stats_event)) as *mut core::ffi::c_void), (((1 as i32)) as u8), (((38 as i32)) as u32));
        } else {
            peer = wlan_objmgr_get_peer(psoc, (((*(last_req)).pdev_id) as u8), ((mac_addr) as *const u8), (((38 as i32)) as u32));
            if (!(!(peer).is_null())) {
                __qdf_trace_noop((((98 as i32)) as u32), ((b"peer[%pM] is null\0".as_ptr()) as *const u8), mac_addr);
                break '__lbl_end;
            }
            peer_cp_stats_priv = wlan_cp_stats_get_peer_stats_obj(peer);
            if (!(!(peer_cp_stats_priv).is_null())) {
                qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer cp stats object is null\0".as_ptr()) as *const u8), ((b"tgt_mc_cp_stats_prepare_raw_peer_rssi\0".as_ptr()) as *const u8));
                break '__lbl_end;
            }
            (ev).peer_stats = ((__qdf_mem_malloc((88u64), ((b"tgt_mc_cp_stats_prepare_raw_peer_rssi\0".as_ptr()) as *const u8), (((281 as i32)) as u32))) as *mut peer_mc_cp_stats);
            if (!(!((ev).peer_stats).is_null())) {
                break '__lbl_end;
            }
            (ev).num_peer_stats = (((1 as i32)) as u32);
            (ev).peer_extended_stats = ((__qdf_mem_malloc((32u64), ((b"tgt_mc_cp_stats_prepare_raw_peer_rssi\0".as_ptr()) as *const u8), (((288 as i32)) as u32))) as *mut peer_extd_stats);
            if (!(!((ev).peer_extended_stats).is_null())) {
                break '__lbl_end;
            }
            (ev).num_peer_extd_stats = (((1 as i32)) as u32);
            wlan_cp_stats_peer_obj_lock(peer_cp_stats_priv);
            peer_mc_stats = (*(peer_cp_stats_priv)).peer_stats;
            (*((ev).peer_stats)) = (*(peer_mc_stats));
            peer_mc_extd_stats = (*(peer_mc_stats)).extd_stats;
            (*((ev).peer_extended_stats)) = (*(peer_mc_extd_stats));
            wlan_cp_stats_peer_obj_unlock(peer_cp_stats_priv);
        }
    } // label: end
    ((get_peer_rssi_cb).unwrap_unchecked())((((&raw mut (ev))) as *mut stats_event), (*(last_req)).cookie);
    ucfg_mc_cp_stats_free_stats_resources((((&raw mut (ev))) as *mut stats_event));
    if !(vdev).is_null() {
        wlan_objmgr_vdev_release_ref(vdev, (((38 as i32)) as u32));
    }
    if !(peer).is_null() {
        wlan_objmgr_peer_release_ref(peer, (((38 as i32)) as u32));
    }
}

// source line 315
unsafe extern "C" fn tgt_mc_cp_stats_update_peer_adv_stats(mut psoc: *mut wlan_objmgr_psoc, mut peer_adv_stats: *mut peer_adv_mc_cp_stats, mut size: u32) -> u32 {
    let mut peer_mac_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_mc_stats: *mut peer_mc_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_mc_cp_stats);
    let mut peer_adv_mc_stats: *mut peer_adv_mc_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_adv_mc_cp_stats);
    let mut status: u32 = 0 as u32;
    let mut peer_cp_stats_priv: *mut peer_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_cp_stats);
    '__lbl_end: {
        status = (0 as u32);
        if (!(!(peer_adv_stats).is_null())) {
            return (((4 as i32)) as u32);
        }
        peer_mac_addr = (((&raw mut (*(peer_adv_stats)).peer_macaddr)) as *mut u8);
        peer = wlan_objmgr_get_peer_by_mac(psoc, peer_mac_addr, (((38 as i32)) as u32));
        if (!(!(peer).is_null())) {
            __qdf_trace_noop((((98 as i32)) as u32), ((b"peer is null\0".as_ptr()) as *const u8));
            return (((14 as i32)) as u32);
        }
        peer_cp_stats_priv = wlan_cp_stats_get_peer_stats_obj(peer);
        if (!(!(peer_cp_stats_priv).is_null())) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer_cp_stats_priv is null\0".as_ptr()) as *const u8), ((b"tgt_mc_cp_stats_update_peer_adv_stats\0".as_ptr()) as *const u8));
            status = (((14 as i32)) as u32);
            break '__lbl_end;
        }
        wlan_cp_stats_peer_obj_lock(peer_cp_stats_priv);
        peer_mc_stats = (*(peer_cp_stats_priv)).peer_stats;
        peer_adv_mc_stats = (*(peer_mc_stats)).adv_stats;
        qdf_mem_copy((((((&raw mut (*(peer_adv_mc_stats)).peer_macaddr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(peer_adv_stats)).peer_macaddr)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        if ((*(peer_adv_stats)).fcs_count) != 0 {
            (*(peer_adv_mc_stats)).fcs_count = (*(peer_adv_stats)).fcs_count;
        }
        if ((*(peer_adv_stats)).rx_bytes) != 0 {
            (*(peer_adv_mc_stats)).rx_bytes = (*(peer_adv_stats)).rx_bytes;
        }
        if ((*(peer_adv_stats)).rx_count) != 0 {
            (*(peer_adv_mc_stats)).rx_count = (*(peer_adv_stats)).rx_count;
        }
        wlan_cp_stats_peer_obj_unlock(peer_cp_stats_priv);
    } // label: end
    if !(peer).is_null() {
        wlan_objmgr_peer_release_ref(peer, (((38 as i32)) as u32));
    }
    return status;
    0 as u32
}

// source line 365
unsafe extern "C" fn tgt_mc_cp_stats_update_peer_stats(mut psoc: *mut wlan_objmgr_psoc, mut peer_stats: *mut peer_mc_cp_stats) -> u32 {
    let mut peer_mac_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_mc_stats: *mut peer_mc_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_mc_cp_stats);
    let mut status: u32 = 0 as u32;
    let mut peer_cp_stats_priv: *mut peer_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_cp_stats);
    '__lbl_end: {
        status = (0 as u32);
        if (!(!(peer_stats).is_null())) {
            return (((4 as i32)) as u32);
        }
        peer_mac_addr = (((&raw mut (*(peer_stats)).peer_macaddr)) as *mut u8);
        peer = wlan_objmgr_get_peer_by_mac(psoc, peer_mac_addr, (((38 as i32)) as u32));
        if (!(!(peer).is_null())) {
            __qdf_trace_noop((((98 as i32)) as u32), ((b"peer is null\0".as_ptr()) as *const u8));
            return (((14 as i32)) as u32);
        }
        peer_cp_stats_priv = wlan_cp_stats_get_peer_stats_obj(peer);
        if (!(!(peer_cp_stats_priv).is_null())) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer_cp_stats_priv is null\0".as_ptr()) as *const u8), ((b"tgt_mc_cp_stats_update_peer_stats\0".as_ptr()) as *const u8));
            status = (((14 as i32)) as u32);
            break '__lbl_end;
        }
        wlan_cp_stats_peer_obj_lock(peer_cp_stats_priv);
        peer_mc_stats = (*(peer_cp_stats_priv)).peer_stats;
        qdf_mem_copy((((((&raw mut (*(peer_mc_stats)).peer_macaddr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(peer_stats)).peer_macaddr)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        if ((*(peer_stats)).tx_rate) != 0 {
            (*(peer_mc_stats)).tx_rate = (*(peer_stats)).tx_rate;
        }
        if ((*(peer_stats)).rx_rate) != 0 {
            (*(peer_mc_stats)).rx_rate = (*(peer_stats)).rx_rate;
        }
        if ((*(peer_stats)).peer_rssi) != 0 {
            (*(peer_mc_stats)).peer_rssi = (*(peer_stats)).peer_rssi;
        }
        __qdf_trace_noop((((98 as i32)) as u32), ((b"PEER STATS: peer_mac=%pM, tx_rate=%u, rx_rate=%u, peer_rssi=%d\0".as_ptr()) as *const u8), (((&raw mut (*(peer_mc_stats)).peer_macaddr)) as *mut u8), (*(peer_mc_stats)).tx_rate, (*(peer_mc_stats)).rx_rate, (((*(peer_mc_stats)).peer_rssi) as i32));
        wlan_cp_stats_peer_obj_unlock(peer_cp_stats_priv);
    } // label: end
    if !(peer).is_null() {
        wlan_objmgr_peer_release_ref(peer, (((38 as i32)) as u32));
    }
    return status;
    0 as u32
}

// source line 417
unsafe extern "C" fn tgt_mc_cp_stats_update_peer_extd_stats(mut psoc: *mut wlan_objmgr_psoc, mut peer_extended_stats: *mut peer_extd_stats) -> u32 {
    let mut peer_mac_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_mc_stats: *mut peer_mc_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_mc_cp_stats);
    let mut peer_extd_mc_stats: *mut peer_extd_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_extd_stats);
    let mut status: u32 = 0 as u32;
    let mut peer_cp_stats_priv: *mut peer_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_cp_stats);
    '__lbl_end: {
        status = (0 as u32);
        if (!(!(peer_extended_stats).is_null())) {
            return (((4 as i32)) as u32);
        }
        peer_mac_addr = (((&raw mut (*(peer_extended_stats)).peer_macaddr)) as *mut u8);
        peer = wlan_objmgr_get_peer_by_mac(psoc, peer_mac_addr, (((38 as i32)) as u32));
        if (!(!(peer).is_null())) {
            __qdf_trace_noop((((98 as i32)) as u32), ((b"peer is null\0".as_ptr()) as *const u8));
            return (((14 as i32)) as u32);
        }
        peer_cp_stats_priv = wlan_cp_stats_get_peer_stats_obj(peer);
        if (!(!(peer_cp_stats_priv).is_null())) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer_cp_stats_priv is null\0".as_ptr()) as *const u8), ((b"tgt_mc_cp_stats_update_peer_extd_stats\0".as_ptr()) as *const u8));
            status = (((14 as i32)) as u32);
            break '__lbl_end;
        }
        wlan_cp_stats_peer_obj_lock(peer_cp_stats_priv);
        peer_mc_stats = (*(peer_cp_stats_priv)).peer_stats;
        peer_extd_mc_stats = (*(peer_mc_stats)).extd_stats;
        if (!(!(peer_extd_mc_stats).is_null())) {
            wlan_cp_stats_peer_obj_unlock(peer_cp_stats_priv);
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No peer_extd_mc_stats\0".as_ptr()) as *const u8), ((b"tgt_mc_cp_stats_update_peer_extd_stats\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_end;
        }
        qdf_mem_copy((((((&raw mut (*(peer_extd_mc_stats)).peer_macaddr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(peer_extended_stats)).peer_macaddr)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        if ((*(peer_extended_stats)).rx_mc_bc_cnt) != 0 {
            (*(peer_extd_mc_stats)).rx_mc_bc_cnt = (*(peer_extended_stats)).rx_mc_bc_cnt;
        }
        wlan_cp_stats_peer_obj_unlock(peer_cp_stats_priv);
        __qdf_trace_noop((((98 as i32)) as u32), ((b"peer_mac=%pM, rx_mc_bc_cnt=%u\0".as_ptr()) as *const u8), (((&raw mut (*(peer_extended_stats)).peer_macaddr)) as *mut u8), (*(peer_extended_stats)).rx_mc_bc_cnt);
    } // label: end
    wlan_objmgr_peer_release_ref(peer, (((38 as i32)) as u32));
    return status;
    0 as u32
}

// source line 473
unsafe extern "C" fn tgt_mc_cp_stats_extract_peer_extd_stats(mut psoc: *mut wlan_objmgr_psoc, mut ev: *mut stats_event) {
    let mut i: u32 = 0 as u32;
    let mut selected: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut last_req: request_info = { let mut __init: request_info = core::mem::zeroed();
__init.cookie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
    status = ucfg_mc_cp_stats_get_pending_req(psoc, (((2 as i32)) as u32), (((&raw mut (last_req))) as *mut request_info));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ucfg_mc_cp_stats_get_pending_req failed\0".as_ptr()) as *const u8), ((b"tgt_mc_cp_stats_extract_peer_extd_stats\0".as_ptr()) as *const u8));
        return;
    }
    selected = (*(ev)).num_peer_extd_stats;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(ev)).num_peer_extd_stats))) { break '__kf_loop_1; }
            status = tgt_mc_cp_stats_update_peer_extd_stats(psoc, (((((*(ev)).peer_extended_stats).wrapping_offset((i) as isize))) as *mut peer_extd_stats));
            if (((!((((((((((((((((*((((&raw mut (last_req).peer_mac_addr)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((255 as i32)))) && ((((((*((((&raw mut (last_req).peer_mac_addr)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (last_req).peer_mac_addr)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (last_req).peer_mac_addr)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (last_req).peer_mac_addr)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (last_req).peer_mac_addr)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) == ((255 as i32)))))))) && ((!((qdf_mem_cmp((((((&raw mut ((*((*(ev)).peer_extended_stats).wrapping_offset((i) as isize))).peer_macaddr)) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut (last_req).peer_mac_addr)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0)))) {
                if (((0 as u32)) != (status)) {
                    return;
                }
                selected = i;
            }
        }
    }
    if (((!((((((((((((((((*((((&raw mut (last_req).peer_mac_addr)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((255 as i32)))) && ((((((*((((&raw mut (last_req).peer_mac_addr)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (last_req).peer_mac_addr)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (last_req).peer_mac_addr)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (last_req).peer_mac_addr)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (last_req).peer_mac_addr)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) == ((255 as i32)))))))) && (((selected) == ((*(ev)).num_peer_extd_stats)))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer not found stats\0".as_ptr()) as *const u8), ((b"tgt_mc_cp_stats_extract_peer_extd_stats\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return;
    }
}

// source line 516
unsafe extern "C" fn tgt_mc_cp_stats_extract_peer_stats(mut psoc: *mut wlan_objmgr_psoc, mut ev: *mut stats_event, mut is_station_stats: bool) {
    let mut i: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut last_req: request_info = core::mem::zeroed::<request_info>();
    let mut pending: bool = false;
    let mut selected: u32 = 0 as u32;
    '__lbl_complete: {
        '__lbl_extd2_stats: {
            last_req = { let mut __init: request_info = core::mem::zeroed();
__init.cookie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
            pending = ((0 as i32)) != 0;
            if is_station_stats {
                status = ucfg_mc_cp_stats_get_pending_req(psoc, (((1 as i32)) as u32), (((&raw mut (last_req))) as *mut request_info));
            } else {
                status = ucfg_mc_cp_stats_get_pending_req(psoc, (((2 as i32)) as u32), (((&raw mut (last_req))) as *mut request_info));
            }
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ucfg_mc_cp_stats_get_pending_req failed\0".as_ptr()) as *const u8), ((b"tgt_mc_cp_stats_extract_peer_stats\0".as_ptr()) as *const u8));
                return;
            }
            if (!(!((*(ev)).peer_stats).is_null())) {
                break '__lbl_extd2_stats;
            }
            selected = (*(ev)).num_peer_stats;
            {
                i = (0 as u32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((*(ev)).num_peer_stats))) { break '__kf_loop_1; }
                    status = tgt_mc_cp_stats_update_peer_stats(psoc, (((((*(ev)).peer_stats).wrapping_offset((i) as isize))) as *mut peer_mc_cp_stats));
                    if (((!((((((((((((((((*((((&raw mut (last_req).peer_mac_addr)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((255 as i32)))) && ((((((*((((&raw mut (last_req).peer_mac_addr)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (last_req).peer_mac_addr)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (last_req).peer_mac_addr)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (last_req).peer_mac_addr)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (last_req).peer_mac_addr)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) == ((255 as i32)))))))) && ((!((qdf_mem_cmp((((((&raw mut ((*((*(ev)).peer_stats).wrapping_offset((i) as isize))).peer_macaddr)) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut (last_req).peer_mac_addr)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0)))) {
                        if (((0 as u32)) != (status)) {
                            return;
                        }
                        selected = i;
                    }
                }
            }
            if (((!((((((((((((((((*((((&raw mut (last_req).peer_mac_addr)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((255 as i32)))) && ((((((*((((&raw mut (last_req).peer_mac_addr)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (last_req).peer_mac_addr)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (last_req).peer_mac_addr)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (last_req).peer_mac_addr)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (last_req).peer_mac_addr)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) == ((255 as i32)))))))) && (((selected) == ((*(ev)).num_peer_stats)))) {
                __qdf_trace_noop((((98 as i32)) as u32), ((b"peer not found for stats\0".as_ptr()) as *const u8));
            }
        } // label: extd2_stats
        if (!(!((*(ev)).peer_adv_stats).is_null())) {
            break '__lbl_complete;
        }
        selected = (*(ev)).num_peer_adv_stats;
        {
            i = (0 as u32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((*(ev)).num_peer_adv_stats))) { break '__kf_loop_2; }
                status = tgt_mc_cp_stats_update_peer_adv_stats(psoc, (((((*(ev)).peer_adv_stats).wrapping_offset((i) as isize))) as *mut peer_adv_mc_cp_stats), (*(ev)).num_peer_adv_stats);
                if (((!((((((((((((((((*((((&raw mut (last_req).peer_mac_addr)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((255 as i32)))) && ((((((*((((&raw mut (last_req).peer_mac_addr)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (last_req).peer_mac_addr)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (last_req).peer_mac_addr)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (last_req).peer_mac_addr)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (last_req).peer_mac_addr)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) == ((255 as i32)))))))) && ((!((qdf_mem_cmp((((((&raw mut ((*((*(ev)).peer_adv_stats).wrapping_offset((i) as isize))).peer_macaddr)) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut (last_req).peer_mac_addr)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0)))) {
                    if (((0 as u32)) != (status)) {
                        return;
                    }
                    selected = i;
                }
            }
        }
        if (((!((((((((((((((((*((((&raw mut (last_req).peer_mac_addr)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((255 as i32)))) && ((((((*((((&raw mut (last_req).peer_mac_addr)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (last_req).peer_mac_addr)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (last_req).peer_mac_addr)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (last_req).peer_mac_addr)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*((((&raw mut (last_req).peer_mac_addr)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) == ((255 as i32)))))))) && (((selected) == ((*(ev)).num_peer_adv_stats)))) {
            __qdf_trace_noop((((98 as i32)) as u32), ((b"peer not found for extd stats\0".as_ptr()) as *const u8));
        }
    } // label: complete
    if is_station_stats {
        return;
    }
    tgt_mc_cp_stats_extract_peer_extd_stats(psoc, ev);
    if tgt_mc_cp_stats_is_last_event(ev, (((2 as i32)) as u32)) {
        ucfg_mc_cp_stats_reset_pending_req(psoc, (((2 as i32)) as u32), (((&raw mut (last_req))) as *mut request_info), (((&raw mut (pending))) as *mut bool));
        if (((((pending) as i32)) != 0) && ((((last_req).u).get_peer_rssi_cb).is_some())) {
            tgt_mc_cp_stats_prepare_raw_peer_rssi(psoc, (((&raw mut (last_req))) as *mut request_info));
        }
    }
}

// source line 605
unsafe extern "C" fn tgt_mc_cp_stats_extract_mib_stats(mut psoc: *mut wlan_objmgr_psoc, mut ev: *mut stats_event) {
    let mut status: u32 = 0 as u32;
    let mut last_req: request_info = { let mut __init: request_info = core::mem::zeroed();
__init.cookie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
    let mut pending: bool = ((0 as i32)) != 0;
    if (!(!((*(ev)).mib_stats).is_null())) {
        __qdf_trace_noop((((98 as i32)) as u32), ((b"no mib stats\0".as_ptr()) as *const u8));
        return;
    }
    status = ucfg_mc_cp_stats_get_pending_req(psoc, (((3 as i32)) as u32), (((&raw mut (last_req))) as *mut request_info));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ucfg_mc_cp_stats_get_pending_req failed\0".as_ptr()) as *const u8), ((b"tgt_mc_cp_stats_extract_mib_stats\0".as_ptr()) as *const u8));
        return;
    }
    if tgt_mc_cp_stats_is_last_event(ev, (((3 as i32)) as u32)) {
        ucfg_mc_cp_stats_reset_pending_req(psoc, (((3 as i32)) as u32), (((&raw mut (last_req))) as *mut request_info), (((&raw mut (pending))) as *mut bool));
        if (((((last_req).u).get_mib_stats_cb).is_some()) && ((((pending) as i32)) != 0)) {
            ((((last_req).u).get_mib_stats_cb).unwrap_unchecked())(ev, (last_req).cookie);
        }
    }
}

// source line 640
unsafe extern "C" fn tgt_mc_cp_stats_extract_peer_stats_info_ext(mut psoc: *mut wlan_objmgr_psoc, mut ev: *mut stats_event) {
    let mut status: u32 = 0 as u32;
    let mut last_req: request_info = { let mut __init: request_info = core::mem::zeroed();
__init.cookie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
    let mut pending: bool = ((0 as i32)) != 0;
    if (((!(!((*(ev)).peer_stats_info_ext).is_null()))) || ((((*(ev)).num_peer_stats_info_ext) == ((0 as u32))))) {
        __qdf_trace_noop((((98 as i32)) as u32), ((b"no peer_stats_info_ext\0".as_ptr()) as *const u8));
        return;
    }
    status = ucfg_mc_cp_stats_get_pending_req(psoc, (((4 as i32)) as u32), (((&raw mut (last_req))) as *mut request_info));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ucfg_mc_cp_stats_get_pending_req failed\0".as_ptr()) as *const u8), ((b"tgt_mc_cp_stats_extract_peer_stats_info_ext\0".as_ptr()) as *const u8));
        return;
    }
    ucfg_mc_cp_stats_reset_pending_req(psoc, (((4 as i32)) as u32), (((&raw mut (last_req))) as *mut request_info), (((&raw mut (pending))) as *mut bool));
    if (((((last_req).u).get_peer_stats_cb).is_some()) && ((((pending) as i32)) != 0)) {
        ((((last_req).u).get_peer_stats_cb).unwrap_unchecked())(ev, (last_req).cookie);
        ((last_req).u).get_peer_stats_cb = (Option::<unsafe extern "C" fn(*mut stats_event, *mut core::ffi::c_void)>::None);
    }
}

// source line 671
unsafe extern "C" fn tgt_mc_infra_cp_stats_extract_twt_stats(mut psoc: *mut wlan_objmgr_psoc, mut ev: *mut infra_cp_stats_event) {
    let mut status: u32 = 0 as u32;
    let mut resp_cb: Option<unsafe extern "C" fn(*mut infra_cp_stats_event, *mut core::ffi::c_void)> = (Option::<unsafe extern "C" fn(*mut infra_cp_stats_event, *mut core::ffi::c_void)>::None);
    let mut context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    status = wlan_cp_stats_infra_cp_get_context(psoc, (((&raw mut (resp_cb))) as *mut Option<unsafe extern "C" fn(*mut infra_cp_stats_event, *mut core::ffi::c_void)>), (((&raw mut (context))) as *mut *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ucfg_get_infra_cp_stats_context failed\0".as_ptr()) as *const u8), ((b"tgt_mc_infra_cp_stats_extract_twt_stats\0".as_ptr()) as *const u8));
        return;
    }
    __qdf_trace_noop((((98 as i32)) as u32), ((b"num_twt_infra_cp_stats = %d action %d\0".as_ptr()) as *const u8), (*(ev)).num_twt_infra_cp_stats, (*(ev)).action);
    if (resp_cb).is_some() {
        ((resp_cb).unwrap_unchecked())(ev, context);
    }
}

// source line 701
unsafe extern "C" fn tgt_mc_cp_stats_extract_congestion_stats(mut psoc: *mut wlan_objmgr_psoc, mut ev: *mut stats_event) {
    let mut status: u32 = 0 as u32;
    let mut i: u8 = 0 as u8;
    let mut index: u8 = 0 as u8;
    let mut last_req: request_info = { let mut __init: request_info = core::mem::zeroed();
__init.cookie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
    let mut data: [medium_assess_data; 2] = { let mut __init: [medium_assess_data; 2] = core::mem::zeroed();
__init[0].part1_valid = ((0 as i32)) != 0;
__init };
    let mut is_last_event: bool = tgt_mc_cp_stats_is_last_event(ev, (((5 as i32)) as u32));
    if (!(((((*(ev)).num_pdev_stats) != 0) || (((*(ev)).num_pdev_extd_stats) != 0)))) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: no congestion sta for pdev\0".as_ptr()) as *const u8), ((b"tgt_mc_cp_stats_extract_congestion_stats\0".as_ptr()) as *const u8));
        return;
    }
    status = ucfg_mc_cp_stats_get_pending_req(psoc, (((5 as i32)) as u32), (((&raw mut (last_req))) as *mut request_info));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ucfg_mc_cp_stats_get_pending_req failed\0".as_ptr()) as *const u8), ((b"tgt_mc_cp_stats_extract_congestion_stats\0".as_ptr()) as *const u8));
        return;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < ((*(ev)).num_pdev_stats))) && (((((i) as i32)) < ((2 as i32)))))) { break '__kf_loop_1; }
            index = ((((*((*(ev)).pdev_stats).wrapping_offset((i) as isize))).pdev_id) as u8);
            if ((((index) as i32)) >= ((2 as i32))) {
                qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: part1 pdev id error\0".as_ptr()) as *const u8), ((b"tgt_mc_cp_stats_extract_congestion_stats\0".as_ptr()) as *const u8));
                continue '__kf_loop_1;
            }
            ((*((((&raw mut (data))) as *mut medium_assess_data)).wrapping_offset((index) as isize))).part1_valid = ((1 as i32)) != 0;
            ((*((((&raw mut (data))) as *mut medium_assess_data)).wrapping_offset((index) as isize))).cycle_count = ((*((*(ev)).pdev_stats).wrapping_offset((i) as isize))).cycle_count;
            ((*((((&raw mut (data))) as *mut medium_assess_data)).wrapping_offset((index) as isize))).rx_clear_count = ((*((*(ev)).pdev_stats).wrapping_offset((i) as isize))).rx_clear_count;
            ((*((((&raw mut (data))) as *mut medium_assess_data)).wrapping_offset((index) as isize))).tx_frame_count = ((*((*(ev)).pdev_stats).wrapping_offset((i) as isize))).tx_frame_count;
        }
    }
    {
        i = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((((i) as u32)) < ((*(ev)).num_pdev_extd_stats))) && (((((i) as i32)) < ((2 as i32)))))) { break '__kf_loop_2; }
            index = ((((*((*(ev)).pdev_extd_stats).wrapping_offset((i) as isize))).pdev_id) as u8);
            if ((((index) as i32)) >= ((2 as i32))) {
                qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: part2 pdev id error\0".as_ptr()) as *const u8), ((b"tgt_mc_cp_stats_extract_congestion_stats\0".as_ptr()) as *const u8));
                continue '__kf_loop_2;
            }
            ((*((((&raw mut (data))) as *mut medium_assess_data)).wrapping_offset((index) as isize))).part2_valid = ((1 as i32)) != 0;
            ((*((((&raw mut (data))) as *mut medium_assess_data)).wrapping_offset((index) as isize))).my_rx_count = ((*((*(ev)).pdev_extd_stats).wrapping_offset((i) as isize))).my_rx_count;
        }
    }
    if (((last_req).u).congestion_notif_cb).is_some() {
        ((((last_req).u).congestion_notif_cb).unwrap_unchecked())((((last_req).vdev_id) as u8), (((&raw mut (data))) as *mut medium_assess_data), is_last_event);
    }
}

// source line 763
unsafe extern "C" fn update_ml_vdev_id_from_stats_event(mut req: *mut request_info, mut vdev_id: *mut u8) {
    if (!((((*(req)).ml_vdev_info).ml_vdev_count) != 0)) {
        (*(vdev_id)) = (((*(req)).vdev_id) as u8);
        return;
    }
    if (((((((*(vdev_id))) as i32)) == ((255 as i32)))) || ((((((*(vdev_id))) as i32)) >= ((6 as i32))))) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev[%u] sent by firmware\0".as_ptr()) as *const u8), ((b"update_ml_vdev_id_from_stats_event\0".as_ptr()) as *const u8), (((*(vdev_id))) as i32));
        (*(vdev_id)) = (((255 as i32)) as u8);
    }
}

// source line 786
unsafe extern "C" fn tgt_mc_cp_stats_extract_cca_stats(mut psoc: *mut wlan_objmgr_psoc, mut ev: *mut stats_event) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_mc_stats: *mut vdev_mc_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mc_cp_stats);
    let mut vdev_cp_stats_priv: *mut vdev_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_cp_stats);
    '__lbl_end: {
        if (!(!((*(ev)).cca_stats).is_null())) {
            return;
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (*((*(ev)).cca_stats)).vdev_id, (((38 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"tgt_mc_cp_stats_extract_cca_stats\0".as_ptr()) as *const u8));
            return;
        }
        vdev_cp_stats_priv = wlan_cp_stats_get_vdev_stats_obj(vdev);
        if (!(!(vdev_cp_stats_priv).is_null())) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev cp stats object is null\0".as_ptr()) as *const u8), ((b"tgt_mc_cp_stats_extract_cca_stats\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        wlan_cp_stats_vdev_obj_lock(vdev_cp_stats_priv);
        vdev_mc_stats = (*(vdev_cp_stats_priv)).vdev_stats;
        ((*(vdev_mc_stats)).cca).congestion = (*((*(ev)).cca_stats)).congestion;
        wlan_cp_stats_vdev_obj_unlock(vdev_cp_stats_priv);
    } // label: end
    wlan_objmgr_vdev_release_ref(vdev, (((38 as i32)) as u32));
}

// source line 820
unsafe extern "C" fn tgt_mc_cp_stats_extract_pmf_bcn_stats(mut psoc: *mut wlan_objmgr_psoc, mut ev: *mut stats_event) {
    let mut status: u32 = 0 as u32;
    let mut last_req: request_info = { let mut __init: request_info = core::mem::zeroed();
__init.cookie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_mc_stats: *mut vdev_mc_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mc_cp_stats);
    let mut vdev_cp_stats_priv: *mut vdev_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_cp_stats);
    status = ucfg_mc_cp_stats_get_pending_req(psoc, (((1 as i32)) as u32), (((&raw mut (last_req))) as *mut request_info));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ucfg_mc_cp_stats_get_pending_req failed\0".as_ptr()) as *const u8), ((b"tgt_mc_cp_stats_extract_pmf_bcn_stats\0".as_ptr()) as *const u8));
        return;
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (((last_req).vdev_id) as u8), (((38 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"tgt_mc_cp_stats_extract_pmf_bcn_stats\0".as_ptr()) as *const u8));
        return;
    }
    vdev_cp_stats_priv = wlan_cp_stats_get_vdev_stats_obj(vdev);
    if (!(!(vdev_cp_stats_priv).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev cp stats object is null\0".as_ptr()) as *const u8), ((b"tgt_mc_cp_stats_extract_pmf_bcn_stats\0".as_ptr()) as *const u8));
        wlan_objmgr_vdev_release_ref(vdev, (((38 as i32)) as u32));
        return;
    }
    wlan_cp_stats_vdev_obj_lock(vdev_cp_stats_priv);
    vdev_mc_stats = (*(vdev_cp_stats_priv)).vdev_stats;
    if ((*(ev)).bcn_protect_stats).pmf_bcn_stats_valid {
        (*(vdev_mc_stats)).pmf_bcn_stats = (*(ev)).bcn_protect_stats;
    }
    wlan_cp_stats_vdev_obj_unlock(vdev_cp_stats_priv);
    wlan_objmgr_vdev_release_ref(vdev, (((38 as i32)) as u32));
}

// source line 861
unsafe extern "C" fn tgt_mc_cp_stats_extract_vdev_summary_stats(mut psoc: *mut wlan_objmgr_psoc, mut ev: *mut stats_event) {
    let mut i: u8 = 0 as u8;
    let mut vdev_id: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut last_req: request_info = core::mem::zeroed::<request_info>();
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut peer_mc_stats: *mut peer_mc_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_mc_cp_stats);
    let mut vdev_mc_stats: *mut vdev_mc_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mc_cp_stats);
    let mut peer_cp_stats_priv: *mut peer_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_cp_stats);
    let mut vdev_cp_stats_priv: *mut vdev_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_cp_stats);
    '__lbl_end: {
        vdev_id = (((255 as i32)) as u8);
        peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
        last_req = { let mut __init: request_info = core::mem::zeroed();
__init.cookie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
        if (!(!((*(ev)).vdev_summary_stats).is_null())) {
            return;
        }
        status = ucfg_mc_cp_stats_get_pending_req(psoc, (((1 as i32)) as u32), (((&raw mut (last_req))) as *mut request_info));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ucfg_mc_cp_stats_get_pending_req failed\0".as_ptr()) as *const u8), ((b"tgt_mc_cp_stats_extract_vdev_summary_stats\0".as_ptr()) as *const u8));
            return;
        }
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(ev)).num_summary_stats))) { break '__kf_loop_1; }
                vdev_id = ((*((*(ev)).vdev_summary_stats).wrapping_offset((i) as isize))).vdev_id;
                update_ml_vdev_id_from_stats_event((((&raw mut (last_req))) as *mut request_info), (((&raw mut (vdev_id))) as *mut u8));
                if ((((((*((*(ev)).vdev_summary_stats).wrapping_offset((i) as isize))).vdev_id) as i32)) == (((vdev_id) as i32))) {
                    break '__kf_loop_1;
                }
            }
        }
        if ((((i) as u32)) == ((*(ev)).num_summary_stats)) {
            __qdf_trace_noop((((98 as i32)) as u32), ((b"vdev_id %d not found\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            return;
        }
        if ((((vdev_id) as i32)) >= ((6 as i32))) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid vdev id %d\0".as_ptr()) as *const u8), ((b"tgt_mc_cp_stats_extract_vdev_summary_stats\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            return;
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((38 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"tgt_mc_cp_stats_extract_vdev_summary_stats\0".as_ptr()) as *const u8));
            return;
        }
        vdev_cp_stats_priv = wlan_cp_stats_get_vdev_stats_obj(vdev);
        if (!(!(vdev_cp_stats_priv).is_null())) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev cp stats object is null\0".as_ptr()) as *const u8), ((b"tgt_mc_cp_stats_extract_vdev_summary_stats\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        wlan_cp_stats_vdev_obj_lock(vdev_cp_stats_priv);
        vdev_mc_stats = (*(vdev_cp_stats_priv)).vdev_stats;
        qdf_mem_copy((((((&raw mut (*(vdev_mc_stats)).vdev_summary_stats)) as *mut summary_stats)) as *mut core::ffi::c_void), (((((&raw mut ((*((*(ev)).vdev_summary_stats).wrapping_offset((i) as isize))).stats)) as *mut summary_stats)) as *const core::ffi::c_void), (((100u64)) as u32));
        wlan_cp_stats_vdev_obj_unlock(vdev_cp_stats_priv);
        peer = wlan_objmgr_get_peer(psoc, (((last_req).pdev_id) as u8), (((((&raw mut (last_req).peer_mac_addr)) as *mut u8)) as *const u8), (((38 as i32)) as u32));
        if (!(!(peer).is_null())) {
            __qdf_trace_noop((((98 as i32)) as u32), ((b"peer is null %pM\0".as_ptr()) as *const u8), (((&raw mut (last_req).peer_mac_addr)) as *mut u8));
            break '__lbl_end;
        }
        peer_cp_stats_priv = wlan_cp_stats_get_peer_stats_obj(peer);
        if (!(!(peer_cp_stats_priv).is_null())) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer cp stats object is null\0".as_ptr()) as *const u8), ((b"tgt_mc_cp_stats_extract_vdev_summary_stats\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        wlan_cp_stats_peer_obj_lock(peer_cp_stats_priv);
        peer_mc_stats = (*(peer_cp_stats_priv)).peer_stats;
        (*(peer_mc_stats)).peer_rssi = (((*((*(ev)).vdev_summary_stats).wrapping_offset((i) as isize))).stats).rssi;
        wlan_cp_stats_peer_obj_unlock(peer_cp_stats_priv);
    } // label: end
    if !(peer).is_null() {
        wlan_objmgr_peer_release_ref(peer, (((38 as i32)) as u32));
    }
    wlan_objmgr_vdev_release_ref(vdev, (((38 as i32)) as u32));
}

// source line 948
unsafe extern "C" fn tgt_mc_cp_stats_extract_vdev_chain_rssi_stats(mut psoc: *mut wlan_objmgr_psoc, mut ev: *mut stats_event) {
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    let mut vdev_id: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    let mut last_req: request_info = { let mut __init: request_info = core::mem::zeroed();
__init.cookie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_mc_stats: *mut vdev_mc_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mc_cp_stats);
    let mut vdev_cp_stats_priv: *mut vdev_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_cp_stats);
    if (!(!((*(ev)).vdev_chain_rssi).is_null())) {
        return;
    }
    status = ucfg_mc_cp_stats_get_pending_req(psoc, (((1 as i32)) as u32), (((&raw mut (last_req))) as *mut request_info));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ucfg_mc_cp_stats_get_pending_req failed\0".as_ptr()) as *const u8), ((b"tgt_mc_cp_stats_extract_vdev_chain_rssi_stats\0".as_ptr()) as *const u8));
        return;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(ev)).num_chain_rssi_stats))) { break '__kf_loop_1; }
            vdev_id = ((*((*(ev)).vdev_chain_rssi).wrapping_offset((i) as isize))).vdev_id;
            update_ml_vdev_id_from_stats_event((((&raw mut (last_req))) as *mut request_info), (((&raw mut (vdev_id))) as *mut u8));
            if ((((((*((*(ev)).vdev_chain_rssi).wrapping_offset((i) as isize))).vdev_id) as i32)) != (((vdev_id) as i32))) {
                continue '__kf_loop_1;
            }
            vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((38 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"tgt_mc_cp_stats_extract_vdev_chain_rssi_stats\0".as_ptr()) as *const u8));
                return;
            }
            vdev_cp_stats_priv = wlan_cp_stats_get_vdev_stats_obj(vdev);
            if (!(!(vdev_cp_stats_priv).is_null())) {
                qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev cp stats object is null\0".as_ptr()) as *const u8), ((b"tgt_mc_cp_stats_extract_vdev_chain_rssi_stats\0".as_ptr()) as *const u8));
                wlan_objmgr_vdev_release_ref(vdev, (((38 as i32)) as u32));
                return;
            }
            wlan_cp_stats_vdev_obj_lock(vdev_cp_stats_priv);
            vdev_mc_stats = (*(vdev_cp_stats_priv)).vdev_stats;
            {
                j = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as i32)) < ((2 as i32)))) { break '__kf_loop_2; }
                    (*((((&raw mut (*(vdev_mc_stats)).chain_rssi)) as *mut i8)).wrapping_offset((j) as isize)) = (*((((&raw mut ((*((*(ev)).vdev_chain_rssi).wrapping_offset((i) as isize))).chain_rssi)) as *mut i8)).wrapping_offset((j) as isize));
                }
            }
            wlan_cp_stats_vdev_obj_unlock(vdev_cp_stats_priv);
            wlan_objmgr_vdev_release_ref(vdev, (((38 as i32)) as u32));
        }
    }
}

// source line 1003
unsafe extern "C" fn tgt_mc_cp_stats_extract_vdev_extd_stats(mut psoc: *mut wlan_objmgr_psoc, mut ev: *mut stats_event) {
    let mut i: u8 = 0 as u8;
    let mut vdev_id: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    let mut last_req: request_info = { let mut __init: request_info = core::mem::zeroed();
__init.cookie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_mc_stats: *mut vdev_mc_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mc_cp_stats);
    let mut vdev_cp_stats_priv: *mut vdev_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_cp_stats);
    if (!(!((*(ev)).vdev_extd_stats).is_null())) {
        return;
    }
    status = ucfg_mc_cp_stats_get_pending_req(psoc, (((1 as i32)) as u32), (((&raw mut (last_req))) as *mut request_info));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ucfg_mc_cp_stats_get_pending_req failed\0".as_ptr()) as *const u8), ((b"tgt_mc_cp_stats_extract_vdev_extd_stats\0".as_ptr()) as *const u8));
        return;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(ev)).num_vdev_extd_stats))) { break '__kf_loop_1; }
            vdev_id = ((*((*(ev)).vdev_extd_stats).wrapping_offset((i) as isize))).vdev_id;
            vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((38 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"tgt_mc_cp_stats_extract_vdev_extd_stats\0".as_ptr()) as *const u8));
                return;
            }
            vdev_cp_stats_priv = wlan_cp_stats_get_vdev_stats_obj(vdev);
            if (!(!(vdev_cp_stats_priv).is_null())) {
                qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev cp stats object is null\0".as_ptr()) as *const u8), ((b"tgt_mc_cp_stats_extract_vdev_extd_stats\0".as_ptr()) as *const u8));
                wlan_objmgr_vdev_release_ref(vdev, (((38 as i32)) as u32));
                return;
            }
            wlan_cp_stats_vdev_obj_lock(vdev_cp_stats_priv);
            vdev_mc_stats = (*(vdev_cp_stats_priv)).vdev_stats;
            qdf_mem_copy((((((&raw mut (*(vdev_mc_stats)).vdev_extd_stats)) as *mut vdev_summary_extd_stats)) as *mut core::ffi::c_void), (((((((*(ev)).vdev_extd_stats).wrapping_offset((i) as isize))) as *mut vdev_summary_extd_stats)) as *const core::ffi::c_void), (((8u64)) as u32));
            wlan_cp_stats_vdev_obj_unlock(vdev_cp_stats_priv);
            wlan_objmgr_vdev_release_ref(vdev, (((38 as i32)) as u32));
        }
    }
}

// source line 1064
unsafe extern "C" fn tgt_mc_cp_stats_reset_num_recv_bcn_stats(mut psoc: *mut wlan_objmgr_psoc, mut last_req: *mut request_info) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_mc_stats: *mut vdev_mc_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mc_cp_stats);
    let mut vdev_cp_stats_priv: *mut vdev_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_cp_stats);
    let mut i: u8 = 0 as u8;
    if (!(!(last_req).is_null())) {
        return;
    }
    if (!(wlan_cp_stats_is_bcn_rssi_history_report_cfg_enable(psoc))) {
        return;
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (((*(last_req)).vdev_id) as u8), (((38 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is null\0".as_ptr()) as *const u8), ((b"tgt_mc_cp_stats_reset_num_recv_bcn_stats\0".as_ptr()) as *const u8));
        return;
    }
    vdev_cp_stats_priv = wlan_cp_stats_get_vdev_stats_obj(vdev);
    if (!(!(vdev_cp_stats_priv).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev cp stats object is null\0".as_ptr()) as *const u8), ((b"tgt_mc_cp_stats_reset_num_recv_bcn_stats\0".as_ptr()) as *const u8));
        wlan_objmgr_vdev_release_ref(vdev, (((38 as i32)) as u32));
        return;
    }
    wlan_cp_stats_vdev_obj_lock(vdev_cp_stats_priv);
    vdev_mc_stats = (*(vdev_cp_stats_priv)).vdev_stats;
    (*(vdev_mc_stats)).num_recv_bcn_stats = (0 as u32);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
            ((*((((&raw mut (*(vdev_mc_stats)).bcn_stats)) as *mut recv_bcn_stats)).wrapping_offset((i) as isize))).vdev_id = (((255 as i32)) as u8);
        }
    }
    wlan_cp_stats_vdev_obj_unlock(vdev_cp_stats_priv);
    wlan_objmgr_vdev_release_ref(vdev, (((38 as i32)) as u32));
}

// source line 1113
unsafe extern "C" fn tgt_mc_cp_stats_send_recv_bcn_stats(mut psoc: *mut wlan_objmgr_psoc, mut ev: *mut stats_event) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_mc_stats: *mut vdev_mc_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mc_cp_stats);
    let mut vdev_cp_stats_priv: *mut vdev_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_cp_stats);
    let mut status: u32 = 0 as u32;
    let mut last_req: request_info = core::mem::zeroed::<request_info>();
    let mut i: u8 = 0 as u8;
    '__lbl_end: {
        status = (0 as u32);
        last_req = { let mut __init: request_info = core::mem::zeroed();
__init.cookie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
        if (!(wlan_cp_stats_is_bcn_rssi_history_report_cfg_enable(psoc))) {
            return status;
        }
        status = ucfg_mc_cp_stats_get_pending_req(psoc, (((1 as i32)) as u32), (((&raw mut (last_req))) as *mut request_info));
        if (((0 as u32)) != (status)) {
            return (((16 as i32)) as u32);
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (((last_req).vdev_id) as u8), (((38 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is null\0".as_ptr()) as *const u8), ((b"tgt_mc_cp_stats_send_recv_bcn_stats\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        vdev_cp_stats_priv = wlan_cp_stats_get_vdev_stats_obj(vdev);
        if (!(!(vdev_cp_stats_priv).is_null())) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev cp stats object is null\0".as_ptr()) as *const u8), ((b"tgt_mc_cp_stats_send_recv_bcn_stats\0".as_ptr()) as *const u8));
            wlan_objmgr_vdev_release_ref(vdev, (((38 as i32)) as u32));
            return (((16 as i32)) as u32);
        }
        wlan_cp_stats_vdev_obj_lock(vdev_cp_stats_priv);
        vdev_mc_stats = (*(vdev_cp_stats_priv)).vdev_stats;
        if (((!(!(vdev_mc_stats).is_null()))) || ((!(((*(vdev_mc_stats)).num_recv_bcn_stats) != 0)))) {
            break '__lbl_end;
        }
        (*(ev)).bcn_stats = ((__qdf_mem_malloc((((84u64)).wrapping_mul((((*(vdev_mc_stats)).num_recv_bcn_stats) as u64))), ((b"tgt_mc_cp_stats_send_recv_bcn_stats\0".as_ptr()) as *const u8), (((1153 as i32)) as u32))) as *mut recv_bcn_stats);
        if (!(!((*(ev)).bcn_stats).is_null())) {
            status = (((2 as i32)) as u32);
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error:%d bcn_stats memory allocation failed\0".as_ptr()) as *const u8), ((b"tgt_mc_cp_stats_send_recv_bcn_stats\0".as_ptr()) as *const u8), status);
            break '__lbl_end;
        }
        (*(ev)).num_recv_bcn_stats = (0 as u32);
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(vdev_mc_stats)).num_recv_bcn_stats))) { break '__kf_loop_1; }
                ((*((*(ev)).bcn_stats).wrapping_offset((i) as isize))).vdev_id = ((*((((&raw mut (*(vdev_mc_stats)).bcn_stats)) as *mut recv_bcn_stats)).wrapping_offset((i) as isize))).vdev_id;
                qdf_mem_copy((((((&raw mut ((*((*(ev)).bcn_stats).wrapping_offset((i) as isize))).bcn_history)) as *mut [bcn_his_info; 10])) as *mut core::ffi::c_void), (((((&raw mut ((*((((&raw mut (*(vdev_mc_stats)).bcn_stats)) as *mut recv_bcn_stats)).wrapping_offset((i) as isize))).bcn_history)) as *mut [bcn_his_info; 10])) as *const core::ffi::c_void), (((80u64)) as u32));
                { let __lp = ((&raw mut (*(ev)).num_recv_bcn_stats)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
        }
    } // label: end
    wlan_cp_stats_vdev_obj_unlock(vdev_cp_stats_priv);
    wlan_objmgr_vdev_release_ref(vdev, (((38 as i32)) as u32));
    return status;
    0 as u32
}

// source line 1177
unsafe extern "C" fn tgt_send_vdev_mc_cp_stats(mut psoc: *mut wlan_objmgr_psoc, mut ev: *mut stats_event, mut last_req: *mut request_info) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_mc_stats: *mut vdev_mc_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mc_cp_stats);
    let mut vdev_cp_stats_priv: *mut vdev_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_cp_stats);
    if (((!(!(ev).is_null()))) || ((!(!(last_req).is_null())))) {
        return (((29 as i32)) as u32);
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (((*(last_req)).vdev_id) as u8), (((38 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is null\0".as_ptr()) as *const u8), ((b"tgt_send_vdev_mc_cp_stats\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    vdev_cp_stats_priv = wlan_cp_stats_get_vdev_stats_obj(vdev);
    if (!(!(vdev_cp_stats_priv).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev cp stats object is null\0".as_ptr()) as *const u8), ((b"tgt_send_vdev_mc_cp_stats\0".as_ptr()) as *const u8));
        wlan_objmgr_vdev_release_ref(vdev, (((38 as i32)) as u32));
        return (((29 as i32)) as u32);
    }
    wlan_cp_stats_vdev_obj_lock(vdev_cp_stats_priv);
    vdev_mc_stats = (*(vdev_cp_stats_priv)).vdev_stats;
    ((*((*(ev)).vdev_summary_stats).wrapping_offset(((0 as i32)) as isize))).vdev_id = (((*(last_req)).vdev_id) as u8);
    ((*((*(ev)).vdev_summary_stats).wrapping_offset(((0 as i32)) as isize))).stats = (*(vdev_mc_stats)).vdev_summary_stats;
    ((*((*(ev)).vdev_chain_rssi).wrapping_offset(((0 as i32)) as isize))).vdev_id = (((*(last_req)).vdev_id) as u8);
    qdf_mem_copy((((((&raw mut ((*((*(ev)).vdev_chain_rssi).wrapping_offset(((0 as i32)) as isize))).chain_rssi)) as *mut i8)) as *mut core::ffi::c_void), (((((&raw mut (*(vdev_mc_stats)).chain_rssi)) as *mut i8)) as *const core::ffi::c_void), (((2u64)) as u32));
    (*(ev)).tx_rate_flags = (*(vdev_mc_stats)).tx_rate_flags;
    (*(ev)).bcn_protect_stats = (*(vdev_mc_stats)).pmf_bcn_stats;
    qdf_mem_copy((((((((*(ev)).vdev_extd_stats).wrapping_offset(((0 as i32)) as isize))) as *mut vdev_summary_extd_stats)) as *mut core::ffi::c_void), (((((&raw mut (*(vdev_mc_stats)).vdev_extd_stats)) as *mut vdev_summary_extd_stats)) as *const core::ffi::c_void), (((8u64)) as u32));
    if !((*(ev)).bcn_stats).is_null() {
        qdf_mem_copy((((((((*(ev)).bcn_stats).wrapping_offset(((0 as i32)) as isize))) as *mut recv_bcn_stats)) as *mut core::ffi::c_void), (((((&raw mut (*(vdev_mc_stats)).bcn_stats)) as *mut [recv_bcn_stats; 2])) as *const core::ffi::c_void), (((168u64)) as u32));
    }
    wlan_cp_stats_vdev_obj_unlock(vdev_cp_stats_priv);
    wlan_objmgr_vdev_release_ref(vdev, (((38 as i32)) as u32));
    return (0 as u32);
}

// source line 1229
unsafe extern "C" fn tgt_send_peer_mc_cp_stats(mut psoc: *mut wlan_objmgr_psoc, mut ev: *mut stats_event, mut last_req: *mut request_info) -> u32 {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_mc_stats: *mut peer_mc_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_mc_cp_stats);
    let mut peer_cp_stats_priv: *mut peer_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_cp_stats);
    if (((!(!(ev).is_null()))) || ((!(!(last_req).is_null())))) {
        return (((29 as i32)) as u32);
    }
    peer = wlan_objmgr_get_peer(psoc, (((*(last_req)).pdev_id) as u8), (((((&raw mut (*(last_req)).peer_mac_addr)) as *mut u8)) as *const u8), (((38 as i32)) as u32));
    if (!(!(peer).is_null())) {
        __qdf_trace_noop((((98 as i32)) as u32), ((b"peer object is null\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    peer_cp_stats_priv = wlan_cp_stats_get_peer_stats_obj(peer);
    if (!(!(peer_cp_stats_priv).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer cp stats object is null\0".as_ptr()) as *const u8), ((b"tgt_send_peer_mc_cp_stats\0".as_ptr()) as *const u8));
        wlan_objmgr_peer_release_ref(peer, (((38 as i32)) as u32));
        return (((29 as i32)) as u32);
    }
    wlan_cp_stats_peer_obj_lock(peer_cp_stats_priv);
    peer_mc_stats = (*(peer_cp_stats_priv)).peer_stats;
    (*(ev)).tx_rate = { let __a: u32 = (*(peer_mc_stats)).tx_rate; let __b: u32 = (((100 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    (*(ev)).rx_rate = { let __a: u32 = (*(peer_mc_stats)).rx_rate; let __b: u32 = (((100 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    if !((*(peer_mc_stats)).adv_stats).is_null() {
        (*(ev)).num_peer_adv_stats = (((1 as i32)) as u32);
        qdf_mem_copy((((*(ev)).peer_adv_stats) as *mut core::ffi::c_void), (((*(peer_mc_stats)).adv_stats) as *const core::ffi::c_void), (((24u64)) as u32));
    }
    wlan_cp_stats_peer_obj_unlock(peer_cp_stats_priv);
    wlan_objmgr_peer_release_ref(peer, (((38 as i32)) as u32));
    return (0 as u32);
}

// source line 1277
unsafe extern "C" fn tgt_send_pdev_mc_cp_stats(mut psoc: *mut wlan_objmgr_psoc, mut ev: *mut stats_event, mut last_req: *mut request_info) -> u32 {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut pdev_mc_stats: *mut pdev_mc_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_mc_cp_stats);
    let mut pdev_cp_stats_priv: *mut pdev_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cp_stats);
    let mut pdev_id: i32 = 0 as i32;
    let mut mac_id: u32 = 0 as u32;
    '__lbl_end: {
        vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
        if (((!(!(ev).is_null()))) || ((!(!(last_req).is_null())))) {
            return (((29 as i32)) as u32);
        }
        if policy_mgr_vdev_is_force_inactive(psoc, (((*(last_req)).vdev_id) as u8)) {
            __qdf_trace_noop((((98 as i32)) as u32), ((b"Ignore pdev stats on inactive link vdev %d\0".as_ptr()) as *const u8), (*(last_req)).vdev_id);
            return (0 as u32);
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (((*(last_req)).vdev_id) as u8), (((38 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"tgt_send_pdev_mc_cp_stats\0".as_ptr()) as *const u8));
            return (((29 as i32)) as u32);
        }
        pdev = wlan_vdev_get_pdev(vdev);
        if (!(!(pdev).is_null())) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is null\0".as_ptr()) as *const u8), ((b"tgt_send_pdev_mc_cp_stats\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        pdev_id = ((wlan_objmgr_pdev_get_pdev_id(pdev)) as i32);
        if ((((pdev_id) as u32)) != ((*(last_req)).pdev_id)) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev_id: %d invalid\0".as_ptr()) as *const u8), ((b"tgt_send_pdev_mc_cp_stats\0".as_ptr()) as *const u8), pdev_id);
            break '__lbl_end;
        }
        mac_id = policy_mgr_mode_get_macid_by_vdev_id(psoc, (*(last_req)).vdev_id);
        if ((mac_id) >= ((((2 as i32)) as u32))) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mac_id: %d invalid\0".as_ptr()) as *const u8), ((b"tgt_send_pdev_mc_cp_stats\0".as_ptr()) as *const u8), mac_id);
            break '__lbl_end;
        }
        pdev_cp_stats_priv = wlan_cp_stats_get_pdev_stats_obj(pdev);
        if (!(!(pdev_cp_stats_priv).is_null())) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev_cp_stats_priv is null\0".as_ptr()) as *const u8), ((b"tgt_send_pdev_mc_cp_stats\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        wlan_cp_stats_pdev_obj_lock(pdev_cp_stats_priv);
        pdev_mc_stats = (((((*(pdev_cp_stats_priv)).pdev_stats).wrapping_offset((mac_id) as isize))) as *mut pdev_mc_cp_stats);
        qdf_mem_copy((((*(ev)).pdev_stats) as *mut core::ffi::c_void), ((pdev_mc_stats) as *const core::ffi::c_void), (((12672u64)) as u32));
        wlan_cp_stats_pdev_obj_unlock(pdev_cp_stats_priv);
        wlan_objmgr_vdev_release_ref(vdev, (((38 as i32)) as u32));
        return (0 as u32);
    } // label: end
    wlan_objmgr_vdev_release_ref(vdev, (((38 as i32)) as u32));
    return (((29 as i32)) as u32);
    0 as u32
}

// source line 1345
unsafe extern "C" fn tgt_mc_cp_stats_get_tx_power(mut vdev: *mut wlan_objmgr_vdev, mut dbm: *mut i32) -> u32 {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut pdev_mc_stats: *mut pdev_mc_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_mc_cp_stats);
    let mut pdev_cp_stats_priv: *mut pdev_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_cp_stats);
    let mut vdev_mc_stats: *mut vdev_mc_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mc_cp_stats);
    let mut vdev_cp_stat: *mut vdev_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_cp_stats);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut vdev_power: u32 = (0 as u32);
    let mut mac_id: u32 = 0 as u32;
    vdev_cp_stat = wlan_cp_stats_get_vdev_stats_obj(vdev);
    if !(vdev_cp_stat).is_null() {
        wlan_cp_stats_vdev_obj_lock(vdev_cp_stat);
        vdev_mc_stats = (*(vdev_cp_stat)).vdev_stats;
        vdev_power = ((*(vdev_mc_stats)).vdev_extd_stats).vdev_tx_power;
        wlan_cp_stats_vdev_obj_unlock(vdev_cp_stat);
        if (vdev_power) != 0 {
            (*(dbm)) = ((vdev_power) as i32);
            return (0 as u32);
        }
    }
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is null\0".as_ptr()) as *const u8), ((b"tgt_mc_cp_stats_get_tx_power\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    psoc = ((*(pdev)).pdev_objmgr).wlan_psoc;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"tgt_mc_cp_stats_get_tx_power\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    mac_id = policy_mgr_mode_get_macid_by_vdev_id(psoc, ((((*(vdev)).vdev_objmgr).vdev_id) as u32));
    if ((mac_id) >= ((((2 as i32)) as u32))) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid mac_id %d\0".as_ptr()) as *const u8), ((b"tgt_mc_cp_stats_get_tx_power\0".as_ptr()) as *const u8), mac_id);
        return (((4 as i32)) as u32);
    }
    pdev_cp_stats_priv = wlan_cp_stats_get_pdev_stats_obj(pdev);
    if (!(!(pdev_cp_stats_priv).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev cp stats object is null\0".as_ptr()) as *const u8), ((b"tgt_mc_cp_stats_get_tx_power\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    wlan_cp_stats_pdev_obj_lock(pdev_cp_stats_priv);
    pdev_mc_stats = (((((*(pdev_cp_stats_priv)).pdev_stats).wrapping_offset((mac_id) as isize))) as *mut pdev_mc_cp_stats);
    (*(dbm)) = (*(pdev_mc_stats)).max_pwr;
    wlan_cp_stats_pdev_obj_unlock(pdev_cp_stats_priv);
    return (0 as u32);
}

// source line 1402
unsafe extern "C" fn tgt_mc_cp_stats_extract_vdev_and_extd_stats(mut psoc: *mut wlan_objmgr_psoc, mut ev: *mut stats_event) {
    let mut status: u32 = 0 as u32;
    let mut last_req: request_info = { let mut __init: request_info = core::mem::zeroed();
__init.cookie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
    let mut pending: bool = ((0 as i32)) != 0;
    let mut max_pwr: i32 = (0 as i32);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    status = ucfg_mc_cp_stats_get_pending_req(psoc, (0 as u32), (((&raw mut (last_req))) as *mut request_info));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ucfg_mc_cp_stats_get_pending_req failed\0".as_ptr()) as *const u8), ((b"tgt_mc_cp_stats_extract_vdev_and_extd_stats\0".as_ptr()) as *const u8));
        return;
    }
    if !((*(ev)).pdev_stats).is_null() {
        tgt_mc_cp_stats_extract_tx_power(psoc, ev, ((0 as i32)) != 0);
    } else {
        if !((*(ev)).vdev_extd_stats).is_null() {
            tgt_mc_cp_stats_extract_vdev_extd_stats(psoc, ev);
        }
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (((last_req).vdev_id) as u8), (((38 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"tgt_mc_cp_stats_extract_vdev_and_extd_stats\0".as_ptr()) as *const u8));
        return;
    }
    tgt_mc_cp_stats_get_tx_power(vdev, (((&raw mut (max_pwr))) as *mut i32));
    wlan_objmgr_vdev_release_ref(vdev, (((38 as i32)) as u32));
    if tgt_mc_cp_stats_is_last_event(ev, (0 as u32)) {
        ucfg_mc_cp_stats_reset_pending_req(psoc, (0 as u32), (((&raw mut (last_req))) as *mut request_info), (((&raw mut (pending))) as *mut bool));
        if (((((last_req).u).get_tx_power_cb).is_some()) && ((((pending) as i32)) != 0)) {
            ((((last_req).u).get_tx_power_cb).unwrap_unchecked())(max_pwr, (last_req).cookie);
        }
    }
}

// source line 1445
unsafe extern "C" fn tgt_mc_cp_stats_send_raw_station_stats(mut psoc: *mut wlan_objmgr_psoc, mut last_req: *mut request_info) {
    let mut info: stats_event = core::mem::zeroed::<stats_event>();
    let mut get_station_stats_cb: Option<unsafe extern "C" fn(*mut stats_event, *mut core::ffi::c_void)> = (Option::<unsafe extern "C" fn(*mut stats_event, *mut core::ffi::c_void)>::None);
    let mut status: u32 = 0 as u32;
    '__lbl_end: {
        info = { let mut __init: stats_event = core::mem::zeroed();
__init.num_pdev_stats = (0 as u32);
__init };
        get_station_stats_cb = ((*(last_req)).u).get_station_stats_cb;
        if (!((get_station_stats_cb).is_some())) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: callback is null\0".as_ptr()) as *const u8), ((b"tgt_mc_cp_stats_send_raw_station_stats\0".as_ptr()) as *const u8));
            return;
        }
        (info).num_summary_stats = (((1 as i32)) as u32);
        (info).num_chain_rssi_stats = (((1 as i32)) as u32);
        (info).num_vdev_extd_stats = (((1 as i32)) as u32);
        (info).vdev_summary_stats = ((__qdf_mem_malloc((104u64), ((b"tgt_mc_cp_stats_send_raw_station_stats\0".as_ptr()) as *const u8), (((1463 as i32)) as u32))) as *mut summary_stats_event);
        (info).vdev_chain_rssi = ((__qdf_mem_malloc((3u64), ((b"tgt_mc_cp_stats_send_raw_station_stats\0".as_ptr()) as *const u8), (((1464 as i32)) as u32))) as *mut chain_rssi_event);
        (info).vdev_extd_stats = ((__qdf_mem_malloc((8u64), ((b"tgt_mc_cp_stats_send_raw_station_stats\0".as_ptr()) as *const u8), (((1466 as i32)) as u32))) as *mut vdev_summary_extd_stats);
        if (((((!(!((info).vdev_summary_stats).is_null()))) || ((!(!((info).vdev_chain_rssi).is_null()))))) || ((!(!((info).vdev_extd_stats).is_null())))) {
            break '__lbl_end;
        }
        if wlan_cp_stats_is_bcn_rssi_history_report_cfg_enable(psoc) {
            (info).num_recv_bcn_stats = (((1 as i32)) as u32);
            (info).bcn_stats = ((__qdf_mem_malloc((84u64), ((b"tgt_mc_cp_stats_send_raw_station_stats\0".as_ptr()) as *const u8), (((1474 as i32)) as u32))) as *mut recv_bcn_stats);
            if (!(!((info).bcn_stats).is_null())) {
                break '__lbl_end;
            }
        }
        status = tgt_send_vdev_mc_cp_stats(psoc, (((&raw mut (info))) as *mut stats_event), last_req);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tgt_send_vdev_mc_cp_stats failed\0".as_ptr()) as *const u8), ((b"tgt_mc_cp_stats_send_raw_station_stats\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        (info).peer_adv_stats = ((__qdf_mem_malloc((24u64), ((b"tgt_mc_cp_stats_send_raw_station_stats\0".as_ptr()) as *const u8), (((1485 as i32)) as u32))) as *mut peer_adv_mc_cp_stats);
        if (!(!((info).peer_adv_stats).is_null())) {
            break '__lbl_end;
        }
        status = tgt_send_peer_mc_cp_stats(psoc, (((&raw mut (info))) as *mut stats_event), last_req);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tgt_send_peer_mc_cp_stats failed\0".as_ptr()) as *const u8), ((b"tgt_mc_cp_stats_send_raw_station_stats\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        (info).num_pdev_stats = (((1 as i32)) as u32);
        (info).pdev_stats = ((__qdf_mem_malloc((12672u64), ((b"tgt_mc_cp_stats_send_raw_station_stats\0".as_ptr()) as *const u8), (((1496 as i32)) as u32))) as *mut pdev_mc_cp_stats);
        if (!(!((info).pdev_stats).is_null())) {
            break '__lbl_end;
        }
        status = tgt_send_pdev_mc_cp_stats(psoc, (((&raw mut (info))) as *mut stats_event), last_req);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tgt_send_pdev_mc_cp_stats failed\0".as_ptr()) as *const u8), ((b"tgt_mc_cp_stats_send_raw_station_stats\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        status = tgt_mc_cp_stats_send_recv_bcn_stats(psoc, (((&raw mut (info))) as *mut stats_event));
    } // label: end
    ((get_station_stats_cb).unwrap_unchecked())((((&raw mut (info))) as *mut stats_event), (*(last_req)).cookie);
    ucfg_mc_cp_stats_free_stats_resources((((&raw mut (info))) as *mut stats_event));
}

// source line 1516
unsafe extern "C" fn tgt_mc_cp_stats_prepare_n_send_raw_station_stats(mut psoc: *mut wlan_objmgr_psoc, mut last_req: *mut request_info) {
    let mut i: u8 = 0 as u8;
    if (!((((*(last_req)).ml_vdev_info).ml_vdev_count) != 0)) {
        __qdf_trace_noop((((98 as i32)) as u32), ((b"Invoking get_station_cb for vdev_id[%d]\0".as_ptr()) as *const u8), (*(last_req)).vdev_id);
        tgt_mc_cp_stats_send_raw_station_stats(psoc, last_req);
        return;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((((*(last_req)).ml_vdev_info).ml_vdev_count) as i32)))) { break '__kf_loop_1; }
            (*(last_req)).vdev_id = (((*((((&raw mut ((*(last_req)).ml_vdev_info).ml_vdev_id)) as *mut u8)).wrapping_offset((i) as isize))) as u32);
            qdf_mem_copy((((((&raw mut (*(last_req)).peer_mac_addr)) as *mut u8)) as *mut core::ffi::c_void), (((((((((((((&raw mut (*(last_req)).ml_peer_mac_addr)) as *mut [u8; 6])).wrapping_offset((i) as isize))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            __qdf_trace_noop((((98 as i32)) as u32), ((b"Invoking get_station_cb for ml vdev_id[%d]\0".as_ptr()) as *const u8), (*(last_req)).vdev_id);
            tgt_mc_cp_stats_send_raw_station_stats(psoc, last_req);
        }
    }
}

// source line 1548
unsafe extern "C" fn tgt_mc_cp_stats_extract_vdev_bcn_rssi_history(mut psoc: *mut wlan_objmgr_psoc, mut ev: *mut stats_event) {
    let mut status: u32 = 0 as u32;
    let mut last_req: request_info = core::mem::zeroed::<request_info>();
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_mc_stats: *mut vdev_mc_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mc_cp_stats);
    let mut vdev_cp_stats_priv: *mut vdev_cp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_cp_stats);
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    let mut ev_vdev_id: u8 = 0 as u8;
    let mut existing_vdev_id: u8 = 0 as u8;
    '__lbl_end: {
        last_req = { let mut __init: request_info = core::mem::zeroed();
__init.cookie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
        status = ucfg_mc_cp_stats_get_pending_req(psoc, (((1 as i32)) as u32), (((&raw mut (last_req))) as *mut request_info));
        if (((0 as u32)) != (status)) {
            return;
        }
        if (((!(!((*(ev)).bcn_stats).is_null()))) || ((!(((*(ev)).num_recv_bcn_stats) != 0)))) {
            return;
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (((last_req).vdev_id) as u8), (((38 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"tgt_mc_cp_stats_extract_vdev_bcn_rssi_history\0".as_ptr()) as *const u8));
            return;
        }
        vdev_cp_stats_priv = wlan_cp_stats_get_vdev_stats_obj(vdev);
        if (!(!(vdev_cp_stats_priv).is_null())) {
            wlan_objmgr_vdev_release_ref(vdev, (((38 as i32)) as u32));
            return;
        }
        wlan_cp_stats_vdev_obj_lock(vdev_cp_stats_priv);
        vdev_mc_stats = (*(vdev_cp_stats_priv)).vdev_stats;
        if (!(!(vdev_mc_stats).is_null())) {
            break '__lbl_end;
        }
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(ev)).num_recv_bcn_stats))) { break '__kf_loop_1; }
                ev_vdev_id = ((*((*(ev)).bcn_stats).wrapping_offset((i) as isize))).vdev_id;
                {
                    j = (0 as u8);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as i32)) < ((2 as i32)))) { break '__kf_loop_2; }
                        existing_vdev_id = ((*((((&raw mut (*(vdev_mc_stats)).bcn_stats)) as *mut recv_bcn_stats)).wrapping_offset((j) as isize))).vdev_id;
                        if ((((((existing_vdev_id) as i32)) == (((ev_vdev_id) as i32)))) || (((((existing_vdev_id) as i32)) == ((255 as i32))))) {
                            if ((((((existing_vdev_id) as i32)) == ((255 as i32)))) && ((((*(vdev_mc_stats)).num_recv_bcn_stats) < ((((2 as i32)) as u32))))) {
                                { let __lp = ((&raw mut (*(vdev_mc_stats)).num_recv_bcn_stats)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                            }
                            ((*((((&raw mut (*(vdev_mc_stats)).bcn_stats)) as *mut recv_bcn_stats)).wrapping_offset((j) as isize))).vdev_id = ev_vdev_id;
                            qdf_mem_copy((((((&raw mut ((*((((&raw mut (*(vdev_mc_stats)).bcn_stats)) as *mut recv_bcn_stats)).wrapping_offset((j) as isize))).bcn_history)) as *mut [bcn_his_info; 10])) as *mut core::ffi::c_void), (((((&raw mut ((*((*(ev)).bcn_stats).wrapping_offset((i) as isize))).bcn_history)) as *mut [bcn_his_info; 10])) as *const core::ffi::c_void), (((80 as u64)) as u32));
                            break '__kf_loop_2;
                        }
                    }
                }
            }
        }
    } // label: end
    wlan_cp_stats_vdev_obj_unlock(vdev_cp_stats_priv);
    wlan_objmgr_vdev_release_ref(vdev, (((38 as i32)) as u32));
}

// source line 1615
unsafe extern "C" fn tgt_mc_cp_stats_extract_station_stats(mut psoc: *mut wlan_objmgr_psoc, mut ev: *mut stats_event) {
    let mut status: u32 = 0 as u32;
    let mut last_req: request_info = { let mut __init: request_info = core::mem::zeroed();
__init.cookie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
    let mut pending: bool = ((0 as i32)) != 0;
    status = ucfg_mc_cp_stats_get_pending_req(psoc, (((1 as i32)) as u32), (((&raw mut (last_req))) as *mut request_info));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ucfg_mc_cp_stats_get_pending_req failed\0".as_ptr()) as *const u8), ((b"tgt_mc_cp_stats_extract_station_stats\0".as_ptr()) as *const u8));
        return;
    }
    tgt_mc_cp_stats_extract_tx_power(psoc, ev, ((1 as i32)) != 0);
    tgt_mc_cp_stats_extract_peer_stats(psoc, ev, ((1 as i32)) != 0);
    tgt_mc_cp_stats_extract_vdev_summary_stats(psoc, ev);
    tgt_mc_cp_stats_extract_vdev_chain_rssi_stats(psoc, ev);
    tgt_mc_cp_stats_extract_pmf_bcn_stats(psoc, ev);
    tgt_mc_cp_stats_extract_vdev_extd_stats(psoc, ev);
    tgt_mc_cp_stats_extract_vdev_bcn_rssi_history(psoc, ev);
    if tgt_mc_cp_stats_is_last_event(ev, (((1 as i32)) as u32)) {
        ucfg_mc_cp_stats_reset_pending_req(psoc, (((1 as i32)) as u32), (((&raw mut (last_req))) as *mut request_info), (((&raw mut (pending))) as *mut bool));
        if (((((pending) as i32)) != 0) && ((((last_req).u).get_station_stats_cb).is_some())) {
            tgt_mc_cp_stats_prepare_n_send_raw_station_stats(psoc, (((&raw mut (last_req))) as *mut request_info));
            tgt_mc_cp_stats_reset_num_recv_bcn_stats(psoc, (((&raw mut (last_req))) as *mut request_info));
        }
    }
}

// source line 1656
unsafe extern "C" fn tgt_mc_cp_send_lost_link_stats(mut psoc: *mut wlan_objmgr_psoc, mut ev: *mut stats_event) {
    let mut psoc_cp_stats_priv: *mut psoc_cp_stats = wlan_cp_stats_get_psoc_stats_obj(psoc);
    if ((!(psoc_cp_stats_priv).is_null()) && (((*(psoc_cp_stats_priv)).legacy_stats_cb).is_some())) {
        (((*(psoc_cp_stats_priv)).legacy_stats_cb).unwrap_unchecked())(((ev) as *mut core::ffi::c_void));
    }
}

// source line 1667
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_mc_cp_stats_process_infra_stats_event(mut psoc: *mut wlan_objmgr_psoc, mut infra_event: *mut infra_cp_stats_event) -> u32 {
    if (!(!(infra_event).is_null())) {
        return (((29 as i32)) as u32);
    }
    tgt_mc_infra_cp_stats_extract_twt_stats(psoc, infra_event);
    return (0 as u32);
}

// source line 1680
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_mc_cp_stats_process_stats_event(mut psoc: *mut wlan_objmgr_psoc, mut ev: *mut stats_event) -> u32 {
    if ucfg_mc_cp_stats_is_req_pending(psoc, (0 as u32)) {
        tgt_mc_cp_stats_extract_vdev_and_extd_stats(psoc, ev);
    }
    if ucfg_mc_cp_stats_is_req_pending(psoc, (((2 as i32)) as u32)) {
        tgt_mc_cp_stats_extract_peer_stats(psoc, ev, ((0 as i32)) != 0);
    }
    if ucfg_mc_cp_stats_is_req_pending(psoc, (((1 as i32)) as u32)) {
        tgt_mc_cp_stats_extract_station_stats(psoc, ev);
    }
    if ucfg_mc_cp_stats_is_req_pending(psoc, (((3 as i32)) as u32)) {
        tgt_mc_cp_stats_extract_mib_stats(psoc, ev);
    }
    if ucfg_mc_cp_stats_is_req_pending(psoc, (((4 as i32)) as u32)) {
        tgt_mc_cp_stats_extract_peer_stats_info_ext(psoc, ev);
    }
    if ucfg_mc_cp_stats_is_req_pending(psoc, (((5 as i32)) as u32)) {
        tgt_mc_cp_stats_extract_congestion_stats(psoc, ev);
    }
    tgt_mc_cp_stats_extract_cca_stats(psoc, ev);
    tgt_mc_cp_send_lost_link_stats(psoc, ev);
    return (0 as u32);
}

// source line 1709
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_mc_cp_stats_process_big_data_stats_event(mut psoc: *mut wlan_objmgr_psoc, mut ev: *mut big_data_stats_event) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut last_req: request_info = { let mut __init: request_info = core::mem::zeroed();
__init.cookie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init };
    let mut pending: bool = ((0 as i32)) != 0;
    if (!(!(ev).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid data\0".as_ptr()) as *const u8), ((b"tgt_mc_cp_stats_process_big_data_stats_event\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = ucfg_mc_cp_stats_get_pending_req(psoc, (((6 as i32)) as u32), (((&raw mut (last_req))) as *mut request_info));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ucfg_mc_cp_stats_get_pending_req failed\0".as_ptr()) as *const u8), ((b"tgt_mc_cp_stats_process_big_data_stats_event\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ucfg_mc_cp_stats_reset_pending_req(psoc, (((6 as i32)) as u32), (((&raw mut (last_req))) as *mut request_info), (((&raw mut (pending))) as *mut bool));
    if (((((last_req).u).get_big_data_stats_cb).is_some()) && ((((pending) as i32)) != 0)) {
        ((((last_req).u).get_big_data_stats_cb).unwrap_unchecked())(ev, (last_req).cookie);
        ((last_req).u).get_big_data_stats_cb = (Option::<unsafe extern "C" fn(*mut big_data_stats_event, *mut core::ffi::c_void)>::None);
    } else {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: callback to send big data stats not found\0".as_ptr()) as *const u8), ((b"tgt_mc_cp_stats_process_big_data_stats_event\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 1744
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_mc_cp_stats_inc_wake_lock_stats(mut psoc: *mut wlan_objmgr_psoc, mut reason: u32, mut stats: *mut wake_lock_stats, mut unspecified_wake_count: *mut u32) -> u32 {
    let mut tx_ops: *mut wlan_lmac_if_cp_stats_tx_ops = target_if_cp_stats_get_tx_ops(psoc);
    if (((!(!(tx_ops).is_null()))) || ((!(((*(tx_ops)).inc_wake_lock_stats).is_some())))) {
        return (((29 as i32)) as u32);
    }
    (((*(tx_ops)).inc_wake_lock_stats).unwrap_unchecked())(reason, stats, unspecified_wake_count);
    return (0 as u32);
}

// source line 1760
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_send_mc_cp_stats_req(mut psoc: *mut wlan_objmgr_psoc, mut r#type: u32, mut req: *mut request_info) -> u32 {
    let mut tx_ops: *mut wlan_lmac_if_cp_stats_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_cp_stats_tx_ops);
    let mut status: u32 = 0 as u32;
    tx_ops = target_if_cp_stats_get_tx_ops(psoc);
    if (!(!(tx_ops).is_null())) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not get tx_ops\0".as_ptr()) as *const u8), ((b"tgt_send_mc_cp_stats_req\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    match ((r#type) as i128) {
        4 => '__kf_sw_1: {
            if (!(((*(tx_ops)).send_req_peer_stats).is_some())) {
                qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not get send_req_peer_stats\0".as_ptr()) as *const u8), ((b"tgt_send_mc_cp_stats_req\0".as_ptr()) as *const u8));
                return (((29 as i32)) as u32);
            }
            status = (((*(tx_ops)).send_req_peer_stats).unwrap_unchecked())(psoc, req);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            status = send_big_data_stats_req(tx_ops, psoc, req);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            if (!(((*(tx_ops)).send_req_stats).is_some())) {
                qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not get send_req_stats\0".as_ptr()) as *const u8), ((b"tgt_send_mc_cp_stats_req\0".as_ptr()) as *const u8));
                return (((29 as i32)) as u32);
            }
            status = (((*(tx_ops)).send_req_stats).unwrap_unchecked())(psoc, r#type, req);
        },
    }
    return status;
}

// source line 1795
#[unsafe(no_mangle)]
pub unsafe extern "C" fn tgt_set_pdev_stats_update_period(mut psoc: *mut wlan_objmgr_psoc, mut pdev_id: u8, mut val: u32) -> u32 {
    let mut tx_ops: *mut wlan_lmac_if_cp_stats_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_cp_stats_tx_ops);
    let mut status: u32 = 0 as u32;
    tx_ops = target_if_cp_stats_get_tx_ops(psoc);
    if (((!(!(tx_ops).is_null()))) || ((!(((*(tx_ops)).set_pdev_stats_update_period).is_some())))) {
        qdf_trace_msg((((98 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not get tx_ops\0".as_ptr()) as *const u8), ((b"tgt_set_pdev_stats_update_period\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    status = (((*(tx_ops)).set_pdev_stats_update_period).unwrap_unchecked())(psoc, pdev_id, val);
    return status;
}

