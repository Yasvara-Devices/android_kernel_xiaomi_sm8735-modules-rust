// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_sap_cond_chan_switch
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_sap_cond_chan_switch.c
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
    pub static conditional_chan_switch_policy: [nla_policy; 3] = unsafe { { let mut __init: [nla_policy; 3] = core::mem::zeroed();
__init[1].r#type = (((11 as i32)) as u8);
__init[2].r#type = (((3 as i32)) as u8);
__init } };
}
pub use __globals::conditional_chan_switch_policy;

// source line 59
unsafe extern "C" fn __wlan_hdd_cfg80211_conditional_chan_switch(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut hdd_ctx: *mut hdd_context = ((wiphy_priv(wiphy)) as *mut hdd_context);
    let mut dev: *mut net_device = (*(wdev)).netdev;
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut tb: [*mut nlattr; 3] = core::mem::zeroed::<[*mut nlattr; 3]>();
    let mut freq_len: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut freq: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut is_dfs_mode_enabled: bool = ((0 as i32)) != 0;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter(%s)\0".as_ptr()) as *const u8), (((&raw mut (*(dev)).name)) as *mut u8));
    ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_conditional_chan_switch\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return ret;
    }
    if (((0 as u32)) != (ucfg_mlme_get_dfs_master_capability((*(hdd_ctx)).psoc, (((&raw mut (is_dfs_mode_enabled))) as *mut bool)))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get dfs master capability\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_conditional_chan_switch\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(is_dfs_mode_enabled)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: DFS master capability is not present in the driver\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_conditional_chan_switch\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if ((hdd_get_conparam()) == ((((5 as i32)) as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_conditional_chan_switch\0".as_ptr()) as *const u8));
        return ((1 as i32)).wrapping_neg();
    }
    adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    if (((*(adapter)).device_mode) != ((((1 as i32)) as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid device mode %d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_conditional_chan_switch\0".as_ptr()) as *const u8), (*(adapter)).device_mode);
        return ((22 as i32)).wrapping_neg();
    }
    if (wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (2 as i32), ((data) as *const nlattr), data_len, (((&raw const (conditional_chan_switch_policy))) as *const nla_policy))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid ATTR\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_conditional_chan_switch\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Frequency list is missing\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_conditional_chan_switch\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    freq_len = (({ let __a: u64 = ((nla_len((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))) as *const nlattr))) as u64); let __b: u64 = (4u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    if ((freq_len) > ((((102 as i32)) as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: insufficient space to hold channels\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_conditional_chan_switch\0".as_ptr()) as *const u8));
        return ((12 as i32)).wrapping_neg();
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"freq_len=%d\0".as_ptr()) as *const u8), freq_len);
    freq = ((nla_data((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))) as *const nlattr))) as *mut u32);
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (freq_len))) { break '__kf_loop_1; }
            __qdf_trace_noop((((51 as i32)) as u32), ((b"freq[%d]=%d\0".as_ptr()) as *const u8), i, (*(freq).wrapping_offset((i) as isize)));
        }
    }
    ret = wlan_hdd_request_pre_cac(hdd_ctx, (*(freq).wrapping_offset(((0 as i32)) as isize)));
    if (ret) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pre cac request failed with reason:%d\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_conditional_chan_switch\0".as_ptr()) as *const u8), ret);
        return ret;
    }
    return (0 as i32);
}

// source line 154
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_conditional_chan_switch(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut errno: i32 = __osif_vdev_sync_op_start((*(wdev)).netdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_cfg80211_conditional_chan_switch\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_conditional_chan_switch(wiphy, wdev, data, data_len);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_cfg80211_conditional_chan_switch\0".as_ptr()) as *const u8));
    return errno;
}

