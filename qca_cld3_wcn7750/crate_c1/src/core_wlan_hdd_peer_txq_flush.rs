// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_peer_txq_flush
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_peer_txq_flush.c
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
    pub static peer_txq_flush_policy: [nla_policy; 5] = unsafe { { let mut __init: [nla_policy; 5] = core::mem::zeroed();
__init[1].r#type = (((11 as i32)) as u8);
__init[1].validation_type = (((1 as i32)) as u8);
nla_policy::__fld_set_min(&raw mut __init[1], (((6 as i32)) as i16));
nla_policy::__fld_set_max(&raw mut __init[1], (((6 as i32)) as i16));
__init[2].r#type = (((1 as i32)) as u8);
__init[3].r#type = (((3 as i32)) as u8);
__init[4].r#type = (((3 as i32)) as u8);
__init } };
}
pub use __globals::peer_txq_flush_policy;

// source line 48
unsafe extern "C" fn map_txq_policy(mut policy: u32) -> u32 {
    match ((policy) as i128) {
        0 => '__kf_sw_1: {
            return (0 as u32);
        },
        1 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((2 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 71
unsafe extern "C" fn hdd_peer_txq_flush_config(mut adapter: *mut hdd_adapter, mut tb: *mut *mut nlattr) -> i32 {
    let mut dp_soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"hdd_peer_txq_flush_config\0".as_ptr()) as *const u8));
    let mut addr: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    let mut ac: u32 = 0 as u32;
    let mut tid: u32 = 0 as u32;
    let mut cmd_id: u32 = 0 as u32;
    let mut txq_policy: u32 = 0 as u32;
    let mut cdp_policy: u32 = 0 as u32;
    if (((!(!(tb).is_null()))) || ((!(!(dp_soc).is_null())))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid attributes\0".as_ptr()) as *const u8), ((b"hdd_peer_txq_flush_config\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    nla_memcpy((((((&raw mut (addr))) as *mut u8)) as *mut core::ffi::c_void), (((*(tb).wrapping_offset(((1 as i32)) as isize))) as *const nlattr), (6 as i32));
    if !((*(tb).wrapping_offset(((3 as i32)) as isize))).is_null() {
        tid = nla_get_u32((((*(tb).wrapping_offset(((3 as i32)) as isize))) as *const nlattr));
        cmd_id = (((4 as i32)) as u32);
        if (!(!((*(tb).wrapping_offset((cmd_id) as isize))).is_null())) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Flush policy not provided\0".as_ptr()) as *const u8), ((b"hdd_peer_txq_flush_config\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
        txq_policy = nla_get_u32((((*(tb).wrapping_offset((cmd_id) as isize))) as *const nlattr));
        cdp_policy = map_txq_policy(txq_policy);
        if ((cdp_policy) == ((((3 as i32)) as u32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid dp flush policy %d\0".as_ptr()) as *const u8), ((b"hdd_peer_txq_flush_config\0".as_ptr()) as *const u8), txq_policy);
            return ((22 as i32)).wrapping_neg();
        }
        ac = (0 as u32);
    } else {
        if !((*(tb).wrapping_offset(((2 as i32)) as isize))).is_null() {
            ac = ((nla_get_u8((((*(tb).wrapping_offset(((2 as i32)) as isize))) as *const nlattr))) as u32);
            cdp_policy = (((3 as i32)) as u32);
            tid = (0 as u32);
        } else {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No ac/tid mask\0".as_ptr()) as *const u8), ((b"hdd_peer_txq_flush_config\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
    }
    return cdp_set_peer_txq_flush_config(((dp_soc) as *mut cdp_soc_t), (*((*(adapter)).deflink)).vdev_id, (((&raw mut (addr))) as *mut u8), ((ac) as u8), tid, cdp_policy);
}

// source line 127
unsafe extern "C" fn __wlan_hdd_cfg80211_peer_txq_flush_config(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut hdd_ctx: *mut hdd_context = ((wiphy_priv(wiphy)) as *mut hdd_context);
    let mut dev: *mut net_device = (*(wdev)).netdev;
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    let mut tb: [*mut nlattr; 5] = core::mem::zeroed::<[*mut nlattr; 5]>();
    let mut ret: i32 = 0 as i32;
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    ret = __wlan_hdd_validate_context(hdd_ctx, ((b"__wlan_hdd_cfg80211_peer_txq_flush_config\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return ret;
    }
    if ((hdd_get_conparam()) == ((((5 as i32)) as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_peer_txq_flush_config\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (4 as i32), ((data) as *const nlattr), data_len, (((&raw const (peer_txq_flush_policy))) as *const nla_policy))) != 0 {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid attributes\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_peer_txq_flush_config\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer mac not provided\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_peer_txq_flush_config\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))).is_null()))) && ((!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((3 as i32)) as isize))).is_null())))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: AC/TID mask not provided\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_peer_txq_flush_config\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    ret = hdd_peer_txq_flush_config(adapter, (((&raw mut (tb))) as *mut *mut nlattr));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return ret;
}

// source line 172
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_peer_txq_flush_config(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut attr: *const core::ffi::c_void, mut attr_len: i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    ret = __osif_vdev_sync_op_start((*(wdev)).netdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_cfg80211_peer_txq_flush_config\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return ret;
    }
    ret = __wlan_hdd_cfg80211_peer_txq_flush_config(wiphy, wdev, attr, attr_len);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_cfg80211_peer_txq_flush_config\0".as_ptr()) as *const u8));
    return ret;
}

