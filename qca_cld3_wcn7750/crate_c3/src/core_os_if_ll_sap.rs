// ===========================================================================
// LAYER 1: Module Core Logic — os_if_ll_sap
// Source: qcom/opensource/wlan/qcacld-3.0/os_if/mlme/sap/ll_sap/src/os_if_ll_sap.c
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
    pub static mut ll_sap_global_ops: ll_sap_ops = unsafe { { let mut __init: ll_sap_ops = core::mem::zeroed();
__init.ll_sap_send_audio_transport_switch_req_cb = Some(wlan_osif_send_audio_transport_switch_req);
__init.ll_sap_send_high_ap_availability_resp_cb = Some(wlan_osif_send_high_ap_availability_resp);
__init } };
}
use __globals::ll_sap_global_ops;

// source line 38
unsafe extern "C" fn osif_convert_audio_transport_switch_req_type_to_qca_type(mut req_type: u32) -> u32 {
    match ((req_type) as i128) {
        0 => '__kf_sw_1: {
            return (0 as u32);
        },
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid audio transport switch type\0".as_ptr()) as *const u8), ((b"osif_convert_audio_transport_switch_req_type_to_qca_type\0".as_ptr()) as *const u8));
            return (((65535 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 60
unsafe extern "C" fn osif_convert_audio_transport_switch_req_type_from_qca_type(mut req_type: u32) -> u32 {
    match ((req_type) as i128) {
        0 => '__kf_sw_1: {
            return (0 as u32);
        },
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid %d req type\0".as_ptr()) as *const u8), ((b"osif_convert_audio_transport_switch_req_type_from_qca_type\0".as_ptr()) as *const u8), req_type);
            return (((2 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 82
unsafe extern "C" fn osif_convert_audio_transport_switch_status_type_from_qca_type(mut status: u32) -> u32 {
    match ((status) as i128) {
        0 => '__kf_sw_1: {
            return (0 as u32);
        },
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 103
unsafe extern "C" fn osif_convert_high_ap_availability_oper_from_qca(mut operation: u32) -> u32 {
    match ((operation) as i128) {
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
        4 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid operation value %d\0".as_ptr()) as *const u8), ((b"osif_convert_high_ap_availability_oper_from_qca\0".as_ptr()) as *const u8), operation);
            return (((5 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 131
unsafe extern "C" fn osif_convert_high_ap_availability_oper_to_qca(mut operation: u32) -> u32 {
    match ((operation) as i128) {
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
        4 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid operation value %d\0".as_ptr()) as *const u8), ((b"osif_convert_high_ap_availability_oper_to_qca\0".as_ptr()) as *const u8), operation);
            return (((65535 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 161
unsafe extern "C" fn wlan_osif_send_audio_transport_switch_req(mut vdev: *mut wlan_objmgr_vdev, mut req_type: u32, mut source: u32) {
    let mut vendor_event: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut wdev: *mut wireless_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wireless_dev);
    let mut osif_priv: *mut vdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_osif_priv);
    let mut len: u32 = 0 as u32;
    let mut switch_type: u32 = 0 as u32;
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    osif_priv = wlan_vdev_get_ospriv(vdev);
    if (!(!(osif_priv).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Vdev %d osif_priv is null\0".as_ptr()) as *const u8), ((b"wlan_osif_send_audio_transport_switch_req\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return;
    }
    wdev = (*(osif_priv)).wdev;
    if (!(!(wdev).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d wireless dev is null\0".as_ptr()) as *const u8), ((b"wlan_osif_send_audio_transport_switch_req\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return;
    }
    switch_type = osif_convert_audio_transport_switch_req_type_to_qca_type(req_type);
    len = ((((nla_total_size((((1u64)) as i32))).wrapping_add((((16 as u64)) as i32)))) as u32);
    vendor_event = cfg80211_vendor_event_alloc((*(wdev)).wiphy, wdev, ((len) as i32), (64 as i32), (3264 as u32));
    if (!(!(vendor_event).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d wlan_cfg80211_vendor_event_alloc failed\0".as_ptr()) as *const u8), ((b"wlan_osif_send_audio_transport_switch_req\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return;
    }
    if (nla_put_u8(vendor_event, (1 as i32), ((switch_type) as u8))) != 0 {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Vdev %d VENDOR_ATTR_AUDIO_TRANSPORT_SWITCH_TYPE put fail\0".as_ptr()) as *const u8), ((b"wlan_osif_send_audio_transport_switch_req\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        kfree_skb(vendor_event);
        return;
    }
    if ((source) == ((((5 as i32)) as u32))) {
        if (nla_put_u8(vendor_event, (3 as i32), (0 as u8))) != 0 {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Vdev %d AUDIO_TRANSPORT_SWITCH_REASON put fail\0".as_ptr()) as *const u8), ((b"wlan_osif_send_audio_transport_switch_req\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            kfree_skb(vendor_event);
            return;
        }
    }
    cfg80211_vendor_event(vendor_event, (3264 as u32));
    __qdf_trace_noop((((72 as i32)) as u32), ((b"Vdev %d Audio Transport switch request %d sent\0".as_ptr()) as *const u8), ((vdev_id) as i32), switch_type);
}

// source line 235
unsafe extern "C" fn wlan_osif_send_high_ap_availability_resp(mut vdev: *mut wlan_objmgr_vdev, mut operation: u32, mut cookie: u16) {
    let mut vendor_event: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut wdev: *mut wireless_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wireless_dev);
    let mut osif_priv: *mut vdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_osif_priv);
    let mut len: u32 = 0 as u32;
    let mut qca_oper: u32 = 0 as u32;
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    osif_priv = wlan_vdev_get_ospriv(vdev);
    if (!(!(osif_priv).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Vdev %d osif_priv is null\0".as_ptr()) as *const u8), ((b"wlan_osif_send_high_ap_availability_resp\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return;
    }
    wdev = (*(osif_priv)).wdev;
    if (!(!(wdev).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d wireless dev is null\0".as_ptr()) as *const u8), ((b"wlan_osif_send_high_ap_availability_resp\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return;
    }
    qca_oper = osif_convert_high_ap_availability_oper_to_qca(operation);
    if ((operation) == ((0 as u32))) {
        len = ((((nla_total_size((((2u64)) as i32))).wrapping_add((((16 as u64)) as i32)))) as u32);
    } else {
        len = ((((nla_total_size((((3 as u64)) as i32))).wrapping_add((((16 as u64)) as i32)))) as u32);
    }
    vendor_event = cfg80211_vendor_event_alloc((*(wdev)).wiphy, wdev, ((len) as i32), (65 as i32), (3264 as u32));
    if (!(!(vendor_event).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d wlan_cfg80211_vendor_event_alloc failed\0".as_ptr()) as *const u8), ((b"wlan_osif_send_high_ap_availability_resp\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return;
    }
    if (nla_put_u8(vendor_event, (2 as i32), ((cookie) as u8))) != 0 {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Vdev %d VENDOR_ATTR_HIGH_AP_AVAILABILITY_COOKIE put fail\0".as_ptr()) as *const u8), ((b"wlan_osif_send_high_ap_availability_resp\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        kfree_skb(vendor_event);
        return;
    }
    if ((operation) != ((0 as u32))) {
        if (nla_put_u8(vendor_event, (1 as i32), ((qca_oper) as u8))) != 0 {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Vdev %d VENDOR_ATTR_HIGH_AP_AVAILABILITY_OPERATION put fail\0".as_ptr()) as *const u8), ((b"wlan_osif_send_high_ap_availability_resp\0".as_ptr()) as *const u8), ((vdev_id) as i32));
            kfree_skb(vendor_event);
            return;
        }
    }
    cfg80211_vendor_event(vendor_event, (3264 as u32));
    __qdf_trace_noop((((72 as i32)) as u32), ((b"Vdev %d high AP availability operation resp with cookie %d and operation %d sent\0".as_ptr()) as *const u8), ((vdev_id) as i32), ((cookie) as i32), qca_oper);
}

// source line 306
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_ll_lt_sap_request_for_audio_transport_switch(mut vdev: *mut wlan_objmgr_vdev, mut req_type: u32) -> u32 {
    return ucfg_ll_lt_sap_request_for_audio_transport_switch(vdev, osif_convert_audio_transport_switch_req_type_from_qca_type(req_type));
}

// source line 316
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_ll_lt_sap_deliver_audio_transport_switch_resp(mut vdev: *mut wlan_objmgr_vdev, mut req_type: u32, mut status: u32) -> u32 {
    static mut bs_status: u32 = 0 as u32;
    let mut bs_req_type: u32 = 0 as u32;
    let mut vdev_id: u8 = wlan_vdev_get_id(vdev);
    if ((status) == ((((1 as i32)) as u32))) {
        __qdf_trace_noop((((72 as i32)) as u32), ((b"vdev %d Transport switch request %d completed\0".as_ptr()) as *const u8), ((vdev_id) as i32), req_type);
    } else {
        if ((status) == ((0 as u32))) {
            __qdf_trace_noop((((72 as i32)) as u32), ((b"vdev %d Transport switch request %d rejected\0".as_ptr()) as *const u8), ((vdev_id) as i32), req_type);
        } else {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d Invalid transport switch status %d\0".as_ptr()) as *const u8), ((b"osif_ll_lt_sap_deliver_audio_transport_switch_resp\0".as_ptr()) as *const u8), ((vdev_id) as i32), status);
            return (((4 as i32)) as u32);
        }
    }
    bs_status = osif_convert_audio_transport_switch_status_type_from_qca_type(status);
    bs_req_type = osif_convert_audio_transport_switch_req_type_from_qca_type(req_type);
    ucfg_ll_lt_sap_deliver_audio_transport_switch_resp(vdev, bs_req_type, bs_status);
    return (0 as u32);
}

// source line 356
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_ll_sap_register_cb() -> u32 {
    ucfg_ll_sap_register_cb((((&raw mut (ll_sap_global_ops))) as *mut ll_sap_ops));
    return (0 as u32);
}

// source line 362
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_ll_sap_unregister_cb() {
    ucfg_ll_sap_unregister_cb();
}

// source line 368
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_ll_lt_sap_high_ap_availability(mut vdev: *mut wlan_objmgr_vdev, mut operation: u32, mut duration: u32, mut cookie: u16) -> u32 {
    let mut oper: u32 = osif_convert_high_ap_availability_oper_from_qca(operation);
    return ucfg_ll_lt_sap_high_ap_availability(vdev, oper, duration, cookie);
}

