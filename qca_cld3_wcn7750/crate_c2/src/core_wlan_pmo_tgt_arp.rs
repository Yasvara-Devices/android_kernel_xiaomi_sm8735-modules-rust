// ===========================================================================
// LAYER 1: Module Core Logic — wlan_pmo_tgt_arp
// Source: qcom/opensource/wlan/qcacld-3.0/components/pmo/dispatcher/src/wlan_pmo_tgt_arp.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 29
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_tgt_enable_arp_offload_req(mut vdev: *mut wlan_objmgr_vdev, mut vdev_id: u8) -> u32 {
    let mut arp_offload_req: *mut pmo_arp_offload_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_arp_offload_params);
    let mut ns_offload_req: *mut pmo_ns_offload_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_ns_offload_params);
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_vdev_priv_obj);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut status: u32 = 0 as u32;
    let mut pmo_tx_ops: wlan_pmo_tx_ops = core::mem::zeroed::<wlan_pmo_tx_ops>();
    '__lbl_out: {
        arp_offload_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_arp_offload_params);
        ns_offload_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_ns_offload_params);
        vdev_ctx = pmo_vdev_get_priv(vdev);
        psoc = pmo_vdev_get_psoc(vdev);
        arp_offload_req = ((__qdf_mem_malloc((12u64), ((b"pmo_tgt_enable_arp_offload_req\0".as_ptr()) as *const u8), (((43 as i32)) as u32))) as *mut pmo_arp_offload_params);
        if (!(!(arp_offload_req).is_null())) {
            status = (((2 as i32)) as u32);
            break '__lbl_out;
        }
        ns_offload_req = ((__qdf_mem_malloc((652u64), ((b"pmo_tgt_enable_arp_offload_req\0".as_ptr()) as *const u8), (((49 as i32)) as u32))) as *mut pmo_ns_offload_params);
        if (!(!(ns_offload_req).is_null())) {
            status = (((2 as i32)) as u32);
            break '__lbl_out;
        }
        qdf_spin_lock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock), ((b"pmo_tgt_enable_arp_offload_req\0".as_ptr()) as *const u8));
        qdf_mem_copy(((arp_offload_req) as *mut core::ffi::c_void), (((((&raw mut (*(vdev_ctx)).vdev_arp_req)) as *mut pmo_arp_offload_params)) as *const core::ffi::c_void), (((12u64)) as u32));
        qdf_mem_copy(((ns_offload_req) as *mut core::ffi::c_void), (((((&raw mut (*(vdev_ctx)).vdev_ns_req)) as *mut pmo_ns_offload_params)) as *const core::ffi::c_void), (((652u64)) as u32));
        qdf_spin_unlock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock));
        __qdf_trace_noop((((77 as i32)) as u32), ((b"vdev_id: %d: ARP offload %d NS offload %d ns_count %u\0".as_ptr()) as *const u8), ((vdev_id) as i32), (((*(arp_offload_req)).enable) as i32), (((*(ns_offload_req)).enable) as i32), (*(ns_offload_req)).num_ns_offload_count);
        pmo_tx_ops = (*(pmo_psoc_get_priv(psoc))).pmo_tx_ops;
        if (!(((pmo_tx_ops).send_arp_offload_req).is_some())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: send_arp_offload_req is null\0".as_ptr()) as *const u8), ((b"pmo_tgt_enable_arp_offload_req\0".as_ptr()) as *const u8));
            status = (((29 as i32)) as u32);
            break '__lbl_out;
        }
        status = (((pmo_tx_ops).send_arp_offload_req).unwrap_unchecked())(vdev, arp_offload_req, ns_offload_req);
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send ARP offload\0".as_ptr()) as *const u8), ((b"pmo_tgt_enable_arp_offload_req\0".as_ptr()) as *const u8));
            break '__lbl_out;
        }
        qdf_spin_lock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock), ((b"pmo_tgt_enable_arp_offload_req\0".as_ptr()) as *const u8));
        if (((*(vdev_ctx)).vdev_arp_req).enable) != 0 {
            ((*(vdev_ctx)).vdev_arp_req).is_offload_applied = ((1 as i32)) != 0;
        }
        if (((*(vdev_ctx)).vdev_ns_req).enable) != 0 {
            ((*(vdev_ctx)).vdev_ns_req).is_offload_applied = ((1 as i32)) != 0;
        }
        qdf_spin_unlock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock));
    } // label: out
    if !(arp_offload_req).is_null() {
        __qdf_mem_free(((arp_offload_req) as *mut core::ffi::c_void));
    }
    if !(ns_offload_req).is_null() {
        __qdf_mem_free(((ns_offload_req) as *mut core::ffi::c_void));
    }
    return status;
    0 as u32
}

// source line 95
#[unsafe(no_mangle)]
pub unsafe extern "C" fn pmo_tgt_disable_arp_offload_req(mut vdev: *mut wlan_objmgr_vdev, mut vdev_id: u8) -> u32 {
    let mut arp_offload_req: *mut pmo_arp_offload_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_arp_offload_params);
    let mut ns_offload_req: *mut pmo_ns_offload_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_ns_offload_params);
    let mut vdev_ctx: *mut pmo_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_vdev_priv_obj);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut status: u32 = 0 as u32;
    let mut pmo_tx_ops: wlan_pmo_tx_ops = core::mem::zeroed::<wlan_pmo_tx_ops>();
    '__lbl_out: {
        arp_offload_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_arp_offload_params);
        ns_offload_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pmo_ns_offload_params);
        __qdf_trace_noop((((77 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        vdev_ctx = pmo_vdev_get_priv(vdev);
        psoc = pmo_vdev_get_psoc(vdev);
        arp_offload_req = ((__qdf_mem_malloc((12u64), ((b"pmo_tgt_disable_arp_offload_req\0".as_ptr()) as *const u8), (((111 as i32)) as u32))) as *mut pmo_arp_offload_params);
        if (!(!(arp_offload_req).is_null())) {
            status = (((2 as i32)) as u32);
            break '__lbl_out;
        }
        ns_offload_req = ((__qdf_mem_malloc((652u64), ((b"pmo_tgt_disable_arp_offload_req\0".as_ptr()) as *const u8), (((117 as i32)) as u32))) as *mut pmo_ns_offload_params);
        if (!(!(ns_offload_req).is_null())) {
            status = (((2 as i32)) as u32);
            break '__lbl_out;
        }
        qdf_spin_lock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock), ((b"pmo_tgt_disable_arp_offload_req\0".as_ptr()) as *const u8));
        qdf_mem_copy(((arp_offload_req) as *mut core::ffi::c_void), (((((&raw mut (*(vdev_ctx)).vdev_arp_req)) as *mut pmo_arp_offload_params)) as *const core::ffi::c_void), (((12u64)) as u32));
        qdf_mem_copy(((ns_offload_req) as *mut core::ffi::c_void), (((((&raw mut (*(vdev_ctx)).vdev_ns_req)) as *mut pmo_ns_offload_params)) as *const core::ffi::c_void), (((652u64)) as u32));
        qdf_spin_unlock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock));
        __qdf_trace_noop((((77 as i32)) as u32), ((b"ARP Offload vdev_id: %d enable: %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), (((*(arp_offload_req)).enable) as i32));
        __qdf_trace_noop((((77 as i32)) as u32), ((b"NS Offload vdev_id: %d enable: %d ns_count: %u\0".as_ptr()) as *const u8), ((vdev_id) as i32), (((*(ns_offload_req)).enable) as i32), (*(ns_offload_req)).num_ns_offload_count);
        pmo_tx_ops = (*(pmo_psoc_get_priv(psoc))).pmo_tx_ops;
        if (!(((pmo_tx_ops).send_arp_offload_req).is_some())) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: send_arp_offload_req is null\0".as_ptr()) as *const u8), ((b"pmo_tgt_disable_arp_offload_req\0".as_ptr()) as *const u8));
            status = (((29 as i32)) as u32);
            break '__lbl_out;
        }
        status = (((pmo_tx_ops).send_arp_offload_req).unwrap_unchecked())(vdev, arp_offload_req, ns_offload_req);
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((77 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send ARP offload\0".as_ptr()) as *const u8), ((b"pmo_tgt_disable_arp_offload_req\0".as_ptr()) as *const u8));
        }
        qdf_spin_lock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock), ((b"pmo_tgt_disable_arp_offload_req\0".as_ptr()) as *const u8));
        ((*(vdev_ctx)).vdev_arp_req).is_offload_applied = ((0 as i32)) != 0;
        ((*(vdev_ctx)).vdev_ns_req).is_offload_applied = ((0 as i32)) != 0;
        qdf_spin_unlock_bh((((&raw mut (*(vdev_ctx)).pmo_vdev_lock)) as *mut qdf_spinlock));
    } // label: out
    if !(arp_offload_req).is_null() {
        __qdf_mem_free(((arp_offload_req) as *mut core::ffi::c_void));
    }
    if !(ns_offload_req).is_null() {
        __qdf_mem_free(((ns_offload_req) as *mut core::ffi::c_void));
    }
    __qdf_trace_noop((((77 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as u32
}

