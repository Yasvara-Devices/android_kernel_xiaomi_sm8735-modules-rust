// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_nud_tracking
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_nud_tracking.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 37
unsafe extern "C" fn hdd_handle_nud_fail_sta(mut hdd_ctx: *mut hdd_context, mut adapter: *mut hdd_adapter) {
    let mut ap_info: reject_ap_info = core::mem::zeroed::<reject_ap_info>();
    let mut sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut bssid: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    if hdd_is_roaming_in_progress(hdd_ctx) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Roaming already in progress, cannot trigger roam.\0".as_ptr()) as *const u8));
        return;
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"nud fail detected, try roaming to better BSSID, vdev id: %d\0".as_ptr()) as *const u8), (((*((*(adapter)).deflink)).vdev_id) as i32));
    sta_ctx = (((&raw mut ((*((*(adapter)).deflink)).session).station)) as *mut hdd_station_ctx);
    qdf_mem_zero((((((&raw mut (ap_info))) as *mut reject_ap_info)) as *mut core::ffi::c_void), (((104u64)) as u32));
    (ap_info).bssid = ((*(sta_ctx)).conn_info).bssid;
    (ap_info).reject_ap_type = (((2 as i32)) as u32);
    (ap_info).reject_reason = (((1 as i32)) as u32);
    (ap_info).source = (((1 as i32)) as u32);
    wlan_update_mlo_reject_ap_info((*(hdd_ctx)).pdev, (*((*(adapter)).deflink)).vdev_id, (((&raw mut (ap_info))) as *mut reject_ap_info));
    ucfg_dlm_add_bssid_to_reject_list((*(hdd_ctx)).pdev, (((&raw mut (ap_info))) as *mut reject_ap_info));
    if roaming_offload_enabled(hdd_ctx) {
        qdf_zero_macaddr((((&raw mut (bssid))) as *mut qdf_mac_addr));
        ucfg_wlan_cm_roam_invoke((*(hdd_ctx)).pdev, (*((*(adapter)).deflink)).vdev_id, (((&raw mut (bssid))) as *mut qdf_mac_addr), (0 as u32), (((2 as i32)) as u32));
    }
}

// source line 71
unsafe extern "C" fn hdd_handle_nud_fail_non_sta(mut link_info: *mut wlan_hdd_link_info) {
    let mut status: u32 = wlan_mlo_mgr_link_switch_defer_disconnect_req((*(link_info)).vdev, (((5 as i32)) as u32), (((65521 as i32)) as u32));
    if ((((status) != ((((6 as i32)) as u32)))) && ((((0 as u32)) != (status)))) {
        wlan_hdd_cm_issue_disconnect(link_info, (((65521 as i32)) as u32), ((0 as i32)) != 0);
    }
}

// source line 91
unsafe extern "C" fn __hdd_nud_failure_work(mut adapter: *mut hdd_adapter) {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut status: i32 = 0 as i32;
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"__hdd_nud_failure_work\0".as_ptr()) as *const u8));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    status = __hdd_validate_adapter(adapter, ((b"__hdd_nud_failure_work\0".as_ptr()) as *const u8));
    if (status) != 0 {
        return;
    }
    hdd_ctx = (*(adapter)).hdd_ctx;
    status = __wlan_hdd_validate_context(hdd_ctx, ((b"__hdd_nud_failure_work\0".as_ptr()) as *const u8));
    if (((0 as i32)) != (status)) {
        return;
    }
    if (!(hdd_cm_is_vdev_associated((*(adapter)).deflink))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Not in Connected State\0".as_ptr()) as *const u8));
        return;
    }
    if (*(hdd_ctx)).hdd_wlan_suspended {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"wlan is suspended, ignore NUD failure event\0".as_ptr()) as *const u8));
        return;
    }
    if ((!(soc).is_null()) && ((((ucfg_dp_nud_fail_data_stall_evt_enabled()) as i32)) != 0)) {
        qdf_trace_msg((((59 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Data stall due to NUD failure\0".as_ptr()) as *const u8), ((b"__hdd_nud_failure_work\0".as_ptr()) as *const u8));
        cdp_post_data_stall_event(((soc) as *mut cdp_soc_t), (((1 as i32)) as u32), (((258 as i32)) as u32), (0 as u32), (((255 as i32)) as u32), (((2 as i32)) as u32));
    }
    if (((((*(adapter)).device_mode) == ((0 as u32)))) && ((((ucfg_dp_is_roam_after_nud_enabled((*(hdd_ctx)).psoc)) as i32)) != 0)) {
        hdd_handle_nud_fail_sta(hdd_ctx, adapter);
        return;
    }
    hdd_handle_nud_fail_non_sta((*(adapter)).deflink);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 138
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_nud_failure_work(mut context: *mut opaque_hdd_callback_handle, mut netdev: *mut net_device) {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    adapter = ((netdev_priv(((netdev) as *const net_device))) as *mut hdd_adapter);
    if (!(!(adapter).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: adapter is null\0".as_ptr()) as *const u8), ((b"hdd_nud_failure_work\0".as_ptr()) as *const u8));
        return;
    }
    if (__osif_vdev_sync_op_start((*(adapter)).dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"hdd_nud_failure_work\0".as_ptr()) as *const u8))) != 0 {
        return;
    }
    __hdd_nud_failure_work(adapter);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"hdd_nud_failure_work\0".as_ptr()) as *const u8));
}

