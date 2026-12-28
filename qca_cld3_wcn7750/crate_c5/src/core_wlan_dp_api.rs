// ===========================================================================
// LAYER 1: Module Core Logic — wlan_dp_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/dp/dispatcher/src/wlan_dp_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 29
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_update_peer_map_unmap_version(mut version: *mut u8) {
    __wlan_dp_update_peer_map_unmap_version(version);
}

// source line 34
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_runtime_suspend(mut soc: *mut cdp_soc_t, mut pdev_id: u8) -> u32 {
    return __wlan_dp_runtime_suspend(soc, pdev_id);
}

// source line 39
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_runtime_resume(mut soc: *mut cdp_soc_t, mut pdev_id: u8) -> u32 {
    return __wlan_dp_runtime_resume(soc, pdev_id);
}

// source line 44
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_print_fisa_rx_stats(mut stats_id: u32) {
    dp_print_fisa_rx_stats(stats_id);
}

// source line 49
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_set_fst_in_cmem(mut fst_in_cmem: bool) {
    dp_set_fst_in_cmem(fst_in_cmem);
}

// source line 54
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_set_fisa_dynamic_aggr_size_support(mut dynamic_aggr_size_support: bool) {
    dp_set_fisa_dynamic_aggr_size_support(dynamic_aggr_size_support);
}

// source line 81
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_fpm_is_tid_override(mut nbuf: *mut sk_buff, mut tid: *mut u8) -> bool {
    return fpm_is_tid_override(nbuf, tid);
}

// source line 87
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_update_def_link(mut psoc: *mut wlan_objmgr_psoc, mut intf_mac: *mut qdf_mac_addr, mut vdev: *mut wlan_objmgr_vdev) {
    __wlan_dp_update_def_link(psoc, intf_mac, vdev);
}

// source line 170
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_notify_vdev_mac_id_migration(mut vdev: *mut wlan_objmgr_vdev, mut old_mac_id: u32, mut new_mac_id: u32) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_get_context();
    if (((!(!(dp_ctx).is_null()))) || ((!(!((*(dp_ctx)).rsrc_mgr_ctx).is_null())))) {
        return;
    }
    wlan_dp_resource_mgr_notify_vdev_mac_id_migration((*(dp_ctx)).rsrc_mgr_ctx, vdev, old_mac_id, new_mac_id);
}

// source line 185
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_notify_ndp_channel_info(mut peer: *mut wlan_objmgr_peer, mut ch_info: *mut nan_datapath_channel_info, mut num_channels: u32) {
    let mut dp_ctx: *mut wlan_dp_psoc_context = dp_get_context();
    if (((!(!(dp_ctx).is_null()))) || ((!(!((*(dp_ctx)).rsrc_mgr_ctx).is_null())))) {
        return;
    }
    wlan_dp_resource_mgr_notify_ndp_channel_info((*(dp_ctx)).rsrc_mgr_ctx, peer, ch_info, num_channels);
}

