// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_he
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_he.c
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
    pub static wlan_hdd_sr_policy: [nla_policy; 4] = unsafe { { let mut __init: [nla_policy; 4] = core::mem::zeroed();
__init[1].r#type = (((1 as i32)) as u8);
__init[2].r#type = (((8 as i32)) as u8);
__init[3].r#type = (((8 as i32)) as u8);
__init } };
    pub static qca_wlan_vendor_srp_param_policy: [nla_policy; 9] = unsafe { { let mut __init: [nla_policy; 9] = core::mem::zeroed();
__init[1].r#type = (((6 as i32)) as u8);
__init[2].r#type = (((6 as i32)) as u8);
__init[3].r#type = (((1 as i32)) as u8);
__init[4].r#type = (((1 as i32)) as u8);
__init[5].r#type = (((1 as i32)) as u8);
__init[6].r#type = (((14 as i32)) as u8);
__init[7].r#type = (((14 as i32)) as u8);
__init[8].r#type = (((3 as i32)) as u8);
__init } };
}
pub use __globals::wlan_hdd_sr_policy;
use __globals::qca_wlan_vendor_srp_param_policy;

// source line 66
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_update_tgt_he_cap(mut hdd_ctx: *mut hdd_context, mut cfg: *mut wma_tgt_cfg) {
    let mut status: u32 = 0 as u32;
    let mut he_cap_ini: sDot11fIEhe_cap = { let mut __init: sDot11fIEhe_cap = core::mem::zeroed();
__init.present = (0 as u8);
__init };
    let mut value: u8 = (0 as u8);
    status = ucfg_mlme_cfg_get_vht_tx_bfee_ant_supp((*(hdd_ctx)).psoc, (((&raw mut (value))) as *mut u8));
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to get tx_bfee_ant_supp\0".as_ptr()) as *const u8), ((b"hdd_update_tgt_he_cap\0".as_ptr()) as *const u8));
    }
    sDot11fIEhe_cap::__bf_set_bfee_sts_lt_80((((&raw mut (he_cap_ini))) as *mut sDot11fIEhe_cap), ((value) as u32));
    sDot11fIEhe_cap::__bf_set_bfee_sts_gt_80((((&raw mut (he_cap_ini))) as *mut sDot11fIEhe_cap), ((value) as u32));
    sme_update_tgt_he_cap((*(hdd_ctx)).mac_handle, cfg, (((&raw mut (he_cap_ini))) as *mut sDot11fIEhe_cap));
    ucfg_mlme_update_tgt_he_cap((*(hdd_ctx)).psoc, cfg);
}

// source line 85
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_check_11ax_support(mut beacon: *mut hdd_beacon_data, mut config: *mut sap_config) {
    let mut ie: *const u8 = wlan_get_ext_ie_ptr_from_ext_id(((b"#\0".as_ptr()) as *const u8), (((1 as i32)) as u8), (((*(beacon)).tail) as *const u8), (((*(beacon)).tail_len) as u16));
    if !(ie).is_null() {
        (*(config)).SapHw_mode = (((2048 as i32)) as u32);
    }
}

// source line 96
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_update_he_cap_in_cfg(mut hdd_ctx: *mut hdd_context) -> i32 {
    let mut val: u32 = 0 as u32;
    let mut val1: u32 = (0 as u32);
    let mut status: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut enable_ul_ofdma: u8 = 0 as u8;
    let mut enable_ul_mimo: u8 = 0 as u8;
    status = ucfg_mlme_cfg_get_he_ul_mumimo((*(hdd_ctx)).psoc, (((&raw mut (val))) as *mut u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not get CFG_HE_UL_MUMIMO\0".as_ptr()) as *const u8), ((b"hdd_update_he_cap_in_cfg\0".as_ptr()) as *const u8));
        return qdf_status_to_os_return(status);
    }
    ret = ((ucfg_mlme_cfg_get_enable_ul_mimo((*(hdd_ctx)).psoc, (((&raw mut (enable_ul_mimo))) as *mut u8))) as i32);
    if (ret) != 0 {
        return ret;
    }
    ret = ((ucfg_mlme_cfg_get_enable_ul_ofdm((*(hdd_ctx)).psoc, (((&raw mut (enable_ul_ofdma))) as *mut u8))) as i32);
    if (ret) != 0 {
        return ret;
    }
    if (((((val) & ((((1 as i32)) as u32)))) != 0) || ((((((val) >> (((1 as i32)) as u32))) & ((((1 as i32)) as u32)))) != 0)) {
        val1 = ((((((enable_ul_mimo) as i32)) & ((1 as i32)))) as u32);
    }
    if (((((val) >> (((1 as i32)) as u32))) & ((((1 as i32)) as u32)))) != 0 {
        { let __old = val1; let __nv = (__old | (((((((((enable_ul_ofdma) as i32)) & ((1 as i32)))) << (((1 as i32)) as u32))) as u32))); val1 = __nv; __nv };
    }
    ret = ((ucfg_mlme_cfg_set_he_ul_mumimo((*(hdd_ctx)).psoc, val1)) as i32);
    return ret;
}

// source line 143
unsafe extern "C" fn __wlan_hdd_cfg80211_get_he_cap(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut ret: i32 = 0 as i32;
    let mut status: u32 = 0 as u32;
    let mut reply_skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut nl_buf_len: u32 = 0 as u32;
    let mut he_cap: he_capability = core::mem::zeroed::<he_capability>();
    let mut he_supported: u8 = 0 as u8;
    '__lbl_nla_put_failure: {
        '__lbl_end: {
            hdd_ctx = ((wiphy_priv(wiphy)) as *mut hdd_context);
            he_supported = (0 as u8);
            __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
            if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_get_he_cap\0".as_ptr()) as *const u8));
                return ((1 as i32)).wrapping_neg();
            }
            ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_get_he_cap\0".as_ptr()) as *const u8));
            if (((0 as i32)) != (ret)) {
                return ret;
            }
            nl_buf_len = (((((16 as u64)) as i32)) as u32);
            if sme_is_feature_supported_by_fw((((13 as i32)) as u32)) {
                he_supported = (((1 as i32)) as u8);
                status = wma_get_he_capabilities((((&raw mut (he_cap))) as *mut he_capability));
                if (((0 as u32)) != (status)) {
                    return ((22 as i32)).wrapping_neg();
                }
            } else {
                qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: 11AX: HE not supported, send only QCA_WLAN_VENDOR_ATTR_HE_SUPPORTED\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_get_he_cap\0".as_ptr()) as *const u8));
            }
            if (he_supported) != 0 {
                { let __old = nl_buf_len; let __nv = __old.wrapping_add((((89 as u64)) as u32)); nl_buf_len = __nv; __nv };
            } else {
                { let __old = nl_buf_len; let __nv = __old.wrapping_add((((5 as u64)) as u32)); nl_buf_len = __nv; __nv };
            }
            qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: 11AX: he_supported: %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_get_he_cap\0".as_ptr()) as *const u8), ((he_supported) as i32));
            reply_skb = cfg80211_vendor_cmd_alloc_reply_skb(wiphy, ((nl_buf_len) as i32));
            if (!(!(reply_skb).is_null())) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Allocate reply_skb failed\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_get_he_cap\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            if (nla_put_u8(reply_skb, (1 as i32), he_supported)) != 0 {
                break '__lbl_nla_put_failure;
            }
            if (((0 as i32)) == (((he_supported) as i32))) {
                break '__lbl_end;
            }
            if (((((((((((nla_put_u32(reply_skb, (3 as i32), (he_cap).mac_cap)) != 0) || ((nla_put_u32(reply_skb, (4 as i32), (he_cap).mcs)) != 0))) || ((nla_put_u32(reply_skb, (5 as i32), ((he_cap).ppet).numss_m1)) != 0))) || ((nla_put_u32(reply_skb, (6 as i32), ((he_cap).ppet).ru_bit_mask)) != 0))) || ((nla_put(reply_skb, (2 as i32), (((12 as u64)) as i32), (((((&raw mut (he_cap).phy_cap)) as *mut u32)) as *const core::ffi::c_void))) != 0))) || ((nla_put(reply_skb, (7 as i32), (((32 as u64)) as i32), (((((&raw mut ((he_cap).ppet).ppet16_ppet8_ru3_ru0)) as *mut u32)) as *const core::ffi::c_void))) != 0)) {
                break '__lbl_nla_put_failure;
            }
        } // label: end
        ret = cfg80211_vendor_cmd_reply(reply_skb);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
        return ret;
    } // label: nla_put_failure
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla put fail\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_get_he_cap\0".as_ptr()) as *const u8));
    kfree_skb(reply_skb);
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 233
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_get_he_cap(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut errno: i32 = __osif_psoc_sync_op_start(wiphy_dev(wiphy), (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"wlan_hdd_cfg80211_get_he_cap\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_get_he_cap(wiphy, wdev, data, data_len);
    __osif_psoc_sync_op_stop(psoc_sync, ((b"wlan_hdd_cfg80211_get_he_cap\0".as_ptr()) as *const u8));
    return errno;
}

// source line 254
unsafe extern "C" fn hdd_sr_event_convert_reason_code(mut sr_osif_rc: u32, mut sr_nl_rc: *mut u32) -> u32 {
    let mut status: u32 = (0 as u32);
    match ((sr_osif_rc) as i128) {
        0 => '__kf_sw_1: {
            (*(sr_nl_rc)) = (0 as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (*(sr_nl_rc)) = (((1 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            status = (((4 as i32)) as u32);
        },
    }
    return status;
}

// source line 274
unsafe extern "C" fn hdd_sr_event_convert_operation(mut sr_osif_oper: u32, mut sr_nl_oper: *mut u32) -> u32 {
    let mut status: u32 = (0 as u32);
    match ((sr_osif_oper) as i128) {
        0 => '__kf_sw_1: {
            (*(sr_nl_oper)) = (((2 as i32)) as u32);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            (*(sr_nl_oper)) = (((3 as i32)) as u32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            (*(sr_nl_oper)) = (((9 as i32)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            status = (((4 as i32)) as u32);
        },
    }
    return status;
}

// source line 296
unsafe extern "C" fn hdd_sr_pack_suspend_resume_event(mut skb: *mut sk_buff, mut sr_nl_oper: u32, mut sr_nl_rc: u32, mut srg_max_pd_offset: u8, mut srg_min_pd_offset: u8, mut non_srg_max_pd_offset: u8) -> u32 {
    let mut attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut status: u32 = 0 as u32;
    '__lbl_sr_events_end: {
        status = (((5 as i32)) as u32);
        if ((((((sr_nl_rc) != ((((1 as i32)) as u32)))) && (((sr_nl_rc) != ((0 as u32)))))) || (((((sr_nl_oper) != ((((2 as i32)) as u32)))) && (((sr_nl_oper) != ((((3 as i32)) as u32))))))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SR operation is invalid\0".as_ptr()) as *const u8), ((b"hdd_sr_pack_suspend_resume_event\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_sr_events_end;
        }
        if (nla_put_u8(skb, (1 as i32), ((sr_nl_oper) as u8))) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to put attr SR Operation\0".as_ptr()) as *const u8), ((b"hdd_sr_pack_suspend_resume_event\0".as_ptr()) as *const u8));
            break '__lbl_sr_events_end;
        }
        attr = nla_nest_start(skb, (2 as i32));
        if (!(!(attr).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nesting failed\0".as_ptr()) as *const u8), ((b"hdd_sr_pack_suspend_resume_event\0".as_ptr()) as *const u8));
            break '__lbl_sr_events_end;
        }
        if (nla_put_u32(skb, (8 as i32), sr_nl_rc)) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to put attr SR Reascon Code\0".as_ptr()) as *const u8), ((b"hdd_sr_pack_suspend_resume_event\0".as_ptr()) as *const u8));
            break '__lbl_sr_events_end;
        }
        if ((((sr_nl_rc) == ((0 as u32)))) && (((sr_nl_oper) == ((((3 as i32)) as u32))))) {
            if (nla_put_u32(skb, (3 as i32), ((srg_min_pd_offset) as u32))) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: srg_pd_min_offset put fail\0".as_ptr()) as *const u8), ((b"hdd_sr_pack_suspend_resume_event\0".as_ptr()) as *const u8));
                break '__lbl_sr_events_end;
            }
            if (nla_put_u32(skb, (4 as i32), ((srg_max_pd_offset) as u32))) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: srg_pd_min_offset put fail\0".as_ptr()) as *const u8), ((b"hdd_sr_pack_suspend_resume_event\0".as_ptr()) as *const u8));
                break '__lbl_sr_events_end;
            }
            if (nla_put_u32(skb, (5 as i32), ((non_srg_max_pd_offset) as u32))) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: non_srg_pd_offset put fail\0".as_ptr()) as *const u8), ((b"hdd_sr_pack_suspend_resume_event\0".as_ptr()) as *const u8));
                break '__lbl_sr_events_end;
            }
        }
        status = (0 as u32);
        nla_nest_end(skb, attr);
    } // label: sr_events_end
    return status;
    0 as u32
}

// source line 363
unsafe extern "C" fn hdd_sr_osif_events(mut vdev: *mut wlan_objmgr_vdev, mut sr_osif_oper: u32, mut sr_osif_rc: u32) {
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut wdev: *mut wireless_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wireless_dev);
    let mut wiphy: *mut wiphy = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wiphy);
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut idx: u32 = (((57 as i32)) as u32);
    let mut len: u32 = (((((16 as u64)) as i32)) as u32);
    let mut non_srg_max_pd_offset: u8 = (0 as u8);
    let mut srg_max_pd_offset: u8 = (0 as u8);
    let mut srg_min_pd_offset: u8 = (0 as u8);
    let mut status: u32 = 0 as u32;
    let mut sr_nl_oper: u32 = 0 as u32;
    let mut sr_nl_rc: u32 = 0 as u32;
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Null VDEV\0".as_ptr()) as *const u8), ((b"hdd_sr_osif_events\0".as_ptr()) as *const u8));
        return;
    }
    link_info = wlan_hdd_get_link_info_from_objmgr(vdev);
    if (!(!(link_info).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Null adapter\0".as_ptr()) as *const u8), ((b"hdd_sr_osif_events\0".as_ptr()) as *const u8));
        return;
    }
    adapter = (*(link_info)).adapter;
    wlan_vdev_mlme_get_srg_pd_offset(vdev, (((&raw mut (srg_max_pd_offset))) as *mut u8), (((&raw mut (srg_min_pd_offset))) as *mut u8));
    non_srg_max_pd_offset = wlan_vdev_mlme_get_non_srg_pd_offset(vdev);
    status = hdd_sr_event_convert_operation(sr_osif_oper, (((&raw mut (sr_nl_oper))) as *mut u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid SR Operation: %d\0".as_ptr()) as *const u8), ((b"hdd_sr_osif_events\0".as_ptr()) as *const u8), sr_osif_oper);
        return;
    }
    status = hdd_sr_event_convert_reason_code(sr_osif_rc, (((&raw mut (sr_nl_rc))) as *mut u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid SR Reason Code: %d\0".as_ptr()) as *const u8), ((b"hdd_sr_osif_events\0".as_ptr()) as *const u8), sr_osif_rc);
        return;
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"SR Operation: %u SR Reason Code: %u\0".as_ptr()) as *const u8), sr_nl_oper, sr_nl_rc);
    match ((sr_nl_oper) as i128) {
        2 | 3 => '__kf_sw_1: {
            if ((((sr_nl_rc) == ((((1 as i32)) as u32)))) || (((sr_nl_rc) == ((0 as u32))))) {
                wiphy = (*((*(adapter)).hdd_ctx)).wiphy;
                wdev = (((&raw mut (*(adapter)).wdev)) as *mut wireless_dev);
                { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((1u64)) as i32))) as u32)); len = __nv; __nv };
                { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((4u64)) as i32))) as u32)); len = __nv; __nv };
                { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((0 as i32))) as u32)); len = __nv; __nv };
                if ((((sr_nl_rc) == ((0 as u32)))) && (((sr_nl_oper) == ((((3 as i32)) as u32))))) {
                    { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((4u64)) as i32))) as u32)); len = __nv; __nv };
                    { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((4u64)) as i32))) as u32)); len = __nv; __nv };
                    { let __old = len; let __nv = __old.wrapping_add(((nla_total_size((((4u64)) as i32))) as u32)); len = __nv; __nv };
                }
                skb = cfg80211_vendor_event_alloc(wiphy, wdev, ((len) as i32), ((idx) as i32), (3264 as u32));
                if (!(!(skb).is_null())) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_cfg80211_vendor_event_alloc failed\0".as_ptr()) as *const u8), ((b"hdd_sr_osif_events\0".as_ptr()) as *const u8));
                    return;
                }
                status = hdd_sr_pack_suspend_resume_event(skb, sr_nl_oper, sr_nl_rc, srg_max_pd_offset, srg_min_pd_offset, non_srg_max_pd_offset);
                if (((0 as u32)) != (status)) {
                    kfree_skb(skb);
                    return;
                }
                cfg80211_vendor_event(skb, (3264 as u32));
                __qdf_trace_noop((((51 as i32)) as u32), ((b"SR cfg80211 event is sent\0".as_ptr()) as *const u8));
            } else {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"SR Reason code not supported\0".as_ptr()) as *const u8));
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"SR Operation not supported\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
    }
}

// source line 463
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sr_register_callbacks(mut hdd_ctx: *mut hdd_context) {
    ucfg_spatial_reuse_register_cb((*(hdd_ctx)).psoc, Some(hdd_sr_osif_events));
}

// source line 468
unsafe extern "C" fn hdd_get_srp_stats_len() -> i32 {
    let mut stats: cdp_pdev_obss_pd_stats_tlv = core::mem::zeroed::<cdp_pdev_obss_pd_stats_tlv>();
    let mut len: u32 = (((((16 as u64)) as i32)) as u32);
    { let __old = len; let __nv = __old.wrapping_add(((((((((((((nla_total_size((((4u64)) as i32))).wrapping_add(nla_total_size((((4u64)) as i32))))).wrapping_add(nla_total_size((((4u64)) as i32))))).wrapping_add(nla_total_size((((4u64)) as i32))))).wrapping_add(nla_total_size((((4u64)) as i32))))).wrapping_add(nla_total_size((((4u64)) as i32))))) as u32)); len = __nv; __nv };
    return ((len) as i32);
}

// source line 483
unsafe extern "C" fn hdd_get_srp_param_len() -> i32 {
    let mut len: u32 = (((((16 as u64)) as i32)) as u32);
    { let __old = len; let __nv = __old.wrapping_add(((((((((((nla_total_size((((1u64)) as i32))).wrapping_add(nla_total_size((((1u64)) as i32))))).wrapping_add(nla_total_size((((1u64)) as i32))))).wrapping_add(nla_total_size((((1u64)) as i32))))).wrapping_add(nla_total_size((((1u64)) as i32))))) as u32)); len = __nv; __nv };
    return ((len) as i32);
}

// source line 497
unsafe extern "C" fn hdd_add_param_info(mut skb: *mut sk_buff, mut srg_max_pd_offset: u8, mut srg_min_pd_offset: u8, mut non_srg_pd_offset: u8, mut sr_ctrl: u8, mut idx: i32) -> i32 {
    let mut nla_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut non_srg_obss_pd_disallow: bool = false;
    let mut hesega_val_15_enable: bool = false;
    '__lbl_fail: {
        non_srg_obss_pd_disallow = (((((sr_ctrl) as i32)) & ((2 as i32)))) != 0;
        hesega_val_15_enable = (((((sr_ctrl) as i32)) & ((16 as i32)))) != 0;
        nla_attr = nla_nest_start(skb, idx);
        if (!(!(nla_attr).is_null())) {
            break '__lbl_fail;
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"SR params of connected AP srg_max_pd_offset %d srg_min_pd_offset %d non_srg_pd_offset %d non_srg_obss_pd_disallow %d hesega_val_15_enable %d\0".as_ptr()) as *const u8), ((srg_max_pd_offset) as i32), ((srg_min_pd_offset) as i32), ((non_srg_pd_offset) as i32), ((non_srg_obss_pd_disallow) as i32), ((hesega_val_15_enable) as i32));
        if (nla_put_u32(skb, (3 as i32), ((srg_min_pd_offset) as u32))) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: srg_pd_min_offset put fail\0".as_ptr()) as *const u8), ((b"hdd_add_param_info\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        if (nla_put_u32(skb, (4 as i32), ((srg_max_pd_offset) as u32))) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: srg_pd_min_offset put fail\0".as_ptr()) as *const u8), ((b"hdd_add_param_info\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        if (nla_put_u32(skb, (5 as i32), ((non_srg_pd_offset) as u32))) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: non_srg_pd_offset put fail\0".as_ptr()) as *const u8), ((b"hdd_add_param_info\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        if (((((non_srg_obss_pd_disallow) as i32)) != 0) && ((nla_put_flag(skb, (2 as i32))) != 0)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: non_srg_obss_pd_disallow put fail or enabled\0".as_ptr()) as *const u8), ((b"hdd_add_param_info\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        if (((((hesega_val_15_enable) as i32)) != 0) && ((nla_put_flag(skb, (1 as i32))) != 0)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: hesega_val_15_enable put fail or disabled\0".as_ptr()) as *const u8), ((b"hdd_add_param_info\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        nla_nest_end(skb, nla_attr);
        return (0 as i32);
    } // label: fail
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 550
unsafe extern "C" fn hdd_add_stats_info(mut skb: *mut sk_buff, mut stats: *mut cdp_pdev_obss_pd_stats_tlv) -> i32 {
    let mut nla_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    '__lbl_fail: {
        nla_attr = nla_nest_start(skb, (3 as i32));
        if (!(!(nla_attr).is_null())) {
            break '__lbl_fail;
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"SR stats - srg: ppdu_success %d tried %d opportunities %d non-srg: ppdu_success %d tried %d opportunities %d\0".as_ptr()) as *const u8), (*(stats)).num_srg_ppdu_success, (*(stats)).num_srg_ppdu_tried, (*(stats)).num_srg_opportunities, (*(stats)).num_non_srg_ppdu_success, (*(stats)).num_non_srg_ppdu_tried, (*(stats)).num_non_srg_opportunities);
        if (nla_put_u32(skb, (6 as i32), (*(stats)).num_srg_ppdu_success)) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: num_srg_ppdu_success put fail\0".as_ptr()) as *const u8), ((b"hdd_add_stats_info\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        if (nla_put_u32(skb, (5 as i32), (*(stats)).num_srg_ppdu_tried)) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: num_srg_ppdu_tried put fail\0".as_ptr()) as *const u8), ((b"hdd_add_stats_info\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        if (nla_put_u32(skb, (4 as i32), (*(stats)).num_srg_opportunities)) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: num_srg_opportunities put fail\0".as_ptr()) as *const u8), ((b"hdd_add_stats_info\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        if (nla_put_u32(skb, (3 as i32), (*(stats)).num_non_srg_ppdu_success)) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: num_non_srg_ppdu_success put fail\0".as_ptr()) as *const u8), ((b"hdd_add_stats_info\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        if (nla_put_u32(skb, (2 as i32), (*(stats)).num_non_srg_ppdu_tried)) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: num_non_srg_ppdu_tried put fail\0".as_ptr()) as *const u8), ((b"hdd_add_stats_info\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        if (nla_put_u32(skb, (1 as i32), (*(stats)).num_non_srg_opportunities)) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: num_non_srg_opportunities put fail\0".as_ptr()) as *const u8), ((b"hdd_add_stats_info\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        nla_nest_end(skb, nla_attr);
        return (0 as i32);
    } // label: fail
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 610
unsafe extern "C" fn hdd_get_sr_stats(mut hdd_ctx: *mut hdd_context, mut mac_id: u8, mut stats: *mut cdp_pdev_obss_pd_stats_tlv) -> i32 {
    let mut soc: *mut cdp_soc_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_soc_t);
    let mut pdev_id: u8 = 0 as u8;
    let mut req: cdp_txrx_stats_req = { let mut __init: cdp_txrx_stats_req = core::mem::zeroed();
__init.stats = (0 as u32);
__init };
    soc = ((__cds_get_context((((71 as i32)) as u32), ((b"hdd_get_sr_stats\0".as_ptr()) as *const u8))) as *mut cdp_soc_t);
    if (!(!(soc).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid soc\0".as_ptr()) as *const u8), ((b"hdd_get_sr_stats\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (req).mac_id = mac_id;
    pdev_id = wlan_objmgr_pdev_get_pdev_id((*(hdd_ctx)).pdev);
    cdp_get_pdev_obss_pd_stats(soc, pdev_id, stats, (((&raw mut (req))) as *mut cdp_txrx_stats_req));
    if (!(!(stats).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid stats\0".as_ptr()) as *const u8), ((b"hdd_get_sr_stats\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 633
unsafe extern "C" fn hdd_clear_sr_stats(mut hdd_ctx: *mut hdd_context, mut mac_id: u8) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut soc: *mut cdp_soc_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdp_soc_t);
    let mut pdev_id: u8 = 0 as u8;
    let mut req: cdp_txrx_stats_req = { let mut __init: cdp_txrx_stats_req = core::mem::zeroed();
__init.stats = (0 as u32);
__init };
    soc = ((__cds_get_context((((71 as i32)) as u32), ((b"hdd_clear_sr_stats\0".as_ptr()) as *const u8))) as *mut cdp_soc_t);
    if (!(!(soc).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid soc\0".as_ptr()) as *const u8), ((b"hdd_clear_sr_stats\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    (req).mac_id = mac_id;
    pdev_id = wlan_objmgr_pdev_get_pdev_id((*(hdd_ctx)).pdev);
    status = cdp_clear_pdev_obss_pd_stats(soc, pdev_id, (((&raw mut (req))) as *mut cdp_txrx_stats_req));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Unable to clear stats\0".as_ptr()) as *const u8), ((b"hdd_clear_sr_stats\0".as_ptr()) as *const u8));
        return ((11 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 663
unsafe extern "C" fn hdd_check_mode_support_for_sr(mut adapter: *mut hdd_adapter, mut sr_ctrl: u8) -> bool {
    if (((((*(adapter)).device_mode) == ((0 as u32)))) && ((((!(hdd_cm_is_vdev_connected((*(adapter)).deflink)))) || ((((((((sr_ctrl) as i32)) & ((2 as i32)))) != 0) && ((!((((((sr_ctrl) as i32)) & ((8 as i32)))) != 0)))))))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mode %d doesn't supports SR\0".as_ptr()) as *const u8), ((b"hdd_check_mode_support_for_sr\0".as_ptr()) as *const u8), (*(adapter)).device_mode);
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 686
unsafe extern "C" fn __wlan_hdd_cfg80211_sr_operations(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut id: u32 = 0 as u32;
    let mut is_sr_enable: bool = false;
    let mut non_srg_sr_disallowed: bool = false;
    let mut srg_info_present: bool = false;
    let mut srg_pd_threshold: i32 = 0 as i32;
    let mut non_srg_pd_threshold: i32 = 0 as i32;
    let mut sr_he_siga_val15_allowed: u8 = 0 as u8;
    let mut mac_id: u8 = 0 as u8;
    let mut sr_ctrl: u8 = 0 as u8;
    let mut non_srg_max_pd_offset: u8 = 0 as u8;
    let mut srg_min_pd_offset: u8 = 0 as u8;
    let mut srg_max_pd_offset: u8 = 0 as u8;
    let mut nl_buf_len: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut tb: [*mut nlattr; 4] = core::mem::zeroed::<[*mut nlattr; 4]>();
    let mut tb2: [*mut nlattr; 9] = core::mem::zeroed::<[*mut nlattr; 9]>();
    let mut sr_oper: u32 = 0 as u32;
    let mut sr_oper_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut sr_param_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut stats: cdp_pdev_obss_pd_stats_tlv = core::mem::zeroed::<cdp_pdev_obss_pd_stats_tlv>();
    let mut sr_device_modes: u8 = 0 as u8;
    '__lbl_exit: {
        is_sr_enable = ((0 as i32)) != 0;
        non_srg_sr_disallowed = ((0 as i32)) != 0;
        srg_info_present = ((0 as i32)) != 0;
        srg_pd_threshold = (0 as i32);
        non_srg_pd_threshold = (0 as i32);
        sr_he_siga_val15_allowed = (((1 as i32)) as u8);
        srg_min_pd_offset = (0 as u8);
        srg_max_pd_offset = (0 as u8);
        hdd_ctx = ((wiphy_priv(wiphy)) as *mut hdd_context);
        adapter = ((netdev_priv((((*(wdev)).netdev) as *const net_device))) as *mut hdd_adapter);
        tb2 = { let mut __init: [*mut nlattr; 9] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
__init };
        __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*((*(wdev)).netdev)).name)) as *mut u8));
        ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_sr_operations\0".as_ptr()) as *const u8));
        if (ret) != 0 {
            return ret;
        }
        if (((((((5 as i32)) as u32)) == (hdd_get_conparam()))) || ((((((4 as i32)) as u32)) == (hdd_get_conparam())))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM or Monitor mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_sr_operations\0".as_ptr()) as *const u8));
            return ((1 as i32)).wrapping_neg();
        }
        vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((5 as i32)) as u32), ((b"__wlan_hdd_cfg80211_sr_operations\0".as_ptr()) as *const u8));
        if (!(!(vdev).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Null VDEV\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_sr_operations\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        ucfg_mlme_get_sr_enable_modes((*(hdd_ctx)).psoc, (((&raw mut (sr_device_modes))) as *mut u8));
        if (!((((((sr_device_modes) as i32)) & ((((1 as i32)) << (((*(adapter)).device_mode) as u32))))) != 0)) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"SR operation not allowed for mode %d\0".as_ptr()) as *const u8), (*(adapter)).device_mode);
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        if (((*(hdd_ctx)).driver_status) == ((((2 as i32)) as u32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Driver Modules are closed\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_sr_operations\0".as_ptr()) as *const u8));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        if (!(sme_is_feature_supported_by_fw((((13 as i32)) as u32)))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: 11AX is not supported\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_sr_operations\0".as_ptr()) as *const u8));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        status = ucfg_spatial_reuse_operation_allowed((*(hdd_ctx)).psoc, vdev);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SR operations not allowed status: %u\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_sr_operations\0".as_ptr()) as *const u8), status);
            __hdd_objmgr_put_vdev_by_user(vdev, (((5 as i32)) as u32), ((b"__wlan_hdd_cfg80211_sr_operations\0".as_ptr()) as *const u8));
            return qdf_status_to_os_return(status);
        }
        if (wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (3 as i32), ((data) as *const nlattr), data_len, (((&raw const (wlan_hdd_sr_policy))) as *const nla_policy))) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid attr\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_sr_operations\0".as_ptr()) as *const u8));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        id = (((1 as i32)) as u32);
        sr_oper_attr = (*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((id) as isize));
        if (!(!(sr_oper_attr).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SR operation not specified\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_sr_operations\0".as_ptr()) as *const u8));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        sr_oper = ((nla_get_u8(((sr_oper_attr) as *const nlattr))) as u32);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"SR Operation 0x%x\0".as_ptr()) as *const u8), sr_oper);
        ucfg_spatial_reuse_get_sr_config(vdev, (((&raw mut (sr_ctrl))) as *mut u8), (((&raw mut (non_srg_max_pd_offset))) as *mut u8), (((&raw mut (is_sr_enable))) as *mut bool));
        if (((!(hdd_check_mode_support_for_sr(adapter, sr_ctrl)))) && (((sr_oper) != ((((8 as i32)) as u32))))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SR operation not allowed, sr_ctrl = %x, mode = %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_sr_operations\0".as_ptr()) as *const u8), ((sr_ctrl) as i32), (*(adapter)).device_mode);
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        if ((((sr_oper) != ((0 as u32)))) && ((!(is_sr_enable)))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SR operation not allowed\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_sr_operations\0".as_ptr()) as *const u8));
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        id = (((2 as i32)) as u32);
        sr_param_attr = (*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((id) as isize));
        if !(sr_param_attr).is_null() {
            ret = wlan_cfg80211_nla_parse_nested((((&raw mut (tb2))) as *mut *mut nlattr), (8 as i32), ((sr_param_attr) as *const nlattr), (((&raw const (qca_wlan_vendor_srp_param_policy))) as *const nla_policy));
            if (ret) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: sr_param_attr parse failed\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_sr_operations\0".as_ptr()) as *const u8));
                break '__lbl_exit;
            }
        }
        match ((sr_oper) as i128) {
            0 | 1 => '__kf_sw_1: {
                non_srg_sr_disallowed = (((((sr_ctrl) as i32)) & ((2 as i32)))) != 0;
                srg_info_present = (((((sr_ctrl) as i32)) & ((8 as i32)))) != 0;
                if ((sr_oper) == ((0 as u32))) {
                    is_sr_enable = ((1 as i32)) != 0;
                } else {
                    is_sr_enable = ((0 as i32)) != 0;
                    if (!(wlan_vdev_mlme_get_he_spr_enabled(vdev))) {
                        __qdf_trace_noop((((51 as i32)) as u32), ((b"SR not enabled, reject disable command\0".as_ptr()) as *const u8));
                        ret = ((22 as i32)).wrapping_neg();
                        break '__lbl_exit;
                    }
                }
                if (((((is_sr_enable) as i32)) != 0) && (!((*((((&raw mut (tb2))) as *mut *mut nlattr)).wrapping_offset(((6 as i32)) as isize))).is_null())) {
                    if srg_info_present {
                        srg_pd_threshold = nla_get_s32((((*((((&raw mut (tb2))) as *mut *mut nlattr)).wrapping_offset(((6 as i32)) as isize))) as *const nlattr));
                        wlan_vdev_mlme_set_pd_threshold_present(vdev, ((1 as i32)) != 0);
                    } else {
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SRG OBSS PD threshold set is disallowed\n\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_sr_operations\0".as_ptr()) as *const u8));
                        ret = ((22 as i32)).wrapping_neg();
                        break '__lbl_exit;
                    }
                }
                if (((((is_sr_enable) as i32)) != 0) && (!((*((((&raw mut (tb2))) as *mut *mut nlattr)).wrapping_offset(((7 as i32)) as isize))).is_null())) {
                    if (!(non_srg_sr_disallowed)) {
                        non_srg_pd_threshold = nla_get_s32((((*((((&raw mut (tb2))) as *mut *mut nlattr)).wrapping_offset(((7 as i32)) as isize))) as *const nlattr));
                        wlan_vdev_mlme_set_pd_threshold_present(vdev, ((1 as i32)) != 0);
                    } else {
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: non-SRG OBSS PD threshold set is disallowed\n\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_sr_operations\0".as_ptr()) as *const u8));
                        ret = ((22 as i32)).wrapping_neg();
                        break '__lbl_exit;
                    }
                }
                if (((((non_srg_sr_disallowed) as i32)) != 0) && ((!(srg_info_present)))) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to enable SR\n\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_sr_operations\0".as_ptr()) as *const u8));
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_exit;
                }
                __qdf_trace_noop((((51 as i32)) as u32), ((b"setting sr enable %d with pd threshold srg: %d non srg: %d\0".as_ptr()) as *const u8), ((is_sr_enable) as i32), srg_pd_threshold, non_srg_pd_threshold);
                ucfg_spatial_reuse_set_sr_enable(vdev, is_sr_enable);
                status = ucfg_spatial_reuse_setup_req(vdev, (*(hdd_ctx)).pdev, is_sr_enable, srg_pd_threshold, non_srg_pd_threshold);
                if ((status) != ((0 as u32))) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to enable Spatial Reuse feature\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_sr_operations\0".as_ptr()) as *const u8));
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_exit;
                }
                break '__kf_sw_1;
            },
            6 => '__kf_sw_1: {
                status = policy_mgr_get_mac_id_by_session_id((*(hdd_ctx)).psoc, (*((*(adapter)).deflink)).vdev_id, (((&raw mut (mac_id))) as *mut u8));
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get mac_id for vdev_id: %u\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_sr_operations\0".as_ptr()) as *const u8), (((*((*(adapter)).deflink)).vdev_id) as i32));
                    {
                        ret = ((11 as i32)).wrapping_neg();
                        break '__lbl_exit;
                    }
                }
                if (hdd_get_sr_stats(hdd_ctx, mac_id, (((&raw mut (stats))) as *mut cdp_pdev_obss_pd_stats_tlv))) != 0 {
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_exit;
                }
                nl_buf_len = ((hdd_get_srp_stats_len()) as u32);
                skb = cfg80211_vendor_cmd_alloc_reply_skb((*(hdd_ctx)).wiphy, ((nl_buf_len) as i32));
                if (!(!(skb).is_null())) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_cfg80211_vendor_cmd_alloc_reply_skb failed\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_sr_operations\0".as_ptr()) as *const u8));
                    ret = ((12 as i32)).wrapping_neg();
                    break '__lbl_exit;
                }
                if (hdd_add_stats_info(skb, (((&raw mut (stats))) as *mut cdp_pdev_obss_pd_stats_tlv))) != 0 {
                    kfree_skb(skb);
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_exit;
                }
                ret = cfg80211_vendor_cmd_reply(skb);
                break '__kf_sw_1;
            },
            7 => '__kf_sw_1: {
                status = policy_mgr_get_mac_id_by_session_id((*(hdd_ctx)).psoc, (*((*(adapter)).deflink)).vdev_id, (((&raw mut (mac_id))) as *mut u8));
                if (((0 as u32)) != (status)) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get mac_id for vdev_id: %u\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_sr_operations\0".as_ptr()) as *const u8), (((*((*(adapter)).deflink)).vdev_id) as i32));
                    ret = ((11 as i32)).wrapping_neg();
                    break '__lbl_exit;
                }
                if (hdd_clear_sr_stats(hdd_ctx, mac_id)) != 0 {
                    ret = ((11 as i32)).wrapping_neg();
                    break '__lbl_exit;
                }
                break '__kf_sw_1;
            },
            4 => '__kf_sw_1: {
                if !((*((((&raw mut (tb2))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))).is_null() {
                    sr_he_siga_val15_allowed = nla_get_u8((((*((((&raw mut (tb2))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))) as *const nlattr));
                }
                if (!((sr_he_siga_val15_allowed) != 0)) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid sr_he_siga_val15_enable param\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_sr_operations\0".as_ptr()) as *const u8));
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_exit;
                }
                if (!((((0 as u32)) == (ucfg_spatial_reuse_send_sr_prohibit(vdev, (sr_he_siga_val15_allowed) != 0))))) {
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"Prohibit command can not be sent\0".as_ptr()) as *const u8));
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_exit;
                }
                break '__kf_sw_1;
            },
            5 => '__kf_sw_1: {
                if (!((((0 as u32)) == (ucfg_spatial_reuse_send_sr_prohibit(vdev, ((0 as i32)) != 0))))) {
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"Prohibit command can not be sent\0".as_ptr()) as *const u8));
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_exit;
                }
                break '__kf_sw_1;
            },
            8 => '__kf_sw_1: {
                wlan_vdev_mlme_get_srg_pd_offset(vdev, (((&raw mut (srg_max_pd_offset))) as *mut u8), (((&raw mut (srg_min_pd_offset))) as *mut u8));
                non_srg_max_pd_offset = wlan_vdev_mlme_get_non_srg_pd_offset(vdev);
                sr_ctrl = wlan_vdev_mlme_get_sr_ctrl(vdev);
                nl_buf_len = ((hdd_get_srp_param_len()) as u32);
                skb = cfg80211_vendor_cmd_alloc_reply_skb((*(hdd_ctx)).wiphy, ((nl_buf_len) as i32));
                if (!(!(skb).is_null())) {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_cfg80211_vendor_cmd_alloc_reply_skb failed\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_sr_operations\0".as_ptr()) as *const u8));
                    ret = ((12 as i32)).wrapping_neg();
                    break '__lbl_exit;
                }
                if (hdd_add_param_info(skb, srg_max_pd_offset, srg_min_pd_offset, non_srg_max_pd_offset, sr_ctrl, (2 as i32))) != 0 {
                    kfree_skb(skb);
                    ret = ((22 as i32)).wrapping_neg();
                    break '__lbl_exit;
                }
                ret = cfg80211_vendor_cmd_reply(skb);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid SR Operation\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_sr_operations\0".as_ptr()) as *const u8));
                ret = ((22 as i32)).wrapping_neg();
                break '__kf_sw_1;
            },
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    } // label: exit
    __hdd_objmgr_put_vdev_by_user(vdev, (((5 as i32)) as u32), ((b"__wlan_hdd_cfg80211_sr_operations\0".as_ptr()) as *const u8));
    return ret;
    0 as i32
}

// source line 989
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_sr_operations(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut errno: i32 = __osif_psoc_sync_op_start(wiphy_dev(wiphy), (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"wlan_hdd_cfg80211_sr_operations\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_sr_operations(wiphy, wdev, data, data_len);
    __osif_psoc_sync_op_stop(psoc_sync, ((b"wlan_hdd_cfg80211_sr_operations\0".as_ptr()) as *const u8));
    return errno;
}

