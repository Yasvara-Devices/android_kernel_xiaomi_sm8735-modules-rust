// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_tx_power
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_tx_power.c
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
    pub static txpower_scale_policy: [nla_policy; 2] = unsafe { { let mut __init: [nla_policy; 2] = core::mem::zeroed();
__init[1].r#type = (((1 as i32)) as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static txpower_scale_decr_db_policy: [nla_policy; 2] = unsafe { { let mut __init: [nla_policy; 2] = core::mem::zeroed();
__init[1].r#type = (((1 as i32)) as u8);
__init } };
}
pub use __globals::txpower_scale_policy;
pub use __globals::txpower_scale_decr_db_policy;

// source line 53
unsafe extern "C" fn __wlan_hdd_cfg80211_txpower_scale(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut hdd_ctx: *mut hdd_context = ((wiphy_priv(wiphy)) as *mut hdd_context);
    let mut dev: *mut net_device = (*(wdev)).netdev;
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut ret: i32 = 0 as i32;
    let mut tb: [*mut nlattr; 2] = core::mem::zeroed::<[*mut nlattr; 2]>();
    let mut scale_value: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*(dev)).name)) as *mut u8));
    if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_txpower_scale\0".as_ptr()) as *const u8));
        return ((1 as i32)).wrapping_neg();
    }
    ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_txpower_scale\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return ret;
    }
    adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    if (wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (1 as i32), ((data) as *const nlattr), data_len, (((&raw const (txpower_scale_policy))) as *const nla_policy))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid ATTR\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_txpower_scale\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: attr tx power scale failed\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_txpower_scale\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    scale_value = nla_get_u8((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))) as *const nlattr));
    if ((((scale_value) as i32)) > ((4 as i32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid tx power scale level\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_txpower_scale\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    status = wma_set_tx_power_scale((*((*(adapter)).deflink)).vdev_id, ((scale_value) as i32));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Set tx power scale failed\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_txpower_scale\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 108
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_txpower_scale(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut errno: i32 = __osif_vdev_sync_op_start((*(wdev)).netdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_cfg80211_txpower_scale\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_txpower_scale(wiphy, wdev, data, data_len);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_cfg80211_txpower_scale\0".as_ptr()) as *const u8));
    return errno;
}

// source line 142
unsafe extern "C" fn __wlan_hdd_cfg80211_txpower_scale_decr_db(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut hdd_ctx: *mut hdd_context = ((wiphy_priv(wiphy)) as *mut hdd_context);
    let mut dev: *mut net_device = (*(wdev)).netdev;
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut ret: i32 = 0 as i32;
    let mut tb: [*mut nlattr; 2] = core::mem::zeroed::<[*mut nlattr; 2]>();
    let mut scale_value: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*(dev)).name)) as *mut u8));
    if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_txpower_scale_decr_db\0".as_ptr()) as *const u8));
        return ((1 as i32)).wrapping_neg();
    }
    ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_txpower_scale_decr_db\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return ret;
    }
    adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    if (wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (1 as i32), ((data) as *const nlattr), data_len, (((&raw const (txpower_scale_decr_db_policy))) as *const nla_policy))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid ATTR\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_txpower_scale_decr_db\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: attr tx power decrease db value failed\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_txpower_scale_decr_db\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    scale_value = nla_get_u8((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))) as *const nlattr));
    status = wma_set_tx_power_scale_decr_db((*((*(adapter)).deflink)).vdev_id, ((scale_value) as i32));
    if ((status) != ((0 as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Set tx power decrease db failed\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_txpower_scale_decr_db\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 195
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_txpower_scale_decr_db(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut errno: i32 = __osif_vdev_sync_op_start((*(wdev)).netdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_cfg80211_txpower_scale_decr_db\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_txpower_scale_decr_db(wiphy, wdev, data, data_len);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_cfg80211_txpower_scale_decr_db\0".as_ptr()) as *const u8));
    return errno;
}

// source line 215
unsafe extern "C" fn get_default_tpc_info_vendor_sbk_len() -> u32 {
    let mut skb_len: u32 = ((nla_total_size((((4u64)) as i32))) as u32);
    { let __old = skb_len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); skb_len = __nv; __nv };
    skb_len = ((((nla_total_size(((skb_len) as i32))).wrapping_mul((16 as i32)))) as u32);
    skb_len = ((nla_total_size(((skb_len) as i32))) as u32);
    { let __old = skb_len; let __nv = __old.wrapping_add(((nla_total_size((6 as i32))) as u32)); skb_len = __nv; __nv };
    { let __old = skb_len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); skb_len = __nv; __nv };
    { let __old = skb_len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); skb_len = __nv; __nv };
    { let __old = skb_len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); skb_len = __nv; __nv };
    { let __old = skb_len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); skb_len = __nv; __nv };
    skb_len = ((((nla_total_size(((skb_len) as i32))).wrapping_mul((3 as i32)))) as u32);
    skb_len = ((((nla_total_size(((skb_len) as i32))).wrapping_add((((16 as u64)) as i32)))) as u32);
    return skb_len;
}

// source line 244
unsafe extern "C" fn __wlan_hdd_cfg80211_get_reg_tpc_info(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut dev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut ret: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut num_of_links: i32 = 0 as i32;
    let mut link_bssid: [qdf_mac_addr; 3] = core::mem::zeroed::<[qdf_mac_addr; 3]>();
    let mut reg_tpc_info: [reg_tpc_power_info; 3] = core::mem::zeroed::<[reg_tpc_power_info; 3]>();
    let mut reply_skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut skb_len: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    let mut tpc_links_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut tpc_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut levels_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut tpc_level: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut attr_id: i32 = 0 as i32;
    let mut chan_power_info: *mut chan_power_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut chan_power_info);
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                hdd_ctx = ((wiphy_priv(wiphy)) as *mut hdd_context);
                dev = (*(wdev)).netdev;
                num_of_links = (0 as i32);
                reply_skb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*(dev)).name)) as *mut u8));
                if ((hdd_get_conparam()) == ((((5 as i32)) as u32))) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_get_reg_tpc_info\0".as_ptr()) as *const u8));
                    return ((1 as i32)).wrapping_neg();
                }
                ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_get_reg_tpc_info\0".as_ptr()) as *const u8));
                if (ret) != 0 {
                    return ret;
                }
                adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
                if (!(!(adapter).is_null())) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: adapter null\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_get_reg_tpc_info\0".as_ptr()) as *const u8));
                    return ((1 as i32)).wrapping_neg();
                }
                if (((*(adapter)).device_mode) != ((0 as u32))) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: device mode %d not support\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_get_reg_tpc_info\0".as_ptr()) as *const u8), (*(adapter)).device_mode);
                    return ((1 as i32)).wrapping_neg();
                }
                link_info = (if !(adapter).is_null() { (((((((&raw mut (*(adapter)).link_info)) as *mut wlan_hdd_link_info)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_hdd_link_info) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info) });
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_fcond_0
            1 => {
                if (!((((!((!(!(link_info).is_null()))))) && (((((((((((link_info) as usize as isize).wrapping_sub(((((((((&raw mut (*(adapter)).link_info)) as *mut wlan_hdd_link_info)).wrapping_offset(((0 as i32)) as isize))) as *mut wlan_hdd_link_info)) as usize as isize)) / (core::mem::size_of::<wlan_hdd_link_info>().max(1) as isize))) as i64)) as u64)) < ((3 as u64))))))) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                if ((num_of_links) >= ((3 as i32))) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                if (((((*(link_info)).vdev_id) as i32)) == ((255 as i32))) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                if (!(hdd_cm_is_vdev_connected(link_info))) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                vdev = __hdd_objmgr_get_vdev_by_user(link_info, (((86 as i32)) as u32), ((b"__wlan_hdd_cfg80211_get_reg_tpc_info\0".as_ptr()) as *const u8));
                if (!(!(vdev).is_null())) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                status = wlan_vdev_get_bss_peer_mac(vdev, (((((((&raw mut (link_bssid))) as *mut qdf_mac_addr)).wrapping_offset((num_of_links) as isize))) as *mut qdf_mac_addr));
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get bssid for vdev %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_get_reg_tpc_info\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32));
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                status = ucfg_wlan_mlme_get_reg_tpc_info(vdev, (((((((&raw mut (reg_tpc_info))) as *mut reg_tpc_power_info)).wrapping_offset((num_of_links) as isize))) as *mut reg_tpc_power_info));
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get tpc info for vdev %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_get_reg_tpc_info\0".as_ptr()) as *const u8), (((*(link_info)).vdev_id) as i32));
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                { let __old = num_of_links; let __nv = (__old).wrapping_add(1); num_of_links = __nv; __old };
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: next_link
            2 => {
                __hdd_objmgr_put_vdev_by_user(vdev, (((86 as i32)) as u32), ((b"__wlan_hdd_cfg80211_get_reg_tpc_info\0".as_ptr()) as *const u8));
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_fstep_0
            3 => {
                { let __old = link_info; let __nv = (__old).wrapping_offset(1); link_info = __nv; __old };
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_fend_0
            4 => {
                if (!((num_of_links) != 0)) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: get tpc info failed - nun of links 0\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_get_reg_tpc_info\0".as_ptr()) as *const u8));
                    return ((22 as i32)).wrapping_neg();
                }
                skb_len = get_default_tpc_info_vendor_sbk_len();
                reply_skb = cfg80211_vendor_cmd_alloc_reply_skb(wiphy, ((skb_len) as i32));
                if (!(!(reply_skb).is_null())) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: alloc reply_skb failed\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_get_reg_tpc_info\0".as_ptr()) as *const u8));
                    status = (((2 as i32)) as u32);
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                tpc_links_attr = nla_nest_start(reply_skb, (1 as i32));
                if (!(!(tpc_links_attr).is_null())) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to add QCA_WLAN_VENDOR_ATTR_TPC_LINKS\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_get_reg_tpc_info\0".as_ptr()) as *const u8));
                    status = (((4 as i32)) as u32);
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                {
                    i = (0 as u32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < (((num_of_links) as u32)))) { break '__kf_loop_1; }
                        tpc_attr = nla_nest_start(reply_skb, ((i) as i32));
                        if (!(!(tpc_attr).is_null())) {
                            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tpc_attr null, %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_get_reg_tpc_info\0".as_ptr()) as *const u8), i);
                            continue '__kf_loop_1;
                        }
                        if (nla_put(reply_skb, (1 as i32), (6 as i32), (((((((((&raw mut (link_bssid))) as *mut qdf_mac_addr)).wrapping_offset((i) as isize))) as *mut qdf_mac_addr)) as *const core::ffi::c_void))) != 0 {
                            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to put mac_addr\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_get_reg_tpc_info\0".as_ptr()) as *const u8));
                            status = (((4 as i32)) as u32);
                            __kforge_lbl = 5; continue '__kforge_sm;
                        }
                        if (((((((*((((&raw mut (reg_tpc_info))) as *mut reg_tpc_power_info)).wrapping_offset((i) as isize))).is_psd_power) as i32)) != 0) && ((nla_put_flag(reply_skb, (2 as i32))) != 0)) {
                            qdf_trace_msg((((72 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to put psd flag\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_get_reg_tpc_info\0".as_ptr()) as *const u8));
                            status = (((4 as i32)) as u32);
                            __kforge_lbl = 5; continue '__kforge_sm;
                        }
                        if (nla_put_s8(reply_skb, (3 as i32), (((*((((&raw mut ((*((((&raw mut (reg_tpc_info))) as *mut reg_tpc_power_info)).wrapping_offset((i) as isize))).reg_max)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i8))) != 0 {
                            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to put eirp_power\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_get_reg_tpc_info\0".as_ptr()) as *const u8));
                            status = (((4 as i32)) as u32);
                            __kforge_lbl = 5; continue '__kforge_sm;
                        }
                        chan_power_info = (((((((&raw mut ((*((((&raw mut (reg_tpc_info))) as *mut reg_tpc_power_info)).wrapping_offset((i) as isize))).chan_power_info)) as *mut chan_power_info)).wrapping_offset(((0 as i32)) as isize))) as *mut chan_power_info);
                        if (((((wlan_reg_is_6ghz_chan_freq((((*(chan_power_info)).chan_cfreq) as u16))) as i32)) != 0) && ((nla_put_u8(reply_skb, (4 as i32), ((*((((&raw mut (reg_tpc_info))) as *mut reg_tpc_power_info)).wrapping_offset((i) as isize))).power_type_6g)) != 0)) {
                            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to put power_type_6g\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_get_reg_tpc_info\0".as_ptr()) as *const u8));
                            status = (((4 as i32)) as u32);
                            __kforge_lbl = 5; continue '__kforge_sm;
                        }
                        if (nla_put_u8(reply_skb, (5 as i32), ((*((((&raw mut (reg_tpc_info))) as *mut reg_tpc_power_info)).wrapping_offset((i) as isize))).ap_constraint_power)) != 0 {
                            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to put ap_constraint_power\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_get_reg_tpc_info\0".as_ptr()) as *const u8));
                            status = (((4 as i32)) as u32);
                            __kforge_lbl = 5; continue '__kforge_sm;
                        }
                        __qdf_trace_noop((((51 as i32)) as u32), ((b"%d tpc for bssid %pM is_psd %d reg power %d 6ghz pwr type %d ap_constraint_power %d\0".as_ptr()) as *const u8), i, (((&raw mut ((*((((&raw mut (link_bssid))) as *mut qdf_mac_addr)).wrapping_offset((i) as isize))).bytes)) as *mut u8), ((((*((((&raw mut (reg_tpc_info))) as *mut reg_tpc_power_info)).wrapping_offset((i) as isize))).is_psd_power) as i32), (((*((((&raw mut ((*((((&raw mut (reg_tpc_info))) as *mut reg_tpc_power_info)).wrapping_offset((i) as isize))).reg_max)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), ((((*((((&raw mut (reg_tpc_info))) as *mut reg_tpc_power_info)).wrapping_offset((i) as isize))).power_type_6g) as i32), ((((*((((&raw mut (reg_tpc_info))) as *mut reg_tpc_power_info)).wrapping_offset((i) as isize))).ap_constraint_power) as i32));
                        levels_attr = nla_nest_start(reply_skb, (6 as i32));
                        if (!(!(levels_attr).is_null())) {
                            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to add QCA_WLAN_VENDOR_ATTR_TPC_PWR_LEVEL\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_get_reg_tpc_info\0".as_ptr()) as *const u8));
                            status = (((4 as i32)) as u32);
                            __kforge_lbl = 5; continue '__kforge_sm;
                        }
                        {
                            j = (0 as u32);
                            let mut __kf_first_2: bool = true;
                            '__kf_loop_2: loop {
                                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                if !(((j) < (((((*((((&raw mut (reg_tpc_info))) as *mut reg_tpc_power_info)).wrapping_offset((i) as isize))).num_pwr_levels) as u32)))) { break '__kf_loop_2; }
                                tpc_level = nla_nest_start(reply_skb, ((j) as i32));
                                if (!(!(tpc_level).is_null())) {
                                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tpc_level null. level %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_get_reg_tpc_info\0".as_ptr()) as *const u8), j);
                                    continue '__kf_loop_2;
                                }
                                chan_power_info = (((((((&raw mut ((*((((&raw mut (reg_tpc_info))) as *mut reg_tpc_power_info)).wrapping_offset((i) as isize))).chan_power_info)) as *mut chan_power_info)).wrapping_offset((j) as isize))) as *mut chan_power_info);
                                attr_id = (1 as i32);
                                if (nla_put_u32(reply_skb, attr_id, (*(chan_power_info)).chan_cfreq)) != 0 {
                                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to put chan_cfreq %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_get_reg_tpc_info\0".as_ptr()) as *const u8), (*(chan_power_info)).chan_cfreq);
                                    status = (((4 as i32)) as u32);
                                    __kforge_lbl = 5; continue '__kforge_sm;
                                }
                                attr_id = (2 as i32);
                                if (nla_put_s8(reply_skb, attr_id, (((*(chan_power_info)).tx_power) as i8))) != 0 {
                                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to put tx_power %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_get_reg_tpc_info\0".as_ptr()) as *const u8), (((*(chan_power_info)).tx_power) as i32));
                                    status = (((4 as i32)) as u32);
                                    __kforge_lbl = 5; continue '__kforge_sm;
                                }
                                __qdf_trace_noop((((51 as i32)) as u32), ((b"%d cfreq %d tx_power %d\0".as_ptr()) as *const u8), j, (*(chan_power_info)).chan_cfreq, (((*(chan_power_info)).tx_power) as i32));
                                nla_nest_end(reply_skb, tpc_level);
                            }
                        }
                        nla_nest_end(reply_skb, levels_attr);
                        nla_nest_end(reply_skb, tpc_attr);
                    }
                }
                nla_nest_end(reply_skb, tpc_links_attr);
                ret = cfg80211_vendor_cmd_reply(reply_skb);
                __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
                return ret;
                __kforge_lbl = 5;
                continue '__kforge_sm;
            }
            // label: free_skb
            5 => {
                if !(reply_skb).is_null() {
                    kfree_skb(reply_skb);
                }
                __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
                return qdf_status_to_os_return(status);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 460
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_get_reg_tpc_info(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut errno: i32 = __osif_vdev_sync_op_start((*(wdev)).netdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_cfg80211_get_reg_tpc_info\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_get_reg_tpc_info(wiphy, wdev, data, data_len);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_cfg80211_get_reg_tpc_info\0".as_ptr()) as *const u8));
    return errno;
}

