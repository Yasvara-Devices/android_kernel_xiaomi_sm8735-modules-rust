// ===========================================================================
// LAYER 1: Module Core Logic — wlan_hdd_sta_info
// Source: qcom/opensource/wlan/qcacld-3.0/core/hdd/src/wlan_hdd_sta_info.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 32
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sta_info_string_from_dbgid(mut id: u32) -> *mut u8 {
    static mut strings: [*const u8; 34] = unsafe { { let mut __init: [*const u8; 34] = core::mem::zeroed();
__init[0] = ((b"STA_INFO_ID_RESERVED\0".as_ptr()) as *const u8);
__init[1] = ((b"STA_INFO_CFG80211_GET_LINK_PROPERTIES\0".as_ptr()) as *const u8);
__init[2] = ((b"STA_INFO_SOFTAP_INSPECT_TX_EAP_PKT\0".as_ptr()) as *const u8);
__init[3] = ((b"STA_INFO_SOFTAP_CHECK_WAIT_FOR_TX_EAP_PKT\0".as_ptr()) as *const u8);
__init[4] = ((b"STA_INFO_SOFTAP_INSPECT_DHCP_PACKET\0".as_ptr()) as *const u8);
__init[5] = ((b"STA_INFO_SOFTAP_HARD_START_XMIT\0".as_ptr()) as *const u8);
__init[6] = ((b"STA_INFO_SOFTAP_INIT_TX_RX_STA\0".as_ptr()) as *const u8);
__init[7] = ((b"STA_INFO_SOFTAP_RX_PACKET_CBK\0".as_ptr()) as *const u8);
__init[8] = ((b"STA_INFO_SOFTAP_REGISTER_STA\0".as_ptr()) as *const u8);
__init[9] = ((b"STA_INFO_GET_CACHED_STATION_REMOTE\0".as_ptr()) as *const u8);
__init[10] = ((b"STA_INFO_HDD_GET_STATION_REMOTE\0".as_ptr()) as *const u8);
__init[11] = ((b"STA_INFO_WLAN_HDD_CFG80211_GET_STATION\0".as_ptr()) as *const u8);
__init[12] = ((b"STA_INFO_SOFTAP_DEAUTH_CURRENT_STA\0".as_ptr()) as *const u8);
__init[13] = ((b"STA_INFO_SOFTAP_DEAUTH_ALL_STA\0".as_ptr()) as *const u8);
__init[14] = ((b"STA_INFO_CFG80211_DEL_STATION\0".as_ptr()) as *const u8);
__init[15] = ((b"STA_INFO_HDD_CLEAR_ALL_STA\0".as_ptr()) as *const u8);
__init[16] = ((b"STA_INFO_FILL_STATION_INFO\0".as_ptr()) as *const u8);
__init[17] = ((b"STA_INFO_HOSTAPD_SAP_EVENT_CB\0".as_ptr()) as *const u8);
__init[18] = ((b"STA_INFO_SAP_INDICATE_DISCONNECT_FOR_STA\0".as_ptr()) as *const u8);
__init[19] = ((b"STA_INFO_IS_PEER_ASSOCIATED\0".as_ptr()) as *const u8);
__init[20] = ((b"STA_INFO_SAP_SET_TWO_INTS_GETNONE\0".as_ptr()) as *const u8);
__init[21] = ((b"STA_INFO_SAP_GETASSOC_STAMACADDR\0".as_ptr()) as *const u8);
__init[22] = ((b"STA_INFO_SOFTAP_GET_STA_INFO\0".as_ptr()) as *const u8);
__init[23] = ((b"STA_INFO_GET_SOFTAP_LINKSPEED\0".as_ptr()) as *const u8);
__init[24] = ((b"STA_INFO_CONNECTION_IN_PROGRESS_ITERATOR\0".as_ptr()) as *const u8);
__init[25] = ((b"STA_INFO_SOFTAP_STOP_BSS\0".as_ptr()) as *const u8);
__init[26] = ((b"STA_INFO_SOFTAP_CHANGE_STA_STATE\0".as_ptr()) as *const u8);
__init[27] = ((b"STA_INFO_CLEAR_CACHED_STA_INFO\0".as_ptr()) as *const u8);
__init[28] = ((b"STA_INFO_ATTACH_DETACH\0".as_ptr()) as *const u8);
__init[29] = ((b"STA_INFO_SHOW\0".as_ptr()) as *const u8);
__init[30] = ((b"STA_INFO_SOFTAP_IPA_RX_PKT_CALLBACK\0".as_ptr()) as *const u8);
__init[31] = ((b"STA_INFO_WLAN_HDD_CFG80211_DUMP_STATION\0".as_ptr()) as *const u8);
__init[32] = ((b"STA_INFO_SON_GET_DATRATE_INFO\0".as_ptr()) as *const u8);
__init[33] = ((b"STA_INFO_ID_MAX\0".as_ptr()) as *const u8);
__init } };
    let mut num_dbg_strings: i32 = (((34 as u64)) as i32);
    if ((id) >= (((num_dbg_strings) as u32))) {
        let mut ret: *mut u8 = ((b"\0".as_ptr()) as *mut u8);
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Debug string not found for debug id %d\0".as_ptr()) as *const u8), ((b"sta_info_string_from_dbgid\0".as_ptr()) as *const u8), id);
        return ret;
    }
    return (((*((((&raw mut (strings))) as *mut *const u8)).wrapping_offset((id) as isize))) as *mut u8);
}

// source line 81
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sta_info_init(mut sta_info_container: *mut hdd_sta_info_obj) -> u32 {
    if (!(!(sta_info_container).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Parameter null\0".as_ptr()) as *const u8), ((b"hdd_sta_info_init\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    qdf_spinlock_create((((&raw mut (*(sta_info_container)).sta_obj_lock)) as *mut qdf_spinlock), ((b"hdd_sta_info_init\0".as_ptr()) as *const u8), (88 as i32));
    qdf_list_create((((&raw mut (*(sta_info_container)).sta_obj)) as *mut qdf_list_s), (((32 as i32)) as u32));
    return (0 as u32);
}

// source line 94
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sta_info_deinit(mut sta_info_container: *mut hdd_sta_info_obj) {
    if (!(!(sta_info_container).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Parameter null\0".as_ptr()) as *const u8), ((b"hdd_sta_info_deinit\0".as_ptr()) as *const u8));
        return;
    }
    qdf_list_destroy((((&raw mut (*(sta_info_container)).sta_obj)) as *mut qdf_list_s));
    qdf_spinlock_destroy((((&raw mut (*(sta_info_container)).sta_obj_lock)) as *mut qdf_spinlock));
}

// source line 105
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sta_info_attach(mut sta_info_container: *mut hdd_sta_info_obj, mut sta_info: *mut hdd_station_info) -> u32 {
    if (((!(!(sta_info_container).is_null()))) || ((!(!(sta_info).is_null())))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Parameter(s) null\0".as_ptr()) as *const u8), ((b"hdd_sta_info_attach\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(sta_info_container)).sta_obj_lock)) as *mut qdf_spinlock), ((b"hdd_sta_info_attach\0".as_ptr()) as *const u8));
    hdd_take_sta_info_ref(sta_info_container, sta_info, ((0 as i32)) != 0, (((28 as i32)) as u32));
    qdf_list_insert_front((((&raw mut (*(sta_info_container)).sta_obj)) as *mut qdf_list_s), (((&raw mut (*(sta_info)).sta_node)) as *mut list_head));
    (*(sta_info)).is_attached = ((1 as i32)) != 0;
    qdf_spin_unlock_bh((((&raw mut (*(sta_info_container)).sta_obj_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 126
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_sta_info_detach(mut sta_info_container: *mut hdd_sta_info_obj, mut sta_info: *mut *mut hdd_station_info) {
    let mut info: *mut hdd_station_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_info);
    if (((!(!(sta_info_container).is_null()))) || ((!(!(sta_info).is_null())))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Parameter(s) null\0".as_ptr()) as *const u8), ((b"hdd_sta_info_detach\0".as_ptr()) as *const u8));
        return;
    }
    info = (*(sta_info));
    if (!(!(info).is_null())) {
        return;
    }
    qdf_spin_lock_bh((((&raw mut (*(sta_info_container)).sta_obj_lock)) as *mut qdf_spinlock), ((b"hdd_sta_info_detach\0".as_ptr()) as *const u8));
    if (*(info)).is_attached {
        (*(info)).is_attached = ((0 as i32)) != 0;
        hdd_put_sta_info_ref(sta_info_container, sta_info, ((0 as i32)) != 0, (((28 as i32)) as u32));
    } else {
        qdf_trace_msg((((51 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Stainfo is already detached\0".as_ptr()) as *const u8), ((b"hdd_sta_info_detach\0".as_ptr()) as *const u8));
    }
    qdf_spin_unlock_bh((((&raw mut (*(sta_info_container)).sta_obj_lock)) as *mut qdf_spinlock));
}

// source line 154
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_get_sta_info_by_id(mut sta_info_container: *mut hdd_sta_info_obj, mut idx: i32, mut sta_info_dbgid: u32) -> *mut hdd_station_info {
    let mut sta_info: *mut hdd_station_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_info);
    let mut i: i32 = (0 as i32);
    if (!(!(sta_info_container).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Parameter(s) null\0".as_ptr()) as *const u8), ((b"hdd_get_sta_info_by_id\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_info);
    }
    qdf_spin_lock_bh((((&raw mut (*(sta_info_container)).sta_obj_lock)) as *mut qdf_spinlock), ((b"hdd_get_sta_info_by_id\0".as_ptr()) as *const u8));
    {
        sta_info = { {
}
((((((((*((((&raw mut (*((((&raw mut (*(sta_info_container)).sta_obj)) as *mut qdf_list_s))).anchor)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdd_station_info) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut hdd_station_info = { {
}
(((((((((*(sta_info)).sta_node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdd_station_info) }; sta_info = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(sta_info)).sta_node)) as *mut list_head)) as *const list_head), (((((&raw mut (*((((&raw mut (*(sta_info_container)).sta_obj)) as *mut qdf_list_s))).anchor)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if qdf_is_macaddr_broadcast((((((&raw mut (*(sta_info)).sta_mac)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
                continue '__kf_loop_1;
            }
            if ((i) == (idx)) {
                hdd_take_sta_info_ref(sta_info_container, sta_info, ((0 as i32)) != 0, sta_info_dbgid);
                qdf_spin_unlock_bh((((&raw mut (*(sta_info_container)).sta_obj_lock)) as *mut qdf_spinlock));
                return sta_info;
            }
            { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
        }
    }
    qdf_spin_unlock_bh((((&raw mut (*(sta_info_container)).sta_obj_lock)) as *mut qdf_spinlock));
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_info);
}

// source line 186
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_get_sta_info_by_mac(mut sta_info_container: *mut hdd_sta_info_obj, mut mac_addr: *const u8, mut sta_info_dbgid: u32, mut match_mac_type: u32) -> *mut hdd_station_info {
    let mut sta_info: *mut hdd_station_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_info);
    if (((((!(!(mac_addr).is_null()))) || ((!(!(sta_info_container).is_null()))))) || ((((qdf_is_macaddr_zero(((((mac_addr) as *mut qdf_mac_addr)) as *const qdf_mac_addr))) as i32)) != 0)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Parameter(s) null\0".as_ptr()) as *const u8), ((b"hdd_get_sta_info_by_mac\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_info);
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"match_mac_type %d sta_info_dbgid %d %pM\0".as_ptr()) as *const u8), match_mac_type, sta_info_dbgid, mac_addr);
    qdf_spin_lock_bh((((&raw mut (*(sta_info_container)).sta_obj_lock)) as *mut qdf_spinlock), ((b"hdd_get_sta_info_by_mac\0".as_ptr()) as *const u8));
    {
        sta_info = { {
}
((((((((*((((&raw mut (*((((&raw mut (*(sta_info_container)).sta_obj)) as *mut qdf_list_s))).anchor)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdd_station_info) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut hdd_station_info = { {
}
(((((((((*(sta_info)).sta_node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdd_station_info) }; sta_info = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(sta_info)).sta_node)) as *mut list_head)) as *const list_head), (((((&raw mut (*((((&raw mut (*(sta_info_container)).sta_obj)) as *mut qdf_list_s))).anchor)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((((((((((1 as i32)) as u32)) & (match_mac_type))) != 0) && ((((qdf_is_macaddr_equal((((((&raw mut (*(sta_info)).sta_mac)) as *mut qdf_mac_addr)) as *const qdf_mac_addr), ((((mac_addr) as *mut qdf_mac_addr)) as *const qdf_mac_addr))) as i32)) != 0))) || (((((((((2 as i32)) as u32)) & (match_mac_type))) != 0) && ((((qdf_is_macaddr_equal((((((&raw mut (*(sta_info)).mld_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr), ((((mac_addr) as *mut qdf_mac_addr)) as *const qdf_mac_addr))) as i32)) != 0)))) {
                hdd_take_sta_info_ref(sta_info_container, sta_info, ((0 as i32)) != 0, sta_info_dbgid);
                qdf_spin_unlock_bh((((&raw mut (*(sta_info_container)).sta_obj_lock)) as *mut qdf_spinlock));
                return sta_info;
            }
        }
    }
    qdf_spin_unlock_bh((((&raw mut (*(sta_info_container)).sta_obj_lock)) as *mut qdf_spinlock));
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_info);
}

// source line 223
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_take_sta_info_ref(mut sta_info_container: *mut hdd_sta_info_obj, mut sta_info: *mut hdd_station_info, mut lock_required: bool, mut sta_info_dbgid: u32) {
    if (((!(!(sta_info_container).is_null()))) || ((!(!(sta_info).is_null())))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Parameter(s) null\0".as_ptr()) as *const u8), ((b"hdd_take_sta_info_ref\0".as_ptr()) as *const u8));
        return;
    }
    if ((sta_info_dbgid) >= ((((36 as i32)) as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid sta_info debug id %d\0".as_ptr()) as *const u8), ((b"hdd_take_sta_info_ref\0".as_ptr()) as *const u8), sta_info_dbgid);
        return;
    }
    if lock_required {
        qdf_spin_lock_bh((((&raw mut (*(sta_info_container)).sta_obj_lock)) as *mut qdf_spinlock), ((b"hdd_take_sta_info_ref\0".as_ptr()) as *const u8));
    }
    qdf_atomic_inc((((&raw mut (*(sta_info)).ref_cnt)) as *mut atomic_t));
    qdf_atomic_inc((((((((&raw mut (*(sta_info)).ref_cnt_dbgid)) as *mut atomic_t)).wrapping_offset((sta_info_dbgid) as isize))) as *mut atomic_t));
    if lock_required {
        qdf_spin_unlock_bh((((&raw mut (*(sta_info_container)).sta_obj_lock)) as *mut qdf_spinlock));
    }
}

// source line 249
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_put_sta_info_ref(mut sta_info_container: *mut hdd_sta_info_obj, mut sta_info: *mut *mut hdd_station_info, mut lock_required: bool, mut sta_info_dbgid: u32) {
    let mut info: *mut hdd_station_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_info);
    let mut addr: qdf_mac_addr = core::mem::zeroed::<qdf_mac_addr>();
    if (((!(!(sta_info_container).is_null()))) || ((!(!(sta_info).is_null())))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Parameter(s) null\0".as_ptr()) as *const u8), ((b"hdd_put_sta_info_ref\0".as_ptr()) as *const u8));
        return;
    }
    info = (*(sta_info));
    if (!(!(info).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: station info NULL\0".as_ptr()) as *const u8), ((b"hdd_put_sta_info_ref\0".as_ptr()) as *const u8));
        return;
    }
    if ((sta_info_dbgid) >= ((((36 as i32)) as u32))) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid sta_info debug id %d\0".as_ptr()) as *const u8), ((b"hdd_put_sta_info_ref\0".as_ptr()) as *const u8), sta_info_dbgid);
        return;
    }
    if lock_required {
        qdf_spin_lock_bh((((&raw mut (*(sta_info_container)).sta_obj_lock)) as *mut qdf_spinlock), ((b"hdd_put_sta_info_ref\0".as_ptr()) as *const u8));
    }
    if (!((qdf_atomic_read((((((((&raw mut (*(info)).ref_cnt_dbgid)) as *mut atomic_t)).wrapping_offset((sta_info_dbgid) as isize))) as *mut atomic_t))) != 0)) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Sta_info ref count put is detected without get for debug id %s\0".as_ptr()) as *const u8), ((b"hdd_put_sta_info_ref\0".as_ptr()) as *const u8), sta_info_string_from_dbgid(sta_info_dbgid));
        {
            {
            }
        }
    }
    qdf_atomic_dec((((&raw mut (*(info)).ref_cnt)) as *mut atomic_t));
    qdf_atomic_dec((((((((&raw mut (*(info)).ref_cnt_dbgid)) as *mut atomic_t)).wrapping_offset((sta_info_dbgid) as isize))) as *mut atomic_t));
    if (qdf_atomic_read((((&raw mut (*(info)).ref_cnt)) as *mut atomic_t))) != 0 {
        if lock_required {
            qdf_spin_unlock_bh((((&raw mut (*(sta_info_container)).sta_obj_lock)) as *mut qdf_spinlock));
        }
        return;
    }
    qdf_copy_macaddr((((&raw mut (addr))) as *mut qdf_mac_addr), (((((&raw mut (*(info)).sta_mac)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
    if (((*(info)).assoc_req_ies).len) != 0 {
        __qdf_mem_free(((((*(info)).assoc_req_ies).ptr) as *mut core::ffi::c_void));
        ((*(info)).assoc_req_ies).ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        ((*(info)).assoc_req_ies).len = (0 as u32);
    }
    qdf_list_remove_node((((&raw mut (*(sta_info_container)).sta_obj)) as *mut qdf_list_s), (((&raw mut (*(info)).sta_node)) as *mut list_head));
    __qdf_mem_free(((info) as *mut core::ffi::c_void));
    (*(sta_info)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_info);
    if lock_required {
        qdf_spin_unlock_bh((((&raw mut (*(sta_info_container)).sta_obj_lock)) as *mut qdf_spinlock));
    }
    __qdf_trace_noop((((51 as i32)) as u32), ((b"STA_INFO: %pM freed\0".as_ptr()) as *const u8), (((&raw mut (addr).bytes)) as *mut u8));
}

// source line 316
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_clear_cached_sta_info(mut adapter: *mut hdd_adapter) {
    let mut sta_info: *mut hdd_station_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_info);
    let mut tmp: *mut hdd_station_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_info);
    if (!(!(adapter).is_null())) {
        qdf_trace_msg((((51 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Parameter null\0".as_ptr()) as *const u8), ((b"hdd_clear_cached_sta_info\0".as_ptr()) as *const u8));
        return;
    }
    {
        { { { { { qdf_spin_lock_bh((((&raw mut ((*(adapter)).cache_sta_info_list).sta_obj_lock)) as *mut qdf_spinlock), ((b"hdd_clear_cached_sta_info\0".as_ptr()) as *const u8)); hdd_get_front_sta_info_no_lock((((&raw mut (*(adapter)).cache_sta_info_list)) as *mut hdd_sta_info_obj), (((&raw mut (sta_info))) as *mut *mut hdd_station_info)) }; (if !(sta_info).is_null() { { hdd_take_sta_info_ref((((&raw mut (*(adapter)).cache_sta_info_list)) as *mut hdd_sta_info_obj), sta_info, ((0 as i32)) != 0, (((27 as i32)) as u32)); } } else { { (0 as i32); } }) }; hdd_get_next_sta_info_no_lock((((&raw mut (*(adapter)).cache_sta_info_list)) as *mut hdd_sta_info_obj), sta_info, (((&raw mut (tmp))) as *mut *mut hdd_station_info)) }; (if !(tmp).is_null() { { hdd_take_sta_info_ref((((&raw mut (*(adapter)).cache_sta_info_list)) as *mut hdd_sta_info_obj), tmp, ((0 as i32)) != 0, (((27 as i32)) as u32)); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut ((*(adapter)).cache_sta_info_list).sta_obj_lock)) as *mut qdf_spinlock)) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { { { qdf_spin_lock_bh((((&raw mut ((*(adapter)).cache_sta_info_list).sta_obj_lock)) as *mut qdf_spinlock), ((b"hdd_clear_cached_sta_info\0".as_ptr()) as *const u8)); { let __v: *mut hdd_station_info = tmp; sta_info = __v; __v } }; hdd_get_next_sta_info_no_lock((((&raw mut (*(adapter)).cache_sta_info_list)) as *mut hdd_sta_info_obj), sta_info, (((&raw mut (tmp))) as *mut *mut hdd_station_info)) }; (if !(tmp).is_null() { { hdd_take_sta_info_ref((((&raw mut (*(adapter)).cache_sta_info_list)) as *mut hdd_sta_info_obj), tmp, ((0 as i32)) != 0, (((27 as i32)) as u32)); } } else { { (0 as i32); } }) }; qdf_spin_unlock_bh((((&raw mut ((*(adapter)).cache_sta_info_list).sta_obj_lock)) as *mut qdf_spinlock)) }; }
            if !(!(sta_info).is_null()) { break '__kf_loop_1; }
            hdd_sta_info_detach((((&raw mut (*(adapter)).cache_sta_info_list)) as *mut hdd_sta_info_obj), (((&raw mut (sta_info))) as *mut *mut hdd_station_info));
            hdd_put_sta_info_ref((((&raw mut (*(adapter)).cache_sta_info_list)) as *mut hdd_sta_info_obj), (((&raw mut (sta_info))) as *mut *mut hdd_station_info), ((1 as i32)) != 0, (((27 as i32)) as u32));
        }
    }
}

// source line 334
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_get_front_sta_info_no_lock(mut sta_info_container: *mut hdd_sta_info_obj, mut out_sta_info: *mut *mut hdd_station_info) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    (*(out_sta_info)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_info);
    status = qdf_list_peek_front((((&raw mut (*(sta_info_container)).sta_obj)) as *mut qdf_list_s), (((&raw mut (node))) as *mut *mut list_head));
    if (((0 as u32)) != (status)) {
        return status;
    }
    (*(out_sta_info)) = { {
}
(((((((node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdd_station_info) };
    return (0 as u32);
}

// source line 354
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdd_get_next_sta_info_no_lock(mut sta_info_container: *mut hdd_sta_info_obj, mut current_sta_info: *mut hdd_station_info, mut out_sta_info: *mut *mut hdd_station_info) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    if (!(!(current_sta_info).is_null())) {
        return (((4 as i32)) as u32);
    }
    (*(out_sta_info)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdd_station_info);
    status = qdf_list_peek_next((((&raw mut (*(sta_info_container)).sta_obj)) as *mut qdf_list_s), (((&raw mut (*(current_sta_info)).sta_node)) as *mut list_head), (((&raw mut (node))) as *mut *mut list_head));
    if (((0 as u32)) != (status)) {
        return status;
    }
    (*(out_sta_info)) = { {
}
(((((((node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdd_station_info) };
    return (0 as u32);
}

