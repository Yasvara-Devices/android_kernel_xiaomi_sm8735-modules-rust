// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_avoid_freq_ext
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_avoid_freq_ext.c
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
    pub static avoid_freq_ext_policy: [nla_policy; 7] = unsafe { { let mut __init: [nla_policy; 7] = core::mem::zeroed();
__init[1].r#type = (((8 as i32)) as u8);
__init[2].r#type = (((3 as i32)) as u8);
__init[3].r#type = (((3 as i32)) as u8);
__init[4].r#type = (((14 as i32)) as u8);
__init[5].r#type = (((3 as i32)) as u8);
__init[6].r#type = (((3 as i32)) as u8);
__init } };
}
pub use __globals::avoid_freq_ext_policy;

// source line 62
unsafe extern "C" fn __wlan_hdd_cfg80211_avoid_freq_ext(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut ret: i32 = 0 as i32;
    let mut avoid_freq_list: ch_avoid_ind_type = core::mem::zeroed::<ch_avoid_ind_type>();
    let mut curr_mode: u32 = 0 as u32;
    let mut tb: [*mut nlattr; 7] = core::mem::zeroed::<[*mut nlattr; 7]>();
    let mut tb2: [*mut nlattr; 7] = core::mem::zeroed::<[*mut nlattr; 7]>();
    let mut freq_ext: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut id: i32 = 0 as i32;
    let mut rem: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut sub_id: i32 = 0 as i32;
    let mut avoid_freq_range: *mut ch_avoid_freq_type = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ch_avoid_freq_type);
    let mut if_adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    let mut __ticks__2: u64 = 0 as u64;
    let mut rate_limited__3: bool = false;
    let mut __ticks__5: u64 = 0 as u64;
    let mut rate_limited__6: bool = false;
    let mut __ticks__8: u64 = 0 as u64;
    let mut rate_limited__9: bool = false;
    let mut __ticks__11: u64 = 0 as u64;
    let mut rate_limited__12: bool = false;
    let mut __ticks__14: u64 = 0 as u64;
    let mut rate_limited__15: bool = false;
    let mut csa_in_progress: bool = false;
    let mut pdev_id: u8 = 0 as u8;
    let mut vdev_id: u8 = 0 as u8;
    let mut ifindex: u32 = 0 as u32;
    let mut __ticks__17: u64 = 0 as u64;
    let mut rate_limited__18: bool = false;
    let mut __ticks__20: u64 = 0 as u64;
    let mut rate_limited__21: bool = false;
    let mut __ticks__23: u64 = 0 as u64;
    let mut rate_limited__24: bool = false;
    '__lbl_out: {
        '__lbl_process_avoid_channel_ext: {
            hdd_ctx = ((wiphy_priv(wiphy)) as *mut hdd_context);
            ret = (0 as i32);
            __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*((*(wdev)).netdev)).name)) as *mut u8));
            if (!(ucfg_mlme_get_coex_unsafe_chan_nb_user_prefer((*(hdd_ctx)).psoc))) {
                __qdf_trace_noop_ret((((51 as i32)) as u32), ((b"Coex unsafe chan nb user prefer is not set\0".as_ptr()) as *const u8));
                return ((95 as i32)).wrapping_neg();
            }
            curr_mode = hdd_get_conparam();
            if ((((curr_mode) == ((((5 as i32)) as u32)))) || (((curr_mode) == ((((4 as i32)) as u32))))) {
                __qdf_trace_noop_ret((((51 as i32)) as u32), ((b"Command not allowed in FTM/MONITOR mode\0".as_ptr()) as *const u8));
                return ((22 as i32)).wrapping_neg();
            }
            ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_avoid_freq_ext\0".as_ptr()) as *const u8));
            if (ret) != 0 {
                return ret;
            }
            if_adapter = ((netdev_priv((((*(wdev)).netdev) as *const net_device))) as *mut hdd_adapter);
            if (!(!(if_adapter).is_null())) {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: adapter not found for ifindex: %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_avoid_freq_ext\0".as_ptr()) as *const u8), (*((*(wdev)).netdev)).ifindex);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            } else {
                if (((((hdd_is_connection_in_progress((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) as i32)) != 0) && ((!(policy_mgr_is_vdev_ll_lt_sap((*(hdd_ctx)).psoc, (((*((*(if_adapter)).deflink)).vdev_id) as u32)))))) {
                    __qdf_trace_noop_ret((((51 as i32)) as u32), ((b"Update chan list refused: conn in progress\0".as_ptr()) as *const u8));
                    ret = ((1 as i32)).wrapping_neg();
                    break '__lbl_out;
                }
            }
            qdf_mem_zero((((((&raw mut (avoid_freq_list))) as *mut ch_avoid_ind_type)) as *mut core::ffi::c_void), (((680u64)) as u32));
            if (((!(!(data).is_null()))) && (((data_len) == ((0 as i32))))) {
                __qdf_trace_noop_ret((((51 as i32)) as u32), ((b"Clear extended avoid frequency list\0".as_ptr()) as *const u8));
                break '__lbl_process_avoid_channel_ext;
            }
            ret = wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (6 as i32), ((data) as *const nlattr), data_len, (((&raw const (avoid_freq_ext_policy))) as *const nla_policy));
            if (ret) != 0 {
                { static mut __last_ticks__1: u64 = 0 as u64;
let mut __ticks__2: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__3: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__1).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__2))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid avoid freq ext ATTR\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_avoid_freq_ext\0".as_ptr()) as *const u8));
    __last_ticks__1 = __ticks__2;
    rate_limited__3 = ((0 as i32)) != 0;
}
rate_limited__3 };
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_out;
            }
            id = (1 as i32);
            if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((id) as isize))).is_null())) {
                { static mut __last_ticks__4: u64 = 0 as u64;
let mut __ticks__5: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__6: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__4).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__5))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Attr avoid frequency ext range failed\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_avoid_freq_ext\0".as_ptr()) as *const u8));
    __last_ticks__4 = __ticks__5;
    rate_limited__6 = ((0 as i32)) != 0;
}
rate_limited__6 };
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_out;
            }
            i = (0 as i32);
            (avoid_freq_list).ch_avoid_range_cnt = (((42 as i32)) as u32);
            sub_id = (5 as i32);
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((sub_id) as isize))).is_null() {
                (avoid_freq_list).restriction_mask = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((sub_id) as isize))) as *const nlattr));
            }
            if ((((((avoid_freq_list).restriction_mask) as u64)) & ((8 as u64)))) != 0 {
                (avoid_freq_list).restriction_mask = (((2 as i32)) as u32);
            }
            {
                { { let __v: *mut nlattr = ((nla_data((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((id) as isize))) as *const nlattr))) as *mut nlattr); freq_ext = __v; __v }; { let __v: i32 = ((nla_len((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((id) as isize))) as *const nlattr))) as i32); rem = __v; __v } };
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut nlattr = nla_next(((freq_ext) as *const nlattr), (((&raw mut (rem))) as *mut i32)); freq_ext = __v; __v }; }
                    if !((nla_ok(((freq_ext) as *const nlattr), rem)) != 0) { break '__kf_loop_1; }
                    if ((i) == ((42 as i32))) {
                        { static mut __last_ticks__7: u64 = 0 as u64;
let mut __ticks__8: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__9: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__7).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__8))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Ignoring excess range number\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_avoid_freq_ext\0".as_ptr()) as *const u8));
    __last_ticks__7 = __ticks__8;
    rate_limited__9 = ((0 as i32)) != 0;
}
rate_limited__9 };
                        break '__kf_loop_1;
                    }
                    if (wlan_cfg80211_nla_parse((((&raw mut (tb2))) as *mut *mut nlattr), (6 as i32), ((nla_data(((freq_ext) as *const nlattr))) as *const nlattr), ((nla_len(((freq_ext) as *const nlattr))) as i32), (((&raw const (avoid_freq_ext_policy))) as *const nla_policy))) != 0 {
                        { static mut __last_ticks__10: u64 = 0 as u64;
let mut __ticks__11: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__12: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__10).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__11))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_parse failed\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_avoid_freq_ext\0".as_ptr()) as *const u8));
    __last_ticks__10 = __ticks__11;
    rate_limited__12 = ((0 as i32)) != 0;
}
rate_limited__12 };
                        ret = ((22 as i32)).wrapping_neg();
                        break '__lbl_out;
                    }
                    avoid_freq_range = (((((((&raw mut (avoid_freq_list).avoid_freq_range)) as *mut ch_avoid_freq_type)).wrapping_offset((i) as isize))) as *mut ch_avoid_freq_type);
                    sub_id = (2 as i32);
                    if (!(!((*((((&raw mut (tb2))) as *mut *mut nlattr)).wrapping_offset((sub_id) as isize))).is_null())) {
                        ret = ((22 as i32)).wrapping_neg();
                        break '__lbl_out;
                    }
                    (*(avoid_freq_range)).start_freq = nla_get_u32((((*((((&raw mut (tb2))) as *mut *mut nlattr)).wrapping_offset((sub_id) as isize))) as *const nlattr));
                    sub_id = (3 as i32);
                    if (!(!((*((((&raw mut (tb2))) as *mut *mut nlattr)).wrapping_offset((sub_id) as isize))).is_null())) {
                        ret = ((22 as i32)).wrapping_neg();
                        break '__lbl_out;
                    }
                    (*(avoid_freq_range)).end_freq = nla_get_u32((((*((((&raw mut (tb2))) as *mut *mut nlattr)).wrapping_offset((sub_id) as isize))) as *const nlattr));
                    if (((((!(((*(avoid_freq_range)).start_freq) != 0))) && ((!(((*(avoid_freq_range)).end_freq) != 0))))) && (((i) < ((1 as i32))))) {
                        __qdf_trace_noop_ret((((51 as i32)) as u32), ((b"Clear unsafe channel list\0".as_ptr()) as *const u8));
                    } else {
                        if (!(wlan_reg_is_same_band_freqs((*(avoid_freq_range)).start_freq, (*(avoid_freq_range)).end_freq))) {
                            __qdf_trace_noop_ret((((51 as i32)) as u32), ((b"start freq %d end freq %d not in same band\0".as_ptr()) as *const u8), (*(avoid_freq_range)).start_freq, (*(avoid_freq_range)).end_freq);
                            ret = ((22 as i32)).wrapping_neg();
                            break '__lbl_out;
                        }
                    }
                    if (((*(avoid_freq_range)).end_freq) < ((*(avoid_freq_range)).start_freq)) {
                        ret = ((22 as i32)).wrapping_neg();
                        break '__lbl_out;
                    }
                    sub_id = (4 as i32);
                    if !((*((((&raw mut (tb2))) as *mut *mut nlattr)).wrapping_offset((sub_id) as isize))).is_null() {
                        (*(avoid_freq_range)).txpower = nla_get_s32((((*((((&raw mut (tb2))) as *mut *mut nlattr)).wrapping_offset((sub_id) as isize))) as *const nlattr));
                        (*(avoid_freq_range)).is_valid_txpower = ((1 as i32)) != 0;
                    }
                    __qdf_trace_noop_ret((((51 as i32)) as u32), ((b"ext avoid freq start: %u end: %u txpower %d mask %d\0".as_ptr()) as *const u8), (*(avoid_freq_range)).start_freq, (*(avoid_freq_range)).end_freq, (*(avoid_freq_range)).txpower, (avoid_freq_list).restriction_mask);
                    { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                }
            }
            if ((i) < ((42 as i32))) {
                { static mut __last_ticks__13: u64 = 0 as u64;
let mut __ticks__14: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__15: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__13).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__14))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((3 as i32)) as u32), ((b"%s: Number of freq range %u less than expected %u\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_avoid_freq_ext\0".as_ptr()) as *const u8), i, (42 as i32));
    __last_ticks__13 = __ticks__14;
    rate_limited__15 = ((0 as i32)) != 0;
}
rate_limited__15 };
                (avoid_freq_list).ch_avoid_range_cnt = ((i) as u32);
            }
            sub_id = (6 as i32);
            if !((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((sub_id) as isize))).is_null() {
                csa_in_progress = ((0 as i32)) != 0;
                ifindex = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset((sub_id) as isize))) as *const nlattr));
                if_adapter = hdd_get_adapter_by_ifindex(hdd_ctx, ifindex);
                if (!(!(if_adapter).is_null())) {
                    { static mut __last_ticks__16: u64 = 0 as u64;
let mut __ticks__17: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__18: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__16).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__17))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: HDD adapter for ifindex: %d not found\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_avoid_freq_ext\0".as_ptr()) as *const u8), ifindex);
    __last_ticks__16 = __ticks__17;
    rate_limited__18 = ((0 as i32)) != 0;
}
rate_limited__18 };
                    return ((22 as i32)).wrapping_neg();
                }
                vdev_id = (*((*(if_adapter)).deflink)).vdev_id;
                if (!(policy_mgr_is_vdev_ll_lt_sap((*(hdd_ctx)).psoc, ((vdev_id) as u32)))) {
                    { static mut __last_ticks__19: u64 = 0 as u64;
let mut __ticks__20: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__21: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__19).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__20))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev: %d Current SAP is not LL SAP\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_avoid_freq_ext\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    __last_ticks__19 = __ticks__20;
    rate_limited__21 = ((0 as i32)) != 0;
}
rate_limited__21 };
                    return ((22 as i32)).wrapping_neg();
                }
                csa_in_progress = ucfg_mlme_is_chan_switch_in_progress((*((*(if_adapter)).deflink)).vdev);
                if csa_in_progress {
                    { static mut __last_ticks__22: u64 = 0 as u64;
let mut __ticks__23: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__24: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__22).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__23))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev: %d CSA is currently in progress\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_avoid_freq_ext\0".as_ptr()) as *const u8), ((vdev_id) as i32));
    __last_ticks__22 = __ticks__23;
    rate_limited__24 = ((0 as i32)) != 0;
}
rate_limited__24 };
                    return ((22 as i32)).wrapping_neg();
                }
                pdev_id = wlan_objmgr_pdev_get_pdev_id((*(hdd_ctx)).pdev);
                ucfg_dcs_trigger_dcs((*(hdd_ctx)).psoc, pdev_id, vdev_id, (((2 as i32)) as u32));
                return ret;
            }
        } // label: process_avoid_channel_ext
        ucfg_reg_ch_avoid_ext((*(hdd_ctx)).psoc, (((&raw mut (avoid_freq_list))) as *mut ch_avoid_ind_type));
    } // label: out
    return ret;
    0 as i32
}

// source line 279
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_avoid_freq_ext(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut psoc_sync: *mut osif_psoc_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_psoc_sync);
    let mut errno: i32 = __osif_psoc_sync_op_start(wiphy_dev(wiphy), (((&raw mut (psoc_sync))) as *mut *mut osif_psoc_sync), ((b"wlan_hdd_cfg80211_avoid_freq_ext\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_avoid_freq_ext(wiphy, wdev, data, data_len);
    __osif_psoc_sync_op_stop(psoc_sync, ((b"wlan_hdd_cfg80211_avoid_freq_ext\0".as_ptr()) as *const u8));
    return errno;
}

