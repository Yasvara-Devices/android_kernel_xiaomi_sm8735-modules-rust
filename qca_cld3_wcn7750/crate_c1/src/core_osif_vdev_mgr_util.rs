// ===========================================================================
// LAYER 1: Module Core Logic — osif_vdev_mgr_util
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/os_if/linux/mlme/src/osif_vdev_mgr_util.c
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
    pub static mut osif_vdev_mgr_legacy_ops: *mut osif_vdev_mgr_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_mgr_ops);
    pub static mut vdev_mgr_ops: mlme_vdev_mgr_ops = unsafe { { let mut __init: mlme_vdev_mgr_ops = core::mem::zeroed();
__init.mlme_vdev_mgr_set_mac_addr_response = Some(osif_vdev_mgr_set_mac_addr_response);
__init.mlme_vdev_mgr_send_scan_done_complete_cb = Some(osif_vdev_mgr_send_scan_done_complete_cb);
__init } };
}
use __globals::osif_vdev_mgr_legacy_ops;
use __globals::vdev_mgr_ops;

// source line 30
unsafe extern "C" fn osif_vdev_mgr_set_mac_addr_response(mut vdev_id: u8, mut resp_status: u8) -> u32 {
    if ((!(osif_vdev_mgr_legacy_ops).is_null()) && (((*(osif_vdev_mgr_legacy_ops)).osif_vdev_mgr_set_mac_addr_response).is_some())) {
        (((*(osif_vdev_mgr_legacy_ops)).osif_vdev_mgr_set_mac_addr_response).unwrap_unchecked())(vdev_id, resp_status);
    }
    return (0 as u32);
}

// source line 41
unsafe extern "C" fn osif_vdev_mgr_send_scan_done_complete_cb(mut vdev_id: u8) {
    if ((!(osif_vdev_mgr_legacy_ops).is_null()) && (((*(osif_vdev_mgr_legacy_ops)).osif_vdev_mgr_send_scan_done_complete_cb).is_some())) {
        (((*(osif_vdev_mgr_legacy_ops)).osif_vdev_mgr_send_scan_done_complete_cb).unwrap_unchecked())(vdev_id);
    }
}

// source line 49
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_vdev_mgr_get_p2p_wdev() -> *mut wireless_dev {
    if (((!(!(osif_vdev_mgr_legacy_ops).is_null()))) || ((!(((*(osif_vdev_mgr_legacy_ops)).osif_vdev_mgr_get_p2p_wdev_cb).is_some())))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wireless_dev);
    }
    return (((*(osif_vdev_mgr_legacy_ops)).osif_vdev_mgr_get_p2p_wdev_cb).unwrap_unchecked())();
}

// source line 72
unsafe extern "C" fn osif_vdev_mgr_get_global_ops() -> *mut mlme_vdev_mgr_ops {
    return (((&raw mut (vdev_mgr_ops))) as *mut mlme_vdev_mgr_ops);
}

// source line 77
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_vdev_mgr_register_cb() -> u32 {
    mlme_set_osif_vdev_mgr_cb(Some(osif_vdev_mgr_get_global_ops));
    return (0 as u32);
}

// source line 84
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_vdev_mgr_set_legacy_cb(mut osif_legacy_ops: *mut osif_vdev_mgr_ops) {
    osif_vdev_mgr_legacy_ops = osif_legacy_ops;
}

// source line 89
#[unsafe(no_mangle)]
pub unsafe extern "C" fn osif_vdev_mgr_reset_legacy_cb() {
    osif_vdev_mgr_legacy_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_mgr_ops);
}

