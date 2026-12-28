// ===========================================================================
// LAYER 1: Module Core Logic — wlan_ll_lt_sap_main
// Source: qcom/opensource/wlan/qcacld-3.0/components/umac/mlme/sap/ll_sap/core/src/wlan_ll_lt_sap_main.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 30
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ll_lt_sap_is_supported(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut psoc_ll_sap_obj: *mut ll_sap_psoc_priv_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((52 as i32)) as u32))) as *mut ll_sap_psoc_priv_obj);
    if (!(!(psoc_ll_sap_obj).is_null())) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid psoc ll sap priv obj\0".as_ptr()) as *const u8), ((b"ll_lt_sap_is_supported\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (*(psoc_ll_sap_obj)).is_ll_lt_sap_supported;
}

// source line 45
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ll_lt_sap_extract_ll_sap_cap(mut psoc: *mut wlan_objmgr_psoc) {
    let mut wmi_handle: *mut wmi_unified = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wmi_unified);
    let mut psoc_ll_sap_obj: *mut ll_sap_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ll_sap_psoc_priv_obj);
    wmi_handle = get_wmi_unified_hdl_from_psoc(psoc);
    if (!(!(wmi_handle).is_null())) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid WMI handle\0".as_ptr()) as *const u8), ((b"ll_lt_sap_extract_ll_sap_cap\0".as_ptr()) as *const u8));
        return;
    }
    psoc_ll_sap_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((52 as i32)) as u32))) as *mut ll_sap_psoc_priv_obj);
    if (!(!(psoc_ll_sap_obj).is_null())) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid psoc ll sap priv obj\0".as_ptr()) as *const u8), ((b"ll_lt_sap_extract_ll_sap_cap\0".as_ptr()) as *const u8));
        return;
    }
    (*(psoc_ll_sap_obj)).is_ll_lt_sap_supported = wmi_service_enabled(wmi_handle, (((305 as i32)) as u32));
    (*(psoc_ll_sap_obj)).is_beared_switch_required = ((1 as i32)) != 0;
}

// source line 74
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ll_lt_sap_get_bearer_switch_cap_for_csa(mut psoc: *mut wlan_objmgr_psoc) -> bool {
    let mut psoc_ll_sap_obj: *mut ll_sap_psoc_priv_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((52 as i32)) as u32))) as *mut ll_sap_psoc_priv_obj);
    if (!(!(psoc_ll_sap_obj).is_null())) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid psoc ll sap priv obj\0".as_ptr()) as *const u8), ((b"ll_lt_sap_get_bearer_switch_cap_for_csa\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return (*(psoc_ll_sap_obj)).is_beared_switch_required;
}

// source line 100
unsafe extern "C" fn ll_lt_sap_get_sorted_user_config_acs_ch_list(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut ch_info: *mut sap_sel_ch_info) -> u32 {
    let mut filter: *mut scan_filter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_filter);
    let mut list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = 0 as u32;
    '__lbl_rel_ref: {
        list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
        status = (((16 as i32)) as u32);
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((105 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev for vdev_id %d\0".as_ptr()) as *const u8), ((b"ll_lt_sap_get_sorted_user_config_acs_ch_list\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            return (((16 as i32)) as u32);
        }
        pdev = wlan_vdev_get_pdev(vdev);
        filter = ((__qdf_mem_malloc((728u64), ((b"ll_lt_sap_get_sorted_user_config_acs_ch_list\0".as_ptr()) as *const u8), (((121 as i32)) as u32))) as *mut scan_filter);
        if (!(!(filter).is_null())) {
            break '__lbl_rel_ref;
        }
        status = wlan_sap_get_user_config_acs_ch_list(vdev_id, filter);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d failed to get user config acs ch_list\0".as_ptr()) as *const u8), ((b"ll_lt_sap_get_sorted_user_config_acs_ch_list\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            __qdf_mem_free(((filter) as *mut core::ffi::c_void));
            break '__lbl_rel_ref;
        }
        list = wlan_scan_get_result(pdev, filter);
        __qdf_mem_free(((filter) as *mut core::ffi::c_void));
        if (!(!(list).is_null())) {
            break '__lbl_rel_ref;
        }
        status = wlan_ll_sap_sort_channel_list(vdev_id, list, ch_info);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d failed to sort sap channel list\0".as_ptr()) as *const u8), ((b"ll_lt_sap_get_sorted_user_config_acs_ch_list\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            break '__lbl_rel_ref;
        }
        wlan_scan_purge_results(list);
    } // label: rel_ref
    wlan_objmgr_vdev_release_ref(vdev, (((105 as i32)) as u32));
    return status;
    0 as u32
}

// source line 155
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ll_lt_sap_init(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut ll_sap_obj: *mut ll_sap_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ll_sap_vdev_priv_obj);
    let mut status: u32 = 0 as u32;
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    let mut bs_ctx: *mut bearer_switch_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bearer_switch_info);
    '__lbl_bs_sm_failed: {
        ll_sap_obj = ll_sap_get_vdev_priv_obj(vdev);
        if (!(!(ll_sap_obj).is_null())) {
            qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d ll_sap obj null\0".as_ptr()) as *const u8), ((b"ll_lt_sap_init\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
            return (((4 as i32)) as u32);
        }
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
                (*((((&raw mut (*(ll_sap_obj)).high_ap_availability_cookie)) as *mut u16)).wrapping_offset((i) as isize)) = (((65535 as i32)) as u16);
            }
        }
        bs_ctx = ((__qdf_mem_malloc((760u64), ((b"ll_lt_sap_init\0".as_ptr()) as *const u8), (((174 as i32)) as u32))) as *mut bearer_switch_info);
        if (!(!(bs_ctx).is_null())) {
            return (((2 as i32)) as u32);
        }
        (*(ll_sap_obj)).bearer_switch_ctx = bs_ctx;
        qdf_atomic_init((((&raw mut (*(bs_ctx)).request_id)) as *mut atomic_t));
        {
            i = (0 as u8);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((6 as i32)))) { break '__kf_loop_2; }
                {
                    j = (0 as u8);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as i32)) < ((6 as i32)))) { break '__kf_loop_3; }
                        qdf_atomic_init((((((((((((&raw mut (*(bs_ctx)).ref_count)) as *mut [atomic_t; 6])).wrapping_offset((i) as isize))) as *mut atomic_t)).wrapping_offset((j) as isize))) as *mut atomic_t));
                    }
                }
            }
        }
        qdf_atomic_init((((&raw mut (*(bs_ctx)).fw_ref_count)) as *mut atomic_t));
        qdf_atomic_init((((&raw mut (*(bs_ctx)).total_ref_count)) as *mut atomic_t));
        (*(bs_ctx)).vdev = vdev;
        status = bs_sm_create(bs_ctx);
        if (((0 as u32)) != (status)) {
            break '__lbl_bs_sm_failed;
        }
        __qdf_trace_noop((((161 as i32)) as u32), ((b"vdev %d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        return (0 as u32);
    } // label: bs_sm_failed
    __qdf_mem_free((((*(ll_sap_obj)).bearer_switch_ctx) as *mut core::ffi::c_void));
    (*(ll_sap_obj)).bearer_switch_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bearer_switch_info);
    return status;
    0 as u32
}

// source line 206
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ll_lt_sap_deinit(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut ll_sap_obj: *mut ll_sap_vdev_priv_obj = ll_sap_get_vdev_priv_obj(vdev);
    if (!(!(ll_sap_obj).is_null())) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d ll_sap obj null\0".as_ptr()) as *const u8), ((b"ll_lt_sap_deinit\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        return (((4 as i32)) as u32);
    }
    if (!(!((*(ll_sap_obj)).bearer_switch_ctx).is_null())) {
        __qdf_trace_noop((((161 as i32)) as u32), ((b"vdev %d Bearer switch context is NULL\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        return (((4 as i32)) as u32);
    }
    bs_sm_destroy((*(ll_sap_obj)).bearer_switch_ctx);
    __qdf_mem_free((((*(ll_sap_obj)).bearer_switch_ctx) as *mut core::ffi::c_void));
    (*(ll_sap_obj)).bearer_switch_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut bearer_switch_info);
    __qdf_trace_noop((((161 as i32)) as u32), ((b"vdev %d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
    return (0 as u32);
}

// source line 234
unsafe extern "C" fn ll_lt_sap_get_oldest_entry_index(mut list: *mut wlan_ll_lt_sap_avoid_freq) -> u8 {
    let mut oldest_entry_idx: u8 = (0 as u8);
    let mut i: u8 = 0 as u8;
    let mut oldest_entry_timestamp: u64 = ((*((((&raw mut (*(list)).freq_list)) as *mut store_freq_list)).wrapping_offset(((0 as i32)) as isize))).timestamp;
    {
        i = (((1 as i32)) as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
            if qdf_system_time_after(oldest_entry_timestamp, ((*((((&raw mut (*(list)).freq_list)) as *mut store_freq_list)).wrapping_offset((i) as isize))).timestamp) {
                oldest_entry_idx = i;
                oldest_entry_timestamp = ((*((((&raw mut (*(list)).freq_list)) as *mut store_freq_list)).wrapping_offset((i) as isize))).timestamp;
            }
        }
    }
    return oldest_entry_idx;
}

// source line 253
unsafe extern "C" fn ll_lt_sap_store_curr_chan_in_db(mut ll_sap_psoc_obj: *mut ll_sap_psoc_priv_obj, mut freq: u32) {
    let mut i: u8 = 0 as u8;
    if ((((((*(ll_sap_psoc_obj)).avoid_freq).stored_num_ch) as i32)) >= ((3 as i32))) {
        i = ll_lt_sap_get_oldest_entry_index((((&raw mut (*(ll_sap_psoc_obj)).avoid_freq)) as *mut wlan_ll_lt_sap_avoid_freq));
        ((*((((&raw mut ((*(ll_sap_psoc_obj)).avoid_freq).freq_list)) as *mut store_freq_list)).wrapping_offset((i) as isize))).freq = freq;
        ((*((((&raw mut ((*(ll_sap_psoc_obj)).avoid_freq).freq_list)) as *mut store_freq_list)).wrapping_offset((i) as isize))).timestamp = qdf_get_time_of_the_day_ms();
        return;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
            if (((!((((*((((&raw mut ((*(ll_sap_psoc_obj)).avoid_freq).freq_list)) as *mut store_freq_list)).wrapping_offset((i) as isize))).freq) != 0))) && ((!((((*((((&raw mut ((*(ll_sap_psoc_obj)).avoid_freq).freq_list)) as *mut store_freq_list)).wrapping_offset((i) as isize))).timestamp) != 0)))) {
                ((*((((&raw mut ((*(ll_sap_psoc_obj)).avoid_freq).freq_list)) as *mut store_freq_list)).wrapping_offset((i) as isize))).freq = freq;
                ((*((((&raw mut ((*(ll_sap_psoc_obj)).avoid_freq).freq_list)) as *mut store_freq_list)).wrapping_offset((i) as isize))).timestamp = qdf_get_time_of_the_day_ms();
                { let __lp = ((&raw mut ((*(ll_sap_psoc_obj)).avoid_freq).stored_num_ch)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                return;
            }
        }
    }
}

// source line 280
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ll_lt_sap_is_freq_in_avoid_list(mut ll_sap_psoc_obj: *mut ll_sap_psoc_priv_obj, mut freq: u32) -> bool {
    let mut i: u8 = 0 as u8;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
            if ((freq) == (((*((((&raw mut ((*(ll_sap_psoc_obj)).avoid_freq).freq_list)) as *mut store_freq_list)).wrapping_offset((i) as isize))).freq)) {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 296
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ll_lt_sap_flush_old_entries(mut ll_sap_psoc_obj: *mut ll_sap_psoc_priv_obj) {
    let mut i: u8 = 0 as u8;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
            if (((((*((((&raw mut ((*(ll_sap_psoc_obj)).avoid_freq).freq_list)) as *mut store_freq_list)).wrapping_offset((i) as isize))).timestamp) != 0) && ((((qdf_system_time_after(qdf_get_time_of_the_day_ms(), ((((*((((&raw mut ((*(ll_sap_psoc_obj)).avoid_freq).freq_list)) as *mut store_freq_list)).wrapping_offset((i) as isize))).timestamp).wrapping_add((((300000 as i32)) as u64))))) as i32)) != 0)) {
                ((*((((&raw mut ((*(ll_sap_psoc_obj)).avoid_freq).freq_list)) as *mut store_freq_list)).wrapping_offset((i) as isize))).timestamp = (0 as u64);
                ((*((((&raw mut ((*(ll_sap_psoc_obj)).avoid_freq).freq_list)) as *mut store_freq_list)).wrapping_offset((i) as isize))).freq = (0 as u32);
                { let __lp = ((&raw mut ((*(ll_sap_psoc_obj)).avoid_freq).stored_num_ch)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            }
        }
    }
}

// source line 315
unsafe extern "C" fn ll_lt_sap_dump_stored_freq_list(mut ll_sap_psoc_obj: *mut ll_sap_psoc_priv_obj) {
    let mut freq_list: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut i: u8 = (0 as u8);
    let mut len: u8 = (0 as u8);
    freq_list = ((__qdf_mem_malloc((((100 as i32)) as u64), ((b"ll_lt_sap_dump_stored_freq_list\0".as_ptr()) as *const u8), (((320 as i32)) as u32))) as *mut u8);
    if (!(!(freq_list).is_null())) {
        return;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
            if (((*((((&raw mut ((*(ll_sap_psoc_obj)).avoid_freq).freq_list)) as *mut store_freq_list)).wrapping_offset((i) as isize))).freq) != 0 {
                { let __old = len; let __nv = __old.wrapping_add(((scnprintf((freq_list).wrapping_offset((((len) as i32)) as isize), (((((100 as i32)).wrapping_sub(((len) as i32)))) as u64), ((b"%d[%lu] \0".as_ptr()) as *const u8), ((*((((&raw mut ((*(ll_sap_psoc_obj)).avoid_freq).freq_list)) as *mut store_freq_list)).wrapping_offset((i) as isize))).freq, ((*((((&raw mut ((*(ll_sap_psoc_obj)).avoid_freq).freq_list)) as *mut store_freq_list)).wrapping_offset((i) as isize))).timestamp)) as u8)); len = __nv; __nv };
            }
        }
    }
    __qdf_trace_noop((((161 as i32)) as u32), ((b"freq[timestamp]: %s\0".as_ptr()) as *const u8), freq_list);
    __qdf_mem_free(((freq_list) as *mut core::ffi::c_void));
}

// source line 339
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ll_lt_store_to_avoid_list_and_flush_old(mut psoc: *mut wlan_objmgr_psoc, mut freq: u32, mut csa_src: u32) {
    let mut ll_sap_psoc_obj: *mut ll_sap_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ll_sap_psoc_priv_obj);
    let mut num_ch: u8 = 0 as u8;
    ll_sap_psoc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((52 as i32)) as u32))) as *mut ll_sap_psoc_priv_obj);
    if (!(!(ll_sap_psoc_obj).is_null())) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_ll_sap_obj is null\0".as_ptr()) as *const u8), ((b"ll_lt_store_to_avoid_list_and_flush_old\0".as_ptr()) as *const u8));
        return;
    }
    num_ch = ((*(ll_sap_psoc_obj)).avoid_freq).stored_num_ch;
    ll_lt_sap_flush_old_entries(ll_sap_psoc_obj);
    if (((freq) != 0) && (((csa_src) == ((((1 as i32)) as u32))))) {
        ll_lt_sap_store_curr_chan_in_db(ll_sap_psoc_obj, freq);
    }
    if ((((((csa_src) != ((((1 as i32)) as u32)))) && ((((num_ch) as i32)) != 0))) || (((((num_ch) as i32)) != (((((*(ll_sap_psoc_obj)).avoid_freq).stored_num_ch) as i32))))) {
        __qdf_trace_noop((((161 as i32)) as u32), ((b"src %d old count %d new count %d\0".as_ptr()) as *const u8), csa_src, ((num_ch) as i32), ((((*(ll_sap_psoc_obj)).avoid_freq).stored_num_ch) as i32));
        ll_lt_sap_dump_stored_freq_list(ll_sap_psoc_obj);
    }
}

// source line 374
unsafe extern "C" fn ll_lt_sap_update_mac_freq(mut freq_list: *mut wlan_ll_lt_sap_mac_freq, mut sbs_cut_off_freq: u32, mut given_freq: u32, mut given_weight: u32) {
    if (((((((wlan_reg_is_5ghz_ch_freq(given_freq)) as i32)) != 0) && ((((((sbs_cut_off_freq) != 0) && (((given_freq) < (sbs_cut_off_freq))))) || ((!((sbs_cut_off_freq) != 0))))))) && ((!(((*(freq_list)).freq_5GHz_low) != 0)))) {
        (*(freq_list)).freq_5GHz_low = given_freq;
        (*(freq_list)).weight_5GHz_low = given_weight;
        if (!((sbs_cut_off_freq) != 0)) {
            (*(freq_list)).freq_5GHz_high = given_freq;
            (*(freq_list)).weight_5GHz_high = given_weight;
        }
    } else {
        if (((((((wlan_reg_is_5ghz_ch_freq(given_freq)) as i32)) != 0) && ((((((sbs_cut_off_freq) != 0) && (((given_freq) > (sbs_cut_off_freq))))) || ((!((sbs_cut_off_freq) != 0))))))) && ((!(((*(freq_list)).freq_5GHz_high) != 0)))) {
            (*(freq_list)).freq_5GHz_high = given_freq;
            (*(freq_list)).weight_5GHz_high = given_weight;
            if (!((sbs_cut_off_freq) != 0)) {
                (*(freq_list)).freq_5GHz_low = given_freq;
                (*(freq_list)).weight_5GHz_low = given_weight;
            }
        } else {
            if (((((wlan_reg_is_6ghz_chan_freq(((given_freq) as u16))) as i32)) != 0) && ((!(((*(freq_list)).freq_6GHz) != 0)))) {
                (*(freq_list)).freq_6GHz = given_freq;
                (*(freq_list)).weight_6GHz = given_weight;
            }
        }
    }
}

// source line 416
unsafe extern "C" fn ll_lt_sap_update_freq_list(mut psoc: *mut wlan_objmgr_psoc, mut ch_param: *mut sap_sel_ch_info, mut freq_list: *mut wlan_ll_lt_sap_freq_list, mut pcl: *mut policy_mgr_pcl_list, mut info: *mut connection_info, mut connection_count: u8, mut vdev_id: u8) {
    let mut freq: u32 = 0 as u32;
    let mut sbs_cut_off_freq: u32 = 0 as u32;
    let mut same_mac_freq: u32 = 0 as u32;
    let mut standalone_mac_freq: u32 = 0 as u32;
    let mut i: u8 = (0 as u8);
    let mut count: u8 = 0 as u8;
    let mut weight: u32 = 0 as u32;
    let mut con_mode: u32 = (((8 as i32)) as u32);
    sbs_cut_off_freq = policy_mgr_get_sbs_cut_off_freq(psoc);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(ch_param)).num_ch) as i32)))) { break '__kf_loop_1; }
            if (!(((*((*(ch_param)).ch_info).wrapping_offset((i) as isize))).valid)) {
                continue '__kf_loop_1;
            }
            freq = ((*((*(ch_param)).ch_info).wrapping_offset((i) as isize))).chan_freq;
            weight = ((*((*(ch_param)).ch_info).wrapping_offset((i) as isize))).weight;
            if (((*(freq_list)).prev_freq) == (freq)) {
                continue '__kf_loop_1;
            }
            if (!(wlan_ll_sap_freq_present_in_pcl(pcl, freq))) {
                continue '__kf_loop_1;
            }
            if (!(((*(freq_list)).best_freq) != 0)) {
                (*(freq_list)).best_freq = freq;
                (*(freq_list)).weight_best_freq = weight;
            }
            if (!((connection_count) != 0)) {
                break '__kf_loop_1;
            }
            if ((weight) > ((((20000 as i32)) as u32))) {
                continue '__kf_loop_1;
            }
            same_mac_freq = (0 as u32);
            standalone_mac_freq = (0 as u32);
            {
                count = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }; }
                    if !(((((count) as i32)) < (((connection_count) as i32)))) { break '__kf_loop_2; }
                    if ((freq) == (((*(info).wrapping_offset((count) as isize))).ch_freq)) {
                        same_mac_freq = (0 as u32);
                        standalone_mac_freq = (0 as u32);
                        break '__kf_loop_2;
                    }
                    if policy_mgr_2_freq_always_on_same_mac(psoc, freq, ((*(info).wrapping_offset((count) as isize))).ch_freq) {
                        con_mode = policy_mgr_get_mode_by_vdev_id(psoc, ((*(info).wrapping_offset((count) as isize))).vdev_id);
                        if ((((con_mode) == ((((1 as i32)) as u32)))) || ((same_mac_freq) != 0)) {
                            same_mac_freq = (0 as u32);
                            standalone_mac_freq = (0 as u32);
                            break '__kf_loop_2;
                        }
                        same_mac_freq = freq;
                    } else {
                        if (!((standalone_mac_freq) != 0)) {
                            standalone_mac_freq = freq;
                        }
                    }
                }
            }
            if (same_mac_freq) != 0 {
                ll_lt_sap_update_mac_freq((((&raw mut (*(freq_list)).shared_mac)) as *mut wlan_ll_lt_sap_mac_freq), sbs_cut_off_freq, same_mac_freq, weight);
            } else {
                if (standalone_mac_freq) != 0 {
                    ll_lt_sap_update_mac_freq((((&raw mut (*(freq_list)).standalone_mac)) as *mut wlan_ll_lt_sap_mac_freq), sbs_cut_off_freq, standalone_mac_freq, weight);
                }
            }
            if (((((((((((((*(freq_list)).shared_mac).freq_5GHz_low) != 0) && ((((*(freq_list)).shared_mac).freq_5GHz_high) != 0))) && ((((*(freq_list)).shared_mac).freq_6GHz) != 0))) && ((((*(freq_list)).standalone_mac).freq_5GHz_low) != 0))) && ((((*(freq_list)).standalone_mac).freq_5GHz_high) != 0))) && ((((*(freq_list)).standalone_mac).freq_6GHz) != 0)) {
                break '__kf_loop_1;
            }
        }
    }
    __qdf_trace_noop((((161 as i32)) as u32), ((b"vdev %d, best %d[%d] Shared: low %d[%d] high %d[%d] 6Ghz %d[%d], Standalone: low %d[%d] high %d[%d] 6Ghz %d[%d], prev %d, existing connection cnt %d\0".as_ptr()) as *const u8), ((vdev_id) as i32), (*(freq_list)).best_freq, (*(freq_list)).weight_best_freq, ((*(freq_list)).shared_mac).freq_5GHz_low, ((*(freq_list)).shared_mac).weight_5GHz_low, ((*(freq_list)).shared_mac).freq_5GHz_high, ((*(freq_list)).shared_mac).weight_5GHz_high, ((*(freq_list)).shared_mac).freq_6GHz, ((*(freq_list)).shared_mac).weight_6GHz, ((*(freq_list)).standalone_mac).freq_5GHz_low, ((*(freq_list)).standalone_mac).weight_5GHz_low, ((*(freq_list)).standalone_mac).freq_5GHz_high, ((*(freq_list)).standalone_mac).weight_5GHz_high, ((*(freq_list)).standalone_mac).freq_6GHz, ((*(freq_list)).standalone_mac).weight_6GHz, (*(freq_list)).prev_freq, ((connection_count) as i32));
}

// source line 582
unsafe extern "C" fn ll_lt_sap_get_allowed_freq_list(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut ch_param: *mut sap_sel_ch_info, mut freq_list: *mut wlan_ll_lt_sap_freq_list, mut csa_src: u32) -> u32 {
    let mut conn_info: [connection_info; 4] = core::mem::zeroed::<[connection_info; 4]>();
    let mut count: u8 = 0 as u8;
    let mut pcl: *mut policy_mgr_pcl_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_mgr_pcl_list);
    let mut status: u32 = 0 as u32;
    '__lbl_end: {
        pcl = ((__qdf_mem_malloc((516u64), ((b"ll_lt_sap_get_allowed_freq_list\0".as_ptr()) as *const u8), (((594 as i32)) as u32))) as *mut policy_mgr_pcl_list);
        if (!(!(pcl).is_null())) {
            return (((16 as i32)) as u32);
        }
        ll_lt_store_to_avoid_list_and_flush_old(psoc, (*(freq_list)).prev_freq, csa_src);
        status = policy_mgr_get_pcl_ch_list_for_ll_sap(psoc, pcl, vdev_id, (((&raw mut (conn_info))) as *mut connection_info), (((&raw mut (count))) as *mut u8));
        if (((0 as u32)) != (status)) {
            break '__lbl_end;
        }
        ll_lt_sap_update_freq_list(psoc, ch_param, freq_list, pcl, (((&raw mut (conn_info))) as *mut connection_info), count, vdev_id);
        status = (0 as u32);
    } // label: end
    __qdf_mem_free(((pcl) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 615
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ll_lt_sap_get_freq_list(mut psoc: *mut wlan_objmgr_psoc, mut freq_list: *mut wlan_ll_lt_sap_freq_list, mut vdev_id: u8, mut csa_src: u32) -> u32 {
    let mut ch_param: sap_sel_ch_info = core::mem::zeroed::<sap_sel_ch_info>();
    let mut status: u32 = 0 as u32;
    '__lbl_release_mem: {
        ch_param = { let mut __init: sap_sel_ch_info = core::mem::zeroed();
__init.ch_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sap_ch_info);
__init.num_ch = (0 as u8);
__init };
        status = ll_lt_sap_get_sorted_user_config_acs_ch_list(psoc, vdev_id, (((&raw mut (ch_param))) as *mut sap_sel_ch_info));
        if (((!(((ch_param).num_ch) != 0))) || ((((0 as u32)) != (status)))) {
            break '__lbl_release_mem;
        }
        status = ll_lt_sap_get_allowed_freq_list(psoc, vdev_id, (((&raw mut (ch_param))) as *mut sap_sel_ch_info), freq_list, csa_src);
    } // label: release_mem
    wlan_ll_sap_free_chan_info((((&raw mut (ch_param))) as *mut sap_sel_ch_info));
    return status;
    0 as u32
}

// source line 643
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ll_lt_sap_get_valid_freq(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut curr_freq: u32, mut csa_src: u32) -> u32 {
    let mut freq_list: wlan_ll_lt_sap_freq_list = core::mem::zeroed::<wlan_ll_lt_sap_freq_list>();
    qdf_mem_zero((((((&raw mut (freq_list))) as *mut wlan_ll_lt_sap_freq_list)) as *mut core::ffi::c_void), (((60u64)) as u32));
    (freq_list).prev_freq = curr_freq;
    ll_lt_sap_get_freq_list(psoc, (((&raw mut (freq_list))) as *mut wlan_ll_lt_sap_freq_list), vdev_id, csa_src);
    if (((freq_list).standalone_mac).freq_5GHz_low) != 0 {
        return ((freq_list).standalone_mac).freq_5GHz_low;
    }
    if (((freq_list).shared_mac).freq_5GHz_low) != 0 {
        return ((freq_list).shared_mac).freq_5GHz_low;
    }
    if (((freq_list).standalone_mac).freq_6GHz) != 0 {
        return ((freq_list).standalone_mac).freq_6GHz;
    }
    if (((freq_list).standalone_mac).freq_5GHz_high) != 0 {
        return ((freq_list).standalone_mac).freq_5GHz_high;
    }
    if (((freq_list).shared_mac).freq_6GHz) != 0 {
        return ((freq_list).shared_mac).freq_6GHz;
    }
    if (((freq_list).shared_mac).freq_5GHz_high) != 0 {
        return ((freq_list).shared_mac).freq_5GHz_high;
    }
    return (freq_list).best_freq;
}

// source line 671
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ll_lt_sap_high_ap_availability_ser_cmd_remove(mut vdev: *mut wlan_objmgr_vdev, mut r#type: u32) {
    let mut cmd: wlan_serialization_queued_cmd_info = { let mut __init: wlan_serialization_queued_cmd_info = core::mem::zeroed();
__init.requestor = (0 as u32);
__init };
    (cmd).cmd_type = r#type;
    (cmd).cmd_id = (0 as u32);
    (cmd).vdev = vdev;
    wlan_serialization_remove_cmd((((&raw mut (cmd))) as *mut wlan_serialization_queued_cmd_info));
}

// source line 685
unsafe extern "C" fn ll_lt_sap_high_ap_availability_process(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut ll_sap_oob_connect_request) -> u32 {
    let mut new_cookie: u16 = 0 as u16;
    let mut i: u8 = 0 as u8;
    let mut tx_ops: *mut wlan_ll_sap_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ll_sap_tx_ops);
    let mut osif_cbk: *mut ll_sap_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ll_sap_ops);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut psoc_ll_sap_obj: *mut ll_sap_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ll_sap_psoc_priv_obj);
    let mut ll_sap_obj: *mut ll_sap_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ll_sap_vdev_priv_obj);
    let mut status: u32 = 0 as u32;
    '__lbl_end: {
        status = (0 as u32);
        ll_sap_obj = ll_sap_get_vdev_priv_obj(vdev);
        if (!(!(ll_sap_obj).is_null())) {
            qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d ll_sap obj null\0".as_ptr()) as *const u8), ((b"ll_lt_sap_high_ap_availability_process\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
            status = (((4 as i32)) as u32);
            break '__lbl_end;
        }
        psoc = wlan_vdev_get_psoc(vdev);
        psoc_ll_sap_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((52 as i32)) as u32))) as *mut ll_sap_psoc_priv_obj);
        if (!(!(psoc_ll_sap_obj).is_null())) {
            qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_ll_sap_obj is null\0".as_ptr()) as *const u8), ((b"ll_lt_sap_high_ap_availability_process\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_end;
        }
        tx_ops = (((&raw mut (*(psoc_ll_sap_obj)).tx_ops)) as *mut wlan_ll_sap_tx_ops);
        if (!(((*(tx_ops)).send_oob_connect_request).is_some())) {
            qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: send_oob_connect_request op is NULL\0".as_ptr()) as *const u8), ((b"ll_lt_sap_high_ap_availability_process\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_end;
        }
        status = (((*(tx_ops)).send_oob_connect_request).unwrap_unchecked())(psoc, req);
        if (((0 as u32)) != (status)) {
            break '__lbl_end;
        }
        if (((*(req)).operation) == ((0 as u32))) {
            {
                i = (0 as u8);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
                    if (((((*((((&raw mut (*(ll_sap_obj)).high_ap_availability_cookie)) as *mut u16)).wrapping_offset((i) as isize))) as i32)) == ((65535 as i32))) {
                        break '__kf_loop_1;
                    }
                }
            }
            if ((((i) as i32)) == ((2 as i32))) {
                __qdf_trace_noop((((161 as i32)) as u32), ((b"Invalid high AP availability request\0".as_ptr()) as *const u8));
                status = (((4 as i32)) as u32);
                break '__lbl_end;
            }
            qdf_get_random_bytes((((((&raw mut (new_cookie))) as *mut u16)) as *mut core::ffi::c_void), (((2u64)) as i32));
            __qdf_trace_noop((((161 as i32)) as u32), ((b"LL_LT_SAP vdev %d high ap availability cookie %d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), ((new_cookie) as i32));
            (*((((&raw mut (*(ll_sap_obj)).high_ap_availability_cookie)) as *mut u16)).wrapping_offset((i) as isize)) = new_cookie;
            osif_cbk = ll_sap_get_osif_cbk();
            if ((!(osif_cbk).is_null()) && (((*(osif_cbk)).ll_sap_send_high_ap_availability_resp_cb).is_some())) {
                (((*(osif_cbk)).ll_sap_send_high_ap_availability_resp_cb).unwrap_unchecked())(vdev, (*(req)).operation, new_cookie);
            }
        }
    } // label: end
    return status;
    0 as u32
}

// source line 762
unsafe extern "C" fn ll_lt_sap_high_ap_availability_ser_cb(mut cmd: *mut wlan_serialization_command, mut reason: u32) -> u32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut req: *mut ll_sap_oob_connect_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ll_sap_oob_connect_request);
    let mut status: u32 = (0 as u32);
    if (((!(!(cmd).is_null()))) || ((!(!((*(cmd)).umac_cmd).is_null())))) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL ser cmd\0".as_ptr()) as *const u8), ((b"ll_lt_sap_high_ap_availability_ser_cb\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    req = (((*(cmd)).umac_cmd) as *mut ll_sap_oob_connect_request);
    vdev = (*(cmd)).vdev;
    match ((reason) as i128) {
        0 => '__kf_sw_1: {
            status = ll_lt_sap_high_ap_availability_process(vdev, req);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ll_lt_sap ser cmd cancelled\0".as_ptr()) as *const u8), ((b"ll_lt_sap_high_ap_availability_ser_cb\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            wlan_objmgr_vdev_release_ref((*(cmd)).vdev, (((105 as i32)) as u32));
            __qdf_mem_free(((req) as *mut core::ffi::c_void));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            status = (((4 as i32)) as u32);
            break '__kf_sw_1;
        },
    }
    return status;
}

// source line 805
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ll_lt_sap_high_ap_availability(mut vdev: *mut wlan_objmgr_vdev, mut operation: u32, mut duration: u32, mut cookie: u16) -> u32 {
    let mut req: *mut ll_sap_oob_connect_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ll_sap_oob_connect_request);
    let mut cmd: wlan_serialization_command = core::mem::zeroed::<wlan_serialization_command>();
    let mut ser_cmd_status: u32 = 0 as u32;
    let mut i: u8 = 0 as u8;
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    let mut ll_sap_obj: *mut ll_sap_vdev_priv_obj = ll_sap_get_vdev_priv_obj(vdev);
    if (!(!(ll_sap_obj).is_null())) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d ll_sap obj null\0".as_ptr()) as *const u8), ((b"ll_lt_sap_high_ap_availability\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (((4 as i32)) as u32);
    }
    if ((operation) == ((((5 as i32)) as u32))) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid operation value received\0".as_ptr()) as *const u8), ((b"ll_lt_sap_high_ap_availability\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if ((operation) == ((0 as u32))) {
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_1; }
                if (((((*((((&raw mut (*(ll_sap_obj)).high_ap_availability_cookie)) as *mut u16)).wrapping_offset((i) as isize))) as i32)) == ((65535 as i32))) {
                    break '__kf_loop_1;
                }
            }
        }
        if ((((i) as i32)) == ((2 as i32))) {
            __qdf_trace_noop((((161 as i32)) as u32), ((b"Invalid high AP availability request\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
    }
    req = ((__qdf_mem_malloc((16u64), ((b"ll_lt_sap_high_ap_availability\0".as_ptr()) as *const u8), (((839 as i32)) as u32))) as *mut ll_sap_oob_connect_request);
    if (!(!(req).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(req)).connect_req_type = operation;
    (*(req)).vdev_available_duration = duration;
    (*(req)).vdev_id = vdev_id;
    (*(req)).operation = operation;
    (cmd).cmd_type = (((31 as i32)) as u32);
    (cmd).cmd_cb = Some(ll_lt_sap_high_ap_availability_ser_cb);
    (cmd).cmd_id = (0 as u32);
    (cmd).cmd_timeout_duration = (((1700 as i32)) as u32);
    (cmd).vdev = vdev;
    (cmd).source = (((52 as i32)) as u32);
    wlan_serialization_command::__bf_set_is_high_priority((((&raw mut (cmd))) as *mut wlan_serialization_command), (0 as u8));
    (cmd).umac_cmd = ((req) as *mut core::ffi::c_void);
    if wlan_serialization_is_cmd_present_in_active_queue(wlan_vdev_get_psoc(vdev), (((&raw mut (cmd))) as *mut wlan_serialization_command)) {
        let mut status: u32 = 0 as u32;
        __qdf_trace_noop((((161 as i32)) as u32), ((b"cmd already in active queue, update timeout\0".as_ptr()) as *const u8));
        wlan_serialization_update_timer((((&raw mut (cmd))) as *mut wlan_serialization_command));
        status = ll_lt_sap_high_ap_availability_process(vdev, req);
        __qdf_mem_free(((req) as *mut core::ffi::c_void));
        return status;
    }
    wlan_objmgr_vdev_get_ref(vdev, (((105 as i32)) as u32));
    ser_cmd_status = wlan_serialization_request((((&raw mut (cmd))) as *mut wlan_serialization_command));
    match ((ser_cmd_status) as i128) {
        0 => '__kf_sw_2: {
            break '__kf_sw_2;
        },
        1 => '__kf_sw_2: {
            break '__kf_sw_2;
        },
        _ => '__kf_sw_2: {
            wlan_objmgr_vdev_release_ref(vdev, (((105 as i32)) as u32));
            __qdf_mem_free(((req) as *mut core::ffi::c_void));
            return (((4 as i32)) as u32);
        },
    }
    return (0 as u32);
}

// source line 891
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ll_lt_sap_get_tsf_stats_for_csa(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8) -> u32 {
    let mut psoc_ll_sap_obj: *mut ll_sap_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ll_sap_psoc_priv_obj);
    let mut tx_ops: *mut wlan_ll_sap_tx_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_ll_sap_tx_ops);
    psoc_ll_sap_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((52 as i32)) as u32))) as *mut ll_sap_psoc_priv_obj);
    if (!(!(psoc_ll_sap_obj).is_null())) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_ll_sap_obj is null\0".as_ptr()) as *const u8), ((b"ll_lt_sap_get_tsf_stats_for_csa\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    tx_ops = (((&raw mut (*(psoc_ll_sap_obj)).tx_ops)) as *mut wlan_ll_sap_tx_ops);
    if (!(((*(tx_ops)).get_tsf_stats_for_csa).is_some())) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get_tsf_stats_for_csa op is NULL\0".as_ptr()) as *const u8), ((b"ll_lt_sap_get_tsf_stats_for_csa\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return (((*(tx_ops)).get_tsf_stats_for_csa).unwrap_unchecked())(psoc, vdev_id);
}

// source line 923
unsafe extern "C" fn ll_lt_sap_get_vdev_peer_entries(mut vdev: *mut wlan_objmgr_vdev, mut object: *mut core::ffi::c_void, mut arg: *mut core::ffi::c_void) {
    let mut peer: *mut wlan_objmgr_peer = ((object) as *mut wlan_objmgr_peer);
    let mut peer_entry: *mut ll_sap_vdev_peer_entry = ((arg) as *mut ll_sap_vdev_peer_entry);
    if ((wlan_peer_get_peer_type(peer)) != ((((4 as i32)) as u32))) {
        return;
    }
    { let __lp = ((&raw mut (*(peer_entry)).num_peer)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    qdf_mem_copy((((((&raw mut ((*((((&raw mut (*(peer_entry)).macaddr)) as *mut qdf_mac_addr)).wrapping_offset(((*(peer_entry)).num_peer) as isize))).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(peer)).macaddr)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
}

// source line 948
unsafe extern "C" fn ll_lt_sap_sent_ecsa_and_vdev_restart(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut twt_target_tsf: u64) -> u32 {
    let mut peer_entry: ll_sap_vdev_peer_entry = core::mem::zeroed::<ll_sap_vdev_peer_entry>();
    let mut status: u32 = (0 as u32);
    let mut i: i32 = 0 as i32;
    wlan_ll_sap_notify_chan_switch_started(vdev);
    (peer_entry).num_peer = (0 as u8);
    wlan_objmgr_iterate_peerobj_list(vdev, Some(ll_lt_sap_get_vdev_peer_entries), (((((&raw mut (peer_entry))) as *mut ll_sap_vdev_peer_entry)) as *mut core::ffi::c_void), (((105 as i32)) as u32));
    {
        i = (1 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) <= ((((peer_entry).num_peer) as i32)))) { break '__kf_loop_1; }
            if (((((wlan_is_twt_session_present(psoc, (((&raw mut ((*((((&raw mut (peer_entry).macaddr)) as *mut qdf_mac_addr)).wrapping_offset((i) as isize))).bytes)) as *mut u8))) as i32)) != 0) && ((twt_target_tsf) != 0)) {
                wlan_ll_sap_send_action_frame(vdev, (((&raw mut ((*((((&raw mut (peer_entry).macaddr)) as *mut qdf_mac_addr)).wrapping_offset((i) as isize))).bytes)) as *mut u8));
            }
        }
    }
    wlan_ll_sap_send_continue_vdev_restart(vdev);
    return status;
}

// source line 988
unsafe extern "C" fn ll_lt_sap_calculate_target_tsf(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut peer_mac: qdf_mac_addr, mut dialog_id: *mut u32, mut tsf: u64, mut get_twt_target_tsf: bool) -> u64 {
    let mut wake_dur: u32 = (0 as u32);
    let mut wake_interval: u32 = (0 as u32);
    let mut target_tsf: u64 = 0 as u64;
    if get_twt_target_tsf {
        wlan_twt_get_wake_dur_and_interval(psoc, vdev_id, (((&raw mut (peer_mac))) as *mut qdf_mac_addr), dialog_id, (((&raw mut (wake_dur))) as *mut u32), (((&raw mut (wake_interval))) as *mut u32));
        target_tsf = ((tsf).wrapping_add((((((((2 as i32)) as u32)).wrapping_mul(wake_interval))) as u64)));
    } else {
        target_tsf = ((tsf).wrapping_add((((500000 as i32)) as u64)));
    }
    return target_tsf;
}

// source line 1024
unsafe extern "C" fn ll_lt_sap_obtain_target_tsf(mut psoc: *mut wlan_objmgr_psoc, mut twt_params: *mut twt_session_stats_info, mut twt_target_tsf: *mut u64, mut non_twt_target_tsf: *mut u64) -> u32 {
    let mut next_sp_start_tsf: u64 = (0 as u64);
    let mut curr_tsf: u64 = (0 as u64);
    next_sp_start_tsf = (((((((*(twt_params)).sp_tsf_us_hi) as u64)) << (((32 as i32)) as u32))) | ((((*(twt_params)).sp_tsf_us_lo) as u64)));
    curr_tsf = (((((((*(twt_params)).curr_tsf_us_hi) as u64)) << (((32 as i32)) as u32))) | ((((*(twt_params)).curr_tsf_us_lo) as u64)));
    if (((next_sp_start_tsf) != 0) && ((!(ll_lt_sap_get_bearer_switch_cap_for_csa(psoc))))) {
        (*(twt_target_tsf)) = ll_lt_sap_calculate_target_tsf(psoc, (((*(twt_params)).vdev_id) as u8), (*(twt_params)).peer_mac, (((&raw mut (*(twt_params)).dialog_id)) as *mut u32), next_sp_start_tsf, ((1 as i32)) != 0);
    }
    (*(non_twt_target_tsf)) = ll_lt_sap_calculate_target_tsf(psoc, (((*(twt_params)).vdev_id) as u8), (*(twt_params)).peer_mac, (((&raw mut (*(twt_params)).dialog_id)) as *mut u32), curr_tsf, ((0 as i32)) != 0);
    return (0 as u32);
}

// source line 1055
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ll_lt_sap_continue_csa_after_tsf_rsp(mut rsp: *mut ll_sap_csa_tsf_rsp) -> u32 {
    let mut ll_sap_vdev_obj: *mut ll_sap_vdev_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ll_sap_vdev_priv_obj);
    let mut psoc_ll_sap_obj: *mut ll_sap_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ll_sap_psoc_priv_obj);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut twt_target_tsf: u64 = (0 as u64);
    let mut non_twt_target_tsf: u64 = (0 as u64);
    let mut ll_sap_vdev_id: u8 = 0 as u8;
    if (!(!(rsp).is_null())) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: rsp is null\0".as_ptr()) as *const u8), ((b"ll_lt_sap_continue_csa_after_tsf_rsp\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    psoc_ll_sap_obj = ((wlan_objmgr_psoc_get_comp_private_obj((*(rsp)).psoc, (((52 as i32)) as u32))) as *mut ll_sap_psoc_priv_obj);
    if (!(!(psoc_ll_sap_obj).is_null())) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc_ll_sap_obj is null\0".as_ptr()) as *const u8), ((b"ll_lt_sap_continue_csa_after_tsf_rsp\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    if (((((21 as i32)) as u32)) != (qdf_mc_timer_get_current_state((((&raw mut (*(psoc_ll_sap_obj)).tsf_timer)) as *mut qdf_mc_timer_s)))) {
        return (0 as u32);
    }
    qdf_mc_timer_stop((((&raw mut (*(psoc_ll_sap_obj)).tsf_timer)) as *mut qdf_mc_timer_s));
    if (!(policy_mgr_is_vdev_ll_lt_sap((*(rsp)).psoc, ((*(rsp)).twt_params).vdev_id))) {
        ll_sap_vdev_id = wlan_policy_mgr_get_ll_lt_sap_vdev_id((*(rsp)).psoc);
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid ll_sap vdev %d, get valid ll_sap vdev %d\0".as_ptr()) as *const u8), ((b"ll_lt_sap_continue_csa_after_tsf_rsp\0".as_ptr()) as *const u8), ((*(rsp)).twt_params).vdev_id, ((ll_sap_vdev_id) as i32));
        ((*(rsp)).twt_params).vdev_id = ((ll_sap_vdev_id) as u32);
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc((*(rsp)).psoc, ((((*(rsp)).twt_params).vdev_id) as u8), (((105 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d is null\0".as_ptr()) as *const u8), ((b"ll_lt_sap_continue_csa_after_tsf_rsp\0".as_ptr()) as *const u8), ((*(rsp)).twt_params).vdev_id);
        return (((16 as i32)) as u32);
    }
    ll_sap_vdev_obj = ll_sap_get_vdev_priv_obj(vdev);
    if (!(!(ll_sap_vdev_obj).is_null())) {
        qdf_trace_msg((((161 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d ll_sap obj null\0".as_ptr()) as *const u8), ((b"ll_lt_sap_continue_csa_after_tsf_rsp\0".as_ptr()) as *const u8), ((*(rsp)).twt_params).vdev_id);
        wlan_objmgr_vdev_release_ref(vdev, (((105 as i32)) as u32));
        return (((4 as i32)) as u32);
    }
    ll_lt_sap_obtain_target_tsf((*(rsp)).psoc, (((&raw mut (*(rsp)).twt_params)) as *mut twt_session_stats_info), (((&raw mut (twt_target_tsf))) as *mut u64), (((&raw mut (non_twt_target_tsf))) as *mut u64));
    ((*(ll_sap_vdev_obj)).target_tsf).twt_target_tsf = twt_target_tsf;
    ((*(ll_sap_vdev_obj)).target_tsf).non_twt_target_tsf = non_twt_target_tsf;
    __qdf_trace_noop((((161 as i32)) as u32), ((b"vdev_id %d twt_target_tsf %llu and non_twt_target_tsf %llu\0".as_ptr()) as *const u8), ((*(rsp)).twt_params).vdev_id, ((*(ll_sap_vdev_obj)).target_tsf).twt_target_tsf, ((*(ll_sap_vdev_obj)).target_tsf).non_twt_target_tsf);
    ll_lt_sap_sent_ecsa_and_vdev_restart((*(rsp)).psoc, vdev, ((*(ll_sap_vdev_obj)).target_tsf).twt_target_tsf);
    wlan_objmgr_vdev_release_ref(vdev, (((105 as i32)) as u32));
    return (0 as u32);
}

