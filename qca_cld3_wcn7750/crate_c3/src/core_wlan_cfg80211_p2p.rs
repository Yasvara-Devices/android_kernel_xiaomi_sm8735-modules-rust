// ===========================================================================
// LAYER 1: Module Core Logic — wlan_cfg80211_p2p
// Source: qcom/opensource/wlan/qcacld-3.0/os_if/p2p/src/wlan_cfg80211_p2p.c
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
    pub static p2p_noa_attr_policy: [nla_policy; 7] = unsafe { { let mut __init: [nla_policy; 7] = core::mem::zeroed();
__init[1].r#type = (((1 as i32)) as u8);
__init[2].r#type = (((3 as i32)) as u8);
__init[3].r#type = (((3 as i32)) as u8);
__init[4].r#type = (((3 as i32)) as u8);
__init[5].r#type = (((1 as i32)) as u8);
__init[6].r#type = (((1 as i32)) as u8);
__init } };
}
pub use __globals::p2p_noa_attr_policy;

// source line 131
unsafe extern "C" fn wlan_p2p_rx_callback(mut user_data: *mut core::ffi::c_void, mut rx_frame: *mut p2p_rx_mgmt_frame) {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut assoc_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut osif_priv: *mut vdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_osif_priv);
    let mut wdev: *mut wireless_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wireless_dev);
    let mut opmode: u32 = 0 as u32;
    let mut dst_macaddr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut p2p_mac_addr: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut r#match: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    let mut hdr_len: u8 = 0 as u8;
    let mut ret: bool = false;
    '__lbl_fail: {
        vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
        dst_macaddr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        p2p_mac_addr = { let mut __init: qdf_mac_addr = core::mem::zeroed();
__init };
        r#match = { let mut __init: [u8; 6] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        ret = ((0 as i32)) != 0;
        psoc = ((user_data) as *mut wlan_objmgr_psoc);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"wlan_p2p_rx_callback\0".as_ptr()) as *const u8));
            return;
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (((*(rx_frame)).vdev_id) as u8), (((15 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"wlan_p2p_rx_callback\0".as_ptr()) as *const u8));
            return;
        }
        assoc_vdev = vdev;
        opmode = wlan_vdev_mlme_get_opmode(assoc_vdev);
        if ucfg_p2p_is_sta_vdev_usage_allowed_for_p2p_dev(psoc) {
            dst_macaddr = (((((((&raw mut (*(rx_frame)).buf)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as *mut u8);
            wlan_mlme_get_p2p_device_mac_addr(vdev, (((&raw mut (p2p_mac_addr))) as *mut qdf_mac_addr));
        }
        if ((!(dst_macaddr).is_null()) && ((((((((((((((((((*(dst_macaddr).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((255 as i32)))) && ((((((*(dst_macaddr).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*(dst_macaddr).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*(dst_macaddr).wrapping_offset(((3 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*(dst_macaddr).wrapping_offset(((4 as i32)) as isize))) as i32)) == ((255 as i32)))))) && ((((((*(dst_macaddr).wrapping_offset(((5 as i32)) as isize))) as i32)) == ((255 as i32)))))) || (((qdf_mem_cmp(((dst_macaddr) as *const core::ffi::c_void), (((((&raw mut (p2p_mac_addr).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64))) == ((0 as i32))))))) {
            wdev = osif_vdev_mgr_get_p2p_wdev();
        } else {
            assoc_vdev = vdev;
            opmode = wlan_vdev_mlme_get_opmode(assoc_vdev);
            if ((((opmode) == ((0 as u32)))) && ((((wlan_vdev_mlme_is_mlo_vdev(vdev)) as i32)) != 0)) {
                assoc_vdev = ucfg_mlo_get_assoc_link_vdev(vdev);
                if (!(!(assoc_vdev).is_null())) {
                    qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Assoc vdev is NULL\0".as_ptr()) as *const u8), ((b"wlan_p2p_rx_callback\0".as_ptr()) as *const u8));
                    break '__lbl_fail;
                }
            }
            osif_priv = wlan_vdev_get_ospriv(assoc_vdev);
            if (!(!(osif_priv).is_null())) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: osif_priv is null\0".as_ptr()) as *const u8), ((b"wlan_p2p_rx_callback\0".as_ptr()) as *const u8));
                break '__lbl_fail;
            }
            wdev = (*(osif_priv)).wdev;
        }
        if (!(!(wdev).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wdev is null\0".as_ptr()) as *const u8), ((b"wlan_p2p_rx_callback\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        hdr_len = ((ieee80211_hdrlen((((*((((&raw mut (*(rx_frame)).buf)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u16))) as u8);
        qdf_mem_copy((((((&raw mut (r#match))) as *mut u8)) as *mut core::ffi::c_void), ((((((&raw mut (*(rx_frame)).buf)) as *mut u8)).wrapping_offset((((hdr_len) as i32)) as isize)) as *const core::ffi::c_void), (if (((((6 as i32)) as u32)) < ((((*(rx_frame)).frame_len).wrapping_sub(((hdr_len) as u32))))) { (((6 as i32)) as u32) } else { (((*(rx_frame)).frame_len).wrapping_sub(((hdr_len) as u32))) }));
        __qdf_trace_noop((((72 as i32)) as u32), ((b"Indicate frame over nl80211, idx:%d and interface %s FC: 0x%x match: %02x%02x%02x%02x%02x%02x\0".as_ptr()) as *const u8), (*((*(wdev)).netdev)).ifindex, (((&raw mut (*((*(wdev)).netdev)).name)) as *mut u8), (((*((((&raw mut (*(rx_frame)).buf)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (r#match))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (r#match))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (r#match))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32), (((*((((&raw mut (r#match))) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32), (((*((((&raw mut (r#match))) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32), (((*((((&raw mut (r#match))) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32));
        ret = cfg80211_rx_mgmt(wdev, (((*(rx_frame)).rx_freq) as i32), (((((*(rx_frame)).rx_rssi).wrapping_mul((((100 as i32)) as u32)))) as i32), (((((&raw mut (*(rx_frame)).buf)) as *mut u8)) as *const u8), (((*(rx_frame)).frame_len) as u64), (((1 as i32)) as u32));
        __qdf_trace_noop((((72 as i32)) as u32), ((b"indicated frame to userspace: %s\0".as_ptr()) as *const u8), (if (((ret) as i32)) != 0 { ((b"Success\0".as_ptr()) as *mut u8) } else { ((b"Fail\0".as_ptr()) as *mut u8) }));
    } // label: fail
    wlan_objmgr_vdev_release_ref(vdev, (((15 as i32)) as u32));
}

// source line 233
unsafe extern "C" fn wlan_p2p_action_tx_cnf_callback(mut user_data: *mut core::ffi::c_void, mut tx_cnf: *mut p2p_tx_cnf) {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut osif_priv: *mut vdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_osif_priv);
    let mut wdev: *mut wireless_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wireless_dev);
    let mut is_success: bool = false;
    let mut src_macaddr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut p2p_mac_addr: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    '__lbl_fail: {
        vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
        p2p_mac_addr = { let mut __init: qdf_mac_addr = core::mem::zeroed();
__init };
        psoc = ((user_data) as *mut wlan_objmgr_psoc);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"wlan_p2p_action_tx_cnf_callback\0".as_ptr()) as *const u8));
            return;
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (((*(tx_cnf)).vdev_id) as u8), (((15 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"wlan_p2p_action_tx_cnf_callback\0".as_ptr()) as *const u8));
            return;
        }
        wlan_mlme_get_p2p_device_mac_addr(vdev, (((&raw mut (p2p_mac_addr))) as *mut qdf_mac_addr));
        src_macaddr = (((((*(tx_cnf)).buf).wrapping_offset(((10 as i32)) as isize))) as *mut u8);
        if (((((((ucfg_p2p_is_sta_vdev_usage_allowed_for_p2p_dev(psoc)) as i32)) != 0) && (!(src_macaddr).is_null()))) && (((qdf_mem_cmp(((src_macaddr) as *const core::ffi::c_void), (((((&raw mut (p2p_mac_addr).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64))) == ((0 as i32))))) {
            wdev = osif_vdev_mgr_get_p2p_wdev();
        } else {
            osif_priv = wlan_vdev_get_ospriv(vdev);
            if (!(!(osif_priv).is_null())) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: osif_priv is null\0".as_ptr()) as *const u8), ((b"wlan_p2p_action_tx_cnf_callback\0".as_ptr()) as *const u8));
                break '__lbl_fail;
            }
            wdev = (*(osif_priv)).wdev;
        }
        if (!(!(wdev).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wireless dev is null\0".as_ptr()) as *const u8), ((b"wlan_p2p_action_tx_cnf_callback\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        __qdf_trace_noop((((72 as i32)) as u32), ((b"send indication to %s interface\0".as_ptr()) as *const u8), (((&raw mut (*((*(wdev)).netdev)).name)) as *mut u8));
        is_success = ((if ((*(tx_cnf)).status) != 0 { (0 as i32) } else { (1 as i32) })) != 0;
        cfg80211_mgmt_tx_status(wdev, (*(tx_cnf)).action_cookie, (((*(tx_cnf)).buf) as *const u8), (((*(tx_cnf)).buf_len) as u64), is_success, (3264 as u32));
    } // label: fail
    wlan_objmgr_vdev_release_ref(vdev, (((15 as i32)) as u32));
}

// source line 309
unsafe extern "C" fn wlan_p2p_lo_event_callback(mut user_data: *mut core::ffi::c_void, mut p2p_lo_event: *mut p2p_lo_event) {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut osif_priv: *mut vdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_osif_priv);
    let mut wdev: *mut wireless_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wireless_dev);
    let mut vendor_event: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut index: u32 = 0 as u32;
    '__lbl_fail: {
        index = (((27 as i32)) as u32);
        __qdf_trace_noop((((72 as i32)) as u32), ((b"user data:%pK, vdev id:%d, reason code:%d\0".as_ptr()) as *const u8), user_data, (*(p2p_lo_event)).vdev_id, (*(p2p_lo_event)).reason_code);
        psoc = ((user_data) as *mut wlan_objmgr_psoc);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"wlan_p2p_lo_event_callback\0".as_ptr()) as *const u8));
            return;
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (((*(p2p_lo_event)).vdev_id) as u8), (((15 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"wlan_p2p_lo_event_callback\0".as_ptr()) as *const u8));
            return;
        }
        osif_priv = wlan_vdev_get_ospriv(vdev);
        if (!(!(osif_priv).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: osif_priv is null\0".as_ptr()) as *const u8), ((b"wlan_p2p_lo_event_callback\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        wdev = (*(osif_priv)).wdev;
        if (!(!(wdev).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wireless dev is null\0".as_ptr()) as *const u8), ((b"wlan_p2p_lo_event_callback\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        vendor_event = cfg80211_vendor_event_alloc((*(wdev)).wiphy, (core::ptr::null_mut::<core::ffi::c_void>() as *mut wireless_dev), (((20 as u64)) as i32), ((index) as i32), (3264 as u32));
        if (!(!(vendor_event).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_cfg80211_vendor_event_alloc failed\0".as_ptr()) as *const u8), ((b"wlan_p2p_lo_event_callback\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        if (nla_put_u32(vendor_event, (8 as i32), (*(p2p_lo_event)).reason_code)) != 0 {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla put failed\0".as_ptr()) as *const u8), ((b"wlan_p2p_lo_event_callback\0".as_ptr()) as *const u8));
            kfree_skb(vendor_event);
            break '__lbl_fail;
        }
        cfg80211_vendor_event(vendor_event, (3264 as u32));
    } // label: fail
    wlan_objmgr_vdev_release_ref(vdev, (((15 as i32)) as u32));
}

// source line 372
#[inline(always)]
unsafe extern "C" fn wlan_p2p_init_lo_event(mut start_param: *mut p2p_start_param, mut psoc: *mut wlan_objmgr_psoc) {
    (*(start_param)).lo_event_cb = Some(wlan_p2p_lo_event_callback);
    (*(start_param)).lo_event_cb_data = ((psoc) as *mut core::ffi::c_void);
}

// source line 394
unsafe extern "C" fn wlan_p2p_event_callback(mut user_data: *mut core::ffi::c_void, mut p2p_event: *mut p2p_event) {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut chan: *mut ieee80211_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ieee80211_channel);
    let mut osif_priv: *mut vdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_osif_priv);
    let mut wdev: *mut wireless_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wireless_dev);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut flag: u8 = 0 as u8;
    '__lbl_fail: {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"user data:%pK, vdev id:%d, event type:%d opmode:%d\0".as_ptr()) as *const u8), user_data, (*(p2p_event)).vdev_id, (*(p2p_event)).roc_event, (*(p2p_event)).opmode);
        psoc = ((user_data) as *mut wlan_objmgr_psoc);
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"wlan_p2p_event_callback\0".as_ptr()) as *const u8));
            return;
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, (((*(p2p_event)).vdev_id) as u8), (((15 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"wlan_p2p_event_callback\0".as_ptr()) as *const u8));
            return;
        }
        flag = (((((((*(p2p_event)).flag) as u64)) & ((1 as u64)))) as u8);
        if (((((((*(p2p_event)).opmode) == ((((7 as i32)) as u32)))) && ((((flag) as i32)) != 0))) && ((((ucfg_p2p_is_sta_vdev_usage_allowed_for_p2p_dev(psoc)) as i32)) != 0)) {
            wdev = osif_vdev_mgr_get_p2p_wdev();
        } else {
            osif_priv = wlan_vdev_get_ospriv(vdev);
            if (!(!(osif_priv).is_null())) {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: osif_priv is null\0".as_ptr()) as *const u8), ((b"wlan_p2p_event_callback\0".as_ptr()) as *const u8));
                break '__lbl_fail;
            }
            wdev = (*(osif_priv)).wdev;
            pdev = wlan_vdev_get_pdev(vdev);
        }
        if (!(!(wdev).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wireless dev is null\0".as_ptr()) as *const u8), ((b"wlan_p2p_event_callback\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        if (((!(!((*(wdev)).wiphy).is_null()))) || ((((*(p2p_event)).chan_freq) == ((0 as u32))))) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wiphy or freq is null\0".as_ptr()) as *const u8), ((b"wlan_p2p_event_callback\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        chan = ieee80211_get_channel((*(wdev)).wiphy, (((*(p2p_event)).chan_freq) as i32));
        if (!(!(chan).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: channel conversion failed\0".as_ptr()) as *const u8), ((b"wlan_p2p_event_callback\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        __qdf_trace_noop((((72 as i32)) as u32), ((b"Indicate frame over nl80211, idx:%d and interface:%s\0".as_ptr()) as *const u8), (*((*(wdev)).netdev)).ifindex, (((&raw mut (*((*(wdev)).netdev)).name)) as *mut u8));
        if (((*(p2p_event)).roc_event) == ((0 as u32))) {
            cfg80211_ready_on_channel(wdev, (*(p2p_event)).cookie, chan, (*(p2p_event)).duration, (3264 as u32));
        } else {
            if (((*(p2p_event)).roc_event) == ((((1 as i32)) as u32))) {
                cfg80211_remain_on_channel_expired(wdev, (*(p2p_event)).cookie, chan, (3264 as u32));
            } else {
                qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid p2p event\0".as_ptr()) as *const u8), ((b"wlan_p2p_event_callback\0".as_ptr()) as *const u8));
            }
        }
    } // label: fail
    wlan_objmgr_vdev_release_ref(vdev, (((15 as i32)) as u32));
}

// source line 475
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_psoc_enable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut start_param: p2p_start_param = core::mem::zeroed::<p2p_start_param>();
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc null\0".as_ptr()) as *const u8), ((b"p2p_psoc_enable\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    (start_param).rx_cb = Some(wlan_p2p_rx_callback);
    (start_param).rx_cb_data = ((psoc) as *mut core::ffi::c_void);
    (start_param).event_cb = Some(wlan_p2p_event_callback);
    (start_param).event_cb_data = ((psoc) as *mut core::ffi::c_void);
    (start_param).tx_cnf_cb = Some(wlan_p2p_action_tx_cnf_callback);
    (start_param).tx_cnf_cb_data = ((psoc) as *mut core::ffi::c_void);
    wlan_p2p_init_lo_event((((&raw mut (start_param))) as *mut p2p_start_param), psoc);
    return ucfg_p2p_psoc_start(psoc, (((&raw mut (start_param))) as *mut p2p_start_param));
}

// source line 495
#[unsafe(no_mangle)]
pub unsafe extern "C" fn p2p_psoc_disable(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc null\0".as_ptr()) as *const u8), ((b"p2p_psoc_disable\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return ucfg_p2p_psoc_stop(psoc);
}

// source line 505
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_roc(mut vdev: *mut wlan_objmgr_vdev, mut chan: *mut ieee80211_channel, mut duration: u32, mut cookie: *mut u64, mut opmode: u32) -> i32 {
    let mut roc_req: p2p_roc_req = { let mut __init: p2p_roc_req = core::mem::zeroed();
__init.vdev_id = (0 as u32);
__init };
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut vdev_id: u8 = 0 as u8;
    let mut ok: bool = false;
    let mut ret: i32 = 0 as i32;
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid vdev object\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_roc\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(chan).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid channel\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_roc\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    psoc = wlan_vdev_get_psoc(vdev);
    vdev_id = wlan_vdev_get_id(vdev);
    pdev = wlan_vdev_get_pdev(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc handle is NULL\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_roc\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (roc_req).chan_freq = (*(chan)).center_freq;
    (roc_req).duration = duration;
    (roc_req).vdev_id = ((vdev_id) as u32);
    ret = ((policy_mgr_is_chan_ok_for_dnbs(psoc, (*(chan)).center_freq, (((&raw mut (ok))) as *mut bool))) as i32);
    if (((0 as i32)) != (ret)) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: policy_mgr_is_chan_ok_for_dnbs():ret:%d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_roc\0".as_ptr()) as *const u8), ret);
        return ((22 as i32)).wrapping_neg();
    }
    if (!(ok)) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: channel%d not OK for DNBS\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_roc\0".as_ptr()) as *const u8), (roc_req).chan_freq);
        return ((22 as i32)).wrapping_neg();
    }
    return qdf_status_to_os_return(ucfg_p2p_roc_req(psoc, (((&raw mut (roc_req))) as *mut p2p_roc_req), cookie, opmode));
}

// source line 555
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_cancel_roc(mut vdev: *mut wlan_objmgr_vdev, mut cookie: u64, mut opmode: u32) -> i32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid vdev object\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_cancel_roc\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc handle is NULL\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_cancel_roc\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    return qdf_status_to_os_return(ucfg_p2p_roc_cancel_req(psoc, vdev, cookie, opmode));
}

// source line 575
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_mgmt_tx(mut vdev: *mut wlan_objmgr_vdev, mut chan: *mut ieee80211_channel, mut offchan: bool, mut wait: u32, mut buf: *const u8, mut len: u32, mut no_cck: bool, mut dont_wait_for_ack: bool, mut cookie: *mut u64, mut opmode: u32) -> i32 {
    let mut mgmt_tx: p2p_mgmt_tx = { let mut __init: p2p_mgmt_tx = core::mem::zeroed();
__init.vdev_id = (0 as u32);
__init };
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut vdev_id: u8 = 0 as u8;
    let mut chan_freq: u32 = (0 as u32);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid vdev object\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_mgmt_tx\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    pdev = wlan_vdev_get_pdev(vdev);
    if !(chan).is_null() {
        chan_freq = (*(chan)).center_freq;
    } else {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"NULL chan, set channel to 0\0".as_ptr()) as *const u8));
    }
    psoc = wlan_vdev_get_psoc(vdev);
    vdev_id = wlan_vdev_get_id(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc handle is NULL\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_mgmt_tx\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if ((wait) > ((((150 as i32)) as u32))) {
        let mut ret: i32 = 0 as i32;
        let mut ok: bool = false;
        ret = ((policy_mgr_is_chan_ok_for_dnbs(psoc, chan_freq, (((&raw mut (ok))) as *mut bool))) as i32);
        if (((0 as i32)) != (ret)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: policy_mgr_is_chan_ok_for_dnbs():ret:%d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_mgmt_tx\0".as_ptr()) as *const u8), ret);
            return ((22 as i32)).wrapping_neg();
        }
        if (!(ok)) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Rejecting mgmt_tx for channel:%d as DNSC is set\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_mgmt_tx\0".as_ptr()) as *const u8), chan_freq);
            return ((22 as i32)).wrapping_neg();
        }
    }
    (mgmt_tx).vdev_id = ((vdev_id) as u32);
    (mgmt_tx).chan_freq = chan_freq;
    (mgmt_tx).wait = wait;
    (mgmt_tx).len = len;
    (mgmt_tx).no_cck = ((no_cck) as u32);
    (mgmt_tx).dont_wait_for_ack = ((dont_wait_for_ack) as u32);
    (mgmt_tx).off_chan = ((offchan) as u32);
    (mgmt_tx).buf = buf;
    (mgmt_tx).opmode = opmode;
    return qdf_status_to_os_return(ucfg_p2p_mgmt_tx(psoc, (((&raw mut (mgmt_tx))) as *mut p2p_mgmt_tx), cookie, pdev));
}

// source line 639
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_mgmt_tx_cancel(mut vdev: *mut wlan_objmgr_vdev, mut cookie: u64, mut opmode: u32) -> i32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid vdev object\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_mgmt_tx_cancel\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc handle is NULL\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_mgmt_tx_cancel\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    return qdf_status_to_os_return(ucfg_p2p_mgmt_tx_cancel(psoc, vdev, cookie, opmode));
}

// source line 1029
unsafe extern "C" fn osif_p2p_set_noa_cancel_config(mut adapter: *mut hdd_adapter, mut tb: *mut *mut nlattr, mut attr_id: u32, mut device_mode: u32, mut feature_name: *const u8, mut mlme_setter: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, bool) -> u32>, mut mlme_getter: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc) -> bool>) -> i32 {
    let mut val: u8 = 0 as u8;
    let mut ret: i32 = 0 as i32;
    let mut old_value: bool = ((0 as i32)) != 0;
    if (((((*(adapter)).device_mode) != (device_mode))) || ((!(!((*(tb).wrapping_offset((attr_id) as isize))).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    val = nla_get_u8((((*(tb).wrapping_offset((attr_id) as isize))) as *const nlattr));
    if ((((val) as i32)) > ((1 as i32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid value %d for %s, must be 0 or 1\0".as_ptr()) as *const u8), ((b"osif_p2p_set_noa_cancel_config\0".as_ptr()) as *const u8), ((val) as i32), feature_name);
        return ((22 as i32)).wrapping_neg();
    }
    if (mlme_getter).is_some() {
        old_value = ((mlme_getter).unwrap_unchecked())((*((*(adapter)).hdd_ctx)).psoc);
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Setting %s to %d, old %d\0".as_ptr()) as *const u8), feature_name, ((val) as i32), ((old_value) as i32));
    ret = wma_cli_set_command((((*((*(adapter)).deflink)).vdev_id) as i32), (205 as i32), ((val) as u32), (1 as i32));
    if (ret) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set %s param, ret=%d\0".as_ptr()) as *const u8), ((b"osif_p2p_set_noa_cancel_config\0".as_ptr()) as *const u8), feature_name, ret);
        return ret;
    }
    if (mlme_setter).is_some() {
        if (((0 as u32)) != (((mlme_setter).unwrap_unchecked())((*((*(adapter)).hdd_ctx)).psoc, (val) != 0))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set %s config\0".as_ptr()) as *const u8), ((b"osif_p2p_set_noa_cancel_config\0".as_ptr()) as *const u8), feature_name);
            return ((22 as i32)).wrapping_neg();
        }
    }
    return (0 as i32);
}

// source line 1094
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_p2p_noa_cancel(mut adapter: *mut hdd_adapter, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut tb: [*mut nlattr; 7] = core::mem::zeroed::<[*mut nlattr; 7]>();
    let mut ret: i32 = ((22 as i32)).wrapping_neg();
    let mut is_cancel_noa_supported: bool = false;
    if (wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (6 as i32), ((data) as *const nlattr), data_len, (((&raw const (p2p_noa_attr_policy))) as *const nla_policy))) != 0 {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"Invalid P2P NOA vendor command attributes\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((6 as i32)) as isize))).is_null()))) && ((!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((5 as i32)) as isize))).is_null())))) {
        return ((2 as i32)).wrapping_neg();
    }
    is_cancel_noa_supported = ucfg_p2p_is_fw_cancel_one_shot_noa_supported((*((*(adapter)).hdd_ctx)).psoc);
    if (!(is_cancel_noa_supported)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NoA cancellation not supported by firmware\0".as_ptr()) as *const u8), ((b"osif_p2p_noa_cancel\0".as_ptr()) as *const u8));
        return ((95 as i32)).wrapping_neg();
    }
    if (((((*(adapter)).device_mode) != ((((2 as i32)) as u32)))) && ((((*(adapter)).device_mode) != ((((3 as i32)) as u32))))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid device mode %d for NoA cancellation\0".as_ptr()) as *const u8), ((b"osif_p2p_noa_cancel\0".as_ptr()) as *const u8), (*(adapter)).device_mode);
        return ((22 as i32)).wrapping_neg();
    }
    if ((!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((6 as i32)) as isize))).is_null()) && (!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((5 as i32)) as isize))).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Both GO and GC NoA cancel attributes cannot be set together\0".as_ptr()) as *const u8), ((b"osif_p2p_noa_cancel\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(adapter)).device_mode) == ((((2 as i32)) as u32))) {
        ret = osif_p2p_set_noa_cancel_config(adapter, (((&raw mut (tb))) as *mut *mut nlattr), (((6 as i32)) as u32), (((2 as i32)) as u32), ((b"P2P GC keep awake during NoA\0".as_ptr()) as *const u8), Some(ucfg_mlme_set_p2p_gc_keep_awake_during_noa), Some(ucfg_mlme_get_p2p_gc_keep_awake_during_noa));
    } else {
        if (((*(adapter)).device_mode) == ((((3 as i32)) as u32))) {
            ret = osif_p2p_set_noa_cancel_config(adapter, (((&raw mut (tb))) as *mut *mut nlattr), (((5 as i32)) as u32), (((3 as i32)) as u32), ((b"P2P GO cancel one-shot NoA\0".as_ptr()) as *const u8), Some(ucfg_mlme_set_p2p_go_cancel_one_shot_noa), Some(ucfg_mlme_get_p2p_go_cancel_one_shot_noa));
        }
    }
    return ret;
}

// source line 1158
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_p2p_parse_noa_params(mut adapter: *mut hdd_adapter, mut noa: *mut p2p_ps_config, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut tb: [*mut nlattr; 7] = core::mem::zeroed::<[*mut nlattr; 7]>();
    let mut ret: i32 = (0 as i32);
    let mut count: i32 = 0 as i32;
    let mut duration: i32 = (0 as i32);
    let mut interval: i32 = (0 as i32);
    let mut start: i32 = (0 as i32);
    if (wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (6 as i32), ((data) as *const nlattr), data_len, (((&raw const (p2p_noa_attr_policy))) as *const nla_policy))) != 0 {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"Invalid P2P NOA vendor command attributes\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))).is_null())) {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"Invalid P2P NOA Count Attribute\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    count = ((nla_get_u8((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))) as *const nlattr))) as i32);
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))).is_null())) {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"Invalid P2P NOA Duration Attribute\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    duration = ((nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))) as *const nlattr))) as i32);
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((3 as i32)) as isize))).is_null())) {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"Invalid P2P NOA Interval Attribute\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    interval = ((nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((3 as i32)) as isize))) as *const nlattr))) as i32);
    if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((4 as i32)) as isize))).is_null() {
        start = ((nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((4 as i32)) as isize))) as *const nlattr))) as i32);
    }
    __qdf_trace_noop((((72 as i32)) as u32), ((b"P2P_SET GO noa: count=%d interval=%d duration=%d start=%d\0".as_ptr()) as *const u8), count, interval, duration, start);
    (*(noa)).count = ((count) as u32);
    (*(noa)).duration = ((duration) as u32);
    (*(noa)).interval = ((interval) as u32);
    (*(noa)).start = ((start) as u32);
    return ret;
}

