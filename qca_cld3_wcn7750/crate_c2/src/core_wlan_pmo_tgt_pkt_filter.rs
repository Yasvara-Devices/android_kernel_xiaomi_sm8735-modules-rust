// ===========================================================================
// LAYER 1: Module Core Logic — wlan_pmo_tgt_pkt_filter
// Source: qcom/opensource/wlan/qcacld-3.0/components/pmo/dispatcher/src/wlan_pmo_tgt_pkt_filter.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 28
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_tgt_set_pkt_filter(mut vdev: *mut wlan_objmgr_vdev, mut pmo_set_pkt_fltr_req: *mut pmo_rcv_pkt_fltr_cfg, mut vdev_id: u8) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut request_buf: *mut pmo_rcv_pkt_fltr_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_rcv_pkt_fltr_cfg);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pmo_tx_ops: wlan_pmo_tx_ops = core::mem::zeroed::<wlan_pmo_tx_ops>();
    let mut peer_bssid: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    '__lbl_out: {
        request_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_rcv_pkt_fltr_cfg);
        __qdf_trace_noop((((77 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        psoc = wlan_vdev_get_psoc(vdev);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc unavailable for vdev %pK\0".as_ptr()) as *const u8), ((b"pmo_tgt_set_pkt_filter\0".as_ptr()) as *const u8), vdev);
            status = (((29 as i32)) as u32);
            break '__lbl_out;
        }
        __qdf_trace_noop((((77 as i32)) as u32), ((b"filter_type=%d, filter_id = %d\0".as_ptr()) as *const u8), (*(pmo_set_pkt_fltr_req)).filter_type, (((*(pmo_set_pkt_fltr_req)).filter_id) as i32));
        request_buf = ((__qdf_mem_malloc((308u64), ((b"pmo_tgt_set_pkt_filter\0".as_ptr()) as *const u8), (((51 as i32)) as u32))) as *mut pmo_rcv_pkt_fltr_cfg);
        if (!(!(request_buf).is_null())) {
            status = (((2 as i32)) as u32);
            break '__lbl_out;
        }
        status = pmo_get_vdev_bss_peer_mac_addr(vdev, (((&raw mut (peer_bssid))) as *mut qdf_mac_addr));
        if ((status) != ((0 as u32))) {
            status = (((4 as i32)) as u32);
            break '__lbl_out;
        }
        qdf_mem_copy(((request_buf) as *mut core::ffi::c_void), ((pmo_set_pkt_fltr_req) as *const core::ffi::c_void), (((308u64)) as u32));
        qdf_mem_copy((((((&raw mut ((*(request_buf)).self_macaddr).bytes)) as *mut [u8; 6])) as *mut core::ffi::c_void), ((wlan_vdev_mlme_get_macaddr(vdev)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        qdf_copy_macaddr((((&raw mut (*(pmo_set_pkt_fltr_req)).bssid)) as *mut qdf_mac_addr), (((((&raw mut (peer_bssid))) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
        pmo_tx_ops = (*(pmo_psoc_get_priv(psoc))).pmo_tx_ops;
        if (!(((pmo_tx_ops).send_set_pkt_filter).is_some())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: send_set_pkt_filter is null\0".as_ptr()) as *const u8), ((b"pmo_tgt_set_pkt_filter\0".as_ptr()) as *const u8));
            status = (((29 as i32)) as u32);
            break '__lbl_out;
        }
        status = (((pmo_tx_ops).send_set_pkt_filter).unwrap_unchecked())(vdev, request_buf);
        if ((status) != ((0 as u32))) {
            break '__lbl_out;
        }
    } // label: out
    if !(request_buf).is_null() {
        __qdf_mem_free(((request_buf) as *mut core::ffi::c_void));
    }
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

// source line 92
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_tgt_clear_pkt_filter(mut vdev: *mut wlan_objmgr_vdev, mut pmo_clr_pkt_fltr_param: *mut pmo_rcv_pkt_fltr_clear_param, mut vdev_id: u8) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut request_buf: *mut pmo_rcv_pkt_fltr_clear_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_rcv_pkt_fltr_clear_param);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pmo_tx_ops: wlan_pmo_tx_ops = core::mem::zeroed::<wlan_pmo_tx_ops>();
    let mut peer_bssid: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    '__lbl_out: {
        request_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_rcv_pkt_fltr_clear_param);
        __qdf_trace_noop((((77 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        psoc = wlan_vdev_get_psoc(vdev);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc unavailable for vdev %pK\0".as_ptr()) as *const u8), ((b"pmo_tgt_clear_pkt_filter\0".as_ptr()) as *const u8), vdev);
            status = (((29 as i32)) as u32);
            break '__lbl_out;
        }
        __qdf_trace_noop((((77 as i32)) as u32), ((b"filter_id = %d\0".as_ptr()) as *const u8), (((*(pmo_clr_pkt_fltr_param)).filter_id) as i32));
        request_buf = ((__qdf_mem_malloc((20u64), ((b"pmo_tgt_clear_pkt_filter\0".as_ptr()) as *const u8), (((113 as i32)) as u32))) as *mut pmo_rcv_pkt_fltr_clear_param);
        if (!(!(request_buf).is_null())) {
            status = (((2 as i32)) as u32);
            break '__lbl_out;
        }
        status = pmo_get_vdev_bss_peer_mac_addr(vdev, (((&raw mut (peer_bssid))) as *mut qdf_mac_addr));
        if ((status) != ((0 as u32))) {
            status = (((4 as i32)) as u32);
            break '__lbl_out;
        }
        qdf_mem_copy(((request_buf) as *mut core::ffi::c_void), ((pmo_clr_pkt_fltr_param) as *const core::ffi::c_void), (((20u64)) as u32));
        qdf_mem_copy((((((&raw mut ((*(request_buf)).self_macaddr).bytes)) as *mut [u8; 6])) as *mut core::ffi::c_void), ((wlan_vdev_mlme_get_macaddr(vdev)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        qdf_copy_macaddr((((&raw mut (*(pmo_clr_pkt_fltr_param)).bssid)) as *mut qdf_mac_addr), (((((&raw mut (peer_bssid))) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
        pmo_tx_ops = (*(pmo_psoc_get_priv(psoc))).pmo_tx_ops;
        if (!(((pmo_tx_ops).send_clear_pkt_filter).is_some())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: send_clear_pkt_filter is null\0".as_ptr()) as *const u8), ((b"pmo_tgt_clear_pkt_filter\0".as_ptr()) as *const u8));
            status = (((29 as i32)) as u32);
            break '__lbl_out;
        }
        status = (((pmo_tx_ops).send_clear_pkt_filter).unwrap_unchecked())(vdev, request_buf);
        if ((status) != ((0 as u32))) {
            break '__lbl_out;
        }
    } // label: out
    if !(request_buf).is_null() {
        __qdf_mem_free(((request_buf) as *mut core::ffi::c_void));
    }
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

