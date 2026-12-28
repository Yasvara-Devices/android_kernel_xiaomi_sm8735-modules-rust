// ===========================================================================
// LAYER 1: Module Core Logic — osif_cm_disconnect_rsp
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/mlme/src/osif_cm_disconnect_rsp.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 51
unsafe extern "C" fn osif_validate_disconnect_and_reset_src_id(mut osif_priv: *mut vdev_osif_priv, mut rsp: *mut wlan_cm_discon_rsp) -> u32 {
    let mut status: u32 = 0 as u32;
    '__lbl_rel_lock: {
        status = (0 as u32);
        qdf_spinlock_acquire((((&raw mut ((*(osif_priv)).cm_info).cmd_id_lock)) as *mut qdf_spinlock));
        if (((((((((*(rsp)).req).req).source) == ((((9 as i32)) as u32)))) || ((((((*(rsp)).req).req).source) == ((((15 as i32)) as u32)))))) || ((((ucfg_cm_is_link_switch_disconnect_resp(rsp)) as i32)) != 0)) {
            __qdf_trace_noop((((72 as i32)) as u32), ((b"ignore internal disconnect\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_rel_lock;
        }
        if ((((((*(rsp)).req).cm_id) != (((*(osif_priv)).cm_info).last_id))) || ((((((*(rsp)).req).req).source) != (((*(osif_priv)).cm_info).last_source)))) {
            __qdf_trace_noop((((72 as i32)) as u32), ((b"Ignore as cm_id(0x%x)/src(%d) didn't match stored cm_id(0x%x)/src(%d)\0".as_ptr()) as *const u8), ((*(rsp)).req).cm_id, (((*(rsp)).req).req).source, ((*(osif_priv)).cm_info).last_id, ((*(osif_priv)).cm_info).last_source);
            status = (((4 as i32)) as u32);
            break '__lbl_rel_lock;
        }
        osif_cm_reset_id_and_src_no_lock(osif_priv);
    } // label: rel_lock
    qdf_spinlock_release((((&raw mut ((*(osif_priv)).cm_info).cmd_id_lock)) as *mut qdf_spinlock));
    return status;
    0 as u32
}

// source line 92
unsafe extern "C" fn osif_cm_indicate_disconnect_result(mut dev: *mut net_device, mut reason: u32, mut ie: *const u8, mut ie_len: u64, mut locally_generated: bool, mut link_id: i32, mut gfp: u32) {
    cfg80211_disconnected(dev, ((reason) as u16), ie, ie_len, locally_generated, gfp);
}

// source line 130
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_cm_indicate_disconnect(mut vdev: *mut wlan_objmgr_vdev, mut dev: *mut net_device, mut reason: u32, mut locally_generated: bool, mut ie: *const u8, mut ie_len: u64, mut link_id: i32, mut gfp: u32) {
    if wlan_vdev_mlme_is_mlo_vdev(vdev) {
        if (!(wlan_vdev_mlme_is_mlo_link_vdev(vdev))) {
            osif_cm_indicate_disconnect_result(dev, reason, ie, ie_len, locally_generated, link_id, gfp);
        }
    } else {
        osif_cm_indicate_disconnect_result(dev, reason, ie, ie_len, locally_generated, link_id, gfp);
    }
}

// source line 312
unsafe extern "C" fn osif_cm_get_disconnect_reason(mut osif_priv: *mut vdev_osif_priv, mut reason: u16) -> u32 {
    let mut ieee80211_reason: u32 = (((1 as i32)) as u32);
    if ((((reason) as i32)) < ((65515 as i32))) {
        ieee80211_reason = ((reason) as u32);
    }
    if ((((reason) as i32)) == ((65533 as i32))) {
        ieee80211_reason = (0 as u32);
    }
    return ieee80211_reason;
}

// source line 330
#[inline(always)]
unsafe extern "C" fn osif_is_disconnect_locally_generated(mut rsp: *mut wlan_cm_discon_rsp) -> bool {
    if (((((*(rsp)).req).req).source) == ((((6 as i32)) as u32))) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 359
unsafe extern "C" fn osif_cm_indicate_qca_reason(mut osif_priv: *mut vdev_osif_priv, mut qca_reason: u32) {
    let mut vendor_event: *mut sk_buff = cfg80211_vendor_event_alloc((*((*(osif_priv)).wdev)).wiphy, (*(osif_priv)).wdev, (((36 as u64)) as i32), (48 as i32), (3264 as u32));
    if (!(!(vendor_event).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cfg80211_vendor_event_alloc failed\0".as_ptr()) as *const u8), ((b"osif_cm_indicate_qca_reason\0".as_ptr()) as *const u8));
        return;
    }
    if (nla_put_u32(vendor_event, (37 as i32), qca_reason)) != 0 {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DISCONNECT_REASON put fail\0".as_ptr()) as *const u8), ((b"osif_cm_indicate_qca_reason\0".as_ptr()) as *const u8));
        kfree_skb(vendor_event);
        return;
    }
    cfg80211_vendor_event(vendor_event, (3264 as u32));
}

// source line 390
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_disconnect_handler(mut vdev: *mut wlan_objmgr_vdev, mut rsp: *mut wlan_cm_discon_rsp) -> u32 {
    let mut ieee80211_reason: u32 = 0 as u32;
    let mut osif_priv: *mut vdev_osif_priv = wlan_vdev_get_ospriv(vdev);
    let mut locally_generated: bool = false;
    let mut status: u32 = (0 as u32);
    let mut qca_reason: u32 = 0 as u32;
    let mut link_id: i32 = ((1 as i32)).wrapping_neg();
    qca_reason = osif_cm_mac_to_qca_reason((((*(rsp)).req).req).reason_code);
    ieee80211_reason = osif_cm_get_disconnect_reason(osif_priv, (((((*(rsp)).req).req).reason_code) as u16));
    locally_generated = osif_is_disconnect_locally_generated(rsp);
    qdf_trace_msg((((72 as i32)) as u32), (((4 as i32)) as u32), ((b"%s(vdevid-%d): %pM %s disconnect %pM cmid 0x%x src %d reason:%u %s vendor:%u %s\0".as_ptr()) as *const u8), (((&raw mut (*((*((*(osif_priv)).wdev)).netdev)).name)) as *mut u8), (((((*(rsp)).req).req).vdev_id) as i32), wlan_vdev_mlme_get_macaddr(vdev), (if (((locally_generated) as i32)) != 0 { ((b"locally-generated\0".as_ptr()) as *mut u8) } else { ((b"\0".as_ptr()) as *mut u8) }), (((&raw mut ((((*(rsp)).req).req).bssid).bytes)) as *mut u8), ((*(rsp)).req).cm_id, (((*(rsp)).req).req).source, ieee80211_reason, ucfg_cm_reason_code_to_str((((*(rsp)).req).req).reason_code), qca_reason, osif_cm_qca_reason_to_str(qca_reason));
    if (((((((((*(rsp)).req).req).source) == ((((6 as i32)) as u32)))) || ((((((*(rsp)).req).req).source) == ((((7 as i32)) as u32)))))) || ((((((wlan_scan_flush_locally_generated_entry(wlan_vdev_get_pdev(vdev), (((&raw mut (((*(rsp)).req).req).bssid)) as *mut qdf_mac_addr))) as i32)) != 0) && ((((((*(rsp)).req).req).source) != ((((17 as i32)) as u32))))))) {
        osif_cm_unlink_bss(vdev, (((&raw mut (((*(rsp)).req).req).bssid)) as *mut qdf_mac_addr));
    }
    status = osif_validate_disconnect_and_reset_src_id(osif_priv, rsp);
    if (((0 as u32)) != (status)) {
        osif_cm_disconnect_comp_ind(vdev, rsp, (((2 as i32)) as u32));
        return status;
    }
    osif_cm_indicate_qca_reason(osif_priv, qca_reason);
    if (((((*(rsp)).req).req).reason_code) == ((((65517 as i32)) as u32))) {
        link_id = ((wlan_vdev_get_link_id(vdev)) as i32);
    }
    osif_cm_disconnect_comp_ind(vdev, rsp, (((1 as i32)) as u32));
    osif_cm_indicate_disconnect(vdev, (*((*(osif_priv)).wdev)).netdev, ieee80211_reason, locally_generated, ((((*(rsp)).ap_discon_ie).ptr) as *const u8), ((((*(rsp)).ap_discon_ie).len) as u64), link_id, ((qdf_mem_malloc_flags()) as u32));
    osif_cm_disconnect_comp_ind(vdev, rsp, (0 as u32));
    return status;
}

