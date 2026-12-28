// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_ll_lt_sap
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_ll_lt_sap.c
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
    pub static wlan_hdd_ll_lt_sap_transport_switch_policy: [nla_policy; 4] = unsafe { { let mut __init: [nla_policy; 4] = core::mem::zeroed();
__init[1].r#type = (((1 as i32)) as u8);
__init[2].r#type = (((1 as i32)) as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static wlan_hdd_ll_lt_sap_high_ap_availability_policy: [nla_policy; 4] = unsafe { { let mut __init: [nla_policy; 4] = core::mem::zeroed();
__init[1].r#type = (((1 as i32)) as u8);
__init[2].r#type = (((2 as i32)) as u8);
__init[3].r#type = (((3 as i32)) as u8);
__init } };
}
pub use __globals::wlan_hdd_ll_lt_sap_transport_switch_policy;
pub use __globals::wlan_hdd_ll_lt_sap_high_ap_availability_policy;

// source line 61
unsafe extern "C" fn __wlan_hdd_cfg80211_ll_lt_sap_transport_switch(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut dev: *mut net_device = (*(wdev)).netdev;
    let mut hdd_ctx: *mut hdd_context = ((wiphy_priv(wiphy)) as *mut hdd_context);
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut tb: [*mut nlattr; 4] = core::mem::zeroed::<[*mut nlattr; 4]>();
    let mut transport_switch_type: u32 = 0 as u32;
    let mut transport_switch_status: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*(dev)).name)) as *mut u8));
    if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_ll_lt_sap_transport_switch\0".as_ptr()) as *const u8));
        return ((1 as i32)).wrapping_neg();
    }
    if (__wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_ll_lt_sap_transport_switch\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if (__hdd_validate_adapter(adapter, ((b"__wlan_hdd_cfg80211_ll_lt_sap_transport_switch\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if (__wlan_hdd_validate_vdev_id((*((*(adapter)).deflink)).vdev_id, ((b"__wlan_hdd_cfg80211_ll_lt_sap_transport_switch\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if (!(policy_mgr_is_vdev_ll_lt_sap((*(hdd_ctx)).psoc, (((*((*(adapter)).deflink)).vdev_id) as u32)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed on vdev %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_ll_lt_sap_transport_switch\0".as_ptr()) as *const u8), (((*((*(adapter)).deflink)).vdev_id) as i32));
        return ((22 as i32)).wrapping_neg();
    }
    if (wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (3 as i32), ((data) as *const nlattr), data_len, (((&raw const (wlan_hdd_ll_lt_sap_transport_switch_policy))) as *const nla_policy))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d Invalid attribute\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_ll_lt_sap_transport_switch\0".as_ptr()) as *const u8), (((*((*(adapter)).deflink)).vdev_id) as i32));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Vdev %d attr transport switch type failed\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_ll_lt_sap_transport_switch\0".as_ptr()) as *const u8), (((*((*(adapter)).deflink)).vdev_id) as i32));
        return ((22 as i32)).wrapping_neg();
    }
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc((*(hdd_ctx)).psoc, (*((*(adapter)).deflink)).vdev_id, (((105 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d not found\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_ll_lt_sap_transport_switch\0".as_ptr()) as *const u8), (((*((*(adapter)).deflink)).vdev_id) as i32));
        return ((22 as i32)).wrapping_neg();
    }
    transport_switch_type = ((nla_get_u8((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))) as *const nlattr))) as u32);
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))).is_null())) {
        status = osif_ll_lt_sap_request_for_audio_transport_switch(vdev, transport_switch_type);
        wlan_objmgr_vdev_release_ref(vdev, (((105 as i32)) as u32));
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Transport switch request type %d status %d vdev %d\0".as_ptr()) as *const u8), transport_switch_type, status, (((*((*(adapter)).deflink)).vdev_id) as i32));
        return qdf_status_to_os_return(status);
    }
    transport_switch_status = ((nla_get_u8((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))) as *const nlattr))) as u32);
    status = osif_ll_lt_sap_deliver_audio_transport_switch_resp(vdev, transport_switch_type, transport_switch_status);
    wlan_objmgr_vdev_release_ref(vdev, (((105 as i32)) as u32));
    return qdf_status_to_os_return(status);
}

// source line 148
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_ll_lt_sap_transport_switch(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut errno: i32 = 0 as i32;
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    errno = __osif_vdev_sync_op_start((*(wdev)).netdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_cfg80211_ll_lt_sap_transport_switch\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_ll_lt_sap_transport_switch(wiphy, wdev, data, data_len);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_cfg80211_ll_lt_sap_transport_switch\0".as_ptr()) as *const u8));
    return errno;
}

// source line 179
unsafe extern "C" fn __wlan_hdd_cfg80211_ll_lt_sap_high_ap_availability(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut dev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut tb: [*mut nlattr; 4] = core::mem::zeroed::<[*mut nlattr; 4]>();
    let mut operation: u32 = 0 as u32;
    let mut cookie: u16 = 0 as u16;
    let mut duration: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut reject_vdev_id: u8 = 0 as u8;
    let mut reject_reason: u32 = 0 as u32;
    let mut cmd: wlan_serialization_command = core::mem::zeroed::<wlan_serialization_command>();
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    let mut __ticks__2: u64 = 0 as u64;
    let mut rate_limited__3: bool = false;
    '__lbl_err: {
        dev = (*(wdev)).netdev;
        hdd_ctx = ((wiphy_priv(wiphy)) as *mut hdd_context);
        adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
        cookie = (((65535 as i32)) as u16);
        duration = (0 as u32);
        status = (((4 as i32)) as u32);
        reject_vdev_id = (((255 as i32)) as u8);
        reject_reason = (0 as u32);
        cmd = { let mut __init: wlan_serialization_command = core::mem::zeroed();
__init.cmd_type = (0 as u32);
__init };
        __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*(dev)).name)) as *mut u8));
        if (__wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_ll_lt_sap_high_ap_availability\0".as_ptr()) as *const u8))) != 0 {
            return ((22 as i32)).wrapping_neg();
        }
        if (__hdd_validate_adapter(adapter, ((b"__wlan_hdd_cfg80211_ll_lt_sap_high_ap_availability\0".as_ptr()) as *const u8))) != 0 {
            return ((22 as i32)).wrapping_neg();
        }
        if (__wlan_hdd_validate_vdev_id((*((*(adapter)).deflink)).vdev_id, ((b"__wlan_hdd_cfg80211_ll_lt_sap_high_ap_availability\0".as_ptr()) as *const u8))) != 0 {
            return ((22 as i32)).wrapping_neg();
        }
        if (!(policy_mgr_is_vdev_ll_lt_sap((*(hdd_ctx)).psoc, (((*((*(adapter)).deflink)).vdev_id) as u32)))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed on vdev %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_ll_lt_sap_high_ap_availability\0".as_ptr()) as *const u8), (((*((*(adapter)).deflink)).vdev_id) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return ((22 as i32)).wrapping_neg();
        }
        if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_ll_lt_sap_high_ap_availability\0".as_ptr()) as *const u8));
            return ((1 as i32)).wrapping_neg();
        }
        if hdd_is_chan_switch_in_progress() {
            return ((11 as i32)).wrapping_neg();
        }
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc((*(hdd_ctx)).psoc, (*((*(adapter)).deflink)).vdev_id, (((105 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d not found\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_ll_lt_sap_high_ap_availability\0".as_ptr()) as *const u8), (((*((*(adapter)).deflink)).vdev_id) as i32));
            return ((22 as i32)).wrapping_neg();
        }
        (cmd).cmd_type = (((31 as i32)) as u32);
        (cmd).cmd_id = (0 as u32);
        (cmd).vdev = vdev;
        wlan_serialization_command::__bf_set_is_high_priority((((&raw mut (cmd))) as *mut wlan_serialization_command), (0 as u8));
        if wlan_serialization_is_cmd_present_in_active_queue((*(hdd_ctx)).psoc, (((&raw mut (cmd))) as *mut wlan_serialization_command)) {
        } else {
            if hdd_is_connection_in_progress((((&raw mut (reject_vdev_id))) as *mut u8), (((&raw mut (reject_reason))) as *mut u32)) {
                if (!(policy_mgr_is_vdev_ll_lt_sap((*(hdd_ctx)).psoc, ((reject_vdev_id) as u32)))) {
                    { static mut __last_ticks__1: u64 = 0 as u64;
let mut __ticks__2: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__3: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__1).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__2))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: connection in progress vdev %d reason %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_ll_lt_sap_high_ap_availability\0".as_ptr()) as *const u8), ((reject_vdev_id) as i32), reject_reason);
    __last_ticks__1 = __ticks__2;
    rate_limited__3 = ((0 as i32)) != 0;
}
rate_limited__3 };
                    status = (((8 as i32)) as u32);
                    break '__lbl_err;
                }
            }
        }
        if (wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (3 as i32), ((data) as *const nlattr), data_len, (((&raw const (wlan_hdd_ll_lt_sap_high_ap_availability_policy))) as *const nla_policy))) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d Invalid attribute\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_ll_lt_sap_high_ap_availability\0".as_ptr()) as *const u8), (((*((*(adapter)).deflink)).vdev_id) as i32));
            status = (((4 as i32)) as u32);
            break '__lbl_err;
        }
        if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Vdev %d attr high ap availability operation failed\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_ll_lt_sap_high_ap_availability\0".as_ptr()) as *const u8), (((*((*(adapter)).deflink)).vdev_id) as i32));
            status = (((4 as i32)) as u32);
            break '__lbl_err;
        }
        operation = ((nla_get_u8((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))) as *const nlattr))) as u32);
        if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((3 as i32)) as isize))).is_null() {
            duration = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((3 as i32)) as isize))) as *const nlattr));
        }
        if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))).is_null() {
            cookie = ((nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))) as *const nlattr))) as u16);
        }
        status = osif_ll_lt_sap_high_ap_availability(vdev, operation, duration, cookie);
    } // label: err
    wlan_objmgr_vdev_release_ref(vdev, (((105 as i32)) as u32));
    return qdf_status_to_os_return(status);
    0 as i32
}

// source line 293
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_ll_lt_sap_high_ap_availability(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut errno: i32 = 0 as i32;
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    errno = __osif_vdev_sync_op_start((*(wdev)).netdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_cfg80211_ll_lt_sap_high_ap_availability\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_ll_lt_sap_high_ap_availability(wiphy, wdev, data, data_len);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_cfg80211_ll_lt_sap_high_ap_availability\0".as_ptr()) as *const u8));
    return errno;
}

// source line 315
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_ll_lt_sap_get_csa_timestamp(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut target_tsf: *mut u64) -> i32 {
    let mut vdev_id: u8 = (((255 as i32)) as u8);
    psoc = wlan_vdev_get_psoc(vdev);
    vdev_id = wlan_vdev_get_id(vdev);
    if (!(policy_mgr_is_vdev_ll_lt_sap(psoc, ((vdev_id) as u32)))) {
        return ((22 as i32)).wrapping_neg();
    }
    ucfg_ll_lt_sap_get_target_tsf(vdev, target_tsf);
    return (0 as i32);
}

