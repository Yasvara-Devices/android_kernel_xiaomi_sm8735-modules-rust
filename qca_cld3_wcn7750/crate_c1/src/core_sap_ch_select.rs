// ===========================================================================
// LAYER 1: Module Core Logic — sap_ch_select
// Source: qcom/opensource/wlan/qcacld-3.0/core/sap/src/sap_ch_select.c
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
    #[unsafe(no_mangle)]
    pub static mut acs_ht40_channels5_g: [sapAcsChannelInfo; 12] = unsafe { { let mut __init: [sapAcsChannelInfo; 12] = core::mem::zeroed();
__init[0].chStartNum = (((36 as i32)) as u16);
__init[0].weight = (((26664 as i32)) as u32);
__init[1].chStartNum = (((44 as i32)) as u16);
__init[1].weight = (((26664 as i32)) as u32);
__init[2].chStartNum = (((52 as i32)) as u16);
__init[2].weight = (((26664 as i32)) as u32);
__init[3].chStartNum = (((60 as i32)) as u16);
__init[3].weight = (((26664 as i32)) as u32);
__init[4].chStartNum = (((100 as i32)) as u16);
__init[4].weight = (((26664 as i32)) as u32);
__init[5].chStartNum = (((108 as i32)) as u16);
__init[5].weight = (((26664 as i32)) as u32);
__init[6].chStartNum = (((116 as i32)) as u16);
__init[6].weight = (((26664 as i32)) as u32);
__init[7].chStartNum = (((124 as i32)) as u16);
__init[7].weight = (((26664 as i32)) as u32);
__init[8].chStartNum = (((132 as i32)) as u16);
__init[8].weight = (((26664 as i32)) as u32);
__init[9].chStartNum = (((140 as i32)) as u16);
__init[9].weight = (((26664 as i32)) as u32);
__init[10].chStartNum = (((149 as i32)) as u16);
__init[10].weight = (((26664 as i32)) as u32);
__init[11].chStartNum = (((157 as i32)) as u16);
__init[11].weight = (((26664 as i32)) as u32);
__init } };
    #[unsafe(no_mangle)]
    pub static mut acs_ht80_channels: [sapAcsChannelInfo; 6] = unsafe { { let mut __init: [sapAcsChannelInfo; 6] = core::mem::zeroed();
__init[0].chStartNum = (((36 as i32)) as u16);
__init[0].weight = (((26664 as i32)) as u32);
__init[1].chStartNum = (((52 as i32)) as u16);
__init[1].weight = (((26664 as i32)) as u32);
__init[2].chStartNum = (((100 as i32)) as u16);
__init[2].weight = (((26664 as i32)) as u32);
__init[3].chStartNum = (((116 as i32)) as u16);
__init[3].weight = (((26664 as i32)) as u32);
__init[4].chStartNum = (((132 as i32)) as u16);
__init[4].weight = (((26664 as i32)) as u32);
__init[5].chStartNum = (((149 as i32)) as u16);
__init[5].weight = (((26664 as i32)) as u32);
__init } };
    #[unsafe(no_mangle)]
    pub static mut acs_vht160_channels: [sapAcsChannelInfo; 2] = unsafe { { let mut __init: [sapAcsChannelInfo; 2] = core::mem::zeroed();
__init[0].chStartNum = (((36 as i32)) as u16);
__init[0].weight = (((26664 as i32)) as u32);
__init[1].chStartNum = (((100 as i32)) as u16);
__init[1].weight = (((26664 as i32)) as u32);
__init } };
    #[unsafe(no_mangle)]
    pub static mut acs_ht40_channels24_g: [sapAcsChannelInfo; 5] = unsafe { { let mut __init: [sapAcsChannelInfo; 5] = core::mem::zeroed();
__init[0].chStartNum = (((1 as i32)) as u16);
__init[0].weight = (((26664 as i32)) as u32);
__init[1].chStartNum = (((2 as i32)) as u16);
__init[1].weight = (((26664 as i32)) as u32);
__init[2].chStartNum = (((3 as i32)) as u16);
__init[2].weight = (((26664 as i32)) as u32);
__init[3].chStartNum = (((4 as i32)) as u16);
__init[3].weight = (((26664 as i32)) as u32);
__init[4].chStartNum = (((9 as i32)) as u16);
__init[4].weight = (((26664 as i32)) as u32);
__init } };
}
pub use __globals::acs_ht40_channels5_g;
pub use __globals::acs_ht80_channels;
pub use __globals::acs_vht160_channels;
pub use __globals::acs_ht40_channels24_g;

// source line 384
unsafe extern "C" fn sap_select_preferred_channel_from_channel_list(mut best_ch_freq: u32, mut sap_ctx: *mut sap_context, mut spectinfo_param: *mut sap_sel_ch_info) -> u32 {
    if (((((!(!((*((*(sap_ctx)).acs_cfg)).freq_list).is_null()))) || ((!(!(spectinfo_param).is_null()))))) || ((!(((*((*(sap_ctx)).acs_cfg)).ch_list_count) != 0)))) {
        return best_ch_freq;
    }
    if wlansap_is_channel_present_in_acs_list(best_ch_freq, (*((*(sap_ctx)).acs_cfg)).freq_list, (*((*(sap_ctx)).acs_cfg)).ch_list_count) {
        return best_ch_freq;
    }
    return (0 as u32);
}

// source line 423
unsafe extern "C" fn sap_chan_sel_init(mut mac: *mut mac_context, mut ch_info_params: *mut sap_sel_ch_info, mut sap_ctx: *mut sap_context, mut ignore_acs_range: bool) -> bool {
    let mut ch_info: *mut sap_ch_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_ch_info);
    let mut ch_list: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut num_chan: u16 = (0 as u16);
    let mut include_dfs_ch: bool = ((1 as i32)) != 0;
    let mut sta_sap_scc_on_dfs_chnl_config_value: u8 = 0 as u8;
    let mut ch_support_puncture: bool = false;
    let mut len: u32 = (0 as u32);
    let mut num_freq: u8 = (0 as u8);
    let mut info: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut mode: u32 = wlan_get_opmode_from_vdev_id((*(mac)).pdev, (*(sap_ctx)).vdev_id);
    if ((mode) == ((((18 as i32)) as u32))) {
        return ((0 as i32)) != 0;
    }
    (*(ch_info_params)).num_ch = (((*(mac)).scan).base_channels).numChannels;
    ch_info = ((__qdf_mem_malloc((((((*(ch_info_params)).num_ch) as u64)).wrapping_mul((24u64))), ((b"sap_chan_sel_init\0".as_ptr()) as *const u8), (((448 as i32)) as u32))) as *mut sap_ch_info);
    if (!(!(ch_info).is_null())) {
        return ((0 as i32)) != 0;
    }
    (*(ch_info_params)).ch_info = ch_info;
    ch_list = (((&raw mut (((*(mac)).scan).base_channels).channel_freq_list)) as *mut u32);
    policy_mgr_get_sta_sap_scc_on_dfs_chnl((*(mac)).psoc, (((&raw mut (sta_sap_scc_on_dfs_chnl_config_value))) as *mut u8));
    if (((!(((*((*(mac)).mlme_cfg)).dfs_cfg).dfs_master_capable))) || ((((((2 as i32)) as u32)) == ((*(sap_ctx)).dfs_mode)))) {
        include_dfs_ch = ((0 as i32)) != 0;
    }
    info = ((__qdf_mem_malloc((((150 as i32)) as u64), ((b"sap_chan_sel_init\0".as_ptr()) as *const u8), (((467 as i32)) as u32))) as *mut u8);
    if (!(!(info).is_null())) {
        return ((0 as i32)) != 0;
    }
    {
        num_chan = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { { let __old = num_chan; let __nv = (__old).wrapping_add(1); num_chan = __nv; __old }; { let __old = ch_list; let __nv = (__old).wrapping_offset(1); ch_list = __nv; __old } }; { let __old = ch_info; let __nv = (__old).wrapping_offset(1); ch_info = __nv; __old } }; }
            if !(((((num_chan) as i32)) < ((((*(ch_info_params)).num_ch) as i32)))) { break '__kf_loop_1; }
            ch_support_puncture = ((0 as i32)) != 0;
            (*(ch_info)).chan_freq = (*(ch_list));
            (*(ch_info)).rssi_agr = ((100 as i32)).wrapping_neg();
            (*(ch_info)).weight = (((26664 as i32)) as u32);
            if ((len) >= ((((139 as i32)) as u32))) {
                __qdf_trace_noop((((57 as i32)) as u32), ((b"ACS Invalid freq(%d): %s\0".as_ptr()) as *const u8), ((num_freq) as i32), info);
                num_freq = (0 as u8);
                len = (0 as u32);
            }
            if sap_dfs_is_channel_in_nol_list(sap_ctx, (*(ch_list)), (0 as u32)) {
                if sap_acs_is_puncture_applicable((*(sap_ctx)).acs_cfg) {
                    ch_support_puncture = ((1 as i32)) != 0;
                    { let __old = len; let __nv = __old.wrapping_add(((scnprintf((info).wrapping_offset((len) as isize), (((((((150 as i32)) as u32)).wrapping_sub(len))) as u64), ((b"%d[%d] \0".as_ptr()) as *const u8), (*(ch_list)), (1 as i32))) as u32)); len = __nv; __nv };
                    { let __old = num_freq; let __nv = (__old).wrapping_add(1); num_freq = __nv; __old };
                } else {
                    { let __old = len; let __nv = __old.wrapping_add(((scnprintf((info).wrapping_offset((len) as isize), (((((((150 as i32)) as u32)).wrapping_sub(len))) as u64), ((b"%d[%d] \0".as_ptr()) as *const u8), (*(ch_list)), (0 as i32))) as u32)); len = __nv; __nv };
                    { let __old = num_freq; let __nv = (__old).wrapping_add(1); num_freq = __nv; __old };
                    continue '__kf_loop_1;
                }
            }
            if (((!(include_dfs_ch))) || (((((((sta_sap_scc_on_dfs_chnl_config_value) as i32)) == ((1 as i32)))) && ((!(policy_mgr_is_sta_sap_scc((*(mac)).psoc, (*(ch_info)).chan_freq, ((1 as i32)) != 0))))))) {
                if wlan_reg_is_dfs_for_freq((*(mac)).pdev, (*(ch_info)).chan_freq) {
                    { let __old = len; let __nv = __old.wrapping_add(((scnprintf((info).wrapping_offset((len) as isize), (((((((150 as i32)) as u32)).wrapping_sub(len))) as u64), ((b"%d[%d] \0".as_ptr()) as *const u8), (*(ch_info)).chan_freq, (2 as i32))) as u32)); len = __nv; __nv };
                    { let __old = num_freq; let __nv = (__old).wrapping_add(1); num_freq = __nv; __old };
                    continue '__kf_loop_1;
                }
            }
            if (!(policy_mgr_is_sap_freq_allowed((*(mac)).psoc, mode, (*(ch_list))))) {
                if sap_acs_is_puncture_applicable((*(sap_ctx)).acs_cfg) {
                    ch_support_puncture = ((1 as i32)) != 0;
                    { let __old = len; let __nv = __old.wrapping_add(((scnprintf((info).wrapping_offset((len) as isize), (((((((150 as i32)) as u32)).wrapping_sub(len))) as u64), ((b"%d[%d] \0".as_ptr()) as *const u8), (*(ch_list)), (4 as i32))) as u32)); len = __nv; __nv };
                    { let __old = num_freq; let __nv = (__old).wrapping_add(1); num_freq = __nv; __old };
                } else {
                    { let __old = len; let __nv = __old.wrapping_add(((scnprintf((info).wrapping_offset((len) as isize), (((((((150 as i32)) as u32)).wrapping_sub(len))) as u64), ((b"%d[%d] \0".as_ptr()) as *const u8), (*(ch_list)), (3 as i32))) as u32)); len = __nv; __nv };
                    { let __old = num_freq; let __nv = (__old).wrapping_add(1); num_freq = __nv; __old };
                    continue '__kf_loop_1;
                }
            }
            if (((((*(ch_list))) == ((((2484 as i32)) as u32)))) && ((((((4 as i32)) as u32)) != ((*(sap_ctx)).phyMode)))) {
                { let __old = len; let __nv = __old.wrapping_add(((scnprintf((info).wrapping_offset((len) as isize), (((((((150 as i32)) as u32)).wrapping_sub(len))) as u64), ((b"%d[%d] \0".as_ptr()) as *const u8), (*(ch_list)), (5 as i32))) as u32)); len = __nv; __nv };
                { let __old = num_freq; let __nv = (__old).wrapping_add(1); num_freq = __nv; __old };
                continue '__kf_loop_1;
            }
            if wlan_reg_is_dsrc_freq((*(ch_info)).chan_freq) {
                { let __old = len; let __nv = __old.wrapping_add(((scnprintf((info).wrapping_offset((len) as isize), (((((((150 as i32)) as u32)).wrapping_sub(len))) as u64), ((b"%d[%d] \0".as_ptr()) as *const u8), (*(ch_info)).chan_freq, (6 as i32))) as u32)); len = __nv; __nv };
                { let __old = num_freq; let __nv = (__old).wrapping_add(1); num_freq = __nv; __old };
                continue '__kf_loop_1;
            }
            if (!(policy_mgr_is_sap_go_interface_allowed_on_indoor((*(mac)).pdev, sap_context::__fld_get_sessionId(((sap_ctx) as *const sap_context)), (*(ch_list))))) {
                { let __old = len; let __nv = __old.wrapping_add(((scnprintf((info).wrapping_offset((len) as isize), (((((((150 as i32)) as u32)).wrapping_sub(len))) as u64), ((b"%d[%d] \0".as_ptr()) as *const u8), (*(ch_list)), (7 as i32))) as u32)); len = __nv; __nv };
                { let __old = num_freq; let __nv = (__old).wrapping_add(1); num_freq = __nv; __old };
                continue '__kf_loop_1;
            }
            if (((!(ignore_acs_range))) && ((!(wlansap_is_channel_present_in_acs_list((*(ch_list)), (*((*(sap_ctx)).acs_cfg)).freq_list, (*((*(sap_ctx)).acs_cfg)).ch_list_count))))) {
                if wlansap_is_channel_present_in_acs_list((*(ch_info)).chan_freq, (*((*(sap_ctx)).acs_cfg)).master_freq_list, (*((*(sap_ctx)).acs_cfg)).master_ch_list_count) {
                    (*(ch_info)).weight = (((26663 as i32)) as u32);
                } else {
                    { let __old = len; let __nv = __old.wrapping_add(((scnprintf((info).wrapping_offset((len) as isize), (((((((150 as i32)) as u32)).wrapping_sub(len))) as u64), ((b"%d[%d] \0".as_ptr()) as *const u8), (*(ch_list)), (8 as i32))) as u32)); len = __nv; __nv };
                    { let __old = num_freq; let __nv = (__old).wrapping_add(1); num_freq = __nv; __old };
                    continue '__kf_loop_1;
                }
            }
            (*(ch_info)).valid = ((1 as i32)) != 0;
            if (!(ch_support_puncture)) {
                (*(ch_info)).weight = (0 as u32);
            }
        }
    }
    if (len) != 0 {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"ACS Invalid freq(%d): %s\0".as_ptr()) as *const u8), ((num_freq) as i32), info);
    }
    __qdf_mem_free(((info) as *mut core::ffi::c_void));
    return ((1 as i32)) != 0;
}

// source line 633
unsafe extern "C" fn sapweight_rssi_count(mut sap_ctx: *mut sap_context, mut rssi: i8, mut count: u16) -> u32 {
    let mut rssiWeight: i32 = (0 as i32);
    let mut countWeight: i32 = (0 as i32);
    let mut rssicountWeight: u32 = (0 as u32);
    let mut auto_chnl_select_weight: u32 = (*(sap_ctx)).auto_channel_select_weight;
    let mut softap_rssi_weight_cfg: u8 = 0 as u8;
    let mut softap_count_weight_cfg: u8 = 0 as u8;
    let mut softap_rssi_weight_local: u8 = 0 as u8;
    let mut softap_count_weight_local: u8 = 0 as u8;
    softap_rssi_weight_cfg = (((((*(sap_ctx)).auto_channel_select_weight) & ((((15 as i32)) as u32)))) as u8);
    softap_count_weight_cfg = (((((((*(sap_ctx)).auto_channel_select_weight) & ((((240 as i32)) as u32)))) >> (((4 as i32)) as u32))) as u8);
    softap_rssi_weight_local = (((((({ let __a: u32 = ((((((((((softap_rssi_weight_cfg) as i32)) << (((4 as i32)) as u32))).wrapping_mul((240 as i32)))) as u32)).wrapping_add((((((((((((((((((*(sap_ctx)).auto_channel_select_weight) & ((((15 as i32)) as u32)))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((240 as i32)) as u32)))) >> (((4 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((3840 as i32)) as u32)))) >> (((8 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((61440 as i32)) as u32)))) >> (((12 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((983040 as i32)) as u32)))) >> (((16 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((15728640 as i32)) as u32)))) >> (((20 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((251658240 as i32)) as u32)))) >> (((24 as i32)) as u32))))) >> (((1 as i32)) as u32)))); let __b: u32 = (((((((((((((((*(sap_ctx)).auto_channel_select_weight) & ((((15 as i32)) as u32)))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((240 as i32)) as u32)))) >> (((4 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((3840 as i32)) as u32)))) >> (((8 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((61440 as i32)) as u32)))) >> (((12 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((983040 as i32)) as u32)))) >> (((16 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((15728640 as i32)) as u32)))) >> (((20 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((251658240 as i32)) as u32)))) >> (((24 as i32)) as u32)))); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((8 as i32)) as u32)))) >> (((4 as i32)) as u32))) as u8);
    softap_count_weight_local = (((((({ let __a: u32 = ((((((((((softap_count_weight_cfg) as i32)) << (((4 as i32)) as u32))).wrapping_mul((240 as i32)))) as u32)).wrapping_add((((((((((((((((((*(sap_ctx)).auto_channel_select_weight) & ((((15 as i32)) as u32)))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((240 as i32)) as u32)))) >> (((4 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((3840 as i32)) as u32)))) >> (((8 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((61440 as i32)) as u32)))) >> (((12 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((983040 as i32)) as u32)))) >> (((16 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((15728640 as i32)) as u32)))) >> (((20 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((251658240 as i32)) as u32)))) >> (((24 as i32)) as u32))))) >> (((1 as i32)) as u32)))); let __b: u32 = (((((((((((((((*(sap_ctx)).auto_channel_select_weight) & ((((15 as i32)) as u32)))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((240 as i32)) as u32)))) >> (((4 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((3840 as i32)) as u32)))) >> (((8 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((61440 as i32)) as u32)))) >> (((12 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((983040 as i32)) as u32)))) >> (((16 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((15728640 as i32)) as u32)))) >> (((20 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((251658240 as i32)) as u32)))) >> (((24 as i32)) as u32)))); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((8 as i32)) as u32)))) >> (((4 as i32)) as u32))) as u8);
    rssiWeight = (((((({ let __a: u32 = (({ let __a: u32 = ((((((((((((softap_rssi_weight_cfg) as i32)) << (((4 as i32)) as u32))).wrapping_mul((240 as i32)))).wrapping_mul(((((rssi) as i32)).wrapping_sub(((100 as i32)).wrapping_neg()))))) as u32)).wrapping_add((((((((((((((((((*(sap_ctx)).auto_channel_select_weight) & ((((15 as i32)) as u32)))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((240 as i32)) as u32)))) >> (((4 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((3840 as i32)) as u32)))) >> (((8 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((61440 as i32)) as u32)))) >> (((12 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((983040 as i32)) as u32)))) >> (((16 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((15728640 as i32)) as u32)))) >> (((20 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((251658240 as i32)) as u32)))) >> (((24 as i32)) as u32))))) >> (((1 as i32)) as u32)))); let __b: u32 = (((((((((((((((*(sap_ctx)).auto_channel_select_weight) & ((((15 as i32)) as u32)))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((240 as i32)) as u32)))) >> (((4 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((3840 as i32)) as u32)))) >> (((8 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((61440 as i32)) as u32)))) >> (((12 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((983040 as i32)) as u32)))) >> (((16 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((15728640 as i32)) as u32)))) >> (((20 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((251658240 as i32)) as u32)))) >> (((24 as i32)) as u32)))); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((50 as i32)) as u32))); let __b: u32 = (((100 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((8 as i32)) as u32)))) >> (((4 as i32)) as u32))) as i32);
    if ((rssiWeight) > (((softap_rssi_weight_local) as i32))) {
        rssiWeight = ((softap_rssi_weight_local) as i32);
    } else {
        if ((rssiWeight) < ((0 as i32))) {
            rssiWeight = (0 as i32);
        }
    }
    if (!((*((*(sap_ctx)).acs_cfg)).is_linear_bss_count)) {
        countWeight = (((((({ let __a: u32 = (({ let __a: u32 = ((((((((((((softap_count_weight_cfg) as i32)) << (((4 as i32)) as u32))).wrapping_mul((240 as i32)))).wrapping_mul(((count) as i32)))) as u32)).wrapping_add(((((((((((((((((auto_chnl_select_weight) & ((((15 as i32)) as u32)))).wrapping_add(((((auto_chnl_select_weight) & ((((240 as i32)) as u32)))) >> (((4 as i32)) as u32))))).wrapping_add(((((auto_chnl_select_weight) & ((((3840 as i32)) as u32)))) >> (((8 as i32)) as u32))))).wrapping_add(((((auto_chnl_select_weight) & ((((61440 as i32)) as u32)))) >> (((12 as i32)) as u32))))).wrapping_add(((((auto_chnl_select_weight) & ((((983040 as i32)) as u32)))) >> (((16 as i32)) as u32))))).wrapping_add(((((auto_chnl_select_weight) & ((((15728640 as i32)) as u32)))) >> (((20 as i32)) as u32))))).wrapping_add(((((auto_chnl_select_weight) & ((((251658240 as i32)) as u32)))) >> (((24 as i32)) as u32))))) >> (((1 as i32)) as u32)))); let __b: u32 = ((((((((((((((auto_chnl_select_weight) & ((((15 as i32)) as u32)))).wrapping_add(((((auto_chnl_select_weight) & ((((240 as i32)) as u32)))) >> (((4 as i32)) as u32))))).wrapping_add(((((auto_chnl_select_weight) & ((((3840 as i32)) as u32)))) >> (((8 as i32)) as u32))))).wrapping_add(((((auto_chnl_select_weight) & ((((61440 as i32)) as u32)))) >> (((12 as i32)) as u32))))).wrapping_add(((((auto_chnl_select_weight) & ((((983040 as i32)) as u32)))) >> (((16 as i32)) as u32))))).wrapping_add(((((auto_chnl_select_weight) & ((((15728640 as i32)) as u32)))) >> (((20 as i32)) as u32))))).wrapping_add(((((auto_chnl_select_weight) & ((((251658240 as i32)) as u32)))) >> (((24 as i32)) as u32)))); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((30 as i32)) as u32))); let __b: u32 = (((60 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((8 as i32)) as u32)))) >> (((4 as i32)) as u32))) as i32);
    } else {
        countWeight = ((count) as i32);
    }
    if ((((((*((*(sap_ctx)).acs_cfg)).is_linear_rssi) as i32)) != 0) && (((((rssi) as i32)) > ((((((*((*(sap_ctx)).acs_cfg)).linear_rssi_threshold) as i8)) as i32))))) {
        countWeight = ((((count) as i32)).wrapping_mul((2 as i32)));
    }
    if ((countWeight) > (((softap_count_weight_local) as i32))) {
        countWeight = ((softap_count_weight_local) as i32);
    }
    rssicountWeight = ((((rssiWeight).wrapping_add(countWeight))) as u32);
    return rssicountWeight;
}

// source line 701
unsafe extern "C" fn sap_get_channel_status(mut p_mac: *mut mac_context, mut chan_freq: u32) -> *mut channel_status {
    if (!(((*(p_mac)).sap).acs_with_more_param)) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut channel_status);
    }
    return ucfg_mc_cp_stats_get_channel_status((*(p_mac)).pdev, chan_freq);
}

// source line 725
unsafe extern "C" fn sap_clear_channel_status(mut p_mac: *mut mac_context) {
}

// source line 737
unsafe extern "C" fn sap_weight_channel_noise_floor(mut sap_ctx: *mut sap_context, mut channel_stat: *mut channel_status) -> u32 {
    let mut noise_floor_weight: u32 = 0 as u32;
    let mut softap_nf_weight_cfg: u8 = 0 as u8;
    let mut softap_nf_weight_local: u8 = 0 as u8;
    softap_nf_weight_cfg = (((((((*(sap_ctx)).auto_channel_select_weight) & ((((3840 as i32)) as u32)))) >> (((8 as i32)) as u32))) as u8);
    softap_nf_weight_local = (((((({ let __a: u32 = ((((((((((softap_nf_weight_cfg) as i32)) << (((4 as i32)) as u32))).wrapping_mul((240 as i32)))) as u32)).wrapping_add((((((((((((((((((*(sap_ctx)).auto_channel_select_weight) & ((((15 as i32)) as u32)))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((240 as i32)) as u32)))) >> (((4 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((3840 as i32)) as u32)))) >> (((8 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((61440 as i32)) as u32)))) >> (((12 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((983040 as i32)) as u32)))) >> (((16 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((15728640 as i32)) as u32)))) >> (((20 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((251658240 as i32)) as u32)))) >> (((24 as i32)) as u32))))) >> (((1 as i32)) as u32)))); let __b: u32 = (((((((((((((((*(sap_ctx)).auto_channel_select_weight) & ((((15 as i32)) as u32)))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((240 as i32)) as u32)))) >> (((4 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((3840 as i32)) as u32)))) >> (((8 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((61440 as i32)) as u32)))) >> (((12 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((983040 as i32)) as u32)))) >> (((16 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((15728640 as i32)) as u32)))) >> (((20 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((251658240 as i32)) as u32)))) >> (((24 as i32)) as u32)))); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((8 as i32)) as u32)))) >> (((4 as i32)) as u32))) as u8);
    if (((!(!(channel_stat).is_null()))) || ((((*(channel_stat)).channel_freq) == ((0 as u32))))) {
        return ((softap_nf_weight_local) as u32);
    }
    noise_floor_weight = (if (((is_noise_floor_invalid((*(channel_stat)).noise_floor)) as i32)) != 0 { (0 as u32) } else { (((({ let __a: u32 = (({ let __a: u32 = ((((((((((((softap_nf_weight_cfg) as i32)) << (((4 as i32)) as u32))).wrapping_mul((240 as i32)))) as u32)).wrapping_mul((((*(channel_stat)).noise_floor).wrapping_sub(((((120 as i32)).wrapping_neg()) as u32)))))).wrapping_add((((((((((((((((((*(sap_ctx)).auto_channel_select_weight) & ((((15 as i32)) as u32)))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((240 as i32)) as u32)))) >> (((4 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((3840 as i32)) as u32)))) >> (((8 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((61440 as i32)) as u32)))) >> (((12 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((983040 as i32)) as u32)))) >> (((16 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((15728640 as i32)) as u32)))) >> (((20 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((251658240 as i32)) as u32)))) >> (((24 as i32)) as u32))))) >> (((1 as i32)) as u32)))); let __b: u32 = (((((((((((((((*(sap_ctx)).auto_channel_select_weight) & ((((15 as i32)) as u32)))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((240 as i32)) as u32)))) >> (((4 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((3840 as i32)) as u32)))) >> (((8 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((61440 as i32)) as u32)))) >> (((12 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((983040 as i32)) as u32)))) >> (((16 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((15728640 as i32)) as u32)))) >> (((20 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((251658240 as i32)) as u32)))) >> (((24 as i32)) as u32)))); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((30 as i32)) as u32))); let __b: u32 = (((60 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((8 as i32)) as u32)))) >> (((4 as i32)) as u32)) });
    if ((noise_floor_weight) > (((softap_nf_weight_local) as u32))) {
        noise_floor_weight = ((softap_nf_weight_local) as u32);
    }
    return noise_floor_weight;
}

// source line 778
unsafe extern "C" fn sap_weight_channel_free(mut sap_ctx: *mut sap_context, mut channel_stat: *mut channel_status) -> u32 {
    let mut channel_free_weight: u32 = 0 as u32;
    let mut softap_channel_free_weight_cfg: u8 = 0 as u8;
    let mut softap_channel_free_weight_local: u8 = 0 as u8;
    let mut rx_clear_count: u32 = (0 as u32);
    let mut cycle_count: u32 = (0 as u32);
    softap_channel_free_weight_cfg = (((((((*(sap_ctx)).auto_channel_select_weight) & ((((61440 as i32)) as u32)))) >> (((12 as i32)) as u32))) as u8);
    softap_channel_free_weight_local = (((((({ let __a: u32 = ((((((((((softap_channel_free_weight_cfg) as i32)) << (((4 as i32)) as u32))).wrapping_mul((240 as i32)))) as u32)).wrapping_add((((((((((((((((((*(sap_ctx)).auto_channel_select_weight) & ((((15 as i32)) as u32)))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((240 as i32)) as u32)))) >> (((4 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((3840 as i32)) as u32)))) >> (((8 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((61440 as i32)) as u32)))) >> (((12 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((983040 as i32)) as u32)))) >> (((16 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((15728640 as i32)) as u32)))) >> (((20 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((251658240 as i32)) as u32)))) >> (((24 as i32)) as u32))))) >> (((1 as i32)) as u32)))); let __b: u32 = (((((((((((((((*(sap_ctx)).auto_channel_select_weight) & ((((15 as i32)) as u32)))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((240 as i32)) as u32)))) >> (((4 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((3840 as i32)) as u32)))) >> (((8 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((61440 as i32)) as u32)))) >> (((12 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((983040 as i32)) as u32)))) >> (((16 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((15728640 as i32)) as u32)))) >> (((20 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((251658240 as i32)) as u32)))) >> (((24 as i32)) as u32)))); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((8 as i32)) as u32)))) >> (((4 as i32)) as u32))) as u8);
    if (((!(!(channel_stat).is_null()))) || ((((*(channel_stat)).channel_freq) == ((0 as u32))))) {
        return ((softap_channel_free_weight_local) as u32);
    }
    if (*((*(sap_ctx)).acs_cfg)).is_wifi_non_wifi_load_score_enabled {
        rx_clear_count = (*(channel_stat)).rx_clear_count;
    } else {
        rx_clear_count = (((((*(channel_stat)).rx_clear_count).wrapping_sub((*(channel_stat)).tx_frame_count))).wrapping_sub((*(channel_stat)).bss_rx_cycle_count));
    }
    cycle_count = (*(channel_stat)).cycle_count;
    channel_free_weight = (if ((cycle_count) == ((0 as u32))) { (0 as u32) } else { (((({ let __a: u32 = (({ let __a: u32 = ((((((((((((softap_channel_free_weight_cfg) as i32)) << (((4 as i32)) as u32))).wrapping_mul((240 as i32)))) as u32)).wrapping_mul({ let __a: u32 = ((((rx_clear_count) << (((8 as i32)) as u32))).wrapping_add(((cycle_count) >> (((1 as i32)) as u32)))); let __b: u32 = cycle_count; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))).wrapping_add((((((((((((((((((*(sap_ctx)).auto_channel_select_weight) & ((((15 as i32)) as u32)))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((240 as i32)) as u32)))) >> (((4 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((3840 as i32)) as u32)))) >> (((8 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((61440 as i32)) as u32)))) >> (((12 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((983040 as i32)) as u32)))) >> (((16 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((15728640 as i32)) as u32)))) >> (((20 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((251658240 as i32)) as u32)))) >> (((24 as i32)) as u32))))) >> (((1 as i32)) as u32)))); let __b: u32 = (((((((((((((((*(sap_ctx)).auto_channel_select_weight) & ((((15 as i32)) as u32)))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((240 as i32)) as u32)))) >> (((4 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((3840 as i32)) as u32)))) >> (((8 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((61440 as i32)) as u32)))) >> (((12 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((983040 as i32)) as u32)))) >> (((16 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((15728640 as i32)) as u32)))) >> (((20 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((251658240 as i32)) as u32)))) >> (((24 as i32)) as u32)))); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((128 as i32)) as u32))); let __b: u32 = (((256 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((8 as i32)) as u32)))) >> (((4 as i32)) as u32)) });
    if ((channel_free_weight) > (((softap_channel_free_weight_local) as u32))) {
        channel_free_weight = ((softap_channel_free_weight_local) as u32);
    }
    return channel_free_weight;
}

// source line 832
unsafe extern "C" fn sap_weight_channel_txpwr_range(mut sap_ctx: *mut sap_context, mut channel_stat: *mut channel_status) -> u32 {
    let mut txpwr_weight_low_speed: u32 = 0 as u32;
    let mut softap_txpwr_range_weight_cfg: u8 = 0 as u8;
    let mut softap_txpwr_range_weight_local: u8 = 0 as u8;
    softap_txpwr_range_weight_cfg = (((((((*(sap_ctx)).auto_channel_select_weight) & ((((983040 as i32)) as u32)))) >> (((16 as i32)) as u32))) as u8);
    softap_txpwr_range_weight_local = (((((({ let __a: u32 = ((((((((((softap_txpwr_range_weight_cfg) as i32)) << (((4 as i32)) as u32))).wrapping_mul((240 as i32)))) as u32)).wrapping_add((((((((((((((((((*(sap_ctx)).auto_channel_select_weight) & ((((15 as i32)) as u32)))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((240 as i32)) as u32)))) >> (((4 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((3840 as i32)) as u32)))) >> (((8 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((61440 as i32)) as u32)))) >> (((12 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((983040 as i32)) as u32)))) >> (((16 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((15728640 as i32)) as u32)))) >> (((20 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((251658240 as i32)) as u32)))) >> (((24 as i32)) as u32))))) >> (((1 as i32)) as u32)))); let __b: u32 = (((((((((((((((*(sap_ctx)).auto_channel_select_weight) & ((((15 as i32)) as u32)))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((240 as i32)) as u32)))) >> (((4 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((3840 as i32)) as u32)))) >> (((8 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((61440 as i32)) as u32)))) >> (((12 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((983040 as i32)) as u32)))) >> (((16 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((15728640 as i32)) as u32)))) >> (((20 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((251658240 as i32)) as u32)))) >> (((24 as i32)) as u32)))); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((8 as i32)) as u32)))) >> (((4 as i32)) as u32))) as u8);
    if (((!(!(channel_stat).is_null()))) || ((((*(channel_stat)).channel_freq) == ((0 as u32))))) {
        return ((softap_txpwr_range_weight_local) as u32);
    }
    txpwr_weight_low_speed = (if (((*(channel_stat)).chan_tx_pwr_range) == ((0 as u32))) { (0 as u32) } else { (((({ let __a: u32 = (({ let __a: u32 = ((((((((((((softap_txpwr_range_weight_cfg) as i32)) << (((4 as i32)) as u32))).wrapping_mul((240 as i32)))) as u32)).wrapping_mul((((((63 as i32)) as u32)).wrapping_sub((*(channel_stat)).chan_tx_pwr_range))))).wrapping_add((((((((((((((((((*(sap_ctx)).auto_channel_select_weight) & ((((15 as i32)) as u32)))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((240 as i32)) as u32)))) >> (((4 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((3840 as i32)) as u32)))) >> (((8 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((61440 as i32)) as u32)))) >> (((12 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((983040 as i32)) as u32)))) >> (((16 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((15728640 as i32)) as u32)))) >> (((20 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((251658240 as i32)) as u32)))) >> (((24 as i32)) as u32))))) >> (((1 as i32)) as u32)))); let __b: u32 = (((((((((((((((*(sap_ctx)).auto_channel_select_weight) & ((((15 as i32)) as u32)))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((240 as i32)) as u32)))) >> (((4 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((3840 as i32)) as u32)))) >> (((8 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((61440 as i32)) as u32)))) >> (((12 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((983040 as i32)) as u32)))) >> (((16 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((15728640 as i32)) as u32)))) >> (((20 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((251658240 as i32)) as u32)))) >> (((24 as i32)) as u32)))); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((31 as i32)) as u32))); let __b: u32 = (((63 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((8 as i32)) as u32)))) >> (((4 as i32)) as u32)) });
    if ((txpwr_weight_low_speed) > (((softap_txpwr_range_weight_local) as u32))) {
        txpwr_weight_low_speed = ((softap_txpwr_range_weight_local) as u32);
    }
    return txpwr_weight_low_speed;
}

// source line 874
unsafe extern "C" fn sap_weight_channel_txpwr_tput(mut sap_ctx: *mut sap_context, mut channel_stat: *mut channel_status) -> u32 {
    let mut txpwr_weight_high_speed: u32 = 0 as u32;
    let mut softap_txpwr_tput_weight_cfg: u8 = 0 as u8;
    let mut softap_txpwr_tput_weight_local: u8 = 0 as u8;
    softap_txpwr_tput_weight_cfg = (((((((*(sap_ctx)).auto_channel_select_weight) & ((((15728640 as i32)) as u32)))) >> (((20 as i32)) as u32))) as u8);
    softap_txpwr_tput_weight_local = (((((({ let __a: u32 = ((((((((((softap_txpwr_tput_weight_cfg) as i32)) << (((4 as i32)) as u32))).wrapping_mul((240 as i32)))) as u32)).wrapping_add((((((((((((((((((*(sap_ctx)).auto_channel_select_weight) & ((((15 as i32)) as u32)))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((240 as i32)) as u32)))) >> (((4 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((3840 as i32)) as u32)))) >> (((8 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((61440 as i32)) as u32)))) >> (((12 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((983040 as i32)) as u32)))) >> (((16 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((15728640 as i32)) as u32)))) >> (((20 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((251658240 as i32)) as u32)))) >> (((24 as i32)) as u32))))) >> (((1 as i32)) as u32)))); let __b: u32 = (((((((((((((((*(sap_ctx)).auto_channel_select_weight) & ((((15 as i32)) as u32)))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((240 as i32)) as u32)))) >> (((4 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((3840 as i32)) as u32)))) >> (((8 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((61440 as i32)) as u32)))) >> (((12 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((983040 as i32)) as u32)))) >> (((16 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((15728640 as i32)) as u32)))) >> (((20 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((251658240 as i32)) as u32)))) >> (((24 as i32)) as u32)))); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((8 as i32)) as u32)))) >> (((4 as i32)) as u32))) as u8);
    if (((!(!(channel_stat).is_null()))) || ((((*(channel_stat)).channel_freq) == ((0 as u32))))) {
        return ((softap_txpwr_tput_weight_local) as u32);
    }
    txpwr_weight_high_speed = (if (((*(channel_stat)).chan_tx_pwr_throughput) == ((0 as u32))) { (0 as u32) } else { (((({ let __a: u32 = (({ let __a: u32 = ((((((((((((softap_txpwr_tput_weight_cfg) as i32)) << (((4 as i32)) as u32))).wrapping_mul((240 as i32)))) as u32)).wrapping_mul((((((63 as i32)) as u32)).wrapping_sub((*(channel_stat)).chan_tx_pwr_throughput))))).wrapping_add((((((((((((((((((*(sap_ctx)).auto_channel_select_weight) & ((((15 as i32)) as u32)))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((240 as i32)) as u32)))) >> (((4 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((3840 as i32)) as u32)))) >> (((8 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((61440 as i32)) as u32)))) >> (((12 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((983040 as i32)) as u32)))) >> (((16 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((15728640 as i32)) as u32)))) >> (((20 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((251658240 as i32)) as u32)))) >> (((24 as i32)) as u32))))) >> (((1 as i32)) as u32)))); let __b: u32 = (((((((((((((((*(sap_ctx)).auto_channel_select_weight) & ((((15 as i32)) as u32)))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((240 as i32)) as u32)))) >> (((4 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((3840 as i32)) as u32)))) >> (((8 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((61440 as i32)) as u32)))) >> (((12 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((983040 as i32)) as u32)))) >> (((16 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((15728640 as i32)) as u32)))) >> (((20 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((251658240 as i32)) as u32)))) >> (((24 as i32)) as u32)))); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((31 as i32)) as u32))); let __b: u32 = (((63 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((8 as i32)) as u32)))) >> (((4 as i32)) as u32)) });
    if ((txpwr_weight_high_speed) > (((softap_txpwr_tput_weight_local) as u32))) {
        txpwr_weight_high_speed = ((softap_txpwr_tput_weight_local) as u32);
    }
    return txpwr_weight_high_speed;
}

// source line 916
unsafe extern "C" fn sap_weight_channel_status(mut sap_ctx: *mut sap_context, mut channel_stat: *mut channel_status, mut weight_info: *mut chan_stats_weight_info) -> u32 {
    (*(weight_info)).nf_weight = sap_weight_channel_noise_floor(sap_ctx, channel_stat);
    (*(weight_info)).chan_free_weight = sap_weight_channel_free(sap_ctx, channel_stat);
    (*(weight_info)).tx_power_range_weight = sap_weight_channel_txpwr_range(sap_ctx, channel_stat);
    (*(weight_info)).tx_power_tput_weight = sap_weight_channel_txpwr_tput(sap_ctx, channel_stat);
    return (((((((*(weight_info)).nf_weight).wrapping_add((*(weight_info)).chan_free_weight))).wrapping_add((*(weight_info)).tx_power_range_weight))).wrapping_add((*(weight_info)).tx_power_tput_weight));
}

// source line 949
unsafe extern "C" fn sap_update_rssi_bsscount(mut ch_info: *mut sap_ch_info, mut offset: i32, mut sap_24g: bool, mut ch_start: *mut sap_ch_info, mut ch_end: *mut sap_ch_info) {
    let mut chan_info: *mut sap_ch_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_ch_info);
    let mut rssi: i32 = 0 as i32;
    let mut rsssi_effect: i32 = 0 as i32;
    chan_info = (ch_info).wrapping_offset((offset) as isize);
    if ((((!(chan_info).is_null()) && (((chan_info) >= (ch_start))))) && (((chan_info) < (ch_end)))) {
        if (!(wlan_reg_is_same_band_freqs((*(ch_info)).chan_freq, (*(chan_info)).chan_freq))) {
            return;
        }
        { let __lp = ((&raw mut (*(chan_info)).bss_count)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
        match ((offset) as i128) {
            -1 | 1 => '__kf_sw_1: {
                rsssi_effect = (if (((sap_24g) as i32)) != 0 { ((10 as i32)).wrapping_neg() } else { ((20 as i32)).wrapping_neg() });
                break '__kf_sw_1;
            },
            -2 | 2 => '__kf_sw_1: {
                rsssi_effect = (if (((sap_24g) as i32)) != 0 { ((20 as i32)).wrapping_neg() } else { ((30 as i32)).wrapping_neg() });
                break '__kf_sw_1;
            },
            -3 | 3 => '__kf_sw_1: {
                rsssi_effect = (if (((sap_24g) as i32)) != 0 { ((30 as i32)).wrapping_neg() } else { ((40 as i32)).wrapping_neg() });
                break '__kf_sw_1;
            },
            -4 | 4 => '__kf_sw_1: {
                rsssi_effect = (if (((sap_24g) as i32)) != 0 { ((40 as i32)).wrapping_neg() } else { ((50 as i32)).wrapping_neg() });
                break '__kf_sw_1;
            },
            -5 | 5 => '__kf_sw_1: {
                rsssi_effect = ((60 as i32)).wrapping_neg();
                break '__kf_sw_1;
            },
            -6 | 6 => '__kf_sw_1: {
                rsssi_effect = ((70 as i32)).wrapping_neg();
                break '__kf_sw_1;
            },
            -7 | 7 => '__kf_sw_1: {
                rsssi_effect = ((80 as i32)).wrapping_neg();
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                rsssi_effect = (0 as i32);
                break '__kf_sw_1;
            },
        }
        rssi = (((*(ch_info)).rssi_agr).wrapping_add(rsssi_effect));
        if ((if (((*(chan_info)).rssi_agr) < (rssi)) { (1 as i32) } else { (0 as i32) })) != 0 {
            (*(chan_info)).rssi_agr = rssi;
        }
        if (((*(chan_info)).rssi_agr) < (((100 as i32)).wrapping_neg())) {
            (*(chan_info)).rssi_agr = ((100 as i32)).wrapping_neg();
        }
    }
}

// source line 1029
unsafe extern "C" fn sap_update_rssi_bsscount_vht_5G(mut spect_ch: *mut sap_ch_info, mut offset: i32, mut num_ch: u16, mut ch_start: *mut sap_ch_info, mut ch_end: *mut sap_ch_info) {
    let mut ch_offset: i32 = 0 as i32;
    let mut i: u16 = 0 as u16;
    let mut cnt: u16 = 0 as u16;
    if (!((offset) != 0)) {
        return;
    }
    if ((offset) > ((0 as i32))) {
        cnt = num_ch;
    } else {
        cnt = ((((((num_ch) as i32)).wrapping_add((1 as i32)))) as u16);
    }
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((cnt) as i32)))) { break '__kf_loop_1; }
            ch_offset = ((offset).wrapping_add(((i) as i32)));
            if ((ch_offset) == ((0 as i32))) {
                continue '__kf_loop_1;
            }
            sap_update_rssi_bsscount(spect_ch, ch_offset, ((0 as i32)) != 0, ch_start, ch_end);
        }
    }
}

// source line 1072
unsafe extern "C" fn sap_interference_rssi_count_5G(mut spect_ch: *mut sap_ch_info, mut chan_width: u16, mut sec_chan_offset: u16, mut ch_freq0: u32, mut ch_freq1: u32, mut op_chan_freq: u32, mut ch_start: *mut sap_ch_info, mut ch_end: *mut sap_ch_info) {
    let mut num_ch: u16 = 0 as u16;
    let mut offset: i32 = (0 as i32);
    match ((((chan_width) as i32)) as i128) {
        1 => '__kf_sw_1: {
            match ((((sec_chan_offset) as i32)) as i128) {
                1 => '__kf_sw_2: {
                    sap_update_rssi_bsscount(spect_ch, (1 as i32), ((0 as i32)) != 0, ch_start, ch_end);
                    return;
                },
                3 => '__kf_sw_2: {
                    sap_update_rssi_bsscount(spect_ch, ((1 as i32)).wrapping_neg(), ((0 as i32)) != 0, ch_start, ch_end);
                    return;
                },
                _ => {}
            }
            return;
        },
        2 | 4 => '__kf_sw_1: {
            num_ch = (((3 as i32)) as u16);
            if ((((ch_freq0).wrapping_sub(op_chan_freq))) == ((((30 as i32)) as u32))) {
                offset = (1 as i32);
            } else {
                if ((((ch_freq0).wrapping_sub(op_chan_freq))) == ((((10 as i32)) as u32))) {
                    offset = ((1 as i32)).wrapping_neg();
                } else {
                    if ((((ch_freq0).wrapping_sub(op_chan_freq))) == (((((10 as i32)).wrapping_neg()) as u32))) {
                        offset = ((2 as i32)).wrapping_neg();
                    } else {
                        if ((((ch_freq0).wrapping_sub(op_chan_freq))) == (((((30 as i32)).wrapping_neg()) as u32))) {
                            offset = ((3 as i32)).wrapping_neg();
                        }
                    }
                }
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            num_ch = (((7 as i32)) as u16);
            if ((((ch_freq0).wrapping_sub(op_chan_freq))) == ((((70 as i32)) as u32))) {
                offset = (1 as i32);
            } else {
                if ((((ch_freq0).wrapping_sub(op_chan_freq))) == ((((50 as i32)) as u32))) {
                    offset = ((1 as i32)).wrapping_neg();
                } else {
                    if ((((ch_freq0).wrapping_sub(op_chan_freq))) == ((((30 as i32)) as u32))) {
                        offset = ((2 as i32)).wrapping_neg();
                    } else {
                        if ((((ch_freq0).wrapping_sub(op_chan_freq))) == ((((10 as i32)) as u32))) {
                            offset = ((3 as i32)).wrapping_neg();
                        } else {
                            if ((((ch_freq0).wrapping_sub(op_chan_freq))) == (((((10 as i32)).wrapping_neg()) as u32))) {
                                offset = ((4 as i32)).wrapping_neg();
                            } else {
                                if ((((ch_freq0).wrapping_sub(op_chan_freq))) == (((((30 as i32)).wrapping_neg()) as u32))) {
                                    offset = ((5 as i32)).wrapping_neg();
                                } else {
                                    if ((((ch_freq0).wrapping_sub(op_chan_freq))) == (((((50 as i32)).wrapping_neg()) as u32))) {
                                        offset = ((6 as i32)).wrapping_neg();
                                    } else {
                                        if ((((ch_freq0).wrapping_sub(op_chan_freq))) == (((((70 as i32)).wrapping_neg()) as u32))) {
                                            offset = ((7 as i32)).wrapping_neg();
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return;
        },
    }
    sap_update_rssi_bsscount_vht_5G(spect_ch, offset, num_ch, ch_start, ch_end);
}

// source line 1155
unsafe extern "C" fn sap_interference_rssi_count(mut spect_ch: *mut sap_ch_info, mut ch_start: *mut sap_ch_info, mut ch_end: *mut sap_ch_info, mut mac: *mut mac_context) {
    if (!(!(spect_ch).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: spect_ch is NULL\0".as_ptr()) as *const u8), ((b"sap_interference_rssi_count\0".as_ptr()) as *const u8));
        return;
    }
    match ((((wlan_reg_freq_to_chan((*(mac)).pdev, (*(spect_ch)).chan_freq)) as i32)) as i128) {
        1 => '__kf_sw_1: {
            sap_update_rssi_bsscount(spect_ch, (1 as i32), ((1 as i32)) != 0, ch_start, ch_end);
            sap_update_rssi_bsscount(spect_ch, (2 as i32), ((1 as i32)) != 0, ch_start, ch_end);
            sap_update_rssi_bsscount(spect_ch, (3 as i32), ((1 as i32)) != 0, ch_start, ch_end);
            sap_update_rssi_bsscount(spect_ch, (4 as i32), ((1 as i32)) != 0, ch_start, ch_end);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            sap_update_rssi_bsscount(spect_ch, ((1 as i32)).wrapping_neg(), ((1 as i32)) != 0, ch_start, ch_end);
            sap_update_rssi_bsscount(spect_ch, (1 as i32), ((1 as i32)) != 0, ch_start, ch_end);
            sap_update_rssi_bsscount(spect_ch, (2 as i32), ((1 as i32)) != 0, ch_start, ch_end);
            sap_update_rssi_bsscount(spect_ch, (3 as i32), ((1 as i32)) != 0, ch_start, ch_end);
            sap_update_rssi_bsscount(spect_ch, (4 as i32), ((1 as i32)) != 0, ch_start, ch_end);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            sap_update_rssi_bsscount(spect_ch, ((2 as i32)).wrapping_neg(), ((1 as i32)) != 0, ch_start, ch_end);
            sap_update_rssi_bsscount(spect_ch, ((1 as i32)).wrapping_neg(), ((1 as i32)) != 0, ch_start, ch_end);
            sap_update_rssi_bsscount(spect_ch, (1 as i32), ((1 as i32)) != 0, ch_start, ch_end);
            sap_update_rssi_bsscount(spect_ch, (2 as i32), ((1 as i32)) != 0, ch_start, ch_end);
            sap_update_rssi_bsscount(spect_ch, (3 as i32), ((1 as i32)) != 0, ch_start, ch_end);
            sap_update_rssi_bsscount(spect_ch, (4 as i32), ((1 as i32)) != 0, ch_start, ch_end);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            sap_update_rssi_bsscount(spect_ch, ((3 as i32)).wrapping_neg(), ((1 as i32)) != 0, ch_start, ch_end);
            sap_update_rssi_bsscount(spect_ch, ((2 as i32)).wrapping_neg(), ((1 as i32)) != 0, ch_start, ch_end);
            sap_update_rssi_bsscount(spect_ch, ((1 as i32)).wrapping_neg(), ((1 as i32)) != 0, ch_start, ch_end);
            sap_update_rssi_bsscount(spect_ch, (1 as i32), ((1 as i32)) != 0, ch_start, ch_end);
            sap_update_rssi_bsscount(spect_ch, (2 as i32), ((1 as i32)) != 0, ch_start, ch_end);
            sap_update_rssi_bsscount(spect_ch, (3 as i32), ((1 as i32)) != 0, ch_start, ch_end);
            sap_update_rssi_bsscount(spect_ch, (4 as i32), ((1 as i32)) != 0, ch_start, ch_end);
            break '__kf_sw_1;
        },
        5 | 6 | 7 | 8 | 9 | 10 => '__kf_sw_1: {
            sap_update_rssi_bsscount(spect_ch, ((4 as i32)).wrapping_neg(), ((1 as i32)) != 0, ch_start, ch_end);
            sap_update_rssi_bsscount(spect_ch, ((3 as i32)).wrapping_neg(), ((1 as i32)) != 0, ch_start, ch_end);
            sap_update_rssi_bsscount(spect_ch, ((2 as i32)).wrapping_neg(), ((1 as i32)) != 0, ch_start, ch_end);
            sap_update_rssi_bsscount(spect_ch, ((1 as i32)).wrapping_neg(), ((1 as i32)) != 0, ch_start, ch_end);
            sap_update_rssi_bsscount(spect_ch, (1 as i32), ((1 as i32)) != 0, ch_start, ch_end);
            sap_update_rssi_bsscount(spect_ch, (2 as i32), ((1 as i32)) != 0, ch_start, ch_end);
            sap_update_rssi_bsscount(spect_ch, (3 as i32), ((1 as i32)) != 0, ch_start, ch_end);
            sap_update_rssi_bsscount(spect_ch, (4 as i32), ((1 as i32)) != 0, ch_start, ch_end);
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            sap_update_rssi_bsscount(spect_ch, ((4 as i32)).wrapping_neg(), ((1 as i32)) != 0, ch_start, ch_end);
            sap_update_rssi_bsscount(spect_ch, ((3 as i32)).wrapping_neg(), ((1 as i32)) != 0, ch_start, ch_end);
            sap_update_rssi_bsscount(spect_ch, ((2 as i32)).wrapping_neg(), ((1 as i32)) != 0, ch_start, ch_end);
            sap_update_rssi_bsscount(spect_ch, ((1 as i32)).wrapping_neg(), ((1 as i32)) != 0, ch_start, ch_end);
            sap_update_rssi_bsscount(spect_ch, (1 as i32), ((1 as i32)) != 0, ch_start, ch_end);
            sap_update_rssi_bsscount(spect_ch, (2 as i32), ((1 as i32)) != 0, ch_start, ch_end);
            sap_update_rssi_bsscount(spect_ch, (3 as i32), ((1 as i32)) != 0, ch_start, ch_end);
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            sap_update_rssi_bsscount(spect_ch, ((4 as i32)).wrapping_neg(), ((1 as i32)) != 0, ch_start, ch_end);
            sap_update_rssi_bsscount(spect_ch, ((3 as i32)).wrapping_neg(), ((1 as i32)) != 0, ch_start, ch_end);
            sap_update_rssi_bsscount(spect_ch, ((2 as i32)).wrapping_neg(), ((1 as i32)) != 0, ch_start, ch_end);
            sap_update_rssi_bsscount(spect_ch, ((1 as i32)).wrapping_neg(), ((1 as i32)) != 0, ch_start, ch_end);
            sap_update_rssi_bsscount(spect_ch, (1 as i32), ((1 as i32)) != 0, ch_start, ch_end);
            sap_update_rssi_bsscount(spect_ch, (2 as i32), ((1 as i32)) != 0, ch_start, ch_end);
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            sap_update_rssi_bsscount(spect_ch, ((4 as i32)).wrapping_neg(), ((1 as i32)) != 0, ch_start, ch_end);
            sap_update_rssi_bsscount(spect_ch, ((3 as i32)).wrapping_neg(), ((1 as i32)) != 0, ch_start, ch_end);
            sap_update_rssi_bsscount(spect_ch, ((2 as i32)).wrapping_neg(), ((1 as i32)) != 0, ch_start, ch_end);
            sap_update_rssi_bsscount(spect_ch, ((1 as i32)).wrapping_neg(), ((1 as i32)) != 0, ch_start, ch_end);
            sap_update_rssi_bsscount(spect_ch, (1 as i32), ((1 as i32)) != 0, ch_start, ch_end);
            break '__kf_sw_1;
        },
        14 => '__kf_sw_1: {
            sap_update_rssi_bsscount(spect_ch, ((4 as i32)).wrapping_neg(), ((1 as i32)) != 0, ch_start, ch_end);
            sap_update_rssi_bsscount(spect_ch, ((3 as i32)).wrapping_neg(), ((1 as i32)) != 0, ch_start, ch_end);
            sap_update_rssi_bsscount(spect_ch, ((2 as i32)).wrapping_neg(), ((1 as i32)) != 0, ch_start, ch_end);
            sap_update_rssi_bsscount(spect_ch, ((1 as i32)).wrapping_neg(), ((1 as i32)) != 0, ch_start, ch_end);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
}

// source line 1314
unsafe extern "C" fn ch_in_pcl(mut sap_ctx: *mut sap_context, mut ch_freq: u32) -> bool {
    let mut i: u32 = 0 as u32;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*((*(sap_ctx)).acs_cfg)).pcl_ch_count))) { break '__kf_loop_1; }
            if ((ch_freq) == ((*((((&raw mut (*((*(sap_ctx)).acs_cfg)).pcl_chan_freq)) as *mut u32)).wrapping_offset((i) as isize)))) {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 1341
unsafe extern "C" fn sap_upd_chan_spec_params(mut scan_entry: *mut scan_cache_node, mut ch_width: *mut u32, mut sec_ch_offset: *mut u16, mut center_freq0: *mut u32, mut center_freq1: *mut u32) {
    let mut phy_mode: u32 = 0 as u32;
    let mut chan: *mut channel_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut channel_info);
    phy_mode = util_scan_entry_phymode((*(scan_entry)).entry);
    chan = util_scan_entry_channel((*(scan_entry)).entry);
    if ({ let mut mode: u32 = phy_mode;
((((((((((((mode) == ((((39 as i32)) as u32)))) || (((mode) == ((((20 as i32)) as u32)))))) || (((mode) == ((((19 as i32)) as u32)))))) || (((mode) == ((((30 as i32)) as u32)))))) || (((mode) == ((((29 as i32)) as u32)))))) as i32) }) != 0 {
        if ((((phy_mode) == ((((20 as i32)) as u32)))) || (((phy_mode) == ((((30 as i32)) as u32))))) {
            (*(ch_width)) = (((4 as i32)) as u32);
            (*(center_freq0)) = (*(chan)).cfreq0;
            (*(center_freq1)) = (*(chan)).cfreq1;
        } else {
            (*(ch_width)) = (((3 as i32)) as u32);
            if ((*(chan)).cfreq1) != 0 {
                (*(center_freq0)) = (*(chan)).cfreq1;
            } else {
                (*(center_freq0)) = (*(chan)).cfreq0;
            }
        }
    } else {
        if ({ let mut mode: u32 = phy_mode;
((((((((((((mode) == ((((37 as i32)) as u32)))) || (((mode) == ((((17 as i32)) as u32)))))) || (((mode) == ((((18 as i32)) as u32)))))) || (((mode) == ((((27 as i32)) as u32)))))) || (((mode) == ((((28 as i32)) as u32)))))) as i32) }) != 0 {
            (*(ch_width)) = (((2 as i32)) as u32);
            (*(center_freq0)) = (*(chan)).cfreq0;
        } else {
            if ({ let mut mode: u32 = phy_mode;
((((((((((((((((((((((((((((((((((mode) == ((((10 as i32)) as u32)))) || (((mode) == ((((8 as i32)) as u32)))))) || (((mode) == ((((9 as i32)) as u32)))))) || (((mode) == ((((7 as i32)) as u32)))))) || (((mode) == ((((13 as i32)) as u32)))))) || (((mode) == ((((16 as i32)) as u32)))))) || (((mode) == ((((14 as i32)) as u32)))))) || (((mode) == ((((15 as i32)) as u32)))))) || (((mode) == ((((33 as i32)) as u32)))))) || (((mode) == ((((36 as i32)) as u32)))))) || (((mode) == ((((34 as i32)) as u32)))))) || (((mode) == ((((35 as i32)) as u32)))))) || (((mode) == ((((23 as i32)) as u32)))))) || (((mode) == ((((26 as i32)) as u32)))))) || (((mode) == ((((24 as i32)) as u32)))))) || (((mode) == ((((25 as i32)) as u32)))))) as i32) }) != 0 {
                if (((*(chan)).cfreq0) > ((*(chan)).chan_freq)) {
                    (*(sec_ch_offset)) = (((1 as i32)) as u16);
                } else {
                    (*(sec_ch_offset)) = (((3 as i32)) as u16);
                }
                (*(ch_width)) = (((1 as i32)) as u32);
                (*(center_freq0)) = (*(chan)).cfreq0;
            } else {
                (*(ch_width)) = (0 as u32);
            }
        }
    }
}

// source line 1394
unsafe extern "C" fn sap_weight_channel_reg_max_power(mut sap_ctx: *mut sap_context, mut freq: u32) -> u32 {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut power_weight: i32 = 0 as i32;
    let mut power_weight_cfg: u8 = 0 as u8;
    let mut power_weight_local: u8 = 0 as u8;
    let mut eirp_pwr: u16 = 0 as u16;
    let mut psd_pwr: u16 = 0 as u16;
    let mut is_psd: bool = false;
    let mut chan_flags: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    power_weight_cfg = (((((((*(sap_ctx)).auto_channel_select_weight) & ((((251658240 as i32)) as u32)))) >> (((24 as i32)) as u32))) as u8);
    if (!((power_weight_cfg) != 0)) {
        return (0 as u32);
    }
    power_weight_local = (((((({ let __a: u32 = ((((((((((power_weight_cfg) as i32)) << (((4 as i32)) as u32))).wrapping_mul((240 as i32)))) as u32)).wrapping_add((((((((((((((((((*(sap_ctx)).auto_channel_select_weight) & ((((15 as i32)) as u32)))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((240 as i32)) as u32)))) >> (((4 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((3840 as i32)) as u32)))) >> (((8 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((61440 as i32)) as u32)))) >> (((12 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((983040 as i32)) as u32)))) >> (((16 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((15728640 as i32)) as u32)))) >> (((20 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((251658240 as i32)) as u32)))) >> (((24 as i32)) as u32))))) >> (((1 as i32)) as u32)))); let __b: u32 = (((((((((((((((*(sap_ctx)).auto_channel_select_weight) & ((((15 as i32)) as u32)))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((240 as i32)) as u32)))) >> (((4 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((3840 as i32)) as u32)))) >> (((8 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((61440 as i32)) as u32)))) >> (((12 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((983040 as i32)) as u32)))) >> (((16 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((15728640 as i32)) as u32)))) >> (((20 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((251658240 as i32)) as u32)))) >> (((24 as i32)) as u32)))); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((8 as i32)) as u32)))) >> (((4 as i32)) as u32))) as u8);
    if (!(!((*(sap_ctx)).vdev).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sap ctx vdev is null.\0".as_ptr()) as *const u8), ((b"sap_weight_channel_reg_max_power\0".as_ptr()) as *const u8));
        return ((power_weight_local) as u32);
    }
    pdev = wlan_vdev_get_pdev((*(sap_ctx)).vdev);
    status = wlan_reg_get_chan_pwr_attr_from_secondary_list_for_freq(pdev, freq, (((&raw mut (is_psd))) as *mut bool), (((&raw mut (eirp_pwr))) as *mut u16), (((&raw mut (psd_pwr))) as *mut u16), (((&raw mut (chan_flags))) as *mut u32));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fail to get power attribute.\0".as_ptr()) as *const u8), ((b"sap_weight_channel_reg_max_power\0".as_ptr()) as *const u8));
        return ((power_weight_local) as u32);
    }
    if ((((eirp_pwr) as i32)) > ((36 as i32))) {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"eirp_pwr %d exceed max\0".as_ptr()) as *const u8), ((eirp_pwr) as i32));
        eirp_pwr = (((36 as i32)) as u16);
    }
    if ((((eirp_pwr) as i32)) < ((14 as i32))) {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"eirp_pwr %d below min\0".as_ptr()) as *const u8), ((eirp_pwr) as i32));
        eirp_pwr = (((14 as i32)) as u16);
    }
    power_weight = (((((({ let __a: u32 = (({ let __a: u32 = ((((((((((((power_weight_cfg) as i32)) << (((4 as i32)) as u32))).wrapping_mul((240 as i32)))).wrapping_mul((((36 as i32)).wrapping_sub(((eirp_pwr) as i32)))))) as u32)).wrapping_add((((((((((((((((((*(sap_ctx)).auto_channel_select_weight) & ((((15 as i32)) as u32)))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((240 as i32)) as u32)))) >> (((4 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((3840 as i32)) as u32)))) >> (((8 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((61440 as i32)) as u32)))) >> (((12 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((983040 as i32)) as u32)))) >> (((16 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((15728640 as i32)) as u32)))) >> (((20 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((251658240 as i32)) as u32)))) >> (((24 as i32)) as u32))))) >> (((1 as i32)) as u32)))); let __b: u32 = (((((((((((((((*(sap_ctx)).auto_channel_select_weight) & ((((15 as i32)) as u32)))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((240 as i32)) as u32)))) >> (((4 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((3840 as i32)) as u32)))) >> (((8 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((61440 as i32)) as u32)))) >> (((12 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((983040 as i32)) as u32)))) >> (((16 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((15728640 as i32)) as u32)))) >> (((20 as i32)) as u32))))).wrapping_add((((((*(sap_ctx)).auto_channel_select_weight) & ((((251658240 as i32)) as u32)))) >> (((24 as i32)) as u32)))); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((11 as i32)) as u32))); let __b: u32 = (((22 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((8 as i32)) as u32)))) >> (((4 as i32)) as u32))) as i32);
    if ((power_weight) > (((power_weight_local) as i32))) {
        power_weight = ((power_weight_local) as i32);
    } else {
        if ((power_weight) < ((0 as i32))) {
            power_weight = (0 as i32);
        }
    }
    return ((power_weight) as u32);
}

// source line 1450
unsafe extern "C" fn sap_normalize_channel_weight_with_factors(mut mac: *mut mac_context, mut spect_ch: *mut sap_ch_info) -> u32 {
    let mut normalized_weight: u32 = (0 as u32);
    let mut normalize_factor: u8 = (((100 as i32)) as u8);
    let mut dfs_normalize_factor: u8 = 0 as u8;
    let mut chan_freq: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut weight_list: *mut acs_weight = (((&raw mut ((*((*(mac)).mlme_cfg)).acs).normalize_weight_chan)) as *mut acs_weight);
    let mut range_list: *mut acs_weight_range = (((&raw mut ((*((*(mac)).mlme_cfg)).acs).normalize_weight_range)) as *mut acs_weight_range);
    let mut freq_present_in_list: bool = ((0 as i32)) != 0;
    chan_freq = (*(spect_ch)).chan_freq;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((((*((*(mac)).mlme_cfg)).acs).num_weight_range) as u32)))) { break '__kf_loop_1; }
            if ((((chan_freq) >= (((*(range_list).wrapping_offset((i) as isize))).start_freq))) && (((chan_freq) <= (((*(range_list).wrapping_offset((i) as isize))).end_freq)))) {
                normalize_factor = ((*(range_list).wrapping_offset((i) as isize))).normalize_weight;
                freq_present_in_list = ((1 as i32)) != 0;
            }
        }
    }
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((((*((*(mac)).mlme_cfg)).acs).normalize_weight_num_chan) as u32)))) { break '__kf_loop_2; }
            if ((chan_freq) == (((*(weight_list).wrapping_offset((i) as isize))).chan_freq)) {
                normalize_factor = ((*(weight_list).wrapping_offset((i) as isize))).normalize_weight;
                freq_present_in_list = ((1 as i32)) != 0;
            }
        }
    }
    if wlan_reg_is_dfs_for_freq((*(mac)).pdev, chan_freq) {
        dfs_normalize_factor = ((((((*((*(mac)).mlme_cfg)).acs).np_chan_weightage) & ((((255 as i32)) as u32)))) as u8);
        if freq_present_in_list {
            normalize_factor = (({ let mut __UNIQUE_ID_x__1180: u8 = dfs_normalize_factor;
let mut __UNIQUE_ID_y__1181: u8 = normalize_factor;
{
    {
    }
}
(if ((((__UNIQUE_ID_x__1180) as i32)) < (((__UNIQUE_ID_y__1181) as i32))) { ((__UNIQUE_ID_x__1180) as i32) } else { ((__UNIQUE_ID_y__1181) as i32) }) }) as u8);
        } else {
            normalize_factor = dfs_normalize_factor;
        }
        freq_present_in_list = ((1 as i32)) != 0;
    }
    if freq_present_in_list {
        normalized_weight = { let __a: u32 = (((((((26664 as i32)) as u32)).wrapping_sub((*(spect_ch)).weight))).wrapping_mul((((((100 as i32)).wrapping_sub(((normalize_factor) as i32)))) as u32))); let __b: u32 = (((100 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        { let __lp = ((&raw mut (*(spect_ch)).weight)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(normalized_weight); *__lp = __nv; __nv };
    }
    return normalized_weight;
}

// source line 1516
unsafe extern "C" fn sap_update_vlp_deprority_chan(mut mac_ctx: *mut mac_context, mut ch_info_params: *mut sap_sel_ch_info) {
    let mut j: u32 = 0 as u32;
    let mut temp: u32 = 0 as u32;
    let mut ch_info: *mut sap_ch_info = (*(ch_info_params)).ch_info;
    let mut country: [u8; 3] = core::mem::zeroed::<[u8; 3]>();
    let mut vlp_cutoff_freq: u32 = 0 as u32;
    wlan_reg_read_current_country((*(mac_ctx)).psoc, (((&raw mut (country))) as *mut u8));
    if (!((wlan_reg_get_num_rules_of_ap_pwr_type((*(mac_ctx)).pdev, (((2 as i32)) as u32))) != 0)) {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"Current country %.2s don't support VLP\0".as_ptr()) as *const u8), (((&raw mut (country))) as *mut u8));
        return;
    }
    vlp_cutoff_freq = wlan_reg_get_thresh_priority_freq((*(mac_ctx)).pdev);
    __qdf_trace_noop((((57 as i32)) as u32), ((b"country %.2s vlp_cut_off freq %u\0".as_ptr()) as *const u8), (((&raw mut (country))) as *mut u8), vlp_cutoff_freq);
    {
        j = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((j) < ((((*(ch_info_params)).num_ch) as u32)))) { break '__kf_loop_1; }
            if wlan_reg_is_vlp_depriority_freq((*(mac_ctx)).pdev, ((*(ch_info).wrapping_offset((j) as isize))).chan_freq) {
                temp = ((*(ch_info).wrapping_offset((j) as isize))).weight;
                ((*(ch_info).wrapping_offset((j) as isize))).weight = (({ let __a: u32 = ((temp).wrapping_mul((((10 as i32)) as u32))); let __b: u32 = (((100 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add(temp));
                ((*(ch_info).wrapping_offset((j) as isize))).weight_calc_done = ((1 as i32)) != 0;
                __qdf_trace_noop((((57 as i32)) as u32), ((b"freq %d org_weight %u updated weightage %u\0".as_ptr()) as *const u8), ((*(ch_info).wrapping_offset((j) as isize))).chan_freq, temp, ((*(ch_info).wrapping_offset((j) as isize))).weight);
            }
        }
    }
}

// source line 1570
unsafe extern "C" fn sap_update_6ghz_max_weight(mut ch_info_params: *mut sap_sel_ch_info, mut max_valid_weight: u32) {
    let mut chn_num: u8 = 0 as u8;
    let mut pspect_ch: *mut sap_ch_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_ch_info);
    if (!((max_valid_weight) != 0)) {
        return;
    }
    __qdf_trace_noop((((57 as i32)) as u32), ((b"max_valid_weight_on_6ghz_channels %d\0".as_ptr()) as *const u8), max_valid_weight);
    {
        chn_num = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = chn_num; let __nv = (__old).wrapping_add(1); chn_num = __nv; __old }; }
            if !(((((chn_num) as i32)) < ((((*(ch_info_params)).num_ch) as i32)))) { break '__kf_loop_1; }
            pspect_ch = (((((*(ch_info_params)).ch_info).wrapping_offset((chn_num) as isize))) as *mut sap_ch_info);
            if (!(wlan_reg_is_6ghz_chan_freq((((*(pspect_ch)).chan_freq) as u16)))) {
                continue '__kf_loop_1;
            }
            if (((*(pspect_ch)).weight) == ((((26663 as i32)) as u32))) {
                (*(pspect_ch)).weight = max_valid_weight;
                (*(pspect_ch)).weight_copy = (*(pspect_ch)).weight;
            }
        }
    }
}

// source line 1616
unsafe extern "C" fn sap_compute_spect_weight(mut ch_info_params: *mut sap_sel_ch_info, mut mac: *mut mac_context, mut scan_list: *mut qdf_list_s, mut sap_ctx: *mut sap_context) {
    let mut rssi: i8 = 0 as i8;
    let mut chn_num: u8 = 0 as u8;
    let mut ch_info: *mut sap_ch_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_ch_info);
    let mut ch_width: u32 = 0 as u32;
    let mut secondaryChannelOffset: u16 = 0 as u16;
    let mut center_freq0: u32 = 0 as u32;
    let mut center_freq1: u32 = 0 as u32;
    let mut chan_freq: u32 = 0 as u32;
    let mut i: u8 = 0 as u8;
    let mut found: bool = false;
    let mut ch_start: *mut sap_ch_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_ch_info);
    let mut ch_end: *mut sap_ch_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_ch_info);
    let mut cur_lst: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_lst: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut cur_node: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    let mut rssi_bss_weight: u32 = 0 as u32;
    let mut chan_status_weight: u32 = 0 as u32;
    let mut power_weight: u32 = 0 as u32;
    let mut max_valid_weight_6ghz: u32 = 0 as u32;
    let mut len: u32 = 0 as u32;
    let mut info: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut weight_info: chan_stats_weight_info = core::mem::zeroed::<chan_stats_weight_info>();
    let mut nf_cfg: u8 = 0 as u8;
    let mut chan_free_cfg: u8 = 0 as u8;
    let mut txpwr_range_cfg: u8 = 0 as u8;
    let mut txpwr_tput_cfg: u8 = 0 as u8;
    let mut weight_config: u32 = 0 as u32;
    let mut normalized_weight: u32 = 0 as u32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                rssi = (0 as i8);
                chn_num = (0 as u8);
                ch_info = (*(ch_info_params)).ch_info;
                ch_width = (0 as u32);
                ch_start = (*(ch_info_params)).ch_info;
                ch_end = ((*(ch_info_params)).ch_info).wrapping_offset(((((*(ch_info_params)).num_ch) as i32)) as isize);
                cur_lst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
                next_lst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
                cur_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
                rssi_bss_weight = (0 as u32);
                chan_status_weight = (0 as u32);
                power_weight = (0 as u32);
                max_valid_weight_6ghz = (0 as u32);
                len = (0 as u32);
                info = ((__qdf_mem_malloc((((150 as i32)) as u64), ((b"sap_compute_spect_weight\0".as_ptr()) as *const u8), (((1641 as i32)) as u32))) as *mut u8);
                if (!(!(info).is_null())) {
                    return;
                }
                if !(scan_list).is_null() {
                    qdf_list_peek_front(scan_list, (((&raw mut (cur_lst))) as *mut *mut list_head));
                }
                '__kf_loop_1: while !(cur_lst).is_null() {
                    cur_node = { {
}
(((((((cur_lst) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut scan_cache_node) };
                    ch_info = (*(ch_info_params)).ch_info;
                    secondaryChannelOffset = (0 as u16);
                    center_freq0 = (0 as u32);
                    center_freq1 = (0 as u32);
                    chan_freq = util_scan_entry_channel_frequency((*(cur_node)).entry);
                    sap_upd_chan_spec_params(cur_node, (((&raw mut (ch_width))) as *mut u32), (((&raw mut (secondaryChannelOffset))) as *mut u16), (((&raw mut (center_freq0))) as *mut u32), (((&raw mut (center_freq1))) as *mut u32));
                    {
                        chn_num = (0 as u8);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = chn_num; let __nv = (__old).wrapping_add(1); chn_num = __nv; __old }; }
                            if !(((((chn_num) as i32)) < ((((*(ch_info_params)).num_ch) as i32)))) { break '__kf_loop_2; }
                            if ((chan_freq) != ((*(ch_info)).chan_freq)) {
                                { let __old = ch_info; let __nv = (__old).wrapping_offset(1); ch_info = __nv; __old };
                                continue '__kf_loop_2;
                            }
                            if (((*(ch_info)).rssi_agr) < ((((*((*(cur_node)).entry)).rssi_raw) as i32))) {
                                (*(ch_info)).rssi_agr = (((*((*(cur_node)).entry)).rssi_raw) as i32);
                            }
                            { let __lp = ((&raw mut (*(ch_info)).bss_count)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
                            if wlan_reg_is_24ghz_ch_freq(chan_freq) {
                                sap_interference_rssi_count(ch_info, ch_start, ch_end, mac);
                            } else {
                                sap_interference_rssi_count_5G(ch_info, ((ch_width) as u16), secondaryChannelOffset, center_freq0, center_freq1, chan_freq, ch_start, ch_end);
                            }
                            { let __old = len; let __nv = __old.wrapping_add(((scnprintf((info).wrapping_offset((len) as isize), (((((((150 as i32)) as u32)).wrapping_sub(len))) as u64), ((b"%d[%d,%d,%d,%d] \0".as_ptr()) as *const u8), chan_freq, ch_width, center_freq0, center_freq1, (((*((*(cur_node)).entry)).rssi_raw) as i32))) as u32)); len = __nv; __nv };
                            if ((len) >= ((((123 as i32)) as u32))) {
                                __qdf_trace_noop((((57 as i32)) as u32), ((b"BSS freq[width,freq0,freq1,rssi]: %s\0".as_ptr()) as *const u8), info);
                                len = (0 as u32);
                            }
                            { let __old = ch_info; let __nv = (__old).wrapping_offset(1); ch_info = __nv; __old };
                            break '__kf_loop_2;
                        }
                    }
                    qdf_list_peek_next(scan_list, cur_lst, (((&raw mut (next_lst))) as *mut *mut list_head));
                    cur_lst = next_lst;
                    next_lst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
                }
                if (len) != 0 {
                    __qdf_trace_noop((((57 as i32)) as u32), ((b"BSS freq[width,freq0,freq1]: %s\0".as_ptr()) as *const u8), info);
                }
                ch_info = (*(ch_info_params)).ch_info;
                weight_config = (*(sap_ctx)).auto_channel_select_weight;
                nf_cfg = ((((((weight_config) & ((((3840 as i32)) as u32)))) >> (((8 as i32)) as u32))) as u8);
                chan_free_cfg = ((((((weight_config) & ((((61440 as i32)) as u32)))) >> (((12 as i32)) as u32))) as u8);
                txpwr_range_cfg = ((((((weight_config) & ((((983040 as i32)) as u32)))) >> (((16 as i32)) as u32))) as u8);
                txpwr_tput_cfg = ((((((weight_config) & ((((15728640 as i32)) as u32)))) >> (((20 as i32)) as u32))) as u8);
                __qdf_trace_noop((((57 as i32)) as u32), ((b"Channel weight 0x%x, nf local %d, chan free local %d, txpwr range %d tput %d linear_rssi_thresh %d\0".as_ptr()) as *const u8), (*(sap_ctx)).auto_channel_select_weight, (((({ let __a: u32 = ((((((((((nf_cfg) as i32)) << (((4 as i32)) as u32))).wrapping_mul((240 as i32)))) as u32)).wrapping_add(((((((((((((((((weight_config) & ((((15 as i32)) as u32)))).wrapping_add(((((weight_config) & ((((240 as i32)) as u32)))) >> (((4 as i32)) as u32))))).wrapping_add(((((weight_config) & ((((3840 as i32)) as u32)))) >> (((8 as i32)) as u32))))).wrapping_add(((((weight_config) & ((((61440 as i32)) as u32)))) >> (((12 as i32)) as u32))))).wrapping_add(((((weight_config) & ((((983040 as i32)) as u32)))) >> (((16 as i32)) as u32))))).wrapping_add(((((weight_config) & ((((15728640 as i32)) as u32)))) >> (((20 as i32)) as u32))))).wrapping_add(((((weight_config) & ((((251658240 as i32)) as u32)))) >> (((24 as i32)) as u32))))) >> (((1 as i32)) as u32)))); let __b: u32 = ((((((((((((((weight_config) & ((((15 as i32)) as u32)))).wrapping_add(((((weight_config) & ((((240 as i32)) as u32)))) >> (((4 as i32)) as u32))))).wrapping_add(((((weight_config) & ((((3840 as i32)) as u32)))) >> (((8 as i32)) as u32))))).wrapping_add(((((weight_config) & ((((61440 as i32)) as u32)))) >> (((12 as i32)) as u32))))).wrapping_add(((((weight_config) & ((((983040 as i32)) as u32)))) >> (((16 as i32)) as u32))))).wrapping_add(((((weight_config) & ((((15728640 as i32)) as u32)))) >> (((20 as i32)) as u32))))).wrapping_add(((((weight_config) & ((((251658240 as i32)) as u32)))) >> (((24 as i32)) as u32)))); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((8 as i32)) as u32)))) >> (((4 as i32)) as u32)), (((({ let __a: u32 = ((((((((((chan_free_cfg) as i32)) << (((4 as i32)) as u32))).wrapping_mul((240 as i32)))) as u32)).wrapping_add(((((((((((((((((weight_config) & ((((15 as i32)) as u32)))).wrapping_add(((((weight_config) & ((((240 as i32)) as u32)))) >> (((4 as i32)) as u32))))).wrapping_add(((((weight_config) & ((((3840 as i32)) as u32)))) >> (((8 as i32)) as u32))))).wrapping_add(((((weight_config) & ((((61440 as i32)) as u32)))) >> (((12 as i32)) as u32))))).wrapping_add(((((weight_config) & ((((983040 as i32)) as u32)))) >> (((16 as i32)) as u32))))).wrapping_add(((((weight_config) & ((((15728640 as i32)) as u32)))) >> (((20 as i32)) as u32))))).wrapping_add(((((weight_config) & ((((251658240 as i32)) as u32)))) >> (((24 as i32)) as u32))))) >> (((1 as i32)) as u32)))); let __b: u32 = ((((((((((((((weight_config) & ((((15 as i32)) as u32)))).wrapping_add(((((weight_config) & ((((240 as i32)) as u32)))) >> (((4 as i32)) as u32))))).wrapping_add(((((weight_config) & ((((3840 as i32)) as u32)))) >> (((8 as i32)) as u32))))).wrapping_add(((((weight_config) & ((((61440 as i32)) as u32)))) >> (((12 as i32)) as u32))))).wrapping_add(((((weight_config) & ((((983040 as i32)) as u32)))) >> (((16 as i32)) as u32))))).wrapping_add(((((weight_config) & ((((15728640 as i32)) as u32)))) >> (((20 as i32)) as u32))))).wrapping_add(((((weight_config) & ((((251658240 as i32)) as u32)))) >> (((24 as i32)) as u32)))); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((8 as i32)) as u32)))) >> (((4 as i32)) as u32)), (((({ let __a: u32 = ((((((((((txpwr_range_cfg) as i32)) << (((4 as i32)) as u32))).wrapping_mul((240 as i32)))) as u32)).wrapping_add(((((((((((((((((weight_config) & ((((15 as i32)) as u32)))).wrapping_add(((((weight_config) & ((((240 as i32)) as u32)))) >> (((4 as i32)) as u32))))).wrapping_add(((((weight_config) & ((((3840 as i32)) as u32)))) >> (((8 as i32)) as u32))))).wrapping_add(((((weight_config) & ((((61440 as i32)) as u32)))) >> (((12 as i32)) as u32))))).wrapping_add(((((weight_config) & ((((983040 as i32)) as u32)))) >> (((16 as i32)) as u32))))).wrapping_add(((((weight_config) & ((((15728640 as i32)) as u32)))) >> (((20 as i32)) as u32))))).wrapping_add(((((weight_config) & ((((251658240 as i32)) as u32)))) >> (((24 as i32)) as u32))))) >> (((1 as i32)) as u32)))); let __b: u32 = ((((((((((((((weight_config) & ((((15 as i32)) as u32)))).wrapping_add(((((weight_config) & ((((240 as i32)) as u32)))) >> (((4 as i32)) as u32))))).wrapping_add(((((weight_config) & ((((3840 as i32)) as u32)))) >> (((8 as i32)) as u32))))).wrapping_add(((((weight_config) & ((((61440 as i32)) as u32)))) >> (((12 as i32)) as u32))))).wrapping_add(((((weight_config) & ((((983040 as i32)) as u32)))) >> (((16 as i32)) as u32))))).wrapping_add(((((weight_config) & ((((15728640 as i32)) as u32)))) >> (((20 as i32)) as u32))))).wrapping_add(((((weight_config) & ((((251658240 as i32)) as u32)))) >> (((24 as i32)) as u32)))); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((8 as i32)) as u32)))) >> (((4 as i32)) as u32)), (((({ let __a: u32 = ((((((((((txpwr_tput_cfg) as i32)) << (((4 as i32)) as u32))).wrapping_mul((240 as i32)))) as u32)).wrapping_add(((((((((((((((((weight_config) & ((((15 as i32)) as u32)))).wrapping_add(((((weight_config) & ((((240 as i32)) as u32)))) >> (((4 as i32)) as u32))))).wrapping_add(((((weight_config) & ((((3840 as i32)) as u32)))) >> (((8 as i32)) as u32))))).wrapping_add(((((weight_config) & ((((61440 as i32)) as u32)))) >> (((12 as i32)) as u32))))).wrapping_add(((((weight_config) & ((((983040 as i32)) as u32)))) >> (((16 as i32)) as u32))))).wrapping_add(((((weight_config) & ((((15728640 as i32)) as u32)))) >> (((20 as i32)) as u32))))).wrapping_add(((((weight_config) & ((((251658240 as i32)) as u32)))) >> (((24 as i32)) as u32))))) >> (((1 as i32)) as u32)))); let __b: u32 = ((((((((((((((weight_config) & ((((15 as i32)) as u32)))).wrapping_add(((((weight_config) & ((((240 as i32)) as u32)))) >> (((4 as i32)) as u32))))).wrapping_add(((((weight_config) & ((((3840 as i32)) as u32)))) >> (((8 as i32)) as u32))))).wrapping_add(((((weight_config) & ((((61440 as i32)) as u32)))) >> (((12 as i32)) as u32))))).wrapping_add(((((weight_config) & ((((983040 as i32)) as u32)))) >> (((16 as i32)) as u32))))).wrapping_add(((((weight_config) & ((((15728640 as i32)) as u32)))) >> (((20 as i32)) as u32))))).wrapping_add(((((weight_config) & ((((251658240 as i32)) as u32)))) >> (((24 as i32)) as u32)))); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((8 as i32)) as u32)))) >> (((4 as i32)) as u32)), (((*((*(sap_ctx)).acs_cfg)).linear_rssi_threshold) as i32));
                __qdf_trace_noop((((57 as i32)) as u32), ((b"ACS freq weight info: freq[weight{normalized_weight,rssi_bss_weight,chan_status_weight(nf,cc,txpwr range,txpwt tput), power_weight}][rssi][bss]:\0".as_ptr()) as *const u8));
                len = (0 as u32);
                qdf_mem_zero(((info) as *mut core::ffi::c_void), (((150 as i32)) as u32));
                chn_num = (0 as u8);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_fcond_0
            1 => {
                if (!(((((chn_num) as i32)) < ((((*(ch_info_params)).num_ch) as i32))))) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                rssi = (((*(ch_info)).rssi_agr) as i8);
                if ch_in_pcl(sap_ctx, (*(ch_info)).chan_freq) {
                    { let __old = rssi; let __nv = __old.wrapping_sub((((10 as i32)) as i8)); rssi = __nv; __nv };
                }
                if ((((rssi) as i32)) < (((100 as i32)).wrapping_neg())) {
                    rssi = ((((100 as i32)).wrapping_neg()) as i8);
                }
                if (((((*(ch_info)).weight) == ((((26664 as i32)) as u32)))) || ((((*(ch_info)).weight) == ((((26663 as i32)) as u32))))) {
                    (*(ch_info)).weight_copy = (*(ch_info)).weight;
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                found = ((0 as i32)) != 0;
                {
                    i = (0 as u8);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < ((((*(sap_ctx)).num_of_channel) as i32)))) { break '__kf_loop_3; }
                        if (((*(ch_info)).chan_freq) == ((*((*(sap_ctx)).freq_list).wrapping_offset((i) as isize)))) {
                            found = ((1 as i32)) != 0;
                            break '__kf_loop_3;
                        }
                    }
                }
                rssi_bss_weight = (0 as u32);
                chan_status_weight = (0 as u32);
                power_weight = (0 as u32);
                qdf_mem_zero((((((&raw mut (weight_info))) as *mut chan_stats_weight_info)) as *mut core::ffi::c_void), (((16u64)) as u32));
                if found {
                    rssi_bss_weight = sapweight_rssi_count(sap_ctx, rssi, (*(ch_info)).bss_count);
                    chan_status_weight = sap_weight_channel_status(sap_ctx, sap_get_channel_status(mac, (*(ch_info)).chan_freq), (((&raw mut (weight_info))) as *mut chan_stats_weight_info));
                    power_weight = sap_weight_channel_reg_max_power(sap_ctx, (*(ch_info)).chan_freq);
                    (*(ch_info)).weight = (((((111 as i32)) as u32)).wrapping_mul(((((rssi_bss_weight).wrapping_add(chan_status_weight))).wrapping_add(power_weight))));
                } else {
                    if wlansap_is_channel_present_in_acs_list((*(ch_info)).chan_freq, (*((*(sap_ctx)).acs_cfg)).master_freq_list, (*((*(sap_ctx)).acs_cfg)).master_ch_list_count) {
                        (*(ch_info)).weight = (((26663 as i32)) as u32);
                    } else {
                        (*(ch_info)).weight = (((26664 as i32)) as u32);
                    }
                    (*(ch_info)).rssi_agr = ((100 as i32)).wrapping_neg();
                    rssi = ((((100 as i32)).wrapping_neg()) as i8);
                    (*(ch_info)).bss_count = (0 as u16);
                }
                normalized_weight = sap_normalize_channel_weight_with_factors(mac, ch_info);
                if (((*(ch_info)).weight) > ((((26664 as i32)) as u32))) {
                    (*(ch_info)).weight = (((26664 as i32)) as u32);
                }
                (*(ch_info)).weight_copy = (*(ch_info)).weight;
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: debug_info
            2 => {
                if (((((((wlan_reg_is_6ghz_chan_freq((((*(ch_info)).chan_freq) as u16))) as i32)) != 0) && ((((*(ch_info)).weight) < ((((26663 as i32)) as u32)))))) && (((max_valid_weight_6ghz) < ((*(ch_info)).weight)))) {
                    max_valid_weight_6ghz = (*(ch_info)).weight;
                }
                if ((((((*(ch_info)).valid) as i32)) != 0) && ((((*(ch_info)).weight) < ((((26663 as i32)) as u32))))) {
                    { let __old = len; let __nv = __old.wrapping_add(((scnprintf((info).wrapping_offset((len) as isize), (((((((150 as i32)) as u32)).wrapping_sub(len))) as u64), ((b"%d[%d{%d,%d,%d(%d,%d,%d,%d),%d}][%d][%d] \0".as_ptr()) as *const u8), (*(ch_info)).chan_freq, (*(ch_info)).weight, normalized_weight, rssi_bss_weight, chan_status_weight, (weight_info).nf_weight, (weight_info).chan_free_weight, (weight_info).tx_power_range_weight, (weight_info).tx_power_tput_weight, power_weight, (*(ch_info)).rssi_agr, (((*(ch_info)).bss_count) as i32))) as u32)); len = __nv; __nv };
                    if ((len) >= ((((75 as i32)) as u32))) {
                        __qdf_trace_noop((((57 as i32)) as u32), ((b"%s\0".as_ptr()) as *const u8), info);
                        len = (0 as u32);
                    }
                }
                { let __old = ch_info; let __nv = (__old).wrapping_offset(1); ch_info = __nv; __old };
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_fstep_0
            3 => {
                { let __old = chn_num; let __nv = (__old).wrapping_add(1); chn_num = __nv; __old };
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_fend_0
            4 => {
                if (len) != 0 {
                    __qdf_trace_noop((((57 as i32)) as u32), ((b"%s\0".as_ptr()) as *const u8), info);
                }
                __qdf_mem_free(((info) as *mut core::ffi::c_void));
                sap_update_6ghz_max_weight(ch_info_params, max_valid_weight_6ghz);
                sap_clear_channel_status(mac);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 1842
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sap_chan_sel_exit(mut ch_info_params: *mut sap_sel_ch_info) {
    __qdf_mem_free((((*(ch_info_params)).ch_info) as *mut core::ffi::c_void));
}

// source line 1857
unsafe extern "C" fn sap_sort_chl_weight(mut mac_ctx: *mut mac_context, mut ch_info_params: *mut sap_sel_ch_info, mut sap_ctx: *mut sap_context) {
    let mut temp: sap_ch_info = core::mem::zeroed::<sap_ch_info>();
    let mut ch_info: *mut sap_ch_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_ch_info);
    let mut i: u32 = (0 as u32);
    let mut j: u32 = (0 as u32);
    let mut k: u32 = (0 as u32);
    let mut min_weight_index: u32 = (0 as u32);
    let mut rand_idx: u32 = (0 as u32);
    let mut pos: u32 = (0 as u32);
    let mut delta: u32 = (0 as u32);
    let mut current_time: u64 = 0 as u64;
    sap_update_vlp_deprority_chan(mac_ctx, ch_info_params);
    ch_info = (*(ch_info_params)).ch_info;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(ch_info_params)).num_ch) as u32)))) { break '__kf_loop_1; }
            min_weight_index = i;
            {
                j = ((i).wrapping_add((((1 as i32)) as u32)));
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((((*(ch_info_params)).num_ch) as u32)))) { break '__kf_loop_2; }
                    if ((((*(ch_info).wrapping_offset((j) as isize))).weight) < (((*(ch_info).wrapping_offset((min_weight_index) as isize))).weight)) {
                        min_weight_index = j;
                    } else {
                        if ((((*(ch_info).wrapping_offset((j) as isize))).weight) == (((*(ch_info).wrapping_offset((min_weight_index) as isize))).weight)) {
                            if ((((((*(ch_info).wrapping_offset((j) as isize))).bss_count) as i32)) < (((((*(ch_info).wrapping_offset((min_weight_index) as isize))).bss_count) as i32))) {
                                min_weight_index = j;
                            }
                        }
                    }
                }
            }
            if ((min_weight_index) != (i)) {
                qdf_mem_copy((((((&raw mut (temp))) as *mut sap_ch_info)) as *mut core::ffi::c_void), ((((((ch_info).wrapping_offset((min_weight_index) as isize))) as *mut sap_ch_info)) as *const core::ffi::c_void), (((24u64)) as u32));
                qdf_mem_copy(((((((ch_info).wrapping_offset((min_weight_index) as isize))) as *mut sap_ch_info)) as *mut core::ffi::c_void), ((((((ch_info).wrapping_offset((i) as isize))) as *mut sap_ch_info)) as *const core::ffi::c_void), (((24u64)) as u32));
                qdf_mem_copy(((((((ch_info).wrapping_offset((i) as isize))) as *mut sap_ch_info)) as *mut core::ffi::c_void), (((((&raw mut (temp))) as *mut sap_ch_info)) as *const core::ffi::c_void), (((24u64)) as u32));
            }
        }
    }
    if (*((*(sap_ctx)).acs_cfg)).is_same_weight_rand_enabled {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"ACS Ext: Same Channel Randomization Enabled\0".as_ptr()) as *const u8));
        {
            i = (0 as u32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(ch_info_params)).num_ch) as u32)))) { break '__kf_loop_3; }
                min_weight_index = i;
                {
                    j = i;
                    let mut __kf_first_4: bool = true;
                    '__kf_loop_4: loop {
                        if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((((((j).wrapping_add((((1 as i32)) as u32)))) < ((((*(ch_info_params)).num_ch) as u32)))) && (((((*(ch_info).wrapping_offset((j) as isize))).weight) == (((*(ch_info).wrapping_offset((((j).wrapping_add((((1 as i32)) as u32)))) as isize))).weight))))) && (((((((*(ch_info).wrapping_offset((j) as isize))).bss_count) as i32)) == (((((*(ch_info).wrapping_offset((((j).wrapping_add((((1 as i32)) as u32)))) as isize))).bss_count) as i32)))))) { break '__kf_loop_4; }
                    }
                }
                if ((min_weight_index) != (j)) {
                    delta = ((j).wrapping_sub(min_weight_index));
                    {
                        k = (0 as u32);
                        let mut __kf_first_5: bool = true;
                        '__kf_loop_5: loop {
                            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }; }
                            if !(((k) < (delta))) { break '__kf_loop_5; }
                            current_time = ((qdf_ktime_get_real_ns()) as u64);
                            rand_idx = (({ let __a: u64 = current_time; let __b: u64 = ((((delta).wrapping_add((((1 as i32)) as u32)))) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
                            pos = ((min_weight_index).wrapping_add(rand_idx));
                            qdf_mem_copy((((((&raw mut (temp))) as *mut sap_ch_info)) as *mut core::ffi::c_void), ((((((ch_info).wrapping_offset((min_weight_index) as isize))) as *mut sap_ch_info)) as *const core::ffi::c_void), (((24u64)) as u32));
                            qdf_mem_copy(((((((ch_info).wrapping_offset((min_weight_index) as isize))) as *mut sap_ch_info)) as *mut core::ffi::c_void), ((((((ch_info).wrapping_offset((pos) as isize))) as *mut sap_ch_info)) as *const core::ffi::c_void), (((24u64)) as u32));
                            qdf_mem_copy(((((((ch_info).wrapping_offset((pos) as isize))) as *mut sap_ch_info)) as *mut core::ffi::c_void), (((((&raw mut (temp))) as *mut sap_ch_info)) as *const core::ffi::c_void), (((24u64)) as u32));
                        }
                    }
                }
            }
        }
    }
}

// source line 1936
unsafe extern "C" fn sap_override_6ghz_psc_minidx(mut mac_ctx: *mut mac_context, mut spectinfo: *mut sap_ch_info, mut count: u8, mut minidx: *mut u8) {
    let mut i: u8 = 0 as u8;
    if (!(((*((*(mac_ctx)).mlme_cfg)).acs).acs_prefer_6ghz_psc)) {
        return;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((count) as i32)))) { break '__kf_loop_1; }
            if (((((wlan_reg_is_6ghz_chan_freq(((((*(spectinfo).wrapping_offset((i) as isize))).chan_freq) as u16))) as i32)) != 0) && ((((wlan_reg_is_6ghz_psc_chan_freq(((((*(spectinfo).wrapping_offset((i) as isize))).chan_freq) as u16))) as i32)) != 0)) {
                (*(minidx)) = i;
                return;
            }
        }
    }
}

// source line 1969
unsafe extern "C" fn sap_sort_chl_weight_80_mhz(mut mac_ctx: *mut mac_context, mut sap_ctx: *mut sap_context, mut ch_info_params: *mut sap_sel_ch_info) -> u32 {
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    let mut chan_info: *mut sap_ch_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_ch_info);
    let mut minIdx: u8 = 0 as u8;
    let mut acs_ch_params: ch_params = { let mut __init: ch_params = core::mem::zeroed();
__init.ch_width = (0 as u32);
__init };
    let mut center_freq_diff: i8 = 0 as i8;
    let mut combined_weight: u32 = 0 as u32;
    let mut min_ch_weight: u32 = 0 as u32;
    let mut valid_chans: u32 = (0 as u32);
    let mut has_valid: bool = false;
    let mut all_ch_safe: bool = false;
    let mut is_present_in_acs: bool = false;
    let mut len: u32 = (0 as u32);
    let mut info: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut is_acs_channel: bool = false;
    let mut mode: u32 = wlan_get_opmode_from_vdev_id((*(mac_ctx)).pdev, (*(sap_ctx)).vdev_id);
    if ((mode) == ((((18 as i32)) as u32))) {
        return (((14 as i32)) as u32);
    }
    chan_info = (*(ch_info_params)).ch_info;
    info = ((__qdf_mem_malloc((((150 as i32)) as u64), ((b"sap_sort_chl_weight_80_mhz\0".as_ptr()) as *const u8), (((1993 as i32)) as u32))) as *mut u8);
    if (!(!(info).is_null())) {
        return (((2 as i32)) as u32);
    }
    {
        j = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((((j) as i32)) < ((((*(ch_info_params)).num_ch) as i32)))) { break '__kf_loop_1; }
            if ((*(chan_info).wrapping_offset((j) as isize))).weight_calc_done {
                continue '__kf_loop_1;
            }
            (acs_ch_params).ch_width = (((2 as i32)) as u32);
            sap_acs_set_puncture_support(sap_ctx, (((&raw mut (acs_ch_params))) as *mut ch_params));
            wlan_reg_set_channel_params_for_pwrmode((*(mac_ctx)).pdev, ((*(chan_info).wrapping_offset((j) as isize))).chan_freq, (0 as u32), (((&raw mut (acs_ch_params))) as *mut ch_params), (0 as i32));
            if (((acs_ch_params).ch_width) != ((((2 as i32)) as u32))) {
                ((*(chan_info).wrapping_offset((j) as isize))).weight = (((106656 as i32)) as u32);
                ((*(chan_info).wrapping_offset((j) as isize))).weight_calc_done = ((1 as i32)) != 0;
                continue '__kf_loop_1;
            }
            center_freq_diff = (((((acs_ch_params).mhz_freq_seg0).wrapping_sub(((*(chan_info).wrapping_offset((j) as isize))).chan_freq))) as i8);
            if ((((center_freq_diff) as i32)) != ((30 as i32))) {
                ((*(chan_info).wrapping_offset((j) as isize))).weight = (((106656 as i32)) as u32);
                ((*(chan_info).wrapping_offset((j) as isize))).weight_calc_done = ((1 as i32)) != 0;
                continue '__kf_loop_1;
            }
            if ((((((j) as i32)).wrapping_add((3 as i32)))) > ((((*(ch_info_params)).num_ch) as i32))) {
                continue '__kf_loop_1;
            }
            if (!(((((((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq).wrapping_add((((20 as i32)) as u32)))) == (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((1 as i32)))) as isize))).chan_freq))) && (((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq).wrapping_add((((40 as i32)) as u32)))) == (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((2 as i32)))) as isize))).chan_freq))))) && (((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq).wrapping_add((((60 as i32)) as u32)))) == (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((3 as i32)))) as isize))).chan_freq)))))) {
                ((*(chan_info).wrapping_offset((j) as isize))).weight = (((106656 as i32)) as u32);
                ((*(chan_info).wrapping_offset((j) as isize))).weight_calc_done = ((1 as i32)) != 0;
                if ((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq).wrapping_add((((20 as i32)) as u32)))) == (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((1 as i32)))) as isize))).chan_freq)) {
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((1 as i32)))) as isize))).weight = (((106656 as i32)) as u32);
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((1 as i32)))) as isize))).weight_calc_done = ((1 as i32)) != 0;
                }
                if ((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq).wrapping_add((((40 as i32)) as u32)))) == (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((2 as i32)))) as isize))).chan_freq)) {
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((2 as i32)))) as isize))).weight = (((106656 as i32)) as u32);
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((2 as i32)))) as isize))).weight_calc_done = ((1 as i32)) != 0;
                }
                if ((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq).wrapping_add((((60 as i32)) as u32)))) == (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((3 as i32)))) as isize))).chan_freq)) {
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((3 as i32)))) as isize))).weight = (((106656 as i32)) as u32);
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((3 as i32)))) as isize))).weight_calc_done = ((1 as i32)) != 0;
                }
                continue '__kf_loop_1;
            }
            combined_weight = ((((((((*(chan_info).wrapping_offset((j) as isize))).weight).wrapping_add(((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((1 as i32)))) as isize))).weight))).wrapping_add(((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((2 as i32)))) as isize))).weight))).wrapping_add(((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((3 as i32)))) as isize))).weight));
            min_ch_weight = ((*(chan_info).wrapping_offset((j) as isize))).weight;
            minIdx = (0 as u8);
            has_valid = ((0 as i32)) != 0;
            all_ch_safe = ((1 as i32)) != 0;
            is_present_in_acs = ((0 as i32)) != 0;
            {
                i = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_2; }
                    if ((min_ch_weight) > (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add(((i) as i32)))) as isize))).weight)) {
                        min_ch_weight = ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add(((i) as i32)))) as isize))).weight;
                        minIdx = i;
                    }
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add(((i) as i32)))) as isize))).weight = (((106656 as i32)) as u32);
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add(((i) as i32)))) as isize))).weight_calc_done = ((1 as i32)) != 0;
                    if ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add(((i) as i32)))) as isize))).valid {
                        has_valid = ((1 as i32)) != 0;
                    }
                    if (!(policy_mgr_is_sap_freq_allowed((*(mac_ctx)).psoc, mode, ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add(((i) as i32)))) as isize))).chan_freq))) {
                        all_ch_safe = ((0 as i32)) != 0;
                    }
                    is_acs_channel = wlansap_is_channel_present_in_acs_list(((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add(((i) as i32)))) as isize))).chan_freq, (*((*(sap_ctx)).acs_cfg)).freq_list, (*((*(sap_ctx)).acs_cfg)).ch_list_count);
                    if is_acs_channel {
                        is_present_in_acs = ((1 as i32)) != 0;
                    }
                }
            }
            sap_override_6ghz_psc_minidx(mac_ctx, ((((chan_info).wrapping_offset((j) as isize))) as *mut sap_ch_info), (((4 as i32)) as u8), (((&raw mut (minIdx))) as *mut u8));
            ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add(((minIdx) as i32)))) as isize))).weight = combined_weight;
            if (((((((has_valid) as i32)) != 0) && ((((all_ch_safe) as i32)) != 0))) && ((((is_present_in_acs) as i32)) != 0)) {
                { let __old = valid_chans; let __nv = (__old).wrapping_add(1); valid_chans = __nv; __old };
                { let __old = len; let __nv = __old.wrapping_add(((scnprintf((info).wrapping_offset((len) as isize), (((((((150 as i32)) as u32)).wrapping_sub(len))) as u64), ((b"%d[%d,%d,%d] \0".as_ptr()) as *const u8), ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add(((minIdx) as i32)))) as isize))).chan_freq, combined_weight, (acs_ch_params).mhz_freq_seg0, valid_chans)) as u32)); len = __nv; __nv };
            }
            if ((len) >= ((((125 as i32)) as u32))) {
                __qdf_trace_noop((((57 as i32)) as u32), ((b"ACS 80 Mhz freq score: %s\0".as_ptr()) as *const u8), info);
                len = (0 as u32);
            }
        }
    }
    if (len) != 0 {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"ACS 80 Mhz freq score: %s\0".as_ptr()) as *const u8), info);
    }
    __qdf_mem_free(((info) as *mut core::ffi::c_void));
    if (!((valid_chans) != 0)) {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"no valid chan bonding with CH_WIDTH_80MHZ\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    sap_sort_chl_weight(mac_ctx, ch_info_params, sap_ctx);
    return (0 as u32);
}

// source line 2146
unsafe extern "C" fn sap_sort_chl_weight_160_mhz(mut mac_ctx: *mut mac_context, mut sap_ctx: *mut sap_context, mut ch_info_params: *mut sap_sel_ch_info) -> u32 {
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    let mut chan_info: *mut sap_ch_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_ch_info);
    let mut minIdx: u8 = 0 as u8;
    let mut acs_ch_params: ch_params = { let mut __init: ch_params = core::mem::zeroed();
__init.ch_width = (0 as u32);
__init };
    let mut center_freq_diff: i8 = 0 as i8;
    let mut combined_weight: u32 = 0 as u32;
    let mut min_ch_weight: u32 = 0 as u32;
    let mut valid_chans: u32 = (0 as u32);
    let mut has_valid: bool = false;
    let mut all_ch_safe: bool = false;
    let mut is_present_in_acs: bool = false;
    let mut len: u32 = (0 as u32);
    let mut info: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut is_acs_channel: bool = false;
    let mut mode: u32 = wlan_get_opmode_from_vdev_id((*(mac_ctx)).pdev, (*(sap_ctx)).vdev_id);
    if ((mode) == ((((18 as i32)) as u32))) {
        return (((14 as i32)) as u32);
    }
    chan_info = (*(ch_info_params)).ch_info;
    info = ((__qdf_mem_malloc((((150 as i32)) as u64), ((b"sap_sort_chl_weight_160_mhz\0".as_ptr()) as *const u8), (((2169 as i32)) as u32))) as *mut u8);
    if (!(!(info).is_null())) {
        return (((2 as i32)) as u32);
    }
    {
        j = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((((j) as i32)) < ((((*(ch_info_params)).num_ch) as i32)))) { break '__kf_loop_1; }
            if ((*(chan_info).wrapping_offset((j) as isize))).weight_calc_done {
                continue '__kf_loop_1;
            }
            (acs_ch_params).ch_width = (((3 as i32)) as u32);
            sap_acs_set_puncture_support(sap_ctx, (((&raw mut (acs_ch_params))) as *mut ch_params));
            wlan_reg_set_channel_params_for_pwrmode((*(mac_ctx)).pdev, ((*(chan_info).wrapping_offset((j) as isize))).chan_freq, (0 as u32), (((&raw mut (acs_ch_params))) as *mut ch_params), (0 as i32));
            if (((acs_ch_params).ch_width) != ((((3 as i32)) as u32))) {
                ((*(chan_info).wrapping_offset((j) as isize))).weight = (((213312 as i32)) as u32);
                ((*(chan_info).wrapping_offset((j) as isize))).weight_calc_done = ((1 as i32)) != 0;
                continue '__kf_loop_1;
            }
            center_freq_diff = (((((acs_ch_params).mhz_freq_seg1).wrapping_sub(((*(chan_info).wrapping_offset((j) as isize))).chan_freq))) as i8);
            if ((((center_freq_diff) as i32)) != ((70 as i32))) {
                ((*(chan_info).wrapping_offset((j) as isize))).weight = (((213312 as i32)) as u32);
                ((*(chan_info).wrapping_offset((j) as isize))).weight_calc_done = ((1 as i32)) != 0;
                continue '__kf_loop_1;
            }
            if ((((((j) as i32)).wrapping_add((7 as i32)))) > ((((*(ch_info_params)).num_ch) as i32))) {
                continue '__kf_loop_1;
            }
            if (!(((((((((((((((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq).wrapping_add((((20 as i32)) as u32)))) == (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((1 as i32)))) as isize))).chan_freq))) && (((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq).wrapping_add((((40 as i32)) as u32)))) == (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((2 as i32)))) as isize))).chan_freq))))) && (((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq).wrapping_add((((60 as i32)) as u32)))) == (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((3 as i32)))) as isize))).chan_freq))))) && (((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq).wrapping_add((((80 as i32)) as u32)))) == (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((4 as i32)))) as isize))).chan_freq))))) && (((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq).wrapping_add((((100 as i32)) as u32)))) == (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((5 as i32)))) as isize))).chan_freq))))) && (((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq).wrapping_add((((120 as i32)) as u32)))) == (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((6 as i32)))) as isize))).chan_freq))))) && (((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq).wrapping_add((((140 as i32)) as u32)))) == (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((7 as i32)))) as isize))).chan_freq)))))) {
                ((*(chan_info).wrapping_offset((j) as isize))).weight = (((213312 as i32)) as u32);
                ((*(chan_info).wrapping_offset((j) as isize))).weight_calc_done = ((1 as i32)) != 0;
                if ((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq).wrapping_add((((20 as i32)) as u32)))) == (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((1 as i32)))) as isize))).chan_freq)) {
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((1 as i32)))) as isize))).weight = (((213312 as i32)) as u32);
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((1 as i32)))) as isize))).weight_calc_done = ((1 as i32)) != 0;
                }
                if ((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq).wrapping_add((((40 as i32)) as u32)))) == (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((2 as i32)))) as isize))).chan_freq)) {
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((2 as i32)))) as isize))).weight = (((213312 as i32)) as u32);
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((2 as i32)))) as isize))).weight_calc_done = ((1 as i32)) != 0;
                }
                if ((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq).wrapping_add((((60 as i32)) as u32)))) == (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((3 as i32)))) as isize))).chan_freq)) {
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((3 as i32)))) as isize))).weight = (((213312 as i32)) as u32);
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((3 as i32)))) as isize))).weight_calc_done = ((1 as i32)) != 0;
                }
                if ((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq).wrapping_add((((80 as i32)) as u32)))) == (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((4 as i32)))) as isize))).chan_freq)) {
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((4 as i32)))) as isize))).weight = (((213312 as i32)) as u32);
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((4 as i32)))) as isize))).weight_calc_done = ((1 as i32)) != 0;
                }
                if ((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq).wrapping_add((((100 as i32)) as u32)))) == (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((5 as i32)))) as isize))).chan_freq)) {
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((5 as i32)))) as isize))).weight = (((213312 as i32)) as u32);
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((5 as i32)))) as isize))).weight_calc_done = ((1 as i32)) != 0;
                }
                if ((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq).wrapping_add((((120 as i32)) as u32)))) == (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((6 as i32)))) as isize))).chan_freq)) {
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((6 as i32)))) as isize))).weight = (((213312 as i32)) as u32);
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((6 as i32)))) as isize))).weight_calc_done = ((1 as i32)) != 0;
                }
                if ((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq).wrapping_add((((140 as i32)) as u32)))) == (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((7 as i32)))) as isize))).chan_freq)) {
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((7 as i32)))) as isize))).weight = (((213312 as i32)) as u32);
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((7 as i32)))) as isize))).weight_calc_done = ((1 as i32)) != 0;
                }
                continue '__kf_loop_1;
            }
            combined_weight = ((((((((((((((((*(chan_info).wrapping_offset((j) as isize))).weight).wrapping_add(((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((1 as i32)))) as isize))).weight))).wrapping_add(((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((2 as i32)))) as isize))).weight))).wrapping_add(((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((3 as i32)))) as isize))).weight))).wrapping_add(((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((4 as i32)))) as isize))).weight))).wrapping_add(((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((5 as i32)))) as isize))).weight))).wrapping_add(((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((6 as i32)))) as isize))).weight))).wrapping_add(((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((7 as i32)))) as isize))).weight));
            min_ch_weight = ((*(chan_info).wrapping_offset((j) as isize))).weight;
            minIdx = (0 as u8);
            has_valid = ((0 as i32)) != 0;
            all_ch_safe = ((1 as i32)) != 0;
            is_present_in_acs = ((0 as i32)) != 0;
            {
                i = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < ((8 as i32)))) { break '__kf_loop_2; }
                    if ((min_ch_weight) > (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add(((i) as i32)))) as isize))).weight)) {
                        min_ch_weight = ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add(((i) as i32)))) as isize))).weight;
                        minIdx = i;
                    }
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add(((i) as i32)))) as isize))).weight = (((213312 as i32)) as u32);
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add(((i) as i32)))) as isize))).weight_calc_done = ((1 as i32)) != 0;
                    if ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add(((i) as i32)))) as isize))).valid {
                        has_valid = ((1 as i32)) != 0;
                    }
                    if (!(policy_mgr_is_sap_freq_allowed((*(mac_ctx)).psoc, mode, ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add(((i) as i32)))) as isize))).chan_freq))) {
                        all_ch_safe = ((0 as i32)) != 0;
                    }
                    is_acs_channel = wlansap_is_channel_present_in_acs_list(((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add(((i) as i32)))) as isize))).chan_freq, (*((*(sap_ctx)).acs_cfg)).freq_list, (*((*(sap_ctx)).acs_cfg)).ch_list_count);
                    if is_acs_channel {
                        is_present_in_acs = ((1 as i32)) != 0;
                    }
                }
            }
            sap_override_6ghz_psc_minidx(mac_ctx, ((((chan_info).wrapping_offset((j) as isize))) as *mut sap_ch_info), (((8 as i32)) as u8), (((&raw mut (minIdx))) as *mut u8));
            ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add(((minIdx) as i32)))) as isize))).weight = combined_weight;
            if (((((((has_valid) as i32)) != 0) && ((((all_ch_safe) as i32)) != 0))) && ((((is_present_in_acs) as i32)) != 0)) {
                { let __old = valid_chans; let __nv = (__old).wrapping_add(1); valid_chans = __nv; __old };
                { let __old = len; let __nv = __old.wrapping_add(((scnprintf((info).wrapping_offset((len) as isize), (((((((150 as i32)) as u32)).wrapping_sub(len))) as u64), ((b"%d[%d,%d,%d] \0".as_ptr()) as *const u8), ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add(((minIdx) as i32)))) as isize))).chan_freq, combined_weight, (acs_ch_params).mhz_freq_seg1, valid_chans)) as u32)); len = __nv; __nv };
            }
            if ((len) >= ((((125 as i32)) as u32))) {
                __qdf_trace_noop((((57 as i32)) as u32), ((b"ACS 160 Mhz freq score: %s\0".as_ptr()) as *const u8), info);
                len = (0 as u32);
            }
        }
    }
    if (len) != 0 {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"ACS 160 Mhz freq score: %s\0".as_ptr()) as *const u8), info);
    }
    __qdf_mem_free(((info) as *mut core::ffi::c_void));
    if (!((valid_chans) != 0)) {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"no valid chan bonding with CH_WIDTH_160MHZ\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    sap_sort_chl_weight(mac_ctx, ch_info_params, sap_ctx);
    return (0 as u32);
}

// source line 2358
unsafe extern "C" fn sap_sort_chl_weight_320_mhz(mut mac_ctx: *mut mac_context, mut sap_ctx: *mut sap_context, mut ch_info_params: *mut sap_sel_ch_info) -> u32 {
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    let mut chan_info: *mut sap_ch_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_ch_info);
    let mut minIdx: u8 = 0 as u8;
    let mut acs_ch_params: ch_params = { let mut __init: ch_params = core::mem::zeroed();
__init.ch_width = (0 as u32);
__init };
    let mut combined_weight: u32 = 0 as u32;
    let mut min_ch_weight: u32 = 0 as u32;
    let mut valid_chans: u32 = (0 as u32);
    let mut has_valid: bool = false;
    let mut all_ch_safe: bool = false;
    let mut is_present_in_acs: bool = false;
    let mut len: u32 = (0 as u32);
    let mut info: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut is_acs_channel: bool = false;
    let mut mode: u32 = 0 as u32;
    let mut ap_power_type_6g: u32 = (0 as u32);
    let mut num_bonded_pairs: u8 = (0 as u8);
    let mut bonded_ch_ptr: [*const bonded_channel_freq; 2] = { let mut __init: [*const bonded_channel_freq; 2] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *const bonded_channel_freq);
__init[1] = (core::ptr::null_mut::<core::ffi::c_void>() as *const bonded_channel_freq);
__init };
    let mut supported_ap_pwr_type: i32 = 0 as i32;
    mode = wlan_get_opmode_from_vdev_id((*(mac_ctx)).pdev, (*(sap_ctx)).vdev_id);
    if ((mode) == ((((18 as i32)) as u32))) {
        return (((14 as i32)) as u32);
    }
    chan_info = (*(ch_info_params)).ch_info;
    info = ((__qdf_mem_malloc((((150 as i32)) as u64), ((b"sap_sort_chl_weight_320_mhz\0".as_ptr()) as *const u8), (((2384 as i32)) as u32))) as *mut u8);
    if (!(!(info).is_null())) {
        return (((2 as i32)) as u32);
    }
    wlan_reg_get_cur_6g_ap_pwr_type((*(mac_ctx)).pdev, (((&raw mut (ap_power_type_6g))) as *mut u32));
    supported_ap_pwr_type = wlan_reg_conv_6g_ap_type_to_supported_6g_pwr_types(ap_power_type_6g);
    {
        j = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((((j) as i32)) < ((((*(ch_info_params)).num_ch) as i32)))) { break '__kf_loop_1; }
            num_bonded_pairs = wlan_reg_get_320_bonded_chan_array((*(mac_ctx)).pdev, ((*(chan_info).wrapping_offset((j) as isize))).chan_freq, (0 as u32), (((&raw mut (bonded_ch_ptr))) as *mut *const bonded_channel_freq));
            ((*(chan_info).wrapping_offset((j) as isize))).num_bonded_pairs = num_bonded_pairs;
        }
    }
    {
        j = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((((j) as i32)) < ((((*(ch_info_params)).num_ch) as i32)))) { break '__kf_loop_2; }
            if ((*(chan_info).wrapping_offset((j) as isize))).weight_calc_done {
                continue '__kf_loop_2;
            }
            qdf_mem_zero((((((&raw mut (acs_ch_params))) as *mut ch_params)) as *mut core::ffi::c_void), (((24u64)) as u32));
            (acs_ch_params).ch_width = (((7 as i32)) as u32);
            sap_acs_set_puncture_support(sap_ctx, (((&raw mut (acs_ch_params))) as *mut ch_params));
            wlan_reg_set_channel_params_for_pwrmode((*(mac_ctx)).pdev, ((*(chan_info).wrapping_offset((j) as isize))).chan_freq, (0 as u32), (((&raw mut (acs_ch_params))) as *mut ch_params), supported_ap_pwr_type);
            if (((acs_ch_params).ch_width) != ((((7 as i32)) as u32))) {
                ((*(chan_info).wrapping_offset((j) as isize))).weight = (((426624 as i32)) as u32);
                ((*(chan_info).wrapping_offset((j) as isize))).weight_calc_done = ((1 as i32)) != 0;
                continue '__kf_loop_2;
            }
            if ((((((j) as i32)).wrapping_add((15 as i32)))) > ((((*(ch_info_params)).num_ch) as i32))) {
                ((*(chan_info).wrapping_offset((j) as isize))).weight = (((426624 as i32)) as u32);
                ((*(chan_info).wrapping_offset((j) as isize))).weight_calc_done = ((1 as i32)) != 0;
                continue '__kf_loop_2;
            }
            if (!(((((((((((((((((((((((((((((((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq).wrapping_add((((20 as i32)) as u32)))) == (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((1 as i32)))) as isize))).chan_freq))) && (((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq).wrapping_add((((40 as i32)) as u32)))) == (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((2 as i32)))) as isize))).chan_freq))))) && (((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq).wrapping_add((((60 as i32)) as u32)))) == (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((3 as i32)))) as isize))).chan_freq))))) && (((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq).wrapping_add((((80 as i32)) as u32)))) == (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((4 as i32)))) as isize))).chan_freq))))) && (((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq).wrapping_add((((100 as i32)) as u32)))) == (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((5 as i32)))) as isize))).chan_freq))))) && (((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq).wrapping_add((((120 as i32)) as u32)))) == (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((6 as i32)))) as isize))).chan_freq))))) && (((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq).wrapping_add((((140 as i32)) as u32)))) == (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((7 as i32)))) as isize))).chan_freq))))) && (((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq).wrapping_add((((160 as i32)) as u32)))) == (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((8 as i32)))) as isize))).chan_freq))))) && (((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq).wrapping_add((((180 as i32)) as u32)))) == (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((9 as i32)))) as isize))).chan_freq))))) && (((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq).wrapping_add((((200 as i32)) as u32)))) == (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((10 as i32)))) as isize))).chan_freq))))) && (((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq).wrapping_add((((220 as i32)) as u32)))) == (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((11 as i32)))) as isize))).chan_freq))))) && (((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq).wrapping_add((((240 as i32)) as u32)))) == (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((12 as i32)))) as isize))).chan_freq))))) && (((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq).wrapping_add((((260 as i32)) as u32)))) == (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((13 as i32)))) as isize))).chan_freq))))) && (((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq).wrapping_add((((280 as i32)) as u32)))) == (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((14 as i32)))) as isize))).chan_freq))))) && (((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq).wrapping_add((((300 as i32)) as u32)))) == (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((15 as i32)))) as isize))).chan_freq)))))) {
                ((*(chan_info).wrapping_offset((j) as isize))).weight = (((426624 as i32)) as u32);
                ((*(chan_info).wrapping_offset((j) as isize))).weight_calc_done = ((1 as i32)) != 0;
                if ((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq).wrapping_add((((20 as i32)) as u32)))) == (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((1 as i32)))) as isize))).chan_freq)) {
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((1 as i32)))) as isize))).weight = (((426624 as i32)) as u32);
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((1 as i32)))) as isize))).weight_calc_done = ((1 as i32)) != 0;
                }
                if ((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq).wrapping_add((((40 as i32)) as u32)))) == (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((2 as i32)))) as isize))).chan_freq)) {
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((2 as i32)))) as isize))).weight = (((426624 as i32)) as u32);
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((2 as i32)))) as isize))).weight_calc_done = ((1 as i32)) != 0;
                }
                if ((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq).wrapping_add((((60 as i32)) as u32)))) == (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((3 as i32)))) as isize))).chan_freq)) {
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((3 as i32)))) as isize))).weight = (((426624 as i32)) as u32);
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((3 as i32)))) as isize))).weight_calc_done = ((1 as i32)) != 0;
                }
                if ((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq).wrapping_add((((80 as i32)) as u32)))) == (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((4 as i32)))) as isize))).chan_freq)) {
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((4 as i32)))) as isize))).weight = (((426624 as i32)) as u32);
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((4 as i32)))) as isize))).weight_calc_done = ((1 as i32)) != 0;
                }
                if ((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq).wrapping_add((((100 as i32)) as u32)))) == (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((5 as i32)))) as isize))).chan_freq)) {
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((5 as i32)))) as isize))).weight = (((426624 as i32)) as u32);
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((5 as i32)))) as isize))).weight_calc_done = ((1 as i32)) != 0;
                }
                if ((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq).wrapping_add((((120 as i32)) as u32)))) == (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((6 as i32)))) as isize))).chan_freq)) {
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((6 as i32)))) as isize))).weight = (((426624 as i32)) as u32);
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((6 as i32)))) as isize))).weight_calc_done = ((1 as i32)) != 0;
                }
                if ((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq).wrapping_add((((140 as i32)) as u32)))) == (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((7 as i32)))) as isize))).chan_freq)) {
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((7 as i32)))) as isize))).weight = (((426624 as i32)) as u32);
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((7 as i32)))) as isize))).weight_calc_done = ((1 as i32)) != 0;
                }
                if ((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq).wrapping_add((((160 as i32)) as u32)))) == (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((8 as i32)))) as isize))).chan_freq)) {
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((8 as i32)))) as isize))).weight = (((426624 as i32)) as u32);
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((8 as i32)))) as isize))).weight_calc_done = ((1 as i32)) != 0;
                }
                if ((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq).wrapping_add((((180 as i32)) as u32)))) == (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((9 as i32)))) as isize))).chan_freq)) {
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((9 as i32)))) as isize))).weight = (((426624 as i32)) as u32);
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((9 as i32)))) as isize))).weight_calc_done = ((1 as i32)) != 0;
                }
                if ((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq).wrapping_add((((200 as i32)) as u32)))) == (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((10 as i32)))) as isize))).chan_freq)) {
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((10 as i32)))) as isize))).weight = (((426624 as i32)) as u32);
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((10 as i32)))) as isize))).weight_calc_done = ((1 as i32)) != 0;
                }
                if ((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq).wrapping_add((((220 as i32)) as u32)))) == (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((11 as i32)))) as isize))).chan_freq)) {
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((11 as i32)))) as isize))).weight = (((426624 as i32)) as u32);
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((11 as i32)))) as isize))).weight_calc_done = ((1 as i32)) != 0;
                }
                if ((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq).wrapping_add((((240 as i32)) as u32)))) == (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((12 as i32)))) as isize))).chan_freq)) {
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((12 as i32)))) as isize))).weight = (((426624 as i32)) as u32);
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((12 as i32)))) as isize))).weight_calc_done = ((1 as i32)) != 0;
                }
                if ((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq).wrapping_add((((260 as i32)) as u32)))) == (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((13 as i32)))) as isize))).chan_freq)) {
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((13 as i32)))) as isize))).weight = (((426624 as i32)) as u32);
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((13 as i32)))) as isize))).weight_calc_done = ((1 as i32)) != 0;
                }
                if ((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq).wrapping_add((((280 as i32)) as u32)))) == (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((14 as i32)))) as isize))).chan_freq)) {
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((14 as i32)))) as isize))).weight = (((426624 as i32)) as u32);
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((14 as i32)))) as isize))).weight_calc_done = ((1 as i32)) != 0;
                }
                if ((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq).wrapping_add((((300 as i32)) as u32)))) == (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((15 as i32)))) as isize))).chan_freq)) {
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((15 as i32)))) as isize))).weight = (((426624 as i32)) as u32);
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((15 as i32)))) as isize))).weight_calc_done = ((1 as i32)) != 0;
                }
                continue '__kf_loop_2;
            }
            combined_weight = ((((((((((((((((((((((((((((((((*(chan_info).wrapping_offset((j) as isize))).weight).wrapping_add(((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((1 as i32)))) as isize))).weight))).wrapping_add(((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((2 as i32)))) as isize))).weight))).wrapping_add(((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((3 as i32)))) as isize))).weight))).wrapping_add(((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((4 as i32)))) as isize))).weight))).wrapping_add(((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((5 as i32)))) as isize))).weight))).wrapping_add(((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((6 as i32)))) as isize))).weight))).wrapping_add(((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((7 as i32)))) as isize))).weight))).wrapping_add(((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((8 as i32)))) as isize))).weight))).wrapping_add(((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((9 as i32)))) as isize))).weight))).wrapping_add(((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((10 as i32)))) as isize))).weight))).wrapping_add(((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((11 as i32)))) as isize))).weight))).wrapping_add(((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((12 as i32)))) as isize))).weight))).wrapping_add(((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((13 as i32)))) as isize))).weight))).wrapping_add(((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((14 as i32)))) as isize))).weight))).wrapping_add(((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((15 as i32)))) as isize))).weight));
            min_ch_weight = ((*(chan_info).wrapping_offset((j) as isize))).weight;
            minIdx = (0 as u8);
            has_valid = ((0 as i32)) != 0;
            all_ch_safe = ((1 as i32)) != 0;
            is_present_in_acs = ((0 as i32)) != 0;
            {
                i = (0 as u8);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < ((16 as i32)))) { break '__kf_loop_3; }
                    if ((min_ch_weight) > (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add(((i) as i32)))) as isize))).weight)) {
                        min_ch_weight = ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add(((i) as i32)))) as isize))).weight;
                        minIdx = i;
                    }
                    if (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add(((i) as i32)))) as isize))).num_bonded_pairs) != 0 {
                        ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add(((i) as i32)))) as isize))).weight_calc_done = ((0 as i32)) != 0;
                        { let __lp = ((&raw mut ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add(((i) as i32)))) as isize))).num_bonded_pairs)) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_sub((((1 as i32)) as u8)); *__lp = __nv; __nv };
                    }
                    if ((((((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add(((i) as i32)))) as isize))).num_bonded_pairs) as i32)) == ((0 as i32))) {
                        ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add(((i) as i32)))) as isize))).weight = (((426624 as i32)) as u32);
                        ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add(((i) as i32)))) as isize))).weight_calc_done = ((1 as i32)) != 0;
                    }
                    if ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add(((i) as i32)))) as isize))).valid {
                        has_valid = ((1 as i32)) != 0;
                    }
                    if (!(policy_mgr_is_sap_freq_allowed((*(mac_ctx)).psoc, mode, ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add(((i) as i32)))) as isize))).chan_freq))) {
                        all_ch_safe = ((0 as i32)) != 0;
                    }
                    is_acs_channel = wlansap_is_channel_present_in_acs_list(((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add(((i) as i32)))) as isize))).chan_freq, (*((*(sap_ctx)).acs_cfg)).freq_list, (*((*(sap_ctx)).acs_cfg)).ch_list_count);
                    if is_acs_channel {
                        is_present_in_acs = ((1 as i32)) != 0;
                    }
                }
            }
            sap_override_6ghz_psc_minidx(mac_ctx, ((((chan_info).wrapping_offset((j) as isize))) as *mut sap_ch_info), (((16 as i32)) as u8), (((&raw mut (minIdx))) as *mut u8));
            ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add(((minIdx) as i32)))) as isize))).weight = combined_weight;
            if (((((((has_valid) as i32)) != 0) && ((((all_ch_safe) as i32)) != 0))) && ((((is_present_in_acs) as i32)) != 0)) {
                { let __old = valid_chans; let __nv = (__old).wrapping_add(1); valid_chans = __nv; __old };
                { let __old = len; let __nv = __old.wrapping_add(((scnprintf((info).wrapping_offset((len) as isize), (((((((150 as i32)) as u32)).wrapping_sub(len))) as u64), ((b"%d[%d,%d,%d] \0".as_ptr()) as *const u8), ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add(((minIdx) as i32)))) as isize))).chan_freq, combined_weight, (acs_ch_params).mhz_freq_seg1, valid_chans)) as u32)); len = __nv; __nv };
            }
            if ((len) >= ((((125 as i32)) as u32))) {
                __qdf_trace_noop((((57 as i32)) as u32), ((b"ACS 320 MHz freq score: %s\0".as_ptr()) as *const u8), info);
                len = (0 as u32);
            }
        }
    }
    if (len) != 0 {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"ACS 320 MHz freq score: %s\0".as_ptr()) as *const u8), info);
    }
    __qdf_mem_free(((info) as *mut core::ffi::c_void));
    if (!((valid_chans) != 0)) {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"no valid chan bonding with CH_WIDTH_320MHZ\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    sap_sort_chl_weight(mac_ctx, ch_info_params, sap_ctx);
    return (0 as u32);
}

// source line 2657
unsafe extern "C" fn sap_allocate_max_weight_40_mhz_24_g(mut spect_info_params: *mut sap_sel_ch_info) {
    let mut spect_info: *mut sap_ch_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_ch_info);
    let mut j: u8 = 0 as u8;
    spect_info = (*(spect_info_params)).ch_info;
    {
        j = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((((j) as i32)) < ((((*(spect_info_params)).num_ch) as i32)))) { break '__kf_loop_1; }
            if wlan_reg_is_24ghz_ch_freq(((*(spect_info).wrapping_offset((j) as isize))).chan_freq) {
                ((*(spect_info).wrapping_offset((j) as isize))).weight = (((53328 as i32)) as u32);
            }
        }
    }
}

// source line 2681
unsafe extern "C" fn sap_allocate_max_weight_40_mhz(mut spect_info_params: *mut sap_sel_ch_info) {
    let mut spect_info: *mut sap_ch_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_ch_info);
    let mut j: u8 = 0 as u8;
    spect_info = (*(spect_info_params)).ch_info;
    {
        j = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((((j) as i32)) < ((((*(spect_info_params)).num_ch) as i32)))) { break '__kf_loop_1; }
            if (((((wlan_reg_is_5ghz_ch_freq(((*(spect_info).wrapping_offset((j) as isize))).chan_freq)) as i32)) != 0) || ((((wlan_reg_is_6ghz_chan_freq(((((*(spect_info).wrapping_offset((j) as isize))).chan_freq) as u16))) as i32)) != 0)) {
                ((*(spect_info).wrapping_offset((j) as isize))).weight = (((53328 as i32)) as u32);
            }
        }
    }
}

// source line 2709
unsafe extern "C" fn sap_sort_chl_weight_ht40_24_g(mut mac_ctx: *mut mac_context, mut sap_ctx: *mut sap_context, mut ch_info_params: *mut sap_sel_ch_info, mut domain: u32) {
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    let mut chan_info: *mut sap_ch_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_ch_info);
    let mut tmp_weight1: u32 = 0 as u32;
    let mut tmp_weight2: u32 = 0 as u32;
    let mut ht40plus2gendch: u32 = (0 as u32);
    let mut channel: u32 = 0 as u32;
    let mut chan_freq: u32 = 0 as u32;
    let mut len: u32 = (0 as u32);
    let mut info: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut is_acs_channel: bool = false;
    chan_info = (*(ch_info_params)).ch_info;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((5 as u64)))) { break '__kf_loop_1; }
            {
                j = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as i32)) < ((((*(ch_info_params)).num_ch) as i32)))) { break '__kf_loop_2; }
                    channel = ((wlan_reg_freq_to_chan((*(mac_ctx)).pdev, ((*(chan_info).wrapping_offset((j) as isize))).chan_freq)) as u32);
                    if ((channel) == (((((*((((&raw mut (acs_ht40_channels24_g))) as *mut sapAcsChannelInfo)).wrapping_offset((i) as isize))).chStartNum) as u32))) {
                        break '__kf_loop_2;
                    }
                }
            }
            if ((((j) as i32)) == ((((*(ch_info_params)).num_ch) as i32))) {
                continue '__kf_loop_1;
            }
            is_acs_channel = wlansap_is_channel_present_in_acs_list(((*(chan_info).wrapping_offset((j) as isize))).chan_freq, (*((*(sap_ctx)).acs_cfg)).freq_list, (*((*(sap_ctx)).acs_cfg)).ch_list_count);
            if (!(is_acs_channel)) {
                ((*(chan_info).wrapping_offset((j) as isize))).weight = (((53328 as i32)) as u32);
                ((*(chan_info).wrapping_offset((j) as isize))).weight_calc_done = ((1 as i32)) != 0;
                continue '__kf_loop_1;
            }
            if (!(((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq).wrapping_add((((20 as i32)) as u32)))) == (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((4 as i32)))) as isize))).chan_freq)))) {
                ((*(chan_info).wrapping_offset((j) as isize))).weight = (((53328 as i32)) as u32);
                continue '__kf_loop_1;
            }
            if ((((((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((4 as i32)))) as isize))).chan_freq).wrapping_add((((20 as i32)) as u32)))) == (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((8 as i32)))) as isize))).chan_freq)) {
                tmp_weight1 = ((((*(chan_info).wrapping_offset((j) as isize))).weight).wrapping_add(((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((4 as i32)))) as isize))).weight));
                tmp_weight2 = ((((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((4 as i32)))) as isize))).weight).wrapping_add(((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((8 as i32)))) as isize))).weight));
                if ((tmp_weight1) <= (tmp_weight2)) {
                    if ((((*(chan_info).wrapping_offset((j) as isize))).weight) <= (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((4 as i32)))) as isize))).weight)) {
                        ((*(chan_info).wrapping_offset((j) as isize))).weight = tmp_weight1;
                        ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((4 as i32)))) as isize))).weight = (((53328 as i32)) as u32);
                        ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((8 as i32)))) as isize))).weight = (((53328 as i32)) as u32);
                    } else {
                        ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((4 as i32)))) as isize))).weight = tmp_weight1;
                        ((*(chan_info).wrapping_offset((j) as isize))).weight = (((53327 as i32)) as u32);
                        ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((8 as i32)))) as isize))).weight = (((53328 as i32)) as u32);
                    }
                } else {
                    if ((((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((4 as i32)))) as isize))).weight) <= (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((8 as i32)))) as isize))).weight)) {
                        ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((4 as i32)))) as isize))).weight = tmp_weight2;
                        ((*(chan_info).wrapping_offset((j) as isize))).weight = (((53328 as i32)) as u32);
                        ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((8 as i32)))) as isize))).weight = (((53327 as i32)) as u32);
                    } else {
                        ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((8 as i32)))) as isize))).weight = tmp_weight2;
                        ((*(chan_info).wrapping_offset((j) as isize))).weight = (((53328 as i32)) as u32);
                        ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((4 as i32)))) as isize))).weight = (((53328 as i32)) as u32);
                    }
                }
            } else {
                tmp_weight1 = ((((*(chan_info).wrapping_offset((j) as isize))).weight_copy).wrapping_add(((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((4 as i32)))) as isize))).weight_copy));
                if ((((*(chan_info).wrapping_offset((j) as isize))).weight_copy) <= (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((4 as i32)))) as isize))).weight_copy)) {
                    ((*(chan_info).wrapping_offset((j) as isize))).weight = tmp_weight1;
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((4 as i32)))) as isize))).weight = (((53328 as i32)) as u32);
                } else {
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((4 as i32)))) as isize))).weight = tmp_weight1;
                    ((*(chan_info).wrapping_offset((j) as isize))).weight = (((53328 as i32)) as u32);
                }
            }
        }
    }
    if (((0 as u32)) == (domain)) {
        ht40plus2gendch = (((7 as i32)) as u32);
    } else {
        ht40plus2gendch = (((9 as i32)) as u32);
    }
    {
        i = (((5 as i32)) as u8);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) <= (ht40plus2gendch))) { break '__kf_loop_3; }
            chan_freq = wlan_reg_legacy_chan_to_freq((*(mac_ctx)).pdev, i);
            {
                j = (0 as u8);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as i32)) < ((((*(ch_info_params)).num_ch) as i32)))) { break '__kf_loop_4; }
                    if ((((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq) == (chan_freq))) && (((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq).wrapping_add((((20 as i32)) as u32)))) != (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((4 as i32)))) as isize))).chan_freq))))) && (((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq).wrapping_sub((((20 as i32)) as u32)))) != (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_sub((4 as i32)))) as isize))).chan_freq)))) {
                        ((*(chan_info).wrapping_offset((j) as isize))).weight = (((53328 as i32)) as u32);
                    }
                }
            }
        }
    }
    {
        i = ((((ht40plus2gendch).wrapping_add((((1 as i32)) as u32)))) as u8);
        let mut __kf_first_5: bool = true;
        '__kf_loop_5: loop {
            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) <= ((13 as i32)))) { break '__kf_loop_5; }
            chan_freq = wlan_reg_legacy_chan_to_freq((*(mac_ctx)).pdev, i);
            {
                j = (0 as u8);
                let mut __kf_first_6: bool = true;
                '__kf_loop_6: loop {
                    if __kf_first_6 { __kf_first_6 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as i32)) < ((((*(ch_info_params)).num_ch) as i32)))) { break '__kf_loop_6; }
                    if ((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq) == (chan_freq))) && (((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq).wrapping_sub((((20 as i32)) as u32)))) != (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_sub((4 as i32)))) as isize))).chan_freq)))) {
                        ((*(chan_info).wrapping_offset((j) as isize))).weight = (((53328 as i32)) as u32);
                    }
                }
            }
        }
    }
    chan_info = (*(ch_info_params)).ch_info;
    info = ((__qdf_mem_malloc((((150 as i32)) as u64), ((b"sap_sort_chl_weight_ht40_24_g\0".as_ptr()) as *const u8), (((2852 as i32)) as u32))) as *mut u8);
    if (!(!(info).is_null())) {
        return;
    }
    {
        j = (0 as u8);
        let mut __kf_first_7: bool = true;
        '__kf_loop_7: loop {
            if __kf_first_7 { __kf_first_7 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((((j) as i32)) < ((((*(ch_info_params)).num_ch) as i32)))) { break '__kf_loop_7; }
            if (*(chan_info)).valid {
                { let __old = len; let __nv = __old.wrapping_add(((scnprintf((info).wrapping_offset((len) as isize), (((((((150 as i32)) as u32)).wrapping_sub(len))) as u64), ((b"%d[%d,%d,%d] \0".as_ptr()) as *const u8), (*(chan_info)).chan_freq, (*(chan_info)).weight, (*(chan_info)).rssi_agr, (((*(chan_info)).bss_count) as i32))) as u32)); len = __nv; __nv };
            }
            { let __old = chan_info; let __nv = (__old).wrapping_offset(1); chan_info = __nv; __old };
            if ((len) >= ((((125 as i32)) as u32))) {
                __qdf_trace_noop((((57 as i32)) as u32), ((b"ACS 40 Mhz freq score: %s\0".as_ptr()) as *const u8), info);
                len = (0 as u32);
            }
        }
    }
    if (len) != 0 {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"ACS 40 Mhz freq score: %s\0".as_ptr()) as *const u8), info);
    }
    __qdf_mem_free(((info) as *mut core::ffi::c_void));
    sap_sort_chl_weight(mac_ctx, ch_info_params, sap_ctx);
}

// source line 2886
unsafe extern "C" fn sap_sort_chl_weight_40_mhz(mut mac_ctx: *mut mac_context, mut sap_ctx: *mut sap_context, mut ch_info_params: *mut sap_sel_ch_info) -> u32 {
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    let mut chan_info: *mut sap_ch_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_ch_info);
    let mut minIdx: u8 = 0 as u8;
    let mut acs_ch_params: ch_params = { let mut __init: ch_params = core::mem::zeroed();
__init.ch_width = (0 as u32);
__init };
    let mut center_freq_diff: i8 = 0 as i8;
    let mut combined_weight: u32 = 0 as u32;
    let mut min_ch_weight: u32 = 0 as u32;
    let mut valid_chans: u32 = (0 as u32);
    let mut has_valid: bool = false;
    let mut all_ch_safe: bool = false;
    let mut is_present_in_acs: bool = false;
    let mut len: u32 = (0 as u32);
    let mut info: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut is_acs_channel: bool = false;
    let mut mode: u32 = wlan_get_opmode_from_vdev_id((*(mac_ctx)).pdev, (*(sap_ctx)).vdev_id);
    if ((mode) == ((((18 as i32)) as u32))) {
        return (((14 as i32)) as u32);
    }
    chan_info = (*(ch_info_params)).ch_info;
    info = ((__qdf_mem_malloc((((150 as i32)) as u64), ((b"sap_sort_chl_weight_40_mhz\0".as_ptr()) as *const u8), (((2909 as i32)) as u32))) as *mut u8);
    if (!(!(info).is_null())) {
        return (((2 as i32)) as u32);
    }
    {
        j = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((((j) as i32)) < ((((*(ch_info_params)).num_ch) as i32)))) { break '__kf_loop_1; }
            if wlan_reg_is_24ghz_ch_freq(((*(chan_info).wrapping_offset((j) as isize))).chan_freq) {
                continue '__kf_loop_1;
            }
            if ((*(chan_info).wrapping_offset((j) as isize))).weight_calc_done {
                continue '__kf_loop_1;
            }
            (acs_ch_params).ch_width = (((1 as i32)) as u32);
            wlan_reg_set_channel_params_for_pwrmode((*(mac_ctx)).pdev, ((*(chan_info).wrapping_offset((j) as isize))).chan_freq, (0 as u32), (((&raw mut (acs_ch_params))) as *mut ch_params), (0 as i32));
            if (((acs_ch_params).ch_width) != ((((1 as i32)) as u32))) {
                ((*(chan_info).wrapping_offset((j) as isize))).weight = (((53328 as i32)) as u32);
                ((*(chan_info).wrapping_offset((j) as isize))).weight_calc_done = ((1 as i32)) != 0;
                continue '__kf_loop_1;
            }
            center_freq_diff = (((((acs_ch_params).mhz_freq_seg0).wrapping_sub(((*(chan_info).wrapping_offset((j) as isize))).chan_freq))) as i8);
            if ((((center_freq_diff) as i32)) != ((10 as i32))) {
                ((*(chan_info).wrapping_offset((j) as isize))).weight = (((53328 as i32)) as u32);
                ((*(chan_info).wrapping_offset((j) as isize))).weight_calc_done = ((1 as i32)) != 0;
                continue '__kf_loop_1;
            }
            if ((((((j) as i32)).wrapping_add((1 as i32)))) > ((((*(ch_info_params)).num_ch) as i32))) {
                continue '__kf_loop_1;
            }
            if (!(((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq).wrapping_add((((20 as i32)) as u32)))) == (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((1 as i32)))) as isize))).chan_freq)))) {
                ((*(chan_info).wrapping_offset((j) as isize))).weight = (((53328 as i32)) as u32);
                ((*(chan_info).wrapping_offset((j) as isize))).weight_calc_done = ((1 as i32)) != 0;
                if ((((((*(chan_info).wrapping_offset((j) as isize))).chan_freq).wrapping_add((((20 as i32)) as u32)))) == (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((1 as i32)))) as isize))).chan_freq)) {
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((1 as i32)))) as isize))).weight = (((53328 as i32)) as u32);
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((1 as i32)))) as isize))).weight_calc_done = ((1 as i32)) != 0;
                }
                continue '__kf_loop_1;
            }
            combined_weight = ((((*(chan_info).wrapping_offset((j) as isize))).weight).wrapping_add(((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add((1 as i32)))) as isize))).weight));
            min_ch_weight = ((*(chan_info).wrapping_offset((j) as isize))).weight;
            minIdx = (0 as u8);
            has_valid = ((0 as i32)) != 0;
            all_ch_safe = ((1 as i32)) != 0;
            is_present_in_acs = ((0 as i32)) != 0;
            {
                i = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_2; }
                    if ((min_ch_weight) > (((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add(((i) as i32)))) as isize))).weight)) {
                        min_ch_weight = ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add(((i) as i32)))) as isize))).weight;
                        minIdx = i;
                    }
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add(((i) as i32)))) as isize))).weight = (((53328 as i32)) as u32);
                    ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add(((i) as i32)))) as isize))).weight_calc_done = ((1 as i32)) != 0;
                    if ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add(((i) as i32)))) as isize))).valid {
                        has_valid = ((1 as i32)) != 0;
                    }
                    if (!(policy_mgr_is_sap_freq_allowed((*(mac_ctx)).psoc, mode, ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add(((i) as i32)))) as isize))).chan_freq))) {
                        all_ch_safe = ((0 as i32)) != 0;
                    }
                    is_acs_channel = wlansap_is_channel_present_in_acs_list(((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add(((i) as i32)))) as isize))).chan_freq, (*((*(sap_ctx)).acs_cfg)).freq_list, (*((*(sap_ctx)).acs_cfg)).ch_list_count);
                    if is_acs_channel {
                        is_present_in_acs = ((1 as i32)) != 0;
                    }
                }
            }
            sap_override_6ghz_psc_minidx(mac_ctx, ((((chan_info).wrapping_offset((j) as isize))) as *mut sap_ch_info), (((2 as i32)) as u8), (((&raw mut (minIdx))) as *mut u8));
            ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add(((minIdx) as i32)))) as isize))).weight = combined_weight;
            if (((((((has_valid) as i32)) != 0) && ((((all_ch_safe) as i32)) != 0))) && ((((is_present_in_acs) as i32)) != 0)) {
                { let __old = valid_chans; let __nv = (__old).wrapping_add(1); valid_chans = __nv; __old };
                { let __old = len; let __nv = __old.wrapping_add(((scnprintf((info).wrapping_offset((len) as isize), (((((((150 as i32)) as u32)).wrapping_sub(len))) as u64), ((b"%d[%d,%d,%d] \0".as_ptr()) as *const u8), ((*(chan_info).wrapping_offset((((((j) as i32)).wrapping_add(((minIdx) as i32)))) as isize))).chan_freq, combined_weight, (acs_ch_params).mhz_freq_seg0, valid_chans)) as u32)); len = __nv; __nv };
            }
            if ((len) >= ((((125 as i32)) as u32))) {
                __qdf_trace_noop((((57 as i32)) as u32), ((b"ACS 40 Mhz freq score: %s\0".as_ptr()) as *const u8), info);
                len = (0 as u32);
            }
        }
    }
    if (len) != 0 {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"ACS 40 Mhz freq score: %s\0".as_ptr()) as *const u8), info);
    }
    __qdf_mem_free(((info) as *mut core::ffi::c_void));
    if (!((valid_chans) != 0)) {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"no valid chan bonding with CH_WIDTH_40MHZ\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    sap_sort_chl_weight(mac_ctx, ch_info_params, sap_ctx);
    return (0 as u32);
}

// source line 3041
unsafe extern "C" fn sap_restore_chan_weight(mut spect_info: *mut sap_sel_ch_info) {
    let mut i: u32 = 0 as u32;
    let mut spect_ch: *mut sap_ch_info = (*(spect_info)).ch_info;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(spect_info)).num_ch) as u32)))) { break '__kf_loop_1; }
            (*(spect_ch)).weight = (*(spect_ch)).weight_copy;
            (*(spect_ch)).weight_calc_done = ((0 as i32)) != 0;
            { let __old = spect_ch; let __nv = (__old).wrapping_offset(1); spect_ch = __nv; __old };
        }
    }
}

// source line 3065
unsafe extern "C" fn sap_sort_chl_weight_all(mut mac_ctx: *mut mac_context, mut sap_ctx: *mut sap_context, mut ch_info_params: *mut sap_sel_ch_info, mut operating_band: u32, mut domain: u32, mut bw: *mut u32) {
    let mut status: u32 = 0 as u32;
    let mut ch_width: u32 = 0 as u32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                status = (0 as u32);
                ch_width = (*(bw));
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: next_bw
            1 => {
                match ((ch_width) as i128) {
                    1 => '__kf_sw_1: {
                        if (((((8 as i32)) as u32)) == (operating_band)) {
                            sap_allocate_max_weight_40_mhz(ch_info_params);
                            sap_update_vlp_deprority_chan(mac_ctx, ch_info_params);
                            sap_sort_chl_weight_ht40_24_g(mac_ctx, sap_ctx, ch_info_params, domain);
                        } else {
                            sap_allocate_max_weight_40_mhz_24_g(ch_info_params);
                            status = sap_sort_chl_weight_40_mhz(mac_ctx, sap_ctx, ch_info_params);
                        }
                        break '__kf_sw_1;
                    },
                    2 | 4 => '__kf_sw_1: {
                        status = sap_sort_chl_weight_80_mhz(mac_ctx, sap_ctx, ch_info_params);
                        break '__kf_sw_1;
                    },
                    3 => '__kf_sw_1: {
                        status = sap_sort_chl_weight_160_mhz(mac_ctx, sap_ctx, ch_info_params);
                        break '__kf_sw_1;
                    },
                    7 => '__kf_sw_1: {
                        status = sap_sort_chl_weight_320_mhz(mac_ctx, sap_ctx, ch_info_params);
                        break '__kf_sw_1;
                    },
                    _ => '__kf_sw_1: {
                        sap_sort_chl_weight(mac_ctx, ch_info_params, sap_ctx);
                        status = (0 as u32);
                    },
                }
                if ((status) != ((0 as u32))) {
                    ch_width = wlan_reg_get_next_lower_bandwidth(ch_width);
                    sap_restore_chan_weight(ch_info_params);
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                if ((ch_width) != ((*(bw)))) {
                    qdf_trace_msg((((57 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: channel width change from %d to %d\0".as_ptr()) as *const u8), ((b"sap_sort_chl_weight_all\0".as_ptr()) as *const u8), (*(bw)), ch_width);
                    (*(bw)) = ch_width;
                }
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 3139
unsafe extern "C" fn sap_is_ch_non_overlap(mut sap_ctx: *mut sap_context, mut ch: u16) -> bool {
    if (*(sap_ctx)).enableOverLapCh {
        return ((1 as i32)) != 0;
    }
    if ((((((((ch) as i32)) == ((1 as i32)))) || (((((ch) as i32)) == ((6 as i32)))))) || (((((ch) as i32)) == ((11 as i32))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 3151
unsafe extern "C" fn sap_acs_next_lower_bandwidth(mut ch_width: u32) -> u32 {
    if ((((((((ch_width) <= ((0 as u32)))) || (((ch_width) == ((((5 as i32)) as u32)))))) || (((ch_width) == ((((6 as i32)) as u32)))))) || (((ch_width) >= ((((8 as i32)) as u32))))) {
        return (((8 as i32)) as u32);
    }
    return wlan_reg_get_next_lower_bandwidth(ch_width);
}

// source line 3167
unsafe extern "C" fn sap_dump_sorted_list(mut ch_info: *mut sap_sel_ch_info) {
    let mut i: u32 = 0 as u32;
    let mut chan_info: *mut sap_ch_info = (*(ch_info)).ch_info;
    let mut info: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u32 = (0 as u32);
    info = ((__qdf_mem_malloc((((150 as i32)) as u64), ((b"sap_dump_sorted_list\0".as_ptr()) as *const u8), (((3174 as i32)) as u32))) as *mut u8);
    if (!(!(info).is_null())) {
        return;
    }
    __qdf_trace_noop((((57 as i32)) as u32), ((b"ACS sorted freq list: freq[weight]:\0".as_ptr()) as *const u8));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(ch_info)).num_ch) as u32)))) { break '__kf_loop_1; }
            if ((((((*(chan_info)).valid) as i32)) != 0) && ((((*(chan_info)).weight) < ((((26663 as i32)) as u32))))) {
                { let __old = len; let __nv = __old.wrapping_add(((scnprintf((info).wrapping_offset((len) as isize), (((((((150 as i32)) as u32)).wrapping_sub(len))) as u64), ((b"%d[%d] \0".as_ptr()) as *const u8), (*(chan_info)).chan_freq, (*(chan_info)).weight)) as u32)); len = __nv; __nv };
                if ((len) >= ((((138 as i32)) as u32))) {
                    __qdf_trace_noop((((57 as i32)) as u32), ((b"%s\0".as_ptr()) as *const u8), info);
                    len = (0 as u32);
                }
            }
            { let __old = chan_info; let __nv = (__old).wrapping_offset(1); chan_info = __nv; __old };
        }
    }
    if (len) != 0 {
        __qdf_trace_noop((((57 as i32)) as u32), ((b"%s\0".as_ptr()) as *const u8), info);
    }
    __qdf_mem_free(((info) as *mut core::ffi::c_void));
}

// source line 3204
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sap_sort_channel_list(mut mac_ctx: *mut mac_context, mut vdev_id: u8, mut ch_list: *mut qdf_list_s, mut ch_info: *mut sap_sel_ch_info, mut domain: *mut u32, mut operating_band: *mut u32) -> u32 {
    let mut country: [u8; 3] = core::mem::zeroed::<[u8; 3]>();
    let mut sap_ctx: *mut sap_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_context);
    let mut cur_bw: u32 = 0 as u32;
    let mut reg_domain: u32 = 0 as u32;
    let mut op_band: u32 = 0 as u32;
    sap_ctx = ((((*((((&raw mut ((*(mac_ctx)).sap).sapCtxList)) as *mut sap_ctx_list)).wrapping_offset((vdev_id) as isize))).sap_context) as *mut sap_context);
    if (!(!((*(sap_ctx)).acs_cfg).is_null())) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d sap acs_cfg is null\0".as_ptr()) as *const u8), ((b"sap_sort_channel_list\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((29 as i32)) as u32);
    }
    cur_bw = (((*((*(sap_ctx)).acs_cfg)).ch_width) as u32);
    if (!(sap_chan_sel_init(mac_ctx, ch_info, sap_ctx, ((0 as i32)) != 0))) {
        qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d ch select initialization failed\0".as_ptr()) as *const u8), ((b"sap_sort_channel_list\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (0 as u32);
    }
    sap_compute_spect_weight(ch_info, mac_ctx, ch_list, sap_ctx);
    wlan_reg_read_current_country((*(mac_ctx)).psoc, (((&raw mut (country))) as *mut u8));
    wlan_reg_get_domain_from_country_code((((&raw mut (reg_domain))) as *mut u32), (((((&raw mut (country))) as *mut u8)) as *const u8), (((3 as i32)) as u32));
    {
        if (((((*((*(sap_ctx)).acs_cfg)).start_ch_freq) <= (wlan_reg_ch_to_freq((((13 as i32)) as u32))))) && ((((*((*(sap_ctx)).acs_cfg)).end_ch_freq) <= (wlan_reg_ch_to_freq((((13 as i32)) as u32)))))) {
            op_band = (((8 as i32)) as u32);
        } else {
            if (((*((*(sap_ctx)).acs_cfg)).start_ch_freq) >= (wlan_reg_ch_to_freq((((13 as i32)) as u32)))) {
                op_band = (((2 as i32)) as u32);
            } else {
                op_band = (((1 as i32)) as u32);
            }
        }
    }
    sap_sort_chl_weight_all(mac_ctx, sap_ctx, ch_info, op_band, reg_domain, (((&raw mut (cur_bw))) as *mut u32));
    sap_dump_sorted_list(ch_info);
    (*((*(sap_ctx)).acs_cfg)).ch_width = ((cur_bw) as u16);
    if !(domain).is_null() {
        (*(domain)) = reg_domain;
    }
    if !(operating_band).is_null() {
        (*(operating_band)) = op_band;
    }
    return (0 as u32);
}

// source line 3256
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sap_select_channel(mut mac_handle: *mut opaque_mac_handle, mut sap_ctx: *mut sap_context, mut scan_list: *mut qdf_list_s) -> u32 {
    let mut spect_info_obj: sap_sel_ch_info = core::mem::zeroed::<sap_sel_ch_info>();
    let mut spect_info: *mut sap_sel_ch_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_sel_ch_info);
    let mut best_ch_num: u8 = 0 as u8;
    let mut best_ch_weight: u32 = 0 as u32;
    let mut ht40plus2gendch: u32 = 0 as u32;
    let mut domain: u32 = 0 as u32;
    let mut count: u8 = 0 as u8;
    let mut operating_band: u32 = 0 as u32;
    let mut mac_ctx: *mut mac_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mac_context);
    let mut best_chan_freq: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut cal_chan_freq: u32 = 0 as u32;
    let mut cal_chan_weight: u32 = 0 as u32;
    let mut pref_bw: u32 = 0 as u32;
    let mut ch_params: ch_params = core::mem::zeroed::<ch_params>();
    let mut weight_below: i32 = 0 as i32;
    let mut weight_above: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut pspect_info: *mut sap_ch_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_ch_info);
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                spect_info_obj = { let mut __init: sap_sel_ch_info = core::mem::zeroed();
__init.ch_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_ch_info);
__init.num_ch = (0 as u8);
__init };
                spect_info = (((&raw mut (spect_info_obj))) as *mut sap_sel_ch_info);
                best_ch_num = (0 as u8);
                best_ch_weight = (((26664 as i32)) as u32);
                ht40plus2gendch = (0 as u32);
                operating_band = (0 as u32);
                best_chan_freq = (0 as u32);
                mac_ctx = MAC_CONTEXT(mac_handle);
                status = sap_sort_channel_list(mac_ctx, (*(sap_ctx)).vdev_id, scan_list, spect_info, (((&raw mut (domain))) as *mut u32), (((&raw mut (operating_band))) as *mut u32));
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((57 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d failed to sort sap channel list\0".as_ptr()) as *const u8), ((b"sap_select_channel\0".as_ptr()) as *const u8), (((*(sap_ctx)).vdev_id) as i32));
                    return (0 as u32);
                }
                {
                    count = (0 as u8);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }; }
                        if !(((((count) as i32)) < ((((*(spect_info)).num_ch) as i32)))) { break '__kf_loop_1; }
                        if (!(((*((*(spect_info)).ch_info).wrapping_offset((count) as isize))).valid)) {
                            continue '__kf_loop_1;
                        }
                        best_chan_freq = ((*((*(spect_info)).ch_info).wrapping_offset((count) as isize))).chan_freq;
                        best_chan_freq = sap_select_preferred_channel_from_channel_list(best_chan_freq, sap_ctx, spect_info);
                        if ((best_chan_freq) == ((0 as u32))) {
                            continue '__kf_loop_1;
                        }
                        if (((((wlan_reg_is_24ghz_ch_freq(best_chan_freq)) as i32)) != 0) && ((!(sap_is_ch_non_overlap(sap_ctx, ((wlan_reg_freq_to_chan((*(mac_ctx)).pdev, best_chan_freq)) as u16)))))) {
                            __qdf_trace_noop((((57 as i32)) as u32), ((b"freq %d is overlapping, skipped\0".as_ptr()) as *const u8), best_chan_freq);
                            continue '__kf_loop_1;
                        }
                        best_ch_weight = ((*((*(spect_info)).ch_info).wrapping_offset((count) as isize))).weight;
                        __qdf_trace_noop((((57 as i32)) as u32), ((b"ACS Selected freq %d, weight %d\0".as_ptr()) as *const u8), best_chan_freq, best_ch_weight);
                        break '__kf_loop_1;
                    }
                }
                if (!((!(ch_in_pcl(sap_ctx, best_chan_freq))))) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                pref_bw = (((*((*(sap_ctx)).acs_cfg)).ch_width) as u32);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: next_bw
            1 => {
                __qdf_trace_noop((((57 as i32)) as u32), ((b"check bw %d\0".as_ptr()) as *const u8), pref_bw);
                {
                    count = (0 as u8);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }; }
                        if !(((((count) as i32)) < ((((*(spect_info)).num_ch) as i32)))) { break '__kf_loop_2; }
                        ch_params = { let mut __init: ch_params = core::mem::zeroed();
__init.ch_width = (0 as u32);
__init };
                        if (!(((*((*(spect_info)).ch_info).wrapping_offset((count) as isize))).valid)) {
                            continue '__kf_loop_2;
                        }
                        cal_chan_freq = ((*((*(spect_info)).ch_info).wrapping_offset((count) as isize))).chan_freq;
                        cal_chan_weight = ((*((*(spect_info)).ch_info).wrapping_offset((count) as isize))).weight;
                        if (((!(ch_in_pcl(sap_ctx, cal_chan_freq)))) || (((cal_chan_weight) > (best_ch_weight)))) {
                            continue '__kf_loop_2;
                        }
                        if ((best_chan_freq) == (cal_chan_freq)) {
                            continue '__kf_loop_2;
                        }
                        if ((sap_select_preferred_channel_from_channel_list(cal_chan_freq, sap_ctx, spect_info)) == ((0 as u32))) {
                            continue '__kf_loop_2;
                        }
                        (ch_params).ch_width = pref_bw;
                        sap_acs_set_puncture_support(sap_ctx, (((&raw mut (ch_params))) as *mut ch_params));
                        wlan_reg_set_channel_params_for_pwrmode((*(mac_ctx)).pdev, cal_chan_freq, (0 as u32), (((&raw mut (ch_params))) as *mut ch_params), (0 as i32));
                        if (((ch_params).ch_width) != (pref_bw)) {
                            continue '__kf_loop_2;
                        }
                        best_chan_freq = cal_chan_freq;
                        (*((*(sap_ctx)).acs_cfg)).ch_width = ((pref_bw) as u16);
                        __qdf_trace_noop((((57 as i32)) as u32), ((b"Changed best freq to %d Preferred freq bw %d\0".as_ptr()) as *const u8), best_chan_freq, pref_bw);
                        break '__kf_loop_2;
                    }
                }
                if ((((count) as i32)) == ((((*(spect_info)).num_ch) as i32))) {
                    pref_bw = sap_acs_next_lower_bandwidth(pref_bw);
                    if ((pref_bw) != ((((8 as i32)) as u32))) {
                        __kforge_lbl = 1; continue '__kforge_sm;
                    }
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: __kf_if_end_0
            2 => {
                (*((*(sap_ctx)).acs_cfg)).pri_ch_freq = best_chan_freq;
                if ((((operating_band) != ((((8 as i32)) as u32)))) || ((((((*((*(sap_ctx)).acs_cfg)).ch_width) as i32)) != ((1 as i32))))) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                best_ch_num = wlan_reg_freq_to_chan((*(mac_ctx)).pdev, best_chan_freq);
                if (((0 as u32)) == (domain)) {
                    ht40plus2gendch = (((7 as i32)) as u32);
                } else {
                    ht40plus2gendch = (((9 as i32)) as u32);
                }
                if ((((((best_ch_num) as i32)) >= ((5 as i32)))) && (((((best_ch_num) as u32)) <= (ht40plus2gendch)))) {
                    weight_below = { let __v: i32 = (26664 as i32); weight_above = __v; __v };
                    pspect_info = (*(spect_info)).ch_info;
                    {
                        i = (0 as i32);
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < ((((*(spect_info)).num_ch) as i32)))) { break '__kf_loop_3; }
                            if ((((*(pspect_info).wrapping_offset((i) as isize))).chan_freq) == (((best_chan_freq).wrapping_sub((((20 as i32)) as u32))))) {
                                weight_below = ((((*(pspect_info).wrapping_offset((i) as isize))).weight) as i32);
                            }
                            if ((((*(pspect_info).wrapping_offset((i) as isize))).chan_freq) == (((((((best_ch_num) as i32)).wrapping_add((20 as i32)))) as u32))) {
                                weight_above = ((((*(pspect_info).wrapping_offset((i) as isize))).weight) as i32);
                            }
                        }
                    }
                    if ((weight_below) < (weight_above)) {
                        (*((*(sap_ctx)).acs_cfg)).ht_sec_ch_freq = (((*((*(sap_ctx)).acs_cfg)).pri_ch_freq).wrapping_sub((((20 as i32)) as u32)));
                    } else {
                        (*((*(sap_ctx)).acs_cfg)).ht_sec_ch_freq = (((*((*(sap_ctx)).acs_cfg)).pri_ch_freq).wrapping_add((((20 as i32)) as u32)));
                    }
                } else {
                    if ((((((best_ch_num) as i32)) >= ((1 as i32)))) && (((((best_ch_num) as i32)) <= ((4 as i32))))) {
                        (*((*(sap_ctx)).acs_cfg)).ht_sec_ch_freq = (((*((*(sap_ctx)).acs_cfg)).pri_ch_freq).wrapping_add((((20 as i32)) as u32)));
                    } else {
                        if ((((((best_ch_num) as u32)) >= (ht40plus2gendch))) && (((((best_ch_num) as i32)) <= ((13 as i32))))) {
                            (*((*(sap_ctx)).acs_cfg)).ht_sec_ch_freq = (((*((*(sap_ctx)).acs_cfg)).pri_ch_freq).wrapping_sub((((20 as i32)) as u32)));
                        } else {
                            if ((((best_ch_num) as i32)) == ((14 as i32))) {
                                (*((*(sap_ctx)).acs_cfg)).ht_sec_ch_freq = (0 as u32);
                            }
                        }
                    }
                }
                (*(sap_ctx)).sec_ch_freq = (*((*(sap_ctx)).acs_cfg)).ht_sec_ch_freq;
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: sap_ch_sel_end
            3 => {
                sap_chan_sel_exit(spect_info);
                return best_chan_freq;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as u32
}

