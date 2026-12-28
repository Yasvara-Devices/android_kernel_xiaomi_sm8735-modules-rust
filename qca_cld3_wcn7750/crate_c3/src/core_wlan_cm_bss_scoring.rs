// ===========================================================================
// LAYER 1: Module Core Logic — wlan_cm_bss_scoring
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/connection_mgr/core/src/wlan_cm_bss_scoring.c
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
    pub static mut SNR_DB_TO_BIT_PER_TONE_LUT: [i32; 20] = unsafe { { let mut __init: [i32; 20] = core::mem::zeroed();
__init[0] = (0 as i32);
__init[1] = (171 as i32);
__init[2] = (212 as i32);
__init[3] = (262 as i32);
__init[4] = (323 as i32);
__init[5] = (396 as i32);
__init[6] = (484 as i32);
__init[7] = (586 as i32);
__init[8] = (706 as i32);
__init[9] = (844 as i32);
__init[10] = (1000 as i32);
__init[11] = (1176 as i32);
__init[12] = (1370 as i32);
__init[13] = (1583 as i32);
__init[14] = (1812 as i32);
__init[15] = (2058 as i32);
__init[16] = (2317 as i32);
__init[17] = (2588 as i32);
__init[18] = (2870 as i32);
__init[19] = (3161 as i32);
__init } };
    #[unsafe(no_mangle)]
    pub static mut link_bw_score: [u16; 16] = unsafe { { let mut __init: [u16; 16] = core::mem::zeroed();
__init[0] = (((9 as i32)) as u16);
__init[1] = (((18 as i32)) as u16);
__init[2] = (((27 as i32)) as u16);
__init[3] = (((35 as i32)) as u16);
__init[4] = (((44 as i32)) as u16);
__init[5] = (((53 as i32)) as u16);
__init[6] = (((56 as i32)) as u16);
__init[7] = (((67 as i32)) as u16);
__init[8] = (((74 as i32)) as u16);
__init[9] = (((80 as i32)) as u16);
__init[10] = (((86 as i32)) as u16);
__init[11] = (((90 as i32)) as u16);
__init[12] = (((93 as i32)) as u16);
__init[13] = (((96 as i32)) as u16);
__init[14] = (((98 as i32)) as u16);
__init[15] = (((100 as i32)) as u16);
__init } };
}
use __globals::SNR_DB_TO_BIT_PER_TONE_LUT;
pub use __globals::link_bw_score;

// source line 161
unsafe extern "C" fn cm_is_mlo_entry(mut bss1: *mut scan_cache_entry, mut bss2: *mut scan_cache_entry) -> bool {
    if ((!(((*(bss1)).ie_list).multi_link_bv).is_null()) && ((!(!(((*(bss2)).ie_list).multi_link_bv).is_null())))) {
        return ((1 as i32)) != 0;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

// source line 177
unsafe extern "C" fn cm_is_better_bss(mut bss1: *mut scan_cache_entry, mut bss2: *mut scan_cache_entry) -> bool {
    if (((*(bss1)).bss_score) > ((*(bss2)).bss_score)) {
        return ((1 as i32)) != 0;
    } else {
        if (((*(bss1)).bss_score) == ((*(bss2)).bss_score)) {
            if (((((*(bss1)).rssi_raw) as i32)) > ((((*(bss2)).rssi_raw) as i32))) {
                return ((1 as i32)) != 0;
            }
            if qdf_is_macaddr_equal((((((&raw mut (*(bss1)).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr), (((((&raw mut (*(bss2)).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
                return cm_is_mlo_entry(bss1, bss2);
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 205
#[inline(always)]
unsafe extern "C" fn cm_get_rssi_pcnt_for_slot(mut high_rssi_threshold: i32, mut low_rssi_threshold: i32, mut high_rssi_pcnt: u32, mut low_rssi_pcnt: u32, mut bucket_size: u32, mut bss_rssi: i8) -> i8 {
    let mut slot_index: i8 = 0 as i8;
    let mut slot_size: i8 = 0 as i8;
    let mut rssi_diff: i8 = 0 as i8;
    let mut num_slot: i8 = 0 as i8;
    let mut rssi_pcnt: i8 = 0 as i8;
    num_slot = (((({ let __a: u32 = ((((high_rssi_threshold).wrapping_sub(low_rssi_threshold))) as u32); let __b: u32 = bucket_size; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((1 as i32)) as u32)))) as i8);
    slot_size = (({ let __a: u32 = ((((high_rssi_pcnt).wrapping_sub(low_rssi_pcnt))).wrapping_add((({ let __a: i32 = ((num_slot) as i32); let __b: i32 = (2 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32))); let __b: u32 = ((num_slot) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i8);
    rssi_diff = ((((high_rssi_threshold).wrapping_sub(((bss_rssi) as i32)))) as i8);
    slot_index = (((({ let __a: u32 = ((rssi_diff) as u32); let __b: u32 = bucket_size; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((1 as i32)) as u32)))) as i8);
    rssi_pcnt = ((((high_rssi_pcnt).wrapping_sub(((((((slot_size) as i32)).wrapping_mul(((slot_index) as i32)))) as u32)))) as i8);
    if ((((rssi_pcnt) as u32)) < (low_rssi_pcnt)) {
        rssi_pcnt = ((low_rssi_pcnt) as i8);
    }
    return rssi_pcnt;
}

// source line 234
unsafe extern "C" fn cm_calculate_rssi_score(mut score_param: *mut rssi_config_score, mut rssi: i32, mut rssi_weightage: u8) -> i32 {
    let mut rssi_pcnt: i8 = 0 as i8;
    let mut total_rssi_score: i32 = 0 as i32;
    let mut best_rssi_threshold: i32 = 0 as i32;
    let mut good_rssi_threshold: i32 = 0 as i32;
    let mut bad_rssi_threshold: i32 = 0 as i32;
    let mut good_rssi_pcnt: u32 = 0 as u32;
    let mut bad_rssi_pcnt: u32 = 0 as u32;
    let mut good_bucket_size: u32 = 0 as u32;
    let mut bad_bucket_size: u32 = 0 as u32;
    best_rssi_threshold = (((((*(score_param)).best_rssi_threshold) as i32)).wrapping_mul(((1 as i32)).wrapping_neg()));
    good_rssi_threshold = (((((*(score_param)).good_rssi_threshold) as i32)).wrapping_mul(((1 as i32)).wrapping_neg()));
    bad_rssi_threshold = (((((*(score_param)).bad_rssi_threshold) as i32)).wrapping_mul(((1 as i32)).wrapping_neg()));
    good_rssi_pcnt = (((*(score_param)).good_rssi_pcnt) as u32);
    bad_rssi_pcnt = (((*(score_param)).bad_rssi_pcnt) as u32);
    good_bucket_size = (((*(score_param)).good_rssi_bucket_size) as u32);
    bad_bucket_size = (((*(score_param)).bad_rssi_bucket_size) as u32);
    total_rssi_score = (((100 as i32)).wrapping_mul(((rssi_weightage) as i32)));
    if ((rssi) > (best_rssi_threshold)) {
        return total_rssi_score;
    }
    if ((rssi) <= (bad_rssi_threshold)) {
        return (({ let __a: u32 = ((((total_rssi_score) as u32)).wrapping_mul(bad_rssi_pcnt)); let __b: u32 = (((100 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
    }
    if ((rssi) > (good_rssi_threshold)) {
        rssi_pcnt = cm_get_rssi_pcnt_for_slot(best_rssi_threshold, good_rssi_threshold, (((100 as i32)) as u32), good_rssi_pcnt, good_bucket_size, ((rssi) as i8));
    } else {
        rssi_pcnt = cm_get_rssi_pcnt_for_slot(good_rssi_threshold, bad_rssi_threshold, good_rssi_pcnt, bad_rssi_pcnt, bad_bucket_size, ((rssi) as i8));
    }
    return { let __a: i32 = ((total_rssi_score).wrapping_mul(((rssi_pcnt) as i32))); let __b: i32 = (100 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
}

// source line 293
#[inline(always)]
unsafe extern "C" fn cm_rssi_is_same_bucket(mut rssi_top_thresh: i8, mut rssi_ref1: i8, mut rssi_ref2: i8, mut bucket_size: i8) -> bool {
    let mut rssi_diff1: i8 = (0 as i8);
    let mut rssi_diff2: i8 = (0 as i8);
    rssi_diff1 = ((((((rssi_top_thresh) as i32)).wrapping_sub(((rssi_ref1) as i32)))) as i8);
    rssi_diff2 = ((((((rssi_top_thresh) as i32)).wrapping_sub(((rssi_ref2) as i32)))) as i8);
    return (({ let __a: i32 = ((rssi_diff1) as i32); let __b: i32 = ((bucket_size) as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) == ({ let __a: i32 = ((rssi_diff2) as i32); let __b: i32 = ((bucket_size) as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }));
}

// source line 319
unsafe extern "C" fn cm_get_rssi_prorate_pct(mut score_param: *mut rssi_config_score, mut rssi: i32, mut rssi_weightage: u8) -> i8 {
    let mut good_rssi_threshold: i32 = 0 as i32;
    let mut bad_rssi_threshold: i32 = 0 as i32;
    let mut rssi_pref_5g_rssi_thresh: i8 = 0 as i8;
    let mut same_bucket: bool = false;
    good_rssi_threshold = (((((*(score_param)).good_rssi_threshold) as i32)).wrapping_mul(((1 as i32)).wrapping_neg()));
    bad_rssi_threshold = (((((*(score_param)).bad_rssi_threshold) as i32)).wrapping_mul(((1 as i32)).wrapping_neg()));
    rssi_pref_5g_rssi_thresh = (((((((*(score_param)).rssi_pref_5g_rssi_thresh) as i32)).wrapping_mul(((1 as i32)).wrapping_neg()))) as i8);
    if ((rssi) > (good_rssi_threshold)) {
        return (((100 as i32)) as i8);
    }
    same_bucket = cm_rssi_is_same_bucket(((good_rssi_threshold) as i8), ((rssi) as i8), rssi_pref_5g_rssi_thresh, (((*(score_param)).bad_rssi_bucket_size) as i8));
    if (((((same_bucket) as i32)) != 0) || (((rssi) < (((rssi_pref_5g_rssi_thresh) as i32))))) {
        return (0 as i8);
    }
    if ((rssi) <= (bad_rssi_threshold)) {
        return (0 as i8);
    }
    return cm_get_rssi_pcnt_for_slot(good_rssi_threshold, bad_rssi_threshold, (((*(score_param)).good_rssi_pcnt) as u32), (((*(score_param)).bad_rssi_pcnt) as u32), (((*(score_param)).bad_rssi_bucket_size) as u32), ((rssi) as i8));
}

// source line 361
unsafe extern "C" fn cm_get_score_for_index(mut index: u8, mut weightage: u8, mut score: *mut per_slot_score) -> i32 {
    if ((((index) as i32)) <= ((3 as i32))) {
        return ((((((weightage) as u32)).wrapping_mul((((((*(score)).score_pcnt3_to_0) >> (((((8 as i32)).wrapping_mul(((index) as i32)))) as u32))) & ((((255 as i32)) as u32)))))) as i32);
    } else {
        if ((((index) as i32)) <= ((7 as i32))) {
            return ((((((weightage) as u32)).wrapping_mul((((((*(score)).score_pcnt7_to_4) >> (((((8 as i32)).wrapping_mul(((((index) as i32)).wrapping_sub((4 as i32)))))) as u32))) & ((((255 as i32)) as u32)))))) as i32);
        } else {
            if ((((index) as i32)) <= ((11 as i32))) {
                return ((((((weightage) as u32)).wrapping_mul((((((*(score)).score_pcnt11_to_8) >> (((((8 as i32)).wrapping_mul(((((index) as i32)).wrapping_sub((8 as i32)))))) as u32))) & ((((255 as i32)) as u32)))))) as i32);
            } else {
                return ((((((weightage) as u32)).wrapping_mul((((((*(score)).score_pcnt15_to_12) >> (((((8 as i32)).wrapping_mul(((((index) as i32)).wrapping_sub((12 as i32)))))) as u32))) & ((((255 as i32)) as u32)))))) as i32);
            }
        }
    }
    0 as i32
}

// source line 389
unsafe extern "C" fn cm_get_congestion_pct(mut entry: *mut scan_cache_entry) -> i32 {
    let mut ap_load: u32 = (0 as u32);
    let mut est_air_time_percentage: u32 = (0 as u32);
    let mut congestion: u32 = (0 as u32);
    if ((*(entry)).air_time_fraction) != 0 {
        est_air_time_percentage = (((((((*(entry)).air_time_fraction) as i32)).wrapping_mul((100 as i32)))) as u32);
        est_air_time_percentage = ((qdf_do_div(((est_air_time_percentage) as u64), (((255 as i32)) as u32))) as u32);
        congestion = (((((100 as i32)) as u32)).wrapping_sub(est_air_time_percentage));
        if (!((congestion) != 0)) {
            congestion = (((1 as i32)) as u32);
        }
    } else {
        if !(util_scan_entry_qbssload(entry)).is_null() {
            ap_load = (((((((*(entry)).qbss_chan_load) as i32)).wrapping_mul((100 as i32)))) as u32);
            congestion = ((qdf_do_div(((ap_load) as u64), (((255 as i32)) as u32))) as u32);
            if (!((congestion) != 0)) {
                congestion = (((1 as i32)) as u32);
            }
        }
    }
    return ((congestion) as i32);
}

// source line 432
unsafe extern "C" fn cm_calculate_congestion_score(mut entry: *mut scan_cache_entry, mut score_params: *mut scoring_cfg, mut congestion_pct: *mut u32, mut rssi_bad_zone: bool) -> i32 {
    let mut window_size: u32 = 0 as u32;
    let mut index: u8 = 0 as u8;
    let mut good_rssi_threshold: i32 = 0 as i32;
    let mut chan_congestion_weight: u8 = ((*(score_params)).weight_config).channel_congestion_weightage;
    if (!(!(entry).is_null())) {
        return ((((((chan_congestion_weight) as u32)).wrapping_mul(((((*(score_params)).esp_qbss_scoring).score_pcnt3_to_0) & ((((255 as i32)) as u32)))))) as i32);
    }
    (*(congestion_pct)) = ((cm_get_congestion_pct(entry)) as u32);
    if (!((((*(score_params)).esp_qbss_scoring).num_slot) != 0)) {
        return (0 as i32);
    }
    if ((((((*(score_params)).esp_qbss_scoring).num_slot) as i32)) > ((15 as i32))) {
        ((*(score_params)).esp_qbss_scoring).num_slot = (((15 as i32)) as u8);
    }
    good_rssi_threshold = ((((((*(score_params)).rssi_score).good_rssi_threshold) as i32)).wrapping_mul(((1 as i32)).wrapping_neg()));
    if (((((rssi_bad_zone) as i32)) != 0) || ((((((*(entry)).rssi_raw) as i32)) <= (good_rssi_threshold)))) {
        return cm_get_score_for_index(((*(score_params)).esp_qbss_scoring).num_slot, chan_congestion_weight, (((&raw mut (*(score_params)).esp_qbss_scoring)) as *mut per_slot_score));
    }
    if (!(((*(congestion_pct))) != 0)) {
        return ((((((chan_congestion_weight) as u32)).wrapping_mul(((((*(score_params)).esp_qbss_scoring).score_pcnt3_to_0) & ((((255 as i32)) as u32)))))) as i32);
    }
    window_size = (({ let __a: i32 = (100 as i32); let __b: i32 = ((((*(score_params)).esp_qbss_scoring).num_slot) as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    index = ((((qdf_do_div((((*(congestion_pct))) as u64), window_size)).wrapping_add((((1 as i32)) as u64)))) as u8);
    if ((((index) as i32)) > (((((*(score_params)).esp_qbss_scoring).num_slot) as i32))) {
        index = ((*(score_params)).esp_qbss_scoring).num_slot;
    }
    return cm_get_score_for_index(index, chan_congestion_weight, (((&raw mut (*(score_params)).esp_qbss_scoring)) as *mut per_slot_score));
}

// source line 501
unsafe extern "C" fn cm_calculate_nss_score(mut psoc: *mut wlan_objmgr_psoc, mut score_config: *mut scoring_cfg, mut ap_nss: u8, mut prorated_pct: u8, mut sta_nss: u32) -> i32 {
    let mut nss: u8 = 0 as u8;
    let mut score_pct: u8 = 0 as u8;
    nss = ap_nss;
    if ((sta_nss) < (((nss) as u32))) {
        nss = ((sta_nss) as u8);
    }
    if ((((nss) as i32)) == ((8 as i32))) {
        score_pct = (((100 as i32)) as u8);
    }
    if ((((nss) as i32)) == ((4 as i32))) {
        score_pct = (((((((*((((&raw mut (*(score_config)).nss_weight_per_index)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) >> (((24 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
    } else {
        if ((((nss) as i32)) == ((3 as i32))) {
            score_pct = (((((((*((((&raw mut (*(score_config)).nss_weight_per_index)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        } else {
            if ((((nss) as i32)) == ((2 as i32))) {
                score_pct = (((((((*((((&raw mut (*(score_config)).nss_weight_per_index)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
            } else {
                score_pct = (((((*((((&raw mut (*(score_config)).nss_weight_per_index)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) & ((((255 as i32)) as u32)))) as u8);
            }
        }
    }
    return { let __a: i32 = ((((((((*(score_config)).weight_config).nss_weightage) as i32)).wrapping_mul(((score_pct) as i32)))).wrapping_mul(((prorated_pct) as i32))); let __b: i32 = (100 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
}

// source line 536
unsafe extern "C" fn cm_calculate_security_score(mut score_config: *mut scoring_cfg, mut neg_sec_info: security_info) -> i32 {
    let mut authmode: u32 = 0 as u32;
    let mut key_mgmt: u32 = 0 as u32;
    let mut ucastcipherset: u32 = 0 as u32;
    let mut score_pct: u8 = (0 as u8);
    authmode = (neg_sec_info).authmodeset;
    key_mgmt = (neg_sec_info).key_mgmt;
    ucastcipherset = (neg_sec_info).ucastcipherset;
    if (((((((((((authmode) & ((((1024 as i32)) as u32)))) != 0) || ((((authmode) & ((((512 as i32)) as u32)))) != 0))) || ((((authmode) & ((((128 as i32)) as u32)))) != 0))) || ((((authmode) & ((((64 as i32)) as u32)))) != 0))) || ((((authmode) & ((((8 as i32)) as u32)))) != 0)) {
        if (((((((((((((((((((((((((((key_mgmt) & ((((1024 as i32)) as u32)))) != 0) || ((((key_mgmt) & ((((2048 as i32)) as u32)))) != 0))) || ((((key_mgmt) & ((((65536 as i32)) as u32)))) != 0))) || ((((key_mgmt) & ((((131072 as i32)) as u32)))) != 0))) || ((((key_mgmt) & ((((262144 as i32)) as u32)))) != 0))) || ((((key_mgmt) & ((((524288 as i32)) as u32)))) != 0))) || ((((key_mgmt) & ((((1048576 as i32)) as u32)))) != 0))) || ((((key_mgmt) & ((((2097152 as i32)) as u32)))) != 0))) || ((((key_mgmt) & ((((4194304 as i32)) as u32)))) != 0))) || ((((key_mgmt) & ((((8388608 as i32)) as u32)))) != 0))) || ((((key_mgmt) & ((((16777216 as i32)) as u32)))) != 0))) || ((((key_mgmt) & ((((134217728 as i32)) as u32)))) != 0))) || ((((key_mgmt) & ((((268435456 as i32)) as u32)))) != 0)) {
            score_pct = (((((((*(score_config)).security_weight_per_index) >> (((16 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
        } else {
            if (((((((((((key_mgmt) & ((((2 as i32)) as u32)))) != 0) || ((((key_mgmt) & ((((32 as i32)) as u32)))) != 0))) || ((((key_mgmt) & ((((64 as i32)) as u32)))) != 0))) || ((((key_mgmt) & ((((128 as i32)) as u32)))) != 0))) || ((((key_mgmt) & ((((256 as i32)) as u32)))) != 0)) {
                score_pct = (((((((*(score_config)).security_weight_per_index) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) as u8);
            }
        }
    } else {
        if (((((((authmode) & ((((4 as i32)) as u32)))) != 0) || ((((authmode) & ((((32 as i32)) as u32)))) != 0))) || ((((authmode) & ((((256 as i32)) as u32)))) != 0)) {
            score_pct = (((((*(score_config)).security_weight_per_index) & ((((255 as i32)) as u32)))) as u8);
        }
    }
    return { let __a: i32 = ((((((*(score_config)).weight_config).security_weightage) as i32)).wrapping_mul(((score_pct) as i32))); let __b: i32 = (100 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
}

// source line 602
unsafe extern "C" fn cm_get_sta_nss(mut psoc: *mut wlan_objmgr_psoc, mut bss_channel_freq: u32, mut vdev_nss_2g: u8, mut vdev_nss_5g: u8) -> u32 {
    if (((((((policy_mgr_is_chnl_in_diff_band(psoc, bss_channel_freq)) as i32)) != 0) && ((((policy_mgr_is_hw_dbs_capable(psoc)) as i32)) != 0))) && ((!(policy_mgr_is_hw_dbs_2x2_capable(psoc))))) {
        return (((1 as i32)) as u32);
    }
    return (((if (((wlan_reg_is_24ghz_ch_freq(bss_channel_freq)) as i32)) != 0 { ((vdev_nss_2g) as i32) } else { ((vdev_nss_5g) as i32) })) as u32);
}

// source line 634
unsafe extern "C" fn wlan_cm_get_min_score(mut entry: *mut scan_cache_entry) -> u32 {
    if (!(!(((*(entry)).ie_list).multi_link_bv).is_null())) {
        return (((1 as i32)) as u32);
    }
    return (((((2 as i32)).wrapping_add((((2 as i32)).wrapping_mul(((((*(entry)).ml_info).num_links) as i32)))))) as u32);
}

// source line 651
unsafe extern "C" fn cm_get_pcl_weight_of_channel(mut chan_freq: u32, mut pcl_lst: *mut pcl_freq_weight_list, mut pcl_chan_weight: *mut i32) -> bool {
    let mut i: i32 = 0 as i32;
    let mut found: bool = ((0 as i32)) != 0;
    if (!(!(pcl_lst).is_null())) {
        return found;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(pcl_lst)).num_of_pcl_channels))) { break '__kf_loop_1; }
            if (((*((((&raw mut (*(pcl_lst)).pcl_freq_list)) as *mut u32)).wrapping_offset((i) as isize))) == (chan_freq)) {
                (*(pcl_chan_weight)) = (((*((((&raw mut (*(pcl_lst)).pcl_weight_list)) as *mut u8)).wrapping_offset((i) as isize))) as i32);
                found = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    return found;
}

// source line 680
unsafe extern "C" fn cm_calculate_pcl_score(mut psoc: *mut wlan_objmgr_psoc, mut pcl_chan_weight: i32, mut pcl_weightage: u8) -> i32 {
    let mut pcl_score: i32 = (0 as i32);
    let mut temp_pcl_chan_weight: i32 = (0 as i32);
    if (!(policy_mgr_is_pcl_weightage_required(psoc))) {
        return (0 as i32);
    }
    if (!(policy_mgr_is_hw_dbs_capable(psoc))) {
        return (0 as i32);
    }
    if (pcl_chan_weight) != 0 {
        temp_pcl_chan_weight = (((255 as i32)).wrapping_sub(pcl_chan_weight));
        temp_pcl_chan_weight = ((qdf_do_div(((temp_pcl_chan_weight) as u64), (((20 as i32)) as u32))) as i32);
        pcl_score = ((((pcl_weightage) as i32)).wrapping_sub(temp_pcl_chan_weight));
        if ((pcl_score) < ((0 as i32))) {
            pcl_score = (0 as i32);
        }
    }
    return ((pcl_score).wrapping_mul((100 as i32)));
}

// source line 722
unsafe extern "C" fn cm_calculate_oce_wan_score(mut entry: *mut scan_cache_entry, mut score_params: *mut scoring_cfg) -> i32 {
    let mut window_size: u32 = 0 as u32;
    let mut index: u8 = 0 as u8;
    let mut wan_metrics: oce_reduced_wan_metrics = core::mem::zeroed::<oce_reduced_wan_metrics>();
    let mut mbo_oce_ie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if (!((((*(score_params)).oce_wan_scoring).num_slot) != 0)) {
        return (0 as i32);
    }
    if ((((((*(score_params)).oce_wan_scoring).num_slot) as i32)) > ((15 as i32))) {
        ((*(score_params)).oce_wan_scoring).num_slot = (((15 as i32)) as u8);
    }
    window_size = (({ let __a: i32 = (15 as i32); let __b: i32 = ((((*(score_params)).oce_wan_scoring).num_slot) as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    mbo_oce_ie = util_scan_entry_mbo_oce(entry);
    if wlan_parse_oce_reduced_wan_metrics_ie(mbo_oce_ie, (((&raw mut (wan_metrics))) as *mut oce_reduced_wan_metrics)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: downlink_av_cap %d\0".as_ptr()) as *const u8), ((b"cm_calculate_oce_wan_score\0".as_ptr()) as *const u8), ((oce_reduced_wan_metrics::__bf_get_downlink_av_cap((((&raw mut (wan_metrics))) as *const oce_reduced_wan_metrics))) as i32));
        if (!((oce_reduced_wan_metrics::__bf_get_downlink_av_cap((((&raw mut (wan_metrics))) as *const oce_reduced_wan_metrics))) != 0)) {
            return (0 as i32);
        }
        index = ((qdf_do_div(((oce_reduced_wan_metrics::__bf_get_downlink_av_cap((((&raw mut (wan_metrics))) as *const oce_reduced_wan_metrics))) as u64), window_size)) as u8);
    } else {
        index = (0 as u8);
    }
    if ((((index) as i32)) > (((((*(score_params)).oce_wan_scoring).num_slot) as i32))) {
        index = ((*(score_params)).oce_wan_scoring).num_slot;
    }
    return cm_get_score_for_index(index, ((*(score_params)).weight_config).oce_wan_weightage, (((&raw mut (*(score_params)).oce_wan_scoring)) as *mut per_slot_score));
}

// source line 771
unsafe extern "C" fn cm_calculate_oce_subnet_id_weightage(mut entry: *mut scan_cache_entry, mut score_params: *mut scoring_cfg, mut oce_subnet_id_present: *mut bool) -> u32 {
    let mut score: u32 = (0 as u32);
    let mut mbo_oce_ie: *mut u8 = util_scan_entry_mbo_oce(entry);
    (*(oce_subnet_id_present)) = wlan_parse_oce_subnet_id_ie(mbo_oce_ie);
    if (*(oce_subnet_id_present)) {
        score = ((((((((*(score_params)).weight_config).oce_subnet_id_weightage) as i32)).wrapping_mul((50 as i32)))) as u32);
    }
    return score;
}

// source line 798
unsafe extern "C" fn cm_calculate_sae_pk_ap_weightage(mut entry: *mut scan_cache_entry, mut score_params: *mut scoring_cfg, mut sae_pk_cap_present: *mut bool) -> u32 {
    let mut rsnxe_ie: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut rsnxe_cap: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut cap_len: u8 = 0 as u8;
    rsnxe_ie = ((util_scan_entry_rsnxe_by_gen(entry, ((*(entry)).neg_sec_info).rsn_gen_selected)) as *const u8);
    rsnxe_cap = wlan_crypto_parse_rsnxe_ie(rsnxe_ie, (((&raw mut (cap_len))) as *mut u8));
    if (!(!(rsnxe_cap).is_null())) {
        return (0 as u32);
    }
    (*(sae_pk_cap_present)) = ((((((*(rsnxe_cap))) as i32)) & ((64 as i32)))) != 0;
    if (*(sae_pk_cap_present)) {
        return ((((((((*(score_params)).weight_config).sae_pk_ap_weightage) as i32)).wrapping_mul((100 as i32)))) as u32);
    }
    return (0 as u32);
}

// source line 830
unsafe extern "C" fn cm_calculate_oce_ap_tx_pwr_weightage(mut entry: *mut scan_cache_entry, mut score_params: *mut scoring_cfg, mut ap_tx_pwr_dbm: *mut i8) -> u32 {
    let mut mbo_oce_ie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ap_tx_pwr_factor: u8 = 0 as u8;
    let mut rssi_score_param: *mut rssi_config_score = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rssi_config_score);
    let mut best_rssi_threshold: i32 = 0 as i32;
    let mut good_rssi_threshold: i32 = 0 as i32;
    let mut bad_rssi_threshold: i32 = 0 as i32;
    let mut good_rssi_pcnt: u32 = 0 as u32;
    let mut bad_rssi_pcnt: u32 = 0 as u32;
    let mut good_bucket_size: u32 = 0 as u32;
    let mut score: u32 = 0 as u32;
    let mut normalized_ap_tx_pwr: u32 = 0 as u32;
    let mut bad_bucket_size: u32 = 0 as u32;
    let mut ap_tx_pwr_cap_present: bool = ((1 as i32)) != 0;
    mbo_oce_ie = util_scan_entry_mbo_oce(entry);
    if (!(wlan_parse_oce_ap_tx_pwr_ie(mbo_oce_ie, ap_tx_pwr_dbm))) {
        ap_tx_pwr_cap_present = ((0 as i32)) != 0;
        normalized_ap_tx_pwr = (((*(entry)).rssi_raw) as u32);
    } else {
        normalized_ap_tx_pwr = (((((20 as i32)).wrapping_sub((((((*(ap_tx_pwr_dbm))) as i32)).wrapping_sub((((*(entry)).rssi_raw) as i32)))))) as u32);
    }
    rssi_score_param = (((&raw mut (*(score_params)).rssi_score)) as *mut rssi_config_score);
    best_rssi_threshold = (((((*(rssi_score_param)).best_rssi_threshold) as i32)).wrapping_mul(((1 as i32)).wrapping_neg()));
    good_rssi_threshold = (((((*(rssi_score_param)).good_rssi_threshold) as i32)).wrapping_mul(((1 as i32)).wrapping_neg()));
    bad_rssi_threshold = (((((*(rssi_score_param)).bad_rssi_threshold) as i32)).wrapping_mul(((1 as i32)).wrapping_neg()));
    good_rssi_pcnt = (((*(rssi_score_param)).good_rssi_pcnt) as u32);
    bad_rssi_pcnt = (((*(rssi_score_param)).bad_rssi_pcnt) as u32);
    good_bucket_size = (((*(rssi_score_param)).good_rssi_bucket_size) as u32);
    bad_bucket_size = (((*(rssi_score_param)).bad_rssi_bucket_size) as u32);
    if ((normalized_ap_tx_pwr) > (((best_rssi_threshold) as u32))) {
        ap_tx_pwr_factor = (((100 as i32)) as u8);
    } else {
        if ((normalized_ap_tx_pwr) <= (((bad_rssi_threshold) as u32))) {
            ap_tx_pwr_factor = (*(rssi_score_param)).bad_rssi_pcnt;
        } else {
            if ((normalized_ap_tx_pwr) > (((good_rssi_threshold) as u32))) {
                ap_tx_pwr_factor = ((cm_get_rssi_pcnt_for_slot(best_rssi_threshold, good_rssi_threshold, (((100 as i32)) as u32), good_rssi_pcnt, good_bucket_size, ((normalized_ap_tx_pwr) as i8))) as u8);
            } else {
                ap_tx_pwr_factor = ((cm_get_rssi_pcnt_for_slot(good_rssi_threshold, bad_rssi_threshold, good_rssi_pcnt, bad_rssi_pcnt, bad_bucket_size, ((normalized_ap_tx_pwr) as i8))) as u8);
            }
        }
    }
    score = ((((((((*(score_params)).weight_config).oce_ap_tx_pwr_weightage) as i32)).wrapping_mul(((ap_tx_pwr_factor) as i32)))) as u32);
    return score;
}

// source line 897
unsafe extern "C" fn cm_is_assoc_allowed(mut mlme_psoc_obj: *mut psoc_mlme_obj, mut entry: *mut scan_cache_entry) -> bool {
    let mut reason: u8 = 0 as u8;
    let mut mbo_oce: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut check_assoc_disallowed: bool = false;
    mbo_oce = util_scan_entry_mbo_oce(entry);
    check_assoc_disallowed = (scoring_cfg::__bf_get_check_assoc_disallowed((((&raw mut ((*(mlme_psoc_obj)).psoc_cfg).score_config)) as *const scoring_cfg))) != 0;
    if (((((check_assoc_disallowed) as i32)) != 0) && ((((wlan_parse_oce_assoc_disallowed_ie(mbo_oce, (((&raw mut (reason))) as *mut u8))) as i32)) != 0)) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Candidate(%pM freq %d): rssi %d, assoc disallowed set in MBO/OCE IE reason %d\0".as_ptr()) as *const u8), (((&raw mut ((*(entry)).bssid).bytes)) as *mut u8), ((*(entry)).channel).chan_freq, (((*(entry)).rssi_raw) as i32), ((reason) as i32));
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 921
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_set_check_assoc_disallowed(mut psoc: *mut wlan_objmgr_psoc, mut value: bool) {
    let mut mlme_psoc_obj: *mut psoc_mlme_obj = wlan_psoc_mlme_get_cmpt_obj(psoc);
    if (!(!(mlme_psoc_obj).is_null())) {
        return;
    }
    scoring_cfg::__bf_set_check_assoc_disallowed((((&raw mut ((*(mlme_psoc_obj)).psoc_cfg).score_config)) as *mut scoring_cfg), ((value) as u8));
}

// source line 933
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_get_check_assoc_disallowed(mut psoc: *mut wlan_objmgr_psoc, mut value: *mut bool) {
    let mut mlme_psoc_obj: *mut psoc_mlme_obj = wlan_psoc_mlme_get_cmpt_obj(psoc);
    if (!(!(mlme_psoc_obj).is_null())) {
        (*(value)) = ((0 as i32)) != 0;
        return;
    }
    (*(value)) = (scoring_cfg::__bf_get_check_assoc_disallowed((((&raw mut ((*(mlme_psoc_obj)).psoc_cfg).score_config)) as *const scoring_cfg))) != 0;
}

// source line 948
unsafe extern "C" fn cm_calculate_bandwidth(mut entry: *mut scan_cache_entry, mut phy_config: *mut psoc_phy_config) -> u32 {
    let mut bw_above_20: u8 = (0 as u8);
    let mut is_vht: bool = ((0 as i32)) != 0;
    let mut ch_width: u32 = 0 as u32;
    if wlan_reg_is_24ghz_ch_freq(((*(entry)).channel).chan_freq) {
        bw_above_20 = ((psoc_phy_config::__bf_get_bw_above_20_24ghz(((phy_config) as *const psoc_phy_config))) as u8);
        if (psoc_phy_config::__bf_get_vht_24G_cap(((phy_config) as *const psoc_phy_config))) != 0 {
            is_vht = ((1 as i32)) != 0;
        }
    } else {
        if (psoc_phy_config::__bf_get_vht_cap(((phy_config) as *const psoc_phy_config))) != 0 {
            is_vht = ((1 as i32)) != 0;
            bw_above_20 = ((psoc_phy_config::__bf_get_bw_above_20_5ghz(((phy_config) as *const psoc_phy_config))) as u8);
        }
    }
    if ({ let mut mode: u32 = (*(entry)).phy_mode;
((((mode) == ((((40 as i32)) as u32)))) as i32) }) != 0 {
        ch_width = (((7 as i32)) as u32);
    } else {
        if ({ let mut mode: u32 = (*(entry)).phy_mode;
((((((((((((mode) == ((((39 as i32)) as u32)))) || (((mode) == ((((20 as i32)) as u32)))))) || (((mode) == ((((19 as i32)) as u32)))))) || (((mode) == ((((30 as i32)) as u32)))))) || (((mode) == ((((29 as i32)) as u32)))))) as i32) }) != 0 {
            ch_width = (((3 as i32)) as u32);
        } else {
            if ({ let mut mode: u32 = (*(entry)).phy_mode;
((((((((((((mode) == ((((37 as i32)) as u32)))) || (((mode) == ((((17 as i32)) as u32)))))) || (((mode) == ((((18 as i32)) as u32)))))) || (((mode) == ((((27 as i32)) as u32)))))) || (((mode) == ((((28 as i32)) as u32)))))) as i32) }) != 0 {
                ch_width = (((2 as i32)) as u32);
            } else {
                if ({ let mut mode: u32 = (*(entry)).phy_mode;
((((((((((((((((((((((((((((((((((mode) == ((((10 as i32)) as u32)))) || (((mode) == ((((8 as i32)) as u32)))))) || (((mode) == ((((9 as i32)) as u32)))))) || (((mode) == ((((7 as i32)) as u32)))))) || (((mode) == ((((13 as i32)) as u32)))))) || (((mode) == ((((16 as i32)) as u32)))))) || (((mode) == ((((14 as i32)) as u32)))))) || (((mode) == ((((15 as i32)) as u32)))))) || (((mode) == ((((33 as i32)) as u32)))))) || (((mode) == ((((36 as i32)) as u32)))))) || (((mode) == ((((34 as i32)) as u32)))))) || (((mode) == ((((35 as i32)) as u32)))))) || (((mode) == ((((23 as i32)) as u32)))))) || (((mode) == ((((26 as i32)) as u32)))))) || (((mode) == ((((24 as i32)) as u32)))))) || (((mode) == ((((25 as i32)) as u32)))))) as i32) }) != 0 {
                    ch_width = (((1 as i32)) as u32);
                } else {
                    ch_width = (0 as u32);
                }
            }
        }
    }
    if (((!((psoc_phy_config::__bf_get_ht_cap(((phy_config) as *const psoc_phy_config))) != 0))) && (((ch_width) >= ((0 as u32))))) {
        ch_width = (0 as u32);
    }
    if (((!(is_vht))) && (((ch_width) > ((((1 as i32)) as u32))))) {
        ch_width = (((1 as i32)) as u32);
    }
    if (!((bw_above_20) != 0)) {
        ch_width = (0 as u32);
    }
    return ch_width;
}

// source line 988
unsafe extern "C" fn cm_etp_get_ba_win_size_from_esp(mut esp_ba_win_size: u8) -> u8 {
    match ((((esp_ba_win_size) as i32)) as i128) {
        1 => '__kf_sw_1: {
            return (((2 as i32)) as u8);
        },
        2 => '__kf_sw_1: {
            return (((4 as i32)) as u8);
        },
        3 => '__kf_sw_1: {
            return (((6 as i32)) as u8);
        },
        4 => '__kf_sw_1: {
            return (((8 as i32)) as u8);
        },
        5 => '__kf_sw_1: {
            return (((16 as i32)) as u8);
        },
        6 => '__kf_sw_1: {
            return (((32 as i32)) as u8);
        },
        7 => '__kf_sw_1: {
            return (((64 as i32)) as u8);
        },
        _ => '__kf_sw_1: {
            return (((1 as i32)) as u8);
        },
    }
    0 as u8
}

// source line 1007
unsafe extern "C" fn cm_get_etp_ntone(mut is_ht: bool, mut is_vht: bool, mut ch_width: u32) -> u16 {
    let mut n_sd: u16 = (((52 as i32)) as u16);
    let mut n_seg: u16 = (((1 as i32)) as u16);
    if is_vht {
        if ((ch_width) == ((0 as u32))) {
            n_sd = (((52 as i32)) as u16);
        } else {
            if ((ch_width) == ((((1 as i32)) as u32))) {
                n_sd = (((108 as i32)) as u16);
            } else {
                if ((ch_width) == ((((2 as i32)) as u32))) {
                    n_sd = (((234 as i32)) as u16);
                } else {
                    if ((ch_width) == ((((4 as i32)) as u32))) {
                        { { let __v: u16 = (((234 as i32)) as u16); n_sd = __v; __v }; { let __v: u16 = (((2 as i32)) as u16); n_seg = __v; __v } };
                    } else {
                        if ((ch_width) == ((((3 as i32)) as u32))) {
                            n_sd = (((468 as i32)) as u16);
                        }
                    }
                }
            }
        }
    } else {
        if is_ht {
            if ((ch_width) == ((0 as u32))) {
                n_sd = (((52 as i32)) as u16);
            }
            if ((ch_width) == ((((1 as i32)) as u32))) {
                n_sd = (((108 as i32)) as u16);
            }
        } else {
            n_sd = (((48 as i32)) as u16);
        }
    }
    return ((((((n_sd) as i32)).wrapping_mul(((n_seg) as i32)))) as u16);
}

// source line 1038
unsafe extern "C" fn cm_get_etp_he_ntone(mut ch_width: u32) -> u16 {
    let mut n_sd: u16 = (((234 as i32)) as u16);
    let mut n_seg: u16 = (((1 as i32)) as u16);
    if ((ch_width) == ((0 as u32))) {
        n_sd = (((234 as i32)) as u16);
    } else {
        if ((ch_width) == ((((1 as i32)) as u32))) {
            n_sd = (((468 as i32)) as u16);
        } else {
            if ((ch_width) == ((((2 as i32)) as u32))) {
                n_sd = (((980 as i32)) as u16);
            } else {
                if ((ch_width) == ((((4 as i32)) as u32))) {
                    { { let __v: u16 = (((980 as i32)) as u16); n_sd = __v; __v }; { let __v: u16 = (((2 as i32)) as u16); n_seg = __v; __v } };
                } else {
                    if ((ch_width) == ((((3 as i32)) as u32))) {
                        n_sd = (((1960 as i32)) as u16);
                    } else {
                        if ((ch_width) == ((((7 as i32)) as u32))) {
                            n_sd = (((3920 as i32)) as u16);
                        }
                    }
                }
            }
        }
    }
    return ((((((n_sd) as i32)).wrapping_mul(((n_seg) as i32)))) as u16);
}

// source line 1058
unsafe extern "C" fn cm_get_etp_phy_header_dur_us(mut is_ht: bool, mut is_vht: bool, mut nss: u8) -> u16 {
    let mut dur_us: u16 = (0 as u16);
    if is_vht {
        dur_us = (((36 as i32)) as u16);
        { let __old = dur_us; let __nv = __old.wrapping_add(((((((nss) as i32)) << (((2 as i32)) as u32))) as u16)); dur_us = __nv; __nv };
    } else {
        if is_ht {
            dur_us = (((32 as i32)) as u16);
            { let __old = dur_us; let __nv = __old.wrapping_add(((((((nss) as i32)) << (((2 as i32)) as u32))) as u16)); dur_us = __nv; __nv };
        } else {
            dur_us = (((20 as i32)) as u16);
        }
    }
    return dur_us;
}

// source line 1093
unsafe extern "C" fn cm_get_etp_max_bits_per_sc_1000x_for_nss(mut psoc: *mut wlan_objmgr_psoc, mut entry: *mut scan_cache_entry, mut nss: u8, mut phy_config: *mut psoc_phy_config) -> u32 {
    let mut max_bits_per_sc_1000x: u32 = (((5000 as i32)) as u32);
    let mut mcs_map: u8 = 0 as u8;
    let mut bss_vht_cap: *mut wlan_ie_vhtcaps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ie_vhtcaps);
    let mut bss_he_cap: *mut wlan_ie_hecaps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ie_hecaps);
    let mut self_rx_mcs_map: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    bss_vht_cap = ((util_scan_entry_vhtcap(entry)) as *mut wlan_ie_vhtcaps);
    bss_he_cap = ((util_scan_entry_hecap(entry)) as *mut wlan_ie_hecaps);
    if (((!((psoc_phy_config::__bf_get_vht_cap(((phy_config) as *const psoc_phy_config))) != 0))) || ((!(!(bss_vht_cap).is_null())))) {
        return max_bits_per_sc_1000x;
    }
    status = wlan_mlme_cfg_get_vht_rx_mcs_map(psoc, (((&raw mut (self_rx_mcs_map))) as *mut u32));
    if (((0 as u32)) != (status)) {
        return max_bits_per_sc_1000x;
    }
    if ((((nss) as i32)) == ((4 as i32))) {
        mcs_map = ((((((self_rx_mcs_map) & ((((192 as i32)) as u32)))) >> (((6 as i32)) as u32))) as u8);
        mcs_map = (((if ((((mcs_map) as i32)) < (((((((core::ptr::read_unaligned(((&raw mut (*(bss_vht_cap)).rx_mcs_map)) as *const u16)) as i32)) & ((192 as i32)))) >> (((6 as i32)) as u32)))) { ((mcs_map) as i32) } else { ((((((core::ptr::read_unaligned(((&raw mut (*(bss_vht_cap)).rx_mcs_map)) as *const u16)) as i32)) & ((192 as i32)))) >> (((6 as i32)) as u32)) })) as u8);
    } else {
        if ((((nss) as i32)) == ((3 as i32))) {
            mcs_map = ((((((self_rx_mcs_map) & ((((48 as i32)) as u32)))) >> (((4 as i32)) as u32))) as u8);
            mcs_map = (((if ((((mcs_map) as i32)) < (((((((core::ptr::read_unaligned(((&raw mut (*(bss_vht_cap)).rx_mcs_map)) as *const u16)) as i32)) & ((48 as i32)))) >> (((4 as i32)) as u32)))) { ((mcs_map) as i32) } else { ((((((core::ptr::read_unaligned(((&raw mut (*(bss_vht_cap)).rx_mcs_map)) as *const u16)) as i32)) & ((48 as i32)))) >> (((4 as i32)) as u32)) })) as u8);
        } else {
            if ((((nss) as i32)) == ((2 as i32))) {
                mcs_map = ((((((self_rx_mcs_map) & ((((12 as i32)) as u32)))) >> (((2 as i32)) as u32))) as u8);
                mcs_map = (((if ((((mcs_map) as i32)) < (((((((core::ptr::read_unaligned(((&raw mut (*(bss_vht_cap)).rx_mcs_map)) as *const u16)) as i32)) & ((12 as i32)))) >> (((2 as i32)) as u32)))) { ((mcs_map) as i32) } else { ((((((core::ptr::read_unaligned(((&raw mut (*(bss_vht_cap)).rx_mcs_map)) as *const u16)) as i32)) & ((12 as i32)))) >> (((2 as i32)) as u32)) })) as u8);
            } else {
                mcs_map = ((((self_rx_mcs_map) & ((((3 as i32)) as u32)))) as u8);
                mcs_map = (((if ((((mcs_map) as i32)) < (((((core::ptr::read_unaligned(((&raw mut (*(bss_vht_cap)).rx_mcs_map)) as *const u16)) as i32)) & ((3 as i32))))) { ((mcs_map) as i32) } else { ((((core::ptr::read_unaligned(((&raw mut (*(bss_vht_cap)).rx_mcs_map)) as *const u16)) as i32)) & ((3 as i32))) })) as u8);
            }
        }
    }
    if !(bss_he_cap).is_null() {
        if ((((mcs_map) as i32)) == ((2 as i32))) {
            max_bits_per_sc_1000x = (((8333 as i32)) as u32);
        } else {
            if ((((mcs_map) as i32)) == ((1 as i32))) {
                max_bits_per_sc_1000x = (((7500 as i32)) as u32);
            }
        }
    } else {
        if ((((mcs_map) as i32)) == ((2 as i32))) {
            max_bits_per_sc_1000x = (((6667 as i32)) as u32);
        } else {
            if ((((mcs_map) as i32)) == ((1 as i32))) {
                max_bits_per_sc_1000x = (((6000 as i32)) as u32);
            }
        }
    }
    return max_bits_per_sc_1000x;
}

// source line 1145
unsafe extern "C" fn cm_etp_get_min_mpdu_ss_us_100x(mut htcap: *mut htcap_cmn_ie) -> u32 {
    let mut ampdu_param: *mut sSirMacHTParametersInfo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sSirMacHTParametersInfo);
    let mut ampdu_density: u8 = 0 as u8;
    ampdu_param = (((((&raw mut (*(htcap)).ampdu_param)) as *mut u8)) as *mut sSirMacHTParametersInfo);
    ampdu_density = sSirMacHTParametersInfo::__bf_get_mpduDensity(((ampdu_param) as *const sSirMacHTParametersInfo));
    if ((((ampdu_density) as i32)) == ((1 as i32))) {
        return (((25 as i32)) as u32);
    } else {
        if ((((ampdu_density) as i32)) == ((2 as i32))) {
            return (((50 as i32)) as u32);
        } else {
            if ((((ampdu_density) as i32)) == ((3 as i32))) {
                return (((100 as i32)) as u32);
            } else {
                if ((((ampdu_density) as i32)) == ((4 as i32))) {
                    return (((200 as i32)) as u32);
                } else {
                    if ((((ampdu_density) as i32)) == ((5 as i32))) {
                        return (((400 as i32)) as u32);
                    } else {
                        if ((((ampdu_density) as i32)) == ((6 as i32))) {
                            return (((800 as i32)) as u32);
                        } else {
                            if ((((ampdu_density) as i32)) == ((7 as i32))) {
                                return (((1600 as i32)) as u32);
                            } else {
                                return (((100 as i32)) as u32);
                            }
                        }
                    }
                }
            }
        }
    }
    0 as u32
}

// source line 1172
unsafe extern "C" fn cm_etp_get_max_amsdu_len(mut psoc: *mut wlan_objmgr_psoc, mut htcap: *mut htcap_cmn_ie) -> u32 {
    let mut bss_max_amsdu: u8 = 0 as u8;
    let mut bss_max_amsdu_len: u32 = 0 as u32;
    let mut status: u32 = wlan_mlme_get_max_amsdu_num(psoc, (((&raw mut (bss_max_amsdu))) as *mut u8));
    if (((0 as u32)) != (status)) {
        bss_max_amsdu_len = (((3839 as i32)) as u32);
    } else {
        if ((((bss_max_amsdu) as i32)) == ((1 as i32))) {
            bss_max_amsdu_len = (((7935 as i32)) as u32);
        } else {
            bss_max_amsdu_len = (((3839 as i32)) as u32);
        }
    }
    return bss_max_amsdu_len;
}

// source line 1193
unsafe extern "C" fn calculate_bit_per_tone(mut rssi: i32, mut ch_width: u32) -> u32 {
    let mut noise_floor_db_boost: i32 = 0 as i32;
    let mut noise_floor_dbm: i32 = 0 as i32;
    let mut snr_db: i32 = 0 as i32;
    let mut bit_per_tone: i32 = 0 as i32;
    let mut lut_in_idx: i32 = 0 as i32;
    if ((ch_width) > ((((3 as i32)) as u32))) {
        ch_width = (((3 as i32)) as u32);
    }
    noise_floor_db_boost = (((((((3 as i32)) as u32)).wrapping_mul(ch_width))) as i32);
    noise_floor_dbm = ((((((96 as i32)).wrapping_neg()).wrapping_add(noise_floor_db_boost))).wrapping_add((16 as i32)));
    snr_db = ((rssi).wrapping_sub(noise_floor_dbm));
    if ((snr_db) <= ((9 as i32))) {
        lut_in_idx = (((if ((snr_db) > (((10 as i32)).wrapping_neg())) { snr_db } else { ((10 as i32)).wrapping_neg() })).wrapping_sub(((10 as i32)).wrapping_neg()));
        lut_in_idx = (if ((lut_in_idx) < ((19 as i32))) { lut_in_idx } else { (19 as i32) });
        bit_per_tone = (*((((&raw mut (SNR_DB_TO_BIT_PER_TONE_LUT))) as *mut i32)).wrapping_offset((lut_in_idx) as isize));
    } else {
        bit_per_tone = ((snr_db).wrapping_mul((334 as i32)));
    }
    return ((bit_per_tone) as u32);
}

// source line 1228
unsafe extern "C" fn cm_calculate_etp(mut psoc: *mut wlan_objmgr_psoc, mut entry: *mut scan_cache_entry, mut etp_param: *mut etp_params, mut max_nss: u8, mut ch_width: u32, mut is_ht: bool, mut is_vht: bool, mut is_he: bool, mut rssi: i8, mut phy_config: *mut psoc_phy_config, mut ml_flag: u8) -> u32 {
    let mut ntone: u16 = 0 as u16;
    let mut phy_hdr_dur_us: u16 = 0 as u16;
    let mut max_amsdu_len: u16 = (((1500 as i32)) as u16);
    let mut min_mpdu_ss_us_100x: u16 = (0 as u16);
    let mut max_bits_per_sc_1000x: u32 = 0 as u32;
    let mut log_2_snr_tone_1000x: u32 = 0 as u32;
    let mut ppdu_payload_dur_us: u32 = (0 as u32);
    let mut mpdu_per_ampdu: u32 = 0 as u32;
    let mut mpdu_per_ppdu: u32 = 0 as u32;
    let mut single_ppdu_dur_us: u32 = 0 as u32;
    let mut estimated_throughput_mbps: u32 = 0 as u32;
    let mut data_rate_kbps: u32 = 0 as u32;
    let mut htcap: *mut htcap_cmn_ie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut htcap_cmn_ie);
    let mut min_score: u32 = wlan_cm_get_min_score(entry);
    htcap = ((util_scan_entry_htcap(entry)) as *mut htcap_cmn_ie);
    if ((((((ch_width) >= ((((8 as i32)) as u32)))) || (((ch_width) == ((((5 as i32)) as u32)))))) || (((ch_width) == ((((6 as i32)) as u32))))) {
        return min_score;
    }
    if is_he {
        ntone = cm_get_etp_he_ntone(ch_width);
    } else {
        ntone = cm_get_etp_ntone(is_ht, is_vht, ch_width);
    }
    phy_hdr_dur_us = cm_get_etp_phy_header_dur_us(is_ht, is_vht, max_nss);
    max_bits_per_sc_1000x = cm_get_etp_max_bits_per_sc_1000x_for_nss(psoc, entry, max_nss, phy_config);
    if ((((rssi) as i32)) < (((96 as i32)).wrapping_neg())) {
        return min_score;
    }
    log_2_snr_tone_1000x = calculate_bit_per_tone(((rssi) as i32), ch_width);
    if is_he {
        data_rate_kbps = { let __a: u32 = (((if ((log_2_snr_tone_1000x) < (max_bits_per_sc_1000x)) { log_2_snr_tone_1000x } else { max_bits_per_sc_1000x })).wrapping_mul(((((((max_nss) as i32)).wrapping_mul(((ntone) as i32)))) as u32))); let __b: u32 = (((14 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    } else {
        data_rate_kbps = { let __a: u32 = (((if ((log_2_snr_tone_1000x) < (max_bits_per_sc_1000x)) { log_2_snr_tone_1000x } else { max_bits_per_sc_1000x })).wrapping_mul(((((((max_nss) as i32)).wrapping_mul(((ntone) as i32)))) as u32))); let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    }
    if ((data_rate_kbps) < ((((1000 as i32)) as u32))) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"%s(%pM freq %d): data_rate_kbps %d is less than 1Mbps, so return score %d\0".as_ptr()) as *const u8), (if (((((ml_flag) as u64)) & ((2 as u64)))) != 0 { ((b"Candidate\0".as_ptr()) as *mut u8) } else { ((b"Partner\0".as_ptr()) as *mut u8) }), (((&raw mut ((*(entry)).bssid).bytes)) as *mut u8), ((*(entry)).channel).chan_freq, data_rate_kbps, min_score);
        return min_score;
    }
    if is_ht {
        min_mpdu_ss_us_100x = ((cm_etp_get_min_mpdu_ss_us_100x(htcap)) as u16);
        max_amsdu_len = ((cm_etp_get_max_amsdu_len(psoc, htcap)) as u16);
        ppdu_payload_dur_us = (((*(etp_param)).data_ppdu_dur_target_us).wrapping_sub(((phy_hdr_dur_us) as u32)));
        mpdu_per_ampdu = (if (({ let __a: u32 = ((((((ppdu_payload_dur_us).wrapping_mul((((100 as i32)) as u32)))).wrapping_add(((min_mpdu_ss_us_100x) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = ((min_mpdu_ss_us_100x) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) < ({ let __a: u32 = ((((((ppdu_payload_dur_us).wrapping_mul({ let __a: u32 = data_rate_kbps; let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))).wrapping_add((((((((26 as i32)).wrapping_add(((max_amsdu_len) as i32)))).wrapping_mul((8 as i32)))) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((((((26 as i32)).wrapping_add(((max_amsdu_len) as i32)))).wrapping_mul((8 as i32)))) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b })) { { let __a: u32 = ((((((ppdu_payload_dur_us).wrapping_mul((((100 as i32)) as u32)))).wrapping_add(((min_mpdu_ss_us_100x) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = ((min_mpdu_ss_us_100x) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b } } else { { let __a: u32 = ((((((ppdu_payload_dur_us).wrapping_mul({ let __a: u32 = data_rate_kbps; let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))).wrapping_add((((((((26 as i32)).wrapping_add(((max_amsdu_len) as i32)))).wrapping_mul((8 as i32)))) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((((((26 as i32)).wrapping_add(((max_amsdu_len) as i32)))).wrapping_mul((8 as i32)))) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b } });
        mpdu_per_ppdu = (if (((*(etp_param)).ba_window_size) < ((if (((((1 as i32)) as u32)) > (mpdu_per_ampdu)) { (((1 as i32)) as u32) } else { mpdu_per_ampdu }))) { (*(etp_param)).ba_window_size } else { (if (((((1 as i32)) as u32)) > (mpdu_per_ampdu)) { (((1 as i32)) as u32) } else { mpdu_per_ampdu }) });
    } else {
        mpdu_per_ppdu = (((1 as i32)) as u32);
    }
    single_ppdu_dur_us = { let __a: u32 = (((((((((((((26 as i32)).wrapping_add(((max_amsdu_len) as i32)))) as u32)).wrapping_mul(mpdu_per_ppdu))).wrapping_mul((((8 as i32)) as u32)))).wrapping_add((({ let __a: u32 = data_rate_kbps; let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((4 as i32)) as u32)))))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (({ let __a: u32 = data_rate_kbps; let __b: u32 = (((1000 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((4 as i32)) as u32))); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = single_ppdu_dur_us; let __nv = __old.wrapping_mul((((4 as i32)) as u32)); single_ppdu_dur_us = __nv; __nv };
    { let __old = single_ppdu_dur_us; let __nv = __old.wrapping_add(((phy_hdr_dur_us) as u32)); single_ppdu_dur_us = __nv; __nv };
    estimated_throughput_mbps = { let __a: u32 = ((((((((mpdu_per_ppdu).wrapping_mul(((max_amsdu_len) as u32)))).wrapping_mul((((8 as i32)) as u32)))).wrapping_add(single_ppdu_dur_us))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = single_ppdu_dur_us; if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    estimated_throughput_mbps = { let __a: u32 = ((estimated_throughput_mbps).wrapping_mul((*(etp_param)).airtime_fraction)); let __b: u32 = (((255 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    if ((estimated_throughput_mbps) < (min_score)) {
        estimated_throughput_mbps = min_score;
    }
    if ((estimated_throughput_mbps) > ((((20000 as i32)) as u32))) {
        estimated_throughput_mbps = (((20000 as i32)) as u32);
    }
    __qdf_trace_noop((((104 as i32)) as u32), ((b"%s(%pM freq %d): rssi %d HT %d VHT %d HE %d ATF %d NSS %d ch_width %d data_rate %d\0".as_ptr()) as *const u8), (if (((((ml_flag) as u64)) & ((2 as u64)))) != 0 { ((b"Candidate\0".as_ptr()) as *mut u8) } else { ((b"Partner\0".as_ptr()) as *mut u8) }), (((&raw mut ((*(entry)).bssid).bytes)) as *mut u8), ((*(entry)).channel).chan_freq, (((*(entry)).rssi_raw) as i32), ((is_ht) as i32), ((is_vht) as i32), ((is_he) as i32), (*(etp_param)).airtime_fraction, (((*(entry)).nss) as i32), ch_width, data_rate_kbps);
    if is_ht {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"min_mpdu_ss_us_100x %d max_amsdu %d ppdu_payload_dur_us %d mpdu_per_ampdu %d mpdu_per_ppdu %d ba_window %d\0".as_ptr()) as *const u8), ((min_mpdu_ss_us_100x) as i32), ((max_amsdu_len) as i32), ppdu_payload_dur_us, mpdu_per_ampdu, mpdu_per_ppdu, (*(etp_param)).ba_window_size);
    }
    __qdf_trace_noop((((104 as i32)) as u32), ((b"ETP score: ntone %d phy_hdr_dur_us %d max_bits_per_sc_1000x %d snr_tone_1000x %d mpdu_p_ppdu %d max_amsdu %d ppdu_dur_us %d TOTAL %d\0".as_ptr()) as *const u8), ((ntone) as i32), ((phy_hdr_dur_us) as i32), max_bits_per_sc_1000x, log_2_snr_tone_1000x, mpdu_per_ppdu, ((max_amsdu_len) as i32), single_ppdu_dur_us, estimated_throughput_mbps);
    return estimated_throughput_mbps;
}

// source line 1340
unsafe extern "C" fn cm_calculate_etp_score(mut psoc: *mut wlan_objmgr_psoc, mut entry: *mut scan_cache_entry, mut phy_config: *mut psoc_phy_config, mut bss_mlo_type: u32, mut ml_flag: u8) -> u32 {
    let mut ch_width: u32 = 0 as u32;
    let mut nss: u32 = 0 as u32;
    let mut is_he_intersect: bool = ((0 as i32)) != 0;
    let mut is_vht_intersect: bool = ((0 as i32)) != 0;
    let mut is_ht_intersect: bool = ((0 as i32)) != 0;
    let mut esp: *mut wlan_esp_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_esp_info);
    let mut esp_ie: *mut wlan_esp_ie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_esp_ie);
    let mut etp_param: etp_params = core::mem::zeroed::<etp_params>();
    let mut mlo_prefer_percentage: i8 = (0 as i8);
    let mut score: u32 = 0 as u32;
    let mut mlo_score: i32 = (0 as i32);
    if (((((psoc_phy_config::__bf_get_he_cap(((phy_config) as *const psoc_phy_config))) as i32)) != 0) && (!(((*(entry)).ie_list).hecap).is_null())) {
        is_he_intersect = ((1 as i32)) != 0;
    }
    if (((((((psoc_phy_config::__bf_get_vht_cap(((phy_config) as *const psoc_phy_config))) as i32)) != 0) || ((((psoc_phy_config::__bf_get_vht_24G_cap(((phy_config) as *const psoc_phy_config))) as i32)) != 0))) && (((!(((*(entry)).ie_list).vhtcap).is_null()) || ((((wlan_reg_is_6ghz_chan_freq(((((*(entry)).channel).chan_freq) as u16))) as i32)) != 0)))) {
        is_vht_intersect = ((1 as i32)) != 0;
    }
    if (((((psoc_phy_config::__bf_get_ht_cap(((phy_config) as *const psoc_phy_config))) as i32)) != 0) && (!(((*(entry)).ie_list).htcap).is_null())) {
        is_ht_intersect = ((1 as i32)) != 0;
    }
    nss = cm_get_sta_nss(psoc, ((*(entry)).channel).chan_freq, (*(phy_config)).vdev_nss_24g, (*(phy_config)).vdev_nss_5g);
    nss = (if ((nss) < ((((*(entry)).nss) as u32))) { nss } else { (((*(entry)).nss) as u32) });
    ch_width = cm_calculate_bandwidth(entry, phy_config);
    (etp_param).airtime_fraction = (((127 as i32)) as u32);
    (etp_param).ba_window_size = (((32 as i32)) as u32);
    (etp_param).data_ppdu_dur_target_us = (((5000 as i32)) as u32);
    if ((*(entry)).air_time_fraction) != 0 {
        (etp_param).airtime_fraction = (((*(entry)).air_time_fraction) as u32);
        esp_ie = ((util_scan_entry_esp_info(entry)) as *mut wlan_esp_ie);
        if !(esp_ie).is_null() {
            esp = (((&raw mut (*(esp_ie)).esp_info_AC_BE)) as *mut wlan_esp_info);
            (etp_param).ba_window_size = ((cm_etp_get_ba_win_size_from_esp(wlan_esp_info::__bf_get_ba_window_size(((esp) as *const wlan_esp_info)))) as u32);
            (etp_param).data_ppdu_dur_target_us = (((((50 as i32)).wrapping_mul((((*(esp)).ppdu_duration) as i32)))) as u32);
            __qdf_trace_noop((((104 as i32)) as u32), ((b"esp ba_window_size: %d, ppdu_duration: %d\0".as_ptr()) as *const u8), ((wlan_esp_info::__bf_get_ba_window_size(((esp) as *const wlan_esp_info))) as i32), (((*(esp)).ppdu_duration) as i32));
        }
    } else {
        if ((*(entry)).qbss_chan_load) != 0 {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"qbss_chan_load: %d\0".as_ptr()) as *const u8), (((*(entry)).qbss_chan_load) as i32));
            (etp_param).airtime_fraction = (((((255 as i32)).wrapping_sub((((*(entry)).qbss_chan_load) as i32)))) as u32);
        }
    }
    score = cm_calculate_etp(psoc, entry, (((&raw mut (etp_param))) as *mut etp_params), ((nss) as u8), ch_width, is_ht_intersect, is_vht_intersect, is_he_intersect, (*(entry)).rssi_raw, phy_config, ml_flag);
    if ((((bss_mlo_type) == ((0 as u32)))) || (((bss_mlo_type) == ((((4 as i32)) as u32))))) {
        return score;
    }
    wlan_mlme_get_mlo_prefer_percentage(psoc, (((&raw mut (mlo_prefer_percentage))) as *mut i8));
    if (mlo_prefer_percentage) != 0 {
        mlo_score = ((score) as i32);
        mlo_score = ((mlo_score).wrapping_add({ let __a: i32 = ((mlo_score).wrapping_mul(((mlo_prefer_percentage) as i32))); let __b: i32 = (100 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }));
        score = ((mlo_score) as u32);
    }
    return score;
}

// source line 1492
unsafe extern "C" fn cm_get_band_score(mut freq: u32, mut score_config: *mut scoring_cfg) -> i32 {
    let mut band_index: u8 = 0 as u8;
    let mut weight_config: *mut weight_cfg = (((&raw mut (*(score_config)).weight_config)) as *mut weight_cfg);
    if wlan_reg_is_5ghz_ch_freq(freq) {
        band_index = (((1 as i32)) as u8);
    } else {
        if wlan_reg_is_24ghz_ch_freq(freq) {
            band_index = (0 as u8);
        } else {
            if wlan_reg_is_6ghz_chan_freq(((freq) as u16)) {
                band_index = (((2 as i32)) as u8);
            } else {
                return (0 as i32);
            }
        }
    }
    return (((((((*(weight_config)).chan_band_weightage) as u32)).wrapping_mul((((((*(score_config)).band_weight_per_index) >> (((((8 as i32)).wrapping_mul(((band_index) as i32)))) as u32))) & ((((255 as i32)) as u32)))))) as i32);
}

// source line 1523
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_is_eht_allowed_for_current_security(mut psoc: *mut wlan_objmgr_psoc, mut entry: *mut scan_cache_entry, mut is_mlo_connect: bool) -> bool {
    let mut rf_test_mode: bool = ((0 as i32)) != 0;
    let mut status: u32 = 0 as u32;
    let mut neg_sec_info: *mut security_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut security_info);
    let mut oem_eht_cfg: u32 = (0 as u32);
    let mut mlie_present: bool = false;
    status = wlan_mlme_is_rf_test_mode_enabled(psoc, (((&raw mut (rf_test_mode))) as *mut bool));
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Get rf test mode failed\0".as_ptr()) as *const u8), ((b"wlan_cm_is_eht_allowed_for_current_security\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if rf_test_mode {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"rf test mode is enabled, ignore setting\0".as_ptr()) as *const u8));
        return ((1 as i32)) != 0;
    }
    if (!(!(((*(entry)).ie_list).rsn).is_null())) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"%pM: RSN IE not present\0".as_ptr()) as *const u8), (((&raw mut ((*(entry)).bssid).bytes)) as *mut u8));
        return ((0 as i32)) != 0;
    }
    status = wlan_mlme_get_oem_eht_mlo_config(psoc, (((&raw mut (oem_eht_cfg))) as *mut u32));
    if (((0 as u32)) != (status)) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"OEM EHT cfg get failed\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((0 as i32)) != 0;
    }
    mlie_present = ((if !(((*(entry)).ie_list).multi_link_bv).is_null() { (1 as i32) } else { (0 as i32) })) != 0;
    if (((!(mlie_present))) && ((((is_mlo_connect) as i32)) != 0)) {
        return ((0 as i32)) != 0;
    }
    neg_sec_info = (((&raw mut (*(entry)).neg_sec_info)) as *mut security_info);
    if (((((*(neg_sec_info)).rsn_gen_selected) as i32)) == ((2 as i32))) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"%pM:MLO is not allowed for RSNO1 connection\0".as_ptr()) as *const u8), (((&raw mut ((*(entry)).bssid).bytes)) as *mut u8));
        return ((0 as i32)) != 0;
    }
    if ((((((*(neg_sec_info)).rsn_caps) as i32)) & ((128 as i32)))) != 0 {
        if ((((((((((((((((((((((*(neg_sec_info)).key_mgmt) & ((((1 as i32)) as u32)))) != 0) || (((((*(neg_sec_info)).key_mgmt) & ((((128 as i32)) as u32)))) != 0))) || (((((*(neg_sec_info)).key_mgmt) & ((((65536 as i32)) as u32)))) != 0))) || (((((*(neg_sec_info)).key_mgmt) & ((((32 as i32)) as u32)))) != 0))) || (((((*(neg_sec_info)).key_mgmt) & ((((16777216 as i32)) as u32)))) != 0))) || (((((*(neg_sec_info)).key_mgmt) & ((((131072 as i32)) as u32)))) != 0))) || (((((*(neg_sec_info)).key_mgmt) & ((((262144 as i32)) as u32)))) != 0))) || (((((*(neg_sec_info)).key_mgmt) & ((((524288 as i32)) as u32)))) != 0))) || (((((*(neg_sec_info)).key_mgmt) & ((((1048576 as i32)) as u32)))) != 0))) || (((((*(neg_sec_info)).key_mgmt) & ((((2097152 as i32)) as u32)))) != 0)) {
            return ((1 as i32)) != 0;
        }
        if ((((((((((((((((((*(neg_sec_info)).key_mgmt) & ((((1024 as i32)) as u32)))) != 0) || (((((*(neg_sec_info)).key_mgmt) & ((((2048 as i32)) as u32)))) != 0))) || (((((*(neg_sec_info)).key_mgmt) & ((((131072 as i32)) as u32)))) != 0))) || (((((*(neg_sec_info)).key_mgmt) & ((((4194304 as i32)) as u32)))) != 0))) || (((((*(neg_sec_info)).key_mgmt) & ((((8388608 as i32)) as u32)))) != 0))) || (((((*(neg_sec_info)).key_mgmt) & ((((16777216 as i32)) as u32)))) != 0))) || (((((*(neg_sec_info)).key_mgmt) & ((((134217728 as i32)) as u32)))) != 0))) || (((((*(neg_sec_info)).key_mgmt) & ((((268435456 as i32)) as u32)))) != 0)) {
            if (!(((((((((((*(neg_sec_info)).key_mgmt) & ((((1024 as i32)) as u32)))) != 0) || (((((*(neg_sec_info)).key_mgmt) & ((((2048 as i32)) as u32)))) != 0))) || (((((*(neg_sec_info)).key_mgmt) & ((((134217728 as i32)) as u32)))) != 0))) || (((((*(neg_sec_info)).key_mgmt) & ((((268435456 as i32)) as u32)))) != 0)))) {
                return ((1 as i32)) != 0;
            }
            if mlie_present {
                if (((!(is_mlo_connect))) && ((!((((((((((oem_eht_cfg) & ((((65536 as i32)) as u32)))) != 0) || ((((oem_eht_cfg) & ((((131072 as i32)) as u32)))) != 0))) as i32)) == ((0 as i32))))))) {
                    return ((1 as i32)) != 0;
                } else {
                    if (((((is_mlo_connect) as i32)) != 0) && ((((oem_eht_cfg) & ((((131072 as i32)) as u32)))) != 0)) {
                        return ((1 as i32)) != 0;
                    }
                }
            } else {
                if (((!(is_mlo_connect))) && ((((oem_eht_cfg) & ((((65536 as i32)) as u32)))) != 0)) {
                    return ((1 as i32)) != 0;
                }
            }
            return util_scan_entry_sae_h2e_capable(entry);
        } else {
            if ((((((((((((((*(neg_sec_info)).key_mgmt) & ((((2 as i32)) as u32)))) != 0) || (((((*(neg_sec_info)).key_mgmt) & ((((64 as i32)) as u32)))) != 0))) || (((((*(neg_sec_info)).key_mgmt) & ((((256 as i32)) as u32)))) != 0))) || (((((*(neg_sec_info)).key_mgmt) & ((((33554432 as i32)) as u32)))) != 0))) || (((((*(neg_sec_info)).key_mgmt) & ((((67108864 as i32)) as u32)))) != 0))) && ((((((oem_eht_cfg) & ((((4 as i32)) as u32)))) != 0) || ((((oem_eht_cfg) & ((((8 as i32)) as u32)))) != 0)))) {
                if mlie_present {
                    if (!(is_mlo_connect)) {
                        return ((1 as i32)) != 0;
                    }
                    return (((oem_eht_cfg) & ((((8 as i32)) as u32)))) != 0;
                } else {
                    return (((oem_eht_cfg) & ((((4 as i32)) as u32)))) != 0;
                }
            } else {
                return ((0 as i32)) != 0;
            }
        }
    } else {
        if (((((!(((((((((((((((((((*(neg_sec_info)).key_mgmt) & ((((1024 as i32)) as u32)))) != 0) || (((((*(neg_sec_info)).key_mgmt) & ((((2048 as i32)) as u32)))) != 0))) || (((((*(neg_sec_info)).key_mgmt) & ((((131072 as i32)) as u32)))) != 0))) || (((((*(neg_sec_info)).key_mgmt) & ((((4194304 as i32)) as u32)))) != 0))) || (((((*(neg_sec_info)).key_mgmt) & ((((8388608 as i32)) as u32)))) != 0))) || (((((*(neg_sec_info)).key_mgmt) & ((((16777216 as i32)) as u32)))) != 0))) || (((((*(neg_sec_info)).key_mgmt) & ((((134217728 as i32)) as u32)))) != 0))) || (((((*(neg_sec_info)).key_mgmt) & ((((268435456 as i32)) as u32)))) != 0))))) && (((((((((((((*(neg_sec_info)).key_mgmt) & ((((2 as i32)) as u32)))) != 0) || (((((*(neg_sec_info)).key_mgmt) & ((((64 as i32)) as u32)))) != 0))) || (((((*(neg_sec_info)).key_mgmt) & ((((256 as i32)) as u32)))) != 0))) || (((((*(neg_sec_info)).key_mgmt) & ((((33554432 as i32)) as u32)))) != 0))) || (((((*(neg_sec_info)).key_mgmt) & ((((67108864 as i32)) as u32)))) != 0))))) && ((((((oem_eht_cfg) & ((((1 as i32)) as u32)))) != 0) || ((((oem_eht_cfg) & ((((2 as i32)) as u32)))) != 0)))) {
            if mlie_present {
                if (!(is_mlo_connect)) {
                    return ((1 as i32)) != 0;
                }
                return (((oem_eht_cfg) & ((((2 as i32)) as u32)))) != 0;
            } else {
                return (((oem_eht_cfg) & ((((1 as i32)) as u32)))) != 0;
            }
        } else {
            return ((0 as i32)) != 0;
        }
    }
    false
}

// source line 1672
unsafe extern "C" fn cm_calculate_eht_score(mut psoc: *mut wlan_objmgr_psoc, mut entry: *mut scan_cache_entry, mut score_config: *mut scoring_cfg, mut phy_config: *mut psoc_phy_config, mut prorated_pcnt: u8) -> i32 {
    let mut eht_caps_score: u32 = 0 as u32;
    let mut weight_config: *mut weight_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut weight_cfg);
    if (((!((psoc_phy_config::__bf_get_eht_cap(((phy_config) as *const psoc_phy_config))) != 0))) || ((!(!(((*(entry)).ie_list).ehtcap).is_null())))) {
        return (0 as i32);
    }
    if (!(wlan_cm_is_eht_allowed_for_current_security(psoc, entry, ((0 as i32)) != 0))) {
        return (0 as i32);
    }
    weight_config = (((&raw mut (*(score_config)).weight_config)) as *mut weight_cfg);
    eht_caps_score = ((((((prorated_pcnt) as i32)).wrapping_mul((((*(weight_config)).eht_caps_weightage) as i32)))) as u32);
    return ((eht_caps_score) as i32);
}

// source line 1699
unsafe extern "C" fn cm_get_puncture_bw(mut entry: *mut scan_cache_entry) -> u16 {
    let mut puncture_bitmap: u16 = 0 as u16;
    let mut num_puncture_bw: u8 = (0 as u8);
    if (((!(!(((*(entry)).ie_list).ehtcap).is_null()))) || ((!(!(((*(entry)).ie_list).ehtop).is_null())))) {
        return (0 as u16);
    }
    puncture_bitmap = ((*(entry)).channel).puncture_bitmap;
    '__kf_loop_1: while (puncture_bitmap) != 0 {
        if (((((puncture_bitmap) as i32)) & ((1 as i32)))) != 0 {
            { let __old = num_puncture_bw; let __nv = (__old).wrapping_add(1); num_puncture_bw = __nv; __nv };
        }
        { let __old = puncture_bitmap; let __nv = ((((__old) as i32) >> (((1 as i32)) as u32)) as u16); puncture_bitmap = __nv; __nv };
    }
    return ((((((num_puncture_bw) as i32)).wrapping_mul((20 as i32)))) as u16);
}

// source line 1716
unsafe extern "C" fn cm_get_su_beam_former(mut entry: *mut scan_cache_entry) -> bool {
    let mut eht_cap: *mut wlan_ie_ehtcaps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ie_ehtcaps);
    let mut eht_cap_info: *mut wlan_eht_cap_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_eht_cap_info);
    eht_cap = ((util_scan_entry_ehtcap(entry)) as *mut wlan_ie_ehtcaps);
    if !(eht_cap).is_null() {
        eht_cap_info = (((((&raw mut (*(eht_cap)).eht_mac_cap)) as *mut u8)) as *mut wlan_eht_cap_info);
        if (wlan_eht_cap_info::__bf_get_su_beamformer(((eht_cap_info) as *const wlan_eht_cap_info))) != 0 {
            return ((1 as i32)) != 0;
        }
    }
    return ((0 as i32)) != 0;
}

// source line 1756
unsafe extern "C" fn cm_get_bw_score(mut bw_weightage: u8, mut bw: u16, mut prorated_pcnt: u8) -> u32 {
    let mut score: u32 = 0 as u32;
    let mut index: u8 = (((({ let __a: i32 = ((bw) as i32); let __b: i32 = (20 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_sub((1 as i32)))) as u8);
    if ((((index) as i32)) >= ((16 as i32))) {
        index = (((15 as i32)) as u8);
    }
    score = (({ let __a: i32 = ((((((bw_weightage) as i32)).wrapping_mul((((*((((&raw mut (link_bw_score))) as *mut u16)).wrapping_offset((index) as isize))) as i32)))).wrapping_mul(((prorated_pcnt) as i32))); let __b: i32 = (100 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    return score;
}

// source line 1778
unsafe extern "C" fn cm_get_ch_width(mut entry: *mut scan_cache_entry, mut phy_config: *mut psoc_phy_config) -> u16 {
    let mut bw: u16 = 0 as u16;
    let mut punctured_bw: u16 = 0 as u16;
    let mut total_bw: u16 = (((20 as i32)) as u16);
    let mut bw_above_20: u8 = (0 as u8);
    let mut is_vht: bool = ((0 as i32)) != 0;
    if wlan_reg_is_24ghz_ch_freq(((*(entry)).channel).chan_freq) {
        bw_above_20 = ((psoc_phy_config::__bf_get_bw_above_20_24ghz(((phy_config) as *const psoc_phy_config))) as u8);
        if (psoc_phy_config::__bf_get_vht_24G_cap(((phy_config) as *const psoc_phy_config))) != 0 {
            is_vht = ((1 as i32)) != 0;
        }
    } else {
        if (psoc_phy_config::__bf_get_vht_cap(((phy_config) as *const psoc_phy_config))) != 0 {
            is_vht = ((1 as i32)) != 0;
            bw_above_20 = ((psoc_phy_config::__bf_get_bw_above_20_5ghz(((phy_config) as *const psoc_phy_config))) as u8);
        }
    }
    if ({ let mut mode: u32 = (*(entry)).phy_mode;
((((mode) == ((((40 as i32)) as u32)))) as i32) }) != 0 {
        bw = (((320 as i32)) as u16);
    } else {
        if ({ let mut mode: u32 = (*(entry)).phy_mode;
((((((((((((mode) == ((((39 as i32)) as u32)))) || (((mode) == ((((20 as i32)) as u32)))))) || (((mode) == ((((19 as i32)) as u32)))))) || (((mode) == ((((30 as i32)) as u32)))))) || (((mode) == ((((29 as i32)) as u32)))))) as i32) }) != 0 {
            bw = (((160 as i32)) as u16);
        } else {
            if ({ let mut mode: u32 = (*(entry)).phy_mode;
((((((((((((mode) == ((((37 as i32)) as u32)))) || (((mode) == ((((17 as i32)) as u32)))))) || (((mode) == ((((18 as i32)) as u32)))))) || (((mode) == ((((27 as i32)) as u32)))))) || (((mode) == ((((28 as i32)) as u32)))))) as i32) }) != 0 {
                bw = (((80 as i32)) as u16);
            } else {
                if ({ let mut mode: u32 = (*(entry)).phy_mode;
((((((((((((((((((((((((((((((((((mode) == ((((10 as i32)) as u32)))) || (((mode) == ((((8 as i32)) as u32)))))) || (((mode) == ((((9 as i32)) as u32)))))) || (((mode) == ((((7 as i32)) as u32)))))) || (((mode) == ((((13 as i32)) as u32)))))) || (((mode) == ((((16 as i32)) as u32)))))) || (((mode) == ((((14 as i32)) as u32)))))) || (((mode) == ((((15 as i32)) as u32)))))) || (((mode) == ((((33 as i32)) as u32)))))) || (((mode) == ((((36 as i32)) as u32)))))) || (((mode) == ((((34 as i32)) as u32)))))) || (((mode) == ((((35 as i32)) as u32)))))) || (((mode) == ((((23 as i32)) as u32)))))) || (((mode) == ((((26 as i32)) as u32)))))) || (((mode) == ((((24 as i32)) as u32)))))) || (((mode) == ((((25 as i32)) as u32)))))) as i32) }) != 0 {
                    bw = (((40 as i32)) as u16);
                } else {
                    bw = (((20 as i32)) as u16);
                }
            }
        }
    }
    if (((!((psoc_phy_config::__bf_get_ht_cap(((phy_config) as *const psoc_phy_config))) != 0))) && (((((bw) as i32)) > ((20 as i32))))) {
        bw = (((20 as i32)) as u16);
    }
    if (((!(is_vht))) && (((((bw) as i32)) > ((40 as i32))))) {
        bw = (((40 as i32)) as u16);
    }
    punctured_bw = cm_get_puncture_bw(entry);
    if ((((bw) as i32)) > (((punctured_bw) as i32))) {
        total_bw = ((((((bw) as i32)).wrapping_sub(((punctured_bw) as i32)))) as u16);
    } else {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid bw %d punctured_bw %d\0".as_ptr()) as *const u8), ((b"cm_get_ch_width\0".as_ptr()) as *const u8), ((bw) as i32), ((punctured_bw) as i32));
    }
    return total_bw;
}

// source line 1832
unsafe extern "C" fn cm_get_mlo_rssi(mut link1_rssi: i8, mut link2_rssi: i8, mut cw_link1: u16, mut cw_link2: u16) -> u32 {
    let mut rssi_mlo: u32 = (({ let __a: i32 = ((((((cw_link1) as i32)).wrapping_mul(((link1_rssi) as i32)))).wrapping_add(((((cw_link2) as i32)).wrapping_mul(((link2_rssi) as i32))))); let __b: i32 = ((((cw_link1) as i32)).wrapping_add(((cw_link2) as i32))); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    return rssi_mlo;
}

// source line 1843
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_get_entry(mut scan_list: *mut qdf_list_s, mut link_addr: *mut qdf_mac_addr, mut mld_addr: *mut qdf_mac_addr) -> *mut scan_cache_entry {
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut scan_node: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    let mut scan_entry: *mut scan_cache_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_entry);
    qdf_list_peek_front(scan_list, (((&raw mut (cur_node))) as *mut *mut list_head));
    '__kf_loop_1: while !(cur_node).is_null() {
        scan_node = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut scan_cache_node) };
        scan_entry = (*(scan_node)).entry;
        if qdf_is_macaddr_equal((((((&raw mut (*(scan_entry)).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr), ((link_addr) as *const qdf_mac_addr)) {
            if (((!(!(mld_addr).is_null()))) || ((((qdf_is_macaddr_equal((((((&raw mut ((*(scan_entry)).ml_info).mld_mac_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr), ((mld_addr) as *const qdf_mac_addr))) as i32)) != 0)) {
                return scan_entry;
            }
        }
        qdf_list_peek_next(scan_list, cur_node, (((&raw mut (next_node))) as *mut *mut list_head));
        cur_node = next_node;
        next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_entry);
}

// source line 1872
unsafe extern "C" fn cm_get_sta_mlo_conn_max_num(mut psoc: *mut wlan_objmgr_psoc) -> u8 {
    return wlan_mlme_get_sta_mlo_conn_max_num(psoc);
}

// source line 1877
unsafe extern "C" fn is_freq_dbs_or_sbs(mut psoc: *mut wlan_objmgr_psoc, mut freq_1: u32, mut freq_2: u32) -> bool {
    return (!(policy_mgr_2_freq_always_on_same_mac(psoc, freq_1, freq_2)));
}

// source line 1884
unsafe extern "C" fn is_cm_emlsr_mode_enabled(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut emlsr_enabled: bool = ((0 as i32)) != 0;
    wlan_mlme_get_emlsr_mode_enabled(psoc, (((&raw mut (emlsr_enabled))) as *mut bool));
    return emlsr_enabled;
}

// source line 1899
unsafe extern "C" fn is_cm_hw_emlsr_capable(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return policy_mgr_is_hw_emlsr_capable(psoc);
}

// source line 1936
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_bss_mlo_type(mut psoc: *mut wlan_objmgr_psoc, mut entry: *mut scan_cache_entry, mut scan_list: *mut qdf_list_s) -> u32 {
    let mut mlo_link_num: u8 = 0 as u8;
    let mut i: u8 = 0 as u8;
    let mut freq_entry: u32 = 0 as u32;
    let mut freq: [u32; 3] = core::mem::zeroed::<[u32; 3]>();
    let mut entry_partner: [*mut scan_cache_entry; 3] = core::mem::zeroed::<[*mut scan_cache_entry; 3]>();
    let mut multi_link: bool = ((0 as i32)) != 0;
    let mut ml_ie: *mut u8 = ((*(entry)).ie_list).multi_link_bv;
    let mut eml_cap_found: bool = ((0 as i32)) != 0;
    let mut emlsr_supp: bool = ((0 as i32)) != 0;
    let mut eml_cap: u16 = 0 as u16;
    let mut ml_ie_len: u64 = 0 as u64;
    let mut is_hw_emlsr_cap: bool = ((0 as i32)) != 0;
    mlo_link_num = cm_get_sta_mlo_conn_max_num(psoc);
    if (!(!(ml_ie).is_null())) {
        return (((4 as i32)) as u32);
    }
    if (((!((((*(entry)).ml_info).num_links) != 0))) || (((((mlo_link_num) as i32)) == ((1 as i32))))) {
        return (0 as u32);
    }
    is_hw_emlsr_cap = is_cm_hw_emlsr_capable(psoc);
    if is_hw_emlsr_cap {
        ml_ie_len = (((((*(ml_ie).wrapping_offset(((1 as i32)) as isize))) as u64)).wrapping_add((2u64)));
        util_get_bvmlie_eml_cap(ml_ie, ml_ie_len, (((&raw mut (eml_cap_found))) as *mut bool), (((&raw mut (eml_cap))) as *mut u16));
        if eml_cap_found {
            emlsr_supp = (((((eml_cap) as i32)) & ((1 as i32)))) != 0;
        }
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((((*(entry)).ml_info).num_links) as i32)))) { break '__kf_loop_1; }
            if (!(((*((((&raw mut ((*(entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset((i) as isize))).is_valid_link)) {
                continue '__kf_loop_1;
            }
            freq_entry = ((*(entry)).channel).chan_freq;
            (*((((&raw mut (freq))) as *mut u32)).wrapping_offset((i) as isize)) = ((((*((((&raw mut ((*(entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset((i) as isize))).freq) as u32);
            (*((((&raw mut (entry_partner))) as *mut *mut scan_cache_entry)).wrapping_offset((i) as isize)) = cm_get_entry(scan_list, (((&raw mut ((*((((&raw mut ((*(entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset((i) as isize))).link_addr)) as *mut qdf_mac_addr), (((&raw mut ((*(entry)).ml_info).mld_mac_addr)) as *mut qdf_mac_addr));
            if !((*((((&raw mut (entry_partner))) as *mut *mut scan_cache_entry)).wrapping_offset((i) as isize))).is_null() {
                (*((((&raw mut (freq))) as *mut u32)).wrapping_offset((i) as isize)) = ((*((*((((&raw mut (entry_partner))) as *mut *mut scan_cache_entry)).wrapping_offset((i) as isize)))).channel).chan_freq;
            }
            if is_freq_dbs_or_sbs(psoc, (*((((&raw mut (freq))) as *mut u32)).wrapping_offset((i) as isize)), freq_entry) {
                return (((3 as i32)) as u32);
            } else {
                if (((*((((&raw mut (freq))) as *mut u32)).wrapping_offset((i) as isize))) == (freq_entry)) {
                    __qdf_trace_noop((((104 as i32)) as u32), ((b"Partner %pM freq %d same as assoc freq, invalid it\0".as_ptr()) as *const u8), (((&raw mut (((*((((&raw mut ((*(entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset((i) as isize))).link_addr).bytes)) as *mut u8), (*((((&raw mut (freq))) as *mut u32)).wrapping_offset((i) as isize)));
                    ((*((((&raw mut ((*(entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset((i) as isize))).is_valid_link = ((0 as i32)) != 0;
                } else {
                    multi_link = ((1 as i32)) != 0;
                }
            }
        }
    }
    if (((((multi_link) as i32)) != 0) && ((((emlsr_supp) as i32)) != 0)) {
        return (((2 as i32)) as u32);
    } else {
        if multi_link {
            return (((1 as i32)) as u32);
        }
    }
    return (0 as u32);
}

// source line 2014
unsafe extern "C" fn cm_get_mlo_congestion_score(mut bw1: u16, mut bw2: u16, mut congestion_score1: u32, mut congestion_score2: u32, mut score_params: *mut scoring_cfg) -> u32 {
    let mut congestion_best: u32 = 0 as u32;
    let mut congestion_worst: u32 = 0 as u32;
    let mut congestion_weight: u32 = ((((*(score_params)).weight_config).channel_congestion_weightage) as u32);
    if ((congestion_score1) > (congestion_score2)) {
        congestion_best = congestion_score1;
        congestion_worst = { let __a: u32 = ((congestion_score2).wrapping_mul(((bw1) as u32))); let __b: u32 = ((((((bw1) as i32)).wrapping_add(((bw2) as i32)))) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    } else {
        if ((congestion_score1) < (congestion_score2)) {
            congestion_best = congestion_score2;
            congestion_worst = { let __a: u32 = ((congestion_score1).wrapping_mul(((bw2) as u32))); let __b: u32 = ((((((bw1) as i32)).wrapping_add(((bw2) as i32)))) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        } else {
            congestion_best = congestion_score1;
            congestion_worst = { let __a: u32 = congestion_score2; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        }
    }
    congestion_best = { let __a: u32 = ((congestion_best).wrapping_mul((((80 as i32)) as u32))); let __b: u32 = (((100 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    congestion_worst = { let __a: u32 = ((congestion_worst).wrapping_mul((((80 as i32)) as u32))); let __b: u32 = (((100 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    congestion_worst = (if ((congestion_worst) < ((((((20 as i32)) as u32)).wrapping_mul(congestion_weight)))) { congestion_worst } else { (((((20 as i32)) as u32)).wrapping_mul(congestion_weight)) });
    return ((congestion_best).wrapping_add(congestion_worst));
}

// source line 2055
unsafe extern "C" fn cm_estimate_rssi(mut rssi_entry: i8, mut freq_entry: u32, mut freq_partner: u32) -> i8 {
    if wlan_reg_is_24ghz_ch_freq(freq_entry) {
        if wlan_reg_is_5ghz_ch_freq(freq_partner) {
            return ((((((rssi_entry) as i32)).wrapping_sub((7 as i32)))) as i8);
        } else {
            if wlan_reg_is_6ghz_chan_freq(((freq_partner) as u16)) {
                return ((((((rssi_entry) as i32)).wrapping_sub((8 as i32)))) as i8);
            }
        }
    } else {
        if wlan_reg_is_5ghz_ch_freq(freq_entry) {
            if wlan_reg_is_24ghz_ch_freq(freq_partner) {
                return ((((((rssi_entry) as i32)).wrapping_add((7 as i32)))) as i8);
            } else {
                if wlan_reg_is_6ghz_chan_freq(((freq_partner) as u16)) {
                    return ((((((rssi_entry) as i32)).wrapping_sub((1 as i32)))) as i8);
                }
            }
        } else {
            if wlan_reg_is_6ghz_chan_freq(((freq_entry) as u16)) {
                if wlan_reg_is_24ghz_ch_freq(freq_partner) {
                    return ((((((rssi_entry) as i32)).wrapping_add((8 as i32)))) as i8);
                } else {
                    if wlan_reg_is_5ghz_ch_freq(freq_partner) {
                        return ((((((rssi_entry) as i32)).wrapping_add((1 as i32)))) as i8);
                    }
                }
            }
        }
    }
    return rssi_entry;
}

// source line 2104
unsafe extern "C" fn cm_calculate_mlo_bss_score(mut psoc: *mut wlan_objmgr_psoc, mut pdev: *mut wlan_objmgr_pdev, mut entry: *mut scan_cache_entry, mut score_params: *mut scoring_cfg, mut phy_config: *mut psoc_phy_config, mut scan_list: *mut qdf_list_s, mut rssi_prorated_pct: *mut u8, mut pcl_chan_weight: i32) -> i32 {
    let mut entry_partner: [*mut scan_cache_entry; 3] = core::mem::zeroed::<[*mut scan_cache_entry; 3]>();
    let mut rssi: [i32; 3] = core::mem::zeroed::<[i32; 3]>();
    let mut rssi_mlo: [u32; 3] = core::mem::zeroed::<[u32; 3]>();
    let mut rssi_score: [u32; 3] = core::mem::zeroed::<[u32; 3]>();
    let mut prorated_pct: [u16; 3] = core::mem::zeroed::<[u16; 3]>();
    let mut freq: [u32; 3] = core::mem::zeroed::<[u32; 3]>();
    let mut ch_width: [u16; 3] = core::mem::zeroed::<[u16; 3]>();
    let mut bandwidth_score: [u32; 3] = core::mem::zeroed::<[u32; 3]>();
    let mut congestion_pct: [u32; 3] = core::mem::zeroed::<[u32; 3]>();
    let mut congestion_score: [u32; 3] = core::mem::zeroed::<[u32; 3]>();
    let mut cong_total_score: [u32; 3] = core::mem::zeroed::<[u32; 3]>();
    let mut total_score: [u32; 3] = core::mem::zeroed::<[u32; 3]>();
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    let mut chan_width: u16 = 0 as u16;
    let mut best_total_score: u32 = (0 as u32);
    let mut best_partner_index: u8 = (0 as u8);
    let mut cong_pct: u32 = (0 as u32);
    let mut cong_score: u32 = (0 as u32);
    let mut freq_entry: u32 = 0 as u32;
    let mut weight_config: *mut weight_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut weight_cfg);
    let mut link: *mut partner_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut partner_link_info);
    let mut rssi_bad_zone: bool = false;
    let mut eht_capab: bool = false;
    let mut tmp_link_info: partner_link_info = core::mem::zeroed::<partner_link_info>();
    let mut tmp_total_score: u32 = (0 as u32);
    let mut assoc_score: u32 = (0 as u32);
    let mut link_score: [u32; 3] = { let mut __init: [u32; 3] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut is_assoc_link_best: bool = ((1 as i32)) != 0;
    let mut assoc_band_score: u32 = 0 as u32;
    let mut link_band_score: [u32; 3] = { let mut __init: [u32; 3] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut total_band_score: [u32; 3] = { let mut __init: [u32; 3] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut standby_band: [u32; 3] = { let mut __init: [u32; 3] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut slp_percentage: [u8; 3] = { let mut __init: [u8; 3] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut mlo_vdev_num: u8 = (((2 as i32)) as u8);
    let mut num_partner_links: u8 = (0 as u8);
    wlan_psoc_mlme_get_11be_capab(psoc, (((&raw mut (eht_capab))) as *mut bool));
    if (!(eht_capab)) {
        return (0 as i32);
    }
    num_partner_links = (((if (((3 as i32)) < (((((*(entry)).ml_info).num_links) as i32))) { (3 as i32) } else { ((((*(entry)).ml_info).num_links) as i32) })) as u8);
    weight_config = (((&raw mut (*(score_params)).weight_config)) as *mut weight_cfg);
    freq_entry = ((*(entry)).channel).chan_freq;
    chan_width = cm_get_ch_width(entry, phy_config);
    cong_score = ((cm_calculate_congestion_score(entry, score_params, (((&raw mut (cong_pct))) as *mut u32), ((0 as i32)) != 0)) as u32);
    assoc_score = ((cm_calculate_bss_score(psoc, pdev, entry, pcl_chan_weight, (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr), scan_list, (((3 as u64)) as u8))) as u32);
    ((*(entry)).ml_info).link_score = ((assoc_score) as u16);
    assoc_band_score = ((cm_get_band_score(((*(entry)).channel).chan_freq, score_params)) as u32);
    link = (((((((&raw mut ((*(entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset(((0 as i32)) as isize))) as *mut partner_link_info);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((num_partner_links) as i32)))) { break '__kf_loop_1; }
            if (!(((*(link).wrapping_offset((i) as isize))).is_valid_link)) {
                continue '__kf_loop_1;
            }
            (*((((&raw mut (entry_partner))) as *mut *mut scan_cache_entry)).wrapping_offset((i) as isize)) = cm_get_entry(scan_list, (((&raw mut ((*(link).wrapping_offset((i) as isize))).link_addr)) as *mut qdf_mac_addr), (((&raw mut ((*(entry)).ml_info).mld_mac_addr)) as *mut qdf_mac_addr));
            if !((*((((&raw mut (entry_partner))) as *mut *mut scan_cache_entry)).wrapping_offset((i) as isize))).is_null() {
                (*((((&raw mut (freq))) as *mut u32)).wrapping_offset((i) as isize)) = ((*((*((((&raw mut (entry_partner))) as *mut *mut scan_cache_entry)).wrapping_offset((i) as isize)))).channel).chan_freq;
            } else {
                (*((((&raw mut (freq))) as *mut u32)).wrapping_offset((i) as isize)) = ((((*(link).wrapping_offset((i) as isize))).freq) as u32);
            }
            if (!(is_freq_dbs_or_sbs(psoc, (*((((&raw mut (freq))) as *mut u32)).wrapping_offset((i) as isize)), freq_entry))) {
                __qdf_trace_noop((((104 as i32)) as u32), ((b"freq %d and %d can't be MLMR\0".as_ptr()) as *const u8), (*((((&raw mut (freq))) as *mut u32)).wrapping_offset((i) as isize)), freq_entry);
                continue '__kf_loop_1;
            }
            if !((*((((&raw mut (entry_partner))) as *mut *mut scan_cache_entry)).wrapping_offset((i) as isize))).is_null() {
                (*((((&raw mut (link_score))) as *mut u32)).wrapping_offset((i) as isize)) = ((cm_calculate_bss_score(psoc, pdev, (*((((&raw mut (entry_partner))) as *mut *mut scan_cache_entry)).wrapping_offset((i) as isize)), pcl_chan_weight, (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr), scan_list, (((1 as u64)) as u8))) as u32);
                ((*((*((((&raw mut (entry_partner))) as *mut *mut scan_cache_entry)).wrapping_offset((i) as isize)))).ml_info).link_score = (((*((((&raw mut (link_score))) as *mut u32)).wrapping_offset((i) as isize))) as u16);
                (*((((&raw mut (rssi))) as *mut i32)).wrapping_offset((i) as isize)) = (((*((*((((&raw mut (entry_partner))) as *mut *mut scan_cache_entry)).wrapping_offset((i) as isize)))).rssi_raw) as i32);
                (*((((&raw mut (ch_width))) as *mut u16)).wrapping_offset((i) as isize)) = cm_get_ch_width((*((((&raw mut (entry_partner))) as *mut *mut scan_cache_entry)).wrapping_offset((i) as isize)), phy_config);
            } else {
                (*((((&raw mut (rssi))) as *mut i32)).wrapping_offset((i) as isize)) = ((cm_estimate_rssi((*(entry)).rssi_raw, freq_entry, (*((((&raw mut (freq))) as *mut u32)).wrapping_offset((i) as isize)))) as i32);
                (*((((&raw mut (ch_width))) as *mut u16)).wrapping_offset((i) as isize)) = wlan_reg_get_op_class_width(pdev, ((*(link).wrapping_offset((i) as isize))).op_class, ((1 as i32)) != 0);
                __qdf_trace_noop((((104 as i32)) as u32), ((b"No entry for partner, estimate with rnr\0".as_ptr()) as *const u8));
            }
            (*((((&raw mut (rssi_mlo))) as *mut u32)).wrapping_offset((i) as isize)) = cm_get_mlo_rssi((*(entry)).rssi_raw, (((*((((&raw mut (rssi))) as *mut i32)).wrapping_offset((i) as isize))) as i8), chan_width, (*((((&raw mut (ch_width))) as *mut u16)).wrapping_offset((i) as isize)));
            (*((((&raw mut (rssi_score))) as *mut u32)).wrapping_offset((i) as isize)) = ((cm_calculate_rssi_score((((&raw mut (*(score_params)).rssi_score)) as *mut rssi_config_score), (((*((((&raw mut (rssi_mlo))) as *mut u32)).wrapping_offset((i) as isize))) as i32), (*(weight_config)).rssi_weightage)) as u32);
            (*((((&raw mut (prorated_pct))) as *mut u16)).wrapping_offset((i) as isize)) = ((cm_get_rssi_prorate_pct((((&raw mut (*(score_params)).rssi_score)) as *mut rssi_config_score), (((*((((&raw mut (rssi_mlo))) as *mut u32)).wrapping_offset((i) as isize))) as i32), (*(weight_config)).rssi_weightage)) as u16);
            (*((((&raw mut (bandwidth_score))) as *mut u32)).wrapping_offset((i) as isize)) = cm_get_bw_score((*(weight_config)).chan_width_weightage, ((((((chan_width) as i32)).wrapping_add((((*((((&raw mut (ch_width))) as *mut u16)).wrapping_offset((i) as isize))) as i32)))) as u16), (((*((((&raw mut (prorated_pct))) as *mut u16)).wrapping_offset((i) as isize))) as u8));
            rssi_bad_zone = (((((*((((&raw mut (prorated_pct))) as *mut u16)).wrapping_offset((i) as isize))) as i32)) < ((100 as i32)));
            (*((((&raw mut (congestion_score))) as *mut u32)).wrapping_offset((i) as isize)) = ((cm_calculate_congestion_score((*((((&raw mut (entry_partner))) as *mut *mut scan_cache_entry)).wrapping_offset((i) as isize)), score_params, (((((((&raw mut (congestion_pct))) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32), rssi_bad_zone)) as u32);
            (*((((&raw mut (cong_total_score))) as *mut u32)).wrapping_offset((i) as isize)) = cm_get_mlo_congestion_score(chan_width, (*((((&raw mut (ch_width))) as *mut u16)).wrapping_offset((i) as isize)), cong_score, (*((((&raw mut (congestion_score))) as *mut u32)).wrapping_offset((i) as isize)), score_params);
            (*((((&raw mut (link_band_score))) as *mut u32)).wrapping_offset((i) as isize)) = ((cm_get_band_score((*((((&raw mut (freq))) as *mut u32)).wrapping_offset((i) as isize)), score_params)) as u32);
            (*((((&raw mut (total_band_score))) as *mut u32)).wrapping_offset((i) as isize)) = { let __a: u32 = ((assoc_band_score).wrapping_add((*((((&raw mut (link_band_score))) as *mut u32)).wrapping_offset((i) as isize)))); let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            (*((((&raw mut (total_score))) as *mut u32)).wrapping_offset((i) as isize)) = (((((((*((((&raw mut (rssi_score))) as *mut u32)).wrapping_offset((i) as isize))).wrapping_add((*((((&raw mut (bandwidth_score))) as *mut u32)).wrapping_offset((i) as isize))))).wrapping_add((*((((&raw mut (cong_total_score))) as *mut u32)).wrapping_offset((i) as isize))))).wrapping_add((*((((&raw mut (total_band_score))) as *mut u32)).wrapping_offset((i) as isize))));
            if (((*((((&raw mut (total_score))) as *mut u32)).wrapping_offset((i) as isize))) > (best_total_score)) {
                best_total_score = (*((((&raw mut (total_score))) as *mut u32)).wrapping_offset((i) as isize));
                best_partner_index = i;
            }
            __qdf_trace_noop((((104 as i32)) as u32), ((b"ML idx %d score: freq (%d + %d) rssi %u pror %u bw %u congest %u %u %u band score: %u %u total %u\0".as_ptr()) as *const u8), ((i) as i32), freq_entry, (*((((&raw mut (freq))) as *mut u32)).wrapping_offset((i) as isize)), (*((((&raw mut (rssi_score))) as *mut u32)).wrapping_offset((i) as isize)), (((*((((&raw mut (prorated_pct))) as *mut u16)).wrapping_offset((i) as isize))) as i32), (*((((&raw mut (bandwidth_score))) as *mut u32)).wrapping_offset((i) as isize)), cong_score, (*((((&raw mut (congestion_score))) as *mut u32)).wrapping_offset((i) as isize)), (*((((&raw mut (cong_total_score))) as *mut u32)).wrapping_offset((i) as isize)), assoc_band_score, (*((((&raw mut (link_band_score))) as *mut u32)).wrapping_offset((i) as isize)), (*((((&raw mut (total_score))) as *mut u32)).wrapping_offset((i) as isize)));
        }
    }
    (*(rssi_prorated_pct)) = (((*((((&raw mut (prorated_pct))) as *mut u16)).wrapping_offset((best_partner_index) as isize))) as u8);
    {
        j = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((((j) as i32)) < (((num_partner_links) as i32)))) { break '__kf_loop_2; }
            tmp_total_score = (*((((&raw mut (total_score))) as *mut u32)).wrapping_offset((j) as isize));
            best_partner_index = j;
            {
                i = ((((((j) as i32)).wrapping_add((1 as i32)))) as u8);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < (((num_partner_links) as i32)))) { break '__kf_loop_3; }
                    if ((tmp_total_score) < ((*((((&raw mut (total_score))) as *mut u32)).wrapping_offset((i) as isize)))) {
                        tmp_total_score = (*((((&raw mut (total_score))) as *mut u32)).wrapping_offset((i) as isize));
                        best_partner_index = i;
                    }
                }
            }
            if ((((best_partner_index) as i32)) != (((j) as i32))) {
                tmp_link_info = (*((((&raw mut ((*(entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset((j) as isize));
                (*((((&raw mut ((*(entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset((j) as isize)) = (*((((&raw mut ((*(entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset((best_partner_index) as isize));
                (*((((&raw mut ((*(entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset((best_partner_index) as isize)) = tmp_link_info;
                (*((((&raw mut (total_score))) as *mut u32)).wrapping_offset((best_partner_index) as isize)) = (*((((&raw mut (total_score))) as *mut u32)).wrapping_offset((j) as isize));
            }
            (*((((&raw mut (total_score))) as *mut u32)).wrapping_offset((j) as isize)) = (0 as u32);
        }
    }
    {
        i = (0 as u8);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((num_partner_links) as i32)))) { break '__kf_loop_4; }
            if (((*((((&raw mut (link_score))) as *mut u32)).wrapping_offset((i) as isize))) > (assoc_score)) {
                is_assoc_link_best = ((0 as i32)) != 0;
                break '__kf_loop_4;
            }
        }
    }
    if is_assoc_link_best {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"assoc link (freq %d) is best, boost %d\0".as_ptr()) as *const u8), freq_entry, (20 as i32));
        { let __old = best_total_score; let __nv = __old.wrapping_add((((20 as i32)) as u32)); best_total_score = __nv; __nv };
    }
    ((*(entry)).ml_info).ml_bss_score = ((best_total_score) as u16);
    {
        i = (((1 as i32)) as u8);
        let mut __kf_first_5: bool = true;
        '__kf_loop_5: loop {
            if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((((mlo_vdev_num) as i32)).wrapping_sub((1 as i32)))))) { break '__kf_loop_5; }
            (*((((&raw mut (standby_band))) as *mut u32)).wrapping_offset((i) as isize)) = wlan_reg_freq_to_band(((((*((((&raw mut ((*(entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset((i) as isize))).freq) as u32));
            if is_freq_dbs_or_sbs(psoc, ((((*((((&raw mut ((*(entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset((i) as isize))).freq) as u32), ((*(entry)).channel).chan_freq) {
                { let __lp = ((((((&raw mut (slp_percentage))) as *mut u8)).wrapping_offset((i) as isize))) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_add((((10 as i32)) as u8)); *__lp = __nv; __nv };
            } else {
                if (((((*((((&raw mut (standby_band))) as *mut u32)).wrapping_offset((i) as isize))) > ((0 as u32)))) && ((((is_cm_emlsr_mode_enabled(psoc)) as i32)) != 0)) {
                    { let __lp = ((((((&raw mut (slp_percentage))) as *mut u8)).wrapping_offset((i) as isize))) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_add((((5 as i32)) as u8)); *__lp = __nv; __nv };
                }
            }
            if is_freq_dbs_or_sbs(psoc, ((((*((((&raw mut ((*(entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset((i) as isize))).freq) as u32), ((((*((((&raw mut ((*(entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset(((0 as i32)) as isize))).freq) as u32)) {
                { let __lp = ((((((&raw mut (slp_percentage))) as *mut u8)).wrapping_offset((i) as isize))) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_add((((10 as i32)) as u8)); *__lp = __nv; __nv };
            } else {
                if (((((*((((&raw mut (standby_band))) as *mut u32)).wrapping_offset((i) as isize))) > ((0 as u32)))) && ((((is_cm_emlsr_mode_enabled(psoc)) as i32)) != 0)) {
                    { let __lp = ((((((&raw mut (slp_percentage))) as *mut u8)).wrapping_offset((i) as isize))) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_add((((5 as i32)) as u8)); *__lp = __nv; __nv };
                }
            }
            (*((((&raw mut (total_score))) as *mut u32)).wrapping_offset((i) as isize)) = (((((*((((&raw mut (slp_percentage))) as *mut u8)).wrapping_offset((i) as isize))) as u32)).wrapping_mul((*((((&raw mut (link_score))) as *mut u32)).wrapping_offset((i) as isize))));
        }
    }
    {
        j = (((1 as i32)) as u8);
        let mut __kf_first_6: bool = true;
        '__kf_loop_6: loop {
            if __kf_first_6 { __kf_first_6 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((((j) as i32)) < (((((mlo_vdev_num) as i32)).wrapping_sub((1 as i32)))))) { break '__kf_loop_6; }
            tmp_total_score = (*((((&raw mut (total_score))) as *mut u32)).wrapping_offset((j) as isize));
            best_partner_index = j;
            {
                i = ((((((j) as i32)).wrapping_add((1 as i32)))) as u8);
                let mut __kf_first_7: bool = true;
                '__kf_loop_7: loop {
                    if __kf_first_7 { __kf_first_7 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < (((num_partner_links) as i32)))) { break '__kf_loop_7; }
                    if ((tmp_total_score) < ((*((((&raw mut (total_score))) as *mut u32)).wrapping_offset((i) as isize)))) {
                        tmp_total_score = (*((((&raw mut (total_score))) as *mut u32)).wrapping_offset((i) as isize));
                        best_partner_index = i;
                    }
                }
            }
            if ((((best_partner_index) as i32)) != (((j) as i32))) {
                tmp_link_info = (*((((&raw mut ((*(entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset((j) as isize));
                (*((((&raw mut ((*(entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset((j) as isize)) = (*((((&raw mut ((*(entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset((best_partner_index) as isize));
                (*((((&raw mut ((*(entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset((best_partner_index) as isize)) = tmp_link_info;
                (*((((&raw mut (total_score))) as *mut u32)).wrapping_offset((best_partner_index) as isize)) = (*((((&raw mut (total_score))) as *mut u32)).wrapping_offset((j) as isize));
            }
            (*((((&raw mut (total_score))) as *mut u32)).wrapping_offset((j) as isize)) = (0 as u32);
        }
    }
    {
        j = (((1 as i32)) as u8);
        let mut __kf_first_8: bool = true;
        '__kf_loop_8: loop {
            if __kf_first_8 { __kf_first_8 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((((((j) as i32)) < (((((mlo_vdev_num) as i32)).wrapping_sub((1 as i32)))))) && (((((j) as i32)) < ((5 as i32)))))) { break '__kf_loop_8; }
            { let __old = best_total_score; let __nv = __old.wrapping_add((*((((&raw mut (total_score))) as *mut u32)).wrapping_offset((j) as isize))); best_total_score = __nv; __nv };
        }
    }
    if ((((num_partner_links) as i32)) <= (((mlo_vdev_num) as i32))) {
        return ((best_total_score) as i32);
    }
    {
        i = ((((((mlo_vdev_num) as i32)).wrapping_sub((1 as i32)))) as u8);
        let mut __kf_first_9: bool = true;
        '__kf_loop_9: loop {
            if __kf_first_9 { __kf_first_9 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((num_partner_links) as i32)))) { break '__kf_loop_9; }
            (*((((&raw mut (standby_band))) as *mut u32)).wrapping_offset((i) as isize)) = wlan_reg_freq_to_band(((((*((((&raw mut ((*(entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset((i) as isize))).freq) as u32));
            if is_freq_dbs_or_sbs(psoc, ((((*((((&raw mut ((*(entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset((i) as isize))).freq) as u32), ((*(entry)).channel).chan_freq) {
                { let __lp = ((((((&raw mut (slp_percentage))) as *mut u8)).wrapping_offset((i) as isize))) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_add((((10 as i32)) as u8)); *__lp = __nv; __nv };
            } else {
                if (((((*((((&raw mut (standby_band))) as *mut u32)).wrapping_offset((i) as isize))) > ((0 as u32)))) && ((((is_cm_emlsr_mode_enabled(psoc)) as i32)) != 0)) {
                    { let __lp = ((((((&raw mut (slp_percentage))) as *mut u8)).wrapping_offset((i) as isize))) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_add((((5 as i32)) as u8)); *__lp = __nv; __nv };
                }
            }
            if is_freq_dbs_or_sbs(psoc, ((((*((((&raw mut ((*(entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset((i) as isize))).freq) as u32), ((((*((((&raw mut ((*(entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset(((0 as i32)) as isize))).freq) as u32)) {
                { let __lp = ((((((&raw mut (slp_percentage))) as *mut u8)).wrapping_offset((i) as isize))) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_add((((10 as i32)) as u8)); *__lp = __nv; __nv };
            } else {
                if (((((*((((&raw mut (standby_band))) as *mut u32)).wrapping_offset((i) as isize))) > ((0 as u32)))) && ((((is_cm_emlsr_mode_enabled(psoc)) as i32)) != 0)) {
                    { let __lp = ((((((&raw mut (slp_percentage))) as *mut u8)).wrapping_offset((i) as isize))) as *mut u8; let __old = *__lp; let __nv = __old.wrapping_add((((5 as i32)) as u8)); *__lp = __nv; __nv };
                }
            }
            (*((((&raw mut (total_score))) as *mut u32)).wrapping_offset((i) as isize)) = (((((*((((&raw mut (slp_percentage))) as *mut u8)).wrapping_offset((i) as isize))) as u32)).wrapping_mul((*((((&raw mut (link_score))) as *mut u32)).wrapping_offset((i) as isize))));
        }
    }
    {
        j = ((((((mlo_vdev_num) as i32)).wrapping_sub((1 as i32)))) as u8);
        let mut __kf_first_10: bool = true;
        '__kf_loop_10: loop {
            if __kf_first_10 { __kf_first_10 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((((j) as i32)) < (((num_partner_links) as i32)))) { break '__kf_loop_10; }
            tmp_total_score = (*((((&raw mut (total_score))) as *mut u32)).wrapping_offset((j) as isize));
            best_partner_index = j;
            {
                i = ((((((j) as i32)).wrapping_add((1 as i32)))) as u8);
                let mut __kf_first_11: bool = true;
                '__kf_loop_11: loop {
                    if __kf_first_11 { __kf_first_11 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < (((num_partner_links) as i32)))) { break '__kf_loop_11; }
                    if ((tmp_total_score) < ((*((((&raw mut (total_score))) as *mut u32)).wrapping_offset((i) as isize)))) {
                        tmp_total_score = (*((((&raw mut (total_score))) as *mut u32)).wrapping_offset((i) as isize));
                        best_partner_index = i;
                    }
                }
            }
            if ((((best_partner_index) as i32)) != (((j) as i32))) {
                tmp_link_info = (*((((&raw mut ((*(entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset((j) as isize));
                (*((((&raw mut ((*(entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset((j) as isize)) = (*((((&raw mut ((*(entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset((best_partner_index) as isize));
                (*((((&raw mut ((*(entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset((best_partner_index) as isize)) = tmp_link_info;
                (*((((&raw mut (total_score))) as *mut u32)).wrapping_offset((best_partner_index) as isize)) = (*((((&raw mut (total_score))) as *mut u32)).wrapping_offset((j) as isize));
            }
            (*((((&raw mut (total_score))) as *mut u32)).wrapping_offset((j) as isize)) = (0 as u32);
        }
    }
    return ((best_total_score) as i32);
}

// source line 2400
unsafe extern "C" fn cm_sort_vendor_algo_mlo_bss_entry(mut psoc: *mut wlan_objmgr_psoc, mut entry: *mut scan_cache_entry, mut phy_config: *mut psoc_phy_config, mut scan_list: *mut qdf_list_s, mut bss_mlo_type: u32) {
    let mut entry_partner: [*mut scan_cache_entry; 3] = core::mem::zeroed::<[*mut scan_cache_entry; 3]>();
    let mut freq: [u32; 3] = { let mut __init: [u32; 3] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut etp_score: [u32; 3] = { let mut __init: [u32; 3] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut total_score: [u32; 3] = { let mut __init: [u32; 3] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
    let mut i: i8 = 0 as i8;
    let mut j: i8 = 0 as i8;
    let mut best_total_score: u32 = (0 as u32);
    let mut best_partner_index: u8 = (0 as u8);
    let mut freq_entry: u32 = 0 as u32;
    let mut link: *mut partner_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut partner_link_info);
    let mut eht_capab: bool = false;
    let mut tmp_link_info: partner_link_info = core::mem::zeroed::<partner_link_info>();
    let mut tmp_total_score: u32 = (0 as u32);
    let mut mlo_support_link_num: u8 = 0 as u8;
    let mut atleast_one_link_scored: bool = ((0 as i32)) != 0;
    let mut intf_array: [bool; 3] = { let mut __init: [bool; 3] = core::mem::zeroed();
__init[0] = ((0 as i32)) != 0;
__init };
    wlan_psoc_mlme_get_11be_capab(psoc, (((&raw mut (eht_capab))) as *mut bool));
    if (!(eht_capab)) {
        return;
    }
    mlo_support_link_num = wlan_mlme_get_sta_mlo_conn_max_num(psoc);
    link = (((((((&raw mut ((*(entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset(((0 as i32)) as isize))) as *mut partner_link_info);
    freq_entry = ((*(entry)).channel).chan_freq;
    {
        i = (0 as i8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((((*(entry)).ml_info).num_links) as i32)))) { break '__kf_loop_1; }
            if (!(((*(link).wrapping_offset((i) as isize))).is_valid_link)) {
                continue '__kf_loop_1;
            }
            (*((((&raw mut (entry_partner))) as *mut *mut scan_cache_entry)).wrapping_offset((i) as isize)) = cm_get_entry(scan_list, (((&raw mut ((*(link).wrapping_offset((i) as isize))).link_addr)) as *mut qdf_mac_addr), (((&raw mut ((*(entry)).ml_info).mld_mac_addr)) as *mut qdf_mac_addr));
            if !((*((((&raw mut (entry_partner))) as *mut *mut scan_cache_entry)).wrapping_offset((i) as isize))).is_null() {
                (*((((&raw mut (freq))) as *mut u32)).wrapping_offset((i) as isize)) = ((*((*((((&raw mut (entry_partner))) as *mut *mut scan_cache_entry)).wrapping_offset((i) as isize)))).channel).chan_freq;
            } else {
                (*((((&raw mut (freq))) as *mut u32)).wrapping_offset((i) as isize)) = ((((*(link).wrapping_offset((i) as isize))).freq) as u32);
            }
            if policy_mgr_2_freq_always_on_same_mac(psoc, (*((((&raw mut (freq))) as *mut u32)).wrapping_offset((i) as isize)), freq_entry) {
                (*((((&raw mut (total_score))) as *mut u32)).wrapping_offset((i) as isize)) = (0 as u32);
                if (!(wlan_mlme_is_5gl_5gh_mlsr_supported(psoc))) {
                    __qdf_trace_noop((((104 as i32)) as u32), ((b"Partner(%pM freq %d): assoc freq %d can't be MLMR\0".as_ptr()) as *const u8), (((&raw mut (((*(link).wrapping_offset((i) as isize))).link_addr).bytes)) as *mut u8), (*((((&raw mut (freq))) as *mut u32)).wrapping_offset((i) as isize)), freq_entry);
                    if ((((((mlo_support_link_num) as i32)) <= ((2 as i32)))) || (((((((*(entry)).ml_info).num_links) as i32)) < ((2 as i32))))) {
                        ((*(link).wrapping_offset((i) as isize))).is_valid_link = ((0 as i32)) != 0;
                    }
                }
                continue '__kf_loop_1;
            }
            if (!(!((*((((&raw mut (entry_partner))) as *mut *mut scan_cache_entry)).wrapping_offset((i) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            (*((((&raw mut (etp_score))) as *mut u32)).wrapping_offset((i) as isize)) = cm_calculate_etp_score(psoc, (*((((&raw mut (entry_partner))) as *mut *mut scan_cache_entry)).wrapping_offset((i) as isize)), phy_config, bss_mlo_type, (0 as u8));
            atleast_one_link_scored = ((1 as i32)) != 0;
            (*((((&raw mut (total_score))) as *mut u32)).wrapping_offset((i) as isize)) = (*((((&raw mut (etp_score))) as *mut u32)).wrapping_offset((i) as isize));
            if (((*((((&raw mut (total_score))) as *mut u32)).wrapping_offset((i) as isize))) > (best_total_score)) {
                best_total_score = (*((((&raw mut (total_score))) as *mut u32)).wrapping_offset((i) as isize));
                best_partner_index = ((i) as u8);
            }
        }
    }
    if (((((((*(entry)).ml_info).num_links) as i32)) != 0) && ((!(atleast_one_link_scored)))) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"None of the partners have been scored, re-order the links\0".as_ptr()) as *const u8));
        {
            i = (0 as i8);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < (((((*(entry)).ml_info).num_links) as i32)))) { break '__kf_loop_2; }
                (*((((&raw mut (intf_array))) as *mut bool)).wrapping_offset((i) as isize)) = policy_mgr_2_freq_always_on_same_mac(psoc, (*((((&raw mut (freq))) as *mut u32)).wrapping_offset((i) as isize)), freq_entry);
            }
        }
        j = ((((1 as i32)).wrapping_neg()) as i8);
        {
            i = (0 as i8);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < (((((*(entry)).ml_info).num_links) as i32)))) { break '__kf_loop_3; }
                if (!((*((((&raw mut (intf_array))) as *mut bool)).wrapping_offset((i) as isize)))) {
                    { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
                    tmp_link_info = (*((((&raw mut ((*(entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset((i) as isize));
                    (*((((&raw mut ((*(entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset((i) as isize)) = (*((((&raw mut ((*(entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset((j) as isize));
                    (*((((&raw mut ((*(entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset((j) as isize)) = tmp_link_info;
                }
            }
        }
        return;
    }
    {
        j = (0 as i8);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((((j) as i32)) < (((((*(entry)).ml_info).num_links) as i32)))) { break '__kf_loop_4; }
            tmp_total_score = (*((((&raw mut (total_score))) as *mut u32)).wrapping_offset((j) as isize));
            best_partner_index = ((j) as u8);
            {
                i = ((((((j) as i32)).wrapping_add((1 as i32)))) as i8);
                let mut __kf_first_5: bool = true;
                '__kf_loop_5: loop {
                    if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < (((((*(entry)).ml_info).num_links) as i32)))) { break '__kf_loop_5; }
                    if ((tmp_total_score) < ((*((((&raw mut (total_score))) as *mut u32)).wrapping_offset((i) as isize)))) {
                        tmp_total_score = (*((((&raw mut (total_score))) as *mut u32)).wrapping_offset((i) as isize));
                        best_partner_index = ((i) as u8);
                    }
                }
            }
            if ((((best_partner_index) as i32)) != (((j) as i32))) {
                tmp_link_info = (*((((&raw mut ((*(entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset((j) as isize));
                (*((((&raw mut ((*(entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset((j) as isize)) = (*((((&raw mut ((*(entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset((best_partner_index) as isize));
                (*((((&raw mut ((*(entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset((best_partner_index) as isize)) = tmp_link_info;
                (*((((&raw mut (total_score))) as *mut u32)).wrapping_offset((best_partner_index) as isize)) = (*((((&raw mut (total_score))) as *mut u32)).wrapping_offset((j) as isize));
            }
            (*((((&raw mut (total_score))) as *mut u32)).wrapping_offset((j) as isize)) = (0 as u32);
        }
    }
}

// source line 2531
unsafe extern "C" fn cm_validate_t2lm_scan_entry(mut entry: *mut scan_cache_entry) -> u32 {
    let mut status: u32 = (0 as u32);
    if (((!(!(((*(entry)).ie_list).multi_link_bv).is_null()))) || ((!(!((*((((&raw mut ((*(entry)).ie_list).t2lm)) as *mut *mut u8)).wrapping_offset(((0 as i32)) as isize))).is_null())))) {
        return status;
    }
    status = wlan_t2lm_validate_candidate(entry);
    return status;
}

// source line 2551
unsafe extern "C" fn cm_check_and_update_bssid_hint_entry_bss_score(mut entry: *mut scan_cache_entry, mut score_config: *mut scoring_cfg, mut bssid_hint: *mut qdf_mac_addr, mut ml_flag: u8) -> bool {
    if (!((scoring_cfg::__bf_get_is_bssid_hint_priority(((score_config) as *const scoring_cfg))) != 0)) {
        return ((0 as i32)) != 0;
    }
    if (((!(!(bssid_hint).is_null()))) || ((!(qdf_is_macaddr_equal(((bssid_hint) as *const qdf_mac_addr), (((((&raw mut (*(entry)).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)))))) {
        return ((0 as i32)) != 0;
    }
    (*(entry)).bss_score = (((*(entry)).bss_score).wrapping_add((((20000 as i32)) as u32)));
    __qdf_trace_noop((((104 as i32)) as u32), ((b"%s(%pM freq %d): rssi %d BSSID hint given, give max score %d\0".as_ptr()) as *const u8), (if (((((ml_flag) as u64)) & ((2 as u64)))) != 0 { ((b"Candidate\0".as_ptr()) as *mut u8) } else { ((b"Partner\0".as_ptr()) as *mut u8) }), (((&raw mut ((*(entry)).bssid).bytes)) as *mut u8), ((*(entry)).channel).chan_freq, (((*(entry)).rssi_raw) as i32), (*(entry)).bss_score);
    return ((1 as i32)) != 0;
}

// source line 2583
unsafe extern "C" fn cm_vendor_specific_boost(mut psoc: *mut wlan_objmgr_psoc, mut entry: *mut scan_cache_entry, mut bss_mlo_type: u32) {
    let mut per_link_boost: i32 = 0 as i32;
    let mut score: i32 = (((*(entry)).bss_score) as i32);
    if (!(!(((*(entry)).ie_list).multi_link_bv).is_null())) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"%pMentry with mlo type %d\0".as_ptr()) as *const u8), (((&raw mut ((*(entry)).bssid).bytes)) as *mut u8), bss_mlo_type);
        return;
    }
    match ((bss_mlo_type) as i128) {
        3 => '__kf_sw_1: {
            per_link_boost = { let __a: i32 = ((score).wrapping_mul((15 as i32))); let __b: i32 = (100 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            per_link_boost = { let __a: i32 = ((score).wrapping_mul((13 as i32))); let __b: i32 = (100 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            per_link_boost = { let __a: i32 = ((score).wrapping_mul((10 as i32))); let __b: i32 = (100 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            per_link_boost = { let __a: i32 = ((score).wrapping_mul((5 as i32))); let __b: i32 = (100 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
        },
    }
    if ((((((*(entry)).ml_info).num_links) as i32)) >= ((1 as i32))) {
        { let __lp = ((&raw mut (*(entry)).bss_score)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((per_link_boost).wrapping_mul(((((*(entry)).ml_info).num_links) as i32)))) as u32)); *__lp = __nv; __nv };
    } else {
        { let __lp = ((&raw mut (*(entry)).bss_score)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((per_link_boost) as u32)); *__lp = __nv; __nv };
    }
}

// source line 2633
unsafe extern "C" fn cm_mlo_score_boost(mut weight_config: *mut weight_cfg, mut entry: *mut scan_cache_entry, mut mlo_type: u32) {
    let mut boost_pct: u32 = (0 as u32);
    if ((mlo_type) >= ((((4 as i32)) as u32))) {
        return;
    }
    if ((mlo_type) != ((0 as u32))) {
        boost_pct = (((10 as i32)) as u32);
    }
    { let __old = boost_pct; let __nv = __old.wrapping_add((((((*(weight_config)).mlo_weightage) >> (((((((8 as i32)) as u32)).wrapping_mul(mlo_type))) as u32))) & ((((255 as i32)) as u32)))); boost_pct = __nv; __nv };
    (*(entry)).bss_score = (({ let __a: u32 = (((*(entry)).bss_score).wrapping_mul(boost_pct)); let __b: u32 = (((100 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((*(entry)).bss_score));
}

// source line 2677
unsafe extern "C" fn cm_skip_mlo_score(mut psoc: *mut wlan_objmgr_psoc, mut entry: *mut scan_cache_entry, mut ml_flag: u8, mut bss_mlo_type: u32) -> bool {
    if (((((((((((((((((ml_flag) as u64)) & ((1 as u64)))) != 0) || (((bss_mlo_type) == ((0 as u32)))))) || (((bss_mlo_type) == ((((1 as i32)) as u32)))))) || (((bss_mlo_type) == ((((2 as i32)) as u32)))))) || (((bss_mlo_type) == ((((4 as i32)) as u32)))))) || ((!(wlan_cm_is_eht_allowed_for_current_security(psoc, entry, ((0 as i32)) != 0)))))) || ((((((((ml_flag) as u64)) & ((2 as u64)))) != 0) && ((((0 as u32)) != (cm_validate_t2lm_scan_entry(entry))))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 2710
unsafe extern "C" fn cm_calculate_bss_score(mut psoc: *mut wlan_objmgr_psoc, mut pdev: *mut wlan_objmgr_pdev, mut entry: *mut scan_cache_entry, mut pcl_chan_weight: i32, mut bssid_hint: *mut qdf_mac_addr, mut scan_list: *mut qdf_list_s, mut ml_flag: u8) -> i32 {
    let mut score: i32 = (0 as i32);
    let mut rssi_score: i32 = (0 as i32);
    let mut pcl_score: i32 = (0 as i32);
    let mut ht_score: i32 = (0 as i32);
    let mut vht_score: i32 = (0 as i32);
    let mut he_score: i32 = (0 as i32);
    let mut bandwidth_score: i32 = (0 as i32);
    let mut beamformee_score: i32 = (0 as i32);
    let mut band_score: i32 = (0 as i32);
    let mut nss_score: i32 = (0 as i32);
    let mut security_score: i32 = (0 as i32);
    let mut congestion_score: i32 = (0 as i32);
    let mut congestion_pct: i32 = (0 as i32);
    let mut oce_wan_score: i32 = (0 as i32);
    let mut oce_ap_tx_pwr_score: u8 = (0 as u8);
    let mut oce_subnet_id_score: u8 = (0 as u8);
    let mut sae_pk_score: u32 = (0 as u32);
    let mut oce_subnet_id_present: bool = ((0 as i32)) != 0;
    let mut sae_pk_cap_present: bool = ((0 as i32)) != 0;
    let mut ap_tx_pwr_dbm: i8 = (0 as i8);
    let mut prorated_pcnt: u8 = (0 as u8);
    let mut is_vht: bool = ((0 as i32)) != 0;
    let mut good_rssi_threshold: i8 = 0 as i8;
    let mut rssi_pref_5g_rssi_thresh: i8 = 0 as i8;
    let mut same_bucket: bool = ((0 as i32)) != 0;
    let mut ap_su_beam_former: bool = ((0 as i32)) != 0;
    let mut vht_cap: *mut wlan_ie_vhtcaps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ie_vhtcaps);
    let mut he_cap: *mut wlan_ie_hecaps = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ie_hecaps);
    let mut score_config: *mut scoring_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scoring_cfg);
    let mut weight_config: *mut weight_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut weight_cfg);
    let mut sta_nss: u32 = 0 as u32;
    let mut mlme_psoc_obj: *mut psoc_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_mlme_obj);
    let mut phy_config: *mut psoc_phy_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_phy_config);
    let mut eht_score: u32 = 0 as u32;
    let mut bss_mlo_type: u32 = 0 as u32;
    let mut ml_score: i32 = (0 as i32);
    let mut rsno: bool = ((0 as i32)) != 0;
    mlme_psoc_obj = wlan_psoc_mlme_get_cmpt_obj(psoc);
    if (!(!(mlme_psoc_obj).is_null())) {
        return (0 as i32);
    }
    phy_config = (((&raw mut ((*(mlme_psoc_obj)).psoc_cfg).phy_config)) as *mut psoc_phy_config);
    score_config = (((&raw mut ((*(mlme_psoc_obj)).psoc_cfg).score_config)) as *mut scoring_cfg);
    weight_config = (((&raw mut (*(score_config)).weight_config)) as *mut weight_cfg);
    bss_mlo_type = cm_bss_mlo_type(psoc, entry, scan_list);
    if (scoring_cfg::__bf_get_vendor_roam_score_algorithm(((score_config) as *const scoring_cfg))) != 0 {
        score = ((cm_calculate_etp_score(psoc, entry, phy_config, bss_mlo_type, ml_flag)) as i32);
        (*(entry)).bss_score = ((score) as u32);
        if ((((bss_mlo_type) > ((0 as u32)))) && (((bss_mlo_type) < ((((4 as i32)) as u32))))) {
            cm_sort_vendor_algo_mlo_bss_entry(psoc, entry, phy_config, scan_list, bss_mlo_type);
        }
        cm_vendor_specific_boost(psoc, entry, bss_mlo_type);
        if cm_check_and_update_bssid_hint_entry_bss_score(entry, score_config, bssid_hint, ml_flag) {
            score = (20000 as i32);
        }
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Candidate score(%pM freq %d): rssi %d score %d, mlo type %d\0".as_ptr()) as *const u8), (((&raw mut ((*(entry)).bssid).bytes)) as *mut u8), ((*(entry)).channel).chan_freq, (((*(entry)).rssi_raw) as i32), (*(entry)).bss_score, bss_mlo_type);
        return score;
    }
    if cm_skip_mlo_score(psoc, entry, ml_flag, bss_mlo_type) {
        rssi_score = cm_calculate_rssi_score((((&raw mut (*(score_config)).rssi_score)) as *mut rssi_config_score), (((*(entry)).rssi_raw) as i32), (*(weight_config)).rssi_weightage);
        prorated_pcnt = ((cm_get_rssi_prorate_pct((((&raw mut (*(score_config)).rssi_score)) as *mut rssi_config_score), (((*(entry)).rssi_raw) as i32), (*(weight_config)).rssi_weightage)) as u8);
        { let __old = score; let __nv = __old.wrapping_add(rssi_score); score = __nv; __nv };
        bandwidth_score = ((cm_get_bw_score((*(weight_config)).chan_width_weightage, cm_get_ch_width(entry, phy_config), prorated_pcnt)) as i32);
        { let __old = score; let __nv = __old.wrapping_add(bandwidth_score); score = __nv; __nv };
        congestion_score = cm_calculate_congestion_score(entry, score_config, (((((&raw mut (congestion_pct))) as *mut i32)) as *mut u32), ((0 as i32)) != 0);
        { let __old = score; let __nv = __old.wrapping_add({ let __a: i32 = ((congestion_score).wrapping_mul((80 as i32))); let __b: i32 = (100 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }); score = __nv; __nv };
        band_score = cm_get_band_score(((*(entry)).channel).chan_freq, score_config);
        { let __old = score; let __nv = __old.wrapping_add(band_score); score = __nv; __nv };
    } else {
        ml_score = cm_calculate_mlo_bss_score(psoc, pdev, entry, score_config, phy_config, scan_list, (((&raw mut (prorated_pcnt))) as *mut u8), pcl_chan_weight);
        { let __old = score; let __nv = __old.wrapping_add(ml_score); score = __nv; __nv };
    }
    if cm_check_and_update_bssid_hint_entry_bss_score(entry, score_config, bssid_hint, ml_flag) {
        return (20000 as i32);
    }
    pcl_score = cm_calculate_pcl_score(psoc, pcl_chan_weight, (*(weight_config)).pcl_weightage);
    { let __old = score; let __nv = __old.wrapping_add(pcl_score); score = __nv; __nv };
    if (((((psoc_phy_config::__bf_get_ht_cap(((phy_config) as *const psoc_phy_config))) as i32)) != 0) && (((!(((*(entry)).ie_list).htcap).is_null()) || ((((wlan_reg_is_6ghz_chan_freq(((((*(entry)).channel).chan_freq) as u16))) as i32)) != 0)))) {
        ht_score = ((((prorated_pcnt) as i32)).wrapping_mul((((*(weight_config)).ht_caps_weightage) as i32)));
    }
    { let __old = score; let __nv = __old.wrapping_add(ht_score); score = __nv; __nv };
    if wlan_reg_is_24ghz_ch_freq(((*(entry)).channel).chan_freq) {
        if (psoc_phy_config::__bf_get_vht_24G_cap(((phy_config) as *const psoc_phy_config))) != 0 {
            is_vht = ((1 as i32)) != 0;
        }
    } else {
        if (psoc_phy_config::__bf_get_vht_cap(((phy_config) as *const psoc_phy_config))) != 0 {
            is_vht = ((1 as i32)) != 0;
        }
    }
    if (((((is_vht) as i32)) != 0) && (((!(((*(entry)).ie_list).vhtcap).is_null()) || ((((wlan_reg_is_6ghz_chan_freq(((((*(entry)).channel).chan_freq) as u16))) as i32)) != 0)))) {
        vht_score = ((((prorated_pcnt) as i32)).wrapping_mul((((*(weight_config)).vht_caps_weightage) as i32)));
    }
    { let __old = score; let __nv = __old.wrapping_add(vht_score); score = __nv; __nv };
    if (((((psoc_phy_config::__bf_get_he_cap(((phy_config) as *const psoc_phy_config))) as i32)) != 0) && (!(((*(entry)).ie_list).hecap).is_null())) {
        he_score = ((((prorated_pcnt) as i32)).wrapping_mul((((*(weight_config)).he_caps_weightage) as i32)));
    }
    { let __old = score; let __nv = __old.wrapping_add(he_score); score = __nv; __nv };
    good_rssi_threshold = ((((((((*(score_config)).rssi_score).good_rssi_threshold) as i32)).wrapping_mul(((1 as i32)).wrapping_neg()))) as i8);
    rssi_pref_5g_rssi_thresh = ((((((((*(score_config)).rssi_score).rssi_pref_5g_rssi_thresh) as i32)).wrapping_mul(((1 as i32)).wrapping_neg()))) as i8);
    if (((((*(entry)).rssi_raw) as i32)) < (((good_rssi_threshold) as i32))) {
        same_bucket = cm_rssi_is_same_bucket(good_rssi_threshold, (*(entry)).rssi_raw, rssi_pref_5g_rssi_thresh, ((((*(score_config)).rssi_score).bad_rssi_bucket_size) as i8));
    }
    vht_cap = ((util_scan_entry_vhtcap(entry)) as *mut wlan_ie_vhtcaps);
    he_cap = ((util_scan_entry_hecap(entry)) as *mut wlan_ie_hecaps);
    if ((!(vht_cap).is_null()) && ((((wlan_ie_vhtcaps::__bf_get_su_beam_former(((vht_cap) as *const wlan_ie_vhtcaps))) as i32)) != 0)) {
        ap_su_beam_former = ((1 as i32)) != 0;
    } else {
        if ((!(he_cap).is_null()) && (((((((((*(((((&raw mut (*(((&raw mut (*(he_cap)).he_phy_cap)) as *mut __anon_rec_ad399913380e)).phy_cap_bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)))) as i32)) >> (((7 as i32)) as u32))) & ((1 as i32)))) != 0)) {
            ap_su_beam_former = ((1 as i32)) != 0;
        } else {
            ap_su_beam_former = cm_get_su_beam_former(entry);
        }
    }
    if (((((((((((psoc_phy_config::__bf_get_beamformee_cap(((phy_config) as *const psoc_phy_config))) as i32)) != 0) && ((((is_vht) as i32)) != 0))) && ((((ap_su_beam_former) as i32)) != 0))) && ((((((*(entry)).rssi_raw) as i32)) > (((rssi_pref_5g_rssi_thresh) as i32)))))) && ((!(same_bucket)))) {
        beamformee_score = (((100 as i32)).wrapping_mul((((*(weight_config)).beamforming_cap_weightage) as i32)));
    }
    { let __old = score; let __nv = __old.wrapping_add(beamformee_score); score = __nv; __nv };
    congestion_pct = cm_get_congestion_pct(entry);
    if ((congestion_pct) < ((75 as i32))) {
        oce_wan_score = cm_calculate_oce_wan_score(entry, score_config);
        { let __old = score; let __nv = __old.wrapping_add(oce_wan_score); score = __nv; __nv };
    }
    oce_ap_tx_pwr_score = ((cm_calculate_oce_ap_tx_pwr_weightage(entry, score_config, (((&raw mut (ap_tx_pwr_dbm))) as *mut i8))) as u8);
    { let __old = score; let __nv = __old.wrapping_add(((oce_ap_tx_pwr_score) as i32)); score = __nv; __nv };
    oce_subnet_id_score = ((cm_calculate_oce_subnet_id_weightage(entry, score_config, (((&raw mut (oce_subnet_id_present))) as *mut bool))) as u8);
    { let __old = score; let __nv = __old.wrapping_add(((oce_subnet_id_score) as i32)); score = __nv; __nv };
    sae_pk_score = cm_calculate_sae_pk_ap_weightage(entry, score_config, (((&raw mut (sae_pk_cap_present))) as *mut bool));
    { let __old = score; let __nv = __old.wrapping_add(((sae_pk_score) as i32)); score = __nv; __nv };
    sta_nss = cm_get_sta_nss(psoc, ((*(entry)).channel).chan_freq, (*(phy_config)).vdev_nss_24g, (*(phy_config)).vdev_nss_5g);
    nss_score = cm_calculate_nss_score(psoc, score_config, (*(entry)).nss, prorated_pcnt, sta_nss);
    { let __old = score; let __nv = __old.wrapping_add(nss_score); score = __nv; __nv };
    security_score = cm_calculate_security_score(score_config, (*(entry)).neg_sec_info);
    { let __old = score; let __nv = __old.wrapping_add(security_score); score = __nv; __nv };
    eht_score = ((cm_calculate_eht_score(psoc, entry, score_config, phy_config, prorated_pcnt)) as u32);
    { let __old = score; let __nv = __old.wrapping_add(((eht_score) as i32)); score = __nv; __nv };
    if (!((((((ml_flag) as u64)) & ((1 as u64)))) != 0)) {
        (*(entry)).bss_score = ((score) as u32);
        cm_mlo_score_boost(weight_config, entry, bss_mlo_type);
        score = (((*(entry)).bss_score) as i32);
    }
    if ((!(util_scan_entry_wifi6_rsno(entry)).is_null()) || (!(util_scan_entry_wifi7_rsno(entry)).is_null())) {
        rsno = ((1 as i32)) != 0;
    }
    if cm_skip_mlo_score(psoc, entry, ml_flag, bss_mlo_type) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"%s(%pM freq %d): rssi %d HT %d VHT %d HE %d EHT %d su_bfer %d phy %d atf %d qbss %d cong_pct %d NSS %d ap_tx_pwr %d oce_subnet %d sae_pk_cap %d prorated_pcnt %d keymgmt 0x%x mlo type %d rsno %d rsnxo %d\0".as_ptr()) as *const u8), (if (((((ml_flag) as u64)) & ((2 as u64)))) != 0 { ((b"Candidate\0".as_ptr()) as *mut u8) } else { ((b"Partner\0".as_ptr()) as *mut u8) }), (((&raw mut ((*(entry)).bssid).bytes)) as *mut u8), ((*(entry)).channel).chan_freq, (((*(entry)).rssi_raw) as i32), (if !(util_scan_entry_htcap(entry)).is_null() { (1 as i32) } else { (0 as i32) }), (if !(util_scan_entry_vhtcap(entry)).is_null() { (1 as i32) } else { (0 as i32) }), (if !(util_scan_entry_hecap(entry)).is_null() { (1 as i32) } else { (0 as i32) }), (if !(util_scan_entry_ehtcap(entry)).is_null() { (1 as i32) } else { (0 as i32) }), ((ap_su_beam_former) as i32), (*(entry)).phy_mode, (((*(entry)).air_time_fraction) as i32), (((*(entry)).qbss_chan_load) as i32), congestion_pct, (((*(entry)).nss) as i32), ((ap_tx_pwr_dbm) as i32), ((oce_subnet_id_present) as i32), ((sae_pk_cap_present) as i32), ((prorated_pcnt) as i32), ((*(entry)).neg_sec_info).key_mgmt, bss_mlo_type, ((rsno) as i32), (if !(util_scan_entry_rsnxo(entry)).is_null() { (1 as i32) } else { (0 as i32) }));
    }
    __qdf_trace_noop((((104 as i32)) as u32), ((b"%s score(%pM freq %d): rssi %d pcl %d ht %d vht %d he %d bfee %d bw %d band %d cong %d nss %d oce_wan %d oce_ap_pwr %d oce_subnet %d sae_pk %d eht %d security %d ml %d TOTAL %d\0".as_ptr()) as *const u8), (if (((((ml_flag) as u64)) & ((1 as u64)))) != 0 { ((b"Link\0".as_ptr()) as *mut u8) } else { ((b"Candidate\0".as_ptr()) as *mut u8) }), (((&raw mut ((*(entry)).bssid).bytes)) as *mut u8), ((*(entry)).channel).chan_freq, rssi_score, pcl_score, ht_score, vht_score, he_score, beamformee_score, bandwidth_score, band_score, congestion_score, nss_score, oce_wan_score, ((oce_ap_tx_pwr_score) as i32), ((oce_subnet_id_score) as i32), sae_pk_score, eht_score, security_score, ml_score, score);
    return score;
}

// source line 2995
unsafe extern "C" fn cm_list_insert_sorted(mut scan_list: *mut qdf_list_s, mut scan_entry: *mut scan_cache_node) {
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut curr_entry: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    qdf_list_peek_front(scan_list, (((&raw mut (cur_node))) as *mut *mut list_head));
    '__kf_loop_1: while !(cur_node).is_null() {
        curr_entry = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut scan_cache_node) };
        if cm_is_better_bss((*(scan_entry)).entry, (*(curr_entry)).entry) {
            qdf_list_insert_before(scan_list, (((&raw mut (*(scan_entry)).node)) as *mut list_head), (((&raw mut (*(curr_entry)).node)) as *mut list_head));
            break '__kf_loop_1;
        }
        qdf_list_peek_next(scan_list, cur_node, (((&raw mut (next_node))) as *mut *mut list_head));
        cur_node = next_node;
        next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    }
    if (!(!(cur_node).is_null())) {
        qdf_list_insert_back(scan_list, (((&raw mut (*(scan_entry)).node)) as *mut list_head));
    }
}

// source line 3030
unsafe extern "C" fn cm_is_bad_rssi_entry(mut scan_entry: *mut scan_cache_entry, mut score_config: *mut scoring_cfg, mut bssid_hint: *mut qdf_mac_addr) -> bool {
    let mut rssi_threshold: i8 = ((*(score_config)).rssi_score).con_non_hint_target_rssi_threshold;
    if qdf_is_macaddr_zero(((bssid_hint) as *const qdf_mac_addr)) {
        return ((0 as i32)) != 0;
    }
    if (((((((scoring_cfg::__bf_get_is_bssid_hint_priority(((score_config) as *const scoring_cfg))) as i32)) != 0) && ((!(qdf_is_macaddr_equal(((bssid_hint) as *const qdf_mac_addr), (((((&raw mut (*(scan_entry)).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr))))))) && ((((((*(scan_entry)).rssi_raw) as i32)) < (((rssi_threshold) as i32))))) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Candidate(%pM  freq %d): remove entry, rssi %d lower than rssi_threshold %d\0".as_ptr()) as *const u8), (((&raw mut ((*(scan_entry)).bssid).bytes)) as *mut u8), ((*(scan_entry)).channel).chan_freq, (((*(scan_entry)).rssi_raw) as i32), ((rssi_threshold) as i32));
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 3069
unsafe extern "C" fn cm_update_bss_score_for_mac_addr_matching(mut scan_entry: *mut scan_cache_node, mut self_mac: *mut qdf_mac_addr) {
    let mut scan_entry_bssid: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    if (!(!(self_mac).is_null())) {
        return;
    }
    scan_entry_bssid = (((&raw mut (*((*(scan_entry)).entry)).bssid)) as *mut qdf_mac_addr);
    if (((((((((*((((&raw mut (*(self_mac)).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) == ((((*((((&raw mut (*(scan_entry_bssid)).bytes)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)))) && ((((((*((((&raw mut (*(self_mac)).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)) == ((((*((((&raw mut (*(scan_entry_bssid)).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)))))) && ((((((*((((&raw mut (*(self_mac)).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) == ((((*((((&raw mut (*(scan_entry_bssid)).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32))))) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Candidate(%pM freq %d): boost bss score due to same last 3 byte match\0".as_ptr()) as *const u8), (((&raw mut (*(scan_entry_bssid)).bytes)) as *mut u8), ((*((*(scan_entry)).entry)).channel).chan_freq);
        (*((*(scan_entry)).entry)).bss_score = (((20000 as i32)) as u32);
    }
}

// source line 3105
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_print_candidate_list(mut candidate_list: *mut qdf_list_s) {
    let mut scan_entry: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut freq_entry: u32 = (0 as u32);
    let mut link: *mut partner_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut partner_link_info);
    let mut i: u8 = (0 as u8);
    let mut len: u32 = (0 as u32);
    let mut log_str: [u8; 255] = { let mut __init: [u8; 255] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut str_len: u32 = (((255 as i32)) as u32);
    if ((qdf_list_peek_front(candidate_list, (((&raw mut (cur_node))) as *mut *mut list_head))) != ((0 as u32))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get front of candidate_list\0".as_ptr()) as *const u8), ((b"cm_print_candidate_list\0".as_ptr()) as *const u8));
        return;
    }
    scan_entry = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut scan_cache_node) };
    __qdf_trace_noop((((104 as i32)) as u32), ((b"Sorted candidate list for SSID: %.*s\0".as_ptr()) as *const u8), ((((*((*(scan_entry)).entry)).ssid).length) as i32), (((&raw mut ((*((*(scan_entry)).entry)).ssid).ssid)) as *mut u8));
    '__kf_loop_1: while !(cur_node).is_null() {
        qdf_list_peek_next(candidate_list, cur_node, (((&raw mut (next_node))) as *mut *mut list_head));
        scan_entry = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut scan_cache_node) };
        link = (((&raw mut ((*((*(scan_entry)).entry)).ml_info).link_info)) as *mut partner_link_info);
        freq_entry = ((*((*(scan_entry)).entry)).channel).chan_freq;
        if (((*((*(scan_entry)).entry)).ml_info).num_links) != 0 {
            { let __old = len; let __nv = __old.wrapping_add(((scnprintf(((((&raw mut (log_str))) as *mut u8)).wrapping_offset((len) as isize), ((((str_len).wrapping_sub(len))) as u64), ((b"num_link %d partners \0".as_ptr()) as *const u8), ((((*((*(scan_entry)).entry)).ml_info).num_links) as i32))) as u32)); len = __nv; __nv };
        }
        {
            i = (0 as u8);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < (((((*((*(scan_entry)).entry)).ml_info).num_links) as i32)))) { break '__kf_loop_2; }
                { let __old = len; let __nv = __old.wrapping_add(((scnprintf(((((&raw mut (log_str))) as *mut u8)).wrapping_offset((len) as isize), ((((str_len).wrapping_sub(len))) as u64), ((b"%pM freq (%d) link_id %d is_valid_link %d \0".as_ptr()) as *const u8), (((&raw mut (((*(link).wrapping_offset((i) as isize))).link_addr).bytes)) as *mut u8), ((((*(link).wrapping_offset((i) as isize))).freq) as i32), ((((*(link).wrapping_offset((i) as isize))).link_id) as i32), ((((*(link).wrapping_offset((i) as isize))).is_valid_link) as i32))) as u32)); len = __nv; __nv };
            }
        }
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Candidate(%pM %s freq %d self_link_id %d): %s bss_score %d \0".as_ptr()) as *const u8), (((&raw mut ((*((*(scan_entry)).entry)).bssid).bytes)) as *mut u8), (if !(((*((*(scan_entry)).entry)).ie_list).multi_link_bv).is_null() { ((b"MLO\0".as_ptr()) as *mut u8) } else { ((b"NON MLO\0".as_ptr()) as *mut u8) }), ((*((*(scan_entry)).entry)).channel).chan_freq, ((((*((*(scan_entry)).entry)).ml_info).self_link_id) as i32), (((&raw mut (log_str))) as *mut u8), (*((*(scan_entry)).entry)).bss_score);
        cur_node = next_node;
        next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
        memset((((((&raw mut (log_str))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (1u64));
        len = (0 as u32);
    }
}

// source line 3195
unsafe extern "C" fn cm_find_and_remove_dup_candidate(mut cur_scan_node: *mut scan_cache_node, mut input_node: *mut list_head, mut candidate_list: *mut qdf_list_s, mut max_links: u8) {
    let mut i: u8 = 0 as u8;
    let mut num_links: u8 = 0 as u8;
    let mut link_cnt: u8 = 0 as u8;
    let mut link_info: *mut partner_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut partner_link_info);
    let mut tmp_scan_node: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    let mut cur_entry_link_map: u16 = 0 as u16;
    let mut next_entry_link_map: u16 = 0 as u16;
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                cur_node = input_node;
                next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
                if qdf_is_macaddr_zero((((((&raw mut ((*((*(cur_scan_node)).entry)).ml_info).mld_mac_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
                    return;
                }
                link_cnt = (((1 as i32)) as u8);
                cur_entry_link_map = (((((1 as u64)) << ((((util_scan_entry_self_linkid((*(cur_scan_node)).entry)) as i32)) as u32))) as u16);
                num_links = ((*((*(cur_scan_node)).entry)).ml_info).num_links;
                {
                    i = (0 as u8);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < (((num_links) as i32)))) { break '__kf_loop_1; }
                        link_info = (((((((&raw mut ((*((*(cur_scan_node)).entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset((i) as isize))) as *mut partner_link_info);
                        if (!((*(link_info)).is_valid_link)) {
                            continue '__kf_loop_1;
                        }
                        { let __old = link_cnt; let __nv = (__old).wrapping_add(1); link_cnt = __nv; __old };
                        if ((((link_cnt) as i32)) <= (((max_links) as i32))) {
                            { let __old = cur_entry_link_map; let __nv = (__old | ((((((1 as u64)) << (((((*(link_info)).link_id) as i32)) as u32))) as u16))); cur_entry_link_map = __nv; __nv };
                        }
                    }
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_wcond_0
            1 => {
                if (!(!(cur_node).is_null())) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                qdf_list_peek_next(candidate_list, cur_node, (((&raw mut (next_node))) as *mut *mut list_head));
                tmp_scan_node = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut scan_cache_node) };
                if (!(qdf_is_macaddr_equal((((((&raw mut ((*((*(tmp_scan_node)).entry)).ml_info).mld_mac_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr), (((((&raw mut ((*((*(cur_scan_node)).entry)).ml_info).mld_mac_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)))) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                link_cnt = (((1 as i32)) as u8);
                next_entry_link_map = (((((1 as u64)) << ((((util_scan_entry_self_linkid((*(tmp_scan_node)).entry)) as i32)) as u32))) as u16);
                num_links = ((*((*(tmp_scan_node)).entry)).ml_info).num_links;
                {
                    i = (0 as u8);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < (((num_links) as i32)))) { break '__kf_loop_2; }
                        link_info = (((((((&raw mut ((*((*(tmp_scan_node)).entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset((i) as isize))) as *mut partner_link_info);
                        if (!((*(link_info)).is_valid_link)) {
                            continue '__kf_loop_2;
                        }
                        { let __old = link_cnt; let __nv = (__old).wrapping_add(1); link_cnt = __nv; __old };
                        if ((((link_cnt) as i32)) <= (((max_links) as i32))) {
                            { let __old = next_entry_link_map; let __nv = (__old | ((((((1 as u64)) << (((((*(link_info)).link_id) as i32)) as u32))) as u16))); next_entry_link_map = __nv; __nv };
                        }
                    }
                }
                if ((((next_entry_link_map) as i32)) == (((cur_entry_link_map) as i32))) {
                    qdf_list_remove_node(candidate_list, cur_node);
                    util_scan_free_cache_entry((*(tmp_scan_node)).entry);
                    __qdf_mem_free(((cur_node) as *mut core::ffi::c_void));
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: next
            2 => {
                cur_node = next_node;
                next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_wend_0
            3 => {
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 3280
unsafe extern "C" fn cm_add_11_ax_candidate(mut pdev: *mut wlan_objmgr_pdev, mut candidate_list: *mut qdf_list_s, mut scan_entry: *mut scan_cache_node) {
    let mut scan_node: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    let mut tmp_scan_entry: *mut scan_cache_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_entry);
    if (!(!(((*((*(scan_entry)).entry)).ie_list).multi_link_bv).is_null())) {
        return;
    }
    tmp_scan_entry = util_scan_copy_cache_entry((*(scan_entry)).entry);
    if (!(!(tmp_scan_entry).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Copy cache entry failed\0".as_ptr()) as *const u8), ((b"cm_add_11_ax_candidate\0".as_ptr()) as *const u8));
        return;
    }
    scan_node = ((qdf_mem_malloc_atomic_fl((32u64), ((b"cm_add_11_ax_candidate\0".as_ptr()) as *const u8), (((3296 as i32)) as u32))) as *mut scan_cache_node);
    if (!(!(scan_node).is_null())) {
        util_scan_free_cache_entry(tmp_scan_entry);
        return;
    }
    ((*(tmp_scan_entry)).ml_info).num_links = (0 as u8);
    (*(tmp_scan_entry)).mlo_max_recom_simult_links = (0 as u8);
    ((*(tmp_scan_entry)).ie_list).multi_link_bv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    ((*(tmp_scan_entry)).ie_list).ehtcap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    ((*(tmp_scan_entry)).ie_list).ehtop = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    ((*(tmp_scan_entry)).channel).puncture_bitmap = (0 as u16);
    qdf_mem_zero((((((&raw mut (*(tmp_scan_entry)).ml_info)) as *mut ml_info)) as *mut core::ffi::c_void), (((160u64)) as u32));
    ((*(tmp_scan_entry)).ml_info).self_link_id = (((255 as i32)) as u8);
    (*(tmp_scan_entry)).phy_mode = util_scan_get_phymode(pdev, tmp_scan_entry);
    (*(scan_node)).entry = tmp_scan_entry;
    qdf_list_insert_after(candidate_list, (((&raw mut (*(scan_node)).node)) as *mut list_head), (((&raw mut (*(scan_entry)).node)) as *mut list_head));
}

// source line 3324
unsafe extern "C" fn cm_is_slo_candidate_allowed(mut psoc: *mut wlan_objmgr_psoc, mut scan_entry: *mut scan_cache_entry) -> bool {
    let mut attr: action_oui_search_attr = { let mut __init: action_oui_search_attr = core::mem::zeroed();
__init.ie_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
__init };
    (attr).ie_data = util_scan_entry_ie_data(scan_entry);
    (attr).ie_length = ((util_scan_entry_ie_len(scan_entry)) as u32);
    if wlan_action_oui_search(psoc, (((&raw mut (attr))) as *mut action_oui_search_attr), (((16 as i32)) as u32)) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"IoT AP %pM slo candidate not allowed\0".as_ptr()) as *const u8), (((&raw mut ((*(scan_entry)).bssid).bytes)) as *mut u8));
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 3343
unsafe extern "C" fn cm_validate_partner_links(mut psoc: *mut wlan_objmgr_psoc, mut score_config: *mut scoring_cfg, mut entry: *mut scan_cache_entry, mut scan_list: *mut qdf_list_s, mut allow_scan: bool) -> u8 {
    let mut idx: u8 = 0 as u8;
    let mut partner_cnt: u8 = (0 as u8);
    let mut partner_entry: *mut scan_cache_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_entry);
    let mut link_info: *mut partner_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut partner_link_info);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    {
        idx = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((((idx) as i32)) < (((((*(entry)).ml_info).num_links) as i32)))) { break '__kf_loop_1; }
            link_info = (((((((&raw mut ((*(entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset((idx) as isize))) as *mut partner_link_info);
            if (!((*(link_info)).is_valid_link)) {
                continue '__kf_loop_1;
            }
            peer = wlan_objmgr_get_peer_by_mac(psoc, (((&raw mut ((*(link_info)).link_addr).bytes)) as *mut u8), (((77 as i32)) as u32));
            if !(peer).is_null() {
                __qdf_trace_noop((((104 as i32)) as u32), ((b"%pM link (%d) dup peer existed on vdev %d\0".as_ptr()) as *const u8), (((&raw mut ((*(link_info)).link_addr).bytes)) as *mut u8), (((*(link_info)).freq) as i32), ((wlan_vdev_get_id(wlan_peer_get_vdev(peer))) as i32));
                (*(link_info)).is_valid_link = ((0 as i32)) != 0;
                wlan_objmgr_peer_release_ref(peer, (((77 as i32)) as u32));
                continue '__kf_loop_1;
            }
            partner_entry = cm_get_entry(scan_list, (((&raw mut (*(link_info)).link_addr)) as *mut qdf_mac_addr), (((&raw mut ((*(entry)).ml_info).mld_mac_addr)) as *mut qdf_mac_addr));
            if (!(!(partner_entry).is_null())) {
                if (((((((*(entry)).mbssid_info).profile_num) as i32)) != 0) && ((!((((((allow_scan) as i32)) != 0) && (((((*(score_config)).scan_nontx_search_thresh) as i32)) != 0)))))) {
                    (*(link_info)).is_valid_link = ((0 as i32)) != 0;
                } else {
                    { let __old = partner_cnt; let __nv = (__old).wrapping_add(1); partner_cnt = __nv; __old };
                }
                continue '__kf_loop_1;
            }
            if ((!(((*(partner_entry)).ie_list).multi_link_bv).is_null()) && ((((wlan_scan_entries_contain_cmn_akm(entry, partner_entry)) as i32)) != 0)) {
                { let __old = partner_cnt; let __nv = (__old).wrapping_add(1); partner_cnt = __nv; __old };
                continue '__kf_loop_1;
            }
            (*(link_info)).is_valid_link = ((0 as i32)) != 0;
            __qdf_trace_noop((((104 as i32)) as u32), ((b"%pMlink (%d) akm not matching\0".as_ptr()) as *const u8), (((&raw mut ((*(partner_entry)).bssid).bytes)) as *mut u8), (((*(link_info)).freq) as i32));
        }
    }
    return partner_cnt;
}

// source line 3438
unsafe extern "C" fn cm_mlo_generate_candidate_list(mut pdev: *mut wlan_objmgr_pdev, mut candidate_list: *mut qdf_list_s, mut allow_scan: bool) {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut score_config: *mut scoring_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scoring_cfg);
    let mut mlme_psoc_obj: *mut psoc_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_mlme_obj);
    let mut link_info: *mut partner_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut partner_link_info);
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut tmp_scan_node: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    let mut scan_node: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    let mut tmp_scan_entry: *mut scan_cache_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_entry);
    let mut scan_entry: *mut scan_cache_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_entry);
    let mut max_link_cnt: u8 = 0 as u8;
    let mut num_link: u8 = 0 as u8;
    let mut i: u8 = 0 as u8;
    let mut valid_partners: u8 = 0 as u8;
    let mut remove_curr_candidate: bool = false;
    let mut allow_slo_candidate: bool = false;
    let mut gen_slo_candidate: bool = false;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                cur_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
                next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
                psoc = wlan_pdev_get_psoc(pdev);
                if (!(!(psoc).is_null())) {
                    qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc NULL\0".as_ptr()) as *const u8), ((b"cm_mlo_generate_candidate_list\0".as_ptr()) as *const u8));
                    return;
                }
                mlme_psoc_obj = wlan_psoc_mlme_get_cmpt_obj(psoc);
                if (!(!(mlme_psoc_obj).is_null())) {
                    return;
                }
                score_config = (((&raw mut ((*(mlme_psoc_obj)).psoc_cfg).score_config)) as *mut scoring_cfg);
                max_link_cnt = wlan_mlme_get_sta_mlo_conn_max_num(psoc);
                qdf_list_peek_front(candidate_list, (((&raw mut (cur_node))) as *mut *mut list_head));
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_wcond_0
            1 => {
                if (!(!(cur_node).is_null())) {
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                remove_curr_candidate = ((0 as i32)) != 0;
                qdf_list_peek_next(candidate_list, cur_node, (((&raw mut (next_node))) as *mut *mut list_head));
                scan_node = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut scan_cache_node) };
                scan_entry = (*(scan_node)).entry;
                num_link = ((*(scan_entry)).ml_info).num_links;
                allow_slo_candidate = cm_is_slo_candidate_allowed(psoc, scan_entry);
                if (((((if ((((max_link_cnt) as i32)) < (((((num_link) as i32)).wrapping_add((1 as i32))))) { ((max_link_cnt) as i32) } else { ((((num_link) as i32)).wrapping_add((1 as i32))) })) == ((1 as i32)))) || ((!(wlan_cm_is_eht_allowed_for_current_security(psoc, scan_entry, ((1 as i32)) != 0))))) {
                    {
                        i = (0 as u8);
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as i32)) < (((num_link) as i32)))) { break '__kf_loop_1; }
                            if (!(((*((((&raw mut ((*(scan_entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset((i) as isize))).is_valid_link)) {
                                continue '__kf_loop_1;
                            }
                            ((*((((&raw mut ((*(scan_entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset((i) as isize))).is_valid_link = ((0 as i32)) != 0;
                        }
                    }
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                valid_partners = cm_validate_partner_links(psoc, score_config, scan_entry, candidate_list, allow_scan);
                if (!(allow_slo_candidate)) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                } else {
                    if (!((valid_partners) != 0)) {
                        __kforge_lbl = 3; continue '__kforge_sm;
                    } else {
                        if ((((valid_partners) as i32)) == ((1 as i32))) {
                            __kforge_lbl = 2; continue '__kforge_sm;
                        } else {
                            if ((((valid_partners) as i32)) == (((max_link_cnt) as i32))) {
                                remove_curr_candidate = ((1 as i32)) != 0;
                            }
                        }
                    }
                }
                gen_slo_candidate = ((0 as i32)) != 0;
                {
                    i = (0 as u8);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as i32)) < (((num_link) as i32)))) { break '__kf_loop_2; }
                        link_info = (((((((&raw mut ((*(scan_entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset((i) as isize))) as *mut partner_link_info);
                        if (!((*(link_info)).is_valid_link)) {
                            continue '__kf_loop_2;
                        }
                        tmp_scan_entry = util_scan_copy_cache_entry(scan_entry);
                        if (!(!(tmp_scan_entry).is_null())) {
                            __qdf_trace_noop((((104 as i32)) as u32), ((b"Copy cache entry failed for %d\0".as_ptr()) as *const u8), (((*(link_info)).link_id) as i32));
                            continue '__kf_loop_2;
                        }
                        tmp_scan_node = ((qdf_mem_malloc_atomic_fl((32u64), ((b"cm_mlo_generate_candidate_list\0".as_ptr()) as *const u8), (((3549 as i32)) as u32))) as *mut scan_cache_node);
                        if (!(!(tmp_scan_node).is_null())) {
                            util_scan_free_cache_entry(tmp_scan_entry);
                            continue '__kf_loop_2;
                        }
                        qdf_mem_copy((((((((((&raw mut ((*(tmp_scan_entry)).ml_info).link_info)) as *mut partner_link_info)).wrapping_offset(((0 as i32)) as isize))) as *mut partner_link_info)) as *mut core::ffi::c_void), ((link_info) as *const core::ffi::c_void), (((48u64)) as u32));
                        ((*(tmp_scan_entry)).ml_info).num_links = (((1 as i32)) as u8);
                        (*(tmp_scan_node)).entry = tmp_scan_entry;
                        qdf_list_insert_after(candidate_list, (((&raw mut (*(tmp_scan_node)).node)) as *mut list_head), (((&raw mut (*(scan_node)).node)) as *mut list_head));
                        if (!(gen_slo_candidate)) {
                            gen_slo_candidate = ((1 as i32)) != 0;
                        }
                    }
                }
                if (!(gen_slo_candidate)) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: add_slo
            2 => {
                tmp_scan_entry = util_scan_copy_cache_entry(scan_entry);
                if (!(!(tmp_scan_entry).is_null())) {
                    __qdf_trace_noop((((104 as i32)) as u32), ((b"Copy cache entry failed for slo candidate\0".as_ptr()) as *const u8));
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                tmp_scan_node = ((qdf_mem_malloc_atomic_fl((32u64), ((b"cm_mlo_generate_candidate_list\0".as_ptr()) as *const u8), (((3579 as i32)) as u32))) as *mut scan_cache_node);
                if (!(!(tmp_scan_node).is_null())) {
                    util_scan_free_cache_entry(tmp_scan_entry);
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                qdf_mem_zero((((((&raw mut ((*(tmp_scan_entry)).ml_info).link_info)) as *mut partner_link_info)) as *mut core::ffi::c_void), (((144u64)) as u32));
                ((*(tmp_scan_entry)).ml_info).num_links = (0 as u8);
                (*(tmp_scan_node)).entry = tmp_scan_entry;
                qdf_list_insert_after(candidate_list, (((&raw mut (*(tmp_scan_node)).node)) as *mut list_head), (((&raw mut (*(scan_node)).node)) as *mut list_head));
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: add_11ax
            3 => {
                if allow_slo_candidate {
                    cm_add_11_ax_candidate(pdev, candidate_list, scan_node);
                }
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: next
            4 => {
                if remove_curr_candidate {
                    qdf_list_remove_node(candidate_list, cur_node);
                    util_scan_free_cache_entry(scan_entry);
                    __qdf_mem_free(((cur_node) as *mut core::ffi::c_void));
                }
                cur_node = next_node;
                next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 5;
                continue '__kforge_sm;
            }
            // label: __kf_wend_0
            5 => {
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 3620
unsafe extern "C" fn cm_eliminate_invalid_candidate(mut psoc: *mut wlan_objmgr_psoc, mut candidate_list: *mut qdf_list_s) {
    let mut scan_node: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut status: u32 = 0 as u32;
    let mut max_links: u8 = wlan_mlme_get_sta_mlo_conn_max_num(psoc);
    qdf_list_peek_front(candidate_list, (((&raw mut (cur_node))) as *mut *mut list_head));
    '__kf_loop_1: while !(cur_node).is_null() {
        qdf_list_peek_next(candidate_list, cur_node, (((&raw mut (next_node))) as *mut *mut list_head));
        scan_node = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut scan_cache_node) };
        cm_find_and_remove_dup_candidate(scan_node, next_node, candidate_list, max_links);
        status = qdf_list_peek_next(candidate_list, cur_node, (((&raw mut (next_node))) as *mut *mut list_head));
        if (((0 as u32)) != (status)) {
            break '__kf_loop_1;
        }
        cur_node = next_node;
        next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    }
}

// source line 3676
unsafe extern "C" fn cm_dec_score_for_mcc(mut psoc: *mut wlan_objmgr_psoc, mut pdev: *mut wlan_objmgr_pdev, mut score_params: *mut scoring_cfg, mut entry: *mut scan_cache_entry) {
    let mut sta_sap_mcc_score: u32 = (0 as u32);
    let mut min_score: u32 = (0 as u32);
    if (((!((((*(score_params)).weight_config).sta_sap_mcc_weightage) != 0))) || ((!(policy_mgr_is_sta_sap_mcc_weightage_required(psoc, pdev, ((*(entry)).channel).chan_freq))))) {
        return;
    }
    sta_sap_mcc_score = ((((*(score_params)).weight_config).sta_sap_mcc_weightage) as u32);
    (*(entry)).bss_score = { let __a: u32 = (((*(entry)).bss_score).wrapping_mul(sta_sap_mcc_score)); let __b: u32 = (((100 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    min_score = wlan_cm_get_min_score(entry);
    if (((*(entry)).bss_score) < (min_score)) {
        (*(entry)).bss_score = min_score;
    }
    __qdf_trace_noop((((104 as i32)) as u32), ((b"Candidate(%pM freq %d): rssi %d, is causing MCC, update score to %d\0".as_ptr()) as *const u8), (((&raw mut ((*(entry)).bssid).bytes)) as *mut u8), ((*(entry)).channel).chan_freq, (((*(entry)).rssi_raw) as i32), (*(entry)).bss_score);
}

// source line 3707
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_calculate_bss_score(mut pdev: *mut wlan_objmgr_pdev, mut pcl_lst: *mut pcl_freq_weight_list, mut scan_list: *mut qdf_list_s, mut bssid_hint: *mut qdf_mac_addr, mut self_mac: *mut qdf_mac_addr, mut allow_scan: bool) {
    let mut scan_entry: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut mlme_psoc_obj: *mut psoc_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_mlme_obj);
    let mut score_config: *mut scoring_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scoring_cfg);
    let mut pcl_chan_weight: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    let mut config: *mut psoc_phy_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_phy_config);
    let mut denylist_action: u32 = 0 as u32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut assoc_allowed: bool = false;
    let mut force_connect_candidate: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    let mut are_all_candidate_denylisted: bool = ((1 as i32)) != 0;
    let mut is_rssi_bad: bool = ((0 as i32)) != 0;
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_calculate_bss_score\0".as_ptr()) as *const u8));
        return;
    }
    if (!(!(scan_list).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Scan list NULL\0".as_ptr()) as *const u8), ((b"wlan_cm_calculate_bss_score\0".as_ptr()) as *const u8));
        return;
    }
    mlme_psoc_obj = wlan_psoc_mlme_get_cmpt_obj(psoc);
    if (!(!(mlme_psoc_obj).is_null())) {
        return;
    }
    score_config = (((&raw mut ((*(mlme_psoc_obj)).psoc_cfg).score_config)) as *mut scoring_cfg);
    config = (((&raw mut ((*(mlme_psoc_obj)).psoc_cfg).phy_config)) as *mut psoc_phy_config);
    __qdf_trace_noop((((104 as i32)) as u32), ((b"Self caps: HT %d VHT %d HE %d EHT %d VHT_24Ghz %d BF cap %d bw_above_20_24ghz %d bw_above_20_5ghz %d 2.4G NSS %d 5G NSS %d\0".as_ptr()) as *const u8), ((psoc_phy_config::__bf_get_ht_cap(((config) as *const psoc_phy_config))) as i32), ((psoc_phy_config::__bf_get_vht_cap(((config) as *const psoc_phy_config))) as i32), ((psoc_phy_config::__bf_get_he_cap(((config) as *const psoc_phy_config))) as i32), ((psoc_phy_config::__bf_get_eht_cap(((config) as *const psoc_phy_config))) as i32), ((psoc_phy_config::__bf_get_vht_24G_cap(((config) as *const psoc_phy_config))) as i32), ((psoc_phy_config::__bf_get_beamformee_cap(((config) as *const psoc_phy_config))) as i32), ((psoc_phy_config::__bf_get_bw_above_20_24ghz(((config) as *const psoc_phy_config))) as i32), ((psoc_phy_config::__bf_get_bw_above_20_5ghz(((config) as *const psoc_phy_config))) as i32), (((*(config)).vdev_nss_24g) as i32), (((*(config)).vdev_nss_5g) as i32));
    cm_mlo_generate_candidate_list(pdev, scan_list, allow_scan);
    if ((qdf_list_peek_front(scan_list, (((&raw mut (cur_node))) as *mut *mut list_head))) != ((0 as u32))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to peer front of scan list\0".as_ptr()) as *const u8), ((b"wlan_cm_calculate_bss_score\0".as_ptr()) as *const u8));
        return;
    }
    '__kf_loop_1: while !(cur_node).is_null() {
        qdf_list_peek_next(scan_list, cur_node, (((&raw mut (next_node))) as *mut *mut list_head));
        pcl_chan_weight = (0 as i32);
        scan_entry = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut scan_cache_node) };
        is_rssi_bad = cm_is_bad_rssi_entry((*(scan_entry)).entry, score_config, bssid_hint);
        assoc_allowed = cm_is_assoc_allowed(mlme_psoc_obj, (*(scan_entry)).entry);
        if (((((assoc_allowed) as i32)) != 0) && ((!(is_rssi_bad)))) {
            denylist_action = wlan_denylist_action_on_bssid(pdev, (*(scan_entry)).entry);
        } else {
            denylist_action = (((2 as i32)) as u32);
        }
        if ((((denylist_action) == ((0 as u32)))) || (((denylist_action) == ((((3 as i32)) as u32))))) {
            are_all_candidate_denylisted = ((0 as i32)) != 0;
        }
        if ((((((((((denylist_action) == ((0 as u32)))) && (!(pcl_lst).is_null()))) && (((*(pcl_lst)).num_of_pcl_channels) != 0))) && ((((((*((*(scan_entry)).entry)).rssi_raw) as i32)) > (((75 as i32)).wrapping_neg()))))) && ((((((*(score_config)).weight_config).pcl_weightage) as i32)) != 0)) {
            if cm_get_pcl_weight_of_channel(((*((*(scan_entry)).entry)).channel).chan_freq, pcl_lst, (((&raw mut (pcl_chan_weight))) as *mut i32)) {
                __qdf_trace_noop((((104 as i32)) as u32), ((b"pcl freq %d pcl_chan_weight %d\0".as_ptr()) as *const u8), ((*((*(scan_entry)).entry)).channel).chan_freq, pcl_chan_weight);
            }
        }
        if ((((denylist_action) == ((0 as u32)))) || ((((((are_all_candidate_denylisted) as i32)) != 0) && (((denylist_action) == ((((1 as i32)) as u32))))))) {
            cm_calculate_bss_score(psoc, pdev, (*(scan_entry)).entry, pcl_chan_weight, bssid_hint, scan_list, (((2 as u64)) as u8));
            if (!(policy_mgr_is_hw_dbs_capable(psoc))) {
                cm_dec_score_for_mcc(psoc, pdev, score_config, (*(scan_entry)).entry);
            }
        } else {
            if ((denylist_action) == ((((3 as i32)) as u32))) {
                (*((*(scan_entry)).entry)).bss_score = wlan_cm_get_min_score((*(scan_entry)).entry);
                __qdf_trace_noop((((104 as i32)) as u32), ((b"Candidate(%pM freq %d): rssi %d, is in Avoidlist, give min score %d\0".as_ptr()) as *const u8), (((&raw mut ((*((*(scan_entry)).entry)).bssid).bytes)) as *mut u8), ((*((*(scan_entry)).entry)).channel).chan_freq, (((*((*(scan_entry)).entry)).rssi_raw) as i32), (*((*(scan_entry)).entry)).bss_score);
            } else {
                __qdf_trace_noop((((104 as i32)) as u32), ((b"Candidate(%pM freq %d): denylist_action %d\0".as_ptr()) as *const u8), (((&raw mut ((*((*(scan_entry)).entry)).bssid).bytes)) as *mut u8), ((*((*(scan_entry)).entry)).channel).chan_freq, denylist_action);
            }
        }
        cm_update_bss_score_for_mac_addr_matching(scan_entry, self_mac);
        if ((((denylist_action) == ((((1 as i32)) as u32)))) && ((((are_all_candidate_denylisted) as i32)) != 0)) {
            if (!(!(force_connect_candidate).is_null())) {
                force_connect_candidate = ((__qdf_mem_malloc((32u64), ((b"wlan_cm_calculate_bss_score\0".as_ptr()) as *const u8), (((3838 as i32)) as u32))) as *mut scan_cache_node);
                if (!(!(force_connect_candidate).is_null())) {
                    return;
                }
                (*(force_connect_candidate)).entry = util_scan_copy_cache_entry((*(scan_entry)).entry);
                if (!(!((*(force_connect_candidate)).entry).is_null())) {
                    __qdf_mem_free(((force_connect_candidate) as *mut core::ffi::c_void));
                    return;
                }
            } else {
                if cm_is_better_bss((*(scan_entry)).entry, (*(force_connect_candidate)).entry) {
                    util_scan_free_cache_entry((*(force_connect_candidate)).entry);
                    (*(force_connect_candidate)).entry = util_scan_copy_cache_entry((*(scan_entry)).entry);
                    if (!(!((*(force_connect_candidate)).entry).is_null())) {
                        __qdf_mem_free(((force_connect_candidate) as *mut core::ffi::c_void));
                        return;
                    }
                }
            }
        }
        status = qdf_list_remove_node(scan_list, cur_node);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to remove node for BSS %pM from scan list\0".as_ptr()) as *const u8), ((b"wlan_cm_calculate_bss_score\0".as_ptr()) as *const u8), (((&raw mut ((*((*(scan_entry)).entry)).bssid).bytes)) as *mut u8));
            if !(force_connect_candidate).is_null() {
                util_scan_free_cache_entry((*(force_connect_candidate)).entry);
                __qdf_mem_free(((force_connect_candidate) as *mut core::ffi::c_void));
            }
            return;
        }
        if ((((denylist_action) == ((((1 as i32)) as u32)))) || (((denylist_action) == ((((2 as i32)) as u32))))) {
            if (((((assoc_allowed) as i32)) != 0) && ((!(is_rssi_bad)))) {
                __qdf_trace_noop((((104 as i32)) as u32), ((b"Candidate( %pM freq %d): rssi %d, dlm action %d is in Denylist, remove entry\0".as_ptr()) as *const u8), (((&raw mut ((*((*(scan_entry)).entry)).bssid).bytes)) as *mut u8), ((*((*(scan_entry)).entry)).channel).chan_freq, (((*((*(scan_entry)).entry)).rssi_raw) as i32), denylist_action);
            }
            util_scan_free_cache_entry((*(scan_entry)).entry);
            __qdf_mem_free(((scan_entry) as *mut core::ffi::c_void));
        } else {
            cm_list_insert_sorted(scan_list, scan_entry);
        }
        cur_node = next_node;
        next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    }
    if (((((are_all_candidate_denylisted) as i32)) != 0) && (!(force_connect_candidate).is_null())) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"All candidates in denylist, Candidate( %pM freq %d): rssi %d, selected for connection\0".as_ptr()) as *const u8), (((&raw mut ((*((*(force_connect_candidate)).entry)).bssid).bytes)) as *mut u8), ((*((*(force_connect_candidate)).entry)).channel).chan_freq, (((*((*(force_connect_candidate)).entry)).rssi_raw) as i32));
        cm_list_insert_sorted(scan_list, force_connect_candidate);
    } else {
        if !(force_connect_candidate).is_null() {
            util_scan_free_cache_entry((*(force_connect_candidate)).entry);
            __qdf_mem_free(((force_connect_candidate) as *mut core::ffi::c_void));
        }
    }
    cm_eliminate_invalid_candidate(psoc, scan_list);
    cm_print_candidate_list(scan_list);
}

// source line 3913
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_update_dlm_mlo_score(mut pdev: *mut wlan_objmgr_pdev, mut scan_list: *mut qdf_list_s, mut prev_node: *mut list_head, mut dlm_entry_updated: *mut bool) {
    let mut scan_entry: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut status: u32 = 0 as u32;
    let mut denylist_action: u32 = 0 as u32;
    let mut min_score: u32 = 0 as u32;
    if ((qdf_list_peek_next(scan_list, prev_node, (((&raw mut (cur_node))) as *mut *mut list_head))) != ((0 as u32))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to peer front of scan list\0".as_ptr()) as *const u8), ((b"cm_update_dlm_mlo_score\0".as_ptr()) as *const u8));
        return;
    }
    '__kf_loop_1: while !(cur_node).is_null() {
        qdf_list_peek_next(scan_list, cur_node, (((&raw mut (next_node))) as *mut *mut list_head));
        scan_entry = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut scan_cache_node) };
        denylist_action = wlan_denylist_action_on_bssid(pdev, (*(scan_entry)).entry);
        min_score = wlan_cm_get_min_score((*(scan_entry)).entry);
        if ((((denylist_action) == ((((3 as i32)) as u32)))) && ((((*((*(scan_entry)).entry)).bss_score) != (min_score)))) {
            (*((*(scan_entry)).entry)).bss_score = min_score;
            __qdf_trace_noop((((104 as i32)) as u32), ((b"Candidate(%pM freq %d): rssi %d, is in Avoidlist, give min score %d\0".as_ptr()) as *const u8), (((&raw mut ((*((*(scan_entry)).entry)).bssid).bytes)) as *mut u8), ((*((*(scan_entry)).entry)).channel).chan_freq, (((*((*(scan_entry)).entry)).rssi_raw) as i32), (*((*(scan_entry)).entry)).bss_score);
            status = qdf_list_remove_node(scan_list, cur_node);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to remove node for BSS %pM from scan list\0".as_ptr()) as *const u8), ((b"cm_update_dlm_mlo_score\0".as_ptr()) as *const u8), (((&raw mut ((*((*(scan_entry)).entry)).bssid).bytes)) as *mut u8));
                return;
            }
            qdf_list_insert_back(scan_list, (((&raw mut (*(scan_entry)).node)) as *mut list_head));
            (*(dlm_entry_updated)) = ((1 as i32)) != 0;
        } else {
            if ((((denylist_action) == ((((1 as i32)) as u32)))) || (((denylist_action) == ((((2 as i32)) as u32))))) {
                status = qdf_list_remove_node(scan_list, cur_node);
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to remove node for BSS %pM from scan list\0".as_ptr()) as *const u8), ((b"cm_update_dlm_mlo_score\0".as_ptr()) as *const u8), (((&raw mut ((*((*(scan_entry)).entry)).bssid).bytes)) as *mut u8));
                    return;
                }
                (*(dlm_entry_updated)) = ((1 as i32)) != 0;
                util_scan_free_cache_entry((*(scan_entry)).entry);
                __qdf_mem_free(((scan_entry) as *mut core::ffi::c_void));
            }
        }
        cur_node = next_node;
        next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    }
}

// source line 3981
unsafe extern "C" fn wlan_cm_wfa_get_test_feature_flags(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    return wlan_wfa_get_test_feature_flags(psoc, (((1 as i32)) as u32));
}

// source line 3992
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_6ghz_allowed_for_akm(mut psoc: *mut wlan_objmgr_psoc, mut key_mgmt: u32, mut rsn_caps: u16, mut rsnxe: *const u8, mut sae_pwe: u8, mut is_wps: bool) -> bool {
    let mut mlme_psoc_obj: *mut psoc_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut psoc_mlme_obj);
    let mut config: *mut scoring_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scoring_cfg);
    if is_wps {
        return ((1 as i32)) != 0;
    }
    mlme_psoc_obj = wlan_psoc_mlme_get_cmpt_obj(psoc);
    if (!(!(mlme_psoc_obj).is_null())) {
        return ((0 as i32)) != 0;
    }
    config = (((&raw mut ((*(mlme_psoc_obj)).psoc_cfg).score_config)) as *mut scoring_cfg);
    if (!((scoring_cfg::__bf_get_check_6ghz_security(((config) as *const scoring_cfg))) != 0)) {
        if (!(((*(config)).key_mgmt_mask_6ghz) != 0)) {
            return ((1 as i32)) != 0;
        }
        if (!(((((*(config)).key_mgmt_mask_6ghz) & (key_mgmt))) != 0)) {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"user configured mask %x didn't match AKM %x\0".as_ptr()) as *const u8), (*(config)).key_mgmt_mask_6ghz, key_mgmt);
            return ((0 as i32)) != 0;
        }
        return ((1 as i32)) != 0;
    }
    if (!((((key_mgmt) & ((((436207293 as i32)) as u32)))) != 0)) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"AKM 0x%x didn't match with allowed 6ghz AKM 0x%x\0".as_ptr()) as *const u8), key_mgmt, (436207293 as i32));
        return ((0 as i32)) != 0;
    }
    if (!((((((rsn_caps) as i32)) & ((128 as i32)))) != 0)) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"PMF not enabled for 6GHz AP\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if (!((((((((((key_mgmt) & ((((1024 as i32)) as u32)))) != 0) || ((((key_mgmt) & ((((2048 as i32)) as u32)))) != 0))) || ((((key_mgmt) & ((((134217728 as i32)) as u32)))) != 0))) || ((((key_mgmt) & ((((268435456 as i32)) as u32)))) != 0)))) {
        return ((1 as i32)) != 0;
    }
    return (((((util_is_rsnxe_h2e_capable(rsnxe)) as i32)) != 0) || ((((wlan_cm_wfa_get_test_feature_flags(psoc)) as i32)) != 0));
}

// source line 4053
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_set_check_6ghz_security(mut psoc: *mut wlan_objmgr_psoc, mut value: bool) {
    let mut mlme_psoc_obj: *mut psoc_mlme_obj = wlan_psoc_mlme_get_cmpt_obj(psoc);
    if (!(!(mlme_psoc_obj).is_null())) {
        return;
    }
    __qdf_trace_noop((((104 as i32)) as u32), ((b"6ghz security check val %x\0".as_ptr()) as *const u8), ((value) as i32));
    scoring_cfg::__bf_set_check_6ghz_security((((&raw mut ((*(mlme_psoc_obj)).psoc_cfg).score_config)) as *mut scoring_cfg), ((value) as u8));
}

// source line 4066
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_reset_check_6ghz_security(mut psoc: *mut wlan_objmgr_psoc) {
    let mut mlme_psoc_obj: *mut psoc_mlme_obj = wlan_psoc_mlme_get_cmpt_obj(psoc);
    if (!(!(mlme_psoc_obj).is_null())) {
        return;
    }
    scoring_cfg::__bf_set_check_6ghz_security((((&raw mut ((*(mlme_psoc_obj)).psoc_cfg).score_config)) as *mut scoring_cfg), (((*(cfg_psoc_get_values(psoc))).__CFG_CHECK_6GHZ_SECURITY_internal) as u8));
}

// source line 4084
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_get_check_6ghz_security(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut mlme_psoc_obj: *mut psoc_mlme_obj = wlan_psoc_mlme_get_cmpt_obj(psoc);
    if (!(!(mlme_psoc_obj).is_null())) {
        return ((0 as i32)) != 0;
    }
    return (scoring_cfg::__bf_get_check_6ghz_security((((&raw mut ((*(mlme_psoc_obj)).psoc_cfg).score_config)) as *const scoring_cfg))) != 0;
}

// source line 4096
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_set_standard_6ghz_conn_policy(mut psoc: *mut wlan_objmgr_psoc, mut value: bool) {
    let mut mlme_psoc_obj: *mut psoc_mlme_obj = wlan_psoc_mlme_get_cmpt_obj(psoc);
    if (!(!(mlme_psoc_obj).is_null())) {
        return;
    }
    __qdf_trace_noop((((104 as i32)) as u32), ((b"6ghz standard connection policy val %x\0".as_ptr()) as *const u8), ((value) as i32));
    scoring_cfg::__bf_set_standard_6ghz_conn_policy((((&raw mut ((*(mlme_psoc_obj)).psoc_cfg).score_config)) as *mut scoring_cfg), ((value) as u8));
}

// source line 4109
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_get_standard_6ghz_conn_policy(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut mlme_psoc_obj: *mut psoc_mlme_obj = wlan_psoc_mlme_get_cmpt_obj(psoc);
    if (!(!(mlme_psoc_obj).is_null())) {
        return ((0 as i32)) != 0;
    }
    return (scoring_cfg::__bf_get_standard_6ghz_conn_policy((((&raw mut ((*(mlme_psoc_obj)).psoc_cfg).score_config)) as *const scoring_cfg))) != 0;
}

// source line 4120
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_set_relaxed_lpi_conn_policy(mut psoc: *mut wlan_objmgr_psoc, mut value: bool) {
    let mut mlme_psoc_obj: *mut psoc_mlme_obj = wlan_psoc_mlme_get_cmpt_obj(psoc);
    if (!(!(mlme_psoc_obj).is_null())) {
        return;
    }
    __qdf_trace_noop((((104 as i32)) as u32), ((b"relaxed lpi connection policy val %x\0".as_ptr()) as *const u8), ((value) as i32));
    scoring_cfg::__bf_set_relaxed_lpi_conn_policy((((&raw mut ((*(mlme_psoc_obj)).psoc_cfg).score_config)) as *mut scoring_cfg), ((value) as u8));
}

// source line 4133
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_get_relaxed_lpi_conn_policy(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut mlme_psoc_obj: *mut psoc_mlme_obj = wlan_psoc_mlme_get_cmpt_obj(psoc);
    if (!(!(mlme_psoc_obj).is_null())) {
        return ((0 as i32)) != 0;
    }
    return (scoring_cfg::__bf_get_relaxed_lpi_conn_policy((((&raw mut ((*(mlme_psoc_obj)).psoc_cfg).score_config)) as *const scoring_cfg))) != 0;
}

// source line 4144
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_set_6ghz_key_mgmt_mask(mut psoc: *mut wlan_objmgr_psoc, mut value: u32) {
    let mut mlme_psoc_obj: *mut psoc_mlme_obj = wlan_psoc_mlme_get_cmpt_obj(psoc);
    if (!(!(mlme_psoc_obj).is_null())) {
        return;
    }
    __qdf_trace_noop((((104 as i32)) as u32), ((b"key_mgmt_mask_6ghz %x\0".as_ptr()) as *const u8), value);
    (((*(mlme_psoc_obj)).psoc_cfg).score_config).key_mgmt_mask_6ghz = value;
}

// source line 4157
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_get_6ghz_key_mgmt_mask(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut mlme_psoc_obj: *mut psoc_mlme_obj = wlan_psoc_mlme_get_cmpt_obj(psoc);
    if (!(!(mlme_psoc_obj).is_null())) {
        return (4294967295 as u32);
    }
    return (((*(mlme_psoc_obj)).psoc_cfg).score_config).key_mgmt_mask_6ghz;
}

// source line 4168
unsafe extern "C" fn cm_fill_6ghz_params(mut psoc: *mut wlan_objmgr_psoc, mut score_cfg: *mut scoring_cfg) {
    scoring_cfg::__bf_set_check_6ghz_security(((score_cfg) as *mut scoring_cfg), (((*(cfg_psoc_get_values(psoc))).__CFG_CHECK_6GHZ_SECURITY_internal) as u8));
    (*(score_cfg)).key_mgmt_mask_6ghz = (*(cfg_psoc_get_values(psoc))).__CFG_6GHZ_ALLOWED_AKM_MASK_internal;
}

// source line 4184
unsafe extern "C" fn cm_limit_max_per_index_score(mut per_index_score: u32) -> u32 {
    let mut i: u8 = 0 as u8;
    let mut score: u8 = 0 as u8;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_1; }
            score = ((((((per_index_score) >> (((((8 as i32)).wrapping_mul(((i) as i32)))) as u32))) & ((((255 as i32)) as u32)))) as u8);
            if ((((score) as i32)) > ((100 as i32))) {
                { let __old = per_index_score; let __nv = (__old & ((((!((((255 as i32)) << (((((8 as i32)).wrapping_mul(((i) as i32)))) as u32))))) as u32))); per_index_score = __nv; __nv };
                { let __old = per_index_score; let __nv = (__old | ((((((100 as i32)) << (((((8 as i32)).wrapping_mul(((i) as i32)))) as u32))) as u32))); per_index_score = __nv; __nv };
            }
        }
    }
    return per_index_score;
}

// source line 4203
unsafe extern "C" fn cm_init_mlo_score_config(mut psoc: *mut wlan_objmgr_psoc, mut score_cfg: *mut scoring_cfg, mut total_weight: *mut u32) {
    ((*(score_cfg)).weight_config).eht_caps_weightage = (((*(cfg_psoc_get_values(psoc))).__CFG_SCORING_EHT_CAPS_WEIGHTAGE_internal) as u8);
    ((*(score_cfg)).weight_config).mlo_weightage = (*(cfg_psoc_get_values(psoc))).__CFG_SCORING_MLO_WEIGHTAGE_internal;
    ((*(score_cfg)).weight_config).wlm_indication_weightage = (((*(cfg_psoc_get_values(psoc))).__CFG_SCORING_WLM_INDICATION_WEIGHTAGE_internal) as u8);
    ((*(score_cfg)).weight_config).joint_rssi_alpha = (((*(cfg_psoc_get_values(psoc))).__CFG_SCORING_JOINT_RSSI_ALPHA_internal) as u8);
    weight_cfg::__bf_set_low_band_rssi_boost((((&raw mut (*(score_cfg)).weight_config)) as *mut weight_cfg), (((*(cfg_psoc_get_values(psoc))).__CFG_SCORING_LOW_BAND_RSSI_BOOST_internal) as u8));
    ((*(score_cfg)).weight_config).joint_esp_alpha = (((*(cfg_psoc_get_values(psoc))).__CFG_SCORING_JOINT_ESP_ALPHA_internal) as u8);
    weight_cfg::__bf_set_low_band_esp_boost((((&raw mut (*(score_cfg)).weight_config)) as *mut weight_cfg), (((*(cfg_psoc_get_values(psoc))).__CFG_SCORING_LOW_BAND_ESP_BOOST_internal) as u8));
    ((*(score_cfg)).weight_config).joint_oce_alpha = (((*(cfg_psoc_get_values(psoc))).__CFG_SCORING_JOINT_OCE_ALPHA_internal) as u8);
    weight_cfg::__bf_set_low_band_oce_boost((((&raw mut (*(score_cfg)).weight_config)) as *mut weight_cfg), (((*(cfg_psoc_get_values(psoc))).__CFG_SCORING_LOW_BAND_OCE_BOOST_internal) as u8));
    (*(score_cfg)).mlsr_link_selection = (((*(cfg_psoc_get_values(psoc))).__CFG_SCORING_MLSR_LINK_SELECTION_internal) as u8);
    { let __lp = (total_weight) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((((((*(score_cfg)).weight_config).eht_caps_weightage) as i32)).wrapping_add(((((*(score_cfg)).weight_config).wlm_indication_weightage) as i32)))) as u32)); *__lp = __nv; __nv };
}

// source line 4241
unsafe extern "C" fn cm_set_default_mlo_weights(mut score_cfg: *mut scoring_cfg) {
    ((*(score_cfg)).weight_config).eht_caps_weightage = (((2 as i32)) as u8);
    ((*(score_cfg)).weight_config).wlm_indication_weightage = (((2 as i32)) as u8);
}

// source line 4248
unsafe extern "C" fn cm_init_bw_weight_per_index(mut psoc: *mut wlan_objmgr_psoc, mut score_cfg: *mut scoring_cfg) {
    (*((((&raw mut (*(score_cfg)).bandwidth_weight_per_index)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = cm_limit_max_per_index_score((*(cfg_psoc_get_values(psoc))).__CFG_SCORING_BW_WEIGHT_PER_IDX_internal);
    (*((((&raw mut (*(score_cfg)).bandwidth_weight_per_index)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = cm_limit_max_per_index_score((*(cfg_psoc_get_values(psoc))).__CFG_SCORING_BW_WEIGHT_PER_IDX_4_TO_7_internal);
    (*((((&raw mut (*(score_cfg)).bandwidth_weight_per_index)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = cm_limit_max_per_index_score((*(cfg_psoc_get_values(psoc))).__CFG_SCORING_BW_WEIGHT_PER_IDX_8_TO_11_internal);
    (*((((&raw mut (*(score_cfg)).bandwidth_weight_per_index)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = cm_limit_max_per_index_score((*(cfg_psoc_get_values(psoc))).__CFG_SCORING_BW_WEIGHT_PER_IDX_12_TO_15_internal);
    (*((((&raw mut (*(score_cfg)).bandwidth_weight_per_index)) as *mut u32)).wrapping_offset(((4 as i32)) as isize)) = cm_limit_max_per_index_score((*(cfg_psoc_get_values(psoc))).__CFG_SCORING_BW_WEIGHT_PER_IDX_16_TO_19_internal);
    (*((((&raw mut (*(score_cfg)).bandwidth_weight_per_index)) as *mut u32)).wrapping_offset(((5 as i32)) as isize)) = cm_limit_max_per_index_score((*(cfg_psoc_get_values(psoc))).__CFG_SCORING_BW_WEIGHT_PER_IDX_20_TO_23_internal);
    (*((((&raw mut (*(score_cfg)).bandwidth_weight_per_index)) as *mut u32)).wrapping_offset(((6 as i32)) as isize)) = cm_limit_max_per_index_score((*(cfg_psoc_get_values(psoc))).__CFG_SCORING_BW_WEIGHT_PER_IDX_24_TO_27_internal);
    (*((((&raw mut (*(score_cfg)).bandwidth_weight_per_index)) as *mut u32)).wrapping_offset(((7 as i32)) as isize)) = cm_limit_max_per_index_score((*(cfg_psoc_get_values(psoc))).__CFG_SCORING_BW_WEIGHT_PER_IDX_28_TO_31_internal);
    (*((((&raw mut (*(score_cfg)).bandwidth_weight_per_index)) as *mut u32)).wrapping_offset(((8 as i32)) as isize)) = cm_limit_max_per_index_score((*(cfg_psoc_get_values(psoc))).__CFG_SCORING_BW_WEIGHT_PER_IDX_32_TO_35_internal);
}

// source line 4288
unsafe extern "C" fn cm_init_nss_weight_per_index(mut psoc: *mut wlan_objmgr_psoc, mut score_cfg: *mut scoring_cfg) {
    (*((((&raw mut (*(score_cfg)).nss_weight_per_index)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = cm_limit_max_per_index_score((*(cfg_psoc_get_values(psoc))).__CFG_SCORING_NSS_WEIGHT_PER_IDX_internal);
    (*((((&raw mut (*(score_cfg)).nss_weight_per_index)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = cm_limit_max_per_index_score((*(cfg_psoc_get_values(psoc))).__CFG_SCORING_ML_NSS_WEIGHT_PER_IDX_4_TO_7_internal);
}

// source line 4347
#[inline(always)]
unsafe extern "C" fn cm_fill_num_nontx_to_scan_from_top(mut score_cfg: *mut scoring_cfg) {
    (*(score_cfg)).scan_nontx_search_thresh = (((2 as i32)) as u8);
}

// source line 4359
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cm_init_score_config(mut psoc: *mut wlan_objmgr_psoc, mut score_cfg: *mut scoring_cfg) {
    let mut total_weight: u32 = 0 as u32;
    ((*(score_cfg)).weight_config).rssi_weightage = (((*(cfg_psoc_get_values(psoc))).__CFG_SCORING_RSSI_WEIGHTAGE_internal) as u8);
    ((*(score_cfg)).weight_config).ht_caps_weightage = (((*(cfg_psoc_get_values(psoc))).__CFG_SCORING_HT_CAPS_WEIGHTAGE_internal) as u8);
    ((*(score_cfg)).weight_config).vht_caps_weightage = (((*(cfg_psoc_get_values(psoc))).__CFG_SCORING_VHT_CAPS_WEIGHTAGE_internal) as u8);
    ((*(score_cfg)).weight_config).he_caps_weightage = (((*(cfg_psoc_get_values(psoc))).__CFG_SCORING_HE_CAPS_WEIGHTAGE_internal) as u8);
    ((*(score_cfg)).weight_config).chan_width_weightage = (((*(cfg_psoc_get_values(psoc))).__CFG_SCORING_CHAN_WIDTH_WEIGHTAGE_internal) as u8);
    ((*(score_cfg)).weight_config).chan_band_weightage = (((*(cfg_psoc_get_values(psoc))).__CFG_SCORING_CHAN_BAND_WEIGHTAGE_internal) as u8);
    ((*(score_cfg)).weight_config).nss_weightage = (((*(cfg_psoc_get_values(psoc))).__CFG_SCORING_NSS_WEIGHTAGE_internal) as u8);
    ((*(score_cfg)).weight_config).beamforming_cap_weightage = (((*(cfg_psoc_get_values(psoc))).__CFG_SCORING_BEAMFORM_CAP_WEIGHTAGE_internal) as u8);
    ((*(score_cfg)).weight_config).pcl_weightage = (((*(cfg_psoc_get_values(psoc))).__CFG_SCORING_PCL_WEIGHTAGE_internal) as u8);
    ((*(score_cfg)).weight_config).channel_congestion_weightage = (((*(cfg_psoc_get_values(psoc))).__CFG_SCORING_CHAN_CONGESTION_WEIGHTAGE_internal) as u8);
    ((*(score_cfg)).weight_config).oce_wan_weightage = (((*(cfg_psoc_get_values(psoc))).__CFG_SCORING_OCE_WAN_WEIGHTAGE_internal) as u8);
    ((*(score_cfg)).weight_config).oce_ap_tx_pwr_weightage = (((*(cfg_psoc_get_values(psoc))).__CFG_OCE_AP_TX_PWR_WEIGHTAGE_internal) as u8);
    ((*(score_cfg)).weight_config).oce_subnet_id_weightage = (((*(cfg_psoc_get_values(psoc))).__CFG_OCE_SUBNET_ID_WEIGHTAGE_internal) as u8);
    ((*(score_cfg)).weight_config).sae_pk_ap_weightage = (((*(cfg_psoc_get_values(psoc))).__CFG_SAE_PK_AP_WEIGHTAGE_internal) as u8);
    ((*(score_cfg)).weight_config).security_weightage = (((4 as i32)) as u8);
    ((*(score_cfg)).weight_config).sta_sap_mcc_weightage = (((*(cfg_psoc_get_values(psoc))).__CFG_STA_SAP_MCC_WEIGHTAGE_internal) as u8);
    total_weight = ((((((((((((((((((((((((((((((((((((*(score_cfg)).weight_config).rssi_weightage) as i32)).wrapping_add(((((*(score_cfg)).weight_config).ht_caps_weightage) as i32)))).wrapping_add(((((*(score_cfg)).weight_config).vht_caps_weightage) as i32)))).wrapping_add(((((*(score_cfg)).weight_config).he_caps_weightage) as i32)))).wrapping_add(((((*(score_cfg)).weight_config).chan_width_weightage) as i32)))).wrapping_add(((((*(score_cfg)).weight_config).chan_band_weightage) as i32)))).wrapping_add(((((*(score_cfg)).weight_config).nss_weightage) as i32)))).wrapping_add(((((*(score_cfg)).weight_config).beamforming_cap_weightage) as i32)))).wrapping_add(((((*(score_cfg)).weight_config).pcl_weightage) as i32)))).wrapping_add(((((*(score_cfg)).weight_config).channel_congestion_weightage) as i32)))).wrapping_add(((((*(score_cfg)).weight_config).oce_wan_weightage) as i32)))).wrapping_add(((((*(score_cfg)).weight_config).oce_ap_tx_pwr_weightage) as i32)))).wrapping_add(((((*(score_cfg)).weight_config).oce_subnet_id_weightage) as i32)))).wrapping_add(((((*(score_cfg)).weight_config).sae_pk_ap_weightage) as i32)))).wrapping_add(((((*(score_cfg)).weight_config).security_weightage) as i32)))).wrapping_add(((((*(score_cfg)).weight_config).sta_sap_mcc_weightage) as i32)))) as u32);
    cm_init_mlo_score_config(psoc, score_cfg, (((&raw mut (total_weight))) as *mut u32));
    if ((total_weight) > ((((200 as i32)) as u32))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Total weight greater than %d, using default weights\0".as_ptr()) as *const u8), ((b"wlan_cm_init_score_config\0".as_ptr()) as *const u8), (200 as i32));
        ((*(score_cfg)).weight_config).rssi_weightage = (((20 as i32)) as u8);
        ((*(score_cfg)).weight_config).ht_caps_weightage = (((2 as i32)) as u8);
        ((*(score_cfg)).weight_config).vht_caps_weightage = (((1 as i32)) as u8);
        ((*(score_cfg)).weight_config).he_caps_weightage = (((2 as i32)) as u8);
        ((*(score_cfg)).weight_config).chan_width_weightage = (((12 as i32)) as u8);
        ((*(score_cfg)).weight_config).chan_band_weightage = (((2 as i32)) as u8);
        ((*(score_cfg)).weight_config).nss_weightage = (((20 as i32)) as u8);
        ((*(score_cfg)).weight_config).beamforming_cap_weightage = (((2 as i32)) as u8);
        ((*(score_cfg)).weight_config).pcl_weightage = (((10 as i32)) as u8);
        ((*(score_cfg)).weight_config).channel_congestion_weightage = (((5 as i32)) as u8);
        ((*(score_cfg)).weight_config).oce_wan_weightage = (((2 as i32)) as u8);
        ((*(score_cfg)).weight_config).oce_ap_tx_pwr_weightage = (((5 as i32)) as u8);
        ((*(score_cfg)).weight_config).oce_subnet_id_weightage = (((3 as i32)) as u8);
        ((*(score_cfg)).weight_config).sae_pk_ap_weightage = (((30 as i32)) as u8);
        ((*(score_cfg)).weight_config).sta_sap_mcc_weightage = (((20 as i32)) as u8);
        cm_set_default_mlo_weights(score_cfg);
    }
    ((*(score_cfg)).rssi_score).best_rssi_threshold = (((*(cfg_psoc_get_values(psoc))).__CFG_SCORING_BEST_RSSI_THRESHOLD_internal) as u8);
    ((*(score_cfg)).rssi_score).good_rssi_threshold = (((*(cfg_psoc_get_values(psoc))).__CFG_SCORING_GOOD_RSSI_THRESHOLD_internal) as u8);
    ((*(score_cfg)).rssi_score).bad_rssi_threshold = (((*(cfg_psoc_get_values(psoc))).__CFG_SCORING_BAD_RSSI_THRESHOLD_internal) as u8);
    ((*(score_cfg)).rssi_score).good_rssi_pcnt = (((*(cfg_psoc_get_values(psoc))).__CFG_SCORING_GOOD_RSSI_PERCENT_internal) as u8);
    ((*(score_cfg)).rssi_score).bad_rssi_pcnt = (((*(cfg_psoc_get_values(psoc))).__CFG_SCORING_BAD_RSSI_PERCENT_internal) as u8);
    ((*(score_cfg)).rssi_score).good_rssi_bucket_size = (((*(cfg_psoc_get_values(psoc))).__CFG_SCORING_GOOD_RSSI_BUCKET_SIZE_internal) as u8);
    ((*(score_cfg)).rssi_score).bad_rssi_bucket_size = (((*(cfg_psoc_get_values(psoc))).__CFG_SCORING_BAD_RSSI_BUCKET_SIZE_internal) as u8);
    ((*(score_cfg)).rssi_score).rssi_pref_5g_rssi_thresh = (((*(cfg_psoc_get_values(psoc))).__CFG_SCORING_RSSI_PREF_5G_THRESHOLD_internal) as u8);
    ((*(score_cfg)).rssi_score).con_non_hint_target_rssi_threshold = (((*(cfg_psoc_get_values(psoc))).__CFG_CON_NON_HINT_TARGET_MIN_RSSI_internal) as i8);
    ((*(score_cfg)).esp_qbss_scoring).num_slot = (((*(cfg_psoc_get_values(psoc))).__CFG_SCORING_NUM_ESP_QBSS_SLOTS_internal) as u8);
    ((*(score_cfg)).esp_qbss_scoring).score_pcnt3_to_0 = cm_limit_max_per_index_score((*(cfg_psoc_get_values(psoc))).__CFG_SCORING_ESP_QBSS_SCORE_IDX_3_TO_0_internal);
    ((*(score_cfg)).esp_qbss_scoring).score_pcnt7_to_4 = cm_limit_max_per_index_score((*(cfg_psoc_get_values(psoc))).__CFG_SCORING_ESP_QBSS_SCORE_IDX_7_TO_4_internal);
    ((*(score_cfg)).esp_qbss_scoring).score_pcnt11_to_8 = cm_limit_max_per_index_score((*(cfg_psoc_get_values(psoc))).__CFG_SCORING_ESP_QBSS_SCORE_IDX_11_TO_8_internal);
    ((*(score_cfg)).esp_qbss_scoring).score_pcnt15_to_12 = cm_limit_max_per_index_score((*(cfg_psoc_get_values(psoc))).__CFG_SCORING_ESP_QBSS_SCORE_IDX_15_TO_12_internal);
    ((*(score_cfg)).oce_wan_scoring).num_slot = (((*(cfg_psoc_get_values(psoc))).__CFG_SCORING_NUM_OCE_WAN_SLOTS_internal) as u8);
    ((*(score_cfg)).oce_wan_scoring).score_pcnt3_to_0 = cm_limit_max_per_index_score((*(cfg_psoc_get_values(psoc))).__CFG_SCORING_OCE_WAN_SCORE_IDX_3_TO_0_internal);
    ((*(score_cfg)).oce_wan_scoring).score_pcnt7_to_4 = cm_limit_max_per_index_score((*(cfg_psoc_get_values(psoc))).__CFG_SCORING_OCE_WAN_SCORE_IDX_7_TO_4_internal);
    ((*(score_cfg)).oce_wan_scoring).score_pcnt11_to_8 = cm_limit_max_per_index_score((*(cfg_psoc_get_values(psoc))).__CFG_SCORING_OCE_WAN_SCORE_IDX_11_TO_8_internal);
    ((*(score_cfg)).oce_wan_scoring).score_pcnt15_to_12 = cm_limit_max_per_index_score((*(cfg_psoc_get_values(psoc))).__CFG_SCORING_OCE_WAN_SCORE_IDX_15_TO_12_internal);
    (*(score_cfg)).band_weight_per_index = cm_limit_max_per_index_score((*(cfg_psoc_get_values(psoc))).__CFG_SCORING_BAND_WEIGHT_PER_IDX_internal);
    scoring_cfg::__bf_set_is_bssid_hint_priority(((score_cfg) as *mut scoring_cfg), (((*(cfg_psoc_get_values(psoc))).__CFG_IS_BSSID_HINT_PRIORITY_internal) as u8));
    scoring_cfg::__bf_set_vendor_roam_score_algorithm(((score_cfg) as *mut scoring_cfg), (((*(cfg_psoc_get_values(psoc))).__CFG_VENDOR_ROAM_SCORE_ALGORITHM_internal) as u8));
    if (scoring_cfg::__bf_get_vendor_roam_score_algorithm(((score_cfg) as *const scoring_cfg))) != 0 {
        ((*(score_cfg)).weight_config).sta_sap_mcc_weightage = (0 as u8);
    }
    scoring_cfg::__bf_set_check_assoc_disallowed(((score_cfg) as *mut scoring_cfg), (((1 as i32)) as u8));
    cm_fill_6ghz_params(psoc, score_cfg);
    cm_init_bw_weight_per_index(psoc, score_cfg);
    cm_init_nss_weight_per_index(psoc, score_cfg);
    (*(score_cfg)).security_weight_per_index = (((6566425 as i32)) as u32);
    cm_fill_num_nontx_to_scan_from_top(score_cfg);
}

