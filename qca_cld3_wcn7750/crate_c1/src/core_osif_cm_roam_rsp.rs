// ===========================================================================
// LAYER 1: Module Core Logic — osif_cm_roam_rsp
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/mlme/src/osif_cm_roam_rsp.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 42
#[inline(always)]
unsafe extern "C" fn osif_update_fils_hlp_data(mut dev: *mut net_device, mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut wlan_cm_connect_resp) {
    if ((!(((*(rsp)).connect_ies).fils_ie).is_null()) && (((((*(((*(rsp)).connect_ies).fils_ie)).hlp_data_len) as i32)) != 0)) {
        osif_cm_set_hlp_data(dev, vdev, rsp);
    }
}

// source line 61
unsafe extern "C" fn osif_copy_roamed_info(mut info: *mut cfg80211_roam_info, mut bss: *mut cfg80211_bss, mut vdev: *mut wlan_objmgr_vdev) {
    if wlan_vdev_mlme_is_mlo_vdev(vdev) {
        return;
    }
    ((*((((&raw mut (*(info)).links)) as *mut __anon_rec_7bce38cd1376)).wrapping_offset(((0 as i32)) as isize))).bss = bss;
}

// source line 82
unsafe extern "C" fn osif_roam_populate_mlo_info_for_link(mut roamed_vdev: *mut wlan_objmgr_vdev, mut roam_info: *mut cfg80211_roam_info, mut link_id: u8, mut bss: *mut cfg80211_bss, mut self_link_addr: *mut u8, mut bssid: *mut u8) {
    { let __lp = ((&raw mut (*(roam_info)).valid_links)) as *mut u16; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << ((((link_id) as i32)) as u32))) as u16))); *__lp = __nv; __nv };
    ((*((((&raw mut (*(roam_info)).links)) as *mut __anon_rec_7bce38cd1376)).wrapping_offset((link_id) as isize))).bssid = ((bssid) as *const u8);
    ((*((((&raw mut (*(roam_info)).links)) as *mut __anon_rec_7bce38cd1376)).wrapping_offset((link_id) as isize))).addr = ((self_link_addr) as *const u8);
    if !(bss).is_null() {
        ((*((((&raw mut (*(roam_info)).links)) as *mut __anon_rec_7bce38cd1376)).wrapping_offset((link_id) as isize))).bss = bss;
    }
    mlo_mgr_osif_update_connect_info(roamed_vdev, ((link_id) as i32));
}

// source line 97
unsafe extern "C" fn osif_populate_partner_links_roam_mlo_params(mut roamed_vdev: *mut wlan_objmgr_vdev, mut rsp: *mut wlan_cm_connect_resp, mut roam_info_params: *mut cfg80211_roam_info) {
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut rsp_partner_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
    let mut assoc_partner_info: mlo_partner_info = { let mut __init: mlo_partner_info = core::mem::zeroed();
__init.num_partner_links = (0 as u8);
__init };
    let mut bss: *mut cfg80211_bss = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cfg80211_bss);
    let mut qdf_status: u32 = 0 as u32;
    let mut link_id: u8 = (0 as u8);
    let mut num_links: u8 = 0 as u8;
    let mut i: i32 = 0 as i32;
    pdev = wlan_vdev_get_pdev(roamed_vdev);
    if (!(!(pdev).is_null())) {
        return;
    }
    qdf_status = osif_get_partner_info_from_mlie(rsp, (((&raw mut (assoc_partner_info))) as *mut mlo_partner_info));
    if (((0 as u32)) != (qdf_status)) {
        return;
    }
    num_links = ((*(rsp)).ml_parnter_info).num_partner_links;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((num_links) as i32)))) { break '__kf_loop_1; }
            let mut link_info: *mut mlo_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mlo_link_info);
            rsp_partner_info = (((((((&raw mut ((*(rsp)).ml_parnter_info).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((i) as isize))) as *mut mlo_link_info);
            qdf_status = osif_get_link_id_from_assoc_ml_ie(rsp_partner_info, (((&raw mut (assoc_partner_info))) as *mut mlo_partner_info), (((&raw mut (link_id))) as *mut u8));
            if (((0 as u32)) != (qdf_status)) {
                continue '__kf_loop_1;
            }
            link_info = mlo_mgr_get_ap_link_by_link_id((*(roamed_vdev)).mlo_dev_ctx, ((link_id) as i32));
            if (!(!(link_info).is_null())) {
                __qdf_trace_noop((((72 as i32)) as u32), ((b"link info not found for link_id:%d\0".as_ptr()) as *const u8), ((link_id) as i32));
                continue '__kf_loop_1;
            }
            bss = osif_get_chan_bss_from_kernel(roamed_vdev, rsp_partner_info, rsp);
            osif_roam_populate_mlo_info_for_link(roamed_vdev, roam_info_params, link_id, bss, (((&raw mut ((*(link_info)).link_addr).bytes)) as *mut u8), (((&raw mut ((*(link_info)).ap_link_addr).bytes)) as *mut u8));
        }
    }
}

// source line 149
unsafe extern "C" fn osif_fill_peer_mld_mac_roam_info(mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut wlan_cm_connect_resp, mut roam_info_params: *mut cfg80211_roam_info) -> u32 {
    let mut peer_obj: *mut wlan_objmgr_peer = wlan_objmgr_get_peer_by_mac(wlan_vdev_get_psoc(vdev), (((&raw mut ((*(rsp)).bssid).bytes)) as *mut u8), (((6 as i32)) as u32));
    if (!(!(peer_obj).is_null())) {
        return (((4 as i32)) as u32);
    }
    (*(roam_info_params)).ap_mld_addr = ((wlan_peer_mlme_get_mldaddr(peer_obj)) as *const u8);
    wlan_objmgr_peer_release_ref(peer_obj, (((6 as i32)) as u32));
    return (0 as u32);
}

// source line 168
unsafe extern "C" fn osif_debug_mlo_roam_duplicate_bss(mut rsp: *mut wlan_cm_connect_resp, mut bss: *mut cfg80211_bss, mut assoc_link_id: u8, mut conn_rsp: *mut cfg80211_roam_info) {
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
            if (!(!(((*((((&raw mut (*(conn_rsp)).links)) as *mut __anon_rec_7bce38cd1376)).wrapping_offset((link_id) as isize))).bss).is_null())) {
                continue '__kf_loop_1;
            }
            if ((((((link_id) as i32)) != (((assoc_link_id) as i32)))) && (((((*((((&raw mut (*(conn_rsp)).links)) as *mut __anon_rec_7bce38cd1376)).wrapping_offset((link_id) as isize))).bss) == (bss)))) {
                qdf_trace_msg((((72 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: link bss, link_id %d freq %d bssid %pM same as assoc bss, link %d freq %d bssid %pM\0".as_ptr()) as *const u8), ((b"osif_debug_mlo_roam_duplicate_bss\0".as_ptr()) as *const u8), ((link_id) as i32), (((*(partner_info)).chan_freq) as i32), (((&raw mut ((*(partner_info)).link_addr).bytes)) as *mut u8), ((assoc_link_id) as i32), (*(rsp)).freq, (((&raw mut ((*(rsp)).bssid).bytes)) as *mut u8));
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
                    if (!(!(((*((((&raw mut (*(conn_rsp)).links)) as *mut __anon_rec_7bce38cd1376)).wrapping_offset((link_id) as isize))).bss).is_null())) {
                        continue '__kf_loop_2;
                    }
                    if ((((*((((&raw mut (*(conn_rsp)).links)) as *mut __anon_rec_7bce38cd1376)).wrapping_offset((link_id_cmp) as isize))).bss) == (((*((((&raw mut (*(conn_rsp)).links)) as *mut __anon_rec_7bce38cd1376)).wrapping_offset((link_id) as isize))).bss)) {
                        qdf_trace_msg((((72 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: link bss, link_id %d freq %d bssid %pM same as link bss, link %d freq %d bssid %pM\0".as_ptr()) as *const u8), ((b"osif_debug_mlo_roam_duplicate_bss\0".as_ptr()) as *const u8), ((link_id) as i32), (((*(partner_info)).chan_freq) as i32), (((&raw mut ((*(partner_info)).link_addr).bytes)) as *mut u8), ((link_id_cmp) as i32), (((*(info)).chan_freq) as i32), (((&raw mut ((*(info)).link_addr).bytes)) as *mut u8));
                    }
                }
            }
        }
    }
}

// source line 211
unsafe extern "C" fn osif_fill_mlo_roam_params(mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut wlan_cm_connect_resp, mut bss: *mut cfg80211_bss, mut info: *mut cfg80211_roam_info) {
    let mut qdf_status: u32 = 0 as u32;
    let mut assoc_link_id: u8 = 0 as u8;
    if (!(wlan_vdev_mlme_is_mlo_vdev(vdev))) {
        return;
    }
    qdf_status = osif_fill_peer_mld_mac_roam_info(vdev, rsp, info);
    if (((0 as u32)) != (qdf_status)) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to fill peer mld address: %d\0".as_ptr()) as *const u8), ((b"osif_fill_mlo_roam_params\0".as_ptr()) as *const u8), qdf_status);
        return;
    }
    assoc_link_id = wlan_vdev_get_link_id(vdev);
    osif_roam_populate_mlo_info_for_link(vdev, info, assoc_link_id, bss, wlan_vdev_mlme_get_macaddr(vdev), (((&raw mut ((*(rsp)).bssid).bytes)) as *mut u8));
    __qdf_trace_noop((((72 as i32)) as u32), ((b"Vdev %d, Num partner links %d, valid links mask 0x%x Assoc link %u\0".as_ptr()) as *const u8), (((*(rsp)).vdev_id) as i32), ((((*(rsp)).ml_parnter_info).num_partner_links) as i32), (((*(info)).valid_links) as i32), ((assoc_link_id) as i32));
    osif_populate_partner_links_roam_mlo_params(vdev, rsp, info);
    osif_debug_mlo_roam_duplicate_bss(rsp, bss, assoc_link_id, info);
}

// source line 262
unsafe extern "C" fn osif_roamed_ind(mut dev: *mut net_device, mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut wlan_cm_connect_resp, mut bss: *mut cfg80211_bss, mut req_ie: *const u8, mut req_ie_len: u64, mut resp_ie: *const u8, mut resp_ie_len: u64) {
    let mut info: cfg80211_roam_info = { let mut __init: cfg80211_roam_info = core::mem::zeroed();
__init.req_ie = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init };
    osif_copy_roamed_info((((&raw mut (info))) as *mut cfg80211_roam_info), bss, vdev);
    (info).req_ie = req_ie;
    (info).req_ie_len = req_ie_len;
    (info).resp_ie = resp_ie;
    (info).resp_ie_len = resp_ie_len;
    osif_fill_mlo_roam_params(vdev, rsp, bss, (((&raw mut (info))) as *mut cfg80211_roam_info));
    cfg80211_roamed(dev, (((&raw mut (info))) as *mut cfg80211_roam_info), ((qdf_mem_malloc_flags()) as u32));
}

// source line 307
unsafe extern "C" fn osif_add_fils_params_roam_auth_event(mut skb: *mut sk_buff, mut roam_info: *mut wlan_roam_sync_info) -> i32 {
    if ((((*(roam_info)).pmk_len) != 0) && ((nla_put(skb, (11 as i32), (((*(roam_info)).pmk_len) as i32), (((((&raw mut (*(roam_info)).pmk)) as *mut u8)) as *const core::ffi::c_void))) != 0)) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pmk send fail\0".as_ptr()) as *const u8), ((b"osif_add_fils_params_roam_auth_event\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (nla_put(skb, (12 as i32), (16 as i32), (((((&raw mut (*(roam_info)).pmkid)) as *mut u8)) as *const core::ffi::c_void))) != 0 {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pmkid send fail\0".as_ptr()) as *const u8), ((b"osif_add_fils_params_roam_auth_event\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    __qdf_trace_noop((((72 as i32)) as u32), ((b"Update ERP Seq Num %d, Next ERP Seq Num %d\0".as_ptr()) as *const u8), (((*(roam_info)).update_erp_next_seq_num) as i32), (((*(roam_info)).next_erp_seq_num) as i32));
    if ((((((*(roam_info)).update_erp_next_seq_num) as i32)) != 0) && ((nla_put_u16(skb, (13 as i32), (*(roam_info)).next_erp_seq_num)) != 0)) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ERP seq num send fail\0".as_ptr()) as *const u8), ((b"osif_add_fils_params_roam_auth_event\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 352
unsafe extern "C" fn osif_get_roam_reason(mut roam_scan_trigger: u16) -> u32 {
    match ((((roam_scan_trigger) as i32)) as i128) {
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        3 | 8 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        7 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        9 => '__kf_sw_1: {
            return (((6 as i32)) as u32);
        },
        10 => '__kf_sw_1: {
            return (((7 as i32)) as u32);
        },
        12 => '__kf_sw_1: {
            return (((8 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (0 as u32);
        },
    }
    return (0 as u32);
}

// source line 381
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_get_bss_mac_addr(mut vdev: *mut wlan_objmgr_vdev) -> *mut u8 {
    let mut peer: *mut wlan_objmgr_peer = wlan_vdev_get_bsspeer(vdev);
    if !(peer).is_null() {
        if wlan_vdev_mlme_is_mlo_vdev(vdev) {
            return wlan_peer_mlme_get_mldaddr(peer);
        } else {
            return wlan_peer_get_macaddr(peer);
        }
    } else {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)
}

// source line 410
unsafe extern "C" fn osif_send_roam_auth_mlo_links_event(mut skb: *mut sk_buff, mut vdev: *mut wlan_objmgr_vdev, mut osif_priv: *mut vdev_osif_priv, mut rsp: *mut wlan_cm_connect_resp) -> i32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut roam_offload_enable: bool = false;
    let mut i: u8 = 0 as u8;
    let mut mlo_links: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut mlo_links_info: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut link_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut link_vdev_id: u8 = 0 as u8;
    let mut link_id: u8 = 0 as u8;
    let mut link_addr: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    if (!(!(vdev).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    psoc = wlan_vdev_get_psoc(vdev);
    ucfg_mlme_get_roaming_offload(psoc, (((&raw mut (roam_offload_enable))) as *mut bool));
    if (!(roam_offload_enable)) {
        return ((22 as i32)).wrapping_neg();
    }
    mlo_links = nla_nest_start(skb, (15 as i32));
    if (!(!(mlo_links).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_nest_start error\0".as_ptr()) as *const u8), ((b"osif_send_roam_auth_mlo_links_event\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((((*(rsp)).ml_parnter_info).num_partner_links) as i32)))) { break '__kf_loop_1; }
            mlo_links_info = nla_nest_start(skb, ((i) as i32));
            if (!(!(mlo_links_info).is_null())) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla nest start fail\0".as_ptr()) as *const u8), ((b"osif_send_roam_auth_mlo_links_event\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            __qdf_trace_noop((((72 as i32)) as u32), ((b"send roam auth for partner link:%d\0".as_ptr()) as *const u8), ((((*((((&raw mut ((*(rsp)).ml_parnter_info).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((i) as isize))).link_id) as i32));
            if (nla_put_u8(skb, (1 as i32), ((*((((&raw mut ((*(rsp)).ml_parnter_info).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((i) as isize))).link_id)) != 0 {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla put fail\0".as_ptr()) as *const u8), ((b"osif_send_roam_auth_mlo_links_event\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            if (nla_put(skb, (3 as i32), (6 as i32), (((((((&raw mut ((*((((&raw mut ((*(rsp)).ml_parnter_info).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((i) as isize))).link_addr)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void)) as *const core::ffi::c_void))) != 0 {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla put fail\0".as_ptr()) as *const u8), ((b"osif_send_roam_auth_mlo_links_event\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            link_vdev_id = ((*((((&raw mut ((*(rsp)).ml_parnter_info).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((i) as isize))).vdev_id;
            link_id = ((*((((&raw mut ((*(rsp)).ml_parnter_info).partner_link_info)) as *mut mlo_link_info)).wrapping_offset((i) as isize))).link_id;
            if ((((link_vdev_id) as i32)) == ((255 as i32))) {
                let mut standby_info: *mut mlo_link_info = mlo_mgr_get_ap_link_by_link_id((*(vdev)).mlo_dev_ctx, ((link_id) as i32));
                if !(standby_info).is_null() {
                    link_addr = (*(standby_info)).link_addr;
                } else {
                    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: link addr is null for id:%d\0".as_ptr()) as *const u8), ((b"osif_send_roam_auth_mlo_links_event\0".as_ptr()) as *const u8), ((link_id) as i32));
                    return ((22 as i32)).wrapping_neg();
                }
            } else {
                link_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, link_vdev_id, (((88 as i32)) as u32));
                if (!(!(link_vdev).is_null())) {
                    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: link vdev is null\0".as_ptr()) as *const u8), ((b"osif_send_roam_auth_mlo_links_event\0".as_ptr()) as *const u8));
                    return ((22 as i32)).wrapping_neg();
                }
                qdf_copy_macaddr((((&raw mut (link_addr))) as *mut qdf_mac_addr), ((((wlan_vdev_mlme_get_macaddr(link_vdev)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
                wlan_objmgr_vdev_release_ref(link_vdev, (((88 as i32)) as u32));
            }
            if (nla_put(skb, (2 as i32), (6 as i32), (((((&raw mut (link_addr).bytes)) as *mut u8)) as *const core::ffi::c_void))) != 0 {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla put fail\0".as_ptr()) as *const u8), ((b"osif_send_roam_auth_mlo_links_event\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            nla_nest_end(skb, mlo_links_info);
        }
    }
    nla_nest_end(skb, mlo_links);
    return (0 as i32);
}

// source line 557
unsafe extern "C" fn osif_send_roam_auth_event(mut vdev: *mut wlan_objmgr_vdev, mut osif_priv: *mut vdev_osif_priv, mut rsp: *mut wlan_cm_connect_resp, mut req_ie: *const u8, mut req_ie_len: u64, mut resp_ie: *const u8, mut resp_ie_len: u64) -> i32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut fils_params_len: u32 = 0 as u32;
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut roaming_info: *mut wlan_roam_sync_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_roam_sync_info);
    let mut status: i32 = 0 as i32;
    let mut akm: i32 = 0 as i32;
    let mut roam_offload_enable: bool = false;
    let mut bss_mac_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut num_of_links: u8 = 0 as u8;
    '__lbl_nla_put_failure: {
        skb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
        num_of_links = (0 as u8);
        psoc = wlan_vdev_get_psoc(vdev);
        ucfg_mlme_get_roaming_offload(psoc, (((&raw mut (roam_offload_enable))) as *mut bool));
        if (!(roam_offload_enable)) {
            return (0 as i32);
        }
        roaming_info = (*(rsp)).roaming_info;
        fils_params_len = (((((((((((*(roaming_info)).pmk_len).wrapping_add((((16 as i32)) as u32)))) as u64)).wrapping_add((2u64)))).wrapping_add((((48 as i32)) as u64)))) as u32);
        if wlan_vdev_mlme_is_mlo_vdev(vdev) {
            num_of_links = ((*(rsp)).ml_parnter_info).num_partner_links;
            skb = cfg80211_vendor_event_alloc((*((*(osif_priv)).wdev)).wiphy, (*(osif_priv)).wdev, (((((((((((((((((((((((((((((((6 as i32)).wrapping_mul(((num_of_links) as i32)))) as u64)).wrapping_add((((1u64)).wrapping_mul(((num_of_links) as u64)))))).wrapping_add((((((6 as i32)).wrapping_mul(((num_of_links) as i32)))) as u64)))).wrapping_add(req_ie_len))).wrapping_add(resp_ie_len))).wrapping_add((1u64)))).wrapping_add((((8 as i32)) as u64)))).wrapping_add((((*(roaming_info)).kck_len) as u64)))).wrapping_add((((*(roaming_info)).kek_len) as u64)))).wrapping_add((2u64)))).wrapping_add((1u64)))).wrapping_add((((144 as i32)) as u64)))).wrapping_add(((fils_params_len) as u64)))) as i32), (12 as i32), ((qdf_mem_malloc_flags()) as u32));
        } else {
            skb = cfg80211_vendor_event_alloc((*((*(osif_priv)).wdev)).wiphy, (*(osif_priv)).wdev, (((((((((((((((((((((((((6 as i32)) as u64)).wrapping_add(req_ie_len))).wrapping_add(resp_ie_len))).wrapping_add((1u64)))).wrapping_add((((8 as i32)) as u64)))).wrapping_add((((*(roaming_info)).kck_len) as u64)))).wrapping_add((((*(roaming_info)).kek_len) as u64)))).wrapping_add((2u64)))).wrapping_add((1u64)))).wrapping_add((((144 as i32)) as u64)))).wrapping_add(((fils_params_len) as u64)))) as i32), (12 as i32), ((qdf_mem_malloc_flags()) as u32));
        }
        if (!(!(skb).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cfg80211_vendor_event_alloc failed\0".as_ptr()) as *const u8), ((b"osif_send_roam_auth_event\0".as_ptr()) as *const u8));
            return ((1 as i32)).wrapping_neg();
        }
        bss_mac_addr = osif_get_bss_mac_addr(vdev);
        if (!(!(bss_mac_addr).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid bss mac addr\0".as_ptr()) as *const u8), ((b"osif_send_roam_auth_event\0".as_ptr()) as *const u8));
            break '__lbl_nla_put_failure;
        }
        if (((((nla_put(skb, (1 as i32), (6 as i32), ((bss_mac_addr) as *const core::ffi::c_void))) != 0) || ((nla_put(skb, (2 as i32), ((req_ie_len) as i32), ((req_ie) as *const core::ffi::c_void))) != 0))) || ((nla_put(skb, (3 as i32), ((resp_ie_len) as i32), ((resp_ie) as *const core::ffi::c_void))) != 0)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla put fail\0".as_ptr()) as *const u8), ((b"osif_send_roam_auth_event\0".as_ptr()) as *const u8));
            break '__lbl_nla_put_failure;
        }
        if (((((*(roaming_info)).auth_status) as i32)) == ((2 as i32))) {
            __qdf_trace_noop((((72 as i32)) as u32), ((b"Include Auth Params TLV's\0".as_ptr()) as *const u8));
            if (nla_put_u8(skb, (4 as i32), (((1 as i32)) as u8))) != 0 {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla put fail\0".as_ptr()) as *const u8), ((b"osif_send_roam_auth_event\0".as_ptr()) as *const u8));
                break '__lbl_nla_put_failure;
            }
            akm = wlan_crypto_get_param(vdev, (((7 as i32)) as u32));
            if (((((((((((((((((((!((((akm) & ((32 as i32)))) != 0))) && ((!((((akm) & ((64 as i32)))) != 0))))) && ((!((((akm) & ((2048 as i32)))) != 0))))) && ((!((((akm) & ((16777216 as i32)))) != 0))))) && ((!((((akm) & ((16384 as i32)))) != 0))))) && ((!((((akm) & ((268435456 as i32)))) != 0))))) && ((!((((akm) & ((1048576 as i32)))) != 0))))) && ((!((((akm) & ((2097152 as i32)))) != 0))))) && ((!((((akm) & ((33554432 as i32)))) != 0))))) && ((nla_put(skb, (5 as i32), (8 as i32), (((((&raw mut (*(roaming_info)).replay_ctr)) as *mut u8)) as *const core::ffi::c_void))) != 0)) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: non FT/non CCKM connection\0".as_ptr()) as *const u8), ((b"osif_send_roam_auth_event\0".as_ptr()) as *const u8));
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to send replay counter\0".as_ptr()) as *const u8), ((b"osif_send_roam_auth_event\0".as_ptr()) as *const u8));
                break '__lbl_nla_put_failure;
            }
            if (((((((((((*(roaming_info)).kek_len) as i32)) > ((64 as i32)))) || ((((((*(roaming_info)).kck_len) as i32)) > ((32 as i32)))))) || ((nla_put(skb, (6 as i32), (((*(roaming_info)).kck_len) as i32), (((((&raw mut (*(roaming_info)).kck)) as *mut u8)) as *const core::ffi::c_void))) != 0))) || ((nla_put(skb, (7 as i32), (((*(roaming_info)).kek_len) as i32), (((((&raw mut (*(roaming_info)).kek)) as *mut u8)) as *const core::ffi::c_void))) != 0)) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla put fail, kek_len %d\0".as_ptr()) as *const u8), ((b"osif_send_roam_auth_event\0".as_ptr()) as *const u8), (((*(roaming_info)).kek_len) as i32));
                break '__lbl_nla_put_failure;
            }
            if (nla_put_u16(skb, (14 as i32), ((osif_get_roam_reason((*(roaming_info)).roam_reason)) as u16))) != 0 {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: roam reason send failure\0".as_ptr()) as *const u8), ((b"osif_send_roam_auth_event\0".as_ptr()) as *const u8));
                break '__lbl_nla_put_failure;
            }
            status = osif_add_fils_params_roam_auth_event(skb, roaming_info);
            if (status) != 0 {
                break '__lbl_nla_put_failure;
            }
            osif_cm_save_gtk(vdev, rsp);
            __qdf_trace_noop((((72 as i32)) as u32), ((b"replay_ctr 0x%llx kck %d kek %d\0".as_ptr()) as *const u8), (*((((((&raw mut (*(roaming_info)).replay_ctr)) as *mut u8)) as *mut u64))), (((*(roaming_info)).kck_len) as i32), (((*(roaming_info)).kek_len) as i32));
        } else {
            __qdf_trace_noop((((72 as i32)) as u32), ((b"No Auth Params TLV's\0".as_ptr()) as *const u8));
            if (nla_put_u8(skb, (4 as i32), (0 as u8))) != 0 {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla put fail\0".as_ptr()) as *const u8), ((b"osif_send_roam_auth_event\0".as_ptr()) as *const u8));
                break '__lbl_nla_put_failure;
            }
        }
        __qdf_trace_noop((((72 as i32)) as u32), ((b"Auth Status = %d Subnet Change Status = %d\0".as_ptr()) as *const u8), (((*(roaming_info)).auth_status) as i32), (((*(roaming_info)).subnet_change_status) as i32));
        if ((*(roaming_info)).subnet_change_status) != 0 {
            if (nla_put_u8(skb, (8 as i32), (*(roaming_info)).subnet_change_status)) != 0 {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla put fail\0".as_ptr()) as *const u8), ((b"osif_send_roam_auth_event\0".as_ptr()) as *const u8));
                break '__lbl_nla_put_failure;
            }
        }
        if wlan_vdev_mlme_is_mlo_vdev(vdev) {
            status = osif_send_roam_auth_mlo_links_event(skb, vdev, osif_priv, rsp);
            if (status) != 0 {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Send mlo link fail\0".as_ptr()) as *const u8), ((b"osif_send_roam_auth_event\0".as_ptr()) as *const u8));
                break '__lbl_nla_put_failure;
            }
        }
        cfg80211_vendor_event(skb, ((qdf_mem_malloc_flags()) as u32));
        return (0 as i32);
    } // label: nla_put_failure
    kfree_skb(skb);
    return ((1 as i32)).wrapping_neg();
    0 as i32
}

// source line 760
unsafe extern "C" fn osif_cm_get_reassoc_req_ie_data(mut assoc_req: *mut element_info, mut ie_data_len: *mut u64, mut ie_data_ptr: *mut *const u8) {
    if (((((!(((*(assoc_req)).len) != 0))) || ((!(!((*(assoc_req)).ptr).is_null()))))) || ((((*(assoc_req)).len) <= ((((10 as i32)) as u32))))) {
        return;
    }
    (*(ie_data_len)) = (((((*(assoc_req)).len).wrapping_sub((((10 as i32)) as u32)))) as u64);
    (*(ie_data_ptr)) = ((((*(assoc_req)).ptr).wrapping_offset(((10 as i32)) as isize)) as *const u8);
}

// source line 773
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_indicate_reassoc_results(mut vdev: *mut wlan_objmgr_vdev, mut osif_priv: *mut vdev_osif_priv, mut rsp: *mut wlan_cm_connect_resp) {
    let mut dev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut req_len: u64 = 0 as u64;
    let mut req_ie: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut rsp_len: u64 = 0 as u64;
    let mut rsp_ie: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut bss: *mut cfg80211_bss = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cfg80211_bss);
    let mut chan: *mut ieee80211_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_channel);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut status: u32 = 0 as u32;
    '__lbl_issue_disconnect: {
        dev = (*((*(osif_priv)).wdev)).netdev;
        req_len = (0 as u64);
        req_ie = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
        rsp_len = (0 as u64);
        rsp_ie = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
        if (((((wlan_vdev_mlme_is_mlo_vdev(vdev)) as i32)) != 0) && ((((wlan_vdev_mlme_is_mlo_link_vdev(vdev)) as i32)) != 0)) {
            return;
        }
        if (((0 as u32)) != ((*(rsp)).connect_status)) {
            return;
        }
        psoc = wlan_vdev_get_psoc(vdev);
        if (!(!(psoc).is_null())) {
            return;
        }
        chan = ieee80211_get_channel((*((*(osif_priv)).wdev)).wiphy, (((*(rsp)).freq) as i32));
        bss = wlan_cfg80211_get_bss((*((*(osif_priv)).wdev)).wiphy, chan, (((((&raw mut ((*(rsp)).bssid).bytes)) as *mut u8)) as *const u8), (((((&raw mut ((*(rsp)).ssid).ssid)) as *mut u8)) as *const u8), ((((*(rsp)).ssid).length) as u64));
        if (!(!(bss).is_null())) {
            bss = wlan_cfg80211_get_bss((*((*(osif_priv)).wdev)).wiphy, chan, (((((&raw mut ((*(rsp)).bssid).bytes)) as *mut u8)) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (0 as u64));
            if (!(!(bss).is_null())) {
                qdf_trace_msg((((72 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: BSS %pM is null, issue disconnect\0".as_ptr()) as *const u8), ((b"osif_indicate_reassoc_results\0".as_ptr()) as *const u8), (((&raw mut ((*(rsp)).bssid).bytes)) as *mut u8));
                break '__lbl_issue_disconnect;
            }
        }
        if (wlan_cm_connect_resp::__bf_get_is_assoc(((rsp) as *const wlan_cm_connect_resp))) != 0 {
            osif_cm_get_assoc_req_ie_data((((&raw mut ((*(rsp)).connect_ies).assoc_req)) as *mut element_info), (((&raw mut (req_len))) as *mut u64), (((&raw mut (req_ie))) as *mut *const u8));
        } else {
            osif_cm_get_reassoc_req_ie_data((((&raw mut ((*(rsp)).connect_ies).assoc_req)) as *mut element_info), (((&raw mut (req_len))) as *mut u64), (((&raw mut (req_ie))) as *mut *const u8));
        }
        osif_cm_get_assoc_rsp_ie_data((((&raw mut ((*(rsp)).connect_ies).assoc_rsp)) as *mut element_info), (((&raw mut (rsp_len))) as *mut u64), (((&raw mut (rsp_ie))) as *mut *const u8));
        osif_roamed_ind(dev, vdev, rsp, bss, req_ie, req_len, rsp_ie, rsp_len);
        osif_send_roam_auth_event(vdev, osif_priv, rsp, req_ie, req_len, rsp_ie, rsp_len);
        osif_update_fils_hlp_data(dev, vdev, rsp);
        return;
    } // label: issue_disconnect
    status = ((osif_cm_disconnect(dev, vdev, (((1 as i32)) as u16))) as u32);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Disconnect failed with status %d\0".as_ptr()) as *const u8), ((b"osif_indicate_reassoc_results\0".as_ptr()) as *const u8), status);
    }
}

// source line 835
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_pmksa_candidate_notify(mut vdev: *mut wlan_objmgr_vdev, mut bssid: *mut qdf_mac_addr, mut index: i32, mut preauth: bool) -> u32 {
    let mut osif_priv: *mut vdev_osif_priv = wlan_vdev_get_ospriv(vdev);
    let mut wdev: *mut wireless_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wireless_dev);
    if (!(!(osif_priv).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev osif priv\0".as_ptr()) as *const u8), ((b"osif_pmksa_candidate_notify\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wdev = (*(osif_priv)).wdev;
    if (!(!(wdev).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wdev is null\0".as_ptr()) as *const u8), ((b"osif_pmksa_candidate_notify\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    __qdf_trace_noop((((72 as i32)) as u32), ((b"is going to notify supplicant of:\0".as_ptr()) as *const u8));
    qdf_trace_msg((((72 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: %pM\0".as_ptr()) as *const u8), ((b"osif_pmksa_candidate_notify\0".as_ptr()) as *const u8), (((&raw mut (*(bssid)).bytes)) as *mut u8));
    cfg80211_pmksa_candidate_notify((*(wdev)).netdev, index, (((((&raw mut (*(bssid)).bytes)) as *mut u8)) as *const u8), preauth, ((qdf_mem_malloc_flags()) as u32));
    return (0 as u32);
}

