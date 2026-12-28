// ===========================================================================
// LAYER 1: Module Core Logic — wlan_dfs_mlme_api
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/dfs/dispatcher/src/wlan_dfs_mlme_api.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 69
unsafe extern "C" fn dfs_send_radar_ind(mut pdev: *mut wlan_objmgr_pdev, mut object: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    let mut sme_msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    let mut vdev_id: u8 = wlan_vdev_get_id(((object) as *mut wlan_objmgr_vdev));
    (sme_msg).r#type = (((5203 as i32)) as u16);
    (sme_msg).bodyptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (sme_msg).bodyval = ((vdev_id) as u32);
    scheduler_post_message_debug((((39 as i32)) as u32), (((52 as i32)) as u32), (((52 as i32)) as u32), (((&raw mut (sme_msg))) as *mut scheduler_msg), (81 as i32), ((b"dfs_send_radar_ind\0".as_ptr()) as *const u8));
    {
        {
            qdf_trace_msg((((39 as i32)) as u32), (((8 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: eWNI_SME_DFS_RADAR_FOUND pdev%d posted\0".as_ptr()) as *const u8), ((b"dfs_send_radar_ind\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        }
    }
}

// source line 86
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_mlme_mark_dfs(mut pdev: *mut wlan_objmgr_pdev, mut ieee: u8, mut freq: u16, mut vhtop_ch_freq_seg2: u16, mut flags: u64, mut dfs_radar_bitmap: u16) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if (!(!(pdev).is_null())) {
        {
            {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: null pdev\0".as_ptr()) as *const u8), ((b"dfs_mlme_mark_dfs\0".as_ptr()) as *const u8));
            }
        }
        return;
    }
    vdev = wlan_pdev_peek_active_first_vdev(pdev, (((14 as i32)) as u32));
    if !(vdev).is_null() {
        dfs_send_radar_ind(pdev, ((vdev) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        wlan_objmgr_vdev_release_ref(vdev, (((14 as i32)) as u32));
    }
}

// source line 122
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_mlme_start_csa_for_freq(mut pdev: *mut wlan_objmgr_pdev, mut ieee_chan: u8, mut freq: u16, mut cfreq2: u16, mut flags: u64) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if (!(!(pdev).is_null())) {
        {
            {
                qdf_trace_msg((((39 as i32)) as u32), (((2 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: null pdev\0".as_ptr()) as *const u8), ((b"dfs_mlme_start_csa_for_freq\0".as_ptr()) as *const u8));
            }
        }
        return;
    }
    vdev = wlan_pdev_peek_active_first_vdev(pdev, (((14 as i32)) as u32));
    if !(vdev).is_null() {
        dfs_send_radar_ind(pdev, ((vdev) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        wlan_objmgr_vdev_release_ref(vdev, (((14 as i32)) as u32));
    }
}

// source line 150
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_mlme_proc_cac(mut pdev: *mut wlan_objmgr_pdev, mut vdev_id: u32) {
    let mut sme_msg: scheduler_msg = { let mut __init: scheduler_msg = core::mem::zeroed();
__init.r#type = (0 as u16);
__init };
    (sme_msg).r#type = (((5258 as i32)) as u16);
    (sme_msg).bodyptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (sme_msg).bodyval = vdev_id;
    scheduler_post_message_debug((((39 as i32)) as u32), (((52 as i32)) as u32), (((52 as i32)) as u32), (((&raw mut (sme_msg))) as *mut scheduler_msg), (159 as i32), ((b"dfs_mlme_proc_cac\0".as_ptr()) as *const u8));
    {
        {
            qdf_trace_msg((((39 as i32)) as u32), (((4 as i32)) as u32), ((b"WLAN_DEBUG_DFS_ALWAYS : %s: eWNI_SME_DFS_CAC_COMPLETE vdev%d posted\0".as_ptr()) as *const u8), ((b"dfs_mlme_proc_cac\0".as_ptr()) as *const u8), vdev_id);
        }
    }
}

// source line 165
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_mlme_deliver_event_up_after_cac(mut pdev: *mut wlan_objmgr_pdev) {
    if ((global_dfs_to_mlme).mlme_deliver_event_up_after_cac).is_some() {
        (((global_dfs_to_mlme).mlme_deliver_event_up_after_cac).unwrap_unchecked())(pdev);
    }
}

// source line 173
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_mlme_get_extchan_for_freq(mut pdev: *mut wlan_objmgr_pdev, mut dfs_chan_freq: *mut u16, mut dfs_chan_flags: *mut u64, mut dfs_chan_flagext: *mut u16, mut dfs_chan_ieee: *mut u8, mut dfs_chan_vhtop_ch_freq_seg1: *mut u8, mut dfs_chan_vhtop_ch_freq_seg2: *mut u8, mut dfs_chan_mhz_freq_seg1: *mut u16, mut dfs_chan_mhz_freq_seg2: *mut u16) -> u32 {
    if ((global_dfs_to_mlme).mlme_get_extchan_for_freq).is_some() {
        return (((global_dfs_to_mlme).mlme_get_extchan_for_freq).unwrap_unchecked())(pdev, dfs_chan_freq, dfs_chan_flags, dfs_chan_flagext, dfs_chan_ieee, dfs_chan_vhtop_ch_freq_seg1, dfs_chan_vhtop_ch_freq_seg2, dfs_chan_mhz_freq_seg1, dfs_chan_mhz_freq_seg2);
    }
    return (((16 as i32)) as u32);
}

// source line 198
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_mlme_set_no_chans_available(mut pdev: *mut wlan_objmgr_pdev, mut val: i32) {
    if ((global_dfs_to_mlme).mlme_set_no_chans_available).is_some() {
        (((global_dfs_to_mlme).mlme_set_no_chans_available).unwrap_unchecked())(pdev, val);
    }
}

// source line 207
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_mlme_ieee2mhz(mut pdev: *mut wlan_objmgr_pdev, mut ieee: i32, mut flag: u64) -> i32 {
    let mut freq: i32 = (0 as i32);
    if ((global_dfs_to_mlme).mlme_ieee2mhz).is_some() {
        (((global_dfs_to_mlme).mlme_ieee2mhz).unwrap_unchecked())(pdev, ieee, flag, (((&raw mut (freq))) as *mut i32));
    }
    return freq;
}

// source line 222
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_mlme_find_dot11_chan_for_freq(mut pdev: *mut wlan_objmgr_pdev, mut freq: u16, mut des_cfreq2: u16, mut mode: i32, mut dfs_chan_freq: *mut u16, mut dfs_chan_flag: *mut u64, mut dfs_flagext: *mut u16, mut dfs_chan_ieee: *mut u8, mut dfs_cfreq1: *mut u8, mut dfs_cfreq2: *mut u8, mut cfreq1_mhz: *mut u16, mut cfreq2_mhz: *mut u16) -> u32 {
    if ((global_dfs_to_mlme).mlme_find_dot11_chan_for_freq).is_some() {
        return (((global_dfs_to_mlme).mlme_find_dot11_chan_for_freq).unwrap_unchecked())(pdev, freq, des_cfreq2, mode, dfs_chan_freq, dfs_chan_flag, dfs_flagext, dfs_chan_ieee, dfs_cfreq1, dfs_cfreq2, cfreq1_mhz, cfreq2_mhz);
    }
    return (((16 as i32)) as u32);
}

// source line 253
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_mlme_dfs_ch_flags_ext(mut pdev: *mut wlan_objmgr_pdev) -> u32 {
    let mut flag_ext: u16 = (0 as u16);
    if ((global_dfs_to_mlme).mlme_dfs_ch_flags_ext).is_some() {
        (((global_dfs_to_mlme).mlme_dfs_ch_flags_ext).unwrap_unchecked())(pdev, (((&raw mut (flag_ext))) as *mut u16));
    }
    return ((flag_ext) as u32);
}

// source line 265
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_mlme_nol_alloc_nol(mut pdev: *mut wlan_objmgr_pdev) -> *mut dfsreq_nolinfo {
    let mut dfs_mm_nolinfo: *mut dfsreq_nolinfo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfsreq_nolinfo);
    if ((global_dfs_to_mlme).mlme_dfs_alloc_nol).is_some() {
        (((global_dfs_to_mlme).mlme_dfs_alloc_nol).unwrap_unchecked())(pdev, (((&raw mut (dfs_mm_nolinfo))) as *mut *mut dfsreq_nolinfo));
    }
    return dfs_mm_nolinfo;
}

// source line 275
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_mlme_channel_change_by_precac(mut pdev: *mut wlan_objmgr_pdev) {
    if ((global_dfs_to_mlme).mlme_channel_change_by_precac).is_some() {
        (((global_dfs_to_mlme).mlme_channel_change_by_precac).unwrap_unchecked())(pdev);
    }
}

// source line 282
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_mlme_nol_timeout_notification(mut pdev: *mut wlan_objmgr_pdev) {
    if ((global_dfs_to_mlme).mlme_nol_timeout_notification).is_some() {
        (((global_dfs_to_mlme).mlme_nol_timeout_notification).unwrap_unchecked())(pdev);
    }
}

// source line 289
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_mlme_set_tx_flag(mut pdev: *mut wlan_objmgr_pdev, mut is_tx_allowed: bool) {
    if ((global_dfs_to_mlme).mlme_set_tx_flag).is_some() {
        (((global_dfs_to_mlme).mlme_set_tx_flag).unwrap_unchecked())(pdev, is_tx_allowed);
    }
}

// source line 295
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_mlme_is_pdev_valid(mut pdev: *mut wlan_objmgr_pdev) -> bool {
    if ((global_dfs_to_mlme).mlme_is_pdev_valid_for_curhwmode).is_some() {
        return (((global_dfs_to_mlme).mlme_is_pdev_valid_for_curhwmode).unwrap_unchecked())(pdev);
    }
    return ((0 as i32)) != 0;
}

// source line 303
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_mlme_clist_update(mut pdev: *mut wlan_objmgr_pdev, mut nollist: *mut core::ffi::c_void, mut nentries: i32) {
    if ((global_dfs_to_mlme).mlme_clist_update).is_some() {
        (((global_dfs_to_mlme).mlme_clist_update).unwrap_unchecked())(pdev, nollist, nentries);
    }
}

// source line 314
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_mlme_get_cac_timeout_for_freq(mut pdev: *mut wlan_objmgr_pdev, mut dfs_chan_freq: u16, mut dfs_cfreq2: u16, mut dfs_ch_flags: u64) -> i32 {
    let mut cac_timeout: i32 = (0 as i32);
    if ((global_dfs_to_mlme).mlme_get_cac_timeout_for_freq).is_some() {
        (((global_dfs_to_mlme).mlme_get_cac_timeout_for_freq).unwrap_unchecked())(pdev, dfs_chan_freq, dfs_cfreq2, dfs_ch_flags, (((&raw mut (cac_timeout))) as *mut i32));
    }
    return cac_timeout;
}

// source line 380
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_mlme_is_inter_band_chan_switch_allowed(mut pdev: *mut wlan_objmgr_pdev) -> bool {
    if (!(((global_dfs_to_mlme).mlme_is_inter_band_chan_switch_allowed).is_some())) {
        return ((0 as i32)) != 0;
    }
    return (((global_dfs_to_mlme).mlme_is_inter_band_chan_switch_allowed).unwrap_unchecked())(pdev);
}

// source line 388
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dfs_mlme_is_opmode_sta(mut pdev: *mut wlan_objmgr_pdev) -> bool {
    if (!(((global_dfs_to_mlme).mlme_is_opmode_sta).is_some())) {
        return ((0 as i32)) != 0;
    }
    return (((global_dfs_to_mlme).mlme_is_opmode_sta).unwrap_unchecked())(pdev);
}

