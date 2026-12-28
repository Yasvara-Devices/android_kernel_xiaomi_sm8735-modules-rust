// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_p2p
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_p2p.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 67
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cleanup_remain_on_channel_ctx(mut link_info: *mut wlan_hdd_link_info) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut sta_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut sta_vdev_id: u8 = 0 as u8;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    '__lbl_done: {
        sta_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
        sta_vdev_id = (((255 as i32)) as u8);
        psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
        vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((83 as i32)) as u32), ((b"wlan_hdd_cleanup_remain_on_channel_ctx\0".as_ptr()) as *const u8));
        if (!(!(vdev).is_null())) {
            return;
        }
        psoc = wlan_vdev_get_psoc(vdev);
        if (!(!(psoc).is_null())) {
            break '__lbl_done;
        }
        if ucfg_p2p_is_sta_vdev_usage_allowed_for_p2p_dev(psoc) {
            sta_vdev_id = ucfg_p2p_psoc_priv_get_sta_vdev_id(psoc);
            sta_vdev = wlan_hdd_get_sta_vdev_for_p2p_dev(psoc, sta_vdev_id, (((83 as i32)) as u32));
            if (!(!(sta_vdev).is_null())) {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"Invalid sta_vdev %d for p2p device operation\0".as_ptr()) as *const u8), ((sta_vdev_id) as i32));
                break '__lbl_done;
            }
            ucfg_p2p_cleanup_roc_by_vdev(sta_vdev);
            __hdd_objmgr_put_vdev_by_user(sta_vdev, (((83 as i32)) as u32), ((b"wlan_hdd_cleanup_remain_on_channel_ctx\0".as_ptr()) as *const u8));
        } else {
            ucfg_p2p_cleanup_roc_by_vdev(vdev);
        }
    } // label: done
    __hdd_objmgr_put_vdev_by_user(vdev, (((83 as i32)) as u32), ((b"wlan_hdd_cleanup_remain_on_channel_ctx\0".as_ptr()) as *const u8));
}

// source line 100
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cleanup_actionframe(mut link_info: *mut wlan_hdd_link_info) {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut sta_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut sta_vdev_id: u8 = 0 as u8;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    '__lbl_done: {
        sta_vdev_id = (((255 as i32)) as u8);
        psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
        vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((83 as i32)) as u32), ((b"wlan_hdd_cleanup_actionframe\0".as_ptr()) as *const u8));
        if (!(!(vdev).is_null())) {
            return;
        }
        psoc = wlan_vdev_get_psoc(vdev);
        if (!(!(psoc).is_null())) {
            break '__lbl_done;
        }
        if ucfg_p2p_is_sta_vdev_usage_allowed_for_p2p_dev(psoc) {
            sta_vdev_id = ucfg_p2p_psoc_priv_get_sta_vdev_id(psoc);
            sta_vdev = wlan_hdd_get_sta_vdev_for_p2p_dev(psoc, sta_vdev_id, (((83 as i32)) as u32));
            if (!(!(sta_vdev).is_null())) {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"Invalid sta_vdev %d for p2p device operation\0".as_ptr()) as *const u8), ((sta_vdev_id) as i32));
                break '__lbl_done;
            }
            ucfg_p2p_cleanup_tx_by_vdev(sta_vdev);
            __hdd_objmgr_put_vdev_by_user(sta_vdev, (((83 as i32)) as u32), ((b"wlan_hdd_cleanup_actionframe\0".as_ptr()) as *const u8));
        } else {
            ucfg_p2p_cleanup_tx_by_vdev(vdev);
        }
    } // label: done
    __hdd_objmgr_put_vdev_by_user(vdev, (((83 as i32)) as u32), ((b"wlan_hdd_cleanup_actionframe\0".as_ptr()) as *const u8));
}

// source line 134
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_get_sta_vdev_for_p2p_dev(mut psoc: *mut wlan_objmgr_psoc, mut vdev_id: u8, mut comp_id: u32) -> *mut wlan_objmgr_vdev {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    if (__wlan_hdd_validate_vdev_id(vdev_id, ((b"wlan_hdd_get_sta_vdev_for_p2p_dev\0".as_ptr()) as *const u8))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev %d\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_sta_vdev_for_p2p_dev\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    link_info = wlan_hdd_get_link_info_from_vdev(psoc, vdev_id);
    if (!(!(link_info).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d invalid link info\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_sta_vdev_for_p2p_dev\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    vdev = __hdd_objmgr_get_vdev_by_user(link_info, comp_id, ((b"wlan_hdd_get_sta_vdev_for_p2p_dev\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_sta_vdev_for_p2p_dev\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    if ((wlan_vdev_mlme_get_opmode(vdev)) != ((0 as u32))) {
        __hdd_objmgr_put_vdev_by_user(vdev, comp_id, ((b"wlan_hdd_get_sta_vdev_for_p2p_dev\0".as_ptr()) as *const u8));
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d not a sta vdev\0".as_ptr()) as *const u8), ((b"wlan_hdd_get_sta_vdev_for_p2p_dev\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    }
    return vdev;
}

// source line 173
unsafe extern "C" fn __wlan_hdd_cfg80211_remain_on_channel(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut chan: *mut ieee80211_channel, mut duration: u32, mut cookie: *mut u64) -> i32 {
    let mut dev: *mut net_device = (*(wdev)).netdev;
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut vdev_id: u8 = (((255 as i32)) as u8);
    let mut opmode: u32 = (0 as u32);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    hdd_ctx = (*(adapter)).hdd_ctx;
    ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_remain_on_channel\0".as_ptr()) as *const u8));
    if (((0 as i32)) != (ret)) {
        return ret;
    }
    if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_remain_on_channel\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    psoc = (*(hdd_ctx)).psoc;
    wlan_hdd_lpc_handle_concurrency(hdd_ctx, ((0 as i32)) != 0);
    if (((((policy_mgr_is_sta_mon_concurrency(psoc)) as i32)) != 0) && ((!(hdd_lpc_is_work_scheduled(hdd_ctx))))) {
        return ((22 as i32)).wrapping_neg();
    } else {
        if (policy_mgr_mode_specific_connection_count((*(hdd_ctx)).psoc, (((7 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Passthru mode active - rejecting roc req\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_remain_on_channel\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
    }
    if (((((*(adapter)).device_mode) == ((((7 as i32)) as u32)))) && ((((ucfg_p2p_is_sta_vdev_usage_allowed_for_p2p_dev(psoc)) as i32)) != 0)) {
        opmode = (((7 as i32)) as u32);
        vdev_id = ucfg_p2p_psoc_priv_get_sta_vdev_id(psoc);
        vdev = wlan_hdd_get_sta_vdev_for_p2p_dev(psoc, vdev_id, (((83 as i32)) as u32));
    } else {
        if (__wlan_hdd_validate_vdev_id((*((*(adapter)).deflink)).vdev_id, ((b"__wlan_hdd_cfg80211_remain_on_channel\0".as_ptr()) as *const u8))) != 0 {
            return ((22 as i32)).wrapping_neg();
        }
        vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((83 as i32)) as u32), ((b"__wlan_hdd_cfg80211_remain_on_channel\0".as_ptr()) as *const u8));
    }
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_remain_on_channel\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(wlan_is_scan_allowed(vdev))) {
        wlan_objmgr_vdev_release_ref(vdev, (((83 as i32)) as u32));
        return ((16 as i32)).wrapping_neg();
    }
    if (!(ucfg_nan_is_sta_p2p_ndp_supported((*(hdd_ctx)).psoc))) {
        ucfg_nan_disable_concurrency((*(hdd_ctx)).psoc);
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"ROC req: vdev %d adapter device mode %d vdev device mode %d opmode %d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), (*(adapter)).device_mode, wlan_vdev_mlme_get_opmode(vdev), opmode);
    status = ((wlan_cfg80211_roc(vdev, chan, duration, cookie, opmode)) as u32);
    __hdd_objmgr_put_vdev_by_user(vdev, (((83 as i32)) as u32), ((b"__wlan_hdd_cfg80211_remain_on_channel\0".as_ptr()) as *const u8));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"remain on channel request, status:%d, cookie:0x%llx\0".as_ptr()) as *const u8), status, (*(cookie)));
    return qdf_status_to_os_return(status);
}

// source line 253
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_remain_on_channel(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut chan: *mut ieee80211_channel, mut duration: u32, mut cookie: *mut u64, mut rx_addr: *const u8) -> i32 {
    let mut errno: i32 = 0 as i32;
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    errno = __osif_vdev_sync_op_start((*(wdev)).netdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_cfg80211_remain_on_channel\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_remain_on_channel(wiphy, wdev, chan, duration, cookie);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_cfg80211_remain_on_channel\0".as_ptr()) as *const u8));
    return errno;
}

// source line 281
unsafe extern "C" fn __wlan_hdd_cfg80211_cancel_remain_on_channel(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut cookie: u64) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut dev: *mut net_device = (*(wdev)).netdev;
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_id: u8 = (((255 as i32)) as u8);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_cancel_remain_on_channel\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(adapter)).device_mode) == ((((7 as i32)) as u32)))) && ((((ucfg_p2p_is_sta_vdev_usage_allowed_for_p2p_dev((*((*(adapter)).hdd_ctx)).psoc)) as i32)) != 0)) {
        vdev_id = ucfg_p2p_psoc_priv_get_sta_vdev_id((*((*(adapter)).hdd_ctx)).psoc);
        vdev = wlan_hdd_get_sta_vdev_for_p2p_dev((*((*(adapter)).hdd_ctx)).psoc, vdev_id, (((83 as i32)) as u32));
    } else {
        if (__wlan_hdd_validate_vdev_id((*((*(adapter)).deflink)).vdev_id, ((b"__wlan_hdd_cfg80211_cancel_remain_on_channel\0".as_ptr()) as *const u8))) != 0 {
            return ((22 as i32)).wrapping_neg();
        }
        vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((83 as i32)) as u32), ((b"__wlan_hdd_cfg80211_cancel_remain_on_channel\0".as_ptr()) as *const u8));
    }
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_cancel_remain_on_channel\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Cancel RoC req: vdev:%d adapter_device_mode:%d vdev_device_mode:%d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), (*(adapter)).device_mode, wlan_vdev_mlme_get_opmode(vdev));
    status = ((wlan_cfg80211_cancel_roc(vdev, cookie, (*(adapter)).device_mode)) as u32);
    __hdd_objmgr_put_vdev_by_user(vdev, (((83 as i32)) as u32), ((b"__wlan_hdd_cfg80211_cancel_remain_on_channel\0".as_ptr()) as *const u8));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"cancel remain on channel, status:%d\0".as_ptr()) as *const u8), status);
    return (0 as i32);
}

// source line 329
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_cancel_remain_on_channel(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut cookie: u64) -> i32 {
    let mut errno: i32 = 0 as i32;
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    errno = __osif_vdev_sync_op_start((*(wdev)).netdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_cfg80211_cancel_remain_on_channel\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_cancel_remain_on_channel(wiphy, wdev, cookie);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_cfg80211_cancel_remain_on_channel\0".as_ptr()) as *const u8));
    return errno;
}

// source line 349
unsafe extern "C" fn __wlan_hdd_mgmt_tx(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut chan: *mut ieee80211_channel, mut offchan: bool, mut wait: u32, mut buf: *const u8, mut len: u64, mut no_cck: bool, mut dont_wait_for_ack: bool, mut cookie: *mut u64, mut link_id: i32) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut dev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut r#type: u8 = 0 as u8;
    let mut sub_type: u8 = 0 as u8;
    let mut auth_algo: u16 = 0 as u16;
    let mut qdf_status: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut assoc_resp_len: u32 = 0 as u32;
    let mut ft_info_len: u32 = 0 as u32;
    let mut assoc_resp: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut ft_info: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ap_ctx: *mut hdd_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_ap_ctx);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut vdev_id: u8 = 0 as u8;
    let mut opmode: u32 = 0 as u32;
    '__lbl_off_chan_tx: {
        dev = (*(wdev)).netdev;
        adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
        hdd_ctx = (*(adapter)).hdd_ctx;
        ft_info_len = (0 as u32);
        opmode = (0 as u32);
        if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_mgmt_tx\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        link_info = hdd_get_link_info_by_link_id(adapter, link_id);
        if (!(!(link_info).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid link_info\0".as_ptr()) as *const u8), ((b"__wlan_hdd_mgmt_tx\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        if (__wlan_hdd_validate_vdev_id((*(link_info)).vdev_id, ((b"__wlan_hdd_mgmt_tx\0".as_ptr()) as *const u8))) != 0 {
            return ((22 as i32)).wrapping_neg();
        }
        ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_mgmt_tx\0".as_ptr()) as *const u8));
        if (ret) != 0 {
            return ret;
        }
        r#type = (((((((((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((15 as i32)))) >> (((2 as i32)) as u32))) as u8);
        sub_type = (((((((((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((240 as i32)))) >> (((4 as i32)) as u32))) as u8);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev_id %d, type %d, sub_type %d\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32), ((r#type) as i32), ((sub_type) as i32));
        if (((((((((((((*(adapter)).device_mode) == ((0 as u32)))) || ((((*(adapter)).device_mode) == ((((1 as i32)) as u32)))))) || ((((*(adapter)).device_mode) == ((((2 as i32)) as u32)))))) || ((((*(adapter)).device_mode) == ((((3 as i32)) as u32)))))) || ((((*(adapter)).device_mode) == ((((16 as i32)) as u32)))))) && (((((((r#type) as i32)) == ((0 as i32)))) && (((((sub_type) as i32)) == ((11 as i32))))))) {
            if ((len) > ((26 as u64))) {
                auth_algo = (*((((buf).wrapping_offset(((24u64)) as isize)) as *mut u16)));
                if ((((auth_algo) as i32)) == ((7 as i32))) {
                    break '__lbl_off_chan_tx;
                }
                if ((((((auth_algo) as i32)) == ((2 as i32)))) && ((((((*(adapter)).device_mode) == ((((1 as i32)) as u32)))) || ((((*(adapter)).device_mode) == ((((3 as i32)) as u32))))))) {
                    ap_ctx = (((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx);
                    (*(ap_ctx)).during_auth_offload = ((0 as i32)) != 0;
                }
            }
            qdf_mtrace((((51 as i32)) as u32), (((52 as i32)) as u32), (((73 as i32)) as u16), (*(link_info)).vdev_id, (0 as u32));
            qdf_status = sme_send_mgmt_tx((*(hdd_ctx)).mac_handle, (*(link_info)).vdev_id, buf, ((len) as u32));
            if (((0 as u32)) == (qdf_status)) {
                return qdf_status_to_os_return(qdf_status);
            } else {
                return ((22 as i32)).wrapping_neg();
            }
        }
        if (((((((((*(adapter)).device_mode) == ((((1 as i32)) as u32)))) || ((((*(adapter)).device_mode) == ((((3 as i32)) as u32)))))) && (((((r#type) as i32)) == ((0 as i32)))))) && (((((((sub_type) as i32)) == ((1 as i32)))) || (((((sub_type) as i32)) == ((3 as i32))))))) {
            assoc_resp = (((((((((&raw mut (*(((&raw mut (*(((&raw mut (*(((buf) as *mut ieee80211_mgmt))).u)) as *mut __anon_rec_917472d50c86)).assoc_resp)) as *mut __anon_rec_163f1a84be03)).variable)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const u8);
            assoc_resp_len = ((((((len).wrapping_sub((((6 as i32)) as u64)))).wrapping_sub((24u64)))) as u32);
            if (!(!(wlan_get_ie_ptr_from_eid((((55 as i32)) as u8), assoc_resp, ((assoc_resp_len) as i32))).is_null())) {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"No FT info in Assoc rsp, send it directly\0".as_ptr()) as *const u8));
                break '__lbl_off_chan_tx;
            }
            ft_info = hdd_filter_ft_info(assoc_resp, len, (((&raw mut (ft_info_len))) as *mut u32));
            if (((!(!(ft_info).is_null()))) || ((!((ft_info_len) != 0)))) {
                return ((22 as i32)).wrapping_neg();
            }
            __qdf_trace_noop((((51 as i32)) as u32), ((b"get ft_info_len from Assoc rsp :%d\0".as_ptr()) as *const u8), ft_info_len);
            ap_ctx = (((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx);
            qdf_status = wlansap_update_ft_info((*(ap_ctx)).sap_context, (((&raw mut (*(((buf) as *mut ieee80211_mgmt))).da)) as *mut u8), ((ft_info) as *const u8), ft_info_len, (0 as u16));
            __qdf_mem_free(ft_info);
            if (((0 as u32)) == (qdf_status)) {
                return qdf_status_to_os_return(qdf_status);
            } else {
                return ((22 as i32)).wrapping_neg();
            }
        }
    } // label: off_chan_tx
    if (((((*(adapter)).device_mode) == ((((7 as i32)) as u32)))) && ((((ucfg_p2p_is_sta_vdev_usage_allowed_for_p2p_dev((*(hdd_ctx)).psoc)) as i32)) != 0)) {
        opmode = (((7 as i32)) as u32);
        vdev_id = ucfg_p2p_psoc_priv_get_sta_vdev_id((*(hdd_ctx)).psoc);
        vdev = wlan_hdd_get_sta_vdev_for_p2p_dev((*(hdd_ctx)).psoc, vdev_id, (((83 as i32)) as u32));
    } else {
        vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((83 as i32)) as u32), ((b"__wlan_hdd_mgmt_tx\0".as_ptr()) as *const u8));
    }
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"__wlan_hdd_mgmt_tx\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    qdf_mtrace((((51 as i32)) as u32), (((72 as i32)) as u32), (((73 as i32)) as u16), wlan_vdev_get_id(vdev), (0 as u32));
    status = ((wlan_cfg80211_mgmt_tx(vdev, chan, offchan, wait, buf, ((len) as u32), no_cck, dont_wait_for_ack, cookie, opmode)) as u32);
    __hdd_objmgr_put_vdev_by_user(vdev, (((83 as i32)) as u32), ((b"__wlan_hdd_mgmt_tx\0".as_ptr()) as *const u8));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev:%d adapter_device_mode:%d vdev_device_mode:%d opmode:%d type:%d sub_type:%d chan:%d wait:%d offchan:%d do_not_wait_ack:%d mgmt tx, status:%d, cookie:0x%llx\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), (*(adapter)).device_mode, wlan_vdev_mlme_get_opmode(vdev), opmode, ((r#type) as i32), ((sub_type) as i32), (if !(chan).is_null() { (*(chan)).center_freq } else { (0 as u32) }), wait, ((offchan) as i32), ((dont_wait_for_ack) as i32), status, (*(cookie)));
    return (0 as i32);
    0 as i32
}

// source line 504
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_mgmt_tx(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut params: *mut cfg80211_mgmt_tx_params, mut cookie: *mut u64) -> i32 {
    let mut errno: i32 = 0 as i32;
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut link_id: i32 = ((1 as i32)).wrapping_neg();
    errno = __osif_vdev_sync_op_start((*(wdev)).netdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_mgmt_tx\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    link_id = hdd_nb_get_link_id_from_params(((params) as *mut core::ffi::c_void), (((2 as i32)) as u32));
    errno = __wlan_hdd_mgmt_tx(wiphy, wdev, (*(params)).chan, (*(params)).offchan, (*(params)).wait, (*(params)).buf, (*(params)).len, (*(params)).no_cck, (*(params)).dont_wait_for_ack, cookie, link_id);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_mgmt_tx\0".as_ptr()) as *const u8));
    return errno;
}

// source line 544
unsafe extern "C" fn __wlan_hdd_cfg80211_mgmt_tx_cancel_wait(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut cookie: u64) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut dev: *mut net_device = (*(wdev)).netdev;
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_id: u8 = 0 as u8;
    let mut opmode: u32 = (0 as u32);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_mgmt_tx_cancel_wait\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(adapter)).device_mode) == ((((7 as i32)) as u32)))) && ((((ucfg_p2p_is_sta_vdev_usage_allowed_for_p2p_dev((*((*(adapter)).hdd_ctx)).psoc)) as i32)) != 0)) {
        opmode = (((7 as i32)) as u32);
        vdev_id = ucfg_p2p_psoc_priv_get_sta_vdev_id((*((*(adapter)).hdd_ctx)).psoc);
        vdev = wlan_hdd_get_sta_vdev_for_p2p_dev((*((*(adapter)).hdd_ctx)).psoc, vdev_id, (((83 as i32)) as u32));
    } else {
        vdev_id = (*((*(adapter)).deflink)).vdev_id;
        if (__wlan_hdd_validate_vdev_id(vdev_id, ((b"__wlan_hdd_cfg80211_mgmt_tx_cancel_wait\0".as_ptr()) as *const u8))) != 0 {
            return ((22 as i32)).wrapping_neg();
        }
        vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((83 as i32)) as u32), ((b"__wlan_hdd_cfg80211_mgmt_tx_cancel_wait\0".as_ptr()) as *const u8));
    }
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d is NULL\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_mgmt_tx_cancel_wait\0".as_ptr()) as *const u8), ((vdev_id) as i32));
        return ((22 as i32)).wrapping_neg();
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"cancel mgmt tx, vdev:%d adapter_device_mode:%d vdev_device_mode:%d opmode:%d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), (*(adapter)).device_mode, wlan_vdev_mlme_get_opmode(vdev), opmode);
    status = ((wlan_cfg80211_mgmt_tx_cancel(vdev, cookie, (*(adapter)).device_mode)) as u32);
    __hdd_objmgr_put_vdev_by_user(vdev, (((83 as i32)) as u32), ((b"__wlan_hdd_cfg80211_mgmt_tx_cancel_wait\0".as_ptr()) as *const u8));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"cancel mgmt tx, status:%d\0".as_ptr()) as *const u8), status);
    return (0 as i32);
}

// source line 596
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_mgmt_tx_cancel_wait(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut cookie: u64) -> i32 {
    let mut errno: i32 = 0 as i32;
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    errno = __osif_vdev_sync_op_start((*(wdev)).netdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_cfg80211_mgmt_tx_cancel_wait\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_mgmt_tx_cancel_wait(wiphy, wdev, cookie);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_cfg80211_mgmt_tx_cancel_wait\0".as_ptr()) as *const u8));
    return errno;
}

// source line 627
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_set_p2p_noa(mut dev: *mut net_device, mut command: *mut u8) -> i32 {
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    let mut link_info: *mut wlan_hdd_link_info = (*(adapter)).deflink;
    let mut ap_ctx: *mut hdd_ap_ctx = (((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx);
    let mut sap_config: *mut sap_config = (((&raw mut (*(ap_ctx)).sap_config)) as *mut sap_config);
    let mut noa: p2p_ps_config = { let mut __init: p2p_ps_config = core::mem::zeroed();
__init.vdev_id = (0 as u32);
__init };
    let mut count: i32 = 0 as i32;
    let mut duration: i32 = 0 as i32;
    let mut interval: i32 = 0 as i32;
    let mut start: i32 = (0 as i32);
    let mut param: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: i32 = 0 as i32;
    param = strnchr(((command) as *const u8), strlen(((command) as *const u8)), (32 as i32));
    if (!(!(param).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: strnchr failed to find delimiter\0".as_ptr()) as *const u8), ((b"hdd_set_p2p_noa\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    { let __old = param; let __nv = (__old).wrapping_offset(1); param = __nv; __old };
    ret = sscanf(((param) as *const u8), ((b"%d %d %d %d\0".as_ptr()) as *const u8), (((&raw mut (count))) as *mut i32), (((&raw mut (start))) as *mut i32), (((&raw mut (duration))) as *mut i32), (((&raw mut (interval))) as *mut i32));
    if ((ret) < ((3 as i32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: P2P_SET GO noa: fail to read params, ret=%d\0".as_ptr()) as *const u8), ((b"hdd_set_p2p_noa\0".as_ptr()) as *const u8), ret);
        return ((22 as i32)).wrapping_neg();
    }
    if ((ret) == ((3 as i32))) {
        interval = (((*(sap_config)).beacon_int) as i32);
    }
    if ((((((((((((((start) < ((0 as i32)))) || (((count) < ((0 as i32)))))) || (((interval) < ((0 as i32)))))) || (((duration) < ((0 as i32)))))) || (((start) > ((2097151 as i32)))))) || (((interval) > ((2097151 as i32)))))) || (((duration) > ((2097151 as i32))))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid NOA parameters\0".as_ptr()) as *const u8), ((b"hdd_set_p2p_noa\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"P2P_SET GO noa: count=%d interval=%d duration=%d start=%d\0".as_ptr()) as *const u8), count, interval, duration, start);
    (noa).count = ((count) as u32);
    (noa).duration = ((duration) as u32);
    (noa).interval = ((interval) as u32);
    (noa).start = ((start) as u32);
    ret = hdd_set_p2p_noa_fill_params(adapter, (((&raw mut (noa))) as *mut p2p_ps_config));
    if (!((ret) != 0)) {
        return wlan_hdd_set_power_save(adapter, (((&raw mut (noa))) as *mut p2p_ps_config));
    }
    return ret;
}

// source line 676
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_set_p2p_noa_fill_params(mut adapter: *mut hdd_adapter, mut noa: *mut p2p_ps_config) -> i32 {
    (*(noa)).duration = (((*(noa)).duration).wrapping_mul((((1024 as i32)) as u32)));
    (*(noa)).interval = (((*(noa)).interval).wrapping_mul((((1024 as i32)) as u32)));
    (*(noa)).opp_ps = (0 as u32);
    (*(noa)).ct_window = (0 as u32);
    if (((*(noa)).count) == ((((1 as i32)) as u32))) {
        if (((*(noa)).duration) > ((*(noa)).interval)) {
            (*(noa)).duration = (*(noa)).interval;
        }
        (*(noa)).duration = (0 as u32);
        (*(noa)).single_noa_duration = (*(noa)).duration;
        (*(noa)).ps_selection = (((4 as i32)) as u32);
    } else {
        if ((((*(noa)).count) != 0) && ((((*(noa)).duration) >= ((*(noa)).interval)))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Duration should be less than interval\0".as_ptr()) as *const u8), ((b"hdd_set_p2p_noa_fill_params\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        (*(noa)).single_noa_duration = (0 as u32);
        (*(noa)).ps_selection = (((2 as i32)) as u32);
    }
    (*(noa)).vdev_id = (((*((*(adapter)).deflink)).vdev_id) as u32);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"P2P_PS_ATTR:opp ps %d ct window %d count %d interval %d duration %d start %d single noa duration %d ps selection %x\0".as_ptr()) as *const u8), (*(noa)).opp_ps, (*(noa)).ct_window, (*(noa)).count, (*(noa)).interval, (*(noa)).duration, (*(noa)).start, (*(noa)).single_noa_duration, (*(noa)).ps_selection);
    return (0 as i32);
}

// source line 725
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_set_p2p_opps(mut dev: *mut net_device, mut command: *mut u8) -> i32 {
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    let mut noa: p2p_ps_config = { let mut __init: p2p_ps_config = core::mem::zeroed();
__init.vdev_id = (0 as u32);
__init };
    let mut param: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut legacy_ps: i32 = 0 as i32;
    let mut opp_ps: i32 = 0 as i32;
    let mut ctwindow: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    param = strnchr(((command) as *const u8), strlen(((command) as *const u8)), (32 as i32));
    if (!(!(param).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: strnchr failed to find delimiter\0".as_ptr()) as *const u8), ((b"hdd_set_p2p_opps\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    { let __old = param; let __nv = (__old).wrapping_offset(1); param = __nv; __old };
    ret = sscanf(((param) as *const u8), ((b"%d %d %d\0".as_ptr()) as *const u8), (((&raw mut (legacy_ps))) as *mut i32), (((&raw mut (opp_ps))) as *mut i32), (((&raw mut (ctwindow))) as *mut i32));
    if ((ret) != ((3 as i32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: P2P_SET GO PS: fail to read params, ret=%d\0".as_ptr()) as *const u8), ((b"hdd_set_p2p_opps\0".as_ptr()) as *const u8), ret);
        return ((22 as i32)).wrapping_neg();
    }
    if ((((((opp_ps) != (((1 as i32)).wrapping_neg()))) && (((opp_ps) != ((0 as i32)))))) && (((opp_ps) != ((1 as i32))))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid opp_ps value:%d\0".as_ptr()) as *const u8), ((b"hdd_set_p2p_opps\0".as_ptr()) as *const u8), opp_ps);
        return ((22 as i32)).wrapping_neg();
    }
    if ((((((ctwindow) != (((1 as i32)).wrapping_neg()))) && (((ctwindow) != ((0 as i32)))))) && ((!(((((ctwindow) >= ((10 as i32)))) && (((ctwindow) <= ((127 as i32))))))))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid CT window value:%d\0".as_ptr()) as *const u8), ((b"hdd_set_p2p_opps\0".as_ptr()) as *const u8), ctwindow);
        return ((22 as i32)).wrapping_neg();
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"P2P_SET GO PS: legacy_ps=%d opp_ps=%d ctwindow=%d\0".as_ptr()) as *const u8), legacy_ps, opp_ps, ctwindow);
    if ((ctwindow) != (((1 as i32)).wrapping_neg())) {
        (*(adapter)).ctw = ((ctwindow) as u32);
    }
    if ((opp_ps) != (((1 as i32)).wrapping_neg())) {
        (*(adapter)).ops = ((opp_ps) as u8);
        (noa).opp_ps = (((*(adapter)).ops) as u32);
        (noa).ct_window = (*(adapter)).ctw;
        (noa).duration = (0 as u32);
        (noa).single_noa_duration = (0 as u32);
        (noa).interval = (0 as u32);
        (noa).count = (0 as u32);
        (noa).ps_selection = (((1 as i32)) as u32);
        (noa).vdev_id = (((*((*(adapter)).deflink)).vdev_id) as u32);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"P2P_PS_ATTR: opp ps %d ct window %d duration %d interval %d count %d single noa duration %d ps selection %x\0".as_ptr()) as *const u8), (noa).opp_ps, (noa).ct_window, (noa).duration, (noa).interval, (noa).count, (noa).single_noa_duration, (noa).ps_selection);
        wlan_hdd_set_power_save(adapter, (((&raw mut (noa))) as *mut p2p_ps_config));
    }
    return (0 as i32);
}

// source line 818
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_set_p2p_ps(mut dev: *mut net_device, mut msgData: *mut core::ffi::c_void) -> i32 {
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    let mut noa: p2p_ps_config = { let mut __init: p2p_ps_config = core::mem::zeroed();
__init.vdev_id = (0 as u32);
__init };
    let mut pappnoa: *mut p2p_app_set_ps = ((msgData) as *mut p2p_app_set_ps);
    (noa).opp_ps = (((*(pappnoa)).opp_ps) as u32);
    (noa).ct_window = (*(pappnoa)).ct_window;
    (noa).duration = (*(pappnoa)).duration;
    (noa).interval = (*(pappnoa)).interval;
    (noa).count = (((*(pappnoa)).count) as u32);
    (noa).single_noa_duration = (*(pappnoa)).single_noa_duration;
    (noa).ps_selection = (((*(pappnoa)).ps_selection) as u32);
    (noa).vdev_id = (((*((*(adapter)).deflink)).vdev_id) as u32);
    return wlan_hdd_set_power_save(adapter, (((&raw mut (noa))) as *mut p2p_ps_config));
}

// source line 836
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_allow_new_intf(mut hdd_ctx: *mut hdd_context, mut mode: u32) -> bool {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut next_adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut num_active_adapter: u8 = (0 as u8);
    if ((mode) != ((((1 as i32)) as u32))) {
        return ((1 as i32)) != 0;
    }
    {
        { { { { { qdf_spin_lock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock), ((b"hdd_allow_new_intf\0".as_ptr()) as *const u8)); hdd_get_front_adapter_no_lock(hdd_ctx, (((&raw mut (adapter))) as *mut *mut hdd_adapter)) }; (if !(adapter).is_null() { { hdd_adapter_dev_hold_debug(adapter, (((63 as i32)) as u32)); } } else { { (0 as i32); } }) }; hdd_get_next_adapter_no_lock(hdd_ctx, adapter, (((&raw mut (next_adapter))) as *mut *mut hdd_adapter)) }; (if !(next_adapter).is_null() { { hdd_adapter_dev_hold_debug(next_adapter, (((63 as i32)) as u32)); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock)) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { { { { qdf_spin_lock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock), ((b"hdd_allow_new_intf\0".as_ptr()) as *const u8)); { let __v: *mut hdd_adapter = next_adapter; adapter = __v; __v } }; hdd_get_next_adapter_no_lock(hdd_ctx, adapter, (((&raw mut (next_adapter))) as *mut *mut hdd_adapter)) }; hdd_validate_next_adapter((((&raw mut (adapter))) as *mut *mut hdd_adapter), (((&raw mut (next_adapter))) as *mut *mut hdd_adapter), (((63 as i32)) as u32)) }; (if !(next_adapter).is_null() { { hdd_adapter_dev_hold_debug(next_adapter, (((63 as i32)) as u32)); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock)) }; }
            if !((!((!(!(adapter).is_null()))))) { break '__kf_loop_1; }
            if (((((hdd_is_interface_up(adapter)) as i32)) != 0) && ((((*(adapter)).device_mode) == (mode)))) {
                { let __old = num_active_adapter; let __nv = (__old).wrapping_add(1); num_active_adapter = __nv; __old };
            }
            hdd_adapter_dev_put_debug(adapter, (((63 as i32)) as u32));
        }
    }
    if ((((num_active_adapter) as i32)) >= ((2 as i32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sap max allowed intf %d, curr %d\0".as_ptr()) as *const u8), ((b"hdd_allow_new_intf\0".as_ptr()) as *const u8), (2 as i32), ((num_active_adapter) as i32));
    }
    return ((((num_active_adapter) as i32)) < ((2 as i32)));
}

// source line 875
unsafe extern "C" fn __wlan_hdd_add_virtual_intf(mut wiphy: *mut wiphy, mut name: *const u8, mut name_assign_type: u8, mut r#type: u32, mut flags: *mut u32, mut params: *mut vif_params) -> *mut wireless_dev {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut p2p_dev_addr_admin: bool = false;
    let mut mode: u32 = 0 as u32;
    let mut status: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut ret: i32 = 0 as i32;
    let mut create_params: hdd_adapter_create_param = core::mem::zeroed::<hdd_adapter_create_param>();
    let mut device_address: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut is_rx_mon: bool = false;
    let mut p2p_device_address: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    '__lbl_close_adapter: {
        hdd_ctx = ((wiphy_priv(wiphy)) as *mut hdd_context);
        adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
        p2p_dev_addr_admin = ((0 as i32)) != 0;
        create_params = { let mut __init: hdd_adapter_create_param = core::mem::zeroed();
hdd_adapter_create_param::__bf_set_only_wdev_register(&raw mut __init, (0 as u32));
__init };
        device_address = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        if ((hdd_get_conparam()) == ((((5 as i32)) as u32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_add_virtual_intf\0".as_ptr()) as *const u8));
            return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut wireless_dev);
        }
        if ((cds_get_conparam()) == ((((4 as i32)) as u32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Concurrency not allowed with standalone monitor mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_add_virtual_intf\0".as_ptr()) as *const u8));
            return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut wireless_dev);
        }
        ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_add_virtual_intf\0".as_ptr()) as *const u8));
        if (ret) != 0 {
            return ((__kforge_err_ptr((((ret) as i64)) as i64)) as *mut wireless_dev);
        }
        status = hdd_nl_to_qdf_iface_type(r#type, (((&raw mut (mode))) as *mut u32));
        if (((0 as u32)) != (status)) {
            return ((__kforge_err_ptr((((qdf_status_to_os_return(status)) as i64)) as i64)) as *mut wireless_dev);
        }
        if ((((((mode) == ((((6 as i32)) as u32)))) && ((!(((((((16 as i32)) as u32)) & ((*(flags))))) != 0))))) && ((!(os_if_lpc_mon_intf_creation_allowed((*(hdd_ctx)).psoc))))) {
            return ((__kforge_err_ptr((((((95 as i32)).wrapping_neg()) as i64)) as i64)) as *mut wireless_dev);
        }
        wlan_hdd_lpc_handle_concurrency(hdd_ctx, ((1 as i32)) != 0);
        if (((((policy_mgr_is_sta_mon_concurrency((*(hdd_ctx)).psoc)) as i32)) != 0) && ((!(hdd_lpc_is_work_scheduled(hdd_ctx))))) {
            return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut wireless_dev);
        }
        if wlan_hdd_is_mon_concurrency() {
            return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut wireless_dev);
        }
        if (!(hdd_allow_new_intf(hdd_ctx, mode))) {
            return ((__kforge_err_ptr((((((95 as i32)).wrapping_neg()) as i64)) as i64)) as *mut wireless_dev);
        }
        qdf_mtrace((((51 as i32)) as u32), (((51 as i32)) as u32), (((23 as i32)) as u16), (((255 as i32)) as u8), r#type);
        match ((mode) as i128) {
            1 | 3 | 2 | 0 | 6 => '__kf_sw_1: {
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                mode = (0 as u32);
                break '__kf_sw_1;
            },
        }
        hdd_adapter_create_param::__bf_set_is_add_virtual_iface((((&raw mut (create_params))) as *mut hdd_adapter_create_param), (((1 as i32)) as u32));
        adapter = hdd_get_adapter(hdd_ctx, (0 as u32));
        if ((!(adapter).is_null()) && ((!((__wlan_hdd_validate_vdev_id((*((*(adapter)).deflink)).vdev_id, ((b"__wlan_hdd_add_virtual_intf\0".as_ptr()) as *const u8))) != 0)))) {
            vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((83 as i32)) as u32), ((b"__wlan_hdd_add_virtual_intf\0".as_ptr()) as *const u8));
            if !(vdev).is_null() {
                if ((ucfg_scan_get_vdev_status(vdev)) != ((0 as u32))) {
                    wlan_abort_scan((*(hdd_ctx)).pdev, (4294967295 as u32), (((*((*(adapter)).deflink)).vdev_id) as u32), (4294967295 as u32), ((0 as i32)) != 0);
                }
                __hdd_objmgr_put_vdev_by_user(vdev, (((83 as i32)) as u32), ((b"__wlan_hdd_add_virtual_intf\0".as_ptr()) as *const u8));
            } else {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev is NULL\0".as_ptr()) as *const u8), ((b"__wlan_hdd_add_virtual_intf\0".as_ptr()) as *const u8));
            }
        }
        adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
        if ((r#type) == ((((6 as i32)) as u32))) {
            is_rx_mon = ((((((16 as i32)) as u32)) & ((*(flags))))) != 0;
            if (((((((((ucfg_dp_is_local_pkt_capture_enabled((*(hdd_ctx)).psoc)) as i32)) != 0) && ((!(is_rx_mon))))) || ((((((ucfg_mlme_is_sta_mon_conc_supported((*(hdd_ctx)).psoc)) as i32)) != 0) && ((((is_rx_mon) as i32)) != 0))))) || (((ucfg_pkt_capture_get_mode((*(hdd_ctx)).psoc)) != ((0 as u32))))) {
                ret = wlan_hdd_add_monitor_check(hdd_ctx, (((&raw mut (adapter))) as *mut *mut hdd_adapter), name, ((1 as i32)) != 0, name_assign_type, is_rx_mon);
                if (ret) != 0 {
                    return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut wireless_dev);
                }
                ucfg_dp_set_mon_conf_flags((*(hdd_ctx)).psoc, (*(flags)));
                if !(adapter).is_null() {
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
                    return (*((*(adapter)).dev)).ieee80211_ptr;
                }
            } else {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Adding monitor interface not supported\0".as_ptr()) as *const u8), ((b"__wlan_hdd_add_virtual_intf\0".as_ptr()) as *const u8));
                return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut wireless_dev);
            }
        }
        adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
        cfg_p2p_get_device_addr_admin((*(hdd_ctx)).psoc, (((&raw mut (p2p_dev_addr_admin))) as *mut bool));
        if (((((p2p_dev_addr_admin) as i32)) != 0) && (((((mode) == ((((3 as i32)) as u32)))) || (((mode) == ((((2 as i32)) as u32))))))) {
            p2p_device_address = (*(hdd_ctx)).p2p_device_address;
            { let __lp = ((((((&raw mut (p2p_device_address).bytes)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old ^ ((((128 as i32)) as u8))); *__lp = __nv; __nv };
            adapter = hdd_open_adapter(hdd_ctx, ((mode) as u8), name, (((&raw mut (p2p_device_address).bytes)) as *mut u8), name_assign_type, ((1 as i32)) != 0, (((&raw mut (create_params))) as *mut hdd_adapter_create_param));
        } else {
            if ((!(strnstr(name, ((b"p2p\0".as_ptr()) as *const u8), (((3 as i32)) as u64))).is_null()) && (((mode) == ((0 as u32))))) {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"change mode to p2p device\0".as_ptr()) as *const u8));
                mode = (((7 as i32)) as u32);
            }
            device_address = wlan_hdd_get_intf_addr(hdd_ctx, mode);
            if (!(!(device_address).is_null())) {
                return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut wireless_dev);
            }
            adapter = hdd_open_adapter(hdd_ctx, ((mode) as u8), name, device_address, name_assign_type, ((1 as i32)) != 0, (((&raw mut (create_params))) as *mut hdd_adapter_create_param));
            if (!(!(adapter).is_null())) {
                wlan_hdd_release_intf_addr(hdd_ctx, device_address);
            }
        }
        if (!(!(adapter).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hdd_open_adapter failed with iftype %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_add_virtual_intf\0".as_ptr()) as *const u8), r#type);
            return ((__kforge_err_ptr((((((28 as i32)).wrapping_neg()) as i64)) as i64)) as *mut wireless_dev);
        }
        (*(adapter)).delete_in_progress = ((0 as i32)) != 0;
        ret = hdd_trigger_psoc_idle_restart(hdd_ctx);
        if (ret) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to start the wlan_modules\0".as_ptr()) as *const u8), ((b"__wlan_hdd_add_virtual_intf\0".as_ptr()) as *const u8));
            break '__lbl_close_adapter;
        }
        vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((97 as i32)) as u32), ((b"__wlan_hdd_add_virtual_intf\0".as_ptr()) as *const u8));
        if !(vdev).is_null() {
            ucfg_dp_try_send_rps_ind(vdev);
            __hdd_objmgr_put_vdev_by_user(vdev, (((97 as i32)) as u32), ((b"__wlan_hdd_add_virtual_intf\0".as_ptr()) as *const u8));
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
        return (*((*(adapter)).dev)).ieee80211_ptr;
    } // label: close_adapter
    if !(device_address).is_null() {
        wlan_hdd_release_intf_addr(hdd_ctx, device_address);
    }
    hdd_close_adapter(hdd_ctx, adapter, ((1 as i32)) != 0);
    return ((__kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64)) as *mut wireless_dev);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut wireless_dev)
}

// source line 1066
unsafe extern "C" fn _wlan_hdd_add_virtual_intf(mut wiphy: *mut wiphy, mut name: *const u8, mut name_assign_type: u8, mut r#type: u32, mut flags: *mut u32, mut params: *mut vif_params) -> *mut wireless_dev {
    let mut wdev: *mut wireless_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wireless_dev);
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut errno: i32 = 0 as i32;
    '__lbl_destroy_sync: {
        errno = __osif_vdev_sync_create_and_trans(wiphy_dev(wiphy), (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"_wlan_hdd_add_virtual_intf\0".as_ptr()) as *const u8));
        if (errno) != 0 {
            return ((__kforge_err_ptr((((errno) as i64)) as i64)) as *mut wireless_dev);
        }
        wdev = __wlan_hdd_add_virtual_intf(wiphy, name, name_assign_type, r#type, flags, params);
        if IS_ERR_OR_NULL(((wdev) as *const core::ffi::c_void)) {
            break '__lbl_destroy_sync;
        }
        osif_vdev_sync_register((*(wdev)).netdev, vdev_sync);
        osif_vdev_sync_trans_stop(vdev_sync);
        return wdev;
    } // label: destroy_sync
    osif_vdev_sync_trans_stop(vdev_sync);
    osif_vdev_sync_destroy(vdev_sync);
    return wdev;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut wireless_dev)
}

// source line 1100
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_add_virtual_intf(mut wiphy: *mut wiphy, mut name: *const u8, mut name_assign_type: u8, mut r#type: u32, mut params: *mut vif_params) -> *mut wireless_dev {
    return _wlan_hdd_add_virtual_intf(wiphy, name, name_assign_type, r#type, (((&raw mut (*(params)).flags)) as *mut u32), params);
}

// source line 1160
#[inline(always)]
unsafe extern "C" fn hdd_deinit_mlo_interfaces(mut hdd_ctx: *mut hdd_context, mut adapter: *mut hdd_adapter, mut rtnl_held: bool) {
}

// source line 1167
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_clean_up_interface(mut hdd_ctx: *mut hdd_context, mut adapter: *mut hdd_adapter) {
    wlan_hdd_release_intf_addr(hdd_ctx, (((&raw mut ((*(adapter)).mac_addr).bytes)) as *mut u8));
    hdd_stop_adapter(hdd_ctx, adapter);
    if (hdd_mlo_adapter_info::__bf_get_is_ml_adapter((((&raw mut (*(adapter)).mlo_adapter_info)) as *const hdd_mlo_adapter_info))) != 0 {
        hdd_deinit_mlo_interfaces(hdd_ctx, adapter, ((1 as i32)) != 0);
        hdd_wlan_unregister_mlo_interfaces(adapter, ((1 as i32)) != 0);
    }
    hdd_deinit_adapter(hdd_ctx, adapter, ((1 as i32)) != 0);
    hdd_close_adapter(hdd_ctx, adapter, ((1 as i32)) != 0);
}

// source line 1181
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __wlan_hdd_del_virtual_intf(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev) -> i32 {
    let mut dev: *mut net_device = (*(wdev)).netdev;
    let mut hdd_ctx: *mut hdd_context = ((wiphy_priv(wiphy)) as *mut hdd_context);
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    let mut errno: i32 = 0 as i32;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_del_virtual_intf\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    clear_bit((((2 as i32)) as i64), (((((&raw mut (*((*(adapter)).deflink)).link_flags)) as *mut u64)) as *mut u64));
    qdf_mtrace((((51 as i32)) as u32), (((51 as i32)) as u32), (((24 as i32)) as u16), (*((*(adapter)).deflink)).vdev_id, (*(adapter)).device_mode);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"Device_mode %s(%d)\0".as_ptr()) as *const u8), qdf_opmode_str((*(adapter)).device_mode), (*(adapter)).device_mode);
    errno = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_del_virtual_intf\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = hdd_trigger_psoc_idle_restart(hdd_ctx);
    if (errno) != 0 {
        return errno;
    }
    if wlan_hdd_is_session_type_monitor((((*(adapter)).device_mode) as u8)) {
        ucfg_dp_set_mon_conf_flags((*(hdd_ctx)).psoc, (0 as u32));
    }
    if (((((*(adapter)).device_mode) == ((((1 as i32)) as u32)))) && ((((ucfg_pre_cac_is_active((*(hdd_ctx)).psoc)) as i32)) != 0)) {
        ucfg_pre_cac_clean_up((*(hdd_ctx)).psoc);
        hdd_clean_up_interface(hdd_ctx, adapter);
    } else {
        if (((((wlan_hdd_is_session_type_monitor((((*(adapter)).device_mode) as u8))) as i32)) != 0) && (((ucfg_pkt_capture_get_mode((*(hdd_ctx)).psoc)) != ((0 as u32))))) {
            wlan_hdd_del_monitor(hdd_ctx, adapter, ((1 as i32)) != 0);
        } else {
            hdd_clean_up_interface(hdd_ctx, adapter);
        }
    }
    if (!(hdd_is_any_interface_open(hdd_ctx))) {
        hdd_psoc_idle_timer_start(hdd_ctx);
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 1240
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_del_virtual_intf(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev) -> i32 {
    let mut errno: i32 = 0 as i32;
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut adapter: *mut hdd_adapter = ((netdev_priv((((*(wdev)).netdev) as *const net_device))) as *mut hdd_adapter);
    (*(adapter)).delete_in_progress = ((1 as i32)) != 0;
    errno = __osif_vdev_sync_trans_start_wait((*(wdev)).netdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_del_virtual_intf\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    osif_vdev_sync_unregister((*(wdev)).netdev);
    osif_vdev_sync_wait_for_ops(vdev_sync);
    (*(adapter)).is_virtual_iface = ((1 as i32)) != 0;
    errno = __wlan_hdd_del_virtual_intf(wiphy, wdev);
    osif_vdev_sync_trans_stop(vdev_sync);
    osif_vdev_sync_destroy(vdev_sync);
    return errno;
}

// source line 1271
#[inline(always)]
unsafe extern "C" fn hdd_is_qos_action_frame(mut pb_frames: *mut u8, mut frame_len: u32) -> bool {
    if ((frame_len) <= ((((25 as i32)) as u32))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Not a QOS frame len: %d\0".as_ptr()) as *const u8), frame_len);
        return ((0 as i32)) != 0;
    }
    return (((((((*(pb_frames).wrapping_offset(((24 as i32)) as isize))) as i32)) == ((1 as i32)))) && ((((((*(pb_frames).wrapping_offset(((25 as i32)) as isize))) as i32)) == ((4 as i32)))));
}

// source line 1298
unsafe extern "C" fn wlan_hdd_set_rxmgmt_external_auth_flag(mut nl80211_flag: *mut u32) {
}

// source line 1312
unsafe extern "C" fn wlan_hdd_cfg80211_convert_rxmgmt_flags(mut flag: u32, mut nl80211_flag: *mut u32) {
    if (((flag) & ((((2 as i32)) as u32)))) != 0 {
        wlan_hdd_set_rxmgmt_external_auth_flag(nl80211_flag);
    }
}

// source line 1338
#[inline(always)]
unsafe extern "C" fn wlan_cfg80211_rx_mgmt_ext(mut wdev: *mut wireless_dev, mut link_info: *mut wlan_hdd_link_info, mut rx_freq: u32, mut rx_rssi: i8, mut pb_frames: *mut u8, mut frm_len: u32, mut nl80211_flag: u32) {
    let mut info: cfg80211_rx_info = core::mem::zeroed::<cfg80211_rx_info>();
    let mut hdd_ctx: *mut hdd_context = (*((*(link_info)).adapter)).hdd_ctx;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    (info).freq = ((((rx_freq).wrapping_mul((((1000 as i32)) as u32)))) as i32);
    (info).sig_dbm = ((((rx_rssi) as i32)).wrapping_mul((100 as i32)));
    (info).buf = ((pb_frames) as *const u8);
    (info).len = ((frm_len) as u64);
    (info).flags = (((((1 as i32)) as u32)) | (nl80211_flag));
    vdev = wlan_objmgr_get_vdev_by_id_from_psoc((*(hdd_ctx)).psoc, (*(link_info)).vdev_id, (((6 as i32)) as u32));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev(%u) is NULL\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_rx_mgmt_ext\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32));
        return;
    }
    if wlan_vdev_mlme_is_mlo_ap(vdev) {
        (info).have_link_id = ((1 as i32)) != 0;
        (info).link_id = wlan_vdev_get_link_id((*(link_info)).vdev);
    }
    cfg80211_rx_mgmt_ext(wdev, (((&raw mut (info))) as *mut cfg80211_rx_info));
    wlan_objmgr_vdev_release_ref(vdev, (((6 as i32)) as u32));
}

// source line 1382
unsafe extern "C" fn hdd_compare_nan_address(mut hdd_ctx: *mut hdd_context, mut dest_addr: *mut u8) -> bool {
    let mut nan_addr: *mut qdf_mac_addr = ucfg_nan_get_fw_addr((*(hdd_ctx)).psoc);
    if (!(!(nan_addr).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NAN addr is null\0".as_ptr()) as *const u8), ((b"hdd_compare_nan_address\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if (!((qdf_mem_cmp(((dest_addr) as *const core::ffi::c_void), (((((&raw mut (*(nan_addr)).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1413
#[inline(always)]
unsafe extern "C" fn hdd_get_usd_adapter(mut hdd_ctx: *mut hdd_context) -> *mut hdd_adapter {
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
}

// source line 1434
unsafe extern "C" fn hdd_find_adapter_for_nan_oui_frames(mut hdd_ctx: *mut hdd_context, mut frm_len: u32, mut pb_frames: *mut u8, mut sub_type: u8) -> *mut hdd_adapter {
    let mut action_hdr: *mut action_frm_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut action_frm_hdr);
    let mut vendor_specific: *mut sSirMacVendorSpecificPublicActionFrameHdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sSirMacVendorSpecificPublicActionFrameHdr);
    let mut dest_addr: *mut u8 = ((((pb_frames).wrapping_offset(((4 as i32)) as isize))) as *mut u8);
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    if ((((((sub_type) as i32)) != ((13 as i32)))) || (((((frm_len) as u64)) < ((32 as u64))))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    }
    action_hdr = (((pb_frames).wrapping_offset(((24u64)) as isize)) as *mut action_frm_hdr);
    vendor_specific = ((action_hdr) as *mut sSirMacVendorSpecificPublicActionFrameHdr);
    if (!(is_nan_oui((((((&raw mut (*(vendor_specific)).Oui)) as *mut u8)) as *const u8)))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    }
    if (!((qdf_mem_cmp(((dest_addr) as *const core::ffi::c_void), ((b"Qo\xef\xbf\xbd\x02\0".as_ptr()) as *const core::ffi::c_void), (((4 as i32)) as u64))) != 0)) {
        adapter = hdd_get_usd_adapter(hdd_ctx);
        if (!(!(adapter).is_null())) {
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"USD adapter found for dest_addr:%pM\0".as_ptr()) as *const u8), dest_addr);
        return adapter;
    } else {
        if hdd_compare_nan_address(hdd_ctx, dest_addr) {
            adapter = hdd_get_adapter(hdd_ctx, (((16 as i32)) as u32));
            if (!(!(adapter).is_null())) {
                return (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
            }
            __qdf_trace_noop((((51 as i32)) as u32), ((b"USD adapter found for dest_addr:%pM\0".as_ptr()) as *const u8), dest_addr);
            return adapter;
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
}

// source line 1479
unsafe extern "C" fn __hdd_indicate_mgmt_frame_to_user(mut link_info: *mut wlan_hdd_link_info, mut frm_len: u32, mut pb_frames: *mut u8, mut frame_type: u8, mut rx_freq: u32, mut rx_rssi: i8, mut rx_flags: u32) {
    let mut r#type: u8 = 0 as u8;
    let mut sub_type: u8 = 0 as u8;
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut dest_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut auth_algo: u16 = 0 as u16;
    let mut nl80211_flag: u32 = 0 as u32;
    let mut is_pasn_auth_frame: bool = false;
    let mut assoc_adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut eht_capab: bool = false;
    let mut ap_ctx: *mut hdd_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_ap_ctx);
    let mut curr_adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut next_adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut dbgid: u32 = 0 as u32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                r#type = (0 as u8);
                sub_type = (0 as u8);
                dest_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                nl80211_flag = (0 as u32);
                is_pasn_auth_frame = ((0 as i32)) != 0;
                adapter = (*(link_info)).adapter;
                curr_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
                next_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
                dbgid = (((66 as i32)) as u32);
                if (!(!(adapter).is_null())) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: adapter is NULL for frame %d len %d rx freq %d\0".as_ptr()) as *const u8), ((b"__hdd_indicate_mgmt_frame_to_user\0".as_ptr()) as *const u8), ((frame_type) as i32), frm_len, rx_freq);
                    return;
                }
                hdd_ctx = (*(adapter)).hdd_ctx;
                if (!((frm_len) != 0)) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Frame Length is ZERO, for frame %d rx freq %d\0".as_ptr()) as *const u8), ((b"__hdd_indicate_mgmt_frame_to_user\0".as_ptr()) as *const u8), ((frame_type) as i32), rx_freq);
                    return;
                }
                if (!(!(pb_frames).is_null())) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pbFrames is NULL  for frame %d len %d rx freq %d\0".as_ptr()) as *const u8), ((b"__hdd_indicate_mgmt_frame_to_user\0".as_ptr()) as *const u8), ((frame_type) as i32), frm_len, rx_freq);
                    return;
                }
                r#type = (((((((((*(pb_frames).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((15 as i32)))) >> (((2 as i32)) as u32))) as u8);
                sub_type = (((((((((*(pb_frames).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((240 as i32)))) >> (((4 as i32)) as u32))) as u8);
                if ((((((((r#type) as i32)) == ((0 as i32)))) && (((((sub_type) as i32)) == ((11 as i32)))))) && (((((frm_len) as u64)) > ((26 as u64))))) {
                    auth_algo = (*((((pb_frames).wrapping_offset(((24u64)) as isize)) as *mut u16)));
                    if ((((auth_algo) as i32)) == ((7 as i32))) {
                        is_pasn_auth_frame = ((1 as i32)) != 0;
                    } else {
                        if ((((((auth_algo) as i32)) == ((2 as i32)))) && ((((((*(adapter)).device_mode) == ((((1 as i32)) as u32)))) || ((((*(adapter)).device_mode) == ((((3 as i32)) as u32))))))) {
                            ap_ctx = (((&raw mut ((*(link_info)).session).ap)) as *mut hdd_ap_ctx);
                            (*(ap_ctx)).during_auth_offload = ((1 as i32)) != 0;
                        }
                    }
                }
                dest_addr = ((((pb_frames).wrapping_offset(((4 as i32)) as isize))) as *mut u8);
                if ((((((((((r#type) as i32)) == ((0 as i32)))) && (((((sub_type) as i32)) != ((4 as i32)))))) && ((!(is_pasn_auth_frame))))) && ((!(qdf_is_macaddr_broadcast(((((dest_addr) as *mut qdf_mac_addr)) as *const qdf_mac_addr)))))) {
                    adapter = hdd_get_adapter_by_macaddr(hdd_ctx, dest_addr);
                    if !(adapter).is_null() {
                        __kforge_lbl = 1; continue '__kforge_sm;
                    }
                    adapter = hdd_get_adapter_by_rand_macaddr(hdd_ctx, dest_addr);
                    if !(adapter).is_null() {
                        __kforge_lbl = 1; continue '__kforge_sm;
                    }
                    adapter = hdd_find_adapter_for_nan_oui_frames(hdd_ctx, frm_len, pb_frames, sub_type);
                    if !(adapter).is_null() {
                        __kforge_lbl = 1; continue '__kforge_sm;
                    }
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No adapter found for type %d subtype %d len %d freq %d, dest addr: %pM\0".as_ptr()) as *const u8), ((b"__hdd_indicate_mgmt_frame_to_user\0".as_ptr()) as *const u8), ((frame_type) as i32), ((sub_type) as i32), frm_len, rx_freq, dest_addr);
                    adapter = hdd_get_adapter(hdd_ctx, (((8 as i32)) as u32));
                    if (!(!(adapter).is_null())) {
                        return;
                    }
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: check_adapter
            1 => {
                { { { { { qdf_spin_lock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock), ((b"__hdd_indicate_mgmt_frame_to_user\0".as_ptr()) as *const u8)); hdd_get_front_adapter_no_lock(hdd_ctx, (((&raw mut (curr_adapter))) as *mut *mut hdd_adapter)) }; (if !(curr_adapter).is_null() { { hdd_adapter_dev_hold_debug(curr_adapter, dbgid); } } else { { (0 as i32); } }) }; hdd_get_next_adapter_no_lock(hdd_ctx, curr_adapter, (((&raw mut (next_adapter))) as *mut *mut hdd_adapter)) }; (if !(next_adapter).is_null() { { hdd_adapter_dev_hold_debug(next_adapter, dbgid); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock)) };
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: __kf_fcond_0
            2 => {
                if (!((!((!(!(curr_adapter).is_null())))))) {
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                if ((curr_adapter) != (adapter)) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                if (!(!((*(adapter)).dev).is_null())) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: adapter->dev is NULL\0".as_ptr()) as *const u8), ((b"__hdd_indicate_mgmt_frame_to_user\0".as_ptr()) as *const u8));
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                if (((((if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((0 as i32))) { (1464615246 as i32) } else { (if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((0 as i32))) { (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32)) } else { (if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((0 as i32))) { (((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32)))) } else { (((((((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32))) }) }) })) as u32)) != ((*(adapter)).magic)) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: adapter has invalid magic\0".as_ptr()) as *const u8), ((b"__hdd_indicate_mgmt_frame_to_user\0".as_ptr()) as *const u8));
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                if hdd_is_qos_action_frame(pb_frames, frm_len) {
                    sme_update_dsc_pto_up_mapping((*(hdd_ctx)).mac_handle, (((&raw mut (*(adapter)).dscp_to_up_map)) as *mut u32), (*((*(adapter)).deflink)).vdev_id);
                }
                assoc_adapter = adapter;
                ucfg_psoc_mlme_get_11be_capab((*(hdd_ctx)).psoc, (((&raw mut (eht_capab))) as *mut bool));
                __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev %d (if_idx %d): Indicate Frame type %d len %d freq %d over NL80211\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32), (*((*(assoc_adapter)).dev)).ifindex, ((frame_type) as i32), frm_len, rx_freq);
                wlan_hdd_cfg80211_convert_rxmgmt_flags(rx_flags, (((&raw mut (nl80211_flag))) as *mut u32));
                wlan_cfg80211_rx_mgmt_ext((*((*(assoc_adapter)).dev)).ieee80211_ptr, link_info, rx_freq, rx_rssi, pb_frames, frm_len, nl80211_flag);
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: next_adapt
            3 => {
                hdd_adapter_dev_put_debug(curr_adapter, dbgid);
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_fstep_0
            4 => {
                { { { { { qdf_spin_lock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock), ((b"__hdd_indicate_mgmt_frame_to_user\0".as_ptr()) as *const u8)); { let __v: *mut hdd_adapter = next_adapter; curr_adapter = __v; __v } }; hdd_get_next_adapter_no_lock(hdd_ctx, curr_adapter, (((&raw mut (next_adapter))) as *mut *mut hdd_adapter)) }; hdd_validate_next_adapter((((&raw mut (curr_adapter))) as *mut *mut hdd_adapter), (((&raw mut (next_adapter))) as *mut *mut hdd_adapter), dbgid) }; (if !(next_adapter).is_null() { { hdd_adapter_dev_hold_debug(next_adapter, dbgid); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut (*(hdd_ctx)).hdd_adapter_lock)) as *mut qdf_spinlock)) };
                __kforge_lbl = 2; continue '__kforge_sm;
                __kforge_lbl = 5;
                continue '__kforge_sm;
            }
            // label: __kf_fend_0
            5 => {
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 1643
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_indicate_mgmt_frame_to_user(mut link_info: *mut wlan_hdd_link_info, mut frm_len: u32, mut pb_frames: *mut u8, mut frame_type: u8, mut rx_freq: u32, mut rx_rssi: i8, mut rx_flags: u32) {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut errno: i32 = 0 as i32;
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    if (!(!(link_info).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: link info is null\0".as_ptr()) as *const u8), ((b"hdd_indicate_mgmt_frame_to_user\0".as_ptr()) as *const u8));
        return;
    }
    adapter = (*(link_info)).adapter;
    if (((((if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((0 as i32))) { (1464615246 as i32) } else { (if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((0 as i32))) { (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32)) } else { (if (((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) == ((0 as i32))) { (((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32)))) } else { (((((((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))) | ((((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((*(((b"wcn7750\0".as_ptr()) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32))) }) }) })) as u32)) != ((*(adapter)).magic)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid adapter\0".as_ptr()) as *const u8), ((b"hdd_indicate_mgmt_frame_to_user\0".as_ptr()) as *const u8));
        return;
    }
    errno = __osif_vdev_sync_op_start((*(adapter)).dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"hdd_indicate_mgmt_frame_to_user\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return;
    }
    __hdd_indicate_mgmt_frame_to_user(link_info, frm_len, pb_frames, frame_type, rx_freq, rx_rssi, rx_flags);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"hdd_indicate_mgmt_frame_to_user\0".as_ptr()) as *const u8));
}

// source line 1673
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_set_power_save(mut adapter: *mut hdd_adapter, mut ps_config: *mut p2p_ps_config) -> i32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut status: u32 = 0 as u32;
    if (((!(!(adapter).is_null()))) || ((!(!(ps_config).is_null())))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: null param, adapter:%pK, ps_config:%pK\0".as_ptr()) as *const u8), ((b"wlan_hdd_set_power_save\0".as_ptr()) as *const u8), adapter, ps_config);
        return ((22 as i32)).wrapping_neg();
    }
    hdd_ctx = (*(adapter)).hdd_ctx;
    psoc = (*(hdd_ctx)).psoc;
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"wlan_hdd_set_power_save\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"opp ps:%d, ct window:%d, duration:%d, interval:%d, count:%d start:%d, single noa duration:%d, ps selection:%d, vdev id:%d\0".as_ptr()) as *const u8), (*(ps_config)).opp_ps, (*(ps_config)).ct_window, (*(ps_config)).duration, (*(ps_config)).interval, (*(ps_config)).count, (*(ps_config)).start, (*(ps_config)).single_noa_duration, (*(ps_config)).ps_selection, (*(ps_config)).vdev_id);
    status = ucfg_p2p_set_ps(psoc, ps_config);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"p2p set power save, status:%d\0".as_ptr()) as *const u8), status);
    if ((*(ps_config)).duration) != 0 {
        hdd_send_twt_role_disable_cmd(hdd_ctx, (((3 as i32)) as u32), (*((*(adapter)).deflink)).vdev_id);
    } else {
        hdd_send_twt_requestor_enable_cmd(hdd_ctx, (*((*(adapter)).deflink)).vdev_id);
        hdd_send_twt_responder_enable_cmd(hdd_ctx, (*((*(adapter)).deflink)).vdev_id);
    }
    return qdf_status_to_os_return(status);
}

// source line 1728
unsafe extern "C" fn wlan_hdd_update_mcc_p2p_quota(mut adapter: *mut hdd_adapter, mut is_set: bool) {
    qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Set/reset P2P quota: %d\0".as_ptr()) as *const u8), ((b"wlan_hdd_update_mcc_p2p_quota\0".as_ptr()) as *const u8), ((is_set) as i32));
    if is_set {
        if (((*(adapter)).device_mode) == ((0 as u32))) {
            wlan_hdd_set_mcc_p2p_quota(adapter, (((30 as i32)) as u32));
        } else {
            if (((*(adapter)).device_mode) == ((((3 as i32)) as u32))) {
                wlan_hdd_go_set_mcc_p2p_quota(adapter, (((70 as i32)) as u32));
            } else {
                wlan_hdd_set_mcc_p2p_quota(adapter, (((70 as i32)) as u32));
            }
        }
    } else {
        if (((*(adapter)).device_mode) == ((((3 as i32)) as u32))) {
            wlan_hdd_go_set_mcc_p2p_quota(adapter, (((50 as i32)) as u32));
        } else {
            wlan_hdd_set_mcc_p2p_quota(adapter, (((50 as i32)) as u32));
        }
    }
}

// source line 1754
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_set_mas(mut adapter: *mut hdd_adapter, mut mas_value: u8) -> i32 {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut enable_mcc_adaptive_sch: bool = ((0 as i32)) != 0;
    if (!(!(adapter).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Adapter is NULL\0".as_ptr()) as *const u8), ((b"wlan_hdd_set_mas\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    hdd_ctx = (*(adapter)).hdd_ctx;
    if (!(!(hdd_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HDD context is null\0".as_ptr()) as *const u8), ((b"wlan_hdd_set_mas\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (mas_value) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Miracast is ON. Disable MAS and configure P2P quota\0".as_ptr()) as *const u8), ((b"wlan_hdd_set_mas\0".as_ptr()) as *const u8));
        ucfg_policy_mgr_get_mcc_adaptive_sch((*(hdd_ctx)).psoc, (((&raw mut (enable_mcc_adaptive_sch))) as *mut bool));
        if enable_mcc_adaptive_sch {
            ucfg_policy_mgr_set_dynamic_mcc_adaptive_sch((*(hdd_ctx)).psoc, ((0 as i32)) != 0);
            if (((0 as u32)) != (sme_set_mas((0 as u32)))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to disable MAS\0".as_ptr()) as *const u8), ((b"wlan_hdd_set_mas\0".as_ptr()) as *const u8));
                return ((11 as i32)).wrapping_neg();
            }
        }
        wlan_hdd_update_mcc_p2p_quota(adapter, ((1 as i32)) != 0);
    } else {
        qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Miracast is OFF. Enable MAS and reset P2P quota\0".as_ptr()) as *const u8), ((b"wlan_hdd_set_mas\0".as_ptr()) as *const u8));
        wlan_hdd_update_mcc_p2p_quota(adapter, ((0 as i32)) != 0);
        ucfg_policy_mgr_get_mcc_adaptive_sch((*(hdd_ctx)).psoc, (((&raw mut (enable_mcc_adaptive_sch))) as *mut bool));
        if enable_mcc_adaptive_sch {
            ucfg_policy_mgr_set_dynamic_mcc_adaptive_sch((*(hdd_ctx)).psoc, ((1 as i32)) != 0);
            if (((0 as u32)) != (sme_set_mas((((1 as i32)) as u32)))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to enable MAS\0".as_ptr()) as *const u8), ((b"wlan_hdd_set_mas\0".as_ptr()) as *const u8));
                return ((11 as i32)).wrapping_neg();
            }
        }
    }
    return (0 as i32);
}

// source line 1819
unsafe extern "C" fn set_first_connection_operating_channel(mut hdd_ctx: *mut hdd_context, mut set_value: u32, mut dev_mode: u32) -> u32 {
    let mut operating_channel: u8 = 0 as u8;
    let mut oper_chan_freq: u32 = hdd_get_operating_chan_freq(hdd_ctx, dev_mode);
    if (!((oper_chan_freq) != 0)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:  First adapter operating channel is invalid\0".as_ptr()) as *const u8), ((b"set_first_connection_operating_channel\0".as_ptr()) as *const u8));
        return set_value;
    }
    operating_channel = wlan_reg_freq_to_chan((*(hdd_ctx)).pdev, oper_chan_freq);
    qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: First connection channel No.:%d and quota:%dms\0".as_ptr()) as *const u8), ((b"set_first_connection_operating_channel\0".as_ptr()) as *const u8), ((operating_channel) as i32), set_value);
    set_value = ((set_value) << (((8 as i32)) as u32));
    return ((set_value) | (((operating_channel) as u32)));
}

// source line 1859
unsafe extern "C" fn set_second_connection_operating_channel(mut hdd_ctx: *mut hdd_context, mut set_value: u32, mut vdev_id: u8) -> u32 {
    let mut operating_channel: u8 = wlan_reg_freq_to_chan((*(hdd_ctx)).pdev, policy_mgr_get_mcc_operating_channel((*(hdd_ctx)).psoc, vdev_id));
    if (!((operating_channel) != 0)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Second adapter operating channel is invalid\0".as_ptr()) as *const u8), ((b"set_second_connection_operating_channel\0".as_ptr()) as *const u8));
        return set_value;
    }
    qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Second connection channel No.:%d and quota:%dms\0".as_ptr()) as *const u8), ((b"set_second_connection_operating_channel\0".as_ptr()) as *const u8), ((operating_channel) as i32), set_value);
    set_value = ((set_value) << (((8 as i32)) as u32));
    return ((set_value) | (((operating_channel) as u32)));
}

// source line 1900
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_set_mcc_p2p_quota(mut adapter: *mut hdd_adapter, mut set_value: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut concurrent_state: u32 = 0 as u32;
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut sta_cli_bit_mask: u32 = (((5 as i32)) as u32);
    let mut sta_go_bit_mask: u32 = (((9 as i32)) as u32);
    if (!(!(adapter).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid adapter\0".as_ptr()) as *const u8), ((b"wlan_hdd_set_mcc_p2p_quota\0".as_ptr()) as *const u8));
        return ((14 as i32)).wrapping_neg();
    }
    hdd_ctx = (*(adapter)).hdd_ctx;
    if (!(!(hdd_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HDD context is null\0".as_ptr()) as *const u8), ((b"wlan_hdd_set_mcc_p2p_quota\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    concurrent_state = policy_mgr_get_concurrency_mode((*(hdd_ctx)).psoc);
    if ((((((concurrent_state) & (sta_cli_bit_mask))) == (sta_cli_bit_mask))) || (((((concurrent_state) & (sta_go_bit_mask))) == (sta_go_bit_mask)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: STA & P2P are both enabled\0".as_ptr()) as *const u8), ((b"wlan_hdd_set_mcc_p2p_quota\0".as_ptr()) as *const u8));
        set_value = set_first_connection_operating_channel(hdd_ctx, set_value, (*(adapter)).device_mode);
        set_value = set_second_connection_operating_channel(hdd_ctx, set_value, (*((*(adapter)).deflink)).vdev_id);
        ret = wlan_hdd_send_mcc_vdev_quota(adapter, ((set_value) as i32));
    } else {
        qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: MCC is not active. Exit w/o setting latency\0".as_ptr()) as *const u8), ((b"wlan_hdd_set_mcc_p2p_quota\0".as_ptr()) as *const u8));
    }
    return ret;
}

// source line 1954
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_go_set_mcc_p2p_quota(mut hostapd_adapter: *mut hdd_adapter, mut set_value: u32) -> i32 {
    return wlan_hdd_set_mcc_p2p_quota(hostapd_adapter, set_value);
}

// source line 1960
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_set_mcc_latency(mut adapter: *mut hdd_adapter, mut set_value: i32) {
    let mut concurrent_state: u32 = 0 as u32;
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut sta_cli_bit_mask: u32 = (((5 as i32)) as u32);
    let mut sta_go_bit_mask: u32 = (((9 as i32)) as u32);
    if (!(!(adapter).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid adapter\0".as_ptr()) as *const u8), ((b"wlan_hdd_set_mcc_latency\0".as_ptr()) as *const u8));
        return;
    }
    hdd_ctx = (*(adapter)).hdd_ctx;
    if (!(!(hdd_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HDD context is null\0".as_ptr()) as *const u8), ((b"wlan_hdd_set_mcc_latency\0".as_ptr()) as *const u8));
        return;
    }
    concurrent_state = policy_mgr_get_concurrency_mode((*(hdd_ctx)).psoc);
    if ((((((concurrent_state) & (sta_cli_bit_mask))) == (sta_cli_bit_mask))) || (((((concurrent_state) & (sta_go_bit_mask))) == (sta_go_bit_mask)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: STA & P2P are both enabled\0".as_ptr()) as *const u8), ((b"wlan_hdd_set_mcc_latency\0".as_ptr()) as *const u8));
        set_value = ((set_first_connection_operating_channel(hdd_ctx, ((set_value) as u32), (*(adapter)).device_mode)) as i32);
        wlan_hdd_send_mcc_latency(adapter, set_value);
    } else {
        qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: MCC is not active. Exit w/o setting latency\0".as_ptr()) as *const u8), ((b"wlan_hdd_set_mcc_latency\0".as_ptr()) as *const u8));
    }
}

// source line 2132
unsafe extern "C" fn __wlan_hdd_cfg80211_p2p_parse_noa_params(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut adapter: *mut hdd_adapter = ((netdev_priv((((*(wdev)).netdev) as *const net_device))) as *mut hdd_adapter);
    let mut noa: p2p_ps_config = { let mut __init: p2p_ps_config = core::mem::zeroed();
__init.vdev_id = (0 as u32);
__init };
    if ((((hdd_get_conparam()) == ((((5 as i32)) as u32)))) || (((hdd_get_conparam()) == ((((4 as i32)) as u32))))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM/Monitor mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_p2p_parse_noa_params\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((1 as i32)).wrapping_neg();
    }
    ret = __wlan_hdd_validate_context((*(adapter)).hdd_ctx, ((b"__wlan_hdd_cfg80211_p2p_parse_noa_params\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return ret;
    }
    ret = osif_p2p_noa_cancel(adapter, data, data_len);
    if (((!((ret) != 0))) || (((ret) != (((2 as i32)).wrapping_neg())))) {
        return ret;
    }
    if (((*(adapter)).device_mode) != ((((3 as i32)) as u32))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Device is not GO\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_p2p_parse_noa_params\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((1 as i32)).wrapping_neg();
    }
    ret = osif_p2p_parse_noa_params(adapter, (((&raw mut (noa))) as *mut p2p_ps_config), data, data_len);
    if (ret) != 0 {
        return ret;
    }
    ret = hdd_set_p2p_noa_fill_params(adapter, (((&raw mut (noa))) as *mut p2p_ps_config));
    if (ret) != 0 {
        return ret;
    }
    return wlan_hdd_set_power_save(adapter, (((&raw mut (noa))) as *mut p2p_ps_config));
}

// source line 2175
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_p2p_parse_noa_params(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut errno: i32 = __osif_vdev_sync_op_start((*(wdev)).netdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_cfg80211_p2p_parse_noa_params\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_p2p_parse_noa_params(wiphy, wdev, data, data_len);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_cfg80211_p2p_parse_noa_params\0".as_ptr()) as *const u8));
    return errno;
}

