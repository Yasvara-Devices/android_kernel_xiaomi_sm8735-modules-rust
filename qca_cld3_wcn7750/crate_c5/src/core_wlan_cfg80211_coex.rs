// ===========================================================================
// LAYER 1: Module Core Logic — wlan_cfg80211_coex
// Source: qcom/opensource/wlan/qcacld-3.0/os_if/coex/src/wlan_cfg80211_coex.c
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
    pub static btc_chain_mode_policy: [nla_policy; 3] = unsafe { { let mut __init: [nla_policy; 3] = core::mem::zeroed();
__init[1].r#type = (((3 as i32)) as u8);
__init[2].r#type = (((6 as i32)) as u8);
__init } };
}
pub use __globals::btc_chain_mode_policy;

// source line 36
unsafe extern "C" fn __wlan_cfg80211_coex_map_btc_chain_mode(mut mode: u32) -> u32 {
    match ((mode) as i128) {
        0 => '__kf_sw_1: {
            return (0 as u32);
        },
        1 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (((255 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 51
unsafe extern "C" fn __wlan_cfg80211_coex_set_btc_chain_mode(mut vdev: *mut wlan_objmgr_vdev, mut mode: u32, mut do_restart: bool) -> i32 {
    let mut status: u32 = 0 as u32;
    let mut cur_mode: u32 = 0 as u32;
    let mut err: i32 = 0 as i32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut vdev_tmp: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut vdev_id: i32 = 0 as i32;
    let mut coex_obj: *mut coex_psoc_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut coex_psoc_obj);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((112 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Null vdev\0".as_ptr()) as *const u8), ((b"__wlan_cfg80211_coex_set_btc_chain_mode\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((112 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL psoc\0".as_ptr()) as *const u8), ((b"__wlan_cfg80211_coex_set_btc_chain_mode\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    coex_obj = wlan_psoc_get_coex_obj_fl(psoc, ((b"__wlan_cfg80211_coex_set_btc_chain_mode\0".as_ptr()) as *const u8), (((74 as i32)) as u32));
    if (!(!(coex_obj).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    status = ucfg_coex_psoc_get_btc_chain_mode(psoc, (((&raw mut (cur_mode))) as *mut u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((112 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get cur BTC chain mode, status %d\0".as_ptr()) as *const u8), ((b"__wlan_cfg80211_coex_set_btc_chain_mode\0".as_ptr()) as *const u8), status);
        return ((14 as i32)).wrapping_neg();
    }
    if ((cur_mode) == (mode)) {
        return ((114 as i32)).wrapping_neg();
    }
    status = ucfg_coex_psoc_set_btc_chain_mode(psoc, mode);
    if (!((((0 as u32)) == (status)))) {
        qdf_trace_msg((((112 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: unable to set BTC chain mode to %d\0".as_ptr()) as *const u8), ((b"__wlan_cfg80211_coex_set_btc_chain_mode\0".as_ptr()) as *const u8), mode);
        return ((14 as i32)).wrapping_neg();
    }
    {
        vdev_id = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = vdev_id; let __nv = (__old).wrapping_add(1); vdev_id = __nv; __old }; }
            if !(((vdev_id) < ((6 as i32)))) { break '__kf_loop_1; }
            if !({ let __v: *mut wlan_objmgr_vdev = (*((((&raw mut ((*(psoc)).soc_objmgr).wlan_vdev_list)) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((vdev_id) as isize)); vdev_tmp = __v; __v }).is_null() {
                status = ucfg_coex_send_btc_chain_mode(vdev_tmp, mode);
                err = qdf_status_to_os_return(status);
                if (err) != 0 {
                    qdf_trace_msg((((112 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to set btc chain mode to %d for vdev %d\0".as_ptr()) as *const u8), ((b"__wlan_cfg80211_coex_set_btc_chain_mode\0".as_ptr()) as *const u8), mode, vdev_id);
                    return err;
                }
                __qdf_trace_noop((((112 as i32)) as u32), ((b"Set btc chain mode to %d for vdev %d\0".as_ptr()) as *const u8), mode, vdev_id);
                if (!(do_restart)) {
                    continue '__kf_loop_1;
                }
                wlan_coex_config_updated(vdev_tmp, (0 as u8));
            }
        }
    }
    return (0 as i32);
}

// source line 121
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_cfg80211_coex_set_btc_chain_mode(mut vdev: *mut wlan_objmgr_vdev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut tb: [*mut nlattr; 3] = core::mem::zeroed::<[*mut nlattr; 3]>();
    let mut mode: u32 = 0 as u32;
    let mut chain_mode: u32 = 0 as u32;
    let mut restart: bool = false;
    if (wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (2 as i32), ((data) as *const nlattr), data_len, (((&raw const (btc_chain_mode_policy))) as *const nla_policy))) != 0 {
        qdf_trace_msg((((112 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid btc chain mode ATTR\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_coex_set_btc_chain_mode\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))).is_null())) {
        qdf_trace_msg((((112 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: btc chain mode - no attr mode\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_coex_set_btc_chain_mode\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    mode = nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))) as *const nlattr));
    if ((mode) > ((((2 as i32)) as u32))) {
        qdf_trace_msg((((112 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid btc chain mode %d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_coex_set_btc_chain_mode\0".as_ptr()) as *const u8), mode);
        return ((22 as i32)).wrapping_neg();
    }
    restart = (nla_get_flag((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))) as *const nlattr))) != 0;
    chain_mode = __wlan_cfg80211_coex_map_btc_chain_mode(mode);
    if ((chain_mode) == ((((255 as i32)) as u32))) {
        qdf_trace_msg((((112 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid wlan btc chain mode %d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_coex_set_btc_chain_mode\0".as_ptr()) as *const u8), chain_mode);
        return ((22 as i32)).wrapping_neg();
    }
    __qdf_trace_noop((((112 as i32)) as u32), ((b"vdev_id %u mode %u restart %u\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), chain_mode, ((restart) as i32));
    return __wlan_cfg80211_coex_set_btc_chain_mode(vdev, chain_mode, restart);
}

