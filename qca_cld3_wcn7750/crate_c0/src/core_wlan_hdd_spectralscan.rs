// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_spectralscan
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_spectralscan.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 58
unsafe extern "C" fn __wlan_hdd_cfg80211_spectral_scan_start(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut hdd_ctx: *mut hdd_context = ((wiphy_priv(wiphy)) as *mut hdd_context);
    let mut dev: *mut net_device = (*(wdev)).netdev;
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_spectral_scan_start\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return ret;
    }
    if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_spectral_scan_start\0".as_ptr()) as *const u8));
        return ((1 as i32)).wrapping_neg();
    }
    adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    ret = __hdd_validate_adapter(adapter, ((b"__wlan_hdd_cfg80211_spectral_scan_start\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return ret;
    }
    vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((85 as i32)) as u32), ((b"__wlan_hdd_cfg80211_spectral_scan_start\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: can't get vdev\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_spectral_scan_start\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    wlan_spectral_update_rx_chainmask((*(adapter)).deflink);
    ret = wlan_cfg80211_spectral_scan_config_and_start(wiphy, (*(hdd_ctx)).pdev, vdev, data, data_len);
    __hdd_objmgr_put_vdev_by_user(vdev, (((85 as i32)) as u32), ((b"__wlan_hdd_cfg80211_spectral_scan_start\0".as_ptr()) as *const u8));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return ret;
}

// source line 112
unsafe extern "C" fn __wlan_hdd_cfg80211_spectral_scan_stop(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut hdd_ctx: *mut hdd_context = ((wiphy_priv(wiphy)) as *mut hdd_context);
    let mut dev: *mut net_device = (*(wdev)).netdev;
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_spectral_scan_stop\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return ret;
    }
    if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_spectral_scan_stop\0".as_ptr()) as *const u8));
        return ((1 as i32)).wrapping_neg();
    }
    adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    ret = __hdd_validate_adapter(adapter, ((b"__wlan_hdd_cfg80211_spectral_scan_stop\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return ret;
    }
    vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((85 as i32)) as u32), ((b"__wlan_hdd_cfg80211_spectral_scan_stop\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: can't get vdev\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_spectral_scan_stop\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    ret = wlan_cfg80211_spectral_scan_stop(wiphy, (*(hdd_ctx)).pdev, vdev, data, data_len);
    __hdd_objmgr_put_vdev_by_user(vdev, (((85 as i32)) as u32), ((b"__wlan_hdd_cfg80211_spectral_scan_stop\0".as_ptr()) as *const u8));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return ret;
}

// source line 164
unsafe extern "C" fn __wlan_hdd_cfg80211_spectral_scan_get_config(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut hdd_ctx: *mut hdd_context = ((wiphy_priv(wiphy)) as *mut hdd_context);
    let mut dev: *mut net_device = (*(wdev)).netdev;
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_spectral_scan_get_config\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return ret;
    }
    if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_spectral_scan_get_config\0".as_ptr()) as *const u8));
        return ((1 as i32)).wrapping_neg();
    }
    adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    ret = __hdd_validate_adapter(adapter, ((b"__wlan_hdd_cfg80211_spectral_scan_get_config\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return ret;
    }
    vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((85 as i32)) as u32), ((b"__wlan_hdd_cfg80211_spectral_scan_get_config\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: can't get vdev\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_spectral_scan_get_config\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    ret = wlan_cfg80211_spectral_scan_get_config(wiphy, (*(hdd_ctx)).pdev, vdev, data, data_len);
    __hdd_objmgr_put_vdev_by_user(vdev, (((85 as i32)) as u32), ((b"__wlan_hdd_cfg80211_spectral_scan_get_config\0".as_ptr()) as *const u8));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return ret;
}

// source line 217
unsafe extern "C" fn __wlan_hdd_cfg80211_spectral_scan_get_diag_stats(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut hdd_ctx: *mut hdd_context = ((wiphy_priv(wiphy)) as *mut hdd_context);
    let mut dev: *mut net_device = (*(wdev)).netdev;
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_spectral_scan_get_diag_stats\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return ret;
    }
    if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_spectral_scan_get_diag_stats\0".as_ptr()) as *const u8));
        return ((1 as i32)).wrapping_neg();
    }
    adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    ret = __hdd_validate_adapter(adapter, ((b"__wlan_hdd_cfg80211_spectral_scan_get_diag_stats\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return ret;
    }
    vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((85 as i32)) as u32), ((b"__wlan_hdd_cfg80211_spectral_scan_get_diag_stats\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: can't get vdev\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_spectral_scan_get_diag_stats\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    ret = wlan_cfg80211_spectral_scan_get_diag_stats(wiphy, (*(hdd_ctx)).pdev, vdev, data, data_len);
    __hdd_objmgr_put_vdev_by_user(vdev, (((85 as i32)) as u32), ((b"__wlan_hdd_cfg80211_spectral_scan_get_diag_stats\0".as_ptr()) as *const u8));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return ret;
}

// source line 271
unsafe extern "C" fn __wlan_hdd_cfg80211_spectral_scan_get_cap_info(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut hdd_ctx: *mut hdd_context = ((wiphy_priv(wiphy)) as *mut hdd_context);
    let mut dev: *mut net_device = (*(wdev)).netdev;
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_spectral_scan_get_cap_info\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return ret;
    }
    if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_spectral_scan_get_cap_info\0".as_ptr()) as *const u8));
        return ((1 as i32)).wrapping_neg();
    }
    adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    ret = __hdd_validate_adapter(adapter, ((b"__wlan_hdd_cfg80211_spectral_scan_get_cap_info\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return ret;
    }
    vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((85 as i32)) as u32), ((b"__wlan_hdd_cfg80211_spectral_scan_get_cap_info\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: can't get vdev\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_spectral_scan_get_cap_info\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    ret = wlan_cfg80211_spectral_scan_get_cap(wiphy, (*(hdd_ctx)).pdev, vdev, data, data_len);
    __hdd_objmgr_put_vdev_by_user(vdev, (((85 as i32)) as u32), ((b"__wlan_hdd_cfg80211_spectral_scan_get_cap_info\0".as_ptr()) as *const u8));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return ret;
}

// source line 325
unsafe extern "C" fn __wlan_hdd_cfg80211_spectral_scan_get_status(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut hdd_ctx: *mut hdd_context = ((wiphy_priv(wiphy)) as *mut hdd_context);
    let mut dev: *mut net_device = (*(wdev)).netdev;
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_spectral_scan_get_status\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return ret;
    }
    if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_spectral_scan_get_status\0".as_ptr()) as *const u8));
        return ((1 as i32)).wrapping_neg();
    }
    adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    ret = __hdd_validate_adapter(adapter, ((b"__wlan_hdd_cfg80211_spectral_scan_get_status\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return ret;
    }
    vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((85 as i32)) as u32), ((b"__wlan_hdd_cfg80211_spectral_scan_get_status\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: can't get vdev\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_spectral_scan_get_status\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    ret = wlan_cfg80211_spectral_scan_get_status(wiphy, (*(hdd_ctx)).pdev, vdev, data, data_len);
    __hdd_objmgr_put_vdev_by_user(vdev, (((85 as i32)) as u32), ((b"__wlan_hdd_cfg80211_spectral_scan_get_status\0".as_ptr()) as *const u8));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return ret;
}

// source line 367
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_spectral_scan_start(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut errno: i32 = __osif_psoc_sync_op_start(wiphy_dev(wiphy), (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"wlan_hdd_cfg80211_spectral_scan_start\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_spectral_scan_start(wiphy, wdev, data, data_len);
    __osif_psoc_sync_op_stop(psoc_sync, ((b"wlan_hdd_cfg80211_spectral_scan_start\0".as_ptr()) as *const u8));
    return errno;
}

// source line 387
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_spectral_scan_stop(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut errno: i32 = __osif_psoc_sync_op_start(wiphy_dev(wiphy), (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"wlan_hdd_cfg80211_spectral_scan_stop\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_spectral_scan_stop(wiphy, wdev, data, data_len);
    __osif_psoc_sync_op_stop(psoc_sync, ((b"wlan_hdd_cfg80211_spectral_scan_stop\0".as_ptr()) as *const u8));
    return errno;
}

// source line 407
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_spectral_scan_get_config(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut errno: i32 = __osif_psoc_sync_op_start(wiphy_dev(wiphy), (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"wlan_hdd_cfg80211_spectral_scan_get_config\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_spectral_scan_get_config(wiphy, wdev, data, data_len);
    __osif_psoc_sync_op_stop(psoc_sync, ((b"wlan_hdd_cfg80211_spectral_scan_get_config\0".as_ptr()) as *const u8));
    return errno;
}

// source line 427
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_spectral_scan_get_diag_stats(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut errno: i32 = __osif_psoc_sync_op_start(wiphy_dev(wiphy), (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"wlan_hdd_cfg80211_spectral_scan_get_diag_stats\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_spectral_scan_get_diag_stats(wiphy, wdev, data, data_len);
    __osif_psoc_sync_op_stop(psoc_sync, ((b"wlan_hdd_cfg80211_spectral_scan_get_diag_stats\0".as_ptr()) as *const u8));
    return errno;
}

// source line 448
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_spectral_scan_get_cap_info(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut errno: i32 = __osif_psoc_sync_op_start(wiphy_dev(wiphy), (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"wlan_hdd_cfg80211_spectral_scan_get_cap_info\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_spectral_scan_get_cap_info(wiphy, wdev, data, data_len);
    __osif_psoc_sync_op_stop(psoc_sync, ((b"wlan_hdd_cfg80211_spectral_scan_get_cap_info\0".as_ptr()) as *const u8));
    return errno;
}

// source line 468
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_spectral_scan_get_status(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut errno: i32 = __osif_psoc_sync_op_start(wiphy_dev(wiphy), (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"wlan_hdd_cfg80211_spectral_scan_get_status\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_spectral_scan_get_status(wiphy, wdev, data, data_len);
    __osif_psoc_sync_op_stop(psoc_sync, ((b"wlan_hdd_cfg80211_spectral_scan_get_status\0".as_ptr()) as *const u8));
    return errno;
}

// source line 488
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_spectral_register_to_dbr(mut hdd_ctx: *mut hdd_context) {
    ucfg_spectral_register_to_dbr((*(hdd_ctx)).pdev);
}

// source line 494
unsafe extern "C" fn send_spectral_scan_reg_rsp_msg(mut hdd_ctx: *mut hdd_context) {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut nlh: *mut nlmsghdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlmsghdr);
    let mut rsp_msg: *mut spectral_scan_msg_v = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spectral_scan_msg_v);
    let mut err: i32 = 0 as i32;
    skb = alloc_skb((((32 as u64)) as u32), (3264 as u32));
    if (!(!(skb).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Skb allocation failed\0".as_ptr()) as *const u8), ((b"send_spectral_scan_reg_rsp_msg\0".as_ptr()) as *const u8));
        return;
    }
    nlh = (((*(skb)).data) as *mut nlmsghdr);
    (*(nlh)).nlmsg_pid = (0 as u32);
    (*(nlh)).nlmsg_flags = (0 as u16);
    (*(nlh)).nlmsg_seq = (0 as u32);
    (*(nlh)).nlmsg_type = (((29 as i32)) as u16);
    rsp_msg = (((((((nlh) as *mut u8)).wrapping_offset(((((16 as u64)) as i32)) as isize)) as *mut core::ffi::c_void)) as *mut spectral_scan_msg_v);
    (*(rsp_msg)).msg_type = (((1 as i32)) as u32);
    (*(rsp_msg)).pid = (((*(hdd_ctx)).sscan_pid) as u32);
    ucfg_spectral_get_version((*(hdd_ctx)).pdev, (((&raw mut (*(rsp_msg)).version)) as *mut u32), (((&raw mut (*(rsp_msg)).sub_version)) as *mut u32));
    (*(nlh)).nlmsg_len = (((32 as u64)) as u32);
    skb_put(skb, (((32 as u64)) as u32));
    qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: sending App Reg Response to process pid %d\0".as_ptr()) as *const u8), ((b"send_spectral_scan_reg_rsp_msg\0".as_ptr()) as *const u8), (*(hdd_ctx)).sscan_pid);
    err = nl_srv_ucast(skb, (*(hdd_ctx)).sscan_pid, (64 as i32), (29 as i32), (6 as i32));
    if ((err) < ((0 as i32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SPECTRAL: failed to send to spectral scan reg response\0".as_ptr()) as *const u8), ((b"send_spectral_scan_reg_rsp_msg\0".as_ptr()) as *const u8));
    }
}

// source line 545
unsafe extern "C" fn __spectral_scan_msg_handler(mut data: *const core::ffi::c_void, mut data_len: i32, mut ctx: *mut core::ffi::c_void, mut pid: i32) {
    let mut ss_msg: *mut spectral_scan_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spectral_scan_msg);
    let mut tb: [*mut nlattr; 7] = core::mem::zeroed::<[*mut nlattr; 7]>();
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut ret: i32 = 0 as i32;
    hdd_ctx = ((__cds_get_context((((51 as i32)) as u32), ((b"__spectral_scan_msg_handler\0".as_ptr()) as *const u8))) as *mut hdd_context);
    ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__spectral_scan_msg_handler\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return;
    }
    if (wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (6 as i32), ((data) as *const nlattr), data_len, (core::ptr::null_mut::<core::ffi::c_void>() as *const nla_policy))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla parse fails\0".as_ptr()) as *const u8), ((b"__spectral_scan_msg_handler\0".as_ptr()) as *const u8));
        return;
    }
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: attr VENDOR_DATA fails\0".as_ptr()) as *const u8), ((b"__spectral_scan_msg_handler\0".as_ptr()) as *const u8));
        return;
    }
    if ((((nla_len((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))) as *const nlattr))) as u64)) < ((8u64))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid length for ATTR_DATA\0".as_ptr()) as *const u8), ((b"__spectral_scan_msg_handler\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return;
    }
    ss_msg = ((nla_data((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))) as *const nlattr))) as *mut spectral_scan_msg);
    if (!(!(ss_msg).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: data NULL\0".as_ptr()) as *const u8), ((b"__spectral_scan_msg_handler\0".as_ptr()) as *const u8));
        return;
    }
    match (((*(ss_msg)).msg_type) as i128) {
        0 => '__kf_sw_1: {
            (*(hdd_ctx)).sscan_pid = (((*(ss_msg)).pid) as i32);
            __qdf_trace_noop((((51 as i32)) as u32), ((b"spectral scan application registered, pid=%d\0".as_ptr()) as *const u8), (*(hdd_ctx)).sscan_pid);
            send_spectral_scan_reg_rsp_msg(hdd_ctx);
            ucfg_spectral_scan_set_ppid((*(hdd_ctx)).pdev, (((*(hdd_ctx)).sscan_pid) as u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((51 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: invalid message type %d\0".as_ptr()) as *const u8), ((b"__spectral_scan_msg_handler\0".as_ptr()) as *const u8), (*(ss_msg)).msg_type);
            break '__kf_sw_1;
        },
    }
}

// source line 600
unsafe extern "C" fn spectral_scan_msg_handler(mut data: *const core::ffi::c_void, mut data_len: i32, mut ctx: *mut core::ffi::c_void, mut pid: i32) {
    let mut dev: *mut device = ((ctx) as *mut device);
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    if (__osif_psoc_sync_op_start(dev, (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"spectral_scan_msg_handler\0".as_ptr()) as *const u8))) != 0 {
        return;
    }
    __spectral_scan_msg_handler(data, data_len, ctx, pid);
    __osif_psoc_sync_op_stop(psoc_sync, ((b"spectral_scan_msg_handler\0".as_ptr()) as *const u8));
}

// source line 614
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spectral_scan_activate_service(mut hdd_ctx: *mut hdd_context) {
    register_cld_cmd_cb((((29 as i32)) as u8), Some(spectral_scan_msg_handler), (((*(hdd_ctx)).parent_dev) as *mut core::ffi::c_void));
}

// source line 620
#[unsafe(no_mangle)]
pub unsafe extern "C" fn spectral_scan_deactivate_service() {
    deregister_cld_cmd_cb((((29 as i32)) as u8));
}

// source line 626
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_spectral_update_rx_chainmask(mut link_info: *mut wlan_hdd_link_info) -> u32 {
    let mut chainmask_2g: u32 = (0 as u32);
    let mut chainmask_5g: u32 = (0 as u32);
    let mut chainmask: u32 = 0 as u32;
    let mut home_chan_freq: u32 = 0 as u32;
    let mut pdev_id: u8 = 0 as u8;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut hdd_ctx: *mut hdd_context = (*((*(link_info)).adapter)).hdd_ctx;
    home_chan_freq = hdd_get_link_info_home_channel(link_info);
    pdev_id = wlan_objmgr_pdev_get_pdev_id((*(hdd_ctx)).pdev);
    wma_get_rx_chainmask(pdev_id, (((&raw mut (chainmask_2g))) as *mut u32), (((&raw mut (chainmask_5g))) as *mut u32));
    chainmask = chainmask_5g;
    if wlan_reg_is_24ghz_ch_freq(home_chan_freq) {
        chainmask = chainmask_2g;
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"chan freq %d chainmask %d\0".as_ptr()) as *const u8), home_chan_freq, chainmask);
    vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((85 as i32)) as u32), ((b"wlan_spectral_update_rx_chainmask\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        return (((16 as i32)) as u32);
    }
    wlan_vdev_mlme_set_rxchainmask(vdev, ((chainmask) as u8));
    __hdd_objmgr_put_vdev_by_user(vdev, (((85 as i32)) as u32), ((b"wlan_spectral_update_rx_chainmask\0".as_ptr()) as *const u8));
    return (0 as u32);
}

