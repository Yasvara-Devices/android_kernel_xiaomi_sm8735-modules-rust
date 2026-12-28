// ===========================================================================
// LAYER 1: Module Core Logic — wma_nan_datapath
// Source: qcom/opensource/wlan/qcacld-3.0/core/wma/src/wma_nan_datapath.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 38
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_add_sta_ndi_mode(mut wma: *mut t_wma_handle, mut add_sta: *mut tAddStaParams) -> u32 {
    let mut state: u32 = 0 as u32;
    let mut pdev_id: u8 = 0 as u8;
    let mut soc: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut status: u32 = 0 as u32;
    let mut iface: *mut wma_txrx_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_txrx_node);
    '__lbl_send_rsp: {
        state = (((2 as i32)) as u32);
        pdev_id = (0 as u8);
        soc = __cds_get_context((((71 as i32)) as u32), ((b"wma_add_sta_ndi_mode\0".as_ptr()) as *const u8));
        iface = (((((*(wma)).interfaces).wrapping_offset(((*(add_sta)).smesessionId) as isize))) as *mut wma_txrx_node);
        __qdf_trace_noop((((54 as i32)) as u32), ((b"vdev: %d, peer_mac_addr: %pM\0".as_ptr()) as *const u8), (((*(add_sta)).smesessionId) as i32), (((&raw mut (*(add_sta)).staMac)) as *mut u8));
        if cdp_find_peer_exist_on_vdev(((soc) as *mut cdp_soc_t), (*(add_sta)).smesessionId, (((&raw mut (*(add_sta)).staMac)) as *mut u8)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NDI peer already exists, peer_addr %pM\0".as_ptr()) as *const u8), ((b"wma_add_sta_ndi_mode\0".as_ptr()) as *const u8), (((&raw mut (*(add_sta)).staMac)) as *mut u8));
            (*(add_sta)).status = (((14 as i32)) as u32);
            break '__lbl_send_rsp;
        }
        if cdp_find_peer_exist(((soc) as *mut cdp_soc_t), pdev_id, (((&raw mut (*(add_sta)).staMac)) as *mut u8)) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer exists on other vdev with peer_addr %pM\0".as_ptr()) as *const u8), ((b"wma_add_sta_ndi_mode\0".as_ptr()) as *const u8), (((&raw mut (*(add_sta)).staMac)) as *mut u8));
            (*(add_sta)).status = (((14 as i32)) as u32);
            break '__lbl_send_rsp;
        }
        status = wma_create_peer(wma, (((&raw mut (*(add_sta)).staMac)) as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut tAddStaParams), (((4 as i32)) as u32), (*(add_sta)).smesessionId, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), ((0 as i32)) != 0);
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to create peer for %pM\0".as_ptr()) as *const u8), ((b"wma_add_sta_ndi_mode\0".as_ptr()) as *const u8), (((&raw mut (*(add_sta)).staMac)) as *mut u8));
            (*(add_sta)).status = status;
            break '__lbl_send_rsp;
        }
        if (!(cdp_find_peer_exist_on_vdev(((soc) as *mut cdp_soc_t), (*(add_sta)).smesessionId, (((&raw mut (*(add_sta)).staMac)) as *mut u8)))) {
            qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to find peer handle using peer mac %pM\0".as_ptr()) as *const u8), ((b"wma_add_sta_ndi_mode\0".as_ptr()) as *const u8), (((&raw mut (*(add_sta)).staMac)) as *mut u8));
            (*(add_sta)).status = (((16 as i32)) as u32);
            wma_remove_peer(wma, (((&raw mut (*(add_sta)).staMac)) as *mut u8), (*(add_sta)).smesessionId, ((0 as i32)) != 0);
            break '__lbl_send_rsp;
        }
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Moving peer %pM to state %d\0".as_ptr()) as *const u8), (((&raw mut (*(add_sta)).staMac)) as *mut u8), state);
        cdp_peer_state_update(((soc) as *mut cdp_soc_t), (((&raw mut (*(add_sta)).staMac)) as *mut u8), state);
        (*(add_sta)).nss = (((*(iface)).nss) as u32);
        (*(add_sta)).status = (0 as u32);
    } // label: send_rsp
    status = (*(add_sta)).status;
    __qdf_trace_noop((((54 as i32)) as u32), ((b"Sending add sta rsp to umac (mac:%pM, status:%d)\0".as_ptr()) as *const u8), (((&raw mut (*(add_sta)).staMac)) as *mut u8), (*(add_sta)).status);
    wma_send_msg_high_priority(wma, (((4130 as i32)) as u16), ((add_sta) as *mut core::ffi::c_void), (0 as u32));
    return status;
    0 as u32
}

// source line 108
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wma_delete_sta_req_ndi_mode(mut wma: *mut t_wma_handle, mut del_sta: *mut tDeleteStaParams) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    let mut del_req: *mut wma_target_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wma_target_req);
    '__lbl_send_rsp: {
        vdev_id = (*(del_sta)).smesessionId;
        status = wma_remove_peer(wma, (((&raw mut (*(del_sta)).staMac)) as *mut u8), vdev_id, ((0 as i32)) != 0);
        (*(del_sta)).status = (0 as u32);
        if (((((0 as u32)) == (status))) && ((((wmi_service_enabled((((*(wma)).wmi_handle) as *mut wmi_unified), (((110 as i32)) as u32))) as i32)) != 0)) {
            __qdf_trace_noop((((54 as i32)) as u32), ((b"Wait for the peer delete. vdev_id %d\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            del_req = wma_fill_hold_req(wma, vdev_id, (((4131 as i32)) as u32), (((14 as i32)) as u8), (((&raw mut (*(del_sta)).staMac)) as *mut u8), ((del_sta) as *mut core::ffi::c_void), (((8000 as i32)) as u32));
            if (!(!(del_req).is_null())) {
                qdf_trace_msg((((54 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to allocate request for vdev_id %d\0".as_ptr()) as *const u8), ((b"wma_delete_sta_req_ndi_mode\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                status = (((29 as i32)) as u32);
                break '__lbl_send_rsp;
            }
            return (0 as u32);
        }
    } // label: send_rsp
    if ((*(del_sta)).respReqd) != 0 {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"Sending del rsp to umac (status: %d)\0".as_ptr()) as *const u8), (*(del_sta)).status);
        wma_send_msg_high_priority(wma, (((4132 as i32)) as u16), ((del_sta) as *mut core::ffi::c_void), (0 as u32));
    } else {
        __qdf_trace_noop((((54 as i32)) as u32), ((b"NDI Del Sta resp not needed\0".as_ptr()) as *const u8));
        __qdf_mem_free(((del_sta) as *mut core::ffi::c_void));
    }
    return status;
    0 as u32
}

