// ===========================================================================
// LAYER 1: Module Core Logic — wlan_cfg80211_tdls
// Source: qcom/opensource/wlan/qcacld-3.0/os_if/tdls/src/wlan_cfg80211_tdls.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c3_t111_init_completion"]
    fn init_completion(x: *mut completion);
}

// source line 47
unsafe extern "C" fn wlan_cfg80211_tdls_validate_mac_addr(mut mac: *const u8) -> i32 {
    static temp_mac: [u8; 6] = unsafe { { let mut __init: [u8; 6] = core::mem::zeroed();
__init[0] = (0 as u8);
__init } };
    if (!((qdf_mem_cmp(((mac) as *const core::ffi::c_void), (((((&raw const (temp_mac))) as *const u8)) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0)) {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"Invalid Mac address %pM cmd declined.\0".as_ptr()) as *const u8), mac);
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 61
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_tdls_osif_priv_init(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut tdls_priv: *mut osif_tdls_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_tdls_vdev);
    let mut osif_priv: *mut vdev_osif_priv = wlan_vdev_get_ospriv(vdev);
    if (!(!(osif_priv).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: osif_priv is NULL!\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_tdls_osif_priv_init\0".as_ptr()) as *const u8));
        return (((5 as i32)) as u32);
    }
    __qdf_trace_noop((((72 as i32)) as u32), ((b"initialize tdls os if layer private structure\0".as_ptr()) as *const u8));
    tdls_priv = ((__qdf_mem_malloc((248u64), ((b"wlan_cfg80211_tdls_osif_priv_init\0".as_ptr()) as *const u8), (((73 as i32)) as u32))) as *mut osif_tdls_vdev);
    if (!(!(tdls_priv).is_null())) {
        return (((2 as i32)) as u32);
    }
    init_completion((((&raw mut (*(tdls_priv)).tdls_add_peer_comp)) as *mut completion));
    init_completion((((&raw mut (*(tdls_priv)).tdls_del_peer_comp)) as *mut completion));
    init_completion((((&raw mut (*(tdls_priv)).tdls_mgmt_comp)) as *mut completion));
    init_completion((((&raw mut (*(tdls_priv)).tdls_link_establish_req_comp)) as *mut completion));
    init_completion((((&raw mut (*(tdls_priv)).tdls_teardown_comp)) as *mut completion));
    init_completion((((&raw mut (*(tdls_priv)).tdls_user_cmd_comp)) as *mut completion));
    init_completion((((&raw mut (*(tdls_priv)).tdls_antenna_switch_comp)) as *mut completion));
    (*(osif_priv)).osif_tdls = tdls_priv;
    return (0 as u32);
}

// source line 90
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_tdls_osif_priv_deinit(mut vdev: *mut wlan_objmgr_vdev) {
    let mut osif_priv: *mut vdev_osif_priv = wlan_vdev_get_ospriv(vdev);
    if (!(!(osif_priv).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: osif_priv is NULL!\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_tdls_osif_priv_deinit\0".as_ptr()) as *const u8));
        return;
    }
    __qdf_trace_noop((((72 as i32)) as u32), ((b"deinitialize tdls os if layer private structure\0".as_ptr()) as *const u8));
    if !((*(osif_priv)).osif_tdls).is_null() {
        __qdf_mem_free((((*(osif_priv)).osif_tdls) as *mut core::ffi::c_void));
    }
    (*(osif_priv)).osif_tdls = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_tdls_vdev);
}

// source line 106
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_notify_tdls_reset_adapter(mut vdev: *mut wlan_objmgr_vdev) {
    ucfg_tdls_notify_reset_adapter(vdev);
}

// source line 111
unsafe extern "C" fn wlan_cfg80211_tdls_add_peer(mut vdev: *mut wlan_objmgr_vdev, mut mac: *const u8) -> i32 {
    let mut add_peer_req: *mut tdls_add_peer_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_add_peer_params);
    let mut status: i32 = 0 as i32;
    let mut osif_priv: *mut vdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_osif_priv);
    let mut tdls_priv: *mut osif_tdls_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_tdls_vdev);
    let mut rc: u64 = 0 as u64;
    '__lbl_error: {
        status = wlan_cfg80211_tdls_validate_mac_addr(mac);
        if (status) != 0 {
            return status;
        }
        __qdf_trace_noop((((72 as i32)) as u32), ((b"Add TDLS peer %pM\0".as_ptr()) as *const u8), mac);
        add_peer_req = ((__qdf_mem_malloc((16u64), ((b"wlan_cfg80211_tdls_add_peer\0".as_ptr()) as *const u8), (((128 as i32)) as u32))) as *mut tdls_add_peer_params);
        if (!(!(add_peer_req).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        osif_priv = wlan_vdev_get_ospriv(vdev);
        if (((!(!(osif_priv).is_null()))) || ((!(!((*(osif_priv)).osif_tdls).is_null())))) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: osif_tdls_vdev or osif_priv is NULL for the current vdev\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_tdls_add_peer\0".as_ptr()) as *const u8));
            status = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        tdls_priv = (*(osif_priv)).osif_tdls;
        (*(add_peer_req)).vdev_id = ((wlan_vdev_get_id(vdev)) as u32);
        qdf_mem_copy((((((&raw mut (*(add_peer_req)).peer_addr)) as *mut u8)) as *mut core::ffi::c_void), ((mac) as *const core::ffi::c_void), (((6 as i32)) as u32));
        reinit_completion((((&raw mut (*(tdls_priv)).tdls_add_peer_comp)) as *mut completion));
        status = ((ucfg_tdls_add_peer(vdev, add_peer_req)) as i32);
        if (((0 as i32)) != (status)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ucfg_tdls_add_peer returned err %d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_tdls_add_peer\0".as_ptr()) as *const u8), status);
            status = ((5 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        rc = wait_for_completion_timeout((((&raw mut (*(tdls_priv)).tdls_add_peer_comp)) as *mut completion), msecs_to_jiffies((((5000 as i32)) as u32)));
        if (!((rc) != 0)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: timeout for tdls add peer indication %ld\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_tdls_add_peer\0".as_ptr()) as *const u8), rc);
            status = ((1 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        if (((0 as u32)) != ((*(tdls_priv)).tdls_add_peer_status)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tdls add peer failed, status:%d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_tdls_add_peer\0".as_ptr()) as *const u8), (*(tdls_priv)).tdls_add_peer_status);
            status = ((1 as i32)).wrapping_neg();
        }
    } // label: error
    __qdf_mem_free(((add_peer_req) as *mut core::ffi::c_void));
    return status;
    0 as i32
}

// source line 170
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_tdls_add_peer_mlo(mut adapter: *mut hdd_adapter, mut mac: *const u8, mut link_id: u8) -> i32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut is_mlo_vdev: bool = false;
    let mut status: i32 = 0 as i32;
    vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((87 as i32)) as u32), ((b"wlan_cfg80211_tdls_add_peer_mlo\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((wlan_vdev_is_up(vdev)) != ((0 as u32))) {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"vdev %d sta is not connected or disconnecting\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        __hdd_objmgr_put_vdev_by_user(vdev, (((87 as i32)) as u32), ((b"wlan_cfg80211_tdls_add_peer_mlo\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if wlan_cm_roaming_in_progress(wlan_vdev_get_pdev(vdev), wlan_vdev_get_id(vdev)) {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"vdev %d Roaming is in progress\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        __hdd_objmgr_put_vdev_by_user(vdev, (((87 as i32)) as u32), ((b"wlan_cfg80211_tdls_add_peer_mlo\0".as_ptr()) as *const u8));
        return ((11 as i32)).wrapping_neg();
    }
    is_mlo_vdev = wlan_vdev_mlme_is_mlo_vdev(vdev);
    if is_mlo_vdev {
        __hdd_objmgr_put_vdev_by_user(vdev, (((87 as i32)) as u32), ((b"wlan_cfg80211_tdls_add_peer_mlo\0".as_ptr()) as *const u8));
        vdev = wlan_key_get_link_vdev(adapter, (((87 as i32)) as u32), ((link_id) as i32));
        if (!(!(vdev).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        if (!(ucfg_tdls_link_vdev_is_matching(vdev))) {
            wlan_key_put_link_vdev(vdev, (((87 as i32)) as u32));
            return ((22 as i32)).wrapping_neg();
        }
        __qdf_trace_noop((((72 as i32)) as u32), ((b"tdls add peer for vdev %d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        status = wlan_cfg80211_tdls_add_peer(vdev, mac);
        wlan_key_put_link_vdev(vdev, (((87 as i32)) as u32));
    } else {
        status = wlan_cfg80211_tdls_add_peer(vdev, mac);
        __hdd_objmgr_put_vdev_by_user(vdev, (((87 as i32)) as u32), ((b"wlan_cfg80211_tdls_add_peer_mlo\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 222
unsafe extern "C" fn is_duplicate_freq(mut arr: *mut u32, mut index: u8, mut freq: u32) -> bool {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((index) as i32)))) { break '__kf_loop_1; }
            if (((*(arr).wrapping_offset((i) as isize))) == (freq)) {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 234
unsafe extern "C" fn tdls_fill_chan_freq_from_supported_ch_list(mut pdev: *mut wlan_objmgr_pdev, mut country: *const u8, mut src_chans: *const u8, mut src_chan_num: u8, mut src_opclass: u8, mut num_freq: *mut u8, mut freq_lst: *mut u32) -> u8 {
    let mut i: u8 = (0 as u8);
    let mut j: u8 = (0 as u8);
    let mut num_unique_freq: u8 = (*(num_freq));
    let mut chan_count: u8 = 0 as u8;
    let mut wifi_chan_index: u8 = 0 as u8;
    let mut next_ch: u8 = 0 as u8;
    let mut freq: u32 = 0 as u32;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = __old.wrapping_add((((2 as i32)) as u8)); i = __nv; __nv }; }
            if !(((((((i) as i32)) < (((src_chan_num) as i32)))) && (((((num_unique_freq) as i32)) < ((100 as i32)))))) { break '__kf_loop_1; }
            freq = wlan_reg_country_chan_opclass_to_freq(pdev, ((country) as *mut u8), (*(src_chans).wrapping_offset((i) as isize)), src_opclass, ((0 as i32)) != 0);
            if (((!((freq) != 0))) || ((((is_duplicate_freq(freq_lst, num_unique_freq, freq)) as i32)) != 0)) {
                continue '__kf_loop_1;
            }
            if (((((wlan_reg_is_6ghz_chan_freq(((freq) as u16))) as i32)) != 0) && ((!(tdls_is_6g_freq_allowed(pdev, freq))))) {
                __qdf_trace_noop((((72 as i32)) as u32), ((b"skipping non-psc or non-vlp freq %d\0".as_ptr()) as *const u8), freq);
                continue '__kf_loop_1;
            }
            chan_count = (*(src_chans).wrapping_offset((((((i) as i32)).wrapping_add((1 as i32)))) as isize));
            wifi_chan_index = (((if (((((*(src_chans).wrapping_offset((i) as isize))) as i32)) <= ((14 as i32))) { (1 as i32) } else { (4 as i32) })) as u8);
            (*(freq_lst).wrapping_offset((num_unique_freq) as isize)) = freq;
            { let __old = num_unique_freq; let __nv = (__old).wrapping_add(1); num_unique_freq = __nv; __old };
            next_ch = (*(src_chans).wrapping_offset((i) as isize));
            __qdf_trace_noop((((72 as i32)) as u32), ((b"freq %d index %d \0".as_ptr()) as *const u8), freq, ((num_unique_freq) as i32));
            {
                j = (((1 as i32)) as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((((j) as i32)) < (((chan_count) as i32)))) && (((((num_unique_freq) as i32)) < ((100 as i32)))))) { break '__kf_loop_2; }
                    { let __old = next_ch; let __nv = __old.wrapping_add(((((wifi_chan_index) as i32)) as u8)); next_ch = __nv; __nv };
                    freq = wlan_reg_country_chan_opclass_to_freq(pdev, ((country) as *mut u8), next_ch, src_opclass, ((0 as i32)) != 0);
                    if (((!((freq) != 0))) || ((((is_duplicate_freq(freq_lst, num_unique_freq, freq)) as i32)) != 0)) {
                        continue '__kf_loop_2;
                    }
                    if (((((wlan_reg_is_6ghz_chan_freq(((freq) as u16))) as i32)) != 0) && ((!(tdls_is_6g_freq_allowed(pdev, freq))))) {
                        __qdf_trace_noop((((72 as i32)) as u32), ((b"skipping non-psc or non-vlp freq %d\0".as_ptr()) as *const u8), freq);
                        continue '__kf_loop_2;
                    }
                    (*(freq_lst).wrapping_offset((num_unique_freq) as isize)) = freq;
                    __qdf_trace_noop((((72 as i32)) as u32), ((b"freq %d index %d \0".as_ptr()) as *const u8), freq, ((num_unique_freq) as i32));
                    { let __old = num_unique_freq; let __nv = (__old).wrapping_add(1); num_unique_freq = __nv; __old };
                    if ((((num_unique_freq) as i32)) > ((102 as i32))) {
                        __qdf_trace_noop((((72 as i32)) as u32), ((b"num_unique_freq more than max num\0".as_ptr()) as *const u8));
                        break '__kf_loop_2;
                    }
                }
            }
        }
    }
    (*(num_freq)) = num_unique_freq;
    return num_unique_freq;
}

// source line 306
unsafe extern "C" fn tdls_calc_channels_from_staparams(mut vdev: *mut wlan_objmgr_vdev, mut req_info: *mut tdls_update_peer_params, mut params: *mut station_parameters) {
    let mut i: u8 = (0 as u8);
    let mut num_unique_freq: u8 = (0 as u8);
    let mut src_chans: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut src_opclass: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut dest_freq: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut country: [u8; 3] = core::mem::zeroed::<[u8; 3]>();
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null vdev\0".as_ptr()) as *const u8), ((b"tdls_calc_channels_from_staparams\0".as_ptr()) as *const u8));
        return;
    }
    src_chans = (*(params)).supported_channels;
    src_opclass = (*(params)).supported_oper_classes;
    dest_freq = (((&raw mut (*(req_info)).supported_chan_freq)) as *mut u32);
    pdev = wlan_vdev_get_pdev(vdev);
    psoc = wlan_vdev_get_psoc(vdev);
    if (((!(!(psoc).is_null()))) || ((!(!(pdev).is_null())))) {
        return;
    }
    wlan_reg_read_current_country(psoc, (((&raw mut (country))) as *mut u8));
    __qdf_trace_noop((((72 as i32)) as u32), ((b"Country info from AP:%c%c 0x%x\0".as_ptr()) as *const u8), (((*((((&raw mut (country))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (country))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (country))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(params)).supported_oper_classes_len) as i32)))) { break '__kf_loop_1; }
            tdls_fill_chan_freq_from_supported_ch_list(pdev, (((((&raw mut (country))) as *mut u8)) as *const u8), src_chans, (*(params)).supported_channels_len, (*(src_opclass).wrapping_offset((i) as isize)), (((&raw mut (num_unique_freq))) as *mut u8), dest_freq);
        }
    }
    __qdf_trace_noop((((72 as i32)) as u32), ((b"Unique Channel List: supported_channels \0".as_ptr()) as *const u8));
    {
        i = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((num_unique_freq) as i32)))) { break '__kf_loop_2; }
            __qdf_trace_noop((((72 as i32)) as u32), ((b" %d,\0".as_ptr()) as *const u8), (*(dest_freq).wrapping_offset((i) as isize)));
        }
    }
    (*(req_info)).supported_channels_len = num_unique_freq;
    __qdf_trace_noop((((72 as i32)) as u32), ((b"After removing duplcates supported_channels_len: %d\0".as_ptr()) as *const u8), (((*(req_info)).supported_channels_len) as i32));
}

// source line 355
unsafe extern "C" fn wlan_cfg80211_tdls_extract_6ghz_params(mut req_info: *mut tdls_update_peer_params, mut params: *mut station_parameters) {
    if (!(!(((*(params)).link_sta_params).he_6ghz_capa).is_null())) {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"6 Ghz he_capa not present\0".as_ptr()) as *const u8));
        return;
    }
    qdf_mem_copy((((((&raw mut (*(req_info)).he_6ghz_cap)) as *mut hecap_6ghz)) as *mut core::ffi::c_void), ((((*(params)).link_sta_params).he_6ghz_capa) as *const core::ffi::c_void), (((2u64)) as u32));
}

// source line 391
unsafe extern "C" fn wlan_cfg80211_tdls_extract_he_params(mut req_info: *mut tdls_update_peer_params, mut params: *mut station_parameters, mut tdls_6g_support: bool) {
    if ((((((*(params)).link_sta_params).he_capa_len) as i32)) < ((17 as i32))) {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"he_capa_len %d less than MIN_TDLS_HE_CAP_LEN\0".as_ptr()) as *const u8), ((((*(params)).link_sta_params).he_capa_len) as i32));
        return;
    }
    if (!(!(((*(params)).link_sta_params).he_capa).is_null())) {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"he_capa not present\0".as_ptr()) as *const u8));
        return;
    }
    (*(req_info)).he_cap_len = ((*(params)).link_sta_params).he_capa_len;
    if (((((*(req_info)).he_cap_len) as i32)) > ((29 as i32))) {
        (*(req_info)).he_cap_len = (((29 as i32)) as u8);
    }
    qdf_mem_copy((((((&raw mut (*(req_info)).he_cap)) as *mut hecap)) as *mut core::ffi::c_void), ((((*(params)).link_sta_params).he_capa) as *const core::ffi::c_void), (((*(req_info)).he_cap_len) as u32));
    if tdls_6g_support {
        wlan_cfg80211_tdls_extract_6ghz_params(req_info, params);
    }
}

// source line 462
unsafe extern "C" fn wlan_cfg80211_tdls_extract_eht_params(mut req_info: *mut tdls_update_peer_params, mut params: *mut station_parameters) {
    if !(((*(params)).link_sta_params).eht_capa).is_null() {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"eht capa is present\0".as_ptr()) as *const u8));
        (*(req_info)).ehtcap_present = (((1 as i32)) as u8);
        (*(req_info)).eht_cap_len = ((*(params)).link_sta_params).eht_capa_len;
        qdf_mem_copy((((((&raw mut (*(req_info)).eht_cap)) as *mut ehtcap)) as *mut core::ffi::c_void), ((((*(params)).link_sta_params).eht_capa) as *const core::ffi::c_void), (((11u64)) as u32));
    } else {
        (*(req_info)).ehtcap_present = (0 as u8);
    }
    (*(req_info)).epp_peer = (*(params)).epp_peer;
}

// source line 510
unsafe extern "C" fn wlan_cfg80211_tdls_extract_params(mut vdev: *mut wlan_objmgr_vdev, mut req_info: *mut tdls_update_peer_params, mut params: *mut station_parameters, mut tdls_11ax_support: bool, mut tdls_6g_support: bool) {
    let mut i: i32 = 0 as i32;
    __qdf_trace_noop((((72 as i32)) as u32), ((b"sta cap %d, uapsd_queue %d, max_sp %d\0".as_ptr()) as *const u8), (((*(params)).capability) as i32), (((*(params)).uapsd_queues) as i32), (((*(params)).max_sp) as i32));
    if (!(!(req_info).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: reg_info is NULL\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_tdls_extract_params\0".as_ptr()) as *const u8));
        return;
    }
    (*(req_info)).capability = (*(params)).capability;
    (*(req_info)).uapsd_queues = (*(params)).uapsd_queues;
    (*(req_info)).max_sp = (*(params)).max_sp;
    if (((((*(params)).supported_oper_classes_len) as i32)) > ((32 as i32))) {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"received oper classes:%d, resetting it to max supported: %d\0".as_ptr()) as *const u8), (((*(params)).supported_oper_classes_len) as i32), (32 as i32));
        (*(params)).supported_oper_classes_len = (((32 as i32)) as u8);
    }
    qdf_mem_copy((((((&raw mut (*(req_info)).supported_oper_classes)) as *mut u8)) as *mut core::ffi::c_void), (((*(params)).supported_oper_classes) as *const core::ffi::c_void), (((*(params)).supported_oper_classes_len) as u32));
    (*(req_info)).supported_oper_classes_len = (*(params)).supported_oper_classes_len;
    if ((*(params)).supported_channels_len) != 0 {
        tdls_calc_channels_from_staparams(vdev, req_info, params);
    }
    if ((*(params)).ext_capab_len) != 0 {
        qdf_mem_copy((((((&raw mut (*(req_info)).extn_capability)) as *mut u8)) as *mut core::ffi::c_void), (((*(params)).ext_capab) as *const core::ffi::c_void), (((8u64)) as u32));
    }
    if !(((*(params)).link_sta_params).ht_capa).is_null() {
        (*(req_info)).htcap_present = (((1 as i32)) as u8);
        qdf_mem_copy((((((&raw mut (*(req_info)).ht_cap)) as *mut htcap_cmn_ie)) as *mut core::ffi::c_void), ((((*(params)).link_sta_params).ht_capa) as *const core::ffi::c_void), (((26u64)) as u32));
    }
    (*(req_info)).supported_rates_len = ((*(params)).link_sta_params).supported_rates_len;
    if (((((*(req_info)).supported_rates_len) as i32)) > ((32 as i32))) {
        (*(req_info)).supported_rates_len = (((32 as i32)) as u8);
    }
    if ((*(req_info)).supported_rates_len) != 0 {
        qdf_mem_copy((((((&raw mut (*(req_info)).supported_rates)) as *mut u8)) as *mut core::ffi::c_void), ((((*(params)).link_sta_params).supported_rates) as *const core::ffi::c_void), (((*(req_info)).supported_rates_len) as u32));
        __qdf_trace_noop((((72 as i32)) as u32), ((b"Supported Rates with Length %d\0".as_ptr()) as *const u8), (((*(req_info)).supported_rates_len) as i32));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(req_info)).supported_rates_len) as i32)))) { break '__kf_loop_1; }
                __qdf_trace_noop((((72 as i32)) as u32), ((b"[%d]: %0x\0".as_ptr()) as *const u8), i, (((*((((&raw mut (*(req_info)).supported_rates)) as *mut u8)).wrapping_offset((i) as isize))) as i32));
            }
        }
    }
    if !(((*(params)).link_sta_params).vht_capa).is_null() {
        (*(req_info)).vhtcap_present = (((1 as i32)) as u8);
        qdf_mem_copy((((((&raw mut (*(req_info)).vht_cap)) as *mut vhtcap)) as *mut core::ffi::c_void), ((((*(params)).link_sta_params).vht_capa) as *const core::ffi::c_void), (((12u64)) as u32));
    }
    if ((((!(((*(params)).link_sta_params).ht_capa).is_null()) || (!(((*(params)).link_sta_params).vht_capa).is_null()))) || (((((((*(params)).sta_flags_set) as u64)) & ((8 as u64)))) != 0)) {
        (*(req_info)).is_qos_wmm_sta = ((1 as i32)) != 0;
    }
    if ((((((*(params)).sta_flags_set) as u64)) & ((16 as u64)))) != 0 {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"TDLS peer pmf capable\0".as_ptr()) as *const u8));
        (*(req_info)).is_pmf = ((1 as i32)) != 0;
    }
    if tdls_11ax_support {
        wlan_cfg80211_tdls_extract_he_params(req_info, params, tdls_6g_support);
    } else {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"tdls ax disabled\0".as_ptr()) as *const u8));
    }
    wlan_cfg80211_tdls_extract_eht_params(req_info, params);
}

// source line 699
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_tdls_update_peer(mut vdev: *mut wlan_objmgr_vdev, mut mac: *const u8, mut params: *mut station_parameters) -> i32 {
    let mut req_info: *mut tdls_update_peer_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut tdls_update_peer_params);
    let mut status: i32 = 0 as i32;
    let mut osif_priv: *mut vdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_osif_priv);
    let mut tdls_priv: *mut osif_tdls_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_tdls_vdev);
    let mut rc: u64 = 0 as u64;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut tdls_11ax_support: bool = false;
    let mut tdls_6g_support: bool = false;
    let mut is_mlo_vdev: bool = false;
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    '__lbl_relref: {
        '__lbl_error: {
            tdls_11ax_support = ((0 as i32)) != 0;
            tdls_6g_support = ((0 as i32)) != 0;
            status = wlan_cfg80211_tdls_validate_mac_addr(mac);
            if (status) != 0 {
                return status;
            }
            __qdf_trace_noop((((72 as i32)) as u32), ((b"Update TDLS peer %pM\0".as_ptr()) as *const u8), mac);
            is_mlo_vdev = wlan_vdev_mlme_is_mlo_vdev(vdev);
            if is_mlo_vdev {
                vdev = ucfg_tdls_get_tdls_link_vdev(vdev, (((87 as i32)) as u32));
                if (!(!(vdev).is_null())) {
                    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: no tdls link vdev\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_tdls_update_peer\0".as_ptr()) as *const u8));
                    return ((22 as i32)).wrapping_neg();
                }
            }
            psoc = wlan_vdev_get_psoc(vdev);
            if (!(!(psoc).is_null())) {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid psoc\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_tdls_update_peer\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                break '__lbl_relref;
            }
            req_info = ((__qdf_mem_malloc((584u64), ((b"wlan_cfg80211_tdls_update_peer\0".as_ptr()) as *const u8), (((736 as i32)) as u32))) as *mut tdls_update_peer_params);
            if (!(!(req_info).is_null())) {
                status = ((22 as i32)).wrapping_neg();
                break '__lbl_relref;
            }
            tdls_11ax_support = ucfg_tdls_is_fw_11ax_capable(psoc);
            tdls_6g_support = ucfg_tdls_is_fw_6g_capable(psoc);
            wlan_cfg80211_tdls_extract_params(vdev, req_info, params, tdls_11ax_support, tdls_6g_support);
            osif_priv = wlan_vdev_get_ospriv(vdev);
            if (((!(!(osif_priv).is_null()))) || ((!(!((*(osif_priv)).osif_tdls).is_null())))) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: osif priv or tdls priv is NULL\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_tdls_update_peer\0".as_ptr()) as *const u8));
                status = ((22 as i32)).wrapping_neg();
                break '__lbl_error;
            }
            tdls_priv = (*(osif_priv)).osif_tdls;
            (*(req_info)).vdev_id = ((wlan_vdev_get_id(vdev)) as u32);
            qdf_mem_copy((((((&raw mut (*(req_info)).peer_addr)) as *mut u8)) as *mut core::ffi::c_void), ((mac) as *const core::ffi::c_void), (((6 as i32)) as u32));
            reinit_completion((((&raw mut (*(tdls_priv)).tdls_add_peer_comp)) as *mut completion));
            status = ((ucfg_tdls_update_peer(vdev, req_info)) as i32);
            if (((0 as i32)) != (status)) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ucfg_tdls_update_peer returned err %d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_tdls_update_peer\0".as_ptr()) as *const u8), status);
                status = ((5 as i32)).wrapping_neg();
                break '__lbl_error;
            }
            rc = wait_for_completion_timeout((((&raw mut (*(tdls_priv)).tdls_add_peer_comp)) as *mut completion), msecs_to_jiffies((((5000 as i32)) as u32)));
            if (!((rc) != 0)) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: timeout for tdls update peer indication %ld\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_tdls_update_peer\0".as_ptr()) as *const u8), rc);
                status = ((1 as i32)).wrapping_neg();
                break '__lbl_error;
            }
            if (((0 as u32)) != ((*(tdls_priv)).tdls_add_peer_status)) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tdls update peer failed, status:%d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_tdls_update_peer\0".as_ptr()) as *const u8), (*(tdls_priv)).tdls_add_peer_status);
                status = ((1 as i32)).wrapping_neg();
            }
        } // label: error
        __qdf_mem_free(((req_info) as *mut core::ffi::c_void));
    } // label: relref
    if is_mlo_vdev {
        ucfg_tdls_put_tdls_link_vdev(vdev, (((87 as i32)) as u32));
    }
    return status;
    0 as i32
}

// source line 788
unsafe extern "C" fn tdls_oper_to_str(mut oper: u32) -> *mut u8 {
    match ((oper) as i128) {
        3 => '__kf_sw_1: {
            return ((b"TDLS_ENABLE_LINK\0".as_ptr()) as *mut u8);
        },
        4 => '__kf_sw_1: {
            return ((b"TDLS_DISABLE_LINK\0".as_ptr()) as *mut u8);
        },
        2 => '__kf_sw_1: {
            return ((b"TDLS_TEARDOWN\0".as_ptr()) as *mut u8);
        },
        1 => '__kf_sw_1: {
            return ((b"TDLS_SETUP\0".as_ptr()) as *mut u8);
        },
        _ => '__kf_sw_1: {
            return ((b"UNKNOWN:ERR\0".as_ptr()) as *mut u8);
        },
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)
}

// source line 804
unsafe extern "C" fn tdls_oper_to_cmd(mut oper: u32) -> u32 {
    if ((oper) == ((((3 as i32)) as u32))) {
        return (((4 as i32)) as u32);
    } else {
        if ((oper) == ((((4 as i32)) as u32))) {
            return (((5 as i32)) as u32);
        } else {
            if ((oper) == ((((2 as i32)) as u32))) {
                return (((7 as i32)) as u32);
            } else {
                if ((oper) == ((((1 as i32)) as u32))) {
                    return (((6 as i32)) as u32);
                } else {
                    return (0 as u32);
                }
            }
        }
    }
    0 as u32
}

// source line 818
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_tdls_configure_mode(mut vdev: *mut wlan_objmgr_vdev, mut trigger_mode: u32) -> i32 {
    let mut tdls_mode: u32 = 0 as u32;
    let mut set_mode_params: tdls_set_mode_params = core::mem::zeroed::<tdls_set_mode_params>();
    let mut status: i32 = 0 as i32;
    if (!(!(vdev).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    match ((trigger_mode) as i128) {
        1 => '__kf_sw_1: {
            tdls_mode = (((2 as i32)) as u32);
            return (0 as i32);
        },
        6 => '__kf_sw_1: {
            tdls_mode = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            tdls_mode = (((3 as i32)) as u32);
            return (0 as i32);
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid TDLS trigger mode\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_tdls_configure_mode\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        },
    }
    qdf_trace_msg((((72 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: cfg80211 tdls trigger mode %d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_tdls_configure_mode\0".as_ptr()) as *const u8), trigger_mode);
    (set_mode_params).source = (0 as u32);
    (set_mode_params).tdls_mode = tdls_mode;
    (set_mode_params).update_last = ((0 as i32)) != 0;
    (set_mode_params).vdev = vdev;
    status = ((ucfg_tdls_set_operating_mode((((&raw mut (set_mode_params))) as *mut tdls_set_mode_params))) as i32);
    return status;
}

// source line 853
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_tdls_oper(mut vdev: *mut wlan_objmgr_vdev, mut peer: *const u8, mut oper: u32) -> i32 {
    let mut osif_priv: *mut vdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_osif_priv);
    let mut tdls_priv: *mut osif_tdls_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_tdls_vdev);
    let mut status: i32 = 0 as i32;
    let mut rc: u64 = 0 as u64;
    let mut cmd: u32 = 0 as u32;
    let mut is_mlo_vdev: bool = false;
    '__lbl_error: {
        status = wlan_cfg80211_tdls_validate_mac_addr(peer);
        if (status) != 0 {
            return status;
        }
        if (((0 as u32)) == (oper)) {
            qdf_trace_msg((((72 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: We don't support in-driver setup/teardown/discovery\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_tdls_oper\0".as_ptr()) as *const u8));
            return ((524 as i32)).wrapping_neg();
        }
        is_mlo_vdev = wlan_vdev_mlme_is_mlo_vdev(vdev);
        if is_mlo_vdev {
            vdev = ucfg_tdls_get_tdls_link_vdev(vdev, (((87 as i32)) as u32));
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: no tdls link vdev\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_tdls_oper\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
        }
        __qdf_trace_noop((((72 as i32)) as u32), ((b"%s start\0".as_ptr()) as *const u8), tdls_oper_to_str(oper));
        cmd = tdls_oper_to_cmd(oper);
        match ((oper) as i128) {
            3 | 2 | 1 => '__kf_sw_1: {
                status = ((ucfg_tdls_oper(vdev, peer, cmd)) as i32);
                if (((0 as i32)) != (status)) {
                    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s fail %d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_tdls_oper\0".as_ptr()) as *const u8), tdls_oper_to_str(oper), status);
                    status = ((5 as i32)).wrapping_neg();
                    break '__lbl_error;
                }
                break '__kf_sw_1;
            },
            4 => '__kf_sw_1: {
                wlan_vdev_mlme_feat_ext2_cap_clear(vdev, (((16 as i32)) as u32));
                osif_priv = wlan_vdev_get_ospriv(vdev);
                if (((!(!(osif_priv).is_null()))) || ((!(!((*(osif_priv)).osif_tdls).is_null())))) {
                    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: osif priv or tdls priv is NULL\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_tdls_oper\0".as_ptr()) as *const u8));
                    status = ((22 as i32)).wrapping_neg();
                    break '__lbl_error;
                }
                tdls_priv = (*(osif_priv)).osif_tdls;
                reinit_completion((((&raw mut (*(tdls_priv)).tdls_del_peer_comp)) as *mut completion));
                status = ((ucfg_tdls_oper(vdev, peer, cmd)) as i32);
                if (((0 as i32)) != (status)) {
                    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ucfg_tdls_disable_link fail %d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_tdls_oper\0".as_ptr()) as *const u8), status);
                    status = ((5 as i32)).wrapping_neg();
                    break '__lbl_error;
                }
                rc = wait_for_completion_timeout((((&raw mut (*(tdls_priv)).tdls_del_peer_comp)) as *mut completion), msecs_to_jiffies((((10000 as i32)) as u32)));
                if (!((rc) != 0)) {
                    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: timeout for tdls disable link %ld\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_tdls_oper\0".as_ptr()) as *const u8), rc);
                    status = ((1 as i32)).wrapping_neg();
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unsupported event %d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_tdls_oper\0".as_ptr()) as *const u8), oper);
                status = ((524 as i32)).wrapping_neg();
            },
        }
    } // label: error
    if is_mlo_vdev {
        ucfg_tdls_put_tdls_link_vdev(vdev, (((87 as i32)) as u32));
    }
    return status;
    0 as i32
}

// source line 935
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_tdls_rx_callback(mut user_data: *mut core::ffi::c_void, mut rx_frame: *mut tdls_rx_mgmt_frame) {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut assoc_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut osif_priv: *mut vdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_osif_priv);
    let mut wdev: *mut wireless_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wireless_dev);
    let mut opmode: u32 = 0 as u32;
    '__lbl_fail: {
        psoc = ((user_data) as *mut wlan_objmgr_psoc);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_tdls_rx_callback\0".as_ptr()) as *const u8));
            return;
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (((*(rx_frame)).vdev_id) as u8), (((17 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_tdls_rx_callback\0".as_ptr()) as *const u8));
            return;
        }
        assoc_vdev = vdev;
        opmode = wlan_vdev_mlme_get_opmode(vdev);
        if ((((((opmode) == ((0 as u32)))) || (((opmode) == ((((15 as i32)) as u32)))))) && ((((wlan_vdev_mlme_is_mlo_vdev(vdev)) as i32)) != 0)) {
            assoc_vdev = ucfg_mlo_get_assoc_link_vdev(vdev);
            if (!(!(assoc_vdev).is_null())) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: assoc vdev is null\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_tdls_rx_callback\0".as_ptr()) as *const u8));
                break '__lbl_fail;
            }
        }
        osif_priv = wlan_vdev_get_ospriv(assoc_vdev);
        if (!(!(osif_priv).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: osif_priv is null\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_tdls_rx_callback\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        wdev = (*(osif_priv)).wdev;
        if (!(!(wdev).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wdev is null\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_tdls_rx_callback\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        qdf_trace_msg((((72 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Indicate frame over nl80211, vdev id:%d, idx:%d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_tdls_rx_callback\0".as_ptr()) as *const u8), (*(rx_frame)).vdev_id, (*((*(wdev)).netdev)).ifindex);
        cfg80211_rx_mgmt(wdev, (((*(rx_frame)).rx_freq) as i32), (((((*(rx_frame)).rx_rssi).wrapping_mul((((100 as i32)) as u32)))) as i32), (((((&raw mut (*(rx_frame)).buf)) as *mut u8)) as *const u8), (((*(rx_frame)).frame_len) as u64), (((1 as i32)) as u32));
    } // label: fail
    wlan_objmgr_vdev_release_ref(vdev, (((17 as i32)) as u32));
}

// source line 1000
unsafe extern "C" fn wlan_cfg80211_update_tdls_peers_rssi(mut vdev: *mut wlan_objmgr_vdev) {
    let mut ret: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut rssi_info: *mut stats_event = (core::ptr::null_mut::<core::ffi::c_void>() as *mut stats_event);
    let mut bcast_mac: qdf_mac_addr = { let mut __init: qdf_mac_addr = core::mem::zeroed();
__init.bytes[0] = (((255 as i32)) as u8);
__init.bytes[1] = (((255 as i32)) as u8);
__init.bytes[2] = (((255 as i32)) as u8);
__init.bytes[3] = (((255 as i32)) as u8);
__init.bytes[4] = (((255 as i32)) as u8);
__init.bytes[5] = (((255 as i32)) as u8);
__init };
    rssi_info = wlan_cfg80211_mc_cp_stats_get_peer_rssi(vdev, (((&raw mut (bcast_mac).bytes)) as *mut u8), (((&raw mut (ret))) as *mut i32));
    if (((ret) != 0) || ((!(!(rssi_info).is_null())))) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get peer rssi fail\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_update_tdls_peers_rssi\0".as_ptr()) as *const u8));
        wlan_cfg80211_mc_cp_stats_free_stats_event(rssi_info);
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(rssi_info)).num_peer_stats))) { break '__kf_loop_1; }
            ucfg_tdls_set_rssi(vdev, (((&raw mut ((*((*(rssi_info)).peer_stats).wrapping_offset((i) as isize))).peer_macaddr)) as *mut u8), ((*((*(rssi_info)).peer_stats).wrapping_offset((i) as isize))).peer_rssi);
        }
    }
    wlan_cfg80211_mc_cp_stats_free_stats_event(rssi_info);
}

// source line 1022
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_tdls_get_all_peers(mut vdev: *mut wlan_objmgr_vdev, mut buf: *mut u8, mut buflen: i32) -> i32 {
    let mut osif_priv: *mut vdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_osif_priv);
    let mut tdls_priv: *mut osif_tdls_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_tdls_vdev);
    let mut len: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    let mut rc: u64 = 0 as u64;
    '__lbl_error_get_tdls_peers: {
        osif_priv = wlan_vdev_get_ospriv(vdev);
        if (((!(!(osif_priv).is_null()))) || ((!(!((*(osif_priv)).osif_tdls).is_null())))) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: osif_tdls_vdev or osif_priv is NULL for the current vdev\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_tdls_get_all_peers\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        tdls_priv = (*(osif_priv)).osif_tdls;
        if (*(tdls_priv)).tdls_user_cmd_in_progress {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TDLS user cmd still in progress, reject this one\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_tdls_get_all_peers\0".as_ptr()) as *const u8));
            return ((16 as i32)).wrapping_neg();
        }
        (*(tdls_priv)).tdls_user_cmd_in_progress = ((1 as i32)) != 0;
        wlan_cfg80211_update_tdls_peers_rssi(vdev);
        reinit_completion((((&raw mut (*(tdls_priv)).tdls_user_cmd_comp)) as *mut completion));
        status = ucfg_tdls_get_all_peers(vdev, buf, buflen);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ucfg_tdls_get_all_peers failed err %d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_tdls_get_all_peers\0".as_ptr()) as *const u8), status);
            len = scnprintf(buf, ((buflen) as u64), ((b"\nucfg_tdls_send_mgmt failed\n\0".as_ptr()) as *const u8));
            break '__lbl_error_get_tdls_peers;
        }
        __qdf_trace_noop((((72 as i32)) as u32), ((b"Wait for tdls_user_cmd_comp. Timeout %u ms\0".as_ptr()) as *const u8), (11000 as i32));
        rc = wait_for_completion_timeout((((&raw mut (*(tdls_priv)).tdls_user_cmd_comp)) as *mut completion), msecs_to_jiffies((((11000 as i32)) as u32)));
        if (((0 as u64)) == (rc)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: TDLS user cmd get all peers timed out rc %ld\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_tdls_get_all_peers\0".as_ptr()) as *const u8), rc);
            len = scnprintf(buf, ((buflen) as u64), ((b"\nTDLS user cmd get all peers timed out\n\0".as_ptr()) as *const u8));
            break '__lbl_error_get_tdls_peers;
        }
        len = (((*(tdls_priv)).tdls_user_cmd_len) as i32);
    } // label: error_get_tdls_peers
    (*(tdls_priv)).tdls_user_cmd_in_progress = ((0 as i32)) != 0;
    return len;
    0 as i32
}

// source line 1095
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_tdls_is_fw_wideband_capable(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut psoc: *mut wlan_objmgr_psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        return ((0 as i32)) != 0;
    }
    return ucfg_tdls_is_fw_wideband_capable(psoc);
}

// source line 1106
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_tdls_is_fw_6ghz_capable(mut pdev: *mut wlan_objmgr_pdev) -> bool {
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        return ((0 as i32)) != 0;
    }
    return ucfg_tdls_is_fw_6g_capable(psoc);
}

// source line 1118
unsafe extern "C" fn wlan_cfg80211_tdls_mgmt(mut vdev: *mut wlan_objmgr_vdev, mut peer_mac: *const u8, mut action_code: u8, mut dialog_token: u8, mut status_code: u16, mut peer_capability: u32, mut buf: *const u8, mut len: u64, mut link_id: i32) -> i32 {
    let mut mgmt_req: tdls_action_frame_request = core::mem::zeroed::<tdls_action_frame_request>();
    let mut osif_priv: *mut vdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_osif_priv);
    let mut tdls_priv: *mut osif_tdls_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_tdls_vdev);
    let mut status: i32 = 0 as i32;
    let mut rc: u64 = 0 as u64;
    let mut set_responder: tdls_set_responder_req = core::mem::zeroed::<tdls_set_responder_req>();
    '__lbl_error_mgmt_req: {
        status = wlan_cfg80211_tdls_validate_mac_addr(peer_mac);
        if (status) != 0 {
            return status;
        }
        osif_priv = wlan_vdev_get_ospriv(vdev);
        if (((!(!(osif_priv).is_null()))) || ((!(!((*(osif_priv)).osif_tdls).is_null())))) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: osif priv or tdls priv is NULL\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_tdls_mgmt\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        tdls_priv = (*(osif_priv)).osif_tdls;
        if (((((1413762131 as i32)) as u32)) == ((*(tdls_priv)).mgmt_tx_completion_status)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %pM action %d couldn't sent, as one is pending. return EBUSY\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_tdls_mgmt\0".as_ptr()) as *const u8), peer_mac, ((action_code) as i32));
            return ((16 as i32)).wrapping_neg();
        }
        (*(tdls_priv)).mgmt_tx_completion_status = (((1413762131 as i32)) as u32);
        ((mgmt_req).chk_frame).action_code = action_code;
        qdf_mem_copy((((((&raw mut ((mgmt_req).chk_frame).peer_mac)) as *mut u8)) as *mut core::ffi::c_void), ((peer_mac) as *const core::ffi::c_void), (((6 as i32)) as u32));
        ((mgmt_req).chk_frame).dialog_token = dialog_token;
        ((mgmt_req).chk_frame).action_code = action_code;
        ((mgmt_req).chk_frame).status_code = ((status_code) as u8);
        ((mgmt_req).chk_frame).len = len;
        (mgmt_req).vdev = vdev;
        (mgmt_req).vdev_id = wlan_vdev_get_id(vdev);
        (mgmt_req).session_id = (mgmt_req).vdev_id;
        qdf_mem_copy((((((&raw mut (((mgmt_req).tdls_mgmt).peer_mac).bytes)) as *mut u8)) as *mut core::ffi::c_void), ((peer_mac) as *const core::ffi::c_void), (((6 as i32)) as u32));
        ((mgmt_req).tdls_mgmt).dialog = dialog_token;
        ((mgmt_req).tdls_mgmt).frame_type = action_code;
        ((mgmt_req).tdls_mgmt).len = ((len) as u8);
        ((mgmt_req).tdls_mgmt).peer_capability = peer_capability;
        ((mgmt_req).tdls_mgmt).status_code = ((((mgmt_req).chk_frame).status_code) as u16);
        (mgmt_req).link_active = ((0 as i32)) != 0;
        (mgmt_req).link_id = ((link_id) as u8);
        (mgmt_req).cmd_buf = buf;
        (mgmt_req).len = ((len) as u8);
        reinit_completion((((&raw mut (*(tdls_priv)).tdls_mgmt_comp)) as *mut completion));
        status = ((ucfg_tdls_send_mgmt_frame((((&raw mut (mgmt_req))) as *mut tdls_action_frame_request))) as i32);
        if (((0 as i32)) != (status)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ucfg_tdls_send_mgmt failed err %d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_tdls_mgmt\0".as_ptr()) as *const u8), status);
            status = ((5 as i32)).wrapping_neg();
            (*(tdls_priv)).mgmt_tx_completion_status = (0 as u32);
            break '__lbl_error_mgmt_req;
        }
        __qdf_trace_noop((((72 as i32)) as u32), ((b"Wait for tdls_mgmt_comp. Timeout %u ms\0".as_ptr()) as *const u8), (3000 as i32));
        rc = wait_for_completion_timeout((((&raw mut (*(tdls_priv)).tdls_mgmt_comp)) as *mut completion), msecs_to_jiffies((((3000 as i32)) as u32)));
        if (((((0 as u64)) == (rc))) || ((((0 as u32)) != ((*(tdls_priv)).mgmt_tx_completion_status)))) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s rc %ld mgmtTxCompletionStatus %u\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_tdls_mgmt\0".as_ptr()) as *const u8), (if (!((rc) != 0)) { ((b"Mgmt Tx Completion timed out\0".as_ptr()) as *mut u8) } else { ((b"Mgmt Tx Completion failed\0".as_ptr()) as *mut u8) }), rc, (*(tdls_priv)).mgmt_tx_completion_status);
            (*(tdls_priv)).mgmt_tx_completion_status = (0 as u32);
            status = ((22 as i32)).wrapping_neg();
            break '__lbl_error_mgmt_req;
        }
        __qdf_trace_noop((((72 as i32)) as u32), ((b"Mgmt Tx Completion status %ld TxCompletion %u\0".as_ptr()) as *const u8), rc, (*(tdls_priv)).mgmt_tx_completion_status);
        if (((((1 as i32)) == (((action_code) as i32)))) || ((((2 as i32)) == (((action_code) as i32))))) {
            qdf_mem_copy((((((&raw mut (set_responder).peer_mac)) as *mut u8)) as *mut core::ffi::c_void), ((peer_mac) as *const core::ffi::c_void), (((6 as i32)) as u32));
            (set_responder).vdev = vdev;
            if (((1 as i32)) == (((action_code) as i32))) {
                (set_responder).responder = (0 as u8);
            }
            if (((2 as i32)) == (((action_code) as i32))) {
                (set_responder).responder = (((1 as i32)) as u8);
            }
            ucfg_tdls_responder((((&raw mut (set_responder))) as *mut tdls_set_responder_req));
        }
    } // label: error_mgmt_req
    return status;
    0 as i32
}

// source line 1231
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_tdls_send_mgmt_on_active_link(mut adapter: *mut hdd_adapter, mut peer: *const u8, mut action_code: u8, mut dialog_token: u8, mut status_code: u16, mut peer_capability: u32, mut buf: *const u8, mut len: u64, mut link_id: i32) -> i32 {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut tdls_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut ret: i32 = 0 as i32;
    let mut vdev_id: u8 = 0 as u8;
    let mut is_mlo_vdev: bool = false;
    '__lbl_ref_rel: {
        '__lbl_end: {
            hdd_ctx = (*(adapter)).hdd_ctx;
            vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
            tdls_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
            ret = ((22 as i32)).wrapping_neg();
            is_mlo_vdev = ((1 as i32)) != 0;
            if (!(!(hdd_ctx).is_null())) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd_ctx is null\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_tdls_send_mgmt_on_active_link\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            if (!(!((*(hdd_ctx)).psoc).is_null())) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_tdls_send_mgmt_on_active_link\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((87 as i32)) as u32), ((b"wlan_cfg80211_tdls_send_mgmt_on_active_link\0".as_ptr()) as *const u8));
            if (!(!(vdev).is_null())) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_tdls_send_mgmt_on_active_link\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            if (!(wlan_vdev_mlme_is_mlo_vdev(vdev))) {
                tdls_vdev = vdev;
                is_mlo_vdev = ((0 as i32)) != 0;
                break '__lbl_end;
            }
            vdev_id = ucfg_mlo_get_active_vdev_id(vdev);
            if ((((vdev_id) as i32)) == ((255 as i32))) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev id is not valid\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_tdls_send_mgmt_on_active_link\0".as_ptr()) as *const u8));
                break '__lbl_ref_rel;
            }
            tdls_vdev = wlan_objmgr_get_vdev_by_id_from_psoc((*(hdd_ctx)).psoc, vdev_id, (((87 as i32)) as u32));
            if (!(!(tdls_vdev).is_null())) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is not found for id %d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_tdls_send_mgmt_on_active_link\0".as_ptr()) as *const u8), ((vdev_id) as i32));
                break '__lbl_ref_rel;
            }
        } // label: end
        if ((((((action_code) as i32)) == ((10 as i32)))) && ((((ucfg_tdls_discovery_on_going(tdls_vdev)) as i32)) != 0)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: discovery request is going\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_tdls_send_mgmt_on_active_link\0".as_ptr()) as *const u8));
            ret = ((11 as i32)).wrapping_neg();
            break '__lbl_ref_rel;
        }
        ret = wlan_cfg80211_tdls_mgmt(tdls_vdev, peer, action_code, dialog_token, status_code, peer_capability, buf, len, link_id);
    } // label: ref_rel
    if !(vdev).is_null() {
        wlan_objmgr_vdev_release_ref(vdev, (((87 as i32)) as u32));
    }
    if (((((is_mlo_vdev) as i32)) != 0) && (!(tdls_vdev).is_null())) {
        wlan_objmgr_vdev_release_ref(tdls_vdev, (((87 as i32)) as u32));
    }
    return ret;
    0 as i32
}

// source line 1307
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_tdls_mgmt_mlo(mut adapter: *mut hdd_adapter, mut peer: *const u8, mut action_code: u8, mut dialog_token: u8, mut status_code: u16, mut peer_capability: u32, mut buf: *const u8, mut len: u64, mut link_id: i32) -> i32 {
    let mut hdd_ctx: *mut hdd_context = (*(adapter)).hdd_ctx;
    let mut tdls_link_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut mlo_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut is_mlo_vdev: bool = false;
    let mut link_id_vdev: bool = ((0 as i32)) != 0;
    let mut dis_req_more: bool = ((0 as i32)) != 0;
    let mut i: u8 = 0 as u8;
    let mut ret: i32 = (0 as i32);
    if (!(!(hdd_ctx).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd_ctx is null\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_tdls_mgmt_mlo\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((22 as i32)).wrapping_neg();
    }
    vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((87 as i32)) as u32), ((b"wlan_cfg80211_tdls_mgmt_mlo\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((wlan_vdev_is_up(vdev)) != ((0 as u32))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STA is not connected\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_tdls_mgmt_mlo\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        __hdd_objmgr_put_vdev_by_user(vdev, (((87 as i32)) as u32), ((b"wlan_cfg80211_tdls_mgmt_mlo\0".as_ptr()) as *const u8));
        return ((11 as i32)).wrapping_neg();
    }
    is_mlo_vdev = wlan_vdev_mlme_is_mlo_vdev(vdev);
    if is_mlo_vdev {
        tdls_link_vdev = ucfg_tdls_get_tdls_link_vdev(vdev, (((87 as i32)) as u32));
        if (!(!(tdls_link_vdev).is_null())) {
            if ((((action_code) as i32)) == ((14 as i32))) {
                __hdd_objmgr_put_vdev_by_user(vdev, (((87 as i32)) as u32), ((b"wlan_cfg80211_tdls_mgmt_mlo\0".as_ptr()) as *const u8));
                if ((link_id) < ((0 as i32))) {
                    { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: link id is invalid\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_tdls_mgmt_mlo\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                    return ((22 as i32)).wrapping_neg();
                }
                link_id_vdev = ((1 as i32)) != 0;
                vdev = wlan_key_get_link_vdev(adapter, (((87 as i32)) as u32), link_id);
                if (!(!(vdev).is_null())) {
                    { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_tdls_mgmt_mlo\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                    return ((22 as i32)).wrapping_neg();
                }
            } else {
                if ((((action_code) as i32)) == ((10 as i32))) {
                    if ucfg_tdls_discovery_on_going(vdev) {
                        __hdd_objmgr_put_vdev_by_user(vdev, (((87 as i32)) as u32), ((b"wlan_cfg80211_tdls_mgmt_mlo\0".as_ptr()) as *const u8));
                        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: discovery request is going on vdev %d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_tdls_mgmt_mlo\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                        return ((11 as i32)).wrapping_neg();
                    }
                    dis_req_more = ((1 as i32)) != 0;
                }
            }
        } else {
            __hdd_objmgr_put_vdev_by_user(vdev, (((87 as i32)) as u32), ((b"wlan_cfg80211_tdls_mgmt_mlo\0".as_ptr()) as *const u8));
            vdev = tdls_link_vdev;
        }
    }
    if dis_req_more {
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
                mlo_vdev = ucfg_tdls_get_mlo_vdev(vdev, i, (((87 as i32)) as u32));
                if (!(!(mlo_vdev).is_null())) {
                    { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mlo vdev is NULL\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_tdls_mgmt_mlo\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                    continue '__kf_loop_1;
                }
                if (((!(ucfg_tdls_is_vdev_allowed_to_tx(mlo_vdev)))) || ((!(wlan_hdd_is_tdls_allowed(hdd_ctx, mlo_vdev))))) {
                    ucfg_tdls_release_mlo_vdev(mlo_vdev, (((87 as i32)) as u32));
                    continue '__kf_loop_1;
                }
                ret = wlan_cfg80211_tdls_mgmt(mlo_vdev, peer, action_code, dialog_token, status_code, peer_capability, buf, len, link_id);
                ucfg_tdls_release_mlo_vdev(mlo_vdev, (((87 as i32)) as u32));
            }
        }
    } else {
        ret = wlan_cfg80211_tdls_mgmt(vdev, peer, action_code, dialog_token, status_code, peer_capability, buf, len, link_id);
    }
    if ((!(vdev).is_null()) && ((((link_id_vdev) as i32)) != 0)) {
        wlan_key_put_link_vdev(vdev, (((87 as i32)) as u32));
    } else {
        if !(tdls_link_vdev).is_null() {
            ucfg_tdls_put_tdls_link_vdev(tdls_link_vdev, (((87 as i32)) as u32));
        } else {
            __hdd_objmgr_put_vdev_by_user(vdev, (((87 as i32)) as u32), ((b"wlan_cfg80211_tdls_mgmt_mlo\0".as_ptr()) as *const u8));
        }
    }
    return ret;
}

// source line 1416
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_tdls_antenna_switch(mut vdev: *mut wlan_objmgr_vdev, mut mode: u32) -> i32 {
    let mut osif_priv: *mut vdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_osif_priv);
    let mut tdls_priv: *mut osif_tdls_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_tdls_vdev);
    let mut ret: i32 = 0 as i32;
    let mut rc: u64 = 0 as u64;
    '__lbl_error: {
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"wlan_tdls_antenna_switch\0".as_ptr()) as *const u8));
            return ((11 as i32)).wrapping_neg();
        }
        osif_priv = wlan_vdev_get_ospriv(vdev);
        if (((!(!(osif_priv).is_null()))) || ((!(!((*(osif_priv)).osif_tdls).is_null())))) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: osif priv or tdls priv is NULL\0".as_ptr()) as *const u8), ((b"wlan_tdls_antenna_switch\0".as_ptr()) as *const u8));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        tdls_priv = (*(osif_priv)).osif_tdls;
        reinit_completion((((&raw mut (*(tdls_priv)).tdls_antenna_switch_comp)) as *mut completion));
        ret = ((ucfg_tdls_antenna_switch(vdev, mode)) as i32);
        if (((0 as i32)) != (ret)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ucfg_tdls_antenna_switch failed err %d\0".as_ptr()) as *const u8), ((b"wlan_tdls_antenna_switch\0".as_ptr()) as *const u8), ret);
            ret = ((11 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        rc = wait_for_completion_timeout((((&raw mut (*(tdls_priv)).tdls_antenna_switch_comp)) as *mut completion), msecs_to_jiffies((((1000 as i32)) as u32)));
        if (!((rc) != 0)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: timeout for tdls antenna switch %ld\0".as_ptr()) as *const u8), ((b"wlan_tdls_antenna_switch\0".as_ptr()) as *const u8), rc);
            ret = ((11 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        ret = (*(tdls_priv)).tdls_antenna_switch_status;
        __qdf_trace_noop((((72 as i32)) as u32), ((b"tdls antenna switch status:%d\0".as_ptr()) as *const u8), ret);
    } // label: error
    return ret;
    0 as i32
}

// source line 1504
unsafe extern "C" fn wlan_cfg80211_tdls_indicate_discovery(mut ind: *mut tdls_osif_indication) {
    let mut osif_vdev: *mut vdev_osif_priv = wlan_vdev_get_ospriv((*(ind)).vdev);
    cfg80211_tdls_oper_request((*((*(osif_vdev)).wdev)).netdev, (((((&raw mut (*(ind)).peer_mac)) as *mut u8)) as *const u8), (0 as u32), (0 as u16), (3264 as u32));
}

// source line 1516
unsafe extern "C" fn wlan_cfg80211_tdls_indicate_setup(mut ind: *mut tdls_osif_indication) {
    let mut osif_vdev: *mut vdev_osif_priv = wlan_vdev_get_ospriv((*(ind)).vdev);
    __qdf_trace_noop((((72 as i32)) as u32), ((b"Indication to request TDLS setup\0".as_ptr()) as *const u8));
    cfg80211_tdls_oper_request((*((*(osif_vdev)).wdev)).netdev, (((((&raw mut (*(ind)).peer_mac)) as *mut u8)) as *const u8), (((1 as i32)) as u32), (0 as u16), (3264 as u32));
}

// source line 1529
unsafe extern "C" fn wlan_cfg80211_tdls_indicate_teardown(mut ind: *mut tdls_osif_indication) {
    let mut osif_vdev: *mut vdev_osif_priv = wlan_vdev_get_ospriv((*(ind)).vdev);
    __qdf_trace_noop((((72 as i32)) as u32), ((b"Teardown reason %d\0".as_ptr()) as *const u8), (((*(ind)).reason) as i32));
    cfg80211_tdls_oper_request((*((*(osif_vdev)).wdev)).netdev, (((((&raw mut (*(ind)).peer_mac)) as *mut u8)) as *const u8), (((2 as i32)) as u32), (*(ind)).reason, (3264 as u32));
}

// source line 1542
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_tdls_event_callback(mut user_data: *mut core::ffi::c_void, mut r#type: u32, mut ind: *mut tdls_osif_indication) {
    let mut osif_vdev: *mut vdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_osif_priv);
    let mut tdls_priv: *mut osif_tdls_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_tdls_vdev);
    if (((!(!(ind).is_null()))) || ((!(!((*(ind)).vdev).is_null())))) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ind: %pK\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_tdls_event_callback\0".as_ptr()) as *const u8), ind);
        return;
    }
    osif_vdev = wlan_vdev_get_ospriv((*(ind)).vdev);
    if (((!(!(osif_vdev).is_null()))) || ((!(!((*(osif_vdev)).osif_tdls).is_null())))) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: osif priv or tdls priv is NULL\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_tdls_event_callback\0".as_ptr()) as *const u8));
        return;
    }
    tdls_priv = (*(osif_vdev)).osif_tdls;
    match ((r#type) as i128) {
        1 => '__kf_sw_1: {
            (*(tdls_priv)).mgmt_tx_completion_status = (*(ind)).status;
            complete((((&raw mut (*(tdls_priv)).tdls_mgmt_comp)) as *mut completion));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            (*(tdls_priv)).tdls_add_peer_status = (*(ind)).status;
            complete((((&raw mut (*(tdls_priv)).tdls_add_peer_comp)) as *mut completion));
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            complete((((&raw mut (*(tdls_priv)).tdls_del_peer_comp)) as *mut completion));
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            wlan_cfg80211_tdls_indicate_discovery(ind);
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            wlan_cfg80211_tdls_indicate_teardown(ind);
            break '__kf_sw_1;
        },
        7 => '__kf_sw_1: {
            wlan_cfg80211_tdls_indicate_setup(ind);
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            (*(tdls_priv)).tdls_user_cmd_len = (*(ind)).status;
            complete((((&raw mut (*(tdls_priv)).tdls_user_cmd_comp)) as *mut completion));
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            (*(tdls_priv)).tdls_antenna_switch_status = (((*(ind)).status) as i32);
            complete((((&raw mut (*(tdls_priv)).tdls_antenna_switch_comp)) as *mut completion));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
}

