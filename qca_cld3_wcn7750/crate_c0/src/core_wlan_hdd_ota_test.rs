// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_ota_test
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_ota_test.c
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
    pub static qca_wlan_vendor_ota_test_policy: [nla_policy; 2] = unsafe { { let mut __init: [nla_policy; 2] = core::mem::zeroed();
__init[1].r#type = (((1 as i32)) as u8);
__init } };
}
pub use __globals::qca_wlan_vendor_ota_test_policy;

// source line 50
unsafe extern "C" fn __wlan_hdd_cfg80211_set_ota_test(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut dev: *mut net_device = (*(wdev)).netdev;
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = ((wiphy_priv(wiphy)) as *mut hdd_context);
    let mut tb: [*mut nlattr; 2] = core::mem::zeroed::<[*mut nlattr; 2]>();
    let mut ota_enable: u8 = (0 as u8);
    let mut status: u32 = 0 as u32;
    let mut current_roam_state: u32 = 0 as u32;
    let mut mac_handle: *mut opaque_mac_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut opaque_mac_handle);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*(dev)).name)) as *mut u8));
    if ((hdd_get_conparam()) == ((((5 as i32)) as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_set_ota_test\0".as_ptr()) as *const u8));
        return ((1 as i32)).wrapping_neg();
    }
    if ((__wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_set_ota_test\0".as_ptr()) as *const u8))) != ((0 as i32))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (1 as i32), ((data) as *const nlattr), data_len, (((&raw const (qca_wlan_vendor_ota_test_policy))) as *const nla_policy))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid attr\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_set_ota_test\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: attr ota test failed\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_set_ota_test\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    ota_enable = nla_get_u8((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))) as *const nlattr));
    __qdf_trace_noop((((51 as i32)) as u32), ((b" OTA test enable = %d\0".as_ptr()) as *const u8), ((ota_enable) as i32));
    if ((((ota_enable) as i32)) != ((1 as i32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid value, only enable test mode is supported!\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_set_ota_test\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    mac_handle = (*(hdd_ctx)).mac_handle;
    current_roam_state = sme_get_current_roam_state(mac_handle, (*((*(adapter)).deflink)).vdev_id);
    status = sme_stop_roaming(mac_handle, (*((*(adapter)).deflink)).vdev_id, (((42 as i32)) as u8), (0 as u32));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Enable/Disable roaming failed\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_set_ota_test\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    status = sme_ps_enable_disable(mac_handle, (((*((*(adapter)).deflink)).vdev_id) as u32), (((1 as i32)) as u32));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Enable/Disable power save failed\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_set_ota_test\0".as_ptr()) as *const u8));
        if ((((current_roam_state) == ((((2 as i32)) as u32)))) || (((current_roam_state) == ((((3 as i32)) as u32))))) {
            status = sme_start_roaming(mac_handle, (*((*(adapter)).deflink)).vdev_id, (((42 as i32)) as u8), (0 as u32));
        } else {
            if ((((current_roam_state) == ((0 as u32)))) || (((current_roam_state) == ((((1 as i32)) as u32))))) {
                status = sme_stop_roaming(mac_handle, (*((*(adapter)).deflink)).vdev_id, (((42 as i32)) as u8), (0 as u32));
            }
        }
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Restoring roaming state failed\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_set_ota_test\0".as_ptr()) as *const u8));
        }
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 131
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_set_ota_test(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut errno: i32 = __osif_vdev_sync_op_start((*(wdev)).netdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_cfg80211_set_ota_test\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_set_ota_test(wiphy, wdev, data, data_len);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_cfg80211_set_ota_test\0".as_ptr()) as *const u8));
    return errno;
}

