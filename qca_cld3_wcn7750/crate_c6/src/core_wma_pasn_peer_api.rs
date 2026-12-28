// ===========================================================================
// LAYER 1: Module Core Logic — wma_pasn_peer_api
// Source: qcom/opensource/wlan/qcacld-3.0/core/wma/src/wma_pasn_peer_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 37
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_pasn_peer_remove(mut psoc: *mut wlan_objmgr_psoc, mut peer_addr: *mut qdf_mac_addr, mut vdev_id: u8, mut no_fw_peer_delete: bool) -> u32 {
    let mut wma: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut del_param: peer_delete_cmd_params = core::mem::zeroed::<peer_delete_cmd_params>();
    let mut qdf_status: u32 = 0 as u32;
    let mut peer_vdev_id: u8 = 0 as u8;
    '__lbl_host_peer_delete: {
        wma = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_pasn_peer_remove\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
        del_param = { let mut __init: peer_delete_cmd_params = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
        qdf_status = (0 as u32);
        if (!(!(wma).is_null())) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wma_handle is NULL\0".as_ptr()) as *const u8), ((b"wma_pasn_peer_remove\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        if (!(wma_objmgr_peer_exist(wma, (((&raw mut (*(peer_addr)).bytes)) as *mut u8), (((&raw mut (peer_vdev_id))) as *mut u8)))) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer doesn't exist peer_addr %pM vdevid %d\0".as_ptr()) as *const u8), ((b"wma_pasn_peer_remove\0".as_ptr()) as *const u8), (((&raw mut (*(peer_addr)).bytes)) as *mut u8), ((vdev_id) as i32));
            return (((4 as i32)) as u32);
        }
        if ((((peer_vdev_id) as i32)) != (((vdev_id) as i32))) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer %pM is on vdev id %d but delete req on vdevid %d\0".as_ptr()) as *const u8), ((b"wma_pasn_peer_remove\0".as_ptr()) as *const u8), (((&raw mut (*(peer_addr)).bytes)) as *mut u8), ((peer_vdev_id) as i32), ((vdev_id) as i32));
            return (((4 as i32)) as u32);
        }
        if no_fw_peer_delete {
            break '__lbl_host_peer_delete;
        }
        (del_param).vdev_id = vdev_id;
        qdf_status = wmi_unified_peer_delete_send((((*(wma)).wmi_handle) as *mut wmi_unified), (((&raw mut (*(peer_addr)).bytes)) as *mut u8), (((&raw mut (del_param))) as *mut peer_delete_cmd_params));
        if (((0 as u32)) != (qdf_status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer delete could not be sent to firmware %d\0".as_ptr()) as *const u8), ((b"wma_pasn_peer_remove\0".as_ptr()) as *const u8), qdf_status);
            qdf_status = (((16 as i32)) as u32);
        }
    } // label: host_peer_delete
    wma_remove_objmgr_peer(wma, ((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).vdev, (((&raw mut (*(peer_addr)).bytes)) as *mut u8));
    return qdf_status;
    0 as u32
}

// source line 84
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_nan_pasn_peer_remove(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut peer_addr: *mut qdf_mac_addr, mut r#type: u8, mut objmgr_peer_delete: bool) -> u32 {
    let mut wma: *mut t_wma_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut t_wma_handle);
    let mut del_param: peer_delete_cmd_params = core::mem::zeroed::<peer_delete_cmd_params>();
    let mut peer_vdev_id: u8 = 0 as u8;
    let mut del_req: *mut wma_target_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_target_req);
    let mut peer_del_resp: *mut pasn_peer_del_rsp_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pasn_peer_del_rsp_params);
    let mut qdf_status: u32 = 0 as u32;
    '__lbl_host_peer_delete: {
        wma = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_nan_pasn_peer_remove\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
        del_param = { let mut __init: peer_delete_cmd_params = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
        if cds_is_driver_recovering() {
            return (((16 as i32)) as u32);
        }
        if (!(!(wma).is_null())) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wma_handle is NULL\0".as_ptr()) as *const u8), ((b"wma_nan_pasn_peer_remove\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        if (!(wma_objmgr_peer_exist(wma, (((&raw mut (*(peer_addr)).bytes)) as *mut u8), (((&raw mut (peer_vdev_id))) as *mut u8)))) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer doesn't exist peer_addr %pM vdevid %d\0".as_ptr()) as *const u8), ((b"wma_nan_pasn_peer_remove\0".as_ptr()) as *const u8), (((&raw mut (*(peer_addr)).bytes)) as *mut u8), ((vdev_id) as i32));
            return (((4 as i32)) as u32);
        }
        if ((((peer_vdev_id) as i32)) != (((vdev_id) as i32))) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer %pM is on vdev id %d but delete req on vdevid %d\0".as_ptr()) as *const u8), ((b"wma_nan_pasn_peer_remove\0".as_ptr()) as *const u8), (((&raw mut (*(peer_addr)).bytes)) as *mut u8), ((peer_vdev_id) as i32), ((vdev_id) as i32));
            return (((4 as i32)) as u32);
        }
        if objmgr_peer_delete {
            break '__lbl_host_peer_delete;
        }
        (del_param).vdev_id = vdev_id;
        qdf_status = wmi_unified_peer_delete_send((((*(wma)).wmi_handle) as *mut wmi_unified), (((&raw mut (*(peer_addr)).bytes)) as *mut u8), (((&raw mut (del_param))) as *mut peer_delete_cmd_params));
        if (((0 as u32)) != (qdf_status)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer delete could not be sent to target %d\0".as_ptr()) as *const u8), ((b"wma_nan_pasn_peer_remove\0".as_ptr()) as *const u8), qdf_status);
            return (((16 as i32)) as u32);
        }
        if wmi_service_enabled((((*(wma)).wmi_handle) as *mut wmi_unified), (((110 as i32)) as u32)) {
            peer_del_resp = ((__qdf_mem_malloc((8u64), ((b"wma_nan_pasn_peer_remove\0".as_ptr()) as *const u8), (((132 as i32)) as u32))) as *mut pasn_peer_del_rsp_params);
            if (!(!(peer_del_resp).is_null())) {
                return (((4 as i32)) as u32);
            }
            (*(peer_del_resp)).vdev_id = vdev_id;
            (*(peer_del_resp)).status = (0 as u32);
            __qdf_trace_noop((((54 as i32)) as u32), ((b"Wait for the peer delete. vdev_id %d\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            del_req = wma_fill_hold_req(wma, vdev_id, (((4131 as i32)) as u32), r#type, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), ((peer_del_resp) as *mut core::ffi::c_void), (((8000 as i32)) as u32));
            if (!(!(del_req).is_null())) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate request vdev_id %d\0".as_ptr()) as *const u8), ((b"wma_nan_pasn_peer_remove\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                __qdf_mem_free(((peer_del_resp) as *mut core::ffi::c_void));
                return (((16 as i32)) as u32);
            }
            return (0 as u32);
        }
    } // label: host_peer_delete
    wma_remove_objmgr_peer(wma, ((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).vdev, (((&raw mut (*(peer_addr)).bytes)) as *mut u8));
    return (0 as u32);
    0 as u32
}

// source line 163
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_pasn_peer_create(mut psoc: *mut wlan_objmgr_psoc, mut peer_addr: *mut qdf_mac_addr, mut vdev_id: u8, mut pasn_peer_msg_type: u8) -> u32 {
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_pasn_peer_create\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    let mut wlan_res_cfg: *mut target_resource_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut target_resource_config);
    let mut obj_peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut wma_req: *mut wma_target_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_target_req);
    let mut peer_create_rsp: *mut peer_create_rsp_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut peer_create_rsp_params);
    let mut param: peer_create_params = core::mem::zeroed::<peer_create_params>();
    let mut status: u32 = (0 as u32);
    let mut is_tgt_peer_conf_supported: bool = false;
    if (!(!(wma).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wma_handle is NULL\0".as_ptr()) as *const u8), ((b"wma_pasn_peer_create\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wlan_res_cfg = lmac_get_tgt_res_cfg(psoc);
    if (!(!(wlan_res_cfg).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc target res cfg is null\0".as_ptr()) as *const u8), ((b"wma_pasn_peer_create\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if ((((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).peer_count) >= ((*(wlan_res_cfg)).num_peers)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: the peer count exceeds the limit %d\0".as_ptr()) as *const u8), ((b"wma_pasn_peer_create\0".as_ptr()) as *const u8), ((*((*(wma)).interfaces).wrapping_offset((vdev_id) as isize))).peer_count);
        return (((16 as i32)) as u32);
    }
    if (((((qdf_is_macaddr_group(peer_addr)) as i32)) != 0) || ((((qdf_is_macaddr_zero(((peer_addr) as *const qdf_mac_addr))) as i32)) != 0)) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid peer address received reject it\0".as_ptr()) as *const u8), ((b"wma_pasn_peer_create\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    wma_acquire_wakelock((((&raw mut (*(wma)).wmi_cmd_rsp_wake_lock)) as *mut qdf_wake_lock), (((8000 as i32)) as u32));
    obj_peer = wma_create_objmgr_peer(wma, vdev_id, (((&raw mut (*(peer_addr)).bytes)) as *mut u8), (((6 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8));
    if (!(!(obj_peer).is_null())) {
        wma_release_wakelock((((&raw mut (*(wma)).wmi_cmd_rsp_wake_lock)) as *mut qdf_wake_lock));
        return (((16 as i32)) as u32);
    }
    (param).peer_addr = (((((&raw mut (*(peer_addr)).bytes)) as *mut u8)) as *const u8);
    (param).peer_type = (((6 as i32)) as u32);
    (param).vdev_id = ((vdev_id) as u32);
    if ((wmi_unified_peer_create_send((((*(wma)).wmi_handle) as *mut wmi_unified), (((&raw mut (param))) as *mut peer_create_params))) != ((0 as u32))) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to create peer in Target\0".as_ptr()) as *const u8), ((b"wma_pasn_peer_create\0".as_ptr()) as *const u8));
        wlan_objmgr_peer_obj_delete(obj_peer);
        wma_release_wakelock((((&raw mut (*(wma)).wmi_cmd_rsp_wake_lock)) as *mut qdf_wake_lock));
        return (((16 as i32)) as u32);
    }
    is_tgt_peer_conf_supported = (wlan_psoc_nif_fw_ext_cap_get((*(wma)).psoc, (((268435456 as i32)) as u32))) != 0;
    if (!(is_tgt_peer_conf_supported)) {
        wma_release_wakelock((((&raw mut (*(wma)).wmi_cmd_rsp_wake_lock)) as *mut qdf_wake_lock));
        return (0 as u32);
    }
    peer_create_rsp = ((__qdf_mem_malloc((6u64), ((b"wma_pasn_peer_create\0".as_ptr()) as *const u8), (((237 as i32)) as u32))) as *mut peer_create_rsp_params);
    if (!(!(peer_create_rsp).is_null())) {
        wlan_objmgr_peer_obj_delete(obj_peer);
        wma_release_wakelock((((&raw mut (*(wma)).wmi_cmd_rsp_wake_lock)) as *mut qdf_wake_lock));
        return (((2 as i32)) as u32);
    }
    qdf_mem_copy((((((&raw mut ((*(peer_create_rsp)).peer_mac).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(peer_addr)).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    wma_req = wma_fill_hold_req(wma, vdev_id, (((4549 as i32)) as u32), pasn_peer_msg_type, (((&raw mut (*(peer_addr)).bytes)) as *mut u8), ((peer_create_rsp) as *mut core::ffi::c_void), (((8000 as i32)) as u32));
    if (!(!(wma_req).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev:%d failed to fill peer create req\0".as_ptr()) as *const u8), ((b"wma_pasn_peer_create\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        wma_remove_peer_req(wma, vdev_id, pasn_peer_msg_type, peer_addr);
        if ((((pasn_peer_msg_type) as i32)) == ((10 as i32))) {
            wma_pasn_peer_remove(psoc, peer_addr, vdev_id, ((0 as i32)) != 0);
        } else {
            if ((((pasn_peer_msg_type) as i32)) == ((12 as i32))) {
                wma_nan_pasn_peer_remove(psoc, vdev_id, peer_addr, (((13 as i32)) as u8), ((0 as i32)) != 0);
            }
        }
        wma_release_wakelock((((&raw mut (*(wma)).wmi_cmd_rsp_wake_lock)) as *mut qdf_wake_lock));
        __qdf_mem_free(((peer_create_rsp) as *mut core::ffi::c_void));
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Created PASN peer peer_addr %pM vdev_id %d\0".as_ptr()) as *const u8), (((&raw mut (*(peer_addr)).bytes)) as *mut u8), ((vdev_id) as i32));
    return status;
}

// source line 275
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_pasn_handle_peer_create_conf(mut wma: *mut t_wma_handle, mut peer_mac: *mut qdf_mac_addr, mut req_msg_type: u8, mut status: u32, mut vdev_id: u8) -> u32 {
    let mut rx_ops: *mut wlan_lmac_if_wifi_pos_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_wifi_pos_rx_ops);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mode: u32 = 0 as u32;
    if (status) != 0 {
        wma_pasn_peer_remove((*(wma)).psoc, peer_mac, vdev_id, (((0 as u32)) != (status)));
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc((*(wma)).psoc, vdev_id, (((8 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Vdev is NULL\0".as_ptr()) as *const u8), ((b"wma_pasn_handle_peer_create_conf\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    mode = wlan_vdev_mlme_get_opmode(vdev);
    wlan_objmgr_vdev_release_ref(vdev, (((8 as i32)) as u32));
    if ((((req_msg_type) as i32)) == ((10 as i32))) {
        if ((mode) != ((0 as u32))) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"PASN opmode:%d is not sta\0".as_ptr()) as *const u8), mode);
            return (0 as u32);
        }
        rx_ops = wifi_pos_get_rx_ops((*(wma)).psoc);
        if (((!(!(rx_ops).is_null()))) || ((!(((*(rx_ops)).wifi_pos_ranging_peer_create_rsp_cb).is_some())))) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s is null\0".as_ptr()) as *const u8), ((b"wma_pasn_handle_peer_create_conf\0".as_ptr()) as *const u8), (if (!(!(rx_ops).is_null())) { ((b"rx_ops\0".as_ptr()) as *mut u8) } else { ((b"rx_ops->ranging_peer_cb\0".as_ptr()) as *mut u8) }));
            return (((29 as i32)) as u32);
        }
        (((*(rx_ops)).wifi_pos_ranging_peer_create_rsp_cb).unwrap_unchecked())((*(wma)).psoc, vdev_id, peer_mac, ((status) as u8));
    } else {
        if ((((req_msg_type) as i32)) == ((12 as i32))) {
            if ((mode) != ((((16 as i32)) as u32))) {
                __qdf_trace_noop((((54 as i32)) as u32), ((b"PASN opmode:%d is not NAN\0".as_ptr()) as *const u8), mode);
                return (0 as u32);
            }
            wlan_nan_handle_pasn_peer_create_rsp((*(wma)).psoc, vdev_id, peer_mac, ((status) as u8));
        }
    }
    return (0 as u32);
}

// source line 332
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_resume_vdev_delete(mut wma: *mut t_wma_handle, mut vdev_id: u8) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mac: *mut mac_context = (*(wma)).mac_context;
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc((*(wma)).psoc, vdev_id, (((8 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Vdev is NULL\0".as_ptr()) as *const u8), ((b"wma_resume_vdev_delete\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    lim_pasn_peer_del_all_resp_vdev_delete_resume(mac, vdev);
    wlan_objmgr_vdev_release_ref(vdev, (((8 as i32)) as u32));
    return (0 as u32);
}

// source line 352
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_pasn_peer_delete_all_complete(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_pasn_peer_delete_all_complete\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    let mut req_msg: *mut wma_target_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_target_req);
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    let mut status: u32 = (0 as u32);
    if (!(!(wma).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wma_handle is NULL\0".as_ptr()) as *const u8), ((b"wma_pasn_peer_delete_all_complete\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    req_msg = wma_find_remove_req_msgtype(wma, vdev_id, (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr), (((4551 as i32)) as u32));
    if (!(!(req_msg).is_null())) {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"vdev:%d Failed to lookup pasn peer del req\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((16 as i32)) as u32);
    }
    qdf_mc_timer_stop((((&raw mut (*(req_msg)).event_timeout)) as *mut qdf_mc_timer_s));
    qdf_mc_timer_destroy((((&raw mut (*(req_msg)).event_timeout)) as *mut qdf_mc_timer_s));
    __qdf_mem_free(((req_msg) as *mut core::ffi::c_void));
    wma_release_wakelock((((&raw mut (*(wma)).wmi_cmd_rsp_wake_lock)) as *mut qdf_wake_lock));
    if ((wlan_get_opmode_from_vdev_id((*(wma)).pdev, vdev_id)) != ((((16 as i32)) as u32))) {
        status = wma_resume_vdev_delete(wma, vdev_id);
    }
    return status;
}

// source line 387
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_delete_all_pasn_peers(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut wma: *mut t_wma_handle = ((__cds_get_context((((54 as i32)) as u32), ((b"wma_delete_all_pasn_peers\0".as_ptr()) as *const u8))) as *mut t_wma_handle);
    let mut rx_ops: *mut wlan_lmac_if_wifi_pos_rx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_lmac_if_wifi_pos_rx_ops);
    let mut msg: *mut wma_target_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_target_req);
    let mut status: u32 = (0 as u32);
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    let mut opmode: u32 = 0 as u32;
    if (!(!(wma).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wma handle is NULL\0".as_ptr()) as *const u8), ((b"wma_delete_all_pasn_peers\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    wma_acquire_wakelock((((&raw mut (*(wma)).wmi_cmd_rsp_wake_lock)) as *mut qdf_wake_lock), (((8000 as i32)) as u32));
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Delete all PASN peer of vdev:%d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
    opmode = wlan_get_opmode_from_vdev_id((*(wma)).pdev, vdev_id);
    if ((opmode) == ((((16 as i32)) as u32))) {
        wlan_nan_vdev_delete_all_pasn_peers(vdev);
    } else {
        rx_ops = wifi_pos_get_rx_ops((*(wma)).psoc);
        if (((!(!(rx_ops).is_null()))) || ((!(((*(rx_ops)).wifi_pos_vdev_delete_all_ranging_peers_cb).is_some())))) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: rx_ops is NULL\0".as_ptr()) as *const u8), ((b"wma_delete_all_pasn_peers\0".as_ptr()) as *const u8));
            return (((29 as i32)) as u32);
        }
        status = (((*(rx_ops)).wifi_pos_vdev_delete_all_ranging_peers_cb).unwrap_unchecked())(vdev);
        if (((0 as u32)) != (status)) {
            wma_release_wakelock((((&raw mut (*(wma)).wmi_cmd_rsp_wake_lock)) as *mut qdf_wake_lock));
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Delete all ranging peers failed\0".as_ptr()) as *const u8), ((b"wma_delete_all_pasn_peers\0".as_ptr()) as *const u8));
            return status;
        }
    }
    msg = wma_fill_hold_req(wma, vdev_id, (((4551 as i32)) as u32), (((11 as i32)) as u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((8000 as i32)) as u32));
    if (!(!(msg).is_null())) {
        qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate request for vdev_id %d\0".as_ptr()) as *const u8), ((b"wma_delete_all_pasn_peers\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        wma_remove_req(wma, vdev_id, (((11 as i32)) as u8));
        wma_release_wakelock((((&raw mut (*(wma)).wmi_cmd_rsp_wake_lock)) as *mut qdf_wake_lock));
        wma_resume_vdev_delete(wma, vdev_id);
        return (((16 as i32)) as u32);
    }
    return status;
}

// source line 439
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_pasn_peer_delete_handler(mut psoc: *mut wlan_objmgr_psoc, mut peer_mac: *mut u8, mut vdev_id: u8, mut params: *mut core::ffi::c_void) {
    let mut peer_del_resp: *mut pasn_peer_del_rsp_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pasn_peer_del_rsp_params);
    '__lbl_free: {
        peer_del_resp = ((params) as *mut pasn_peer_del_rsp_params);
        if (!(!(peer_del_resp).is_null())) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer del rsp is null\0".as_ptr()) as *const u8), ((b"wma_pasn_peer_delete_handler\0".as_ptr()) as *const u8));
            return;
        }
        if ((*(peer_del_resp)).status) != 0 {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer delete fail status %d\0".as_ptr()) as *const u8), ((b"wma_pasn_peer_delete_handler\0".as_ptr()) as *const u8), (*(peer_del_resp)).status);
            break '__lbl_free;
        }
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"wma_pasn_peer_delete_handler\0".as_ptr()) as *const u8));
            break '__lbl_free;
        }
        if (((((*(peer_del_resp)).vdev_id) as i32)) != (((vdev_id) as i32))) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer del vdev id %d, expected vdev id %d\0".as_ptr()) as *const u8), ((b"wma_pasn_peer_delete_handler\0".as_ptr()) as *const u8), ((vdev_id) as i32), (((*(peer_del_resp)).vdev_id) as i32));
            break '__lbl_free;
        }
        wlan_nan_pasn_peer_handle_del_rsp(psoc, peer_mac, vdev_id);
    } // label: free
    __qdf_mem_free(((peer_del_resp) as *mut core::ffi::c_void));
}

