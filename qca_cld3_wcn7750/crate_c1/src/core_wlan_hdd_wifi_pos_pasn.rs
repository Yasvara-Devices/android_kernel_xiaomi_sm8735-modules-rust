// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_wifi_pos_pasn
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_wifi_pos_pasn.c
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
    pub static wifi_pos_pasn_auth_status_policy: [nla_policy; 46] = unsafe { { let mut __init: [nla_policy; 46] = core::mem::zeroed();
__init[1].r#type = (((3 as i32)) as u8);
__init[2].r#type = (((8 as i32)) as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static wifi_pos_pasn_auth_policy: [nla_policy; 5] = unsafe { { let mut __init: [nla_policy; 5] = core::mem::zeroed();
__init[1].r#type = (((11 as i32)) as u8);
__init[1].validation_type = (((1 as i32)) as u8);
nla_policy::__fld_set_min(&raw mut __init[1], (((6 as i32)) as i16));
nla_policy::__fld_set_max(&raw mut __init[1], (((6 as i32)) as i16));
__init[2].r#type = (((11 as i32)) as u8);
__init[2].validation_type = (((1 as i32)) as u8);
nla_policy::__fld_set_min(&raw mut __init[2], (((6 as i32)) as i16));
nla_policy::__fld_set_max(&raw mut __init[2], (((6 as i32)) as i16));
__init[4].r#type = (((6 as i32)) as u8);
__init[3].r#type = (((6 as i32)) as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static wifi_pos_pasn_set_ranging_ctx_policy: [nla_policy; 9] = unsafe { { let mut __init: [nla_policy; 9] = core::mem::zeroed();
__init[1].r#type = (((3 as i32)) as u8);
__init[2].r#type = (((11 as i32)) as u8);
__init[2].validation_type = (((1 as i32)) as u8);
nla_policy::__fld_set_min(&raw mut __init[2], (((6 as i32)) as i16));
nla_policy::__fld_set_max(&raw mut __init[2], (((6 as i32)) as i16));
__init[3].r#type = (((11 as i32)) as u8);
__init[3].validation_type = (((1 as i32)) as u8);
nla_policy::__fld_set_min(&raw mut __init[3], (((6 as i32)) as i16));
nla_policy::__fld_set_max(&raw mut __init[3], (((6 as i32)) as i16));
__init[4].r#type = (((3 as i32)) as u8);
__init[5].r#type = (((11 as i32)) as u8);
__init[5].len = (((64 as i32)) as u16);
__init[6].r#type = (((3 as i32)) as u8);
__init[7].r#type = (((11 as i32)) as u8);
__init[7].len = (((64 as i32)) as u16);
__init } };
}
pub use __globals::wifi_pos_pasn_auth_status_policy;
pub use __globals::wifi_pos_pasn_auth_policy;
pub use __globals::wifi_pos_pasn_set_ranging_ctx_policy;

// source line 73
unsafe extern "C" fn wlan_hdd_cfg80211_send_pasn_auth_status(mut wiphy: *mut wiphy, mut dev: *mut net_device, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut hdd_ctx: *mut hdd_context = ((wiphy_priv(wiphy)) as *mut hdd_context);
    let mut adapter: *mut hdd_adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
    let mut pasn_data: *mut wlan_pasn_auth_status = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_pasn_auth_status);
    let mut tb: [*mut nlattr; 46] = core::mem::zeroed::<[*mut nlattr; 46]>();
    let mut tb2: [*mut nlattr; 5] = core::mem::zeroed::<[*mut nlattr; 5]>();
    let mut curr_attr: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut status: u32 = (0 as u32);
    let mut is_pasn_success: bool = ((0 as i32)) != 0;
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = (0 as i32);
    let mut rem: i32 = 0 as i32;
    if ((hdd_get_conparam()) == ((((5 as i32)) as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_send_pasn_auth_status\0".as_ptr()) as *const u8));
        return ((1 as i32)).wrapping_neg();
    }
    if (__wlan_hdd_validate_vdev_id((*((*(adapter)).deflink)).vdev_id, ((b"wlan_hdd_cfg80211_send_pasn_auth_status\0".as_ptr()) as *const u8))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    ret = __wlan_hdd_validate_context(hdd_ctx, ((b"wlan_hdd_cfg80211_send_pasn_auth_status\0".as_ptr()) as *const u8));
    if (ret) != 0 {
        return ret;
    }
    if (wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (45 as i32), ((data) as *const nlattr), data_len, (((&raw const (wifi_pos_pasn_auth_status_policy))) as *const nla_policy))) != 0 {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid PASN auth status attributes\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_send_pasn_auth_status\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No PASN peer\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_send_pasn_auth_status\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((22 as i32)).wrapping_neg();
    }
    pasn_data = ((__qdf_mem_malloc((260u64), ((b"wlan_hdd_cfg80211_send_pasn_auth_status\0".as_ptr()) as *const u8), (((111 as i32)) as u32))) as *mut wlan_pasn_auth_status);
    if (!(!(pasn_data).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(pasn_data)).vdev_id = (*((*(adapter)).deflink)).vdev_id;
    {
        { { let __v: *mut nlattr = ((nla_data((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))) as *const nlattr))) as *mut nlattr); curr_attr = __v; __v }; { let __v: i32 = ((nla_len((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))) as *const nlattr))) as i32); rem = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut nlattr = nla_next(((curr_attr) as *const nlattr), (((&raw mut (rem))) as *mut i32)); curr_attr = __v; __v }; }
            if !((nla_ok(((curr_attr) as *const nlattr), rem)) != 0) { break '__kf_loop_1; }
            if (wlan_cfg80211_nla_parse_nested((((&raw mut (tb2))) as *mut *mut nlattr), (4 as i32), ((curr_attr) as *const nlattr), (((&raw const (wifi_pos_pasn_auth_policy))) as *const nla_policy))) != 0 {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nla_parse failed\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_send_pasn_auth_status\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                __qdf_mem_free(((pasn_data) as *mut core::ffi::c_void));
                return ((22 as i32)).wrapping_neg();
            }
            is_pasn_success = (nla_get_flag((((*((((&raw mut (tb2))) as *mut *mut nlattr)).wrapping_offset(((4 as i32)) as isize))) as *const nlattr))) != 0;
            if (!(is_pasn_success)) {
                ((*((((&raw mut (*(pasn_data)).auth_status)) as *mut wlan_pasn_auth_status_peer_info)).wrapping_offset((i) as isize))).status = (((1 as i32)) as u32);
            }
            __qdf_trace_noop((((51 as i32)) as u32), ((b"PASN auth status:%d\0".as_ptr()) as *const u8), ((*((((&raw mut (*(pasn_data)).auth_status)) as *mut wlan_pasn_auth_status_peer_info)).wrapping_offset((i) as isize))).status);
            if !((*((((&raw mut (tb2))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))).is_null() {
                nla_memcpy((((((&raw mut (((*((((&raw mut (*(pasn_data)).auth_status)) as *mut wlan_pasn_auth_status_peer_info)).wrapping_offset((i) as isize))).peer_mac).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((*((((&raw mut (tb2))) as *mut *mut nlattr)).wrapping_offset(((2 as i32)) as isize))) as *const nlattr), (6 as i32));
                __qdf_trace_noop((((51 as i32)) as u32), ((b"Peer mac[%d]: %pM\0".as_ptr()) as *const u8), i, (((&raw mut (((*((((&raw mut (*(pasn_data)).auth_status)) as *mut wlan_pasn_auth_status_peer_info)).wrapping_offset((i) as isize))).peer_mac).bytes)) as *mut u8));
            }
            if !((*((((&raw mut (tb2))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))).is_null() {
                nla_memcpy((((((&raw mut (((*((((&raw mut (*(pasn_data)).auth_status)) as *mut wlan_pasn_auth_status_peer_info)).wrapping_offset((i) as isize))).self_mac).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((*((((&raw mut (tb2))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))) as *const nlattr), (6 as i32));
                __qdf_trace_noop((((51 as i32)) as u32), ((b"Src addr[%d]: %pM\0".as_ptr()) as *const u8), i, (((&raw mut (((*((((&raw mut (*(pasn_data)).auth_status)) as *mut wlan_pasn_auth_status_peer_info)).wrapping_offset((i) as isize))).self_mac).bytes)) as *mut u8));
            }
            { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
            { let __lp = ((&raw mut (*(pasn_data)).num_peers)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            if (((((*(pasn_data)).num_peers) as i32)) >= ((16 as i32))) {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid num_peers:%d\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_send_pasn_auth_status\0".as_ptr()) as *const u8), (((*(pasn_data)).num_peers) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                __qdf_mem_free(((pasn_data) as *mut core::ffi::c_void));
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    status = wifi_pos_send_pasn_auth_status((*(hdd_ctx)).psoc, pasn_data);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Send pasn auth status failed\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_send_pasn_auth_status\0".as_ptr()) as *const u8));
    }
    __qdf_mem_free(((pasn_data) as *mut core::ffi::c_void));
    ret = qdf_status_to_os_return(status);
    return ret;
}

// source line 173
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_wifi_pos_send_pasn_auth_status(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    let mut errno: i32 = __osif_vdev_sync_op_start((*(wdev)).netdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_wifi_pos_send_pasn_auth_status\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = wlan_hdd_cfg80211_send_pasn_auth_status(wiphy, (*(wdev)).netdev, data, data_len);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_wifi_pos_send_pasn_auth_status\0".as_ptr()) as *const u8));
    return errno;
}

// source line 194
unsafe extern "C" fn wlan_cfg80211_set_pasn_key(mut adapter: *mut hdd_adapter, mut tb: *mut *mut nlattr) -> i32 {
    let mut crypto_key: *mut wlan_crypto_key = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut psoc: *mut wlan_objmgr_psoc = (*((*(adapter)).hdd_ctx)).psoc;
    let mut peer_mac: qdf_mac_addr = { let mut __init: qdf_mac_addr = core::mem::zeroed();
__init };
    let mut pasn_status: *mut wlan_pasn_auth_status = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_pasn_auth_status);
    let mut is_ltf_keyseed_required: bool = false;
    let mut status: u32 = 0 as u32;
    let mut ret: i32 = (0 as i32);
    let mut cipher_len: i32 = 0 as i32;
    let mut cipher: u32 = 0 as u32;
    vdev = __hdd_objmgr_get_vdev_by_user((*(adapter)).deflink, (((13 as i32)) as u32), ((b"wlan_cfg80211_set_pasn_key\0".as_ptr()) as *const u8));
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Key params is NULL\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_set_pasn_key\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    crypto_key = ((__qdf_mem_malloc((432u64), ((b"wlan_cfg80211_set_pasn_key\0".as_ptr()) as *const u8), (((217 as i32)) as u32))) as *mut wlan_crypto_key);
    if (!(!(crypto_key).is_null())) {
        __hdd_objmgr_put_vdev_by_user(vdev, (((13 as i32)) as u32), ((b"wlan_cfg80211_set_pasn_key\0".as_ptr()) as *const u8));
        return ((12 as i32)).wrapping_neg();
    }
    if (!(!((*(tb).wrapping_offset(((6 as i32)) as isize))).is_null())) {
        __hdd_objmgr_put_vdev_by_user(vdev, (((13 as i32)) as u32), ((b"wlan_cfg80211_set_pasn_key\0".as_ptr()) as *const u8));
        __qdf_mem_free(((crypto_key) as *mut core::ffi::c_void));
        return ((22 as i32)).wrapping_neg();
    }
    cipher = nla_get_u32((((*(tb).wrapping_offset(((6 as i32)) as isize))) as *const nlattr));
    (*(crypto_key)).cipher_type = osif_nl_to_crypto_cipher_type(cipher);
    cipher_len = osif_nl_to_crypto_cipher_len(cipher);
    (*(crypto_key)).keylen = ((nla_len((((*(tb).wrapping_offset(((5 as i32)) as isize))) as *const nlattr))) as u8);
    if ((((((cipher_len) < ((0 as i32)))) || ((((((*(crypto_key)).keylen) as i32)) < (cipher_len))))) || ((((((*(crypto_key)).keylen) as i32)) > ((48 as i32))))) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid key length %d\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_set_pasn_key\0".as_ptr()) as *const u8), (((*(crypto_key)).keylen) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        __hdd_objmgr_put_vdev_by_user(vdev, (((13 as i32)) as u32), ((b"wlan_cfg80211_set_pasn_key\0".as_ptr()) as *const u8));
        __qdf_mem_free(((crypto_key) as *mut core::ffi::c_void));
        return ((22 as i32)).wrapping_neg();
    }
    (*(crypto_key)).keyix = (0 as u16);
    qdf_mem_copy((((((((((&raw mut (*(crypto_key)).keyval)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), ((nla_data((((*(tb).wrapping_offset(((5 as i32)) as isize))) as *const nlattr))) as *const core::ffi::c_void), (((*(crypto_key)).keylen) as u32));
    if (!(!((*(tb).wrapping_offset(((3 as i32)) as isize))).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: BSSID is not present\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_set_pasn_key\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        __hdd_objmgr_put_vdev_by_user(vdev, (((13 as i32)) as u32), ((b"wlan_cfg80211_set_pasn_key\0".as_ptr()) as *const u8));
        __qdf_mem_free(((crypto_key) as *mut core::ffi::c_void));
        return ((22 as i32)).wrapping_neg();
    }
    qdf_mem_copy((((((&raw mut (*(crypto_key)).macaddr)) as *mut u8)) as *mut core::ffi::c_void), ((nla_data((((*(tb).wrapping_offset(((3 as i32)) as isize))) as *const nlattr))) as *const core::ffi::c_void), (((6 as i32)) as u32));
    qdf_mem_copy((((((&raw mut (peer_mac).bytes)) as *mut u8)) as *mut core::ffi::c_void), ((nla_data((((*(tb).wrapping_offset(((3 as i32)) as isize))) as *const nlattr))) as *const core::ffi::c_void), (((6 as i32)) as u32));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"PASN unicast key opmode %d, key_len %d\0".as_ptr()) as *const u8), ((*(vdev)).vdev_mlme).vdev_opmode, (((*(crypto_key)).keylen) as i32));
    status = ucfg_crypto_set_key_req(vdev, crypto_key, (0 as u32));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PASN set_key failed\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_set_pasn_key\0".as_ptr()) as *const u8));
        __hdd_objmgr_put_vdev_by_user(vdev, (((13 as i32)) as u32), ((b"wlan_cfg80211_set_pasn_key\0".as_ptr()) as *const u8));
        __qdf_mem_free(((crypto_key) as *mut core::ffi::c_void));
        return ((14 as i32)).wrapping_neg();
    }
    __hdd_objmgr_put_vdev_by_user(vdev, (((13 as i32)) as u32), ((b"wlan_cfg80211_set_pasn_key\0".as_ptr()) as *const u8));
    __qdf_mem_free(((crypto_key) as *mut core::ffi::c_void));
    peer = wlan_objmgr_get_peer_by_mac(psoc, (((&raw mut (peer_mac).bytes)) as *mut u8), (((13 as i32)) as u32));
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PASN peer is not found\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_set_pasn_key\0".as_ptr()) as *const u8));
        return ((14 as i32)).wrapping_neg();
    }
    is_ltf_keyseed_required = ucfg_wifi_pos_is_ltf_keyseed_required_for_peer(peer);
    wlan_objmgr_peer_release_ref(peer, (((13 as i32)) as u32));
    if is_ltf_keyseed_required {
        return (0 as i32);
    }
    pasn_status = ((__qdf_mem_malloc((260u64), ((b"wlan_cfg80211_set_pasn_key\0".as_ptr()) as *const u8), (((299 as i32)) as u32))) as *mut wlan_pasn_auth_status);
    if (!(!(pasn_status).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(pasn_status)).vdev_id = (*((*(adapter)).deflink)).vdev_id;
    (*(pasn_status)).num_peers = (((1 as i32)) as u8);
    qdf_mem_copy((((((&raw mut (((*((((&raw mut (*(pasn_status)).auth_status)) as *mut wlan_pasn_auth_status_peer_info)).wrapping_offset(((0 as i32)) as isize))).peer_mac).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (peer_mac).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    if !((*(tb).wrapping_offset(((2 as i32)) as isize))).is_null() {
        qdf_mem_copy((((((&raw mut (((*((((&raw mut (*(pasn_status)).auth_status)) as *mut wlan_pasn_auth_status_peer_info)).wrapping_offset(((0 as i32)) as isize))).self_mac).bytes)) as *mut u8)) as *mut core::ffi::c_void), ((nla_data((((*(tb).wrapping_offset(((2 as i32)) as isize))) as *const nlattr))) as *const core::ffi::c_void), (((6 as i32)) as u32));
    }
    status = wifi_pos_send_pasn_auth_status(psoc, pasn_status);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Send PASN auth status failed\0".as_ptr()) as *const u8), ((b"wlan_cfg80211_set_pasn_key\0".as_ptr()) as *const u8));
    }
    ret = qdf_status_to_os_return(status);
    __qdf_mem_free(((pasn_status) as *mut core::ffi::c_void));
    return ret;
}

// source line 329
unsafe extern "C" fn wlan_hdd_cfg80211_send_set_ltf_keyseed_mlo_vdev(mut hdd_ctx: *mut hdd_context, mut vdev: *mut wlan_objmgr_vdev, mut adapter: *mut hdd_adapter, mut data: *mut wlan_crypto_ltf_keyseed_data, mut link_id: i32) -> u32 {
    let mut link_vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut link: u16 = 0 as u16;
    let mut vdev_count: u16 = (0 as u16);
    let mut peer_link_mac: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut original_mac: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    let mut wlan_vdev_list: [*mut wlan_objmgr_vdev; 2] = { let mut __init: [*mut wlan_objmgr_vdev; 2] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
__init };
    let mut status: u32 = 0 as u32;
    let mut vdev_id: u8 = 0 as u8;
    let mut link_info: *mut wlan_hdd_link_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_hdd_link_info);
    if (!(wlan_vdev_mlme_is_mlo_vdev(vdev))) {
        return (0 as u32);
    }
    qdf_copy_macaddr((((&raw mut (peer_link_mac))) as *mut qdf_mac_addr), (((((&raw mut (*(data)).peer_mac_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
    qdf_copy_macaddr((((&raw mut (original_mac))) as *mut qdf_mac_addr), (((((&raw mut (*(data)).peer_mac_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
    mlo_sta_get_vdev_list(vdev, (((&raw mut (vdev_count))) as *mut u16), (((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev));
    {
        link = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = link; let __nv = (__old).wrapping_add(1); link = __nv; __old }; }
            if !(((((link) as i32)) < (((vdev_count) as i32)))) { break '__kf_loop_1; }
            link_vdev = (*((((&raw mut (wlan_vdev_list))) as *mut *mut wlan_objmgr_vdev)).wrapping_offset((link) as isize));
            vdev_id = wlan_vdev_get_id(link_vdev);
            link_info = hdd_get_link_info_by_vdev(hdd_ctx, ((vdev_id) as u32));
            if (!(!(link_info).is_null())) {
                mlo_release_vdev_ref(link_vdev);
                continue '__kf_loop_1;
            }
            peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
            match (((*(adapter)).device_mode) as i128) {
                1 => '__kf_sw_2: {
                    if wlan_vdev_mlme_is_mlo_vdev(link_vdev) {
                        peer = wlan_hdd_ml_sap_get_peer(link_vdev, (((((&raw mut (peer_link_mac).bytes)) as *mut u8)) as *const u8));
                    }
                    break '__kf_sw_2;
                },
                _ => '__kf_sw_2: {
                    peer = wlan_objmgr_vdev_try_get_bsspeer(link_vdev, (((6 as i32)) as u32));
                    break '__kf_sw_2;
                },
            }
            if !(peer).is_null() {
                qdf_mem_copy((((((&raw mut (peer_link_mac).bytes)) as *mut u8)) as *mut core::ffi::c_void), ((wlan_peer_get_macaddr(peer)) as *const core::ffi::c_void), (((6 as i32)) as u32));
                wlan_objmgr_peer_release_ref(peer, (((6 as i32)) as u32));
            } else {
                if (((((wlan_vdev_mlme_is_mlo_link_vdev(link_vdev)) as i32)) != 0) && ((((*(adapter)).device_mode) == ((0 as u32))))) {
                    status = wlan_hdd_mlo_copy_partner_addr_from_mlie(link_vdev, (((&raw mut (peer_link_mac))) as *mut qdf_mac_addr));
                    if (((0 as u32)) != (status)) {
                        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get peer address from ML IEs\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_send_set_ltf_keyseed_mlo_vdev\0".as_ptr()) as *const u8));
                        mlo_release_vdev_ref(link_vdev);
                        continue '__kf_loop_1;
                    }
                } else {
                    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer is null\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_send_set_ltf_keyseed_mlo_vdev\0".as_ptr()) as *const u8));
                    mlo_release_vdev_ref(link_vdev);
                    continue '__kf_loop_1;
                }
            }
            qdf_copy_macaddr((((&raw mut (*(data)).peer_mac_addr)) as *mut qdf_mac_addr), (((((&raw mut (peer_link_mac))) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
            (*(data)).vdev_id = wlan_vdev_get_id(link_vdev);
            status = wlan_crypto_set_ltf_keyseed((*(hdd_ctx)).psoc, data);
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Set LTF Keyseed failed vdev:%d for peer: %pM\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_send_set_ltf_keyseed_mlo_vdev\0".as_ptr()) as *const u8), (((*(data)).vdev_id) as i32), (((&raw mut ((*(data)).peer_mac_addr).bytes)) as *mut u8));
                mlo_release_vdev_ref(link_vdev);
                continue '__kf_loop_1;
            }
            mlo_release_vdev_ref(link_vdev);
        }
    }
    qdf_copy_macaddr((((&raw mut (*(data)).peer_mac_addr)) as *mut qdf_mac_addr), (((((&raw mut (original_mac))) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
    return (0 as u32);
}

// source line 429
unsafe extern "C" fn wlan_hdd_cfg80211_send_set_ltf_keyseed(mut wiphy: *mut wiphy, mut dev: *mut net_device, mut tb: *mut *mut nlattr) -> i32 {
    let mut hdd_ctx: *mut hdd_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_context);
    let mut adapter: *mut hdd_adapter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_adapter);
    let mut pasn_auth_status: *mut wlan_pasn_auth_status = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_pasn_auth_status);
    let mut peer: *mut wlan_objmgr_peer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_peer);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    let mut data: *mut wlan_crypto_ltf_keyseed_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_ltf_keyseed_data);
    let mut status: u32 = 0 as u32;
    let mut is_ltf_keyseed_required: bool = false;
    let mut peer_type: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut __ticks: u64 = 0 as u64;
    let mut rate_limited: bool = false;
    let mut __ticks__2: u64 = 0 as u64;
    let mut rate_limited__3: bool = false;
    let mut __ticks__5: u64 = 0 as u64;
    let mut rate_limited__6: bool = false;
    let mut __ticks__8: u64 = 0 as u64;
    let mut rate_limited__9: bool = false;
    '__lbl_err: {
        hdd_ctx = ((wiphy_priv(wiphy)) as *mut hdd_context);
        adapter = ((netdev_priv(((dev) as *const net_device))) as *mut hdd_adapter);
        status = (0 as u32);
        __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
        if ((hdd_get_conparam()) == ((((5 as i32)) as u32))) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Command not allowed in FTM mode\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_send_set_ltf_keyseed\0".as_ptr()) as *const u8));
            return ((1 as i32)).wrapping_neg();
        }
        if (__wlan_hdd_validate_vdev_id((*((*(adapter)).deflink)).vdev_id, ((b"wlan_hdd_cfg80211_send_set_ltf_keyseed\0".as_ptr()) as *const u8))) != 0 {
            return ((22 as i32)).wrapping_neg();
        }
        ret = __wlan_hdd_validate_context(hdd_ctx, ((b"wlan_hdd_cfg80211_send_set_ltf_keyseed\0".as_ptr()) as *const u8));
        if (ret) != 0 {
            return ret;
        }
        data = ((__qdf_mem_malloc((64u64), ((b"wlan_hdd_cfg80211_send_set_ltf_keyseed\0".as_ptr()) as *const u8), (((457 as i32)) as u32))) as *mut wlan_crypto_ltf_keyseed_data);
        if (!(!(data).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        (*(data)).vdev_id = (*((*(adapter)).deflink)).vdev_id;
        vdev = wlan_objmgr_get_vdev_by_id_from_psoc((*(hdd_ctx)).psoc, (*(data)).vdev_id, (((40 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Vdev is not found for id:%d\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_send_set_ltf_keyseed\0".as_ptr()) as *const u8), (((*(data)).vdev_id) as i32));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        if (!(!((*(tb).wrapping_offset(((3 as i32)) as isize))).is_null())) {
            wlan_objmgr_vdev_release_ref(vdev, (((40 as i32)) as u32));
            { static mut __last_ticks__1: u64 = 0 as u64;
let mut __ticks__2: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__3: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__1).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__2))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: BSSID is not present\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_send_set_ltf_keyseed\0".as_ptr()) as *const u8));
    __last_ticks__1 = __ticks__2;
    rate_limited__3 = ((0 as i32)) != 0;
}
rate_limited__3 };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        qdf_mem_copy((((((&raw mut ((*(data)).peer_mac_addr).bytes)) as *mut u8)) as *mut core::ffi::c_void), ((nla_data((((*(tb).wrapping_offset(((3 as i32)) as isize))) as *const nlattr))) as *const core::ffi::c_void), (((6 as i32)) as u32));
        if !((*(tb).wrapping_offset(((2 as i32)) as isize))).is_null() {
            qdf_mem_copy((((((&raw mut ((*(data)).src_mac_addr).bytes)) as *mut u8)) as *mut core::ffi::c_void), ((nla_data((((*(tb).wrapping_offset(((2 as i32)) as isize))) as *const nlattr))) as *const core::ffi::c_void), (((6 as i32)) as u32));
        }
        (*(data)).key_seed_len = nla_len((((*(tb).wrapping_offset(((7 as i32)) as isize))) as *const nlattr));
        if (((((!(((*(data)).key_seed_len) != 0))) || ((((((*(data)).key_seed_len) as i32)) < ((32 as i32)))))) || ((((((*(data)).key_seed_len) as i32)) > ((48 as i32))))) {
            wlan_objmgr_vdev_release_ref(vdev, (((40 as i32)) as u32));
            { static mut __last_ticks__4: u64 = 0 as u64;
let mut __ticks__5: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__6: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__4).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__5))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid key seed length:%d\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_send_set_ltf_keyseed\0".as_ptr()) as *const u8), (((*(data)).key_seed_len) as i32));
    __last_ticks__4 = __ticks__5;
    rate_limited__6 = ((0 as i32)) != 0;
}
rate_limited__6 };
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        qdf_mem_copy((((((&raw mut (*(data)).key_seed)) as *mut u8)) as *mut core::ffi::c_void), ((nla_data((((*(tb).wrapping_offset(((7 as i32)) as isize))) as *const nlattr))) as *const core::ffi::c_void), (((*(data)).key_seed_len) as u32));
        if wlan_vdev_mlme_is_mlo_vdev(vdev) {
            status = wlan_hdd_cfg80211_send_set_ltf_keyseed_mlo_vdev(hdd_ctx, vdev, adapter, data, ((1 as i32)).wrapping_neg());
        } else {
            status = wlan_crypto_set_ltf_keyseed((*(hdd_ctx)).psoc, data);
        }
        wlan_objmgr_vdev_release_ref(vdev, (((40 as i32)) as u32));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Set LTF Keyseed failed vdev_id:%d\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_send_set_ltf_keyseed\0".as_ptr()) as *const u8), (((*(data)).vdev_id) as i32));
            ret = qdf_status_to_os_return(status);
            break '__lbl_err;
        }
        peer = wlan_objmgr_get_peer_by_mac((*(hdd_ctx)).psoc, (((&raw mut ((*(data)).peer_mac_addr).bytes)) as *mut u8), (((13 as i32)) as u32));
        if (!(!(peer).is_null())) {
            { static mut __last_ticks__7: u64 = 0 as u64;
let mut __ticks__8: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__9: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__7).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__8))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: PASN peer is not found\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_send_set_ltf_keyseed\0".as_ptr()) as *const u8));
    __last_ticks__7 = __ticks__8;
    rate_limited__9 = ((0 as i32)) != 0;
}
rate_limited__9 };
            ret = (0 as i32);
            break '__lbl_err;
        }
        peer_type = wlan_peer_get_peer_type(peer);
        if ((peer_type) != ((((12 as i32)) as u32))) {
            wlan_objmgr_peer_release_ref(peer, (((13 as i32)) as u32));
            ret = (0 as i32);
            break '__lbl_err;
        }
        is_ltf_keyseed_required = ucfg_wifi_pos_is_ltf_keyseed_required_for_peer(peer);
        wlan_objmgr_peer_release_ref(peer, (((13 as i32)) as u32));
        if (!(is_ltf_keyseed_required)) {
            ret = (0 as i32);
            break '__lbl_err;
        }
        pasn_auth_status = ((__qdf_mem_malloc((260u64), ((b"wlan_hdd_cfg80211_send_set_ltf_keyseed\0".as_ptr()) as *const u8), (((566 as i32)) as u32))) as *mut wlan_pasn_auth_status);
        if (!(!(pasn_auth_status).is_null())) {
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_err;
        }
        (*(pasn_auth_status)).vdev_id = (*((*(adapter)).deflink)).vdev_id;
        (*(pasn_auth_status)).num_peers = (((1 as i32)) as u8);
        qdf_mem_copy((((((&raw mut (((*((((&raw mut (*(pasn_auth_status)).auth_status)) as *mut wlan_pasn_auth_status_peer_info)).wrapping_offset(((0 as i32)) as isize))).peer_mac).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(data)).peer_mac_addr).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        qdf_mem_copy((((((&raw mut (((*((((&raw mut (*(pasn_auth_status)).auth_status)) as *mut wlan_pasn_auth_status_peer_info)).wrapping_offset(((0 as i32)) as isize))).self_mac).bytes)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(data)).src_mac_addr).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
        __qdf_trace_noop((((51 as i32)) as u32), ((b"vdev:%d Send pasn auth status\0".as_ptr()) as *const u8), (((*(pasn_auth_status)).vdev_id) as i32));
        status = wifi_pos_send_pasn_auth_status((*(hdd_ctx)).psoc, pasn_auth_status);
        __qdf_mem_free(((pasn_auth_status) as *mut core::ffi::c_void));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Send PASN auth status failed\0".as_ptr()) as *const u8), ((b"wlan_hdd_cfg80211_send_set_ltf_keyseed\0".as_ptr()) as *const u8));
        }
        ret = qdf_status_to_os_return(status);
    } // label: err
    __qdf_mem_free(((data) as *mut core::ffi::c_void));
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return ret;
    0 as i32
}

// source line 595
unsafe extern "C" fn __wlan_hdd_cfg80211_set_secure_ranging_context(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut hdd_ctx: *mut hdd_context = ((wiphy_priv(wiphy)) as *mut hdd_context);
    let mut adapter: *mut hdd_adapter = ((netdev_priv((((*(wdev)).netdev) as *const net_device))) as *mut hdd_adapter);
    let mut errno: i32 = (0 as i32);
    let mut tb: [*mut nlattr; 9] = core::mem::zeroed::<[*mut nlattr; 9]>();
    let mut peer_mac: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    __qdf_trace_noop((((51 as i32)) as u32), ((b"enter\0".as_ptr()) as *const u8));
    if (wlan_cfg80211_nla_parse((((&raw mut (tb))) as *mut *mut nlattr), (8 as i32), ((data) as *const nlattr), data_len, (((&raw const (wifi_pos_pasn_set_ranging_ctx_policy))) as *const nla_policy))) != 0 {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid PASN auth status attributes\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_set_secure_ranging_context\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Action attribute is missing\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_set_secure_ranging_context\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return ((22 as i32)).wrapping_neg();
    }
    if ((nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))) as *const nlattr))) == ((0 as u32))) {
        if ((!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((5 as i32)) as isize))).is_null()) && ((((nla_len((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((5 as i32)) as isize))) as *const nlattr))) as i32)) != 0)) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Sec ranging CTX TK\0".as_ptr()) as *const u8));
            errno = wlan_cfg80211_set_pasn_key(adapter, (((&raw mut (tb))) as *mut *mut nlattr));
            if (errno) != 0 {
                return errno;
            }
        }
        if ((!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((7 as i32)) as isize))).is_null()) && ((((nla_len((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((7 as i32)) as isize))) as *const nlattr))) as i32)) != 0)) {
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Set LTF keyseed\0".as_ptr()) as *const u8));
            errno = wlan_hdd_cfg80211_send_set_ltf_keyseed(wiphy, (*(wdev)).netdev, (((&raw mut (tb))) as *mut *mut nlattr));
            if (errno) != 0 {
                return errno;
            }
        }
    } else {
        if ((nla_get_u32((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((1 as i32)) as isize))) as *const nlattr))) == ((((1 as i32)) as u32))) {
            if (!(!((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((3 as i32)) as isize))).is_null())) {
                { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer mac address attribute is missing\0".as_ptr()) as *const u8), ((b"__wlan_hdd_cfg80211_set_secure_ranging_context\0".as_ptr()) as *const u8));
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                return ((22 as i32)).wrapping_neg();
            }
            qdf_mem_copy((((((&raw mut (peer_mac).bytes)) as *mut u8)) as *mut core::ffi::c_void), ((nla_data((((*((((&raw mut (tb))) as *mut *mut nlattr)).wrapping_offset(((3 as i32)) as isize))) as *const nlattr))) as *const core::ffi::c_void), (((6 as i32)) as u32));
            __qdf_trace_noop((((51 as i32)) as u32), ((b"Delete PASN peer%pM\0".as_ptr()) as *const u8), (((&raw mut (peer_mac).bytes)) as *mut u8));
            wifi_pos_send_pasn_peer_deauth((*(hdd_ctx)).psoc, (((&raw mut (peer_mac))) as *mut qdf_mac_addr));
        }
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"exit\0".as_ptr()) as *const u8));
    return errno;
}

// source line 660
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_hdd_cfg80211_set_secure_ranging_context(mut wiphy: *mut wiphy, mut wdev: *mut wireless_dev, mut data: *const core::ffi::c_void, mut data_len: i32) -> i32 {
    let mut errno: i32 = 0 as i32;
    let mut vdev_sync: *mut osif_vdev_sync = (core::ptr::null_mut::<core::ffi::c_void>() as *mut osif_vdev_sync);
    errno = __osif_vdev_sync_op_start((*(wdev)).netdev, (((&raw mut (vdev_sync))) as *mut *mut osif_vdev_sync), ((b"wlan_hdd_cfg80211_set_secure_ranging_context\0".as_ptr()) as *const u8));
    if (errno) != 0 {
        return errno;
    }
    errno = __wlan_hdd_cfg80211_set_secure_ranging_context(wiphy, wdev, data, data_len);
    __osif_vdev_sync_op_stop(vdev_sync, ((b"wlan_hdd_cfg80211_set_secure_ranging_context\0".as_ptr()) as *const u8));
    return errno;
}

