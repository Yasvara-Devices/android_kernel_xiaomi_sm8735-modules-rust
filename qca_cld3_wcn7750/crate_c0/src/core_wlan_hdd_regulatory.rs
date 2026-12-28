// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_regulatory
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_regulatory.c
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
    pub static mut init_by_driver: bool = false;
    pub static mut init_by_reg_core: bool = false;
    #[unsafe(no_mangle)]
    pub static mut reg_channels: [regulatory_channel; 102] = [unsafe { core::mem::zeroed() }; 102];
}
use __globals::init_by_driver;
use __globals::init_by_reg_core;
pub use __globals::reg_channels;

// source line 210
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_reset_global_reg_params() {
    init_by_driver = ((0 as i32)) != 0;
    init_by_reg_core = ((0 as i32)) != 0;
}

// source line 226
#[inline(always)]
unsafe extern "C" fn hdd_update_coex_unsafe_chan_nb_user_prefer(mut hdd_ctx: *mut hdd_context, mut config_vars: *mut reg_config_vars) {
    (*(config_vars)).coex_unsafe_chan_nb_user_prefer = ucfg_mlme_get_coex_unsafe_chan_nb_user_prefer((*(hdd_ctx)).psoc);
}

// source line 236
#[inline(always)]
unsafe extern "C" fn hdd_update_coex_unsafe_chan_reg_disable(mut hdd_ctx: *mut hdd_context, mut config_vars: *mut reg_config_vars) {
    (*(config_vars)).coex_unsafe_chan_reg_disable = ucfg_mlme_get_coex_unsafe_chan_reg_disable((*(hdd_ctx)).psoc);
}

// source line 286
#[inline(always)]
unsafe extern "C" fn hdd_update_afc_config(mut hdd_ctx: *mut hdd_context, mut config_vars: *mut reg_config_vars) {
}

// source line 292
unsafe extern "C" fn reg_program_config_vars(mut hdd_ctx: *mut hdd_context, mut config_vars: *mut reg_config_vars) {
    let mut indoor_chnl_marking: u8 = (0 as u8);
    let mut band_capability: u32 = (0 as u32);
    let mut scan_11d_interval: u32 = (0 as u32);
    let mut indoor_chan_enabled: bool = ((0 as i32)) != 0;
    let mut restart_beaconing: u32 = (0 as u32);
    let mut enable_srd_chan: u8 = 0 as u8;
    let mut enable_5dot9_ghz_chan: bool = false;
    let mut status: u32 = 0 as u32;
    let mut country_priority: bool = ((0 as i32)) != 0;
    let mut value: bool = ((0 as i32)) != 0;
    let mut enable_dfs_scan: bool = ((1 as i32)) != 0;
    status = ucfg_mlme_get_band_capability((*(hdd_ctx)).psoc, (((&raw mut (band_capability))) as *mut u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get MLME band cap, defaulting to BAND_ALL\0".as_ptr()) as *const u8), ((b"reg_program_config_vars\0".as_ptr()) as *const u8));
    }
    status = ucfg_policy_mgr_get_indoor_chnl_marking((*(hdd_ctx)).psoc, (((&raw mut (indoor_chnl_marking))) as *mut u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: can't get indoor channel marking, using default\0".as_ptr()) as *const u8), ((b"reg_program_config_vars\0".as_ptr()) as *const u8));
    }
    status = ucfg_mlme_is_11d_enabled((*(hdd_ctx)).psoc, (((&raw mut (value))) as *mut bool));
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid 11d_enable flag\0".as_ptr()) as *const u8), ((b"reg_program_config_vars\0".as_ptr()) as *const u8));
    }
    (*(config_vars)).enable_11d_support = ((value) as u32);
    ucfg_mlme_get_nol_across_regdmn((*(hdd_ctx)).psoc, (((&raw mut (value))) as *mut bool));
    (*(config_vars)).retain_nol_across_regdmn_update = value;
    ucfg_mlme_get_scan_11d_interval((*(hdd_ctx)).psoc, (((&raw mut (scan_11d_interval))) as *mut u32));
    (*(config_vars)).scan_11d_interval = scan_11d_interval;
    ucfg_mlme_get_sap_country_priority((*(hdd_ctx)).psoc, (((&raw mut (country_priority))) as *mut bool));
    (*(config_vars)).userspace_ctry_priority = ((country_priority) as u32);
    ucfg_scan_cfg_get_dfs_chan_scan_allowed((*(hdd_ctx)).psoc, (((&raw mut (enable_dfs_scan))) as *mut bool));
    (*(config_vars)).dfs_enabled = ((enable_dfs_scan) as u32);
    ucfg_mlme_get_indoor_channel_support((*(hdd_ctx)).psoc, (((&raw mut (indoor_chan_enabled))) as *mut bool));
    (*(config_vars)).indoor_chan_enabled = ((indoor_chan_enabled) as u32);
    (*(config_vars)).force_ssc_disable_indoor_channel = ((indoor_chnl_marking) as u32);
    (*(config_vars)).band_capability = band_capability;
    ucfg_mlme_get_restart_beaconing_on_ch_avoid((*(hdd_ctx)).psoc, (((&raw mut (restart_beaconing))) as *mut u32));
    (*(config_vars)).restart_beaconing = restart_beaconing;
    ucfg_mlme_get_etsi_srd_chan_in_master_mode((*(hdd_ctx)).psoc, (((&raw mut (enable_srd_chan))) as *mut u8));
    (*(config_vars)).enable_srd_chan_in_master_mode = enable_srd_chan;
    ucfg_mlme_get_11d_in_world_mode((*(hdd_ctx)).psoc, (((&raw mut (*(config_vars)).enable_11d_in_world_mode)) as *mut bool));
    ucfg_mlme_get_5dot9_ghz_chan_in_master_mode((*(hdd_ctx)).psoc, (((&raw mut (enable_5dot9_ghz_chan))) as *mut bool));
    (*(config_vars)).enable_5dot9_ghz_chan_in_master_mode = enable_5dot9_ghz_chan;
    hdd_update_coex_unsafe_chan_nb_user_prefer(hdd_ctx, config_vars);
    hdd_update_coex_unsafe_chan_reg_disable(hdd_ctx, config_vars);
    hdd_update_afc_config(hdd_ctx, config_vars);
    (*(config_vars)).sta_sap_scc_on_indoor_channel = ucfg_policy_mgr_get_sta_sap_scc_on_indoor_chnl((*(hdd_ctx)).psoc);
    (*(config_vars)).p2p_indoor_ch_support = ucfg_p2p_get_indoor_ch_support((*(hdd_ctx)).psoc);
}

// source line 720
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_modify_indoor_channel_state_flags(mut hdd_ctx: *mut hdd_context, mut wiphy_chan: *mut ieee80211_channel, mut cds_chan: *mut regulatory_channel, mut chan_enum: u32, mut chan_num: i32, mut disable: bool) {
    let mut indoor_support: bool = false;
    ucfg_mlme_get_indoor_channel_support((*(hdd_ctx)).psoc, (((&raw mut (indoor_support))) as *mut bool));
    if disable {
        if ((((*(wiphy_chan)).flags) & ((((512 as i32)) as u32)))) != 0 {
            { let __lp = ((&raw mut (*(wiphy_chan)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
            qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Mark indoor channel %d as disable\0".as_ptr()) as *const u8), ((b"hdd_modify_indoor_channel_state_flags\0".as_ptr()) as *const u8), (*(cds_chan)).center_freq);
            (*(cds_chan)).state = (0 as u32);
        }
    } else {
        if ((((*(wiphy_chan)).flags) & ((((512 as i32)) as u32)))) != 0 {
            { let __lp = ((&raw mut (*(wiphy_chan)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((1 as i32)))) as u32))); *__lp = __nv; __nv };
            if ((((((*(wiphy_chan)).flags) & ((((10 as i32)) as u32)))) != 0) || (((((((indoor_support) as i32)) == ((0 as i32)))) && (((((*(wiphy_chan)).flags) & ((((512 as i32)) as u32)))) != 0)))) {
                (*(cds_chan)).state = (((2 as i32)) as u32);
            } else {
                (*(cds_chan)).state = (((3 as i32)) as u32);
            }
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Mark indoor channel %d as cds_chan state %d\0".as_ptr()) as *const u8), (((*(cds_chan)).chan_num) as i32), (*(cds_chan)).state);
        }
    }
}

// source line 766
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_update_indoor_channel(mut hdd_ctx: *mut hdd_context, mut disable: bool) {
    let mut band_num: i32 = 0 as i32;
    let mut chan_num: i32 = 0 as i32;
    let mut chan_enum: u32 = (0 as u32);
    let mut wiphy_chan: *mut ieee80211_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_channel);
    let mut wiphy_chan_144: *mut ieee80211_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_channel);
    let mut cds_chan: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut band_capability: u8 = 0 as u8;
    let mut wiphy: *mut wiphy = (*(hdd_ctx)).wiphy;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"mark indoor channel disable: %d\0".as_ptr()) as *const u8), ((disable) as i32));
    band_capability = (((*(hdd_ctx)).curr_band) as u8);
    {
        band_num = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = band_num; let __nv = (__old).wrapping_add(1); band_num = __nv; __old }; }
            if !(((band_num) < ((6 as i32)))) { break '__kf_loop_1; }
            if (!(!((*((((&raw mut (*(wiphy)).bands)) as *mut *mut ieee80211_supported_band)).wrapping_offset((band_num) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            {
                chan_num = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = chan_num; let __nv = (__old).wrapping_add(1); chan_num = __nv; __old }; }
                    if !(((((chan_num) < ((*((*((((&raw mut (*(wiphy)).bands)) as *mut *mut ieee80211_supported_band)).wrapping_offset((band_num) as isize)))).n_channels))) && (((chan_enum) < ((((102 as i32)) as u32)))))) { break '__kf_loop_2; }
                    wiphy_chan = (((((*((*((((&raw mut (*(wiphy)).bands)) as *mut *mut ieee80211_supported_band)).wrapping_offset((band_num) as isize)))).channels).wrapping_offset((chan_num) as isize))) as *mut ieee80211_channel);
                    cds_chan = (((((((&raw mut (reg_channels))) as *mut regulatory_channel)).wrapping_offset((chan_enum) as isize))) as *mut regulatory_channel);
                    if ((chan_enum) == ((((33 as i32)) as u32))) {
                        wiphy_chan_144 = wiphy_chan;
                    }
                    { let __old = chan_enum; let __nv = (__old).wrapping_add(1); chan_enum = __nv; __old };
                    hdd_modify_indoor_channel_state_flags(hdd_ctx, wiphy_chan, cds_chan, chan_enum, chan_num, disable);
                }
            }
        }
    }
    if (((0 as u32)) != (ucfg_reg_notify_sap_event((*(hdd_ctx)).pdev, disable))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to notify sap event\0".as_ptr()) as *const u8), ((b"hdd_update_indoor_channel\0".as_ptr()) as *const u8));
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
}

// source line 820
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_program_country_code(mut hdd_ctx: *mut hdd_context) {
}

// source line 838
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_reg_wait_for_country_change(mut hdd_ctx: *mut hdd_context) {
    qdf_mutex_acquire((((&raw mut (*(hdd_ctx)).regulatory_status_lock)) as *mut qdf_lock_s));
    if (*(hdd_ctx)).is_regulatory_update_in_progress {
        qdf_mutex_release((((&raw mut (*(hdd_ctx)).regulatory_status_lock)) as *mut qdf_lock_s));
        __qdf_trace_noop((((51 as i32)) as u32), ((b"waiting for channel list to update\0".as_ptr()) as *const u8));
        qdf_wait_for_event_completion((((&raw mut (*(hdd_ctx)).regulatory_update_event)) as *mut qdf_evt), (((4500 as i32)) as u32));
        qdf_mutex_acquire((((&raw mut (*(hdd_ctx)).regulatory_status_lock)) as *mut qdf_lock_s));
        (*(hdd_ctx)).is_regulatory_update_in_progress = ((0 as i32)) != 0;
        qdf_mutex_release((((&raw mut (*(hdd_ctx)).regulatory_status_lock)) as *mut qdf_lock_s));
    } else {
        qdf_mutex_release((((&raw mut (*(hdd_ctx)).regulatory_status_lock)) as *mut qdf_lock_s));
    }
}

// source line 859
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_reg_set_country(mut hdd_ctx: *mut hdd_context, mut __loc_country_code: *mut u8) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut cc: [u8; 3] = core::mem::zeroed::<[u8; 3]>();
    let mut alpha2: [u8; 3] = core::mem::zeroed::<[u8; 3]>();
    let mut cc_src: u32 = 0 as u32;
    if (!(!(__loc_country_code).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: country_code is null\0".as_ptr()) as *const u8), ((b"hdd_reg_set_country\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(ucfg_reg_is_user_country_set_allowed((*(hdd_ctx)).psoc))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: user_country is not allowed\0".as_ptr()) as *const u8), ((b"hdd_reg_set_country\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    qdf_mem_copy((((((&raw mut (cc))) as *mut u8)) as *mut core::ffi::c_void), ((__loc_country_code) as *const core::ffi::c_void), (((2 as i32)) as u32));
    (*((((&raw mut (cc))) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (0 as u8);
    if (!((qdf_mem_cmp(((__loc_country_code) as *const core::ffi::c_void), (((((&raw mut ((*(hdd_ctx)).reg).alpha2)) as *mut u8)) as *const core::ffi::c_void), (((2 as i32)) as u64))) != 0)) {
        cc_src = ucfg_reg_get_cc_and_src((*(hdd_ctx)).psoc, (((&raw mut (alpha2))) as *mut u8));
        if ((((cc_src) == ((((4 as i32)) as u32)))) || (((cc_src) == ((((2 as i32)) as u32))))) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"country code is the same\0".as_ptr()) as *const u8));
            return (0 as i32);
        }
    }
    qdf_event_reset((((&raw mut (*(hdd_ctx)).regulatory_update_event)) as *mut qdf_evt));
    qdf_mutex_acquire((((&raw mut (*(hdd_ctx)).regulatory_status_lock)) as *mut qdf_lock_s));
    (*(hdd_ctx)).is_regulatory_update_in_progress = ((1 as i32)) != 0;
    qdf_mutex_release((((&raw mut (*(hdd_ctx)).regulatory_status_lock)) as *mut qdf_lock_s));
    status = ucfg_reg_set_country((*(hdd_ctx)).pdev, (((&raw mut (cc))) as *mut u8));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set country\0".as_ptr()) as *const u8), ((b"hdd_reg_set_country\0".as_ptr()) as *const u8));
        qdf_mutex_acquire((((&raw mut (*(hdd_ctx)).regulatory_status_lock)) as *mut qdf_lock_s));
        (*(hdd_ctx)).is_regulatory_update_in_progress = ((0 as i32)) != 0;
        qdf_mutex_release((((&raw mut (*(hdd_ctx)).regulatory_status_lock)) as *mut qdf_lock_s));
    }
    if (!(cds_is_driver_loading())) {
        hdd_reg_wait_for_country_change(hdd_ctx);
    }
    return qdf_status_to_os_return(status);
}

// source line 906
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_reg_legacy_setband_to_reg_wifi_band_bitmap(mut qca_setband: u8) -> u32 {
    let mut band_bitmap: u32 = (0 as u32);
    match ((((qca_setband) as i32)) as i128) {
        0 => '__kf_sw_1: {
            { let __old = band_bitmap; let __nv = (__old | ((((7 as u64)) as u32))); band_bitmap = __nv; __nv };
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            { let __old = band_bitmap; let __nv = (__old | ((((2 as u64)) as u32))); band_bitmap = __nv; __nv };
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            { let __old = band_bitmap; let __nv = (__old | ((((1 as u64)) as u32))); band_bitmap = __nv; __nv };
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid band value %u\0".as_ptr()) as *const u8), ((b"hdd_reg_legacy_setband_to_reg_wifi_band_bitmap\0".as_ptr()) as *const u8), ((qca_setband) as i32));
            return (0 as u32);
        },
    }
    return band_bitmap;
}

// source line 928
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_reg_set_band(mut dev: *mut net_device, mut band_bitmap: u32) -> i32 {
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut current_band: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    hdd_ctx = (*(adapter)).hdd_ctx;
    if (!((band_bitmap) != 0)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Can't disable all bands\0".as_ptr()) as *const u8), ((b"hdd_reg_set_band\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"change band to %u\0".as_ptr()) as *const u8), band_bitmap);
    if ((ucfg_reg_get_band((*(hdd_ctx)).pdev, (((&raw mut (current_band))) as *mut u32))) != ((0 as u32))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Failed to get current band config\0".as_ptr()) as *const u8));
        return ((5 as i32)).wrapping_neg();
    }
    if ((((current_band) == (band_bitmap))) && ((!(ucfg_reg_get_keep_6ghz_sta_cli_connection((*(hdd_ctx)).pdev))))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"band is the same so not updating\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    if hdd_is_chan_switch_in_progress() {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"channel switch is in progress\0".as_ptr()) as *const u8));
        status = policy_mgr_wait_chan_switch_complete_evt((*(hdd_ctx)).psoc);
        if (!((((0 as u32)) == (status)))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: qdf wait for csa event failed\0".as_ptr()) as *const u8), ((b"hdd_reg_set_band\0".as_ptr()) as *const u8));
            return (16 as i32);
        }
    }
    (*(hdd_ctx)).curr_band = wlan_reg_band_bitmap_to_band_info(band_bitmap);
    if (((0 as u32)) != (ucfg_reg_set_band((*(hdd_ctx)).pdev, band_bitmap))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set the band bitmap value to %u\0".as_ptr()) as *const u8), ((b"hdd_reg_set_band\0".as_ptr()) as *const u8), band_bitmap);
        return ((22 as i32)).wrapping_neg();
    }
    status = ucfg_cm_set_roam_band_update((*(hdd_ctx)).psoc, (*((*(adapter)).deflink)).vdev_id);
    ucfg_cm_set_roam_band_mask((*(hdd_ctx)).psoc, (*((*(adapter)).deflink)).vdev_id, band_bitmap);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to send RSO update to fw on set band\0".as_ptr()) as *const u8), ((b"hdd_reg_set_band\0".as_ptr()) as *const u8));
    }
    return (0 as i32);
}

// source line 1064
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_reg_notifier(mut wiphy: *mut wiphy, mut request: *mut regulatory_request) {
    let mut status: u32 = (0 as u32);
    let mut hdd_ctx: *mut hdd_context = ((wiphy_priv(wiphy)) as *mut hdd_context);
    let mut country: [u8; 3] = { let mut __init: [u8; 3] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut update_already_in_progress: bool = (*(hdd_ctx)).is_regulatory_update_in_progress;
    if (((((((cds_is_driver_unloading()) as i32)) != 0) || ((((cds_is_driver_recovering()) as i32)) != 0))) || ((((cds_is_driver_in_bad_state()) as i32)) != 0)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unloading or ssr in progress, ignore\0".as_ptr()) as *const u8), ((b"hdd_reg_notifier\0".as_ptr()) as *const u8));
        return;
    }
    if (*(hdd_ctx)).is_wiphy_suspended {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: system/cfg80211 is already suspend\0".as_ptr()) as *const u8), ((b"hdd_reg_notifier\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return;
    }
    if (((*(hdd_ctx)).driver_status) == ((((2 as i32)) as u32))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Driver module is closed, dropping request\0".as_ptr()) as *const u8), ((b"hdd_reg_notifier\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return;
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"country: %c%c, initiator %d, dfs_region: %d\0".as_ptr()) as *const u8), (((*((((&raw mut (*(request)).alpha2)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (*(request)).alpha2)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (*(request)).initiator, (*(request)).dfs_region);
    match (((*(request)).initiator) as i128) {
        1 => '__kf_sw_1: {
            if (((*(request)).user_reg_hint_type) != ((((1 as i32)) as u32))) {
                return;
            }
            qdf_event_reset((((&raw mut (*(hdd_ctx)).regulatory_update_event)) as *mut qdf_evt));
            qdf_mutex_acquire((((&raw mut (*(hdd_ctx)).regulatory_status_lock)) as *mut qdf_lock_s));
            (*(hdd_ctx)).is_regulatory_update_in_progress = ((1 as i32)) != 0;
            qdf_mutex_release((((&raw mut (*(hdd_ctx)).regulatory_status_lock)) as *mut qdf_lock_s));
            qdf_mem_copy((((((&raw mut (country))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(request)).alpha2)) as *mut u8)) as *const core::ffi::c_void), (((3u64)) as u32));
            status = ucfg_reg_set_country((*(hdd_ctx)).pdev, (((&raw mut (country))) as *mut u8));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    if (((((0 as u32)) != (status))) && ((!(update_already_in_progress)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set country\0".as_ptr()) as *const u8), ((b"hdd_reg_notifier\0".as_ptr()) as *const u8));
        qdf_mutex_acquire((((&raw mut (*(hdd_ctx)).regulatory_status_lock)) as *mut qdf_lock_s));
        (*(hdd_ctx)).is_regulatory_update_in_progress = ((0 as i32)) != 0;
        qdf_mutex_release((((&raw mut (*(hdd_ctx)).regulatory_status_lock)) as *mut qdf_lock_s));
    }
}

// source line 1243
unsafe extern "C" fn fill_wiphy_channel_320mhz(mut wiphy_chan: *mut ieee80211_channel, mut max_bw: u16) {
    if ((((max_bw) as i32)) < ((320 as i32))) {
        { let __lp = ((&raw mut (*(wiphy_chan)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((524288 as i32)) as u32))); *__lp = __nv; __nv };
    }
}

// source line 1257
unsafe extern "C" fn fill_wiphy_channel(mut wiphy_chan: *mut ieee80211_channel, mut cur_chan: *mut regulatory_channel) {
    (*(wiphy_chan)).flags = (0 as u32);
    (*(wiphy_chan)).max_power = (*(cur_chan)).tx_power;
    if ((((((*(cur_chan)).chan_flags) as u64)) & ((1 as u64)))) != 0 {
        { let __lp = ((&raw mut (*(wiphy_chan)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if ((((((*(cur_chan)).chan_flags) as u64)) & ((2 as u64)))) != 0 {
        { let __lp = ((&raw mut (*(wiphy_chan)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if ((((((*(cur_chan)).chan_flags) as u64)) & ((8 as u64)))) != 0 {
        { let __lp = ((&raw mut (*(wiphy_chan)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if ((((((*(cur_chan)).chan_flags) as u64)) & ((64 as u64)))) != 0 {
        { let __lp = ((&raw mut (*(wiphy_chan)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((64 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if ((((((*(cur_chan)).chan_flags) as u64)) & ((512 as u64)))) != 0 {
        { let __lp = ((&raw mut (*(wiphy_chan)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((512 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if (((((*(cur_chan)).max_bw) as i32)) < ((10 as i32))) {
        { let __lp = ((&raw mut (*(wiphy_chan)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4096 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if (((((*(cur_chan)).max_bw) as i32)) < ((20 as i32))) {
        { let __lp = ((&raw mut (*(wiphy_chan)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2048 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if (((((*(cur_chan)).max_bw) as i32)) < ((40 as i32))) {
        { let __lp = ((&raw mut (*(wiphy_chan)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((48 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if (((((*(cur_chan)).max_bw) as i32)) < ((80 as i32))) {
        { let __lp = ((&raw mut (*(wiphy_chan)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((128 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if (((((*(cur_chan)).max_bw) as i32)) < ((160 as i32))) {
        { let __lp = ((&raw mut (*(wiphy_chan)).flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((256 as i32)) as u32))); *__lp = __nv; __nv };
    }
    fill_wiphy_channel_320mhz(wiphy_chan, (*(cur_chan)).max_bw);
    (*(wiphy_chan)).orig_flags = (*(wiphy_chan)).flags;
}

// source line 1291
unsafe extern "C" fn fill_wiphy_band_channels(mut wiphy: *mut wiphy, mut cur_chan_list: *mut regulatory_channel, mut band_id: u8) {
    let mut wiphy_num_chan: u32 = 0 as u32;
    let mut wiphy_index: u32 = 0 as u32;
    let mut chan_cnt: u32 = 0 as u32;
    let mut wiphy_chan: *mut ieee80211_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_channel);
    if (!(!((*((((&raw mut (*(wiphy)).bands)) as *mut *mut ieee80211_supported_band)).wrapping_offset((band_id) as isize))).is_null())) {
        return;
    }
    wiphy_num_chan = (((*((*((((&raw mut (*(wiphy)).bands)) as *mut *mut ieee80211_supported_band)).wrapping_offset((band_id) as isize)))).n_channels) as u32);
    wiphy_chan = (*((*((((&raw mut (*(wiphy)).bands)) as *mut *mut ieee80211_supported_band)).wrapping_offset((band_id) as isize)))).channels;
    {
        wiphy_index = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = wiphy_index; let __nv = (__old).wrapping_add(1); wiphy_index = __nv; __old }; }
            if !(((wiphy_index) < (wiphy_num_chan))) { break '__kf_loop_1; }
            {
                chan_cnt = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = chan_cnt; let __nv = (__old).wrapping_add(1); chan_cnt = __nv; __old }; }
                    if !(((chan_cnt) < ((((102 as i32)) as u32)))) { break '__kf_loop_2; }
                    if ((((*(wiphy_chan).wrapping_offset((wiphy_index) as isize))).center_freq) == (((*(cur_chan_list).wrapping_offset((chan_cnt) as isize))).center_freq)) {
                        fill_wiphy_channel(((((wiphy_chan).wrapping_offset((wiphy_index) as isize))) as *mut ieee80211_channel), ((((cur_chan_list).wrapping_offset((chan_cnt) as isize))) as *mut regulatory_channel));
                        break '__kf_loop_2;
                    }
                }
            }
        }
    }
}

// source line 1330
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_ch_avoid_ind(mut hdd_ctxt: *mut hdd_context, mut unsafe_chan_list: *mut unsafe_ch_list, mut avoid_freq_list: *mut ch_avoid_ind_type) {
    let mut local_unsafe_list: *mut u16 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u16);
    let mut local_unsafe_list_count: u16 = 0 as u16;
    let mut restriction_mask: u32 = 0 as u32;
    let mut i: u8 = 0 as u8;
    if (!(!(hdd_ctxt).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid arguments\0".as_ptr()) as *const u8), ((b"hdd_ch_avoid_ind\0".as_ptr()) as *const u8));
        return;
    }
    mutex_lock((((&raw mut (*(hdd_ctxt)).avoid_freq_lock)) as *mut mutex));
    qdf_mem_copy((((((&raw mut (*(hdd_ctxt)).coex_avoid_freq_list)) as *mut ch_avoid_ind_type)) as *mut core::ffi::c_void), ((avoid_freq_list) as *const core::ffi::c_void), (((680u64)) as u32));
    mutex_unlock((((&raw mut (*(hdd_ctxt)).avoid_freq_lock)) as *mut mutex));
    restriction_mask = wlan_hdd_get_restriction_mask(hdd_ctxt);
    if ((hdd_clone_local_unsafe_chan(hdd_ctxt, (((&raw mut (local_unsafe_list))) as *mut *mut u16), (((&raw mut (local_unsafe_list_count))) as *mut u16))) != ((0 as i32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to clone cur unsafe chan list\0".as_ptr()) as *const u8), ((b"hdd_ch_avoid_ind\0".as_ptr()) as *const u8));
        return;
    }
    (*(hdd_ctxt)).unsafe_channel_count = (0 as u16);
    qdf_mem_zero((((((&raw mut (*(hdd_ctxt)).unsafe_channel_list)) as *mut u16)) as *mut core::ffi::c_void), (((204u64)) as u32));
    (*(hdd_ctxt)).unsafe_channel_count = (*(unsafe_chan_list)).chan_cnt;
    wlan_hdd_set_restriction_mask(hdd_ctxt);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(unsafe_chan_list)).chan_cnt) as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (*(hdd_ctxt)).unsafe_channel_list)) as *mut u16)).wrapping_offset((i) as isize)) = (*((((&raw mut (*(unsafe_chan_list)).chan_freq_list)) as *mut u16)).wrapping_offset((i) as isize));
        }
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"number of unsafe channels is %d \0".as_ptr()) as *const u8), (((*(hdd_ctxt)).unsafe_channel_count) as i32));
    if (pld_set_wlan_unsafe_channel((*(hdd_ctxt)).parent_dev, (((&raw mut (*(hdd_ctxt)).unsafe_channel_list)) as *mut u16), (*(hdd_ctxt)).unsafe_channel_count)) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set unsafe channel\0".as_ptr()) as *const u8), ((b"hdd_ch_avoid_ind\0".as_ptr()) as *const u8));
        (*(hdd_ctxt)).unsafe_channel_count = (0 as u16);
        qdf_mem_zero((((((&raw mut (*(hdd_ctxt)).unsafe_channel_list)) as *mut u16)) as *mut core::ffi::c_void), (((204u64)) as u32));
        __qdf_mem_free(((local_unsafe_list) as *mut core::ffi::c_void));
        return;
    }
    mutex_lock((((&raw mut (*(hdd_ctxt)).avoid_freq_lock)) as *mut mutex));
    if (((*(hdd_ctxt)).dnbs_avoid_freq_list).ch_avoid_range_cnt) != 0 {
        if (wlan_hdd_merge_avoid_freqs(avoid_freq_list, (((&raw mut (*(hdd_ctxt)).dnbs_avoid_freq_list)) as *mut ch_avoid_ind_type))) != 0 {
            mutex_unlock((((&raw mut (*(hdd_ctxt)).avoid_freq_lock)) as *mut mutex));
            __qdf_trace_noop((((51 as i32)) as u32), ((b"unable to merge avoid freqs\0".as_ptr()) as *const u8));
            __qdf_mem_free(((local_unsafe_list) as *mut core::ffi::c_void));
            return;
        }
    }
    mutex_unlock((((&raw mut (*(hdd_ctxt)).avoid_freq_lock)) as *mut mutex));
    wlan_hdd_send_avoid_freq_event(hdd_ctxt, avoid_freq_list);
    if (!(((*(hdd_ctxt)).unsafe_channel_count) != 0)) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"no unsafe channels - not restarting SAP\0".as_ptr()) as *const u8));
        __qdf_mem_free(((local_unsafe_list) as *mut core::ffi::c_void));
        return;
    }
    if hdd_local_unsafe_channel_updated(hdd_ctxt, local_unsafe_list, local_unsafe_list_count, restriction_mask) {
        hdd_unsafe_channel_restart_sap(hdd_ctxt);
    }
    __qdf_mem_free(((local_unsafe_list) as *mut core::ffi::c_void));
}

// source line 1420
unsafe extern "C" fn map_nl_reg_rule_flags(mut drv_reg_rule_flag: u16, mut regd_rule_flag: *mut u32) {
    if (((((drv_reg_rule_flag) as u64)) & ((2 as u64)))) != 0 {
        { let __lp = (regd_rule_flag) as *mut u32; let __old = *__lp; let __nv = (__old | ((((128 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if (((((drv_reg_rule_flag) as u64)) & ((8 as u64)))) != 0 {
        { let __lp = (regd_rule_flag) as *mut u32; let __old = *__lp; let __nv = (__old | ((((16 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if (((((drv_reg_rule_flag) as u64)) & ((512 as u64)))) != 0 {
        { let __lp = (regd_rule_flag) as *mut u32; let __old = *__lp; let __nv = (__old | ((((8 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if (((((drv_reg_rule_flag) as u64)) & ((64 as u64)))) != 0 {
        { let __lp = (regd_rule_flag) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
    }
    { let __lp = (regd_rule_flag) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2048 as i32)) as u32))); *__lp = __nv; __nv };
}

// source line 1440
unsafe extern "C" fn dfs_reg_to_nl80211_dfs_regions(mut dfs_region: u32) -> u32 {
    match ((dfs_region) as i128) {
        0 => '__kf_sw_1: {
            return (0 as u32);
        },
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (0 as u32);
        },
    }
    0 as u32
}

// source line 1472
#[inline(always)]
unsafe extern "C" fn hdd_set_dfs_pri_multiplier(mut hdd_ctx: *mut hdd_context, mut dfs_region: u32) {
}

// source line 1481
unsafe extern "C" fn hdd_regulatory_set_wiphy_regd_sync(mut wiphy: *mut wiphy, mut regd: *mut ieee80211_regdomain) -> i32 {
    return regulatory_set_wiphy_regd_sync(wiphy, regd);
}

// source line 1495
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_send_wiphy_regd_sync_event(mut hdd_ctx: *mut hdd_context, mut send_sync_event: bool) {
    let mut regd: *mut ieee80211_regdomain = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_regdomain);
    let mut regd_rules: *mut ieee80211_reg_rule = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_reg_rule);
    let mut reg_rules_struct: reg_rule_info = core::mem::zeroed::<reg_rule_info>();
    let mut reg_rules: *mut reg_rule_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut reg_rule_info);
    let mut status: u32 = 0 as u32;
    let mut i: u8 = 0 as u8;
    if (!(!(hdd_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd_ctx is NULL\0".as_ptr()) as *const u8), ((b"hdd_send_wiphy_regd_sync_event\0".as_ptr()) as *const u8));
        return;
    }
    status = ucfg_reg_get_regd_rules((*(hdd_ctx)).pdev, (((&raw mut (reg_rules_struct))) as *mut reg_rule_info));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not get reg rules\0".as_ptr()) as *const u8), ((b"hdd_send_wiphy_regd_sync_event\0".as_ptr()) as *const u8));
        return;
    }
    reg_rules = (((&raw mut (reg_rules_struct))) as *mut reg_rule_info);
    if (!(((*(reg_rules)).num_of_reg_rules) != 0)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: no reg rules %d\0".as_ptr()) as *const u8), ((b"hdd_send_wiphy_regd_sync_event\0".as_ptr()) as *const u8), (((*(reg_rules)).num_of_reg_rules) as i32));
        return;
    }
    regd = ((__qdf_mem_malloc((((((((*(reg_rules)).num_of_reg_rules) as u64)).wrapping_mul((96u64)))).wrapping_add((32u64))), ((b"hdd_send_wiphy_regd_sync_event\0".as_ptr()) as *const u8), (((1523 as i32)) as u32))) as *mut ieee80211_regdomain);
    if (!(!(regd).is_null())) {
        return;
    }
    (*(regd)).n_reg_rules = (((*(reg_rules)).num_of_reg_rules) as u32);
    qdf_mem_copy((((((&raw mut (*(regd)).alpha2)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(reg_rules)).alpha2)) as *mut u8)) as *const core::ffi::c_void), (((3 as i32)) as u32));
    (*(regd)).dfs_region = dfs_reg_to_nl80211_dfs_regions((*(reg_rules)).dfs_region);
    hdd_set_dfs_pri_multiplier(hdd_ctx, (*(reg_rules)).dfs_region);
    regd_rules = (((&raw mut (*(regd)).reg_rules)) as *mut ieee80211_reg_rule);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Regulatory Domain %s\0".as_ptr()) as *const u8), (((&raw mut (*(regd)).alpha2)) as *mut u8));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"start freq\tend freq\t@ max_bw\tant_gain\tpwr\tflags\0".as_ptr()) as *const u8));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(reg_rules)).num_of_reg_rules) as i32)))) { break '__kf_loop_1; }
            (((*(regd_rules).wrapping_offset((i) as isize))).freq_range).start_freq_khz = ((((((((*((((&raw mut (*(reg_rules)).reg_rules)) as *mut cur_reg_rule)).wrapping_offset((i) as isize))).start_freq) as i32)).wrapping_mul((1000 as i32)))) as u32);
            (((*(regd_rules).wrapping_offset((i) as isize))).freq_range).end_freq_khz = ((((((((*((((&raw mut (*(reg_rules)).reg_rules)) as *mut cur_reg_rule)).wrapping_offset((i) as isize))).end_freq) as i32)).wrapping_mul((1000 as i32)))) as u32);
            (((*(regd_rules).wrapping_offset((i) as isize))).freq_range).max_bandwidth_khz = ((((((((*((((&raw mut (*(reg_rules)).reg_rules)) as *mut cur_reg_rule)).wrapping_offset((i) as isize))).max_bw) as i32)).wrapping_mul((1000 as i32)))) as u32);
            (((*(regd_rules).wrapping_offset((i) as isize))).power_rule).max_antenna_gain = ((((((((*((((&raw mut (*(reg_rules)).reg_rules)) as *mut cur_reg_rule)).wrapping_offset((i) as isize))).ant_gain) as i32)).wrapping_mul((100 as i32)))) as u32);
            (((*(regd_rules).wrapping_offset((i) as isize))).power_rule).max_eirp = ((((((((*((((&raw mut (*(reg_rules)).reg_rules)) as *mut cur_reg_rule)).wrapping_offset((i) as isize))).reg_power) as i32)).wrapping_mul((100 as i32)))) as u32);
            map_nl_reg_rule_flags(((*((((&raw mut (*(reg_rules)).reg_rules)) as *mut cur_reg_rule)).wrapping_offset((i) as isize))).flags, (((&raw mut ((*(regd_rules).wrapping_offset((i) as isize))).flags)) as *mut u32));
            __qdf_trace_noop((((51 as i32)) as u32), ((b"%d KHz\t%d KHz\t@ %d KHz\t%d\t\t%d\t%d\0".as_ptr()) as *const u8), (((*(regd_rules).wrapping_offset((i) as isize))).freq_range).start_freq_khz, (((*(regd_rules).wrapping_offset((i) as isize))).freq_range).end_freq_khz, (((*(regd_rules).wrapping_offset((i) as isize))).freq_range).max_bandwidth_khz, (((*(regd_rules).wrapping_offset((i) as isize))).power_rule).max_antenna_gain, (((*(regd_rules).wrapping_offset((i) as isize))).power_rule).max_eirp, ((*(regd_rules).wrapping_offset((i) as isize))).flags);
        }
    }
    if (((((send_sync_event) as i32)) != 0) && ((((hdd_hold_rtnl_lock()) as i32)) != 0)) {
        hdd_wiphy_lock((*(hdd_ctx)).wiphy, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wireless_dev));
        hdd_regulatory_set_wiphy_regd_sync((*(hdd_ctx)).wiphy, regd);
        hdd_wiphy_unlock((*(hdd_ctx)).wiphy, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wireless_dev));
        hdd_release_rtnl_lock();
    } else {
        regulatory_set_wiphy_regd((*(hdd_ctx)).wiphy, regd);
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"regd sync event sent with reg rules info\0".as_ptr()) as *const u8));
    __qdf_mem_free(((regd) as *mut core::ffi::c_void));
}

// source line 1576
unsafe extern "C" fn fill_wiphy_6ghz_band_channels(mut wiphy: *mut wiphy, mut chan_list: *mut regulatory_channel) {
    fill_wiphy_band_channels(wiphy, chan_list, (((3 as i32)) as u8));
}

// source line 1597
unsafe extern "C" fn hdd_regulatory_chanlist_dump(mut chan_list: *mut regulatory_channel) {
    let mut i: u32 = 0 as u32;
    let mut info: [u8; 192] = core::mem::zeroed::<[u8; 192]>();
    let mut len: i32 = (0 as i32);
    let mut chan: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut count: u32 = (0 as u32);
    let mut ret: i32 = 0 as i32;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"start (freq MHz, tx power dBm):\0".as_ptr()) as *const u8));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((102 as i32)) as u32)))) { break '__kf_loop_1; }
            chan = ((((chan_list).wrapping_offset((i) as isize))) as *mut regulatory_channel);
            if ((((((*(chan)).chan_flags) as u64)) & ((1 as u64)))) != 0 {
                continue '__kf_loop_1;
            }
            { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
            ret = scnprintf(((((&raw mut (info))) as *mut u8)).wrapping_offset((len) as isize), (((192u64)).wrapping_sub(((len) as u64))), ((b"%d %d \0".as_ptr()) as *const u8), (*(chan)).center_freq, (*(chan)).tx_power);
            if ((ret) <= ((0 as i32))) {
                break '__kf_loop_1;
            }
            { let __old = len; let __nv = __old.wrapping_add(ret); len = __nv; __nv };
            if ((((len) as u64)) >= ((172 as u64))) {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"%s\0".as_ptr()) as *const u8), (((&raw mut (info))) as *mut u8));
                len = (0 as i32);
            }
        }
    }
    if ((len) > ((0 as i32))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"%s\0".as_ptr()) as *const u8), (((&raw mut (info))) as *mut u8));
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"end total_count %d\0".as_ptr()) as *const u8), count);
}

// source line 1635
unsafe extern "C" fn hdd_country_change_bw_check(mut link_info: *mut wlan_hdd_link_info, mut oper_freq: u32) -> bool {
    let mut hdd_ctx: *mut hdd_context = (*((*(link_info)).adapter)).hdd_ctx;
    let mut width_changed: bool = ((0 as i32)) != 0;
    let mut width: u32 = 0 as u32;
    let mut org_bw: u16 = (0 as u16);
    let mut cur_chan_list: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut i: i32 = 0 as i32;
    cur_chan_list = ((__qdf_mem_malloc((3672 as u64), ((b"hdd_country_change_bw_check\0".as_ptr()) as *const u8), (((1645 as i32)) as u32))) as *mut regulatory_channel);
    if (!(!(cur_chan_list).is_null())) {
        return ((0 as i32)) != 0;
    }
    ucfg_reg_get_current_chan_list((*(hdd_ctx)).pdev, cur_chan_list);
    width = hdd_get_link_info_width(link_info);
    org_bw = wlan_reg_get_bw_value(width);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((102 as i32)))) { break '__kf_loop_1; }
            if ((((*(cur_chan_list).wrapping_offset((i) as isize))).state) == ((0 as u32))) {
                continue '__kf_loop_1;
            }
            if ((((((*(cur_chan_list).wrapping_offset((i) as isize))).center_freq) == (oper_freq))) && (((((org_bw) as i32)) > (((((*(cur_chan_list).wrapping_offset((i) as isize))).max_bw) as i32))))) {
                width_changed = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    __qdf_mem_free(((cur_chan_list) as *mut core::ffi::c_void));
    return width_changed;
}

// source line 1686
unsafe extern "C" fn hdd_country_change_update_sta(mut hdd_ctx: *mut hdd_context) {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut next_adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut sta_ctx: *mut hdd_station_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_ctx);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut new_phy_mode: u32 = 0 as u32;
    let mut freq_changed: bool = false;
    let mut phy_changed: bool = false;
    let mut width_changed: bool = false;
    let mut oper_freq: u32 = 0 as u32;
    let mut csr_phy_mode: u32 = 0 as u32;
    let mut dbgid: u32 = (((55 as i32)) as u32);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut vendor_phy_mode: u32 = (0 as u32);
    let mut status: u32 = 0 as u32;
    pdev = (*(hdd_ctx)).pdev;
    {
        { { { { { qdf_spin_lock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock), ((b"hdd_country_change_update_sta\0".as_ptr()) as *const u8)); hdd_get_front_adapter_no_lock(hdd_ctx, (((&raw mut (adapter))) as *mut *mut hdd_adapter)) }; (if !(adapter).is_null() { { hdd_adapter_dev_hold_debug(adapter, dbgid); } } else { { (0 as i32); } }) }; hdd_get_next_adapter_no_lock(hdd_ctx, adapter, (((&raw mut (next_adapter))) as *mut *mut hdd_adapter)) }; (if !(next_adapter).is_null() { { hdd_adapter_dev_hold_debug(next_adapter, dbgid); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock)) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { { { { qdf_spin_lock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock), ((b"hdd_country_change_update_sta\0".as_ptr()) as *const u8)); { let __v: *mut hdd_adapter = next_adapter; adapter = __v; __v } }; hdd_get_next_adapter_no_lock(hdd_ctx, adapter, (((&raw mut (next_adapter))) as *mut *mut hdd_adapter)) }; hdd_validate_next_adapter((((&raw mut (adapter))) as *mut *mut hdd_adapter), (((&raw mut (next_adapter))) as *mut *mut hdd_adapter), dbgid) }; (if !(next_adapter).is_null() { { hdd_adapter_dev_hold_debug(next_adapter, dbgid); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock)) }; }
            if !((!((!(!(adapter).is_null()))))) { break '__kf_loop_1; }
            {
                { { let __v: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info); link_info = __v; __v }; hdd_adapter_get_next_active_link_info(adapter, (((&raw mut (link_info))) as *mut *mut wlan_hdd_link_info)) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { hdd_adapter_get_next_active_link_info(adapter, (((&raw mut (link_info))) as *mut *mut wlan_hdd_link_info)); }
                    if !((!((!(!(link_info).is_null()))))) { break '__kf_loop_2; }
                    width_changed = ((0 as i32)) != 0;
                    oper_freq = hdd_get_link_info_home_channel(link_info);
                    if (oper_freq) != 0 {
                        freq_changed = wlan_reg_is_disable_for_pwrmode(pdev, oper_freq, (0 as i32));
                    } else {
                        freq_changed = ((0 as i32)) != 0;
                    }
                    match (((*(adapter)).device_mode) as i128) {
                        2 | 0 => '__kf_sw_3: {
                            __qdf_trace_noop((((51 as i32)) as u32), ((b"Update vdev %d CAP IE\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32));
                            sme_set_vdev_ies_per_band((*(hdd_ctx)).mac_handle, (*(link_info)).vdev_id, (0 as u32));
                            sta_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
                            new_phy_mode = wlan_reg_get_max_phymode(pdev, (((8 as i32)) as u32), oper_freq);
                            csr_phy_mode = csr_convert_from_reg_phy_mode(new_phy_mode);
                            phy_changed = (((*(sta_ctx)).reg_phymode) != (csr_phy_mode));
                            width_changed = hdd_country_change_bw_check(link_info, oper_freq);
                            if (!(hdd_is_vdev_in_conn_state(link_info))) {
                                hdd_set_vdev_phy_mode(adapter, vendor_phy_mode);
                                continue '__kf_loop_2;
                            }
                            if (((((((phy_changed) as i32)) != 0) || ((((freq_changed) as i32)) != 0))) || ((((width_changed) as i32)) != 0)) {
                                __qdf_trace_noop((((51 as i32)) as u32), ((b"changed: phy %d, freq %d, width %d\0".as_ptr()) as *const u8), ((phy_changed) as i32), ((freq_changed) as i32), ((width_changed) as i32));
                                status = wlan_mlo_mgr_link_switch_defer_disconnect_req((*(link_info)).vdev, (((5 as i32)) as u32), (((1 as i32)) as u32));
                                if ((((status) != ((((6 as i32)) as u32)))) && ((((0 as u32)) != (status)))) {
                                    wlan_hdd_cm_issue_disconnect(link_info, (((1 as i32)) as u32), ((0 as i32)) != 0);
                                }
                                hdd_set_vdev_phy_mode(adapter, vendor_phy_mode);
                                (*(sta_ctx)).reg_phymode = csr_phy_mode;
                            } else {
                                __qdf_trace_noop((((51 as i32)) as u32), ((b"Remain on current channel but update tx power\0".as_ptr()) as *const u8));
                                wlan_reg_update_tx_power_on_ctry_change(pdev, (*(link_info)).vdev_id);
                            }
                            break '__kf_sw_3;
                        },
                        _ => '__kf_sw_3: {
                            break '__kf_sw_3;
                        },
                    }
                }
            }
            hdd_adapter_dev_put_debug(adapter, dbgid);
        }
    }
}

// source line 1792
unsafe extern "C" fn hdd_restart_sap_with_new_phymode(mut link_info: *mut wlan_hdd_link_info, mut sap_config: *mut sap_config, mut csr_phy_mode: u32) {
    let mut adapter: *mut hdd_adapter = (*(link_info)).adapter;
    let mut hdd_ctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    let mut hostapd_state: *mut hdd_hostapd_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_hostapd_state);
    let mut sap_ctx: *mut sap_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_context);
    let mut status: u32 = 0 as u32;
    hostapd_state = (((&raw mut (*((((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx))).hostapd_state)) as *mut hdd_hostapd_state);
    sap_ctx = (*((((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx))).sap_context;
    mutex_lock((((&raw mut (*(hdd_ctx)).sap_lock)) as *mut mutex));
    if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
        (*(sap_config)).sap_orig_hw_mode = (*(sap_config)).SapHw_mode;
        (*(sap_config)).SapHw_mode = csr_phy_mode;
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Can't restart AP because it is not started\0".as_ptr()) as *const u8), ((b"hdd_restart_sap_with_new_phymode\0".as_ptr()) as *const u8));
        mutex_unlock((((&raw mut (*(hdd_ctx)).sap_lock)) as *mut mutex));
        return;
    }
    qdf_event_reset((((&raw mut (*(hostapd_state)).qdf_stop_bss_event)) as *mut qdf_evt));
    status = wlansap_stop_bss(sap_ctx);
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SAP Stop Bss fail\0".as_ptr()) as *const u8), ((b"hdd_restart_sap_with_new_phymode\0".as_ptr()) as *const u8));
        mutex_unlock((((&raw mut (*(hdd_ctx)).sap_lock)) as *mut mutex));
        return;
    }
    status = qdf_wait_single_event((((&raw mut (*(hostapd_state)).qdf_stop_bss_event)) as *mut qdf_evt), (((18000 as i32)) as u32));
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SAP Stop timeout\0".as_ptr()) as *const u8), ((b"hdd_restart_sap_with_new_phymode\0".as_ptr()) as *const u8));
        mutex_unlock((((&raw mut (*(hdd_ctx)).sap_lock)) as *mut mutex));
        return;
    }
    (*(sap_config)).chan_freq = wlansap_get_safe_channel_from_pcl_and_acs_range(sap_ctx, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32));
    (*(sap_config)).sap_orig_hw_mode = (*(sap_config)).SapHw_mode;
    (*(sap_config)).SapHw_mode = csr_phy_mode;
    qdf_event_reset((((&raw mut (*(hostapd_state)).qdf_event)) as *mut qdf_evt));
    status = wlansap_start_bss(sap_ctx, Some(hdd_hostapd_sap_event_cb), sap_config);
    if (!((((0 as u32)) == (status)))) {
        mutex_unlock((((&raw mut (*(hdd_ctx)).sap_lock)) as *mut mutex));
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SAP Start Bss fail\0".as_ptr()) as *const u8), ((b"hdd_restart_sap_with_new_phymode\0".as_ptr()) as *const u8));
        return;
    }
    status = qdf_wait_single_event((((&raw mut (*(hostapd_state)).qdf_event)) as *mut qdf_evt), (((13000 as i32)) as u32));
    if (!((((0 as u32)) == (status)))) {
        mutex_unlock((((&raw mut (*(hdd_ctx)).sap_lock)) as *mut mutex));
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SAP Start timeout\0".as_ptr()) as *const u8), ((b"hdd_restart_sap_with_new_phymode\0".as_ptr()) as *const u8));
        return;
    }
    mutex_unlock((((&raw mut (*(hdd_ctx)).sap_lock)) as *mut mutex));
}

// source line 1855
unsafe extern "C" fn hdd_is_sap_with_new_chan_width_needed(mut psoc: *mut wlan_objmgr_psoc, mut pdev: *mut wlan_objmgr_pdev, mut sap_config: *mut sap_config, mut oper_freq: u32, mut link_info: *mut wlan_hdd_link_info) -> bool {
    let mut new_ch_width: u32 = 0 as u32;
    let mut sap_ctx: *mut sap_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_context);
    new_ch_width = ((*(sap_config)).ch_params).ch_width;
    sap_ctx = (*((((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx))).sap_context;
    if ((((((((((*(sap_config)).ch_params).ch_width) != ((0 as u32)))) && (!(sap_ctx).is_null()))) && (!((*(link_info)).vdev).is_null()))) && ((((policy_mgr_get_sap_force_20mhz_for_country_id(psoc, (*(link_info)).vdev, oper_freq)) as i32)) != 0)) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Force SAP to 20MHz due to INI and country code ID\0".as_ptr()) as *const u8));
        new_ch_width = (0 as u32);
    }
    return ((new_ch_width) != (((*(sap_config)).ch_params).ch_width));
}

// source line 1890
unsafe extern "C" fn hdd_country_change_update_sap(mut hdd_ctx: *mut hdd_context) {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut next_adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut sap_config: *mut sap_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_config);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut reg_phy_mode: u32 = 0 as u32;
    let mut new_phy_mode: u32 = 0 as u32;
    let mut phy_changed: bool = false;
    let mut oper_freq: u32 = 0 as u32;
    let mut chan_width_changed: bool = false;
    let mut csr_phy_mode: u32 = 0 as u32;
    let mut dbgid: u32 = (((56 as i32)) as u32);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    pdev = (*(hdd_ctx)).pdev;
    {
        { { { { { qdf_spin_lock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock), ((b"hdd_country_change_update_sap\0".as_ptr()) as *const u8)); hdd_get_front_adapter_no_lock(hdd_ctx, (((&raw mut (adapter))) as *mut *mut hdd_adapter)) }; (if !(adapter).is_null() { { hdd_adapter_dev_hold_debug(adapter, dbgid); } } else { { (0 as i32); } }) }; hdd_get_next_adapter_no_lock(hdd_ctx, adapter, (((&raw mut (next_adapter))) as *mut *mut hdd_adapter)) }; (if !(next_adapter).is_null() { { hdd_adapter_dev_hold_debug(next_adapter, dbgid); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock)) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { { { { qdf_spin_lock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock), ((b"hdd_country_change_update_sap\0".as_ptr()) as *const u8)); { let __v: *mut hdd_adapter = next_adapter; adapter = __v; __v } }; hdd_get_next_adapter_no_lock(hdd_ctx, adapter, (((&raw mut (next_adapter))) as *mut *mut hdd_adapter)) }; hdd_validate_next_adapter((((&raw mut (adapter))) as *mut *mut hdd_adapter), (((&raw mut (next_adapter))) as *mut *mut hdd_adapter), dbgid) }; (if !(next_adapter).is_null() { { hdd_adapter_dev_hold_debug(next_adapter, dbgid); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock)) }; }
            if !((!((!(!(adapter).is_null()))))) { break '__kf_loop_1; }
            {
                { { let __v: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info); link_info = __v; __v }; hdd_adapter_get_next_active_link_info(adapter, (((&raw mut (link_info))) as *mut *mut wlan_hdd_link_info)) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { hdd_adapter_get_next_active_link_info(adapter, (((&raw mut (link_info))) as *mut *mut wlan_hdd_link_info)); }
                    if !((!((!(!(link_info).is_null()))))) { break '__kf_loop_2; }
                    oper_freq = hdd_get_link_info_home_channel(link_info);
                    match (((*(adapter)).device_mode) as i128) {
                        3 => '__kf_sw_3: {
                            policy_mgr_check_sap_restart((*(hdd_ctx)).psoc, (*(link_info)).vdev_id);
                            break '__kf_sw_3;
                        },
                        1 => '__kf_sw_3: {
                            if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(link_info)).link_flags)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
                                qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: AP is not started yet\0".as_ptr()) as *const u8), ((b"hdd_country_change_update_sap\0".as_ptr()) as *const u8));
                                break '__kf_sw_3;
                            }
                            sap_config = (((&raw mut (((*(link_info)).session).ap).sap_config)) as *mut sap_config);
                            reg_phy_mode = csr_convert_to_reg_phy_mode((*(sap_config)).sap_orig_hw_mode, oper_freq);
                            new_phy_mode = wlan_reg_get_max_phymode(pdev, reg_phy_mode, oper_freq);
                            csr_phy_mode = csr_convert_from_reg_phy_mode(new_phy_mode);
                            phy_changed = ((csr_phy_mode) != ((*(sap_config)).SapHw_mode));
                            chan_width_changed = hdd_is_sap_with_new_chan_width_needed((*(hdd_ctx)).psoc, pdev, sap_config, oper_freq, link_info);
                            __qdf_trace_noop((((51 as i32)) as u32), ((b"phy_changes: %d, chan_width_changed: %d\0".as_ptr()) as *const u8), ((phy_changed) as i32), ((chan_width_changed) as i32));
                            if phy_changed {
                                hdd_restart_sap_with_new_phymode(link_info, sap_config, csr_phy_mode);
                            } else {
                                if (((((chan_width_changed) as i32)) != 0) && ((((0 as u32)) == (policy_mgr_change_sap_channel_with_csa((*(hdd_ctx)).psoc, (*(link_info)).vdev_id, oper_freq, (0 as u32), ((1 as i32)) != 0))))) {
                                    __qdf_trace_noop((((51 as i32)) as u32), ((b"SAP CSA due to chan width changed BW 20 MHz\0".as_ptr()) as *const u8));
                                } else {
                                    policy_mgr_check_sap_restart((*(hdd_ctx)).psoc, (*(link_info)).vdev_id);
                                }
                            }
                            break '__kf_sw_3;
                        },
                        _ => '__kf_sw_3: {
                            break '__kf_sw_3;
                        },
                    }
                }
            }
            hdd_adapter_dev_put_debug(adapter, dbgid);
        }
    }
}

// source line 1971
unsafe extern "C" fn __hdd_country_change_work_handle(mut hdd_ctx: *mut hdd_context) {
    hdd_country_change_update_sta(hdd_ctx);
    sme_generic_change_country_code((*(hdd_ctx)).mac_handle, (((&raw mut ((*(hdd_ctx)).reg).alpha2)) as *mut u8));
    qdf_event_set_all((((&raw mut (*(hdd_ctx)).regulatory_update_event)) as *mut qdf_evt));
    qdf_mutex_acquire((((&raw mut (*(hdd_ctx)).regulatory_status_lock)) as *mut qdf_lock_s));
    (*(hdd_ctx)).is_regulatory_update_in_progress = ((0 as i32)) != 0;
    qdf_mutex_release((((&raw mut (*(hdd_ctx)).regulatory_status_lock)) as *mut qdf_lock_s));
    hdd_country_change_update_sap(hdd_ctx);
}

// source line 1998
unsafe extern "C" fn hdd_handle_country_change_work_error(mut hdd_ctx: *mut hdd_context, mut errno: i32) {
    if ((errno) == (((11 as i32)).wrapping_neg())) {
        qdf_sleep((((30 as i32)) as u32));
        __qdf_trace_noop((((51 as i32)) as u32), ((b"rescheduling country change work\0".as_ptr()) as *const u8));
        qdf_sched_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut (*(hdd_ctx)).country_change_work)) as *mut __qdf_work_t));
    } else {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: can not handle country change %d\0".as_ptr()) as *const u8), ((b"hdd_handle_country_change_work_error\0".as_ptr()) as *const u8), errno);
        if ((errno) == (((19 as i32)).wrapping_neg())) {
            return;
        }
        qdf_event_set_all((((&raw mut (*(hdd_ctx)).regulatory_update_event)) as *mut qdf_evt));
        qdf_mutex_acquire((((&raw mut (*(hdd_ctx)).regulatory_status_lock)) as *mut qdf_lock_s));
        (*(hdd_ctx)).is_regulatory_update_in_progress = ((0 as i32)) != 0;
        qdf_mutex_release((((&raw mut (*(hdd_ctx)).regulatory_status_lock)) as *mut qdf_lock_s));
    }
}

// source line 2029
unsafe extern "C" fn hdd_country_change_work_handle(mut arg: *mut core::ffi::c_void) {
    let mut hdd_ctx: *mut hdd_context = ((arg) as *mut hdd_context);
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut errno: i32 = __wlan_hdd_validate_context(hdd_ctx, ((b"hdd_country_change_work_handle\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        hdd_handle_country_change_work_error(hdd_ctx, errno);
        return;
    }
    errno = __osif_psoc_sync_op_start(wiphy_dev((*(hdd_ctx)).wiphy), (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"hdd_country_change_work_handle\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        hdd_handle_country_change_work_error(hdd_ctx, errno);
        return;
    }
    if (((*(hdd_ctx)).driver_status) != ((((1 as i32)) as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Driver disabled, ignore country code change\0".as_ptr()) as *const u8), ((b"hdd_country_change_work_handle\0".as_ptr()) as *const u8));
    } else {
        __hdd_country_change_work_handle(hdd_ctx);
    }
    __osif_psoc_sync_op_stop(psoc_sync, ((b"hdd_country_change_work_handle\0".as_ptr()) as *const u8));
}

// source line 2051
unsafe extern "C" fn hdd_regulatory_dyn_cbk(mut psoc: *mut wlan_objmgr_psoc, mut pdev: *mut wlan_objmgr_pdev, mut chan_list: *mut regulatory_channel, mut avoid_freq_ind: *mut avoid_freq_ind_data, mut arg: *mut core::ffi::c_void) {
    let mut wiphy: *mut wiphy = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wiphy);
    let mut pdev_priv: *mut pdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_osif_priv);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut cc_src: u32 = 0 as u32;
    let mut alpha2: [u8; 3] = core::mem::zeroed::<[u8; 3]>();
    let mut nb_flag: bool = false;
    let mut reg_flag: bool = false;
    '__lbl_sync_chanlist: {
        pdev_priv = wlan_pdev_get_ospriv(pdev);
        if (!(!(pdev_priv).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev_priv null\0".as_ptr()) as *const u8), ((b"hdd_regulatory_dyn_cbk\0".as_ptr()) as *const u8));
            return;
        }
        wiphy = (*(pdev_priv)).wiphy;
        hdd_ctx = ((wiphy_priv(wiphy)) as *mut hdd_context);
        nb_flag = ucfg_mlme_get_coex_unsafe_chan_nb_user_prefer_for_sap((*(hdd_ctx)).psoc);
        reg_flag = ucfg_mlme_get_coex_unsafe_chan_reg_disable((*(hdd_ctx)).psoc);
        if ((((!(avoid_freq_ind).is_null()) && ((((nb_flag) as i32)) != 0))) && ((((reg_flag) as i32)) != 0)) {
            break '__lbl_sync_chanlist;
        }
        if !(avoid_freq_ind).is_null() {
            hdd_ch_avoid_ind(hdd_ctx, (((&raw mut (*(avoid_freq_ind)).chan_list)) as *mut unsafe_ch_list), (((&raw mut (*(avoid_freq_ind)).freq_list)) as *mut ch_avoid_ind_type));
            return;
        }
    } // label: sync_chanlist
    __qdf_trace_noop((((51 as i32)) as u32), ((b"process channel list update from regulatory\0".as_ptr()) as *const u8));
    hdd_regulatory_chanlist_dump(chan_list);
    fill_wiphy_band_channels(wiphy, chan_list, (0 as u8));
    fill_wiphy_band_channels(wiphy, chan_list, (((1 as i32)) as u8));
    fill_wiphy_6ghz_band_channels(wiphy, chan_list);
    cc_src = ucfg_reg_get_cc_and_src((*(hdd_ctx)).psoc, (((&raw mut (alpha2))) as *mut u8));
    qdf_mem_copy((((((&raw mut ((*(hdd_ctx)).reg).alpha2)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (alpha2))) as *mut u8)) as *const core::ffi::c_void), (((3 as i32)) as u32));
    if (*(wiphy)).registered {
        hdd_send_wiphy_regd_sync_event(hdd_ctx, ((0 as i32)) != 0);
    }
    hdd_config_tdls_with_band_switch(hdd_ctx);
    qdf_sched_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut (*(hdd_ctx)).country_change_work)) as *mut __qdf_work_t));
}

// source line 2111
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_update_regulatory_config(mut hdd_ctx: *mut hdd_context) -> i32 {
    let mut config_vars: reg_config_vars = core::mem::zeroed::<reg_config_vars>();
    reg_program_config_vars(hdd_ctx, (((&raw mut (config_vars))) as *mut reg_config_vars));
    ucfg_reg_set_config_vars((*(hdd_ctx)).psoc, config_vars);
    return (0 as i32);
}

// source line 2120
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_init_regulatory_update_event(mut hdd_ctx: *mut hdd_context) -> i32 {
    let mut status: u32 = 0 as u32;
    '__lbl_failure: {
        status = qdf_event_create((((&raw mut (*(hdd_ctx)).regulatory_update_event)) as *mut qdf_evt));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to create regulatory update event\0".as_ptr()) as *const u8), ((b"hdd_init_regulatory_update_event\0".as_ptr()) as *const u8));
            break '__lbl_failure;
        }
        status = qdf_mutex_create((((&raw mut (*(hdd_ctx)).regulatory_status_lock)) as *mut qdf_lock_s), ((b"hdd_init_regulatory_update_event\0".as_ptr()) as *const u8), (2129 as i32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to create regulatory status mutex\0".as_ptr()) as *const u8), ((b"hdd_init_regulatory_update_event\0".as_ptr()) as *const u8));
            break '__lbl_failure;
        }
        (*(hdd_ctx)).is_regulatory_update_in_progress = ((0 as i32)) != 0;
    } // label: failure
    return qdf_status_to_os_return(status);
    0 as i32
}

// source line 2140
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_regulatory_init(mut hdd_ctx: *mut hdd_context, mut wiphy: *mut wiphy) -> i32 {
    let mut offload_enabled: bool = false;
    let mut cur_chan_list: *mut regulatory_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut regulatory_channel);
    let mut ret: i32 = 0 as i32;
    cur_chan_list = ((__qdf_mem_malloc((3672 as u64), ((b"hdd_regulatory_init\0".as_ptr()) as *const u8), (((2146 as i32)) as u32))) as *mut regulatory_channel);
    if (!(!(cur_chan_list).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    qdf_create_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut (*(hdd_ctx)).country_change_work)) as *mut __qdf_work_t), Some(hdd_country_change_work_handle), ((hdd_ctx) as *mut core::ffi::c_void));
    ucfg_reg_register_chan_change_callback((*(hdd_ctx)).psoc, ((hdd_regulatory_dyn_cbk as *const ()) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    ret = hdd_update_country_code(hdd_ctx);
    if (ret) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to update country code; errno:%d\0".as_ptr()) as *const u8), ((b"hdd_regulatory_init\0".as_ptr()) as *const u8), ret);
        return ((22 as i32)).wrapping_neg();
    }
    { let __lp = ((&raw mut (*(wiphy)).regulatory_flags)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((128 as i32)) as u32))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(wiphy)).features)) as *mut u32; let __old = *__lp; let __nv = (__old | ((8 as u32))); *__lp = __nv; __nv };
    (*(wiphy)).reg_notifier = Some(hdd_reg_notifier);
    offload_enabled = ucfg_reg_is_regdb_offloaded((*(hdd_ctx)).psoc);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"regulatory offload_enabled %d\0".as_ptr()) as *const u8), ((offload_enabled) as i32));
    if offload_enabled {
        (*(hdd_ctx)).reg_offload = ((1 as i32)) != 0;
    } else {
        (*(hdd_ctx)).reg_offload = ((0 as i32)) != 0;
    }
    ucfg_reg_get_current_chan_list((*(hdd_ctx)).pdev, cur_chan_list);
    hdd_regulatory_chanlist_dump(cur_chan_list);
    fill_wiphy_band_channels(wiphy, cur_chan_list, (0 as u8));
    fill_wiphy_band_channels(wiphy, cur_chan_list, (((1 as i32)) as u8));
    fill_wiphy_6ghz_band_channels(wiphy, cur_chan_list);
    ucfg_reg_get_current_country((*(hdd_ctx)).psoc, (((&raw mut ((*(hdd_ctx)).reg).alpha2)) as *mut u8));
    __qdf_mem_free(((cur_chan_list) as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 2216
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_deinit_regulatory_update_event(mut hdd_ctx: *mut hdd_context) {
    let mut status: u32 = qdf_event_destroy((((&raw mut (*(hdd_ctx)).regulatory_update_event)) as *mut qdf_evt));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to destroy regulatory update event\0".as_ptr()) as *const u8), ((b"hdd_deinit_regulatory_update_event\0".as_ptr()) as *const u8));
    }
    status = qdf_mutex_destroy((((&raw mut (*(hdd_ctx)).regulatory_status_lock)) as *mut qdf_lock_s));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to destroy regulatory status mutex\0".as_ptr()) as *const u8), ((b"hdd_deinit_regulatory_update_event\0".as_ptr()) as *const u8));
    }
}

// source line 2228
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_regulatory_deinit(mut hdd_ctx: *mut hdd_context) {
    qdf_flush_work((((&raw mut (*(hdd_ctx)).country_change_work)) as *mut __qdf_work_t));
    qdf_destroy_work((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut (*(hdd_ctx)).country_change_work)) as *mut __qdf_work_t));
}

// source line 2234
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_update_regdb_offload_config(mut hdd_ctx: *mut hdd_context) {
    let mut ignore_fw_reg_offload_ind: bool = ((0 as i32)) != 0;
    ucfg_mlme_get_ignore_fw_reg_offload_ind((*(hdd_ctx)).psoc, (((&raw mut (ignore_fw_reg_offload_ind))) as *mut bool));
    if (!(ignore_fw_reg_offload_ind)) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"regdb offload is based on firmware capability\0".as_ptr()) as *const u8));
        return;
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Ignore regdb offload Indication from FW\0".as_ptr()) as *const u8));
    ucfg_set_ignore_fw_reg_offload_ind((*(hdd_ctx)).psoc);
}

// source line 2249
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_remove_vlp_depriority_channels(mut pdev: *mut wlan_objmgr_pdev, mut ch_freq_list: *mut u16, mut num_channels: *mut u32) {
    let mut num_chan_temp: u32 = (0 as u32);
    let mut i: u16 = 0 as u16;
    let mut country: [u8; 3] = core::mem::zeroed::<[u8; 3]>();
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        return;
    }
    if (!((((*(num_channels))) > ((((1 as i32)) as u32))))) {
        return;
    }
    ucfg_reg_get_current_country(psoc, (((&raw mut (country))) as *mut u8));
    if (!((ucfg_reg_get_num_rules_of_ap_pwr_type(pdev, (((2 as i32)) as u32))) != 0)) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Current country %.2s don't support VLP\0".as_ptr()) as *const u8), (((&raw mut (country))) as *mut u8));
        return;
    }
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(num_channels))))) { break '__kf_loop_1; }
            if ucfg_reg_is_vlp_depriority_freq(pdev, (((*(ch_freq_list).wrapping_offset((i) as isize))) as u32)) {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"skip freq %u\0".as_ptr()) as *const u8), (((*(ch_freq_list).wrapping_offset((i) as isize))) as i32));
                continue '__kf_loop_1;
            }
            (*(ch_freq_list).wrapping_offset(({ let __old = num_chan_temp; let __nv = (__old).wrapping_add(1); num_chan_temp = __nv; __old }) as isize)) = (*(ch_freq_list).wrapping_offset((i) as isize));
        }
    }
    (*(num_channels)) = num_chan_temp;
}

