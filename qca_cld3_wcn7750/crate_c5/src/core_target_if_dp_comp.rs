// ===========================================================================
// LAYER 1: Module Core Logic — target_if_dp_comp
// Source: qcom/opensource/wlan/qcacld-3.0/components/target_if/dp/src/target_if_dp_comp.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 44
unsafe extern "C" fn target_if_dp_get_arp_stats_event_handler(mut scn: *mut core::ffi::c_void, mut data: *mut u8, mut datalen: u32) -> i32 {
    let mut param_buf: *mut WMI_VDEV_GET_ARP_STAT_EVENTID_param_tlvs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut WMI_VDEV_GET_ARP_STAT_EVENTID_param_tlvs);
    let mut data_event: *mut wmi_vdev_get_arp_stats_event_fixed_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_vdev_get_arp_stats_event_fixed_param);
    let mut connect_stats_event: *mut wmi_vdev_get_connectivity_check_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_vdev_get_connectivity_check_stats);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut nb_ops: *mut wlan_dp_psoc_nb_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_psoc_nb_ops);
    let mut buf_ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rsp: dp_rsp_stats = { let mut __init: dp_rsp_stats = core::mem::zeroed();
__init.vdev_id = (0 as u32);
__init };
    if (((!(!(scn).is_null()))) || ((!(!(data).is_null())))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scn: 0x%pK, data: 0x%pK\0".as_ptr()) as *const u8), ((b"target_if_dp_get_arp_stats_event_handler\0".as_ptr()) as *const u8), scn, data);
        return ((22 as i32)).wrapping_neg();
    }
    param_buf = ((data) as *mut WMI_VDEV_GET_ARP_STAT_EVENTID_param_tlvs);
    if (!(!(param_buf).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid get arp stats event\0".as_ptr()) as *const u8), ((b"target_if_dp_get_arp_stats_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    data_event = (*(param_buf)).fixed_param;
    if (!(!(data_event).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid get arp stats data event\0".as_ptr()) as *const u8), ((b"target_if_dp_get_arp_stats_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    psoc = target_if_get_psoc_from_scn_hdl(scn);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null psoc\0".as_ptr()) as *const u8), ((b"target_if_dp_get_arp_stats_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    nb_ops = dp_intf_get_rx_ops(psoc);
    if (!(!(nb_ops).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null tx ops\0".as_ptr()) as *const u8), ((b"target_if_dp_get_arp_stats_event_handler\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (rsp).arp_req_enqueue = (*(data_event)).arp_req_enqueue;
    (rsp).vdev_id = (*(data_event)).vdev_id;
    (rsp).arp_req_tx_success = (*(data_event)).arp_req_tx_success;
    (rsp).arp_req_tx_failure = (*(data_event)).arp_req_tx_failure;
    (rsp).arp_rsp_recvd = (*(data_event)).arp_rsp_recvd;
    (rsp).out_of_order_arp_rsp_drop_cnt = (*(data_event)).out_of_order_arp_rsp_drop_cnt;
    (rsp).dad_detected = (*(data_event)).dad_detected;
    (rsp).connect_status = (*(data_event)).connect_status;
    (rsp).ba_session_establishment_status = (*(data_event)).ba_session_establishment_status;
    buf_ptr = ((data_event) as *mut u8);
    buf_ptr = ((buf_ptr).wrapping_offset(((40u64)) as isize)).wrapping_offset(((4 as u64)) as isize);
    connect_stats_event = ((buf_ptr) as *mut wmi_vdev_get_connectivity_check_stats);
    if (((((((*(connect_stats_event)).tlv_header) & ((4294901760 as u32)))) >> (((16 as i32)) as u32))) == ((((715 as i32)) as u32))) {
        (rsp).connect_stats_present = ((1 as i32)) != 0;
        (rsp).tcp_ack_recvd = (*(connect_stats_event)).tcp_ack_recvd;
        (rsp).icmpv4_rsp_recvd = (*(connect_stats_event)).icmpv4_rsp_recvd;
        __qdf_trace_noop((((69 as i32)) as u32), ((b"tcp_ack_recvd %d icmpv4_rsp_recvd %d\0".as_ptr()) as *const u8), (*(connect_stats_event)).tcp_ack_recvd, (*(connect_stats_event)).icmpv4_rsp_recvd);
    }
    (((*(nb_ops)).osif_dp_get_arp_stats_evt).unwrap_unchecked())(psoc, (((&raw mut (rsp))) as *mut dp_rsp_stats));
    return (0 as i32);
}

// source line 121
unsafe extern "C" fn target_if_dp_arp_stats_register_event_handler(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut ret_val: u32 = 0 as u32;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL!\0".as_ptr()) as *const u8), ((b"target_if_dp_arp_stats_register_event_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_dp_arp_stats_register_event_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ret_val = wmi_unified_register_event_handler(wmi_handle, (((153 as i32)) as u32), Some(target_if_dp_get_arp_stats_event_handler), (0 as u8));
    if (((0 as u32)) != (ret_val)) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register event_handler\0".as_ptr()) as *const u8), ((b"target_if_dp_arp_stats_register_event_handler\0".as_ptr()) as *const u8));
    }
    return (0 as u32);
}

// source line 154
unsafe extern "C" fn target_if_dp_arp_stats_unregister_event_handler(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL!\0".as_ptr()) as *const u8), ((b"target_if_dp_arp_stats_unregister_event_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_dp_arp_stats_unregister_event_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_unified_unregister_event_handler(wmi_handle, (((153 as i32)) as u32));
    return (0 as u32);
}

// source line 182
unsafe extern "C" fn target_if_dp_get_arp_req_stats(mut psoc: *mut wlan_objmgr_psoc, mut req_buf: *mut dp_get_arp_stats_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut arp_stats: *mut get_arp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut get_arp_stats);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    '__lbl_release_ref: {
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL!\0".as_ptr()) as *const u8), ((b"target_if_dp_get_arp_req_stats\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
        if (!(!(wmi_handle).is_null())) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_dp_get_arp_req_stats\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (((*(req_buf)).vdev_id) as u8), (((97 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Can't get vdev by vdev_id:%d\0".as_ptr()) as *const u8), ((b"target_if_dp_get_arp_req_stats\0".as_ptr()) as *const u8), (*(req_buf)).vdev_id);
            return (((4 as i32)) as u32);
        }
        if (!(wlan_cm_is_vdev_active(vdev))) {
            __qdf_trace_noop((((69 as i32)) as u32), ((b"vdev id:%d is not started\0".as_ptr()) as *const u8), (*(req_buf)).vdev_id);
            status = (((4 as i32)) as u32);
            break '__lbl_release_ref;
        }
        arp_stats = ((req_buf) as *mut get_arp_stats);
        status = wmi_unified_get_arp_stats_req(wmi_handle, arp_stats);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to send get arp stats to FW\0".as_ptr()) as *const u8), ((b"target_if_dp_get_arp_req_stats\0".as_ptr()) as *const u8));
        }
    } // label: release_ref
    wlan_objmgr_vdev_release_ref(vdev, (((97 as i32)) as u32));
    return status;
    0 as u32
}

// source line 231
unsafe extern "C" fn target_if_dp_set_arp_req_stats(mut psoc: *mut wlan_objmgr_psoc, mut req_buf: *mut dp_set_arp_stats_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut arp_stats: *mut set_arp_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut set_arp_stats);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    '__lbl_release_ref: {
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PSOC is NULL!\0".as_ptr()) as *const u8), ((b"target_if_dp_set_arp_req_stats\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
        if (!(!(wmi_handle).is_null())) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_dp_set_arp_req_stats\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (((*(req_buf)).vdev_id) as u8), (((97 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Can't get vdev by vdev_id:%d\0".as_ptr()) as *const u8), ((b"target_if_dp_set_arp_req_stats\0".as_ptr()) as *const u8), (*(req_buf)).vdev_id);
            return (((4 as i32)) as u32);
        }
        status = wlan_vdev_is_up(vdev);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev id:%d is not started\0".as_ptr()) as *const u8), ((b"target_if_dp_set_arp_req_stats\0".as_ptr()) as *const u8), (*(req_buf)).vdev_id);
            status = (((4 as i32)) as u32);
            break '__lbl_release_ref;
        }
        arp_stats = ((req_buf) as *mut set_arp_stats);
        status = wmi_unified_set_arp_stats_req(wmi_handle, arp_stats);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to set arp stats to FW\0".as_ptr()) as *const u8), ((b"target_if_dp_set_arp_req_stats\0".as_ptr()) as *const u8));
        }
    } // label: release_ref
    wlan_objmgr_vdev_release_ref(vdev, (((97 as i32)) as u32));
    return status;
    0 as u32
}

// source line 286
unsafe extern "C" fn target_if_dp_lro_config_cmd(mut psoc: *mut wlan_objmgr_psoc, mut dp_lro_cmd: *mut cdp_lro_hash_config) -> u32 {
    let mut wmi_lro_cmd: wmi_lro_config_cmd_t = { let mut __init: wmi_lro_config_cmd_t = core::mem::zeroed();
__init.lro_enable = (0 as u32);
__init };
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (((!(!(dp_lro_cmd).is_null()))) || ((!(!(wmi_handle).is_null())))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle or dp_lro_cmd is null\0".as_ptr()) as *const u8), ((b"target_if_dp_lro_config_cmd\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (wmi_lro_cmd).lro_enable = (*(dp_lro_cmd)).lro_enable;
    wmi_lro_config_cmd_t::__bf_set_tcp_flag((((&raw mut (wmi_lro_cmd))) as *mut wmi_lro_config_cmd_t), cdp_lro_hash_config::__bf_get_tcp_flag(((dp_lro_cmd) as *const cdp_lro_hash_config)));
    wmi_lro_config_cmd_t::__bf_set_tcp_flag_mask((((&raw mut (wmi_lro_cmd))) as *mut wmi_lro_config_cmd_t), cdp_lro_hash_config::__bf_get_tcp_flag_mask(((dp_lro_cmd) as *const cdp_lro_hash_config)));
    qdf_mem_copy((((((&raw mut (wmi_lro_cmd).toeplitz_hash_ipv4)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (*(dp_lro_cmd)).toeplitz_hash_ipv4)) as *mut u32)) as *const core::ffi::c_void), (((20 as u64)) as u32));
    qdf_mem_copy((((((&raw mut (wmi_lro_cmd).toeplitz_hash_ipv6)) as *mut u32)) as *mut core::ffi::c_void), (((((&raw mut (*(dp_lro_cmd)).toeplitz_hash_ipv6)) as *mut u32)) as *const core::ffi::c_void), (((44 as u64)) as u32));
    return wmi_unified_lro_config_cmd(wmi_handle, (((&raw mut (wmi_lro_cmd))) as *mut wmi_lro_config_cmd_t));
}

// source line 313
unsafe extern "C" fn target_if_dp_send_opm_stats_cmd(mut psoc: *mut wlan_objmgr_psoc, mut pdev_id: u8) -> u32 {
    let mut wmi_handle: *mut wmi_unified = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wmi_handle is null\0".as_ptr()) as *const u8), ((b"target_if_dp_send_opm_stats_cmd\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return wmi_unified_send_opm_stats_cmd(wmi_handle, pdev_id);
}

// source line 336
unsafe extern "C" fn target_if_dp_send_dhcp_ind(mut vdev_id: u16, mut dhcp_ind: *mut dp_dhcp_ind) -> u32 {
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut peer_set_param_fp: wmi_peer_set_param_cmd_fixed_param = { let mut __init: wmi_peer_set_param_cmd_fixed_param = core::mem::zeroed();
__init.tlv_header = (0 as u32);
__init };
    let mut status: u32 = 0 as u32;
    psoc = wlan_objmgr_get_psoc_by_id((0 as u8), (((72 as i32)) as u32));
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc null\0".as_ptr()) as *const u8), ((b"target_if_dp_send_dhcp_ind\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to get wmi handle\0".as_ptr()) as *const u8), ((b"target_if_dp_send_dhcp_ind\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    (peer_set_param_fp).vdev_id = ((vdev_id) as u32);
    (peer_set_param_fp).param_id = (((9 as i32)) as u32);
    if (*(dhcp_ind)).dhcp_start {
        (peer_set_param_fp).param_value = (((1 as i32)) as u32);
    } else {
        (peer_set_param_fp).param_value = (0 as u32);
    }
    {
        (*((((&raw mut (peer_set_param_fp).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr31to0 = (((((((((*((((&raw mut ((*(dhcp_ind)).peer_mac_addr).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32)) | ((((((*((((&raw mut ((*(dhcp_ind)).peer_mac_addr).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as u32)) << (((8 as i32)) as u32))))) | ((((((*((((&raw mut ((*(dhcp_ind)).peer_mac_addr).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u32)) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut ((*(dhcp_ind)).peer_mac_addr).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as u32)) << (((24 as i32)) as u32))));
        (*((((&raw mut (peer_set_param_fp).peer_macaddr)) as *mut _wmi_mac_addr))).mac_addr47to32 = (((((((*((((&raw mut ((*(dhcp_ind)).peer_mac_addr).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) | ((((((*((((&raw mut ((*(dhcp_ind)).peer_mac_addr).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) as u32);
    }
    status = wmi_unified_process_dhcp_ind(wmi_handle, (((&raw mut (peer_set_param_fp))) as *mut wmi_peer_set_param_cmd_fixed_param));
    wlan_objmgr_psoc_release_ref(psoc, (((72 as i32)) as u32));
    return status;
}

// source line 376
unsafe extern "C" fn target_if_dp_active_traffic_map(mut psoc: *mut wlan_objmgr_psoc, mut req_buf: *mut dp_active_traffic_map_params) -> u32 {
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut cmd: peer_active_traffic_map_params = { let mut __init: peer_active_traffic_map_params = core::mem::zeroed();
__init.vdev_id = (0 as u32);
__init };
    let mut status: u32 = 0 as u32;
    if (((!(!(psoc).is_null()))) || ((!(!(req_buf).is_null())))) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid params\0".as_ptr()) as *const u8), ((b"target_if_dp_active_traffic_map\0".as_ptr()) as *const u8));
        return ((((22 as i32)).wrapping_neg()) as u32);
    }
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wmi handle\0".as_ptr()) as *const u8), ((b"target_if_dp_active_traffic_map\0".as_ptr()) as *const u8));
        return ((((22 as i32)).wrapping_neg()) as u32);
    }
    peer = wlan_objmgr_get_peer_by_mac(psoc, (((&raw mut ((*(req_buf)).mac).bytes)) as *mut u8), (((97 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((73 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer not found in the list\0".as_ptr()) as *const u8), ((b"target_if_dp_active_traffic_map\0".as_ptr()) as *const u8));
        return ((((22 as i32)).wrapping_neg()) as u32);
    }
    (cmd).vdev_id = (*(req_buf)).vdev_id;
    qdf_mem_copy((((((&raw mut ((cmd).peer_macaddr).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(req_buf)).mac).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    (cmd).active_traffic_map = (*(req_buf)).active_traffic_map;
    status = wmi_unified_peer_active_traffic_map_send(wmi_handle, (((&raw mut (cmd))) as *mut peer_active_traffic_map_params));
    if !(peer).is_null() {
        wlan_objmgr_peer_release_ref(peer, (((97 as i32)) as u32));
    }
    return status;
}

// source line 417
#[inline(always)]
unsafe extern "C" fn dp_register_tx_ops_opm_stats(mut sb_ops: *mut wlan_dp_psoc_sb_ops) {
    (*(sb_ops)).dp_send_opm_stats_cmd = Some(target_if_dp_send_opm_stats_cmd);
}

// source line 502
#[inline(always)]
unsafe extern "C" fn target_if_dp_register_ipa_vlan_ops(mut sb_ops: *mut wlan_dp_psoc_sb_ops) {
}

// source line 507
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_dp_register_tx_ops(mut sb_ops: *mut wlan_dp_psoc_sb_ops) {
    (*(sb_ops)).dp_arp_stats_register_event_handler = Some(target_if_dp_arp_stats_register_event_handler);
    (*(sb_ops)).dp_arp_stats_unregister_event_handler = Some(target_if_dp_arp_stats_unregister_event_handler);
    (*(sb_ops)).dp_get_arp_req_stats = Some(target_if_dp_get_arp_req_stats);
    (*(sb_ops)).dp_set_arp_req_stats = Some(target_if_dp_set_arp_req_stats);
    (*(sb_ops)).dp_lro_config_cmd = Some(target_if_dp_lro_config_cmd);
    (*(sb_ops)).dp_send_dhcp_ind = Some(target_if_dp_send_dhcp_ind);
    (*(sb_ops)).dp_send_active_traffic_map = Some(target_if_dp_active_traffic_map);
    dp_register_tx_ops_opm_stats(sb_ops);
    target_if_dp_register_ipa_vlan_ops(sb_ops);
}

// source line 525
#[unsafe(no_mangle)]
pub unsafe extern "C" fn target_if_dp_register_rx_ops(mut nb_ops: *mut wlan_dp_psoc_nb_ops) {
}

