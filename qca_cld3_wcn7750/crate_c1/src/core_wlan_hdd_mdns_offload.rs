// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_mdns_offload
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_mdns_offload.c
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
    pub static wlan_hdd_set_mdns_offload_policy: [nla_policy; 7] = unsafe { { let mut __init: [nla_policy; 7] = core::mem::zeroed();
__init[1].r#type = (((6 as i32)) as u8);
__init[2].r#type = (((8 as i32)) as u8);
__init[3].r#type = (((8 as i32)) as u8);
__init[4].r#type = (((5 as i32)) as u8);
__init[4].len = (((63 as i32)) as u16);
__init[5].r#type = (((2 as i32)) as u8);
__init[6].r#type = (((11 as i32)) as u8);
__init[6].len = (((512 as i32)) as u16);
__init } };
}
pub use __globals::wlan_hdd_set_mdns_offload_policy;

// source line 55
unsafe extern "C" fn hdd_extract_mdns_attr(mut tb: *mut *mut nlattr, mut mdns_info: *mut mdns_config_info) -> i32 {
    let mut len: i32 = 0 as i32;
    let mut count: i32 = 0 as i32;
    if (!(!((*(tb).wrapping_offset(((4 as i32)) as isize))).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mDNS_FQDN attr failed\0".as_ptr()) as *const u8), ((b"hdd_extract_mdns_attr\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((22 as i32)).wrapping_neg();
    }
    len = ((nla_len((((*(tb).wrapping_offset(((4 as i32)) as isize))) as *const nlattr))) as i32);
    (*(mdns_info)).fqdn_len = ((len) as u32);
    (*(mdns_info)).fqdn_type = (0 as u32);
    wlan_cfg80211_nla_strscpy((((&raw mut (*(mdns_info)).fqdn_data)) as *mut u8), (((*(tb).wrapping_offset(((4 as i32)) as isize))) as *const nlattr), (64u64));
    if (!(!((*(tb).wrapping_offset(((5 as i32)) as isize))).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mDNS_RR count attr failed\0".as_ptr()) as *const u8), ((b"hdd_extract_mdns_attr\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((22 as i32)).wrapping_neg();
    }
    count = ((nla_get_u16((((*(tb).wrapping_offset(((5 as i32)) as isize))) as *const nlattr))) as i32);
    (*(mdns_info)).resource_record_count = ((count) as u32);
    if (!(!((*(tb).wrapping_offset(((6 as i32)) as isize))).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mDNS_Response attr failed\0".as_ptr()) as *const u8), ((b"hdd_extract_mdns_attr\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((22 as i32)).wrapping_neg();
    }
    len = ((nla_len((((*(tb).wrapping_offset(((6 as i32)) as isize))) as *const nlattr))) as i32);
    (*(mdns_info)).answer_payload_len = ((len) as u32);
    nla_memcpy((((((&raw mut (*(mdns_info)).answer_payload_data)) as *mut u8)) as *mut core::ffi::c_void), ((nla_data((((*(tb).wrapping_offset(((6 as i32)) as isize))) as *const nlattr))) as *const nlattr), (((512u64)) as i32));
    return (0 as i32);
}

// source line 109
unsafe extern "C" fn __wlan_hdd_cfg80211_set_mdns_offload(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut dev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut curr_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut tb: [*mut nlattr; 7] = core::mem::zeroed::<[*mut nlattr; 7]>();
    let mut tb2: [*mut nlattr; 7] = core::mem::zeroed::<[*mut nlattr; 7]>();
    let mut mdns_info: *mut mdns_config_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mdns_config_info);
    let mut is_mdns_enable: bool = false;
    let mut errno: i32 = 0 as i32;
    let mut rem: i32 = 0 as i32;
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
    '__lbl_out: {
        dev = (*(wdev)).netdev;
        hdd_ctx = ((wiphy_priv(wiphy)) as *mut hdd_context);
        adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*(dev)).name)) as *mut u8));
        errno = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_set_mdns_offload\0".as_ptr()) as *const u8));
        if (errno) != 0 {
            return errno;
        }
        if ((hdd_get_conparam()) == ((((5 as i32)) as u32))) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_set_mdns_offload\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            return ((22 as i32)).wrapping_neg();
        }
        if (!((((((*(adapter)).device_mode) == ((0 as u32)))) || ((((*(adapter)).device_mode) == ((((2 as i32)) as u32))))))) {
            { static mut __last_ticks__1: u64 = 0 as u64;
let mut __ticks__2: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__3: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__1).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__2))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: mDNS is only supported in STA or P2P CLI modes!\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_set_mdns_offload\0".as_ptr()) as *const u8));
    __last_ticks__1 = __ticks__2;
    rate_limited__3 = ((0 as i32)) != 0;
}
rate_limited__3 };
            return ((524 as i32)).wrapping_neg();
        }
        if (wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (6 as i32), ((data) as *const nlattr), data_len, (((&raw const (wlan_hdd_set_mdns_offload_policy))) as *const nla_policy))) != 0 {
            { static mut __last_ticks__4: u64 = 0 as u64;
let mut __ticks__5: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__6: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__4).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__5))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid attr\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_set_mdns_offload\0".as_ptr()) as *const u8));
    __last_ticks__4 = __ticks__5;
    rate_limited__6 = ((0 as i32)) != 0;
}
rate_limited__6 };
            return ((22 as i32)).wrapping_neg();
        }
        if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))).is_null())) {
            os_if_fwol_disable_mdns_offload((*(hdd_ctx)).psoc);
            __qdf_trace_noop_ret((((51 as i32)) as u32), ((b"MDNS offload is disabled\0".as_ptr()) as *const u8));
            return (0 as i32);
        }
        is_mdns_enable = (nla_get_flag((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))) as *const nlattr))) != 0;
        if (((((is_mdns_enable) as i32)) != 0) && ((!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))).is_null())))) {
            { static mut __last_ticks__7: u64 = 0 as u64;
let mut __ticks__8: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__9: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__7).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__8))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid mDNS table of records\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_set_mdns_offload\0".as_ptr()) as *const u8));
    __last_ticks__7 = __ticks__8;
    rate_limited__9 = ((0 as i32)) != 0;
}
rate_limited__9 };
            return ((22 as i32)).wrapping_neg();
        }
        mdns_info = ((__qdf_mem_malloc((600u64), ((b"__wlan_hdd_cfg80211_set_mdns_offload\0".as_ptr()) as *const u8), (((160 as i32)) as u32))) as *mut mdns_config_info);
        if (!(!(mdns_info).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        (*(mdns_info)).enable = is_mdns_enable;
        (*(mdns_info)).vdev_id = (((*((*(adapter)).deflink)).vdev_id) as u32);
        {
            { { let __v: *mut nlattr = ((nla_data((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))) as *const nlattr))) as *mut nlattr); curr_attr = __v; __v }; { let __v: i32 = ((nla_len((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))) as *const nlattr))) as i32); rem = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut nlattr = nla_next(((curr_attr) as *const nlattr), (((&raw mut (rem))) as *mut i32)); curr_attr = __v; __v }; }
                if !((nla_ok(((curr_attr) as *const nlattr), rem)) != 0) { break '__kf_loop_1; }
                if (wlan_cfg80211_nla_parse((((&raw mut (tb2))) as *mut *mut nlattr), (6 as i32), ((nla_data(((curr_attr) as *const nlattr))) as *const nlattr), ((nla_len(((curr_attr) as *const nlattr))) as i32), (((&raw const (wlan_hdd_set_mdns_offload_policy))) as *const nla_policy))) != 0 {
                    { static mut __last_ticks__10: u64 = 0 as u64;
let mut __ticks__11: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__12: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__10).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__11))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to parse mDNS table of records\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_set_mdns_offload\0".as_ptr()) as *const u8));
    __last_ticks__10 = __ticks__11;
    rate_limited__12 = ((0 as i32)) != 0;
}
rate_limited__12 };
                    errno = ((22 as i32)).wrapping_neg();
                    break '__lbl_out;
                }
                errno = hdd_extract_mdns_attr((((&raw mut (tb2))) as *mut *mut nlattr), mdns_info);
                if (errno) != 0 {
                    { static mut __last_ticks__13: u64 = 0 as u64;
let mut __ticks__14: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__15: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__13).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__14))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to extract MDNS nested attrs\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_set_mdns_offload\0".as_ptr()) as *const u8));
    __last_ticks__13 = __ticks__14;
    rate_limited__15 = ((0 as i32)) != 0;
}
rate_limited__15 };
                    break '__lbl_out;
                }
            }
        }
        os_if_fwol_enable_mdns_offload((*(hdd_ctx)).psoc, mdns_info);
    } // label: out
    __qdf_mem_free(((mdns_info) as *mut core::ffi::c_void));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return errno;
    0 as i32
}

// source line 205
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_set_mdns_offload(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut errno: i32 = 0 as i32;
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    errno = __osif_vdev_sync_op_start((*(wdev)).netdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_cfg80211_set_mdns_offload\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_set_mdns_offload(wiphy, wdev, data, data_len);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_cfg80211_set_mdns_offload\0".as_ptr()) as *const u8));
    return errno;
}

