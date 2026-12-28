// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_tdls
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_tdls.c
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
    pub static wlan_hdd_tdls_disc_rsp_policy: [nla_policy; 2] = unsafe { { let mut __init: [nla_policy; 2] = core::mem::zeroed();
__init[1].r#type = (((1 as i32)) as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static wlan_hdd_tdls_mode_configuration_policy: [nla_policy; 10] = unsafe { { let mut __init: [nla_policy; 10] = core::mem::zeroed();
__init[1].r#type = (((3 as i32)) as u8);
__init[2].r#type = (((3 as i32)) as u8);
__init[3].r#type = (((3 as i32)) as u8);
__init[4].r#type = (((3 as i32)) as u8);
__init[5].r#type = (((3 as i32)) as u8);
__init[6].r#type = (((3 as i32)) as u8);
__init[7].r#type = (((3 as i32)) as u8);
__init[8].r#type = (((14 as i32)) as u8);
__init[9].r#type = (((14 as i32)) as u8);
__init } };
}
pub use __globals::wlan_hdd_tdls_disc_rsp_policy;
pub use __globals::wlan_hdd_tdls_mode_configuration_policy;

// source line 79
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_tdls_get_all_peers(mut adapter: *mut hdd_adapter, mut buf: *mut u8, mut buflen: i32) -> i32 {
    let mut len: i32 = 0 as i32;
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut link_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut ret: i32 = 0 as i32;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    hdd_ctx = (*(adapter)).hdd_ctx;
    if (((0 as i32)) != (__wlan_hdd_validate_context(hdd_ctx, ((b"wlan_hdd_tdls_get_all_peers\0".as_ptr()) as *const u8)))) {
        len = scnprintf(buf, ((buflen) as u64), ((b"\nHDD context is not valid\n\0".as_ptr()) as *const u8));
        return len;
    }
    if (((((0 as u32)) != ((*(adapter)).device_mode))) && ((((((2 as i32)) as u32)) != ((*(adapter)).device_mode)))) {
        len = scnprintf(buf, ((buflen) as u64), ((b"\nNo TDLS support for this adapter\n\0".as_ptr()) as *const u8));
        return len;
    }
    vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((87 as i32)) as u32), ((b"wlan_hdd_tdls_get_all_peers\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        len = scnprintf(buf, ((buflen) as u64), ((b"\nVDEV is NULL\n\0".as_ptr()) as *const u8));
        return len;
    }
    link_vdev = ucfg_tdls_get_tdls_link_vdev(vdev, (((87 as i32)) as u32));
    if !(link_vdev).is_null() {
        ret = wlan_cfg80211_tdls_get_all_peers(link_vdev, buf, buflen);
        ucfg_tdls_put_tdls_link_vdev(link_vdev, (((87 as i32)) as u32));
    } else {
        ret = wlan_cfg80211_tdls_get_all_peers(vdev, buf, buflen);
    }
    __hdd_objmgr_put_vdev_by_user(vdev, (((87 as i32)) as u32), ((b"wlan_hdd_tdls_get_all_peers\0".as_ptr()) as *const u8));
    return ret;
}

// source line 153
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_is_tdls_allowed(mut hdd_ctx: *mut hdd_context, mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut tdls_support: bool = false;
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    if ((((cfg_tdls_get_support_enable((*(hdd_ctx)).psoc, (((&raw mut (tdls_support))) as *mut bool))) == ((0 as u32)))) && ((!(tdls_support)))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"TDLS feature not Enabled or Not supported in FW\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if ((wlan_vdev_is_up(vdev)) != ((0 as u32))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev %d Failed due to Not associated\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        return ((0 as i32)) != 0;
    }
    if wlan_cm_roaming_in_progress((*(hdd_ctx)).pdev, wlan_vdev_get_id(vdev)) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Failed due to Roaming is in progress\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if (!(ucfg_tdls_check_is_tdls_allowed(vdev))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"TDLS is not allowed\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    if ucfg_mlme_get_tdls_prohibited(vdev) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"TDLS is prohobited by AP\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    link_info = hdd_get_link_info_by_vdev(hdd_ctx, ((wlan_vdev_get_id(vdev)) as u32));
    if wlan_hdd_is_link_switch_in_progress(link_info) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev:%d Link switch in progress\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 197
unsafe extern "C" fn wlan_hdd_get_tdls_allowed(mut hdd_ctx: *mut hdd_context, mut adapter: *mut hdd_adapter) -> bool {
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut is_tdls_avail: bool = ((0 as i32)) != 0;
    {
        { { let __v: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info); link_info = __v; __v }; hdd_adapter_get_next_active_link_info(adapter, (((&raw mut (link_info))) as *mut *mut wlan_hdd_link_info)) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { hdd_adapter_get_next_active_link_info(adapter, (((&raw mut (link_info))) as *mut *mut wlan_hdd_link_info)); }
            if !((!((!(!(link_info).is_null()))))) { break '__kf_loop_1; }
            vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((17 as i32)) as u32), ((b"wlan_hdd_get_tdls_allowed\0".as_ptr()) as *const u8));
            if (!(!(vdev).is_null())) {
                return ((0 as i32)) != 0;
            }
            is_tdls_avail = wlan_hdd_is_tdls_allowed(hdd_ctx, vdev);
            if (!(wlan_vdev_mlme_is_mlo_vdev(vdev))) {
                __hdd_objmgr_put_vdev_by_user(vdev, (((17 as i32)) as u32), ((b"wlan_hdd_get_tdls_allowed\0".as_ptr()) as *const u8));
                return is_tdls_avail;
            }
            __hdd_objmgr_put_vdev_by_user(vdev, (((17 as i32)) as u32), ((b"wlan_hdd_get_tdls_allowed\0".as_ptr()) as *const u8));
            if is_tdls_avail {
                return is_tdls_avail;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 234
unsafe extern "C" fn __wlan_hdd_cfg80211_exttdls_get_status(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut dev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut connected_peer_count: u32 = 0 as u32;
    let mut status: i32 = 0 as i32;
    let mut is_tdls_avail: bool = false;
    let mut ret: i32 = 0 as i32;
    let mut attr: i32 = 0 as i32;
    '__lbl_fail: {
        dev = (*(wdev)).netdev;
        adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
        hdd_ctx = ((wiphy_priv(wiphy)) as *mut hdd_context);
        connected_peer_count = (0 as u32);
        is_tdls_avail = ((1 as i32)) != 0;
        ret = (0 as i32);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*((*(wdev)).netdev)).name)) as *mut u8));
        if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_exttdls_get_status\0".as_ptr()) as *const u8));
            return ((1 as i32)).wrapping_neg();
        }
        status = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_exttdls_get_status\0".as_ptr()) as *const u8));
        if (status) != 0 {
            return ((22 as i32)).wrapping_neg();
        }
        skb = cfg80211_vendor_cmd_alloc_reply_skb(wiphy, (((21 as u64)) as i32));
        if (!(!(skb).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_cfg80211_vendor_cmd_alloc_reply_skb failed\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_exttdls_get_status\0".as_ptr()) as *const u8));
            return ((12 as i32)).wrapping_neg();
        }
        if (((((*(adapter)).device_mode) != ((0 as u32)))) && ((((*(adapter)).device_mode) != ((((2 as i32)) as u32))))) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Failed to get TDLS info due to opmode:%d\0".as_ptr()) as *const u8), (*(adapter)).device_mode);
            ret = ((95 as i32)).wrapping_neg();
            break '__lbl_fail;
        }
        connected_peer_count = ((cfg_tdls_get_connected_peer_count((*(hdd_ctx)).psoc)) as u32);
        is_tdls_avail = wlan_hdd_get_tdls_allowed(hdd_ctx, adapter);
        if ((connected_peer_count) >= (((cfg_tdls_get_max_peer_count((*(hdd_ctx)).psoc)) as u32))) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Failed due to max no. of connected peer:%d reached\0".as_ptr()) as *const u8), connected_peer_count);
            is_tdls_avail = ((0 as i32)) != 0;
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Send TDLS_available: %d, no. of connected peer:%d to userspace\0".as_ptr()) as *const u8), ((is_tdls_avail) as i32), connected_peer_count);
        attr = (6 as i32);
        if (nla_put_u32(skb, attr, connected_peer_count)) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla put fail\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_exttdls_get_status\0".as_ptr()) as *const u8));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_fail;
        }
        attr = (7 as i32);
        if (((((is_tdls_avail) as i32)) != 0) && ((nla_put_flag(skb, attr)) != 0)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla put fail\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_exttdls_get_status\0".as_ptr()) as *const u8));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_fail;
        }
        return cfg80211_vendor_cmd_reply(skb);
    } // label: fail
    kfree_skb(skb);
    return ret;
    0 as i32
}

// source line 310
unsafe extern "C" fn __wlan_hdd_cfg80211_exttdls_set_link_id(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut dev: *mut net_device = (*(wdev)).netdev;
    let mut hdd_ctx: *mut hdd_context = ((wiphy_priv(wiphy)) as *mut hdd_context);
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    let mut tb: [*mut nlattr; 2] = core::mem::zeroed::<[*mut nlattr; 2]>();
    let mut ret: i32 = 0 as i32;
    let mut link_id: u32 = 0 as u32;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*(dev)).name)) as *mut u8));
    if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_exttdls_set_link_id\0".as_ptr()) as *const u8));
        return ((1 as i32)).wrapping_neg();
    }
    ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_exttdls_set_link_id\0".as_ptr()) as *const u8));
    if (((0 as i32)) != (ret)) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(adapter).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (1 as i32), ((data) as *const nlattr), data_len, (((&raw const (wlan_hdd_tdls_disc_rsp_policy))) as *const nla_policy))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid attribute\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_exttdls_set_link_id\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: attr tdls link id failed\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_exttdls_set_link_id\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    link_id = ((nla_get_u8((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))) as *const nlattr))) as u32);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"TDLS link id %d\0".as_ptr()) as *const u8), link_id);
    ret = ((cfg_tdls_set_link_id((*(hdd_ctx)).psoc, ((link_id) as i32))) as i32);
    return ret;
}

// source line 368
unsafe extern "C" fn __wlan_hdd_cfg80211_configure_tdls_mode(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut dev: *mut net_device = (*(wdev)).netdev;
    let mut hdd_ctx: *mut hdd_context = ((wiphy_priv(wiphy)) as *mut hdd_context);
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    let mut tb: [*mut nlattr; 10] = core::mem::zeroed::<[*mut nlattr; 10]>();
    let mut ret: i32 = 0 as i32;
    let mut trigger_mode: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*(dev)).name)) as *mut u8));
    if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_configure_tdls_mode\0".as_ptr()) as *const u8));
        return ((1 as i32)).wrapping_neg();
    }
    ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_configure_tdls_mode\0".as_ptr()) as *const u8));
    if (((0 as i32)) != (ret)) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(adapter).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (9 as i32), ((data) as *const nlattr), data_len, (((&raw const (wlan_hdd_tdls_mode_configuration_policy))) as *const nla_policy))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid attribute\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_configure_tdls_mode\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: attr tdls trigger mode failed\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_configure_tdls_mode\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    trigger_mode = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))) as *const nlattr));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"TDLS trigger mode %d\0".as_ptr()) as *const u8), trigger_mode);
    if (!((*(hdd_ctx)).tdls_umac_comp_active)) {
        return ((22 as i32)).wrapping_neg();
    }
    vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((87 as i32)) as u32), ((b"__wlan_hdd_cfg80211_configure_tdls_mode\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    ret = wlan_cfg80211_tdls_configure_mode(vdev, trigger_mode);
    __hdd_objmgr_put_vdev_by_user(vdev, (((87 as i32)) as u32), ((b"__wlan_hdd_cfg80211_configure_tdls_mode\0".as_ptr()) as *const u8));
    return ret;
}

// source line 430
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_configure_tdls_mode(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut errno: i32 = 0 as i32;
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    errno = __osif_vdev_sync_op_start((*(wdev)).netdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_cfg80211_configure_tdls_mode\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_configure_tdls_mode(wiphy, wdev, data, data_len);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_cfg80211_configure_tdls_mode\0".as_ptr()) as *const u8));
    return errno;
}

// source line 459
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_exttdls_get_status(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut errno: i32 = 0 as i32;
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    errno = __osif_vdev_sync_op_start((*(wdev)).netdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_cfg80211_exttdls_get_status\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_exttdls_get_status(wiphy, wdev, data, data_len);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_cfg80211_exttdls_get_status\0".as_ptr()) as *const u8));
    return errno;
}

// source line 479
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_exttdls_set_link_id(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut errno: i32 = 0 as i32;
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    errno = __osif_vdev_sync_op_start((*(wdev)).netdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_cfg80211_exttdls_set_link_id\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_exttdls_set_link_id(wiphy, wdev, data, data_len);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_cfg80211_exttdls_set_link_id\0".as_ptr()) as *const u8));
    return errno;
}

// source line 499
unsafe extern "C" fn wlan_hdd_tdls_enable(mut hdd_ctx: *mut hdd_context, mut adapter: *mut hdd_adapter) -> i32 {
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut tdls_chan_switch_prohibited: bool = false;
    let mut tdls_prohibited: bool = false;
    {
        { { let __v: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info); link_info = __v; __v }; hdd_adapter_get_next_active_link_info(adapter, (((&raw mut (link_info))) as *mut *mut wlan_hdd_link_info)) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { hdd_adapter_get_next_active_link_info(adapter, (((&raw mut (link_info))) as *mut *mut wlan_hdd_link_info)); }
            if !((!((!(!(link_info).is_null()))))) { break '__kf_loop_1; }
            vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((17 as i32)) as u32), ((b"wlan_hdd_tdls_enable\0".as_ptr()) as *const u8));
            if (!(!(vdev).is_null())) {
                return ((22 as i32)).wrapping_neg();
            }
            tdls_chan_switch_prohibited = ucfg_mlme_get_tdls_chan_switch_prohibited(vdev);
            tdls_prohibited = ucfg_mlme_get_tdls_prohibited(vdev);
            ucfg_tdls_set_user_tdls_enable(vdev, ((1 as i32)) != 0);
            wlan_tdls_notify_sta_connect(wlan_vdev_get_id(vdev), tdls_chan_switch_prohibited, tdls_prohibited, vdev);
            if (!(wlan_vdev_mlme_is_mlo_vdev(vdev))) {
                __hdd_objmgr_put_vdev_by_user(vdev, (((17 as i32)) as u32), ((b"wlan_hdd_tdls_enable\0".as_ptr()) as *const u8));
                return (0 as i32);
            }
            __hdd_objmgr_put_vdev_by_user(vdev, (((17 as i32)) as u32), ((b"wlan_hdd_tdls_enable\0".as_ptr()) as *const u8));
        }
    }
    return (0 as i32);
}

// source line 546
unsafe extern "C" fn __wlan_hdd_cfg80211_exttdls_enable(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut dev: *mut net_device = (*(wdev)).netdev;
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = ((wiphy_priv(wiphy)) as *mut hdd_context);
    let mut ret: i32 = (0 as i32);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*((*(wdev)).netdev)).name)) as *mut u8));
    if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_exttdls_enable\0".as_ptr()) as *const u8));
        return ((1 as i32)).wrapping_neg();
    }
    if (__wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_exttdls_enable\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(adapter)).device_mode) != ((0 as u32)))) && ((((*(adapter)).device_mode) != ((((2 as i32)) as u32))))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Failed to get TDLS info due to opmode:%d\0".as_ptr()) as *const u8), (*(adapter)).device_mode);
        return ((95 as i32)).wrapping_neg();
    }
    ret = wlan_hdd_tdls_enable(hdd_ctx, adapter);
    return ret;
}

// source line 586
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_exttdls_enable(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut errno: i32 = 0 as i32;
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    errno = __osif_vdev_sync_op_start((*(wdev)).netdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_cfg80211_exttdls_enable\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_exttdls_enable(wiphy, wdev, data, data_len);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_cfg80211_exttdls_enable\0".as_ptr()) as *const u8));
    return errno;
}

// source line 605
unsafe extern "C" fn wlan_hdd_tdls_disable(mut hdd_ctx: *mut hdd_context, mut adapter: *mut hdd_adapter) -> i32 {
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut tdls_chan_switch_prohibited: bool = false;
    {
        { { let __v: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info); link_info = __v; __v }; hdd_adapter_get_next_active_link_info(adapter, (((&raw mut (link_info))) as *mut *mut wlan_hdd_link_info)) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { hdd_adapter_get_next_active_link_info(adapter, (((&raw mut (link_info))) as *mut *mut wlan_hdd_link_info)); }
            if !((!((!(!(link_info).is_null()))))) { break '__kf_loop_1; }
            vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((17 as i32)) as u32), ((b"wlan_hdd_tdls_disable\0".as_ptr()) as *const u8));
            if (!(!(vdev).is_null())) {
                return ((22 as i32)).wrapping_neg();
            }
            tdls_chan_switch_prohibited = ucfg_mlme_get_tdls_chan_switch_prohibited(vdev);
            wlan_tdls_notify_sta_disconnect(wlan_vdev_get_id(vdev), tdls_chan_switch_prohibited, ((1 as i32)) != 0, vdev);
            ucfg_tdls_set_user_tdls_enable(vdev, ((0 as i32)) != 0);
            if (!(wlan_vdev_mlme_is_mlo_vdev(vdev))) {
                __hdd_objmgr_put_vdev_by_user(vdev, (((17 as i32)) as u32), ((b"wlan_hdd_tdls_disable\0".as_ptr()) as *const u8));
                return (0 as i32);
            }
            __hdd_objmgr_put_vdev_by_user(vdev, (((17 as i32)) as u32), ((b"wlan_hdd_tdls_disable\0".as_ptr()) as *const u8));
        }
    }
    return (0 as i32);
}

// source line 649
unsafe extern "C" fn __wlan_hdd_cfg80211_exttdls_disable(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut dev: *mut net_device = (*(wdev)).netdev;
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = ((wiphy_priv(wiphy)) as *mut hdd_context);
    let mut ret: i32 = (0 as i32);
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*((*(wdev)).netdev)).name)) as *mut u8));
    if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_exttdls_disable\0".as_ptr()) as *const u8));
        return ((1 as i32)).wrapping_neg();
    }
    if (__wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_exttdls_disable\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(adapter)).device_mode) != ((0 as u32)))) && ((((*(adapter)).device_mode) != ((((2 as i32)) as u32))))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Failed to get TDLS info due to opmode:%d\0".as_ptr()) as *const u8), (*(adapter)).device_mode);
        return ((95 as i32)).wrapping_neg();
    }
    ret = wlan_hdd_tdls_disable(hdd_ctx, adapter);
    return ret;
}

// source line 689
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_exttdls_disable(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut errno: i32 = 0 as i32;
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    errno = __osif_vdev_sync_op_start((*(wdev)).netdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_cfg80211_exttdls_disable\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_exttdls_disable(wiphy, wdev, data, data_len);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_cfg80211_exttdls_disable\0".as_ptr()) as *const u8));
    return errno;
}

// source line 715
unsafe extern "C" fn wlan_hdd_get_tdls_link_id(mut hdd_ctx: *mut hdd_context, mut id: i32) -> i32 {
    let mut link_id: i32 = cfg_tdls_get_link_id((*(hdd_ctx)).psoc);
    return link_id;
}

// source line 751
unsafe extern "C" fn __wlan_hdd_cfg80211_tdls_mgmt(mut wiphy: *mut wiphy, mut dev: *mut net_device, mut peer: *const u8, mut link_id: i32, mut action_code: u8, mut dialog_token: u8, mut status_code: u16, mut peer_capability: u32, mut initiator: bool, mut buf: *const u8, mut len: u64) -> i32 {
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = ((wiphy_priv(wiphy)) as *mut hdd_context);
    let mut tdls_support: bool = false;
    if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_tdls_mgmt\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (__wlan_hdd_validate_vdev_id((*((*(adapter)).deflink)).vdev_id, ((b"__wlan_hdd_cfg80211_tdls_mgmt\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    qdf_mtrace((((51 as i32)) as u32), (((51 as i32)) as u32), (((56 as i32)) as u16), (*((*(adapter)).deflink)).vdev_id, ((action_code) as u32));
    if (__wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_tdls_mgmt\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    cfg_tdls_get_support_enable((*(hdd_ctx)).psoc, (((&raw mut (tdls_support))) as *mut bool));
    if (!(tdls_support)) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"TDLS Disabled in INI OR not enabled in FW. Cannot process TDLS commands\0".as_ptr()) as *const u8));
        return ((524 as i32)).wrapping_neg();
    }
    if (*(hdd_ctx)).tdls_umac_comp_active {
        let mut ret: i32 = 0 as i32;
        let mut is_dbs_target: bool = ((0 as i32)) != 0;
        let mut psoc: *mut wlan_objmgr_psoc = (*(hdd_ctx)).psoc;
        let mut mode: u32 = 0 as u32;
        if (!(!(psoc).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is null\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_tdls_mgmt\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        mode = ucfg_tdls_get_current_mode(psoc);
        if ((((action_code) as i32)) != ((3 as i32))) {
            if ((((mode) == ((0 as u32)))) || (((mode) == ((((1 as i32)) as u32))))) {
                __qdf_trace_noop_ret((((51 as i32)) as u32), ((b"TDLS mode is %d. action %d declined.\0".as_ptr()) as *const u8), mode, ((action_code) as i32));
                return ((524 as i32)).wrapping_neg();
            }
        }
        link_id = wlan_hdd_get_tdls_link_id(hdd_ctx, link_id);
        is_dbs_target = ucfg_policy_mgr_is_fw_supports_dbs(psoc);
        if is_dbs_target {
            ret = wlan_cfg80211_tdls_mgmt_mlo(adapter, peer, action_code, dialog_token, status_code, peer_capability, buf, len, link_id);
        } else {
            ret = wlan_cfg80211_tdls_send_mgmt_on_active_link(adapter, peer, action_code, dialog_token, status_code, peer_capability, buf, len, link_id);
        }
        return ret;
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 902
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_tdls_mgmt(mut wiphy: *mut wiphy, mut dev: *mut net_device, mut peer: *const u8, mut link_id: i32, mut action_code: u8, mut dialog_token: u8, mut status_code: u16, mut peer_capability: u32, mut initiator: bool, mut buf: *const u8, mut len: u64) -> i32 {
    let mut errno: i32 = 0 as i32;
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    errno = __osif_vdev_sync_op_start(dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_cfg80211_tdls_mgmt\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_tdls_mgmt(wiphy, dev, peer, link_id, action_code, dialog_token, status_code, peer_capability, initiator, buf, len);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_cfg80211_tdls_mgmt\0".as_ptr()) as *const u8));
    return errno;
}

// source line 983
unsafe extern "C" fn hdd_is_sta_legacy(mut link_info: *mut wlan_hdd_link_info) -> bool {
    let mut sta_ctx: *mut hdd_station_ctx = (((&raw mut ((*(link_info)).session).station)) as *mut hdd_station_ctx);
    if (!(!(sta_ctx).is_null())) {
        return ((0 as i32)) != 0;
    }
    if ((((((((((((((((*(sta_ctx)).conn_info).dot11mode) == ((((9 as i32)) as u32)))) || (((((*(sta_ctx)).conn_info).dot11mode) == ((((4 as i32)) as u32)))))) || (((((*(sta_ctx)).conn_info).dot11mode) == ((((5 as i32)) as u32)))))) || (((((*(sta_ctx)).conn_info).dot11mode) == ((((7 as i32)) as u32)))))) || (((((*(sta_ctx)).conn_info).dot11mode) == ((((8 as i32)) as u32)))))) || (((((*(sta_ctx)).conn_info).dot11mode) == ((((10 as i32)) as u32)))))) || (((((*(sta_ctx)).conn_info).dot11mode) == ((((11 as i32)) as u32))))) {
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 1004
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_get_tdls_connected_peer_count(mut link_info: *mut wlan_hdd_link_info) -> u16 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut peer_count: u16 = 0 as u16;
    vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((87 as i32)) as u32), ((b"hdd_get_tdls_connected_peer_count\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev\0".as_ptr()) as *const u8), ((b"hdd_get_tdls_connected_peer_count\0".as_ptr()) as *const u8));
        return ((((22 as i32)).wrapping_neg()) as u16);
    }
    peer_count = ucfg_get_tdls_conn_peer_count(vdev);
    wlan_objmgr_vdev_release_ref(vdev, (((87 as i32)) as u32));
    return peer_count;
}

// source line 1022
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_check_and_set_tdls_conn_params(mut vdev: *mut wlan_objmgr_vdev) {
    let mut vdev_id: u8 = 0 as u8;
    let mut selfdot11mode: u32 = 0 as u32;
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        return;
    }
    vdev_id = wlan_vdev_get_id(vdev);
    link_info = wlan_hdd_get_link_info_from_vdev(psoc, vdev_id);
    if (((!(!(link_info).is_null()))) || ((!(hdd_is_sta_legacy(link_info))))) {
        return;
    }
    hdd_ctx = (*((*(link_info)).adapter)).hdd_ctx;
    if (!(!(hdd_ctx).is_null())) {
        return;
    }
    selfdot11mode = (*((*(hdd_ctx)).config)).dot11Mode;
    if ((((((((((((((selfdot11mode) == ((0 as u32)))) || (((selfdot11mode) == ((((12 as i32)) as u32)))))) || (((selfdot11mode) == ((((11 as i32)) as u32)))))) || (((selfdot11mode) == ((((8 as i32)) as u32)))))) || (((selfdot11mode) == ((((9 as i32)) as u32)))))) || (((selfdot11mode) == ((((4 as i32)) as u32)))))) || (((selfdot11mode) == ((((6 as i32)) as u32))))) {
        hdd_cm_netif_queue_enable((*(link_info)).adapter);
    }
}

// source line 1066
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_check_and_set_tdls_disconn_params(mut vdev: *mut wlan_objmgr_vdev) {
    let mut vdev_id: u8 = 0 as u8;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        return;
    }
    vdev_id = wlan_vdev_get_id(vdev);
    link_info = wlan_hdd_get_link_info_from_vdev(psoc, vdev_id);
    if (((!(!(link_info).is_null()))) || ((!(hdd_is_sta_legacy(link_info))))) {
        return;
    }
    hdd_cm_netif_queue_enable((*(link_info)).adapter);
}

// source line 1097
unsafe extern "C" fn __wlan_hdd_cfg80211_tdls_oper(mut wiphy: *mut wiphy, mut dev: *mut net_device, mut peer: *const u8, mut oper: u32) -> i32 {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut status: i32 = 0 as i32;
    let mut tdls_support: bool = false;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    '__lbl_exit: {
        adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
        hdd_ctx = ((wiphy_priv(wiphy)) as *mut hdd_context);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_tdls_oper\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        if (__wlan_hdd_validate_vdev_id((*((*(adapter)).deflink)).vdev_id, ((b"__wlan_hdd_cfg80211_tdls_oper\0".as_ptr()) as *const u8))) != 0 {
            return ((22 as i32)).wrapping_neg();
        }
        cfg_tdls_get_support_enable((*(hdd_ctx)).psoc, (((&raw mut (tdls_support))) as *mut bool));
        if (!(tdls_support)) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"TDLS Disabled in INI OR not enabled in FW. Cannot process TDLS commands\0".as_ptr()) as *const u8));
            return ((524 as i32)).wrapping_neg();
        }
        qdf_mtrace((((51 as i32)) as u32), (((51 as i32)) as u32), (((57 as i32)) as u16), (*((*(adapter)).deflink)).vdev_id, oper);
        if (!(!(peer).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid arguments\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_tdls_oper\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        status = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_tdls_oper\0".as_ptr()) as *const u8));
        if (((0 as i32)) != (status)) {
            return status;
        }
        if (!((*(hdd_ctx)).tdls_umac_comp_active)) {
            status = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((87 as i32)) as u32), ((b"__wlan_hdd_cfg80211_tdls_oper\0".as_ptr()) as *const u8));
        if (!(!(vdev).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        status = wlan_cfg80211_tdls_oper(vdev, peer, oper);
        __hdd_objmgr_put_vdev_by_user(vdev, (((87 as i32)) as u32), ((b"__wlan_hdd_cfg80211_tdls_oper\0".as_ptr()) as *const u8));
    } // label: exit
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return status;
    0 as i32
}

// source line 1165
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_tdls_oper(mut wiphy: *mut wiphy, mut dev: *mut net_device, mut peer: *const u8, mut oper: u32) -> i32 {
    let mut errno: i32 = 0 as i32;
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    errno = __osif_vdev_sync_op_start(dev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_cfg80211_tdls_oper\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_tdls_oper(wiphy, dev, peer, oper);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_cfg80211_tdls_oper\0".as_ptr()) as *const u8));
    return errno;
}

// source line 1190
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_set_tdls_offchannel(mut hdd_ctx: *mut hdd_context, mut adapter: *mut hdd_adapter, mut offchannel: i32) -> i32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = (((16 as i32)) as u32);
    if (!((*(hdd_ctx)).tdls_umac_comp_active)) {
        return qdf_status_to_os_return(status);
    }
    vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((87 as i32)) as u32), ((b"hdd_set_tdls_offchannel\0".as_ptr()) as *const u8));
    if !(vdev).is_null() {
        status = ucfg_set_tdls_offchannel(vdev, offchannel);
        __hdd_objmgr_put_vdev_by_user(vdev, (((87 as i32)) as u32), ((b"hdd_set_tdls_offchannel\0".as_ptr()) as *const u8));
    }
    return qdf_status_to_os_return(status);
}

// source line 1208
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_set_tdls_secoffchanneloffset(mut hdd_ctx: *mut hdd_context, mut adapter: *mut hdd_adapter, mut offchanoffset: i32) -> i32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = (((16 as i32)) as u32);
    if (!((*(hdd_ctx)).tdls_umac_comp_active)) {
        return qdf_status_to_os_return(status);
    }
    vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((87 as i32)) as u32), ((b"hdd_set_tdls_secoffchanneloffset\0".as_ptr()) as *const u8));
    if !(vdev).is_null() {
        status = ucfg_set_tdls_secoffchanneloffset(vdev, offchanoffset);
        __hdd_objmgr_put_vdev_by_user(vdev, (((87 as i32)) as u32), ((b"hdd_set_tdls_secoffchanneloffset\0".as_ptr()) as *const u8));
    }
    return qdf_status_to_os_return(status);
}

// source line 1226
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_set_tdls_offchannelmode(mut hdd_ctx: *mut hdd_context, mut adapter: *mut hdd_adapter, mut offchanmode: i32) -> i32 {
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut status: u32 = (((16 as i32)) as u32);
    let mut tdls_off_ch: bool = false;
    if ((cfg_tdls_get_off_channel_enable((*(hdd_ctx)).psoc, (((&raw mut (tdls_off_ch))) as *mut bool))) != ((0 as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cfg get tdls off ch failed\0".as_ptr()) as *const u8), ((b"hdd_set_tdls_offchannelmode\0".as_ptr()) as *const u8));
        return qdf_status_to_os_return(status);
    }
    if (!(tdls_off_ch)) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"tdls off ch is false, do nothing\0".as_ptr()) as *const u8));
        return qdf_status_to_os_return(status);
    }
    if (!((*(hdd_ctx)).tdls_umac_comp_active)) {
        return qdf_status_to_os_return(status);
    }
    vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((87 as i32)) as u32), ((b"hdd_set_tdls_offchannelmode\0".as_ptr()) as *const u8));
    if !(vdev).is_null() {
        status = ucfg_set_tdls_offchan_mode(vdev, offchanmode);
        __hdd_objmgr_put_vdev_by_user(vdev, (((87 as i32)) as u32), ((b"hdd_set_tdls_offchannelmode\0".as_ptr()) as *const u8));
    }
    return qdf_status_to_os_return(status);
}

// source line 1272
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_set_tdls_scan_type(mut hdd_ctx: *mut hdd_context, mut val: i32) -> i32 {
    if ((((val) != ((0 as i32)))) && (((val) != ((1 as i32))))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Incorrect value of tdls scan type: %d\0".as_ptr()) as *const u8), ((b"hdd_set_tdls_scan_type\0".as_ptr()) as *const u8), val);
        return ((22 as i32)).wrapping_neg();
    }
    cfg_tdls_set_scan_enable((*(hdd_ctx)).psoc, (val) != 0);
    return (0 as i32);
}

// source line 1284
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_tdls_antenna_switch(mut link_info: *mut wlan_hdd_link_info, mut mode: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    if (!((*((*((*(link_info)).adapter)).hdd_ctx)).tdls_umac_comp_active)) {
        return (0 as i32);
    }
    vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((87 as i32)) as u32), ((b"wlan_hdd_tdls_antenna_switch\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    ret = wlan_tdls_antenna_switch(vdev, mode);
    __hdd_objmgr_put_vdev_by_user(vdev, (((87 as i32)) as u32), ((b"wlan_hdd_tdls_antenna_switch\0".as_ptr()) as *const u8));
    return ret;
}

// source line 1302
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_tdls_register_peer(mut userdata: *mut core::ffi::c_void, mut vdev_id: u32, mut mac: *const u8, mut qos: u8) -> u32 {
    let mut hddctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    hddctx = ((userdata) as *mut hdd_context);
    if (!(!(hddctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid hddctx\0".as_ptr()) as *const u8), ((b"hdd_tdls_register_peer\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    link_info = hdd_get_link_info_by_vdev(hddctx, vdev_id);
    if (!(!(link_info).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid vdev\0".as_ptr()) as *const u8), ((b"hdd_tdls_register_peer\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    return hdd_roam_register_tdlssta((*(link_info)).adapter, mac, qos);
}

// source line 1323
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_init_tdls_config(mut tdls_cfg: *mut tdls_start_params) {
    (*(tdls_cfg)).tdls_send_mgmt_req = (((5178 as i32)) as u16);
    (*(tdls_cfg)).tdls_add_sta_req = (((5180 as i32)) as u16);
    (*(tdls_cfg)).tdls_del_sta_req = (((5182 as i32)) as u16);
    (*(tdls_cfg)).tdls_update_peer_state = (((4303 as i32)) as u16);
}

// source line 1331
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_config_tdls_with_band_switch(mut hdd_ctx: *mut hdd_context) {
    let mut tdls_obj_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut offchmode: i32 = 0 as i32;
    let mut current_band: u32 = 0 as u32;
    let mut tdls_off_ch: bool = false;
    if (!(!(hdd_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid hdd_ctx\0".as_ptr()) as *const u8), ((b"hdd_config_tdls_with_band_switch\0".as_ptr()) as *const u8));
        return;
    }
    if ((ucfg_reg_get_band((*(hdd_ctx)).pdev, (((&raw mut (current_band))) as *mut u32))) != ((0 as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get current band config\0".as_ptr()) as *const u8), ((b"hdd_config_tdls_with_band_switch\0".as_ptr()) as *const u8));
        return;
    }
    if (((((((current_band) as u64)) & ((1 as u64)))) != 0) && ((((((current_band) as u64)) & ((2 as u64)))) != 0)) {
        if ((cfg_tdls_get_off_channel_enable_orig((*(hdd_ctx)).psoc, (((&raw mut (tdls_off_ch))) as *mut bool))) != ((0 as u32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cfg get tdls off ch orig failed\0".as_ptr()) as *const u8), ((b"hdd_config_tdls_with_band_switch\0".as_ptr()) as *const u8));
            return;
        }
        if (!(tdls_off_ch)) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"tdls off ch orig is false, do nothing\0".as_ptr()) as *const u8));
            return;
        }
        offchmode = (1 as i32);
        cfg_tdls_restore_off_channel_enable((*(hdd_ctx)).psoc);
    } else {
        if ((cfg_tdls_get_off_channel_enable((*(hdd_ctx)).psoc, (((&raw mut (tdls_off_ch))) as *mut bool))) != ((0 as u32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cfg get tdls off ch failed\0".as_ptr()) as *const u8), ((b"hdd_config_tdls_with_band_switch\0".as_ptr()) as *const u8));
            return;
        }
        if (!(tdls_off_ch)) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"tdls off ch is false, do nothing\0".as_ptr()) as *const u8));
            return;
        }
        offchmode = (2 as i32);
        cfg_tdls_store_off_channel_enable((*(hdd_ctx)).psoc);
        cfg_tdls_set_off_channel_enable((*(hdd_ctx)).psoc, ((0 as i32)) != 0);
    }
    tdls_obj_vdev = ucfg_get_tdls_vdev((*(hdd_ctx)).psoc, (((17 as i32)) as u32));
    if !(tdls_obj_vdev).is_null() {
        ucfg_set_tdls_offchan_mode(tdls_obj_vdev, offchmode);
        wlan_objmgr_vdev_release_ref(tdls_obj_vdev, (((17 as i32)) as u32));
    }
}

