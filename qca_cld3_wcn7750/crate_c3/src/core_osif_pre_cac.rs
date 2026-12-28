// ===========================================================================
// LAYER 1: Module Core Logic — osif_pre_cac
// Source: qcom/opensource/wlan/qcacld-3.0/os_if/pre_cac/src/osif_pre_cac.c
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
    pub static mut osif_pre_cac_legacy_ops: *mut osif_pre_cac_legacy_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_pre_cac_legacy_ops);
    pub static mut pre_cac_ops: pre_cac_ops = unsafe { { let mut __init: pre_cac_ops = core::mem::zeroed();
__init.pre_cac_conditional_csa_ind_cb = Some(osif_pre_cac_send_conditional_freq_switch_status);
__init.pre_cac_complete_cb = Some(osif_pre_cac_complete_cb);
__init } };
}
use __globals::osif_pre_cac_legacy_ops;
use __globals::pre_cac_ops;

// source line 29
unsafe extern "C" fn osif_pre_cac_complete_legacy_cb(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut status: u32) {
    let mut cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_psoc, u8, u32)> = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_psoc, u8, u32)>::None);
    if !(osif_pre_cac_legacy_ops).is_null() {
        cb = (*(osif_pre_cac_legacy_ops)).pre_cac_complete_legacy_cb;
    }
    if (cb).is_some() {
        ((cb).unwrap_unchecked())(psoc, vdev_id, status);
    }
}

// source line 42
unsafe extern "C" fn osif_pre_cac_complete_cb(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut status: u32) {
    let mut osif_priv: *mut vdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_osif_priv);
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut errno: i32 = 0 as i32;
    let mut vdev: *mut wlan_objmgr_vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((96 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev for %d\0".as_ptr()) as *const u8), ((b"osif_pre_cac_complete_cb\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return;
    }
    osif_priv = wlan_vdev_get_ospriv(vdev);
    errno = __osif_vdev_sync_trans_start_wait((*((*(osif_priv)).wdev)).netdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"osif_pre_cac_complete_cb\0".as_ptr()) as *const u8));
    wlan_objmgr_vdev_release_ref(vdev, (((96 as i32)) as u32));
    if (errno) != 0 {
        qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to complete pre_cac_cb\0".as_ptr()) as *const u8), ((b"osif_pre_cac_complete_cb\0".as_ptr()) as *const u8));
        return;
    }
    osif_pre_cac_complete_legacy_cb(psoc, vdev_id, status);
    osif_vdev_sync_trans_stop(vdev_sync);
}

// source line 73
unsafe extern "C" fn osif_pre_cac_conditional_csa_ind_legacy_cb(mut vdev: *mut wlan_objmgr_vdev, mut completed: bool) {
    let mut cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_vdev, bool)> = (Option::<unsafe extern "C" fn(*mut wlan_objmgr_vdev, bool)>::None);
    if !(osif_pre_cac_legacy_ops).is_null() {
        cb = (*(osif_pre_cac_legacy_ops)).conditional_csa_ind_legacy_cb;
    }
    if (cb).is_some() {
        ((cb).unwrap_unchecked())(vdev, completed);
    }
}

// source line 86
unsafe extern "C" fn osif_pre_cac_send_conditional_freq_switch_status(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut status: bool) {
    let mut osif_priv: *mut vdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_osif_priv);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut wdev: *mut wireless_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wireless_dev);
    let mut event: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    '__lbl_fail: {
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc(psoc, vdev_id, (((96 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is null\0".as_ptr()) as *const u8), ((b"osif_pre_cac_send_conditional_freq_switch_status\0".as_ptr()) as *const u8));
            return;
        }
        osif_priv = wlan_vdev_get_ospriv(vdev);
        if (!(!(osif_priv).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: osif_priv is null\0".as_ptr()) as *const u8), ((b"osif_pre_cac_send_conditional_freq_switch_status\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        wdev = (*(osif_priv)).wdev;
        if (!(!(wdev).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wireless dev is null\0".as_ptr()) as *const u8), ((b"osif_pre_cac_send_conditional_freq_switch_status\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        event = cfg80211_vendor_event_alloc((*(wdev)).wiphy, wdev, (((20 as u64)) as i32), (28 as i32), (3264 as u32));
        if (!(!(event).is_null())) {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_cfg80211_vendor_event_alloc failed\0".as_ptr()) as *const u8), ((b"osif_pre_cac_send_conditional_freq_switch_status\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        if (nla_put_u32(event, (2 as i32), ((status) as u32))) != 0 {
            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla put failed\0".as_ptr()) as *const u8), ((b"osif_pre_cac_send_conditional_freq_switch_status\0".as_ptr()) as *const u8));
            kfree_skb(event);
            break '__lbl_fail;
        }
        cfg80211_vendor_event(event, (3264 as u32));
        osif_pre_cac_conditional_csa_ind_legacy_cb(vdev, status);
    } // label: fail
    wlan_objmgr_vdev_release_ref(vdev, (((96 as i32)) as u32));
}

// source line 138
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_pre_cac_set_legacy_cb(mut osif_legacy_ops: *mut osif_pre_cac_legacy_ops) {
    osif_pre_cac_legacy_ops = osif_legacy_ops;
}

// source line 143
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_pre_cac_reset_legacy_cb() {
    osif_pre_cac_legacy_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_pre_cac_legacy_ops);
}

// source line 154
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_pre_cac_register_cb() -> u32 {
    ucfg_pre_cac_set_osif_cb((((&raw mut (pre_cac_ops))) as *mut pre_cac_ops));
    return (0 as u32);
}

