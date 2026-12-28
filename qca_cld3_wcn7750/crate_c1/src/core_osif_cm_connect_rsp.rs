// ===========================================================================
// LAYER 1: Module Core Logic — osif_cm_connect_rsp
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/mlme/src/osif_cm_connect_rsp.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 41
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_cm_get_assoc_req_ie_data(mut assoc_req: *mut element_info, mut ie_data_len: *mut u64, mut ie_data_ptr: *mut *const u8) {
    if (((((!(((*(assoc_req)).len) != 0))) || ((!(!((*(assoc_req)).ptr).is_null()))))) || ((((*(assoc_req)).len) <= ((((4 as i32)) as u32))))) {
        return;
    }
    (*(ie_data_len)) = (((((*(assoc_req)).len).wrapping_sub((((4 as i32)) as u32)))) as u64);
    (*(ie_data_ptr)) = ((((*(assoc_req)).ptr).wrapping_offset(((4 as i32)) as isize)) as *const u8);
}

// source line 67
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_cm_get_assoc_rsp_ie_data(mut assoc_rsp: *mut element_info, mut ie_data_len: *mut u64, mut ie_data_ptr: *mut *const u8) {
    if (((((!(((*(assoc_rsp)).len) != 0))) || ((!(!((*(assoc_rsp)).ptr).is_null()))))) || ((((*(assoc_rsp)).len) <= ((((6 as i32)) as u32))))) {
        return;
    }
    (*(ie_data_len)) = (((((*(assoc_rsp)).len).wrapping_sub((((6 as i32)) as u32)))) as u64);
    (*(ie_data_ptr)) = ((((*(assoc_rsp)).ptr).wrapping_offset(((6 as i32)) as isize)) as *const u8);
}

// source line 93
unsafe extern "C" fn osif_validate_connect_and_reset_src_id(mut osif_priv: *mut vdev_osif_priv, mut rsp: *mut wlan_cm_connect_resp) -> u32 {
    let mut status: u32 = 0 as u32;
    '__lbl_rel_lock: {
        status = (0 as u32);
        qdf_spinlock_acquire((((&raw mut ((*(osif_priv)).cm_info).cmd_id_lock)) as *mut qdf_spinlock));
        if (((((*(rsp)).cm_id) != (((*(osif_priv)).cm_info).last_id))) || (((((((*(osif_priv)).cm_info).last_source) == ((((11 as i32)) as u32)))) && ((((0 as u32)) == ((*(rsp)).connect_status)))))) {
            __qdf_trace_noop((((72 as i32)) as u32), ((b"Ignore as cm_id(0x%x)/src(%d) != cm_id(0x%x)/src(%d) OR source is CFG connect with status %d\0".as_ptr()) as *const u8), (*(rsp)).cm_id, (0 as i32), ((*(osif_priv)).cm_info).last_id, ((*(osif_priv)).cm_info).last_source, (*(rsp)).connect_status);
            status = (((4 as i32)) as u32);
            break '__lbl_rel_lock;
        }
        osif_cm_reset_id_and_src_no_lock(osif_priv);
    } // label: rel_lock
    qdf_spinlock_release((((&raw mut ((*(osif_priv)).cm_info).cmd_id_lock)) as *mut qdf_spinlock));
    return status;
    0 as u32
}

// source line 124
unsafe extern "C" fn osif_get_statuscode(mut status: u32) -> u32 {
    return status;
}

// source line 130
unsafe extern "C" fn osif_get_connect_status_code(mut rsp: *mut wlan_cm_connect_resp) -> u32 {
    let mut status: u32 = (0 as u32);
    if (((0 as u32)) != ((*(rsp)).connect_status)) {
        if ((*(rsp)).status_code) != 0 {
            status = osif_get_statuscode((*(rsp)).status_code);
        } else {
            status = (((1 as i32)) as u32);
        }
    }
    return status;
}

// source line 156
unsafe extern "C" fn osif_convert_timeout_reason(mut reason: u32) -> u32 {
    match ((reason) as i128) {
        6 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        8 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        10 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (0 as u32);
        },
    }
    0 as u32
}

// source line 187
unsafe extern "C" fn osif_connect_timeout(mut dev: *mut net_device, mut bssid: *const u8, mut reason: u32) {
    let mut nl_timeout_reason: u32 = osif_convert_timeout_reason(reason);
    __qdf_trace_noop((((72 as i32)) as u32), ((b"nl_timeout_reason %d\0".as_ptr()) as *const u8), nl_timeout_reason);
    cfg80211_connect_timeout(dev, bssid, (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (0 as u64), ((qdf_mem_malloc_flags()) as u32), nl_timeout_reason);
}

// source line 210
unsafe extern "C" fn __osif_connect_bss(mut dev: *mut net_device, mut bss: *mut cfg80211_bss, mut rsp: *mut wlan_cm_connect_resp, mut status: u32) {
    let mut nl_timeout_reason: u32 = 0 as u32;
    let mut req_len: u64 = (0 as u64);
    let mut req_ptr: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut rsp_len: u64 = (0 as u64);
    let mut rsp_ptr: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    nl_timeout_reason = osif_convert_timeout_reason((*(rsp)).reason);
    __qdf_trace_noop((((72 as i32)) as u32), ((b"nl_timeout_reason %d\0".as_ptr()) as *const u8), nl_timeout_reason);
    osif_cm_get_assoc_req_ie_data((((&raw mut ((*(rsp)).connect_ies).assoc_req)) as *mut element_info), (((&raw mut (req_len))) as *mut u64), (((&raw mut (req_ptr))) as *mut *const u8));
    osif_cm_get_assoc_rsp_ie_data((((&raw mut ((*(rsp)).connect_ies).assoc_rsp)) as *mut element_info), (((&raw mut (rsp_len))) as *mut u64), (((&raw mut (rsp_ptr))) as *mut *const u8));
    cfg80211_connect_bss(dev, (((((&raw mut ((*(rsp)).bssid).bytes)) as *mut u8)) as *const u8), bss, req_ptr, req_len, rsp_ptr, rsp_len, ((status) as i32), ((qdf_mem_malloc_flags()) as u32), nl_timeout_reason);
}

// source line 281
unsafe extern "C" fn osif_connect_bss(mut dev: *mut net_device, mut bss: *mut cfg80211_bss, mut rsp: *mut wlan_cm_connect_resp) {
    let mut status: u32 = (0 as u32);
    __qdf_trace_noop((((72 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*(dev)).name)) as *mut u8));
    if (((((((*(rsp)).reason) == ((((6 as i32)) as u32)))) || ((((*(rsp)).reason) == ((((8 as i32)) as u32)))))) || ((((*(rsp)).reason) == ((((10 as i32)) as u32))))) {
        osif_connect_timeout(dev, (((((&raw mut ((*(rsp)).bssid).bytes)) as *mut u8)) as *const u8), (*(rsp)).reason);
    } else {
        status = osif_get_connect_status_code(rsp);
        __osif_connect_bss(dev, bss, rsp, status);
    }
}

// source line 362
unsafe extern "C" fn osif_populate_fils_params(mut rsp_params: *mut cfg80211_connect_resp_params, mut connect_ies: *mut wlan_connect_rsp_ies) {
    if (!(!((*(connect_ies)).fils_ie).is_null())) {
        return;
    }
    ((*(rsp_params)).fils).erp_next_seq_num = (((((((*((*(connect_ies)).fils_ie)).fils_seq_num) as i32)).wrapping_add((1 as i32)))) as u16);
    ((*(rsp_params)).fils).update_erp_next_seq_num = ((1 as i32)) != 0;
    ((*(rsp_params)).fils).kek = (((((&raw mut (*((*(connect_ies)).fils_ie)).kek)) as *mut u8)) as *const u8);
    ((*(rsp_params)).fils).kek_len = (((*((*(connect_ies)).fils_ie)).kek_len) as u64);
    ((*(rsp_params)).fils).pmk = (((*((*(connect_ies)).fils_ie)).fils_pmk) as *const u8);
    ((*(rsp_params)).fils).pmk_len = (((*((*(connect_ies)).fils_ie)).fils_pmk_len) as u64);
    ((*(rsp_params)).fils).pmkid = (((((&raw mut (*((*(connect_ies)).fils_ie)).fils_pmkid)) as *mut u8)) as *const u8);
    __qdf_trace_noop((((72 as i32)) as u32), ((b"erp_next_seq_num:%d\0".as_ptr()) as *const u8), ((((*(rsp_params)).fils).erp_next_seq_num) as i32));
}

// source line 390
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_get_partner_info_from_mlie(mut connect_rsp: *mut wlan_cm_connect_resp, mut partner_info: *mut mlo_partner_info) -> u32 {
    let mut connect_resp_len: u64 = (0 as u64);
    let mut ml_ie_len: u64 = (0 as u64);
    let mut connect_resp_ptr: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut qdf_status: u32 = 0 as u32;
    let mut ml_ie: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    osif_cm_get_assoc_rsp_ie_data((((&raw mut ((*(connect_rsp)).connect_ies).assoc_rsp)) as *mut element_info), (((&raw mut (connect_resp_len))) as *mut u64), (((&raw mut (connect_resp_ptr))) as *mut *const u8));
    if (!((connect_resp_len) != 0)) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Connect response is null return error\0".as_ptr()) as *const u8), ((b"osif_get_partner_info_from_mlie\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    qdf_status = util_find_mlie(((connect_resp_ptr) as *mut u8), connect_resp_len, (((&raw mut (ml_ie))) as *mut *mut u8), (((&raw mut (ml_ie_len))) as *mut u64));
    if (((((0 as u32)) != (qdf_status))) || ((!(!(ml_ie).is_null())))) {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"ML IE not found %d\0".as_ptr()) as *const u8), qdf_status);
        return qdf_status;
    }
    __qdf_trace_noop((((72 as i32)) as u32), ((b"ML IE found length %d\0".as_ptr()) as *const u8), ((ml_ie_len) as i32));
    qdf_status = util_get_bvmlie_persta_partner_info(ml_ie, ml_ie_len, partner_info, ((((1 as i32)).wrapping_neg()) as u8));
    if (((0 as u32)) != (qdf_status)) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to find per-sta profile in ML IE\0".as_ptr()) as *const u8), ((b"osif_get_partner_info_from_mlie\0".as_ptr()) as *const u8));
        return qdf_status;
    }
    return qdf_status;
}

// source line 427
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_get_link_id_from_assoc_ml_ie(mut rsp_link_info: *mut mlo_link_info, mut assoc_partner_info: *mut mlo_partner_info, mut link_id: *mut u8) -> u32 {
    let mut j: i32 = 0 as i32;
    {
        j = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((j) < ((((*(assoc_partner_info)).num_partner_links) as i32)))) { break '__kf_loop_1; }
            if (!((qdf_mem_cmp((((((&raw mut ((*(rsp_link_info)).link_addr).bytes)) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut (((*((((&raw mut (*(assoc_partner_info)).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((j) as isize))).link_addr).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0)) {
                (*(link_id)) = ((*((((&raw mut (*(assoc_partner_info)).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((j) as isize))).link_id;
                return (0 as u32);
            }
        }
    }
    return (((4 as i32)) as u32);
}

// source line 461
unsafe extern "C" fn osif_get_wiphy_from_vdev(mut vdev: *mut wlan_objmgr_vdev) -> *mut wiphy {
    let mut osif_priv: *mut vdev_osif_priv = wlan_vdev_get_ospriv(vdev);
    return (*((*(osif_priv)).wdev)).wiphy;
}

// source line 471
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_get_chan_bss_from_kernel(mut vdev: *mut wlan_objmgr_vdev, mut rsp_link_info: *mut mlo_link_info, mut rsp: *mut wlan_cm_connect_resp) -> *mut cfg80211_bss {
    let mut wiphy: *mut wiphy = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wiphy);
    let mut partner_bss: *mut cfg80211_bss = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cfg80211_bss);
    let mut chan: *mut ieee80211_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_channel);
    wiphy = osif_get_wiphy_from_vdev(vdev);
    chan = ieee80211_get_channel(wiphy, (((*(rsp_link_info)).chan_freq) as i32));
    if (!(!(chan).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid partner channel %d\0".as_ptr()) as *const u8), ((b"osif_get_chan_bss_from_kernel\0".as_ptr()) as *const u8), (((*(rsp_link_info)).chan_freq) as i32));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut cfg80211_bss);
    }
    partner_bss = wlan_cfg80211_get_bss(wiphy, chan, (((((&raw mut ((*(rsp_link_info)).link_addr).bytes)) as *mut u8)) as *const u8), (((((&raw mut ((*(rsp)).ssid).ssid)) as *mut u8)) as *const u8), ((((*(rsp)).ssid).length) as u64));
    if (!(!(partner_bss).is_null())) {
        partner_bss = wlan_cfg80211_get_bss(wiphy, chan, (((((&raw mut ((*(rsp_link_info)).link_addr).bytes)) as *mut u8)) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (0 as u64));
        if (!(!(partner_bss).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Vdev %d: Bss not found, link %d freq %d ssid:%.*s and MAC %pM\0".as_ptr()) as *const u8), ((b"osif_get_chan_bss_from_kernel\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), (((*(rsp_link_info)).link_id) as i32), (((*(rsp_link_info)).chan_freq) as i32), ((((*(rsp)).ssid).length) as i32), (((&raw mut ((*(rsp)).ssid).ssid)) as *mut u8), (((&raw mut ((*(rsp_link_info)).link_addr).bytes)) as *mut u8));
        }
    }
    return partner_bss;
}

// source line 507
unsafe extern "C" fn osif_populate_link_status_code(mut conn_rsp_params: *mut cfg80211_connect_resp_params, mut link_id: u8, mut link_status_code: u32) {
    ((*((((&raw mut (*(conn_rsp_params)).links)) as *mut __anon_rec_cf25f160c2a6)).wrapping_offset((link_id) as isize))).status = ((osif_get_statuscode(link_status_code)) as u16);
}

// source line 534
unsafe extern "C" fn osif_populate_connect_response_for_link(mut vdev: *mut wlan_objmgr_vdev, mut conn_rsp_params: *mut cfg80211_connect_resp_params, mut link_id: u8, mut link_addr: *mut u8, mut bssid: *mut u8, mut link_status_code: u32, mut bss: *mut cfg80211_bss) {
    { let __lp = ((&raw mut (*(conn_rsp_params)).valid_links)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << ((((link_id) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
    ((*((((&raw mut (*(conn_rsp_params)).links)) as *mut __anon_rec_cf25f160c2a6)).wrapping_offset((link_id) as isize))).bssid = ((bssid) as *const u8);
    ((*((((&raw mut (*(conn_rsp_params)).links)) as *mut __anon_rec_cf25f160c2a6)).wrapping_offset((link_id) as isize))).addr = ((link_addr) as *const u8);
    if !(bss).is_null() {
        ((*((((&raw mut (*(conn_rsp_params)).links)) as *mut __anon_rec_cf25f160c2a6)).wrapping_offset((link_id) as isize))).bss = bss;
    }
    osif_populate_link_status_code(conn_rsp_params, link_id, link_status_code);
    mlo_mgr_osif_update_connect_info(vdev, ((link_id) as i32));
}

// source line 553
unsafe extern "C" fn osif_fill_peer_mld_mac_connect_resp(mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut wlan_cm_connect_resp, mut conn_rsp_params: *mut cfg80211_connect_resp_params) -> u32 {
    let mut peer_obj: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut psoc: *mut wlan_objmgr_psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        return (((4 as i32)) as u32);
    }
    peer_obj = wlan_objmgr_get_peer_by_mac(psoc, (((&raw mut ((*(rsp)).bssid).bytes)) as *mut u8), (((6 as i32)) as u32));
    if (!(!(peer_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    (*(conn_rsp_params)).ap_mld_addr = ((wlan_peer_mlme_get_mldaddr(peer_obj)) as *const u8);
    wlan_objmgr_peer_release_ref(peer_obj, (((6 as i32)) as u32));
    return (0 as u32);
}

// source line 649
unsafe extern "C" fn osif_populate_partner_links_mlo_params(mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut wlan_cm_connect_resp, mut conn_rsp_params: *mut cfg80211_connect_resp_params) {
    let mut rsp_partner_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    let mut bss: *mut cfg80211_bss = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cfg80211_bss);
    let mut link_id: u8 = (0 as u8);
    let mut num_links: u8 = 0 as u8;
    let mut i: i32 = 0 as i32;
    let mut link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    num_links = ((*(rsp)).ml_parnter_info).num_partner_links;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((num_links) as i32)))) { break '__kf_loop_1; }
            rsp_partner_info = (((((((&raw mut ((*(rsp)).ml_parnter_info).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((i) as isize))) as *mut mlo_link_info);
            link_id = (*(rsp_partner_info)).link_id;
            link_info = mlo_mgr_get_ap_link_by_link_id((*(vdev)).mlo_dev_ctx, ((link_id) as i32));
            if (!(!(link_info).is_null())) {
                continue '__kf_loop_1;
            }
            bss = osif_get_chan_bss_from_kernel(vdev, rsp_partner_info, rsp);
            osif_populate_connect_response_for_link(vdev, conn_rsp_params, link_id, (((&raw mut ((*(link_info)).link_addr).bytes)) as *mut u8), (((&raw mut ((*(link_info)).ap_link_addr).bytes)) as *mut u8), (*(link_info)).link_status_code, bss);
        }
    }
}

// source line 682
unsafe extern "C" fn osif_debug_mlo_duplicate_bss(mut rsp: *mut wlan_cm_connect_resp, mut bss: *mut cfg80211_bss, mut assoc_link_id: u8, mut conn_rsp: *mut cfg80211_connect_resp_params) {
    let mut link_id: u8 = 0 as u8;
    let mut i: u8 = 0 as u8;
    let mut j: u8 = 0 as u8;
    let mut link_id_cmp: u8 = 0 as u8;
    let mut partner_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    let mut info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((((*(rsp)).ml_parnter_info).num_partner_links) as i32)))) { break '__kf_loop_1; }
            partner_info = (((((((&raw mut ((*(rsp)).ml_parnter_info).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((i) as isize))) as *mut mlo_link_info);
            link_id = (*(partner_info)).link_id;
            if (!(!(((*((((&raw mut (*(conn_rsp)).links)) as *mut __anon_rec_cf25f160c2a6)).wrapping_offset((link_id) as isize))).bss).is_null())) {
                continue '__kf_loop_1;
            }
            if ((((((link_id) as i32)) != (((assoc_link_id) as i32)))) && (((((*((((&raw mut (*(conn_rsp)).links)) as *mut __anon_rec_cf25f160c2a6)).wrapping_offset((link_id) as isize))).bss) == (bss)))) {
                qdf_trace_msg((((72 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: link bss, link_id %d freq %d bssid %pM same as assoc bss, link %d freq %d bssid %pM\0".as_ptr()) as *const u8), ((b"osif_debug_mlo_duplicate_bss\0".as_ptr()) as *const u8), ((link_id) as i32), (((*(partner_info)).chan_freq) as i32), (((&raw mut ((*(partner_info)).link_addr).bytes)) as *mut u8), ((assoc_link_id) as i32), (*(rsp)).freq, (((&raw mut ((*(rsp)).bssid).bytes)) as *mut u8));
            }
            {
                j = (0 as u8);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as i32)) < (((((*(rsp)).ml_parnter_info).num_partner_links) as i32)))) { break '__kf_loop_2; }
                    if ((((j) as i32)) <= (((i) as i32))) {
                        continue '__kf_loop_2;
                    }
                    info = (((((((&raw mut ((*(rsp)).ml_parnter_info).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((j) as isize))) as *mut mlo_link_info);
                    link_id_cmp = (*(info)).link_id;
                    if (!(!(((*((((&raw mut (*(conn_rsp)).links)) as *mut __anon_rec_cf25f160c2a6)).wrapping_offset((link_id) as isize))).bss).is_null())) {
                        continue '__kf_loop_2;
                    }
                    if ((((*((((&raw mut (*(conn_rsp)).links)) as *mut __anon_rec_cf25f160c2a6)).wrapping_offset((link_id_cmp) as isize))).bss) == (((*((((&raw mut (*(conn_rsp)).links)) as *mut __anon_rec_cf25f160c2a6)).wrapping_offset((link_id) as isize))).bss)) {
                        qdf_trace_msg((((72 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: link bss, link_id %d freq %d bssid %pM same as link bss, link %d freq %d bssid %pM\0".as_ptr()) as *const u8), ((b"osif_debug_mlo_duplicate_bss\0".as_ptr()) as *const u8), ((link_id) as i32), (((*(partner_info)).chan_freq) as i32), (((&raw mut ((*(partner_info)).link_addr).bytes)) as *mut u8), ((link_id_cmp) as i32), (((*(info)).chan_freq) as i32), (((&raw mut ((*(info)).link_addr).bytes)) as *mut u8));
                    }
                }
            }
        }
    }
}

// source line 725
unsafe extern "C" fn osif_fill_connect_resp_mlo_params(mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut wlan_cm_connect_resp, mut bss: *mut cfg80211_bss, mut conn_rsp_params: *mut cfg80211_connect_resp_params) {
    let mut assoc_link_id: u8 = 0 as u8;
    let mut qdf_status: u32 = 0 as u32;
    let mut link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    if (!(wlan_vdev_mlme_is_mlo_vdev(vdev))) {
        return;
    }
    qdf_status = osif_fill_peer_mld_mac_connect_resp(vdev, rsp, conn_rsp_params);
    if (((0 as u32)) != (qdf_status)) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to fill peer mld address: %d\0".as_ptr()) as *const u8), ((b"osif_fill_connect_resp_mlo_params\0".as_ptr()) as *const u8), qdf_status);
        return;
    }
    assoc_link_id = wlan_vdev_get_link_id(vdev);
    link_info = mlo_mgr_get_ap_link_by_link_id((*(vdev)).mlo_dev_ctx, ((assoc_link_id) as i32));
    if (!(!(link_info).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to find link_info for link_id: %d\0".as_ptr()) as *const u8), ((b"osif_fill_connect_resp_mlo_params\0".as_ptr()) as *const u8), ((assoc_link_id) as i32));
        return;
    }
    osif_populate_connect_response_for_link(vdev, conn_rsp_params, assoc_link_id, (((&raw mut ((*(link_info)).link_addr).bytes)) as *mut u8), (((&raw mut ((*(rsp)).bssid).bytes)) as *mut u8), (*(rsp)).status_code, bss);
    osif_populate_partner_links_mlo_params(vdev, rsp, conn_rsp_params);
    __qdf_trace_noop((((72 as i32)) as u32), ((b"Vdev %d, Num partner links %d, valid links mask 0x%x Assoc link %u\0".as_ptr()) as *const u8), (((*(rsp)).vdev_id) as i32), ((((*(rsp)).ml_parnter_info).num_partner_links) as i32), (((*(conn_rsp_params)).valid_links) as i32), ((assoc_link_id) as i32));
    osif_debug_mlo_duplicate_bss(rsp, bss, assoc_link_id, conn_rsp_params);
}

// source line 769
unsafe extern "C" fn osif_free_ml_link_params(mut conn_rsp_params: *mut cfg80211_connect_resp_params) {
}

// source line 1033
unsafe extern "C" fn osif_copy_connected_info(mut conn_rsp: *mut cfg80211_connect_resp_params, mut rsp: *mut wlan_cm_connect_resp, mut bss: *mut cfg80211_bss, mut vdev: *mut wlan_objmgr_vdev) {
    if wlan_vdev_mlme_is_mlo_vdev(vdev) {
        return;
    }
    ((*((((&raw mut (*(conn_rsp)).links)) as *mut __anon_rec_cf25f160c2a6)).wrapping_offset(((0 as i32)) as isize))).bssid = (((((&raw mut ((*(rsp)).bssid).bytes)) as *mut u8)) as *const u8);
    ((*((((&raw mut (*(conn_rsp)).links)) as *mut __anon_rec_cf25f160c2a6)).wrapping_offset(((0 as i32)) as isize))).bss = bss;
}

// source line 1069
unsafe extern "C" fn osif_connect_done(mut dev: *mut net_device, mut bss: *mut cfg80211_bss, mut rsp: *mut wlan_cm_connect_resp, mut vdev: *mut wlan_objmgr_vdev) -> i32 {
    let mut conn_rsp_params: cfg80211_connect_resp_params = core::mem::zeroed::<cfg80211_connect_resp_params>();
    let mut status: u32 = 0 as u32;
    __qdf_trace_noop((((72 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*(dev)).name)) as *mut u8));
    status = osif_get_connect_status_code(rsp);
    qdf_mem_zero((((((&raw mut (conn_rsp_params))) as *mut cfg80211_connect_resp_params)) as *mut core::ffi::c_void), (((592u64)) as u32));
    (conn_rsp_params).status = ((status) as i32);
    osif_copy_connected_info((((&raw mut (conn_rsp_params))) as *mut cfg80211_connect_resp_params), rsp, bss, vdev);
    (conn_rsp_params).timeout_reason = osif_convert_timeout_reason((*(rsp)).reason);
    osif_cm_get_assoc_req_ie_data((((&raw mut ((*(rsp)).connect_ies).assoc_req)) as *mut element_info), (((&raw mut (conn_rsp_params).req_ie_len)) as *mut u64), (((&raw mut (conn_rsp_params).req_ie)) as *mut *const u8));
    osif_cm_get_assoc_rsp_ie_data((((&raw mut ((*(rsp)).connect_ies).assoc_rsp)) as *mut element_info), (((&raw mut (conn_rsp_params).resp_ie_len)) as *mut u64), (((&raw mut (conn_rsp_params).resp_ie)) as *mut *const u8));
    osif_populate_fils_params((((&raw mut (conn_rsp_params))) as *mut cfg80211_connect_resp_params), (((&raw mut (*(rsp)).connect_ies)) as *mut wlan_connect_rsp_ies));
    osif_cm_save_gtk(vdev, rsp);
    if ((status) == ((0 as u32))) {
        osif_fill_connect_resp_mlo_params(vdev, rsp, bss, (((&raw mut (conn_rsp_params))) as *mut cfg80211_connect_resp_params));
    }
    __qdf_trace_noop((((72 as i32)) as u32), ((b"%svdev %d: status  %d\0".as_ptr()) as *const u8), (if (((wlan_vdev_mlme_is_mlo_vdev(vdev)) as i32)) != 0 { ((b"ML \0".as_ptr()) as *mut u8) } else { ((b"\0".as_ptr()) as *mut u8) }), (((*(rsp)).vdev_id) as i32), (conn_rsp_params).status);
    cfg80211_connect_done(dev, (((&raw mut (conn_rsp_params))) as *mut cfg80211_connect_resp_params), ((qdf_mem_malloc_flags()) as u32));
    osif_cm_set_hlp_data(dev, vdev, rsp);
    osif_free_ml_link_params((((&raw mut (conn_rsp_params))) as *mut cfg80211_connect_resp_params));
    return (0 as i32);
}

// source line 1134
unsafe extern "C" fn osif_update_connect_results(mut dev: *mut net_device, mut bss: *mut cfg80211_bss, mut rsp: *mut wlan_cm_connect_resp, mut vdev: *mut wlan_objmgr_vdev) -> i32 {
    return osif_connect_done(dev, bss, rsp, vdev);
}

// source line 1152
unsafe extern "C" fn osif_cm_get_connected_bss(mut osif_priv: *mut vdev_osif_priv, mut rsp: *mut wlan_cm_connect_resp) -> *mut cfg80211_bss {
    let mut chan: *mut ieee80211_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_channel);
    let mut bss: *mut cfg80211_bss = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cfg80211_bss);
    if (((0 as u32)) == ((*(rsp)).connect_status)) {
        chan = ieee80211_get_channel((*((*(osif_priv)).wdev)).wiphy, (((*(rsp)).freq) as i32));
        bss = wlan_cfg80211_get_bss((*((*(osif_priv)).wdev)).wiphy, chan, (((((&raw mut ((*(rsp)).bssid).bytes)) as *mut u8)) as *const u8), (((((&raw mut ((*(rsp)).ssid).ssid)) as *mut u8)) as *const u8), ((((*(rsp)).ssid).length) as u64));
        if (!(!(bss).is_null())) {
            bss = wlan_cfg80211_get_bss((*((*(osif_priv)).wdev)).wiphy, chan, (((((&raw mut ((*(rsp)).bssid).bytes)) as *mut u8)) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (0 as u64));
        }
    }
    return bss;
}

// source line 1177
unsafe extern "C" fn osif_indcate_connect_results(mut vdev: *mut wlan_objmgr_vdev, mut osif_priv: *mut vdev_osif_priv, mut rsp: *mut wlan_cm_connect_resp) {
    let mut bss: *mut cfg80211_bss = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cfg80211_bss);
    let mut akm: i32 = 0 as i32;
    if (!(wlan_vdev_mlme_is_mlo_vdev(vdev))) {
        bss = osif_cm_get_connected_bss(osif_priv, rsp);
        if (osif_update_connect_results((*((*(osif_priv)).wdev)).netdev, bss, rsp, vdev)) != 0 {
            osif_connect_bss((*((*(osif_priv)).wdev)).netdev, bss, rsp);
        }
        return;
    }
    akm = wlan_crypto_get_param(vdev, (((7 as i32)) as u32));
    if (!(wlan_vdev_mlme_is_mlo_link_vdev(vdev))) {
        bss = osif_cm_get_connected_bss(osif_priv, rsp);
        if (osif_update_connect_results((*((*(osif_priv)).wdev)).netdev, bss, rsp, vdev)) != 0 {
            osif_connect_bss((*((*(osif_priv)).wdev)).netdev, bss, rsp);
        }
    } else {
        if ((((osif_get_connect_status_code(rsp)) == ((0 as u32)))) && ((((akm) & ((4194304 as i32)))) != 0)) {
            mlo_mgr_osif_update_connect_info(vdev, ((wlan_vdev_get_link_id(vdev)) as i32));
        }
    }
}

// source line 1619
#[inline(always)]
unsafe extern "C" fn osif_cm_is_unlink_bss_required(mut rsp: *mut wlan_cm_connect_resp) -> bool {
    if (((((0 as u32)) == ((*(rsp)).connect_status))) || ((((ucfg_cm_is_link_switch_connect_resp(rsp)) as i32)) != 0)) {
        return ((0 as i32)) != 0;
    }
    if (((((((((*(rsp)).reason) == ((((1 as i32)) as u32)))) || ((((*(rsp)).reason) == ((((6 as i32)) as u32)))))) || ((((*(rsp)).reason) == ((((8 as i32)) as u32)))))) || ((((*(rsp)).reason) == ((((10 as i32)) as u32))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1633
#[inline(always)]
unsafe extern "C" fn osif_check_and_unlink_bss(mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut wlan_cm_connect_resp) {
    if osif_cm_is_unlink_bss_required(rsp) {
        osif_cm_unlink_bss(vdev, (((&raw mut (*(rsp)).bssid)) as *mut qdf_mac_addr));
    }
}

// source line 1648
#[inline(always)]
unsafe extern "C" fn osif_dump_connect_rsp(mut vdev: *mut wlan_objmgr_vdev, mut osif_priv: *mut vdev_osif_priv, mut rsp: *mut wlan_cm_connect_resp) {
    let mut fail_info: [u8; 50] = { let mut __init: [u8; 50] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    if (((0 as u32)) != ((*(rsp)).connect_status)) {
        scnprintf((((&raw mut (fail_info))) as *mut u8), (50u64), ((b"reason %d status %d %s\0".as_ptr()) as *const u8), (*(rsp)).reason, (*(rsp)).status_code, (if (((wlan_cm_connect_resp::__bf_get_send_disconnect(((rsp) as *const wlan_cm_connect_resp))) as i32)) != 0 { ((b", Send disconnect\0".as_ptr()) as *mut u8) } else { ((b"\0".as_ptr()) as *mut u8) }));
    }
    qdf_trace_msg((((72 as i32)) as u32), (((4 as i32)) as u32), ((b"%s(vdevid-%d): %pM %s with %pM \"%.*s\" is %s, freq %d cmid 0x%x %s\0".as_ptr()) as *const u8), (((&raw mut (*((*((*(osif_priv)).wdev)).netdev)).name)) as *mut u8), (((*(rsp)).vdev_id) as i32), wlan_vdev_mlme_get_macaddr(vdev), (if (((wlan_cm_connect_resp::__bf_get_is_reassoc(((rsp) as *const wlan_cm_connect_resp))) as i32)) != 0 { ((b"Roam\0".as_ptr()) as *mut u8) } else { ((b"Connect\0".as_ptr()) as *mut u8) }), (((&raw mut ((*(rsp)).bssid).bytes)) as *mut u8), ((((*(rsp)).ssid).length) as i32), (((&raw mut ((*(rsp)).ssid).ssid)) as *mut u8), (if ((*(rsp)).connect_status) != 0 { ((b"FAILURE\0".as_ptr()) as *mut u8) } else { ((b"SUCCESS\0".as_ptr()) as *mut u8) }), (*(rsp)).freq, (*(rsp)).cm_id, (((&raw mut (fail_info))) as *mut u8));
}

// source line 1672
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_connect_handler(mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut wlan_cm_connect_resp) -> u32 {
    let mut osif_priv: *mut vdev_osif_priv = wlan_vdev_get_ospriv(vdev);
    let mut status: u32 = 0 as u32;
    osif_dump_connect_rsp(vdev, osif_priv, rsp);
    osif_check_and_unlink_bss(vdev, rsp);
    status = osif_validate_connect_and_reset_src_id(osif_priv, rsp);
    if (((((0 as u32)) != (status))) || ((((ucfg_cm_is_link_switch_connect_resp(rsp)) as i32)) != 0)) {
        osif_cm_connect_comp_ind(vdev, rsp, (((2 as i32)) as u32));
        return status;
    }
    osif_cm_connect_comp_ind(vdev, rsp, (((1 as i32)) as u32));
    if (wlan_cm_connect_resp::__bf_get_is_reassoc(((rsp) as *const wlan_cm_connect_resp))) != 0 {
        osif_indicate_reassoc_results(vdev, osif_priv, rsp);
    } else {
        if (((((wlan_cm_connect_resp::__bf_get_send_disconnect(((rsp) as *const wlan_cm_connect_resp))) as i32)) != 0) && ((((0 as u32)) != ((*(rsp)).connect_status)))) {
            osif_cm_indicate_disconnect(vdev, (*((*(osif_priv)).wdev)).netdev, (((1 as i32)) as u32), ((0 as i32)) != 0, (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (0 as u64), ((1 as i32)).wrapping_neg(), ((qdf_mem_malloc_flags()) as u32));
        } else {
            osif_indcate_connect_results(vdev, osif_priv, rsp);
        }
    }
    osif_cm_connect_comp_ind(vdev, rsp, (0 as u32));
    return (0 as u32);
}

// source line 1724
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_failed_candidate_handler(mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut wlan_cm_connect_resp) -> u32 {
    let mut osif_priv: *mut vdev_osif_priv = wlan_vdev_get_ospriv(vdev);
    osif_dump_connect_rsp(vdev, osif_priv, rsp);
    if (!(wlan_vdev_mlme_is_mlo_vdev(vdev))) {
        osif_check_and_unlink_bss(vdev, rsp);
    }
    return (0 as u32);
}

