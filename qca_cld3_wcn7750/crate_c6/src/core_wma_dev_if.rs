// ===========================================================================
// LAYER 1: Module Core Logic — wma_dev_if
// Source: qcom/opensource/wlan/qcacld-3.0/core/wma/src/wma_dev_if.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 131
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_find_vdev_id_by_addr(mut wma: *mut t_wma_handle, mut addr: *mut u8, mut vdev_id: *mut u8) -> u32 {
    let mut i: u8 = 0 as u8;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(wma)).max_bssid) as i32)))) { break '__kf_loop_1; }
            vdev = ((*((*(wma)).interfaces).wrapping_offset((i) as isize))).vdev;
            if (!(!(vdev).is_null())) {
                continue '__kf_loop_1;
            }
            if ((((qdf_is_macaddr_equal(((((wlan_vdev_mlme_get_macaddr(vdev)) as *mut qdf_mac_addr)) as *const qdf_mac_addr), ((((addr) as *mut qdf_mac_addr)) as *const qdf_mac_addr))) as i32)) == ((1 as i32))) {
                (*(vdev_id)) = i;
                return (0 as u32);
            }
            if ((((qdf_is_macaddr_equal(((((wlan_vdev_mlme_get_mldaddr(vdev)) as *mut qdf_mac_addr)) as *const qdf_mac_addr), ((((addr) as *mut qdf_mac_addr)) as *const qdf_mac_addr))) as i32)) == ((1 as i32))) {
                (*(vdev_id)) = i;
                return (0 as u32);
            }
        }
    }
    return (((16 as i32)) as u32);
}

// source line 170
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_is_vdev_in_ap_mode(mut wma: *mut t_wma_handle, mut vdev_id: u8) -> bool {
    let mut intf: *mut wma_txrx_node = (*(wma)).interfaces;
    if ((((vdev_id) as i32)) >= ((((*(wma)).max_bssid) as i32))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev_id %hu\0".as_ptr()) as *const u8), ((b"wma_is_vdev_in_ap_mode\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        {
            {
            }
        }
        return ((0 as i32)) != 0;
    }
    if ((((((*(intf).wrapping_offset((vdev_id) as isize))).r#type) == ((((1 as i32)) as u32)))) && (((((((*(intf).wrapping_offset((vdev_id) as isize))).sub_type) == ((((3 as i32)) as u32)))) || (((((*(intf).wrapping_offset((vdev_id) as isize))).sub_type) == ((0 as u32))))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 188
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_get_vdev_bssid(mut vdev: *mut wlan_objmgr_vdev) -> *mut u8 {
    let mut mlme_obj: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"wma_get_vdev_bssid\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    mlme_obj = wlan_vdev_mlme_get_cmpt_obj(vdev);
    if (!(!(mlme_obj).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get mlme_obj\0".as_ptr()) as *const u8), ((b"wma_get_vdev_bssid\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    return (((&raw mut (((*(mlme_obj)).mgmt).generic).bssid)) as *mut u8);
}

// source line 206
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_find_vdev_id_by_bssid(mut wma: *mut t_wma_handle, mut bssid: *mut u8, mut vdev_id: *mut u8) -> u32 {
    let mut i: i32 = 0 as i32;
    let mut bssid_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(wma)).max_bssid) as i32)))) { break '__kf_loop_1; }
            if (!(!(((*((*(wma)).interfaces).wrapping_offset((i) as isize))).vdev).is_null())) {
                continue '__kf_loop_1;
            }
            bssid_addr = wma_get_vdev_bssid(((*((*(wma)).interfaces).wrapping_offset((i) as isize))).vdev);
            if (!(!(bssid_addr).is_null())) {
                continue '__kf_loop_1;
            }
            if ((((qdf_is_macaddr_equal(((((bssid_addr) as *mut qdf_mac_addr)) as *const qdf_mac_addr), ((((bssid) as *mut qdf_mac_addr)) as *const qdf_mac_addr))) as i32)) == ((1 as i32))) {
                (*(vdev_id)) = ((i) as u8);
                return (0 as u32);
            }
        }
    }
    return (((16 as i32)) as u32);
}

// source line 241
unsafe extern "C" fn wma_find_req_on_timer_expiry(mut wma: *mut t_wma_handle, mut req: *mut wma_target_req) -> u32 {
    let mut req_msg: *mut wma_target_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_target_req);
    let mut found: bool = ((0 as i32)) != 0;
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut status: u32 = 0 as u32;
    qdf_spin_lock_bh((((&raw mut (*(wma)).wma_hold_req_q_lock)) as *mut qdf_spinlock), ((b"wma_find_req_on_timer_expiry\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (qdf_list_peek_front((((&raw mut (*(wma)).wma_hold_req_queue)) as *mut qdf_list_s), (((&raw mut (next_node))) as *mut *mut list_head)))) {
        qdf_spin_unlock_bh((((&raw mut (*(wma)).wma_hold_req_q_lock)) as *mut qdf_spinlock));
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to get msg node from request queue\0".as_ptr()) as *const u8), ((b"wma_find_req_on_timer_expiry\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            cur_node = next_node;
            req_msg = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wma_target_req) };
            if ((req_msg) != (req)) {
                break '__kf_dw_1;
            }
            found = ((1 as i32)) != 0;
            status = qdf_list_remove_node((((&raw mut (*(wma)).wma_hold_req_queue)) as *mut qdf_list_s), cur_node);
            if (((0 as u32)) != (status)) {
                qdf_spin_unlock_bh((((&raw mut (*(wma)).wma_hold_req_q_lock)) as *mut qdf_spinlock));
                __qdf_trace_noop((((54 as i32)) as u32), ((b"Failed to remove request for req %pK\0".as_ptr()) as *const u8), req);
                return (((16 as i32)) as u32);
            }
            break '__kf_loop_1;
        }
        if !((((0 as u32)) == (qdf_list_peek_next((((&raw mut (*(wma)).wma_hold_req_queue)) as *mut qdf_list_s), cur_node, (((&raw mut (next_node))) as *mut *mut list_head))))) { break '__kf_loop_1; }
    }
    qdf_spin_unlock_bh((((&raw mut (*(wma)).wma_hold_req_q_lock)) as *mut qdf_spinlock));
    if (!(found)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target request not found for req %pK\0".as_ptr()) as *const u8), ((b"wma_find_req_on_timer_expiry\0".as_ptr()) as *const u8), req);
        return (((4 as i32)) as u32);
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"target request found for vdev id: %d type %d\0".as_ptr()) as *const u8), (((*(req_msg)).vdev_id) as i32), (((*(req_msg)).r#type) as i32));
    return (0 as u32);
}

// source line 301
unsafe extern "C" fn wma_find_req(mut wma: *mut t_wma_handle, mut vdev_id: u8, mut r#type: u8, mut peer_addr: *mut qdf_mac_addr) -> *mut wma_target_req {
    let mut req_msg: *mut wma_target_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_target_req);
    let mut found: bool = ((0 as i32)) != 0;
    let mut node1: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut node2: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut status: u32 = 0 as u32;
    qdf_spin_lock_bh((((&raw mut (*(wma)).wma_hold_req_q_lock)) as *mut qdf_spinlock), ((b"wma_find_req\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (qdf_list_peek_front((((&raw mut (*(wma)).wma_hold_req_queue)) as *mut qdf_list_s), (((&raw mut (node2))) as *mut *mut list_head)))) {
        qdf_spin_unlock_bh((((&raw mut (*(wma)).wma_hold_req_q_lock)) as *mut qdf_spinlock));
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to get msg node from request queue\0".as_ptr()) as *const u8), ((b"wma_find_req\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_target_req);
    }
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            node1 = node2;
            req_msg = { {
}
(((((((node1) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wma_target_req) };
            if (((((*(req_msg)).vdev_id) as i32)) != (((vdev_id) as i32))) {
                break '__kf_dw_1;
            }
            if (((((*(req_msg)).r#type) as i32)) != (((r#type) as i32))) {
                break '__kf_dw_1;
            }
            found = ((1 as i32)) != 0;
            if ((((((((r#type) as i32)) == ((8 as i32)))) && (!(peer_addr).is_null()))) && ((!(qdf_is_macaddr_equal((((((&raw mut (*(req_msg)).addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr), ((peer_addr) as *const qdf_mac_addr)))))) {
                found = ((0 as i32)) != 0;
            }
            status = qdf_list_remove_node((((&raw mut (*(wma)).wma_hold_req_queue)) as *mut qdf_list_s), node1);
            if (((0 as u32)) != (status)) {
                qdf_spin_unlock_bh((((&raw mut (*(wma)).wma_hold_req_q_lock)) as *mut qdf_spinlock));
                __qdf_trace_noop((((54 as i32)) as u32), ((b"Failed to remove request for vdev_id %d type %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((r#type) as i32));
                return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_target_req);
            }
            break '__kf_loop_1;
        }
        if !((((0 as u32)) == (qdf_list_peek_next((((&raw mut (*(wma)).wma_hold_req_queue)) as *mut qdf_list_s), node1, (((&raw mut (node2))) as *mut *mut list_head))))) { break '__kf_loop_1; }
    }
    qdf_spin_unlock_bh((((&raw mut (*(wma)).wma_hold_req_q_lock)) as *mut qdf_spinlock));
    if (!(found)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target request not found for vdev_id %d type %d\0".as_ptr()) as *const u8), ((b"wma_find_req\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((r#type) as i32));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_target_req);
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"target request found for vdev id: %d type %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((r#type) as i32));
    return req_msg;
}

// source line 357
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_find_remove_req_msgtype(mut wma: *mut t_wma_handle, mut vdev_id: u8, mut macaddr: *mut qdf_mac_addr, mut msg_type: u32) -> *mut wma_target_req {
    let mut req_msg: *mut wma_target_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_target_req);
    let mut found: bool = ((0 as i32)) != 0;
    let mut node1: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut node2: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut status: u32 = 0 as u32;
    qdf_spin_lock_bh((((&raw mut (*(wma)).wma_hold_req_q_lock)) as *mut qdf_spinlock), ((b"wma_find_remove_req_msgtype\0".as_ptr()) as *const u8));
    if (((0 as u32)) != (qdf_list_peek_front((((&raw mut (*(wma)).wma_hold_req_queue)) as *mut qdf_list_s), (((&raw mut (node2))) as *mut *mut list_head)))) {
        qdf_spin_unlock_bh((((&raw mut (*(wma)).wma_hold_req_q_lock)) as *mut qdf_spinlock));
        __qdf_trace_noop((((54 as i32)) as u32), ((b"unable to get msg node from request queue for vdev_id %d type %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), msg_type);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_target_req);
    }
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            node1 = node2;
            req_msg = { {
}
(((((((node1) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((144 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut wma_target_req) };
            if (((((*(req_msg)).vdev_id) as i32)) != (((vdev_id) as i32))) {
                break '__kf_dw_1;
            }
            if (((*(req_msg)).msg_type) != (msg_type)) {
                break '__kf_dw_1;
            }
            if ((((!(macaddr).is_null()) && ((!(qdf_is_macaddr_zero((((((&raw mut (*(req_msg)).addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr))))))) && ((!(qdf_is_macaddr_equal(((macaddr) as *const qdf_mac_addr), (((((&raw mut (*(req_msg)).addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)))))) {
                break '__kf_dw_1;
            }
            found = ((1 as i32)) != 0;
            status = qdf_list_remove_node((((&raw mut (*(wma)).wma_hold_req_queue)) as *mut qdf_list_s), node1);
            if (((0 as u32)) != (status)) {
                qdf_spin_unlock_bh((((&raw mut (*(wma)).wma_hold_req_q_lock)) as *mut qdf_spinlock));
                __qdf_trace_noop((((54 as i32)) as u32), ((b"Failed to remove request. vdev_id %d type %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), msg_type);
                return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_target_req);
            }
            break '__kf_loop_1;
        }
        if !((((0 as u32)) == (qdf_list_peek_next((((&raw mut (*(wma)).wma_hold_req_queue)) as *mut qdf_list_s), node1, (((&raw mut (node2))) as *mut *mut list_head))))) { break '__kf_loop_1; }
    }
    qdf_spin_unlock_bh((((&raw mut (*(wma)).wma_hold_req_q_lock)) as *mut qdf_spinlock));
    if (!(found)) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"target request not found for vdev_id %d type %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), msg_type);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_target_req);
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"target request found for vdev id: %d type %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), msg_type);
    return req_msg;
}

// source line 413
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_vdev_detach_callback(mut rsp: *mut vdev_delete_response) -> u32 {
    let mut wma: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut iface: *mut wma_txrx_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
    wma = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_vdev_detach_callback\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma).is_null())) {
        return (((16 as i32)) as u32);
    }
    if (((((*(rsp)).vdev_id) as i32)) >= ((((*(wma)).max_bssid) as i32))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev delete response with invalid vdev_id :%d\0".as_ptr()) as *const u8), ((b"wma_vdev_detach_callback\0".as_ptr()) as *const u8), (((*(rsp)).vdev_id) as i32));
        {
            {
            }
        }
        return (((16 as i32)) as u32);
    }
    iface = (((((*(wma)).interfaces).wrapping_offset(((*(rsp)).vdev_id) as isize))) as *mut wma_txrx_node);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"vdev del response received for VDEV_%d\0".as_ptr()) as *const u8), (((*(rsp)).vdev_id) as i32));
    (*(iface)).del_staself_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if !((*(iface)).roam_scan_stats_req).is_null() {
        let mut roam_scan_stats_req: *mut sir_roam_scan_stats = (*(iface)).roam_scan_stats_req;
        (*(iface)).roam_scan_stats_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sir_roam_scan_stats);
        __qdf_mem_free(((roam_scan_stats_req) as *mut core::ffi::c_void));
    }
    wma_vdev_deinit(iface);
    qdf_mem_zero(((iface) as *mut core::ffi::c_void), (((488u64)) as u32));
    wma_vdev_init(iface);
    mlme_vdev_del_resp((*(rsp)).vdev_id);
    return (0 as u32);
}

// source line 453
unsafe extern "C" fn wma_cdp_vdev_detach(mut soc: *mut cdp_soc_t, mut wma_handle: *mut t_wma_handle, mut vdev_id: u8) {
    let mut iface: *mut wma_txrx_node = (((((*(wma_handle)).interfaces).wrapping_offset((vdev_id) as isize))) as *mut wma_txrx_node);
    let mut vdev: *mut wlan_objmgr_vdev = (*(iface)).vdev;
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"wma_cdp_vdev_detach\0".as_ptr()) as *const u8));
        return;
    }
    if ((!(soc).is_null()) && (((((wlan_vdev_get_id(vdev)) as i32)) != ((255 as i32))))) {
        cdp_vdev_detach(soc, vdev_id, (Option::<unsafe extern "C" fn(*mut core::ffi::c_void)>::None), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    }
}

// source line 478
unsafe extern "C" fn wma_release_vdev_ref(mut iface: *mut wma_txrx_node) {
    let mut vdev: *mut wlan_objmgr_vdev = (*(iface)).vdev;
    if (!(!(vdev).is_null())) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"vdev context is NULL\0".as_ptr()) as *const u8));
        return;
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"vdev state: %d\0".as_ptr()) as *const u8), (*(vdev)).obj_state);
    if (((*(vdev)).obj_state) != ((((6 as i32)) as u32))) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"no vdev delete\0".as_ptr()) as *const u8));
        return;
    }
    (*(iface)).vdev_active = ((0 as i32)) != 0;
    (*(iface)).vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if !(vdev).is_null() {
        wlan_objmgr_vdev_release_ref(vdev, (((8 as i32)) as u32));
    }
}

// source line 505
unsafe extern "C" fn wma_handle_vdev_detach(mut wma_handle: *mut t_wma_handle, mut del_vdev_req_param: *mut del_vdev_params) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut vdev_id: u8 = (*(del_vdev_req_param)).vdev_id;
    let mut iface: *mut wma_txrx_node = (((((*(wma_handle)).interfaces).wrapping_offset((vdev_id) as isize))) as *mut wma_txrx_node);
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"wma_handle_vdev_detach\0".as_ptr()) as *const u8));
    let mut mgmt_params: wmi_mgmt_params = core::mem::zeroed::<wmi_mgmt_params>();
    if (!(!(soc).is_null())) {
        status = (((16 as i32)) as u32);
    }
    wma_cdp_vdev_detach(((soc) as *mut cdp_soc_t), wma_handle, vdev_id);
    if qdf_is_recovering() {
        wlan_mgmt_txrx_vdev_drain((*(iface)).vdev, Some(wma_mgmt_frame_fill_peer_cb), (((((&raw mut (mgmt_params))) as *mut wmi_mgmt_params)) as *mut core::ffi::c_void));
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Releasing wma reference for vdev:%d\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    wma_release_vdev_ref(iface);
    return status;
}

// source line 534
unsafe extern "C" fn wma_self_peer_remove(mut wma_handle: *mut t_wma_handle, mut del_vdev_req: *mut del_vdev_params) -> u32 {
    let mut qdf_status: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    let mut msg: *mut wma_target_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_target_req);
    let mut sta_self_wmi_rsp: *mut del_sta_self_rsp_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut del_sta_self_rsp_params);
    '__lbl_error: {
        vdev_id = (*(del_vdev_req)).vdev_id;
        msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_target_req);
        sta_self_wmi_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut del_sta_self_rsp_params);
        __qdf_trace_noop((((54 as i32)) as u32), ((b"P2P Device: removing self peer %pM\0".as_ptr()) as *const u8), (((&raw mut (*(del_vdev_req)).self_mac_addr)) as *mut u8));
        if wmi_service_enabled((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((110 as i32)) as u32)) {
            sta_self_wmi_rsp = ((__qdf_mem_malloc((8u64), ((b"wma_self_peer_remove\0".as_ptr()) as *const u8), (((548 as i32)) as u32))) as *mut del_sta_self_rsp_params);
            if (!(!(sta_self_wmi_rsp).is_null())) {
                qdf_status = (((2 as i32)) as u32);
                break '__lbl_error;
            }
            (*(sta_self_wmi_rsp)).self_sta_param = del_vdev_req;
            msg = wma_fill_hold_req(wma_handle, vdev_id, (((4131 as i32)) as u32), (((3 as i32)) as u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), ((sta_self_wmi_rsp) as *mut core::ffi::c_void), (((8000 as i32)) as u32));
            if (!(!(msg).is_null())) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate request for vdev_id %d\0".as_ptr()) as *const u8), ((b"wma_self_peer_remove\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                wma_remove_req(wma_handle, vdev_id, (((3 as i32)) as u8));
                __qdf_mem_free(((sta_self_wmi_rsp) as *mut core::ffi::c_void));
                qdf_status = (((16 as i32)) as u32);
                break '__lbl_error;
            }
        }
        qdf_status = wma_remove_peer(wma_handle, (((&raw mut (*(del_vdev_req)).self_mac_addr)) as *mut u8), vdev_id, ((0 as i32)) != 0);
        if (((0 as u32)) != (qdf_status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wma_remove_peer is failed\0".as_ptr()) as *const u8), ((b"wma_self_peer_remove\0".as_ptr()) as *const u8));
            wma_remove_req(wma_handle, vdev_id, (((3 as i32)) as u8));
            if !(sta_self_wmi_rsp).is_null() {
                __qdf_mem_free(((sta_self_wmi_rsp) as *mut core::ffi::c_void));
            }
            break '__lbl_error;
        }
    } // label: error
    return qdf_status;
    0 as u32
}

// source line 589
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_p2p_self_peer_remove(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut del_self_peer_req: *mut del_vdev_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut del_vdev_params);
    let mut wma_handle: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_p2p_self_peer_remove\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    let mut status: u32 = 0 as u32;
    if (!(!(wma_handle).is_null())) {
        return (((4 as i32)) as u32);
    }
    del_self_peer_req = ((__qdf_mem_malloc((24u64), ((b"wma_p2p_self_peer_remove\0".as_ptr()) as *const u8), (((598 as i32)) as u32))) as *mut del_vdev_params);
    if (!(!(del_self_peer_req).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(del_self_peer_req)).vdev = vdev;
    (*(del_self_peer_req)).vdev_id = wlan_vdev_get_id(vdev);
    qdf_mem_copy((((((&raw mut (*(del_self_peer_req)).self_mac_addr)) as *mut u8)) as *mut core::ffi::c_void), ((wlan_vdev_mlme_get_macaddr(vdev)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    status = wma_self_peer_remove(wma_handle, del_self_peer_req);
    return status;
}

// source line 614
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_remove_objmgr_peer(mut wma: *mut t_wma_handle, mut obj_vdev: *mut wlan_objmgr_vdev, mut peer_addr: *mut u8) {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut obj_peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut obj_pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut pdev_id: u8 = (0 as u8);
    psoc = (*(wma)).psoc;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL\0".as_ptr()) as *const u8), ((b"wma_remove_objmgr_peer\0".as_ptr()) as *const u8));
        return;
    }
    obj_pdev = wlan_vdev_get_pdev(obj_vdev);
    pdev_id = wlan_objmgr_pdev_get_pdev_id(obj_pdev);
    obj_peer = wlan_objmgr_get_peer(psoc, pdev_id, ((peer_addr) as *const u8), (((8 as i32)) as u32));
    if !(obj_peer).is_null() {
        wlan_objmgr_peer_obj_delete(obj_peer);
        wlan_objmgr_peer_release_ref(obj_peer, (((8 as i32)) as u32));
    } else {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"Peer %pM not found\0".as_ptr()) as *const u8), peer_addr);
    }
}

// source line 644
unsafe extern "C" fn wma_check_for_deferred_peer_delete(mut wma_handle: *mut t_wma_handle, mut pdel_vdev_req_param: *mut del_vdev_params) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut vdev_id: u8 = (*(pdel_vdev_req_param)).vdev_id;
    let mut iface: *mut wma_txrx_node = (((((*(wma_handle)).interfaces).wrapping_offset((vdev_id) as isize))) as *mut wma_txrx_node);
    let mut vdev_stop_type: u32 = 0 as u32;
    if ((qdf_atomic_read((((&raw mut (*(iface)).bss_status)) as *mut atomic_t))) == ((1 as i32))) {
        status = mlme_get_vdev_stop_type((*(iface)).vdev, (((&raw mut (vdev_stop_type))) as *mut u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get wma req msg_type for vdev_id: %d\0".as_ptr()) as *const u8), ((b"wma_check_for_deferred_peer_delete\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            status = (((4 as i32)) as u32);
            return status;
        }
        if ((vdev_stop_type) != ((((4135 as i32)) as u32))) {
            status = (((4 as i32)) as u32);
            return status;
        }
        __qdf_trace_noop((((54 as i32)) as u32), ((b"BSS is not yet stopped. Deferring vdev(vdev id %x) deletion\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        (*(iface)).del_staself_req = ((pdel_vdev_req_param) as *mut core::ffi::c_void);
        (*(iface)).is_del_sta_deferred = ((1 as i32)) != 0;
    }
    return status;
}

// source line 677
unsafe extern "C" fn wma_vdev_self_peer_delete(mut wma_handle: *mut t_wma_handle, mut pdel_vdev_req_param: *mut del_vdev_params) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut vdev_id: u8 = (*(pdel_vdev_req_param)).vdev_id;
    let mut iface: *mut wma_txrx_node = (((((*(wma_handle)).interfaces).wrapping_offset((vdev_id) as isize))) as *mut wma_txrx_node);
    if mlme_vdev_uses_self_peer((*(iface)).r#type, (*(iface)).sub_type) {
        status = wma_self_peer_remove(wma_handle, pdel_vdev_req_param);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: can't remove selfpeer, send rsp session: %d\0".as_ptr()) as *const u8), ((b"wma_vdev_self_peer_delete\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            wma_handle_vdev_detach(wma_handle, pdel_vdev_req_param);
            mlme_vdev_self_peer_delete_resp(pdel_vdev_req_param);
            __cds_trigger_recovery((((31 as i32)) as u32), ((b"wma_vdev_self_peer_delete\0".as_ptr()) as *const u8), (((691 as i32)) as u32));
            return status;
        }
    } else {
        if (((((*(iface)).r#type) == ((((2 as i32)) as u32)))) || ((((*(iface)).r#type) == ((((5 as i32)) as u32))))) {
            wma_remove_objmgr_peer(wma_handle, (*(iface)).vdev, (((&raw mut (*(pdel_vdev_req_param)).self_mac_addr)) as *mut u8));
        }
    }
    return status;
}

// source line 703
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_vdev_detach(mut pdel_vdev_req_param: *mut del_vdev_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    let mut iface: *mut wma_txrx_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
    let mut wma_handle: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    '__lbl_send_fail_rsp: {
        status = (0 as u32);
        iface = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
        wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_vdev_detach\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
        if (!(!(wma_handle).is_null())) {
            return (((4 as i32)) as u32);
        }
        vdev_id = wlan_vdev_get_id((*(pdel_vdev_req_param)).vdev);
        iface = (((((*(wma_handle)).interfaces).wrapping_offset((vdev_id) as isize))) as *mut wma_txrx_node);
        if (!(!((*(iface)).vdev).is_null())) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d is NULL\0".as_ptr()) as *const u8), ((b"wma_vdev_detach\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            return (((4 as i32)) as u32);
        }
        status = wma_check_for_deferred_peer_delete(wma_handle, pdel_vdev_req_param);
        if (((0 as u32)) != (status)) {
            break '__lbl_send_fail_rsp;
        }
        if (*(iface)).is_del_sta_deferred {
            return status;
        }
        (*(iface)).is_del_sta_deferred = ((0 as i32)) != 0;
        (*(iface)).del_staself_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        status = wma_vdev_self_peer_delete(wma_handle, pdel_vdev_req_param);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send self peer delete:%d\0".as_ptr()) as *const u8), ((b"wma_vdev_detach\0".as_ptr()) as *const u8), status);
            status = (((4 as i32)) as u32);
            return status;
        }
        if (((*(iface)).r#type) != ((((4 as i32)) as u32))) {
            (*(iface)).vdev_active = ((0 as i32)) != 0;
        }
        if (((!(mlme_vdev_uses_self_peer((*(iface)).r#type, (*(iface)).sub_type)))) || ((!(wmi_service_enabled((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((110 as i32)) as u32)))))) {
            status = wma_handle_vdev_detach(wma_handle, pdel_vdev_req_param);
            (*(pdel_vdev_req_param)).status = status;
            mlme_vdev_self_peer_delete_resp(pdel_vdev_req_param);
        }
        return status;
    } // label: send_fail_rsp
    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: rcvd del_self_sta without del_bss; vdev_id:%d\0".as_ptr()) as *const u8), ((b"wma_vdev_detach\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    __cds_trigger_recovery((((32 as i32)) as u32), ((b"wma_vdev_detach\0".as_ptr()) as *const u8), (((754 as i32)) as u32));
    status = (((16 as i32)) as u32);
    return status;
    0 as u32
}

// source line 767
unsafe extern "C" fn wma_send_start_resp(mut wma: *mut t_wma_handle, mut add_bss_rsp: *mut add_bss_rsp, mut rsp: *mut vdev_start_response) {
    let mut iface: *mut wma_txrx_node = (((((*(wma)).interfaces).wrapping_offset(((*(rsp)).vdev_id) as isize))) as *mut wma_txrx_node);
    let mut status: u32 = 0 as u32;
    if (((((0 as u32)) == ((*(rsp)).status))) && ((((0 as u32)) == ((*(add_bss_rsp)).status)))) {
        status = wlan_vdev_mlme_sm_deliver_evt((*(iface)).vdev, (((3 as i32)) as u32), (((16u64)) as u16), ((add_bss_rsp) as *mut core::ffi::c_void));
        if (((0 as u32)) == (status)) {
            return;
        }
        (*(add_bss_rsp)).status = status;
    }
    if (((((0 as u32)) != ((*(add_bss_rsp)).status))) && ((((0 as u32)) == ((*(rsp)).status)))) {
        wlan_vdev_mlme_sm_deliver_evt((*(iface)).vdev, (((12 as i32)) as u32), (((16u64)) as u16), ((add_bss_rsp) as *mut core::ffi::c_void));
        return;
    }
    wma_remove_bss_peer_on_failure(wma, (*(rsp)).vdev_id);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Sending add bss rsp to umac(vdev %d status %d)\0".as_ptr()) as *const u8), (((*(rsp)).vdev_id) as i32), (*(add_bss_rsp)).status);
    lim_handle_add_bss_rsp((*(wma)).mac_context, add_bss_rsp);
}

// source line 812
unsafe extern "C" fn wma_vdev_start_rsp(mut wma: *mut t_wma_handle, mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut vdev_start_response) {
    let mut bcn: *mut beacon_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut beacon_info);
    let mut opmode: u32 = 0 as u32;
    let mut add_bss_rsp: *mut add_bss_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut add_bss_rsp);
    '__lbl_send_fail_resp: {
        opmode = wlan_vdev_mlme_get_opmode(vdev);
        add_bss_rsp = ((__qdf_mem_malloc((16u64), ((b"wma_vdev_start_rsp\0".as_ptr()) as *const u8), (((821 as i32)) as u32))) as *mut add_bss_rsp);
        if (!(!(add_bss_rsp).is_null())) {
            return;
        }
        (*(add_bss_rsp)).vdev_id = (*(rsp)).vdev_id;
        (*(add_bss_rsp)).status = (*(rsp)).status;
        (*(add_bss_rsp)).chain_mask = (*(rsp)).chain_mask;
        (*(add_bss_rsp)).smps_mode = ((host_map_smps_mode((*(rsp)).smps_mode)) as u8);
        if ((*(rsp)).status) != 0 {
            break '__lbl_send_fail_resp;
        }
        if ((((opmode) == ((((3 as i32)) as u32)))) || (((opmode) == ((((1 as i32)) as u32))))) {
            ((*((*(wma)).interfaces).wrapping_offset(((*(rsp)).vdev_id) as isize))).beacon = ((__qdf_mem_malloc((120u64), ((b"wma_vdev_start_rsp\0".as_ptr()) as *const u8), (((835 as i32)) as u32))) as *mut beacon_info);
            bcn = ((*((*(wma)).interfaces).wrapping_offset(((*(rsp)).vdev_id) as isize))).beacon;
            if (!(!(bcn).is_null())) {
                (*(add_bss_rsp)).status = (((2 as i32)) as u32);
                break '__lbl_send_fail_resp;
            }
            (*(bcn)).buf = qdf_nbuf_alloc_fl((core::ptr::null_mut::<core::ffi::c_void>() as *mut __qdf_device), (((512 as i32)) as u64), (0 as i32), (((4u64)) as i32), (0 as i32), ((b"wma_vdev_start_rsp\0".as_ptr()) as *const u8), (((843 as i32)) as u32));
            if (!(!((*(bcn)).buf).is_null())) {
                __qdf_mem_free(((bcn) as *mut core::ffi::c_void));
                (*(add_bss_rsp)).status = (((16 as i32)) as u32);
                break '__lbl_send_fail_resp;
            }
            (*(bcn)).seq_no = (((256 as i32)) as u16);
            qdf_spinlock_create((((&raw mut (*(bcn)).lock)) as *mut qdf_spinlock), ((b"wma_vdev_start_rsp\0".as_ptr()) as *const u8), (850 as i32));
            qdf_atomic_set((((&raw mut ((*((*(wma)).interfaces).wrapping_offset(((*(rsp)).vdev_id) as isize))).bss_status)) as *mut atomic_t), (1 as i32));
            __qdf_trace_noop((((54 as i32)) as u32), ((b"AP mode (type %d subtype %d) BSS is started\0".as_ptr()) as *const u8), ((*((*(wma)).interfaces).wrapping_offset(((*(rsp)).vdev_id) as isize))).r#type, ((*((*(wma)).interfaces).wrapping_offset(((*(rsp)).vdev_id) as isize))).sub_type);
        }
    } // label: send_fail_resp
    wma_send_start_resp(wma, add_bss_rsp, rsp);
}

// source line 923
unsafe extern "C" fn wma_handle_hidden_ssid_restart(mut wma: *mut t_wma_handle, mut iface: *mut wma_txrx_node) {
    wlan_vdev_mlme_sm_deliver_evt((*(iface)).vdev, (((4 as i32)) as u32), (0 as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 932
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_send_peer_phy_mode(mut bssId: *mut u8, mut vdev_id: u8, mut phy_mode: u32) {
    let mut fw_phymode: u32 = 0 as u32;
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_send_peer_phy_mode\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma).is_null())) {
        return;
    }
    fw_phymode = wmi_host_to_fw_phymode(phy_mode);
    wma_set_peer_param(((wma) as *mut core::ffi::c_void), bssId, (((13 as i32)) as u32), fw_phymode, ((vdev_id) as u32));
}

// source line 959
unsafe extern "C" fn wma_get_peer_phymode(mut nw_type: u32, mut old_peer_phymode: u32, mut vdev_chan: *mut wlan_channel, mut is_eht: *mut bool, mut puncture_bitmap: *mut u16) -> u32 {
    let mut new_phymode: u32 = 0 as u32;
    new_phymode = wma_peer_phymode(nw_type, (((1 as i32)) as u8), (({ let mut mode: u32 = old_peer_phymode;
((((((((((((((mode) == ((((5 as i32)) as u32)))) || (((mode) == ((((6 as i32)) as u32)))))) || (((mode) == ((((7 as i32)) as u32)))))) || (((mode) == ((((8 as i32)) as u32)))))) || (((mode) == ((((9 as i32)) as u32)))))) || (((mode) == ((((10 as i32)) as u32)))))) as i32) }) as u8), (((*(vdev_chan)).ch_width) as u8), (({ let mut mode: u32 = old_peer_phymode;
((((((((((((((((((((((mode) == ((((11 as i32)) as u32)))) || (((mode) == ((((12 as i32)) as u32)))))) || (((mode) == ((((13 as i32)) as u32)))))) || (((mode) == ((((14 as i32)) as u32)))))) || (((mode) == ((((15 as i32)) as u32)))))) || (((mode) == ((((16 as i32)) as u32)))))) || (((mode) == ((((17 as i32)) as u32)))))) || (((mode) == ((((18 as i32)) as u32)))))) || (((mode) == ((((19 as i32)) as u32)))))) || (((mode) == ((((20 as i32)) as u32)))))) as i32) }) as u8), ({ let mut mode: u32 = old_peer_phymode;
((((((((((((((((((((((mode) == ((((21 as i32)) as u32)))) || (((mode) == ((((22 as i32)) as u32)))))) || (((mode) == ((((23 as i32)) as u32)))))) || (((mode) == ((((26 as i32)) as u32)))))) || (((mode) == ((((24 as i32)) as u32)))))) || (((mode) == ((((25 as i32)) as u32)))))) || (((mode) == ((((27 as i32)) as u32)))))) || (((mode) == ((((28 as i32)) as u32)))))) || (((mode) == ((((29 as i32)) as u32)))))) || (((mode) == ((((30 as i32)) as u32)))))) as i32) }) != 0, ({ let mut mode: u32 = old_peer_phymode;
((((((((((((((((((((((mode) == ((((31 as i32)) as u32)))) || (((mode) == ((((32 as i32)) as u32)))))) || (((mode) == ((((33 as i32)) as u32)))))) || (((mode) == ((((36 as i32)) as u32)))))) || (((mode) == ((((34 as i32)) as u32)))))) || (((mode) == ((((35 as i32)) as u32)))))) || (((mode) == ((((37 as i32)) as u32)))))) || (((mode) == ((((38 as i32)) as u32)))))) || (((mode) == ((((39 as i32)) as u32)))))) || (((mode) == ((((40 as i32)) as u32)))))) as i32) }) != 0);
    (*(is_eht)) = ({ let mut mode: u32 = new_phymode;
((((((((((((((((((((((mode) == ((((31 as i32)) as u32)))) || (((mode) == ((((32 as i32)) as u32)))))) || (((mode) == ((((33 as i32)) as u32)))))) || (((mode) == ((((36 as i32)) as u32)))))) || (((mode) == ((((34 as i32)) as u32)))))) || (((mode) == ((((35 as i32)) as u32)))))) || (((mode) == ((((37 as i32)) as u32)))))) || (((mode) == ((((38 as i32)) as u32)))))) || (((mode) == ((((39 as i32)) as u32)))))) || (((mode) == ((((40 as i32)) as u32)))))) as i32) }) != 0;
    if (*(is_eht)) {
        (*(puncture_bitmap)) = (*(vdev_chan)).puncture_bitmap;
    }
    return new_phymode;
}

// source line 996
unsafe extern "C" fn wma_peer_send_phymode(mut vdev: *mut wlan_objmgr_vdev, mut object: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    let mut peer: *mut wlan_objmgr_peer = ((object) as *mut wlan_objmgr_peer);
    let mut old_peer_phymode: u32 = 0 as u32;
    let mut vdev_chan: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut new_phymode: u32 = 0 as u32;
    let mut nw_type: u32 = 0 as u32;
    let mut fw_phymode: u32 = 0 as u32;
    let mut max_ch_width_supported: u32 = 0 as u32;
    let mut wma: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut peer_mac_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut vdev_id: u8 = 0 as u8;
    let mut is_eht: bool = ((0 as i32)) != 0;
    let mut puncture_bitmap: u16 = (0 as u16);
    let mut new_puncture_bitmap: u16 = (0 as u16);
    let mut bw_puncture: u32 = (0 as u32);
    let mut new_bw: u32 = 0 as u32;
    if ((wlan_peer_get_peer_type(peer)) == ((((1 as i32)) as u32))) {
        return;
    }
    wma = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_peer_send_phymode\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma).is_null())) {
        return;
    }
    old_peer_phymode = wlan_peer_get_phymode(peer);
    vdev_chan = wlan_vdev_mlme_get_des_chan(vdev);
    peer_mac_addr = wlan_peer_get_macaddr(peer);
    if wlan_reg_is_24ghz_ch_freq((((*(vdev_chan)).ch_freq) as u32)) {
        if (((((*(vdev_chan)).ch_phymode) == ((((2 as i32)) as u32)))) || (((old_peer_phymode) == ((((2 as i32)) as u32))))) {
            nw_type = (((1 as i32)) as u32);
        } else {
            nw_type = (((2 as i32)) as u32);
        }
    } else {
        nw_type = (0 as u32);
    }
    new_phymode = wma_get_peer_phymode(nw_type, old_peer_phymode, vdev_chan, (((&raw mut (is_eht))) as *mut bool), (((&raw mut (puncture_bitmap))) as *mut u16));
    if (((!(is_eht))) && (((new_phymode) == (old_peer_phymode)))) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Ignore update as old %d and new %d phymode are same for mac %pM\0".as_ptr()) as *const u8), old_peer_phymode, new_phymode, peer_mac_addr);
        return;
    }
    wlan_peer_set_phymode(peer, new_phymode);
    fw_phymode = wmi_host_to_fw_phymode(new_phymode);
    vdev_id = wlan_vdev_get_id(vdev);
    max_ch_width_supported = wmi_get_ch_width_from_phy_mode((((*(wma)).wmi_handle) as *mut wmi_unified), fw_phymode);
    new_bw = target_if_wmi_chan_width_to_phy_ch_width(max_ch_width_supported);
    if is_eht {
        wlan_reg_extract_puncture_by_bw((*(vdev_chan)).ch_width, puncture_bitmap, (((*(vdev_chan)).ch_freq) as u32), (((*(vdev_chan)).ch_freq_seg2) as u32), new_bw, (((&raw mut (new_puncture_bitmap))) as *mut u16));
        {
            { let __old = bw_puncture; let __nv = (__old & ((((!((255 as i32)))) as u32))); bw_puncture = __nv; __nv };
            { let __old = bw_puncture; let __nv = (__old | (((new_bw) & ((((255 as i32)) as u32))))); bw_puncture = __nv; __nv };
        }
        {
            { let __old = bw_puncture; let __nv = (__old & ((((!((16776960 as i32)))) as u32))); bw_puncture = __nv; __nv };
            { let __old = bw_puncture; let __nv = (__old | (((((((((new_puncture_bitmap) as i32)) & ((65535 as i32)))) << (((8 as i32)) as u32))) as u32))); bw_puncture = __nv; __nv };
        }
        wlan_util_vdev_peer_set_param_send(vdev, peer_mac_addr, (0 as u32), bw_puncture);
    } else {
        wma_set_peer_param(((wma) as *mut core::ffi::c_void), peer_mac_addr, (((4 as i32)) as u32), max_ch_width_supported, ((vdev_id) as u32));
    }
    wma_set_peer_param(((wma) as *mut core::ffi::c_void), peer_mac_addr, (((13 as i32)) as u32), fw_phymode, ((vdev_id) as u32));
    __qdf_trace_noop((((54 as i32)) as u32), ((b"FW phymode %d old phymode %d new phymode %d bw %d punct: 0x%x macaddr %pM\0".as_ptr()) as *const u8), fw_phymode, old_peer_phymode, new_phymode, max_ch_width_supported, ((new_puncture_bitmap) as i32), peer_mac_addr);
}

// source line 1084
unsafe extern "C" fn wma_update_rate_flags_after_vdev_restart(mut wma: *mut t_wma_handle, mut iface: *mut wma_txrx_node) {
    let mut vdev_mlme: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    let mut rate_flags: u32 = (0 as u32);
    let mut bss_phymode: u32 = 0 as u32;
    let mut des_chan: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    if (((*(iface)).r#type) != ((((2 as i32)) as u32))) {
        return;
    }
    vdev_mlme = wlan_vdev_mlme_get_cmpt_obj((*(iface)).vdev);
    if (!(!(vdev_mlme).is_null())) {
        return;
    }
    des_chan = wlan_vdev_mlme_get_des_chan((*(iface)).vdev);
    bss_phymode = (*(des_chan)).ch_phymode;
    if wma_is_eht_phymode_supported(bss_phymode) {
        rate_flags = wma_get_eht_rate_flags((*(des_chan)).ch_width);
    } else {
        if ({ let mut mode: u32 = bss_phymode;
((((((((((((((((((((((mode) == ((((21 as i32)) as u32)))) || (((mode) == ((((22 as i32)) as u32)))))) || (((mode) == ((((23 as i32)) as u32)))))) || (((mode) == ((((26 as i32)) as u32)))))) || (((mode) == ((((24 as i32)) as u32)))))) || (((mode) == ((((25 as i32)) as u32)))))) || (((mode) == ((((27 as i32)) as u32)))))) || (((mode) == ((((28 as i32)) as u32)))))) || (((mode) == ((((29 as i32)) as u32)))))) || (((mode) == ((((30 as i32)) as u32)))))) as i32) }) != 0 {
            rate_flags = wma_get_he_rate_flags((*(des_chan)).ch_width);
        } else {
            if ({ let mut mode: u32 = bss_phymode;
((((((((((((((((((((((mode) == ((((11 as i32)) as u32)))) || (((mode) == ((((12 as i32)) as u32)))))) || (((mode) == ((((13 as i32)) as u32)))))) || (((mode) == ((((14 as i32)) as u32)))))) || (((mode) == ((((15 as i32)) as u32)))))) || (((mode) == ((((16 as i32)) as u32)))))) || (((mode) == ((((17 as i32)) as u32)))))) || (((mode) == ((((18 as i32)) as u32)))))) || (((mode) == ((((19 as i32)) as u32)))))) || (((mode) == ((((20 as i32)) as u32)))))) as i32) }) != 0 {
                rate_flags = wma_get_vht_rate_flags((*(des_chan)).ch_width);
            } else {
                if ({ let mut mode: u32 = bss_phymode;
((((((((((((((mode) == ((((5 as i32)) as u32)))) || (((mode) == ((((6 as i32)) as u32)))))) || (((mode) == ((((7 as i32)) as u32)))))) || (((mode) == ((((8 as i32)) as u32)))))) || (((mode) == ((((9 as i32)) as u32)))))) || (((mode) == ((((10 as i32)) as u32)))))) as i32) }) != 0 {
                    rate_flags = wma_get_ht_rate_flags((*(des_chan)).ch_width);
                } else {
                    rate_flags = (((1 as i32)) as u32);
                }
            }
        }
    }
    (((*(vdev_mlme)).mgmt).rate_info).rate_flags = rate_flags;
    __qdf_trace_noop((((54 as i32)) as u32), ((b"bss phymode %d rate_flags %x, ch_width %d\0".as_ptr()) as *const u8), bss_phymode, rate_flags, (*(des_chan)).ch_width);
    ucfg_mc_cp_stats_set_rate_flags((*(iface)).vdev, rate_flags);
}

// source line 1122
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_handle_channel_switch_resp(mut wma: *mut t_wma_handle, mut rsp: *mut vdev_start_response) -> u32 {
    let mut event: u32 = 0 as u32;
    let mut iface: *mut wma_txrx_node = (((((*(wma)).interfaces).wrapping_offset(((*(rsp)).vdev_id) as isize))) as *mut wma_txrx_node);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Send channel switch resp vdev %d status %d\0".as_ptr()) as *const u8), (((*(rsp)).vdev_id) as i32), (*(rsp)).status);
    if (((((0 as u32)) != ((*(rsp)).status))) && ((((((((((*(iface)).r#type) == ((((4 as i32)) as u32)))) || ((((*(iface)).r#type) == ((((9 as i32)) as u32)))))) || ((((wma_is_vdev_in_ap_mode(wma, (*(rsp)).vdev_id)) as i32)) != 0))) || ((((mlme_is_chan_switch_in_progress((*(iface)).vdev)) as i32)) != 0)))) {
        mlme_set_chan_switch_in_progress((*(iface)).vdev, ((0 as i32)) != 0);
        lim_process_switch_channel_rsp((*(wma)).mac_context, rsp);
        return (0 as u32);
    }
    if (((((0 as u32)) == ((*(rsp)).status))) && ((((*(rsp)).resp_type) == ((((1 as i32)) as u32))))) {
        wlan_objmgr_iterate_peerobj_list((*(iface)).vdev, Some(wma_peer_send_phymode), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((8 as i32)) as u32));
        wma_update_rate_flags_after_vdev_restart(wma, iface);
    }
    if (((((wma_is_vdev_in_ap_mode(wma, (*(rsp)).vdev_id)) as i32)) != 0) || ((((mlme_is_chan_switch_in_progress((*(iface)).vdev)) as i32)) != 0)) {
        event = (((4 as i32)) as u32);
    } else {
        event = (((3 as i32)) as u32);
    }
    wlan_vdev_mlme_sm_deliver_evt((*(iface)).vdev, event, (((8u64)) as u16), ((rsp) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 1172
unsafe extern "C" fn wma_dcs_clear_vdev_starting(mut mac_ctx: *mut mac_context, mut vdev_id: u32) {
    (*((((&raw mut (((*(mac_ctx)).sap).dcs_info).is_vdev_starting)) as *mut bool)).wrapping_offset((vdev_id) as isize)) = ((0 as i32)) != 0;
}

// source line 1187
unsafe extern "C" fn wma_send_dcs_cmd(mut psoc: *mut wlan_objmgr_psoc, mut mac_id: u32, mut vdev_id: u8) {
    if target_if_vdev_level_dcs_is_supported(psoc) {
        ucfg_wlan_dcs_cmd_for_vdev(psoc, mac_id, vdev_id);
    } else {
        ucfg_wlan_dcs_cmd(psoc, mac_id, ((1 as i32)) != 0);
    }
}

// source line 1215
unsafe extern "C" fn wma_dcs_wlan_interference_mitigation_enable(mut mac_ctx: *mut mac_context, mut mac_id: u32, mut rsp: *mut vdev_start_response) {
    let mut vdev_index: i32 = 0 as i32;
    let mut list: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut count: u32 = 0 as u32;
    let mut wlan_interference_mitigation_enable: bool = (*((((&raw mut (((*(mac_ctx)).sap).dcs_info).wlan_interference_mitigation_enable)) as *mut bool)).wrapping_offset(((*(rsp)).vdev_id) as isize));
    count = policy_mgr_get_sap_go_count_on_mac((*(mac_ctx)).psoc, (((&raw mut (list))) as *mut u32), ((mac_id) as u8));
    {
        vdev_index = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = vdev_index; let __nv = (__old).wrapping_add(1); vdev_index = __nv; __old }; }
            if !(((((vdev_index) as u32)) < (count))) { break '__kf_loop_1; }
            if (*((((&raw mut (((*(mac_ctx)).sap).dcs_info).is_vdev_starting)) as *mut bool)).wrapping_offset(((*((((&raw mut (list))) as *mut u32)).wrapping_offset((vdev_index) as isize))) as isize)) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d: does not finish restart\0".as_ptr()) as *const u8), ((b"wma_dcs_wlan_interference_mitigation_enable\0".as_ptr()) as *const u8), (*((((&raw mut (list))) as *mut u32)).wrapping_offset((vdev_index) as isize)));
                return;
            }
            wlan_interference_mitigation_enable = (((((wlan_interference_mitigation_enable) as i32)) != 0) || (((((*((((&raw mut (((*(mac_ctx)).sap).dcs_info).wlan_interference_mitigation_enable)) as *mut bool)).wrapping_offset(((*((((&raw mut (list))) as *mut u32)).wrapping_offset((vdev_index) as isize))) as isize))) as i32)) != 0));
        }
    }
    if wlan_interference_mitigation_enable {
        ucfg_config_dcs_event_data((*(mac_ctx)).psoc, mac_id, ((1 as i32)) != 0);
    }
    if (((*(rsp)).resp_type) == ((0 as u32))) {
        ucfg_config_dcs_enable((*(mac_ctx)).psoc, mac_id, (((2 as i32)) as u8));
        wma_send_dcs_cmd((*(mac_ctx)).psoc, mac_id, (*(rsp)).vdev_id);
    }
}

// source line 1274
unsafe extern "C" fn wma_get_ratemask_type(mut r#type: u32, mut fwtype: *mut u8) -> u32 {
    match ((r#type) as i128) {
        1 => '__kf_sw_1: {
            (*(fwtype)) = (0 as u8);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            (*(fwtype)) = (((1 as i32)) as u8);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            (*(fwtype)) = (((2 as i32)) as u8);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            (*(fwtype)) = (((3 as i32)) as u8);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
    }
    return (0 as u32);
}

// source line 1309
unsafe extern "C" fn wma_set_and_update_mac_id(mut wma: *mut t_wma_handle, mut mac_ctx: *mut mac_context, mut vdev_mlme: *mut vdev_mlme_obj, mut rsp: *mut vdev_start_response, mut dp_soc: *mut core::ffi::c_void, mut mac_id: u32) {
    if ((mac_id) >= ((((2 as i32)) as u32))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid mac_id %d\0".as_ptr()) as *const u8), ((b"wma_set_and_update_mac_id\0".as_ptr()) as *const u8), mac_id);
        {
            {
            }
        }
        return;
    }
    wlan_mlme_set_vdev_mac_id((*(wma)).pdev, (*(rsp)).vdev_id, mac_id);
    if (((((wlan_vdev_mlme_is_mlo_ap((*(vdev_mlme)).vdev)) as i32)) != 0) || (((((*((*(wma)).interfaces).wrapping_offset(((*(rsp)).vdev_id) as isize))).r#type) == ((((4 as i32)) as u32))))) {
        cdp_update_mac_id(dp_soc, (*(rsp)).vdev_id, ((mac_id) as u8));
    }
    if wma_is_vdev_in_ap_mode(wma, (*(rsp)).vdev_id) {
        wma_dcs_clear_vdev_starting(mac_ctx, (((*(rsp)).vdev_id) as u32));
        wma_dcs_wlan_interference_mitigation_enable(mac_ctx, mac_id, rsp);
    }
}

// source line 1335
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_vdev_start_resp_handler(mut vdev_mlme: *mut vdev_mlme_obj, mut rsp: *mut vdev_start_response) -> u32 {
    let mut wma: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut iface: *mut wma_txrx_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
    let mut wlan_res_cfg: *mut target_resource_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_resource_config);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut mac_ctx: *mut mac_context = ((__cds_get_context((((53 as i32)) as u32), ((b"wma_vdev_start_resp_handler\0".as_ptr()) as *const u8))) as *mut mac_context);
    let mut status: u32 = 0 as u32;
    let mut assoc_type: u32 = (0 as u32);
    let mut mlme_obj: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    let mut mlme_psoc_obj: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut ratemask_cfg: *const wlan_mlme_ratemask = (core::ptr::null_mut::<core::ffi::c_void>() as *const wlan_mlme_ratemask);
    let mut rparams: config_ratemask_params = { let mut __init: config_ratemask_params = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    let mut dp_soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"wma_vdev_start_resp_handler\0".as_ptr()) as *const u8));
    let mut mac_id: u32 = (((2 as i32)) as u32);
    wma = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_vdev_start_resp_handler\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma).is_null())) {
        return (((16 as i32)) as u32);
    }
    psoc = (*(wma)).psoc;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"wma_vdev_start_resp_handler\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    mlme_psoc_obj = mlme_get_psoc_ext_obj_fl(psoc, ((b"wma_vdev_start_resp_handler\0".as_ptr()) as *const u8), (((1362 as i32)) as u32));
    if (!(!(mlme_psoc_obj).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get mlme_psoc\0".as_ptr()) as *const u8), ((b"wma_vdev_start_resp_handler\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    ratemask_cfg = (((((&raw mut ((*(mlme_psoc_obj)).cfg).ratemask_cfg)) as *mut wlan_mlme_ratemask)) as *const wlan_mlme_ratemask);
    if (!(!(mac_ctx).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get mac_ctx\0".as_ptr()) as *const u8), ((b"wma_vdev_start_resp_handler\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    wlan_res_cfg = lmac_get_tgt_res_cfg(psoc);
    if (!(!(wlan_res_cfg).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Wlan resource config is NULL\0".as_ptr()) as *const u8), ((b"wma_vdev_start_resp_handler\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (((((*(rsp)).vdev_id) as i32)) >= ((((*(wma)).max_bssid) as i32))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev id received from firmware\0".as_ptr()) as *const u8), ((b"wma_vdev_start_resp_handler\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    iface = (((((*(wma)).interfaces).wrapping_offset(((*(rsp)).vdev_id) as isize))) as *mut wma_txrx_node);
    if (!(!((*(iface)).vdev).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev\0".as_ptr()) as *const u8), ((b"wma_vdev_start_resp_handler\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (((*(rsp)).status) == ((0 as u32))) {
        ((*((*(wma)).interfaces).wrapping_offset(((*(rsp)).vdev_id) as isize))).tx_streams = (*(rsp)).cfgd_tx_streams;
        if ((*(wlan_res_cfg)).use_pdev_id) != 0 {
            if (((*(rsp)).mac_id) == ((0 as u32))) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: soc level id received for mac id\0".as_ptr()) as *const u8), ((b"wma_vdev_start_resp_handler\0".as_ptr()) as *const u8));
                return ((((4 as i32)).wrapping_neg()) as u32);
            }
            mac_id = (((*(rsp)).mac_id).wrapping_sub((((1 as i32)) as u32)));
        } else {
            mac_id = (*(rsp)).mac_id;
        }
        __qdf_trace_noop((((54 as i32)) as u32), ((b"vdev:%d tx ss=%d rx ss=%d chain mask=%d mac=%d\0".as_ptr()) as *const u8), (((*(rsp)).vdev_id) as i32), (*(rsp)).cfgd_tx_streams, (*(rsp)).cfgd_rx_streams, (*(rsp)).chain_mask, mac_id);
        qdf_mem_copy(((((*((*(iface)).vdev)).vdev_mlme).bss_chan) as *mut core::ffi::c_void), ((((*((*(iface)).vdev)).vdev_mlme).des_chan) as *const core::ffi::c_void), (((40u64)) as u32));
        wma_set_and_update_mac_id(wma, mac_ctx, vdev_mlme, rsp, dp_soc, mac_id);
    }
    if (((((wma_get_hidden_ssid_restart_in_progress(iface)) as i32)) != 0) && ((((wma_is_vdev_in_ap_mode(wma, (*(rsp)).vdev_id)) as i32)) != 0)) {
        wma_handle_hidden_ssid_restart(wma, iface);
        return (0 as u32);
    }
    mlme_obj = wlan_vdev_mlme_get_cmpt_obj((*(iface)).vdev);
    if (!(!(mlme_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    (((*(mlme_obj)).mgmt).generic).tx_pwrlimit = (*(rsp)).max_allowed_tx_power;
    (((*(mlme_obj)).mgmt).generic).minpower = (((*(rsp)).min_allowed_tx_power) as u8);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Max allowed tx power: %d, Min allowed tx power: %d\0".as_ptr()) as *const u8), (*(rsp)).max_allowed_tx_power, (*(rsp)).min_allowed_tx_power);
    if (((*(iface)).r#type) == ((((2 as i32)) as u32))) {
        assoc_type = mlme_get_assoc_type((*(vdev_mlme)).vdev);
    }
    if (((((((((mlme_is_chan_switch_in_progress((*(iface)).vdev)) as i32)) != 0) || ((((*(iface)).r#type) == ((((4 as i32)) as u32)))))) || ((((*(iface)).r#type) == ((((9 as i32)) as u32)))))) || ((((((*(iface)).r#type) == ((((2 as i32)) as u32)))) && (((((assoc_type) == ((0 as u32)))) || (((assoc_type) == ((((1 as i32)) as u32))))))))) {
        status = wma_handle_channel_switch_resp(wma, rsp);
        if (((0 as u32)) != (status)) {
            return (((16 as i32)) as u32);
        }
    } else {
        if (((*(iface)).r#type) == ((((6 as i32)) as u32))) {
            (((*(mlme_obj)).proto).sta).assoc_id = (*(iface)).aid;
            if ((vdev_mgr_up_send(mlme_obj)) != ((0 as u32))) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to send vdev up\0".as_ptr()) as *const u8), ((b"wma_vdev_start_resp_handler\0".as_ptr()) as *const u8));
                return (((16 as i32)) as u32);
            }
            ucfg_ocb_config_channel((*(wma)).pdev);
        } else {
            let mut bss_peer: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
            status = wlan_vdev_get_bss_peer_mac((*(iface)).vdev, (((&raw mut (bss_peer))) as *mut qdf_mac_addr));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get bssid\0".as_ptr()) as *const u8), ((b"wma_vdev_start_resp_handler\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
            qdf_mem_copy((((((&raw mut (((*(mlme_obj)).mgmt).generic).bssid)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (bss_peer).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            wma_vdev_start_rsp(wma, (*(vdev_mlme)).vdev, rsp);
        }
    }
    if (((((*(iface)).r#type) == ((((1 as i32)) as u32)))) && ((((wma_is_vdev_up((*(rsp)).vdev_id)) as i32)) != 0)) {
        wma_set_sap_keepalive(wma, (*(rsp)).vdev_id);
    }
    if (((((*(ratemask_cfg)).r#type) > ((0 as u32)))) && ((((*(ratemask_cfg)).r#type) < ((((5 as i32)) as u32))))) {
        let mut wmi_handle: *mut wmi_unified = (((*(wma)).wmi_handle) as *mut wmi_unified);
        if (__wmi_validate_handle(wmi_handle, ((b"wma_vdev_start_resp_handler\0".as_ptr()) as *const u8))) != 0 {
            return (((4 as i32)) as u32);
        }
        (rparams).vdev_id = (*(rsp)).vdev_id;
        status = wma_get_ratemask_type((*(ratemask_cfg)).r#type, (((&raw mut (rparams).r#type)) as *mut u8));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s: unable to map ratemask\0".as_ptr()) as *const u8), ((b"wma_vdev_start_resp_handler\0".as_ptr()) as *const u8), ((b"wma_vdev_start_resp_handler\0".as_ptr()) as *const u8));
            return (0 as u32);
        }
        (rparams).lower32 = (*(ratemask_cfg)).lower32;
        (rparams).higher32 = (*(ratemask_cfg)).higher32;
        (rparams).lower32_2 = (*(ratemask_cfg)).lower32_2;
        (rparams).higher32_2 = (*(ratemask_cfg)).higher32_2;
        status = wmi_unified_vdev_config_ratemask_cmd_send(wmi_handle, (((&raw mut (rparams))) as *mut config_ratemask_params));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s: failed to send ratemask\0".as_ptr()) as *const u8), ((b"wma_vdev_start_resp_handler\0".as_ptr()) as *const u8), ((b"wma_vdev_start_resp_handler\0".as_ptr()) as *const u8));
        }
    }
    return (0 as u32);
}

// source line 1508
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_is_vdev_valid(mut vdev_id: u32) -> bool {
    let mut wma_handle: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_is_vdev_valid\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma_handle).is_null())) {
        return ((0 as i32)) != 0;
    }
    if ((vdev_id) >= ((((*(wma_handle)).max_bssid) as u32))) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"vdev_id: %d is invalid, max_bssid: %d\0".as_ptr()) as *const u8), vdev_id, (((*(wma_handle)).max_bssid) as i32));
        return ((0 as i32)) != 0;
    }
    return ((*((*(wma_handle)).interfaces).wrapping_offset((vdev_id) as isize))).vdev_active;
}

// source line 1535
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_vdev_set_param(mut wmi_handle: *mut wmi_unified, mut if_id: u32, mut param_id: u32, mut param_value: u32) -> u32 {
    let mut param: vdev_set_params = { let mut __init: vdev_set_params = core::mem::zeroed();
__init.vdev_id = (0 as u32);
__init };
    if (!(wma_is_vdev_valid(if_id))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev_id: %d is not active reject the req: param id %d val %d\0".as_ptr()) as *const u8), ((b"wma_vdev_set_param\0".as_ptr()) as *const u8), if_id, param_id, param_value);
        return (((4 as i32)) as u32);
    }
    (param).vdev_id = if_id;
    (param).param_id = param_id;
    (param).param_value = param_value;
    return wmi_unified_vdev_set_param_send(wmi_handle, (((&raw mut (param))) as *mut vdev_set_params));
}

// source line 1563
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_peer_param(mut wma_ctx: *mut core::ffi::c_void, mut peer_addr: *mut u8, mut param_id: u32, mut param_value: u32, mut vdev_id: u32) -> u32 {
    let mut wma_handle: *mut t_wma_handle = ((wma_ctx) as *mut t_wma_handle);
    let mut param: peer_set_params = { let mut __init: peer_set_params = core::mem::zeroed();
__init.param_id = (0 as u32);
__init };
    let mut status: u32 = 0 as u32;
    (param).vdev_id = vdev_id;
    (param).param_value = param_value;
    (param).param_id = param_id;
    status = wmi_set_peer_param_send((((*(wma_handle)).wmi_handle) as *mut wmi_unified), peer_addr, (((&raw mut (param))) as *mut peer_set_params));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev_id: %d peer set failed, id %d, val %d\0".as_ptr()) as *const u8), ((b"wma_set_peer_param\0".as_ptr()) as *const u8), vdev_id, param_id, param_value);
    }
    return status;
}

// source line 1824
#[inline(always)]
unsafe extern "C" fn wma_add_passthru_sta(mut wma: *mut t_wma_handle, mut add_sta: *mut tAddStaParams) {
}

// source line 1836
#[inline(always)]
unsafe extern "C" fn wma_passthru_handle_peer_create_conf(mut wma: *mut t_wma_handle, mut add_sta: *mut tAddStaParams) {
}

// source line 1849
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_peer_unmap_conf_send(mut wma: *mut t_wma_handle, mut msg: *mut send_peer_unmap_conf_params) -> u32 {
    let mut qdf_status: u32 = 0 as u32;
    if (!(!(msg).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null input params\0".as_ptr()) as *const u8), ((b"wma_peer_unmap_conf_send\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    qdf_status = wmi_unified_peer_unmap_conf_send((((*(wma)).wmi_handle) as *mut wmi_unified), (*(msg)).vdev_id, (*(msg)).peer_id_cnt, (*(msg)).peer_id_list);
    if ((qdf_status) != ((0 as u32))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer_unmap_conf_send failed %d\0".as_ptr()) as *const u8), ((b"wma_peer_unmap_conf_send\0".as_ptr()) as *const u8), qdf_status);
    }
    __qdf_mem_free((((*(msg)).peer_id_list) as *mut core::ffi::c_void));
    (*(msg)).peer_id_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
    return qdf_status;
}

// source line 1882
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_peer_unmap_conf_cb(mut vdev_id: u8, mut peer_id_cnt: u32, mut peer_id_list: *mut u16) -> u32 {
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_peer_unmap_conf_cb\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    let mut qdf_status: u32 = 0 as u32;
    if (!(!(wma).is_null())) {
        return (((4 as i32)) as u32);
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"peer_id_cnt: %d\0".as_ptr()) as *const u8), peer_id_cnt);
    qdf_status = wmi_unified_peer_unmap_conf_send((((*(wma)).wmi_handle) as *mut wmi_unified), vdev_id, peer_id_cnt, peer_id_list);
    if ((qdf_status) == ((((8 as i32)) as u32))) {
        let mut retcode: u32 = 0 as u32;
        let mut msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
        let mut peer_unmap_conf_req: *mut send_peer_unmap_conf_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut send_peer_unmap_conf_params);
        let mut mac_ctx: *mut core::ffi::c_void = __cds_get_context((((53 as i32)) as u32), ((b"wma_peer_unmap_conf_cb\0".as_ptr()) as *const u8));
        __qdf_trace_noop((((54 as i32)) as u32), ((b"post unmap_conf cmd to MC thread\0".as_ptr()) as *const u8));
        if (!(!(mac_ctx).is_null())) {
            return (((16 as i32)) as u32);
        }
        peer_unmap_conf_req = ((__qdf_mem_malloc((16u64), ((b"wma_peer_unmap_conf_cb\0".as_ptr()) as *const u8), (((1910 as i32)) as u32))) as *mut send_peer_unmap_conf_params);
        if (!(!(peer_unmap_conf_req).is_null())) {
            return (((2 as i32)) as u32);
        }
        (*(peer_unmap_conf_req)).vdev_id = vdev_id;
        (*(peer_unmap_conf_req)).peer_id_cnt = peer_id_cnt;
        (*(peer_unmap_conf_req)).peer_id_list = ((__qdf_mem_malloc((((2u64)).wrapping_mul(((peer_id_cnt) as u64))), ((b"wma_peer_unmap_conf_cb\0".as_ptr()) as *const u8), (((1918 as i32)) as u32))) as *mut u16);
        if (!(!((*(peer_unmap_conf_req)).peer_id_list).is_null())) {
            __qdf_mem_free(((peer_unmap_conf_req) as *mut core::ffi::c_void));
            peer_unmap_conf_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut send_peer_unmap_conf_params);
            return (((2 as i32)) as u32);
        }
        qdf_mem_copy((((*(peer_unmap_conf_req)).peer_id_list) as *mut core::ffi::c_void), ((peer_id_list) as *const core::ffi::c_void), (((((2u64)).wrapping_mul(((peer_id_cnt) as u64)))) as u32));
        (msg).r#type = (((4539 as i32)) as u16);
        (msg).reserved = (0 as u16);
        (msg).bodyptr = ((peer_unmap_conf_req) as *mut core::ffi::c_void);
        (msg).bodyval = (0 as u32);
        retcode = wma_post_ctrl_msg(((mac_ctx) as *mut mac_context), (((&raw mut (msg))) as *mut scheduler_msg));
        if ((retcode) != ((0 as u32))) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wma_post_ctrl_msg failed\0".as_ptr()) as *const u8), ((b"wma_peer_unmap_conf_cb\0".as_ptr()) as *const u8));
            __qdf_mem_free((((*(peer_unmap_conf_req)).peer_id_list) as *mut core::ffi::c_void));
            __qdf_mem_free(((peer_unmap_conf_req) as *mut core::ffi::c_void));
            return (((16 as i32)) as u32);
        }
    }
    return qdf_status;
}

// source line 1944
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_objmgr_peer_exist(mut wma: *mut t_wma_handle, mut peer_addr: *mut u8, mut peer_vdev_id: *mut u8) -> bool {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    if (((!(!(peer_addr).is_null()))) || ((((qdf_is_macaddr_zero(((((peer_addr) as *mut qdf_mac_addr)) as *const qdf_mac_addr))) as i32)) != 0)) {
        return ((0 as i32)) != 0;
    }
    peer = wlan_objmgr_get_peer_by_mac((*(wma)).psoc, peer_addr, (((8 as i32)) as u32));
    if (!(!(peer).is_null())) {
        return ((0 as i32)) != 0;
    }
    if !(peer_vdev_id).is_null() {
        (*(peer_vdev_id)) = wlan_vdev_get_id(wlan_peer_get_vdev(peer));
    }
    wlan_objmgr_peer_release_ref(peer, (((8 as i32)) as u32));
    return ((1 as i32)) != 0;
}

// source line 1967
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_peer_tbl_trans_add_entry(mut peer: *mut wlan_objmgr_peer, mut is_create: bool, mut peer_info: *mut cdp_peer_setup_info) {
    let mut status: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut peer_trans_entry: *mut wlan_peer_tbl_trans_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_peer_tbl_trans_entry);
    let mut peer_mac: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut peer_mld: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    vdev = wlan_peer_get_vdev(peer);
    if (!(!(vdev).is_null())) {
        return;
    }
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        return;
    }
    peer_trans_entry = ((__qdf_mem_malloc((56u64), ((b"wma_peer_tbl_trans_add_entry\0".as_ptr()) as *const u8), (((1984 as i32)) as u32))) as *mut wlan_peer_tbl_trans_entry);
    if (!(!(peer_trans_entry).is_null())) {
        return;
    }
    (*(peer_trans_entry)).ts = qdf_get_log_timestamp();
    (*(peer_trans_entry)).vdev_id = wlan_vdev_get_id(vdev);
    (*(peer_trans_entry)).opmode = wlan_vdev_mlme_get_opmode(vdev);
    peer_mac = wlan_peer_get_macaddr(peer);
    peer_mld = wlan_peer_mlme_get_mldaddr(peer);
    qdf_ether_addr_copy((((((((((&raw mut ((*(peer_trans_entry)).peer_addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), ((peer_mac) as *const core::ffi::c_void));
    if !(peer_mld).is_null() {
        qdf_ether_addr_copy((((((((((&raw mut ((*(peer_trans_entry)).peer_mld_addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), ((peer_mld) as *const core::ffi::c_void));
    }
    wlan_peer_tbl_trans_entry::__bf_set_is_mlo(((peer_trans_entry) as *mut wlan_peer_tbl_trans_entry), ((wlan_vdev_mlme_is_mlo_vdev(vdev)) as u8));
    wlan_peer_tbl_trans_entry::__bf_set_is_mlo_link(((peer_trans_entry) as *mut wlan_peer_tbl_trans_entry), ((wlan_vdev_mlme_is_mlo_link_vdev(vdev)) as u8));
    if wlan_cm_is_vdev_roam_sync_inprogress(vdev) {
        { let __lp = ((&raw mut (*(peer_trans_entry)).peer_flags)) as *mut u64; let __old = *__lp; let __nv = (__old | ((((16 as i32)) as u64))); *__lp = __nv; __nv };
        wlan_peer_tbl_trans_entry::__bf_set_auth_status(((peer_trans_entry) as *mut wlan_peer_tbl_trans_entry), ((wlan_cm_check_mlo_roam_auth_status(vdev)) as u8));
        wlan_peer_tbl_trans_entry::__bf_set_num_roam_links(((peer_trans_entry) as *mut wlan_peer_tbl_trans_entry), mlo_mgr_num_roam_links(vdev));
    } else {
        if wlan_vdev_mlme_is_mlo_link_switch_in_progress(vdev) {
            { let __lp = ((&raw mut (*(peer_trans_entry)).peer_flags)) as *mut u64; let __old = *__lp; let __nv = (__old | ((((32 as i32)) as u64))); *__lp = __nv; __nv };
        } else {
            if is_create {
                { let __lp = ((&raw mut (*(peer_trans_entry)).peer_flags)) as *mut u64; let __old = *__lp; let __nv = (__old | ((((4 as i32)) as u64))); *__lp = __nv; __nv };
            } else {
                { let __lp = ((&raw mut (*(peer_trans_entry)).peer_flags)) as *mut u64; let __old = *__lp; let __nv = (__old | ((((8 as i32)) as u64))); *__lp = __nv; __nv };
            }
        }
    }
    if is_create {
        { let __lp = ((&raw mut (*(peer_trans_entry)).peer_flags)) as *mut u64; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u64))); *__lp = __nv; __nv };
        wlan_peer_tbl_trans_entry::__bf_set_is_primary(((peer_trans_entry) as *mut wlan_peer_tbl_trans_entry), cdp_peer_setup_info::__bf_get_is_primary_link(((peer_info) as *const cdp_peer_setup_info)));
        wlan_peer_tbl_trans_entry::__bf_set_is_first_link(((peer_trans_entry) as *mut wlan_peer_tbl_trans_entry), cdp_peer_setup_info::__bf_get_is_first_link(((peer_info) as *const cdp_peer_setup_info)));
    } else {
        { let __lp = ((&raw mut (*(peer_trans_entry)).peer_flags)) as *mut u64; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u64))); *__lp = __nv; __nv };
    }
    status = wlan_mlme_psoc_peer_tbl_trans_add_entry(psoc, peer_trans_entry);
    if (((0 as u32)) != (status)) {
        __qdf_mem_free(((peer_trans_entry) as *mut core::ffi::c_void));
    }
}

// source line 2040
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_remove_peer(mut wma: *mut t_wma_handle, mut mac_addr: *mut u8, mut vdev_id: u8, mut no_fw_peer_delete: bool) -> u32 {
    let mut peer_tid_bitmap: u32 = 0 as u32;
    let mut peer_addr: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    let mut param: peer_flush_params = core::mem::zeroed::<peer_flush_params>();
    let mut soc: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut qdf_status: u32 = 0 as u32;
    let mut bitmap: u32 = 0 as u32;
    let mut peer_unmap_conf_support_enabled: bool = false;
    let mut peer_vdev_id: u8 = 0 as u8;
    let mut del_param: peer_delete_cmd_params = core::mem::zeroed::<peer_delete_cmd_params>();
    let mut iface: *mut wma_txrx_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    '__lbl_peer_detach: {
        peer_tid_bitmap = (4294967295 as u32);
        peer_addr = { let mut __init: [u8; 6] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        param = { let mut __init: peer_flush_params = core::mem::zeroed();
__init.peer_tid_bitmap = (0 as u32);
__init };
        soc = __cds_get_context((((71 as i32)) as u32), ((b"wma_remove_peer\0".as_ptr()) as *const u8));
        qdf_status = (0 as u32);
        bitmap = (((1 as i32)) as u32);
        del_param = { let mut __init: peer_delete_cmd_params = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
        if ((((vdev_id) as i32)) >= ((6 as i32))) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev_id %d\0".as_ptr()) as *const u8), ((b"wma_remove_peer\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            {
                {
                }
            }
            return (((4 as i32)) as u32);
        }
        qdf_mem_copy((((((&raw mut (peer_addr))) as *mut u8)) as *mut core::ffi::c_void), ((mac_addr) as *const core::ffi::c_void), (((6 as i32)) as u32));
        iface = (((((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))) as *mut wma_txrx_node);
        if (!(((*(iface)).peer_count) != 0)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Can't remove peer with peer_addr %pM vdevid %d peer_count %d\0".as_ptr()) as *const u8), ((b"wma_remove_peer\0".as_ptr()) as *const u8), (((&raw mut (peer_addr))) as *mut u8), ((vdev_id) as i32), (*(iface)).peer_count);
            {
                {
                }
            }
            return (((4 as i32)) as u32);
        }
        if (!(!(soc).is_null())) {
            {
                {
                }
            }
            return (((4 as i32)) as u32);
        }
        peer = wlan_objmgr_get_peer_by_mac((*(wma)).psoc, (((&raw mut (peer_addr))) as *mut u8), (((8 as i32)) as u32));
        if (!(!(peer).is_null())) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer doesn't exist peer_addr %pM vdevid %d peer_count %d\0".as_ptr()) as *const u8), ((b"wma_remove_peer\0".as_ptr()) as *const u8), (((&raw mut (peer_addr))) as *mut u8), ((vdev_id) as i32), (*(iface)).peer_count);
            return (((4 as i32)) as u32);
        }
        peer_vdev_id = wlan_vdev_get_id(wlan_peer_get_vdev(peer));
        if ((((peer_vdev_id) as i32)) != (((vdev_id) as i32))) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer %pM is on vdev id %d but delete req on vdevid %d peer_count %d\0".as_ptr()) as *const u8), ((b"wma_remove_peer\0".as_ptr()) as *const u8), (((&raw mut (peer_addr))) as *mut u8), ((peer_vdev_id) as i32), ((vdev_id) as i32), (*(iface)).peer_count);
            wlan_objmgr_peer_release_ref(peer, (((8 as i32)) as u32));
            return (((4 as i32)) as u32);
        }
        wma_peer_tbl_trans_add_entry(peer, ((0 as i32)) != 0, (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_peer_setup_info));
        peer_unmap_conf_support_enabled = cdp_cfg_get_peer_unmap_conf_support(((soc) as *mut cdp_soc_t));
        cdp_peer_teardown(((soc) as *mut cdp_soc_t), vdev_id, (((&raw mut (peer_addr))) as *mut u8));
        if no_fw_peer_delete {
            break '__lbl_peer_detach;
        }
        { let __old = peer_tid_bitmap; let __nv = (__old & ((((!((131072 as i32)))) as u32))); peer_tid_bitmap = __nv; __nv };
        (param).peer_tid_bitmap = peer_tid_bitmap;
        (param).vdev_id = vdev_id;
        if (!(wmi_service_enabled((((*(wma)).wmi_handle) as *mut wmi_unified), (((196 as i32)) as u32)))) {
            wmi_unified_peer_flush_tids_send((((*(wma)).wmi_handle) as *mut wmi_unified), (((&raw mut (peer_addr))) as *mut u8), (((&raw mut (param))) as *mut peer_flush_params));
        }
        wlan_roam_debug_log(vdev_id, (((2 as i32)) as u8), (((65535 as i32)) as u16), (((((&raw mut (peer_addr))) as *mut u8)) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32), (0 as u32));
        (del_param).vdev_id = vdev_id;
        (del_param).is_mlo_link_switch = wlan_vdev_mlme_is_mlo_link_switch_in_progress((*(iface)).vdev);
        qdf_status = wmi_unified_peer_delete_send((((*(wma)).wmi_handle) as *mut wmi_unified), (((&raw mut (peer_addr))) as *mut u8), (((&raw mut (del_param))) as *mut peer_delete_cmd_params));
        if (((0 as u32)) != (qdf_status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer delete could not be sent to firmware %d\0".as_ptr()) as *const u8), ((b"wma_remove_peer\0".as_ptr()) as *const u8), qdf_status);
            bitmap = (((2 as i32)) as u32);
            qdf_status = (((16 as i32)) as u32);
        }
    } // label: peer_detach
    __qdf_trace_noop((((54 as i32)) as u32), ((b"vdevid %d is detaching with peer_addr %pM peer_count %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), (((&raw mut (peer_addr))) as *mut u8), (*(iface)).peer_count);
    if (((((no_fw_peer_delete) as i32)) != 0) && ((((is_cdp_peer_detach_force_delete_supported(((soc) as *mut cdp_soc_t))) as i32)) != 0)) {
        if (!(peer_unmap_conf_support_enabled)) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"LFR3: trigger force delete for peer %pM\0".as_ptr()) as *const u8), (((&raw mut (peer_addr))) as *mut u8));
            cdp_peer_detach_force_delete(((soc) as *mut cdp_soc_t), vdev_id, (((&raw mut (peer_addr))) as *mut u8));
        } else {
            cdp_peer_delete_sync(((soc) as *mut cdp_soc_t), vdev_id, (((&raw mut (peer_addr))) as *mut u8), Some(wma_peer_unmap_conf_cb), bitmap);
        }
    } else {
        if no_fw_peer_delete {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"LFR3: Delete the peer %pM\0".as_ptr()) as *const u8), (((&raw mut (peer_addr))) as *mut u8));
        }
        if peer_unmap_conf_support_enabled {
            cdp_peer_delete_sync(((soc) as *mut cdp_soc_t), vdev_id, (((&raw mut (peer_addr))) as *mut u8), Some(wma_peer_unmap_conf_cb), bitmap);
        } else {
            cdp_peer_delete(((soc) as *mut cdp_soc_t), vdev_id, (((&raw mut (peer_addr))) as *mut u8), bitmap);
        }
    }
    wlan_objmgr_peer_release_ref(peer, (((8 as i32)) as u32));
    wlan_release_peer_key_wakelock((*(iface)).vdev, (((&raw mut (peer_addr))) as *mut u8));
    wma_remove_objmgr_peer(wma, (*(iface)).vdev, (((&raw mut (peer_addr))) as *mut u8));
    { let __lp = ((&raw mut (*(iface)).peer_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    return qdf_status;
    0 as u32
}

// source line 2178
unsafe extern "C" fn wma_get_obj_mgr_peer_type(mut wma: *mut t_wma_handle, mut vdev_id: u8, mut peer_addr: *mut u8, mut wma_peer_type: u32) -> i32 {
    let mut obj_peer_type: u32 = (0 as u32);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut mld_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    vdev = ((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).vdev;
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Couldn't find vdev for VDEV_%d\0".as_ptr()) as *const u8), ((b"wma_get_obj_mgr_peer_type\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return ((obj_peer_type) as i32);
    }
    addr = wlan_vdev_mlme_get_macaddr(vdev);
    mld_addr = wlan_vdev_mlme_get_mldaddr(vdev);
    if ((wma_peer_type) == ((((2 as i32)) as u32))) {
        return (6 as i32);
    }
    if ((wma_peer_type) == ((((6 as i32)) as u32))) {
        if ((wlan_vdev_mlme_get_opmode(vdev)) == ((((16 as i32)) as u32))) {
            return (14 as i32);
        } else {
            return (12 as i32);
        }
    }
    if (((!((qdf_mem_cmp(((addr) as *const core::ffi::c_void), ((peer_addr) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0))) || ((!((qdf_mem_cmp(((mld_addr) as *const core::ffi::c_void), ((peer_addr) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0)))) {
        obj_peer_type = (((1 as i32)) as u32);
    } else {
        if ((((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).r#type) == ((((2 as i32)) as u32))) {
            if ((((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).sub_type) == ((((2 as i32)) as u32))) {
                obj_peer_type = (((3 as i32)) as u32);
            } else {
                obj_peer_type = (((2 as i32)) as u32);
            }
        } else {
            if ((((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).r#type) == ((((1 as i32)) as u32))) {
                obj_peer_type = (((4 as i32)) as u32);
            } else {
                if ((((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).r#type) == ((((3 as i32)) as u32))) {
                    obj_peer_type = (((9 as i32)) as u32);
                } else {
                    if ((((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).r#type) == ((((7 as i32)) as u32))) {
                        obj_peer_type = (((10 as i32)) as u32);
                    } else {
                        if ((((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).r#type) == ((((9 as i32)) as u32))) {
                            obj_peer_type = (((15 as i32)) as u32);
                        } else {
                            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Couldn't find peertype for type %d and sub type %d\0".as_ptr()) as *const u8), ((b"wma_get_obj_mgr_peer_type\0".as_ptr()) as *const u8), ((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).r#type, ((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).sub_type);
                        }
                    }
                }
            }
        }
    }
    return ((obj_peer_type) as i32);
}

// source line 2235
unsafe extern "C" fn wma_create_peer_validate_mld_address(mut wma: *mut t_wma_handle, mut peer_mld_addr: *mut u8, mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut peer_vdev_id: u8 = 0 as u8;
    let mut vdev_id: u8 = 0 as u8;
    let mut dup_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = (0 as u32);
    let mut psoc: *mut wlan_objmgr_psoc = (*(wma)).psoc;
    vdev_id = wlan_vdev_get_id(vdev);
    if wma_objmgr_peer_exist(wma, peer_mld_addr, (((&raw mut (peer_vdev_id))) as *mut u8)) {
        if ((((peer_vdev_id) as i32)) != (((vdev_id) as i32))) {
            dup_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, peer_vdev_id, (((8 as i32)) as u32));
            if (!(!(dup_vdev).is_null())) {
                return (((4 as i32)) as u32);
            }
            if (!(!((*(dup_vdev)).mlo_dev_ctx).is_null())) {
                wlan_objmgr_vdev_release_ref(dup_vdev, (((8 as i32)) as u32));
                return (((6 as i32)) as u32);
            } else {
                if (((*(dup_vdev)).mlo_dev_ctx) != ((*(vdev)).mlo_dev_ctx)) {
                    __qdf_trace_noop((((54 as i32)) as u32), ((b"Peer %pM already exists on vdev %d, current vdev %d\0".as_ptr()) as *const u8), peer_mld_addr, ((peer_vdev_id) as i32), ((vdev_id) as i32));
                    wlan_objmgr_vdev_release_ref(dup_vdev, (((8 as i32)) as u32));
                    status = (((6 as i32)) as u32);
                } else {
                    wlan_objmgr_vdev_release_ref(dup_vdev, (((8 as i32)) as u32));
                    __qdf_trace_noop((((54 as i32)) as u32), ((b"Allow ML peer on same ML dev context\0".as_ptr()) as *const u8));
                    status = (0 as u32);
                }
            }
        } else {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"ML Peer exists on same VDEV %d\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            status = (((6 as i32)) as u32);
        }
    } else {
        if mlo_mgr_ml_peer_exist_on_diff_ml_ctx(peer_mld_addr, (((&raw mut (vdev_id))) as *mut u8)) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"ML Peer %pM already exists on different ML dev context\0".as_ptr()) as *const u8), peer_mld_addr);
            status = (((6 as i32)) as u32);
        }
    }
    return status;
}

// source line 2304
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_create_objmgr_peer(mut wma: *mut t_wma_handle, mut vdev_id: u8, mut peer_addr: *mut u8, mut wma_peer_type: u32, mut peer_mld_addr: *mut u8) -> *mut wlan_objmgr_peer {
    let mut status: u32 = 0 as u32;
    let mut peer_vdev_id: u8 = 0 as u8;
    let mut obj_peer_type: u32 = 0 as u32;
    let mut obj_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut obj_peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    '__lbl_vdev_ref: {
        obj_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
        psoc = (*(wma)).psoc;
        obj_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((8 as i32)) as u32));
        if (!(!(obj_vdev).is_null())) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid obj vdev. Unable to create peer\0".as_ptr()) as *const u8), ((b"wma_create_objmgr_peer\0".as_ptr()) as *const u8));
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
        }
        if wma_objmgr_peer_exist(wma, peer_addr, (((&raw mut (peer_vdev_id))) as *mut u8)) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"Peer %pM already exists on vdev %d, current vdev %d\0".as_ptr()) as *const u8), peer_addr, ((peer_vdev_id) as i32), ((vdev_id) as i32));
            break '__lbl_vdev_ref;
        }
        if mlo_mgr_ml_peer_exist_on_diff_ml_ctx(peer_addr, (((&raw mut (vdev_id))) as *mut u8)) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"Peer %pM already exists on different ML dev context\0".as_ptr()) as *const u8), peer_addr);
            break '__lbl_vdev_ref;
        }
        status = wma_create_peer_validate_mld_address(wma, peer_mld_addr, obj_vdev);
        if (((0 as u32)) != (status)) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"MLD %pM matches with peer on different MLD context\0".as_ptr()) as *const u8), peer_mld_addr);
            break '__lbl_vdev_ref;
        }
        obj_peer_type = ((wma_get_obj_mgr_peer_type(wma, vdev_id, peer_addr, wma_peer_type)) as u32);
        if (!((obj_peer_type) != 0)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid obj peer type. Unable to create peer %d\0".as_ptr()) as *const u8), ((b"wma_create_objmgr_peer\0".as_ptr()) as *const u8), obj_peer_type);
            break '__lbl_vdev_ref;
        }
        obj_peer = wlan_objmgr_peer_obj_create(obj_vdev, obj_peer_type, peer_addr);
    } // label: vdev_ref
    wlan_objmgr_vdev_release_ref(obj_vdev, (((8 as i32)) as u32));
    return obj_peer;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer)
}

// source line 2379
unsafe extern "C" fn wma_increment_peer_count(mut wma: *mut t_wma_handle, mut vdev_id: u8) {
    { let __lp = ((&raw mut ((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).peer_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
}

// source line 2392
unsafe extern "C" fn wma_update_mlo_peer_create(mut param: *mut peer_create_params, mut mlo_enable: bool) {
    (*(param)).mlo_enabled = mlo_enable;
}

// source line 2416
unsafe extern "C" fn wma_add_peer(mut wma: *mut t_wma_handle, mut peer_addr: *mut u8, mut sta_param: *mut tAddStaParams, mut peer_type: u32, mut vdev_id: u8, mut peer_mld_addr: *mut u8, mut is_assoc_peer: bool) -> u32 {
    let mut param: peer_create_params = core::mem::zeroed::<peer_create_params>();
    let mut dp_soc: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut wlan_res_cfg: *mut target_resource_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_resource_config);
    let mut obj_peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut status: u32 = 0 as u32;
    let mut is_tgt_peer_conf_supported: bool = false;
    let mut peer_mac: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut msg: *mut wma_target_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_target_req);
    '__lbl_remove_peer: {
        '__lbl_send_peer_create: {
            param = { let mut __init: peer_create_params = core::mem::zeroed();
__init.peer_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init };
            dp_soc = __cds_get_context((((71 as i32)) as u32), ((b"wma_add_peer\0".as_ptr()) as *const u8));
            psoc = (*(wma)).psoc;
            obj_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
            if (!(!(psoc).is_null())) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"wma_add_peer\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
            wlan_res_cfg = lmac_get_tgt_res_cfg(psoc);
            if (!(!(wlan_res_cfg).is_null())) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc target res cfg is null\0".as_ptr()) as *const u8), ((b"wma_add_peer\0".as_ptr()) as *const u8));
                return (((4 as i32)) as u32);
            }
            if ((((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).peer_count) >= ((*(wlan_res_cfg)).num_peers)) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: the peer count exceeds the limit %d\0".as_ptr()) as *const u8), ((b"wma_add_peer\0".as_ptr()) as *const u8), ((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).peer_count);
                return (((16 as i32)) as u32);
            }
            if (!(!(dp_soc).is_null())) {
                return (((16 as i32)) as u32);
            }
            if (((((qdf_is_macaddr_group(((peer_addr) as *mut qdf_mac_addr))) as i32)) != 0) || ((((qdf_is_macaddr_zero(((((peer_addr) as *mut qdf_mac_addr)) as *const qdf_mac_addr))) as i32)) != 0)) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid peer address received reject it\0".as_ptr()) as *const u8), ((b"wma_add_peer\0".as_ptr()) as *const u8));
                return (((16 as i32)) as u32);
            }
            obj_peer = wma_create_objmgr_peer(wma, vdev_id, peer_addr, peer_type, peer_mld_addr);
            if (!(!(obj_peer).is_null())) {
                return (((16 as i32)) as u32);
            }
            if ((!(peer_mld_addr).is_null()) && ((!(qdf_is_macaddr_zero(((((peer_mld_addr) as *mut qdf_mac_addr)) as *const qdf_mac_addr)))))) {
                wlan_peer_mlme_flag_ext_set(obj_peer, (((1 as i32)) as u32));
                __qdf_trace_noop((((54 as i32)) as u32), ((b"peer %pMis_assoc_peer%d mld mac %pM\0".as_ptr()) as *const u8), peer_addr, ((is_assoc_peer) as i32), peer_mld_addr);
                wlan_peer_mlme_set_mldaddr(obj_peer, peer_mld_addr);
                wlan_peer_mlme_set_assoc_peer(obj_peer, is_assoc_peer);
                wma_update_mlo_peer_create((((&raw mut (param))) as *mut peer_create_params), ((1 as i32)) != 0);
            }
            status = cdp_peer_create(((dp_soc) as *mut cdp_soc_t), vdev_id, peer_addr);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to attach peer %pM\0".as_ptr()) as *const u8), ((b"wma_add_peer\0".as_ptr()) as *const u8), peer_addr);
                wlan_objmgr_peer_obj_delete(obj_peer);
                return (((16 as i32)) as u32);
            }
            if (((((wlan_cm_is_roam_sync_in_progress((*(wma)).psoc, vdev_id)) as i32)) != 0) || (((mlme_get_roam_state((*(wma)).psoc, vdev_id)) == ((((6 as i32)) as u32))))) {
                __qdf_trace_noop((((54 as i32)) as u32), ((b"LFR3: Created peer %pM vdev_id %d, peer_count %d\0".as_ptr()) as *const u8), peer_addr, ((vdev_id) as i32), ((((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).peer_count).wrapping_add((((1 as i32)) as u32))));
                return (0 as u32);
            }
            (param).peer_addr = ((peer_addr) as *const u8);
            qdf_mem_copy((((((&raw mut (peer_mac).bytes)) as *mut u8)) as *mut core::ffi::c_void), ((peer_addr) as *const core::ffi::c_void), (((6 as i32)) as u32));
            is_tgt_peer_conf_supported = (wlan_psoc_nif_fw_ext_cap_get((*(wma)).psoc, (((268435456 as i32)) as u32))) != 0;
            if ((peer_type) == ((((2 as i32)) as u32))) {
                msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_target_req);
                cdp_peer_set_peer_as_tdls(((dp_soc) as *mut cdp_soc_t), vdev_id, peer_addr, ((1 as i32)) != 0);
                if (!(is_tgt_peer_conf_supported)) {
                    break '__lbl_send_peer_create;
                }
                wma_acquire_wakelock((((&raw mut (*(wma)).wmi_cmd_rsp_wake_lock)) as *mut qdf_wake_lock), (((8000 as i32)) as u32));
                msg = wma_fill_hold_req(wma, vdev_id, (((4549 as i32)) as u32), (((15 as i32)) as u8), peer_addr, ((sta_param) as *mut core::ffi::c_void), (((8000 as i32)) as u32));
                if (!(!(msg).is_null())) {
                    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer: %pM failed to fill peer create req\0".as_ptr()) as *const u8), ((b"wma_add_peer\0".as_ptr()) as *const u8), peer_addr);
                    break '__lbl_remove_peer;
                }
            }
        } // label: send_peer_create
        (param).peer_type = peer_type;
        (param).vdev_id = ((vdev_id) as u32);
        if ((wmi_unified_peer_create_send((((*(wma)).wmi_handle) as *mut wmi_unified), (((&raw mut (param))) as *mut peer_create_params))) != ((0 as u32))) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer: %pM Unable to create peer\0".as_ptr()) as *const u8), ((b"wma_add_peer\0".as_ptr()) as *const u8), peer_addr);
            wma_remove_peer_req(wma, vdev_id, (((15 as i32)) as u8), (((&raw mut (peer_mac))) as *mut qdf_mac_addr));
            break '__lbl_remove_peer;
        }
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Created peer peer_addr %pM vdev_id %d, peer_count - %d\0".as_ptr()) as *const u8), peer_addr, ((vdev_id) as i32), ((((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).peer_count).wrapping_add((((1 as i32)) as u32))));
        wlan_roam_debug_log(vdev_id, (0 as u8), (((65535 as i32)) as u16), ((peer_addr) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32), (0 as u32));
        return (0 as u32);
    } // label: remove_peer
    if ((((peer_type) == ((((2 as i32)) as u32)))) && ((((is_tgt_peer_conf_supported) as i32)) != 0)) {
        wma_release_wakelock((((&raw mut (*(wma)).wmi_cmd_rsp_wake_lock)) as *mut qdf_wake_lock));
    }
    if cdp_cfg_get_peer_unmap_conf_support(((dp_soc) as *mut cdp_soc_t)) {
        cdp_peer_delete_sync(((dp_soc) as *mut cdp_soc_t), vdev_id, peer_addr, Some(wma_peer_unmap_conf_cb), (((2 as i32)) as u32));
    } else {
        cdp_peer_delete(((dp_soc) as *mut cdp_soc_t), vdev_id, peer_addr, (((2 as i32)) as u32));
    }
    wlan_objmgr_peer_obj_delete(obj_peer);
    return (((16 as i32)) as u32);
    0 as u32
}

// source line 2563
unsafe extern "C" fn wma_peer_setup_fill_info(mut psoc: *mut wlan_objmgr_psoc, mut peer: *mut wlan_objmgr_peer, mut peer_info: *mut cdp_peer_setup_info) {
    let mut vdev_id: u8 = wlan_vdev_get_id(wlan_peer_get_vdev(peer));
    (*(peer_info)).mld_peer_mac = wlan_peer_mlme_get_mldaddr(peer);
    if ((((mlme_get_roam_state(psoc, vdev_id)) == ((((6 as i32)) as u32)))) && ((((wlan_vdev_mlme_get_is_mlo_link(psoc, vdev_id)) as i32)) != 0)) {
        cdp_peer_setup_info::__bf_set_is_first_link(((peer_info) as *mut cdp_peer_setup_info), (((1 as i32)) as u8));
        cdp_peer_setup_info::__bf_set_is_primary_link(((peer_info) as *mut cdp_peer_setup_info), (0 as u8));
    } else {
        if (((((wlan_cm_is_roam_sync_in_progress(psoc, vdev_id)) as i32)) != 0) && ((((wlan_vdev_mlme_get_is_mlo_vdev(psoc, vdev_id)) as i32)) != 0)) {
            if mlo_get_single_link_ml_roaming(psoc, vdev_id) {
                cdp_peer_setup_info::__bf_set_is_first_link(((peer_info) as *mut cdp_peer_setup_info), (((1 as i32)) as u8));
                cdp_peer_setup_info::__bf_set_is_primary_link(((peer_info) as *mut cdp_peer_setup_info), (((1 as i32)) as u8));
            } else {
                cdp_peer_setup_info::__bf_set_is_first_link(((peer_info) as *mut cdp_peer_setup_info), (0 as u8));
                cdp_peer_setup_info::__bf_set_is_primary_link(((peer_info) as *mut cdp_peer_setup_info), (((1 as i32)) as u8));
            }
        } else {
            cdp_peer_setup_info::__bf_set_is_first_link(((peer_info) as *mut cdp_peer_setup_info), ((wlan_peer_mlme_is_assoc_peer(peer)) as u8));
            cdp_peer_setup_info::__bf_set_is_primary_link(((peer_info) as *mut cdp_peer_setup_info), cdp_peer_setup_info::__bf_get_is_first_link(((peer_info) as *const cdp_peer_setup_info)));
        }
    }
}

// source line 2598
unsafe extern "C" fn wma_cdp_peer_setup(mut dp_soc: *mut cdp_soc_t, mut vdev_id: u8, mut peer: *mut wlan_objmgr_peer, mut peer_info: *mut cdp_peer_setup_info) {
    let mut mld_mac: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut peer_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    peer_addr = wlan_peer_get_macaddr(peer);
    mld_mac = (*(peer_info)).mld_peer_mac;
    if (((!(!(mld_mac).is_null()))) || ((((qdf_is_macaddr_zero(((((mld_mac) as *mut qdf_mac_addr)) as *const qdf_mac_addr))) as i32)) != 0)) {
        cdp_peer_setup(dp_soc, vdev_id, peer_addr, (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_peer_setup_info));
        return;
    }
    cdp_peer_setup(dp_soc, vdev_id, peer_addr, peer_info);
}

// source line 2636
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_create_peer(mut wma: *mut t_wma_handle, mut peer_addr: *mut u8, mut sta_param: *mut tAddStaParams, mut peer_type: u32, mut vdev_id: u8, mut peer_mld_addr: *mut u8, mut is_assoc_peer: bool) -> u32 {
    let mut dp_soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"wma_create_peer\0".as_ptr()) as *const u8));
    let mut status: u32 = 0 as u32;
    let mut obj_peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_info: cdp_peer_setup_info = { let mut __init: cdp_peer_setup_info = core::mem::zeroed();
__init.mld_peer_mac = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
__init };
    if (!(!(dp_soc).is_null())) {
        return (((16 as i32)) as u32);
    }
    status = wma_add_peer(wma, peer_addr, sta_param, peer_type, vdev_id, peer_mld_addr, is_assoc_peer);
    if (((0 as u32)) != (status)) {
        return status;
    }
    obj_peer = wlan_objmgr_get_peer_by_mac((*(wma)).psoc, peer_addr, (((8 as i32)) as u32));
    if (!(!(obj_peer).is_null())) {
        return (((16 as i32)) as u32);
    }
    wma_increment_peer_count(wma, vdev_id);
    wma_peer_setup_fill_info((*(wma)).psoc, obj_peer, (((&raw mut (peer_info))) as *mut cdp_peer_setup_info));
    wma_peer_tbl_trans_add_entry(obj_peer, ((1 as i32)) != 0, (((&raw mut (peer_info))) as *mut cdp_peer_setup_info));
    wma_cdp_peer_setup(((dp_soc) as *mut cdp_soc_t), vdev_id, obj_peer, (((&raw mut (peer_info))) as *mut cdp_peer_setup_info));
    wlan_objmgr_peer_release_ref(obj_peer, (((8 as i32)) as u32));
    return (0 as u32);
}

// source line 2683
unsafe extern "C" fn wma_create_sta_mode_bss_peer(mut wma: *mut t_wma_handle, mut peer_addr: *mut u8, mut peer_type: u32, mut vdev_id: u8, mut mld_addr: *mut u8, mut is_assoc_peer: bool) -> u32 {
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut msg: *mut wma_target_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_target_req);
    let mut peer_create_rsp: *mut peer_create_rsp_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_create_rsp_params);
    let mut status: u32 = 0 as u32;
    let mut is_tgt_peer_conf_supported: bool = false;
    '__lbl_end: {
        mac = ((__cds_get_context((((53 as i32)) as u32), ((b"wma_create_sta_mode_bss_peer\0".as_ptr()) as *const u8))) as *mut mac_context);
        msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_target_req);
        peer_create_rsp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_create_rsp_params);
        status = (((16 as i32)) as u32);
        is_tgt_peer_conf_supported = ((0 as i32)) != 0;
        if (!(!(mac).is_null())) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev%d: Mac context is null\0".as_ptr()) as *const u8), ((b"wma_create_sta_mode_bss_peer\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            return status;
        }
        is_tgt_peer_conf_supported = (wlan_psoc_nif_fw_ext_cap_get((*(wma)).psoc, (((268435456 as i32)) as u32))) != 0;
        if (!(is_tgt_peer_conf_supported)) {
            status = wma_create_peer(wma, peer_addr, (core::ptr::null_mut::<core::ffi::c_void>() as *mut tAddStaParams), peer_type, vdev_id, mld_addr, is_assoc_peer);
            break '__lbl_end;
        }
        peer_create_rsp = ((__qdf_mem_malloc((6u64), ((b"wma_create_sta_mode_bss_peer\0".as_ptr()) as *const u8), (((2713 as i32)) as u32))) as *mut peer_create_rsp_params);
        if (!(!(peer_create_rsp).is_null())) {
            break '__lbl_end;
        }
        wma_acquire_wakelock((((&raw mut (*(wma)).wmi_cmd_rsp_wake_lock)) as *mut qdf_wake_lock), (((8000 as i32)) as u32));
        status = wma_add_peer(wma, peer_addr, (core::ptr::null_mut::<core::ffi::c_void>() as *mut tAddStaParams), peer_type, vdev_id, mld_addr, is_assoc_peer);
        if (((0 as u32)) != (status)) {
            wma_release_wakelock((((&raw mut (*(wma)).wmi_cmd_rsp_wake_lock)) as *mut qdf_wake_lock));
            break '__lbl_end;
        }
        wma_increment_peer_count(wma, vdev_id);
        qdf_mem_copy((((((&raw mut ((*(peer_create_rsp)).peer_mac).bytes)) as *mut u8)) as *mut core::ffi::c_void), ((peer_addr) as *const core::ffi::c_void), (((6 as i32)) as u32));
        msg = wma_fill_hold_req(wma, vdev_id, (((4549 as i32)) as u32), (((8 as i32)) as u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), ((peer_create_rsp) as *mut core::ffi::c_void), (((8000 as i32)) as u32));
        if (!(!(msg).is_null())) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev:%d failed to fill peer create req\0".as_ptr()) as *const u8), ((b"wma_create_sta_mode_bss_peer\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            wma_remove_peer_req(wma, vdev_id, (((8 as i32)) as u8), ((peer_addr) as *mut qdf_mac_addr));
            wma_remove_peer(wma, peer_addr, vdev_id, ((0 as i32)) != 0);
            wma_release_wakelock((((&raw mut (*(wma)).wmi_cmd_rsp_wake_lock)) as *mut qdf_wake_lock));
            status = (((16 as i32)) as u32);
            break '__lbl_end;
        }
        return status;
    } // label: end
    __qdf_mem_free(((peer_create_rsp) as *mut core::ffi::c_void));
    lim_send_peer_create_resp(mac, vdev_id, status, peer_addr);
    return status;
    0 as u32
}

// source line 2768
unsafe extern "C" fn wma_remove_bss_peer(mut wma: *mut t_wma_handle, mut vdev_id: u32, mut vdev_stop_resp: *mut del_bss_resp, mut r#type: u8) -> i32 {
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"wma_remove_bss_peer\0".as_ptr()) as *const u8));
    let mut mac_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut del_req: *mut wma_target_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_target_req);
    let mut ret_value: i32 = (0 as i32);
    let mut qdf_status: u32 = 0 as u32;
    let mut bssid: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    if (((((7 as i32)) as u32)) == (((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).r#type)) {
        mac_addr = cdp_get_vdev_mac_addr(((soc) as *mut cdp_soc_t), ((vdev_id) as u8));
        if (!(!(mac_addr).is_null())) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mac_addr is NULL for vdev_id = %d\0".as_ptr()) as *const u8), ((b"wma_remove_bss_peer\0".as_ptr()) as *const u8), vdev_id);
            return ((22 as i32)).wrapping_neg();
        }
    } else {
        qdf_status = wlan_vdev_get_bss_peer_mac(((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).vdev, (((&raw mut (bssid))) as *mut qdf_mac_addr));
        if (((0 as u32)) != (qdf_status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get bssid for vdev_id: %d\0".as_ptr()) as *const u8), ((b"wma_remove_bss_peer\0".as_ptr()) as *const u8), vdev_id);
            return ((22 as i32)).wrapping_neg();
        }
        mac_addr = (((&raw mut (bssid).bytes)) as *mut u8);
    }
    qdf_status = wma_remove_peer(wma, mac_addr, ((vdev_id) as u8), ((0 as i32)) != 0);
    if (((0 as u32)) != (qdf_status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wma_remove_peer failed vdev_id:%d\0".as_ptr()) as *const u8), ((b"wma_remove_bss_peer\0".as_ptr()) as *const u8), vdev_id);
        return ((22 as i32)).wrapping_neg();
    }
    if cds_is_driver_recovering() {
        return ((22 as i32)).wrapping_neg();
    }
    if wmi_service_enabled((((*(wma)).wmi_handle) as *mut wmi_unified), (((110 as i32)) as u32)) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Wait for the peer delete. vdev_id %d\0".as_ptr()) as *const u8), vdev_id);
        del_req = wma_fill_hold_req(wma, ((vdev_id) as u8), (((4131 as i32)) as u32), r#type, mac_addr, ((vdev_stop_resp) as *mut core::ffi::c_void), (((8000 as i32)) as u32));
        if (!(!(del_req).is_null())) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate request. vdev_id %d\0".as_ptr()) as *const u8), ((b"wma_remove_bss_peer\0".as_ptr()) as *const u8), vdev_id);
            (*(vdev_stop_resp)).status = (((2 as i32)) as u32);
            ret_value = ((22 as i32)).wrapping_neg();
        }
    }
    return ret_value;
}

// source line 2850
#[inline(always)]
unsafe extern "C" fn wma_check_and_find_mcc_ap(mut wma: *mut t_wma_handle, mut vdev_id: u8) {
}

// source line 2854
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_send_del_bss_response(mut wma: *mut t_wma_handle, mut resp: *mut del_bss_resp) {
    let mut iface: *mut wma_txrx_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
    let mut bcn: *mut beacon_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut beacon_info);
    let mut vdev_id: u8 = 0 as u8;
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"wma_send_del_bss_response\0".as_ptr()) as *const u8));
    if (!(!(resp).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: req is NULL\0".as_ptr()) as *const u8), ((b"wma_send_del_bss_response\0".as_ptr()) as *const u8));
        return;
    }
    vdev_id = (*(resp)).vdev_id;
    iface = (((((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))) as *mut wma_txrx_node);
    if (!(!((*(iface)).vdev).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev id %d iface->vdev is NULL\0".as_ptr()) as *const u8), ((b"wma_send_del_bss_response\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        if !(resp).is_null() {
            __qdf_mem_free(((resp) as *mut core::ffi::c_void));
        }
        return;
    }
    cdp_fc_vdev_flush(((soc) as *mut cdp_soc_t), vdev_id);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"vdev_id: %d, un-pausing tx_ll_queue for VDEV_STOP rsp\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    cdp_fc_vdev_unpause(((soc) as *mut cdp_soc_t), vdev_id, (((8 as i32)) as u32), (0 as u32));
    wma_vdev_clear_pause_bit(vdev_id, (((21 as i32)) as u32));
    qdf_atomic_set((((&raw mut (*(iface)).bss_status)) as *mut atomic_t), (2 as i32));
    __qdf_trace_noop((((54 as i32)) as u32), ((b"(type %d subtype %d) BSS is stopped\0".as_ptr()) as *const u8), (*(iface)).r#type, (*(iface)).sub_type);
    bcn = ((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).beacon;
    if !(bcn).is_null() {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Freeing beacon struct %pK, template memory %pK\0".as_ptr()) as *const u8), bcn, (*(bcn)).buf);
        if ((*(bcn)).dma_mapped) != 0 {
            qdf_nbuf_unmap_single((*(wma)).qdf_dev, (*(bcn)).buf, (((1 as i32)) as u32));
        }
        qdf_nbuf_free((*(bcn)).buf);
        __qdf_mem_free(((bcn) as *mut core::ffi::c_void));
        ((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).beacon = (core::ptr::null_mut::<core::ffi::c_void>() as *mut beacon_info);
    }
    if (((*(resp)).status) == ((((36 as i32)) as u32))) {
        __qdf_mem_free(((resp) as *mut core::ffi::c_void));
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DEL BSS from ADD BSS timeout do not send resp to UMAC (vdev id %x)\0".as_ptr()) as *const u8), ((b"wma_send_del_bss_response\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    } else {
        (*(resp)).status = (0 as u32);
        wma_send_msg_high_priority(wma, (((4136 as i32)) as u16), ((resp) as *mut core::ffi::c_void), (0 as u32));
    }
    if ((!((*(iface)).del_staself_req).is_null()) && (((((*(iface)).is_del_sta_deferred) as i32)) != 0)) {
        (*(iface)).is_del_sta_deferred = ((0 as i32)) != 0;
        qdf_trace_msg((((54 as i32)) as u32), (((1 as i32)) as u32), ((b"scheduling deferred deletion (vdev id %x)\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        wma_vdev_detach((((*(iface)).del_staself_req) as *mut del_vdev_params));
    }
}

// source line 2920
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_send_vdev_down(mut wma: *mut t_wma_handle, mut resp: *mut del_bss_resp) -> u32 {
    let mut vdev_id: u8 = 0 as u8;
    let mut iface: *mut wma_txrx_node = (((((*(wma)).interfaces).wrapping_offset(((*(resp)).vdev_id) as isize))) as *mut wma_txrx_node);
    let mut vdev_stop_type: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    if (!(!(resp).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: resp is NULL\0".as_ptr()) as *const u8), ((b"wma_send_vdev_down\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    vdev_id = (*(resp)).vdev_id;
    status = mlme_get_vdev_stop_type((*(iface)).vdev, (((&raw mut (vdev_stop_type))) as *mut u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get vdev stop type\0".as_ptr()) as *const u8), ((b"wma_send_vdev_down\0".as_ptr()) as *const u8));
        __qdf_mem_free(((resp) as *mut core::ffi::c_void));
        return status;
    }
    if ((vdev_stop_type) != ((((4174 as i32)) as u32))) {
        status = wma_send_vdev_down_to_fw(wma, vdev_id);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send vdev down cmd: vdev %d\0".as_ptr()) as *const u8), ((b"wma_send_vdev_down\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        } else {
            wma_check_and_find_mcc_ap(wma, vdev_id);
        }
    }
    wlan_vdev_mlme_sm_deliver_evt((*(iface)).vdev, (((27 as i32)) as u32), (((8u64)) as u16), ((resp) as *mut core::ffi::c_void));
    return status;
}

// source line 2962
unsafe extern "C" fn wma_send_vdev_down_req(mut wma: *mut t_wma_handle, mut resp: *mut del_bss_resp) {
    let mut iface: *mut wma_txrx_node = (((((*(wma)).interfaces).wrapping_offset(((*(resp)).vdev_id) as isize))) as *mut wma_txrx_node);
    let mut mode: u32 = wlan_vdev_mlme_get_opmode((*(iface)).vdev);
    if ((((mode) == ((0 as u32)))) || (((mode) == ((((2 as i32)) as u32))))) {
        wlan_cm_bss_peer_delete_rsp((*(iface)).vdev, (*(resp)).status);
        __qdf_mem_free(((resp) as *mut core::ffi::c_void));
        return;
    }
    wlan_vdev_mlme_sm_deliver_evt((*(iface)).vdev, (((26 as i32)) as u32), (((8u64)) as u16), ((resp) as *mut core::ffi::c_void));
}

// source line 2982
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_delete_peer_mlo(mut psoc: *mut wlan_objmgr_psoc, mut macaddr: *mut u8) {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    peer = wlan_objmgr_get_peer_by_mac(psoc, macaddr, (((8 as i32)) as u32));
    if !(peer).is_null() {
        wlan_mlo_link_peer_delete(peer);
        wlan_objmgr_peer_release_ref(peer, (((8 as i32)) as u32));
    }
}

// source line 2995
unsafe extern "C" fn wma_delete_peer_on_vdev_stop(mut wma: *mut t_wma_handle, mut vdev_id: u8) -> u32 {
    let mut vdev_stop_type: u32 = 0 as u32;
    let mut vdev_stop_resp: *mut del_bss_resp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut del_bss_resp);
    let mut iface: *mut wma_txrx_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
    let mut status: u32 = 0 as u32;
    let mut bssid: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut r#type: u8 = 0 as u8;
    '__lbl_free_params: {
        iface = (((((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))) as *mut wma_txrx_node);
        status = wlan_vdev_get_bss_peer_mac((*(iface)).vdev, (((&raw mut (bssid))) as *mut qdf_mac_addr));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get bssid\0".as_ptr()) as *const u8), ((b"wma_delete_peer_on_vdev_stop\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        status = mlme_get_vdev_stop_type((*(iface)).vdev, (((&raw mut (vdev_stop_type))) as *mut u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get wma req msg type for vdev id %d\0".as_ptr()) as *const u8), ((b"wma_delete_peer_on_vdev_stop\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            return (((4 as i32)) as u32);
        }
        wma_delete_peer_mlo((*(wma)).psoc, (((&raw mut (bssid).bytes)) as *mut u8));
        vdev_stop_resp = ((__qdf_mem_malloc((8u64), ((b"wma_delete_peer_on_vdev_stop\0".as_ptr()) as *const u8), (((3019 as i32)) as u32))) as *mut del_bss_resp);
        if (!(!(vdev_stop_resp).is_null())) {
            return (((2 as i32)) as u32);
        }
        if ((vdev_stop_type) == ((((4174 as i32)) as u32))) {
            status = wma_remove_peer(wma, (((&raw mut (bssid).bytes)) as *mut u8), vdev_id, ((1 as i32)) != 0);
            if (((0 as u32)) != (status)) {
                break '__lbl_free_params;
            }
            (*(vdev_stop_resp)).status = status;
            (*(vdev_stop_resp)).vdev_id = vdev_id;
            wma_send_vdev_down_req(wma, vdev_stop_resp);
        } else {
            if ((((vdev_stop_type) == ((((4135 as i32)) as u32)))) || (((vdev_stop_type) == ((((4173 as i32)) as u32))))) {
                if (((*(iface)).r#type) == ((((2 as i32)) as u32))) {
                    wma_get_cca_stats(wma, vdev_id);
                }
                if ((vdev_stop_type) == ((((4135 as i32)) as u32))) {
                    r#type = (((5 as i32)) as u8);
                } else {
                    r#type = (((4 as i32)) as u8);
                }
                (*(vdev_stop_resp)).vdev_id = vdev_id;
                (*(vdev_stop_resp)).status = status;
                status = ((wma_remove_bss_peer(wma, ((vdev_id) as u32), vdev_stop_resp, r#type)) as u32);
                if (status) != 0 {
                    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Del bss failed vdev:%d\0".as_ptr()) as *const u8), ((b"wma_delete_peer_on_vdev_stop\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                    wma_send_vdev_down_req(wma, vdev_stop_resp);
                    return status;
                }
                if wmi_service_enabled((((*(wma)).wmi_handle) as *mut wmi_unified), (((110 as i32)) as u32)) {
                    return status;
                }
                wma_send_vdev_down_req(wma, vdev_stop_resp);
            }
        }
        return status;
    } // label: free_params
    __qdf_mem_free(((vdev_stop_resp) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 3069
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_send_bss_peer_delete_req(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"cm_send_bss_peer_delete_req\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    if (!(!(wma).is_null())) {
        return (((4 as i32)) as u32);
    }
    if ((wlan_vdev_mlme_is_init_state(vdev)) == ((0 as u32))) {
        wma_remove_bss_peer_on_failure(wma, vdev_id);
        return (0 as u32);
    }
    return wma_delete_peer_on_vdev_stop(wma, vdev_id);
}

// source line 3086
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __wma_handle_vdev_stop_rsp(mut resp_event: *mut vdev_stop_response) -> u32 {
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"__wma_handle_vdev_stop_rsp\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    let mut iface: *mut wma_txrx_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
    let mut status: u32 = 0 as u32;
    let mut bssid: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut mode: u32 = 0 as u32;
    if (!(!(wma).is_null())) {
        return (((4 as i32)) as u32);
    }
    if ((cds_get_conparam()) == ((((4 as i32)) as u32))) {
        return (0 as u32);
    }
    iface = (((((*(wma)).interfaces).wrapping_offset(((*(resp_event)).vdev_id) as isize))) as *mut wma_txrx_node);
    (*(iface)).is_waiting_for_key = ((0 as i32)) != 0;
    if ((*(iface)).rmfEnabled) != 0 {
        (*(iface)).rmfEnabled = (0 as u8);
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Reset rmfEnabled for vdev %d\0".as_ptr()) as *const u8), (((*(resp_event)).vdev_id) as i32));
    }
    mode = wlan_vdev_mlme_get_opmode((*(iface)).vdev);
    if ((((mode) == ((0 as u32)))) || (((mode) == ((((2 as i32)) as u32))))) {
        status = wlan_vdev_get_bss_peer_mac((*(iface)).vdev, (((&raw mut (bssid))) as *mut qdf_mac_addr));
        if (((0 as u32)) != (status)) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"Failed to get bssid, peer might have got deleted already\0".as_ptr()) as *const u8));
            return wlan_cm_bss_peer_delete_rsp((*(iface)).vdev, status);
        }
        return wlan_cm_bss_peer_delete_ind((*(iface)).vdev, (((&raw mut (bssid))) as *mut qdf_mac_addr));
    } else {
        if ((mode) == ((((1 as i32)) as u32))) {
            wlan_son_deliver_vdev_stop((*(iface)).vdev);
        }
    }
    return wma_delete_peer_on_vdev_stop(wma, (*(resp_event)).vdev_id);
}

// source line 3140
unsafe extern "C" fn wma_handle_vdev_stop_rsp(mut wma: *mut t_wma_handle, mut resp_event: *mut vdev_stop_response) -> u32 {
    let mut iface: *mut wma_txrx_node = (((((*(wma)).interfaces).wrapping_offset(((*(resp_event)).vdev_id) as isize))) as *mut wma_txrx_node);
    return wlan_vdev_mlme_sm_deliver_evt((*(iface)).vdev, (((14 as i32)) as u32), (((1u64)) as u16), ((resp_event) as *mut core::ffi::c_void));
}

// source line 3151
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_vdev_stop_resp_handler(mut vdev_mlme: *mut vdev_mlme_obj, mut rsp: *mut vdev_stop_response) -> u32 {
    let mut wma: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut iface: *mut wma_txrx_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
    let mut status: u32 = (((16 as i32)) as u32);
    wma = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_vdev_stop_resp_handler\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma).is_null())) {
        return status;
    }
    iface = (((((*(wma)).interfaces).wrapping_offset((((*((*(vdev_mlme)).vdev)).vdev_objmgr).vdev_id) as isize))) as *mut wma_txrx_node);
    if (((((*(rsp)).vdev_id) as i32)) >= ((((*(wma)).max_bssid) as i32))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev_id %d from FW\0".as_ptr()) as *const u8), ((b"wma_vdev_stop_resp_handler\0".as_ptr()) as *const u8), (((*(rsp)).vdev_id) as i32));
        return (((4 as i32)) as u32);
    }
    status = wma_handle_vdev_stop_rsp(wma, rsp);
    return status;
}

// source line 3174
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_cleanup_vdev(mut vdev: *mut wlan_objmgr_vdev) {
    let mut wma_handle: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"wma_cleanup_vdev\0".as_ptr()) as *const u8));
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    let mut vdev_mlme: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    if (!(!(soc).is_null())) {
        return;
    }
    wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_cleanup_vdev\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma_handle).is_null())) {
        return;
    }
    if (!(!(((*((*(wma_handle)).interfaces).wrapping_offset((vdev_id) as isize))).vdev).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"wma_cleanup_vdev\0".as_ptr()) as *const u8));
        return;
    }
    vdev_mlme = wlan_vdev_mlme_get_cmpt_obj(vdev);
    if (!(!(vdev_mlme).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get vdev mlme obj for vdev id %d\0".as_ptr()) as *const u8), ((b"wma_cleanup_vdev\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return;
    }
    wma_cdp_vdev_detach(((soc) as *mut cdp_soc_t), wma_handle, vdev_id);
    wlan_objmgr_vdev_release_ref(vdev, (((8 as i32)) as u32));
    ((*((*(wma_handle)).interfaces).wrapping_offset((vdev_id) as isize))).vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    ((*((*(wma_handle)).interfaces).wrapping_offset((vdev_id) as isize))).vdev_active = ((0 as i32)) != 0;
}

// source line 3205
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_vdev_self_peer_create(mut vdev_mlme: *mut vdev_mlme_obj) -> u32 {
    let mut obj_peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut status: u32 = (0 as u32);
    let mut vdev: *mut wlan_objmgr_vdev = (*(vdev_mlme)).vdev;
    let mut wma_handle: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut peer_vdev_id: u8 = 0 as u8;
    let mut self_peer_macaddr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_vdev_self_peer_create\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma_handle).is_null())) {
        return (((16 as i32)) as u32);
    }
    if mlme_vdev_uses_self_peer((((((*(vdev_mlme)).mgmt).generic).r#type) as u32), (((((*(vdev_mlme)).mgmt).generic).subtype) as u32)) {
        status = wma_create_peer(wma_handle, (((&raw mut ((*(vdev)).vdev_mlme).macaddr)) as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut tAddStaParams), (0 as u32), wlan_vdev_get_id(vdev), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), ((0 as i32)) != 0);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to create peer %d\0".as_ptr()) as *const u8), ((b"wma_vdev_self_peer_create\0".as_ptr()) as *const u8), status);
        }
    } else {
        if (((((((((*(vdev_mlme)).mgmt).generic).r#type) as i32)) == ((2 as i32)))) || ((((((((*(vdev_mlme)).mgmt).generic).r#type) as i32)) == ((5 as i32))))) {
            if (!(qdf_is_macaddr_zero((((((((&raw mut ((*(vdev)).vdev_mlme).mldaddr)) as *mut u8)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)))) {
                self_peer_macaddr = (((&raw mut ((*(vdev)).vdev_mlme).mldaddr)) as *mut u8);
            } else {
                self_peer_macaddr = (((&raw mut ((*(vdev)).vdev_mlme).macaddr)) as *mut u8);
            }
            if wma_objmgr_peer_exist(wma_handle, self_peer_macaddr, (((&raw mut (peer_vdev_id))) as *mut u8)) {
                return (0 as u32);
            }
            obj_peer = wma_create_objmgr_peer(wma_handle, wlan_vdev_get_id(vdev), self_peer_macaddr, (0 as u32), (((&raw mut ((*(vdev)).vdev_mlme).macaddr)) as *mut u8));
            if (!(!(obj_peer).is_null())) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to create obj mgr peer for self\0".as_ptr()) as *const u8), ((b"wma_vdev_self_peer_create\0".as_ptr()) as *const u8));
                status = (((4 as i32)) as u32);
            }
        }
    }
    return status;
}

// source line 3283
unsafe extern "C" fn wma_set_vdev_latency_level_param(mut wma_handle: *mut t_wma_handle, mut mac: *mut mac_context, mut vdev_id: u8) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut multi_client_ll_ini_support: bool = false;
    let mut multi_client_ll_caps: bool = false;
    let mut latency_flags: u32 = 0 as u32;
    static mut ll: [u32; 4] = unsafe { { let mut __init: [u32; 4] = core::mem::zeroed();
__init[0] = (((100 as i32)) as u32);
__init[1] = (((60 as i32)) as u32);
__init[2] = (((40 as i32)) as u32);
__init[3] = (((20 as i32)) as u32);
__init } };
    let mut ul_latency: u32 = 0 as u32;
    let mut dl_latency: u32 = 0 as u32;
    let mut ul_dl_latency: u32 = 0 as u32;
    let mut default_latency_level: u8 = 0 as u8;
    let mut setparam: [dev_set_param; 10] = core::mem::zeroed::<[dev_set_param; 10]>();
    let mut index: u8 = (0 as u8);
    multi_client_ll_ini_support = ((*((*(mac)).mlme_cfg)).wlm_config).multi_client_ll_support;
    multi_client_ll_caps = wlan_mlme_get_wlm_multi_client_ll_caps((*(mac)).psoc);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"INI support: %d, fw capability:%d\0".as_ptr()) as *const u8), ((multi_client_ll_ini_support) as i32), ((multi_client_ll_caps) as i32));
    if (!((((((multi_client_ll_ini_support) as i32)) != 0) && ((((multi_client_ll_caps) as i32)) != 0)))) {
        return status;
    }
    status = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((181 as i32)) as u32), ((multi_client_ll_ini_support) as u32), { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((10 as i32)) as u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to configure low latency feature\0".as_ptr()) as *const u8), ((b"wma_set_vdev_latency_level_param\0".as_ptr()) as *const u8));
        return status;
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Setting vdev params for latency level flags\0".as_ptr()) as *const u8));
    latency_flags = (*((((&raw mut ((*((*(mac)).mlme_cfg)).wlm_config).latency_flags)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    status = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((172 as i32)) as u32), latency_flags, { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((10 as i32)) as u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to configure normal latency feature\0".as_ptr()) as *const u8), ((b"wma_set_vdev_latency_level_param\0".as_ptr()) as *const u8));
        return status;
    }
    latency_flags = (*((((&raw mut ((*((*(mac)).mlme_cfg)).wlm_config).latency_flags)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
    status = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((173 as i32)) as u32), latency_flags, { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((10 as i32)) as u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to configure xr latency feature\0".as_ptr()) as *const u8), ((b"wma_set_vdev_latency_level_param\0".as_ptr()) as *const u8));
        return status;
    }
    latency_flags = (*((((&raw mut ((*((*(mac)).mlme_cfg)).wlm_config).latency_flags)) as *mut u32)).wrapping_offset(((2 as i32)) as isize));
    status = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((174 as i32)) as u32), latency_flags, { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((10 as i32)) as u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to configure low latency feature\0".as_ptr()) as *const u8), ((b"wma_set_vdev_latency_level_param\0".as_ptr()) as *const u8));
        return status;
    }
    latency_flags = (*((((&raw mut ((*((*(mac)).mlme_cfg)).wlm_config).latency_flags)) as *mut u32)).wrapping_offset(((3 as i32)) as isize));
    status = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((175 as i32)) as u32), latency_flags, { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((10 as i32)) as u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to configure ultra low latency feature\0".as_ptr()) as *const u8), ((b"wma_set_vdev_latency_level_param\0".as_ptr()) as *const u8));
        return status;
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Setting vdev params for Latency level UL/DL flags\0".as_ptr()) as *const u8));
    dl_latency = (*((((&raw mut (ll))) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    ul_latency = (*((((&raw mut (ll))) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
    ul_dl_latency = ((((dl_latency) << (((16 as i32)) as u32))) | (ul_latency));
    status = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((176 as i32)) as u32), ul_dl_latency, { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((10 as i32)) as u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to configure normal latency ul dl flag\0".as_ptr()) as *const u8), ((b"wma_set_vdev_latency_level_param\0".as_ptr()) as *const u8));
        return status;
    }
    dl_latency = (*((((&raw mut (ll))) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
    ul_latency = (*((((&raw mut (ll))) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
    ul_dl_latency = ((((dl_latency) << (((16 as i32)) as u32))) | (ul_latency));
    status = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((177 as i32)) as u32), ul_dl_latency, { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((10 as i32)) as u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to configure normal latency ul dl flag\0".as_ptr()) as *const u8), ((b"wma_set_vdev_latency_level_param\0".as_ptr()) as *const u8));
        return status;
    }
    dl_latency = (*((((&raw mut (ll))) as *mut u32)).wrapping_offset(((2 as i32)) as isize));
    ul_latency = (*((((&raw mut (ll))) as *mut u32)).wrapping_offset(((2 as i32)) as isize));
    ul_dl_latency = ((((dl_latency) << (((16 as i32)) as u32))) | (ul_latency));
    status = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((178 as i32)) as u32), ul_dl_latency, { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((10 as i32)) as u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to configure normal latency ul dl flag\0".as_ptr()) as *const u8), ((b"wma_set_vdev_latency_level_param\0".as_ptr()) as *const u8));
        return status;
    }
    dl_latency = (*((((&raw mut (ll))) as *mut u32)).wrapping_offset(((3 as i32)) as isize));
    ul_latency = (*((((&raw mut (ll))) as *mut u32)).wrapping_offset(((3 as i32)) as isize));
    ul_dl_latency = ((((dl_latency) << (((16 as i32)) as u32))) | (ul_latency));
    status = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((179 as i32)) as u32), ul_dl_latency, { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((10 as i32)) as u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to configure normal latency ul dl flag\0".as_ptr()) as *const u8), ((b"wma_set_vdev_latency_level_param\0".as_ptr()) as *const u8));
        return status;
    }
    default_latency_level = ((*((*(mac)).mlme_cfg)).wlm_config).latency_level;
    status = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((180 as i32)) as u32), ((default_latency_level) as u32), { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((10 as i32)) as u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to configure low latency feature\0".as_ptr()) as *const u8), ((b"wma_set_vdev_latency_level_param\0".as_ptr()) as *const u8));
        return status;
    }
    status = wma_send_multi_pdev_vdev_set_params((((1 as i32)) as u32), vdev_id, (((&raw mut (setparam))) as *mut dev_set_param), index);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to configure vdev latency level params\0".as_ptr()) as *const u8), ((b"wma_set_vdev_latency_level_param\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 3448
unsafe extern "C" fn wma_get_keep_sta_alive_method(mut psoc: *mut wlan_objmgr_psoc, mut method: *mut u32) {
    let mut status: u32 = 0 as u32;
    let mut val: u32 = 0 as u32;
    status = ucfg_mlme_get_sta_keepalive_method(psoc, (((&raw mut (val))) as *mut u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get ini config for keep sta alive method\0".as_ptr()) as *const u8), ((b"wma_get_keep_sta_alive_method\0".as_ptr()) as *const u8));
        (*(method)) = (((1 as i32)) as u32);
        return;
    }
    __qdf_trace_noop_ret((((54 as i32)) as u32), ((b"ini_val: %u\0".as_ptr()) as *const u8), val);
    match ((val) as i128) {
        2 => '__kf_sw_1: {
            (*(method)) = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            (*(method)) = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            (*(method)) = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
    }
}

// source line 3475
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_post_vdev_create_setup(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut mcc_adapt_sch: bool = false;
    let mut ret: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    let mut qos_aggr: *mut wlan_mlme_qos = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_qos);
    let mut vdev_mlme: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    let mut wma_handle: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut enable_sifs_burst: u8 = 0 as u8;
    let mut sta_keep_alive: u32 = 0 as u32;
    let mut uc_mode: u32 = 0 as u32;
    let mut mcbc_mode: u32 = 0 as u32;
    '__lbl_end: {
        status = (0 as u32);
        mac = ((__cds_get_context((((53 as i32)) as u32), ((b"wma_post_vdev_create_setup\0".as_ptr()) as *const u8))) as *mut mac_context);
        mcc_adapt_sch = ((0 as i32)) != 0;
        enable_sifs_burst = (0 as u8);
        if (!(!(mac).is_null())) {
            return (((16 as i32)) as u32);
        }
        wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_post_vdev_create_setup\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
        if (!(!(wma_handle).is_null())) {
            return (((16 as i32)) as u32);
        }
        if ((wlan_objmgr_vdev_try_get_ref(vdev, (((8 as i32)) as u32))) != ((0 as u32))) {
            return (((16 as i32)) as u32);
        }
        vdev_id = wlan_vdev_get_id(vdev);
        ((*((*(wma_handle)).interfaces).wrapping_offset((vdev_id) as isize))).vdev = vdev;
        ((*((*(wma_handle)).interfaces).wrapping_offset((vdev_id) as isize))).vdev_active = ((1 as i32)) != 0;
        vdev_mlme = wlan_vdev_mlme_get_cmpt_obj(vdev);
        if (!(!(vdev_mlme).is_null())) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get vdev mlme obj!\0".as_ptr()) as *const u8), ((b"wma_post_vdev_create_setup\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        wma_vdev_update_pause_bitmap(vdev_id, (0 as u16));
        ((*((*(wma_handle)).interfaces).wrapping_offset((vdev_id) as isize))).r#type = (((((*(vdev_mlme)).mgmt).generic).r#type) as u32);
        ((*((*(wma_handle)).interfaces).wrapping_offset((vdev_id) as isize))).sub_type = (((((*(vdev_mlme)).mgmt).generic).subtype) as u32);
        wma_get_keep_sta_alive_method((*(mac)).psoc, (((&raw mut (sta_keep_alive))) as *mut u32));
        qos_aggr = (((&raw mut (*((*(mac)).mlme_cfg)).qos_mlme_params)) as *mut wlan_mlme_qos);
        if (((((((*(vdev_mlme)).mgmt).generic).r#type) as i32)) == ((2 as i32))) {
            wma_set_sta_keep_alive(wma_handle, vdev_id, sta_keep_alive, ((*((*(mac)).mlme_cfg)).sta).sta_keep_alive_period, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8));
            if wmi_service_enabled((((*(wma_handle)).wmi_handle) as *mut wmi_unified), (((106 as i32)) as u32)) {
                wma_set_sta_sa_query_param(wma_handle, vdev_id);
            }
            status = wma_set_sw_retry_threshold(qos_aggr);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to set sw retry threshold (status = %d)\0".as_ptr()) as *const u8), ((b"wma_post_vdev_create_setup\0".as_ptr()) as *const u8), status);
            }
            status = wma_set_sw_retry_threshold_per_ac(((wma_handle) as *mut core::ffi::c_void), vdev_id, qos_aggr);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to set sw retry threshold per ac(status = %d)\0".as_ptr()) as *const u8), ((b"wma_post_vdev_create_setup\0".as_ptr()) as *const u8), status);
            }
        }
        status = wma_vdev_create_set_param(vdev);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to setup Vdev create set param for vdev: %d\0".as_ptr()) as *const u8), ((b"wma_post_vdev_create_setup\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            return status;
        }
        if ((policy_mgr_get_dynamic_mcc_adaptive_sch((*(mac)).psoc, (((&raw mut (mcc_adapt_sch))) as *mut bool))) == ((0 as u32))) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"setting ini value for WNI_CFG_ENABLE_MCC_ADAPTIVE_SCHED: %d\0".as_ptr()) as *const u8), ((mcc_adapt_sch) as i32));
            ret = wma_set_enable_disable_mcc_adaptive_scheduler(((mcc_adapt_sch) as u32));
            if (((0 as u32)) != (ret)) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set WNI_CFG_ENABLE_MCC_ADAPTIVE_SCHED\0".as_ptr()) as *const u8), ((b"wma_post_vdev_create_setup\0".as_ptr()) as *const u8));
            }
        } else {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get value for WNI_CFG_ENABLE_MCC_ADAPTIVE_SCHED, leaving unchanged\0".as_ptr()) as *const u8), ((b"wma_post_vdev_create_setup\0".as_ptr()) as *const u8));
        }
        if (((((((((((*(vdev_mlme)).mgmt).generic).r#type) as i32)) == ((2 as i32)))) && ((((ucfg_pmo_is_apf_enabled((*(wma_handle)).psoc)) as i32)) != 0))) && ((!(ucfg_pmo_is_configure_apf_per_screen_state((*(wma_handle)).psoc))))) {
            uc_mode = wma_get_fw_active_apf_mode((*(wma_handle)).active_uc_apf_mode);
            mcbc_mode = wma_get_fw_active_apf_mode((*(wma_handle)).active_mc_bc_apf_mode);
            __qdf_trace_noop((((54 as i32)) as u32), ((b"Configuring Active APF Mode UC:%d MC/BC:%d for vdev %u\0".as_ptr()) as *const u8), uc_mode, mcbc_mode, ((vdev_id) as i32));
            ret = wmi_unified_set_active_apf_mode_cmd((((*(wma_handle)).wmi_handle) as *mut wmi_unified), vdev_id, uc_mode, mcbc_mode);
            if (((0 as u32)) != (ret)) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to configure active APF mode\0".as_ptr()) as *const u8), ((b"wma_post_vdev_create_setup\0".as_ptr()) as *const u8));
            }
        }
        if (((((((((*(vdev_mlme)).mgmt).generic).r#type) as i32)) == ((2 as i32)))) && ((((((((*(vdev_mlme)).mgmt).generic).subtype) as i32)) == ((0 as i32))))) {
            wma_set_vdev_latency_level_param(wma_handle, mac, vdev_id);
        }
        let __kf_sw_s_1: usize = match (((((((*(vdev_mlme)).mgmt).generic).r#type) as i32)) as i128) {
            1 => 0,
            2 => 1,
            5 => 2,
            6 => 3,
            4 => 4,
            9 => 5,
            _ => 6,
        };
        '__kf_sw_1: {
            if __kf_sw_s_1 <= 0 {
                if (((((((*(vdev_mlme)).mgmt).generic).subtype) as i32)) != ((1 as i32))) {
                    break '__kf_sw_1;
                }
            }
            if __kf_sw_s_1 <= 5 {
                status = ucfg_get_enable_sifs_burst((*(wma_handle)).psoc, (((&raw mut (enable_sifs_burst))) as *mut u8));
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get sifs burst value, use default\0".as_ptr()) as *const u8), ((b"wma_post_vdev_create_setup\0".as_ptr()) as *const u8));
                }
                status = wma_vdev_set_param((((*(wma_handle)).wmi_handle) as *mut wmi_unified), ((vdev_id) as u32), (((48 as i32)) as u32), ((enable_sifs_burst) as u32));
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WMI_PDEV_PARAM_BURST_ENABLE set failed %d\0".as_ptr()) as *const u8), ((b"wma_post_vdev_create_setup\0".as_ptr()) as *const u8), status);
                }
                break '__kf_sw_1;
            }
            if __kf_sw_s_1 <= 6 {
                break '__kf_sw_1;
            }
        }
        wma_vdev_set_data_tx_callback(vdev);
        return (0 as u32);
    } // label: end
    wma_cleanup_vdev(vdev);
    return (((16 as i32)) as u32);
    0 as u32
}

// source line 3622
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_vdev_set_data_tx_callback(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut vdev_id: u8 = 0 as u8;
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"wma_vdev_set_data_tx_callback\0".as_ptr()) as *const u8));
    let mut wma_handle: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_vdev_set_data_tx_callback\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (((((!(!(vdev).is_null()))) || ((!(!(wma_handle).is_null()))))) || ((!(!(soc).is_null())))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null vdev, wma_handle or soc\0".as_ptr()) as *const u8), ((b"wma_vdev_set_data_tx_callback\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    vdev_id = wlan_vdev_get_id(vdev);
    cdp_data_tx_cb_set(((soc) as *mut cdp_soc_t), vdev_id, Some(wma_data_tx_ack_comp_hdlr), ((wma_handle) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 3641
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_get_bcn_rate_code(mut rate: u16) -> u32 {
    match ((((rate) as i32)) as i128) {
        10 => '__kf_sw_1: {
            return (((67 as i32)) as u32);
        },
        20 => '__kf_sw_1: {
            return (((66 as i32)) as u32);
        },
        55 => '__kf_sw_1: {
            return (((65 as i32)) as u32);
        },
        110 => '__kf_sw_1: {
            return (((64 as i32)) as u32);
        },
        60 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        90 => '__kf_sw_1: {
            return (((7 as i32)) as u32);
        },
        120 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        180 => '__kf_sw_1: {
            return (((6 as i32)) as u32);
        },
        240 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        360 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        480 => '__kf_sw_1: {
            return (0 as u32);
        },
        540 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (((67 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 3696
unsafe extern "C" fn wma_update_beacon_tx_rate_code(mut mlme_obj: *mut vdev_mlme_obj) {
}

// source line 3701
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_vdev_pre_start(mut vdev_id: u8, mut restart: bool) -> u32 {
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_vdev_pre_start\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    let mut intr: *mut wma_txrx_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
    let mut mac_ctx: *mut mac_context = ((__cds_get_context((((53 as i32)) as u32), ((b"wma_vdev_pre_start\0".as_ptr()) as *const u8))) as *mut mac_context);
    let mut ini_cfg: *mut wlan_mlme_nss_chains = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_nss_chains);
    let mut mlme_obj: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut des_chan: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut status: u32 = 0 as u32;
    let mut btc_chain_mode: u32 = 0 as u32;
    let mut qos_aggr: *mut wlan_mlme_qos = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_qos);
    let mut amsdu_val: u8 = 0 as u8;
    if (((!(!(wma).is_null()))) || ((!(!(mac_ctx).is_null())))) {
        return (((16 as i32)) as u32);
    }
    intr = (*(wma)).interfaces;
    if (!(!(intr).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid interface\0".as_ptr()) as *const u8), ((b"wma_vdev_pre_start\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if ((((vdev_id) as i32)) >= ((6 as i32))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev id\0".as_ptr()) as *const u8), ((b"wma_vdev_pre_start\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    vdev = ((*(intr).wrapping_offset((vdev_id) as isize))).vdev;
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev\0".as_ptr()) as *const u8), ((b"wma_vdev_pre_start\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    mlme_obj = wlan_vdev_mlme_get_cmpt_obj(vdev);
    if (!(!(mlme_obj).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev component object is NULL\0".as_ptr()) as *const u8), ((b"wma_vdev_pre_start\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    des_chan = ((*(vdev)).vdev_mlme).des_chan;
    ini_cfg = mlme_get_ini_vdev_config(vdev);
    if (!(!(ini_cfg).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nss chain ini config NULL\0".as_ptr()) as *const u8), ((b"wma_vdev_pre_start\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*((((&raw mut ((((*(intr).wrapping_offset((vdev_id) as isize))).config).gtx_info).gtxRTMask)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (((32896 as i32)) as u32);
    (*((((&raw mut ((((*(intr).wrapping_offset((vdev_id) as isize))).config).gtx_info).gtxRTMask)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (((524800 as i32)) as u32);
    ((((*(intr).wrapping_offset((vdev_id) as isize))).config).gtx_info).gtxUsrcfg = ((*((*(mac_ctx)).mlme_cfg)).sta).tgt_gtx_usr_cfg;
    ((((*(intr).wrapping_offset((vdev_id) as isize))).config).gtx_info).gtxPERThreshold = (((3 as i32)) as u32);
    ((((*(intr).wrapping_offset((vdev_id) as isize))).config).gtx_info).gtxPERMargin = (((2 as i32)) as u32);
    ((((*(intr).wrapping_offset((vdev_id) as isize))).config).gtx_info).gtxTPCstep = (((1 as i32)) as u32);
    ((((*(intr).wrapping_offset((vdev_id) as isize))).config).gtx_info).gtxTPCMin = (0 as u32);
    ((((*(intr).wrapping_offset((vdev_id) as isize))).config).gtx_info).gtxBWMask = (((15 as i32)) as u32);
    ((*(intr).wrapping_offset((vdev_id) as isize))).chan_width = (*(des_chan)).ch_width;
    ((*(intr).wrapping_offset((vdev_id) as isize))).ch_freq = (((*(des_chan)).ch_freq) as u32);
    if (((((((4 as i32)) as u32)) != (cds_get_conparam()))) && ((((utils_is_dfs_chan_for_freq((*(wma)).pdev, (((*(des_chan)).ch_freq) as u32))) as i32)) != 0)) {
        (((*(mlme_obj)).mgmt).generic).disable_hw_ack = ((1 as i32)) != 0;
    }
    if ((((*(mlme_obj)).mgmt).rate_info).bcn_tx_rate) != 0 {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"beacon tx rate [%u * 100 Kbps]\0".as_ptr()) as *const u8), (((*(mlme_obj)).mgmt).rate_info).bcn_tx_rate);
        (((*(mlme_obj)).mgmt).rate_info).bcn_tx_rate = wma_get_bcn_rate_code((((((*(mlme_obj)).mgmt).rate_info).bcn_tx_rate) as u16));
        wma_update_beacon_tx_rate_code(mlme_obj);
    }
    if (!(restart)) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"vdev_id: %d, unpausing tx_ll_queue at VDEV_START\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        cdp_fc_vdev_unpause(((__cds_get_context((((71 as i32)) as u32), ((b"wma_vdev_pre_start\0".as_ptr()) as *const u8))) as *mut cdp_soc_t), vdev_id, (4294967295 as u32), (0 as u32));
        wma_vdev_update_pause_bitmap(vdev_id, (0 as u16));
    }
    if ((((((*(wma)).dynamic_nss_chains_support) as i32)) != 0) && ((!(restart)))) {
        wma_vdev_nss_chain_params_send(vdev_id, ini_cfg);
    }
    status = ucfg_coex_psoc_get_btc_chain_mode((*(wma)).psoc, (((&raw mut (btc_chain_mode))) as *mut u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get btc chain mode\0".as_ptr()) as *const u8), ((b"wma_vdev_pre_start\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if ((btc_chain_mode) != ((((255 as i32)) as u32))) {
        status = ucfg_coex_send_btc_chain_mode(vdev, btc_chain_mode);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send btc chain mode %d\0".as_ptr()) as *const u8), ((b"wma_vdev_pre_start\0".as_ptr()) as *const u8), btc_chain_mode);
            return (((16 as i32)) as u32);
        }
    }
    qos_aggr = (((&raw mut (*((*(mac_ctx)).mlme_cfg)).qos_mlme_params)) as *mut wlan_mlme_qos);
    status = wma_set_tx_rx_aggr_size(vdev_id, (*(qos_aggr)).tx_aggregation_size, (*(qos_aggr)).rx_aggregation_size, (0 as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to set aggregation sizes(status = %d)\0".as_ptr()) as *const u8), ((b"wma_vdev_pre_start\0".as_ptr()) as *const u8), status);
    }
    if (*(mac_ctx)).is_usr_cfg_amsdu_enabled {
        status = wlan_mlme_get_max_amsdu_num((*(wma)).psoc, (((&raw mut (amsdu_val))) as *mut u8));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get amsdu aggr.size(status = %d)\0".as_ptr()) as *const u8), ((b"wma_vdev_pre_start\0".as_ptr()) as *const u8), status);
        } else {
            status = wma_set_tx_rx_aggr_size(vdev_id, ((amsdu_val) as u32), ((amsdu_val) as u32), (((1 as i32)) as u32));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to set amsdu aggr.size(status = %d)\0".as_ptr()) as *const u8), ((b"wma_vdev_pre_start\0".as_ptr()) as *const u8), status);
            }
        }
    }
    if (((((((*(mlme_obj)).mgmt).generic).r#type) as i32)) == ((2 as i32))) {
        status = wma_set_tx_rx_aggr_size_per_ac(((wma) as *mut core::ffi::c_void), vdev_id, qos_aggr, (0 as u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to set aggr size per ac(status = %d)\0".as_ptr()) as *const u8), ((b"wma_vdev_pre_start\0".as_ptr()) as *const u8), status);
        }
    }
    return (0 as u32);
}

// source line 3863
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_peer_assoc_conf_handler(mut handle: *mut core::ffi::c_void, mut cmd_param_info: *mut u8, mut len: u32) -> i32 {
    let mut wma: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut param_buf: *mut WMI_PEER_ASSOC_CONF_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_PEER_ASSOC_CONF_EVENTID_param_tlvs);
    let mut event: *mut wmi_peer_assoc_conf_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_peer_assoc_conf_event_fixed_param);
    let mut req_msg: *mut wma_target_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_target_req);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut val: cdp_config_param_t = core::mem::zeroed::<cdp_config_param_t>();
    let mut macaddr: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    let mut status: i32 = 0 as i32;
    let mut params: *mut tAddStaParams = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tAddStaParams);
    '__lbl_free_req_msg: {
        wma = ((handle) as *mut t_wma_handle);
        status = (0 as i32);
        param_buf = ((cmd_param_info) as *mut WMI_PEER_ASSOC_CONF_EVENTID_param_tlvs);
        if (!(!(param_buf).is_null())) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid peer assoc conf event buffer\0".as_ptr()) as *const u8), ((b"wma_peer_assoc_conf_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        event = (*(param_buf)).fixed_param;
        if (!(!(event).is_null())) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid peer assoc conf event buffer\0".as_ptr()) as *const u8), ((b"wma_peer_assoc_conf_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        {
            (*((((&raw mut (macaddr))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut (*(event)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) & ((((255 as i32)) as u32)))) as u8);
            (*((((&raw mut (macaddr))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (*(event)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
            (*((((&raw mut (macaddr))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut (*(event)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
            (*((((&raw mut (macaddr))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut (*(event)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
            (*((((&raw mut (macaddr))) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((*((((&raw mut (*(event)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr47to32) & ((((255 as i32)) as u32)))) as u8);
            (*((((&raw mut (macaddr))) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((((((*((((&raw mut (*(event)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr47to32) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        }
        __qdf_trace_noop((((54 as i32)) as u32), ((b"peer assoc conf for vdev:%d mac=%pM\0".as_ptr()) as *const u8), (*(event)).vdev_id, (((&raw mut (macaddr))) as *mut u8));
        req_msg = wma_find_req(wma, (((*(event)).vdev_id) as u8), (((1 as i32)) as u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr));
        if (!(!(req_msg).is_null())) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to lookup request message for vdev %d\0".as_ptr()) as *const u8), ((b"wma_peer_assoc_conf_handler\0".as_ptr()) as *const u8), (*(event)).vdev_id);
            return ((22 as i32)).wrapping_neg();
        }
        qdf_mc_timer_stop((((&raw mut (*(req_msg)).event_timeout)) as *mut qdf_mc_timer_s));
        if (((*(req_msg)).msg_type) == ((((4129 as i32)) as u32))) {
            params = (((*(req_msg)).user_data) as *mut tAddStaParams);
            if (!(!(params).is_null())) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: add STA params is NULL for vdev %d\0".as_ptr()) as *const u8), ((b"wma_peer_assoc_conf_handler\0".as_ptr()) as *const u8), (*(event)).vdev_id);
                status = ((22 as i32)).wrapping_neg();
                break '__lbl_free_req_msg;
            }
            vdev = ((*((*(wma)).interfaces).wrapping_offset(((*(event)).vdev_id) as isize))).vdev;
            if ((!(vdev).is_null()) && (((wlan_vdev_mlme_get_opmode(vdev)) == ((((17 as i32)) as u32))))) {
                __qdf_trace_noop((((54 as i32)) as u32), ((b"Set peer_assoc state for passthru peer\0".as_ptr()) as *const u8));
                (val).cdp_peer_param_assoc_done = (((1 as i32)) as u8);
                cdp_txrx_set_peer_param(((__cds_get_context((((71 as i32)) as u32), ((b"wma_peer_assoc_conf_handler\0".as_ptr()) as *const u8))) as *mut cdp_soc_t), (((*(event)).vdev_id) as u8), (((&raw mut (macaddr))) as *mut u8), (((9 as i32)) as u32), val);
            }
            (*(params)).status = (*(event)).status;
            __qdf_trace_noop((((54 as i32)) as u32), ((b"Send ADD_STA_RSP: statype %d vdev_id %d aid %d bssid %pM status %d\0".as_ptr()) as *const u8), (((*(params)).staType) as i32), (((*(params)).smesessionId) as i32), (((*(params)).assocId) as i32), (((&raw mut (*(params)).bssId)) as *mut u8), (*(params)).status);
            wma_send_msg_high_priority(wma, (((4130 as i32)) as u16), ((params) as *mut core::ffi::c_void), (0 as u32));
        } else {
            if (((*(req_msg)).msg_type) == ((((4133 as i32)) as u32))) {
                wma_send_add_bss_resp(wma, (((*(event)).vdev_id) as u8), (*(event)).status);
            } else {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unhandled request message type: %d\0".as_ptr()) as *const u8), ((b"wma_peer_assoc_conf_handler\0".as_ptr()) as *const u8), (*(req_msg)).msg_type);
            }
        }
    } // label: free_req_msg
    qdf_mc_timer_destroy((((&raw mut (*(req_msg)).event_timeout)) as *mut qdf_mc_timer_s));
    __qdf_mem_free(((req_msg) as *mut core::ffi::c_void));
    return status;
    0 as i32
}

// source line 3943
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_peer_create_confirm_handler(mut handle: *mut core::ffi::c_void, mut evt_param_info: *mut u8, mut len: u32) -> i32 {
    let mut wma: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut peer_create_rsp: *mut wmi_peer_create_conf_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_peer_create_conf_event_fixed_param);
    let mut param_buf: *mut WMI_PEER_CREATE_CONF_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_PEER_CREATE_CONF_EVENTID_param_tlvs);
    let mut req_msg: *mut wma_target_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_target_req);
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut rsp_data: *mut peer_create_rsp_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_create_rsp_params);
    let mut dp_soc: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut peer_mac: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut status: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut req_msg_type: u8 = 0 as u8;
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut peer_info: cdp_peer_setup_info = core::mem::zeroed::<cdp_peer_setup_info>();
    let mut add_sta: *mut tAddStaParams = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tAddStaParams);
    '__lbl_fail: {
        wma = ((handle) as *mut t_wma_handle);
        req_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_target_req);
        mac = ((__cds_get_context((((53 as i32)) as u32), ((b"wma_peer_create_confirm_handler\0".as_ptr()) as *const u8))) as *mut mac_context);
        dp_soc = __cds_get_context((((71 as i32)) as u32), ((b"wma_peer_create_confirm_handler\0".as_ptr()) as *const u8));
        status = (((16 as i32)) as u32);
        ret = ((22 as i32)).wrapping_neg();
        peer_info = { let mut __init: cdp_peer_setup_info = core::mem::zeroed();
__init.mld_peer_mac = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
__init };
        param_buf = ((evt_param_info) as *mut WMI_PEER_CREATE_CONF_EVENTID_param_tlvs);
        if (!(!(param_buf).is_null())) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid peer create conf evt buffer\0".as_ptr()) as *const u8), ((b"wma_peer_create_confirm_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        peer_create_rsp = (*(param_buf)).fixed_param;
        {
            (*((((&raw mut (peer_mac).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut (*(peer_create_rsp)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) & ((((255 as i32)) as u32)))) as u8);
            (*((((&raw mut (peer_mac).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (*(peer_create_rsp)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
            (*((((&raw mut (peer_mac).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut (*(peer_create_rsp)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
            (*((((&raw mut (peer_mac).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut (*(peer_create_rsp)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
            (*((((&raw mut (peer_mac).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((*((((&raw mut (*(peer_create_rsp)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr47to32) & ((((255 as i32)) as u32)))) as u8);
            (*((((&raw mut (peer_mac).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((((((*((((&raw mut (*(peer_create_rsp)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr47to32) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        }
        if (((((((qdf_is_macaddr_zero((((((&raw mut (peer_mac))) as *mut qdf_mac_addr)) as *const qdf_mac_addr))) as i32)) != 0) || ((((qdf_is_macaddr_broadcast((((((&raw mut (peer_mac))) as *mut qdf_mac_addr)) as *const qdf_mac_addr))) as i32)) != 0))) || ((((qdf_is_macaddr_group((((&raw mut (peer_mac))) as *mut qdf_mac_addr))) as i32)) != 0)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid bssid\0".as_ptr()) as *const u8), ((b"wma_peer_create_confirm_handler\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        __qdf_trace_noop((((54 as i32)) as u32), ((b"vdev:%d Peer create confirm for bssid: %pM\0".as_ptr()) as *const u8), (*(peer_create_rsp)).vdev_id, (((&raw mut (peer_mac).bytes)) as *mut u8));
        req_msg = wma_find_remove_req_msgtype(wma, (((*(peer_create_rsp)).vdev_id) as u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr), (((4549 as i32)) as u32));
        if (!(!(req_msg).is_null())) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"vdev:%d Failed to lookup peer create request msg\0".as_ptr()) as *const u8), (*(peer_create_rsp)).vdev_id);
            return ((22 as i32)).wrapping_neg();
        }
        rsp_data = (((*(req_msg)).user_data) as *mut peer_create_rsp_params);
        req_msg_type = (*(req_msg)).r#type;
        qdf_mc_timer_stop((((&raw mut (*(req_msg)).event_timeout)) as *mut qdf_mc_timer_s));
        qdf_mc_timer_destroy((((&raw mut (*(req_msg)).event_timeout)) as *mut qdf_mc_timer_s));
        match ((((req_msg_type) as i32)) as i128) {
            10 | 12 => '__kf_sw_1: {
                __qdf_mem_free(((rsp_data) as *mut core::ffi::c_void));
                __qdf_mem_free(((req_msg) as *mut core::ffi::c_void));
                wma_pasn_handle_peer_create_conf(wma, (((&raw mut (peer_mac))) as *mut qdf_mac_addr), req_msg_type, (*(peer_create_rsp)).status, (((*(peer_create_rsp)).vdev_id) as u8));
                wma_release_wakelock((((&raw mut (*(wma)).wmi_cmd_rsp_wake_lock)) as *mut qdf_wake_lock));
                return (0 as i32);
            },
            15 => '__kf_sw_1: {
                wma_send_msg_high_priority(wma, (((4130 as i32)) as u16), ((rsp_data) as *mut core::ffi::c_void), (0 as u32));
                __qdf_mem_free(((req_msg) as *mut core::ffi::c_void));
                wma_release_wakelock((((&raw mut (*(wma)).wmi_cmd_rsp_wake_lock)) as *mut qdf_wake_lock));
                return (0 as i32);
            },
            18 => '__kf_sw_1: {
                {
                    add_sta = ((rsp_data) as *mut tAddStaParams);
                    (*(add_sta)).status = (((if ((*(peer_create_rsp)).status) != 0 { (16 as i32) } else { (0 as i32) })) as u32);
                    __qdf_mem_free(((req_msg) as *mut core::ffi::c_void));
                    wma_release_wakelock((((&raw mut (*(wma)).wmi_cmd_rsp_wake_lock)) as *mut qdf_wake_lock));
                    wma_passthru_handle_peer_create_conf(wma, add_sta);
                    return (0 as i32);
                }
            },
            _ => {}
        }
        __qdf_mem_free(((rsp_data) as *mut core::ffi::c_void));
        __qdf_mem_free(((req_msg) as *mut core::ffi::c_void));
        wma_release_wakelock((((&raw mut (*(wma)).wmi_cmd_rsp_wake_lock)) as *mut qdf_wake_lock));
        if (!(((*(peer_create_rsp)).status) != 0)) {
            if (!(!(dp_soc).is_null())) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DP SOC context is NULL\0".as_ptr()) as *const u8), ((b"wma_peer_create_confirm_handler\0".as_ptr()) as *const u8));
                break '__lbl_fail;
            }
            peer = wlan_objmgr_get_peer_by_mac((*(wma)).psoc, (((&raw mut (peer_mac).bytes)) as *mut u8), (((8 as i32)) as u32));
            if (!(!(peer).is_null())) {
                status = (((16 as i32)) as u32);
                break '__lbl_fail;
            }
            wma_peer_setup_fill_info((*(wma)).psoc, peer, (((&raw mut (peer_info))) as *mut cdp_peer_setup_info));
            wma_peer_tbl_trans_add_entry(peer, ((1 as i32)) != 0, (((&raw mut (peer_info))) as *mut cdp_peer_setup_info));
            wma_cdp_peer_setup(((dp_soc) as *mut cdp_soc_t), (((*(peer_create_rsp)).vdev_id) as u8), peer, (((&raw mut (peer_info))) as *mut cdp_peer_setup_info));
            wlan_objmgr_peer_release_ref(peer, (((8 as i32)) as u32));
            status = (0 as u32);
            ret = (0 as i32);
        }
    } // label: fail
    if (((0 as u32)) != (status)) {
        wma_remove_peer(wma, (((&raw mut (peer_mac).bytes)) as *mut u8), (((*(peer_create_rsp)).vdev_id) as u8), ((if (((*(peer_create_rsp)).status) > ((0 as u32))) { (1 as i32) } else { (0 as i32) })) != 0);
    }
    if !(mac).is_null() {
        lim_send_peer_create_resp(mac, (((*(peer_create_rsp)).vdev_id) as u8), status, (((&raw mut (peer_mac).bytes)) as *mut u8));
    }
    return ret;
    0 as i32
}

// source line 4090
unsafe extern "C" fn wma_cdp_cp_peer_del_response(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac: *mut u8, mut vdev_id: u8) {
}

// source line 4104
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_peer_delete_handler(mut handle: *mut core::ffi::c_void, mut cmd_param_info: *mut u8, mut len: u32) -> i32 {
    let mut wma: *mut t_wma_handle = ((handle) as *mut t_wma_handle);
    let mut param_buf: *mut WMI_PEER_DELETE_RESP_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_PEER_DELETE_RESP_EVENTID_param_tlvs);
    let mut event: *mut wmi_peer_delete_cmd_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_peer_delete_cmd_fixed_param);
    let mut req_msg: *mut wma_target_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_target_req);
    let mut del_sta: *mut tDeleteStaParams = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tDeleteStaParams);
    let mut macaddr: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    let mut peer_mac: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut status: i32 = (0 as i32);
    let mut mac: *mut mac_context = ((__cds_get_context((((53 as i32)) as u32), ((b"wma_peer_delete_handler\0".as_ptr()) as *const u8))) as *mut mac_context);
    let mut data: *mut del_sta_self_rsp_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut del_sta_self_rsp_params);
    if (!(!(mac).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mac context is null\0".as_ptr()) as *const u8), ((b"wma_peer_delete_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    param_buf = ((cmd_param_info) as *mut WMI_PEER_DELETE_RESP_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev delete event buffer\0".as_ptr()) as *const u8), ((b"wma_peer_delete_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    event = (((*(param_buf)).fixed_param) as *mut wmi_peer_delete_cmd_fixed_param);
    if (!(!(event).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev delete event buffer\0".as_ptr()) as *const u8), ((b"wma_peer_delete_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    {
        (*((((&raw mut (macaddr))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((*((((&raw mut (*(event)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut (macaddr))) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (((((((*((((&raw mut (*(event)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut (macaddr))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (((((((*((((&raw mut (*(event)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut (macaddr))) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (((((((*((((&raw mut (*(event)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut (macaddr))) as *mut u8)).wrapping_offset(((4 as i32)) as isize)) = (((((*((((&raw mut (*(event)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr47to32) & ((((255 as i32)) as u32)))) as u8);
        (*((((&raw mut (macaddr))) as *mut u8)).wrapping_offset(((5 as i32)) as isize)) = (((((((*((((&raw mut (*(event)).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr47to32) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Peer Delete Response, vdev %d Peer %pM\0".as_ptr()) as *const u8), (*(event)).vdev_id, (((&raw mut (macaddr))) as *mut u8));
    wlan_roam_debug_log((((*(event)).vdev_id) as u8), (((3 as i32)) as u8), (((65535 as i32)) as u16), (((((&raw mut (macaddr))) as *mut u8)) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32), (0 as u32));
    qdf_mem_copy((((((&raw mut (peer_mac).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (macaddr))) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    req_msg = wma_find_remove_req_msgtype(wma, (((*(event)).vdev_id) as u8), (((&raw mut (peer_mac))) as *mut qdf_mac_addr), (((4131 as i32)) as u32));
    if (!(!(req_msg).is_null())) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Peer Delete response is not handled\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wma_release_wakelock((((&raw mut (*(wma)).wmi_cmd_rsp_wake_lock)) as *mut qdf_wake_lock));
    qdf_mc_timer_stop((((&raw mut (*(req_msg)).event_timeout)) as *mut qdf_mc_timer_s));
    qdf_mc_timer_destroy((((&raw mut (*(req_msg)).event_timeout)) as *mut qdf_mc_timer_s));
    match (((((*(req_msg)).r#type) as i32)) as i128) {
        2 => '__kf_sw_1: {
            del_sta = (((*(req_msg)).user_data) as *mut tDeleteStaParams);
            if ((*(del_sta)).respReqd) != 0 {
                __qdf_trace_noop((((54 as i32)) as u32), ((b"Sending peer del rsp to umac\0".as_ptr()) as *const u8));
                wma_send_msg_high_priority(wma, (((4132 as i32)) as u16), ((del_sta) as *mut core::ffi::c_void), (0 as u32));
            } else {
                __qdf_mem_free(((del_sta) as *mut core::ffi::c_void));
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            data = (((*(req_msg)).user_data) as *mut del_sta_self_rsp_params);
            __qdf_trace_noop((((54 as i32)) as u32), ((b"Calling vdev detach handler\0".as_ptr()) as *const u8));
            wma_handle_vdev_detach(wma, (*(data)).self_sta_param);
            mlme_vdev_self_peer_delete_resp((*(data)).self_sta_param);
            __qdf_mem_free(((data) as *mut core::ffi::c_void));
            break '__kf_sw_1;
        },
        4 | 5 => '__kf_sw_1: {
            wma_send_vdev_down_req(wma, (((*(req_msg)).user_data) as *mut del_bss_resp));
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"wma delete peer completed vdev %d\0".as_ptr()) as *const u8), (((*(req_msg)).vdev_id) as i32));
            lim_cm_send_connect_rsp(mac, (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_session), (((*(req_msg)).user_data) as *mut cm_vdev_join_req), (((14 as i32)) as u32), (((16 as i32)) as u32), (0 as u32), ((0 as i32)) != 0);
            cm_free_join_req((((*(req_msg)).user_data) as *mut cm_vdev_join_req));
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            wma_pasn_peer_delete_handler((*(wma)).psoc, (((&raw mut (macaddr))) as *mut u8), (((*(event)).vdev_id) as u8), (*(req_msg)).user_data);
            break '__kf_sw_1;
        },
        14 => '__kf_sw_1: {
            wma_send_msg_high_priority(wma, (((4132 as i32)) as u16), (*(req_msg)).user_data, (0 as u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    wma_cdp_cp_peer_del_response((*(wma)).psoc, (((&raw mut (macaddr))) as *mut u8), (((*(event)).vdev_id) as u8));
    __qdf_mem_free(((req_msg) as *mut core::ffi::c_void));
    return status;
}

// source line 4204
unsafe extern "C" fn wma_trigger_recovery_assert_on_fw_timeout(mut wma_msg: u16, mut reason: u32) {
    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s timed out, triggering recovery\0".as_ptr()) as *const u8), ((b"wma_trigger_recovery_assert_on_fw_timeout\0".as_ptr()) as *const u8), mac_trace_get_wma_msg_string(wma_msg));
    __qdf_trigger_self_recovery((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), reason, ((b"wma_trigger_recovery_assert_on_fw_timeout\0".as_ptr()) as *const u8), (((4209 as i32)) as u32));
}

// source line 4212
#[inline(always)]
unsafe extern "C" fn wma_crash_on_fw_timeout(mut crash_enabled: bool) -> bool {
    if cds_is_driver_recovering() {
        return ((0 as i32)) != 0;
    }
    if cds_is_fw_down() {
        return ((0 as i32)) != 0;
    }
    if cds_is_driver_unloading() {
        return ((0 as i32)) != 0;
    }
    return crash_enabled;
}

// source line 4234
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_hold_req_timer(mut data: *mut core::ffi::c_void) {
    let mut wma: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut tgt_req: *mut wma_target_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_target_req);
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut status: u32 = 0 as u32;
    let mut params: *mut tAddStaParams = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tAddStaParams);
    let mut params__1: *mut tDeleteStaParams = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tDeleteStaParams);
    let mut del_sta: *mut del_sta_self_rsp_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut del_sta_self_rsp_params);
    let mut params__2: *mut del_bss_resp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut del_bss_resp);
    let mut params__3: *mut sir_set_hw_mode_resp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sir_set_hw_mode_resp);
    let mut resp: *mut sir_dual_mac_config_resp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sir_dual_mac_config_resp);
    let mut peer_create_rsp: *mut peer_create_rsp_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_create_rsp_params);
    let mut peer_mac: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    let mut peer_create_rsp__4: *mut peer_create_rsp_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_create_rsp_params);
    let mut peer_mac__5: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    let mut pAddStaParams: *mut tAddStaParams = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tAddStaParams);
    let mut add_sta: *mut tAddStaParams = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tAddStaParams);
    '__lbl_timer_destroy: {
        tgt_req = ((data) as *mut wma_target_req);
        mac = ((__cds_get_context((((53 as i32)) as u32), ((b"wma_hold_req_timer\0".as_ptr()) as *const u8))) as *mut mac_context);
        wma = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_hold_req_timer\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
        if (!(!(wma).is_null())) {
            return;
        }
        status = wma_find_req_on_timer_expiry(wma, tgt_req);
        if (((0 as u32)) != (status)) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"Failed to lookup request message - %pK\0".as_ptr()) as *const u8), tgt_req);
            return;
        }
        qdf_trace_msg((((54 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: request %d is timed out for vdev_id - %d\0".as_ptr()) as *const u8), ((b"wma_hold_req_timer\0".as_ptr()) as *const u8), (*(tgt_req)).msg_type, (((*(tgt_req)).vdev_id) as i32));
        if (((*(tgt_req)).msg_type) == ((((4129 as i32)) as u32))) {
            params = (((*(tgt_req)).user_data) as *mut tAddStaParams);
            (*(params)).status = (((15 as i32)) as u32);
            qdf_trace_msg((((54 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: WMA_ADD_STA_REQ timed out\0".as_ptr()) as *const u8), ((b"wma_hold_req_timer\0".as_ptr()) as *const u8));
            __qdf_trace_noop((((54 as i32)) as u32), ((b"Sending add sta rsp to umac (mac:%pM, status:%d)\0".as_ptr()) as *const u8), (((&raw mut (*(params)).staMac)) as *mut u8), (*(params)).status);
            if wma_crash_on_fw_timeout((*(wma)).fw_timeout_crash) {
                wma_trigger_recovery_assert_on_fw_timeout((((4129 as i32)) as u16), (((11 as i32)) as u32));
            }
            wma_send_msg_high_priority(wma, (((4130 as i32)) as u16), ((params) as *mut core::ffi::c_void), (0 as u32));
        } else {
            if (((*(tgt_req)).msg_type) == ((((4133 as i32)) as u32))) {
                qdf_trace_msg((((54 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: WMA_ADD_BSS_REQ timed out\0".as_ptr()) as *const u8), ((b"wma_hold_req_timer\0".as_ptr()) as *const u8));
                __qdf_trace_noop((((54 as i32)) as u32), ((b"Sending add bss rsp to umac (vdev %d, status:%d)\0".as_ptr()) as *const u8), (((*(tgt_req)).vdev_id) as i32), (15 as i32));
                if wma_crash_on_fw_timeout((*(wma)).fw_timeout_crash) {
                    wma_trigger_recovery_assert_on_fw_timeout((((4133 as i32)) as u16), (((12 as i32)) as u32));
                }
                wma_send_add_bss_resp(wma, (*(tgt_req)).vdev_id, (((15 as i32)) as u32));
            } else {
                if (((((*(tgt_req)).msg_type) == ((((4131 as i32)) as u32)))) && ((((((((*(tgt_req)).r#type) as i32)) == ((2 as i32)))) || ((((((*(tgt_req)).r#type) as i32)) == ((14 as i32))))))) {
                    params__1 = (((*(tgt_req)).user_data) as *mut tDeleteStaParams);
                    (*(params__1)).status = (((15 as i32)) as u32);
                    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WMA_DEL_STA_REQ timed out for rsp type %d\0".as_ptr()) as *const u8), ((b"wma_hold_req_timer\0".as_ptr()) as *const u8), (((*(tgt_req)).r#type) as i32));
                    __qdf_trace_noop((((54 as i32)) as u32), ((b"Sending del sta rsp to umac (mac:%pM, status:%d)\0".as_ptr()) as *const u8), (((&raw mut (*(params__1)).staMac)) as *mut u8), (*(params__1)).status);
                    if wma_crash_on_fw_timeout((*(wma)).fw_timeout_crash) {
                        wma_trigger_recovery_assert_on_fw_timeout((((4131 as i32)) as u16), (((2 as i32)) as u32));
                    }
                    wma_send_msg_high_priority(wma, (((4132 as i32)) as u16), ((params__1) as *mut core::ffi::c_void), (0 as u32));
                } else {
                    if (((((*(tgt_req)).msg_type) == ((((4131 as i32)) as u32)))) && ((((((*(tgt_req)).r#type) as i32)) == ((3 as i32))))) {
                        del_sta = (((*(tgt_req)).user_data) as *mut del_sta_self_rsp_params);
                        (*((*(del_sta)).self_sta_param)).status = (((15 as i32)) as u32);
                        qdf_trace_msg((((54 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: wma delete sta p2p request timed out\0".as_ptr()) as *const u8), ((b"wma_hold_req_timer\0".as_ptr()) as *const u8));
                        if wma_crash_on_fw_timeout((*(wma)).fw_timeout_crash) {
                            wma_trigger_recovery_assert_on_fw_timeout((((4131 as i32)) as u16), (((2 as i32)) as u32));
                        }
                        wma_handle_vdev_detach(wma, (*(del_sta)).self_sta_param);
                        mlme_vdev_self_peer_delete_resp((*(del_sta)).self_sta_param);
                        __qdf_mem_free((*(tgt_req)).user_data);
                    } else {
                        if (((((*(tgt_req)).msg_type) == ((((4131 as i32)) as u32)))) && ((((((((*(tgt_req)).r#type) as i32)) == ((4 as i32)))) || ((((((*(tgt_req)).r#type) as i32)) == ((5 as i32))))))) {
                            params__2 = (((*(tgt_req)).user_data) as *mut del_bss_resp);
                            (*(params__2)).status = (((15 as i32)) as u32);
                            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wma delete peer for del bss req timed out\0".as_ptr()) as *const u8), ((b"wma_hold_req_timer\0".as_ptr()) as *const u8));
                            if wma_crash_on_fw_timeout((*(wma)).fw_timeout_crash) {
                                wma_trigger_recovery_assert_on_fw_timeout((((4131 as i32)) as u16), (((2 as i32)) as u32));
                            }
                            wma_send_vdev_down_req(wma, params__2);
                        } else {
                            if (((((*(tgt_req)).msg_type) == ((((4131 as i32)) as u32)))) && ((((((*(tgt_req)).r#type) as i32)) == ((9 as i32))))) {
                                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wma delete peer timed out vdev %d\0".as_ptr()) as *const u8), ((b"wma_hold_req_timer\0".as_ptr()) as *const u8), (((*(tgt_req)).vdev_id) as i32));
                                if wma_crash_on_fw_timeout((*(wma)).fw_timeout_crash) {
                                    wma_trigger_recovery_assert_on_fw_timeout((((4131 as i32)) as u16), (((2 as i32)) as u32));
                                }
                                if (!(!(mac).is_null())) {
                                    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mac: Null Pointer Error\0".as_ptr()) as *const u8), ((b"wma_hold_req_timer\0".as_ptr()) as *const u8));
                                    break '__lbl_timer_destroy;
                                }
                                lim_cm_send_connect_rsp(mac, (core::ptr::null_mut::<core::ffi::c_void>() as *mut pe_session), (((*(tgt_req)).user_data) as *mut cm_vdev_join_req), (((14 as i32)) as u32), (((16 as i32)) as u32), (0 as u32), ((0 as i32)) != 0);
                                cm_free_join_req((((*(tgt_req)).user_data) as *mut cm_vdev_join_req));
                            } else {
                                if (((((*(tgt_req)).msg_type) == ((((4457 as i32)) as u32)))) && ((((((*(tgt_req)).r#type) as i32)) == ((6 as i32))))) {
                                    params__3 = ((__qdf_mem_malloc((44u64), ((b"wma_hold_req_timer\0".as_ptr()) as *const u8), (((4351 as i32)) as u32))) as *mut sir_set_hw_mode_resp);
                                    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: set hw mode req timed out\0".as_ptr()) as *const u8), ((b"wma_hold_req_timer\0".as_ptr()) as *const u8));
                                    if wma_crash_on_fw_timeout((*(wma)).fw_timeout_crash) {
                                        wma_trigger_recovery_assert_on_fw_timeout((((4457 as i32)) as u16), (((13 as i32)) as u32));
                                    }
                                    if (!(!(params__3).is_null())) {
                                        break '__lbl_timer_destroy;
                                    }
                                    (*(params__3)).status = (((2 as i32)) as u32);
                                    (*(params__3)).cfgd_hw_mode_index = (0 as u32);
                                    (*(params__3)).num_vdev_mac_entries = (0 as u32);
                                    wma_send_msg_high_priority(wma, (((4458 as i32)) as u16), ((params__3) as *mut core::ffi::c_void), (0 as u32));
                                } else {
                                    if (((((*(tgt_req)).msg_type) == ((((4282 as i32)) as u32)))) && ((((((*(tgt_req)).r#type) as i32)) == ((7 as i32))))) {
                                        resp = ((__qdf_mem_malloc((4u64), ((b"wma_hold_req_timer\0".as_ptr()) as *const u8), (((4370 as i32)) as u32))) as *mut sir_dual_mac_config_resp);
                                        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: set dual mac config timeout\0".as_ptr()) as *const u8), ((b"wma_hold_req_timer\0".as_ptr()) as *const u8));
                                        if wma_crash_on_fw_timeout((*(wma)).fw_timeout_crash) {
                                            wma_trigger_recovery_assert_on_fw_timeout((((4282 as i32)) as u16), (((14 as i32)) as u32));
                                        }
                                        if (!(!(resp).is_null())) {
                                            break '__lbl_timer_destroy;
                                        }
                                        (*(resp)).status = (((2 as i32)) as u32);
                                        wma_send_msg_high_priority(wma, (((4283 as i32)) as u16), ((resp) as *mut core::ffi::c_void), (0 as u32));
                                    } else {
                                        if (((((*(tgt_req)).msg_type) == ((((4549 as i32)) as u32)))) && ((((((*(tgt_req)).r#type) as i32)) == ((8 as i32))))) {
                                            if wma_crash_on_fw_timeout((*(wma)).fw_timeout_crash) {
                                                wma_trigger_recovery_assert_on_fw_timeout((((8 as i32)) as u16), (((8000 as i32)) as u32));
                                            }
                                            peer_create_rsp = (((*(tgt_req)).user_data) as *mut peer_create_rsp_params);
                                            peer_mac = (((&raw mut (*(peer_create_rsp)).peer_mac)) as *mut qdf_mac_addr);
                                            wma_remove_peer(wma, (((&raw mut (*(peer_mac)).bytes)) as *mut u8), (*(tgt_req)).vdev_id, ((0 as i32)) != 0);
                                            if (!(!(mac).is_null())) {
                                                __qdf_mem_free((*(tgt_req)).user_data);
                                                break '__lbl_timer_destroy;
                                            }
                                            lim_send_peer_create_resp(mac, (*(tgt_req)).vdev_id, (((15 as i32)) as u32), (((*(tgt_req)).user_data) as *mut u8));
                                            __qdf_mem_free((*(tgt_req)).user_data);
                                        } else {
                                            if (((((*(tgt_req)).msg_type) == ((((4549 as i32)) as u32)))) && ((((((*(tgt_req)).r#type) as i32)) == ((10 as i32))))) {
                                                if wma_crash_on_fw_timeout((*(wma)).fw_timeout_crash) {
                                                    wma_trigger_recovery_assert_on_fw_timeout((((8 as i32)) as u16), (((8000 as i32)) as u32));
                                                }
                                                peer_create_rsp__4 = (((*(tgt_req)).user_data) as *mut peer_create_rsp_params);
                                                peer_mac__5 = (((&raw mut (*(peer_create_rsp__4)).peer_mac)) as *mut qdf_mac_addr);
                                                wma_pasn_handle_peer_create_conf(wma, peer_mac__5, (*(tgt_req)).r#type, (((15 as i32)) as u32), (*(tgt_req)).vdev_id);
                                                __qdf_mem_free((*(tgt_req)).user_data);
                                            } else {
                                                if (((((*(tgt_req)).msg_type) == ((((4551 as i32)) as u32)))) && ((((((*(tgt_req)).r#type) as i32)) == ((11 as i32))))) {
                                                    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PASN Peer delete all resp not received. vdev:%d\0".as_ptr()) as *const u8), ((b"wma_hold_req_timer\0".as_ptr()) as *const u8), (((*(tgt_req)).vdev_id) as i32));
                                                    if wma_crash_on_fw_timeout((*(wma)).fw_timeout_crash) {
                                                        wma_trigger_recovery_assert_on_fw_timeout((((11 as i32)) as u16), (((8000 as i32)) as u32));
                                                    }
                                                    wma_resume_vdev_delete(wma, (*(tgt_req)).vdev_id);
                                                } else {
                                                    if (((((*(tgt_req)).msg_type) == ((((4549 as i32)) as u32)))) && ((((((*(tgt_req)).r#type) as i32)) == ((15 as i32))))) {
                                                        pAddStaParams = (((*(tgt_req)).user_data) as *mut tAddStaParams);
                                                        if wma_crash_on_fw_timeout((*(wma)).fw_timeout_crash) {
                                                            wma_trigger_recovery_assert_on_fw_timeout((((15 as i32)) as u16), (((8000 as i32)) as u32));
                                                        }
                                                        if (!(!(pAddStaParams).is_null())) {
                                                            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev:%d msg_type:%d req_type: %d Invalid target request user data\0".as_ptr()) as *const u8), ((b"wma_hold_req_timer\0".as_ptr()) as *const u8), (((*(tgt_req)).vdev_id) as i32), (*(tgt_req)).msg_type, (((*(tgt_req)).r#type) as i32));
                                                            break '__lbl_timer_destroy;
                                                        }
                                                        lim_send_sme_tdls_add_sta_rsp(mac, (*(tgt_req)).vdev_id, (((&raw mut (*(pAddStaParams)).staMac)) as *mut u8), (*(pAddStaParams)).updateSta, (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDphHashNode), (((16 as i32)) as u8));
                                                        __qdf_mem_free((*(tgt_req)).user_data);
                                                    } else {
                                                        if (((((*(tgt_req)).msg_type) == ((((4549 as i32)) as u32)))) && ((((((*(tgt_req)).r#type) as i32)) == ((18 as i32))))) {
                                                            add_sta = (((*(tgt_req)).user_data) as *mut tAddStaParams);
                                                            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WMA_PASSTHRU_PEER_CREATE_RESPONSE timed out for vdev_id %d\0".as_ptr()) as *const u8), ((b"wma_hold_req_timer\0".as_ptr()) as *const u8), (((*(tgt_req)).vdev_id) as i32));
                                                            if wma_crash_on_fw_timeout((*(wma)).fw_timeout_crash) {
                                                                wma_trigger_recovery_assert_on_fw_timeout((((18 as i32)) as u16), (((8000 as i32)) as u32));
                                                            }
                                                            if (!(!(add_sta).is_null())) {
                                                                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev:%d msg_type:%d req_type: %d Invalid target request user data\0".as_ptr()) as *const u8), ((b"wma_hold_req_timer\0".as_ptr()) as *const u8), (((*(tgt_req)).vdev_id) as i32), (*(tgt_req)).msg_type, (((*(tgt_req)).r#type) as i32));
                                                                break '__lbl_timer_destroy;
                                                            }
                                                            (*(add_sta)).status = (((15 as i32)) as u32);
                                                            wma_send_msg_high_priority(wma, (((4130 as i32)) as u16), ((add_sta) as *mut core::ffi::c_void), (0 as u32));
                                                        } else {
                                                            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unhandled timeout for msg_type:%d and type:%d\0".as_ptr()) as *const u8), ((b"wma_hold_req_timer\0".as_ptr()) as *const u8), (*(tgt_req)).msg_type, (((*(tgt_req)).r#type) as i32));
                                                            {
                                                                {
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    } // label: timer_destroy
    qdf_mc_timer_destroy((((&raw mut (*(tgt_req)).event_timeout)) as *mut qdf_mc_timer_s));
    __qdf_mem_free(((tgt_req) as *mut core::ffi::c_void));
}

// source line 4505
unsafe extern "C" fn wma_adjust_req_timeout(mut wma: *mut t_wma_handle, mut vdev_id: u8, mut msg_type: u32, mut r#type: u8, mut timeout: u32) -> u32 {
    let mut op_mode: u32 = 0 as u32;
    let mut roam_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    op_mode = wlan_get_opmode_from_vdev_id((*(wma)).pdev, vdev_id);
    if ((((((op_mode) == ((((1 as i32)) as u32)))) && (((msg_type) == ((((4129 as i32)) as u32)))))) && (((((r#type) as i32)) == ((1 as i32))))) {
        roam_vdev = wlan_objmgr_pdev_get_roam_vdev((*(wma)).pdev, (((8 as i32)) as u32));
        if !(roam_vdev).is_null() {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"Roam active adjust peer assoc conf timeout to %d ms from %d ms\0".as_ptr()) as *const u8), ((timeout).wrapping_add((((7000 as i32)) as u32))), timeout);
            { let __old = timeout; let __nv = __old.wrapping_add((((7000 as i32)) as u32)); timeout = __nv; __nv };
            wlan_objmgr_vdev_release_ref(roam_vdev, (((8 as i32)) as u32));
        }
    }
    return timeout;
}

// source line 4545
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_fill_hold_req(mut wma: *mut t_wma_handle, mut vdev_id: u8, mut msg_type: u32, mut r#type: u8, mut mac_addr: *mut u8, mut params: *mut core::ffi::c_void, mut timeout: u32) -> *mut wma_target_req {
    let mut req: *mut wma_target_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_target_req);
    let mut status: u32 = 0 as u32;
    req = ((__qdf_mem_malloc((184u64), ((b"wma_fill_hold_req\0".as_ptr()) as *const u8), (((4554 as i32)) as u32))) as *mut wma_target_req);
    if (!(!(req).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_target_req);
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"vdev_id %d msg %d type %d timeout %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), msg_type, ((r#type) as i32), timeout);
    qdf_spin_lock_bh((((&raw mut (*(wma)).wma_hold_req_q_lock)) as *mut qdf_spinlock), ((b"wma_fill_hold_req\0".as_ptr()) as *const u8));
    (*(req)).vdev_id = vdev_id;
    (*(req)).msg_type = msg_type;
    (*(req)).r#type = r#type;
    (*(req)).user_data = params;
    if !(mac_addr).is_null() {
        qdf_mem_copy((((((&raw mut ((*(req)).addr).bytes)) as *mut u8)) as *mut core::ffi::c_void), ((mac_addr) as *const core::ffi::c_void), (((6 as i32)) as u32));
    }
    status = qdf_list_insert_back((((&raw mut (*(wma)).wma_hold_req_queue)) as *mut qdf_list_s), (((&raw mut (*(req)).node)) as *mut list_head));
    if (((0 as u32)) != (status)) {
        qdf_spin_unlock_bh((((&raw mut (*(wma)).wma_hold_req_q_lock)) as *mut qdf_spinlock));
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed add request in queue\0".as_ptr()) as *const u8), ((b"wma_fill_hold_req\0".as_ptr()) as *const u8));
        __qdf_mem_free(((req) as *mut core::ffi::c_void));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_target_req);
    }
    qdf_spin_unlock_bh((((&raw mut (*(wma)).wma_hold_req_q_lock)) as *mut qdf_spinlock));
    timeout = wma_adjust_req_timeout(wma, vdev_id, msg_type, r#type, timeout);
    qdf_mc_timer_init((((&raw mut (*(req)).event_timeout)) as *mut qdf_mc_timer_s), (0 as u32), Some(wma_hold_req_timer), ((req) as *mut core::ffi::c_void));
    qdf_mc_timer_start((((&raw mut (*(req)).event_timeout)) as *mut qdf_mc_timer_s), timeout);
    return req;
}

// source line 4585
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_remove_peer_req(mut wma: *mut t_wma_handle, mut vdev_id: u8, mut r#type: u8, mut peer_addr: *mut qdf_mac_addr) {
    let mut req_msg: *mut wma_target_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_target_req);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Remove req for vdev: %d type: %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((r#type) as i32));
    req_msg = wma_find_req(wma, vdev_id, r#type, peer_addr);
    if (!(!(req_msg).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target req not found for vdev: %d type: %d\0".as_ptr()) as *const u8), ((b"wma_remove_peer_req\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((r#type) as i32));
        return;
    }
    qdf_mc_timer_stop((((&raw mut (*(req_msg)).event_timeout)) as *mut qdf_mc_timer_s));
    qdf_mc_timer_destroy((((&raw mut (*(req_msg)).event_timeout)) as *mut qdf_mc_timer_s));
    __qdf_mem_free(((req_msg) as *mut core::ffi::c_void));
}

// source line 4611
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_remove_req(mut wma: *mut t_wma_handle, mut vdev_id: u8, mut r#type: u8) {
    let mut req_msg: *mut wma_target_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_target_req);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Remove req for vdev: %d type: %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((r#type) as i32));
    req_msg = wma_find_req(wma, vdev_id, r#type, (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr));
    if (!(!(req_msg).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: target req not found for vdev: %d type: %d\0".as_ptr()) as *const u8), ((b"wma_remove_req\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((r#type) as i32));
        return;
    }
    qdf_mc_timer_stop((((&raw mut (*(req_msg)).event_timeout)) as *mut qdf_mc_timer_s));
    qdf_mc_timer_destroy((((&raw mut (*(req_msg)).event_timeout)) as *mut qdf_mc_timer_s));
    __qdf_mem_free(((req_msg) as *mut core::ffi::c_void));
}

// source line 4651
unsafe extern "C" fn wma_vdev_set_bss_params(mut wma: *mut t_wma_handle, mut vdev_id: i32, mut beaconInterval: u16, mut dtimPeriod: u8, mut shortSlotTimeSupported: u8, mut llbCoexist: u8, mut maxTxPower: i8) -> u32 {
    let mut slot_time: u32 = 0 as u32;
    let mut intr: *mut wma_txrx_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
    let mut setparam: [dev_set_param; 5] = core::mem::zeroed::<[dev_set_param; 5]>();
    let mut index: u8 = 0 as u8;
    let mut prot_mode: u32 = 0 as u32;
    let mut keep_alive_period: u32 = 0 as u32;
    let mut keep_alive_method: u32 = 0 as u32;
    let mut ret: u32 = 0 as u32;
    '__lbl_error: {
        intr = (*(wma)).interfaces;
        index = (0 as u8);
        ret = (((16 as i32)) as u32);
        ret = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((3 as i32)) as u32), ((beaconInterval) as u32), { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((5 as i32)) as u8));
        if (((0 as u32)) != (ret)) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"failed to send wmi_vdev_param_beacon_interval to fw\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        ret = wmi_unified_vdev_set_gtx_cfg_send((((*(wma)).wmi_handle) as *mut wmi_unified), ((vdev_id) as u32), (((&raw mut (((*(intr).wrapping_offset((vdev_id) as isize))).config).gtx_info)) as *mut gtx_config_t));
        if (((0 as u32)) != (ret)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to set vdev gtx cfg\0".as_ptr()) as *const u8), ((b"wma_vdev_set_bss_params\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        ret = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((13 as i32)) as u32), ((dtimPeriod) as u32), { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((5 as i32)) as u8));
        if (((0 as u32)) != (ret)) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"failed to send wmi_vdev_param_dtim_period fw\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        ((*(intr).wrapping_offset((vdev_id) as isize))).dtimPeriod = dtimPeriod;
        if (!(wlan_reg_is_ext_tpc_supported((*(wma)).psoc))) {
            if (!((maxTxPower) != 0)) {
                qdf_trace_msg((((54 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Setting Tx power limit to 0\0".as_ptr()) as *const u8), ((b"wma_vdev_set_bss_params\0".as_ptr()) as *const u8));
            }
            __qdf_trace_noop((((54 as i32)) as u32), ((b"TXP[W][set_bss_params]: %d\0".as_ptr()) as *const u8), ((maxTxPower) as i32));
            if ((((maxTxPower) as i32)) != ((255 as i32))) {
                ret = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((56 as i32)) as u32), ((maxTxPower) as u32), { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((5 as i32)) as u8));
                if (((0 as u32)) != (ret)) {
                    __qdf_trace_noop((((54 as i32)) as u32), ((b"failed to send wmi_vdev_param_tx_pwrlimit to fw\0".as_ptr()) as *const u8));
                    break '__lbl_error;
                }
            } else {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid max Tx power\0".as_ptr()) as *const u8), ((b"wma_vdev_set_bss_params\0".as_ptr()) as *const u8));
            }
        }
        if (shortSlotTimeSupported) != 0 {
            slot_time = (((2 as i32)) as u32);
        } else {
            slot_time = (((1 as i32)) as u32);
        }
        ret = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((7 as i32)) as u32), slot_time, { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((5 as i32)) as u8));
        if (((0 as u32)) != (ret)) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"failed to send wmi_vdev_param_slot_time to fw\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        prot_mode = (((if (((llbCoexist) as i32)) != 0 { (1 as i32) } else { (0 as i32) })) as u32);
        ret = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((26 as i32)) as u32), prot_mode, { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((5 as i32)) as u8));
        if (((0 as u32)) != (ret)) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"failed to send wmi_vdev_param_protection_mode to fw\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        ret = wma_send_multi_pdev_vdev_set_params((((1 as i32)) as u32), ((vdev_id) as u8), (((&raw mut (setparam))) as *mut dev_set_param), index);
        if (((0 as u32)) != (ret)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set BEACON/DTIM_PERIOD/PWRLIMIT/SLOTTIME/PROTECTION params\0".as_ptr()) as *const u8), ((b"wma_vdev_set_bss_params\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        mlme_set_max_reg_power(((*(intr).wrapping_offset((vdev_id) as isize))).vdev, maxTxPower);
        wlan_mlme_get_sta_keep_alive_period((*(wma)).psoc, (((&raw mut (keep_alive_period))) as *mut u32));
        wma_get_keep_sta_alive_method((*(wma)).psoc, (((&raw mut (keep_alive_method))) as *mut u32));
        wma_set_sta_keep_alive(wma, ((vdev_id) as u8), keep_alive_method, keep_alive_period, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8));
    } // label: error
    return ret;
    0 as u32
}

// source line 4749
unsafe extern "C" fn wma_set_mgmt_frame_protection(mut wma: *mut t_wma_handle) {
    let mut param: pdev_params = { let mut __init: pdev_params = core::mem::zeroed();
__init.param_id = (0 as u32);
__init };
    let mut ret: u32 = 0 as u32;
    (param).param_id = (((34 as i32)) as u32);
    (param).param_value = (((1 as i32)) as u32);
    ret = wmi_unified_pdev_param_send((((*(wma)).wmi_handle) as *mut wmi_unified), (((&raw mut (param))) as *mut pdev_params), (0 as u8));
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set QOS MFP/PMF (%d)\0".as_ptr()) as *const u8), ((b"wma_set_mgmt_frame_protection\0".as_ptr()) as *const u8), ret);
    } else {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"QOS MFP/PMF set\0".as_ptr()) as *const u8));
    }
}

// source line 4778
unsafe extern "C" fn wma_set_peer_pmf_status(mut wma: *mut t_wma_handle, mut peer_mac: *mut u8, mut is_pmf_enabled: bool) -> u32 {
    let mut peer: *mut wlan_objmgr_peer = wlan_objmgr_get_peer((*(wma)).psoc, wlan_objmgr_pdev_get_pdev_id((*(wma)).pdev), ((peer_mac) as *const u8), (((8 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer of peer_mac %pM not found\0".as_ptr()) as *const u8), ((b"wma_set_peer_pmf_status\0".as_ptr()) as *const u8), peer_mac);
        return (((4 as i32)) as u32);
    }
    mlme_set_peer_pmf_status(peer, is_pmf_enabled);
    wlan_objmgr_peer_release_ref(peer, (((8 as i32)) as u32));
    __qdf_trace_noop((((54 as i32)) as u32), ((b"set is_pmf_enabled %d for %pM\0".as_ptr()) as *const u8), ((is_pmf_enabled) as i32), peer_mac);
    return (0 as u32);
}

// source line 4799
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_pre_vdev_start_setup(mut vdev_id: u8, mut add_bss: *mut bss_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"wma_pre_vdev_start_setup\0".as_ptr()) as *const u8));
    let mut iface: *mut wma_txrx_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_pre_vdev_start_setup\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    let mut mlme_obj: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    let mut mac_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if (((!(!(soc).is_null()))) || ((!(!(wma).is_null())))) {
        return (((16 as i32)) as u32);
    }
    iface = (((((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))) as *mut wma_txrx_node);
    mlme_obj = wlan_vdev_mlme_get_cmpt_obj((*(iface)).vdev);
    if (!(!(mlme_obj).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev component object is NULL\0".as_ptr()) as *const u8), ((b"wma_pre_vdev_start_setup\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    wma_set_bss_rate_flags(wma, vdev_id, add_bss);
    if ((((wlan_vdev_mlme_get_opmode((*(iface)).vdev)) == ((((11 as i32)) as u32)))) || (((wlan_vdev_mlme_get_opmode((*(iface)).vdev)) == ((((5 as i32)) as u32))))) {
        mac_addr = (((&raw mut (((*(mlme_obj)).mgmt).generic).bssid)) as *mut u8);
    } else {
        mac_addr = wlan_vdev_mlme_get_macaddr((*(iface)).vdev);
    }
    status = wma_create_peer(wma, mac_addr, (core::ptr::null_mut::<core::ffi::c_void>() as *mut tAddStaParams), (0 as u32), vdev_id, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), ((0 as i32)) != 0);
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to create peer\0".as_ptr()) as *const u8), ((b"wma_pre_vdev_start_setup\0".as_ptr()) as *const u8));
        return status;
    }
    if (!(cdp_find_peer_exist(((soc) as *mut cdp_soc_t), (0 as u8), mac_addr))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to find peer %pM\0".as_ptr()) as *const u8), ((b"wma_pre_vdev_start_setup\0".as_ptr()) as *const u8), mac_addr);
        return (((16 as i32)) as u32);
    }
    (*(iface)).rmfEnabled = (*(add_bss)).rmfEnabled;
    if ((*(add_bss)).rmfEnabled) != 0 {
        wma_set_mgmt_frame_protection(wma);
    }
    return status;
}

// source line 4848
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_post_vdev_start_setup(mut vdev_id: u8) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_post_vdev_start_setup\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    let mut intr: *mut wma_txrx_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
    let mut mlme_obj: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut bss_power: u8 = (0 as u8);
    if (!(!(wma).is_null())) {
        return (((16 as i32)) as u32);
    }
    intr = (((((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))) as *mut wma_txrx_node);
    if (!(!(intr).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid interface\0".as_ptr()) as *const u8), ((b"wma_post_vdev_start_setup\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    vdev = (*(intr)).vdev;
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"wma_post_vdev_start_setup\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if ((((wlan_vdev_mlme_get_opmode(vdev)) == ((((11 as i32)) as u32)))) || (((wlan_vdev_mlme_get_opmode(vdev)) == ((((5 as i32)) as u32))))) {
        wma_vdev_set_param((((*(wma)).wmi_handle) as *mut wmi_unified), ((vdev_id) as u32), (((26 as i32)) as u32), (0 as u32));
        return status;
    }
    mlme_obj = wlan_vdev_mlme_get_cmpt_obj(vdev);
    if (!(!(mlme_obj).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev component object is NULL\0".as_ptr()) as *const u8), ((b"wma_post_vdev_start_setup\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    qdf_mem_copy(((((*(vdev)).vdev_mlme).bss_chan) as *mut core::ffi::c_void), ((((*(vdev)).vdev_mlme).des_chan) as *const core::ffi::c_void), (((40u64)) as u32));
    if (!(wlan_reg_is_ext_tpc_supported((*(wma)).psoc))) {
        bss_power = wlan_reg_get_channel_reg_power_for_freq((*(wma)).pdev, (((*(((*(vdev)).vdev_mlme).bss_chan)).ch_freq) as u32));
    }
    if (wma_vdev_set_bss_params(wma, ((vdev_id) as i32), (((*(mlme_obj)).proto).generic).beacon_interval, (((*(mlme_obj)).proto).generic).dtim_period, (((((*(mlme_obj)).proto).generic).slot_time) as u8), (((((*(mlme_obj)).proto).generic).protection_mode) as u8), ((bss_power) as i8))) != 0 {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set wma_vdev_set_bss_params\0".as_ptr()) as *const u8), ((b"wma_post_vdev_start_setup\0".as_ptr()) as *const u8));
    }
    wma_vdev_set_he_bss_params(wma, vdev_id, (((&raw mut ((*(mlme_obj)).proto).he_ops_info)) as *mut vdev_mlme_he_ops_info));
    wma_vdev_set_eht_bss_params(wma, vdev_id, (((&raw mut ((*(mlme_obj)).proto).eht_ops_info)) as *mut vdev_mlme_eht_ops_info));
    return status;
}

// source line 4912
unsafe extern "C" fn wma_update_iface_params(mut wma: *mut t_wma_handle, mut add_bss: *mut bss_params) -> u32 {
    let mut iface: *mut wma_txrx_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
    let mut vdev_id: u8 = ((*(add_bss)).staContext).smesessionId;
    iface = (((((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))) as *mut wma_txrx_node);
    wma_set_bss_rate_flags(wma, vdev_id, add_bss);
    if !((*(iface)).addBssStaContext).is_null() {
        __qdf_mem_free((((*(iface)).addBssStaContext) as *mut core::ffi::c_void));
    }
    (*(iface)).addBssStaContext = ((__qdf_mem_malloc((824u64), ((b"wma_update_iface_params\0".as_ptr()) as *const u8), (((4924 as i32)) as u32))) as *mut tAddStaParams);
    if (!(!((*(iface)).addBssStaContext).is_null())) {
        return (((1 as i32)) as u32);
    }
    (*((*(iface)).addBssStaContext)) = (*(add_bss)).staContext;
    (*(iface)).rmfEnabled = (*(add_bss)).rmfEnabled;
    if ((*(add_bss)).rmfEnabled) != 0 {
        wma_set_peer_pmf_status(wma, (((&raw mut (*(add_bss)).bssId)) as *mut u8), ((1 as i32)) != 0);
    }
    (*(iface)).beaconInterval = (*(add_bss)).beaconInterval;
    (*(iface)).llbCoexist = (*(add_bss)).llbCoexist;
    (*(iface)).shortSlotTimeSupported = (*(add_bss)).shortSlotTimeSupported;
    (*(iface)).nwType = (*(add_bss)).nwType;
    (*(iface)).bss_max_idle_period = (*(add_bss)).bss_max_idle_period;
    return (0 as u32);
}

// source line 4943
#[inline(always)]
unsafe extern "C" fn wma_cdp_find_peer_by_addr(mut peer_addr: *mut u8) -> bool {
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"wma_cdp_find_peer_by_addr\0".as_ptr()) as *const u8));
    let mut pdev_id: u8 = (0 as u8);
    if (((!(!(soc).is_null()))) || (((((pdev_id) as i32)) == ((255 as i32))))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get pdev/soc\0".as_ptr()) as *const u8), ((b"wma_cdp_find_peer_by_addr\0".as_ptr()) as *const u8));
        return !((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)).is_null();
    }
    return cdp_find_peer_exist(((soc) as *mut cdp_soc_t), pdev_id, peer_addr);
}

// source line 4957
unsafe extern "C" fn wma_save_bss_params(mut wma: *mut t_wma_handle, mut add_bss: *mut bss_params) -> u32 {
    let mut status: u32 = 0 as u32;
    wma_vdev_set_he_config(wma, ((*(add_bss)).staContext).smesessionId, add_bss);
    if (!(wma_cdp_find_peer_by_addr((((&raw mut (*(add_bss)).bssId)) as *mut u8)))) {
        status = (((16 as i32)) as u32);
    } else {
        status = (0 as u32);
    }
    qdf_mem_copy((((((&raw mut ((*(add_bss)).staContext).staMac)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(add_bss)).bssId)) as *mut u8)) as *const core::ffi::c_void), (((6u64)) as u32));
    __qdf_trace_noop((((54 as i32)) as u32), ((b"update_bss %d nw_type %d bssid %pM status %d\0".as_ptr()) as *const u8), (((*(add_bss)).updateBss) as i32), (*(add_bss)).nwType, (((&raw mut (*(add_bss)).bssId)) as *mut u8), status);
    return status;
}

// source line 4977
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_pre_assoc_req(mut add_bss: *mut bss_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_pre_assoc_req\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma).is_null())) {
        return (((4 as i32)) as u32);
    }
    status = wma_update_iface_params(wma, add_bss);
    if (((0 as u32)) != (status)) {
        return status;
    }
    status = wma_save_bss_params(wma, add_bss);
    return status;
}

// source line 4995
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_add_bss_lfr3(mut wma: *mut t_wma_handle, mut add_bss: *mut bss_params) {
    let mut status: u32 = wma_update_iface_params(wma, add_bss);
    if (((0 as u32)) != (status)) {
        return;
    }
    if (!(wma_cdp_find_peer_by_addr((((&raw mut (*(add_bss)).bssId)) as *mut u8)))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to find peer %pM\0".as_ptr()) as *const u8), ((b"wma_add_bss_lfr3\0".as_ptr()) as *const u8), (((&raw mut (*(add_bss)).bssId)) as *mut u8));
        return;
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"LFR3: bssid %pM\0".as_ptr()) as *const u8), (((&raw mut (*(add_bss)).bssId)) as *mut u8));
}

// source line 5015
unsafe extern "C" fn wma_set_cdp_vdev_pause_reason(mut wma: *mut t_wma_handle, mut vdev_id: u8) -> u32 {
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"wma_set_cdp_vdev_pause_reason\0".as_ptr()) as *const u8));
    cdp_fc_vdev_pause(((soc) as *mut cdp_soc_t), vdev_id, (((2 as i32)) as u32), (0 as u32));
    return (0 as u32);
}

// source line 5032
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_send_add_bss_resp(mut wma: *mut t_wma_handle, mut vdev_id: u8, mut status: u32) {
    let mut add_bss_rsp: *mut add_bss_rsp = ((__qdf_mem_malloc((16u64), ((b"wma_send_add_bss_resp\0".as_ptr()) as *const u8), (((5037 as i32)) as u32))) as *mut add_bss_rsp);
    if (!(!(add_bss_rsp).is_null())) {
        return;
    }
    (*(add_bss_rsp)).vdev_id = vdev_id;
    (*(add_bss_rsp)).status = status;
    lim_handle_add_bss_rsp((*(wma)).mac_context, add_bss_rsp);
}

// source line 5109
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_vdev_bw(mut vdev_id: u8, mut bw: u8) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_set_vdev_bw\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma).is_null())) {
        return (((4 as i32)) as u32);
    }
    status = wma_vdev_set_param((((*(wma)).wmi_handle) as *mut wmi_unified), ((vdev_id) as u32), (((21 as i32)) as u32), ((bw) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to set vdev bw, status: %d\0".as_ptr()) as *const u8), ((b"wma_set_vdev_bw\0".as_ptr()) as *const u8), status);
    }
    return status;
}

// source line 5125
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_send_peer_assoc_req(mut add_bss: *mut bss_params) -> u32 {
    let mut msg: *mut wma_target_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_target_req);
    let mut wma: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut vdev_id: u8 = 0 as u8;
    let mut peer_exist: bool = false;
    let mut status: u32 = 0 as u32;
    let mut iface: *mut wma_txrx_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
    let mut pps_val: i32 = 0 as i32;
    let mut mlme_obj: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut soc: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_send_resp: {
        pps_val = (0 as i32);
        mac = ((__cds_get_context((((53 as i32)) as u32), ((b"wma_send_peer_assoc_req\0".as_ptr()) as *const u8))) as *mut mac_context);
        soc = __cds_get_context((((71 as i32)) as u32), ((b"wma_send_peer_assoc_req\0".as_ptr()) as *const u8));
        wma = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_send_peer_assoc_req\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
        if (((((!(!(wma).is_null()))) || ((!(!(mac).is_null()))))) || ((!(!(soc).is_null())))) {
            return (((4 as i32)) as u32);
        }
        vdev_id = ((*(add_bss)).staContext).smesessionId;
        iface = (((((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))) as *mut wma_txrx_node);
        status = wma_update_iface_params(wma, add_bss);
        if (((0 as u32)) != (status)) {
            break '__lbl_send_resp;
        }
        peer_exist = wma_cdp_find_peer_by_addr((((&raw mut (*(add_bss)).bssId)) as *mut u8));
        if ((((((*(add_bss)).nonRoamReassoc) as i32)) != 0) && ((((peer_exist) as i32)) != 0)) {
            break '__lbl_send_resp;
        }
        if (!(((*(add_bss)).updateBss) != 0)) {
            break '__lbl_send_resp;
        }
        if (!(peer_exist)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to find peer %pM\0".as_ptr()) as *const u8), ((b"wma_send_peer_assoc_req\0".as_ptr()) as *const u8), (((&raw mut (*(add_bss)).bssId)) as *mut u8));
            status = (((16 as i32)) as u32);
            break '__lbl_send_resp;
        }
        if ((((*(add_bss)).staContext).encryptType) == ((0 as u32))) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"Update peer(%pM) state into auth\0".as_ptr()) as *const u8), (((&raw mut (*(add_bss)).bssId)) as *mut u8));
            cdp_peer_state_update(((soc) as *mut cdp_soc_t), (((&raw mut (*(add_bss)).bssId)) as *mut u8), (((3 as i32)) as u32));
        } else {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"Update peer(%pM) state into conn\0".as_ptr()) as *const u8), (((&raw mut (*(add_bss)).bssId)) as *mut u8));
            cdp_peer_state_update(((soc) as *mut cdp_soc_t), (((&raw mut (*(add_bss)).bssId)) as *mut u8), (((2 as i32)) as u32));
            status = wma_set_cdp_vdev_pause_reason(wma, vdev_id);
            if (((0 as u32)) != (status)) {
                break '__lbl_send_resp;
            }
        }
        wmi_unified_send_txbf(wma, (((&raw mut (*(add_bss)).staContext)) as *mut tAddStaParams));
        pps_val = ((((((((((((((*((*(mac)).mlme_cfg)).sta).enable_5g_ebt) as i32)) << (((31 as i32)) as u32))) as u32)) & ((4294901760 as u32)))) | ((512 as u32)))) as i32);
        status = wma_vdev_set_param((((*(wma)).wmi_handle) as *mut wmi_unified), ((vdev_id) as u32), (((46 as i32)) as u32), ((pps_val) as u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send wmi packet power save cmd\0".as_ptr()) as *const u8), ((b"wma_send_peer_assoc_req\0".as_ptr()) as *const u8));
        } else {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"Sent packet power save %x\0".as_ptr()) as *const u8), pps_val);
        }
        ((*(add_bss)).staContext).no_ptk_4_way = (*(add_bss)).no_ptk_4_way;
        status = wma_send_peer_assoc(wma, (*(add_bss)).nwType, (((&raw mut (*(add_bss)).staContext)) as *mut tAddStaParams));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send peer assoc status:%d\0".as_ptr()) as *const u8), ((b"wma_send_peer_assoc_req\0".as_ptr()) as *const u8), status);
            break '__lbl_send_resp;
        }
        if ((((*(add_bss)).staContext).encryptType) != ((0 as u32))) {
            (*(iface)).is_waiting_for_key = ((1 as i32)) != 0;
        }
        if ((*(add_bss)).rmfEnabled) != 0 {
            wma_set_mgmt_frame_protection(wma);
        }
        if wlan_reg_is_ext_tpc_supported((*(wma)).psoc) {
            (*(add_bss)).maxTxPower = (0 as i8);
        }
        if (wma_vdev_set_bss_params(wma, ((((*(add_bss)).staContext).smesessionId) as i32), (*(add_bss)).beaconInterval, (*(add_bss)).dtimPeriod, (*(add_bss)).shortSlotTimeSupported, (*(add_bss)).llbCoexist, (*(add_bss)).maxTxPower)) != 0 {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set bss params\0".as_ptr()) as *const u8), ((b"wma_send_peer_assoc_req\0".as_ptr()) as *const u8));
        }
        mlme_obj = wlan_vdev_mlme_get_cmpt_obj((*(iface)).vdev);
        if (!(!(mlme_obj).is_null())) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to mlme obj\0".as_ptr()) as *const u8), ((b"wma_send_peer_assoc_req\0".as_ptr()) as *const u8));
            status = (((16 as i32)) as u32);
            break '__lbl_send_resp;
        }
        qdf_mem_copy((((((&raw mut (((*(mlme_obj)).mgmt).generic).bssid)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(add_bss)).bssId)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        wma_save_bss_params(wma, add_bss);
        if (!(wmi_service_enabled((((*(wma)).wmi_handle) as *mut wmi_unified), (((104 as i32)) as u32)))) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"WMI_SERVICE_PEER_ASSOC_CONF not enabled\0".as_ptr()) as *const u8));
            break '__lbl_send_resp;
        }
        msg = wma_fill_hold_req(wma, vdev_id, (((4133 as i32)) as u32), (((1 as i32)) as u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((4000 as i32)) as u32));
        if (!(!(msg).is_null())) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate request for vdev_id %d\0".as_ptr()) as *const u8), ((b"wma_send_peer_assoc_req\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            wma_remove_req(wma, vdev_id, (((1 as i32)) as u8));
            status = (((16 as i32)) as u32);
            break '__lbl_send_resp;
        }
        return (0 as u32);
    } // label: send_resp
    wma_send_add_bss_resp(wma, vdev_id, status);
    return status;
    0 as u32
}

// source line 5267
unsafe extern "C" fn wma_get_mld_info_ap(mut add_sta: *mut tAddStaParams, mut peer_mld_addr: *mut *mut u8, mut is_assoc_peer: *mut bool) {
    if !(add_sta).is_null() {
        (*(peer_mld_addr)) = (((&raw mut (*(add_sta)).mld_mac_addr)) as *mut u8);
        (*(is_assoc_peer)) = (*(add_sta)).is_assoc_peer;
    } else {
        peer_mld_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut u8);
        (*(is_assoc_peer)) = ((0 as i32)) != 0;
    }
}

// source line 5281
#[inline(always)]
unsafe extern "C" fn wma_check_for_mlo_peer_conflict(mut peer_1: *mut wlan_mlo_peer_context, mut peer_2: *mut wlan_mlo_peer_context) -> u32 {
    if (((!(!(peer_1).is_null()))) && ((!(!(peer_2).is_null())))) {
        return (0 as u32);
    }
    if (!(!(peer_2).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ML-peer with same mac address exists for a different AID\0".as_ptr()) as *const u8), ((b"wma_check_for_mlo_peer_conflict\0".as_ptr()) as *const u8));
        return (((6 as i32)) as u32);
    } else {
        if ((peer_1) == (peer_2)) {
            return (0 as u32);
        }
    }
    {
        {
        }
    }
    return (((16 as i32)) as u32);
}

// source line 5301
unsafe extern "C" fn wma_validate_mac_for_conflict_on_same_ml_ctx(mut wma: *mut t_wma_handle, mut add_sta: *mut tAddStaParams, mut peer_mld: *mut u8) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut ml_peer: *mut wlan_mlo_peer_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_context);
    let mut tmp_ml_peer: *mut wlan_mlo_peer_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlo_peer_context);
    let mut sta_addr: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut status: u32 = 0 as u32;
    '__lbl_release_ref: {
        vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
        sta_addr = { let mut __init: qdf_mac_addr = core::mem::zeroed();
__init };
        status = (0 as u32);
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc((*(wma)).psoc, (*(add_sta)).smesessionId, (((8 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            return (((16 as i32)) as u32);
        }
        if (!(!((*(vdev)).mlo_dev_ctx).is_null())) {
            break '__lbl_release_ref;
        }
        qdf_mem_copy((((((((((&raw mut (sta_addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(add_sta)).staMac)) as *mut u8)) as *const core::ffi::c_void), (((6u64)) as u32));
        ml_peer = wlan_mlo_get_mlpeer((*(vdev)).mlo_dev_ctx, (((&raw mut (sta_addr))) as *mut qdf_mac_addr));
        if !(ml_peer).is_null() {
            tmp_ml_peer = wlan_mlo_get_mlpeer_by_aid((*(vdev)).mlo_dev_ctx, (*(add_sta)).assocId);
            status = wma_check_for_mlo_peer_conflict(ml_peer, tmp_ml_peer);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Link mac address conflicts with another MLO peer on same interface\0".as_ptr()) as *const u8), ((b"wma_validate_mac_for_conflict_on_same_ml_ctx\0".as_ptr()) as *const u8));
                break '__lbl_release_ref;
            }
        }
        ml_peer = wlan_mlo_get_mlpeer((*(vdev)).mlo_dev_ctx, ((peer_mld) as *mut qdf_mac_addr));
        if !(ml_peer).is_null() {
            tmp_ml_peer = wlan_mlo_get_mlpeer_by_aid((*(vdev)).mlo_dev_ctx, (*(add_sta)).assocId);
            status = wma_check_for_mlo_peer_conflict(ml_peer, tmp_ml_peer);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MLD mac address conflicts with another MLO peer on same interface\0".as_ptr()) as *const u8), ((b"wma_validate_mac_for_conflict_on_same_ml_ctx\0".as_ptr()) as *const u8));
                break '__lbl_release_ref;
            }
        }
        peer = wlan_objmgr_get_peer_by_mac((*(wma)).psoc, peer_mld, (((8 as i32)) as u32));
        if (!(!(peer).is_null())) {
            break '__lbl_release_ref;
        } else {
            if ((!((*(peer)).mlo_peer_ctx).is_null()) && ((((((*((*(peer)).mlo_peer_ctx)).assoc_id) as i32)) != ((((*(add_sta)).assocId) as i32))))) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: MLD mac address conflicts with link mac address of another ML-peer on same interface\0".as_ptr()) as *const u8), ((b"wma_validate_mac_for_conflict_on_same_ml_ctx\0".as_ptr()) as *const u8));
                status = (((16 as i32)) as u32);
            }
            wlan_objmgr_peer_release_ref(peer, (((8 as i32)) as u32));
        }
    } // label: release_ref
    wlan_objmgr_vdev_release_ref(vdev, (((8 as i32)) as u32));
    return status;
    0 as u32
}

// source line 5435
unsafe extern "C" fn wma_set_peer_use_4addr(mut wma: *mut t_wma_handle, mut add_sta: *mut tAddStaParams) {
}

// source line 5448
unsafe extern "C" fn wma_add_sta_req_ap_mode(mut wma: *mut t_wma_handle, mut add_sta: *mut tAddStaParams) {
    let mut state: u32 = 0 as u32;
    let mut pdev_id: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut iface: *mut wma_txrx_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
    let mut msg: *mut wma_target_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_target_req);
    let mut peer_assoc_cnf: bool = false;
    let mut soc: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut mcs_limit: u16 = 0 as u16;
    let mut rate_pos: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut peer_mld_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut is_assoc_peer: bool = false;
    '__lbl_send_rsp: {
        state = (((2 as i32)) as u32);
        pdev_id = (0 as u8);
        iface = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
        msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_target_req);
        peer_assoc_cnf = ((0 as i32)) != 0;
        soc = __cds_get_context((((71 as i32)) as u32), ((b"wma_add_sta_req_ap_mode\0".as_ptr()) as *const u8));
        mac = (*(wma)).mac_context;
        peer_mld_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        is_assoc_peer = ((0 as i32)) != 0;
        if (((((*(add_sta)).staType) as i32)) != ((1 as i32))) {
            (*(add_sta)).status = (0 as u32);
            break '__lbl_send_rsp;
        }
        iface = (((((*(wma)).interfaces).wrapping_offset(((*(add_sta)).smesessionId) as isize))) as *mut wma_txrx_node);
        if cdp_find_peer_exist_on_vdev(((soc) as *mut cdp_soc_t), (*(add_sta)).smesessionId, (((&raw mut (*(add_sta)).staMac)) as *mut u8)) {
            wma_remove_peer(wma, (((&raw mut (*(add_sta)).staMac)) as *mut u8), (*(add_sta)).smesessionId, ((0 as i32)) != 0);
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer already exists, Deleted peer with peer_addr %pM\0".as_ptr()) as *const u8), ((b"wma_add_sta_req_ap_mode\0".as_ptr()) as *const u8), (((&raw mut (*(add_sta)).staMac)) as *mut u8));
        }
        if cdp_find_peer_exist(((soc) as *mut cdp_soc_t), pdev_id, (((&raw mut (*(add_sta)).staMac)) as *mut u8)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: My vdev id %d, but Peer exists on other vdev with peer_addr %pM\0".as_ptr()) as *const u8), ((b"wma_add_sta_req_ap_mode\0".as_ptr()) as *const u8), (((*(add_sta)).smesessionId) as i32), (((&raw mut (*(add_sta)).staMac)) as *mut u8));
            (*(add_sta)).status = (((16 as i32)) as u32);
            break '__lbl_send_rsp;
        }
        wma_delete_invalid_peer_entries((*(add_sta)).smesessionId, (((&raw mut (*(add_sta)).staMac)) as *mut u8));
        wma_get_mld_info_ap(add_sta, (((&raw mut (peer_mld_addr))) as *mut *mut u8), (((&raw mut (is_assoc_peer))) as *mut bool));
        status = wma_validate_mac_for_conflict_on_same_ml_ctx(wma, add_sta, peer_mld_addr);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Conflict detected with mac address, peer create failed\0".as_ptr()) as *const u8), ((b"wma_add_sta_req_ap_mode\0".as_ptr()) as *const u8));
            (*(add_sta)).status = status;
            break '__lbl_send_rsp;
        }
        status = wma_create_peer(wma, (((&raw mut (*(add_sta)).staMac)) as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut tAddStaParams), (0 as u32), (*(add_sta)).smesessionId, peer_mld_addr, is_assoc_peer);
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to create peer for %pM\0".as_ptr()) as *const u8), ((b"wma_add_sta_req_ap_mode\0".as_ptr()) as *const u8), (((&raw mut (*(add_sta)).staMac)) as *mut u8));
            (*(add_sta)).status = status;
            break '__lbl_send_rsp;
        }
        wma_set_peer_use_4addr(wma, add_sta);
        if (!(cdp_find_peer_exist_on_vdev(((soc) as *mut cdp_soc_t), (*(add_sta)).smesessionId, (((&raw mut (*(add_sta)).staMac)) as *mut u8)))) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to find peer handle using peer mac %pM\0".as_ptr()) as *const u8), ((b"wma_add_sta_req_ap_mode\0".as_ptr()) as *const u8), (((&raw mut (*(add_sta)).staMac)) as *mut u8));
            (*(add_sta)).status = (((16 as i32)) as u32);
            wma_remove_peer(wma, (((&raw mut (*(add_sta)).staMac)) as *mut u8), (*(add_sta)).smesessionId, ((0 as i32)) != 0);
            break '__lbl_send_rsp;
        }
        wmi_unified_send_txbf(wma, add_sta);
        mcs_limit = ((*((*(mac)).mlme_cfg)).rates).sap_max_mcs_txdata;
        if (((((mcs_limit) as i32)) & ((65280 as i32)))) != 0 {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"set mcs_limit %x\0".as_ptr()) as *const u8), ((mcs_limit) as i32));
            { let __old = mcs_limit; let __nv = (__old & ((((255 as i32)) as u16))); mcs_limit = __nv; __nv };
            rate_pos = (((&raw mut ((*(add_sta)).supportedRates).supportedMCSSet)) as *mut u8);
            {
                { { let __v: u32 = (0 as u32); i = __v; __v }; { let __v: u32 = (0 as u32); j = __v; __v } };
                '__kf_loop_1: while ((i) < ((((128 as i32)) as u32))) {
                    if ((j) < ((({ let __a: i32 = ((mcs_limit) as i32); let __b: i32 = (8 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32))) {
                        (*(rate_pos).wrapping_offset((j) as isize)) = (((255 as i32)) as u8);
                        { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
                        { let __old = i; let __nv = __old.wrapping_add((((8 as i32)) as u32)); i = __nv; __nv };
                    } else {
                        if ((j) < ((((({ let __a: i32 = ((mcs_limit) as i32); let __b: i32 = (8 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((1 as i32)))) as u32))) {
                            if ((i) <= (((mcs_limit) as u32))) {
                                { let __lp = (((rate_pos).wrapping_offset(({ let __a: u32 = i; let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << (({ let __a: u32 = i; let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32))) as u8))); *__lp = __nv; __nv };
                            } else {
                                { let __lp = (((rate_pos).wrapping_offset(({ let __a: u32 = i; let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << (({ let __a: u32 = i; let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32))))) as u8))); *__lp = __nv; __nv };
                            }
                            { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                            if ((i) >= (((((j).wrapping_add((((1 as i32)) as u32)))).wrapping_mul((((8 as i32)) as u32))))) {
                                { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
                            }
                        } else {
                            (*(rate_pos).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = (0 as u8);
                            { let __old = i; let __nv = __old.wrapping_add((((8 as i32)) as u32)); i = __nv; __nv };
                        }
                    }
                }
            }
        }
        if wmi_service_enabled((((*(wma)).wmi_handle) as *mut wmi_unified), (((104 as i32)) as u32)) {
            peer_assoc_cnf = ((1 as i32)) != 0;
            msg = wma_fill_hold_req(wma, (*(add_sta)).smesessionId, (((4129 as i32)) as u32), (((1 as i32)) as u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), ((add_sta) as *mut core::ffi::c_void), (((4000 as i32)) as u32));
            if (!(!(msg).is_null())) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to alloc request for vdev_id %d\0".as_ptr()) as *const u8), ((b"wma_add_sta_req_ap_mode\0".as_ptr()) as *const u8), (((*(add_sta)).smesessionId) as i32));
                (*(add_sta)).status = (((16 as i32)) as u32);
                wma_remove_req(wma, (*(add_sta)).smesessionId, (((1 as i32)) as u8));
                wma_remove_peer(wma, (((&raw mut (*(add_sta)).staMac)) as *mut u8), (*(add_sta)).smesessionId, ((0 as i32)) != 0);
                peer_assoc_cnf = ((0 as i32)) != 0;
                break '__lbl_send_rsp;
            }
        } else {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WMI_SERVICE_PEER_ASSOC_CONF not enabled\0".as_ptr()) as *const u8), ((b"wma_add_sta_req_ap_mode\0".as_ptr()) as *const u8));
        }
        ret = ((wma_send_peer_assoc(wma, (*(add_sta)).nwType, add_sta)) as i32);
        if (ret) != 0 {
            (*(add_sta)).status = (((16 as i32)) as u32);
            if !(msg).is_null() {
                wma_remove_req(wma, (*(add_sta)).smesessionId, (((1 as i32)) as u8));
                peer_assoc_cnf = ((0 as i32)) != 0;
            }
            wma_remove_peer(wma, (((&raw mut (*(add_sta)).staMac)) as *mut u8), (*(add_sta)).smesessionId, ((0 as i32)) != 0);
            break '__lbl_send_rsp;
        }
        if ((*(add_sta)).rmfEnabled) != 0 {
            wma_set_peer_pmf_status(wma, (((&raw mut (*(add_sta)).staMac)) as *mut u8), ((1 as i32)) != 0);
        }
        if ((*(add_sta)).uAPSD) != 0 {
            status = wma_set_ap_peer_uapsd(wma, (((*(add_sta)).smesessionId) as u32), (((&raw mut (*(add_sta)).staMac)) as *mut u8), (*(add_sta)).uAPSD, (*(add_sta)).maxSPLen);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set peer uapsd param for %pM\0".as_ptr()) as *const u8), ((b"wma_add_sta_req_ap_mode\0".as_ptr()) as *const u8), (((&raw mut (*(add_sta)).staMac)) as *mut u8));
                (*(add_sta)).status = (((16 as i32)) as u32);
                wma_remove_peer(wma, (((&raw mut (*(add_sta)).staMac)) as *mut u8), (*(add_sta)).smesessionId, ((0 as i32)) != 0);
                break '__lbl_send_rsp;
            }
        }
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Moving peer %pM to state %d\0".as_ptr()) as *const u8), (((&raw mut (*(add_sta)).staMac)) as *mut u8), state);
        cdp_peer_state_update(((soc) as *mut cdp_soc_t), (((&raw mut (*(add_sta)).staMac)) as *mut u8), state);
        (*(add_sta)).nss = ((wma_objmgr_get_peer_mlme_nss(wma, (((&raw mut (*(add_sta)).staMac)) as *mut u8))) as u32);
        (*(add_sta)).status = (0 as u32);
    } // label: send_rsp
    if peer_assoc_cnf {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"WMI_SERVICE_PEER_ASSOC_CONF is enabled\0".as_ptr()) as *const u8));
        return;
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"statype %d vdev_id %d aid %d bssid %pM status %d\0".as_ptr()) as *const u8), (((*(add_sta)).staType) as i32), (((*(add_sta)).smesessionId) as i32), (((*(add_sta)).assocId) as i32), (((&raw mut (*(add_sta)).bssId)) as *mut u8), (*(add_sta)).status);
    wma_send_msg_high_priority(wma, (((4130 as i32)) as u16), ((add_sta) as *mut core::ffi::c_void), (0 as u32));
}

// source line 5655
unsafe extern "C" fn wma_add_tdls_sta(mut wma: *mut t_wma_handle, mut add_sta: *mut tAddStaParams) {
    let mut status: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut peer_state: *mut tdls_peer_update_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer_update_state);
    let mut msg: *mut wma_target_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_target_req);
    let mut peer_assoc_cnf: bool = false;
    let mut is_tgt_peer_conf_supported: bool = false;
    let mut soc: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut pdev_id: u8 = 0 as u8;
    let mut iface: *mut wma_txrx_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
    '__lbl_send_rsp: {
        peer_assoc_cnf = ((0 as i32)) != 0;
        soc = __cds_get_context((((71 as i32)) as u32), ((b"wma_add_tdls_sta\0".as_ptr()) as *const u8));
        pdev_id = (0 as u8);
        iface = (((((*(wma)).interfaces).wrapping_offset(((*(add_sta)).smesessionId) as isize))) as *mut wma_txrx_node);
        __qdf_trace_noop((((54 as i32)) as u32), ((b"vdev:%d Type: %d, updateSta: %d, bssId: %pM, staMac: %pM\0".as_ptr()) as *const u8), (((*(add_sta)).smesessionId) as i32), (((*(add_sta)).staType) as i32), (((*(add_sta)).updateSta) as i32), (((&raw mut (*(add_sta)).bssId)) as *mut u8), (((&raw mut (*(add_sta)).staMac)) as *mut u8));
        if ((!((*(iface)).vdev).is_null()) && ((((wlan_cm_is_vdev_roaming((*(iface)).vdev)) as i32)) != 0)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Vdev %d roaming in progress, reject add sta!\0".as_ptr()) as *const u8), ((b"wma_add_tdls_sta\0".as_ptr()) as *const u8), (((*(add_sta)).smesessionId) as i32));
            (*(add_sta)).status = (((12 as i32)) as u32);
            break '__lbl_send_rsp;
        }
        if (!(((*(add_sta)).updateSta) != 0)) {
            cdp_peer_copy_mac_addr_raw(((soc) as *mut cdp_soc_t), (*(add_sta)).smesessionId, (((&raw mut (*(add_sta)).bssId)) as *mut u8));
            status = wma_create_peer(wma, (((&raw mut (*(add_sta)).staMac)) as *mut u8), add_sta, (((2 as i32)) as u32), (*(add_sta)).smesessionId, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), ((0 as i32)) != 0);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to create peer for %pM\0".as_ptr()) as *const u8), ((b"wma_add_tdls_sta\0".as_ptr()) as *const u8), (((&raw mut (*(add_sta)).staMac)) as *mut u8));
                (*(add_sta)).status = status;
                break '__lbl_send_rsp;
            }
            peer_state = ((__qdf_mem_malloc((1092u64), ((b"wma_add_tdls_sta\0".as_ptr()) as *const u8), (((5693 as i32)) as u32))) as *mut tdls_peer_update_state);
            if (!(!(peer_state).is_null())) {
                (*(add_sta)).status = (((2 as i32)) as u32);
                break '__lbl_send_rsp;
            }
            (*(peer_state)).peer_state = (0 as u32);
            (*(peer_state)).vdev_id = (((*(add_sta)).smesessionId) as u32);
            qdf_mem_copy((((((&raw mut (*(peer_state)).peer_macaddr)) as *mut [u8; 6])) as *mut core::ffi::c_void), (((((&raw mut (*(add_sta)).staMac)) as *mut [u8; 6])) as *const core::ffi::c_void), (((6u64)) as u32));
            wma_update_tdls_peer_state(((wma) as *mut core::ffi::c_void), peer_state);
            is_tgt_peer_conf_supported = (wlan_psoc_nif_fw_ext_cap_get((*(wma)).psoc, (((268435456 as i32)) as u32))) != 0;
            if is_tgt_peer_conf_supported {
                return;
            }
        }
        if wmi_service_enabled((((*(wma)).wmi_handle) as *mut wmi_unified), (((104 as i32)) as u32)) {
            peer_assoc_cnf = ((1 as i32)) != 0;
            msg = wma_fill_hold_req(wma, (*(add_sta)).smesessionId, (((4129 as i32)) as u32), (((1 as i32)) as u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), ((add_sta) as *mut core::ffi::c_void), (((4000 as i32)) as u32));
            if (!(!(msg).is_null())) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to alloc request for vdev_id %d\0".as_ptr()) as *const u8), ((b"wma_add_tdls_sta\0".as_ptr()) as *const u8), (((*(add_sta)).smesessionId) as i32));
                (*(add_sta)).status = (((16 as i32)) as u32);
                wma_remove_req(wma, (*(add_sta)).smesessionId, (((1 as i32)) as u8));
                wma_remove_peer(wma, (((&raw mut (*(add_sta)).staMac)) as *mut u8), (*(add_sta)).smesessionId, ((0 as i32)) != 0);
                peer_assoc_cnf = ((0 as i32)) != 0;
                break '__lbl_send_rsp;
            }
        } else {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"WMI_SERVICE_PEER_ASSOC_CONF not enabled\0".as_ptr()) as *const u8));
        }
        if ((*(add_sta)).rmfEnabled) != 0 {
            wma_set_peer_pmf_status(wma, (((&raw mut (*(add_sta)).staMac)) as *mut u8), ((1 as i32)) != 0);
        }
        ret = ((wma_send_peer_assoc(wma, (*(add_sta)).nwType, add_sta)) as i32);
        if (ret) != 0 {
            (*(add_sta)).status = (((16 as i32)) as u32);
            wma_remove_peer(wma, (((&raw mut (*(add_sta)).staMac)) as *mut u8), (*(add_sta)).smesessionId, ((0 as i32)) != 0);
            cdp_peer_add_last_real_peer(((soc) as *mut cdp_soc_t), pdev_id, (*(add_sta)).smesessionId);
            wma_remove_req(wma, (*(add_sta)).smesessionId, (((1 as i32)) as u8));
            peer_assoc_cnf = ((0 as i32)) != 0;
            break '__lbl_send_rsp;
        }
    } // label: send_rsp
    if peer_assoc_cnf {
        return;
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"statype %d vdev_id %d aid %d bssid %pM status %d\0".as_ptr()) as *const u8), (((*(add_sta)).staType) as i32), (((*(add_sta)).smesessionId) as i32), (((*(add_sta)).assocId) as i32), (((&raw mut (*(add_sta)).bssId)) as *mut u8), (*(add_sta)).status);
    wma_send_msg_high_priority(wma, (((4130 as i32)) as u16), ((add_sta) as *mut core::ffi::c_void), (0 as u32));
}

// source line 5775
unsafe extern "C" fn wma_send_bss_color_change_enable(mut wma: *mut t_wma_handle, mut params: *mut tAddStaParams) {
    let mut status: u32 = 0 as u32;
    let mut vdev_id: u32 = (((*(params)).smesessionId) as u32);
    if (!((*(params)).he_capable)) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"he_capable is not set for vdev_id:%d\0".as_ptr()) as *const u8), vdev_id);
        return;
    }
    status = wmi_unified_send_bss_color_change_enable_cmd((((*(wma)).wmi_handle) as *mut wmi_unified), vdev_id, ((1 as i32)) != 0);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to enable bss color change offload, vdev:%d\0".as_ptr()) as *const u8), ((b"wma_send_bss_color_change_enable\0".as_ptr()) as *const u8), vdev_id);
    }
    return;
}

// source line 5821
unsafe extern "C" fn wma_add_sta_req_sta_mode(mut wma: *mut t_wma_handle, mut params: *mut tAddStaParams) {
    let mut status: u32 = 0 as u32;
    let mut iface: *mut wma_txrx_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
    let mut maxTxPower: i8 = 0 as i8;
    let mut ret: i32 = 0 as i32;
    let mut msg: *mut wma_target_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_target_req);
    let mut peer_assoc_cnf: bool = false;
    let mut smps_param: i32 = 0 as i32;
    let mut soc: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut setparam: [dev_set_param; 7] = core::mem::zeroed::<[dev_set_param; 7]>();
    let mut index: u8 = 0 as u8;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut moddtim: u32 = 0 as u32;
    let mut is_connection_roaming_cfg_set: bool = false;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                status = (0 as u32);
                maxTxPower = (0 as i8);
                ret = (0 as i32);
                peer_assoc_cnf = ((0 as i32)) != 0;
                soc = __cds_get_context((((71 as i32)) as u32), ((b"wma_add_sta_req_sta_mode\0".as_ptr()) as *const u8));
                index = (0 as u8);
                if (((4 as i32)) == ((((*(params)).staType) as i32))) {
                    wma_add_tdls_sta(wma, params);
                    return;
                }
                iface = (((((*(wma)).interfaces).wrapping_offset(((*(params)).smesessionId) as isize))) as *mut wma_txrx_node);
                if (((((*(params)).staType) as i32)) != ((0 as i32))) {
                    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unsupported station type %d\0".as_ptr()) as *const u8), ((b"wma_add_sta_req_sta_mode\0".as_ptr()) as *const u8), (((*(params)).staType) as i32));
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                if ((*(params)).nonRoamReassoc) != 0 {
                    cdp_peer_state_update(((soc) as *mut cdp_soc_t), (((&raw mut (*(params)).bssId)) as *mut u8), (((3 as i32)) as u32));
                    qdf_atomic_set((((&raw mut (*(iface)).bss_status)) as *mut atomic_t), (1 as i32));
                    (*(iface)).aid = (*(params)).assocId;
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                if wma_is_vdev_up((*(params)).smesessionId) {
                    __qdf_trace_noop((((54 as i32)) as u32), ((b"vdev id %d is already UP for %pM\0".as_ptr()) as *const u8), (((*(params)).smesessionId) as i32), (((&raw mut (*(params)).bssId)) as *mut u8));
                    status = (((16 as i32)) as u32);
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                if ((cdp_peer_state_get(((soc) as *mut cdp_soc_t), (*(params)).smesessionId, (((&raw mut (*(params)).bssId)) as *mut u8), ((1 as i32)) != 0)) == ((1 as i32))) {
                    if (((*(params)).encryptType) == ((0 as u32))) {
                        __qdf_trace_noop((((54 as i32)) as u32), ((b"Update peer(%pM) state into auth\0".as_ptr()) as *const u8), (((&raw mut (*(params)).bssId)) as *mut u8));
                        cdp_peer_state_update(((soc) as *mut cdp_soc_t), (((&raw mut (*(params)).bssId)) as *mut u8), (((3 as i32)) as u32));
                    } else {
                        __qdf_trace_noop((((54 as i32)) as u32), ((b"Update peer(%pM) state into conn\0".as_ptr()) as *const u8), (((&raw mut (*(params)).bssId)) as *mut u8));
                        cdp_peer_state_update(((soc) as *mut cdp_soc_t), (((&raw mut (*(params)).bssId)) as *mut u8), (((2 as i32)) as u32));
                    }
                    if (((((wlan_cm_is_roam_sync_in_progress((*(wma)).psoc, (*(params)).smesessionId)) as i32)) != 0) || (((mlme_get_roam_state((*(wma)).psoc, (*(params)).smesessionId)) == ((((6 as i32)) as u32))))) {
                        cdp_peer_state_update(((soc) as *mut cdp_soc_t), (((&raw mut (*(params)).bssId)) as *mut u8), (((3 as i32)) as u32));
                        qdf_atomic_set((((&raw mut (*(iface)).bss_status)) as *mut atomic_t), (1 as i32));
                        (*(iface)).aid = (*(params)).assocId;
                        __qdf_trace_noop((((54 as i32)) as u32), ((b"LFR3:statype %d vdev %d aid %d bssid %pM\0".as_ptr()) as *const u8), (((*(params)).staType) as i32), (((*(params)).smesessionId) as i32), (((*(params)).assocId) as i32), (((&raw mut (*(params)).bssId)) as *mut u8));
                        return;
                    }
                    wmi_unified_send_txbf(wma, params);
                    if wmi_service_enabled((((*(wma)).wmi_handle) as *mut wmi_unified), (((104 as i32)) as u32)) {
                        peer_assoc_cnf = ((1 as i32)) != 0;
                        msg = wma_fill_hold_req(wma, (*(params)).smesessionId, (((4129 as i32)) as u32), (((1 as i32)) as u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), ((params) as *mut core::ffi::c_void), (((4000 as i32)) as u32));
                        if (!(!(msg).is_null())) {
                            __qdf_trace_noop((((54 as i32)) as u32), ((b"Failed to alloc request for vdev_id %d\0".as_ptr()) as *const u8), (((*(params)).smesessionId) as i32));
                            (*(params)).status = (((16 as i32)) as u32);
                            wma_remove_req(wma, (*(params)).smesessionId, (((1 as i32)) as u8));
                            wma_remove_peer(wma, (((&raw mut (*(params)).bssId)) as *mut u8), (*(params)).smesessionId, ((0 as i32)) != 0);
                            peer_assoc_cnf = ((0 as i32)) != 0;
                            __kforge_lbl = 4; continue '__kforge_sm;
                        }
                    } else {
                        __qdf_trace_noop((((54 as i32)) as u32), ((b"WMI_SERVICE_PEER_ASSOC_CONF not enabled\0".as_ptr()) as *const u8));
                    }
                    (*((*(iface)).addBssStaContext)).no_ptk_4_way = (*(params)).no_ptk_4_way;
                    qdf_mem_copy((((((&raw mut ((*((*(iface)).addBssStaContext)).supportedRates).supportedMCSSet)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(params)).supportedRates).supportedMCSSet)) as *mut u8)) as *const core::ffi::c_void), (((16 as i32)) as u32));
                    ret = ((wma_send_peer_assoc(wma, (*(iface)).nwType, (*(iface)).addBssStaContext)) as i32);
                    if (ret) != 0 {
                        status = (((16 as i32)) as u32);
                        wma_remove_peer(wma, (((&raw mut (*(params)).bssId)) as *mut u8), (*(params)).smesessionId, ((0 as i32)) != 0);
                        __kforge_lbl = 4; continue '__kforge_sm;
                    }
                    if ((*(params)).rmfEnabled) != 0 {
                        wma_set_mgmt_frame_protection(wma);
                        wma_set_peer_pmf_status(wma, (((&raw mut (*(params)).bssId)) as *mut u8), ((1 as i32)) != 0);
                    }
                }
                if (!(wlan_reg_is_ext_tpc_supported((*(wma)).psoc))) {
                    maxTxPower = (*(params)).maxTxPower;
                }
                if (wma_vdev_set_bss_params(wma, (((*(params)).smesessionId) as i32), (*(iface)).beaconInterval, (*(iface)).dtimPeriod, (*(iface)).shortSlotTimeSupported, (*(iface)).llbCoexist, maxTxPower)) != 0 {
                    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to bss params\0".as_ptr()) as *const u8), ((b"wma_add_sta_req_sta_mode\0".as_ptr()) as *const u8));
                }
                (*(params)).csaOffloadEnable = (0 as u8);
                if wmi_service_enabled((((*(wma)).wmi_handle) as *mut wmi_unified), (((21 as i32)) as u32)) {
                    (*(params)).csaOffloadEnable = (((1 as i32)) as u8);
                    if ((wma_unified_csa_offload_enable(wma, (*(params)).smesessionId)) < ((0 as i32))) {
                        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to enable CSA offload for vdev_id:%d\0".as_ptr()) as *const u8), ((b"wma_add_sta_req_sta_mode\0".as_ptr()) as *const u8), (((*(params)).smesessionId) as i32));
                    }
                }
                if wmi_service_enabled((((*(wma)).wmi_handle) as *mut wmi_unified), (((56 as i32)) as u32)) {
                    if (wmi_unified_nat_keepalive_en_cmd((((*(wma)).wmi_handle) as *mut wmi_unified), (*(params)).smesessionId)) != 0 {
                        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to enable NAT keepalive for vdev_id:%d\0".as_ptr()) as *const u8), ((b"wma_add_sta_req_sta_mode\0".as_ptr()) as *const u8), (((*(params)).smesessionId) as i32));
                    }
                }
                qdf_atomic_set((((&raw mut (*(iface)).bss_status)) as *mut atomic_t), (1 as i32));
                if ((((((*(params)).enableHtSmps) as i32)) != 0) && (((((*(params)).send_smps_action) as i32)) != 0)) {
                    smps_param = wma_smps_mode_to_force_mode_param((*(params)).htSmpsconfig);
                    if ((smps_param) >= ((0 as i32))) {
                        __qdf_trace_noop((((54 as i32)) as u32), ((b"Send SMPS force mode: %d\0".as_ptr()) as *const u8), (((*(params)).htSmpsconfig) as i32));
                        wma_set_mimops(wma, (*(params)).smesessionId, smps_param);
                    }
                }
                wma_send_bss_color_change_enable(wma, params);
                if ((((((*(params)).enableVhtpAid) as i32)) != 0) && (((((*(params)).vhtTxBFCapable) as i32)) != 0)) {
                    wma_set_ppsconfig((*(params)).smesessionId, (((1 as i32)) as u16), (1 as i32));
                }
                if ((((((*(params)).enableAmpduPs) as i32)) != 0) && (((((((*(params)).htCapable) as i32)) != 0) || (((((*(params)).vhtCapable) as i32)) != 0)))) {
                    wma_set_ppsconfig((*(params)).smesessionId, (((3 as i32)) as u16), (1 as i32));
                }
                if (!(wmi_service_enabled((((*(wma)).wmi_handle) as *mut wmi_unified), (((156 as i32)) as u32)))) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
                is_connection_roaming_cfg_set = ((0 as i32)) != 0;
                __qdf_trace_noop((((54 as i32)) as u32), ((b"listen interval offload enabled, setting params\0".as_ptr()) as *const u8));
                status = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((123 as i32)) as u32), (((*(wma)).staMaxLIModDtim) as u32), { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((7 as i32)) as u8));
                if (((0 as u32)) != (status)) {
                    __qdf_trace_noop((((54 as i32)) as u32), ((b"failed to send wmi_vdev_param_max_li_of_moddtim\0".as_ptr()) as *const u8));
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                ucfg_mlme_get_connection_roaming_ini_present((*(wma)).psoc, (((&raw mut (is_connection_roaming_cfg_set))) as *mut bool));
                if is_connection_roaming_cfg_set {
                    status = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((170 as i32)) as u32), (((*(wma)).sta_max_li_mod_dtim_ms) as u32), { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((7 as i32)) as u8));
                    if (((0 as u32)) != (status)) {
                        __qdf_trace_noop((((54 as i32)) as u32), ((b"failed to send wmi_vdev_param_max_li_of_moddtim_ms\0".as_ptr()) as *const u8));
                        __kforge_lbl = 4; continue '__kforge_sm;
                    }
                }
                status = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((124 as i32)) as u32), (((*(wma)).staDynamicDtim) as u32), { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((7 as i32)) as u8));
                if (((0 as u32)) != (status)) {
                    __qdf_trace_noop((((54 as i32)) as u32), ((b"failed to send wmi_vdev_param_dyndtim_cnt\0".as_ptr()) as *const u8));
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                status = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((195 as i32)) as u32), (((*(wma)).staTelesDtim) as u32), { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((7 as i32)) as u8));
                if (((0 as u32)) != (status)) {
                    __qdf_trace_noop((((54 as i32)) as u32), ((b"failed to send wmi_vdev_param_telescopic_dtim_cnt\0".as_ptr()) as *const u8));
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                status = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((196 as i32)) as u32), (((*(wma)).minTelesDtimlvl) as u32), { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((7 as i32)) as u8));
                if (((0 as u32)) != (status)) {
                    __qdf_trace_noop((((54 as i32)) as u32), ((b"failed to send wmi_vdev_param_min_teles_dtim_lvl\0".as_ptr()) as *const u8));
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                vdev = wlan_objmgr_get_vdev_by_id_from_psoc((*(wma)).psoc, (*(params)).smesessionId, (((8 as i32)) as u32));
                if (!(!(vdev).is_null())) {
                    __qdf_trace_noop((((54 as i32)) as u32), ((b"Invalid vdev\0".as_ptr()) as *const u8));
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                if (!(ucfg_pmo_get_moddtim_user_enable(vdev))) {
                    moddtim = (((*(wma)).staModDtim) as u32);
                    status = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((122 as i32)) as u32), moddtim, { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((7 as i32)) as u8));
                    if (((0 as u32)) != (status)) {
                        __qdf_trace_noop((((54 as i32)) as u32), ((b"failed to send wmi_vdev_param_moddtim_cnt\0".as_ptr()) as *const u8));
                        __kforge_lbl = 1; continue '__kforge_sm;
                    }
                } else {
                    if (((((ucfg_pmo_get_moddtim_user_enable(vdev)) as i32)) != 0) && ((!(ucfg_pmo_get_moddtim_user_active(vdev))))) {
                        moddtim = ucfg_pmo_get_moddtim_user(vdev);
                        status = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((122 as i32)) as u32), moddtim, { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((7 as i32)) as u8));
                        if (((0 as u32)) != (status)) {
                            __qdf_trace_noop((((54 as i32)) as u32), ((b"failed to send wmi_vdev_param_moddtim_cnt\0".as_ptr()) as *const u8));
                            __kforge_lbl = 1; continue '__kforge_sm;
                        }
                    }
                }
                status = wma_send_multi_pdev_vdev_set_params((((1 as i32)) as u32), (*(params)).smesessionId, (((&raw mut (setparam))) as *mut dev_set_param), index);
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to send DTIM vdev setparams\0".as_ptr()) as *const u8), ((b"wma_add_sta_req_sta_mode\0".as_ptr()) as *const u8));
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: rel_ref
            1 => {
                if !(vdev).is_null() {
                    wlan_objmgr_vdev_release_ref(vdev, (((8 as i32)) as u32));
                }
                __kforge_lbl = 3; continue '__kforge_sm;
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: __kf_if_else_0
            2 => {
                {
                    __qdf_trace_noop((((54 as i32)) as u32), ((b"listen interval offload is not set\0".as_ptr()) as *const u8));
                }
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_if_end_0
            3 => {
                (*(params)).nss = (((*(iface)).nss) as u32);
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: out
            4 => {
                (*(iface)).aid = (*(params)).assocId;
                if peer_assoc_cnf {
                    return;
                }
                (*(params)).status = status;
                __qdf_trace_noop((((54 as i32)) as u32), ((b"vdev_id %d aid %d sta mac %pM status %d\0".as_ptr()) as *const u8), (((*(params)).smesessionId) as i32), (((*(iface)).aid) as i32), (((&raw mut (*(params)).bssId)) as *mut u8), (*(params)).status);
                if (((!(wlan_cm_is_roam_sync_in_progress((*(wma)).psoc, (*(params)).smesessionId)))) && ((!(((mlme_get_roam_state((*(wma)).psoc, (*(params)).smesessionId)) == ((((6 as i32)) as u32))))))) {
                    wma_send_msg_high_priority(wma, (((4130 as i32)) as u16), ((params) as *mut core::ffi::c_void), (0 as u32));
                }
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 6148
unsafe extern "C" fn wma_delete_sta_req_ap_mode(mut wma: *mut t_wma_handle, mut del_sta: *mut tDeleteStaParams) {
    let mut msg: *mut wma_target_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_target_req);
    let mut qdf_status: u32 = 0 as u32;
    '__lbl_send_del_rsp: {
        qdf_status = wma_remove_peer(wma, (((&raw mut (*(del_sta)).staMac)) as *mut u8), (*(del_sta)).smesessionId, ((0 as i32)) != 0);
        if (((0 as u32)) != (qdf_status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wma_remove_peer failed\0".as_ptr()) as *const u8), ((b"wma_delete_sta_req_ap_mode\0".as_ptr()) as *const u8));
            (*(del_sta)).status = (((16 as i32)) as u32);
            break '__lbl_send_del_rsp;
        }
        (*(del_sta)).status = (0 as u32);
        if wmi_service_enabled((((*(wma)).wmi_handle) as *mut wmi_unified), (((110 as i32)) as u32)) {
            msg = wma_fill_hold_req(wma, (*(del_sta)).smesessionId, (((4131 as i32)) as u32), (((2 as i32)) as u8), (((&raw mut (*(del_sta)).staMac)) as *mut u8), ((del_sta) as *mut core::ffi::c_void), (((8000 as i32)) as u32));
            if (!(!(msg).is_null())) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate request. vdev_id %d\0".as_ptr()) as *const u8), ((b"wma_delete_sta_req_ap_mode\0".as_ptr()) as *const u8), (((*(del_sta)).smesessionId) as i32));
                wma_remove_req(wma, (*(del_sta)).smesessionId, (((2 as i32)) as u8));
                (*(del_sta)).status = (((2 as i32)) as u32);
                break '__lbl_send_del_rsp;
            }
            wma_acquire_wakelock((((&raw mut (*(wma)).wmi_cmd_rsp_wake_lock)) as *mut qdf_wake_lock), (((3000 as i32)) as u32));
            return;
        }
    } // label: send_del_rsp
    if ((*(del_sta)).respReqd) != 0 {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Sending del rsp to umac (status: %d)\0".as_ptr()) as *const u8), (*(del_sta)).status);
        wma_send_msg_high_priority(wma, (((4132 as i32)) as u16), ((del_sta) as *mut core::ffi::c_void), (0 as u32));
    }
}

// source line 6201
unsafe extern "C" fn wma_del_tdls_sta(mut wma: *mut t_wma_handle, mut del_sta: *mut tDeleteStaParams) {
    let mut peer_state: *mut tdls_peer_update_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_peer_update_state);
    let mut msg: *mut wma_target_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_target_req);
    let mut status: i32 = 0 as i32;
    '__lbl_send_del_rsp: {
        peer_state = ((__qdf_mem_malloc((1092u64), ((b"wma_del_tdls_sta\0".as_ptr()) as *const u8), (((6207 as i32)) as u32))) as *mut tdls_peer_update_state);
        if (!(!(peer_state).is_null())) {
            (*(del_sta)).status = (((2 as i32)) as u32);
            break '__lbl_send_del_rsp;
        }
        (*(peer_state)).peer_state = (((2 as i32)) as u32);
        (*(peer_state)).vdev_id = (((*(del_sta)).smesessionId) as u32);
        (*(peer_state)).resp_reqd = ((*(del_sta)).respReqd) != 0;
        qdf_mem_copy((((((&raw mut (*(peer_state)).peer_macaddr)) as *mut [u8; 6])) as *mut core::ffi::c_void), (((((&raw mut (*(del_sta)).staMac)) as *mut [u8; 6])) as *const core::ffi::c_void), (((6u64)) as u32));
        __qdf_trace_noop((((54 as i32)) as u32), ((b"sending tdls_peer_state for peer mac: %pM, peerState: %d\0".as_ptr()) as *const u8), (((&raw mut (*(peer_state)).peer_macaddr)) as *mut u8), (*(peer_state)).peer_state);
        status = wma_update_tdls_peer_state(((wma) as *mut core::ffi::c_void), peer_state);
        if ((status) < ((0 as i32))) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wma_update_tdls_peer_state returned failure\0".as_ptr()) as *const u8), ((b"wma_del_tdls_sta\0".as_ptr()) as *const u8));
            (*(del_sta)).status = (((16 as i32)) as u32);
            break '__lbl_send_del_rsp;
        }
        if ((((((*(del_sta)).respReqd) as i32)) != 0) && ((((wmi_service_enabled((((*(wma)).wmi_handle) as *mut wmi_unified), (((110 as i32)) as u32))) as i32)) != 0)) {
            (*(del_sta)).status = (0 as u32);
            msg = wma_fill_hold_req(wma, (*(del_sta)).smesessionId, (((4131 as i32)) as u32), (((2 as i32)) as u8), (((&raw mut (*(del_sta)).staMac)) as *mut u8), ((del_sta) as *mut core::ffi::c_void), (((8000 as i32)) as u32));
            if (!(!(msg).is_null())) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate vdev_id %d\0".as_ptr()) as *const u8), ((b"wma_del_tdls_sta\0".as_ptr()) as *const u8), (((*(del_sta)).smesessionId) as i32));
                wma_remove_req(wma, (*(del_sta)).smesessionId, (((2 as i32)) as u8));
                (*(del_sta)).status = (((2 as i32)) as u32);
                break '__lbl_send_del_rsp;
            }
            wma_acquire_wakelock((((&raw mut (*(wma)).wmi_cmd_rsp_wake_lock)) as *mut qdf_wake_lock), (((3000 as i32)) as u32));
        }
        return;
    } // label: send_del_rsp
    if ((*(del_sta)).respReqd) != 0 {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Sending del rsp to umac (status: %d)\0".as_ptr()) as *const u8), (*(del_sta)).status);
        wma_send_msg_high_priority(wma, (((4132 as i32)) as u16), ((del_sta) as *mut core::ffi::c_void), (0 as u32));
    }
}

// source line 6273
unsafe extern "C" fn wma_delete_sta_req_sta_mode(mut wma: *mut t_wma_handle, mut params: *mut tDeleteStaParams) {
    let mut status: u32 = (0 as u32);
    let mut iface: *mut wma_txrx_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
    if wmi_service_enabled((((*(wma)).wmi_handle) as *mut wmi_unified), (((156 as i32)) as u32)) {
        let mut vdev: *mut wlan_objmgr_vdev = wlan_objmgr_get_vdev_by_id_from_psoc((*(wma)).psoc, (*(params)).smesessionId, (((8 as i32)) as u32));
        if !(vdev).is_null() {
            if ucfg_pmo_get_moddtim_user_enable(vdev) {
                ucfg_pmo_set_moddtim_user_enable(vdev, ((0 as i32)) != 0);
            }
            wlan_objmgr_vdev_release_ref(vdev, (((8 as i32)) as u32));
        }
    }
    iface = (((((*(wma)).interfaces).wrapping_offset(((*(params)).smesessionId) as isize))) as *mut wma_txrx_node);
    (*(iface)).uapsd_cached_val = (0 as u32);
    if (((4 as i32)) == ((((*(params)).staType) as i32))) {
        wma_del_tdls_sta(wma, params);
        return;
    }
    (*(params)).status = status;
    if ((*(params)).respReqd) != 0 {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"vdev_id %d status %d\0".as_ptr()) as *const u8), (((*(params)).smesessionId) as i32), status);
        wma_send_msg_high_priority(wma, (((4132 as i32)) as u16), ((params) as *mut core::ffi::c_void), (0 as u32));
    }
}

// source line 6310
unsafe extern "C" fn wma_sap_prevent_runtime_pm(mut wma: *mut t_wma_handle) {
    qdf_runtime_pm_prevent_suspend((((&raw mut (*(wma)).sap_prevent_runtime_pm_lock)) as *mut qdf_runtime_lock));
}

// source line 6315
unsafe extern "C" fn wma_sap_allow_runtime_pm(mut wma: *mut t_wma_handle) {
    qdf_runtime_pm_allow_suspend((((&raw mut (*(wma)).sap_prevent_runtime_pm_lock)) as *mut qdf_runtime_lock));
}

// source line 6320
unsafe extern "C" fn wma_ndp_prevent_runtime_pm(mut wma: *mut t_wma_handle) {
    qdf_runtime_pm_prevent_suspend((((&raw mut (*(wma)).ndp_prevent_runtime_pm_lock)) as *mut qdf_runtime_lock));
}

// source line 6325
unsafe extern "C" fn wma_ndp_allow_runtime_pm(mut wma: *mut t_wma_handle) {
    qdf_runtime_pm_allow_suspend((((&raw mut (*(wma)).ndp_prevent_runtime_pm_lock)) as *mut qdf_runtime_lock));
}

// source line 6338
unsafe extern "C" fn wma_add_sta_allow_sta_mode_vote_link(mut oper_mode: u8) -> bool {
    return ((0 as i32)) != 0;
}

// source line 6344
unsafe extern "C" fn wma_is_vdev_in_sap_mode(mut wma: *mut t_wma_handle, mut vdev_id: u8) -> bool {
    let mut intf: *mut wma_txrx_node = (*(wma)).interfaces;
    if ((((vdev_id) as i32)) >= ((((*(wma)).max_bssid) as i32))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev_id %hu\0".as_ptr()) as *const u8), ((b"wma_is_vdev_in_sap_mode\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        {
            {
            }
        }
        return ((0 as i32)) != 0;
    }
    if ((((((*(intf).wrapping_offset((vdev_id) as isize))).r#type) == ((((1 as i32)) as u32)))) && (((((*(intf).wrapping_offset((vdev_id) as isize))).sub_type) == ((0 as u32))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 6361
unsafe extern "C" fn wma_is_vdev_in_go_mode(mut wma: *mut t_wma_handle, mut vdev_id: u8) -> bool {
    let mut intf: *mut wma_txrx_node = (*(wma)).interfaces;
    if ((((vdev_id) as i32)) >= ((((*(wma)).max_bssid) as i32))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev_id %hu\0".as_ptr()) as *const u8), ((b"wma_is_vdev_in_go_mode\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        {
            {
            }
        }
        return ((0 as i32)) != 0;
    }
    if ((((((*(intf).wrapping_offset((vdev_id) as isize))).r#type) == ((((1 as i32)) as u32)))) && (((((*(intf).wrapping_offset((vdev_id) as isize))).sub_type) == ((((3 as i32)) as u32))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 6378
unsafe extern "C" fn wma_sap_d3_wow_client_connect(mut wma: *mut t_wma_handle) {
    let mut num_clients: u32 = ((qdf_atomic_inc_return((((&raw mut (*(wma)).sap_num_clients_connected)) as *mut atomic_t))) as u32);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"sap d3 wow %d client connected\0".as_ptr()) as *const u8), num_clients);
    if ((num_clients) == ((((9 as i32)) as u32))) {
        qdf_trace_msg((((49 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: max clients connected acquire sap d3 wow wake lock\0".as_ptr()) as *const u8), ((b"wma_sap_d3_wow_client_connect\0".as_ptr()) as *const u8));
        qdf_wake_lock_acquire((((&raw mut (*(wma)).sap_d3_wow_wake_lock)) as *mut qdf_wake_lock), (((27 as i32)) as u32));
    }
}

// source line 6391
unsafe extern "C" fn wma_sap_d3_wow_client_disconnect(mut wma: *mut t_wma_handle) {
    let mut num_clients: u32 = ((qdf_atomic_dec_return((((&raw mut (*(wma)).sap_num_clients_connected)) as *mut atomic_t))) as u32);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"sap d3 wow %d client connected\0".as_ptr()) as *const u8), num_clients);
    if ((num_clients) == ((((8 as i32)) as u32))) {
        qdf_trace_msg((((49 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: max clients disconnected release sap d3 wow wake lock\0".as_ptr()) as *const u8), ((b"wma_sap_d3_wow_client_disconnect\0".as_ptr()) as *const u8));
        qdf_wake_lock_release((((&raw mut (*(wma)).sap_d3_wow_wake_lock)) as *mut qdf_wake_lock), (((27 as i32)) as u32));
    }
}

// source line 6404
unsafe extern "C" fn wma_go_d3_wow_client_connect(mut wma: *mut t_wma_handle) {
    let mut num_clients: u32 = ((qdf_atomic_inc_return((((&raw mut (*(wma)).go_num_clients_connected)) as *mut atomic_t))) as u32);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"go d3 wow %d client connected\0".as_ptr()) as *const u8), num_clients);
    if ((num_clients) == ((((9 as i32)) as u32))) {
        qdf_trace_msg((((49 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: max clients connected acquire go d3 wow wake lock\0".as_ptr()) as *const u8), ((b"wma_go_d3_wow_client_connect\0".as_ptr()) as *const u8));
        qdf_wake_lock_acquire((((&raw mut (*(wma)).go_d3_wow_wake_lock)) as *mut qdf_wake_lock), (((28 as i32)) as u32));
    }
}

// source line 6417
unsafe extern "C" fn wma_go_d3_wow_client_disconnect(mut wma: *mut t_wma_handle) {
    let mut num_clients: u32 = ((qdf_atomic_dec_return((((&raw mut (*(wma)).go_num_clients_connected)) as *mut atomic_t))) as u32);
    __qdf_trace_noop((((49 as i32)) as u32), ((b"go d3 wow %d client connected\0".as_ptr()) as *const u8), num_clients);
    if ((num_clients) == ((((8 as i32)) as u32))) {
        qdf_trace_msg((((49 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: max clients disconnected release go d3 wow wake lock\0".as_ptr()) as *const u8), ((b"wma_go_d3_wow_client_disconnect\0".as_ptr()) as *const u8));
        qdf_wake_lock_release((((&raw mut (*(wma)).go_d3_wow_wake_lock)) as *mut qdf_wake_lock), (((28 as i32)) as u32));
    }
}

// source line 6430
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_add_sta(mut wma: *mut t_wma_handle, mut add_sta: *mut tAddStaParams) {
    let mut oper_mode: u8 = (((1 as i32)) as u8);
    let mut htc_handle: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut status: u32 = (0 as u32);
    let mut vdev_id: u8 = (*(add_sta)).smesessionId;
    htc_handle = ((lmac_get_htc_hdl((*(wma)).psoc)) as *mut core::ffi::c_void);
    if (!(!(htc_handle).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HTC handle is NULL\0".as_ptr()) as *const u8), ((b"wma_add_sta\0".as_ptr()) as *const u8));
        return;
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Vdev %d BSSID %pM\0".as_ptr()) as *const u8), ((vdev_id) as i32), (((&raw mut (*(add_sta)).bssId)) as *mut u8));
    if wma_is_vdev_in_ap_mode(wma, vdev_id) {
        oper_mode = (0 as u8);
    }
    if (((((7 as i32)) as u32)) == (((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).r#type)) {
        oper_mode = (((3 as i32)) as u8);
    }
    if ((((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).r#type) == ((((9 as i32)) as u32))) {
        oper_mode = (((4 as i32)) as u8);
    }
    match ((((oper_mode) as i32)) as i128) {
        1 => '__kf_sw_1: {
            wma_add_sta_req_sta_mode(wma, add_sta);
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            wma_add_sta_req_ap_mode(wma, add_sta);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            status = wma_add_sta_ndi_mode(wma, add_sta);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            wma_add_passthru_sta(wma, add_sta);
            return;
        },
        _ => {}
    }
    if wma_is_vdev_in_sap_mode(wma, vdev_id) {
        let mut is_bus_suspend_allowed_in_sap_mode: bool = (((((wlan_pmo_get_sap_mode_bus_suspend((*(wma)).psoc)) as i32)) != 0) && ((((wmi_service_enabled((((*(wma)).wmi_handle) as *mut wmi_unified), (((230 as i32)) as u32))) as i32)) != 0));
        if (!(is_bus_suspend_allowed_in_sap_mode)) {
            htc_vote_link_up(((htc_handle) as *mut opaque_htc_handle), (((1 as i32)) as u32));
            qdf_trace_msg((((49 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: sap d0 wow\0".as_ptr()) as *const u8), ((b"wma_add_sta\0".as_ptr()) as *const u8));
        } else {
            __qdf_trace_noop((((49 as i32)) as u32), ((b"sap d3 wow\0".as_ptr()) as *const u8));
            wma_sap_d3_wow_client_connect(wma);
        }
        if (!(policy_mgr_is_vdev_ll_lt_sap((*(wma)).psoc, ((vdev_id) as u32)))) {
            wma_sap_prevent_runtime_pm(wma);
        }
        return;
    }
    if wma_is_vdev_in_go_mode(wma, vdev_id) {
        let mut is_bus_suspend_allowed_in_go_mode: bool = (((((wlan_pmo_get_go_mode_bus_suspend((*(wma)).psoc)) as i32)) != 0) && ((((wmi_service_enabled((((*(wma)).wmi_handle) as *mut wmi_unified), (((231 as i32)) as u32))) as i32)) != 0));
        if (!(is_bus_suspend_allowed_in_go_mode)) {
            htc_vote_link_up(((htc_handle) as *mut opaque_htc_handle), (((2 as i32)) as u32));
            qdf_trace_msg((((49 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: p2p go d0 wow\0".as_ptr()) as *const u8), ((b"wma_add_sta\0".as_ptr()) as *const u8));
        } else {
            qdf_trace_msg((((49 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: p2p go d3 wow\0".as_ptr()) as *const u8), ((b"wma_add_sta\0".as_ptr()) as *const u8));
            wma_go_d3_wow_client_connect(wma);
        }
        wma_sap_prevent_runtime_pm(wma);
        return;
    }
    if (((((3 as i32)) == (((oper_mode) as i32)))) && ((((0 as u32)) == (status)))) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"disable runtime pm and vote for link up\0".as_ptr()) as *const u8));
        htc_vote_link_up(((htc_handle) as *mut opaque_htc_handle), (((3 as i32)) as u32));
        wma_ndp_prevent_runtime_pm(wma);
    } else {
        if wma_add_sta_allow_sta_mode_vote_link(oper_mode) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"vote for link up\0".as_ptr()) as *const u8));
            htc_vote_link_up(((htc_handle) as *mut opaque_htc_handle), (((5 as i32)) as u32));
        }
    }
}

// source line 6523
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_delete_sta(mut wma: *mut t_wma_handle, mut del_sta: *mut tDeleteStaParams) {
    let mut oper_mode: u8 = (((1 as i32)) as u8);
    let mut vdev_id: u8 = (*(del_sta)).smesessionId;
    let mut rsp_requested: bool = ((*(del_sta)).respReqd) != 0;
    let mut htc_handle: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut status: u32 = (0 as u32);
    htc_handle = ((lmac_get_htc_hdl((*(wma)).psoc)) as *mut core::ffi::c_void);
    if (!(!(htc_handle).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HTC handle is NULL\0".as_ptr()) as *const u8), ((b"wma_delete_sta\0".as_ptr()) as *const u8));
        return;
    }
    if wma_is_vdev_in_ap_mode(wma, vdev_id) {
        oper_mode = (0 as u8);
    }
    if (((((*(del_sta)).staType) as i32)) == ((5 as i32))) {
        oper_mode = (((3 as i32)) as u8);
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"vdev %d oper_mode %d, staType %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((oper_mode) as i32), (((*(del_sta)).staType) as i32));
    match ((((oper_mode) as i32)) as i128) {
        1 => '__kf_sw_1: {
            if (((((((wlan_cm_is_roam_sync_in_progress((*(wma)).psoc, vdev_id)) as i32)) != 0) || (((mlme_get_roam_state((*(wma)).psoc, vdev_id)) == ((((6 as i32)) as u32)))))) || ((((mlo_is_roaming_in_progress((*(wma)).psoc, vdev_id)) as i32)) != 0)) {
                __qdf_trace_noop((((54 as i32)) as u32), ((b"LFR3: Del STA on vdev_id %d\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                __qdf_mem_free(((del_sta) as *mut core::ffi::c_void));
                return;
            }
            wma_delete_sta_req_sta_mode(wma, del_sta);
            if (!(rsp_requested)) {
                __qdf_mem_free(((del_sta) as *mut core::ffi::c_void));
            }
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            wma_delete_sta_req_ap_mode(wma, del_sta);
            if (((!(rsp_requested))) && ((!(wmi_service_enabled((((*(wma)).wmi_handle) as *mut wmi_unified), (((110 as i32)) as u32)))))) {
                __qdf_mem_free(((del_sta) as *mut core::ffi::c_void));
            } else {
                if (((!(rsp_requested))) && ((((*(del_sta)).status) != ((0 as u32))))) {
                    __qdf_mem_free(((del_sta) as *mut core::ffi::c_void));
                }
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            status = wma_delete_sta_req_ndi_mode(wma, del_sta);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Incorrect oper mode %d\0".as_ptr()) as *const u8), ((b"wma_delete_sta\0".as_ptr()) as *const u8), ((oper_mode) as i32));
            __qdf_mem_free(((del_sta) as *mut core::ffi::c_void));
        },
    }
    if wma_is_vdev_in_sap_mode(wma, vdev_id) {
        let mut is_bus_suspend_allowed_in_sap_mode: bool = (((((wlan_pmo_get_sap_mode_bus_suspend((*(wma)).psoc)) as i32)) != 0) && ((((wmi_service_enabled((((*(wma)).wmi_handle) as *mut wmi_unified), (((230 as i32)) as u32))) as i32)) != 0));
        if (!(is_bus_suspend_allowed_in_sap_mode)) {
            htc_vote_link_down(((htc_handle) as *mut opaque_htc_handle), (((1 as i32)) as u32));
            qdf_trace_msg((((49 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: sap d0 wow\0".as_ptr()) as *const u8), ((b"wma_delete_sta\0".as_ptr()) as *const u8));
        } else {
            __qdf_trace_noop((((49 as i32)) as u32), ((b"sap d3 wow\0".as_ptr()) as *const u8));
            wma_sap_d3_wow_client_disconnect(wma);
        }
        wma_sap_allow_runtime_pm(wma);
        return;
    }
    if wma_is_vdev_in_go_mode(wma, vdev_id) {
        let mut is_bus_suspend_allowed_in_go_mode: bool = (((((wlan_pmo_get_go_mode_bus_suspend((*(wma)).psoc)) as i32)) != 0) && ((((wmi_service_enabled((((*(wma)).wmi_handle) as *mut wmi_unified), (((231 as i32)) as u32))) as i32)) != 0));
        if (!(is_bus_suspend_allowed_in_go_mode)) {
            htc_vote_link_down(((htc_handle) as *mut opaque_htc_handle), (((2 as i32)) as u32));
            qdf_trace_msg((((49 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: p2p go d0 wow\0".as_ptr()) as *const u8), ((b"wma_delete_sta\0".as_ptr()) as *const u8));
        } else {
            qdf_trace_msg((((49 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: p2p go d3 wow\0".as_ptr()) as *const u8), ((b"wma_delete_sta\0".as_ptr()) as *const u8));
            wma_go_d3_wow_client_disconnect(wma);
        }
        wma_sap_allow_runtime_pm(wma);
        return;
    }
    if (((((3 as i32)) == (((oper_mode) as i32)))) && ((((0 as u32)) == (status)))) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"allow runtime pm and vote for link down\0".as_ptr()) as *const u8));
        htc_vote_link_down(((htc_handle) as *mut opaque_htc_handle), (((3 as i32)) as u32));
        wma_ndp_allow_runtime_pm(wma);
    } else {
        if wma_add_sta_allow_sta_mode_vote_link(oper_mode) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"vote for link down\0".as_ptr()) as *const u8));
            htc_vote_link_down(((htc_handle) as *mut opaque_htc_handle), (((5 as i32)) as u32));
        }
    }
}

// source line 6631
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_delete_bss_ho_fail(mut wma: *mut t_wma_handle, mut vdev_id: u8) {
    let mut status: u32 = 0 as u32;
    let mut iface: *mut wma_txrx_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
    let mut soc: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut resp_event: vdev_stop_response = core::mem::zeroed::<vdev_stop_response>();
    let mut vdev_stop_resp: *mut del_bss_resp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut del_bss_resp);
    let mut bssid: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rcpi_req: *mut sme_rcpi_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sme_rcpi_req);
    let mut roam_scan_stats_req: *mut sir_roam_scan_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sir_roam_scan_stats);
    '__lbl_fail_del_bss_ho_fail: {
        status = (0 as u32);
        soc = __cds_get_context((((71 as i32)) as u32), ((b"wma_delete_bss_ho_fail\0".as_ptr()) as *const u8));
        iface = (((((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))) as *mut wma_txrx_node);
        if (!(!(iface).is_null())) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: iface for vdev_id %d is already deleted\0".as_ptr()) as *const u8), ((b"wma_delete_bss_ho_fail\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            break '__lbl_fail_del_bss_ho_fail;
        }
        bssid = wma_get_vdev_bssid((*(iface)).vdev);
        if (!(!(bssid).is_null())) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid bssid\0".as_ptr()) as *const u8), ((b"wma_delete_bss_ho_fail\0".as_ptr()) as *const u8));
            status = (((16 as i32)) as u32);
            break '__lbl_fail_del_bss_ho_fail;
        }
        qdf_mem_zero(((bssid) as *mut core::ffi::c_void), (((6 as i32)) as u32));
        if !((*(iface)).psnr_req).is_null() {
            __qdf_mem_free((*(iface)).psnr_req);
            (*(iface)).psnr_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        }
        if !((*(iface)).rcpi_req).is_null() {
            rcpi_req = (*(iface)).rcpi_req;
            (*(iface)).rcpi_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sme_rcpi_req);
            __qdf_mem_free(((rcpi_req) as *mut core::ffi::c_void));
        }
        if !((*(iface)).roam_scan_stats_req).is_null() {
            roam_scan_stats_req = (*(iface)).roam_scan_stats_req;
            (*(iface)).roam_scan_stats_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sir_roam_scan_stats);
            __qdf_mem_free(((roam_scan_stats_req) as *mut core::ffi::c_void));
        }
        __qdf_trace_noop((((54 as i32)) as u32), ((b"vdev_id: %d, pausing tx_ll_queue for VDEV_STOP (del_bss)\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        cdp_fc_vdev_pause(((soc) as *mut cdp_soc_t), vdev_id, (((8 as i32)) as u32), (0 as u32));
        wma_vdev_set_pause_bit(vdev_id, (((21 as i32)) as u32));
        cdp_fc_vdev_flush(((soc) as *mut cdp_soc_t), vdev_id);
        __qdf_trace_noop((((54 as i32)) as u32), ((b"vdev_id: %d, un-pausing tx_ll_queue for VDEV_STOP rsp\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        cdp_fc_vdev_unpause(((soc) as *mut cdp_soc_t), vdev_id, (((8 as i32)) as u32), (0 as u32));
        wma_vdev_clear_pause_bit(vdev_id, (((21 as i32)) as u32));
        qdf_atomic_set((((&raw mut (*(iface)).bss_status)) as *mut atomic_t), (2 as i32));
        __qdf_trace_noop((((54 as i32)) as u32), ((b"(type %d subtype %d) BSS is stopped\0".as_ptr()) as *const u8), (*(iface)).r#type, (*(iface)).sub_type);
        status = mlme_set_vdev_stop_type((*(iface)).vdev, (((4174 as i32)) as u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set wma req msg_type for vdev_id: %d\0".as_ptr()) as *const u8), ((b"wma_delete_bss_ho_fail\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            break '__lbl_fail_del_bss_ho_fail;
        }
        (resp_event).vdev_id = vdev_id;
        status = wma_handle_vdev_stop_rsp(wma, (((&raw mut (resp_event))) as *mut vdev_stop_response));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to handle vdev stop rsp for vdev_id %d\0".as_ptr()) as *const u8), ((b"wma_delete_bss_ho_fail\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            break '__lbl_fail_del_bss_ho_fail;
        }
        return;
    } // label: fail_del_bss_ho_fail
    vdev_stop_resp = ((__qdf_mem_malloc((8u64), ((b"wma_delete_bss_ho_fail\0".as_ptr()) as *const u8), (((6706 as i32)) as u32))) as *mut del_bss_resp);
    if (!(!(vdev_stop_resp).is_null())) {
        return;
    }
    (*(vdev_stop_resp)).vdev_id = vdev_id;
    (*(vdev_stop_resp)).status = status;
    wma_send_msg_high_priority(wma, (((4175 as i32)) as u16), ((vdev_stop_resp) as *mut core::ffi::c_void), (0 as u32));
}

// source line 6723
unsafe extern "C" fn wma_wait_tx_complete(mut wma: *mut t_wma_handle, mut session_id: u32) {
    let mut max_wait_iterations: u8 = (0 as u8);
    let mut delay: u8 = (0 as u8);
    let mut val: cdp_config_param_t = core::mem::zeroed::<cdp_config_param_t>();
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"wma_wait_tx_complete\0".as_ptr()) as *const u8));
    let mut status: u32 = 0 as u32;
    if (!(wma_is_vdev_valid(session_id))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Vdev is not valid: %d\0".as_ptr()) as *const u8), ((b"wma_wait_tx_complete\0".as_ptr()) as *const u8), session_id);
        return;
    }
    status = ucfg_mlme_get_delay_before_vdev_stop((*(wma)).psoc, (((&raw mut (delay))) as *mut u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get delay before vdev stop\0".as_ptr()) as *const u8), ((b"wma_wait_tx_complete\0".as_ptr()) as *const u8));
    }
    max_wait_iterations = (({ let __a: i32 = ((delay) as i32); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u8);
    if (cdp_txrx_get_pdev_param(((soc) as *mut cdp_soc_t), wlan_objmgr_pdev_get_pdev_id((*(wma)).pdev), (((19 as i32)) as u32), (((&raw mut (val))) as *mut cdp_config_param_t))) != 0 {
        return;
    }
    '__kf_loop_1: while ((((val).cdp_pdev_param_tx_pending) != 0) && ((((max_wait_iterations) as i32)) != 0)) {
        qdf_trace_msg((((54 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Waiting for outstanding packet to drain\0".as_ptr()) as *const u8), ((b"wma_wait_tx_complete\0".as_ptr()) as *const u8));
        qdf_wait_for_event_completion((((&raw mut (*(wma)).tx_queue_empty_event)) as *mut qdf_evt), (((2 as i32)) as u32));
        if (cdp_txrx_get_pdev_param(((soc) as *mut cdp_soc_t), wlan_objmgr_pdev_get_pdev_id((*(wma)).pdev), (((19 as i32)) as u32), (((&raw mut (val))) as *mut cdp_config_param_t))) != 0 {
            return;
        }
        { let __old = max_wait_iterations; let __nv = (__old).wrapping_sub(1); max_wait_iterations = __nv; __old };
    }
}

// source line 6758
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_delete_bss(mut wma: *mut t_wma_handle, mut vdev_id: u8) {
    let mut peer_exist: bool = false;
    let mut status: u32 = 0 as u32;
    let mut tx_pending: u32 = 0 as u32;
    let mut val: cdp_config_param_t = core::mem::zeroed::<cdp_config_param_t>();
    let mut roam_synch_in_progress: bool = false;
    let mut iface: *mut wma_txrx_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
    let mut soc: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut bssid: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut params: *mut del_bss_resp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut del_bss_resp);
    let mut addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut bssid_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rcpi_req: *mut sme_rcpi_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sme_rcpi_req);
    let mut roam_scan_stats_req: *mut sir_roam_scan_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sir_roam_scan_stats);
    let mut vdev_stop_rsp: vdev_stop_response = core::mem::zeroed::<vdev_stop_response>();
    '__lbl_out: {
        '__lbl_detach_peer: {
            peer_exist = ((0 as i32)) != 0;
            status = (0 as u32);
            tx_pending = (0 as u32);
            roam_synch_in_progress = ((0 as i32)) != 0;
            soc = __cds_get_context((((71 as i32)) as u32), ((b"wma_delete_bss\0".as_ptr()) as *const u8));
            iface = (((((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))) as *mut wma_txrx_node);
            if (((!(!(iface).is_null()))) || ((!(!((*(iface)).vdev).is_null())))) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev id %d is already deleted\0".as_ptr()) as *const u8), ((b"wma_delete_bss\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                break '__lbl_out;
            }
            status = wlan_vdev_get_bss_peer_mac((*(iface)).vdev, (((&raw mut (bssid))) as *mut qdf_mac_addr));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev id %d : failed to get bssid\0".as_ptr()) as *const u8), ((b"wma_delete_bss\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                if cm_get_ho_disconnect_pending((*(iface)).vdev) {
                    qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: handle by ho fail\0".as_ptr()) as *const u8), ((b"wma_delete_bss\0".as_ptr()) as *const u8));
                    wma_delete_bss_ho_fail(wma, vdev_id);
                    return;
                }
                break '__lbl_out;
            }
            addr = wlan_vdev_mlme_get_macaddr((*(iface)).vdev);
            if (!(!(addr).is_null())) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev id %d : failed to get macaddr\0".as_ptr()) as *const u8), ((b"wma_delete_bss\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                break '__lbl_out;
            }
            if (((((7 as i32)) as u32)) == (((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).r#type)) {
                peer_exist = wma_cdp_find_peer_by_addr(addr);
            } else {
                peer_exist = wma_cdp_find_peer_by_addr((((&raw mut (bssid).bytes)) as *mut u8));
            }
            if (!(peer_exist)) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to find peer %pM\0".as_ptr()) as *const u8), ((b"wma_delete_bss\0".as_ptr()) as *const u8), (((&raw mut (bssid).bytes)) as *mut u8));
                status = (((16 as i32)) as u32);
                break '__lbl_out;
            }
            bssid_addr = wma_get_vdev_bssid(((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).vdev);
            if (!(!(bssid_addr).is_null())) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to bssid for vdev_%d\0".as_ptr()) as *const u8), ((b"wma_delete_bss\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                status = (((16 as i32)) as u32);
                break '__lbl_out;
            }
            qdf_mem_zero(((bssid_addr) as *mut core::ffi::c_void), (((6 as i32)) as u32));
            wma_delete_invalid_peer_entries(vdev_id, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8));
            if !((*(iface)).psnr_req).is_null() {
                __qdf_mem_free((*(iface)).psnr_req);
                (*(iface)).psnr_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            }
            if !((*(iface)).rcpi_req).is_null() {
                rcpi_req = (*(iface)).rcpi_req;
                (*(iface)).rcpi_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sme_rcpi_req);
                __qdf_mem_free(((rcpi_req) as *mut core::ffi::c_void));
            }
            if !((*(iface)).roam_scan_stats_req).is_null() {
                roam_scan_stats_req = (*(iface)).roam_scan_stats_req;
                (*(iface)).roam_scan_stats_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sir_roam_scan_stats);
                __qdf_mem_free(((roam_scan_stats_req) as *mut core::ffi::c_void));
            }
            if (((((((wlan_cm_is_roam_sync_in_progress((*(wma)).psoc, vdev_id)) as i32)) != 0) || (((mlme_get_roam_state((*(wma)).psoc, vdev_id)) == ((((6 as i32)) as u32)))))) || ((((mlo_is_roaming_in_progress((*(wma)).psoc, vdev_id)) as i32)) != 0)) {
                roam_synch_in_progress = ((1 as i32)) != 0;
                __qdf_trace_noop((((54 as i32)) as u32), ((b"LFR3: Setting vdev_up to FALSE for vdev:%d\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                break '__lbl_detach_peer;
            }
            status = mlme_set_vdev_stop_type((*(iface)).vdev, (((4135 as i32)) as u32));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set wma req msg_type for vdev_id: %d\0".as_ptr()) as *const u8), ((b"wma_delete_bss\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                break '__lbl_out;
            }
            cdp_txrx_get_pdev_param(((soc) as *mut cdp_soc_t), wlan_objmgr_pdev_get_pdev_id((*(wma)).pdev), (((19 as i32)) as u32), (((&raw mut (val))) as *mut cdp_config_param_t));
            tx_pending = (val).cdp_pdev_param_tx_pending;
            __qdf_trace_noop((((54 as i32)) as u32), ((b"Outstanding msdu packets: %u\0".as_ptr()) as *const u8), tx_pending);
            wma_wait_tx_complete(wma, ((vdev_id) as u32));
            cdp_txrx_get_pdev_param(((soc) as *mut cdp_soc_t), wlan_objmgr_pdev_get_pdev_id((*(wma)).pdev), (((19 as i32)) as u32), (((&raw mut (val))) as *mut cdp_config_param_t));
            if (tx_pending) != 0 {
                __qdf_trace_noop((((54 as i32)) as u32), ((b"Outstanding msdu packets before VDEV_STOP : %u\0".as_ptr()) as *const u8), tx_pending);
            }
            __qdf_trace_noop((((54 as i32)) as u32), ((b"vdev_id: %d, pausing tx_ll_queue for VDEV_STOP (del_bss)\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            wma_vdev_set_pause_bit(vdev_id, (((21 as i32)) as u32));
            cdp_fc_vdev_pause(((soc) as *mut cdp_soc_t), vdev_id, (((8 as i32)) as u32), (0 as u32));
            if (wma_send_vdev_stop_to_fw(wma, vdev_id)) != 0 {
                vdev_stop_rsp = { let mut __init: vdev_stop_response = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send vdev stop to FW, explicitly invoke vdev stop rsp\0".as_ptr()) as *const u8), ((b"wma_delete_bss\0".as_ptr()) as *const u8));
                (vdev_stop_rsp).vdev_id = vdev_id;
                wma_handle_vdev_stop_rsp(wma, (((&raw mut (vdev_stop_rsp))) as *mut vdev_stop_response));
                qdf_atomic_set((((&raw mut (*(iface)).bss_status)) as *mut atomic_t), (2 as i32));
            }
            __qdf_trace_noop((((54 as i32)) as u32), ((b"bssid %pM vdev_id %d\0".as_ptr()) as *const u8), (((&raw mut (bssid).bytes)) as *mut u8), ((vdev_id) as i32));
            return;
        } // label: detach_peer
        wma_remove_peer(wma, (((&raw mut (bssid).bytes)) as *mut u8), vdev_id, roam_synch_in_progress);
        if roam_synch_in_progress {
            return;
        }
    } // label: out
    if ((mlme_get_roam_state((*(wma)).psoc, vdev_id)) == ((((6 as i32)) as u32))) {
        return;
    }
    params = ((__qdf_mem_malloc((8u64), ((b"wma_delete_bss\0".as_ptr()) as *const u8), (((6897 as i32)) as u32))) as *mut del_bss_resp);
    if (!(!(params).is_null())) {
        return;
    }
    (*(params)).vdev_id = vdev_id;
    (*(params)).status = status;
    wma_send_msg_high_priority(wma, (((4136 as i32)) as u16), ((params) as *mut core::ffi::c_void), (0 as u32));
}

// source line 6913
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_find_vdev_by_type(mut wma: *mut t_wma_handle, mut r#type: i32) -> i32 {
    let mut vdev_id: i32 = (0 as i32);
    let mut intf: *mut wma_txrx_node = (*(wma)).interfaces;
    {
        vdev_id = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = vdev_id; let __nv = (__old).wrapping_add(1); vdev_id = __nv; __old }; }
            if !(((vdev_id) < ((((*(wma)).max_bssid) as i32)))) { break '__kf_loop_1; }
            if !(intf).is_null() {
                if ((((*(intf).wrapping_offset((vdev_id) as isize))).r#type) == (((r#type) as u32))) {
                    return vdev_id;
                }
            }
        }
    }
    return ((14 as i32)).wrapping_neg();
}

// source line 6928
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_vdev_intrabss_fwd(mut wma_handle: *mut t_wma_handle, mut pdis_intra_fwd: *mut sDisableIntraBssFwd) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"intra_fwd:vdev(%d) intrabss_dis=%s\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(pdis_intra_fwd)).sessionId)) as *const u16)) as i32), (if (((core::ptr::read_unaligned(((&raw mut (*(pdis_intra_fwd)).disableintrabssfwd)) as *const bool)) as i32)) != 0 { ((b"true\0".as_ptr()) as *mut u8) } else { ((b"false\0".as_ptr()) as *mut u8) }));
    vdev = ((*((*(wma_handle)).interfaces).wrapping_offset((core::ptr::read_unaligned(((&raw mut (*(pdis_intra_fwd)).sessionId)) as *const u16)) as isize))).vdev;
    cdp_cfg_vdev_rx_set_intrabss_fwd(((__cds_get_context((((71 as i32)) as u32), ((b"wma_set_vdev_intrabss_fwd\0".as_ptr()) as *const u8))) as *mut cdp_soc_t), ((core::ptr::read_unaligned(((&raw mut (*(pdis_intra_fwd)).sessionId)) as *const u16)) as u8), core::ptr::read_unaligned(((&raw mut (*(pdis_intra_fwd)).disableintrabssfwd)) as *const bool));
}

// source line 6951
unsafe extern "C" fn wma_get_pdev_from_scn_handle(mut scn_handle: *mut core::ffi::c_void) -> *mut wlan_objmgr_pdev {
    let mut wma_handle: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    if (!(!(scn_handle).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid scn handle\0".as_ptr()) as *const u8), ((b"wma_get_pdev_from_scn_handle\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    }
    wma_handle = ((scn_handle) as *mut t_wma_handle);
    return (*(wma_handle)).pdev;
}

// source line 6964
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_store_pdev(mut wma_ctx: *mut core::ffi::c_void, mut pdev: *mut wlan_objmgr_pdev) {
    let mut wma: *mut t_wma_handle = ((wma_ctx) as *mut t_wma_handle);
    let mut status: u32 = wlan_objmgr_pdev_try_get_ref(pdev, (((8 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        (*(wma)).pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
        return;
    }
    (*(wma)).pdev = pdev;
    target_if_store_pdev_target_if_ctx(Some(wma_get_pdev_from_scn_handle));
    target_pdev_set_wmi_handle((*((*(wma)).pdev)).tgt_if_handle, (((*(wma)).wmi_handle) as *mut wmi_unified));
}

// source line 6990
unsafe extern "C" fn wma_vdev_reset_beacon_interval_timer(mut data: *mut core::ffi::c_void) {
    let mut wma: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut req: *mut wma_beacon_interval_reset_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_beacon_interval_reset_req);
    let mut beacon_interval: u16 = 0 as u16;
    let mut vdev_id: u8 = 0 as u8;
    '__lbl_end: {
        req = ((data) as *mut wma_beacon_interval_reset_req);
        beacon_interval = (*(req)).interval;
        vdev_id = (*(req)).vdev_id;
        wma = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_vdev_reset_beacon_interval_timer\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
        if (!(!(wma).is_null())) {
            break '__lbl_end;
        }
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Change beacon interval back to %d\0".as_ptr()) as *const u8), ((beacon_interval) as i32));
        wma_update_beacon_interval(wma, vdev_id, beacon_interval);
    } // label: end
    qdf_timer_stop((((&raw mut (*(req)).event_timeout)) as *mut __qdf_timer_t));
    qdf_timer_free((((&raw mut (*(req)).event_timeout)) as *mut __qdf_timer_t));
    __qdf_mem_free(((req) as *mut core::ffi::c_void));
}

// source line 7012
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_fill_beacon_interval_reset_req(mut wma: *mut t_wma_handle, mut vdev_id: u8, mut beacon_interval: u16, mut timeout: u32) -> i32 {
    let mut req: *mut wma_beacon_interval_reset_req = ((__qdf_mem_malloc((64u64), ((b"wma_fill_beacon_interval_reset_req\0".as_ptr()) as *const u8), (((7017 as i32)) as u32))) as *mut wma_beacon_interval_reset_req);
    if (!(!(req).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"vdev_id %d \0".as_ptr()) as *const u8), ((vdev_id) as i32));
    (*(req)).vdev_id = vdev_id;
    (*(req)).interval = beacon_interval;
    qdf_timer_init((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut (*(req)).event_timeout)) as *mut __qdf_timer_t), Some(wma_vdev_reset_beacon_interval_timer), ((req) as *mut core::ffi::c_void), (0 as u32));
    qdf_timer_start((((&raw mut (*(req)).event_timeout)) as *mut __qdf_timer_t), ((timeout) as i32));
    return (0 as i32);
}

// source line 7031
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_set_wlm_latency_level(mut wma_ptr: *mut core::ffi::c_void, mut latency_params: *mut wlm_latency_level_param) -> u32 {
    let mut ret: u32 = 0 as u32;
    let mut wma: *mut t_wma_handle = ((wma_ptr) as *mut t_wma_handle);
    __qdf_trace_noop((((54 as i32)) as u32), ((b"set latency level %d, fw wlm_latency_flags 0x%x\0".as_ptr()) as *const u8), (((*(latency_params)).wlm_latency_level) as i32), (*(latency_params)).wlm_latency_flags);
    ret = wmi_unified_wlm_latency_level_cmd((((*(wma)).wmi_handle) as *mut wmi_unified), latency_params);
    if (((0 as u32)) != (ret)) {
        qdf_trace_msg((((54 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Failed to set latency level\0".as_ptr()) as *const u8), ((b"wma_set_wlm_latency_level\0".as_ptr()) as *const u8));
    }
    return ret;
}

// source line 7049
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_add_bss_peer_sta(mut vdev_id: u8, mut bssid: *mut u8, mut is_resp_required: bool, mut mld_mac: *mut u8, mut is_assoc_peer: bool) -> u32 {
    let mut wma: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut status: u32 = 0 as u32;
    '__lbl_err: {
        status = (((16 as i32)) as u32);
        wma = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_add_bss_peer_sta\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
        if (!(!(wma).is_null())) {
            break '__lbl_err;
        }
        if is_resp_required {
            status = wma_create_sta_mode_bss_peer(wma, bssid, (0 as u32), vdev_id, mld_mac, is_assoc_peer);
        } else {
            status = wma_create_peer(wma, bssid, (core::ptr::null_mut::<core::ffi::c_void>() as *mut tAddStaParams), (0 as u32), vdev_id, mld_mac, is_assoc_peer);
        }
    } // label: err
    return status;
    0 as u32
}

// source line 7073
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_send_vdev_stop(mut vdev_id: u8) -> u32 {
    let mut wma: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"wma_send_vdev_stop\0".as_ptr()) as *const u8));
    let mut status: u32 = 0 as u32;
    wma = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_send_vdev_stop\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    if (!(!(wma).is_null())) {
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"vdev_id: %d, pausing tx_ll_queue for VDEV_STOP\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    cdp_fc_vdev_pause(((soc) as *mut cdp_soc_t), vdev_id, (((8 as i32)) as u32), (0 as u32));
    status = mlme_set_vdev_stop_type(((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).vdev, (((4173 as i32)) as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((54 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: Failed to set wma req msg_type for vdev_id %d\0".as_ptr()) as *const u8), ((b"wma_send_vdev_stop\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((16 as i32)) as u32);
    }
    wma_vdev_set_pause_bit(vdev_id, (((21 as i32)) as u32));
    status = wma_send_vdev_stop_to_fw(wma, vdev_id);
    if (((0 as u32)) != (status)) {
        let mut resp_event: vdev_stop_response = core::mem::zeroed::<vdev_stop_response>();
        qdf_trace_msg((((54 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: vdev %d Failed to send vdev stop\0".as_ptr()) as *const u8), ((b"wma_send_vdev_stop\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        (resp_event).vdev_id = vdev_id;
        mlme_set_connection_fail(((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).vdev, ((0 as i32)) != 0);
        wma_handle_vdev_stop_rsp(wma, (((&raw mut (resp_event))) as *mut vdev_stop_response));
    }
    return (0 as u32);
}

// source line 7129
unsafe extern "C" fn wma_verify_rate_code(mut rate_code: u32, mut band: u32) -> bool {
    let mut preamble: u8 = 0 as u8;
    let mut nss: u8 = 0 as u8;
    let mut rate: u8 = 0 as u8;
    let mut valid: bool = ((1 as i32)) != 0;
    preamble = ((((((rate_code) & ((((192 as i32)) as u32)))) >> (((6 as i32)) as u32))) as u8);
    nss = ((((((rate_code) & ((((48 as i32)) as u32)))) >> (((4 as i32)) as u32))) as u8);
    rate = ((((rate_code) & ((((15 as i32)) as u32)))) as u8);
    match ((((preamble) as i32)) as i128) {
        1 => '__kf_sw_1: {
            if ((((((((nss) as i32)) != ((0 as i32)))) || (((((rate) as i32)) > ((3 as i32)))))) || (((band) == ((((2 as i32)) as u32))))) {
                valid = ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            if ((((((nss) as i32)) != ((0 as i32)))) || (((((rate) as i32)) > ((7 as i32))))) {
                valid = ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            if ((((((nss) as i32)) != ((0 as i32)))) || (((((rate) as i32)) > ((7 as i32))))) {
                valid = ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            if ((((((nss) as i32)) != ((0 as i32)))) || (((((rate) as i32)) > ((9 as i32))))) {
                valid = ((0 as i32)) != 0;
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return valid;
}

// source line 7167
unsafe extern "C" fn wma_vdev_mgmt_tx_rate(mut info: *mut dev_set_param) -> u32 {
    let mut cfg_val: u32 = 0 as u32;
    let mut band: u32 = (0 as u32);
    let mut status: u32 = 0 as u32;
    let mut mac: *mut mac_context = ((__cds_get_context((((53 as i32)) as u32), ((b"wma_vdev_mgmt_tx_rate\0".as_ptr()) as *const u8))) as *mut mac_context);
    if (!(!(mac).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get mac\0".as_ptr()) as *const u8), ((b"wma_vdev_mgmt_tx_rate\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    cfg_val = ((((*((*(mac)).mlme_cfg)).sap_cfg).rate_tx_mgmt) as u32);
    band = (0 as u32);
    if ((((cfg_val) == ((((255 as i32)) as u32)))) || ((!(wma_verify_rate_code(cfg_val, band))))) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"default WNI_CFG_RATE_FOR_TX_MGMT, ignore\0".as_ptr()) as *const u8));
        status = (((16 as i32)) as u32);
    } else {
        (*(info)).param_id = (((6 as i32)) as u32);
        (*(info)).param_value = cfg_val;
        status = (0 as u32);
    }
    return status;
}

// source line 7199
unsafe extern "C" fn wma_vdev_mgmt_perband_tx_rate(mut info: *mut dev_set_param) -> u32 {
    let mut cfg_val: u32 = 0 as u32;
    let mut per_band_mgmt_tx_rate: u32 = (0 as u32);
    let mut band: u32 = (0 as u32);
    let mut mac: *mut mac_context = ((__cds_get_context((((53 as i32)) as u32), ((b"wma_vdev_mgmt_perband_tx_rate\0".as_ptr()) as *const u8))) as *mut mac_context);
    if (!(!(mac).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get mac\0".as_ptr()) as *const u8), ((b"wma_vdev_mgmt_perband_tx_rate\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    cfg_val = ((((*((*(mac)).mlme_cfg)).sap_cfg).rate_tx_mgmt_2g) as u32);
    band = (((1 as i32)) as u32);
    if ((((cfg_val) == ((((255 as i32)) as u32)))) || ((!(wma_verify_rate_code(cfg_val, band))))) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"use default 2G MGMT rate.\0".as_ptr()) as *const u8));
        { let __old = per_band_mgmt_tx_rate; let __nv = (__old & ((((!((1073741824 as i32)))) as u32))); per_band_mgmt_tx_rate = __nv; __nv };
    } else {
        { let __old = per_band_mgmt_tx_rate; let __nv = (__old | ((((1073741824 as i32)) as u32))); per_band_mgmt_tx_rate = __nv; __nv };
        { let __old = per_band_mgmt_tx_rate; let __nv = (__old | (((cfg_val) & ((((2047 as i32)) as u32))))); per_band_mgmt_tx_rate = __nv; __nv };
    }
    cfg_val = ((((*((*(mac)).mlme_cfg)).sap_cfg).rate_tx_mgmt) as u32);
    band = (((2 as i32)) as u32);
    if ((((cfg_val) == ((((255 as i32)) as u32)))) || ((!(wma_verify_rate_code(cfg_val, band))))) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"use default 5G MGMT rate.\0".as_ptr()) as *const u8));
        { let __old = per_band_mgmt_tx_rate; let __nv = (__old & ((((!(((-2147483648i128) as i32)))) as u32))); per_band_mgmt_tx_rate = __nv; __nv };
    } else {
        { let __old = per_band_mgmt_tx_rate; let __nv = (__old | (((((-2147483648i128) as i32)) as u32))); per_band_mgmt_tx_rate = __nv; __nv };
        { let __old = per_band_mgmt_tx_rate; let __nv = (__old | (((((cfg_val) & ((((2047 as i32)) as u32)))) << (((12 as i32)) as u32)))); per_band_mgmt_tx_rate = __nv; __nv };
    }
    (*(info)).param_id = (((111 as i32)) as u32);
    (*(info)).param_value = per_band_mgmt_tx_rate;
    return (0 as u32);
}

// source line 7270
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_vdev_create_set_param(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut ht_cap_info: *mut mlme_ht_capabilities_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlme_ht_capabilities_info);
    let mut cfg_val: u32 = 0 as u32;
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut ext_val: dev_set_param = core::mem::zeroed::<dev_set_param>();
    let mut txbf_en: wmi_vdev_txbf_en = core::mem::zeroed::<wmi_vdev_txbf_en>();
    let mut vdev_mlme: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    let mut vdev_id: u8 = 0 as u8;
    let mut hemu_mode: u32 = 0 as u32;
    let mut setparam: [dev_set_param; 22] = core::mem::zeroed::<[dev_set_param; 22]>();
    let mut index: u8 = 0 as u8;
    let mut is_24ghz_twt_enabled: bool = false;
    let mut disable_twt_info_frame: bool = false;
    let mut opmode: u32 = 0 as u32;
    let mut mode: u32 = 0 as u32;
    '__lbl_error: {
        mac = ((__cds_get_context((((53 as i32)) as u32), ((b"wma_vdev_create_set_param\0".as_ptr()) as *const u8))) as *mut mac_context);
        txbf_en = { let mut __init: wmi_vdev_txbf_en = core::mem::zeroed();
wmi_vdev_txbf_en::__bf_set_sutxbfee(&raw mut __init, (0 as u8));
__init };
        index = (0 as u8);
        if (!(!(mac).is_null())) {
            return (((16 as i32)) as u32);
        }
        vdev_id = wlan_vdev_get_id(vdev);
        vdev_mlme = wlan_vdev_mlme_get_cmpt_obj(vdev);
        if (!(!(vdev_mlme).is_null())) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get vdev mlme obj!\0".as_ptr()) as *const u8), ((b"wma_vdev_create_set_param\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        status = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((167 as i32)) as u32), ((((*((*(mac)).mlme_cfg)).edca_params).enable_wmm_txop) as u32), { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((22 as i32)) as u8));
        if (((0 as u32)) != (status)) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"failed to set wmi_vdev_param_wmm_txop_enable\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Setting wmi_vdev_param_disconnect_th: %d\0".as_ptr()) as *const u8), ((((*((*(mac)).mlme_cfg)).gen).dropped_pkt_disconnect_thresh) as i32));
        status = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((76 as i32)) as u32), ((((*((*(mac)).mlme_cfg)).gen).dropped_pkt_disconnect_thresh) as u32), { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((22 as i32)) as u8));
        if (((0 as u32)) != (status)) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"failed to set wmi_vdev_param_disconnect_th\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        status = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((78 as i32)) as u32), (((((*(mac)).roam).configParam).mcc_rts_cts_prot_enable) as u32), { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((22 as i32)) as u8));
        if (((0 as u32)) != (status)) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"failed to set wmi_vdev_param_mcc_rtscts_protection_enable\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        status = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((79 as i32)) as u32), (((((*(mac)).roam).configParam).mcc_bcast_prob_resp_enable) as u32), { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((22 as i32)) as u8));
        if (((0 as u32)) != (status)) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"failed to set wmi_vdev_param_mcc_broadcast_probe_enable\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        if ((wlan_mlme_get_rts_threshold((*(mac)).psoc, (((&raw mut (cfg_val))) as *mut u32))) == ((0 as u32))) {
            status = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((1 as i32)) as u32), cfg_val, { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((22 as i32)) as u8));
            if (((0 as u32)) != (status)) {
                __qdf_trace_noop((((54 as i32)) as u32), ((b"failed to set wmi_vdev_param_rts_threshold\0".as_ptr()) as *const u8));
                break '__lbl_error;
            }
        } else {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Fail to get val for rts threshold, leave unchanged\0".as_ptr()) as *const u8), ((b"wma_vdev_create_set_param\0".as_ptr()) as *const u8));
        }
        if ((wlan_mlme_get_frag_threshold((*(mac)).psoc, (((&raw mut (cfg_val))) as *mut u32))) == ((0 as u32))) {
            status = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((2 as i32)) as u32), cfg_val, { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((22 as i32)) as u8));
            if (((0 as u32)) != (status)) {
                __qdf_trace_noop((((54 as i32)) as u32), ((b"failed to set wmi_vdev_param_fragmentation_threshold\0".as_ptr()) as *const u8));
                break '__lbl_error;
            }
        } else {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Fail to get val for frag threshold, leave unchanged\0".as_ptr()) as *const u8), ((b"wma_vdev_create_set_param\0".as_ptr()) as *const u8));
        }
        ht_cap_info = (((&raw mut ((*((*(mac)).mlme_cfg)).ht_caps).ht_cap_info)) as *mut mlme_ht_capabilities_info);
        status = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((30 as i32)) as u32), ((mlme_ht_capabilities_info::__bf_get_tx_stbc(((ht_cap_info) as *const mlme_ht_capabilities_info))) as u32), { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((22 as i32)) as u8));
        if (((0 as u32)) != (status)) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"failed to set wmi_vdev_param_tx_stbc\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        if (!((wma_vdev_mgmt_tx_rate((((&raw mut (ext_val))) as *mut dev_set_param))) != 0)) {
            status = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (ext_val).param_id, (ext_val).param_value, { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((22 as i32)) as u8));
            if (((0 as u32)) != (status)) {
                __qdf_trace_noop((((54 as i32)) as u32), ((b"failed to set param for MGMT RATE\0".as_ptr()) as *const u8));
                break '__lbl_error;
            }
        }
        if (!((wma_vdev_mgmt_perband_tx_rate((((&raw mut (ext_val))) as *mut dev_set_param))) != 0)) {
            status = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (ext_val).param_id, (ext_val).param_value, { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((22 as i32)) as u8));
            if (((0 as u32)) != (status)) {
                __qdf_trace_noop((((54 as i32)) as u32), ((b"failed to set PERBAND_MGMT RATE\0".as_ptr()) as *const u8));
                break '__lbl_error;
            }
        }
        if wma_get_fw_wlan_feat_caps((((14 as i32)) as u32)) {
            status = wma_set_eht_txbf_vdev_params(mac, (((&raw mut (mode))) as *mut u32));
            if ((status) == ((0 as u32))) {
                __qdf_trace_noop((((54 as i32)) as u32), ((b"set EHTMU_MODE (ehtmu_mode = 0x%x)\0".as_ptr()) as *const u8), mode);
                status = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((32773 as i32)) as u32), mode, { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((22 as i32)) as u8));
                if (((0 as u32)) != (status)) {
                    __qdf_trace_noop((((54 as i32)) as u32), ((b"failed to set wmi_vdev_param_set_eht_mu_mode\0".as_ptr()) as *const u8));
                    break '__lbl_error;
                }
            }
        }
        if wma_get_fw_wlan_feat_caps((((13 as i32)) as u32)) {
            if (!((wma_get_hemu_mode((((&raw mut (hemu_mode))) as *mut u32), mac)) != 0)) {
                __qdf_trace_noop((((54 as i32)) as u32), ((b"set HEMU_MODE (hemu_mode = 0x%x)\0".as_ptr()) as *const u8), hemu_mode);
                status = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((32770 as i32)) as u32), hemu_mode, { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((22 as i32)) as u8));
                if (((0 as u32)) != (status)) {
                    __qdf_trace_noop((((54 as i32)) as u32), ((b"failed to set wmi_vdev_param_set_hemu_mode\0".as_ptr()) as *const u8));
                    break '__lbl_error;
                }
            }
        }
        if wlan_nan_is_beamforming_supported((*(mac)).psoc) {
            wmi_vdev_txbf_en::__bf_set_sutxbfee((((&raw mut (txbf_en))) as *mut wmi_vdev_txbf_en), (((((*((*(mac)).mlme_cfg)).vht_caps).vht_cap_info).su_bformee) as u8));
            wmi_vdev_txbf_en::__bf_set_mutxbfee((((&raw mut (txbf_en))) as *mut wmi_vdev_txbf_en), (((((*((*(mac)).mlme_cfg)).vht_caps).vht_cap_info).enable_mu_bformee) as u8));
            wmi_vdev_txbf_en::__bf_set_sutxbfer((((&raw mut (txbf_en))) as *mut wmi_vdev_txbf_en), (((((*((*(mac)).mlme_cfg)).vht_caps).vht_cap_info).su_bformer) as u8));
            status = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((45 as i32)) as u32), (((*((((((&raw mut (txbf_en))) as *mut wmi_vdev_txbf_en)) as *mut u8)))) as u32), { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((22 as i32)) as u8));
            if (((0 as u32)) != (status)) {
                __qdf_trace_noop((((54 as i32)) as u32), ((b"failed to set wmi_vdev_param_txbf\0".as_ptr()) as *const u8));
                break '__lbl_error;
            }
        }
        if (((((((((*(vdev_mlme)).mgmt).generic).r#type) as i32)) == ((2 as i32)))) && ((((((((*(vdev_mlme)).mgmt).generic).subtype) as i32)) == ((0 as i32))))) {
            status = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((108 as i32)) as u32), ((((*((*(mac)).mlme_cfg)).oce).enable_bcast_probe_rsp) as u32), { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((22 as i32)) as u8));
            if (((0 as u32)) != (status)) {
                __qdf_trace_noop((((54 as i32)) as u32), ((b"failed to set wmi_vdev_param_enable_bcast_probe_response\0".as_ptr()) as *const u8));
                break '__lbl_error;
            }
            status = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((109 as i32)) as u32), ((((*((*(mac)).mlme_cfg)).sta).fils_max_chan_guard_time) as u32), { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((22 as i32)) as u8));
            if (((0 as u32)) != (status)) {
                __qdf_trace_noop((((54 as i32)) as u32), ((b"failed to set wmi_vdev_param_fils_max_channel_guard_time\0".as_ptr()) as *const u8));
                break '__lbl_error;
            }
            status = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((114 as i32)) as u32), (((10 as i32)) as u32), { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((22 as i32)) as u8));
            if (((0 as u32)) != (status)) {
                __qdf_trace_noop((((54 as i32)) as u32), ((b"failed to set wmi_vdev_param_probe_delay\0".as_ptr()) as *const u8));
                break '__lbl_error;
            }
            status = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((115 as i32)) as u32), (((20 as i32)) as u32), { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((22 as i32)) as u8));
            if (((0 as u32)) != (status)) {
                __qdf_trace_noop((((54 as i32)) as u32), ((b"failed to set wmi_vdev_param_repeat_probe_time\0".as_ptr()) as *const u8));
                break '__lbl_error;
            }
            status = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((120 as i32)) as u32), ((((*((*(mac)).mlme_cfg)).oce).feature_bitmap) as u32), { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((22 as i32)) as u8));
            if (((0 as u32)) != (status)) {
                __qdf_trace_noop((((54 as i32)) as u32), ((b"failed to set wmi_vdev_param_enable_disable_oce_features\0".as_ptr()) as *const u8));
                break '__lbl_error;
            }
            __qdf_trace_noop((((54 as i32)) as u32), ((b"first_bcnt: %d, final_bcnt: %d\0".as_ptr()) as *const u8), ((((*((*(mac)).mlme_cfg)).lfr).roam_bmiss_first_bcnt) as i32), ((((*((*(mac)).mlme_cfg)).lfr).roam_bmiss_final_bcnt) as i32));
            status = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((18 as i32)) as u32), ((((*((*(mac)).mlme_cfg)).lfr).roam_bmiss_first_bcnt) as u32), { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((22 as i32)) as u8));
            if (((0 as u32)) != (status)) {
                __qdf_trace_noop((((54 as i32)) as u32), ((b"failed to set wmi_vdev_param_bmiss_first_bcnt\0".as_ptr()) as *const u8));
                break '__lbl_error;
            }
            status = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((19 as i32)) as u32), ((((*((*(mac)).mlme_cfg)).lfr).roam_bmiss_final_bcnt) as u32), { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((22 as i32)) as u8));
            if (((0 as u32)) != (status)) {
                __qdf_trace_noop((((54 as i32)) as u32), ((b"failed to set wmi_vdev_param_bmiss_final_bcnt\0".as_ptr()) as *const u8));
                break '__lbl_error;
            }
        }
        if (((((((((*(vdev_mlme)).mgmt).generic).r#type) as i32)) == ((1 as i32)))) && ((((((((*(vdev_mlme)).mgmt).generic).subtype) as i32)) == ((0 as i32))))) {
            status = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((120 as i32)) as u32), ((((*((*(mac)).mlme_cfg)).oce).feature_bitmap) as u32), { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((22 as i32)) as u8));
            if (((0 as u32)) != (status)) {
                __qdf_trace_noop((((54 as i32)) as u32), ((b"failed to set wmi_vdev_param_enable_disable_oce_features\0".as_ptr()) as *const u8));
                break '__lbl_error;
            }
        }
        opmode = wlan_vdev_mlme_get_opmode(vdev);
        if ((opmode) == ((((1 as i32)) as u32))) {
            status = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((32787 as i32)) as u32), ((wlan_mlme_get_sap_ps_with_twt((*(mac)).psoc)) as u32), { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((22 as i32)) as u8));
            if (((0 as u32)) != (status)) {
                __qdf_trace_noop((((54 as i32)) as u32), ((b"failed to set wmi_vdev_param_set_sap_ps_with_twt\0".as_ptr()) as *const u8));
                break '__lbl_error;
            }
        }
        is_24ghz_twt_enabled = mlme_is_24ghz_twt_enabled((*(mac)).psoc);
        status = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((191 as i32)) as u32), (((!(is_24ghz_twt_enabled))) as u32), { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((22 as i32)) as u8));
        if (((0 as u32)) != (status)) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"failed to set wmi_vdev_param_disable_2g_twt\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        disable_twt_info_frame = mlme_is_twt_disable_info_frame((*(mac)).psoc);
        status = mlme_check_index_setparam((((&raw mut (setparam))) as *mut dev_set_param), (((192 as i32)) as u32), ((disable_twt_info_frame) as u32), { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }, (((22 as i32)) as u8));
        if (((0 as u32)) != (status)) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"failed to set wmi_vdev_param_disable_twt_info_frame\0".as_ptr()) as *const u8));
            break '__lbl_error;
        }
        status = wma_send_multi_pdev_vdev_set_params((((1 as i32)) as u32), vdev_id, (((&raw mut (setparam))) as *mut dev_set_param), index);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to update vdev set all params\0".as_ptr()) as *const u8), ((b"wma_vdev_create_set_param\0".as_ptr()) as *const u8));
            status = (((16 as i32)) as u32);
            break '__lbl_error;
        }
    } // label: error
    return status;
    0 as u32
}

// source line 7568
#[inline(always)]
unsafe extern "C" fn wma_tx_is_chainmask_valid(mut value: i32, mut tgt_hdl: *mut target_psoc_info) -> bool {
    let mut mac_phy_cap: *mut wlan_psoc_host_mac_phy_caps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_psoc_host_mac_phy_caps);
    let mut total_mac_phy_cnt: u8 = 0 as u8;
    let mut i: u8 = 0 as u8;
    mac_phy_cap = target_psoc_get_mac_phy_cap(tgt_hdl);
    if (!(!(mac_phy_cap).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC PHY capabilities handle\0".as_ptr()) as *const u8), ((b"wma_tx_is_chainmask_valid\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    total_mac_phy_cnt = target_psoc_get_total_mac_phy_cnt(tgt_hdl);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((total_mac_phy_cnt) as i32)))) { break '__kf_loop_1; }
            if (((((*(mac_phy_cap).wrapping_offset((i) as isize))).tx_chain_mask_5G) & (((value) as u32)))) != 0 {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 7588
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_validate_txrx_chain_mask(mut id: u32, mut value: u32) -> u32 {
    let mut wma_handle: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_validate_txrx_chain_mask\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    let mut tgt_hdl: *mut target_psoc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_psoc_info);
    if (!(!(wma_handle).is_null())) {
        return (((16 as i32)) as u32);
    }
    tgt_hdl = wlan_psoc_get_tgt_if_handle((*(wma_handle)).psoc);
    if (!(!(tgt_hdl).is_null())) {
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"pdev pid %d pval %d\0".as_ptr()) as *const u8), id, value);
    if ((id) == ((((1 as i32)) as u32))) {
        if (((wma_check_txrx_chainmask(target_if_get_num_rf_chains(tgt_hdl), ((value) as i32))) != 0) || ((!(wma_tx_is_chainmask_valid(((value) as i32), tgt_hdl))))) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed in validating tx chainmask\0".as_ptr()) as *const u8), ((b"wma_validate_txrx_chain_mask\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
    }
    if ((id) == ((((2 as i32)) as u32))) {
        if (wma_check_txrx_chainmask(target_if_get_num_rf_chains(tgt_hdl), ((value) as i32))) != 0 {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed in validating rtx chainmask\0".as_ptr()) as *const u8), ((b"wma_validate_txrx_chain_mask\0".as_ptr()) as *const u8));
            return (0 as u32);
        }
    }
    return (0 as u32);
}

// source line 7620
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_send_multi_pdev_vdev_set_params(mut param_type: u32, mut dev_id: u8, mut param: *mut dev_set_param, mut n_params: u8) -> u32 {
    let mut mac: *mut mac_context = ((__cds_get_context((((53 as i32)) as u32), ((b"wma_send_multi_pdev_vdev_set_params\0".as_ptr()) as *const u8))) as *mut mac_context);
    let mut params: set_multiple_pdev_vdev_param = core::mem::zeroed::<set_multiple_pdev_vdev_param>();
    let mut status: u32 = 0 as u32;
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(mac).is_null())) {
        return (((16 as i32)) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc((*(mac)).psoc);
    if (!(!(wmi_handle).is_null())) {
        return (((16 as i32)) as u32);
    }
    (params).param_type = param_type;
    (params).dev_id = dev_id;
    (params).is_host_pdev_id = (0 as u8);
    (params).params = param;
    (params).n_params = n_params;
    if ((param_type) == ((((1 as i32)) as u32))) {
        status = wmi_unified_multiple_vdev_param_send(wmi_handle, (((&raw mut (params))) as *mut set_multiple_pdev_vdev_param));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to send multi vdev set params\0".as_ptr()) as *const u8), ((b"wma_send_multi_pdev_vdev_set_params\0".as_ptr()) as *const u8));
        }
    } else {
        if ((param_type) == ((0 as u32))) {
            status = wmi_unified_multiple_pdev_param_send(wmi_handle, (((&raw mut (params))) as *mut set_multiple_pdev_vdev_param));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to send multi pdev set params\0".as_ptr()) as *const u8), ((b"wma_send_multi_pdev_vdev_set_params\0".as_ptr()) as *const u8));
            }
        } else {
            status = (((16 as i32)) as u32);
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid param type\0".as_ptr()) as *const u8), ((b"wma_send_multi_pdev_vdev_set_params\0".as_ptr()) as *const u8));
        }
    }
    return status;
}

