// ===========================================================================
// LAYER 1: Module Core Logic — sap_fsm
// Source: qcom/opensource/wlan/qcacld-3.0/core/sap/src/sap_fsm.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut prev_cac_history: prev_cac_result = unsafe { core::mem::zeroed() };
}
use __globals::prev_cac_history;

// source line 148
unsafe extern "C" fn sap_hdd_event_to_string(mut event: u32) -> *mut u8 {
    match ((event) as i128) {
        0 => '__kf_sw_1: {
            return ((b"eSAP_START_BSS_EVENT\0".as_ptr()) as *mut u8);
        },
        1 => '__kf_sw_1: {
            return ((b"eSAP_STOP_BSS_EVENT\0".as_ptr()) as *mut u8);
        },
        2 => '__kf_sw_1: {
            return ((b"eSAP_STA_ASSOC_IND\0".as_ptr()) as *mut u8);
        },
        3 => '__kf_sw_1: {
            return ((b"eSAP_STA_ASSOC_EVENT\0".as_ptr()) as *mut u8);
        },
        4 => '__kf_sw_1: {
            return ((b"eSAP_STA_REASSOC_EVENT\0".as_ptr()) as *mut u8);
        },
        5 => '__kf_sw_1: {
            return ((b"eSAP_STA_DISASSOC_EVENT\0".as_ptr()) as *mut u8);
        },
        6 => '__kf_sw_1: {
            return ((b"eSAP_STA_SET_KEY_EVENT\0".as_ptr()) as *mut u8);
        },
        7 => '__kf_sw_1: {
            return ((b"eSAP_STA_MIC_FAILURE_EVENT\0".as_ptr()) as *mut u8);
        },
        8 => '__kf_sw_1: {
            return ((b"eSAP_WPS_PBC_PROBE_REQ_EVENT\0".as_ptr()) as *mut u8);
        },
        9 => '__kf_sw_1: {
            return ((b"eSAP_DISCONNECT_ALL_P2P_CLIENT\0".as_ptr()) as *mut u8);
        },
        10 => '__kf_sw_1: {
            return ((b"eSAP_MAC_TRIG_STOP_BSS_EVENT\0".as_ptr()) as *mut u8);
        },
        11 => '__kf_sw_1: {
            return ((b"eSAP_UNKNOWN_STA_JOIN\0".as_ptr()) as *mut u8);
        },
        12 => '__kf_sw_1: {
            return ((b"eSAP_MAX_ASSOC_EXCEEDED\0".as_ptr()) as *mut u8);
        },
        13 => '__kf_sw_1: {
            return ((b"eSAP_CHANNEL_CHANGE_EVENT\0".as_ptr()) as *mut u8);
        },
        14 => '__kf_sw_1: {
            return ((b"eSAP_DFS_CAC_START\0".as_ptr()) as *mut u8);
        },
        15 => '__kf_sw_1: {
            return ((b"eSAP_DFS_CAC_INTERRUPTED\0".as_ptr()) as *mut u8);
        },
        16 => '__kf_sw_1: {
            return ((b"eSAP_DFS_CAC_END\0".as_ptr()) as *mut u8);
        },
        17 => '__kf_sw_1: {
            return ((b"eSAP_DFS_RADAR_DETECT\0".as_ptr()) as *mut u8);
        },
        18 => '__kf_sw_1: {
            return ((b"eSAP_DFS_NO_AVAILABLE_CHANNEL\0".as_ptr()) as *mut u8);
        },
        21 => '__kf_sw_1: {
            return ((b"eSAP_ACS_CHANNEL_SELECTED\0".as_ptr()) as *mut u8);
        },
        22 => '__kf_sw_1: {
            return ((b"eSAP_ECSA_CHANGE_CHAN_IND\0".as_ptr()) as *mut u8);
        },
        24 => '__kf_sw_1: {
            return ((b"eSAP_CHANNEL_CHANGE_RESP\0".as_ptr()) as *mut u8);
        },
        23 => '__kf_sw_1: {
            return ((b"eSAP_DFS_NEXT_CHANNEL_REQ\0".as_ptr()) as *mut u8);
        },
        19 => '__kf_sw_1: {
            return ((b"eSAP_STOP_BSS_DUE_TO_NO_CHNL\0".as_ptr()) as *mut u8);
        },
        25 => '__kf_sw_1: {
            return ((b"eSAP_CHANNEL_SWITCH_STARTED_NOTIFY\0".as_ptr()) as *mut u8);
        },
        _ => '__kf_sw_1: {
            return ((b"eSAP_HDD_EVENT_UNKNOWN\0".as_ptr()) as *mut u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)
}

// source line 186
#[inline(always)]
unsafe extern "C" fn sap_is_same_punc(mut new_params: *mut ch_params, mut old_params: *mut ch_params) -> bool {
    __qdf_trace_noop((((57 as i32)) as u32), ((b"punct, new 0x%x, old 0x%x\0".as_ptr()) as *const u8), (((*(new_params)).reg_punc_bitmap) as i32), (((*(old_params)).reg_punc_bitmap) as i32));
    return (((((*(new_params)).reg_punc_bitmap) as i32)) == ((((*(old_params)).reg_punc_bitmap) as i32)));
}

// source line 206
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sap_is_chan_change_needed_for_radar(mut sap_ctx: *mut sap_context, mut freq: *mut u32) -> bool {
    let mut ch_wd: u8 = 0 as u8;
    let mut pri_freq_puncture: u16 = (0 as u16);
    let mut ch_params: *mut ch_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ch_params);
    let mut status: u32 = 0 as u32;
    let mut mac_ctx: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    if (!(sap_phymode_is_eht((*(sap_ctx)).phyMode))) {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"phy mode: 0x%x\0".as_ptr()) as *const u8), (*(sap_ctx)).phyMode);
        return ((1 as i32)) != 0;
    }
    mac_ctx = sap_get_mac_context();
    if (!(!(mac_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC context\0".as_ptr()) as *const u8), ((b"sap_is_chan_change_needed_for_radar\0".as_ptr()) as *const u8));
        return ((1 as i32)) != 0;
    }
    if (!(wlan_mlme_get_sap_dfs_puncture((*(mac_ctx)).psoc))) {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"dfs punct disabled\0".as_ptr()) as *const u8));
        return ((1 as i32)) != 0;
    }
    ch_params = (((&raw mut (((*(mac_ctx)).sap).SapDfsInfo).new_ch_params)) as *mut ch_params);
    if (((((*(mac_ctx)).sap).SapDfsInfo).orig_chanWidth) == ((0 as u32))) {
        ch_wd = (((*(sap_ctx)).ch_width_orig) as u8);
        (((*(mac_ctx)).sap).SapDfsInfo).orig_chanWidth = ((ch_wd) as u32);
    } else {
        ch_wd = (((((*(mac_ctx)).sap).SapDfsInfo).orig_chanWidth) as u8);
    }
    (*(ch_params)).ch_width = ((ch_wd) as u32);
    if sap_phymode_is_eht((*(sap_ctx)).phyMode) {
        wlan_reg_set_create_punc_bitmap(ch_params, ((1 as i32)) != 0);
    }
    wlan_reg_set_channel_params_for_pwrmode((*(mac_ctx)).pdev, (*(sap_ctx)).chan_freq, (0 as u32), ch_params, (0 as i32));
    if (((*(ch_params)).ch_width) == (((*(sap_ctx)).ch_params).ch_width)) {
        if sap_is_same_punc(ch_params, (((&raw mut (*(sap_ctx)).ch_params)) as *mut ch_params)) {
            __qdf_trace_noop((((57 as i32)) as u32), ((b"No CSA needed, same freq %d, bw %d and puncture\0".as_ptr()) as *const u8), (*(sap_ctx)).chan_freq, (*(ch_params)).ch_width);
            (((*(mac_ctx)).sap).SapDfsInfo).new_chanWidth = (*(ch_params)).ch_width;
            (*(freq)) = (0 as u32);
            return ((0 as i32)) != 0;
        }
        status = wlan_reg_extract_puncture_by_bw((*(ch_params)).ch_width, (*(ch_params)).reg_punc_bitmap, (*(sap_ctx)).chan_freq, (*(ch_params)).mhz_freq_seg1, (0 as u32), (((&raw mut (pri_freq_puncture))) as *mut u16));
        if (((((0 as u32)) == (status))) && ((!((pri_freq_puncture) != 0)))) {
            __qdf_trace_noop((((57 as i32)) as u32), ((b"Eht valid puncture : 0x%x, keep freq %d bw %d ccfs0 %d ccfs1 %d\0".as_ptr()) as *const u8), (((*(ch_params)).reg_punc_bitmap) as i32), (*(sap_ctx)).chan_freq, (*(ch_params)).ch_width, (*(ch_params)).mhz_freq_seg0, (*(ch_params)).mhz_freq_seg1);
            (((*(mac_ctx)).sap).SapDfsInfo).new_chanWidth = (*(ch_params)).ch_width;
            (*(freq)) = (*(sap_ctx)).chan_freq;
            return ((0 as i32)) != 0;
        }
    }
    return ((1 as i32)) != 0;
}

// source line 293
unsafe extern "C" fn sap_random_channel_sel(mut sap_ctx: *mut sap_context) -> u32 {
    let mut chan_freq: u16 = 0 as u16;
    let mut ch_wd: u8 = 0 as u8;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut ch_params: *mut ch_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ch_params);
    let mut hw_mode: u32 = 0 as u32;
    let mut flag: u32 = 0 as u32;
    let mut mac_ctx: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut acs_info: dfs_acs_info = core::mem::zeroed::<dfs_acs_info>();
    '__lbl_update_params: {
        pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
        flag = (0 as u32);
        acs_info = { let mut __init: dfs_acs_info = core::mem::zeroed();
__init.acs_mode = (0 as u8);
__init };
        mac_ctx = sap_get_mac_context();
        if (!(!(mac_ctx).is_null())) {
            qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC context\0".as_ptr()) as *const u8), ((b"sap_random_channel_sel\0".as_ptr()) as *const u8));
            return (0 as u32);
        }
        pdev = (*(mac_ctx)).pdev;
        if (!(!(pdev).is_null())) {
            qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null pdev\0".as_ptr()) as *const u8), ((b"sap_random_channel_sel\0".as_ptr()) as *const u8));
            return (0 as u32);
        }
        ch_params = (((&raw mut (((*(mac_ctx)).sap).SapDfsInfo).new_ch_params)) as *mut ch_params);
        if (((((*(mac_ctx)).sap).SapDfsInfo).orig_chanWidth) == ((0 as u32))) {
            ch_wd = (((*(sap_ctx)).ch_width_orig) as u8);
            (((*(mac_ctx)).sap).SapDfsInfo).orig_chanWidth = ((ch_wd) as u32);
        } else {
            ch_wd = (((((*(mac_ctx)).sap).SapDfsInfo).orig_chanWidth) as u8);
        }
        (*(ch_params)).ch_width = ((ch_wd) as u32);
        if !((*(sap_ctx)).acs_cfg).is_null() {
            (acs_info).acs_mode = (*((*(sap_ctx)).acs_cfg)).acs_mode;
            (acs_info).chan_freq_list = (*((*(sap_ctx)).acs_cfg)).master_freq_list;
            (acs_info).num_of_channel = (*((*(sap_ctx)).acs_cfg)).master_ch_list_count;
        } else {
            (acs_info).acs_mode = (0 as u8);
        }
        if ((*((*(mac_ctx)).mlme_cfg)).dfs_cfg).dfs_prefer_non_dfs {
            { let __old = flag; let __nv = (__old | ((((16 as i32)) as u32))); flag = __nv; __nv };
        }
        if ((*((*(mac_ctx)).mlme_cfg)).dfs_cfg).dfs_disable_japan_w53 {
            { let __old = flag; let __nv = (__old | ((((256 as i32)) as u32))); flag = __nv; __nv };
        }
        if (((((((*(mac_ctx)).sap).SapDfsInfo).sap_operating_chan_preferred_location) as i32)) == ((1 as i32))) {
            { let __old = flag; let __nv = (__old | ((((8 as i32)) as u32))); flag = __nv; __nv };
        } else {
            if (((((((*(mac_ctx)).sap).SapDfsInfo).sap_operating_chan_preferred_location) as i32)) == ((2 as i32))) {
                { let __old = flag; let __nv = (__old | ((((4 as i32)) as u32))); flag = __nv; __nv };
            }
        }
        { let __old = flag; let __nv = (__old | ((((1024 as i32)) as u32))); flag = __nv; __nv };
        if ((((((*(sap_ctx)).candidate_freq) != 0) && ((((*(sap_ctx)).chan_freq) != ((*(sap_ctx)).candidate_freq))))) && ((!(utils_dfs_is_freq_in_nol(pdev, (*(sap_ctx)).candidate_freq))))) {
            chan_freq = (((*(sap_ctx)).candidate_freq) as u16);
            if sap_phymode_is_eht((*(sap_ctx)).phyMode) {
                wlan_reg_set_create_punc_bitmap(ch_params, ((1 as i32)) != 0);
            }
            wlan_reg_set_channel_params_for_pwrmode(pdev, ((chan_freq) as u32), (0 as u32), ch_params, (0 as i32));
            __qdf_trace_noop((((57 as i32)) as u32), ((b"random chan select candidate freq=%d\0".as_ptr()) as *const u8), ((chan_freq) as i32));
            (*(sap_ctx)).candidate_freq = (0 as u32);
        } else {
            if (((0 as u32)) != (utils_dfs_get_vdev_random_channel_for_freq(pdev, (*(sap_ctx)).vdev, ((flag) as u16), ch_params, (((&raw mut (hw_mode))) as *mut u32), (((&raw mut (chan_freq))) as *mut u16), (((&raw mut (acs_info))) as *mut dfs_acs_info)))) {
                chan_freq = ((wlansap_get_2g_first_safe_chan_freq(sap_ctx)) as u16);
                if ((((chan_freq) as i32)) != ((0 as i32))) {
                    wlan_reg_set_channel_params_for_pwrmode(pdev, ((chan_freq) as u32), (0 as u32), ch_params, (0 as i32));
                    break '__lbl_update_params;
                }
                qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No available channel found!!!\0".as_ptr()) as *const u8), ((b"sap_random_channel_sel\0".as_ptr()) as *const u8));
                sap_signal_hdd_event(sap_ctx, (core::ptr::null_mut::<core::ffi::c_void>() as *mut csr_roam_info), (((18 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                return (0 as u32);
            }
        }
    } // label: update_params
    (((*(mac_ctx)).sap).SapDfsInfo).new_chanWidth = (*(ch_params)).ch_width;
    ((*(sap_ctx)).ch_params).ch_width = (*(ch_params)).ch_width;
    ((*(sap_ctx)).ch_params).sec_ch_offset = (*(ch_params)).sec_ch_offset;
    ((*(sap_ctx)).ch_params).center_freq_seg0 = (*(ch_params)).center_freq_seg0;
    ((*(sap_ctx)).ch_params).center_freq_seg1 = (*(ch_params)).center_freq_seg1;
    return ((chan_freq) as u32);
    0 as u32
}

// source line 417
unsafe extern "C" fn sap_is_channel_bonding_etsi_weather_channel(mut sap_ctx: *mut sap_context, mut chan_freq: u32, mut ch_params: *mut ch_params) -> bool {
    let mut pdev: *mut wlan_objmgr_pdev = wlan_vdev_get_pdev((*(sap_ctx)).vdev);
    if ((((((wlan_reg_freq_to_chan(pdev, chan_freq)) as i32)) == ((116 as i32)))) && ((((*(ch_params)).ch_width) != ((0 as u32))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 441
unsafe extern "C" fn sap_get_bonding_channels(mut sap_ctx: *mut sap_context, mut chan_freq: u32, mut freq_list: *mut u32, mut size: u8, mut chanBondState: u32) -> u8 {
    let mut num_freq: u8 = 0 as u8;
    if (!(!(freq_list).is_null())) {
        return (0 as u8);
    }
    if ((((size) as i32)) < ((8 as i32))) {
        return (0 as u8);
    }
    match ((chanBondState) as i128) {
        0 => '__kf_sw_1: {
            num_freq = (((1 as i32)) as u8);
            (*(freq_list).wrapping_offset(((0 as i32)) as isize)) = chan_freq;
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            num_freq = (((2 as i32)) as u8);
            (*(freq_list).wrapping_offset(((0 as i32)) as isize)) = ((chan_freq).wrapping_sub((((20 as i32)) as u32)));
            (*(freq_list).wrapping_offset(((1 as i32)) as isize)) = chan_freq;
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            num_freq = (((2 as i32)) as u8);
            (*(freq_list).wrapping_offset(((0 as i32)) as isize)) = chan_freq;
            (*(freq_list).wrapping_offset(((1 as i32)) as isize)) = ((chan_freq).wrapping_add((((20 as i32)) as u32)));
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            num_freq = (((4 as i32)) as u8);
            (*(freq_list).wrapping_offset(((0 as i32)) as isize)) = chan_freq;
            (*(freq_list).wrapping_offset(((1 as i32)) as isize)) = ((chan_freq).wrapping_add((((20 as i32)) as u32)));
            (*(freq_list).wrapping_offset(((2 as i32)) as isize)) = ((chan_freq).wrapping_add((((40 as i32)) as u32)));
            (*(freq_list).wrapping_offset(((3 as i32)) as isize)) = ((chan_freq).wrapping_add((((60 as i32)) as u32)));
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            num_freq = (((4 as i32)) as u8);
            (*(freq_list).wrapping_offset(((0 as i32)) as isize)) = ((chan_freq).wrapping_sub((((20 as i32)) as u32)));
            (*(freq_list).wrapping_offset(((1 as i32)) as isize)) = chan_freq;
            (*(freq_list).wrapping_offset(((2 as i32)) as isize)) = ((chan_freq).wrapping_add((((20 as i32)) as u32)));
            (*(freq_list).wrapping_offset(((3 as i32)) as isize)) = ((chan_freq).wrapping_add((((40 as i32)) as u32)));
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            num_freq = (((4 as i32)) as u8);
            (*(freq_list).wrapping_offset(((0 as i32)) as isize)) = ((chan_freq).wrapping_sub((((40 as i32)) as u32)));
            (*(freq_list).wrapping_offset(((1 as i32)) as isize)) = ((chan_freq).wrapping_sub((((20 as i32)) as u32)));
            (*(freq_list).wrapping_offset(((2 as i32)) as isize)) = chan_freq;
            (*(freq_list).wrapping_offset(((3 as i32)) as isize)) = ((chan_freq).wrapping_add((((20 as i32)) as u32)));
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            num_freq = (((4 as i32)) as u8);
            (*(freq_list).wrapping_offset(((0 as i32)) as isize)) = ((chan_freq).wrapping_sub((((60 as i32)) as u32)));
            (*(freq_list).wrapping_offset(((1 as i32)) as isize)) = ((chan_freq).wrapping_sub((((40 as i32)) as u32)));
            (*(freq_list).wrapping_offset(((2 as i32)) as isize)) = ((chan_freq).wrapping_sub((((20 as i32)) as u32)));
            (*(freq_list).wrapping_offset(((3 as i32)) as isize)) = chan_freq;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            num_freq = (((1 as i32)) as u8);
            (*(freq_list).wrapping_offset(((0 as i32)) as isize)) = chan_freq;
            break '__kf_sw_1;
        },
    }
    return num_freq;
}

// source line 513
unsafe extern "C" fn sap_ch_params_to_bonding_channels(mut ch_params: *mut ch_params, mut freq_list: *mut u32) -> u8 {
    let mut center_freq: u32 = (*(ch_params)).mhz_freq_seg0;
    let mut num_freq: u8 = (0 as u8);
    match (((*(ch_params)).ch_width) as i128) {
        3 => '__kf_sw_1: {
            num_freq = (((8 as i32)) as u8);
            center_freq = (*(ch_params)).mhz_freq_seg1;
            (*(freq_list).wrapping_offset(((0 as i32)) as isize)) = ((center_freq).wrapping_sub((((70 as i32)) as u32)));
            (*(freq_list).wrapping_offset(((1 as i32)) as isize)) = ((center_freq).wrapping_sub((((50 as i32)) as u32)));
            (*(freq_list).wrapping_offset(((2 as i32)) as isize)) = ((center_freq).wrapping_sub((((30 as i32)) as u32)));
            (*(freq_list).wrapping_offset(((3 as i32)) as isize)) = ((center_freq).wrapping_sub((((10 as i32)) as u32)));
            (*(freq_list).wrapping_offset(((4 as i32)) as isize)) = ((center_freq).wrapping_add((((10 as i32)) as u32)));
            (*(freq_list).wrapping_offset(((5 as i32)) as isize)) = ((center_freq).wrapping_add((((30 as i32)) as u32)));
            (*(freq_list).wrapping_offset(((6 as i32)) as isize)) = ((center_freq).wrapping_add((((50 as i32)) as u32)));
            (*(freq_list).wrapping_offset(((7 as i32)) as isize)) = ((center_freq).wrapping_add((((70 as i32)) as u32)));
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            num_freq = (((8 as i32)) as u8);
            (*(freq_list).wrapping_offset(((0 as i32)) as isize)) = ((center_freq).wrapping_sub((((30 as i32)) as u32)));
            (*(freq_list).wrapping_offset(((1 as i32)) as isize)) = ((center_freq).wrapping_sub((((10 as i32)) as u32)));
            (*(freq_list).wrapping_offset(((2 as i32)) as isize)) = ((center_freq).wrapping_add((((10 as i32)) as u32)));
            (*(freq_list).wrapping_offset(((3 as i32)) as isize)) = ((center_freq).wrapping_add((((30 as i32)) as u32)));
            center_freq = (*(ch_params)).mhz_freq_seg1;
            (*(freq_list).wrapping_offset(((4 as i32)) as isize)) = ((center_freq).wrapping_sub((((30 as i32)) as u32)));
            (*(freq_list).wrapping_offset(((5 as i32)) as isize)) = ((center_freq).wrapping_sub((((10 as i32)) as u32)));
            (*(freq_list).wrapping_offset(((6 as i32)) as isize)) = ((center_freq).wrapping_add((((10 as i32)) as u32)));
            (*(freq_list).wrapping_offset(((7 as i32)) as isize)) = ((center_freq).wrapping_add((((30 as i32)) as u32)));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            num_freq = (((4 as i32)) as u8);
            (*(freq_list).wrapping_offset(((0 as i32)) as isize)) = ((center_freq).wrapping_sub((((30 as i32)) as u32)));
            (*(freq_list).wrapping_offset(((1 as i32)) as isize)) = ((center_freq).wrapping_sub((((10 as i32)) as u32)));
            (*(freq_list).wrapping_offset(((2 as i32)) as isize)) = ((center_freq).wrapping_add((((10 as i32)) as u32)));
            (*(freq_list).wrapping_offset(((3 as i32)) as isize)) = ((center_freq).wrapping_add((((30 as i32)) as u32)));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            num_freq = (((2 as i32)) as u8);
            (*(freq_list).wrapping_offset(((0 as i32)) as isize)) = ((center_freq).wrapping_sub((((10 as i32)) as u32)));
            (*(freq_list).wrapping_offset(((1 as i32)) as isize)) = ((center_freq).wrapping_add((((10 as i32)) as u32)));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            num_freq = (((1 as i32)) as u8);
            (*(freq_list).wrapping_offset(((0 as i32)) as isize)) = center_freq;
            break '__kf_sw_1;
        },
    }
    return num_freq;
}

// source line 575
unsafe extern "C" fn sap_operating_on_dfs(mut mac_ctx: *mut mac_context, mut sap_ctx: *mut sap_context) -> bool {
    let mut chan: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    if (!(!((*(sap_ctx)).vdev).is_null())) {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"vdev invalid\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    chan = wlan_vdev_get_active_channel((*(sap_ctx)).vdev);
    if (!(!(chan).is_null())) {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"Couldn't get vdev active channel\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if ((((((*(chan)).ch_flagext) as i32)) & ((6 as i32)))) != 0 {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 598
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sap_plus_sap_cac_skip(mut mac: *mut mac_context, mut sap_ctx: *mut sap_context, mut chan_freq: u32) -> bool {
    let mut intf: u8 = 0 as u8;
    {
        intf = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = intf; let __nv = (__old).wrapping_add(1); intf = __nv; __old }; }
            if !(((((intf) as i32)) < ((6 as i32)))) { break '__kf_loop_1; }
            let mut sap_context: *mut sap_context = ((((*((((&raw mut ((*(mac)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((intf) as isize))).sap_context) as *mut sap_context);
            if (!(!(sap_context).is_null())) {
                continue '__kf_loop_1;
            }
            if ((((((*((((&raw mut ((*(mac)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((intf) as isize))).sapPersona) != ((((1 as i32)) as u32)))) && (((((*((((&raw mut ((*(mac)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((intf) as isize))).sapPersona) != ((((3 as i32)) as u32))))) {
                continue '__kf_loop_1;
            }
            if ((((((((*(sap_context)).isCacEndNotified) as i32)) != 0) && ((((*(sap_context)).chan_freq) == (chan_freq))))) && ((((sap_operating_on_dfs(mac, sap_context)) as i32)) != 0)) {
                __qdf_trace_noop((((57 as i32)) as u32), ((b"SAP vid %d CAC can skip due to CAC completed on SAP vid %d\0".as_ptr()) as *const u8), ((sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context))) as i32), ((sap_context::__fld_get_sessionId(((sap_context) as *const sap_context))) as i32));
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 635
unsafe extern "C" fn is_wlansap_cac_required_for_chan(mut mac_ctx: *mut mac_context, mut sap_ctx: *mut sap_context, mut chan_freq: u32, mut ch_params: *mut ch_params) -> bool {
    let mut is_ch_dfs: bool = ((0 as i32)) != 0;
    let mut cac_required: bool = false;
    let mut vdev_id_list: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut freq_list: [u32; 4] = core::mem::zeroed::<[u32; 4]>();
    let mut sta_cnt: u8 = 0 as u8;
    let mut i: u8 = 0 as u8;
    let mut cac_state: u32 = (0 as u32);
    if (((*(ch_params)).ch_width) == ((((3 as i32)) as u32))) {
        wlan_reg_set_create_punc_bitmap(ch_params, ((1 as i32)) != 0);
        if ((wlan_reg_get_5g_bonded_channel_state_for_pwrmode((*(mac_ctx)).pdev, chan_freq, ch_params, (0 as i32))) == ((((2 as i32)) as u32))) {
            is_ch_dfs = ((1 as i32)) != 0;
        }
    } else {
        if (((*(ch_params)).ch_width) == ((((4 as i32)) as u32))) {
            if ((((wlan_reg_get_channel_state_for_pwrmode((*(mac_ctx)).pdev, chan_freq, (0 as i32))) == ((((2 as i32)) as u32)))) || (((wlan_reg_get_channel_state_for_pwrmode((*(mac_ctx)).pdev, (*(ch_params)).mhz_freq_seg1, (0 as i32))) == ((((2 as i32)) as u32))))) {
                is_ch_dfs = ((1 as i32)) != 0;
            }
        } else {
            if wlan_reg_is_dfs_for_freq((*(mac_ctx)).pdev, chan_freq) {
                is_ch_dfs = ((1 as i32)) != 0;
            }
        }
    }
    if wlan_reg_is_6ghz_chan_freq(((chan_freq) as u16)) {
        is_ch_dfs = ((0 as i32)) != 0;
    }
    if (((((is_ch_dfs) as i32)) != 0) && ((((sap_plus_sap_cac_skip(mac_ctx, sap_ctx, chan_freq)) as i32)) != 0)) {
        cac_state = (((1 as i32)) as u32);
    }
    __qdf_trace_noop((((57 as i32)) as u32), ((b"vdev id %d chan %d is_ch_dfs %d pre_cac_complete %d ignore_cac %d cac_state %d\0".as_ptr()) as *const u8), ((sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context))) as i32), chan_freq, ((is_ch_dfs) as i32), ((wlan_pre_cac_complete_get((*(sap_ctx)).vdev)) as i32), (((((*(mac_ctx)).sap).SapDfsInfo).ignore_cac) as i32), cac_state);
    if (((((((!(is_ch_dfs))) || ((((wlan_pre_cac_complete_get((*(sap_ctx)).vdev)) as i32)) != 0))) || (((((((*(mac_ctx)).sap).SapDfsInfo).ignore_cac) as i32)) != 0))) || (((cac_state) == ((((1 as i32)) as u32))))) {
        cac_required = ((0 as i32)) != 0;
    } else {
        cac_required = ((1 as i32)) != 0;
    }
    if cac_required {
        sta_cnt = ((policy_mgr_get_mode_specific_conn_info((*(mac_ctx)).psoc, (((&raw mut (freq_list))) as *mut u32), (((&raw mut (vdev_id_list))) as *mut u8), (0 as u32))) as u8);
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < (((sta_cnt) as i32)))) { break '__kf_loop_1; }
                if ((chan_freq) == ((*((((&raw mut (freq_list))) as *mut u32)).wrapping_offset((i) as isize)))) {
                    __qdf_trace_noop((((57 as i32)) as u32), ((b"STA vdev id %d exists, ignore CAC\0".as_ptr()) as *const u8), (((*((((&raw mut (vdev_id_list))) as *mut u8)).wrapping_offset((i) as isize))) as i32));
                    cac_required = ((0 as i32)) != 0;
                }
            }
        }
    }
    return cac_required;
}

// source line 763
unsafe extern "C" fn sap_dnw_request_handler(mut ctx: *mut core::ffi::c_void, mut ori_ch_width: u32, mut dg_ch_width: u32, mut dnw_request: u32) -> u32 {
    return (0 as u32);
}

// source line 771
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sap_get_cac_dur_dfs_region(mut sap_ctx: *mut sap_context, mut cac_duration_ms: *mut u32, mut dfs_region: *mut u32, mut chan_freq: u32, mut ch_params: *mut ch_params) {
    let mut i: i32 = 0 as i32;
    let mut freq_list: [u32; 8] = core::mem::zeroed::<[u32; 8]>();
    let mut num_freq: u8 = 0 as u8;
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut cac_required: bool = false;
    let mut qdf_status: u32 = 0 as u32;
    '__lbl_dnw_check: {
        (*(cac_duration_ms)) = (0 as u32);
        if (!(!(sap_ctx).is_null())) {
            qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null sap_ctx\0".as_ptr()) as *const u8), ((b"sap_get_cac_dur_dfs_region\0".as_ptr()) as *const u8));
            return;
        }
        mac = sap_get_mac_context();
        if (!(!(mac).is_null())) {
            qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC context\0".as_ptr()) as *const u8), ((b"sap_get_cac_dur_dfs_region\0".as_ptr()) as *const u8));
            return;
        }
        wlan_reg_get_dfs_region((*(mac)).pdev, dfs_region);
        cac_required = is_wlansap_cac_required_for_chan(mac, sap_ctx, chan_freq, ch_params);
        if (!(cac_required)) {
            __qdf_trace_noop((((57 as i32)) as u32), ((b"cac is not required\0".as_ptr()) as *const u8));
            return;
        }
        (*(cac_duration_ms)) = (((60000 as i32)) as u32);
        if (((*(dfs_region))) != ((((2 as i32)) as u32))) {
            __qdf_trace_noop((((57 as i32)) as u32), ((b"sapdfs: default cac duration\0".as_ptr()) as *const u8));
            break '__lbl_dnw_check;
        }
        if sap_is_channel_bonding_etsi_weather_channel(sap_ctx, chan_freq, ch_params) {
            (*(cac_duration_ms)) = (((600000 as i32)) as u32);
            __qdf_trace_noop((((57 as i32)) as u32), ((b"sapdfs: bonding_etsi_weather_channel\0".as_ptr()) as *const u8));
            break '__lbl_dnw_check;
        }
        qdf_mem_zero((((((&raw mut (freq_list))) as *mut u32)) as *mut core::ffi::c_void), (((32u64)) as u32));
        num_freq = sap_ch_params_to_bonding_channels(ch_params, (((&raw mut (freq_list))) as *mut u32));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (((num_freq) as i32)))) { break '__kf_loop_1; }
                if (((((*((((&raw mut (freq_list))) as *mut u32)).wrapping_offset((i) as isize))) >= ((((5600 as i32)) as u32)))) && ((((*((((&raw mut (freq_list))) as *mut u32)).wrapping_offset((i) as isize))) <= ((((5650 as i32)) as u32))))) {
                    (*(cac_duration_ms)) = (((600000 as i32)) as u32);
                    __qdf_trace_noop((((57 as i32)) as u32), ((b"sapdfs: ch freq=%d is etsi weather channel\0".as_ptr()) as *const u8), (*((((&raw mut (freq_list))) as *mut u32)).wrapping_offset((i) as isize)));
                    break '__lbl_dnw_check;
                }
            }
        }
    } // label: dnw_check
    qdf_status = wlan_dnw_set_info((*(mac)).pdev, (*(sap_ctx)).vdev_id, chan_freq, (((*(ch_params)).ch_width) as u8), (*(cac_duration_ms)), ((((*(mac)).sap).SapDfsInfo).ignore_cac) != 0, Some(sap_dnw_request_handler), ((sap_ctx) as *mut core::ffi::c_void));
    if (((0 as u32)) == (qdf_status)) {
        (*(cac_duration_ms)) = (0 as u32);
        __qdf_trace_noop((((57 as i32)) as u32), ((b"Force set cac duration to 0 since DFS No Wait\0".as_ptr()) as *const u8));
    }
}

// source line 843
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sap_dfs_set_current_channel(mut ctx: *mut core::ffi::c_void) {
    let mut sap_ctx: *mut sap_context = ((ctx) as *mut sap_context);
    let mut vht_seg0: u8 = ((*(sap_ctx)).ch_params).center_freq_seg0;
    let mut vht_seg1: u8 = ((*(sap_ctx)).ch_params).center_freq_seg1;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut mac_ctx: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut use_nol: u32 = (0 as u32);
    let mut error: i32 = 0 as i32;
    let mut is_dfs: bool = false;
    mac_ctx = sap_get_mac_context();
    if (!(!(mac_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC context\0".as_ptr()) as *const u8), ((b"sap_dfs_set_current_channel\0".as_ptr()) as *const u8));
        return;
    }
    pdev = (*(mac_ctx)).pdev;
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null pdev\0".as_ptr()) as *const u8), ((b"sap_dfs_set_current_channel\0".as_ptr()) as *const u8));
        return;
    }
    is_dfs = wlan_mlme_check_chan_param_has_dfs(pdev, (((&raw mut (*(sap_ctx)).ch_params)) as *mut ch_params), (*(sap_ctx)).chan_freq);
    __qdf_trace_noop((((57 as i32)) as u32), ((b"freq=%d, dfs %d seg0=%d, seg1=%d, bw %d\0".as_ptr()) as *const u8), (*(sap_ctx)).chan_freq, ((is_dfs) as i32), ((vht_seg0) as i32), ((vht_seg1) as i32), ((*(sap_ctx)).ch_params).ch_width);
    if is_dfs {
        if policy_mgr_concurrent_beaconing_sessions_running((*(mac_ctx)).psoc) {
            let mut con_ch_freq: u16 = 0 as u16;
            let mut handle: *mut opaque_mac_handle = MAC_HANDLE(mac_ctx);
            con_ch_freq = ((sme_get_beaconing_concurrent_operation_channel(handle, sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context)))) as u16);
            if (((!((con_ch_freq) != 0))) || ((!(wlan_reg_is_dfs_for_freq(pdev, ((con_ch_freq) as u32)))))) {
                tgt_dfs_get_radars(pdev);
            }
        } else {
            tgt_dfs_get_radars(pdev);
        }
        tgt_dfs_set_phyerr_filter_offload(pdev);
        if ((*((*(mac_ctx)).mlme_cfg)).dfs_cfg).dfs_disable_channel_switch {
            tgt_dfs_control(pdev, (((5 as i32)) as u32), (((((&raw mut (use_nol))) as *mut u32)) as *mut core::ffi::c_void), (((4u64)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32), (((&raw mut (error))) as *mut i32));
        }
    }
}

// source line 936
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sap_dfs_is_channel_in_nol_list(mut sap_context: *mut sap_context, mut channel_freq: u32, mut chan_bondState: u32) -> bool {
    let mut i: i32 = 0 as i32;
    let mut mac_ctx: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut freq_list: [u32; 8] = core::mem::zeroed::<[u32; 8]>();
    let mut num_ch_freq: u8 = 0 as u8;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut ch_state: u32 = 0 as u32;
    let mut ch_freq: u32 = 0 as u32;
    mac_ctx = sap_get_mac_context();
    if (!(!(mac_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC context\0".as_ptr()) as *const u8), ((b"sap_dfs_is_channel_in_nol_list\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    pdev = (*(mac_ctx)).pdev;
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null pdev\0".as_ptr()) as *const u8), ((b"sap_dfs_is_channel_in_nol_list\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    ((*(sap_context)).ch_params).mhz_freq_seg0 = wlan_reg_legacy_chan_to_freq(pdev, ((*(sap_context)).ch_params).center_freq_seg0);
    ((*(sap_context)).ch_params).mhz_freq_seg1 = wlan_reg_legacy_chan_to_freq(pdev, ((*(sap_context)).ch_params).center_freq_seg1);
    if ((((channel_freq) == ((*(sap_context)).chan_freq))) && (((chan_bondState) >= ((((11 as i32)) as u32))))) {
        num_ch_freq = sap_ch_params_to_bonding_channels((((&raw mut (*(sap_context)).ch_params)) as *mut ch_params), (((&raw mut (freq_list))) as *mut u32));
    } else {
        num_ch_freq = sap_get_bonding_channels(sap_context, channel_freq, (((&raw mut (freq_list))) as *mut u32), (((8 as i32)) as u8), chan_bondState);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((num_ch_freq) as i32)))) { break '__kf_loop_1; }
            ch_freq = (*((((&raw mut (freq_list))) as *mut u32)).wrapping_offset((i) as isize));
            ch_state = wlan_reg_get_channel_state_from_secondary_list_for_freq(pdev, ch_freq);
            if (((((((3 as i32)) as u32)) != (ch_state))) && ((((((2 as i32)) as u32)) != (ch_state)))) {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 996
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sap_chan_bond_dfs_sub_chan(mut sap_context: *mut sap_context, mut channel_freq: u32, mut bond_state: u32) -> bool {
    let mut i: i32 = 0 as i32;
    let mut mac_ctx: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut freq_list: [u32; 8] = core::mem::zeroed::<[u32; 8]>();
    let mut num_freq: u8 = 0 as u8;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    mac_ctx = sap_get_mac_context();
    if (!(!(mac_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC context\0".as_ptr()) as *const u8), ((b"sap_chan_bond_dfs_sub_chan\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    pdev = (*(mac_ctx)).pdev;
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null pdev\0".as_ptr()) as *const u8), ((b"sap_chan_bond_dfs_sub_chan\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if wlan_reg_chan_has_dfs_attribute_for_freq(pdev, channel_freq) {
        return ((1 as i32)) != 0;
    }
    if ((((channel_freq) == ((*(sap_context)).chan_freq))) && (((bond_state) >= ((((11 as i32)) as u32))))) {
        num_freq = sap_ch_params_to_bonding_channels((((&raw mut (*(sap_context)).ch_params)) as *mut ch_params), (((&raw mut (freq_list))) as *mut u32));
    } else {
        num_freq = sap_get_bonding_channels(sap_context, channel_freq, (((&raw mut (freq_list))) as *mut u32), (((8 as i32)) as u8), bond_state);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((num_freq) as i32)))) { break '__kf_loop_1; }
            if wlan_reg_chan_has_dfs_attribute_for_freq(pdev, (*((((&raw mut (freq_list))) as *mut u32)).wrapping_offset((i) as isize))) {
                __qdf_trace_noop((((57 as i32)) as u32), ((b"sub ch freq=%d is dfs in %d\0".as_ptr()) as *const u8), (*((((&raw mut (freq_list))) as *mut u32)).wrapping_offset((i) as isize)), channel_freq);
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 1042
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sap_select_default_oper_chan(mut mac_ctx: *mut mac_context, mut sap_ctx: *mut sap_context) -> u32 {
    let mut i: u16 = 0 as u16;
    let mut freq0: u32 = 0 as u32;
    let mut freq1: u32 = 0 as u32;
    let mut freq2: u32 = 0 as u32;
    let mut default_freq: u32 = 0 as u32;
    let mut acs_cfg: *mut sap_acs_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_acs_cfg);
    let mut state: u32 = 0 as u32;
    '__lbl_selected_default_freq: {
        freq0 = (0 as u32);
        freq1 = (0 as u32);
        freq2 = (0 as u32);
        acs_cfg = (*(sap_ctx)).acs_cfg;
        if (!(!(acs_cfg).is_null())) {
            return (0 as u32);
        }
        if (((!(((*(acs_cfg)).ch_list_count) != 0))) || ((!(!((*(acs_cfg)).freq_list).is_null())))) {
            if ((*((*(mac_ctx)).mlme_cfg)).acs).force_sap_start {
                __qdf_trace_noop((((57 as i32)) as u32), ((b"SAP forced, freq selected %d\0".as_ptr()) as *const u8), (*((*(acs_cfg)).master_freq_list).wrapping_offset(((0 as i32)) as isize)));
                default_freq = (*((*(acs_cfg)).master_freq_list).wrapping_offset(((0 as i32)) as isize));
                break '__lbl_selected_default_freq;
            } else {
                __qdf_trace_noop((((57 as i32)) as u32), ((b"No channel left for operation\0".as_ptr()) as *const u8));
                return (0 as u32);
            }
        }
        {
            i = (0 as u16);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((((*(acs_cfg)).ch_list_count) as i32)))) { break '__kf_loop_1; }
                state = wlan_reg_get_channel_state_for_pwrmode((*(mac_ctx)).pdev, (*((*(acs_cfg)).freq_list).wrapping_offset((i) as isize)), (0 as i32));
                if (((((!((freq0) != 0))) && (((state) == ((((3 as i32)) as u32)))))) && ((((wlan_reg_is_5ghz_ch_freq((*((*(acs_cfg)).freq_list).wrapping_offset((i) as isize)))) as i32)) != 0)) {
                    freq0 = (*((*(acs_cfg)).freq_list).wrapping_offset((i) as isize));
                    break '__kf_loop_1;
                } else {
                    if (((((!((freq1) != 0))) && (((state) == ((((2 as i32)) as u32)))))) && ((((wlan_reg_is_5ghz_ch_freq((*((*(acs_cfg)).freq_list).wrapping_offset((i) as isize)))) as i32)) != 0)) {
                        freq1 = (*((*(acs_cfg)).freq_list).wrapping_offset((i) as isize));
                    } else {
                        if (((!((freq2) != 0))) && (((state) == ((((3 as i32)) as u32))))) {
                            freq2 = (*((*(acs_cfg)).freq_list).wrapping_offset((i) as isize));
                        }
                    }
                }
            }
        }
        default_freq = freq0;
        if (!((default_freq) != 0)) {
            default_freq = freq1;
        }
        if (!((default_freq) != 0)) {
            default_freq = freq2;
        }
        if (!((default_freq) != 0)) {
            default_freq = (*((*(acs_cfg)).freq_list).wrapping_offset(((0 as i32)) as isize));
        }
        __qdf_trace_noop((((57 as i32)) as u32), ((b"default freq %d chosen from %d %d %d %d\0".as_ptr()) as *const u8), default_freq, freq0, freq1, freq2, (*((*(acs_cfg)).freq_list).wrapping_offset(((0 as i32)) as isize)));
    } // label: selected_default_freq
    default_freq = wlan_ll_lt_sap_override_freq((*(mac_ctx)).psoc, (((*(sap_ctx)).vdev_id) as u32), default_freq);
    if (((policy_mgr_mode_specific_connection_count((*(mac_ctx)).psoc, (((5 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) != 0) && ((((wlan_nan_is_sta_sap_nan_allowed((*(mac_ctx)).psoc)) as i32)) != 0)) {
        default_freq = wlan_nan_sap_override_freq((*(mac_ctx)).psoc, (((*(sap_ctx)).vdev_id) as u32), default_freq);
    }
    return default_freq;
    0 as u32
}

// source line 1122
unsafe extern "C" fn is_mcc_preferred(mut sap_context: *mut sap_context, mut con_ch_freq: u32) -> bool {
    if ((((((con_ch_freq) >= ((((2467 as i32)) as u32)))) && (((con_ch_freq) <= ((((2484 as i32)) as u32)))))) && ((((((*((*(sap_context)).acs_cfg)).start_ch_freq) >= ((((2412 as i32)) as u32)))) && ((((*((*(sap_context)).acs_cfg)).end_ch_freq) <= ((((2462 as i32)) as u32))))))) {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"conc ch freq %d & sap acs ch list is 1-11, prefer mcc\0".as_ptr()) as *const u8), con_ch_freq);
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1154
unsafe extern "C" fn sap_process_force_scc_with_go_start(mut psoc: *mut wlan_objmgr_psoc, mut sap_context: *mut sap_context) -> bool {
    let mut existing_vdev_id: u8 = (((255 as i32)) as u8);
    let mut existing_vdev_mode: u32 = (((8 as i32)) as u32);
    let mut con_freq: u32 = 0 as u32;
    let mut ch_width: u32 = 0 as u32;
    if (((((*(sap_context)).cc_switch_mode) as i32)) == ((4 as i32))) {
        return ((0 as i32)) != 0;
    }
    existing_vdev_id = policy_mgr_fetch_existing_con_info(psoc, sap_context::__fld_get_sessionId(((sap_context) as *const sap_context)), (*(sap_context)).chan_freq, (((&raw mut (existing_vdev_mode))) as *mut u32), (((&raw mut (con_freq))) as *mut u32), (((&raw mut (ch_width))) as *mut u32));
    if ((((((existing_vdev_id) as i32)) < ((255 as i32)))) && (((existing_vdev_mode) == ((((1 as i32)) as u32))))) {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"concurrent sap vdev: %d on freq %d, skip GO force scc\0".as_ptr()) as *const u8), ((existing_vdev_id) as i32), con_freq);
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1190
unsafe extern "C" fn sap_set_forcescc_required(mut vdev_id: u8) {
    let mut mac_ctx: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut sap_ctx: *mut sap_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_context);
    let mut i: u8 = (0 as u8);
    mac_ctx = sap_get_mac_context();
    if (!(!(mac_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC context\0".as_ptr()) as *const u8), ((b"sap_set_forcescc_required\0".as_ptr()) as *const u8));
        return;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((6 as i32)))) { break '__kf_loop_1; }
            sap_ctx = ((((*((((&raw mut ((*(mac_ctx)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((i) as isize))).sap_context) as *mut sap_context);
            if (((((((3 as i32)) as u32)) == (((*((((&raw mut ((*(mac_ctx)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((i) as isize))).sapPersona))) && (((((sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context))) as i32)) == (((vdev_id) as i32))))) {
                __qdf_trace_noop((((57 as i32)) as u32), ((b"update forcescc restart for vdev %d\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                (*(sap_ctx)).is_forcescc_restart_required = ((1 as i32)) != 0;
            }
        }
    }
}

// source line 1222
unsafe extern "C" fn sap_process_liberal_scc_for_go(mut sap_context: *mut sap_context) -> bool {
    let mut existing_vdev_id: u8 = (((255 as i32)) as u8);
    let mut existing_vdev_mode: u32 = (((8 as i32)) as u32);
    let mut con_freq: u32 = 0 as u32;
    let mut ch_width: u32 = 0 as u32;
    let mut mac_ctx: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut mac_handle: *mut opaque_mac_handle = ((__cds_get_context((((52 as i32)) as u32), ((b"sap_process_liberal_scc_for_go\0".as_ptr()) as *const u8))) as *mut opaque_mac_handle);
    mac_ctx = MAC_CONTEXT(mac_handle);
    if (!(!(mac_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: invalid MAC handle\0".as_ptr()) as *const u8), ((b"sap_process_liberal_scc_for_go\0".as_ptr()) as *const u8));
        return ((1 as i32)) != 0;
    }
    existing_vdev_id = policy_mgr_fetch_existing_con_info((*(mac_ctx)).psoc, sap_context::__fld_get_sessionId(((sap_context) as *const sap_context)), (*(sap_context)).chan_freq, (((&raw mut (existing_vdev_mode))) as *mut u32), (((&raw mut (con_freq))) as *mut u32), (((&raw mut (ch_width))) as *mut u32));
    if ((((((existing_vdev_id) as i32)) < ((255 as i32)))) && (((existing_vdev_mode) == ((((3 as i32)) as u32))))) {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"set forcescc flag for go vdev: %d\0".as_ptr()) as *const u8), ((existing_vdev_id) as i32));
        sap_set_forcescc_required(existing_vdev_id);
        return ((1 as i32)) != 0;
    }
    if ((((((existing_vdev_id) as i32)) < ((255 as i32)))) && (((((existing_vdev_mode) == ((0 as u32)))) || (((existing_vdev_mode) == ((((2 as i32)) as u32))))))) {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"don't override channel, start go on %d\0".as_ptr()) as *const u8), (*(sap_context)).chan_freq);
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1273
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sap_validate_chan(mut sap_context: *mut sap_context, mut pre_start_bss: bool, mut check_for_connection_update: bool) -> u32 {
    let mut qdf_status: u32 = 0 as u32;
    let mut mac_ctx: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut mac_handle: *mut opaque_mac_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_mac_handle);
    let mut con_ch_freq: u32 = 0 as u32;
    let mut sta_sap_scc_on_dfs_chan: bool = false;
    let mut sta_go_bit_mask: u32 = 0 as u32;
    let mut sta_sap_bit_mask: u32 = 0 as u32;
    let mut concurrent_state: u32 = 0 as u32;
    let mut go_force_scc: bool = false;
    let mut ch_params: ch_params = core::mem::zeroed::<ch_params>();
    let mut is_go_scc_strict: bool = false;
    let mut start_sap_on_provided_freq: bool = false;
    let mut opmode: u32 = 0 as u32;
    let mut force_go_chan_change: bool = false;
    '__lbl_validation_done: {
        qdf_status = (0 as u32);
        sta_go_bit_mask = (((9 as i32)) as u32);
        sta_sap_bit_mask = (((3 as i32)) as u32);
        ch_params = { let mut __init: ch_params = core::mem::zeroed();
__init.ch_width = (0 as u32);
__init };
        is_go_scc_strict = ((0 as i32)) != 0;
        start_sap_on_provided_freq = ((0 as i32)) != 0;
        opmode = (((1 as i32)) as u32);
        force_go_chan_change = ((0 as i32)) != 0;
        mac_handle = ((__cds_get_context((((52 as i32)) as u32), ((b"sap_validate_chan\0".as_ptr()) as *const u8))) as *mut opaque_mac_handle);
        mac_ctx = MAC_CONTEXT(mac_handle);
        if (!(!(mac_ctx).is_null())) {
            qdf_trace_msg((((57 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: invalid MAC handle\0".as_ptr()) as *const u8), ((b"sap_validate_chan\0".as_ptr()) as *const u8));
            return (((5 as i32)) as u32);
        }
        if (!(((*(sap_context)).chan_freq) != 0)) {
            qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid channel\0".as_ptr()) as *const u8), ((b"sap_validate_chan\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        if !((*(sap_context)).vdev).is_null() {
            opmode = wlan_vdev_mlme_get_opmode((*(sap_context)).vdev);
        }
        if ((((((opmode) == ((((1 as i32)) as u32)))) && ((((wlan_nan_is_sta_sap_nan_allowed((*(mac_ctx)).psoc)) as i32)) != 0))) && ((policy_mgr_mode_specific_connection_count((*(mac_ctx)).psoc, (((5 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) != 0)) {
            (*(sap_context)).chan_freq = wlan_nan_sap_override_freq((*(mac_ctx)).psoc, (((*(sap_context)).vdev_id) as u32), (*(sap_context)).chan_freq);
            return (0 as u32);
        }
        if ((((opmode) == ((((3 as i32)) as u32)))) && (((policy_mgr_get_ll_lt_sap_freq((*(mac_ctx)).psoc)) == ((*(sap_context)).chan_freq)))) {
            __qdf_trace_noop((((57 as i32)) as u32), ((b"GO freq %d causing scc with ll lt sap, get new freq\0".as_ptr()) as *const u8), (*(sap_context)).chan_freq);
            force_go_chan_change = ((1 as i32)) != 0;
        }
        if ((((opmode) == ((((3 as i32)) as u32)))) && ((!(force_go_chan_change)))) {
            go_force_scc = policy_mgr_go_scc_enforced((*(mac_ctx)).psoc);
            __qdf_trace_noop((((57 as i32)) as u32), ((b"go force scc enabled %d\0".as_ptr()) as *const u8), ((go_force_scc) as i32));
            if sap_process_force_scc_with_go_start((*(mac_ctx)).psoc, sap_context) {
                break '__lbl_validation_done;
            }
            if go_force_scc {
                is_go_scc_strict = policy_mgr_is_go_scc_strict((*(mac_ctx)).psoc);
                if (!(is_go_scc_strict)) {
                    __qdf_trace_noop((((57 as i32)) as u32), ((b"liberal mode is enabled\0".as_ptr()) as *const u8));
                    start_sap_on_provided_freq = sap_process_liberal_scc_for_go(sap_context);
                    if start_sap_on_provided_freq {
                        break '__lbl_validation_done;
                    }
                }
            } else {
                break '__lbl_validation_done;
            }
        }
        concurrent_state = policy_mgr_get_concurrency_mode((*(mac_ctx)).psoc);
        if (((((((policy_mgr_concurrent_beaconing_sessions_running((*(mac_ctx)).psoc)) as i32)) != 0) || (((((concurrent_state) & (sta_sap_bit_mask))) == (sta_sap_bit_mask))))) || (((((concurrent_state) & (sta_go_bit_mask))) == (sta_go_bit_mask)))) {
            if (((((*(sap_context)).cc_switch_mode) as i32)) != ((0 as i32))) {
                con_ch_freq = ((sme_check_concurrent_channel_overlap(mac_handle, (((*(sap_context)).chan_freq) as u16), (*(sap_context)).phyMode, (*(sap_context)).cc_switch_mode, sap_context::__fld_get_sessionId(((sap_context) as *const sap_context)))) as u32);
                __qdf_trace_noop((((57 as i32)) as u32), ((b"After check overlap: sap freq %d con freq:%d\0".as_ptr()) as *const u8), (*(sap_context)).chan_freq, con_ch_freq);
                if wlan_reg_is_24ghz_ch_freq((*(sap_context)).chan_freq) {
                    (ch_params).ch_width = (((9 as i32)) as u32);
                } else {
                    ch_params = (*(sap_context)).ch_params;
                }
                if (((((*(sap_context)).cc_switch_mode) as i32)) != ((5 as i32))) {
                    if (((0 as u32)) != (policy_mgr_valid_sap_conc_channel_check((*(mac_ctx)).psoc, (((&raw mut (con_ch_freq))) as *mut u32), (*(sap_context)).chan_freq, sap_context::__fld_get_sessionId(((sap_context) as *const sap_context)), (((&raw mut (ch_params))) as *mut ch_params)))) {
                        qdf_trace_msg((((57 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: SAP can't start (no MCC)\0".as_ptr()) as *const u8), ((b"sap_validate_chan\0".as_ptr()) as *const u8));
                        return (((10 as i32)) as u32);
                    }
                }
                if (((ch_params).ch_width) == ((((9 as i32)) as u32))) {
                    ch_params = (*(sap_context)).ch_params;
                }
                __qdf_trace_noop((((57 as i32)) as u32), ((b"After check concurrency: con freq:%d\0".as_ptr()) as *const u8), con_ch_freq);
                sta_sap_scc_on_dfs_chan = policy_mgr_is_sta_sap_scc_allowed_on_dfs_chan((*(mac_ctx)).psoc);
                if (((((con_ch_freq) != 0) && ((((((policy_mgr_sta_sap_scc_on_lte_coex_chan((*(mac_ctx)).psoc)) as i32)) != 0) || ((((policy_mgr_is_safe_channel((*(mac_ctx)).psoc, con_ch_freq)) as i32)) != 0))))) && ((((!(wlan_mlme_check_chan_param_has_dfs((*(mac_ctx)).pdev, (((&raw mut (ch_params))) as *mut ch_params), con_ch_freq)))) || ((((sta_sap_scc_on_dfs_chan) as i32)) != 0)))) {
                    if is_mcc_preferred(sap_context, con_ch_freq) {
                        break '__lbl_validation_done;
                    }
                    __qdf_trace_noop((((57 as i32)) as u32), ((b"Override ch freq %d (bw %d) to %d (bw %d) due to CC Intf\0".as_ptr()) as *const u8), (*(sap_context)).chan_freq, ((*(sap_context)).ch_params).ch_width, con_ch_freq, (ch_params).ch_width);
                    (*(sap_context)).chan_freq = con_ch_freq;
                    (*(sap_context)).ch_params = ch_params;
                }
            }
        }
    } // label: validation_done
    __qdf_trace_noop((((57 as i32)) as u32), ((b"for configured channel, Ch_freq = %d\0".as_ptr()) as *const u8), (*(sap_context)).chan_freq);
    if ((((((((((*((*(sap_context)).acs_cfg)).acs_mode) as i32)) != 0) || ((!(target_psoc_get_sap_coex_fixed_chan_cap(wlan_psoc_get_tgt_if_handle((*(mac_ctx)).psoc))))))) || ((((policy_mgr_restrict_sap_on_unsafe_chan((*(mac_ctx)).psoc)) as i32)) != 0))) && ((!(policy_mgr_is_sap_freq_allowed((*(mac_ctx)).psoc, opmode, (*(sap_context)).chan_freq))))) {
        qdf_trace_msg((((57 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Abort SAP start due to unsafe channel\0".as_ptr()) as *const u8), ((b"sap_validate_chan\0".as_ptr()) as *const u8));
        return (((10 as i32)) as u32);
    }
    if check_for_connection_update {
        qdf_status = policy_mgr_update_and_wait_for_connection_update((*(mac_ctx)).psoc, sap_context::__fld_get_sessionId(((sap_context) as *const sap_context)), (*(sap_context)).chan_freq, (((2 as i32)) as u32));
        if (((0 as u32)) != (qdf_status)) {
            return qdf_status;
        }
    }
    if pre_start_bss {
        qdf_trace_msg((((57 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: ACS end due to Ch override. Sel Ch freq = %d\0".as_ptr()) as *const u8), ((b"sap_validate_chan\0".as_ptr()) as *const u8), (*(sap_context)).chan_freq);
        (*((*(sap_context)).acs_cfg)).pri_ch_freq = (*(sap_context)).chan_freq;
        (*((*(sap_context)).acs_cfg)).ch_width = (*(sap_context)).ch_width_orig;
        sap_config_acs_result(mac_handle, sap_context, (0 as u32));
        return (((9 as i32)) as u32);
    }
    return (0 as u32);
    0 as u32
}

// source line 1496
unsafe extern "C" fn sap_sort_freq_list(mut list: *mut chan_list, mut num_ch: u8) {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut temp: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((((num_ch) as i32)).wrapping_sub((1 as i32)))))) { break '__kf_loop_1; }
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < (((((((num_ch) as i32)).wrapping_sub(i))).wrapping_sub((1 as i32)))))) { break '__kf_loop_2; }
                    if ((((*((((&raw mut (*(list)).chan)) as *mut chan_info)).wrapping_offset((j) as isize))).freq) < (((*((((&raw mut (*(list)).chan)) as *mut chan_info)).wrapping_offset((((j).wrapping_add((1 as i32)))) as isize))).freq)) {
                        temp = ((((*((((&raw mut (*(list)).chan)) as *mut chan_info)).wrapping_offset((j) as isize))).freq) as i32);
                        ((*((((&raw mut (*(list)).chan)) as *mut chan_info)).wrapping_offset((j) as isize))).freq = ((*((((&raw mut (*(list)).chan)) as *mut chan_info)).wrapping_offset((((j).wrapping_add((1 as i32)))) as isize))).freq;
                        ((*((((&raw mut (*(list)).chan)) as *mut chan_info)).wrapping_offset((((j).wrapping_add((1 as i32)))) as isize))).freq = ((temp) as u32);
                    }
                }
            }
        }
    }
}

// source line 1531
unsafe extern "C" fn sap_acs_scan_freq_list_optimize(mut sap_ctx: *mut sap_context, mut list: *mut chan_list, mut ch_count: *mut u8) {
    let mut loop_count: i32 = (0 as i32);
    let mut j: i32 = (0 as i32);
    let mut ts_last_scan: u32 = 0 as u32;
    let mut age_time: u32 = 0 as u32;
    let mut len: u32 = (0 as u32);
    let mut info: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    (*(sap_ctx)).partial_acs_scan = ((0 as i32)) != 0;
    info = ((__qdf_mem_malloc((((150 as i32)) as u64), ((b"sap_acs_scan_freq_list_optimize\0".as_ptr()) as *const u8), (((1543 as i32)) as u32))) as *mut u8);
    if (!(!(info).is_null())) {
        return;
    }
    age_time = (*((*(sap_ctx)).acs_cfg)).last_scan_ageout_time;
    '__kf_loop_1: while ((loop_count) < ((((*(ch_count))) as i32))) {
        ts_last_scan = scm_get_last_scan_time_per_channel((*(sap_ctx)).vdev, ((*((((&raw mut (*(list)).chan)) as *mut chan_info)).wrapping_offset((loop_count) as isize))).freq);
        if qdf_system_time_before(qdf_get_time_of_the_day_ms(), ((((ts_last_scan).wrapping_add(age_time))) as u64)) {
            { let __old = len; let __nv = __old.wrapping_add(((scnprintf((info).wrapping_offset((len) as isize), (((((((150 as i32)) as u32)).wrapping_sub(len))) as u64), ((b"%d[%lu] \0".as_ptr()) as *const u8), ((*((((&raw mut (*(list)).chan)) as *mut chan_info)).wrapping_offset((loop_count) as isize))).freq, ((qdf_get_time_of_the_day_ms()).wrapping_sub(((ts_last_scan) as u64))))) as u32)); len = __nv; __nv };
            if ((len) >= ((((120 as i32)) as u32))) {
                __qdf_trace_noop((((57 as i32)) as u32), ((b"ACS Skip scan freq with age less than %d: %s\0".as_ptr()) as *const u8), age_time, info);
                len = (0 as u32);
            }
            {
                j = loop_count;
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((((((*(ch_count))) as i32)).wrapping_sub((1 as i32)))))) { break '__kf_loop_2; }
                    ((*((((&raw mut (*(list)).chan)) as *mut chan_info)).wrapping_offset((j) as isize))).freq = ((*((((&raw mut (*(list)).chan)) as *mut chan_info)).wrapping_offset((((j).wrapping_add((1 as i32)))) as isize))).freq;
                }
            }
            { let __lp = (ch_count) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            (*(sap_ctx)).partial_acs_scan = ((1 as i32)) != 0;
            continue '__kf_loop_1;
        }
        { let __old = loop_count; let __nv = (__old).wrapping_add(1); loop_count = __nv; __old };
    }
    if (len) != 0 {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"ACS Skip scan freq with age time %d: %s\0".as_ptr()) as *const u8), age_time, info);
    }
    __qdf_mem_free(((info) as *mut core::ffi::c_void));
    if (((((*(ch_count))) as i32)) == ((0 as i32))) {
        qdf_trace_msg((((57 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: All ACS freq channels are scanned recently, skip ACS scan\0".as_ptr()) as *const u8), ((b"sap_acs_scan_freq_list_optimize\0".as_ptr()) as *const u8));
    } else {
        sap_sort_freq_list(list, (*(ch_count)));
    }
}

// source line 1604
unsafe extern "C" fn sap_reset_clean_freq_array(mut sap_context: *mut sap_context) {
    memset((((((&raw mut (*(sap_context)).clean_channel_array)) as *mut bool)) as *mut core::ffi::c_void), (0 as i32), (((102 as i32)) as u64));
}

// source line 1622
unsafe extern "C" fn wlansap_set_aux_scan_ctrl_ext_flag(mut req: *mut scan_start_request) {
    __qdf_trace_noop((((57 as i32)) as u32), ((b"Set Reliable Scan Flag\0".as_ptr()) as *const u8));
    { let __lp = ((&raw mut ((*(req)).scan_req).scan_ctrl_flags_ext)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((65536 as i32)) as u32))); *__lp = __nv; __nv };
}

// source line 1629
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sap_channel_sel(mut sap_context: *mut sap_context) -> u32 {
    let mut qdf_ret_status: u32 = 0 as u32;
    let mut mac_ctx: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut req: *mut scan_start_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_start_request);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    let mut freq_list: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut num_of_channels: u8 = 0 as u8;
    let mut mac_handle: *mut opaque_mac_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_mac_handle);
    let mut con_ch_freq: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    let mut scan_id: u32 = 0 as u32;
    let mut default_op_freq: u32 = 0 as u32;
    '__lbl_release_vdev_ref: {
        vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
        freq_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        num_of_channels = (0 as u8);
        mac_handle = ((__cds_get_context((((52 as i32)) as u32), ((b"sap_channel_sel\0".as_ptr()) as *const u8))) as *mut opaque_mac_handle);
        if (!(!(mac_handle).is_null())) {
            return (((5 as i32)) as u32);
        }
        mac_ctx = MAC_CONTEXT(mac_handle);
        if (!(!(mac_ctx).is_null())) {
            qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC context\0".as_ptr()) as *const u8), ((b"sap_channel_sel\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        if (((((*(sap_context)).fsm_state) != ((((2 as i32)) as u32)))) && (((*(sap_context)).chan_freq) != 0)) {
            return sap_validate_chan(sap_context, ((1 as i32)) != 0, ((0 as i32)) != 0);
        }
        if (((((policy_mgr_concurrent_beaconing_sessions_running((*(mac_ctx)).psoc)) as i32)) != 0) || ((((((((*(sap_context)).cc_switch_mode) as i32)) == ((5 as i32)))) && ((((policy_mgr_mode_specific_connection_count((*(mac_ctx)).psoc, (((1 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) != 0) || ((policy_mgr_mode_specific_connection_count((*(mac_ctx)).psoc, (((3 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) != 0)))))) {
            con_ch_freq = sme_get_beaconing_concurrent_operation_channel(mac_handle, sap_context::__fld_get_sessionId(((sap_context) as *const sap_context)));
        }
        if ((((policy_mgr_get_concurrency_mode((*(mac_ctx)).psoc)) == ((((3 as i32)) as u32)))) || ((((((((*(sap_context)).cc_switch_mode) as i32)) == ((5 as i32)))) && (((policy_mgr_get_concurrency_mode((*(mac_ctx)).psoc)) == ((((9 as i32)) as u32))))))) {
        }
        if !((*(sap_context)).freq_list).is_null() {
            __qdf_mem_free((((*(sap_context)).freq_list) as *mut core::ffi::c_void));
            (*(sap_context)).freq_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
            (*(sap_context)).num_of_channel = (0 as u8);
        }
        sap_get_freq_list(sap_context, (((&raw mut (freq_list))) as *mut *mut u32), (((&raw mut (num_of_channels))) as *mut u8));
        if (((!((num_of_channels) != 0))) || ((!(!(freq_list).is_null())))) {
            qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No freq sutiable for SAP in current list, SAP failed\0".as_ptr()) as *const u8), ((b"sap_channel_sel\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        req = ((__qdf_mem_malloc((2288u64), ((b"sap_channel_sel\0".as_ptr()) as *const u8), (((1701 as i32)) as u32))) as *mut scan_start_request);
        if (!(!(req).is_null())) {
            __qdf_mem_free(((freq_list) as *mut core::ffi::c_void));
            return (((2 as i32)) as u32);
        }
        vdev_id = sap_context::__fld_get_sessionId(((sap_context) as *const sap_context));
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc((*(mac_ctx)).psoc, vdev_id, (((11 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev objmgr\0".as_ptr()) as *const u8), ((b"sap_channel_sel\0".as_ptr()) as *const u8));
            __qdf_mem_free(((freq_list) as *mut core::ffi::c_void));
            __qdf_mem_free(((req) as *mut core::ffi::c_void));
            return (((4 as i32)) as u32);
        }
        wlan_scan_init_default_params(vdev, req);
        scan_id = wlan_scan_get_scan_id((*(mac_ctx)).psoc);
        ((*(req)).scan_req).scan_id = scan_id;
        ((*(req)).scan_req).vdev_id = ((vdev_id) as u32);
        scan_req_params::__bf_set_scan_f_passive((((&raw mut (*(req)).scan_req)) as *mut scan_req_params), (0 as u32));
        ((*(req)).scan_req).scan_req_id = (((*(sap_context)).req_id) as u32);
        ((*(req)).scan_req).scan_priority = (((3 as i32)) as u32);
        scan_req_params::__bf_set_scan_f_bcast_probe((((&raw mut (*(req)).scan_req)) as *mut scan_req_params), (((1 as i32)) as u32));
        {
            { { let __v: u8 = (0 as u8); i = __v; __v }; { let __v: u8 = (0 as u8); j = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < (((num_of_channels) as i32)))) { break '__kf_loop_1; }
                if (((((wlan_reg_is_6ghz_chan_freq((((*(freq_list).wrapping_offset((i) as isize))) as u16))) as i32)) != 0) && ((!(wlan_reg_is_6ghz_psc_chan_freq((((*(freq_list).wrapping_offset((i) as isize))) as u16)))))) {
                    continue '__kf_loop_1;
                }
                ((*((((&raw mut (((*(req)).scan_req).chan_list).chan)) as *mut chan_info)).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize))).freq = (*(freq_list).wrapping_offset((i) as isize));
            }
        }
        (((*(req)).scan_req).chan_list).num_chan = j;
        (*(sap_context)).freq_list = freq_list;
        (*(sap_context)).num_of_channel = num_of_channels;
        (*(sap_context)).optimize_acs_chan_selected = ((0 as i32)) != 0;
        sap_reset_clean_freq_array(sap_context);
        if ((*((*(sap_context)).acs_cfg)).last_scan_ageout_time) != 0 {
            sap_acs_scan_freq_list_optimize(sap_context, (((&raw mut ((*(req)).scan_req).chan_list)) as *mut chan_list), (((&raw mut (((*(req)).scan_req).chan_list).num_chan)) as *mut u8));
        }
        if (!(((((*(req)).scan_req).chan_list).num_chan) != 0)) {
            qdf_trace_msg((((57 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: ## SKIPPED ACS SCAN\0".as_ptr()) as *const u8), ((b"sap_channel_sel\0".as_ptr()) as *const u8));
            (*((*(sap_context)).acs_cfg)).skip_acs_scan = ((1 as i32)) != 0;
            wlansap_pre_start_bss_acs_scan_callback(mac_handle, sap_context, sap_context::__fld_get_sessionId(((sap_context) as *const sap_context)), (0 as u32), (0 as u32));
            __qdf_mem_free(((req) as *mut core::ffi::c_void));
            qdf_ret_status = (0 as u32);
            break '__lbl_release_vdev_ref;
        }
        (*((*(sap_context)).acs_cfg)).skip_acs_scan = ((0 as i32)) != 0;
        (*(sap_context)).acs_req_timestamp = qdf_get_time_of_the_day_ms();
        if wlan_scan_get_aux_support((*(mac_ctx)).psoc) {
            wlansap_set_aux_scan_ctrl_ext_flag(req);
        }
        qdf_ret_status = wlan_scan_start(req);
        if ((qdf_ret_status) != ((0 as u32))) {
            qdf_trace_msg((((57 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: scan request fail %d SAP Configuring default ch, Ch_freq=%d\0".as_ptr()) as *const u8), ((b"sap_channel_sel\0".as_ptr()) as *const u8), qdf_ret_status, (*(sap_context)).chan_freq);
            default_op_freq = sap_select_default_oper_chan(mac_ctx, sap_context);
            wlansap_set_acs_ch_freq(mac_ctx, sap_context, default_op_freq);
            if !((*(sap_context)).freq_list).is_null() {
                wlansap_set_acs_ch_freq(mac_ctx, sap_context, (*((*(sap_context)).freq_list).wrapping_offset(((0 as i32)) as isize)));
                __qdf_mem_free((((*(sap_context)).freq_list) as *mut core::ffi::c_void));
                (*(sap_context)).freq_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
                (*(sap_context)).num_of_channel = (0 as u8);
            }
            qdf_ret_status = (((16 as i32)) as u32);
            break '__lbl_release_vdev_ref;
        } else {
            host_log_acs_scan_start(scan_id, vdev_id);
        }
        qdf_ret_status = (0 as u32);
    } // label: release_vdev_ref
    if !(vdev).is_null() {
        wlan_objmgr_vdev_release_ref(vdev, (((11 as i32)) as u32));
    }
    return qdf_ret_status;
    0 as u32
}

// source line 1824
unsafe extern "C" fn sap_find_valid_concurrent_session(mut mac_handle: *mut opaque_mac_handle) -> *mut sap_context {
    let mut mac_ctx: *mut mac_context = MAC_CONTEXT(mac_handle);
    let mut intf: u8 = (0 as u8);
    let mut sap_ctx: *mut sap_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_context);
    {
        intf = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = intf; let __nv = (__old).wrapping_add(1); intf = __nv; __old }; }
            if !(((((intf) as i32)) < ((6 as i32)))) { break '__kf_loop_1; }
            if (((((((((1 as i32)) as u32)) == (((*((((&raw mut ((*(mac_ctx)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((intf) as isize))).sapPersona))) || ((((((3 as i32)) as u32)) == (((*((((&raw mut ((*(mac_ctx)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((intf) as isize))).sapPersona))))) && (!(((*((((&raw mut ((*(mac_ctx)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((intf) as isize))).sap_context).is_null())) {
                sap_ctx = ((((*((((&raw mut ((*(mac_ctx)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((intf) as isize))).sap_context) as *mut sap_context);
                if (((*(sap_ctx)).fsm_state) != ((0 as u32))) {
                    return sap_ctx;
                }
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_context);
}

// source line 1845
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sap_clear_global_dfs_param(mut mac_handle: *mut opaque_mac_handle, mut sap_ctx: *mut sap_context) -> u32 {
    let mut con_sap_ctx: *mut sap_context = sap_find_valid_concurrent_session(mac_handle);
    if ((!(con_sap_ctx).is_null()) && ((((wlan_reg_is_5ghz_ch_freq((*(con_sap_ctx)).chan_freq)) as i32)) != 0)) {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"conc session exists, no need to clear dfs struct\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    wlansap_cleanup_cac_timer(sap_ctx);
    sap_cac_reset_notify(mac_handle);
    return (0 as u32);
}

// source line 1867
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sap_acquire_vdev_ref(mut psoc: *mut wlan_objmgr_psoc, mut sap_ctx: *mut sap_context, mut session_id: u8) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if !((*(sap_ctx)).vdev).is_null() {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev obj in sap context\0".as_ptr()) as *const u8), ((b"sap_acquire_vdev_ref\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, session_id, (((44 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL for vdev_id: %u\0".as_ptr()) as *const u8), ((b"sap_acquire_vdev_ref\0".as_ptr()) as *const u8), ((session_id) as i32));
        return (((16 as i32)) as u32);
    }
    (*(sap_ctx)).vdev = vdev;
    return (0 as u32);
}

// source line 1889
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sap_release_vdev_ref(mut sap_ctx: *mut sap_context) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if (!(!(sap_ctx).is_null())) {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"Invalid SAP pointer\0".as_ptr()) as *const u8));
        return;
    }
    vdev = (*(sap_ctx)).vdev;
    if !(vdev).is_null() {
        wlan_objmgr_vdev_release_ref(vdev, (((44 as i32)) as u32));
        (*(sap_ctx)).vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
}

// source line 1905
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sap_set_session_param(mut mac_handle: *mut opaque_mac_handle, mut sapctx: *mut sap_context, mut session_id: u32) -> u32 {
    let mut mac_ctx: *mut mac_context = MAC_CONTEXT(mac_handle);
    let mut i: i32 = 0 as i32;
    sap_context::__fld_set_sessionId(((sapctx) as *mut sap_context), ((session_id) as u8));
    wlan_pre_cac_set_status((*(sapctx)).vdev, ((0 as i32)) != 0);
    wlan_pre_cac_complete_set((*(sapctx)).vdev, ((0 as i32)) != 0);
    wlan_pre_cac_set_freq_before_pre_cac((*(sapctx)).vdev, (0 as u32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
            if ((((*((((&raw mut ((*(mac_ctx)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((i) as isize))).sap_context) == (((sapctx) as *mut core::ffi::c_void))) {
                ((*((((&raw mut ((*(mac_ctx)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((i) as isize))).sap_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
            }
        }
    }
    ((*((((&raw mut ((*(mac_ctx)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((sap_context::__fld_get_sessionId(((sapctx) as *const sap_context))) as isize))).sap_context = ((sapctx) as *mut core::ffi::c_void);
    ((*((((&raw mut ((*(mac_ctx)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((sap_context::__fld_get_sessionId(((sapctx) as *const sap_context))) as isize))).sapPersona = wlan_get_opmode_from_vdev_id((*(mac_ctx)).pdev, ((session_id) as u8));
    __qdf_trace_noop((((57 as i32)) as u32), ((b"Initializing sap_ctx = %pK with session = %d\0".as_ptr()) as *const u8), sapctx, session_id);
    return (0 as u32);
}

// source line 1932
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sap_clear_session_param(mut mac_handle: *mut opaque_mac_handle, mut sapctx: *mut sap_context, mut session_id: u32) -> u32 {
    let mut mac_ctx: *mut mac_context = MAC_CONTEXT(mac_handle);
    if ((((sap_context::__fld_get_sessionId(((sapctx) as *const sap_context))) as i32)) >= ((6 as i32))) {
        return (((16 as i32)) as u32);
    }
    ((*((((&raw mut ((*(mac_ctx)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((sap_context::__fld_get_sessionId(((sapctx) as *const sap_context))) as isize))).sap_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    ((*((((&raw mut ((*(mac_ctx)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((sap_context::__fld_get_sessionId(((sapctx) as *const sap_context))) as isize))).sapPersona = (((18 as i32)) as u32);
    sap_clear_global_dfs_param(mac_handle, sapctx);
    qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Set sapCtxList null for session %d\0".as_ptr()) as *const u8), ((b"sap_clear_session_param\0".as_ptr()) as *const u8), ((sap_context::__fld_get_sessionId(((sapctx) as *const sap_context))) as i32));
    qdf_mem_zero(((sapctx) as *mut core::ffi::c_void), (((1904u64)) as u32));
    sap_context::__fld_set_sessionId(((sapctx) as *mut sap_context), (((255 as i32)) as u8));
    return (0 as u32);
}

// source line 1954
unsafe extern "C" fn he_mcs_12_13_support() -> u16 {
    let mut mac_ctx: *mut mac_context = sap_get_mac_context();
    if (!(!(mac_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC context\0".as_ptr()) as *const u8), ((b"he_mcs_12_13_support\0".as_ptr()) as *const u8));
        return (0 as u16);
    }
    return ((*((*(mac_ctx)).mlme_cfg)).he_caps).he_mcs_12_13_supp_5g;
}

// source line 1973
unsafe extern "C" fn is_mcs13_ch_width(mut ch_width: u32) -> bool {
    if ((((((ch_width) == ((((7 as i32)) as u32)))) || (((ch_width) == ((((3 as i32)) as u32)))))) || (((ch_width) == ((((4 as i32)) as u32))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1991
unsafe extern "C" fn sap_update_mcs_rate(mut sap_ctx: *mut sap_context, mut is_start: bool) -> u32 {
    let mut default_mcs: [u32; 2] = { let mut __init: [u32; 2] = core::mem::zeroed();
__init[0] = (((26 as i32)) as u32);
__init[1] = (((16383 as i32)) as u32);
__init };
    let mut fixed_mcs: [u32; 2] = { let mut __init: [u32; 2] = core::mem::zeroed();
__init[0] = (((26 as i32)) as u32);
__init[1] = (((8191 as i32)) as u32);
__init };
    let mut disable_mcs13_support: bool = ((0 as i32)) != 0;
    let mut he_mcs_12_13_supp: u16 = 0 as u16;
    let mut mac_ctx: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut status: u32 = (0 as u32);
    mac_ctx = sap_get_mac_context();
    if (!(!(mac_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC context\0".as_ptr()) as *const u8), ((b"sap_update_mcs_rate\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    he_mcs_12_13_supp = he_mcs_12_13_support();
    disable_mcs13_support = (*(cfg_psoc_get_values((*(mac_ctx)).psoc))).__CFG_DISABLE_MCS13_SUPPORT_internal;
    __qdf_trace_noop((((57 as i32)) as u32), ((b"session id %d, disable mcs13 support %d, he_mcs_12_13 %d, start %d, disabled_mcs13 %d, ch width %d\0".as_ptr()) as *const u8), ((sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context))) as i32), ((disable_mcs13_support) as i32), ((he_mcs_12_13_supp) as i32), ((is_start) as i32), (((*(sap_ctx)).disabled_mcs13) as i32), ((*(sap_ctx)).ch_params).ch_width);
    if (((!(disable_mcs13_support))) || ((!((he_mcs_12_13_supp) != 0)))) {
        return status;
    }
    if (((!(is_start))) && ((!((*(sap_ctx)).disabled_mcs13)))) {
        return status;
    }
    if (!(is_mcs13_ch_width(((*(sap_ctx)).ch_params).ch_width))) {
        return status;
    }
    if is_start {
        status = sme_send_unit_test_cmd(((sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context))) as u32), (((10 as i32)) as u32), (((2 as i32)) as u32), (((&raw mut (fixed_mcs))) as *mut u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Set fixed mcs rate failed, session %d\0".as_ptr()) as *const u8), ((b"sap_update_mcs_rate\0".as_ptr()) as *const u8), ((sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context))) as i32));
        } else {
            (*(sap_ctx)).disabled_mcs13 = ((1 as i32)) != 0;
        }
    } else {
        status = sme_send_unit_test_cmd(((sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context))) as u32), (((10 as i32)) as u32), (((2 as i32)) as u32), (((&raw mut (default_mcs))) as *mut u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Set default mcs rate failed, session %d\0".as_ptr()) as *const u8), ((b"sap_update_mcs_rate\0".as_ptr()) as *const u8), ((sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context))) as i32));
        } else {
            (*(sap_ctx)).disabled_mcs13 = ((0 as i32)) != 0;
        }
    }
    return status;
}

// source line 2054
unsafe extern "C" fn sap_goto_stopping(mut sap_ctx: *mut sap_context) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut mac_ctx: *mut mac_context = sap_get_mac_context();
    if (!(!(mac_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC context\0".as_ptr()) as *const u8), ((b"sap_goto_stopping\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    sap_update_mcs_rate(sap_ctx, ((0 as i32)) != 0);
    qdf_mem_zero((((((&raw mut (*(sap_ctx)).sap_bss_cfg)) as *mut start_bss_config)) as *mut core::ffi::c_void), (((688u64)) as u32));
    status = sme_roam_stop_bss(MAC_HANDLE(mac_ctx), sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context)));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Calling sme_roam_stop_bss status = %d\0".as_ptr()) as *const u8), ((b"sap_goto_stopping\0".as_ptr()) as *const u8), status);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 2084
unsafe extern "C" fn sap_goto_init(mut sap_ctx: *mut sap_context) -> u32 {
    let mut qdf_status: u32 = (((16 as i32)) as u32);
    let mut sap_event: sap_sm_event = core::mem::zeroed::<sap_sm_event>();
    (sap_event).event = (((6 as i32)) as u32);
    (sap_event).params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (sap_event).u1 = (0 as u32);
    (sap_event).u2 = (0 as u32);
    qdf_status = sap_fsm(sap_ctx, (((&raw mut (sap_event))) as *mut sap_sm_event));
    return qdf_status;
}

// source line 2128
unsafe extern "C" fn sap_handle_acs_scan_event(mut sap_context: *mut sap_context, mut sap_event: *mut sap_event, mut status: u32) {
}

// source line 2148
unsafe extern "C" fn sap_fill_owe_ie_in_assoc_ind(mut assoc_ind: *mut sap_StationAssocIndication_s, mut sme_assoc_ind: *mut assoc_ind, mut reassoc: bool) -> bool {
    let mut owe_ie_len: u32 = 0 as u32;
    let mut rsn_ie_len: u32 = 0 as u32;
    let mut dh_ie_len: u32 = 0 as u32;
    let mut rsn_ie: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut dh_ie: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut assoc_req_ie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut assoc_req_ie_len: u16 = 0 as u16;
    if reassoc {
        if (((*(assoc_ind)).assocReqLength) < ((((10 as i32)) as u32))) {
            qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid reassoc req\0".as_ptr()) as *const u8), ((b"sap_fill_owe_ie_in_assoc_ind\0".as_ptr()) as *const u8));
            return ((0 as i32)) != 0;
        }
        assoc_req_ie = ((*(assoc_ind)).assocReqPtr).wrapping_offset(((10 as i32)) as isize);
        assoc_req_ie_len = (((((*(assoc_ind)).assocReqLength).wrapping_sub((((10 as i32)) as u32)))) as u16);
    } else {
        if (((*(assoc_ind)).assocReqLength) < ((((4 as i32)) as u32))) {
            qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid assoc req\0".as_ptr()) as *const u8), ((b"sap_fill_owe_ie_in_assoc_ind\0".as_ptr()) as *const u8));
            return ((0 as i32)) != 0;
        }
        assoc_req_ie = ((*(assoc_ind)).assocReqPtr).wrapping_offset(((4 as i32)) as isize);
        assoc_req_ie_len = (((((*(assoc_ind)).assocReqLength).wrapping_sub((((4 as i32)) as u32)))) as u16);
    }
    rsn_ie = wlan_get_ie_ptr_from_eid((((48 as i32)) as u8), ((assoc_req_ie) as *const u8), ((assoc_req_ie_len) as i32));
    if (!(!(rsn_ie).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: RSN IE is not present\0".as_ptr()) as *const u8), ((b"sap_fill_owe_ie_in_assoc_ind\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    rsn_ie_len = (((((((*(rsn_ie).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as u32);
    if ((((rsn_ie_len) < ((((2 as i32)) as u32)))) || (((rsn_ie_len) > ((((138 as i32)) as u32))))) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid RSN IE len %d\0".as_ptr()) as *const u8), ((b"sap_fill_owe_ie_in_assoc_ind\0".as_ptr()) as *const u8), rsn_ie_len);
        return ((0 as i32)) != 0;
    }
    dh_ie = wlan_get_ext_ie_ptr_from_ext_id(((b" \0".as_ptr()) as *const u8), (((1 as i32)) as u8), ((assoc_req_ie) as *const u8), assoc_req_ie_len);
    if (!(!(dh_ie).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DH IE is not present\0".as_ptr()) as *const u8), ((b"sap_fill_owe_ie_in_assoc_ind\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    dh_ie_len = (((((((*(dh_ie).wrapping_offset(((1 as i32)) as isize))) as i32)).wrapping_add((2 as i32)))) as u32);
    if ((((dh_ie_len) < ((((2 as i32)) as u32)))) || (((dh_ie_len) > ((((257 as i32)) as u32))))) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid DH IE len %d\0".as_ptr()) as *const u8), ((b"sap_fill_owe_ie_in_assoc_ind\0".as_ptr()) as *const u8), dh_ie_len);
        return ((0 as i32)) != 0;
    }
    __qdf_trace_noop((((57 as i32)) as u32), ((b"rsn_ie_len = %d, dh_ie_len = %d\0".as_ptr()) as *const u8), rsn_ie_len, dh_ie_len);
    owe_ie_len = ((rsn_ie_len).wrapping_add(dh_ie_len));
    (*(assoc_ind)).owe_ie = ((__qdf_mem_malloc(((owe_ie_len) as u64), ((b"sap_fill_owe_ie_in_assoc_ind\0".as_ptr()) as *const u8), (((2207 as i32)) as u32))) as *mut u8);
    if (!(!((*(assoc_ind)).owe_ie).is_null())) {
        return ((0 as i32)) != 0;
    }
    qdf_mem_copy((((*(assoc_ind)).owe_ie) as *mut core::ffi::c_void), ((rsn_ie) as *const core::ffi::c_void), rsn_ie_len);
    qdf_mem_copy(((((*(assoc_ind)).owe_ie).wrapping_offset((rsn_ie_len) as isize)) as *mut core::ffi::c_void), ((dh_ie) as *const core::ffi::c_void), dh_ie_len);
    (*(assoc_ind)).owe_ie_len = owe_ie_len;
    return ((1 as i32)) != 0;
}

// source line 2229
unsafe extern "C" fn sap_save_owe_pending_assoc_ind(mut sap_ctx: *mut sap_context, mut sme_assoc_ind: *mut assoc_ind) -> bool {
    let mut assoc_ind: *mut owe_assoc_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut owe_assoc_ind);
    let mut status: u32 = 0 as u32;
    assoc_ind = ((__qdf_mem_malloc((24u64), ((b"sap_save_owe_pending_assoc_ind\0".as_ptr()) as *const u8), (((2235 as i32)) as u32))) as *mut owe_assoc_ind);
    if (!(!(assoc_ind).is_null())) {
        return ((0 as i32)) != 0;
    }
    (*(assoc_ind)).assoc_ind = sme_assoc_ind;
    status = qdf_list_insert_back((((&raw mut (*(sap_ctx)).owe_pending_assoc_ind_list)) as *mut qdf_list_s), (((&raw mut (*(assoc_ind)).node)) as *mut list_head));
    if (((0 as u32)) != (status)) {
        __qdf_mem_free(((assoc_ind) as *mut core::ffi::c_void));
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 2249
unsafe extern "C" fn sap_save_ft_pending_assoc_ind(mut sap_ctx: *mut sap_context, mut sme_assoc_ind: *mut assoc_ind) -> bool {
    let mut assoc_ind: *mut ft_assoc_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ft_assoc_ind);
    let mut status: u32 = 0 as u32;
    assoc_ind = ((__qdf_mem_malloc((24u64), ((b"sap_save_ft_pending_assoc_ind\0".as_ptr()) as *const u8), (((2255 as i32)) as u32))) as *mut ft_assoc_ind);
    if (!(!(assoc_ind).is_null())) {
        return ((0 as i32)) != 0;
    }
    (*(assoc_ind)).assoc_ind = sme_assoc_ind;
    status = qdf_list_insert_back((((&raw mut (*(sap_ctx)).ft_pending_assoc_ind_list)) as *mut qdf_list_s), (((&raw mut (*(assoc_ind)).node)) as *mut list_head));
    if (((0 as u32)) != (status)) {
        __qdf_mem_free(((assoc_ind) as *mut core::ffi::c_void));
        return ((0 as i32)) != 0;
    }
    qdf_event_set((((&raw mut (*(sap_ctx)).ft_pending_event)) as *mut qdf_evt));
    return ((1 as i32)) != 0;
}

// source line 2288
unsafe extern "C" fn sap_update_cac_history(mut mac_ctx: *mut mac_context, mut sap_ctx: *mut sap_context, mut event_id: u32) {
    let mut cac_result: *mut prev_cac_result = (((&raw mut (*(sap_ctx)).cac_result)) as *mut prev_cac_result);
    match ((event_id) as i128) {
        0 | 24 | 14 => '__kf_sw_1: {
            if sap_operating_on_dfs(mac_ctx, sap_ctx) {
                qdf_mem_zero(((cac_result) as *mut core::ffi::c_void), (((48u64)) as u32));
                if (!((((*(sap_ctx)).ch_params).mhz_freq_seg0) != 0)) {
                    __qdf_trace_noop((((57 as i32)) as u32), ((b"invalid seq0\0".as_ptr()) as *const u8));
                    return;
                }
                (*(cac_result)).ap_start_time = qdf_get_monotonic_boottime();
                (*(cac_result)).cac_ch_param = (*(sap_ctx)).ch_params;
                __qdf_trace_noop((((57 as i32)) as u32), ((b"ap start(CAC) (%d, %d) bw %d\0".as_ptr()) as *const u8), ((*(cac_result)).cac_ch_param).mhz_freq_seg0, ((*(cac_result)).cac_ch_param).mhz_freq_seg1, ((*(cac_result)).cac_ch_param).ch_width);
            }
            break '__kf_sw_1;
        },
        17 => '__kf_sw_1: {
            qdf_mem_zero(((cac_result) as *mut core::ffi::c_void), (((48u64)) as u32));
            break '__kf_sw_1;
        },
        16 | 1 => '__kf_sw_1: {
            if ((*(cac_result)).ap_start_time) != 0 {
                let mut diff_ms: u64 = 0 as u64;
                (*(cac_result)).ap_end_time = qdf_get_monotonic_boottime();
                diff_ms = qdf_do_div((((*(cac_result)).ap_end_time).wrapping_sub((*(cac_result)).ap_start_time)), (((1000 as i32)) as u32));
                if ((diff_ms) < ((((55000 as i32)) as u64))) {
                    if ((event_id) == ((((1 as i32)) as u32))) {
                        qdf_mem_zero(((cac_result) as *mut core::ffi::c_void), (((48u64)) as u32));
                    }
                    __qdf_trace_noop((((57 as i32)) as u32), ((b"ap cac dur %llu ms\0".as_ptr()) as *const u8), diff_ms);
                    break '__kf_sw_1;
                }
                (*(cac_result)).cac_complete = ((1 as i32)) != 0;
                qdf_mem_copy((((((&raw mut (prev_cac_history))) as *mut prev_cac_result)) as *mut core::ffi::c_void), ((cac_result) as *const core::ffi::c_void), (((48u64)) as u32));
                __qdf_trace_noop((((57 as i32)) as u32), ((b"ap cac saved %llu ms %llu (%d, %d) bw %d\0".as_ptr()) as *const u8), diff_ms, (*(cac_result)).ap_end_time, ((*(cac_result)).cac_ch_param).mhz_freq_seg0, ((*(cac_result)).cac_ch_param).mhz_freq_seg1, ((*(cac_result)).cac_ch_param).ch_width);
                if ((event_id) == ((((1 as i32)) as u32))) {
                    qdf_mem_zero(((cac_result) as *mut core::ffi::c_void), (((48u64)) as u32));
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
}

// source line 2364
unsafe extern "C" fn find_ch_freq_in_radar_hist(mut radar_result: *mut dfs_radar_history, mut count: u32, mut ch_freq: u16) -> bool {
    '__kf_loop_1: while (count) != 0 {
        if (((((*(radar_result)).ch_freq) as i32)) == (((ch_freq) as i32))) {
            return ((1 as i32)) != 0;
        }
        { let __old = radar_result; let __nv = (__old).wrapping_offset(1); radar_result = __nv; __old };
        { let __old = count; let __nv = (__old).wrapping_sub(1); count = __nv; __old };
    }
    return ((0 as i32)) != 0;
}

// source line 2389
unsafe extern "C" fn sap_append_cac_history(mut mac_ctx: *mut mac_context, mut radar_result: *mut dfs_radar_history, mut idx: *mut u32, mut max_elems: u32) {
    let mut cac_result: *mut prev_cac_result = (((&raw mut (prev_cac_history))) as *mut prev_cac_result);
    let mut ch_param: ch_params = (*(cac_result)).cac_ch_param;
    let mut count: u32 = (*(idx));
    if (((!((*(cac_result)).cac_complete))) || ((!(((*(cac_result)).ap_end_time) != 0)))) {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"cac hist empty\0".as_ptr()) as *const u8));
        return;
    }
    if (((ch_param).ch_width) <= ((0 as u32))) {
        if (((((((wlan_reg_is_dfs_for_freq((*(mac_ctx)).pdev, (ch_param).mhz_freq_seg0)) as i32)) != 0) && ((!(find_ch_freq_in_radar_hist(radar_result, count, (((ch_param).mhz_freq_seg0) as u16))))))) && ((((*(idx))) < (max_elems)))) {
            ((*(radar_result).wrapping_offset(((*(idx))) as isize))).ch_freq = (((ch_param).mhz_freq_seg0) as u16);
            ((*(radar_result).wrapping_offset(((*(idx))) as isize))).time = (*(cac_result)).ap_end_time;
            ((*(radar_result).wrapping_offset(((*(idx))) as isize))).radar_found = ((0 as i32)) != 0;
            __qdf_trace_noop((((57 as i32)) as u32), ((b"radar hist[%d] freq %d time %llu no radar\0".as_ptr()) as *const u8), (*(idx)), (ch_param).mhz_freq_seg0, (*(cac_result)).ap_end_time);
            { let __lp = (idx) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
    } else {
        let mut chan_cfreq: u16 = 0 as u16;
        let mut state: u32 = 0 as u32;
        let mut bonded_chan_ptr: *const bonded_channel_freq = (core::ptr::null_mut::<core::ffi::c_void>() as *const bonded_channel_freq);
        state = wlan_reg_get_5g_bonded_channel_and_state_for_pwrmode((*(mac_ctx)).pdev, (((ch_param).mhz_freq_seg0) as u16), (ch_param).ch_width, (((&raw mut (bonded_chan_ptr))) as *mut *const bonded_channel_freq), (0 as i32), (0 as u16));
        if (((!(!(bonded_chan_ptr).is_null()))) || (((state) == ((((4 as i32)) as u32))))) {
            __qdf_trace_noop((((57 as i32)) as u32), ((b"invalid freq %d\0".as_ptr()) as *const u8), (ch_param).mhz_freq_seg0);
            return;
        }
        chan_cfreq = (*(bonded_chan_ptr)).start_freq;
        '__kf_loop_1: while ((((chan_cfreq) as i32)) <= ((((*(bonded_chan_ptr)).end_freq) as i32))) {
            state = wlan_reg_get_channel_state_for_pwrmode((*(mac_ctx)).pdev, ((chan_cfreq) as u32), (0 as i32));
            if ((state) == ((((4 as i32)) as u32))) {
                __qdf_trace_noop((((57 as i32)) as u32), ((b"invalid ch freq %d\0".as_ptr()) as *const u8), ((chan_cfreq) as i32));
                chan_cfreq = ((((((chan_cfreq) as i32)).wrapping_add((20 as i32)))) as u16);
                continue '__kf_loop_1;
            }
            if (((((((wlan_reg_is_dfs_for_freq((*(mac_ctx)).pdev, ((chan_cfreq) as u32))) as i32)) != 0) && ((!(find_ch_freq_in_radar_hist(radar_result, count, chan_cfreq)))))) && ((((*(idx))) < (max_elems)))) {
                ((*(radar_result).wrapping_offset(((*(idx))) as isize))).ch_freq = chan_cfreq;
                ((*(radar_result).wrapping_offset(((*(idx))) as isize))).time = (*(cac_result)).ap_end_time;
                ((*(radar_result).wrapping_offset(((*(idx))) as isize))).radar_found = ((0 as i32)) != 0;
                __qdf_trace_noop((((57 as i32)) as u32), ((b"radar hist[%d] freq %d time %llu no radar\0".as_ptr()) as *const u8), (*(idx)), ((chan_cfreq) as i32), (*(cac_result)).ap_end_time);
                { let __lp = (idx) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
            chan_cfreq = ((((((chan_cfreq) as i32)).wrapping_add((20 as i32)))) as u16);
        }
    }
}

// source line 2461
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_query_radar_history(mut mac_handle: *mut opaque_mac_handle, mut radar_history: *mut *mut dfs_radar_history, mut count: *mut u32) -> u32 {
    let mut mac_ctx: *mut mac_context = MAC_CONTEXT(mac_handle);
    let mut nol_info: *mut dfsreq_nolinfo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfsreq_nolinfo);
    let mut i: u32 = 0 as u32;
    let mut hist_count: u32 = 0 as u32;
    let mut radar_result: *mut dfs_radar_history = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dfs_radar_history);
    nol_info = ((__qdf_mem_malloc((616u64), ((b"wlansap_query_radar_history\0".as_ptr()) as *const u8), (((2471 as i32)) as u32))) as *mut dfsreq_nolinfo);
    if (!(!(nol_info).is_null())) {
        return (((2 as i32)) as u32);
    }
    ucfg_dfs_getnol((*(mac_ctx)).pdev, ((nol_info) as *mut core::ffi::c_void));
    hist_count = (((*(nol_info)).dfs_ch_nchans).wrapping_add((((8 as i32)) as u32)));
    radar_result = ((__qdf_mem_malloc((((16u64)).wrapping_mul(((hist_count) as u64))), ((b"wlansap_query_radar_history\0".as_ptr()) as *const u8), (((2479 as i32)) as u32))) as *mut dfs_radar_history);
    if (!(!(radar_result).is_null())) {
        __qdf_mem_free(((nol_info) as *mut core::ffi::c_void));
        return (((2 as i32)) as u32);
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) < ((*(nol_info)).dfs_ch_nchans))) && (((i) < ((((25 as i32)) as u32)))))) { break '__kf_loop_1; }
            ((*(radar_result).wrapping_offset((i) as isize))).ch_freq = ((*((((&raw mut (*(nol_info)).dfs_nol)) as *mut dfsreq_nolelem)).wrapping_offset((i) as isize))).nol_freq;
            ((*(radar_result).wrapping_offset((i) as isize))).time = ((*((((&raw mut (*(nol_info)).dfs_nol)) as *mut dfsreq_nolelem)).wrapping_offset((i) as isize))).nol_start_us;
            ((*(radar_result).wrapping_offset((i) as isize))).radar_found = ((1 as i32)) != 0;
            __qdf_trace_noop((((57 as i32)) as u32), ((b"radar hist[%d] freq %d time %llu radar\0".as_ptr()) as *const u8), i, ((((*((((&raw mut (*(nol_info)).dfs_nol)) as *mut dfsreq_nolelem)).wrapping_offset((i) as isize))).nol_freq) as i32), ((*((((&raw mut (*(nol_info)).dfs_nol)) as *mut dfsreq_nolelem)).wrapping_offset((i) as isize))).nol_start_us);
        }
    }
    sap_append_cac_history(mac_ctx, radar_result, (((&raw mut (i))) as *mut u32), hist_count);
    __qdf_trace_noop((((57 as i32)) as u32), ((b"hist count %d cur %llu\0".as_ptr()) as *const u8), i, qdf_get_monotonic_boottime());
    (*(radar_history)) = radar_result;
    (*(count)) = i;
    __qdf_mem_free(((nol_info) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 2514
#[inline(always)]
unsafe extern "C" fn sap_check_peer_for_peer_null_mldaddr(mut peer: *mut wlan_objmgr_peer) -> bool {
    if qdf_is_macaddr_zero((((((((&raw mut (*(peer)).mldaddr)) as *mut u8)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
        return ((1 as i32)) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 2530
unsafe extern "C" fn sap_populate_peer_assoc_info(mut mac_ctx: *mut mac_context, mut csr_roaminfo: *mut csr_roam_info, mut sap_ap_event: *mut sap_event) -> u32 {
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut reassoc_complete: *mut sap_StationAssocReassocCompleteEvent_s = (((&raw mut ((*(sap_ap_event)).sapevt).sapStationAssocReassocCompleteEvent)) as *mut sap_StationAssocReassocCompleteEvent_s);
    peer = wlan_objmgr_get_peer_by_mac((*(mac_ctx)).psoc, (((&raw mut ((*(csr_roaminfo)).peerMac).bytes)) as *mut u8), (((7 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer object not found\0".as_ptr()) as *const u8), ((b"sap_populate_peer_assoc_info\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    __qdf_trace_noop((((57 as i32)) as u32), ((b"mlo peer assoc:%d\0".as_ptr()) as *const u8), ((wlan_peer_mlme_is_assoc_peer(peer)) as i32));
    if (((((sap_check_peer_for_peer_null_mldaddr(peer)) as i32)) != 0) || ((((wlan_peer_mlme_is_assoc_peer(peer)) as i32)) != 0)) {
        if (((*(csr_roaminfo)).assocReqLength) < ((((4 as i32)) as u32))) {
            qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid assoc request length:%d\0".as_ptr()) as *const u8), ((b"sap_populate_peer_assoc_info\0".as_ptr()) as *const u8), (*(csr_roaminfo)).assocReqLength);
            wlan_objmgr_peer_release_ref(peer, (((7 as i32)) as u32));
            return (((4 as i32)) as u32);
        }
        (*(reassoc_complete)).ies_len = (((*(csr_roaminfo)).assocReqLength).wrapping_sub((((4 as i32)) as u32)));
        (*(reassoc_complete)).ies = ((*(csr_roaminfo)).assocReqPtr).wrapping_offset(((4 as i32)) as isize);
        if (*(csr_roaminfo)).fReassocReq {
            { let __lp = ((&raw mut (*(reassoc_complete)).ies_len)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub((((6 as i32)) as u32)); *__lp = __nv; __nv };
            { let __lp = ((&raw mut (*(reassoc_complete)).ies)) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset(((6 as i32)) as isize); *__lp = __nv; __nv };
        }
    }
    if ((*(csr_roaminfo)).addIELen) != 0 {
        if !(wlan_get_vendor_ie_ptr_from_oui(((b"Po\xef\xbf\xbd\t\0".as_ptr()) as *const u8), (((4 as i32)) as u8), (((*(csr_roaminfo)).paddIE) as *const u8), (((*(csr_roaminfo)).addIELen) as u16))).is_null() {
            (*(reassoc_complete)).staType = (((2 as i32)) as u32);
        } else {
            (*(reassoc_complete)).staType = (((1 as i32)) as u32);
        }
    }
    wlan_objmgr_peer_release_ref(peer, (((7 as i32)) as u32));
    return (0 as u32);
}

// source line 2586
unsafe extern "C" fn sap_reassoc_mld_copy(mut csr_roaminfo: *mut csr_roam_info, mut reassoc_complete: *mut sap_StationAssocReassocCompleteEvent_s) {
    qdf_copy_macaddr((((&raw mut (*(reassoc_complete)).sta_mld)) as *mut qdf_mac_addr), (((((&raw mut (*(csr_roaminfo)).peer_mld)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
    __qdf_trace_noop((((57 as i32)) as u32), ((b"reassoc_complete->staMld: %pM\0".as_ptr()) as *const u8), (((&raw mut ((*(reassoc_complete)).sta_mld).bytes)) as *mut u8));
}

// source line 2613
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sap_signal_hdd_event(mut sap_ctx: *mut sap_context, mut csr_roaminfo: *mut csr_roam_info, mut sap_hddevent: u32, mut context: *mut core::ffi::c_void) -> u32 {
    let mut qdf_status: u32 = (0 as u32);
    let mut sap_ap_event: *mut sap_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_event);
    let mut mac_ctx: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut chaninfo: *mut oem_channel_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut oem_channel_info);
    let mut assoc_ind: *mut sap_StationAssocIndication_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_StationAssocIndication_s);
    let mut bss_complete: *mut sap_StartBssCompleteEvent_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_StartBssCompleteEvent_s);
    let mut acs_selected: *mut sap_ch_selected_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_ch_selected_s);
    let mut reassoc_complete: *mut sap_StationAssocReassocCompleteEvent_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_StationAssocReassocCompleteEvent_s);
    let mut disassoc_comp: *mut sap_StationDisassocCompleteEvent_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_StationDisassocCompleteEvent_s);
    let mut key_complete: *mut sap_StationSetKeyCompleteEvent_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_StationSetKeyCompleteEvent_s);
    let mut mic_failure: *mut sap_StationMICFailureEvent_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_StationMICFailureEvent_s);
    let mut ch_switch_started_notify: *mut ch_switch_started_notify = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ch_switch_started_notify);
    if (!(((*(sap_ctx)).sap_event_cb).is_some())) {
        return (((16 as i32)) as u32);
    }
    mac_ctx = sap_get_mac_context();
    if (!(!(mac_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC context\0".as_ptr()) as *const u8), ((b"sap_signal_hdd_event\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    sap_ap_event = ((__qdf_mem_malloc((536u64), ((b"sap_signal_hdd_event\0".as_ptr()) as *const u8), (((2640 as i32)) as u32))) as *mut sap_event);
    if (!(!(sap_ap_event).is_null())) {
        return (((2 as i32)) as u32);
    }
    __qdf_trace_noop((((57 as i32)) as u32), ((b"Vdev %d: %s(%d)\0".as_ptr()) as *const u8), (((*(sap_ctx)).vdev_id) as i32), sap_hdd_event_to_string(sap_hddevent), sap_hddevent);
    match ((sap_hddevent) as i128) {
        2 => '__kf_sw_1: {
            if (!(!(csr_roaminfo).is_null())) {
                __qdf_trace_noop((((57 as i32)) as u32), ((b"Invalid CSR Roam Info\0".as_ptr()) as *const u8));
                __qdf_mem_free(((sap_ap_event) as *mut core::ffi::c_void));
                return (((4 as i32)) as u32);
            }
            (*(sap_ap_event)).sapHddEventCode = (((2 as i32)) as u32);
            assoc_ind = (((&raw mut ((*(sap_ap_event)).sapevt).sapAssocIndication)) as *mut sap_StationAssocIndication_s);
            qdf_copy_macaddr((((&raw mut (*(assoc_ind)).staMac)) as *mut qdf_mac_addr), (((((&raw mut (*(csr_roaminfo)).peerMac)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
            (*(assoc_ind)).staId = (*(csr_roaminfo)).staId;
            (*(assoc_ind)).status = (0 as u8);
            (*(assoc_ind)).assocReqLength = (*(csr_roaminfo)).assocReqLength;
            (*(assoc_ind)).assocReqPtr = (*(csr_roaminfo)).assocReqPtr;
            (*(assoc_ind)).fWmmEnabled = (*(csr_roaminfo)).wmmEnabledSta;
            (*(assoc_ind)).ecsa_capable = (*(csr_roaminfo)).ecsa_capable;
            if !((*(csr_roaminfo)).owe_pending_assoc_ind).is_null() {
                if (!(sap_fill_owe_ie_in_assoc_ind(assoc_ind, (*(csr_roaminfo)).owe_pending_assoc_ind, (*(csr_roaminfo)).fReassocReq))) {
                    qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to fill OWE IE\0".as_ptr()) as *const u8), ((b"sap_signal_hdd_event\0".as_ptr()) as *const u8));
                    if !((*((*(csr_roaminfo)).owe_pending_assoc_ind)).assocReqPtr).is_null() {
                        __qdf_mem_free((((*((*(csr_roaminfo)).owe_pending_assoc_ind)).assocReqPtr) as *mut core::ffi::c_void));
                    }
                    __qdf_mem_free((((*(csr_roaminfo)).owe_pending_assoc_ind) as *mut core::ffi::c_void));
                    (*(csr_roaminfo)).owe_pending_assoc_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut assoc_ind);
                    __qdf_mem_free(((sap_ap_event) as *mut core::ffi::c_void));
                    return (((4 as i32)) as u32);
                }
                if (!(sap_save_owe_pending_assoc_ind(sap_ctx, (*(csr_roaminfo)).owe_pending_assoc_ind))) {
                    qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to save assoc ind\0".as_ptr()) as *const u8), ((b"sap_signal_hdd_event\0".as_ptr()) as *const u8));
                    if !((*((*(csr_roaminfo)).owe_pending_assoc_ind)).assocReqPtr).is_null() {
                        __qdf_mem_free((((*((*(csr_roaminfo)).owe_pending_assoc_ind)).assocReqPtr) as *mut core::ffi::c_void));
                    }
                    __qdf_mem_free((((*(csr_roaminfo)).owe_pending_assoc_ind) as *mut core::ffi::c_void));
                    (*(csr_roaminfo)).owe_pending_assoc_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut assoc_ind);
                    __qdf_mem_free(((sap_ap_event) as *mut core::ffi::c_void));
                    return (((4 as i32)) as u32);
                }
                (*(csr_roaminfo)).owe_pending_assoc_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut assoc_ind);
            }
            if !((*(csr_roaminfo)).ft_pending_assoc_ind).is_null() {
                if (!(sap_save_ft_pending_assoc_ind(sap_ctx, (*(csr_roaminfo)).ft_pending_assoc_ind))) {
                    qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to save ft assoc ind\0".as_ptr()) as *const u8), ((b"sap_signal_hdd_event\0".as_ptr()) as *const u8));
                    if !((*((*(csr_roaminfo)).ft_pending_assoc_ind)).assocReqPtr).is_null() {
                        __qdf_mem_free((((*((*(csr_roaminfo)).ft_pending_assoc_ind)).assocReqPtr) as *mut core::ffi::c_void));
                    }
                    __qdf_mem_free((((*(csr_roaminfo)).ft_pending_assoc_ind) as *mut core::ffi::c_void));
                    (*(csr_roaminfo)).ft_pending_assoc_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut assoc_ind);
                    __qdf_mem_free(((sap_ap_event) as *mut core::ffi::c_void));
                    return (((4 as i32)) as u32);
                }
                (*(csr_roaminfo)).ft_pending_assoc_ind = (core::ptr::null_mut::<core::ffi::c_void>() as *mut assoc_ind);
            }
            break '__kf_sw_1;
        },
        0 => '__kf_sw_1: {
            (*(sap_ap_event)).sapHddEventCode = (0 as u32);
            bss_complete = (((&raw mut ((*(sap_ap_event)).sapevt).sapStartBssCompleteEvent)) as *mut sap_StartBssCompleteEvent_s);
            (*(bss_complete)).sessionId = sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context));
            if (((((*(bss_complete)).sessionId) as i32)) == ((255 as i32))) {
                qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid sessionId\0".as_ptr()) as *const u8), ((b"sap_signal_hdd_event\0".as_ptr()) as *const u8));
                __qdf_mem_free(((sap_ap_event) as *mut core::ffi::c_void));
                return (((4 as i32)) as u32);
            }
            (*(bss_complete)).status = ((((context) as u32)) as u8);
            (*(bss_complete)).staId = (((*(sap_ctx)).sap_sta_id) as u16);
            (*(bss_complete)).operating_chan_freq = (*(sap_ctx)).chan_freq;
            (*(bss_complete)).ch_width = ((*(sap_ctx)).ch_params).ch_width;
            if (((0 as i32)) == ((((*(bss_complete)).status) as i32))) {
                sap_update_cac_history(mac_ctx, sap_ctx, sap_hddevent);
                sap_update_mcs_rate(sap_ctx, ((1 as i32)) != 0);
            }
            break '__kf_sw_1;
        },
        14 | 15 | 16 | 17 | 18 => '__kf_sw_1: {
            (*(sap_ap_event)).sapHddEventCode = sap_hddevent;
            (((*(sap_ap_event)).sapevt).sapStopBssCompleteEvent).status = ((((context) as u32)) as u8);
            sap_update_cac_history(mac_ctx, sap_ctx, sap_hddevent);
            break '__kf_sw_1;
        },
        20 => '__kf_sw_1: {
            sap_handle_acs_scan_event(sap_ctx, sap_ap_event, ((context) as u32));
            break '__kf_sw_1;
        },
        21 => '__kf_sw_1: {
            (*(sap_ap_event)).sapHddEventCode = sap_hddevent;
            acs_selected = (((&raw mut ((*(sap_ap_event)).sapevt).sap_ch_selected)) as *mut sap_ch_selected_s);
            if (((0 as u32)) == (((context) as u32))) {
                (*(acs_selected)).pri_ch_freq = (*((*(sap_ctx)).acs_cfg)).pri_ch_freq;
                (*(acs_selected)).ht_sec_ch_freq = (*((*(sap_ctx)).acs_cfg)).ht_sec_ch_freq;
                (*(acs_selected)).ch_width = (*((*(sap_ctx)).acs_cfg)).ch_width;
                (*(acs_selected)).vht_seg0_center_ch_freq = (((*((*(sap_ctx)).acs_cfg)).vht_seg0_center_ch_freq) as u16);
                (*(acs_selected)).vht_seg1_center_ch_freq = (((*((*(sap_ctx)).acs_cfg)).vht_seg1_center_ch_freq) as u16);
            } else {
                if (((((1 as i32)) as u32)) == (((context) as u32))) {
                    (*(acs_selected)).pri_ch_freq = (0 as u32);
                }
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (*(sap_ap_event)).sapHddEventCode = (((1 as i32)) as u32);
            (((*(sap_ap_event)).sapevt).sapStopBssCompleteEvent).status = ((((context) as u32)) as u8);
            break '__kf_sw_1;
        },
        3 | 4 => '__kf_sw_1: {
            if (!(!(csr_roaminfo).is_null())) {
                qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid CSR Roam Info\0".as_ptr()) as *const u8), ((b"sap_signal_hdd_event\0".as_ptr()) as *const u8));
                __qdf_mem_free(((sap_ap_event) as *mut core::ffi::c_void));
                return (((4 as i32)) as u32);
            }
            if (((*(sap_ctx)).fsm_state) == ((((3 as i32)) as u32))) {
                qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SAP is stopping, not able to handle any incoming (re)assoc req\0".as_ptr()) as *const u8), ((b"sap_signal_hdd_event\0".as_ptr()) as *const u8));
                __qdf_mem_free(((sap_ap_event) as *mut core::ffi::c_void));
                return (((10 as i32)) as u32);
            }
            qdf_status = sap_populate_peer_assoc_info(mac_ctx, csr_roaminfo, sap_ap_event);
            if (((0 as u32)) != (qdf_status)) {
                __qdf_mem_free(((sap_ap_event) as *mut core::ffi::c_void));
                return (((4 as i32)) as u32);
            }
            reassoc_complete = (((&raw mut ((*(sap_ap_event)).sapevt).sapStationAssocReassocCompleteEvent)) as *mut sap_StationAssocReassocCompleteEvent_s);
            if (*(csr_roaminfo)).fReassocReq {
                (*(sap_ap_event)).sapHddEventCode = (((4 as i32)) as u32);
            } else {
                (*(sap_ap_event)).sapHddEventCode = (((3 as i32)) as u32);
            }
            qdf_copy_macaddr((((&raw mut (*(reassoc_complete)).staMac)) as *mut qdf_mac_addr), (((((&raw mut (*(csr_roaminfo)).peerMac)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
            sap_reassoc_mld_copy(csr_roaminfo, reassoc_complete);
            (*(reassoc_complete)).staId = (*(csr_roaminfo)).staId;
            (*(reassoc_complete)).status_code = (*(csr_roaminfo)).status_code;
            chaninfo = (((&raw mut (*(reassoc_complete)).chan_info)) as *mut oem_channel_info);
            (*(chaninfo)).mhz = ((*(csr_roaminfo)).chan_info).mhz;
            (*(chaninfo)).info = ((*(csr_roaminfo)).chan_info).info;
            (*(chaninfo)).band_center_freq1 = ((*(csr_roaminfo)).chan_info).band_center_freq1;
            (*(chaninfo)).band_center_freq2 = ((*(csr_roaminfo)).chan_info).band_center_freq2;
            (*(chaninfo)).reg_info_1 = ((*(csr_roaminfo)).chan_info).reg_info_1;
            (*(chaninfo)).reg_info_2 = ((*(csr_roaminfo)).chan_info).reg_info_2;
            (*(chaninfo)).nss = ((*(csr_roaminfo)).chan_info).nss;
            (*(chaninfo)).rate_flags = ((*(csr_roaminfo)).chan_info).rate_flags;
            (*(reassoc_complete)).wmmEnabled = (*(csr_roaminfo)).wmmEnabledSta;
            (*(reassoc_complete)).status = ((((context) as u32)) as u8);
            (*(reassoc_complete)).timingMeasCap = (*(csr_roaminfo)).timingMeasCap;
            (*(reassoc_complete)).ampdu = (*(csr_roaminfo)).ampdu;
            (*(reassoc_complete)).sgi_enable = (*(csr_roaminfo)).sgi_enable;
            (*(reassoc_complete)).tx_stbc = (*(csr_roaminfo)).tx_stbc;
            (*(reassoc_complete)).rx_stbc = (*(csr_roaminfo)).rx_stbc;
            (*(reassoc_complete)).ch_width = (*(csr_roaminfo)).ch_width;
            (*(reassoc_complete)).mode = (*(csr_roaminfo)).mode;
            (*(reassoc_complete)).max_supp_idx = (*(csr_roaminfo)).max_supp_idx;
            (*(reassoc_complete)).max_ext_idx = (*(csr_roaminfo)).max_ext_idx;
            (*(reassoc_complete)).max_mcs_idx = (*(csr_roaminfo)).max_mcs_idx;
            (*(reassoc_complete)).max_real_mcs_idx = (*(csr_roaminfo)).max_real_mcs_idx;
            (*(reassoc_complete)).rx_mcs_map = (*(csr_roaminfo)).rx_mcs_map;
            (*(reassoc_complete)).tx_mcs_map = (*(csr_roaminfo)).tx_mcs_map;
            (*(reassoc_complete)).ecsa_capable = (*(csr_roaminfo)).ecsa_capable;
            (*(reassoc_complete)).ext_cap = (*(csr_roaminfo)).ext_cap;
            (*(reassoc_complete)).supported_band = (*(csr_roaminfo)).supported_band;
            if (((*(csr_roaminfo)).ht_caps).present) != 0 {
                (*(reassoc_complete)).ht_caps = (*(csr_roaminfo)).ht_caps;
            }
            if (((*(csr_roaminfo)).vht_caps).present) != 0 {
                (*(reassoc_complete)).vht_caps = (*(csr_roaminfo)).vht_caps;
            }
            (*(reassoc_complete)).he_caps_present = (*(csr_roaminfo)).he_caps_present;
            (*(reassoc_complete)).eht_caps_present = (*(csr_roaminfo)).eht_caps_present;
            (*(reassoc_complete)).capability_info = (*(csr_roaminfo)).capability_info;
            (*(reassoc_complete)).is_fils_connection = (*(csr_roaminfo)).is_fils_connection;
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            if (!(!(csr_roaminfo).is_null())) {
                __qdf_trace_noop((((57 as i32)) as u32), ((b"Invalid CSR Roam Info\0".as_ptr()) as *const u8));
                __qdf_mem_free(((sap_ap_event) as *mut core::ffi::c_void));
                return (((4 as i32)) as u32);
            }
            (*(sap_ap_event)).sapHddEventCode = (((5 as i32)) as u32);
            disassoc_comp = (((&raw mut ((*(sap_ap_event)).sapevt).sapStationDisassocCompleteEvent)) as *mut sap_StationDisassocCompleteEvent_s);
            qdf_copy_macaddr((((&raw mut (*(disassoc_comp)).staMac)) as *mut qdf_mac_addr), (((((&raw mut (*(csr_roaminfo)).peerMac)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
            (*(disassoc_comp)).staId = (*(csr_roaminfo)).staId;
            if (((*(csr_roaminfo)).reasonCode) == ((((2 as i32)) as u32))) {
                (*(disassoc_comp)).reason = (((65537 as i32)) as u32);
            } else {
                (*(disassoc_comp)).reason = (((65536 as i32)) as u32);
            }
            (*(disassoc_comp)).status_code = (*(csr_roaminfo)).status_code;
            (*(disassoc_comp)).status = ((((context) as u32)) as u8);
            (*(disassoc_comp)).rssi = (*(csr_roaminfo)).rssi;
            (*(disassoc_comp)).rx_rate = (*(csr_roaminfo)).rx_rate;
            (*(disassoc_comp)).tx_rate = (*(csr_roaminfo)).tx_rate;
            (*(disassoc_comp)).rx_mc_bc_cnt = (*(csr_roaminfo)).rx_mc_bc_cnt;
            (*(disassoc_comp)).rx_retry_cnt = (*(csr_roaminfo)).rx_retry_cnt;
            (*(disassoc_comp)).reason_code = (((*(csr_roaminfo)).disassoc_reason) as u32);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            if (!(!(csr_roaminfo).is_null())) {
                __qdf_trace_noop((((57 as i32)) as u32), ((b"Invalid CSR Roam Info\0".as_ptr()) as *const u8));
                __qdf_mem_free(((sap_ap_event) as *mut core::ffi::c_void));
                return (((4 as i32)) as u32);
            }
            (*(sap_ap_event)).sapHddEventCode = (((6 as i32)) as u32);
            key_complete = (((&raw mut ((*(sap_ap_event)).sapevt).sapStationSetKeyCompleteEvent)) as *mut sap_StationSetKeyCompleteEvent_s);
            (*(key_complete)).status = ((((context) as u32)) as u8);
            qdf_copy_macaddr((((&raw mut (*(key_complete)).peerMacAddr)) as *mut qdf_mac_addr), (((((&raw mut (*(csr_roaminfo)).peerMac)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            if (!(!(csr_roaminfo).is_null())) {
                __qdf_trace_noop((((57 as i32)) as u32), ((b"Invalid CSR Roam Info\0".as_ptr()) as *const u8));
                __qdf_mem_free(((sap_ap_event) as *mut core::ffi::c_void));
                return (((4 as i32)) as u32);
            }
            (*(sap_ap_event)).sapHddEventCode = (((7 as i32)) as u32);
            mic_failure = (((&raw mut ((*(sap_ap_event)).sapevt).sapStationMICFailureEvent)) as *mut sap_StationMICFailureEvent_s);
            qdf_mem_copy((((((&raw mut (*(mic_failure)).srcMacAddr)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), (((((&raw mut (*(((*(csr_roaminfo)).u).pMICFailureInfo)).srcMacAddr)) as *mut u8)) as *const core::ffi::c_void), (((6u64)) as u32));
            qdf_mem_copy((((((&raw mut ((*(mic_failure)).staMac).bytes)) as *mut [u8; 6])) as *mut core::ffi::c_void), (((((&raw mut (*(((*(csr_roaminfo)).u).pMICFailureInfo)).taMacAddr)) as *mut u8)) as *const core::ffi::c_void), (((6u64)) as u32));
            qdf_mem_copy((((((&raw mut ((*(mic_failure)).dstMacAddr).bytes)) as *mut [u8; 6])) as *mut core::ffi::c_void), (((((&raw mut (*(((*(csr_roaminfo)).u).pMICFailureInfo)).dstMacAddr)) as *mut u8)) as *const core::ffi::c_void), (((6u64)) as u32));
            (*(mic_failure)).multicast = (*(((*(csr_roaminfo)).u).pMICFailureInfo)).multicast;
            (*(mic_failure)).IV1 = (*(((*(csr_roaminfo)).u).pMICFailureInfo)).IV1;
            (*(mic_failure)).keyId = (*(((*(csr_roaminfo)).u).pMICFailureInfo)).keyId;
            qdf_mem_copy((((((&raw mut (*(mic_failure)).TSC)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(((*(csr_roaminfo)).u).pMICFailureInfo)).TSC)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            break '__kf_sw_1;
        },
        8 => '__kf_sw_1: {
            if (!(!(csr_roaminfo).is_null())) {
                __qdf_trace_noop((((57 as i32)) as u32), ((b"Invalid CSR Roam Info\0".as_ptr()) as *const u8));
                __qdf_mem_free(((sap_ap_event) as *mut core::ffi::c_void));
                return (((4 as i32)) as u32);
            }
            (*(sap_ap_event)).sapHddEventCode = (((8 as i32)) as u32);
            qdf_mem_copy((((((&raw mut (((*(sap_ap_event)).sapevt).sapPBCProbeReqEvent).WPSPBCProbeReq)) as *mut sSirWPSPBCProbeReq)) as *mut core::ffi::c_void), ((((*(csr_roaminfo)).u).pWPSPBCProbeReq) as *const core::ffi::c_void), (((520u64)) as u32));
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            (*(sap_ap_event)).sapHddEventCode = (((9 as i32)) as u32);
            (((*(sap_ap_event)).sapevt).sapActionCnf).actionSendSuccess = ((context) as u32);
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            (*(sap_ap_event)).sapHddEventCode = (((10 as i32)) as u32);
            (((*(sap_ap_event)).sapevt).sapActionCnf).actionSendSuccess = ((context) as u32);
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            (*(sap_ap_event)).sapHddEventCode = (((11 as i32)) as u32);
            qdf_mem_copy((((((&raw mut ((((*(sap_ap_event)).sapevt).sapUnknownSTAJoin).macaddr).bytes)) as *mut u8)) as *mut core::ffi::c_void), ((context) as *const core::ffi::c_void), (((6 as i32)) as u32));
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            if (!(!(csr_roaminfo).is_null())) {
                __qdf_trace_noop((((57 as i32)) as u32), ((b"Invalid CSR Roam Info\0".as_ptr()) as *const u8));
                __qdf_mem_free(((sap_ap_event) as *mut core::ffi::c_void));
                return (((4 as i32)) as u32);
            }
            (*(sap_ap_event)).sapHddEventCode = (((12 as i32)) as u32);
            qdf_copy_macaddr((((&raw mut (((*(sap_ap_event)).sapevt).sapMaxAssocExceeded).macaddr)) as *mut qdf_mac_addr), (((((&raw mut (*(csr_roaminfo)).peerMac)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            (*((*(sap_ctx)).acs_cfg)).pri_ch_freq = (*(sap_ctx)).chan_freq;
            (*((*(sap_ctx)).acs_cfg)).ch_width = ((((*(sap_ctx)).ch_params).ch_width) as u16);
            sap_config_acs_result(MAC_HANDLE(mac_ctx), sap_ctx, (*(sap_ctx)).sec_ch_freq);
            (*(sap_ap_event)).sapHddEventCode = (((13 as i32)) as u32);
            acs_selected = (((&raw mut ((*(sap_ap_event)).sapevt).sap_ch_selected)) as *mut sap_ch_selected_s);
            (*(acs_selected)).pri_ch_freq = (*(sap_ctx)).chan_freq;
            (*(acs_selected)).ht_sec_ch_freq = (*(sap_ctx)).sec_ch_freq;
            (*(acs_selected)).ch_width = (*((*(sap_ctx)).acs_cfg)).ch_width;
            (*(acs_selected)).vht_seg0_center_ch_freq = (((*((*(sap_ctx)).acs_cfg)).vht_seg0_center_ch_freq) as u16);
            (*(acs_selected)).vht_seg1_center_ch_freq = (((*((*(sap_ctx)).acs_cfg)).vht_seg1_center_ch_freq) as u16);
            break '__kf_sw_1;
        },
        22 => '__kf_sw_1: {
            if (!(!(csr_roaminfo).is_null())) {
                __qdf_trace_noop((((57 as i32)) as u32), ((b"Invalid CSR Roam Info\0".as_ptr()) as *const u8));
                __qdf_mem_free(((sap_ap_event) as *mut core::ffi::c_void));
                return (((4 as i32)) as u32);
            }
            (*(sap_ap_event)).sapHddEventCode = (((22 as i32)) as u32);
            (((*(sap_ap_event)).sapevt).sap_chan_cng_ind).new_chan_freq = (*(csr_roaminfo)).target_chan_freq;
            break '__kf_sw_1;
        },
        23 => '__kf_sw_1: {
            (*(sap_ap_event)).sapHddEventCode = (((23 as i32)) as u32);
            break '__kf_sw_1;
        },
        19 => '__kf_sw_1: {
            (*(sap_ap_event)).sapHddEventCode = (((19 as i32)) as u32);
            __qdf_trace_noop((((57 as i32)) as u32), ((b"stopping vdev %d, bssid %pM freq %d\0".as_ptr()) as *const u8), (((*(sap_ctx)).vdev_id) as i32), (((&raw mut (*(sap_ctx)).self_mac_addr)) as *mut u8), (*(sap_ctx)).chan_freq);
            break '__kf_sw_1;
        },
        24 => '__kf_sw_1: {
            (*(sap_ap_event)).sapHddEventCode = (((24 as i32)) as u32);
            (((*(sap_ap_event)).sapevt).sap_chan_cng_rsp).ch_change_rsp_status = ((context) as u32);
            acs_selected = (((&raw mut (((*(sap_ap_event)).sapevt).sap_chan_cng_rsp).sap_ch_selected)) as *mut sap_ch_selected_s);
            (*(acs_selected)).pri_ch_freq = (*(sap_ctx)).chan_freq;
            (*(acs_selected)).ht_sec_ch_freq = (*(sap_ctx)).sec_ch_freq;
            (*(acs_selected)).ch_width = ((((*(sap_ctx)).ch_params).ch_width) as u16);
            (*(acs_selected)).vht_seg0_center_ch_freq = ((((*(sap_ctx)).ch_params).mhz_freq_seg0) as u16);
            (*(acs_selected)).vht_seg1_center_ch_freq = ((((*(sap_ctx)).ch_params).mhz_freq_seg1) as u16);
            sap_update_cac_history(mac_ctx, sap_ctx, sap_hddevent);
            break '__kf_sw_1;
        },
        25 => '__kf_sw_1: {
            if (!(!(csr_roaminfo).is_null())) {
                __qdf_trace_noop((((57 as i32)) as u32), ((b"Invalid CSR Roam Info\0".as_ptr()) as *const u8));
                __qdf_mem_free(((sap_ap_event) as *mut core::ffi::c_void));
                return (((4 as i32)) as u32);
            }
            (*(sap_ap_event)).sapHddEventCode = (((25 as i32)) as u32);
            ch_switch_started_notify = (((&raw mut ((*(sap_ap_event)).sapevt).ch_sw_started_notify)) as *mut ch_switch_started_notify);
            (*(ch_switch_started_notify)).freq = (*((*(csr_roaminfo)).pSirSmeSwitchChInd)).freq;
            (*(ch_switch_started_notify)).ch_params = (*((*(csr_roaminfo)).pSirSmeSwitchChInd)).chan_params;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SAP Unknown callback event = %d\0".as_ptr()) as *const u8), ((b"sap_signal_hdd_event\0".as_ptr()) as *const u8), sap_hddevent);
            break '__kf_sw_1;
        },
    }
    qdf_status = (((*(sap_ctx)).sap_event_cb).unwrap_unchecked())(sap_ctx, sap_ap_event);
    __qdf_mem_free(((sap_ap_event) as *mut core::ffi::c_void));
    return qdf_status;
}

// source line 3063
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sap_is_dfs_cac_wait_state(mut sap_ctx: *mut sap_context) -> bool {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = 0 as u32;
    let mut mac_ctx: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut mac_handle: *mut opaque_mac_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_mac_handle);
    if (!(!(sap_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid sap context\0".as_ptr()) as *const u8), ((b"sap_is_dfs_cac_wait_state\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    mac_handle = ((__cds_get_context((((52 as i32)) as u32), ((b"sap_is_dfs_cac_wait_state\0".as_ptr()) as *const u8))) as *mut opaque_mac_handle);
    if (!(!(mac_handle).is_null())) {
        return ((0 as i32)) != 0;
    }
    mac_ctx = MAC_CONTEXT(mac_handle);
    if (!(!(mac_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC context\0".as_ptr()) as *const u8), ((b"sap_is_dfs_cac_wait_state\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc((*(mac_ctx)).psoc, sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context)), (((14 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL for vdev_id: %u\0".as_ptr()) as *const u8), ((b"sap_is_dfs_cac_wait_state\0".as_ptr()) as *const u8), ((sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context))) as i32));
        return ((0 as i32)) != 0;
    }
    status = wlan_vdev_is_dfs_cac_wait(vdev);
    wlan_objmgr_vdev_release_ref(vdev, (((14 as i32)) as u32));
    return (((0 as u32)) == (status));
}

// source line 3107
unsafe extern "C" fn sap_find_cac_wait_session(mut handle: *mut opaque_mac_handle) -> *mut sap_context {
    let mut mac: *mut mac_context = MAC_CONTEXT(handle);
    let mut i: u8 = (0 as u8);
    let mut sap_ctx: *mut sap_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_context);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((6 as i32)))) { break '__kf_loop_1; }
            sap_ctx = ((((*((((&raw mut ((*(mac)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((i) as isize))).sap_context) as *mut sap_context);
            if (((((((((1 as i32)) as u32)) == (((*((((&raw mut ((*(mac)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((i) as isize))).sapPersona))) || ((((((3 as i32)) as u32)) == (((*((((&raw mut ((*(mac)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((i) as isize))).sapPersona))))) && ((((sap_is_dfs_cac_wait_state(sap_ctx)) as i32)) != 0)) {
                __qdf_trace_noop((((57 as i32)) as u32), ((b"found SAP in cac wait state\0".as_ptr()) as *const u8));
                return sap_ctx;
            }
            if !(sap_ctx).is_null() {
                __qdf_trace_noop((((57 as i32)) as u32), ((b"sapdfs: mode:%d intf:%d state:%d\0".as_ptr()) as *const u8), ((*((((&raw mut ((*(mac)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((i) as isize))).sapPersona, ((i) as i32), (*(sap_ctx)).fsm_state);
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_context);
}

// source line 3132
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sap_cac_reset_notify(mut mac_handle: *mut opaque_mac_handle) {
    let mut intf: u8 = (0 as u8);
    let mut mac: *mut mac_context = MAC_CONTEXT(mac_handle);
    {
        intf = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = intf; let __nv = (__old).wrapping_add(1); intf = __nv; __old }; }
            if !(((((intf) as i32)) < ((6 as i32)))) { break '__kf_loop_1; }
            let mut sap_context: *mut sap_context = ((((*((((&raw mut ((*(mac)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((intf) as isize))).sap_context) as *mut sap_context);
            if (((((((((1 as i32)) as u32)) == (((*((((&raw mut ((*(mac)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((intf) as isize))).sapPersona))) || ((((((3 as i32)) as u32)) == (((*((((&raw mut ((*(mac)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((intf) as isize))).sapPersona))))) && (!(((*((((&raw mut ((*(mac)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((intf) as isize))).sap_context).is_null())) {
                (*(sap_context)).isCacStartNotified = ((0 as i32)) != 0;
                (*(sap_context)).isCacEndNotified = ((0 as i32)) != 0;
            }
        }
    }
}

// source line 3150
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sap_cac_reset_current_notify(mut sap_ctx: *mut sap_context) {
    (*(sap_ctx)).isCacStartNotified = ((0 as i32)) != 0;
    (*(sap_ctx)).isCacEndNotified = ((0 as i32)) != 0;
}

// source line 3165
unsafe extern "C" fn sap_cac_start_notify(mut mac_handle: *mut opaque_mac_handle) -> u32 {
    let mut intf: u8 = (0 as u8);
    let mut mac: *mut mac_context = MAC_CONTEXT(mac_handle);
    let mut qdf_status: u32 = (0 as u32);
    {
        intf = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = intf; let __nv = (__old).wrapping_add(1); intf = __nv; __old }; }
            if !(((((intf) as i32)) < ((6 as i32)))) { break '__kf_loop_1; }
            let mut sap_context: *mut sap_context = ((((*((((&raw mut ((*(mac)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((intf) as isize))).sap_context) as *mut sap_context);
            if (((((((((((1 as i32)) as u32)) == (((*((((&raw mut ((*(mac)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((intf) as isize))).sapPersona))) || ((((((3 as i32)) as u32)) == (((*((((&raw mut ((*(mac)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((intf) as isize))).sapPersona))))) && (!(((*((((&raw mut ((*(mac)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((intf) as isize))).sap_context).is_null()))) && ((((0 as i32)) == ((((*(sap_context)).isCacStartNotified) as i32))))) {
                if (!(sap_operating_on_dfs(mac, ((((*((((&raw mut ((*(mac)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((intf) as isize))).sap_context) as *mut sap_context)))) {
                    continue '__kf_loop_1;
                }
                __qdf_trace_noop((((57 as i32)) as u32), ((b"sapdfs: Signaling eSAP_DFS_CAC_START to HDD for sapctx[%pK]\0".as_ptr()) as *const u8), sap_context);
                qdf_status = sap_signal_hdd_event(sap_context, (core::ptr::null_mut::<core::ffi::c_void>() as *mut csr_roam_info), (((14 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                if (((0 as u32)) != (qdf_status)) {
                    qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed setting isCacStartNotified on interface[%d]\0".as_ptr()) as *const u8), ((b"sap_cac_start_notify\0".as_ptr()) as *const u8), ((intf) as i32));
                    return qdf_status;
                }
                (*(sap_context)).isCacStartNotified = ((1 as i32)) != 0;
            }
        }
    }
    return qdf_status;
}

// source line 3214
unsafe extern "C" fn wlansap_pre_cac_end_notify(mut sap_context: *mut sap_context, mut mac: *mut mac_context, mut intf: u8) {
    (*(sap_context)).isCacEndNotified = ((1 as i32)) != 0;
    (*(sap_context)).sap_radar_found_status = (0 as u8);
    (*(sap_context)).fsm_state = (((2 as i32)) as u32);
    qdf_trace_msg((((57 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: sap_fsm: vdev %d => SAP_STARTED, pre cac end notify on %d\0".as_ptr()) as *const u8), ((b"wlansap_pre_cac_end_notify\0".as_ptr()) as *const u8), (((*(sap_context)).vdev_id) as i32), ((intf) as i32));
    wlan_pre_cac_handle_cac_end((*(sap_context)).vdev);
}

// source line 3227
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sap_cac_end_notify(mut mac_handle: *mut opaque_mac_handle, mut roamInfo: *mut csr_roam_info) -> u32 {
    let mut intf: u8 = 0 as u8;
    let mut mac: *mut mac_context = MAC_CONTEXT(mac_handle);
    let mut qdf_status: u32 = (((16 as i32)) as u32);
    let mut is_acs: bool = false;
    {
        intf = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = intf; let __nv = (__old).wrapping_add(1); intf = __nv; __old }; }
            if !(((((intf) as i32)) < ((6 as i32)))) { break '__kf_loop_1; }
            let mut sap_context: *mut sap_context = ((((*((((&raw mut ((*(mac)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((intf) as isize))).sap_context) as *mut sap_context);
            if (((((((((((((1 as i32)) as u32)) == (((*((((&raw mut ((*(mac)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((intf) as isize))).sapPersona))) || ((((((3 as i32)) as u32)) == (((*((((&raw mut ((*(mac)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((intf) as isize))).sapPersona))))) && (!(((*((((&raw mut ((*(mac)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((intf) as isize))).sap_context).is_null()))) && ((((0 as i32)) == ((((*(sap_context)).isCacEndNotified) as i32)))))) && ((((sap_is_dfs_cac_wait_state(sap_context)) as i32)) != 0)) {
                sap_context = ((((*((((&raw mut ((*(mac)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((intf) as isize))).sap_context) as *mut sap_context);
                if (!(sap_operating_on_dfs(mac, ((((*((((&raw mut ((*(mac)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((intf) as isize))).sap_context) as *mut sap_context)))) {
                    continue '__kf_loop_1;
                }
                if wlan_pre_cac_get_status((*(mac)).psoc) {
                    wlansap_pre_cac_end_notify(sap_context, mac, intf);
                    break '__kf_loop_1;
                }
                qdf_status = sap_signal_hdd_event(sap_context, (core::ptr::null_mut::<core::ffi::c_void>() as *mut csr_roam_info), (((16 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                if (((0 as u32)) != (qdf_status)) {
                    qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed setting isCacEndNotified on interface[%d]\0".as_ptr()) as *const u8), ((b"sap_cac_end_notify\0".as_ptr()) as *const u8), ((intf) as i32));
                    return qdf_status;
                }
                (*(sap_context)).isCacEndNotified = ((1 as i32)) != 0;
                (*(sap_context)).sap_radar_found_status = (0 as u8);
                __qdf_trace_noop((((57 as i32)) as u32), ((b"sapdfs: Start beacon request on sapctx[%pK]\0".as_ptr()) as *const u8), sap_context);
                wlansap_start_beacon_req(sap_context);
                (*(sap_context)).fsm_state = (((2 as i32)) as u32);
                __qdf_trace_noop((((57 as i32)) as u32), ((b"sap_fsm: vdev %d: SAP_STARTING => SAP_STARTED, freq %d\0".as_ptr()) as *const u8), (((*(sap_context)).vdev_id) as i32), (*(sap_context)).chan_freq);
                qdf_status = sap_signal_hdd_event(sap_context, roamInfo, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                if (((0 as u32)) != (qdf_status)) {
                    qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed setting isCacEndNotified on interface[%d]\0".as_ptr()) as *const u8), ((b"sap_cac_end_notify\0".as_ptr()) as *const u8), ((intf) as i32));
                    return qdf_status;
                }
                is_acs = ((!((*(sap_context)).acs_cfg).is_null()) && (((((*((*(sap_context)).acs_cfg)).acs_mode) as i32)) != 0));
                policy_mgr_check_concurrent_intf_and_restart_sap((*(mac)).psoc, is_acs);
            }
        }
    }
    return qdf_status;
}

// source line 3331
unsafe extern "C" fn sap_validate_dfs_nol(mut sap_ctx: *mut sap_context, mut mac_ctx: *mut mac_context) -> u32 {
    let mut b_leak_chan: bool = ((0 as i32)) != 0;
    let mut temp_freq: u16 = 0 as u16;
    let mut sap_freq: u16 = 0 as u16;
    let mut ch_state: u32 = 0 as u32;
    let mut is_chan_nol: bool = ((0 as i32)) != 0;
    sap_freq = (((*(sap_ctx)).chan_freq) as u16);
    temp_freq = sap_freq;
    utils_dfs_mark_leaking_chan_for_freq((*(mac_ctx)).pdev, ((*(sap_ctx)).ch_params).ch_width, (((1 as i32)) as u8), (((&raw mut (temp_freq))) as *mut u16));
    b_leak_chan = ((((temp_freq) as i32)) != (((sap_freq) as i32)));
    if sap_phymode_is_eht((*(sap_ctx)).phyMode) {
        ch_state = wlan_reg_get_channel_state_from_secondary_list_for_freq((*(mac_ctx)).pdev, ((sap_freq) as u32));
        if (((((((3 as i32)) as u32)) != (ch_state))) && ((((((2 as i32)) as u32)) != (ch_state)))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid sap freq = %d, ch state=%d\0".as_ptr()) as *const u8), ((b"sap_validate_dfs_nol\0".as_ptr()) as *const u8), ((sap_freq) as i32), ch_state);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            is_chan_nol = ((1 as i32)) != 0;
        }
    } else {
        is_chan_nol = sap_dfs_is_channel_in_nol_list(sap_ctx, (*(sap_ctx)).chan_freq, (((11 as i32)) as u32));
    }
    if (((((is_chan_nol) as i32)) != 0) || ((((b_leak_chan) as i32)) != 0)) {
        let mut chan_freq: u32 = sap_random_channel_sel(sap_ctx);
        if (!((chan_freq) != 0)) {
            qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No available channel found!!!\0".as_ptr()) as *const u8), ((b"sap_validate_dfs_nol\0".as_ptr()) as *const u8));
            sap_signal_hdd_event(sap_ctx, (core::ptr::null_mut::<core::ffi::c_void>() as *mut csr_roam_info), (((18 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            return (((5 as i32)) as u32);
        }
        __qdf_trace_noop((((57 as i32)) as u32), ((b"ch_freq %d is in NOL, start bss on new freq %d\0".as_ptr()) as *const u8), (*(sap_ctx)).chan_freq, chan_freq);
        (*(sap_ctx)).chan_freq = chan_freq;
        if sap_phymode_is_eht((*(sap_ctx)).phyMode) {
            wlan_reg_set_create_punc_bitmap((((&raw mut (*(sap_ctx)).ch_params)) as *mut ch_params), ((1 as i32)) != 0);
        }
        wlan_reg_set_channel_params_for_pwrmode((*(mac_ctx)).pdev, (*(sap_ctx)).chan_freq, (*(sap_ctx)).sec_ch_freq, (((&raw mut (*(sap_ctx)).ch_params)) as *mut ch_params), (0 as i32));
    }
    return (0 as u32);
}

// source line 3403
unsafe extern "C" fn sap_validate_chanmode_and_chwidth(mut mac_ctx: *mut mac_context, mut sap_ctx: *mut sap_context) {
    let mut orig_phymode: u32 = 0 as u32;
    let mut orig_ch_width: u32 = ((*(sap_ctx)).ch_params).ch_width;
    orig_phymode = (*(sap_ctx)).phyMode;
    if (((((wlan_reg_is_5ghz_ch_freq((*(sap_ctx)).chan_freq)) as i32)) != 0) && ((((((*(sap_ctx)).phyMode) == ((((8 as i32)) as u32)))) || ((((*(sap_ctx)).phyMode) == ((((32 as i32)) as u32))))))) {
        (*(sap_ctx)).phyMode = (((2 as i32)) as u32);
    } else {
        if (((((wlan_reg_is_24ghz_ch_freq((*(sap_ctx)).chan_freq)) as i32)) != 0) && ((((*(sap_ctx)).phyMode) == ((((2 as i32)) as u32))))) {
            (*(sap_ctx)).phyMode = (((8 as i32)) as u32);
        }
    }
    if ((((((*(sap_ctx)).ch_params).ch_width) > ((0 as u32)))) && ((((((((((*(sap_ctx)).phyMode) == ((((1 as i32)) as u32)))) || ((((*(sap_ctx)).phyMode) == ((((2 as i32)) as u32)))))) || ((((*(sap_ctx)).phyMode) == ((((8 as i32)) as u32)))))) || ((((*(sap_ctx)).phyMode) == ((((4 as i32)) as u32))))))) {
        ((*(sap_ctx)).ch_params).ch_width = (0 as u32);
    } else {
        if ((((((*(sap_ctx)).ch_params).ch_width) > ((((1 as i32)) as u32)))) && ((((*(sap_ctx)).phyMode) == ((((16 as i32)) as u32))))) {
            ((*(sap_ctx)).ch_params).ch_width = (((1 as i32)) as u32);
        } else {
            if ((((((*(sap_ctx)).ch_params).ch_width) > ((((4 as i32)) as u32)))) && ((((((((((*(sap_ctx)).phyMode) == ((((256 as i32)) as u32)))) || ((((*(sap_ctx)).phyMode) == ((((512 as i32)) as u32)))))) || ((((*(sap_ctx)).phyMode) == ((((2048 as i32)) as u32)))))) || ((((*(sap_ctx)).phyMode) == ((((4096 as i32)) as u32))))))) {
                ((*(sap_ctx)).ch_params).ch_width = (((3 as i32)) as u32);
            }
        }
    }
    if ((((((*(sap_ctx)).ch_params).ch_width) > ((0 as u32)))) && ((((policy_mgr_get_sap_force_20mhz_for_country_id((*(mac_ctx)).psoc, (*(sap_ctx)).vdev, (*(sap_ctx)).chan_freq)) as i32)) != 0)) {
        ((*(sap_ctx)).ch_params).ch_width = (0 as u32);
        ((*(sap_ctx)).ch_params).sec_ch_offset = (0 as u8);
    }
    if ((orig_ch_width) != (((*(sap_ctx)).ch_params).ch_width)) {
        wlan_reg_set_channel_params_for_pwrmode((*(mac_ctx)).pdev, (*(sap_ctx)).chan_freq, ((((*(sap_ctx)).ch_params).sec_ch_offset) as u32), (((&raw mut (*(sap_ctx)).ch_params)) as *mut ch_params), (0 as i32));
    }
    if ((((orig_ch_width) != (((*(sap_ctx)).ch_params).ch_width))) || (((orig_phymode) != ((*(sap_ctx)).phyMode)))) {
        qdf_trace_msg((((57 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Freq %d Updated BW %d -> %d , phymode %d -> %d\0".as_ptr()) as *const u8), ((b"sap_validate_chanmode_and_chwidth\0".as_ptr()) as *const u8), (*(sap_ctx)).chan_freq, orig_ch_width, ((*(sap_ctx)).ch_params).ch_width, orig_phymode, (*(sap_ctx)).phyMode);
    }
}

// source line 3465
unsafe extern "C" fn wlansap_is_power_change_required(mut mac_ctx: *mut mac_context, mut sap_freq: u32) -> bool {
    let mut sta_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut sta_vdev_id: u8 = 0 as u8;
    let mut ch_wd: u32 = 0 as u32;
    let mut state: u32 = 0 as u32;
    let mut ap_pwr_type_6g: u32 = (0 as u32);
    let mut indoor_ch_support: bool = ((0 as i32)) != 0;
    if (((((!(!(mac_ctx).is_null()))) || ((!(!((*(mac_ctx)).psoc).is_null()))))) || ((!(!((*(mac_ctx)).pdev).is_null())))) {
        return ((0 as i32)) != 0;
    }
    if (!(policy_mgr_is_sta_present_on_freq((*(mac_ctx)).psoc, (((&raw mut (sta_vdev_id))) as *mut u8), sap_freq, (((&raw mut (ch_wd))) as *mut u32)))) {
        return ((0 as i32)) != 0;
    }
    sta_vdev = wlan_objmgr_get_vdev_by_id_from_psoc((*(mac_ctx)).psoc, sta_vdev_id, (((44 as i32)) as u32));
    if (!(!(sta_vdev).is_null())) {
        return ((0 as i32)) != 0;
    }
    ap_pwr_type_6g = wlan_mlme_get_6g_ap_power_type(sta_vdev);
    wlan_objmgr_vdev_release_ref(sta_vdev, (((44 as i32)) as u32));
    if ((ap_pwr_type_6g) == ((((2 as i32)) as u32))) {
        return ((0 as i32)) != 0;
    }
    ucfg_mlme_get_indoor_channel_support((*(mac_ctx)).psoc, (((&raw mut (indoor_ch_support))) as *mut bool));
    if ((((ap_pwr_type_6g) == ((0 as u32)))) && ((((indoor_ch_support) as i32)) != 0)) {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"STA is connected to Indoor AP and indoor concurrency is supported\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    state = wlan_reg_get_channel_state_for_pwrmode((*(mac_ctx)).pdev, sap_freq, (3 as i32));
    return (((state) & ((((3 as i32)) as u32)))) != 0;
}

// source line 3520
unsafe extern "C" fn sap_goto_starting(mut sap_ctx: *mut sap_context, mut sap_event: *mut sap_sm_event, mut mac_ctx: *mut mac_context, mut mac_handle: *mut opaque_mac_handle) -> u32 {
    let mut qdf_status: u32 = (((16 as i32)) as u32);
    let mut dot11_cfg: bss_dot11_config = { let mut __init: bss_dot11_config = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    let mut opr_rates: *mut sSirMacRateSet = (((&raw mut ((*(sap_ctx)).sap_bss_cfg).operationalRateSet)) as *mut sSirMacRateSet);
    let mut ext_rates: *mut sSirMacRateSet = (((&raw mut ((*(sap_ctx)).sap_bss_cfg).extendedRateSet)) as *mut sSirMacRateSet);
    let mut h2e: u8 = 0 as u8;
    let mut con_ch_freq: u32 = 0 as u32;
    let mut con_vdev_id: u32 = 0 as u32;
    let mut evt_data: if_mgr_event_data = { let mut __init: if_mgr_event_data = core::mem::zeroed();
__init.status = (0 as u32);
__init };
    if (!(wlan_reg_is_6ghz_chan_freq((((*(sap_ctx)).chan_freq) as u16)))) {
        qdf_status = sap_validate_dfs_nol(sap_ctx, mac_ctx);
        if (!((((0 as u32)) == (qdf_status)))) {
            return qdf_status;
        }
    } else {
        if (!(policy_mgr_get_ap_6ghz_capable((*(mac_ctx)).psoc, sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context)), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32)))) {
            return (((16 as i32)) as u32);
        } else {
            if wlansap_is_power_change_required(mac_ctx, (*(sap_ctx)).chan_freq) {
                wlan_set_tpc_update_required_for_sta((*(sap_ctx)).vdev, ((1 as i32)) != 0);
            }
        }
    }
    if policy_mgr_is_sap_override_dfs_required((*(mac_ctx)).pdev, (*(sap_ctx)).chan_freq, (((*(sap_ctx)).ch_width_orig) as u32), (0 as u32), (0 as u32), sap_phymode_is_eht((*(sap_ctx)).phyMode), (((&raw mut (con_vdev_id))) as *mut u32), (((&raw mut (con_ch_freq))) as *mut u32)) {
        (*(sap_ctx)).chan_freq = con_ch_freq;
        if sap_phymode_is_eht((*(sap_ctx)).phyMode) {
            wlan_reg_set_create_punc_bitmap((((&raw mut (*(sap_ctx)).ch_params)) as *mut ch_params), ((1 as i32)) != 0);
        }
        wlan_reg_set_channel_params_for_pwrmode((*(mac_ctx)).pdev, con_ch_freq, (0 as u32), (((&raw mut (*(sap_ctx)).ch_params)) as *mut ch_params), (0 as i32));
        __qdf_trace_noop((((57 as i32)) as u32), ((b"override to DFS channel %d vdev id %d\0".as_ptr()) as *const u8), con_ch_freq, con_vdev_id);
    }
    sap_validate_chanmode_and_chwidth(mac_ctx, sap_ctx);
    (*(sap_ctx)).fsm_state = (((1 as i32)) as u32);
    __qdf_trace_noop((((57 as i32)) as u32), ((b"sap_fsm: vdev %d: SAP_INIT => SAP_STARTING, phyMode %d bw %d\0".as_ptr()) as *const u8), (((*(sap_ctx)).vdev_id) as i32), (*(sap_ctx)).phyMode, ((*(sap_ctx)).ch_params).ch_width);
    sap_get_cac_dur_dfs_region(sap_ctx, (((&raw mut ((*(sap_ctx)).sap_bss_cfg).cac_duration_ms)) as *mut u32), (((&raw mut ((*(sap_ctx)).sap_bss_cfg).dfs_regdomain)) as *mut u32), (*(sap_ctx)).chan_freq, (((&raw mut (*(sap_ctx)).ch_params)) as *mut ch_params));
    mlme_set_cac_required((*(sap_ctx)).vdev, (!((!((((*(sap_ctx)).sap_bss_cfg).cac_duration_ms) != 0)))));
    ((*(sap_ctx)).sap_bss_cfg).oper_ch_freq = (*(sap_ctx)).chan_freq;
    ((*(sap_ctx)).sap_bss_cfg).vht_channel_width = ((((*(sap_ctx)).ch_params).ch_width) as u8);
    ((*(sap_ctx)).sap_bss_cfg).center_freq_seg0 = ((*(sap_ctx)).ch_params).center_freq_seg0;
    ((*(sap_ctx)).sap_bss_cfg).center_freq_seg1 = ((*(sap_ctx)).ch_params).center_freq_seg1;
    ((*(sap_ctx)).sap_bss_cfg).sec_ch_offset = ((*(sap_ctx)).ch_params).sec_ch_offset;
    (dot11_cfg).vdev_id = sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context));
    (dot11_cfg).bss_op_ch_freq = (*(sap_ctx)).chan_freq;
    (dot11_cfg).phy_mode = (*(sap_ctx)).phyMode;
    (dot11_cfg).privacy = ((*(sap_ctx)).sap_bss_cfg).privacy;
    qdf_mem_copy((((((&raw mut ((dot11_cfg).opr_rates).rate)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(opr_rates)).rate)) as *mut u8)) as *const core::ffi::c_void), ((core::ptr::read_unaligned(((&raw mut (*(opr_rates)).numRates)) as *const u8)) as u32));
    core::ptr::write_unaligned(((&raw mut ((dot11_cfg).opr_rates).numRates)) as *mut u8, core::ptr::read_unaligned(((&raw mut (*(opr_rates)).numRates)) as *const u8));
    qdf_mem_copy((((((&raw mut ((dot11_cfg).ext_rates).rate)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(ext_rates)).rate)) as *mut u8)) as *const core::ffi::c_void), ((core::ptr::read_unaligned(((&raw mut (*(ext_rates)).numRates)) as *const u8)) as u32));
    core::ptr::write_unaligned(((&raw mut ((dot11_cfg).ext_rates).numRates)) as *mut u8, core::ptr::read_unaligned(((&raw mut (*(ext_rates)).numRates)) as *const u8));
    sme_get_network_params(mac_ctx, (((&raw mut (dot11_cfg))) as *mut bss_dot11_config));
    ((*(sap_ctx)).sap_bss_cfg).nwType = (dot11_cfg).nw_type;
    ((*(sap_ctx)).sap_bss_cfg).dot11mode = (dot11_cfg).dot11_mode;
    if (core::ptr::read_unaligned(((&raw mut ((dot11_cfg).opr_rates).numRates)) as *const u8)) != 0 {
        qdf_mem_copy((((((&raw mut (*(opr_rates)).rate)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((dot11_cfg).opr_rates).rate)) as *mut u8)) as *const core::ffi::c_void), ((core::ptr::read_unaligned(((&raw mut ((dot11_cfg).opr_rates).numRates)) as *const u8)) as u32));
        core::ptr::write_unaligned(((&raw mut (*(opr_rates)).numRates)) as *mut u8, core::ptr::read_unaligned(((&raw mut ((dot11_cfg).opr_rates).numRates)) as *const u8));
    } else {
        qdf_mem_zero(((opr_rates) as *mut core::ffi::c_void), (((13u64)) as u32));
    }
    if (core::ptr::read_unaligned(((&raw mut ((dot11_cfg).ext_rates).numRates)) as *const u8)) != 0 {
        qdf_mem_copy((((((&raw mut (*(ext_rates)).rate)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((dot11_cfg).ext_rates).rate)) as *mut u8)) as *const core::ffi::c_void), ((core::ptr::read_unaligned(((&raw mut ((dot11_cfg).ext_rates).numRates)) as *const u8)) as u32));
        core::ptr::write_unaligned(((&raw mut (*(ext_rates)).numRates)) as *mut u8, core::ptr::read_unaligned(((&raw mut ((dot11_cfg).ext_rates).numRates)) as *const u8));
    } else {
        qdf_mem_zero(((ext_rates) as *mut core::ffi::c_void), (((13u64)) as u32));
    }
    if (*(sap_ctx)).require_h2e {
        h2e = (((251 as i32)) as u8);
        if ((((core::ptr::read_unaligned(((&raw mut (*(ext_rates)).numRates)) as *const u8)) as i32)) < ((12 as i32))) {
            (*((((&raw mut (*(ext_rates)).rate)) as *mut u8)).wrapping_offset((core::ptr::read_unaligned(((&raw mut (*(ext_rates)).numRates)) as *const u8)) as isize)) = h2e;
            { let __up = ((&raw mut (*(ext_rates)).numRates)) as *mut u8; let __old = core::ptr::read_unaligned(__up); let __nv = (__old).wrapping_add(1); core::ptr::write_unaligned(__up, __nv); __old };
            __qdf_trace_noop((((57 as i32)) as u32), ((b"H2E bss membership add to ext support rate\0".as_ptr()) as *const u8));
        } else {
            if ((((core::ptr::read_unaligned(((&raw mut (*(opr_rates)).numRates)) as *const u8)) as i32)) < ((12 as i32))) {
                (*((((&raw mut (*(opr_rates)).rate)) as *mut u8)).wrapping_offset((core::ptr::read_unaligned(((&raw mut (*(opr_rates)).numRates)) as *const u8)) as isize)) = h2e;
                { let __up = ((&raw mut (*(opr_rates)).numRates)) as *mut u8; let __old = core::ptr::read_unaligned(__up); let __nv = (__old).wrapping_add(1); core::ptr::write_unaligned(__up, __nv); __old };
                __qdf_trace_noop((((57 as i32)) as u32), ((b"H2E bss membership add to support rate\0".as_ptr()) as *const u8));
            } else {
                qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: rates full, can not add H2E bss membership\0".as_ptr()) as *const u8), ((b"sap_goto_starting\0".as_ptr()) as *const u8));
            }
        }
    }
    sap_dfs_set_current_channel(((sap_ctx) as *mut core::ffi::c_void));
    (*(sap_ctx)).sap_radar_found_status = (0 as u8);
    __qdf_trace_noop((((57 as i32)) as u32), ((b"session: %d\0".as_ptr()) as *const u8), ((sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context))) as i32));
    ((evt_data).ap_info).ap_freq = (*(sap_ctx)).chan_freq;
    qdf_status = ucfg_if_mgr_deliver_event((*(sap_ctx)).vdev, (((24 as i32)) as u32), (((&raw mut (evt_data))) as *mut if_mgr_event_data));
    if (!((((0 as u32)) == (qdf_status)))) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to inform IF_MGR for channel selection\0".as_ptr()) as *const u8), ((b"sap_goto_starting\0".as_ptr()) as *const u8));
    }
    qdf_status = sme_start_bss(mac_handle, sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context)), (((&raw mut (*(sap_ctx)).sap_bss_cfg)) as *mut start_bss_config));
    if (!((((0 as u32)) == (qdf_status)))) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to issue sme_roam_connect\0".as_ptr()) as *const u8), ((b"sap_goto_starting\0".as_ptr()) as *const u8));
    }
    return qdf_status;
}

// source line 3682
unsafe extern "C" fn sap_fsm_cac_start(mut sap_ctx: *mut sap_context, mut mac_ctx: *mut mac_context, mut mac_handle: *mut opaque_mac_handle) -> u32 {
    if (!(((((*(mac_ctx)).sap).SapDfsInfo).is_dfs_cac_timer_running) != 0)) {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"sapdfs: starting dfs cac timer on sapctx[%pK]\0".as_ptr()) as *const u8), sap_ctx);
        sap_start_dfs_cac_timer(sap_ctx);
    }
    return sap_cac_start_notify(mac_handle);
}

// source line 3706
unsafe extern "C" fn sap_fsm_state_init(mut sap_ctx: *mut sap_context, mut sap_event: *mut sap_sm_event, mut mac_ctx: *mut mac_context, mut mac_handle: *mut opaque_mac_handle) -> u32 {
    let mut msg: u32 = 0 as u32;
    let mut qdf_status: u32 = 0 as u32;
    '__lbl_exit: {
        msg = (*(sap_event)).event;
        qdf_status = (((16 as i32)) as u32);
        if ((msg) == ((((5 as i32)) as u32))) {
            sap_init_dfs_channel_nol_list(sap_ctx);
            qdf_status = sap_validate_chan(sap_ctx, ((0 as i32)) != 0, ((1 as i32)) != 0);
            if (((0 as u32)) != (qdf_status)) {
                qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d: channel is not valid!\0".as_ptr()) as *const u8), ((b"sap_fsm_state_init\0".as_ptr()) as *const u8), (((*(sap_ctx)).vdev_id) as i32));
                break '__lbl_exit;
            }
            qdf_status = sap_goto_starting(sap_ctx, sap_event, mac_ctx, mac_handle);
            if (((0 as u32)) != (qdf_status)) {
                qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d: sap_goto_starting failed\0".as_ptr()) as *const u8), ((b"sap_fsm_state_init\0".as_ptr()) as *const u8), (((*(sap_ctx)).vdev_id) as i32));
            }
        } else {
            qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sap_fsm: vdev %d: SAP_INIT, invalid event %d\0".as_ptr()) as *const u8), ((b"sap_fsm_state_init\0".as_ptr()) as *const u8), (((*(sap_ctx)).vdev_id) as i32), msg);
        }
    } // label: exit
    return qdf_status;
    0 as u32
}

// source line 3750
unsafe extern "C" fn sap_fsm_handle_radar_during_cac(mut sap_ctx: *mut sap_context, mut mac_ctx: *mut mac_context) -> u32 {
    let mut intf: u8 = 0 as u8;
    if ((((*(mac_ctx)).sap).SapDfsInfo).target_chan_freq) != 0 {
        if sap_phymode_is_eht((*(sap_ctx)).phyMode) {
            wlan_reg_set_create_punc_bitmap((((&raw mut (*(sap_ctx)).ch_params)) as *mut ch_params), ((1 as i32)) != 0);
        }
        wlan_reg_set_channel_params_for_pwrmode((*(mac_ctx)).pdev, (((*(mac_ctx)).sap).SapDfsInfo).target_chan_freq, (0 as u32), (((&raw mut (*(sap_ctx)).ch_params)) as *mut ch_params), (0 as i32));
    } else {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid target channel freq %d\0".as_ptr()) as *const u8), ((b"sap_fsm_handle_radar_during_cac\0".as_ptr()) as *const u8), (((*(mac_ctx)).sap).SapDfsInfo).target_chan_freq);
        return (((16 as i32)) as u32);
    }
    {
        intf = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = intf; let __nv = (__old).wrapping_add(1); intf = __nv; __old }; }
            if !(((((intf) as i32)) < ((6 as i32)))) { break '__kf_loop_1; }
            let mut t_sap_ctx: *mut sap_context = ((((*((((&raw mut ((*(mac_ctx)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((intf) as isize))).sap_context) as *mut sap_context);
            if (((((((((((1 as i32)) as u32)) == (((*((((&raw mut ((*(mac_ctx)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((intf) as isize))).sapPersona))) || ((((((3 as i32)) as u32)) == (((*((((&raw mut ((*(mac_ctx)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((intf) as isize))).sapPersona))))) && (!(t_sap_ctx).is_null()))) && ((((*(t_sap_ctx)).fsm_state) != ((0 as u32))))) {
                if (!(sap_operating_on_dfs(mac_ctx, t_sap_ctx))) {
                    continue '__kf_loop_1;
                }
                (*(t_sap_ctx)).is_chan_change_inprogress = ((1 as i32)) != 0;
                wlansap_channel_change_request(t_sap_ctx, (((*(mac_ctx)).sap).SapDfsInfo).target_chan_freq);
            }
        }
    }
    return (0 as u32);
}

// source line 3804
unsafe extern "C" fn sap_fsm_handle_start_failure(mut sap_ctx: *mut sap_context, mut msg: u32, mut mac_handle: *mut opaque_mac_handle) -> u32 {
    let mut qdf_status: u32 = (((16 as i32)) as u32);
    if ((msg) == ((((11 as i32)) as u32))) {
        if (!(!(sap_find_valid_concurrent_session(mac_handle)).is_null())) {
            __qdf_trace_noop((((57 as i32)) as u32), ((b"sapdfs: no sessions are valid, stopping timer\0".as_ptr()) as *const u8));
            sap_stop_dfs_cac_timer(sap_ctx);
        }
        (*(sap_ctx)).fsm_state = (((3 as i32)) as u32);
        __qdf_trace_noop((((57 as i32)) as u32), ((b"sap_fsm: vdev %d: SAP_STARTING => SAP_STOPPING, start is in progress\0".as_ptr()) as *const u8), (((*(sap_ctx)).vdev_id) as i32));
        qdf_status = sap_goto_stopping(sap_ctx);
    } else {
        (*(sap_ctx)).fsm_state = (0 as u32);
        __qdf_trace_noop((((57 as i32)) as u32), ((b"sap_fsm: vdev %d: SAP_STARTING => SAP_INIT\0".as_ptr()) as *const u8), (((*(sap_ctx)).vdev_id) as i32));
        qdf_status = sap_signal_hdd_event(sap_ctx, (core::ptr::null_mut::<core::ffi::c_void>() as *mut csr_roam_info), (0 as u32), (((1 as i32)) as *mut core::ffi::c_void));
        qdf_status = sap_goto_init(sap_ctx);
    }
    return qdf_status;
}

// source line 3853
unsafe extern "C" fn sap_propagate_cac_events(mut sap_ctx: *mut sap_context) {
    let mut qdf_status: u32 = sap_signal_hdd_event(sap_ctx, (core::ptr::null_mut::<core::ffi::c_void>() as *mut csr_roam_info), (((14 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if ((qdf_status) != ((0 as u32))) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to indicate CAC START vdev %d\0".as_ptr()) as *const u8), ((b"sap_propagate_cac_events\0".as_ptr()) as *const u8), ((sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context))) as i32));
        return;
    }
    qdf_status = sap_signal_hdd_event(sap_ctx, (core::ptr::null_mut::<core::ffi::c_void>() as *mut csr_roam_info), (((16 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if ((qdf_status) != ((0 as u32))) {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"Failed to indicate CAC End vdev %d\0".as_ptr()) as *const u8), ((sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context))) as i32));
    }
}

// source line 3877
unsafe extern "C" fn sap_check_and_update_vdev_ch_params(mut sap_ctx: *mut sap_context) {
    let mut chan: *mut wlan_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_channel);
    let mut orig_ch_width: u32 = 0 as u32;
    chan = wlan_vdev_get_active_channel((*(sap_ctx)).vdev);
    if (!(!(chan).is_null())) {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"Couldn't get vdev active channel\0".as_ptr()) as *const u8));
        return;
    }
    if (((*(sap_ctx)).chan_freq) != ((((*(chan)).ch_freq) as u32))) {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"Vdev %d updated freq %d -> %d\0".as_ptr()) as *const u8), (((*(sap_ctx)).vdev_id) as i32), (*(sap_ctx)).chan_freq, (((*(chan)).ch_freq) as i32));
        (*(sap_ctx)).chan_freq = (((*(chan)).ch_freq) as u32);
    }
    if ((((*(sap_ctx)).ch_params).ch_width) == ((*(chan)).ch_width)) {
        return;
    }
    orig_ch_width = ((*(sap_ctx)).ch_params).ch_width;
    ((*(sap_ctx)).ch_params).ch_width = (*(chan)).ch_width;
    ((*(sap_ctx)).ch_params).center_freq_seg0 = (*(chan)).ch_freq_seg1;
    ((*(sap_ctx)).ch_params).center_freq_seg1 = (*(chan)).ch_freq_seg2;
    ((*(sap_ctx)).ch_params).mhz_freq_seg0 = (*(chan)).ch_cfreq1;
    ((*(sap_ctx)).ch_params).mhz_freq_seg1 = (*(chan)).ch_cfreq2;
    if (((((wlan_reg_is_24ghz_ch_freq((*(sap_ctx)).chan_freq)) as i32)) != 0) && ((((*(chan)).ch_width) == ((((1 as i32)) as u32))))) {
        if (((*(sap_ctx)).chan_freq) < ((((*(chan)).ch_freq_seg1) as u32))) {
            ((*(sap_ctx)).ch_params).sec_ch_offset = (((1 as i32)) as u8);
        } else {
            ((*(sap_ctx)).ch_params).sec_ch_offset = (((3 as i32)) as u8);
        }
    }
    __qdf_trace_noop((((57 as i32)) as u32), ((b"vdev %d updated BW %d -> %d\0".as_ptr()) as *const u8), (((*(sap_ctx)).vdev_id) as i32), orig_ch_width, ((*(sap_ctx)).ch_params).ch_width);
}

// source line 3928
#[inline(always)]
unsafe extern "C" fn sap_fsm_send_csa_restart_req(mut mac_ctx: *mut mac_context, mut sap_ctx: *mut sap_context) -> u32 {
    let mut status: u32 = policy_mgr_check_and_set_hw_mode_for_channel_switch((*(mac_ctx)).psoc, sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context)), (((*(mac_ctx)).sap).SapDfsInfo).target_chan_freq, (((8 as i32)) as u32));
    if ((status) == ((((16 as i32)) as u32))) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HW change required but failed to set hw mode\0".as_ptr()) as *const u8), ((b"sap_fsm_send_csa_restart_req\0".as_ptr()) as *const u8));
        return status;
    }
    if (((0 as u32)) == (status)) {
        qdf_trace_msg((((57 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Channel change will continue after HW mode change\0".as_ptr()) as *const u8), ((b"sap_fsm_send_csa_restart_req\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    return sme_csa_restart(mac_ctx, sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context)));
}

// source line 3962
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlansap_validate_channel_post_csa(mut mac_handle: *mut opaque_mac_handle, mut sap_ctx: *mut sap_context) -> bool {
    let mut mac_ctx: *mut mac_context = MAC_CONTEXT(mac_handle);
    if (((((((!(!((*(sap_ctx)).acs_cfg).is_null()))) || ((!(((*((*(sap_ctx)).acs_cfg)).acs_mode) != 0))))) && ((((!(policy_mgr_restrict_sap_on_unsafe_chan((*(mac_ctx)).psoc)))) || ((((target_psoc_get_sap_coex_fixed_chan_cap(wlan_psoc_get_tgt_if_handle((*(mac_ctx)).psoc))) as i32)) != 0))))) || ((((((policy_mgr_is_sap_freq_allowed((*(mac_ctx)).psoc, wlan_vdev_mlme_get_opmode((*(sap_ctx)).vdev), (*(sap_ctx)).chan_freq)) as i32)) != 0) && ((!(wlan_reg_is_disable_for_pwrmode((*(mac_ctx)).pdev, (*(sap_ctx)).chan_freq, (0 as i32)))))))) {
        return ((1 as i32)) != 0;
    }
    __qdf_trace_noop((((57 as i32)) as u32), ((b"sap vdev %d on unsafe ch freq %d\0".as_ptr()) as *const u8), ((sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context))) as i32), (*(sap_ctx)).chan_freq);
    return ((0 as i32)) != 0;
}

// source line 3994
unsafe extern "C" fn sap_fsm_state_starting(mut sap_ctx: *mut sap_context, mut sap_event: *mut sap_sm_event, mut mac_ctx: *mut mac_context, mut mac_handle: *mut opaque_mac_handle) -> u32 {
    let mut msg: u32 = (*(sap_event)).event;
    let mut roam_info: *mut csr_roam_info = (((*(sap_event)).params) as *mut csr_roam_info);
    let mut sap_dfs_info: *mut sSapDfsInfo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sSapDfsInfo);
    let mut qdf_status: u32 = (((16 as i32)) as u32);
    let mut is_dfs: u8 = (0 as u8);
    let mut sap_chan_freq: u32 = 0 as u32;
    let mut ch_cfreq1: u32 = (0 as u32);
    let mut band: u32 = 0 as u32;
    let mut cac_state: u32 = (0 as u32);
    let mut is_valid_ap_assist: bool = ((0 as i32)) != 0;
    let mut is_dfs_owner: bool = ((0 as i32)) != 0;
    if ((msg) == ((((7 as i32)) as u32))) {
        sap_check_and_update_vdev_ch_params(sap_ctx);
        (*(sap_ctx)).fsm_state = (((2 as i32)) as u32);
        __qdf_trace_noop((((57 as i32)) as u32), ((b"sap_fsm: vdev %d: SAP_STARTING => SAP_STARTED, freq %d ch_width %d\0".as_ptr()) as *const u8), (((*(sap_ctx)).vdev_id) as i32), (*(sap_ctx)).chan_freq, ((*(sap_ctx)).ch_params).ch_width);
        if (*(sap_ctx)).is_chan_change_inprogress {
            qdf_status = sap_signal_hdd_event(sap_ctx, roam_info, (((13 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            (*(sap_ctx)).is_chan_change_inprogress = ((0 as i32)) != 0;
        } else {
            __qdf_trace_noop((((57 as i32)) as u32), ((b"vdev %d notify hostapd about chan freq selection: %d\0".as_ptr()) as *const u8), (((*(sap_ctx)).vdev_id) as i32), (*(sap_ctx)).chan_freq);
            qdf_status = sap_signal_hdd_event(sap_ctx, roam_info, (((13 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            qdf_status = sap_signal_hdd_event(sap_ctx, roam_info, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        }
        wlan_dnw_handle_bss_start((*(mac_ctx)).pdev, (*(sap_ctx)).vdev_id, ((1 as i32)) != 0);
        sap_chan_freq = (*(sap_ctx)).chan_freq;
        band = wlan_reg_freq_to_band((*(sap_ctx)).chan_freq);
        if (((*(sap_ctx)).ch_params).center_freq_seg1) != 0 {
            ch_cfreq1 = wlan_reg_chan_band_to_freq((*(mac_ctx)).pdev, ((*(sap_ctx)).ch_params).center_freq_seg1, (((((1 as u64)) << ((band) as u32))) as u8));
        }
        if ((((*(sap_ctx)).ch_params).ch_width) == ((((3 as i32)) as u32))) {
            let mut ch_params: ch_params = { let mut __init: ch_params = core::mem::zeroed();
__init.ch_width = (0 as u32);
__init };
            wlan_reg_set_create_punc_bitmap((((&raw mut (ch_params))) as *mut ch_params), ((1 as i32)) != 0);
            (ch_params).ch_width = (((3 as i32)) as u32);
            is_dfs = ((((wlan_reg_get_5g_bonded_channel_state_for_pwrmode((*(mac_ctx)).pdev, sap_chan_freq, (((&raw mut (ch_params))) as *mut ch_params), (0 as i32))) == ((((2 as i32)) as u32)))) as u8);
        } else {
            if ((((*(sap_ctx)).ch_params).ch_width) == ((((4 as i32)) as u32))) {
                if ((((wlan_reg_get_channel_state_for_pwrmode((*(mac_ctx)).pdev, sap_chan_freq, (0 as i32))) == ((((2 as i32)) as u32)))) || (((wlan_reg_get_channel_state_for_pwrmode((*(mac_ctx)).pdev, ch_cfreq1, (0 as i32))) == ((((2 as i32)) as u32))))) {
                    is_dfs = (((1 as i32)) as u8);
                }
            } else {
                if wlan_reg_is_dfs_for_freq((*(mac_ctx)).pdev, sap_chan_freq) {
                    is_dfs = (((1 as i32)) as u8);
                }
            }
        }
        if wlan_reg_is_6ghz_chan_freq((((*(sap_ctx)).chan_freq) as u16)) {
            is_dfs = (0 as u8);
        }
        if (((((is_dfs) as i32)) != 0) && ((((wlan_p2p_is_vdev_wfd_r2_mode((*(sap_ctx)).vdev)) as i32)) != 0)) {
            wlan_p2p_get_ap_assist_dfs_params((*(sap_ctx)).vdev, (((&raw mut (is_dfs_owner))) as *mut bool), (((&raw mut (is_valid_ap_assist))) as *mut bool), (core::ptr::null_mut::<core::ffi::c_void>() as *mut bool), (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8));
            if (((!(is_dfs_owner))) && ((((is_valid_ap_assist) as i32)) != 0)) {
                is_dfs = (0 as u8);
            }
        }
        __qdf_trace_noop((((57 as i32)) as u32), ((b"vdev %d freq %d, is_dfs %d is_dfs_owner %d is_valid_ap_assist %d\0".as_ptr()) as *const u8), (((*(sap_ctx)).vdev_id) as i32), (*(sap_ctx)).chan_freq, ((is_dfs) as i32), ((is_dfs_owner) as i32), ((is_valid_ap_assist) as i32));
        if (is_dfs) != 0 {
            sap_dfs_info = (((&raw mut ((*(mac_ctx)).sap).SapDfsInfo)) as *mut sSapDfsInfo);
            if sap_plus_sap_cac_skip(mac_ctx, sap_ctx, sap_chan_freq) {
                cac_state = (((1 as i32)) as u32);
            }
            if (((((((((((0 as i32)) == ((((*(sap_dfs_info)).ignore_cac) as i32)))) && (((cac_state) == ((0 as u32)))))) && ((!(wlan_pre_cac_complete_get((*(sap_ctx)).vdev)))))) && ((!(wlan_is_dnw_in_progress((*(mac_ctx)).pdev, (*(sap_ctx)).vdev_id)))))) && ((((policy_mgr_get_dfs_master_dynamic_enabled((*(mac_ctx)).psoc, sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context)))) as i32)) != 0)) {
                (*(sap_ctx)).fsm_state = (((1 as i32)) as u32);
                __qdf_trace_noop((((57 as i32)) as u32), ((b"sap_fsm: vdev %d: SAP_STARTED => SAP_STARTING to start cac timer\0".as_ptr()) as *const u8), (((*(sap_ctx)).vdev_id) as i32));
                qdf_status = sap_fsm_cac_start(sap_ctx, mac_ctx, mac_handle);
            } else {
                __qdf_trace_noop((((57 as i32)) as u32), ((b"vdev %d skip cac timer\0".as_ptr()) as *const u8), (((*(sap_ctx)).vdev_id) as i32));
                (*(sap_ctx)).sap_radar_found_status = (0 as u8);
                sap_propagate_cac_events(sap_ctx);
                wlansap_start_beacon_req(sap_ctx);
            }
        }
    } else {
        if ((((msg) == ((((10 as i32)) as u32)))) || (((msg) == ((((11 as i32)) as u32))))) {
            wlan_dnw_handle_bss_stop((*(mac_ctx)).pdev, (*(sap_ctx)).vdev_id);
            qdf_status = sap_fsm_handle_start_failure(sap_ctx, msg, mac_handle);
        } else {
            if ((msg) == ((((17 as i32)) as u32))) {
                (*(sap_ctx)).chan_freq = (((*(mac_ctx)).sap).SapDfsInfo).target_chan_freq;
                (*(sap_ctx)).fsm_state = (((2 as i32)) as u32);
                __qdf_trace_noop((((57 as i32)) as u32), ((b"sap_fsm: vdev %d: SAP_STARTING => SAP_STARTED\0".as_ptr()) as *const u8), (((*(sap_ctx)).vdev_id) as i32));
                qdf_status = sap_signal_hdd_event(sap_ctx, roam_info, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            } else {
                if ((msg) == ((((14 as i32)) as u32))) {
                    if wlan_is_dnw_in_progress((*(mac_ctx)).pdev, (*(sap_ctx)).vdev_id) {
                        qdf_status = wlan_dnw_handle_radar_found((*(mac_ctx)).pdev, (*(sap_ctx)).vdev_id);
                    } else {
                        qdf_status = sap_fsm_handle_radar_during_cac(sap_ctx, mac_ctx);
                    }
                } else {
                    if ((msg) == ((((15 as i32)) as u32))) {
                        if ((!((*(sap_ctx)).vdev).is_null()) && ((wlan_util_vdev_mgr_get_cac_timeout_for_vdev((*(sap_ctx)).vdev)) != 0)) {
                            qdf_status = sap_cac_end_notify(mac_handle, roam_info);
                        } else {
                            __qdf_trace_noop((((57 as i32)) as u32), ((b"vdev %d cac duration is zero\0".as_ptr()) as *const u8), (((*(sap_ctx)).vdev_id) as i32));
                            qdf_status = (0 as u32);
                        }
                    } else {
                        if ((msg) == ((((13 as i32)) as u32))) {
                            if (*(sap_ctx)).is_chan_change_inprogress {
                                sap_signal_hdd_event(sap_ctx, (core::ptr::null_mut::<core::ffi::c_void>() as *mut csr_roam_info), (((13 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                                (*(sap_ctx)).is_chan_change_inprogress = ((0 as i32)) != 0;
                            }
                            qdf_status = sap_fsm_cac_start(sap_ctx, mac_ctx, mac_handle);
                        } else {
                            qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sap_fsm: vdev %d: SAP_STARTING, invalid event %d\0".as_ptr()) as *const u8), ((b"sap_fsm_state_starting\0".as_ptr()) as *const u8), (((*(sap_ctx)).vdev_id) as i32), msg);
                        }
                    }
                }
            }
        }
    }
    return qdf_status;
}

// source line 4212
unsafe extern "C" fn sap_fsm_state_started(mut sap_ctx: *mut sap_context, mut sap_event: *mut sap_sm_event, mut mac_ctx: *mut mac_context) -> u32 {
    let mut msg: u32 = (*(sap_event)).event;
    let mut qdf_status: u32 = (((16 as i32)) as u32);
    if ((msg) == ((((11 as i32)) as u32))) {
        (*(sap_ctx)).fsm_state = (((3 as i32)) as u32);
        __qdf_trace_noop((((57 as i32)) as u32), ((b"sap_fsm: vdev %d: SAP_STARTED => SAP_STOPPING\0".as_ptr()) as *const u8), (((*(sap_ctx)).vdev_id) as i32));
        wlan_dnw_handle_bss_stop((*(mac_ctx)).pdev, (*(sap_ctx)).vdev_id);
        qdf_status = sap_goto_stopping(sap_ctx);
    } else {
        if (((((16 as i32)) as u32)) == (msg)) {
            let mut intf: u8 = 0 as u8;
            if (!(((((*(mac_ctx)).sap).SapDfsInfo).target_chan_freq) != 0)) {
                qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid target channel freq %d\0".as_ptr()) as *const u8), ((b"sap_fsm_state_started\0".as_ptr()) as *const u8), (((*(mac_ctx)).sap).SapDfsInfo).target_chan_freq);
                return qdf_status;
            }
            {
                intf = (0 as u8);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = intf; let __nv = (__old).wrapping_add(1); intf = __nv; __old }; }
                    if !(((((intf) as i32)) < ((6 as i32)))) { break '__kf_loop_1; }
                    let mut temp_sap_ctx: *mut sap_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_context);
                    if (((((((((1 as i32)) as u32)) == (((*((((&raw mut ((*(mac_ctx)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((intf) as isize))).sapPersona))) || ((((((3 as i32)) as u32)) == (((*((((&raw mut ((*(mac_ctx)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((intf) as isize))).sapPersona))))) && (!(((*((((&raw mut ((*(mac_ctx)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((intf) as isize))).sap_context).is_null())) {
                        temp_sap_ctx = ((((*((((&raw mut ((*(mac_ctx)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((intf) as isize))).sap_context) as *mut sap_context);
                        if wlan_is_dnw_in_progress((*(mac_ctx)).pdev, (*(temp_sap_ctx)).vdev_id) {
                            wlan_dnw_handle_radar_found((*(mac_ctx)).pdev, (*(temp_sap_ctx)).vdev_id);
                            continue '__kf_loop_1;
                        }
                        if (!(sap_operating_on_dfs(mac_ctx, temp_sap_ctx))) {
                            __qdf_trace_noop((((57 as i32)) as u32), ((b"vdev %d freq %d (state %d) is not DFS or disabled so continue\0".as_ptr()) as *const u8), ((sap_context::__fld_get_sessionId(((temp_sap_ctx) as *const sap_context))) as i32), (*(temp_sap_ctx)).chan_freq, wlan_reg_get_channel_state_for_pwrmode((*(mac_ctx)).pdev, (*(temp_sap_ctx)).chan_freq, (0 as i32)));
                            continue '__kf_loop_1;
                        }
                        __qdf_trace_noop((((57 as i32)) as u32), ((b"vdev %d switch freq %d -> %d\0".as_ptr()) as *const u8), ((sap_context::__fld_get_sessionId(((temp_sap_ctx) as *const sap_context))) as i32), (*(temp_sap_ctx)).chan_freq, (((*(mac_ctx)).sap).SapDfsInfo).target_chan_freq);
                        qdf_status = sap_fsm_send_csa_restart_req(mac_ctx, temp_sap_ctx);
                    }
                }
            }
        } else {
            qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sap_fsm: vdev %d: SAP_STARTED, invalid event %d\0".as_ptr()) as *const u8), ((b"sap_fsm_state_started\0".as_ptr()) as *const u8), (((*(sap_ctx)).vdev_id) as i32), msg);
        }
    }
    return qdf_status;
}

// source line 4311
unsafe extern "C" fn sap_fsm_state_stopping(mut sap_ctx: *mut sap_context, mut sap_event: *mut sap_sm_event, mut mac_ctx: *mut mac_context, mut mac_handle: *mut opaque_mac_handle) -> u32 {
    let mut msg: u32 = (*(sap_event)).event;
    let mut qdf_status: u32 = (((16 as i32)) as u32);
    if ((msg) == ((((6 as i32)) as u32))) {
        (*(sap_ctx)).fsm_state = (0 as u32);
        __qdf_trace_noop((((57 as i32)) as u32), ((b"sap_fsm: vdev %d: SAP_STOPPING => SAP_INIT\0".as_ptr()) as *const u8), (((*(sap_ctx)).vdev_id) as i32));
        qdf_status = sap_signal_hdd_event(sap_ctx, (core::ptr::null_mut::<core::ffi::c_void>() as *mut csr_roam_info), (((1 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    } else {
        if ((msg) == ((((11 as i32)) as u32))) {
            __qdf_trace_noop((((57 as i32)) as u32), ((b"vdev %d SAP already in Stopping state\0".as_ptr()) as *const u8), (((*(sap_ctx)).vdev_id) as i32));
            qdf_status = (0 as u32);
        } else {
            qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sap_fsm: vdev %d: SAP_STOPPING, invalid event %d\0".as_ptr()) as *const u8), ((b"sap_fsm_state_stopping\0".as_ptr()) as *const u8), (((*(sap_ctx)).vdev_id) as i32), msg);
        }
    }
    return qdf_status;
}

// source line 4357
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sap_fsm(mut sap_ctx: *mut sap_context, mut sap_event: *mut sap_sm_event) -> u32 {
    let mut state_var: u32 = (*(sap_ctx)).fsm_state;
    let mut msg: u32 = (*(sap_event)).event;
    let mut qdf_status: u32 = (((16 as i32)) as u32);
    let mut mac_ctx: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut mac_handle: *mut opaque_mac_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_mac_handle);
    mac_ctx = sap_get_mac_context();
    if (!(!(mac_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC context\0".as_ptr()) as *const u8), ((b"sap_fsm\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    mac_handle = MAC_HANDLE(mac_ctx);
    __qdf_trace_noop((((57 as i32)) as u32), ((b"vdev %d: state %d event %d\0".as_ptr()) as *const u8), (((*(sap_ctx)).vdev_id) as i32), state_var, msg);
    match ((state_var) as i128) {
        0 => '__kf_sw_1: {
            qdf_status = sap_fsm_state_init(sap_ctx, sap_event, mac_ctx, mac_handle);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            qdf_status = sap_fsm_state_starting(sap_ctx, sap_event, mac_ctx, mac_handle);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            qdf_status = sap_fsm_state_started(sap_ctx, sap_event, mac_ctx);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            qdf_status = sap_fsm_state_stopping(sap_ctx, sap_event, mac_ctx, mac_handle);
            break '__kf_sw_1;
        },
        _ => {}
    }
    return qdf_status;
}

// source line 4404
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sap_sort_mac_list(mut macList: *mut qdf_mac_addr, mut size: u16) {
    let mut outer: u16 = 0 as u16;
    let mut inner: u16 = 0 as u16;
    let mut temp: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut nRes: i32 = ((1 as i32)).wrapping_neg();
    if (((!(!(macList).is_null()))) || (((((size) as i32)) > ((32 as i32))))) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: either buffer is NULL or size = %d is more\0".as_ptr()) as *const u8), ((b"sap_sort_mac_list\0".as_ptr()) as *const u8), ((size) as i32));
        return;
    }
    {
        outer = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = outer; let __nv = (__old).wrapping_add(1); outer = __nv; __old }; }
            if !(((((outer) as i32)) < (((size) as i32)))) { break '__kf_loop_1; }
            {
                inner = (0 as u16);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = inner; let __nv = (__old).wrapping_add(1); inner = __nv; __old }; }
                    if !(((((inner) as i32)) < (((((size) as i32)).wrapping_sub((1 as i32)))))) { break '__kf_loop_2; }
                    nRes = qdf_mem_cmp((((((&raw mut (*((macList).wrapping_offset((((inner) as i32)) as isize))).bytes)) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut (*(((macList).wrapping_offset((((inner) as i32)) as isize)).wrapping_offset(((1 as i32)) as isize))).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64));
                    if ((nRes) > ((0 as i32))) {
                        qdf_mem_copy((((((&raw mut (temp).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(((macList).wrapping_offset((((inner) as i32)) as isize)).wrapping_offset(((1 as i32)) as isize))).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
                        qdf_mem_copy((((((&raw mut (*(((macList).wrapping_offset((((inner) as i32)) as isize)).wrapping_offset(((1 as i32)) as isize))).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*((macList).wrapping_offset((((inner) as i32)) as isize))).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
                        qdf_mem_copy((((((&raw mut (*((macList).wrapping_offset((((inner) as i32)) as isize))).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (temp).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
                    }
                }
            }
        }
    }
}

// source line 4436
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sap_search_mac_list(mut macList: *mut qdf_mac_addr, mut num_mac: u16, mut peerMac: *mut u8, mut index: *mut u16) -> bool {
    let mut nRes: i32 = ((1 as i32)).wrapping_neg();
    let mut nStart: i32 = (0 as i32);
    let mut nEnd: i32 = 0 as i32;
    let mut nMiddle: i32 = 0 as i32;
    nEnd = ((((num_mac) as i32)).wrapping_sub((1 as i32)));
    if (((!(!(macList).is_null()))) || (((((num_mac) as i32)) > ((32 as i32))))) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: either buffer is NULL or size = %d is more\0".as_ptr()) as *const u8), ((b"sap_search_mac_list\0".as_ptr()) as *const u8), ((num_mac) as i32));
        return ((0 as i32)) != 0;
    }
    '__kf_loop_1: while ((nStart) <= (nEnd)) {
        nMiddle = { let __a: i32 = ((nStart).wrapping_add(nEnd)); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
        nRes = qdf_mem_cmp(((((((macList).wrapping_offset((nMiddle) as isize))) as *mut qdf_mac_addr)) as *const core::ffi::c_void), ((peerMac) as *const core::ffi::c_void), (((6 as i32)) as u64));
        if (((0 as i32)) == (nRes)) {
            __qdf_trace_noop((((57 as i32)) as u32), ((b"search SUCC\0".as_ptr()) as *const u8));
            if !(index).is_null() {
                (*(index)) = ((nMiddle) as u16);
                __qdf_trace_noop((((57 as i32)) as u32), ((b"index %d\0".as_ptr()) as *const u8), (((*(index))) as i32));
            }
            return ((1 as i32)) != 0;
        }
        if ((nRes) < ((0 as i32))) {
            nStart = ((nMiddle).wrapping_add((1 as i32)));
        } else {
            nEnd = ((nMiddle).wrapping_sub((1 as i32)));
        }
    }
    __qdf_trace_noop((((57 as i32)) as u32), ((b"search not succ\0".as_ptr()) as *const u8));
    return ((0 as i32)) != 0;
}

// source line 4475
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sap_add_mac_to_acl(mut macList: *mut qdf_mac_addr, mut size: *mut u16, mut peerMac: *mut u8) {
    let mut nRes: i32 = ((1 as i32)).wrapping_neg();
    let mut i: i32 = 0 as i32;
    __qdf_trace_noop((((57 as i32)) as u32), ((b"add acl entered\0".as_ptr()) as *const u8));
    if (((!(!(macList).is_null()))) || ((((((*(size))) as i32)) > ((32 as i32))))) {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"either buffer is NULL or size = %d is incorrect\0".as_ptr()) as *const u8), (((*(size))) as i32));
        return;
    }
    {
        i = (((((*(size))) as i32)).wrapping_sub((1 as i32)));
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
            if !(((i) >= ((0 as i32)))) { break '__kf_loop_1; }
            nRes = qdf_mem_cmp(((((((macList).wrapping_offset((i) as isize))) as *mut qdf_mac_addr)) as *const core::ffi::c_void), ((peerMac) as *const core::ffi::c_void), (((6 as i32)) as u64));
            if ((nRes) > ((0 as i32))) {
                qdf_mem_copy((((((&raw mut (*(((macList).wrapping_offset((i) as isize)).wrapping_offset(((1 as i32)) as isize))).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*((macList).wrapping_offset((i) as isize))).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
            } else {
                break '__kf_loop_1;
            }
        }
    }
    qdf_mem_copy((((((&raw mut (*(((macList).wrapping_offset((i) as isize)).wrapping_offset(((1 as i32)) as isize))).bytes)) as *mut u8)) as *mut core::ffi::c_void), ((peerMac) as *const core::ffi::c_void), (((6 as i32)) as u32));
    { let __lp = (size) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
}

// source line 4507
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sap_remove_mac_from_acl(mut macList: *mut qdf_mac_addr, mut size: *mut u16, mut index: u16) {
    let mut i: i32 = 0 as i32;
    __qdf_trace_noop((((57 as i32)) as u32), ((b"remove acl entered\0".as_ptr()) as *const u8));
    if (((((!(!(macList).is_null()))) || ((((((*(size))) as i32)) == ((0 as i32)))))) || ((((((*(size))) as i32)) > ((32 as i32))))) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: either buffer is NULL or size %d is incorrect\0".as_ptr()) as *const u8), ((b"sap_remove_mac_from_acl\0".as_ptr()) as *const u8), (((*(size))) as i32));
        return;
    }
    {
        i = ((index) as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((((*(size))) as i32)).wrapping_sub((1 as i32)))))) { break '__kf_loop_1; }
            qdf_mem_copy((((((&raw mut (*((macList).wrapping_offset((i) as isize))).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(((macList).wrapping_offset((i) as isize)).wrapping_offset(((1 as i32)) as isize))).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        }
    }
    qdf_mem_zero((((((&raw mut (*(((macList).wrapping_offset(((((*(size))) as i32)) as isize)).wrapping_offset((((1 as i32)) as isize).wrapping_neg()))).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((6 as i32)) as u32));
    { let __lp = (size) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
}

// source line 4537
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sap_print_acl(mut macList: *mut qdf_mac_addr, mut size: u16) {
    let mut i: u16 = 0 as u16;
    let mut macArray: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    __qdf_trace_noop((((57 as i32)) as u32), ((b"print acl entered\0".as_ptr()) as *const u8));
    if (((((!(!(macList).is_null()))) || (((((size) as i32)) == ((0 as i32)))))) || (((((size) as i32)) > ((32 as i32))))) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Either buffer is NULL or size %d is incorrect\0".as_ptr()) as *const u8), ((b"sap_print_acl\0".as_ptr()) as *const u8), ((size) as i32));
        return;
    }
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((size) as i32)))) { break '__kf_loop_1; }
            macArray = (((&raw mut (*((macList).wrapping_offset((((i) as i32)) as isize))).bytes)) as *mut u8);
            __qdf_trace_noop((((57 as i32)) as u32), ((b"** ACL entry %i - %pM\0".as_ptr()) as *const u8), ((i) as i32), macArray);
        }
    }
    return;
}

// source line 4557
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sap_is_peer_mac_allowed(mut sap_ctx: *mut sap_context, mut peerMac: *mut u8) -> u32 {
    if (((((3 as i32)) as u32)) == ((*(sap_ctx)).eSapMacAddrAclMode)) {
        return (0 as u32);
    }
    if sap_search_mac_list((((&raw mut (*(sap_ctx)).acceptMacList)) as *mut qdf_mac_addr), (*(sap_ctx)).nAcceptMac, peerMac, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16)) {
        return (0 as u32);
    }
    if sap_search_mac_list((((&raw mut (*(sap_ctx)).denyMacList)) as *mut qdf_mac_addr), (*(sap_ctx)).nDenyMac, peerMac, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16)) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer %pM in deny list\0".as_ptr()) as *const u8), ((b"sap_is_peer_mac_allowed\0".as_ptr()) as *const u8), peerMac);
        return (((16 as i32)) as u32);
    }
    if (((0 as u32)) == ((*(sap_ctx)).eSapMacAddrAclMode)) {
        return (0 as u32);
    }
    if (((((1 as i32)) as u32)) == ((*(sap_ctx)).eSapMacAddrAclMode)) {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"Peer %pM denied, Mac filter mode is eSAP_DENY_UNLESS_ACCEPTED\0".as_ptr()) as *const u8), peerMac);
        return (((16 as i32)) as u32);
    }
    if (((((2 as i32)) as u32)) == ((*(sap_ctx)).eSapMacAddrAclMode)) {
        sap_signal_hdd_event(sap_ctx, (core::ptr::null_mut::<core::ffi::c_void>() as *mut csr_roam_info), (((11 as i32)) as u32), ((peerMac) as *mut core::ffi::c_void));
        __qdf_trace_noop((((57 as i32)) as u32), ((b"Peer %pM denied, Mac filter mode is eSAP_SUPPORT_ACCEPT_AND_DENY\0".as_ptr()) as *const u8), peerMac);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

// source line 4599
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sap_dump_acs_channel(mut acs_cfg: *mut sap_acs_cfg) {
    let mut buf_len: u32 = (0 as u32);
    let mut len: u32 = (0 as u32);
    let mut i: u32 = 0 as u32;
    let mut chan_buff: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    buf_len = (((((((((*(acs_cfg)).ch_list_count) as i32)).wrapping_mul((5 as i32)))).wrapping_add((1 as i32)))) as u32);
    chan_buff = ((__qdf_mem_malloc(((buf_len) as u64), ((b"sap_dump_acs_channel\0".as_ptr()) as *const u8), (((4610 as i32)) as u32))) as *mut u8);
    if (!(!(chan_buff).is_null())) {
        return;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(acs_cfg)).ch_list_count) as u32)))) { break '__kf_loop_1; }
            { let __old = len; let __nv = __old.wrapping_add(((scnprintf((chan_buff).wrapping_offset((len) as isize), ((((buf_len).wrapping_sub(len))) as u64), ((b" %d\0".as_ptr()) as *const u8), (*((*(acs_cfg)).freq_list).wrapping_offset((i) as isize)))) as u32)); len = __nv; __nv };
        }
    }
    __qdf_trace_noop((((57 as i32)) as u32), ((b"ACS freq list[%d]:%s\0".as_ptr()) as *const u8), (((*(acs_cfg)).ch_list_count) as i32), chan_buff);
    __qdf_mem_free(((chan_buff) as *mut core::ffi::c_void));
}

// source line 4641
unsafe extern "C" fn sap_get_freq_list(mut sap_ctx: *mut sap_context, mut freq_list: *mut *mut u32, mut num_ch: *mut u8) -> u32 {
    let mut loop_count: u8 = 0 as u8;
    let mut list: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut ch_count: u8 = 0 as u8;
    let mut dfs_master_enable: u8 = 0 as u8;
    let mut start_ch_freq: u32 = 0 as u32;
    let mut band_start_ch: u32 = 0 as u32;
    let mut end_ch_freq: u32 = 0 as u32;
    let mut band_end_ch: u32 = 0 as u32;
    let mut en_lte_coex: u32 = 0 as u32;
    let mut mac_ctx: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut ch_width: u16 = 0 as u16;
    let mut normalize_factor: u8 = (((100 as i32)) as u8);
    let mut chan_freq: u32 = 0 as u32;
    let mut weight_list: *mut acs_weight = (core::ptr::null_mut::<core::ffi::c_void>() as *mut acs_weight);
    let mut range_list: *mut acs_weight_range = (core::ptr::null_mut::<core::ffi::c_void>() as *mut acs_weight_range);
    let mut freq_present_in_list: bool = ((0 as i32)) != 0;
    let mut i: u8 = 0 as u8;
    let mut range_num_chan: u8 = (0 as u8);
    let mut weight_num_chan: u8 = (0 as u8);
    let mut srd_chan_enabled: bool = false;
    let mut vdev_opmode: u32 = 0 as u32;
    let mut info: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut buffer: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u32 = (0 as u32);
    let mut buff_len: u32 = (0 as u32);
    mac_ctx = sap_get_mac_context();
    if (!(!(mac_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC context\0".as_ptr()) as *const u8), ((b"sap_get_freq_list\0".as_ptr()) as *const u8));
        (*(num_ch)) = (0 as u8);
        (*(freq_list)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        return (((5 as i32)) as u32);
    }
    weight_list = (((&raw mut ((*((*(mac_ctx)).mlme_cfg)).acs).normalize_weight_chan)) as *mut acs_weight);
    range_list = (((&raw mut ((*((*(mac_ctx)).mlme_cfg)).acs).normalize_weight_range)) as *mut acs_weight_range);
    dfs_master_enable = ((((*((*(mac_ctx)).mlme_cfg)).dfs_cfg).dfs_master_capable) as u8);
    if (((*(sap_ctx)).dfs_mode) == ((((2 as i32)) as u32))) {
        dfs_master_enable = (0 as u8);
    }
    start_ch_freq = (*((*(sap_ctx)).acs_cfg)).start_ch_freq;
    end_ch_freq = (*((*(sap_ctx)).acs_cfg)).end_ch_freq;
    ch_width = (*((*(sap_ctx)).acs_cfg)).ch_width;
    wlansap_extend_to_acs_range(MAC_HANDLE(mac_ctx), (((&raw mut (start_ch_freq))) as *mut u32), (((&raw mut (end_ch_freq))) as *mut u32), (((&raw mut (band_start_ch))) as *mut u32), (((&raw mut (band_end_ch))) as *mut u32));
    __qdf_trace_noop((((57 as i32)) as u32), ((b"Chan %d -> %d, width %d HW %d, expanded chan %d -> %d, band chan %d -> %d\0".as_ptr()) as *const u8), (*((*(sap_ctx)).acs_cfg)).start_ch_freq, (*((*(sap_ctx)).acs_cfg)).end_ch_freq, ((ch_width) as i32), (*((*(sap_ctx)).acs_cfg)).hw_mode, start_ch_freq, end_ch_freq, band_start_ch, band_end_ch);
    en_lte_coex = ((((*((*(mac_ctx)).mlme_cfg)).sap_cfg).enable_lte_coex) as u32);
    if (((((en_lte_coex) != 0) && (((band_start_ch) == ((0 as u32)))))) && (((band_end_ch) == ((((13 as i32)) as u32))))) {
        band_end_ch = (((8 as i32)) as u32);
    }
    list = ((__qdf_mem_malloc((408 as u64), ((b"sap_get_freq_list\0".as_ptr()) as *const u8), (((4704 as i32)) as u32))) as *mut u32);
    if (!(!(list).is_null())) {
        (*(num_ch)) = (0 as u8);
        (*(freq_list)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        return (((2 as i32)) as u32);
    }
    info = ((__qdf_mem_malloc((((150 as i32)) as u64), ((b"sap_get_freq_list\0".as_ptr()) as *const u8), (((4711 as i32)) as u32))) as *mut u8);
    if (!(!(info).is_null())) {
        (*(num_ch)) = (0 as u8);
        (*(freq_list)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        __qdf_mem_free(((list) as *mut core::ffi::c_void));
        return (((2 as i32)) as u32);
    }
    buffer = ((__qdf_mem_malloc((((150 as i32)) as u64), ((b"sap_get_freq_list\0".as_ptr()) as *const u8), (((4719 as i32)) as u32))) as *mut u8);
    if (!(!(buffer).is_null())) {
        (*(num_ch)) = (0 as u8);
        (*(freq_list)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        __qdf_mem_free(((list) as *mut core::ffi::c_void));
        __qdf_mem_free(((info) as *mut core::ffi::c_void));
        return (((2 as i32)) as u32);
    }
    ch_count = (0 as u8);
    {
        loop_count = ((band_start_ch) as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = loop_count; let __nv = (__old).wrapping_add(1); loop_count = __nv; __old }; }
            if !(((((loop_count) as u32)) <= (band_end_ch))) { break '__kf_loop_1; }
            chan_freq = wlan_reg_ch_to_freq(((loop_count) as u32));
            if ((((start_ch_freq) > (wlan_reg_ch_to_freq(((loop_count) as u32))))) || (((end_ch_freq) < (wlan_reg_ch_to_freq(((loop_count) as u32)))))) {
                continue '__kf_loop_1;
            }
            if (!((((((((1 as i32)) == (((((*(mac_ctx)).scan).fEnableDFSChnlScan) as i32)))) && ((wlan_reg_get_channel_state_from_secondary_list_for_freq((*(mac_ctx)).pdev, wlan_reg_ch_to_freq(((loop_count) as u32)))) != 0))) || ((((((0 as i32)) == (((((*(mac_ctx)).scan).fEnableDFSChnlScan) as i32)))) && ((((((3 as i32)) as u32)) == (wlan_reg_get_channel_state_from_secondary_list_for_freq((*(mac_ctx)).pdev, wlan_reg_ch_to_freq(((loop_count) as u32))))))))))) {
                continue '__kf_loop_1;
            }
            if (!(wlan_reg_is_6ghz_chan_freq(((wlan_reg_ch_to_freq(((loop_count) as u32))) as u16)))) {
                if sap_dfs_is_channel_in_nol_list(sap_ctx, chan_freq, (0 as u32)) {
                    continue '__kf_loop_1;
                }
            }
            if wlan_reg_is_dsrc_freq(wlan_reg_ch_to_freq(((loop_count) as u32))) {
                continue '__kf_loop_1;
            }
            if (!(wlansap_is_channel_present_in_acs_list(chan_freq, (*((*(sap_ctx)).acs_cfg)).freq_list, (*((*(sap_ctx)).acs_cfg)).ch_list_count))) {
                continue '__kf_loop_1;
            }
            if wlan_reg_is_dfs_in_secondary_list_for_freq((*(mac_ctx)).pdev, wlan_reg_ch_to_freq(((loop_count) as u32))) {
                if (!((dfs_master_enable) != 0)) {
                    continue '__kf_loop_1;
                }
                if policy_mgr_disallow_mcc((*(mac_ctx)).psoc, wlan_reg_ch_to_freq(((loop_count) as u32))) {
                    continue '__kf_loop_1;
                }
                normalize_factor = ((((((*((*(mac_ctx)).mlme_cfg)).acs).np_chan_weightage) & ((((255 as i32)) as u32)))) as u8);
                freq_present_in_list = ((1 as i32)) != 0;
            }
            vdev_opmode = wlan_vdev_mlme_get_opmode((*(sap_ctx)).vdev);
            wlan_mlme_get_srd_master_mode_for_vdev((*(mac_ctx)).psoc, vdev_opmode, (((&raw mut (srd_chan_enabled))) as *mut bool));
            if (((!(srd_chan_enabled))) && ((((wlan_reg_is_etsi_srd_chan_for_freq((*(mac_ctx)).pdev, wlan_reg_ch_to_freq(((loop_count) as u32)))) as i32)) != 0)) {
                continue '__kf_loop_1;
            }
            {
                i = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < (((((*((*(mac_ctx)).mlme_cfg)).acs).num_weight_range) as i32)))) { break '__kf_loop_2; }
                    if ((((chan_freq) >= (((*(range_list).wrapping_offset((i) as isize))).start_freq))) && (((chan_freq) <= (((*(range_list).wrapping_offset((i) as isize))).end_freq)))) {
                        normalize_factor = ((*(range_list).wrapping_offset((i) as isize))).normalize_weight;
                        { let __old = len; let __nv = __old.wrapping_add(((scnprintf((info).wrapping_offset((len) as isize), (((((((150 as i32)) as u32)).wrapping_sub(len))) as u64), ((b"%d[%d] \0".as_ptr()) as *const u8), chan_freq, ((normalize_factor) as i32))) as u32)); len = __nv; __nv };
                        { let __old = range_num_chan; let __nv = (__old).wrapping_add(1); range_num_chan = __nv; __old };
                        if ((len) >= ((((139 as i32)) as u32))) {
                            __qdf_trace_noop((((57 as i32)) as u32), ((b"ACS Range Freq Normalize factor(%d): %s\0".as_ptr()) as *const u8), ((range_num_chan) as i32), info);
                            len = (0 as u32);
                            range_num_chan = (0 as u8);
                        }
                        freq_present_in_list = ((1 as i32)) != 0;
                    }
                }
            }
            {
                i = (0 as u8);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < (((((*((*(mac_ctx)).mlme_cfg)).acs).normalize_weight_num_chan) as i32)))) { break '__kf_loop_3; }
                    if ((chan_freq) == (((*(weight_list).wrapping_offset((i) as isize))).chan_freq)) {
                        normalize_factor = ((*(weight_list).wrapping_offset((i) as isize))).normalize_weight;
                        freq_present_in_list = ((1 as i32)) != 0;
                        { let __old = len; let __nv = __old.wrapping_add(((scnprintf((buffer).wrapping_offset((buff_len) as isize), (((((((150 as i32)) as u32)).wrapping_sub(buff_len))) as u64), ((b"%d[%d] \0".as_ptr()) as *const u8), chan_freq, ((normalize_factor) as i32))) as u32)); len = __nv; __nv };
                        { let __old = weight_num_chan; let __nv = (__old).wrapping_add(1); weight_num_chan = __nv; __old };
                        if ((len) >= ((((139 as i32)) as u32))) {
                            __qdf_trace_noop((((57 as i32)) as u32), ((b"ACS Freq Normalize factor(%d): %s\0".as_ptr()) as *const u8), ((weight_num_chan) as i32), buffer);
                            buff_len = (0 as u32);
                            weight_num_chan = (0 as u8);
                        }
                    }
                }
            }
            if (((((freq_present_in_list) as i32)) != 0) && ((!((normalize_factor) != 0)))) {
                freq_present_in_list = ((0 as i32)) != 0;
                continue '__kf_loop_1;
            }
            (*(list).wrapping_offset((ch_count) as isize)) = wlan_reg_ch_to_freq(((loop_count) as u32));
            { let __old = ch_count; let __nv = (__old).wrapping_add(1); ch_count = __nv; __old };
        }
    }
    if (len) != 0 {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"ACS Range Freq Normalize factor(%d): %s\0".as_ptr()) as *const u8), ((range_num_chan) as i32), info);
    }
    if (buff_len) != 0 {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"ACS Freq Normalize factor(%d): %s\0".as_ptr()) as *const u8), ((weight_num_chan) as i32), buffer);
    }
    __qdf_mem_free(((buffer) as *mut core::ffi::c_void));
    __qdf_mem_free(((info) as *mut core::ffi::c_void));
    if (!((ch_count) != 0)) {
        qdf_trace_msg((((57 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: No active channels present for the current region\0".as_ptr()) as *const u8), ((b"sap_get_freq_list\0".as_ptr()) as *const u8));
        if (((en_lte_coex) != 0) && (((start_ch_freq) > (wlan_reg_ch_to_freq(band_end_ch))))) {
            qdf_trace_msg((((57 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: SAP can't be started as due to LTE COEX\0".as_ptr()) as *const u8), ((b"sap_get_freq_list\0".as_ptr()) as *const u8));
        }
    }
    (*(num_ch)) = ch_count;
    if ((((ch_count) as i32)) != ((0 as i32))) {
        (*(freq_list)) = list;
    } else {
        (*(freq_list)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        __qdf_mem_free(((list) as *mut core::ffi::c_void));
        return (0 as u32);
    }
    {
        loop_count = (0 as u8);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = loop_count; let __nv = (__old).wrapping_add(1); loop_count = __nv; __old }; }
            if !(((((loop_count) as i32)) < (((ch_count) as i32)))) { break '__kf_loop_4; }
            (*((*((*(sap_ctx)).acs_cfg)).freq_list).wrapping_offset((loop_count) as isize)) = (*(list).wrapping_offset((loop_count) as isize));
        }
    }
    (*((*(sap_ctx)).acs_cfg)).ch_list_count = ch_count;
    sap_dump_acs_channel((*(sap_ctx)).acs_cfg);
    return (0 as u32);
}

// source line 4926
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sap_indicate_radar(mut sap_ctx: *mut sap_context) -> u32 {
    let mut chan_freq: u32 = (0 as u32);
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    if (!(!(sap_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null sap_ctx\0".as_ptr()) as *const u8), ((b"sap_indicate_radar\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    mac = sap_get_mac_context();
    if (!(!(mac).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC context\0".as_ptr()) as *const u8), ((b"sap_indicate_radar\0".as_ptr()) as *const u8));
        return (0 as u32);
    }
    if (((*(sap_ctx)).fsm_state) == ((((2 as i32)) as u32))) {
        (((*(mac)).sap).SapDfsInfo).csaIERequired = (((1 as i32)) as u8);
    }
    if ((*((*(mac)).mlme_cfg)).dfs_cfg).dfs_disable_channel_switch {
        (((*(mac)).sap).SapDfsInfo).new_chanWidth = ((*(sap_ctx)).ch_params).ch_width;
        __qdf_trace_noop((((57 as i32)) as u32), ((b"DFS channel switch disabled, CSA to same ch %d wd %d\0".as_ptr()) as *const u8), (*(sap_ctx)).chan_freq, ((*(sap_ctx)).ch_params).ch_width);
        return (*(sap_ctx)).chan_freq;
    }
    (*(sap_ctx)).sap_radar_found_status = (((1 as i32)) as u8);
    chan_freq = wlan_pre_cac_get_freq_before_pre_cac((*(sap_ctx)).vdev);
    if (chan_freq) != 0 {
        qdf_trace_msg((((57 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: sapdfs: set chan freq before pre cac %d as target chan\0".as_ptr()) as *const u8), ((b"sap_indicate_radar\0".as_ptr()) as *const u8), chan_freq);
        return chan_freq;
    }
    if ((((((*(sap_ctx)).vendor_acs_dfs_lte_enabled) as i32)) != 0) && ((((0 as u32)) == (sap_signal_hdd_event(sap_ctx, (core::ptr::null_mut::<core::ffi::c_void>() as *mut csr_roam_info), (((23 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)))))) {
        return (0 as u32);
    }
    chan_freq = sap_random_channel_sel(sap_ctx);
    if (!((chan_freq) != 0)) {
        sap_signal_hdd_event(sap_ctx, (core::ptr::null_mut::<core::ffi::c_void>() as *mut csr_roam_info), (((18 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    }
    qdf_trace_msg((((57 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: sapdfs: New selected target freq is [%d]\0".as_ptr()) as *const u8), ((b"sap_indicate_radar\0".as_ptr()) as *const u8), chan_freq);
    return chan_freq;
}

// source line 4987
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sap_dfs_cac_timer_callback(mut data: *mut core::ffi::c_void) {
    let mut sap_ctx: *mut sap_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_context);
    let mut sap_event: sap_sm_event = core::mem::zeroed::<sap_sm_event>();
    let mut mac_handle: *mut opaque_mac_handle = ((data) as *mut opaque_mac_handle);
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    if (!(!(mac_handle).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid mac_handle\0".as_ptr()) as *const u8), ((b"sap_dfs_cac_timer_callback\0".as_ptr()) as *const u8));
        return;
    }
    mac = MAC_CONTEXT(mac_handle);
    sap_ctx = sap_find_cac_wait_session(mac_handle);
    if (!(!(sap_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: no SAP contexts in wait state\0".as_ptr()) as *const u8), ((b"sap_dfs_cac_timer_callback\0".as_ptr()) as *const u8));
        return;
    }
    if (((((((*(mac)).sap).SapDfsInfo).is_dfs_cac_timer_running) as i32)) == ((1 as i32))) {
        if (!((*(sap_ctx)).dfs_cac_offload)) {
            qdf_mc_timer_destroy((((&raw mut (((*(mac)).sap).SapDfsInfo).sap_dfs_cac_timer)) as *mut qdf_mc_timer_s));
        }
        (((*(mac)).sap).SapDfsInfo).is_dfs_cac_timer_running = (0 as u8);
    }
    __qdf_trace_noop((((57 as i32)) as u32), ((b"sapdfs: Sending eSAP_DFS_CHANNEL_CAC_END for target_chan_freq = %d on sapctx[%pK]\0".as_ptr()) as *const u8), (*(sap_ctx)).chan_freq, sap_ctx);
    (sap_event).event = (((15 as i32)) as u32);
    (sap_event).params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (sap_event).u1 = (0 as u32);
    (sap_event).u2 = (0 as u32);
    sap_fsm(sap_ctx, (((&raw mut (sap_event))) as *mut sap_sm_event));
}

// source line 5034
unsafe extern "C" fn sap_stop_dfs_cac_timer(mut sap_ctx: *mut sap_context) -> i32 {
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    if (!(!(sap_ctx).is_null())) {
        return (0 as i32);
    }
    mac = sap_get_mac_context();
    if (!(!(mac).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC context\0".as_ptr()) as *const u8), ((b"sap_stop_dfs_cac_timer\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    if (*(sap_ctx)).dfs_cac_offload {
        (((*(mac)).sap).SapDfsInfo).is_dfs_cac_timer_running = (0 as u8);
        return (0 as i32);
    }
    if (((((21 as i32)) as u32)) != (qdf_mc_timer_get_current_state((((&raw mut (((*(mac)).sap).SapDfsInfo).sap_dfs_cac_timer)) as *mut qdf_mc_timer_s)))) {
        return (0 as i32);
    }
    qdf_mc_timer_stop((((&raw mut (((*(mac)).sap).SapDfsInfo).sap_dfs_cac_timer)) as *mut qdf_mc_timer_s));
    (((*(mac)).sap).SapDfsInfo).is_dfs_cac_timer_running = (0 as u8);
    qdf_mc_timer_destroy((((&raw mut (((*(mac)).sap).SapDfsInfo).sap_dfs_cac_timer)) as *mut qdf_mc_timer_s));
    return (0 as i32);
}

// source line 5069
unsafe extern "C" fn sap_start_dfs_cac_timer(mut sap_ctx: *mut sap_context) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut cac_dur: u32 = 0 as u32;
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut dfs_region: u32 = 0 as u32;
    '__lbl_destroy_timer: {
        if (!(!(sap_ctx).is_null())) {
            qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null sap_ctx\0".as_ptr()) as *const u8), ((b"sap_start_dfs_cac_timer\0".as_ptr()) as *const u8));
            return (0 as i32);
        }
        mac = sap_get_mac_context();
        if (!(!(mac).is_null())) {
            qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC context\0".as_ptr()) as *const u8), ((b"sap_start_dfs_cac_timer\0".as_ptr()) as *const u8));
            return (0 as i32);
        }
        if (*(sap_ctx)).dfs_cac_offload {
            __qdf_trace_noop((((57 as i32)) as u32), ((b"cac timer offloaded to firmware\0".as_ptr()) as *const u8));
            (((*(mac)).sap).SapDfsInfo).is_dfs_cac_timer_running = (((1 as i32)) as u8);
            return (1 as i32);
        }
        sap_get_cac_dur_dfs_region(sap_ctx, (((&raw mut (cac_dur))) as *mut u32), (((&raw mut (dfs_region))) as *mut u32), (*(sap_ctx)).chan_freq, (((&raw mut (*(sap_ctx)).ch_params)) as *mut ch_params));
        if (((0 as u32)) == (cac_dur)) {
            return (0 as i32);
        }
        __qdf_trace_noop((((57 as i32)) as u32), ((b"sapdfs: SAP_DFS_CHANNEL_CAC_START on CH freq %d, CAC_DUR-%d sec\0".as_ptr()) as *const u8), (*(sap_ctx)).chan_freq, { let __a: u32 = cac_dur; let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b });
        qdf_mc_timer_init((((&raw mut (((*(mac)).sap).SapDfsInfo).sap_dfs_cac_timer)) as *mut qdf_mc_timer_s), (0 as u32), Some(sap_dfs_cac_timer_callback), ((MAC_HANDLE(mac)) as *mut core::ffi::c_void));
        status = qdf_mc_timer_start((((&raw mut (((*(mac)).sap).SapDfsInfo).sap_dfs_cac_timer)) as *mut qdf_mc_timer_s), cac_dur);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to start cac timer\0".as_ptr()) as *const u8), ((b"sap_start_dfs_cac_timer\0".as_ptr()) as *const u8));
            break '__lbl_destroy_timer;
        }
        (((*(mac)).sap).SapDfsInfo).is_dfs_cac_timer_running = (((1 as i32)) as u8);
        return (0 as i32);
    } // label: destroy_timer
    (((*(mac)).sap).SapDfsInfo).is_dfs_cac_timer_running = (0 as u8);
    qdf_mc_timer_destroy((((&raw mut (((*(mac)).sap).SapDfsInfo).sap_dfs_cac_timer)) as *mut qdf_mc_timer_s));
    return (1 as i32);
    0 as i32
}

// source line 5132
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sap_init_dfs_channel_nol_list(mut sap_ctx: *mut sap_context) -> u32 {
    let mut mac: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    if (!(!(sap_ctx).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid SAP context\0".as_ptr()) as *const u8), ((b"sap_init_dfs_channel_nol_list\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    mac = sap_get_mac_context();
    if (!(!(mac).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid MAC context\0".as_ptr()) as *const u8), ((b"sap_init_dfs_channel_nol_list\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    utils_dfs_init_nol((*(mac)).pdev);
    return (0 as u32);
}

// source line 5158
unsafe extern "C" fn sap_is_active(mut sap_ctx: *mut sap_context) -> bool {
    return (((*(sap_ctx)).fsm_state) != ((0 as u32)));
}

// source line 5167
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sap_get_total_number_sap_intf(mut mac_handle: *mut opaque_mac_handle) -> u8 {
    let mut mac: *mut mac_context = MAC_CONTEXT(mac_handle);
    let mut intf: u8 = (0 as u8);
    let mut intf_count: u8 = (0 as u8);
    let mut sap_context: *mut sap_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_context);
    {
        intf = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = intf; let __nv = (__old).wrapping_add(1); intf = __nv; __old }; }
            if !(((((intf) as i32)) < ((6 as i32)))) { break '__kf_loop_1; }
            if (((((((((1 as i32)) as u32)) == (((*((((&raw mut ((*(mac)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((intf) as isize))).sapPersona))) || ((((((3 as i32)) as u32)) == (((*((((&raw mut ((*(mac)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((intf) as isize))).sapPersona))))) && (!(((*((((&raw mut ((*(mac)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((intf) as isize))).sap_context).is_null())) {
                sap_context = ((((*((((&raw mut ((*(mac)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((intf) as isize))).sap_context) as *mut sap_context);
                if (!(sap_is_active(sap_context))) {
                    continue '__kf_loop_1;
                }
                { let __old = intf_count; let __nv = (__old).wrapping_add(1); intf_count = __nv; __old };
            }
        }
    }
    return intf_count;
}

// source line 5201
#[unsafe(no_mangle)]
pub unsafe extern "C" fn is_concurrent_sap_ready_for_channel_change(mut mac_handle: *mut opaque_mac_handle, mut sap_ctx: *mut sap_context) -> bool {
    let mut mac: *mut mac_context = MAC_CONTEXT(mac_handle);
    let mut sap_context: *mut sap_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_context);
    let mut intf: u8 = (0 as u8);
    {
        intf = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = intf; let __nv = (__old).wrapping_add(1); intf = __nv; __old }; }
            if !(((((intf) as i32)) < ((6 as i32)))) { break '__kf_loop_1; }
            if (((((((((1 as i32)) as u32)) == (((*((((&raw mut ((*(mac)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((intf) as isize))).sapPersona))) || ((((((3 as i32)) as u32)) == (((*((((&raw mut ((*(mac)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((intf) as isize))).sapPersona))))) && (!(((*((((&raw mut ((*(mac)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((intf) as isize))).sap_context).is_null())) {
                sap_context = ((((*((((&raw mut ((*(mac)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((intf) as isize))).sap_context) as *mut sap_context);
                if (!(sap_is_active(sap_context))) {
                    continue '__kf_loop_1;
                }
                if ((sap_context) == (sap_ctx)) {
                    qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sapCtx matched [%pK]\0".as_ptr()) as *const u8), ((b"is_concurrent_sap_ready_for_channel_change\0".as_ptr()) as *const u8), sap_ctx);
                    continue '__kf_loop_1;
                } else {
                    qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: concurrent sapCtx[%pK] didn't matche with [%pK]\0".as_ptr()) as *const u8), ((b"is_concurrent_sap_ready_for_channel_change\0".as_ptr()) as *const u8), sap_context, sap_ctx);
                    return (*(sap_context)).is_sap_ready_for_chnl_chng;
                }
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 5241
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sap_is_conc_sap_doing_scc_dfs(mut mac_handle: *mut opaque_mac_handle, mut given_sapctx: *mut sap_context) -> bool {
    let mut mac: *mut mac_context = MAC_CONTEXT(mac_handle);
    let mut sap_ctx: *mut sap_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_context);
    let mut intf: u8 = (0 as u8);
    let mut scc_dfs_counter: u8 = (0 as u8);
    let mut ch_freq: u32 = (*(given_sapctx)).chan_freq;
    if (!(wlan_reg_is_dfs_for_freq((*(mac)).pdev, ch_freq))) {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"skip this loop as provided channel is non-dfs\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    {
        intf = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = intf; let __nv = (__old).wrapping_add(1); intf = __nv; __old }; }
            if !(((((intf) as i32)) < ((6 as i32)))) { break '__kf_loop_1; }
            if (((((((1 as i32)) as u32)) != (((*((((&raw mut ((*(mac)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((intf) as isize))).sapPersona))) && ((((((3 as i32)) as u32)) != (((*((((&raw mut ((*(mac)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((intf) as isize))).sapPersona)))) {
                continue '__kf_loop_1;
            }
            if (!(!(((*((((&raw mut ((*(mac)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((intf) as isize))).sap_context).is_null())) {
                continue '__kf_loop_1;
            }
            sap_ctx = ((((*((((&raw mut ((*(mac)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((intf) as isize))).sap_context) as *mut sap_context);
            if (!(sap_is_active(sap_ctx))) {
                continue '__kf_loop_1;
            }
            if ((sap_ctx) == (given_sapctx)) {
                continue '__kf_loop_1;
            }
            if (((*(given_sapctx)).chan_freq) == ((*(sap_ctx)).chan_freq)) {
                { let __old = scc_dfs_counter; let __nv = (__old).wrapping_add(1); scc_dfs_counter = __nv; __old };
            }
        }
    }
    if (scc_dfs_counter) != 0 {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 5285
unsafe extern "C" fn sap_build_rnrie_config(mut sap_bss_cfg: *mut start_bss_config, mut config: *mut sap_config) {
    ((*(sap_bss_cfg)).rnrie).length = (*(config)).rnrielen;
    if ((*(config)).rnrielen) != 0 {
        qdf_mem_copy((((((&raw mut ((*(sap_bss_cfg)).rnrie).rnriedata)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(config)).rnrie)) as *mut u8)) as *const core::ffi::c_void), (((*(config)).rnrielen) as u32));
    }
}

// source line 5312
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sap_build_start_bss_config(mut sap_bss_cfg: *mut start_bss_config, mut config: *mut sap_config) {
    qdf_mem_zero((((((&raw mut ((*(sap_bss_cfg)).ssId).ssId)) as *mut [u8; 33])) as *mut core::ffi::c_void), (((33u64)) as u32));
    core::ptr::write_unaligned(((&raw mut ((*(sap_bss_cfg)).ssId).length)) as *mut u8, core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*(config)).SSIDinfo).ssid)) as *mut sap_SSID)).length)) as *const u8));
    qdf_mem_copy((((((&raw mut ((*(sap_bss_cfg)).ssId).ssId)) as *mut [u8; 33])) as *mut core::ffi::c_void), (((((&raw mut (*(((&raw mut ((*(config)).SSIDinfo).ssid)) as *mut sap_SSID)).ssId)) as *mut u8)) as *const core::ffi::c_void), ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*(config)).SSIDinfo).ssid)) as *mut sap_SSID)).length)) as *const u8)) as u32));
    if (((*(config)).authType) == ((((1 as i32)) as u32))) {
        (*(sap_bss_cfg)).authType = (((1 as i32)) as u32);
    } else {
        if (((*(config)).authType) == ((0 as u32))) {
            (*(sap_bss_cfg)).authType = (0 as u32);
        } else {
            (*(sap_bss_cfg)).authType = (((9 as i32)) as u32);
        }
    }
    (*(sap_bss_cfg)).beaconInterval = (((*(config)).beacon_int) as u16);
    (*(sap_bss_cfg)).privacy = (((*(config)).privacy) as u8);
    (*(sap_bss_cfg)).ssidHidden = core::ptr::read_unaligned(((&raw mut ((*(config)).SSIDinfo).ssidHidden)) as *const u8);
    (*(sap_bss_cfg)).dtimPeriod = (((*(config)).dtim_period) as u32);
    (*(sap_bss_cfg)).wps_state = (*(config)).wps_state;
    (*(sap_bss_cfg)).beacon_tx_rate = (*(config)).beacon_tx_rate;
    ((*(sap_bss_cfg)).rsnIE).length = (*(config)).RSNWPAReqIELength;
    if ((*(config)).RSNWPAReqIELength) != 0 {
        qdf_mem_copy((((((&raw mut ((*(sap_bss_cfg)).rsnIE).rsnIEdata)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(config)).RSNWPAReqIE)) as *mut u8)) as *const core::ffi::c_void), (((*(config)).RSNWPAReqIELength) as u32));
    }
    if (((((((*(config)).probeRespIEsBufferLen) as i32)) > ((0 as i32)))) && (!((*(config)).pProbeRespIEsBuffer).is_null())) {
        ((*(sap_bss_cfg)).add_ie_params).probeRespDataLen = (*(config)).probeRespIEsBufferLen;
        ((*(sap_bss_cfg)).add_ie_params).probeRespData_buff = (((*(config)).pProbeRespIEsBuffer) as *mut u8);
    } else {
        ((*(sap_bss_cfg)).add_ie_params).probeRespDataLen = (0 as u16);
        ((*(sap_bss_cfg)).add_ie_params).probeRespData_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    if (((((((*(config)).assocRespIEsLen) as i32)) > ((0 as i32)))) && (!((*(config)).pAssocRespIEsBuffer).is_null())) {
        ((*(sap_bss_cfg)).add_ie_params).assocRespDataLen = (*(config)).assocRespIEsLen;
        ((*(sap_bss_cfg)).add_ie_params).assocRespData_buff = (((*(config)).pAssocRespIEsBuffer) as *mut u8);
    } else {
        ((*(sap_bss_cfg)).add_ie_params).assocRespDataLen = (0 as u16);
        ((*(sap_bss_cfg)).add_ie_params).assocRespData_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    if (((((((*(config)).probeRespBcnIEsLen) as i32)) > ((0 as i32)))) && (!((*(config)).pProbeRespBcnIEsBuffer).is_null())) {
        ((*(sap_bss_cfg)).add_ie_params).probeRespBCNDataLen = (*(config)).probeRespBcnIEsLen;
        ((*(sap_bss_cfg)).add_ie_params).probeRespBCNData_buff = (((*(config)).pProbeRespBcnIEsBuffer) as *mut u8);
    } else {
        ((*(sap_bss_cfg)).add_ie_params).probeRespBCNDataLen = (0 as u16);
        ((*(sap_bss_cfg)).add_ie_params).probeRespBCNData_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    if (core::ptr::read_unaligned(((&raw mut ((*(config)).supported_rates).numRates)) as *const u8)) != 0 {
        qdf_mem_copy((((((&raw mut ((*(sap_bss_cfg)).operationalRateSet).rate)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(config)).supported_rates).rate)) as *mut u8)) as *const core::ffi::c_void), ((core::ptr::read_unaligned(((&raw mut ((*(config)).supported_rates).numRates)) as *const u8)) as u32));
        core::ptr::write_unaligned(((&raw mut ((*(sap_bss_cfg)).operationalRateSet).numRates)) as *mut u8, core::ptr::read_unaligned(((&raw mut ((*(config)).supported_rates).numRates)) as *const u8));
    }
    if (core::ptr::read_unaligned(((&raw mut ((*(config)).extended_rates).numRates)) as *const u8)) != 0 {
        qdf_mem_copy((((((&raw mut ((*(sap_bss_cfg)).extendedRateSet).rate)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(config)).extended_rates).rate)) as *mut u8)) as *const core::ffi::c_void), ((core::ptr::read_unaligned(((&raw mut ((*(config)).extended_rates).numRates)) as *const u8)) as u32));
        core::ptr::write_unaligned(((&raw mut ((*(sap_bss_cfg)).extendedRateSet).numRates)) as *mut u8, core::ptr::read_unaligned(((&raw mut ((*(config)).extended_rates).numRates)) as *const u8));
    }
    sap_build_rnrie_config(sap_bss_cfg, config);
    return;
}

