// ===========================================================================
// LAYER 1: Module Core Logic — wlan_cm_tgt_if_tx_api
// Source: qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/connection_mgr/dispatcher/src/wlan_cm_tgt_if_tx_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 36
#[inline(always)]
unsafe extern "C" fn wlan_cm_roam_get_tx_ops_from_vdev(mut vdev: *mut wlan_objmgr_vdev) -> *mut wlan_cm_roam_tx_ops {
    let mut psoc_ext_priv: *mut wlan_mlme_psoc_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_mlme_psoc_ext_obj);
    let mut tx_ops: *mut wlan_cm_roam_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_roam_tx_ops);
    let mut psoc: *mut wlan_objmgr_psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc object is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_roam_get_tx_ops_from_vdev\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_roam_tx_ops);
    }
    psoc_ext_priv = wlan_psoc_mlme_get_ext_hdl(psoc);
    if (!(!(psoc_ext_priv).is_null())) {
        qdf_trace_msg((((31 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc legacy private object is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_roam_get_tx_ops_from_vdev\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_roam_tx_ops);
    }
    tx_ops = (((&raw mut (*(psoc_ext_priv)).rso_tx_ops)) as *mut wlan_cm_roam_tx_ops);
    return tx_ops;
}

// source line 61
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_roam_send_set_vdev_pcl(mut psoc: *mut wlan_objmgr_psoc, mut pcl_req: *mut set_pcl_req) -> u32 {
    let mut roam_tx_ops: *mut wlan_cm_roam_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_roam_tx_ops);
    let mut freq_list: *mut fw_scan_channels = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fw_scan_channels);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut weights: *mut wmi_pcl_chan_weights = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_pcl_chan_weights);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut status: u32 = 0 as u32;
    let mut band_capability: u32 = 0 as u32;
    let mut i: u16 = 0 as u16;
    let mut is_channel_allowed: bool = false;
    '__lbl_end: {
        status = (((16 as i32)) as u32);
        if (((!(!(pcl_req).is_null()))) || ((((((*(pcl_req)).vdev_id) as i32)) == ((255 as i32))))) {
            return (((16 as i32)) as u32);
        }
        status = ucfg_mlme_get_band_capability(psoc, (((&raw mut (band_capability))) as *mut u32));
        if (((0 as u32)) != (status)) {
            return (((16 as i32)) as u32);
        }
        __qdf_trace_noop((((104 as i32)) as u32), ((b"RSO_CFG: band_capability:%d band_mask:%d for vdev[%d]\0".as_ptr()) as *const u8), band_capability, (*(pcl_req)).band_mask, (((*(pcl_req)).vdev_id) as i32));
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (*(pcl_req)).vdev_id, (((1 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev object is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_roam_send_set_vdev_pcl\0".as_ptr()) as *const u8));
            status = (((16 as i32)) as u32);
            return status;
        }
        pdev = wlan_vdev_get_pdev(vdev);
        if (!(!(pdev).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev object is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_roam_send_set_vdev_pcl\0".as_ptr()) as *const u8));
            status = (((16 as i32)) as u32);
            return status;
        }
        roam_tx_ops = wlan_cm_roam_get_tx_ops_from_vdev(vdev);
        if (((!(!(roam_tx_ops).is_null()))) || ((!(((*(roam_tx_ops)).send_vdev_set_pcl_cmd).is_some())))) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: send_vdev_set_pcl_cmd is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_roam_send_set_vdev_pcl\0".as_ptr()) as *const u8));
            status = (((16 as i32)) as u32);
            break '__lbl_end;
        }
        freq_list = ((__qdf_mem_malloc((412u64), ((b"wlan_cm_roam_send_set_vdev_pcl\0".as_ptr()) as *const u8), (((110 as i32)) as u32))) as *mut fw_scan_channels);
        if (!(!(freq_list).is_null())) {
            status = (((16 as i32)) as u32);
            break '__lbl_end;
        }
        mlme_get_fw_scan_channels(psoc, (((&raw mut (*(freq_list)).freq)) as *mut u32), (((&raw mut (*(freq_list)).num_channels)) as *mut u8));
        weights = (((&raw mut (*(pcl_req)).chan_weights)) as *mut wmi_pcl_chan_weights);
        {
            i = (0 as u16);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((((*(freq_list)).num_channels) as i32)))) { break '__kf_loop_1; }
                (*((((&raw mut (*(weights)).saved_chan_list)) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(freq_list)).freq)) as *mut u32)).wrapping_offset((i) as isize));
            }
        }
        (*(weights)).saved_num_chan = (((*(freq_list)).num_channels) as u32);
        if (*(pcl_req)).clear_vdev_pcl {
            (*(weights)).saved_num_chan = (0 as u32);
        }
        status = policy_mgr_get_valid_chan_weights(psoc, ((weights) as *mut policy_mgr_pcl_chan_weights), (0 as u32), vdev);
        __qdf_mem_free(((freq_list) as *mut core::ffi::c_void));
        {
            i = (0 as u16);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(weights)).saved_num_chan))) { break '__kf_loop_2; }
                (*((((&raw mut (*(weights)).weighed_valid_list)) as *mut u8)).wrapping_offset((i) as isize)) = ((wma_map_pcl_weights((((*((((&raw mut (*(weights)).weighed_valid_list)) as *mut u8)).wrapping_offset((i) as isize))) as u32))) as u8);
                if ((((((((((((band_capability) as u64)) == ((2 as u64)))) || (((((band_capability) as u64)) == ((4 as u64)))))) || ((((((*(pcl_req)).band_mask) as u64)) == ((2 as u64)))))) || ((((((*(pcl_req)).band_mask) as u64)) == ((4 as u64)))))) && ((((wlan_reg_is_24ghz_ch_freq((*((((&raw mut (*(weights)).saved_chan_list)) as *mut u32)).wrapping_offset((i) as isize)))) as i32)) != 0)) {
                    (*((((&raw mut (*(weights)).weighed_valid_list)) as *mut u8)).wrapping_offset((i) as isize)) = (0 as u8);
                }
                if ((((((((band_capability) as u64)) == ((1 as u64)))) || ((((((*(pcl_req)).band_mask) as u64)) == ((1 as u64)))))) && ((!(wlan_reg_is_24ghz_ch_freq((*((((&raw mut (*(weights)).saved_chan_list)) as *mut u32)).wrapping_offset((i) as isize))))))) {
                    (*((((&raw mut (*(weights)).weighed_valid_list)) as *mut u8)).wrapping_offset((i) as isize)) = (0 as u8);
                }
                is_channel_allowed = policy_mgr_is_sta_chan_valid_for_connect_and_roam(pdev, (*((((&raw mut (*(weights)).saved_chan_list)) as *mut u32)).wrapping_offset((i) as isize)));
                if (!(is_channel_allowed)) {
                    (*((((&raw mut (*(weights)).weighed_valid_list)) as *mut u8)).wrapping_offset((i) as isize)) = (0 as u8);
                }
            }
        }
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error in creating weighed pcl\0".as_ptr()) as *const u8), ((b"wlan_cm_roam_send_set_vdev_pcl\0".as_ptr()) as *const u8));
            break '__lbl_end;
        }
        __qdf_trace_noop((((104 as i32)) as u32), ((b"RSO_CFG: Dump Vdev PCL weights for vdev[%d]\0".as_ptr()) as *const u8), (((*(pcl_req)).vdev_id) as i32));
        policy_mgr_dump_channel_list((*(weights)).saved_num_chan, (((&raw mut (*(weights)).saved_chan_list)) as *mut u32), (((&raw mut (*(weights)).weighed_valid_list)) as *mut u8));
        status = (((*(roam_tx_ops)).send_vdev_set_pcl_cmd).unwrap_unchecked())(vdev, pcl_req);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: set vdev PCL failed\0".as_ptr()) as *const u8), ((b"wlan_cm_roam_send_set_vdev_pcl\0".as_ptr()) as *const u8));
        }
    } // label: end
    wlan_objmgr_vdev_release_ref(vdev, (((1 as i32)) as u32));
    return status;
    0 as u32
}

// source line 181
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_tgt_send_roam_rt_stats_config(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut roam_disable_cfg) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut roam_tx_ops: *mut wlan_cm_roam_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_roam_tx_ops);
    let mut vdev: *mut wlan_objmgr_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (*(req)).vdev_id, (((2 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    roam_tx_ops = wlan_cm_roam_get_tx_ops_from_vdev(vdev);
    if (((!(!(roam_tx_ops).is_null()))) || ((!(((*(roam_tx_ops)).send_roam_rt_stats_config).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d send_roam_rt_stats_config is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_tgt_send_roam_rt_stats_config\0".as_ptr()) as *const u8), (((*(req)).vdev_id) as i32));
        wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
        return (((4 as i32)) as u32);
    }
    status = (((*(roam_tx_ops)).send_roam_rt_stats_config).unwrap_unchecked())(vdev, (*(req)).vdev_id, (*(req)).cfg);
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d fail to send roam rt stats config\0".as_ptr()) as *const u8), (((*(req)).vdev_id) as i32));
    }
    wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
    return status;
}

// source line 212
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_tgt_send_roam_ho_delay_config(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut roam_ho_delay: u16) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut roam_tx_ops: *mut wlan_cm_roam_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_roam_tx_ops);
    let mut vdev: *mut wlan_objmgr_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((2 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    roam_tx_ops = wlan_cm_roam_get_tx_ops_from_vdev(vdev);
    if (((!(!(roam_tx_ops).is_null()))) || ((!(((*(roam_tx_ops)).send_roam_ho_delay_config).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d send_roam_ho_delay_config is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_tgt_send_roam_ho_delay_config\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
        return (((4 as i32)) as u32);
    }
    status = (((*(roam_tx_ops)).send_roam_ho_delay_config).unwrap_unchecked())(vdev, vdev_id, roam_ho_delay);
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d fail to send roam HO delay config\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    }
    wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
    return status;
}

// source line 244
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_tgt_exclude_rm_partial_scan_freq(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut exclude_rm_partial_scan_freq: u8) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut roam_tx_ops: *mut wlan_cm_roam_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_roam_tx_ops);
    let mut vdev: *mut wlan_objmgr_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((2 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    roam_tx_ops = wlan_cm_roam_get_tx_ops_from_vdev(vdev);
    if (((!(!(roam_tx_ops).is_null()))) || ((!(((*(roam_tx_ops)).send_exclude_rm_partial_scan_freq).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d send_exclude_rm_partial_scan_freq is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_tgt_exclude_rm_partial_scan_freq\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
        return (((4 as i32)) as u32);
    }
    status = (((*(roam_tx_ops)).send_exclude_rm_partial_scan_freq).unwrap_unchecked())(vdev, exclude_rm_partial_scan_freq);
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d fail to exclude roam partial scan freq\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    }
    wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
    return status;
}

// source line 276
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_tgt_send_roam_full_scan_6ghz_on_disc(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut roam_full_scan_6ghz_on_disc: u8) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut roam_tx_ops: *mut wlan_cm_roam_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_roam_tx_ops);
    let mut vdev: *mut wlan_objmgr_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((2 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    roam_tx_ops = wlan_cm_roam_get_tx_ops_from_vdev(vdev);
    if (((!(!(roam_tx_ops).is_null()))) || ((!(((*(roam_tx_ops)).send_roam_full_scan_6ghz_on_disc).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d send_roam_full_scan_6ghz_on_disc is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_tgt_send_roam_full_scan_6ghz_on_disc\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
        return (((4 as i32)) as u32);
    }
    status = (((*(roam_tx_ops)).send_roam_full_scan_6ghz_on_disc).unwrap_unchecked())(vdev, roam_full_scan_6ghz_on_disc);
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d fail to send inclusion of 6 GHz channels\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    }
    wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
    return status;
}

// source line 310
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_tgt_send_roam_linkspeed_state(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut roam_disable_cfg) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut roam_tx_ops: *mut wlan_cm_roam_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_roam_tx_ops);
    let mut vdev: *mut wlan_objmgr_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (*(req)).vdev_id, (((2 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    roam_tx_ops = wlan_cm_roam_get_tx_ops_from_vdev(vdev);
    if (((!(!(roam_tx_ops).is_null()))) || ((!(((*(roam_tx_ops)).send_roam_linkspeed_state).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d send_roam_linkspeed_state is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_tgt_send_roam_linkspeed_state\0".as_ptr()) as *const u8), (((*(req)).vdev_id) as i32));
        wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
        return (((4 as i32)) as u32);
    }
    status = (((*(roam_tx_ops)).send_roam_linkspeed_state).unwrap_unchecked())(vdev, (*(req)).vdev_id, ((*(req)).cfg) != 0);
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d fail to send roam linkspeed state\0".as_ptr()) as *const u8), (((*(req)).vdev_id) as i32));
    }
    wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
    return status;
}

// source line 343
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_tgt_send_roam_scan_offload_rssi_params(mut vdev: *mut wlan_objmgr_vdev, mut roam_rssi_params: *mut wlan_roam_offload_scan_rssi_params) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    let mut roam_tx_ops: *mut wlan_cm_roam_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_roam_tx_ops);
    vdev_id = wlan_vdev_get_id(vdev);
    roam_tx_ops = wlan_cm_roam_get_tx_ops_from_vdev(vdev);
    if (((!(!(roam_tx_ops).is_null()))) || ((!(((*(roam_tx_ops)).send_roam_scan_offload_rssi_params).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d send_roam_scan_offload_rssi_params is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_tgt_send_roam_scan_offload_rssi_params\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
        return (((4 as i32)) as u32);
    }
    status = (((*(roam_tx_ops)).send_roam_scan_offload_rssi_params).unwrap_unchecked())(vdev, roam_rssi_params);
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d fail to send roam scan offload RSSI params\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    }
    return status;
}

// source line 373
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_tgt_send_roam_vendor_handoff_config(mut psoc: *mut wlan_objmgr_psoc, mut req: *mut vendor_handoff_cfg) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut roam_tx_ops: *mut wlan_cm_roam_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_roam_tx_ops);
    let mut vdev: *mut wlan_objmgr_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (((*(req)).vdev_id) as u8), (((2 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    roam_tx_ops = wlan_cm_roam_get_tx_ops_from_vdev(vdev);
    if (((!(!(roam_tx_ops).is_null()))) || ((!(((*(roam_tx_ops)).send_roam_vendor_handoff_config).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d send_roam_vendor_handoff_config is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_tgt_send_roam_vendor_handoff_config\0".as_ptr()) as *const u8), (*(req)).vdev_id);
        wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
        return (((4 as i32)) as u32);
    }
    status = (((*(roam_tx_ops)).send_roam_vendor_handoff_config).unwrap_unchecked())(vdev, (((*(req)).vdev_id) as u8), (*(req)).param_id);
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d fail to send roam vendor handoff config\0".as_ptr()) as *const u8), (*(req)).vdev_id);
    }
    wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
    return status;
}

// source line 407
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_tgt_send_roam_offload_init(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut is_init: bool) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut roam_tx_ops: *mut wlan_cm_roam_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_roam_tx_ops);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut init_msg: wlan_roam_offload_init_params = { let mut __init: wlan_roam_offload_init_params = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    let mut disable_4way_hs_offload: u32 = 0 as u32;
    let mut bmiss_skip_full_scan: bool = false;
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((2 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    if ((wlan_vdev_mlme_get_opmode(vdev)) != ((0 as u32))) {
        wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
        return (((4 as i32)) as u32);
    }
    roam_tx_ops = wlan_cm_roam_get_tx_ops_from_vdev(vdev);
    if (((!(!(roam_tx_ops).is_null()))) || ((!(((*(roam_tx_ops)).send_roam_offload_init_req).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CM_RSO: vdev%d send_roam_offload_init_req is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_tgt_send_roam_offload_init\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
        return (((4 as i32)) as u32);
    }
    (init_msg).vdev_id = vdev_id;
    if is_init {
        (init_msg).roam_offload_flag = (((6 as i32)) as u32);
        wlan_mlme_get_4way_hs_offload(psoc, (((&raw mut (disable_4way_hs_offload))) as *mut u32));
        if (!((disable_4way_hs_offload) != 0)) {
            { let __lp = ((&raw mut (init_msg).roam_offload_flag)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((32 as i32)) as u32))); *__lp = __nv; __nv };
        }
        if (((((disable_4way_hs_offload) as u64)) & ((1 as u64)))) != 0 {
            { let __lp = ((&raw mut (init_msg).roam_offload_flag)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((40 as i32)) as u32))); *__lp = __nv; __nv };
        }
        wlan_mlme_get_bmiss_skip_full_scan_value(psoc, (((&raw mut (bmiss_skip_full_scan))) as *mut bool));
        if bmiss_skip_full_scan {
            { let __lp = ((&raw mut (init_msg).roam_offload_flag)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((16 as i32)) as u32))); *__lp = __nv; __nv };
        }
    }
    __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev_id:%d, is_init:%d, flag:%d\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((is_init) as i32), (init_msg).roam_offload_flag);
    status = (((*(roam_tx_ops)).send_roam_offload_init_req).unwrap_unchecked())(vdev, (((&raw mut (init_msg))) as *mut wlan_roam_offload_init_params));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CM_RSO: vdev%d fail to send rso init\0".as_ptr()) as *const u8), ((b"wlan_cm_tgt_send_roam_offload_init\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    }
    wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
    return status;
}

// source line 468
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_tgt_send_roam_start_req(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut req: *mut wlan_roam_start_config) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut roam_tx_ops: *mut wlan_cm_roam_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_roam_tx_ops);
    let mut vdev: *mut wlan_objmgr_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((2 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    roam_tx_ops = wlan_cm_roam_get_tx_ops_from_vdev(vdev);
    if (((!(!(roam_tx_ops).is_null()))) || ((!(((*(roam_tx_ops)).send_roam_start_req).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CM_RSO: vdev %d send_roam_start_req is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_tgt_send_roam_start_req\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
        return (((4 as i32)) as u32);
    }
    status = (((*(roam_tx_ops)).send_roam_start_req).unwrap_unchecked())(vdev, req);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CM_RSO: vdev %d fail to send roam start\0".as_ptr()) as *const u8), ((b"wlan_cm_tgt_send_roam_start_req\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    }
    wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
    return status;
}

// source line 498
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_tgt_send_roam_stop_req(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut req: *mut wlan_roam_stop_config) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut roam_tx_ops: *mut wlan_cm_roam_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_roam_tx_ops);
    let mut vdev: *mut wlan_objmgr_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((2 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    roam_tx_ops = wlan_cm_roam_get_tx_ops_from_vdev(vdev);
    if (((!(!(roam_tx_ops).is_null()))) || ((!(((*(roam_tx_ops)).send_roam_stop_offload).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CM_RSO: vdev %d send_roam_stop_offload is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_tgt_send_roam_stop_req\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
        return (((4 as i32)) as u32);
    }
    status = (((*(roam_tx_ops)).send_roam_stop_offload).unwrap_unchecked())(vdev, req);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CM_RSO: vdev %d fail to send roam stop\0".as_ptr()) as *const u8), ((b"wlan_cm_tgt_send_roam_stop_req\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    }
    wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
    return status;
}

// source line 528
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_tgt_send_roam_update_req(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut req: *mut wlan_roam_update_config) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut roam_tx_ops: *mut wlan_cm_roam_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_roam_tx_ops);
    let mut vdev: *mut wlan_objmgr_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((2 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    roam_tx_ops = wlan_cm_roam_get_tx_ops_from_vdev(vdev);
    if (((!(!(roam_tx_ops).is_null()))) || ((!(((*(roam_tx_ops)).send_roam_update_config).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CM_RSO: vdev %d send_roam_update_config is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_tgt_send_roam_update_req\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
        return (((4 as i32)) as u32);
    }
    status = (((*(roam_tx_ops)).send_roam_update_config).unwrap_unchecked())(vdev, req);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CM_RSO: vdev %d fail to send roam update\0".as_ptr()) as *const u8), ((b"wlan_cm_tgt_send_roam_update_req\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    }
    wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
    return status;
}

// source line 559
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_tgt_send_roam_freqs(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut req: *mut wlan_roam_scan_channel_list) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut roam_tx_ops: *mut wlan_cm_roam_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_roam_tx_ops);
    let mut vdev: *mut wlan_objmgr_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((2 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    roam_tx_ops = wlan_cm_roam_get_tx_ops_from_vdev(vdev);
    if (((!(!(roam_tx_ops).is_null()))) || ((!(((*(roam_tx_ops)).send_roam_frequencies).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CM_RSO: vdev %d send_roam_frequencies is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_tgt_send_roam_freqs\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
        return (((4 as i32)) as u32);
    }
    status = (((*(roam_tx_ops)).send_roam_frequencies).unwrap_unchecked())(vdev, req);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CM_RSO: vdev %d fail to send roam freqs\0".as_ptr()) as *const u8), ((b"wlan_cm_tgt_send_roam_freqs\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    }
    wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
    return status;
}

// source line 589
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_tgt_send_roam_abort_req(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut roam_tx_ops: *mut wlan_cm_roam_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_roam_tx_ops);
    let mut vdev: *mut wlan_objmgr_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((2 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    roam_tx_ops = wlan_cm_roam_get_tx_ops_from_vdev(vdev);
    if (((!(!(roam_tx_ops).is_null()))) || ((!(((*(roam_tx_ops)).send_roam_abort).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CM_RSO: vdev %d send_roam_abort is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_tgt_send_roam_abort_req\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
        return (((4 as i32)) as u32);
    }
    status = (((*(roam_tx_ops)).send_roam_abort).unwrap_unchecked())(vdev, vdev_id);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CM_RSO: vdev %d fail to send roam abort\0".as_ptr()) as *const u8), ((b"wlan_cm_tgt_send_roam_abort_req\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    }
    wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
    return status;
}

// source line 617
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_tgt_send_roam_per_config(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut req: *mut wlan_per_roam_config_req) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut roam_tx_ops: *mut wlan_cm_roam_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_roam_tx_ops);
    let mut vdev: *mut wlan_objmgr_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((2 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    roam_tx_ops = wlan_cm_roam_get_tx_ops_from_vdev(vdev);
    if (((!(!(roam_tx_ops).is_null()))) || ((!(((*(roam_tx_ops)).send_roam_per_config).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CM_RSO: vdev %d send_roam_per_config is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_tgt_send_roam_per_config\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
        return (((4 as i32)) as u32);
    }
    status = (((*(roam_tx_ops)).send_roam_per_config).unwrap_unchecked())(vdev, req);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CM_RSO: vdev %d fail to send per config\0".as_ptr()) as *const u8), ((b"wlan_cm_tgt_send_roam_per_config\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    }
    wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
    return status;
}

// source line 647
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_tgt_send_roam_triggers(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut req: *mut wlan_roam_triggers) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut roam_tx_ops: *mut wlan_cm_roam_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_roam_tx_ops);
    let mut vdev: *mut wlan_objmgr_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((2 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    roam_tx_ops = wlan_cm_roam_get_tx_ops_from_vdev(vdev);
    if (((!(!(roam_tx_ops).is_null()))) || ((!(((*(roam_tx_ops)).send_roam_triggers).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CM_RSO: vdev %d send_roam_triggers is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_tgt_send_roam_triggers\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
        return (((4 as i32)) as u32);
    }
    status = (((*(roam_tx_ops)).send_roam_triggers).unwrap_unchecked())(vdev, req);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CM_RSO: vdev %d fail to send roamtrigger\0".as_ptr()) as *const u8), ((b"wlan_cm_tgt_send_roam_triggers\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    }
    wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
    return status;
}

// source line 677
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_tgt_send_idle_params(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut params: *mut wlan_roam_idle_params) -> u32 {
    let mut roam_tx_ops: *mut wlan_cm_roam_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_roam_tx_ops);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut status: u32 = 0 as u32;
    '__lbl_release_ref: {
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((2 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            return (((4 as i32)) as u32);
        }
        roam_tx_ops = wlan_cm_roam_get_tx_ops_from_vdev(vdev);
        if (((!(!(roam_tx_ops).is_null()))) || ((!(((*(roam_tx_ops)).send_roam_idle_trigger).is_some())))) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CM_RSO: vdev %d send_roam_idle_trigger is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_tgt_send_idle_params\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            status = (((4 as i32)) as u32);
            break '__lbl_release_ref;
        }
        wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
        if (!(!(wmi_handle).is_null())) {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"Invalid WMI handle\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_release_ref;
        }
        status = (((*(roam_tx_ops)).send_roam_idle_trigger).unwrap_unchecked())(wmi_handle, (((4 as i32)) as u8), params);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CM_RSO: vdev %d failed to send idle params\0".as_ptr()) as *const u8), ((b"wlan_cm_tgt_send_idle_params\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        }
    } // label: release_ref
    wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
    return status;
    0 as u32
}

// source line 719
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_tgt_send_roam_mlo_config(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut req: *mut wlan_roam_mlo_config) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut roam_tx_ops: *mut wlan_cm_roam_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_roam_tx_ops);
    let mut vdev: *mut wlan_objmgr_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((2 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    roam_tx_ops = wlan_cm_roam_get_tx_ops_from_vdev(vdev);
    if (((!(!(roam_tx_ops).is_null()))) || ((!(((*(roam_tx_ops)).send_roam_mlo_config).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CM_RSO: vdev %d send_roam_mlo_config is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_tgt_send_roam_mlo_config\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
        return (((4 as i32)) as u32);
    }
    status = (((*(roam_tx_ops)).send_roam_mlo_config).unwrap_unchecked())(vdev, req);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CM_RSO: vdev %d fail to send roam mlo config\0".as_ptr()) as *const u8), ((b"wlan_cm_tgt_send_roam_mlo_config\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    }
    wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
    return status;
}

// source line 751
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_tgt_send_roam_disable_config(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut req: *mut roam_disable_cfg) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut roam_tx_ops: *mut wlan_cm_roam_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_roam_tx_ops);
    let mut vdev: *mut wlan_objmgr_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((2 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    roam_tx_ops = wlan_cm_roam_get_tx_ops_from_vdev(vdev);
    if (((!(!(roam_tx_ops).is_null()))) || ((!(((*(roam_tx_ops)).send_roam_disable_config).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CM_RSO: vdev %d send_roam_disable_config is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_tgt_send_roam_disable_config\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
        return (((4 as i32)) as u32);
    }
    status = (((*(roam_tx_ops)).send_roam_disable_config).unwrap_unchecked())(vdev, req);
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"CM_RSO: vdev %d fail to send roam disable config\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    }
    wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
    return status;
}

// source line 783
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_tgt_send_roam_invoke_req(mut psoc: *mut wlan_objmgr_psoc, mut roam_invoke_req: *mut roam_invoke_req) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut roam_tx_ops: *mut wlan_cm_roam_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_roam_tx_ops);
    let mut vdev: *mut wlan_objmgr_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (*(roam_invoke_req)).vdev_id, (((2 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    roam_tx_ops = wlan_cm_roam_get_tx_ops_from_vdev(vdev);
    if (((!(!(roam_tx_ops).is_null()))) || ((!(((*(roam_tx_ops)).send_roam_invoke_cmd).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CM_RSO: vdev %d send_roam_invoke_cmd is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_tgt_send_roam_invoke_req\0".as_ptr()) as *const u8), (((*(roam_invoke_req)).vdev_id) as i32));
        wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
        return (((4 as i32)) as u32);
    }
    status = (((*(roam_tx_ops)).send_roam_invoke_cmd).unwrap_unchecked())(vdev, roam_invoke_req);
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"CM_RSO: vdev %d fail to send roam invoke cmd\0".as_ptr()) as *const u8), (((*(roam_invoke_req)).vdev_id) as i32));
    }
    wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
    return status;
}

// source line 816
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_tgt_send_roam_sync_complete_cmd(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut roam_tx_ops: *mut wlan_cm_roam_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_roam_tx_ops);
    let mut vdev: *mut wlan_objmgr_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((2 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    roam_tx_ops = wlan_cm_roam_get_tx_ops_from_vdev(vdev);
    if (((!(!(roam_tx_ops).is_null()))) || ((!(((*(roam_tx_ops)).send_roam_sync_complete_cmd).is_some())))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: CM_RSO: vdev %d send_roam_sync_complete_cmd is NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_tgt_send_roam_sync_complete_cmd\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
        return (((4 as i32)) as u32);
    }
    status = (((*(roam_tx_ops)).send_roam_sync_complete_cmd).unwrap_unchecked())(vdev);
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"CM_RSO: vdev %d fail to send roam sync complete cmd\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    }
    wlan_objmgr_vdev_release_ref(vdev, (((2 as i32)) as u32));
    return status;
}

