// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_active_tos
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_active_tos.c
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
    pub static mut limit_off_chan_tbl: [[i32; 2]; 4] = unsafe { { let mut __init: [[i32; 2]; 4] = core::mem::zeroed();
__init[0][0] = (1 as i32);
__init[0][1] = (40 as i32);
__init[1][0] = (2 as i32);
__init[1][1] = (40 as i32);
__init[2][0] = (4 as i32);
__init[2][1] = (20 as i32);
__init[3][0] = (8 as i32);
__init[3][1] = (20 as i32);
__init } };
    #[unsafe(no_mangle)]
    pub static wlan_hdd_set_limit_off_channel_param_policy: [nla_policy; 4] = unsafe { { let mut __init: [nla_policy; 4] = core::mem::zeroed();
__init[1].r#type = (((1 as i32)) as u8);
__init[2].r#type = (((1 as i32)) as u8);
__init } };
}
use __globals::limit_off_chan_tbl;
pub use __globals::wlan_hdd_set_limit_off_channel_param_policy;

// source line 76
unsafe extern "C" fn hdd_set_limit_off_chan_for_tos(mut adapter: *mut hdd_adapter, mut tos: u32, mut is_tos_active: bool) -> i32 {
    let mut ac_bit: i32 = 0 as i32;
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut max_off_chan_time: u32 = (0 as u32);
    let mut status: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut def_sys_pref: u8 = (0 as u8);
    let mut rest_conc_time: u32 = 0 as u32;
    hdd_ctx = (*(adapter)).hdd_ctx;
    ret = __wlan_hdd_validate_context(hdd_ctx, ((b"hdd_set_limit_off_chan_for_tos\0".as_ptr()) as *const u8));
    if ((ret) < ((0 as i32))) {
        return ret;
    }
    ucfg_policy_mgr_get_sys_pref((*(hdd_ctx)).psoc, (((&raw mut (def_sys_pref))) as *mut u8));
    ac_bit = (*((((((((&raw mut (limit_off_chan_tbl))) as *mut [i32; 2])).wrapping_offset((tos) as isize))) as *mut i32)).wrapping_offset(((0 as i32)) as isize));
    if is_tos_active {
        { let __lp = ((&raw mut (*(adapter)).active_ac)) as *mut u8; let __old = *__lp; let __nv = (__old | (((ac_bit) as u8))); *__lp = __nv; __nv };
    } else {
        { let __lp = ((&raw mut (*(adapter)).active_ac)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!(ac_bit))) as u8))); *__lp = __nv; __nv };
    }
    if ((*(adapter)).active_ac) != 0 {
        if ((((((*(adapter)).active_ac) as i32)) & ((8 as i32)))) != 0 {
            max_off_chan_time = (((*((((((((&raw mut (limit_off_chan_tbl))) as *mut [i32; 2])).wrapping_offset(((3 as i32)) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) as u32);
            policy_mgr_set_cur_conc_system_pref((*(hdd_ctx)).psoc, (((2 as i32)) as u8));
        } else {
            if ((((((*(adapter)).active_ac) as i32)) & ((4 as i32)))) != 0 {
                max_off_chan_time = (((*((((((((&raw mut (limit_off_chan_tbl))) as *mut [i32; 2])).wrapping_offset(((2 as i32)) as isize))) as *mut i32)).wrapping_offset(((1 as i32)) as isize))) as u32);
                policy_mgr_set_cur_conc_system_pref((*(hdd_ctx)).psoc, (((2 as i32)) as u8));
            } else {
                is_tos_active = ((0 as i32)) != 0;
                policy_mgr_set_cur_conc_system_pref((*(hdd_ctx)).psoc, def_sys_pref);
            }
        }
    } else {
        policy_mgr_set_cur_conc_system_pref((*(hdd_ctx)).psoc, def_sys_pref);
    }
    ucfg_scan_cfg_get_conc_max_resttime((*(hdd_ctx)).psoc, (((&raw mut (rest_conc_time))) as *mut u32));
    status = sme_send_limit_off_channel_params((*(hdd_ctx)).mac_handle, (*((*(adapter)).deflink)).vdev_id, is_tos_active, max_off_chan_time, rest_conc_time, ((1 as i32)) != 0);
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to set limit off chan params\0".as_ptr()) as *const u8), ((b"hdd_set_limit_off_chan_for_tos\0".as_ptr()) as *const u8));
        ret = ((22 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 155
unsafe extern "C" fn __wlan_hdd_cfg80211_set_limit_offchan_param(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut tb: [*mut nlattr; 4] = core::mem::zeroed::<[*mut nlattr; 4]>();
    let mut dev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut ret: i32 = 0 as i32;
    let mut tos: u8 = 0 as u8;
    let mut tos_status: u8 = 0 as u8;
    '__lbl_fail: {
        dev = (*(wdev)).netdev;
        adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
        hdd_ctx = ((wiphy_priv(wiphy)) as *mut hdd_context);
        ret = (0 as i32);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        if (((((5 as i32)) as u32)) == (hdd_get_conparam())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_set_limit_offchan_param\0".as_ptr()) as *const u8));
            return ((1 as i32)).wrapping_neg();
        }
        ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_set_limit_offchan_param\0".as_ptr()) as *const u8));
        if ((ret) < ((0 as i32))) {
            return ret;
        }
        if (wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (3 as i32), ((data) as *const nlattr), data_len, (((&raw const (wlan_hdd_set_limit_off_channel_param_policy))) as *const nla_policy))) != 0 {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid ATTR\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_set_limit_offchan_param\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: attr tos failed\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_set_limit_offchan_param\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        tos = nla_get_u8((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))) as *const nlattr));
        if ((((tos) as i32)) >= ((4 as i32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: tos value %d exceeded Max value %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_set_limit_offchan_param\0".as_ptr()) as *const u8), ((tos) as i32), (4 as i32));
            break '__lbl_fail;
        }
        __qdf_trace_noop((((51 as i32)) as u32), ((b"tos %d\0".as_ptr()) as *const u8), ((tos) as i32));
        if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: attr tos active failed\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_set_limit_offchan_param\0".as_ptr()) as *const u8));
            break '__lbl_fail;
        }
        tos_status = nla_get_u8((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))) as *const nlattr));
        __qdf_trace_noop((((51 as i32)) as u32), ((b"tos status %d\0".as_ptr()) as *const u8), ((tos_status) as i32));
        ret = hdd_set_limit_off_chan_for_tos(adapter, ((tos) as u32), (tos_status) != 0);
    } // label: fail
    return ret;
    0 as i32
}

// source line 212
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_set_limit_offchan_param(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut errno: i32 = __osif_vdev_sync_op_start((*(wdev)).netdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_cfg80211_set_limit_offchan_param\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_set_limit_offchan_param(wiphy, wdev, data, data_len);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_cfg80211_set_limit_offchan_param\0".as_ptr()) as *const u8));
    return errno;
}

