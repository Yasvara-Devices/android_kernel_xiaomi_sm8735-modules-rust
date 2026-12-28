// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_mcc_quota
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_mcc_quota.c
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
    pub static set_mcc_quota_policy: [nla_policy; 7] = unsafe { { let mut __init: [nla_policy; 7] = core::mem::zeroed();
__init[1].r#type = (((3 as i32)) as u8);
__init[2].r#type = (((8 as i32)) as u8);
__init[2].nested_policy = (((&raw const (set_mcc_quota_policy))) as *const nla_policy);
__init[2].len = (((6 as u64)) as u16);
__init[3].r#type = (((3 as i32)) as u8);
__init[4].r#type = (((3 as i32)) as u8);
__init[5].r#type = (((3 as i32)) as u8);
__init[6].r#type = (((1 as i32)) as u8);
__init } };
}
pub use __globals::set_mcc_quota_policy;

// source line 71
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_set_mcc_adaptive_sched(mut psoc: *mut wlan_objmgr_psoc, mut enable: bool) -> i32 {
    let mut enable_mcc_adaptive_sch: bool = false;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enable : %d\0".as_ptr()) as *const u8), ((enable) as i32));
    ucfg_policy_mgr_get_mcc_adaptive_sch(psoc, (((&raw mut (enable_mcc_adaptive_sch))) as *mut bool));
    if enable_mcc_adaptive_sch {
        ucfg_policy_mgr_set_dynamic_mcc_adaptive_sch(psoc, enable);
        if (((0 as u32)) != (sme_set_mas(((enable) as u32)))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Fail to config mcc adaptive sched.\0".as_ptr()) as *const u8), ((b"wlan_hdd_set_mcc_adaptive_sched\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
    }
    return (0 as i32);
}

// source line 97
unsafe extern "C" fn wlan_hdd_set_mcc_fixed_quota(mut hdd_ctx: *mut hdd_context, mut quota_type: u32, mut tb: *mut *mut nlattr) -> i32 {
    let mut if_adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut quota_entries: [*mut nlattr; 7] = core::mem::zeroed::<[*mut nlattr; 7]>();
    let mut curr_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut duty_cycle: u32 = 0 as u32;
    let mut cmd_id: u32 = 0 as u32;
    let mut rem_bytes: u32 = 0 as u32;
    let mut entries: u32 = 0 as u32;
    let mut if_idx: u32 = 0 as u32;
    let mut mcc_quota: wlan_user_mcc_quota = core::mem::zeroed::<wlan_user_mcc_quota>();
    let mut att_id: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    if (__wlan_hdd_validate_context(hdd_ctx, ((b"wlan_hdd_set_mcc_fixed_quota\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    psoc = (*(hdd_ctx)).psoc;
    if (!(!(psoc).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((((quota_type) != ((((1 as i32)) as u32)))) && (((quota_type) != ((0 as u32))))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Quota type is not valid %u\0".as_ptr()) as *const u8), ((b"wlan_hdd_set_mcc_fixed_quota\0".as_ptr()) as *const u8), quota_type);
        return ((22 as i32)).wrapping_neg();
    }
    if ((quota_type) == ((0 as u32))) {
        if (wlan_hdd_set_mcc_adaptive_sched((*(hdd_ctx)).psoc, ((1 as i32)) != 0)) != 0 {
            return ((11 as i32)).wrapping_neg();
        }
        (mcc_quota).op_mode = (((18 as i32)) as u32);
        (mcc_quota).vdev_id = (((255 as i32)) as u8);
        ucfg_mlme_set_user_mcc_quota(psoc, (((&raw mut (mcc_quota))) as *mut wlan_user_mcc_quota));
        return (0 as i32);
    }
    cmd_id = (((2 as i32)) as u32);
    if (!(!((*(tb).wrapping_offset((cmd_id) as isize))).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No entries present\0".as_ptr()) as *const u8), ((b"wlan_hdd_set_mcc_fixed_quota\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    entries = (0 as u32);
    {
        { { let __v: *mut nlattr = ((nla_data((((*(tb).wrapping_offset((cmd_id) as isize))) as *const nlattr))) as *mut nlattr); curr_attr = __v; __v }; { let __v: u32 = ((nla_len((((*(tb).wrapping_offset((cmd_id) as isize))) as *const nlattr))) as u32); rem_bytes = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut nlattr = nla_next(((curr_attr) as *const nlattr), (((((&raw mut (rem_bytes))) as *mut u32)) as *mut i32)); curr_attr = __v; __v }; }
            if !((nla_ok(((curr_attr) as *const nlattr), ((rem_bytes) as i32))) != 0) { break '__kf_loop_1; }
            if ((entries) > ((0 as u32))) {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"Only one entry permitted\0".as_ptr()) as *const u8));
                __qdf_trace_noop((((51 as i32)) as u32), ((b"Entry (%d) for (%u) is ignored\0".as_ptr()) as *const u8), entries, nla_type(((curr_attr) as *const nlattr)));
                { let __old = entries; let __nv = (__old).wrapping_add(1); entries = __nv; __old };
                continue '__kf_loop_1;
            }
            rc = wlan_cfg80211_nla_parse_nested((((&raw mut (quota_entries))) as *mut *mut nlattr), (6 as i32), ((curr_attr) as *const nlattr), (((&raw const (set_mcc_quota_policy))) as *const nla_policy));
            if (rc) != 0 {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Entry parse error %d\0".as_ptr()) as *const u8), ((b"wlan_hdd_set_mcc_fixed_quota\0".as_ptr()) as *const u8), rc);
                return ((22 as i32)).wrapping_neg();
            }
            att_id = (5 as i32);
            if (!(!((*((((&raw mut (quota_entries))) as *mut *mut nlattr)).wrapping_offset((att_id) as isize))).is_null())) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: if_index not specified\0".as_ptr()) as *const u8), ((b"wlan_hdd_set_mcc_fixed_quota\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            if_idx = nla_get_u32((((*((((&raw mut (quota_entries))) as *mut *mut nlattr)).wrapping_offset((att_id) as isize))) as *const nlattr));
            if ((if_idx) == ((0 as u32))) {
                __qdf_trace_noop((((51 as i32)) as u32), ((b"Invalid if_index\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            if_adapter = hdd_get_adapter_by_ifindex(hdd_ctx, if_idx);
            if (!(!(if_adapter).is_null())) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: interface (%u) not found\0".as_ptr()) as *const u8), ((b"wlan_hdd_set_mcc_fixed_quota\0".as_ptr()) as *const u8), if_idx);
                return ((22 as i32)).wrapping_neg();
            }
            if (__wlan_hdd_validate_vdev_id((*((*(if_adapter)).deflink)).vdev_id, ((b"wlan_hdd_set_mcc_fixed_quota\0".as_ptr()) as *const u8))) != 0 {
                return ((22 as i32)).wrapping_neg();
            }
            att_id = (4 as i32);
            if (!(!((*((((&raw mut (quota_entries))) as *mut *mut nlattr)).wrapping_offset((att_id) as isize))).is_null())) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Quota not specified\0".as_ptr()) as *const u8), ((b"wlan_hdd_set_mcc_fixed_quota\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            (mcc_quota).quota = ((nla_get_u32((((*((((&raw mut (quota_entries))) as *mut *mut nlattr)).wrapping_offset((att_id) as isize))) as *const nlattr))) as u8);
            (mcc_quota).vdev_id = (*((*(if_adapter)).deflink)).vdev_id;
            (mcc_quota).op_mode = (*(if_adapter)).device_mode;
            { let __old = entries; let __nv = (__old).wrapping_add(1); entries = __nv; __old };
        }
    }
    if ((entries) == ((0 as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No entries found\0".as_ptr()) as *const u8), ((b"wlan_hdd_set_mcc_fixed_quota\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (((((mcc_quota).op_mode) != ((((3 as i32)) as u32)))) && ((((mcc_quota).op_mode) != ((((2 as i32)) as u32))))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Support only P2P GO/GC mode now\0".as_ptr()) as *const u8));
        return ((95 as i32)).wrapping_neg();
    }
    ucfg_mlme_set_user_mcc_quota(psoc, (((&raw mut (mcc_quota))) as *mut wlan_user_mcc_quota));
    duty_cycle = ucfg_mlme_get_user_mcc_quota_percentage(psoc);
    if ((duty_cycle) == ((0 as u32))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"Quota will be configured when MCC scenario exists\0".as_ptr()) as *const u8));
        return (0 as i32);
    }
    if (wlan_hdd_set_mcc_adaptive_sched((*(hdd_ctx)).psoc, ((0 as i32)) != 0)) != 0 {
        return ((11 as i32)).wrapping_neg();
    }
    if (wlan_hdd_send_mcc_vdev_quota(if_adapter, ((duty_cycle) as i32))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 230
unsafe extern "C" fn wlan_hdd_set_mcc_low_latency_quota(mut hdd_ctx: *mut hdd_context, mut wdev: *mut wireless_dev, mut quota_type: u32, mut tb: *mut *mut nlattr) -> i32 {
    let mut dev: *mut net_device = (*(wdev)).netdev;
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    let mut cmd_id: u32 = 0 as u32;
    let mut ll_enable: u8 = 0 as u8;
    let mut rc: i32 = 0 as i32;
    let mut ll_mode: u32 = (0 as u32);
    if (__wlan_hdd_validate_context(hdd_ctx, ((b"wlan_hdd_set_mcc_low_latency_quota\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if ((quota_type) != ((((3 as i32)) as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Quota type %u is not expected %d\0".as_ptr()) as *const u8), ((b"wlan_hdd_set_mcc_low_latency_quota\0".as_ptr()) as *const u8), quota_type, (3 as i32));
        return ((22 as i32)).wrapping_neg();
    }
    cmd_id = (((6 as i32)) as u32);
    if (!(!((*(tb).wrapping_offset((cmd_id) as isize))).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No MCC LL mode attr id %d\0".as_ptr()) as *const u8), ((b"wlan_hdd_set_mcc_low_latency_quota\0".as_ptr()) as *const u8), cmd_id);
        return ((22 as i32)).wrapping_neg();
    }
    ll_enable = nla_get_u8((((*(tb).wrapping_offset((cmd_id) as isize))) as *const nlattr));
    if (ll_enable) != 0 {
        ll_mode = (((1 as i32)) as u32);
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"set conc ll mode 0x%08x\0".as_ptr()) as *const u8), ll_mode);
    rc = wma_cli_set_command((((*((*(adapter)).deflink)).vdev_id) as i32), (226 as i32), ll_mode, (2 as i32));
    if (rc) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set conc low latency mode, %d\0".as_ptr()) as *const u8), ((b"wlan_hdd_set_mcc_low_latency_quota\0".as_ptr()) as *const u8), rc);
    }
    return (0 as i32);
}

// source line 269
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_set_mcc_quota(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut attr: *const core::ffi::c_void, mut attr_len: i32) -> i32 {
    let mut hdd_ctx: *mut hdd_context = ((wiphy_priv(wiphy)) as *mut hdd_context);
    let mut tb: [*mut nlattr; 7] = core::mem::zeroed::<[*mut nlattr; 7]>();
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut cmd_id: u32 = 0 as u32;
    let mut quota_type: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    if (__wlan_hdd_validate_context(hdd_ctx, ((b"wlan_hdd_cfg80211_set_mcc_quota\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    psoc = (*(hdd_ctx)).psoc;
    if (!(!(psoc).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (6 as i32), ((attr) as *const nlattr), attr_len, (((&raw const (set_mcc_quota_policy))) as *const nla_policy))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Error parsing attributes\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_set_mcc_quota\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    cmd_id = (((1 as i32)) as u32);
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((cmd_id) as isize))).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Quota type not specified\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_set_mcc_quota\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    quota_type = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((cmd_id) as isize))) as *const nlattr));
    if ((((quota_type) == ((((1 as i32)) as u32)))) || (((quota_type) == ((0 as u32))))) {
        rc = wlan_hdd_set_mcc_fixed_quota(hdd_ctx, quota_type, (((&raw mut (tb))) as *mut *mut nlattr));
    } else {
        if ((quota_type) == ((((3 as i32)) as u32))) {
            rc = wlan_hdd_set_mcc_low_latency_quota(hdd_ctx, wdev, quota_type, (((&raw mut (tb))) as *mut *mut nlattr));
        } else {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Quota type is not valid %u\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_set_mcc_quota\0".as_ptr()) as *const u8), quota_type);
            return ((22 as i32)).wrapping_neg();
        }
    }
    return rc;
}

// source line 315
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_apply_user_mcc_quota(mut adapter: *mut hdd_adapter) -> i32 {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut quota_val: u32 = 0 as u32;
    hdd_ctx = (*(adapter)).hdd_ctx;
    if (!(!(hdd_ctx).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    quota_val = ucfg_mlme_get_user_mcc_quota_percentage((*(hdd_ctx)).psoc);
    if ((quota_val) == ((0 as u32))) {
        __qdf_trace_noop((((51 as i32)) as u32), ((b"no mcc/quota for mode %d, vdev_id : %u\0".as_ptr()) as *const u8), (*(adapter)).device_mode, (((*((*(adapter)).deflink)).vdev_id) as i32));
        return (0 as i32);
    }
    if (wlan_hdd_set_mcc_adaptive_sched((*(hdd_ctx)).psoc, ((0 as i32)) != 0)) != 0 {
        return (0 as i32);
    }
    if (wlan_hdd_send_mcc_vdev_quota(adapter, ((quota_val) as i32))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Could not send quota\0".as_ptr()) as *const u8), ((b"wlan_hdd_apply_user_mcc_quota\0".as_ptr()) as *const u8));
        wlan_hdd_set_mcc_adaptive_sched((*(hdd_ctx)).psoc, ((1 as i32)) != 0);
    }
    return (0 as i32);
}

// source line 356
unsafe extern "C" fn wlan_cfg80211_indicate_mcc_quota(mut psoc: *mut wlan_objmgr_psoc, mut vdev: *mut wlan_objmgr_vdev, mut quota_info: *mut mcc_quota_info) -> u32 {
    let mut data_len: u32 = 0 as u32;
    let mut vendor_event: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut status: u32 = 0 as u32;
    let mut vdev_osif_priv: *mut vdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_osif_priv);
    let mut wdev: *mut wireless_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wireless_dev);
    let mut pdev_osif_priv: *mut pdev_osif_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pdev_osif_priv);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut idx: u32 = 0 as u32;
    let mut vdev_id: u32 = 0 as u32;
    let mut quota_attrs: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut quota_element: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    '__lbl_err: {
        if (!(!(vdev).is_null())) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"null vdev\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        vdev_osif_priv = wlan_vdev_get_ospriv(vdev);
        if (((!(!(vdev_osif_priv).is_null()))) || ((!(!((*(vdev_osif_priv)).wdev).is_null())))) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"null wdev\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        wdev = (*(vdev_osif_priv)).wdev;
        vdev_id = ((wlan_vdev_get_id(vdev)) as u32);
        pdev = wlan_vdev_get_pdev(vdev);
        if (!(!(pdev).is_null())) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"null pdev\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        pdev_osif_priv = wlan_pdev_get_ospriv(pdev);
        if (((!(!(pdev_osif_priv).is_null()))) || ((!(!((*(pdev_osif_priv)).wiphy).is_null())))) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"null wiphy\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        data_len = ((nla_total_size(((nla_total_size((((4u64)) as i32))).wrapping_add(nla_total_size((((4u64)) as i32)))))) as u32);
        data_len = ((nla_total_size(((((data_len).wrapping_mul((*(quota_info)).num_chan_quota))) as i32))) as u32);
        { let __old = data_len; let __nv = __old.wrapping_add(((((nla_total_size((((4u64)) as i32))).wrapping_add((((16 as u64)) as i32)))) as u32)); data_len = __nv; __nv };
        vendor_event = cfg80211_vendor_event_alloc((*(pdev_osif_priv)).wiphy, wdev, ((data_len) as i32), (52 as i32), (3264 as u32));
        if (!(!(vendor_event).is_null())) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"wlan_cfg80211_vendor_event_alloc failed\0".as_ptr()) as *const u8));
            return (((2 as i32)) as u32);
        }
        if (nla_put_u32(vendor_event, (1 as i32), (*(quota_info)).r#type)) != 0 {
            status = (((2 as i32)) as u32);
            __qdf_trace_noop((((51 as i32)) as u32), ((b"add QUOTA_TYPE failed\0".as_ptr()) as *const u8));
            break '__lbl_err;
        }
        quota_attrs = nla_nest_start(vendor_event, (2 as i32));
        if (!(!(quota_attrs).is_null())) {
            status = (((2 as i32)) as u32);
            __qdf_trace_noop((((51 as i32)) as u32), ((b"add QUOTA_ENTRIES failed\0".as_ptr()) as *const u8));
            break '__lbl_err;
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"mcc quota vdev %d type %d num %d\0".as_ptr()) as *const u8), vdev_id, (*(quota_info)).r#type, (*(quota_info)).num_chan_quota);
        {
            idx = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                if !(((idx) < ((*(quota_info)).num_chan_quota))) { break '__kf_loop_1; }
                quota_element = nla_nest_start(vendor_event, ((idx) as i32));
                if (!(!(quota_element).is_null())) {
                    status = (((2 as i32)) as u32);
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"add quota idx failed\0".as_ptr()) as *const u8));
                    break '__lbl_err;
                }
                if (nla_put_u32(vendor_event, (3 as i32), ((*((((&raw mut (*(quota_info)).chan_quota)) as *mut channel_quota)).wrapping_offset((idx) as isize))).chan_mhz)) != 0 {
                    status = (((2 as i32)) as u32);
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"add QUOTA_CHAN_FREQ failed\0".as_ptr()) as *const u8));
                    break '__lbl_err;
                }
                if (nla_put_u32(vendor_event, (4 as i32), ((*((((&raw mut (*(quota_info)).chan_quota)) as *mut channel_quota)).wrapping_offset((idx) as isize))).channel_time_quota)) != 0 {
                    status = (((2 as i32)) as u32);
                    __qdf_trace_noop((((51 as i32)) as u32), ((b"add QUOTA_CHAN_TIME_PERCENTAGE failed\0".as_ptr()) as *const u8));
                    break '__lbl_err;
                }
                nla_nest_end(vendor_event, quota_element);
                __qdf_trace_noop((((51 as i32)) as u32), ((b"mcc quota vdev %d [%d] %d quota %d\0".as_ptr()) as *const u8), vdev_id, idx, ((*((((&raw mut (*(quota_info)).chan_quota)) as *mut channel_quota)).wrapping_offset((idx) as isize))).chan_mhz, ((*((((&raw mut (*(quota_info)).chan_quota)) as *mut channel_quota)).wrapping_offset((idx) as isize))).channel_time_quota);
            }
        }
        nla_nest_end(vendor_event, quota_attrs);
        cfg80211_vendor_event(vendor_event, (3264 as u32));
        return (0 as u32);
    } // label: err
    kfree_skb(vendor_event);
    return status;
    0 as u32
}

// source line 479
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_register_mcc_quota_event_callback(mut hdd_ctx: *mut hdd_context) {
    ucfg_p2p_register_mcc_quota_event_os_if_cb((*(hdd_ctx)).psoc, Some(wlan_cfg80211_indicate_mcc_quota));
}

