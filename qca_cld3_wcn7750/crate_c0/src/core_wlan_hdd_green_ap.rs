// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_green_ap
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_green_ap.c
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
    pub static wlan_hdd_sap_low_pwr_mode: [nla_policy; 5] = unsafe { { let mut __init: [nla_policy; 5] = core::mem::zeroed();
__init[1].r#type = (((1 as i32)) as u8);
__init } };
}
pub use __globals::wlan_hdd_sap_low_pwr_mode;

// source line 47
unsafe extern "C" fn hdd_green_ap_check_enable(mut hdd_ctx: *mut hdd_context, mut enable_green_ap: *mut bool) -> i32 {
    let mut num_sessions: u8 = 0 as u8;
    let mut mode: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    {
        mode = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = mode; let __nv = (__old).wrapping_add(1); mode = __nv; __old }; }
            if !(((((mode) as i32)) < ((18 as i32)))) { break '__kf_loop_1; }
            if ((((((mode) as i32)) == ((1 as i32)))) || (((((mode) as i32)) == ((3 as i32))))) {
                continue '__kf_loop_1;
            }
            status = policy_mgr_mode_specific_num_active_sessions((*(hdd_ctx)).psoc, ((mode) as u32), (((&raw mut (num_sessions))) as *mut u8));
            if ((status) != ((0 as u32))) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get num sessions for mode: %d\0".as_ptr()) as *const u8), ((b"hdd_green_ap_check_enable\0".as_ptr()) as *const u8), ((mode) as i32));
                return ((22 as i32)).wrapping_neg();
            } else {
                if (num_sessions) != 0 {
                    (*(enable_green_ap)) = ((0 as i32)) != 0;
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"active sessions for mode: %d is %d disable green AP\0".as_ptr()) as *const u8), ((mode) as i32), ((num_sessions) as i32));
                    return (0 as i32);
                }
            }
        }
    }
    (*(enable_green_ap)) = ((1 as i32)) != 0;
    return (0 as i32);
}

// source line 76
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_green_ap_add_sta(mut hdd_ctx: *mut hdd_context) {
    wlan_green_ap_add_sta((*(hdd_ctx)).pdev);
}

// source line 81
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_green_ap_del_sta(mut hdd_ctx: *mut hdd_context) {
    wlan_green_ap_del_sta((*(hdd_ctx)).pdev);
}

// source line 86
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_green_ap_enable_egap(mut hdd_ctx: *mut hdd_context) -> i32 {
    let mut status: u32 = ucfg_green_ap_enable_egap((*(hdd_ctx)).pdev);
    if (((0 as u32)) != (status)) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"enhance green ap is not enabled, status %d\0".as_ptr()) as *const u8), status);
        return qdf_status_to_os_return(status);
    }
    return (0 as i32);
}

// source line 100
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_green_ap_start_state_mc(mut hdd_ctx: *mut hdd_context, mut mode: u32, mut is_session_start: bool) -> i32 {
    let mut cfg: *mut hdd_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_config);
    let mut enable_green_ap: bool = ((0 as i32)) != 0;
    let mut num_sap_sessions: u8 = (0 as u8);
    let mut num_p2p_go_sessions: u8 = (0 as u8);
    let mut ret: u8 = (0 as u8);
    let mut status: u32 = 0 as u32;
    let mut bval: bool = ((0 as i32)) != 0;
    let mut ps_enable: u8 = 0 as u8;
    cfg = (*(hdd_ctx)).config;
    if (!(!(cfg).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL hdd config\0".as_ptr()) as *const u8), ((b"hdd_green_ap_start_state_mc\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    status = ucfg_mlme_get_vht_enable2x2((*(hdd_ctx)).psoc, (((&raw mut (bval))) as *mut bool));
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to get vht_enable2x2\0".as_ptr()) as *const u8), ((b"hdd_green_ap_start_state_mc\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(bval)) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b" 2x2 not enabled\0".as_ptr()) as *const u8));
    }
    if (((0 as u32)) != (ucfg_green_ap_get_ps_config((*(hdd_ctx)).pdev, (((&raw mut (ps_enable))) as *mut u8)))) {
        return (0 as i32);
    }
    if (!((ps_enable) != 0)) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Green AP not enabled\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    policy_mgr_mode_specific_num_active_sessions((*(hdd_ctx)).psoc, (((1 as i32)) as u32), (((&raw mut (num_sap_sessions))) as *mut u8));
    policy_mgr_mode_specific_num_active_sessions((*(hdd_ctx)).psoc, (((3 as i32)) as u32), (((&raw mut (num_p2p_go_sessions))) as *mut u8));
    match ((mode) as i128) {
        0 | 2 => '__kf_sw_1: {
            if (((!((num_sap_sessions) != 0))) && ((!((num_p2p_go_sessions) != 0)))) {
                return (0 as i32);
            }
            if is_session_start {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"Disabling Green AP\0".as_ptr()) as *const u8));
                ucfg_green_ap_set_ps_config((*(hdd_ctx)).pdev, (0 as u8));
                wlan_green_ap_stop((*(hdd_ctx)).pdev);
            } else {
                ret = ((hdd_green_ap_check_enable(hdd_ctx, (((&raw mut (enable_green_ap))) as *mut bool))) as u8);
                if (!((ret) != 0)) {
                    if enable_green_ap {
                        __qdf_trace_noop((((51 as i32)) as u32), ((b"Enabling Green AP\0".as_ptr()) as *const u8));
                        ucfg_green_ap_set_ps_config((*(hdd_ctx)).pdev, (((1 as i32)) as u8));
                        wlan_green_ap_start((*(hdd_ctx)).pdev);
                    }
                } else {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to check Green AP enable status\0".as_ptr()) as *const u8), ((b"hdd_green_ap_start_state_mc\0".as_ptr()) as *const u8));
                }
            }
            break '__kf_sw_1;
        },
        1 | 3 => '__kf_sw_1: {
            if is_session_start {
                ret = ((hdd_green_ap_check_enable(hdd_ctx, (((&raw mut (enable_green_ap))) as *mut bool))) as u8);
                if (!((ret) != 0)) {
                    if enable_green_ap {
                        __qdf_trace_noop((((51 as i32)) as u32), ((b"Enabling Green AP\0".as_ptr()) as *const u8));
                        ucfg_green_ap_set_ps_config((*(hdd_ctx)).pdev, (((1 as i32)) as u8));
                        wlan_green_ap_start((*(hdd_ctx)).pdev);
                    }
                } else {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to check Green AP enable status\0".as_ptr()) as *const u8), ((b"hdd_green_ap_start_state_mc\0".as_ptr()) as *const u8));
                }
            } else {
                if (((!((num_sap_sessions) != 0))) && ((!((num_p2p_go_sessions) != 0)))) {
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"Disabling Green AP\0".as_ptr()) as *const u8));
                    ucfg_green_ap_set_ps_config((*(hdd_ctx)).pdev, (0 as u8));
                    wlan_green_ap_stop((*(hdd_ctx)).pdev);
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
    return ((ret) as i32);
}

// source line 214
unsafe extern "C" fn wlan_hdd_enable_disable_dcs_cmd(mut psoc: *mut wlan_objmgr_psoc, mut mac_id: u32, mut vdev_id: u8, mut lp_flags: u8) {
    if ((((lp_flags) as i32)) == ((1 as i32))) {
        ucfg_config_dcs_disable(psoc, mac_id, (((2 as i32)) as u8));
    } else {
        ucfg_config_dcs_enable(psoc, mac_id, (((2 as i32)) as u8));
    }
    hdd_send_dcs_cmd(psoc, mac_id, vdev_id);
}

// source line 238
unsafe extern "C" fn __wlan_hdd_enter_sap_low_pwr_mode(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut lp_flags: u8 = 0 as u8;
    let mut len: u8 = 0 as u8;
    let mut cookie_id: u64 = 0 as u64;
    let mut status: u32 = 0 as u32;
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut ap_ctx: *mut hdd_ap_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_ap_ctx);
    let mut tb: [*mut nlattr; 5] = core::mem::zeroed::<[*mut nlattr; 5]>();
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut vdev_id: u8 = 0 as u8;
    let mut mac_id: u8 = 0 as u8;
    '__lbl_fail: {
        hdd_ctx = ((wiphy_priv(wiphy)) as *mut hdd_context);
        adapter = ((netdev_priv((((*(wdev)).netdev) as *const net_device))) as *mut hdd_adapter);
        ap_ctx = (((&raw mut ((*((*(adapter)).deflink)).session).ap)) as *mut hdd_ap_ctx);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*((*(wdev)).netdev)).name)) as *mut u8));
        if (wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (4 as i32), ((data) as *const nlattr), data_len, (((&raw const (wlan_hdd_sap_low_pwr_mode))) as *const nla_policy))) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid ATTR\0".as_ptr()) as *const u8), ((b"__wlan_hdd_enter_sap_low_pwr_mode\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: low power flag is not present\0".as_ptr()) as *const u8), ((b"__wlan_hdd_enter_sap_low_pwr_mode\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        lp_flags = nla_get_u8((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))) as *const nlattr));
        if ((((lp_flags) as i32)) > ((1 as i32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid state received\0".as_ptr()) as *const u8), ((b"__wlan_hdd_enter_sap_low_pwr_mode\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"state: %s\0".as_ptr()) as *const u8), (if ((((lp_flags) as i32)) == ((1 as i32))) { ((b"ENABLE\0".as_ptr()) as *mut u8) } else { ((b"DISABLE\0".as_ptr()) as *mut u8) }));
        status = ucfg_green_ap_ll_ps((*(hdd_ctx)).pdev, (*((*(adapter)).deflink)).vdev, ((lp_flags) as u32), ((*(ap_ctx)).sap_config).beacon_int, (((&raw mut (cookie_id))) as *mut u64));
        if ((status) != ((0 as u32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to send low latency power save cmd\0".as_ptr()) as *const u8), ((b"__wlan_hdd_enter_sap_low_pwr_mode\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Cookie id received : %llu\0".as_ptr()) as *const u8), cookie_id);
        vdev_id = wlan_vdev_get_id((*((*(adapter)).deflink)).vdev);
        status = policy_mgr_get_mac_id_by_session_id((*(hdd_ctx)).psoc, vdev_id, (((&raw mut (mac_id))) as *mut u8));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to get mac id\0".as_ptr()) as *const u8), ((b"__wlan_hdd_enter_sap_low_pwr_mode\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        wlan_hdd_enable_disable_dcs_cmd((*(hdd_ctx)).psoc, ((mac_id) as u32), vdev_id, lp_flags);
        if ((((lp_flags) as i32)) == ((1 as i32))) {
            wlan_ll_sap_set_cur_freq_unused_cu((*(hdd_ctx)).psoc, vdev_id, (0 as u32));
        }
        len = (((((16 as u64)) as i32)) as u8);
        { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((8u64)) as i32))) as u8)); len = __nv; __nv };
        skb = cfg80211_vendor_cmd_alloc_reply_skb(wiphy, ((len) as i32));
        if (!(!(skb).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: skb allocation failed\0".as_ptr()) as *const u8), ((b"__wlan_hdd_enter_sap_low_pwr_mode\0".as_ptr()) as *const u8));
            return ((12 as i32)).wrapping_neg();
        }
        if (wlan_cfg80211_nla_put_u64(skb, (2 as i32), cookie_id)) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_put for cookie id failed\0".as_ptr()) as *const u8), ((b"__wlan_hdd_enter_sap_low_pwr_mode\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        cfg80211_vendor_cmd_reply(skb);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
        return (0 as i32);
    } // label: fail
    kfree_skb(skb);
    return (0 as i32);
    0 as i32
}

// source line 332
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_enter_sap_low_pwr_mode(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut errno: i32 = 0 as i32;
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    errno = __osif_vdev_sync_op_start((*(wdev)).netdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_enter_sap_low_pwr_mode\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_enter_sap_low_pwr_mode(wiphy, wdev, data, data_len);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_enter_sap_low_pwr_mode\0".as_ptr()) as *const u8));
    return (0 as i32);
}

// source line 351
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_send_green_ap_ll_ps_event(mut vdev: *mut wlan_objmgr_vdev, mut ll_ps_param: *mut wlan_green_ap_ll_ps_event_param) -> u32 {
    let mut index: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    let mut len: u32 = 0 as u32;
    let mut osif_priv: *mut vdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_osif_priv);
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    '__lbl_nla_put_failure: {
        index = (59 as i32);
        status = (0 as u32);
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: VDEV is NULL\0".as_ptr()) as *const u8), ((b"wlan_hdd_send_green_ap_ll_ps_event\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        osif_priv = wlan_vdev_get_ospriv(vdev);
        if (!(!(osif_priv).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: OSIF priv is NULL\0".as_ptr()) as *const u8), ((b"wlan_hdd_send_green_ap_ll_ps_event\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*((*((*(osif_priv)).wdev)).netdev)).name)) as *mut u8));
        len = (((((16 as u64)) as i32)) as u32);
        { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((8u64)) as i32))) as u32)); len = __nv; __nv };
        { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((8u64)) as i32))) as u32)); len = __nv; __nv };
        { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((2u64)) as i32))) as u32)); len = __nv; __nv };
        skb = cfg80211_vendor_event_alloc((*((*(osif_priv)).wdev)).wiphy, (*(osif_priv)).wdev, ((len) as i32), index, ((qdf_mem_malloc_flags()) as u32));
        if (!(!(skb).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: skb allocation failed\0".as_ptr()) as *const u8), ((b"wlan_hdd_send_green_ap_ll_ps_event\0".as_ptr()) as *const u8));
            return (((2 as i32)) as u32);
        }
        if (wlan_cfg80211_nla_put_u64(skb, (2 as i32), (((*(ll_ps_param)).dialog_token) as u64))) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_put failed\0".as_ptr()) as *const u8), ((b"wlan_hdd_send_green_ap_ll_ps_event\0".as_ptr()) as *const u8));
            status = (((16 as i32)) as u32);
            break '__lbl_nla_put_failure;
        }
        if (wlan_cfg80211_nla_put_u64(skb, (3 as i32), (*(ll_ps_param)).next_tsf)) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_put failed for next tsf\0".as_ptr()) as *const u8), ((b"wlan_hdd_send_green_ap_ll_ps_event\0".as_ptr()) as *const u8));
            status = (((16 as i32)) as u32);
            break '__lbl_nla_put_failure;
        }
        if (nla_put_u16(skb, (4 as i32), (*(ll_ps_param)).bcn_mult)) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_put for BI multiplier failed\0".as_ptr()) as *const u8), ((b"wlan_hdd_send_green_ap_ll_ps_event\0".as_ptr()) as *const u8));
            status = (((16 as i32)) as u32);
            break '__lbl_nla_put_failure;
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"next_tsf : %llu, cookie: %u beacon multiplier: %u\0".as_ptr()) as *const u8), (*(ll_ps_param)).next_tsf, (*(ll_ps_param)).dialog_token, (((*(ll_ps_param)).bcn_mult) as i32));
        cfg80211_vendor_event(skb, ((qdf_mem_malloc_flags()) as u32));
        __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
        return status;
    } // label: nla_put_failure
    kfree_skb(skb);
    return status;
    0 as u32
}

// source line 427
#[unsafe(no_mangle)]
pub unsafe extern "C" fn green_ap_register_hdd_callback(mut pdev: *mut wlan_objmgr_pdev, mut hdd_cback: *mut green_ap_hdd_callback) -> u32 {
    let mut green_ap_ctx: *mut wlan_pdev_green_ap_ctx = ((wlan_objmgr_pdev_get_comp_private_obj(pdev, (((22 as i32)) as u32))) as *mut wlan_pdev_green_ap_ctx);
    if (!(!(green_ap_ctx).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: green ap context obtained is NULL\0".as_ptr()) as *const u8), ((b"green_ap_register_hdd_callback\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    (*(green_ap_ctx)).hdd_cback = (*(hdd_cback));
    return (0 as u32);
}

