// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_p2p_listen_offload
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_p2p_listen_offload.c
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
    pub static p2p_listen_offload_policy: [nla_policy; 9] = unsafe { { let mut __init: [nla_policy; 9] = core::mem::zeroed();
__init[1].r#type = (((3 as i32)) as u8);
__init[2].r#type = (((3 as i32)) as u8);
__init[3].r#type = (((3 as i32)) as u8);
__init[4].r#type = (((3 as i32)) as u8);
__init[5].r#type = (((11 as i32)) as u8);
__init[5].len = (((80 as i32)) as u16);
__init[6].r#type = (((11 as i32)) as u8);
__init[6].len = (((512 as i32)) as u16);
__init[7].r#type = (((3 as i32)) as u8);
__init[1].r#type = (((3 as i32)) as u8);
__init[8].r#type = (((1 as i32)) as u8);
__init } };
}
pub use __globals::p2p_listen_offload_policy;

// source line 72
unsafe extern "C" fn wlan_hdd_listen_offload_start(mut adapter: *mut hdd_adapter, mut params: *mut sir_p2p_lo_start) -> i32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut lo_start: p2p_lo_start = core::mem::zeroed::<p2p_lo_start>();
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut status: u32 = 0 as u32;
    if (((!(!(adapter).is_null()))) || ((!(!(params).is_null())))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null param, adapter:%pK, params:%pK\0".as_ptr()) as *const u8), ((b"wlan_hdd_listen_offload_start\0".as_ptr()) as *const u8), adapter, params);
        return ((22 as i32)).wrapping_neg();
    }
    hdd_ctx = (*(adapter)).hdd_ctx;
    psoc = (*(hdd_ctx)).psoc;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"wlan_hdd_listen_offload_start\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (lo_start).vdev_id = (*(params)).vdev_id;
    (lo_start).ctl_flags = (*(params)).ctl_flags;
    (lo_start).freq = (*(params)).freq;
    (lo_start).period = (*(params)).period;
    (lo_start).interval = (*(params)).interval;
    (lo_start).count = (*(params)).count;
    (lo_start).device_types = (*(params)).device_types;
    (lo_start).dev_types_len = (*(params)).dev_types_len;
    (lo_start).probe_resp_tmplt = (*(params)).probe_resp_tmplt;
    (lo_start).probe_resp_len = (*(params)).probe_resp_len;
    status = ucfg_p2p_lo_start(psoc, (((&raw mut (lo_start))) as *mut p2p_lo_start));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"p2p listen offload start, status:%d\0".as_ptr()) as *const u8), status);
    return qdf_status_to_os_return(status);
}

// source line 131
unsafe extern "C" fn __wlan_hdd_cfg80211_p2p_lo_start(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut hdd_ctx: *mut hdd_context = ((wiphy_priv(wiphy)) as *mut hdd_context);
    let mut dev: *mut net_device = (*(wdev)).netdev;
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut tb: [*mut nlattr; 9] = core::mem::zeroed::<[*mut nlattr; 9]>();
    let mut params: sir_p2p_lo_start = core::mem::zeroed::<sir_p2p_lo_start>();
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*(dev)).name)) as *mut u8));
    ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_p2p_lo_start\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return ret;
    }
    if ((hdd_get_conparam()) == ((((5 as i32)) as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_p2p_lo_start\0".as_ptr()) as *const u8));
        return ((1 as i32)).wrapping_neg();
    }
    adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    if (((((((*(adapter)).device_mode) != ((((7 as i32)) as u32)))) && ((((*(adapter)).device_mode) != ((((2 as i32)) as u32)))))) && ((((*(adapter)).device_mode) != ((((3 as i32)) as u32))))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid device mode %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_p2p_lo_start\0".as_ptr()) as *const u8), (*(adapter)).device_mode);
        return ((22 as i32)).wrapping_neg();
    }
    if (wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (8 as i32), ((data) as *const nlattr), data_len, (((&raw const (p2p_listen_offload_policy))) as *const nla_policy))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid ATTR\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_p2p_lo_start\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    memset((((((&raw mut (params))) as *mut sir_p2p_lo_start)) as *mut core::ffi::c_void), (0 as i32), (56u64));
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((7 as i32)) as isize))).is_null())) {
        (params).ctl_flags = (((1 as i32)) as u32);
    } else {
        (params).ctl_flags = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((7 as i32)) as isize))) as *const nlattr));
    }
    if (((((((((((!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))).is_null()))) || ((!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))).is_null()))))) || ((!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((3 as i32)) as isize))).is_null()))))) || ((!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((4 as i32)) as isize))).is_null()))))) || ((!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((5 as i32)) as isize))).is_null()))))) || ((!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((6 as i32)) as isize))).is_null())))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Attribute parsing failed\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_p2p_lo_start\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (params).vdev_id = (((*((*(adapter)).deflink)).vdev_id) as u32);
    (params).freq = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))) as *const nlattr));
    if (((((((params).freq) != ((((2412 as i32)) as u32)))) && ((((params).freq) != ((((2437 as i32)) as u32)))))) && ((((params).freq) != ((((2462 as i32)) as u32))))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid listening channel: %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_p2p_lo_start\0".as_ptr()) as *const u8), (params).freq);
        return ((22 as i32)).wrapping_neg();
    }
    (params).period = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))) as *const nlattr));
    if (!((((((params).period) > ((0 as u32)))) && ((((params).period) < ((!((0 as u32))))))))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid period: %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_p2p_lo_start\0".as_ptr()) as *const u8), (params).period);
        return ((22 as i32)).wrapping_neg();
    }
    (params).interval = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((3 as i32)) as isize))) as *const nlattr));
    if (!((((((params).interval) > ((0 as u32)))) && ((((params).interval) < ((!((0 as u32))))))))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid interval: %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_p2p_lo_start\0".as_ptr()) as *const u8), (params).interval);
        return ((22 as i32)).wrapping_neg();
    }
    (params).count = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((4 as i32)) as isize))) as *const nlattr));
    if (!((((((params).count) >= ((0 as u32)))) && ((((params).count) < ((!((0 as u32))))))))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid count: %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_p2p_lo_start\0".as_ptr()) as *const u8), (params).count);
        return ((22 as i32)).wrapping_neg();
    }
    (params).device_types = ((nla_data((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((5 as i32)) as isize))) as *const nlattr))) as *mut u8);
    if (!(!((params).device_types).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid device types\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_p2p_lo_start\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (params).dev_types_len = ((nla_len((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((5 as i32)) as isize))) as *const nlattr))) as u32);
    if (((0 as u32)) != ({ let __a: u32 = (params).dev_types_len; let __b: u32 = (((8 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b })) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid device type length: %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_p2p_lo_start\0".as_ptr()) as *const u8), (params).dev_types_len);
        return ((22 as i32)).wrapping_neg();
    }
    (params).probe_resp_tmplt = ((nla_data((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((6 as i32)) as isize))) as *const nlattr))) as *mut u8);
    if (!(!((params).probe_resp_tmplt).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid probe response template\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_p2p_lo_start\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (params).probe_resp_len = ((nla_len((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((6 as i32)) as isize))) as *const nlattr))) as u32);
    if (((params).probe_resp_len) < ((((2 as i32)) as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid probe resp template length: %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_p2p_lo_start\0".as_ptr()) as *const u8), (params).probe_resp_len);
        return ((22 as i32)).wrapping_neg();
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"P2P LO params: freq=%d, period=%d, interval=%d, count=%d\0".as_ptr()) as *const u8), (params).freq, (params).period, (params).interval, (params).count);
    if (((((params).count).wrapping_mul((params).period))) > ((((175000 as i32)) as u32))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Invalid scan duration, max: %d\0".as_ptr()) as *const u8), (175000 as i32));
        return ((22 as i32)).wrapping_neg();
    }
    return wlan_hdd_listen_offload_start(adapter, (((&raw mut (params))) as *mut sir_p2p_lo_start));
}

// source line 263
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_p2p_lo_start(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut errno: i32 = __osif_vdev_sync_op_start((*(wdev)).netdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_cfg80211_p2p_lo_start\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_p2p_lo_start(wiphy, wdev, data, data_len);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_cfg80211_p2p_lo_start\0".as_ptr()) as *const u8));
    return errno;
}

// source line 291
unsafe extern "C" fn wlan_hdd_listen_offload_stop(mut adapter: *mut hdd_adapter) -> i32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut vdev_id: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    if (!(!(adapter).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: adapter is null, adapter:%pK\0".as_ptr()) as *const u8), ((b"wlan_hdd_listen_offload_stop\0".as_ptr()) as *const u8), adapter);
        return ((22 as i32)).wrapping_neg();
    }
    vdev_id = (((*((*(adapter)).deflink)).vdev_id) as u32);
    hdd_ctx = (*(adapter)).hdd_ctx;
    psoc = (*(hdd_ctx)).psoc;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"wlan_hdd_listen_offload_stop\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    status = ucfg_p2p_lo_stop(psoc, vdev_id);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"p2p listen offload stop, status:%d\0".as_ptr()) as *const u8), status);
    return qdf_status_to_os_return(status);
}

// source line 329
unsafe extern "C" fn __wlan_hdd_cfg80211_p2p_lo_stop(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut dev: *mut net_device = (*(wdev)).netdev;
    if ((hdd_get_conparam()) == ((((5 as i32)) as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_p2p_lo_stop\0".as_ptr()) as *const u8));
        return ((1 as i32)).wrapping_neg();
    }
    adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    if (((((((*(adapter)).device_mode) != ((((7 as i32)) as u32)))) && ((((*(adapter)).device_mode) != ((((2 as i32)) as u32)))))) && ((((*(adapter)).device_mode) != ((((3 as i32)) as u32))))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid device mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_p2p_lo_stop\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    return wlan_hdd_listen_offload_stop(adapter);
}

// source line 353
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_p2p_lo_stop(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut errno: i32 = __osif_vdev_sync_op_start((*(wdev)).netdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_cfg80211_p2p_lo_stop\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_p2p_lo_stop(wiphy, wdev, data, data_len);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_cfg80211_p2p_lo_stop\0".as_ptr()) as *const u8));
    return errno;
}

