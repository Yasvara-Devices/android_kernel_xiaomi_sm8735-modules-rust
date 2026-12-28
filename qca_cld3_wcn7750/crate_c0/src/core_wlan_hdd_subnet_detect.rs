// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_subnet_detect
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_subnet_detect.c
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
    pub static subnet_detect_policy: [nla_policy; 4] = unsafe { { let mut __init: [nla_policy; 4] = core::mem::zeroed();
__init[1].r#type = (((11 as i32)) as u8);
__init[1].validation_type = (((1 as i32)) as u8);
nla_policy::__fld_set_min(&raw mut __init[1], (((6 as i32)) as i16));
nla_policy::__fld_set_max(&raw mut __init[1], (((6 as i32)) as i16));
__init[2].r#type = (((11 as i32)) as u8);
__init[2].validation_type = (((1 as i32)) as u8);
nla_policy::__fld_set_min(&raw mut __init[2], (((4 as i32)) as i16));
nla_policy::__fld_set_max(&raw mut __init[2], (((4 as i32)) as i16));
__init[3].r#type = (((11 as i32)) as u8);
__init[3].validation_type = (((1 as i32)) as u8);
nla_policy::__fld_set_min(&raw mut __init[3], (((16 as i32)) as i16));
nla_policy::__fld_set_max(&raw mut __init[3], (((16 as i32)) as i16));
__init } };
}
pub use __globals::subnet_detect_policy;

// source line 66
unsafe extern "C" fn __wlan_hdd_cfg80211_set_gateway_params(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut dev: *mut net_device = (*(wdev)).netdev;
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = ((wiphy_priv(wiphy)) as *mut hdd_context);
    let mut tb: [*mut nlattr; 4] = core::mem::zeroed::<[*mut nlattr; 4]>();
    let mut req: gateway_update_req_param = { let mut __init: gateway_update_req_param = core::mem::zeroed();
__init.request_id = (0 as u32);
__init };
    let mut ret: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    let mut subnet_detection_enabled: bool = false;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*(dev)).name)) as *mut u8));
    if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_set_gateway_params\0".as_ptr()) as *const u8));
        return ((1 as i32)).wrapping_neg();
    }
    ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_set_gateway_params\0".as_ptr()) as *const u8));
    if (((0 as i32)) != (ret)) {
        return ret;
    }
    ucfg_mlme_is_subnet_detection_enabled((*(hdd_ctx)).psoc, (((&raw mut (subnet_detection_enabled))) as *mut bool));
    if (!(subnet_detection_enabled)) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"LFR Subnet Detection disabled in INI\0".as_ptr()) as *const u8));
        return ((524 as i32)).wrapping_neg();
    }
    if (((0 as u32)) != ((*(adapter)).device_mode)) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Received GW param update for non-STA mode adapter\0".as_ptr()) as *const u8));
        return ((524 as i32)).wrapping_neg();
    }
    if (!(hdd_cm_is_vdev_associated((*(adapter)).deflink))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Received GW param update in disconnected state!\0".as_ptr()) as *const u8));
        return ((524 as i32)).wrapping_neg();
    }
    if (wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (3 as i32), ((data) as *const nlattr), data_len, (((&raw const (subnet_detect_policy))) as *const nla_policy))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid ATTR list\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_set_gateway_params\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: request mac addr failed\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_set_gateway_params\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    nla_memcpy((((((&raw mut ((req).gw_mac_addr).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))) as *const nlattr), (6 as i32));
    if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))).is_null() {
        nla_memcpy((((((&raw mut (req).ipv4_addr)) as *mut u8)) as *mut core::ffi::c_void), (((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))) as *const nlattr), (4 as i32));
        (req).ipv4_addr_type = (((1 as i32)) as u32);
    }
    if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((3 as i32)) as isize))).is_null() {
        nla_memcpy((((((&raw mut (req).ipv6_addr)) as *mut [u8; 16])) as *mut core::ffi::c_void), (((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((3 as i32)) as isize))) as *const nlattr), (16 as i32));
        (req).ipv6_addr_type = (((1 as i32)) as u32);
    }
    if (((!(((req).ipv4_addr_type) != 0))) && ((!(((req).ipv6_addr_type) != 0)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid ipv4 or ipv6 gateway address\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_set_gateway_params\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (req).max_retries = (((3 as i32)) as u32);
    (req).timeout = (((100 as i32)) as u32);
    (req).vdev_id = (((*((*(adapter)).deflink)).vdev_id) as u32);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Configuring gateway for session %d\0".as_ptr()) as *const u8), (req).vdev_id);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"mac:%pM, ipv4:%pI4 (type %d), ipv6:%pI6c (type %d)\0".as_ptr()) as *const u8), (((&raw mut ((req).gw_mac_addr).bytes)) as *mut u8), (((&raw mut (req).ipv4_addr)) as *mut u8), (req).ipv4_addr_type, (((&raw mut (req).ipv6_addr)) as *mut u8), (req).ipv6_addr_type);
    vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((97 as i32)) as u32), ((b"__wlan_hdd_cfg80211_set_gateway_params\0".as_ptr()) as *const u8));
    if !(vdev).is_null() {
        ucfg_dp_nud_set_gateway_addr(vdev, (req).gw_mac_addr);
        __hdd_objmgr_put_vdev_by_user(vdev, (((97 as i32)) as u32), ((b"__wlan_hdd_cfg80211_set_gateway_params\0".as_ptr()) as *const u8));
    }
    status = sme_gateway_param_update((*(hdd_ctx)).mac_handle, (((&raw mut (req))) as *mut gateway_update_req_param));
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sme_gateway_param_update failed(err=%d)\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_set_gateway_params\0".as_ptr()) as *const u8), status);
        ret = ((22 as i32)).wrapping_neg();
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return ret;
}

// source line 191
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_set_gateway_params(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut errno: i32 = 0 as i32;
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    errno = __osif_vdev_sync_op_start((*(wdev)).netdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_cfg80211_set_gateway_params\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_set_gateway_params(wiphy, wdev, data, data_len);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_cfg80211_set_gateway_params\0".as_ptr()) as *const u8));
    return errno;
}

