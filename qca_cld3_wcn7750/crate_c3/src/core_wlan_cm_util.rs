// ===========================================================================
// LAYER 1: Module Core Logic — wlan_cm_util
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/mlme/connection_mgr/core/src/wlan_cm_util.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 37
unsafe extern "C" fn cm_get_prefix_for_cm_id(mut source: u32) -> u32 {
    match ((source) as i128) {
        0 | 11 | 14 | 16 => '__kf_sw_1: {
            return (((201326592 as i32)) as u32);
        },
        1 | 3 | 2 | 4 | 18 | 19 => '__kf_sw_1: {
            return (((251658240 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (((218103808 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 56
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_get_cm_id(mut cm_ctx: *mut cnx_mgr, mut source: u32) -> u32 {
    let mut cm_id: u32 = 0 as u32;
    let mut prefix: u32 = 0 as u32;
    let mut vdev_id: u8 = wlan_vdev_get_id((*(cm_ctx)).vdev);
    prefix = cm_get_prefix_for_cm_id(source);
    cm_id = ((qdf_atomic_inc_return((((&raw mut (*(cm_ctx)).global_cmd_id)) as *mut atomic_t))) as u32);
    cm_id = ((cm_id) & ((((65535 as i32)) as u32)));
    cm_id = ((((((((((vdev_id) as i32)) << (((16 as i32)) as u32))) & ((16711680 as i32)))) as u32)) | (cm_id));
    cm_id = ((cm_id) | (prefix));
    if ((((source) == ((((17 as i32)) as u32)))) || (((source) == ((((16 as i32)) as u32))))) {
        { let __old = cm_id; let __nv = (__old | ((((268435456 as i32)) as u32))); cm_id = __nv; __nv };
    }
    return cm_id;
}

// source line 75
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_get_cm_ctx_fl(mut vdev: *mut wlan_objmgr_vdev, mut func: *const u8, mut line: u32) -> *mut cnx_mgr {
    let mut vdev_mlme: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    let mut cm_ctx: *mut cnx_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnx_mgr);
    let mut op_mode: u32 = 0 as u32;
    if (!(!(vdev).is_null())) {
        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:%u: vdev is NULL\0".as_ptr()) as *const u8), func, line);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnx_mgr);
    }
    op_mode = wlan_vdev_mlme_get_opmode(vdev);
    if ((((op_mode) != ((0 as u32)))) && (((op_mode) != ((((2 as i32)) as u32))))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnx_mgr);
    }
    vdev_mlme = wlan_vdev_mlme_get_cmpt_obj(vdev);
    if !(vdev_mlme).is_null() {
        cm_ctx = (*(vdev_mlme)).cnx_mgr_ctx;
    }
    if (!(!(cm_ctx).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:%u: vdev %d cm_ctx is NULL\0".as_ptr()) as *const u8), func, line, ((wlan_vdev_get_id(vdev)) as i32));
    }
    return cm_ctx;
}

// source line 102
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_get_ext_hdl_fl(mut vdev: *mut wlan_objmgr_vdev, mut func: *const u8, mut line: u32) -> *mut cm_ext_obj {
    let mut cm_ctx: *mut cnx_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnx_mgr);
    let mut ext_ctx: *mut cm_ext_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_ext_obj);
    cm_ctx = cm_get_cm_ctx_fl(vdev, func, line);
    if !(cm_ctx).is_null() {
        ext_ctx = (*(cm_ctx)).ext_cm_ptr;
    }
    if (!(!(ext_ctx).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s:%u: vdev %d cm ext ctx is NULL\0".as_ptr()) as *const u8), func, line, ((wlan_vdev_get_id(vdev)) as i32));
    }
    return ext_ctx;
}

// source line 118
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_reset_active_cm_id(mut vdev: *mut wlan_objmgr_vdev, mut cm_id: u32) {
    let mut cm_ctx: *mut cnx_mgr = cm_get_cm_ctx_fl(vdev, ((b"cm_reset_active_cm_id\0".as_ptr()) as *const u8), (((122 as i32)) as u32));
    if (!(!(cm_ctx).is_null())) {
        return;
    }
    if (((*(cm_ctx)).active_cm_id) == (cm_id)) {
        (*(cm_ctx)).active_cm_id = (4294967295 as u32);
    }
}

// source line 173
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_req_lock_acquire(mut cm_ctx: *mut cnx_mgr) {
    qdf_mutex_acquire((((&raw mut (*(cm_ctx)).cm_req_lock)) as *mut qdf_lock_s));
}

// source line 178
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_req_lock_release(mut cm_ctx: *mut cnx_mgr) {
    qdf_mutex_release((((&raw mut (*(cm_ctx)).cm_req_lock)) as *mut qdf_lock_s));
}

// source line 185
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_set_key(mut cm_ctx: *mut cnx_mgr, mut unicast: bool, mut key_idx: u8, mut bssid: *mut qdf_mac_addr) -> u32 {
    let mut cipher: u32 = 0 as u32;
    let mut crypto_key: *mut wlan_crypto_key = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
    let mut wep_key_idx: u8 = (0 as u8);
    let mut mac_addr: *const u8 = ((bssid) as *const u8);
    cipher = wlan_crypto_get_cipher((*(cm_ctx)).vdev, mac_addr, unicast, key_idx);
    if ((((((cipher) == ((0 as u32)))) || (((cipher) == ((((15 as i32)) as u32)))))) || (((cipher) == ((((16 as i32)) as u32))))) {
        wep_key_idx = ((wlan_crypto_get_default_key_idx((*(cm_ctx)).vdev, ((0 as i32)) != 0)) as u8);
        crypto_key = wlan_crypto_get_key((*(cm_ctx)).vdev, mac_addr, wep_key_idx);
        if (!(!(crypto_key).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL crypto key at index=%d\0".as_ptr()) as *const u8), ((b"cm_set_key\0".as_ptr()) as *const u8), ((wep_key_idx) as i32));
            return (((29 as i32)) as u32);
        }
        qdf_mem_copy((((((&raw mut (*(crypto_key)).macaddr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(bssid)).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    } else {
        crypto_key = wlan_crypto_get_key((*(cm_ctx)).vdev, mac_addr, key_idx);
        if (!(!(crypto_key).is_null())) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: NULL crypto key at index=%d\0".as_ptr()) as *const u8), ((b"cm_set_key\0".as_ptr()) as *const u8), ((key_idx) as i32));
            return (((29 as i32)) as u32);
        }
    }
    return wlan_crypto_set_key_req((*(cm_ctx)).vdev, crypto_key, (((if (((unicast) as i32)) != 0 { (0 as i32) } else { (1 as i32) })) as u32));
}

// source line 219
unsafe extern "C" fn cm_dump_sm_history(mut vdev: *mut wlan_objmgr_vdev) {
    let mut vdev_mlme: *mut vdev_mlme_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vdev_mlme_obj);
    let mut vdev_sm: *mut wlan_sm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_sm);
    vdev_mlme = ((wlan_objmgr_vdev_get_comp_private_obj(vdev, (0 as u32))) as *mut vdev_mlme_obj);
    if (!(!(vdev_mlme).is_null())) {
        return;
    }
    vdev_sm = (*(vdev_mlme)).sm_hdl;
    if (!(!(vdev_sm).is_null())) {
        return;
    }
    wlan_sm_print_history(vdev_sm);
    cm_sm_history_print(vdev);
}

// source line 238
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_store_wep_key(mut cm_ctx: *mut cnx_mgr, mut req: *mut wlan_cm_connect_req, mut cm_id: u32) {
    let mut crypto: *mut wlan_cm_connect_crypto_info = (((&raw mut (*(req)).crypto)) as *mut wlan_cm_connect_crypto_info);
    let mut crypto_key: *mut wlan_crypto_key = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
    let mut status: u32 = 0 as u32;
    let mut cipher_type: u32 = 0 as u32;
    let mut wep_keys: *mut wlan_cm_wep_key_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_wep_key_params);
    if (!(((((*(crypto)).ciphers_pairwise) & ((((98304 as i32)) as u32)))) != 0)) {
        return;
    }
    if ((((*(crypto)).ciphers_pairwise) & ((((32768 as i32)) as u32)))) != 0 {
        cipher_type = (((15 as i32)) as u32);
    } else {
        cipher_type = (((16 as i32)) as u32);
    }
    wep_keys = (((&raw mut (*(crypto)).wep_keys)) as *mut wlan_cm_wep_key_params);
    status = wlan_crypto_validate_key_params(cipher_type, (*(wep_keys)).key_idx, (*(wep_keys)).key_len, (*(wep_keys)).seq_len);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: Invalid key params\0".as_ptr()) as *const u8), ((b"cm_store_wep_key\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(cm_ctx)).vdev)) as i32), cm_id);
        return;
    }
    crypto_key = wlan_crypto_get_key((*(cm_ctx)).vdev, (((((&raw mut ((*(req)).bssid).bytes)) as *mut u8)) as *const u8), (*(wep_keys)).key_idx);
    if (!(!(crypto_key).is_null())) {
        crypto_key = ((__qdf_mem_malloc((432u64), ((b"cm_store_wep_key\0".as_ptr()) as *const u8), (((271 as i32)) as u32))) as *mut wlan_crypto_key);
        if (!(!(crypto_key).is_null())) {
            return;
        }
        status = wlan_crypto_save_key((*(cm_ctx)).vdev, (((((&raw mut ((*(req)).bssid).bytes)) as *mut u8)) as *const u8), (*(wep_keys)).key_idx, crypto_key);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: Failed to save key\0".as_ptr()) as *const u8), ((b"cm_store_wep_key\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(cm_ctx)).vdev)) as i32), cm_id);
            __qdf_mem_free(((crypto_key) as *mut core::ffi::c_void));
            return;
        }
    }
    qdf_mem_zero(((crypto_key) as *mut core::ffi::c_void), (((432u64)) as u32));
    (*(crypto_key)).cipher_type = cipher_type;
    (*(crypto_key)).keylen = (*(wep_keys)).key_len;
    (*(crypto_key)).keyix = (((*(wep_keys)).key_idx) as u16);
    qdf_mem_copy((((((((((&raw mut (*(crypto_key)).keyval)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((*(wep_keys)).key) as *const core::ffi::c_void), (((*(wep_keys)).key_len) as u32));
    qdf_mem_copy((((((((((&raw mut (*(crypto_key)).keyrsc)) as *mut u64)).wrapping_offset(((0 as i32)) as isize))) as *mut u64)) as *mut core::ffi::c_void), (((*(wep_keys)).seq) as *const core::ffi::c_void), (((*(wep_keys)).seq_len) as u32));
    __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d cm_id 0x%x: cipher_type %d key_len %d, seq_len %d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(cm_ctx)).vdev)) as i32), cm_id, (*(crypto_key)).cipher_type, (((*(wep_keys)).key_len) as i32), (((*(wep_keys)).seq_len) as i32));
}

// source line 298
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_trigger_panic_on_cmd_timeout(mut vdev: *mut wlan_objmgr_vdev, mut reason: u32) {
    let mut psoc: *mut wlan_objmgr_psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        return;
    }
    if (((((qdf_is_recovering()) as i32)) != 0) || ((((qdf_is_fw_down()) as i32)) != 0)) {
        return;
    }
    cm_dump_sm_history(vdev);
    __qdf_trigger_self_recovery(((psoc) as *mut core::ffi::c_void), reason, ((b"cm_trigger_panic_on_cmd_timeout\0".as_ptr()) as *const u8), (((311 as i32)) as u32));
}

// source line 324
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_store_fils_key(mut cm_ctx: *mut cnx_mgr, mut unicast: bool, mut key_id: u8, mut key_length: u16, mut key: *mut u8, mut bssid: *mut qdf_mac_addr, mut cm_id: u32) {
    let mut crypto_key: *mut wlan_crypto_key = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
    let mut status: u32 = 0 as u32;
    let mut i: u8 = 0 as u8;
    let mut cipher: i32 = 0 as i32;
    let mut cipher_type: u32 = (((17 as i32)) as u32);
    if unicast {
        cipher = wlan_crypto_get_param((*(cm_ctx)).vdev, (((1 as i32)) as u32));
    } else {
        cipher = wlan_crypto_get_param((*(cm_ctx)).vdev, (((2 as i32)) as u32));
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) <= ((18 as i32)))) { break '__kf_loop_1; }
            if (((cipher) & ((((1 as i32)) << ((((i) as i32)) as u32))))) != 0 {
                cipher_type = ((i) as u32);
                break '__kf_loop_1;
            }
        }
    }
    crypto_key = wlan_crypto_get_key((*(cm_ctx)).vdev, (((((&raw mut (*(bssid)).bytes)) as *mut u8)) as *const u8), key_id);
    if (!(!(crypto_key).is_null())) {
        crypto_key = ((__qdf_mem_malloc((432u64), ((b"cm_store_fils_key\0".as_ptr()) as *const u8), (((352 as i32)) as u32))) as *mut wlan_crypto_key);
        if (!(!(crypto_key).is_null())) {
            return;
        }
        status = wlan_crypto_save_key((*(cm_ctx)).vdev, (((((&raw mut (*(bssid)).bytes)) as *mut u8)) as *const u8), key_id, crypto_key);
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: Failed to save key\0".as_ptr()) as *const u8), ((b"cm_store_fils_key\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(cm_ctx)).vdev)) as i32), cm_id);
            __qdf_mem_free(((crypto_key) as *mut core::ffi::c_void));
            return;
        }
    }
    qdf_mem_zero(((crypto_key) as *mut core::ffi::c_void), (((432u64)) as u32));
    (*(crypto_key)).cipher_type = cipher_type;
    (*(crypto_key)).keylen = ((key_length) as u8);
    (*(crypto_key)).keyix = ((key_id) as u16);
    qdf_mem_copy((((((((((&raw mut (*(crypto_key)).keyval)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), ((key) as *const core::ffi::c_void), ((key_length) as u32));
    qdf_mem_copy((((((&raw mut (*(crypto_key)).macaddr)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(bssid)).bytes)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d cm_id 0x%x: cipher_type %d key_len %d, key_id %d mac:%pM\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(cm_ctx)).vdev)) as i32), cm_id, (*(crypto_key)).cipher_type, (((*(crypto_key)).keylen) as i32), (((*(crypto_key)).keyix) as i32), (((&raw mut (*(crypto_key)).macaddr)) as *mut u8));
}

// source line 377
unsafe extern "C" fn cm_set_fils_connection_from_req(mut req: *mut wlan_cm_connect_req, mut resp: *mut wlan_cm_connect_resp) {
    (*(resp)).is_fils_connection = ((*(req)).fils_info).is_fils_connection;
}

// source line 389
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_check_cmid_match_list_head(mut cm_ctx: *mut cnx_mgr, mut cm_id: *mut u32) -> bool {
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut cm_req: *mut cm_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_req);
    let mut r#match: bool = false;
    let mut head_cm_id: u32 = 0 as u32;
    '__lbl_exit: {
        cur_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
        r#match = ((0 as i32)) != 0;
        head_cm_id = (0 as u32);
        if (!(!(cm_id).is_null())) {
            return ((0 as i32)) != 0;
        }
        cm_req_lock_acquire(cm_ctx);
        qdf_list_peek_front((((&raw mut (*(cm_ctx)).req_list)) as *mut qdf_list_s), (((&raw mut (cur_node))) as *mut *mut list_head));
        if (!(!(cur_node).is_null())) {
            break '__lbl_exit;
        }
        cm_req = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cm_req) };
        head_cm_id = (*(cm_req)).cm_id;
        if ((head_cm_id) == ((*(cm_id)))) {
            r#match = ((1 as i32)) != 0;
        }
    } // label: exit
    cm_req_lock_release(cm_ctx);
    if (!(r#match)) {
        qdf_trace_msg((((104 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: head_cm_id 0x%x didn't match the given cm_id 0x%x\0".as_ptr()) as *const u8), ((b"cm_check_cmid_match_list_head\0".as_ptr()) as *const u8), head_cm_id, (*(cm_id)));
    }
    return r#match;
    false
}

// source line 418
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_check_scanid_match_list_head(mut cm_ctx: *mut cnx_mgr, mut scan_id: *mut u32) -> bool {
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut cm_req: *mut cm_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_req);
    let mut r#match: bool = false;
    let mut head_scan_id: u32 = 0 as u32;
    let mut prefix: u32 = 0 as u32;
    '__lbl_exit: {
        cur_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
        r#match = ((0 as i32)) != 0;
        head_scan_id = (0 as u32);
        prefix = (0 as u32);
        if (!(!(scan_id).is_null())) {
            return ((0 as i32)) != 0;
        }
        cm_req_lock_acquire(cm_ctx);
        qdf_list_peek_front((((&raw mut (*(cm_ctx)).req_list)) as *mut qdf_list_s), (((&raw mut (cur_node))) as *mut *mut list_head));
        if (!(!(cur_node).is_null())) {
            break '__lbl_exit;
        }
        cm_req = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cm_req) };
        prefix = (((*(cm_req)).cm_id) & ((((251658240 as i32)) as u32)));
        if ((prefix) != ((((201326592 as i32)) as u32))) {
            break '__lbl_exit;
        }
        head_scan_id = ((*(cm_req)).connect_req).scan_id;
        if ((head_scan_id) == ((*(scan_id)))) {
            r#match = ((1 as i32)) != 0;
        }
    } // label: exit
    cm_req_lock_release(cm_ctx);
    if (!(r#match)) {
        qdf_trace_msg((((104 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: head_scan_id 0x%x didn't match the given scan_id 0x%x prefix 0x%x\0".as_ptr()) as *const u8), ((b"cm_check_scanid_match_list_head\0".as_ptr()) as *const u8), head_scan_id, (*(scan_id)), prefix);
    }
    return r#match;
    false
}

// source line 453
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_get_req_by_cm_id_fl(mut cm_ctx: *mut cnx_mgr, mut cm_id: u32, mut func: *const u8, mut line: u32) -> *mut cm_req {
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut cm_req: *mut cm_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_req);
    cm_req_lock_acquire(cm_ctx);
    qdf_list_peek_front((((&raw mut (*(cm_ctx)).req_list)) as *mut qdf_list_s), (((&raw mut (cur_node))) as *mut *mut list_head));
    '__kf_loop_1: while !(cur_node).is_null() {
        qdf_list_peek_next((((&raw mut (*(cm_ctx)).req_list)) as *mut qdf_list_s), cur_node, (((&raw mut (next_node))) as *mut *mut list_head));
        cm_req = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cm_req) };
        if (((*(cm_req)).cm_id) == (cm_id)) {
            cm_req_lock_release(cm_ctx);
            return cm_req;
        }
        cur_node = next_node;
        next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    }
    cm_req_lock_release(cm_ctx);
    qdf_trace_msg((((104 as i32)) as u32), (((4 as i32)) as u32), ((b"%s:%u: cm req not found for cm id 0x%x\0".as_ptr()) as *const u8), func, line, cm_id);
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_req);
}

// source line 483
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_connect_resp_fill_mld_addr_from_candidate(mut vdev: *mut wlan_objmgr_vdev, mut entry: *mut scan_cache_entry, mut resp: *mut wlan_cm_connect_resp) {
    let mut mld_addr: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    if (((((!(!(entry).is_null()))) || ((!(!(vdev).is_null()))))) || ((!(wlan_vdev_mlme_is_mlo_vdev(vdev))))) {
        return;
    }
    mld_addr = util_scan_entry_mldaddr(entry);
    if (!(!(mld_addr).is_null())) {
        return;
    }
    qdf_copy_macaddr((((&raw mut (*(resp)).mld_addr)) as *mut qdf_mac_addr), ((mld_addr) as *const qdf_mac_addr));
}

// source line 500
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_connect_resp_fill_mld_addr_from_cm_id(mut vdev: *mut wlan_objmgr_vdev, mut cm_id: u32, mut rsp: *mut wlan_cm_connect_resp) {
    let mut cm_req: *mut cm_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_req);
    let mut cm_ctx: *mut cnx_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnx_mgr);
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut entry: *mut scan_cache_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_entry);
    if (!(wlan_vdev_mlme_is_mlo_vdev(vdev))) {
        return;
    }
    cm_ctx = cm_get_cm_ctx_fl(vdev, ((b"cm_connect_resp_fill_mld_addr_from_cm_id\0".as_ptr()) as *const u8), (((512 as i32)) as u32));
    if (!(!(cm_ctx).is_null())) {
        return;
    }
    cm_req_lock_acquire(cm_ctx);
    qdf_list_peek_front((((&raw mut (*(cm_ctx)).req_list)) as *mut qdf_list_s), (((&raw mut (cur_node))) as *mut *mut list_head));
    '__kf_loop_1: while !(cur_node).is_null() {
        qdf_list_peek_next((((&raw mut (*(cm_ctx)).req_list)) as *mut qdf_list_s), cur_node, (((&raw mut (next_node))) as *mut *mut list_head));
        cm_req = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cm_req) };
        if (((*(cm_req)).cm_id) != (cm_id)) {
            cur_node = next_node;
            next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
            continue '__kf_loop_1;
        }
        if (((!(!(((*(cm_req)).connect_req).cur_candidate).is_null()))) || ((!(!((*(((*(cm_req)).connect_req).cur_candidate)).entry).is_null())))) {
            break '__kf_loop_1;
        }
        entry = (*(((*(cm_req)).connect_req).cur_candidate)).entry;
        cm_connect_resp_fill_mld_addr_from_candidate(vdev, entry, rsp);
        break '__kf_loop_1;
    }
    cm_req_lock_release(cm_ctx);
}

// source line 540
unsafe extern "C" fn cm_connect_resp_fill_mld_addr_from_scan_db(mut vdev: *mut wlan_objmgr_vdev, mut bssid: *mut qdf_mac_addr, mut resp: *mut wlan_cm_connect_resp) {
    if (!(wlan_vdev_mlme_is_mlo_vdev(vdev))) {
        return;
    }
    wlan_scan_get_mld_addr_by_link_addr(wlan_vdev_get_pdev(vdev), bssid, (((&raw mut (*(resp)).mld_addr)) as *mut qdf_mac_addr));
}

// source line 570
unsafe extern "C" fn cm_fill_connect_resp_from_req(mut vdev: *mut wlan_objmgr_vdev, mut resp: *mut wlan_cm_connect_resp, mut cm_req: *mut cm_req) {
    let mut candidate: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    let mut req: *mut wlan_cm_connect_req = (((&raw mut ((*(cm_req)).connect_req).req)) as *mut wlan_cm_connect_req);
    candidate = ((*(cm_req)).connect_req).cur_candidate;
    if !(candidate).is_null() {
        qdf_copy_macaddr((((&raw mut (*(resp)).bssid)) as *mut qdf_mac_addr), (((((&raw mut (*((*(candidate)).entry)).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
        cm_connect_resp_fill_mld_addr_from_candidate(vdev, (*(candidate)).entry, resp);
    } else {
        if (!(qdf_is_macaddr_zero((((((&raw mut (*(req)).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)))) {
            qdf_copy_macaddr((((&raw mut (*(resp)).bssid)) as *mut qdf_mac_addr), (((((&raw mut (*(req)).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
            cm_connect_resp_fill_mld_addr_from_scan_db(vdev, (((&raw mut (*(req)).bssid)) as *mut qdf_mac_addr), resp);
        } else {
            qdf_copy_macaddr((((&raw mut (*(resp)).bssid)) as *mut qdf_mac_addr), (((((&raw mut (*(req)).bssid_hint)) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
            cm_connect_resp_fill_mld_addr_from_scan_db(vdev, (((&raw mut (*(req)).bssid)) as *mut qdf_mac_addr), resp);
        }
    }
    if !(candidate).is_null() {
        (*(resp)).freq = ((*((*(candidate)).entry)).channel).chan_freq;
    } else {
        if ((*(req)).chan_freq) != 0 {
            (*(resp)).freq = (*(req)).chan_freq;
        } else {
            (*(resp)).freq = (*(req)).chan_freq_hint;
        }
    }
    (*(resp)).ssid = (*(req)).ssid;
    wlan_cm_connect_resp::__bf_set_is_wps_connection(((resp) as *mut wlan_cm_connect_resp), wlan_cm_connect_req::__bf_get_is_wps_connection(((req) as *const wlan_cm_connect_req)));
    wlan_cm_connect_resp::__bf_set_is_osen_connection(((resp) as *mut wlan_cm_connect_resp), wlan_cm_connect_req::__bf_get_is_osen_connection(((req) as *const wlan_cm_connect_req)));
    cm_set_fils_connection_from_req(req, resp);
}

// source line 618
unsafe extern "C" fn cm_handle_connect_flush(mut cm_ctx: *mut cnx_mgr, mut cm_req: *mut cm_req) {
    let mut resp: *mut wlan_cm_connect_resp = ((__qdf_mem_malloc((336u64), ((b"cm_handle_connect_flush\0".as_ptr()) as *const u8), (((622 as i32)) as u32))) as *mut wlan_cm_connect_resp);
    if (!(!(resp).is_null())) {
        return;
    }
    (*(resp)).connect_status = (((16 as i32)) as u32);
    (*(resp)).cm_id = (*(cm_req)).cm_id;
    (*(resp)).vdev_id = wlan_vdev_get_id((*(cm_ctx)).vdev);
    if (*(cm_req)).failed_req {
        (*(resp)).reason = (((14 as i32)) as u32);
    } else {
        (*(resp)).reason = (((2 as i32)) as u32);
    }
    cm_fill_connect_resp_from_req((*(cm_ctx)).vdev, resp, cm_req);
    cm_notify_connect_complete(cm_ctx, resp, ((0 as i32)) != 0);
    if cm_is_link_switch_connect_resp(resp) {
        cm_reset_active_cm_id((*(cm_ctx)).vdev, (*(resp)).cm_id);
        mlo_mgr_link_switch_connect_done((*(cm_ctx)).vdev, (*(resp)).connect_status);
    }
    __qdf_mem_free(((resp) as *mut core::ffi::c_void));
}

// source line 660
unsafe extern "C" fn cm_handle_disconnect_flush(mut cm_ctx: *mut cnx_mgr, mut cm_req: *mut cm_req) {
    let mut resp: wlan_cm_discon_rsp = core::mem::zeroed::<wlan_cm_discon_rsp>();
    qdf_mem_zero((((((&raw mut (resp))) as *mut wlan_cm_discon_rsp)) as *mut core::ffi::c_void), (((40u64)) as u32));
    ((resp).req).cm_id = (*(cm_req)).cm_id;
    ((resp).req).req = core::ptr::read_unaligned(((&raw mut (*((cm_req::__fld_ptr_discon_req(((cm_req) as *mut cm_req))) as *mut cm_disconnect_req)).req)) as *const wlan_cm_disconnect_req);
    mlme_cm_osif_disconnect_complete((*(cm_ctx)).vdev, (((&raw mut (resp))) as *mut wlan_cm_discon_rsp));
    if cm_is_link_switch_disconnect_resp((((&raw mut (resp))) as *mut wlan_cm_discon_rsp)) {
        cm_reset_active_cm_id((*(cm_ctx)).vdev, ((resp).req).cm_id);
        mlo_mgr_link_switch_disconnect_done((*(cm_ctx)).vdev, (((10 as i32)) as u32), ((1 as i32)) != 0);
    }
}

// source line 684
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_remove_cmd_from_serialization(mut cm_ctx: *mut cnx_mgr, mut cm_id: u32) {
    let mut cmd_info: wlan_serialization_queued_cmd_info = core::mem::zeroed::<wlan_serialization_queued_cmd_info>();
    let mut prefix: u32 = ((cm_id) & ((((251658240 as i32)) as u32)));
    qdf_mem_zero((((((&raw mut (cmd_info))) as *mut wlan_serialization_queued_cmd_info)) as *mut core::ffi::c_void), (((32u64)) as u32));
    (cmd_info).cmd_id = cm_id;
    (cmd_info).req_type = (((8 as i32)) as u32);
    if ((prefix) == ((((201326592 as i32)) as u32))) {
        (cmd_info).cmd_type = (((22 as i32)) as u32);
    } else {
        if ((prefix) == ((((251658240 as i32)) as u32))) {
            if (*(cm_ctx)).preauth_in_progress {
                (cmd_info).cmd_type = (((4 as i32)) as u32);
            } else {
                (cmd_info).cmd_type = (((27 as i32)) as u32);
            }
            (*(cm_ctx)).preauth_in_progress = ((0 as i32)) != 0;
        } else {
            if ((prefix) == ((((218103808 as i32)) as u32))) {
                (cmd_info).cmd_type = (((23 as i32)) as u32);
            } else {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: Invalid prefix %x\0".as_ptr()) as *const u8), ((b"cm_remove_cmd_from_serialization\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(cm_ctx)).vdev)) as i32), cm_id, prefix);
                return;
            }
        }
    }
    (cmd_info).vdev = (*(cm_ctx)).vdev;
    if ((cm_id) == ((*(cm_ctx)).active_cm_id)) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d cm_id 0x%x: Remove cmd type %d from active\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(cm_ctx)).vdev)) as i32), cm_id, (cmd_info).cmd_type);
        (cmd_info).queue_type = (((1 as i32)) as u8);
        cm_reset_active_cm_id((*(cm_ctx)).vdev, cm_id);
        wlan_serialization_remove_cmd((((&raw mut (cmd_info))) as *mut wlan_serialization_queued_cmd_info));
    } else {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d cm_id 0x%x: Remove cmd type %d from pending\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(cm_ctx)).vdev)) as i32), cm_id, (cmd_info).cmd_type);
        (cmd_info).queue_type = (((2 as i32)) as u8);
        wlan_serialization_cancel_request((((&raw mut (cmd_info))) as *mut wlan_serialization_queued_cmd_info));
    }
}

// source line 752
unsafe extern "C" fn cm_switch_bearer_on_sta_connect_complete(mut vdev: *mut wlan_objmgr_vdev) {
    wlan_ll_sap_switch_bearer_on_sta_connect_complete(wlan_vdev_get_psoc(vdev), wlan_vdev_get_id(vdev));
}

// source line 767
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_flush_pending_request(mut cm_ctx: *mut cnx_mgr, mut prefix: u32, mut only_failed_req: bool) {
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut cm_req: *mut cm_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_req);
    let mut req_prefix: u32 = 0 as u32;
    let mut roam_offload: bool = false;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                cur_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
                next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
                roam_offload = ((0 as i32)) != 0;
                if (((((cm_roam_offload_enabled(wlan_vdev_get_psoc((*(cm_ctx)).vdev))) as i32)) != 0) && (((prefix) == ((((251658240 as i32)) as u32))))) {
                    roam_offload = ((1 as i32)) != 0;
                }
                cm_req_lock_acquire(cm_ctx);
                qdf_list_peek_front((((&raw mut (*(cm_ctx)).req_list)) as *mut qdf_list_s), (((&raw mut (cur_node))) as *mut *mut list_head));
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_wcond_0
            1 => {
                if (!(!(cur_node).is_null())) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                qdf_list_peek_next((((&raw mut (*(cm_ctx)).req_list)) as *mut qdf_list_s), cur_node, (((&raw mut (next_node))) as *mut *mut list_head));
                cm_req = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cm_req) };
                req_prefix = (((*(cm_req)).cm_id) & ((((251658240 as i32)) as u32)));
                if ((((req_prefix) != (prefix))) || ((((!(roam_offload))) && ((((*(cm_req)).cm_id) == ((*(cm_ctx)).active_cm_id)))))) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                if (((((only_failed_req) as i32)) != 0) && ((!((*(cm_req)).failed_req)))) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                if ((req_prefix) == ((((201326592 as i32)) as u32))) {
                    cm_handle_connect_flush(cm_ctx, cm_req);
                    { let __lp = ((&raw mut (*(cm_ctx)).connect_count)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                    cm_free_connect_req_mem((((&raw mut (*(cm_req)).connect_req)) as *mut cm_connect_req));
                    cm_switch_bearer_on_sta_connect_complete((*(cm_ctx)).vdev);
                } else {
                    if ((req_prefix) == ((((251658240 as i32)) as u32))) {
                        cm_free_roam_req_mem(((cm_req::__fld_ptr_roam_req(((cm_req) as *mut cm_req))) as *mut cm_roam_req));
                    } else {
                        if ((req_prefix) == ((((218103808 as i32)) as u32))) {
                            cm_handle_disconnect_flush(cm_ctx, cm_req);
                            { let __lp = ((&raw mut (*(cm_ctx)).disconnect_count)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                        } else {
                            qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: Invalid prefix %x\0".as_ptr()) as *const u8), ((b"cm_flush_pending_request\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(cm_ctx)).vdev)) as i32), (*(cm_req)).cm_id, prefix);
                        }
                    }
                }
                cm_req_history_del(cm_ctx, cm_req, (((2 as i32)) as u32));
                __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d cm_id 0x%x: \0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(cm_ctx)).vdev)) as i32), (*(cm_req)).cm_id);
                cm_remove_cmd_from_serialization(cm_ctx, (*(cm_req)).cm_id);
                qdf_list_remove_node((((&raw mut (*(cm_ctx)).req_list)) as *mut qdf_list_s), (((&raw mut (*(cm_req)).node)) as *mut list_head));
                __qdf_mem_free(((cm_req) as *mut core::ffi::c_void));
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: next
            2 => {
                cur_node = next_node;
                next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_wend_0
            3 => {
                cm_req_lock_release(cm_ctx);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 833
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_fill_bss_info_in_connect_rsp_by_cm_id(mut cm_ctx: *mut cnx_mgr, mut cm_id: u32, mut resp: *mut wlan_cm_connect_resp) -> u32 {
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut cm_req: *mut cm_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_req);
    let mut prefix: u32 = ((cm_id) & ((((251658240 as i32)) as u32)));
    if ((prefix) != ((((201326592 as i32)) as u32))) {
        return (((4 as i32)) as u32);
    }
    cm_req_lock_acquire(cm_ctx);
    qdf_list_peek_front((((&raw mut (*(cm_ctx)).req_list)) as *mut qdf_list_s), (((&raw mut (cur_node))) as *mut *mut list_head));
    '__kf_loop_1: while !(cur_node).is_null() {
        qdf_list_peek_next((((&raw mut (*(cm_ctx)).req_list)) as *mut qdf_list_s), cur_node, (((&raw mut (next_node))) as *mut *mut list_head));
        cm_req = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cm_req) };
        if (((*(cm_req)).cm_id) == (cm_id)) {
            cm_fill_connect_resp_from_req((*(cm_ctx)).vdev, resp, cm_req);
            cm_req_lock_release(cm_ctx);
            return (0 as u32);
        }
        cur_node = next_node;
        next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    }
    cm_req_lock_release(cm_ctx);
    return (((16 as i32)) as u32);
}

// source line 866
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_is_cm_id_current_candidate_single_pmk(mut cm_ctx: *mut cnx_mgr, mut cm_id: u32) -> bool {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut cm_req: *mut cm_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_req);
    let mut prefix: u32 = ((cm_id) & ((((251658240 as i32)) as u32)));
    let mut akm: i32 = 0 as i32;
    let mut candidate: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    let mut is_single_pmk: bool = ((0 as i32)) != 0;
    psoc = wlan_vdev_get_psoc((*(cm_ctx)).vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: Failed to find psoc\0".as_ptr()) as *const u8), ((b"cm_is_cm_id_current_candidate_single_pmk\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(cm_ctx)).vdev)) as i32), cm_id);
        return is_single_pmk;
    }
    if ((prefix) != ((((201326592 as i32)) as u32))) {
        return is_single_pmk;
    }
    akm = wlan_crypto_get_param((*(cm_ctx)).vdev, (((7 as i32)) as u32));
    if (!((((((akm) & ((1024 as i32)))) != 0) || ((((akm) & ((134217728 as i32)))) != 0)))) {
        return is_single_pmk;
    }
    cm_req_lock_acquire(cm_ctx);
    qdf_list_peek_front((((&raw mut (*(cm_ctx)).req_list)) as *mut qdf_list_s), (((&raw mut (cur_node))) as *mut *mut list_head));
    '__kf_loop_1: while !(cur_node).is_null() {
        qdf_list_peek_next((((&raw mut (*(cm_ctx)).req_list)) as *mut qdf_list_s), cur_node, (((&raw mut (next_node))) as *mut *mut list_head));
        cm_req = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cm_req) };
        if (((*(cm_req)).cm_id) == (cm_id)) {
            candidate = ((*(cm_req)).connect_req).cur_candidate;
            if ((!(candidate).is_null()) && ((((util_scan_entry_single_pmk(psoc, (*(candidate)).entry)) as i32)) != 0)) {
                is_single_pmk = ((1 as i32)) != 0;
            }
            break '__kf_loop_1;
        }
        cur_node = next_node;
        next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    }
    cm_req_lock_release(cm_ctx);
    return is_single_pmk;
}

// source line 916
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_add_req_to_list_and_indicate_osif(mut cm_ctx: *mut cnx_mgr, mut cm_req: *mut cm_req, mut source: u32) -> u32 {
    let mut prefix: u32 = (((*(cm_req)).cm_id) & ((((251658240 as i32)) as u32)));
    cm_req_lock_acquire(cm_ctx);
    if ((qdf_list_size((((&raw mut (*(cm_ctx)).req_list)) as *mut qdf_list_s))) >= ((((5 as i32)) as u32))) {
        cm_req_lock_release(cm_ctx);
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: List full size %d\0".as_ptr()) as *const u8), ((b"cm_add_req_to_list_and_indicate_osif\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(cm_ctx)).vdev)) as i32), (*(cm_req)).cm_id, qdf_list_size((((&raw mut (*(cm_ctx)).req_list)) as *mut qdf_list_s)));
        return (((16 as i32)) as u32);
    }
    qdf_list_insert_front((((&raw mut (*(cm_ctx)).req_list)) as *mut qdf_list_s), (((&raw mut (*(cm_req)).node)) as *mut list_head));
    if ((prefix) == ((((201326592 as i32)) as u32))) {
        { let __lp = ((&raw mut (*(cm_ctx)).connect_count)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    } else {
        if ((prefix) == ((((218103808 as i32)) as u32))) {
            { let __lp = ((&raw mut (*(cm_ctx)).disconnect_count)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
    }
    cm_req_history_add(cm_ctx, cm_req);
    cm_req_lock_release(cm_ctx);
    __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d cm_id 0x%x: \0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(cm_ctx)).vdev)) as i32), (*(cm_req)).cm_id);
    mlme_cm_osif_update_id_and_src((*(cm_ctx)).vdev, source, (*(cm_req)).cm_id);
    return (0 as u32);
}

// source line 949
unsafe extern "C" fn cm_zero_and_free_memory(mut ptr: *mut u8, mut len: u32) {
    if (!(!(ptr).is_null())) {
        return;
    }
    qdf_mem_zero(((ptr) as *mut core::ffi::c_void), len);
    __qdf_mem_free(((ptr) as *mut core::ffi::c_void));
}

// source line 968
unsafe extern "C" fn cm_free_roaming_info(mut connect_rsp: *mut wlan_cm_connect_resp) {
    cm_zero_and_free_memory((((*(connect_rsp)).roaming_info) as *mut u8), (((200u64)) as u32));
}

// source line 990
unsafe extern "C" fn cm_free_fils_ie(mut connect_ie: *mut wlan_connect_rsp_ies) {
    if (!(!((*(connect_ie)).fils_ie).is_null())) {
        return;
    }
    if !((*((*(connect_ie)).fils_ie)).fils_pmk).is_null() {
        cm_zero_and_free_memory((*((*(connect_ie)).fils_ie)).fils_pmk, (((*((*(connect_ie)).fils_ie)).fils_pmk_len) as u32));
    }
    cm_zero_and_free_memory((((*(connect_ie)).fils_ie) as *mut u8), (((2448u64)) as u32));
}

// source line 1018
unsafe extern "C" fn cm_free_connect_ies(mut connect_ie: *mut wlan_connect_rsp_ies) {
    cm_zero_and_free_memory(((*(connect_ie)).assoc_req).ptr, ((*(connect_ie)).assoc_req).len);
    ((*(connect_ie)).assoc_req).len = (0 as u32);
    cm_zero_and_free_memory(((*(connect_ie)).bcn_probe_rsp).ptr, ((*(connect_ie)).bcn_probe_rsp).len);
    ((*(connect_ie)).bcn_probe_rsp).len = (0 as u32);
    cm_zero_and_free_memory(((*(connect_ie)).link_bcn_probe_rsp).ptr, ((*(connect_ie)).link_bcn_probe_rsp).len);
    ((*(connect_ie)).link_bcn_probe_rsp).len = (0 as u32);
    cm_zero_and_free_memory(((*(connect_ie)).assoc_rsp).ptr, ((*(connect_ie)).assoc_rsp).len);
    ((*(connect_ie)).assoc_rsp).len = (0 as u32);
}

// source line 1037
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_free_connect_rsp_ies(mut connect_rsp: *mut wlan_cm_connect_resp) {
    cm_free_connect_ies((((&raw mut (*(connect_rsp)).connect_ies)) as *mut wlan_connect_rsp_ies));
    cm_free_fils_ie((((&raw mut (*(connect_rsp)).connect_ies)) as *mut wlan_connect_rsp_ies));
    cm_free_roaming_info(connect_rsp);
}

// source line 1044
unsafe extern "C" fn cm_free_connect_req_ies(mut req: *mut wlan_cm_connect_req) {
    cm_zero_and_free_memory(((*(req)).assoc_ie).ptr, ((*(req)).assoc_ie).len);
    ((*(req)).assoc_ie).ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    cm_zero_and_free_memory(((*(req)).scan_ie).ptr, ((*(req)).scan_ie).len);
    ((*(req)).scan_ie).ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
}

// source line 1052
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_free_wep_key_params(mut req: *mut wlan_cm_connect_req) {
    cm_zero_and_free_memory((((*(req)).crypto).wep_keys).key, (((((*(req)).crypto).wep_keys).key_len) as u32));
    (((*(req)).crypto).wep_keys).key = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    cm_zero_and_free_memory((((*(req)).crypto).wep_keys).seq, (((((*(req)).crypto).wep_keys).seq_len) as u32));
    (((*(req)).crypto).wep_keys).seq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
}

// source line 1062
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_free_connect_req_param(mut req: *mut wlan_cm_connect_req) {
    cm_free_connect_req_ies(req);
    cm_free_wep_key_params(req);
}

// source line 1068
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_free_connect_req(mut req: *mut wlan_cm_connect_req) {
    cm_free_connect_req_param(req);
    cm_zero_and_free_memory(((req) as *mut u8), (((992u64)) as u32));
}

// source line 1074
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_free_connect_rsp(mut connect_rsp: *mut wlan_cm_connect_resp) {
    cm_free_connect_rsp_ies(connect_rsp);
    cm_zero_and_free_memory(((connect_rsp) as *mut u8), (((336u64)) as u32));
}

// source line 1090
unsafe extern "C" fn cm_free_first_connect_rsp(mut req: *mut cm_connect_req) {
    let mut connect_rsp: *mut wlan_cm_connect_resp = (*(req)).first_candidate_rsp;
    if (!(!(connect_rsp).is_null())) {
        return;
    }
    cm_free_connect_rsp(connect_rsp);
}

// source line 1106
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_free_connect_req_mem(mut connect_req: *mut cm_connect_req) {
    let mut req: *mut wlan_cm_connect_req = (((&raw mut (*(connect_req)).req)) as *mut wlan_cm_connect_req);
    if !((*(connect_req)).candidate_list).is_null() {
        wlan_scan_purge_results((*(connect_req)).candidate_list);
    }
    cm_free_connect_req_param(req);
    cm_free_first_connect_rsp(connect_req);
    qdf_mem_zero(((connect_req) as *mut core::ffi::c_void), (((2512u64)) as u32));
}

// source line 1123
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_delete_req_from_list(mut cm_ctx: *mut cnx_mgr, mut cm_id: u32) -> u32 {
    let mut prefix: u32 = ((cm_id) & ((((251658240 as i32)) as u32)));
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut cm_req: *mut cm_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_req);
    cm_req_lock_acquire(cm_ctx);
    qdf_list_peek_front((((&raw mut (*(cm_ctx)).req_list)) as *mut qdf_list_s), (((&raw mut (cur_node))) as *mut *mut list_head));
    '__kf_loop_1: while !(cur_node).is_null() {
        qdf_list_peek_next((((&raw mut (*(cm_ctx)).req_list)) as *mut qdf_list_s), cur_node, (((&raw mut (next_node))) as *mut *mut list_head));
        cm_req = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cm_req) };
        if (((*(cm_req)).cm_id) == (cm_id)) {
            break '__kf_loop_1;
        }
        cur_node = next_node;
        next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
        cm_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_req);
    }
    if (!(!(cm_req).is_null())) {
        cm_req_lock_release(cm_ctx);
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x:  req not found\0".as_ptr()) as *const u8), ((b"cm_delete_req_from_list\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(cm_ctx)).vdev)) as i32), cm_id);
        return (((16 as i32)) as u32);
    }
    qdf_list_remove_node((((&raw mut (*(cm_ctx)).req_list)) as *mut qdf_list_s), (((&raw mut (*(cm_req)).node)) as *mut list_head));
    if ((prefix) == ((((201326592 as i32)) as u32))) {
        { let __lp = ((&raw mut (*(cm_ctx)).connect_count)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        cm_free_connect_req_mem((((&raw mut (*(cm_req)).connect_req)) as *mut cm_connect_req));
    } else {
        if ((prefix) == ((((251658240 as i32)) as u32))) {
            cm_free_roam_req_mem(((cm_req::__fld_ptr_roam_req(((cm_req) as *mut cm_req))) as *mut cm_roam_req));
        } else {
            if ((prefix) == ((((218103808 as i32)) as u32))) {
                { let __lp = ((&raw mut (*(cm_ctx)).disconnect_count)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            } else {
                qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: Invalid prefix %x\0".as_ptr()) as *const u8), ((b"cm_delete_req_from_list\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(cm_ctx)).vdev)) as i32), (*(cm_req)).cm_id, prefix);
            }
        }
    }
    if ((cm_id) == ((*(cm_ctx)).active_cm_id)) {
        cm_req_history_del(cm_ctx, cm_req, (0 as u32));
    } else {
        cm_req_history_del(cm_ctx, cm_req, (((1 as i32)) as u32));
    }
    __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d cm_id 0x%x: \0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(cm_ctx)).vdev)) as i32), (*(cm_req)).cm_id);
    __qdf_mem_free(((cm_req) as *mut core::ffi::c_void));
    cm_req_lock_release(cm_ctx);
    return (0 as u32);
}

// source line 1179
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_remove_cmd(mut cm_ctx: *mut cnx_mgr, mut cm_id_to_remove: *mut u32) {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut status: u32 = 0 as u32;
    let mut cm_id: u32 = 0 as u32;
    if (!(!(cm_id_to_remove).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: cm_id_to_remove is null\0".as_ptr()) as *const u8), ((b"cm_remove_cmd\0".as_ptr()) as *const u8));
        return;
    }
    cm_id = (*(cm_id_to_remove));
    if (((!((cm_id) != 0))) || (((cm_id) == ((4294967295 as u32))))) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d cm_id 0x%x:  Invalid cm_id\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(cm_ctx)).vdev)) as i32), cm_id);
        return;
    }
    psoc = wlan_vdev_get_psoc((*(cm_ctx)).vdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: Failed to find psoc\0".as_ptr()) as *const u8), ((b"cm_remove_cmd\0".as_ptr()) as *const u8), ((wlan_vdev_get_id((*(cm_ctx)).vdev)) as i32), cm_id);
        return;
    }
    status = cm_delete_req_from_list(cm_ctx, cm_id);
    if (((0 as u32)) != (status)) {
        return;
    }
    if cm_is_link_switch_cmd(cm_id) {
        __qdf_trace_noop((((104 as i32)) as u32), ((b"Skip cmd remove for link switch connect/disconnect\0".as_ptr()) as *const u8));
        return;
    }
    cm_remove_cmd_from_serialization(cm_ctx, cm_id);
}

// source line 1222
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_vdev_scan_cancel(mut pdev: *mut wlan_objmgr_pdev, mut vdev: *mut wlan_objmgr_vdev) {
    let mut req: *mut scan_cancel_request = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cancel_request);
    let mut status: u32 = 0 as u32;
    req = ((__qdf_mem_malloc((32u64), ((b"cm_vdev_scan_cancel\0".as_ptr()) as *const u8), (((1228 as i32)) as u32))) as *mut scan_cancel_request);
    if (!(!(req).is_null())) {
        return;
    }
    (*(req)).vdev = vdev;
    ((*(req)).cancel_req).scan_id = (4294967295 as u32);
    ((*(req)).cancel_req).vdev_id = ((wlan_vdev_get_id(vdev)) as u32);
    ((*(req)).cancel_req).pdev_id = ((wlan_objmgr_pdev_get_pdev_id(pdev)) as u32);
    ((*(req)).cancel_req).req_type = (((2 as i32)) as u32);
    status = wlan_scan_cancel(req);
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cancel scan request failed\0".as_ptr()) as *const u8), ((b"cm_vdev_scan_cancel\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32));
    }
}

// source line 1245
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_set_max_connect_attempts(mut vdev: *mut wlan_objmgr_vdev, mut max_connect_attempts: u8) {
    let mut cm_ctx: *mut cnx_mgr = cm_get_cm_ctx_fl(vdev, ((b"cm_set_max_connect_attempts\0".as_ptr()) as *const u8), (((1250 as i32)) as u32));
    if (!(!(cm_ctx).is_null())) {
        return;
    }
    (*(cm_ctx)).max_connect_attempts = (((if ((((max_connect_attempts) as i32)) < ((10 as i32))) { ((max_connect_attempts) as i32) } else { (10 as i32) })) as u8);
    __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d max connect attempts set to %d, requested %d\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), (((*(cm_ctx)).max_connect_attempts) as i32), ((max_connect_attempts) as i32));
}

// source line 1261
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_set_max_connect_timeout(mut vdev: *mut wlan_objmgr_vdev, mut max_connect_timeout: u32) {
    let mut cm_ctx: *mut cnx_mgr = cm_get_cm_ctx_fl(vdev, ((b"cm_set_max_connect_timeout\0".as_ptr()) as *const u8), (((1266 as i32)) as u32));
    if (!(!(cm_ctx).is_null())) {
        return;
    }
    (*(cm_ctx)).connect_timeout = max_connect_timeout;
}

// source line 1274
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_fill_disconnect_resp_from_cm_id(mut cm_ctx: *mut cnx_mgr, mut cm_id: u32, mut resp: *mut wlan_cm_discon_rsp) -> u32 {
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut cm_req: *mut cm_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_req);
    let mut prefix: u32 = ((cm_id) & ((((251658240 as i32)) as u32)));
    if ((prefix) != ((((218103808 as i32)) as u32))) {
        return (((4 as i32)) as u32);
    }
    cm_req_lock_acquire(cm_ctx);
    qdf_list_peek_front((((&raw mut (*(cm_ctx)).req_list)) as *mut qdf_list_s), (((&raw mut (cur_node))) as *mut *mut list_head));
    '__kf_loop_1: while !(cur_node).is_null() {
        qdf_list_peek_next((((&raw mut (*(cm_ctx)).req_list)) as *mut qdf_list_s), cur_node, (((&raw mut (next_node))) as *mut *mut list_head));
        cm_req = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cm_req) };
        if (((*(cm_req)).cm_id) == (cm_id)) {
            ((*(resp)).req).cm_id = cm_id;
            ((*(resp)).req).req = core::ptr::read_unaligned(((&raw mut (*((cm_req::__fld_ptr_discon_req(((cm_req) as *mut cm_req))) as *mut cm_disconnect_req)).req)) as *const wlan_cm_disconnect_req);
            cm_req_lock_release(cm_ctx);
            return (0 as u32);
        }
        cur_node = next_node;
        next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    }
    cm_req_lock_release(cm_ctx);
    return (((16 as i32)) as u32);
}

// source line 1305
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_inform_bcn_probe(mut cm_ctx: *mut cnx_mgr, mut bcn_probe: *mut u8, mut len: u32, mut freq: u32, mut rssi: i32, mut cm_id: u32) {
    let mut buf: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut i: u8 = 0 as u8;
    let mut vdev_id: u8 = 0 as u8;
    let mut rx_param: mgmt_rx_event_params = { let mut __init: mgmt_rx_event_params = core::mem::zeroed();
__init.chan_freq = (0 as u32);
__init };
    let mut hdr: *mut wlan_frame_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_frame_hdr);
    let mut frm_type: i32 = (6 as i32);
    vdev_id = wlan_vdev_get_id((*(cm_ctx)).vdev);
    if (((((!(!(bcn_probe).is_null()))) || ((!((len) != 0))))) || (((((len) as u64)) < ((24u64))))) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: bcn_probe is null or invalid len %d\0".as_ptr()) as *const u8), ((b"cm_inform_bcn_probe\0".as_ptr()) as *const u8), ((vdev_id) as i32), cm_id, len);
        return;
    }
    pdev = wlan_vdev_get_pdev((*(cm_ctx)).vdev);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: vdev %d cm_id 0x%x: Failed to find pdev\0".as_ptr()) as *const u8), ((b"cm_inform_bcn_probe\0".as_ptr()) as *const u8), ((vdev_id) as i32), cm_id);
        return;
    }
    hdr = ((bcn_probe) as *mut wlan_frame_hdr);
    if (((((((*((((&raw mut (*(hdr)).i_fc)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((240 as i32)))) == ((80 as i32))) {
        frm_type = (5 as i32);
    }
    (rx_param).pdev_id = wlan_objmgr_pdev_get_pdev_id(pdev);
    (rx_param).chan_freq = freq;
    (rx_param).rssi = rssi;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (rx_param).rssi_ctl)) as *mut u8)).wrapping_offset((i) as isize)) = (((255 as i32)) as u8);
        }
    }
    buf = qdf_nbuf_alloc_fl((core::ptr::null_mut::<core::ffi::c_void>() as *mut __qdf_device), (({ let mut __y: i32 = (4 as i32);
(({ let __a: u32 = ((len).wrapping_add(((((__y).wrapping_sub((1 as i32)))) as u32))); let __b: u32 = ((__y) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul(((__y) as u32))) }) as u64), (0 as i32), (4 as i32), (0 as i32), ((b"cm_inform_bcn_probe\0".as_ptr()) as *const u8), (((1343 as i32)) as u32));
    if (!(!(buf).is_null())) {
        return;
    }
    qdf_nbuf_put_tail(buf, ((len) as u64));
    qdf_nbuf_set_protocol(buf, (((22 as i32)) as u16));
    data = qdf_nbuf_data(buf);
    qdf_mem_copy(((data) as *mut core::ffi::c_void), ((bcn_probe) as *const core::ffi::c_void), len);
    wlan_scan_process_bcn_probe_rx_sync(wlan_pdev_get_psoc(pdev), buf, (((&raw mut (rx_param))) as *mut mgmt_rx_event_params), frm_type, ((1 as i32)) != 0);
}

// source line 1357
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_is_vdev_connecting(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut cm_ctx: *mut cnx_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnx_mgr);
    let mut state: u32 = 0 as u32;
    cm_ctx = cm_get_cm_ctx_fl(vdev, ((b"cm_is_vdev_connecting\0".as_ptr()) as *const u8), (((1362 as i32)) as u32));
    if (!(!(cm_ctx).is_null())) {
        return ((0 as i32)) != 0;
    }
    state = cm_get_state(cm_ctx);
    if ((state) == ((((1 as i32)) as u32))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1374
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_is_vdev_connected(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut cm_ctx: *mut cnx_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnx_mgr);
    let mut state: u32 = 0 as u32;
    cm_ctx = cm_get_cm_ctx_fl(vdev, ((b"cm_is_vdev_connected\0".as_ptr()) as *const u8), (((1379 as i32)) as u32));
    if (!(!(cm_ctx).is_null())) {
        return ((0 as i32)) != 0;
    }
    state = cm_get_state(cm_ctx);
    if ((state) == ((((2 as i32)) as u32))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1391
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_is_vdev_active(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut cm_ctx: *mut cnx_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnx_mgr);
    let mut state: u32 = 0 as u32;
    cm_ctx = cm_get_cm_ctx_fl(vdev, ((b"cm_is_vdev_active\0".as_ptr()) as *const u8), (((1396 as i32)) as u32));
    if (!(!(cm_ctx).is_null())) {
        return ((0 as i32)) != 0;
    }
    state = cm_get_state(cm_ctx);
    if ((((state) == ((((2 as i32)) as u32)))) || (((state) == ((((4 as i32)) as u32))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1408
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_is_vdev_disconnecting(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut cm_ctx: *mut cnx_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnx_mgr);
    let mut state: u32 = 0 as u32;
    cm_ctx = cm_get_cm_ctx_fl(vdev, ((b"cm_is_vdev_disconnecting\0".as_ptr()) as *const u8), (((1413 as i32)) as u32));
    if (!(!(cm_ctx).is_null())) {
        return ((0 as i32)) != 0;
    }
    state = cm_get_state(cm_ctx);
    if ((state) == ((((3 as i32)) as u32))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1425
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_is_vdev_disconnected(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut cm_ctx: *mut cnx_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnx_mgr);
    let mut state: u32 = 0 as u32;
    cm_ctx = cm_get_cm_ctx_fl(vdev, ((b"cm_is_vdev_disconnected\0".as_ptr()) as *const u8), (((1430 as i32)) as u32));
    if (!(!(cm_ctx).is_null())) {
        return ((1 as i32)) != 0;
    }
    state = cm_get_state(cm_ctx);
    if ((state) == ((0 as u32))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1443
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_is_vdev_idle_due_to_link_switch(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut cm_ctx: *mut cnx_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnx_mgr);
    let mut state: u32 = 0 as u32;
    let mut sub_state: u32 = 0 as u32;
    cm_ctx = cm_get_cm_ctx_fl(vdev, ((b"cm_is_vdev_idle_due_to_link_switch\0".as_ptr()) as *const u8), (((1449 as i32)) as u32));
    if (!(!(cm_ctx).is_null())) {
        return ((0 as i32)) != 0;
    }
    state = cm_get_state(cm_ctx);
    sub_state = cm_get_sub_state(cm_ctx);
    if ((((state) == ((0 as u32)))) && (((sub_state) == ((((14 as i32)) as u32))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1464
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_is_vdev_roaming(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut cm_ctx: *mut cnx_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnx_mgr);
    let mut state: u32 = 0 as u32;
    cm_ctx = cm_get_cm_ctx_fl(vdev, ((b"cm_is_vdev_roaming\0".as_ptr()) as *const u8), (((1469 as i32)) as u32));
    if (!(!(cm_ctx).is_null())) {
        return ((0 as i32)) != 0;
    }
    state = cm_get_state(cm_ctx);
    if ((state) == ((((4 as i32)) as u32))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1482
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_is_vdev_roam_started(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut cm_ctx: *mut cnx_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnx_mgr);
    let mut state: u32 = 0 as u32;
    let mut sub_state: u32 = 0 as u32;
    cm_ctx = cm_get_cm_ctx_fl(vdev, ((b"cm_is_vdev_roam_started\0".as_ptr()) as *const u8), (((1488 as i32)) as u32));
    if (!(!(cm_ctx).is_null())) {
        return ((0 as i32)) != 0;
    }
    state = cm_get_state(cm_ctx);
    sub_state = cm_get_sub_state(cm_ctx);
    if ((((state) == ((((4 as i32)) as u32)))) && (((sub_state) == ((((12 as i32)) as u32))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1500
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_is_vdev_roam_sync_inprogress(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut cm_ctx: *mut cnx_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnx_mgr);
    let mut state: u32 = 0 as u32;
    let mut sub_state: u32 = 0 as u32;
    cm_ctx = cm_get_cm_ctx_fl(vdev, ((b"cm_is_vdev_roam_sync_inprogress\0".as_ptr()) as *const u8), (((1506 as i32)) as u32));
    if (!(!(cm_ctx).is_null())) {
        return ((0 as i32)) != 0;
    }
    state = cm_get_state(cm_ctx);
    sub_state = cm_get_sub_state(cm_ctx);
    if ((((state) == ((((4 as i32)) as u32)))) && (((sub_state) == ((((13 as i32)) as u32))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1558
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_get_active_req_type(mut vdev: *mut wlan_objmgr_vdev) -> u32 {
    let mut cm_ctx: *mut cnx_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnx_mgr);
    let mut cm_id: u32 = 0 as u32;
    let mut active_req_prefix: u32 = (0 as u32);
    cm_ctx = cm_get_cm_ctx_fl(vdev, ((b"cm_get_active_req_type\0".as_ptr()) as *const u8), (((1564 as i32)) as u32));
    if (!(!(cm_ctx).is_null())) {
        return (0 as u32);
    }
    cm_id = (*(cm_ctx)).active_cm_id;
    if ((cm_id) != ((4294967295 as u32))) {
        active_req_prefix = ((cm_id) & ((((251658240 as i32)) as u32)));
    }
    if ((active_req_prefix) == ((((201326592 as i32)) as u32))) {
        return (((1 as i32)) as u32);
    } else {
        if ((active_req_prefix) == ((((218103808 as i32)) as u32))) {
            return (((2 as i32)) as u32);
        } else {
            if ((active_req_prefix) == ((((251658240 as i32)) as u32))) {
                return (((3 as i32)) as u32);
            } else {
                return (0 as u32);
            }
        }
    }
    0 as u32
}

// source line 1585
#[inline(always)]
unsafe extern "C" fn cm_fill_ml_partner_info(mut req: *mut wlan_cm_connect_req, mut connect_req: *mut wlan_cm_vdev_connect_req) {
    if (((*(req)).ml_parnter_info).num_partner_links) != 0 {
        qdf_mem_copy((((((&raw mut (*(connect_req)).ml_parnter_info)) as *mut mlo_partner_info)) as *mut core::ffi::c_void), (((((&raw mut (*(req)).ml_parnter_info)) as *mut mlo_partner_info)) as *const core::ffi::c_void), (((176u64)) as u32));
    }
}

// source line 1601
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_find_bss_from_candidate_list(mut candidate_list: *mut qdf_list_s, mut bssid: *mut qdf_mac_addr, mut entry_found: *mut *mut scan_cache_node) -> bool {
    let mut scan_entry: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut bssid2: *mut qdf_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_mac_addr);
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                cur_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
                next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
                if (((((qdf_is_macaddr_zero(((bssid) as *const qdf_mac_addr))) as i32)) != 0) || ((((qdf_is_macaddr_broadcast(((bssid) as *const qdf_mac_addr))) as i32)) != 0)) {
                    return ((0 as i32)) != 0;
                }
                if ((qdf_list_peek_front(candidate_list, (((&raw mut (cur_node))) as *mut *mut list_head))) != ((0 as u32))) {
                    qdf_trace_msg((((104 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to peer front of candidate_list\0".as_ptr()) as *const u8), ((b"cm_find_bss_from_candidate_list\0".as_ptr()) as *const u8));
                    return ((0 as i32)) != 0;
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_wcond_0
            1 => {
                if (!(!(cur_node).is_null())) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                qdf_list_peek_next(candidate_list, cur_node, (((&raw mut (next_node))) as *mut *mut list_head));
                scan_entry = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut scan_cache_node) };
                bssid2 = (((&raw mut (*((*(scan_entry)).entry)).bssid)) as *mut qdf_mac_addr);
                if qdf_is_macaddr_zero(((bssid2) as *const qdf_mac_addr)) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                if qdf_is_macaddr_equal(((bssid) as *const qdf_mac_addr), ((bssid2) as *const qdf_mac_addr)) {
                    if !(entry_found).is_null() {
                        (*(entry_found)) = scan_entry;
                    }
                    return ((1 as i32)) != 0;
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: next
            2 => {
                cur_node = next_node;
                next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_wend_0
            3 => {
                return ((0 as i32)) != 0;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    false
}

// source line 1641
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_is_connect_req_reassoc(mut req: *mut wlan_cm_connect_req) -> bool {
    if (((((!(qdf_is_macaddr_zero((((((&raw mut (*(req)).prev_bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr))))) && ((((!(qdf_is_macaddr_zero((((((&raw mut (*(req)).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr))))) || ((!(qdf_is_macaddr_zero((((((&raw mut (*(req)).bssid_hint)) as *mut qdf_mac_addr)) as *const qdf_mac_addr))))))))) && (((((*(req)).chan_freq) != 0) || (((*(req)).chan_freq_hint) != 0)))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1652
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_is_first_candidate_connect_attempt(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut cm_ctx: *mut cnx_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnx_mgr);
    let mut cm_req: *mut cm_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_req);
    let mut status: bool = false;
    '__lbl_out: {
        status = ((0 as i32)) != 0;
        cm_ctx = cm_get_cm_ctx_fl(vdev, ((b"cm_is_first_candidate_connect_attempt\0".as_ptr()) as *const u8), (((1658 as i32)) as u32));
        if (!(!(cm_ctx).is_null())) {
            return status;
        }
        cm_req_lock_acquire(cm_ctx);
        cm_req = cm_get_req_by_cm_id_fl(cm_ctx, (*(cm_ctx)).active_cm_id, ((b"cm_is_first_candidate_connect_attempt\0".as_ptr()) as *const u8), (((1663 as i32)) as u32));
        if (!(!(cm_req).is_null())) {
            break '__lbl_out;
        }
        if (((((((*(cm_req)).connect_req).cur_candidate_retries) as i32)) != 0) || (((((((*(cm_req)).connect_req).connect_attempts) as i32)) > ((1 as i32))))) {
            break '__lbl_out;
        }
        status = ((1 as i32)) != 0;
    } // label: out
    cm_req_lock_release(cm_ctx);
    return status;
    false
}

// source line 1679
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_get_active_connect_req_param(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut wlan_cm_connect_req) -> u32 {
    let mut cm_ctx: *mut cnx_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnx_mgr);
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut cm_req: *mut cm_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_req);
    let mut status: u32 = (((16 as i32)) as u32);
    let mut cm_id_prefix: u32 = 0 as u32;
    cm_ctx = cm_get_cm_ctx_fl(vdev, ((b"cm_get_active_connect_req_param\0".as_ptr()) as *const u8), (((1688 as i32)) as u32));
    if (!(!(cm_ctx).is_null())) {
        return (((16 as i32)) as u32);
    }
    cm_req_lock_acquire(cm_ctx);
    qdf_list_peek_front((((&raw mut (*(cm_ctx)).req_list)) as *mut qdf_list_s), (((&raw mut (cur_node))) as *mut *mut list_head));
    '__kf_loop_1: while !(cur_node).is_null() {
        qdf_list_peek_next((((&raw mut (*(cm_ctx)).req_list)) as *mut qdf_list_s), cur_node, (((&raw mut (next_node))) as *mut *mut list_head));
        cm_req = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cm_req) };
        cm_id_prefix = (((*(cm_req)).cm_id) & ((((251658240 as i32)) as u32)));
        if (((((*(cm_req)).cm_id) != ((*(cm_ctx)).active_cm_id))) || (((cm_id_prefix) != ((((201326592 as i32)) as u32))))) {
            cur_node = next_node;
            next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
            continue '__kf_loop_1;
        }
        (*(req)) = ((*(cm_req)).connect_req).req;
        qdf_mem_zero((((((&raw mut (*(req)).assoc_ie)) as *mut element_info)) as *mut core::ffi::c_void), (((16u64)) as u32));
        qdf_mem_zero((((((&raw mut (*(req)).scan_ie)) as *mut element_info)) as *mut core::ffi::c_void), (((16u64)) as u32));
        if (((((*(cm_req)).connect_req).req).assoc_ie).len) != 0 {
            ((*(req)).assoc_ie).ptr = ((__qdf_mem_malloc(((((((*(cm_req)).connect_req).req).assoc_ie).len) as u64), ((b"cm_get_active_connect_req_param\0".as_ptr()) as *const u8), (((1712 as i32)) as u32))) as *mut u8);
            if (!(!(((*(req)).assoc_ie).ptr).is_null())) {
                status = (((2 as i32)) as u32);
                break '__kf_loop_1;
            }
            qdf_mem_copy(((((*(req)).assoc_ie).ptr) as *mut core::ffi::c_void), ((((((*(cm_req)).connect_req).req).assoc_ie).ptr) as *const core::ffi::c_void), ((((*(cm_req)).connect_req).req).assoc_ie).len);
            ((*(req)).assoc_ie).len = ((((*(cm_req)).connect_req).req).assoc_ie).len;
        }
        if (((((*(cm_req)).connect_req).req).scan_ie).len) != 0 {
            ((*(req)).scan_ie).ptr = ((__qdf_mem_malloc(((((((*(cm_req)).connect_req).req).scan_ie).len) as u64), ((b"cm_get_active_connect_req_param\0".as_ptr()) as *const u8), (((1726 as i32)) as u32))) as *mut u8);
            if (!(!(((*(req)).scan_ie).ptr).is_null())) {
                __qdf_mem_free(((((*(req)).assoc_ie).ptr) as *mut core::ffi::c_void));
                qdf_mem_zero((((((&raw mut (*(req)).assoc_ie)) as *mut element_info)) as *mut core::ffi::c_void), (((16u64)) as u32));
                status = (((2 as i32)) as u32);
                break '__kf_loop_1;
            }
            qdf_mem_copy(((((*(req)).scan_ie).ptr) as *mut core::ffi::c_void), ((((((*(cm_req)).connect_req).req).scan_ie).ptr) as *const core::ffi::c_void), ((((*(cm_req)).connect_req).req).scan_ie).len);
            ((*(req)).scan_ie).len = ((((*(cm_req)).connect_req).req).scan_ie).len;
        }
        status = (0 as u32);
        break '__kf_loop_1;
    }
    cm_req_lock_release(cm_ctx);
    return status;
}

// source line 1748
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_get_active_connect_req(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut wlan_cm_vdev_connect_req) -> bool {
    let mut cm_ctx: *mut cnx_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnx_mgr);
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut cm_req: *mut cm_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_req);
    let mut status: bool = ((0 as i32)) != 0;
    let mut cm_id_prefix: u32 = 0 as u32;
    cm_ctx = cm_get_cm_ctx_fl(vdev, ((b"cm_get_active_connect_req\0".as_ptr()) as *const u8), (((1757 as i32)) as u32));
    if (!(!(cm_ctx).is_null())) {
        return status;
    }
    cm_req_lock_acquire(cm_ctx);
    qdf_list_peek_front((((&raw mut (*(cm_ctx)).req_list)) as *mut qdf_list_s), (((&raw mut (cur_node))) as *mut *mut list_head));
    '__kf_loop_1: while !(cur_node).is_null() {
        qdf_list_peek_next((((&raw mut (*(cm_ctx)).req_list)) as *mut qdf_list_s), cur_node, (((&raw mut (next_node))) as *mut *mut list_head));
        cm_req = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cm_req) };
        cm_id_prefix = (((*(cm_req)).cm_id) & ((((251658240 as i32)) as u32)));
        if (((((*(cm_req)).cm_id) == ((*(cm_ctx)).active_cm_id))) && (((cm_id_prefix) == ((((201326592 as i32)) as u32))))) {
            (*(req)).vdev_id = wlan_vdev_get_id(vdev);
            (*(req)).cm_id = ((*(cm_req)).connect_req).cm_id;
            (*(req)).bss = ((*(cm_req)).connect_req).cur_candidate;
            wlan_cm_vdev_connect_req::__bf_set_is_wps_connection(((req) as *mut wlan_cm_vdev_connect_req), wlan_cm_connect_req::__bf_get_is_wps_connection((((&raw mut ((*(cm_req)).connect_req).req)) as *const wlan_cm_connect_req)));
            wlan_cm_vdev_connect_req::__bf_set_is_osen_connection(((req) as *mut wlan_cm_vdev_connect_req), wlan_cm_connect_req::__bf_get_is_osen_connection((((&raw mut ((*(cm_req)).connect_req).req)) as *const wlan_cm_connect_req)));
            (*(req)).is_non_assoc_link = (((*(cm_req)).connect_req).req).is_non_assoc_link;
            cm_fill_ml_partner_info((((&raw mut ((*(cm_req)).connect_req).req)) as *mut wlan_cm_connect_req), req);
            status = ((1 as i32)) != 0;
            cm_req_lock_release(cm_ctx);
            return status;
        }
        cur_node = next_node;
        next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    }
    cm_req_lock_release(cm_ctx);
    return status;
}

// source line 1793
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_get_active_disconnect_req(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut wlan_cm_vdev_discon_req) -> bool {
    let mut cm_ctx: *mut cnx_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnx_mgr);
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut cm_req: *mut cm_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_req);
    let mut status: bool = ((0 as i32)) != 0;
    let mut cm_id_prefix: u32 = 0 as u32;
    cm_ctx = cm_get_cm_ctx_fl(vdev, ((b"cm_get_active_disconnect_req\0".as_ptr()) as *const u8), (((1802 as i32)) as u32));
    if (!(!(cm_ctx).is_null())) {
        return status;
    }
    cm_req_lock_acquire(cm_ctx);
    qdf_list_peek_front((((&raw mut (*(cm_ctx)).req_list)) as *mut qdf_list_s), (((&raw mut (cur_node))) as *mut *mut list_head));
    '__kf_loop_1: while !(cur_node).is_null() {
        qdf_list_peek_next((((&raw mut (*(cm_ctx)).req_list)) as *mut qdf_list_s), cur_node, (((&raw mut (next_node))) as *mut *mut list_head));
        cm_req = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cm_req) };
        cm_id_prefix = (((*(cm_req)).cm_id) & ((((251658240 as i32)) as u32)));
        if (((((*(cm_req)).cm_id) == ((*(cm_ctx)).active_cm_id))) && (((cm_id_prefix) == ((((218103808 as i32)) as u32))))) {
            (*(req)).cm_id = (*(cm_req)).cm_id;
            ((*(req)).req).vdev_id = wlan_vdev_get_id(vdev);
            ((*(req)).req).source = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*((cm_req::__fld_ptr_discon_req(((cm_req) as *mut cm_req))) as *mut cm_disconnect_req)).req)) as *mut wlan_cm_disconnect_req)).source)) as *const u32);
            ((*(req)).req).reason_code = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*((cm_req::__fld_ptr_discon_req(((cm_req) as *mut cm_req))) as *mut cm_disconnect_req)).req)) as *mut wlan_cm_disconnect_req)).reason_code)) as *const u32);
            ((*(req)).req).bssid = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*((cm_req::__fld_ptr_discon_req(((cm_req) as *mut cm_req))) as *mut cm_disconnect_req)).req)) as *mut wlan_cm_disconnect_req)).bssid)) as *const qdf_mac_addr);
            ((*(req)).req).is_no_disassoc_disconnect = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*((cm_req::__fld_ptr_discon_req(((cm_req) as *mut cm_req))) as *mut cm_disconnect_req)).req)) as *mut wlan_cm_disconnect_req)).is_no_disassoc_disconnect)) as *const bool);
            status = ((1 as i32)) != 0;
            cm_req_lock_release(cm_ctx);
            return status;
        }
        cur_node = next_node;
        next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    }
    cm_req_lock_release(cm_ctx);
    return status;
}

// source line 1837
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_get_ho_disconnect_pending(mut vdev: *mut wlan_objmgr_vdev) -> bool {
    let mut cm_ctx: *mut cnx_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnx_mgr);
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut cm_req: *mut cm_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_req);
    let mut status: bool = ((0 as i32)) != 0;
    let mut cm_id_prefix: u32 = 0 as u32;
    if ((((*(vdev)).vdev_mlme).vdev_opmode) != ((0 as u32))) {
        return ((0 as i32)) != 0;
    }
    cm_ctx = cm_get_cm_ctx_fl(vdev, ((b"cm_get_ho_disconnect_pending\0".as_ptr()) as *const u8), (((1848 as i32)) as u32));
    if (!(!(cm_ctx).is_null())) {
        return status;
    }
    cm_req_lock_acquire(cm_ctx);
    qdf_list_peek_front((((&raw mut (*(cm_ctx)).req_list)) as *mut qdf_list_s), (((&raw mut (cur_node))) as *mut *mut list_head));
    '__kf_loop_1: while !(cur_node).is_null() {
        qdf_list_peek_next((((&raw mut (*(cm_ctx)).req_list)) as *mut qdf_list_s), cur_node, (((&raw mut (next_node))) as *mut *mut list_head));
        cm_req = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cm_req) };
        cm_id_prefix = (((*(cm_req)).cm_id) & ((((251658240 as i32)) as u32)));
        if ((((((((cm_id_prefix) == ((((218103808 as i32)) as u32)))) && ((((*(cm_req)).cm_id) != ((*(cm_ctx)).active_cm_id))))) && (((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*((cm_req::__fld_ptr_discon_req(((cm_req) as *mut cm_req))) as *mut cm_disconnect_req)).req)) as *mut wlan_cm_disconnect_req)).source)) as *const u32)) == ((((15 as i32)) as u32)))))) && (((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*((cm_req::__fld_ptr_discon_req(((cm_req) as *mut cm_req))) as *mut cm_disconnect_req)).req)) as *mut wlan_cm_disconnect_req)).reason_code)) as *const u32)) == ((((65520 as i32)) as u32))))) {
            __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d cm_id 0x%x:  ho disconnect pending\0".as_ptr()) as *const u8), ((wlan_vdev_get_id(vdev)) as i32), (*(cm_req)).cm_id);
            status = ((1 as i32)) != 0;
            cm_req_lock_release(cm_ctx);
            return status;
        }
        cur_node = next_node;
        next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    }
    cm_req_lock_release(cm_ctx);
    return status;
}

// source line 1882
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_get_req_by_scan_id(mut cm_ctx: *mut cnx_mgr, mut scan_id: u32) -> *mut cm_req {
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut cm_req: *mut cm_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_req);
    cm_req_lock_acquire(cm_ctx);
    qdf_list_peek_front((((&raw mut (*(cm_ctx)).req_list)) as *mut qdf_list_s), (((&raw mut (cur_node))) as *mut *mut list_head));
    '__kf_loop_1: while !(cur_node).is_null() {
        qdf_list_peek_next((((&raw mut (*(cm_ctx)).req_list)) as *mut qdf_list_s), cur_node, (((&raw mut (next_node))) as *mut *mut list_head));
        cm_req = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cm_req) };
        if ((((*(cm_req)).connect_req).scan_id) == (scan_id)) {
            cm_req_lock_release(cm_ctx);
            return cm_req;
        }
        cur_node = next_node;
        next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    }
    cm_req_lock_release(cm_ctx);
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_req);
}

// source line 1907
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_get_cm_id_by_scan_id(mut cm_ctx: *mut cnx_mgr, mut scan_id: u32) -> u32 {
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut cm_req: *mut cm_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_req);
    cm_req_lock_acquire(cm_ctx);
    qdf_list_peek_front((((&raw mut (*(cm_ctx)).req_list)) as *mut qdf_list_s), (((&raw mut (cur_node))) as *mut *mut list_head));
    '__kf_loop_1: while !(cur_node).is_null() {
        qdf_list_peek_next((((&raw mut (*(cm_ctx)).req_list)) as *mut qdf_list_s), cur_node, (((&raw mut (next_node))) as *mut *mut list_head));
        cm_req = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cm_req) };
        if ((((*(cm_req)).connect_req).scan_id) == (scan_id)) {
            cm_req_lock_release(cm_ctx);
            return (*(cm_req)).cm_id;
        }
        cur_node = next_node;
        next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    }
    cm_req_lock_release(cm_ctx);
    return (4294967295 as u32);
}

// source line 1932
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_get_rnr(mut vdev: *mut wlan_objmgr_vdev, mut cm_id: u32, mut rnr: *mut reduced_neighbor_report) -> u32 {
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut cm_req: *mut cm_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_req);
    let mut prefix: u32 = ((cm_id) & ((((251658240 as i32)) as u32)));
    let mut cm_ctx: *mut cnx_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnx_mgr);
    if ((prefix) != ((((201326592 as i32)) as u32))) {
        return (((4 as i32)) as u32);
    }
    cm_ctx = cm_get_cm_ctx_fl(vdev, ((b"cm_get_rnr\0".as_ptr()) as *const u8), (((1943 as i32)) as u32));
    if (!(!(cm_ctx).is_null())) {
        return (((4 as i32)) as u32);
    }
    cm_req_lock_acquire(cm_ctx);
    qdf_list_peek_front((((&raw mut (*(cm_ctx)).req_list)) as *mut qdf_list_s), (((&raw mut (cur_node))) as *mut *mut list_head));
    '__kf_loop_1: while !(cur_node).is_null() {
        qdf_list_peek_next((((&raw mut (*(cm_ctx)).req_list)) as *mut qdf_list_s), cur_node, (((&raw mut (next_node))) as *mut *mut list_head));
        cm_req = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cm_req) };
        if (((*(cm_req)).cm_id) == (cm_id)) {
            if (((!(!(((*(cm_req)).connect_req).cur_candidate).is_null()))) || ((!(!((*(((*(cm_req)).connect_req).cur_candidate)).entry).is_null())))) {
                break '__kf_loop_1;
            }
            qdf_mem_copy(((rnr) as *mut core::ffi::c_void), (((((&raw mut (*((*(((*(cm_req)).connect_req).cur_candidate)).entry)).rnr)) as *mut reduced_neighbor_report)) as *const core::ffi::c_void), (((1060u64)) as u32));
            cm_req_lock_release(cm_ctx);
            return (0 as u32);
        }
        cur_node = next_node;
        next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    }
    cm_req_lock_release(cm_ctx);
    return (((16 as i32)) as u32);
}

// source line 1974
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_get_curr_candidate_entry(mut vdev: *mut wlan_objmgr_vdev, mut cm_id: u32) -> *mut scan_cache_entry {
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut cm_req: *mut cm_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_req);
    let mut prefix: u32 = ((cm_id) & ((((251658240 as i32)) as u32)));
    let mut cm_ctx: *mut cnx_mgr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cnx_mgr);
    let mut cur_entry: *mut scan_cache_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_entry);
    let mut entry: *mut scan_cache_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_entry);
    if ((prefix) != ((((201326592 as i32)) as u32))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_entry);
    }
    cm_ctx = cm_get_cm_ctx_fl(vdev, ((b"cm_get_curr_candidate_entry\0".as_ptr()) as *const u8), (((1986 as i32)) as u32));
    if (!(!(cm_ctx).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_entry);
    }
    cm_req_lock_acquire(cm_ctx);
    qdf_list_peek_front((((&raw mut (*(cm_ctx)).req_list)) as *mut qdf_list_s), (((&raw mut (cur_node))) as *mut *mut list_head));
    '__kf_loop_1: while !(cur_node).is_null() {
        qdf_list_peek_next((((&raw mut (*(cm_ctx)).req_list)) as *mut qdf_list_s), cur_node, (((&raw mut (next_node))) as *mut *mut list_head));
        cm_req = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cm_req) };
        if (((*(cm_req)).cm_id) != (cm_id)) {
            cur_node = next_node;
            next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
            continue '__kf_loop_1;
        }
        if (!(!(((*(cm_req)).connect_req).cur_candidate).is_null())) {
            break '__kf_loop_1;
        }
        cur_entry = (*(((*(cm_req)).connect_req).cur_candidate)).entry;
        entry = util_scan_copy_cache_entry(cur_entry);
        break '__kf_loop_1;
    }
    cm_req_lock_release(cm_ctx);
    return entry;
}

// source line 2016
unsafe extern "C" fn cm_get_pcl_chan_weigtage_for_sta(mut pdev: *mut wlan_objmgr_pdev, mut pcl_lst: *mut pcl_freq_weight_list, mut vdev: *mut wlan_objmgr_vdev) {
    let mut num_entries: u32 = (0 as u32);
    let mut vdev_id: u8 = 0 as u8;
    let mut status: u32 = 0 as u32;
    if (((!(!(pcl_lst).is_null()))) || ((!(!(vdev).is_null())))) {
        return;
    }
    vdev_id = wlan_vdev_get_id(vdev);
    status = policy_mgr_get_pcl(wlan_pdev_get_psoc(pdev), (0 as u32), (((&raw mut (*(pcl_lst)).pcl_freq_list)) as *mut u32), (((&raw mut (num_entries))) as *mut u32), (((&raw mut (*(pcl_lst)).pcl_weight_list)) as *mut u8), (((102 as i32)) as u32), vdev_id);
    if (((0 as u32)) != (status)) {
        return;
    }
    (*(pcl_lst)).num_of_pcl_channels = num_entries;
}

// source line 2040
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_calculate_scores(mut cm_ctx: *mut cnx_mgr, mut pdev: *mut wlan_objmgr_pdev, mut filter: *mut scan_filter, mut list: *mut qdf_list_s, mut allow_scan: bool) {
    let mut pcl_lst: *mut pcl_freq_weight_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pcl_freq_weight_list);
    if (!(((*(filter)).num_of_bssid) != 0)) {
        pcl_lst = ((__qdf_mem_malloc((516u64), ((b"cm_calculate_scores\0".as_ptr()) as *const u8), (((2047 as i32)) as u32))) as *mut pcl_freq_weight_list);
        cm_get_pcl_chan_weigtage_for_sta(pdev, pcl_lst, (*(cm_ctx)).vdev);
        if ((!(pcl_lst).is_null()) && ((!(((*(pcl_lst)).num_of_pcl_channels) != 0)))) {
            __qdf_mem_free(((pcl_lst) as *mut core::ffi::c_void));
            pcl_lst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pcl_freq_weight_list);
        }
    }
    wlan_cm_calculate_bss_score(pdev, pcl_lst, list, (((&raw mut (*(filter)).bssid_hint)) as *mut qdf_mac_addr), ((wlan_vdev_mlme_get_macaddr((*(cm_ctx)).vdev)) as *mut qdf_mac_addr), allow_scan);
    if !(pcl_lst).is_null() {
        __qdf_mem_free(((pcl_lst) as *mut core::ffi::c_void));
    }
}

// source line 2230
unsafe extern "C" fn cm_fill_connect_ies_from_rsp(mut first_cand_rsp: *mut wlan_cm_connect_resp, mut rsp: *mut wlan_cm_connect_resp) {
    let mut connect_ies: *mut wlan_connect_rsp_ies = (((&raw mut (*(first_cand_rsp)).connect_ies)) as *mut wlan_connect_rsp_ies);
    ((*(connect_ies)).bcn_probe_rsp).ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    ((*(connect_ies)).link_bcn_probe_rsp).ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    ((*(connect_ies)).assoc_req).ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    ((*(connect_ies)).assoc_rsp).ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if ((!((((*(rsp)).connect_ies).bcn_probe_rsp).ptr).is_null()) && (((((*(rsp)).connect_ies).bcn_probe_rsp).len) != 0)) {
        ((*(connect_ies)).bcn_probe_rsp).ptr = ((__qdf_mem_malloc((((((*(rsp)).connect_ies).bcn_probe_rsp).len) as u64), ((b"cm_fill_connect_ies_from_rsp\0".as_ptr()) as *const u8), (((2246 as i32)) as u32))) as *mut u8);
        if !(((*(connect_ies)).bcn_probe_rsp).ptr).is_null() {
            qdf_mem_copy(((((*(connect_ies)).bcn_probe_rsp).ptr) as *mut core::ffi::c_void), (((((*(rsp)).connect_ies).bcn_probe_rsp).ptr) as *const core::ffi::c_void), (((*(rsp)).connect_ies).bcn_probe_rsp).len);
        } else {
            ((*(connect_ies)).bcn_probe_rsp).len = (0 as u32);
        }
    }
    if ((!((((*(rsp)).connect_ies).link_bcn_probe_rsp).ptr).is_null()) && (((((*(rsp)).connect_ies).link_bcn_probe_rsp).len) != 0)) {
        ((*(connect_ies)).link_bcn_probe_rsp).ptr = ((__qdf_mem_malloc((((((*(rsp)).connect_ies).link_bcn_probe_rsp).len) as u64), ((b"cm_fill_connect_ies_from_rsp\0".as_ptr()) as *const u8), (((2259 as i32)) as u32))) as *mut u8);
        if !(((*(connect_ies)).link_bcn_probe_rsp).ptr).is_null() {
            qdf_mem_copy(((((*(connect_ies)).link_bcn_probe_rsp).ptr) as *mut core::ffi::c_void), (((((*(rsp)).connect_ies).link_bcn_probe_rsp).ptr) as *const core::ffi::c_void), (((*(rsp)).connect_ies).link_bcn_probe_rsp).len);
        } else {
            ((*(connect_ies)).link_bcn_probe_rsp).len = (0 as u32);
        }
    }
    if ((!((((*(rsp)).connect_ies).assoc_req).ptr).is_null()) && (((((*(rsp)).connect_ies).assoc_req).len) != 0)) {
        ((*(connect_ies)).assoc_req).ptr = ((__qdf_mem_malloc((((((*(rsp)).connect_ies).assoc_req).len) as u64), ((b"cm_fill_connect_ies_from_rsp\0".as_ptr()) as *const u8), (((2272 as i32)) as u32))) as *mut u8);
        if !(((*(connect_ies)).assoc_req).ptr).is_null() {
            qdf_mem_copy(((((*(connect_ies)).assoc_req).ptr) as *mut core::ffi::c_void), (((((*(rsp)).connect_ies).assoc_req).ptr) as *const core::ffi::c_void), (((*(rsp)).connect_ies).assoc_req).len);
        } else {
            ((*(connect_ies)).assoc_req).len = (0 as u32);
        }
    }
    if ((!((((*(rsp)).connect_ies).assoc_rsp).ptr).is_null()) && (((((*(rsp)).connect_ies).assoc_rsp).len) != 0)) {
        ((*(connect_ies)).assoc_rsp).ptr = ((__qdf_mem_malloc((((((*(rsp)).connect_ies).assoc_rsp).len) as u64), ((b"cm_fill_connect_ies_from_rsp\0".as_ptr()) as *const u8), (((2285 as i32)) as u32))) as *mut u8);
        if !(((*(connect_ies)).assoc_rsp).ptr).is_null() {
            qdf_mem_copy(((((*(connect_ies)).assoc_rsp).ptr) as *mut core::ffi::c_void), (((((*(rsp)).connect_ies).assoc_rsp).ptr) as *const core::ffi::c_void), (((*(rsp)).connect_ies).assoc_rsp).len);
        } else {
            ((*(connect_ies)).assoc_rsp).len = (0 as u32);
        }
    }
}

// source line 2305
unsafe extern "C" fn cm_copy_rsp_from_rsp(mut destination_rsp: *mut wlan_cm_connect_resp, mut source_rsp: *mut wlan_cm_connect_resp) {
    (*(destination_rsp)) = (*(source_rsp));
    cm_fill_connect_ies_from_rsp(destination_rsp, source_rsp);
}

// source line 2312
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_store_first_candidate_rsp(mut cm_ctx: *mut cnx_mgr, mut cm_id: u32, mut resp: *mut wlan_cm_connect_resp) {
    let mut first_candid_rsp: *mut wlan_cm_connect_resp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_cm_connect_resp);
    let mut num_candidates: u8 = 0 as u8;
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut cm_req: *mut cm_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_req);
    let mut prefix: u32 = ((cm_id) & ((((251658240 as i32)) as u32)));
    if ((prefix) != ((((201326592 as i32)) as u32))) {
        return;
    }
    cm_req_lock_acquire(cm_ctx);
    qdf_list_peek_front((((&raw mut (*(cm_ctx)).req_list)) as *mut qdf_list_s), (((&raw mut (cur_node))) as *mut *mut list_head));
    '__kf_loop_1: while !(cur_node).is_null() {
        qdf_list_peek_next((((&raw mut (*(cm_ctx)).req_list)) as *mut qdf_list_s), cur_node, (((&raw mut (next_node))) as *mut *mut list_head));
        cm_req = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cm_req) };
        if (((*(cm_req)).cm_id) == (cm_id)) {
            if !(((*(cm_req)).connect_req).first_candidate_rsp).is_null() {
                break '__kf_loop_1;
            }
            num_candidates = ((qdf_list_size(((*(cm_req)).connect_req).candidate_list)) as u8);
            if ((((num_candidates) as i32)) <= ((1 as i32))) {
                break '__kf_loop_1;
            }
            first_candid_rsp = ((__qdf_mem_malloc((336u64), ((b"cm_store_first_candidate_rsp\0".as_ptr()) as *const u8), (((2346 as i32)) as u32))) as *mut wlan_cm_connect_resp);
            if (!(!(first_candid_rsp).is_null())) {
                break '__kf_loop_1;
            }
            cm_copy_rsp_from_rsp(first_candid_rsp, resp);
            ((*(cm_req)).connect_req).first_candidate_rsp = first_candid_rsp;
            __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d cm_id 0x%x:  %pM with reason %d\0".as_ptr()) as *const u8), (((*(first_candid_rsp)).vdev_id) as i32), cm_id, (((&raw mut ((*(first_candid_rsp)).bssid).bytes)) as *mut u8), (*(first_candid_rsp)).reason);
            break '__kf_loop_1;
        }
        cur_node = next_node;
        next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    }
    cm_req_lock_release(cm_ctx);
}

// source line 2369
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_get_first_candidate_rsp(mut cm_ctx: *mut cnx_mgr, mut cm_id: u32, mut first_candid_rsp: *mut wlan_cm_connect_resp) -> u32 {
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut cm_req: *mut cm_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cm_req);
    let mut prefix: u32 = ((cm_id) & ((((251658240 as i32)) as u32)));
    if ((prefix) != ((((201326592 as i32)) as u32))) {
        return (((4 as i32)) as u32);
    }
    cm_req_lock_acquire(cm_ctx);
    qdf_list_peek_front((((&raw mut (*(cm_ctx)).req_list)) as *mut qdf_list_s), (((&raw mut (cur_node))) as *mut *mut list_head));
    '__kf_loop_1: while !(cur_node).is_null() {
        qdf_list_peek_next((((&raw mut (*(cm_ctx)).req_list)) as *mut qdf_list_s), cur_node, (((&raw mut (next_node))) as *mut *mut list_head));
        cm_req = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cm_req) };
        if (((*(cm_req)).cm_id) == (cm_id)) {
            if (!(!(((*(cm_req)).connect_req).first_candidate_rsp).is_null())) {
                break '__kf_loop_1;
            }
            cm_copy_rsp_from_rsp(first_candid_rsp, ((*(cm_req)).connect_req).first_candidate_rsp);
            __qdf_trace_noop((((104 as i32)) as u32), ((b"vdev %d cm_id 0x%x:  %pMwith reason %d\0".as_ptr()) as *const u8), (((*(first_candid_rsp)).vdev_id) as i32), cm_id, (((&raw mut ((*(first_candid_rsp)).bssid).bytes)) as *mut u8), (*(first_candid_rsp)).reason);
            cm_req_lock_release(cm_ctx);
            return (0 as u32);
        }
        cur_node = next_node;
        next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    }
    cm_req_lock_release(cm_ctx);
    return (((16 as i32)) as u32);
}

// source line 2410
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_store_n_send_failed_candidate(mut cm_ctx: *mut cnx_mgr, mut cm_id: u32) {
    let mut resp: wlan_cm_connect_resp = { let mut __init: wlan_cm_connect_resp = core::mem::zeroed();
__init.vdev_id = (0 as u8);
__init };
    cm_fill_failure_resp_from_cm_id(cm_ctx, (((&raw mut (resp))) as *mut wlan_cm_connect_resp), cm_id, (((15 as i32)) as u32));
    cm_store_first_candidate_rsp(cm_ctx, cm_id, (((&raw mut (resp))) as *mut wlan_cm_connect_resp));
    mlme_cm_osif_failed_candidate_ind((*(cm_ctx)).vdev, (((&raw mut (resp))) as *mut wlan_cm_connect_resp));
}

// source line 2423
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cm_cp_stats_cstats_log_connecting_event(mut vdev: *mut wlan_objmgr_vdev, mut req: *mut wlan_cm_vdev_connect_req, mut cm_req: *mut cm_req) {
    let mut stat: cstats_sta_connect_req = { let mut __init: cstats_sta_connect_req = core::mem::zeroed();
__init };
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).evt_id)) as *mut u16, (((7 as i32)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).hdr)) as *mut cstats_hdr)).length)) as *mut u16, (((58 as u64)) as u16));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).opmode)) as *mut u8, ((wlan_vdev_mlme_get_opmode(vdev)) as u8));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).vdev_id)) as *mut u8, wlan_vdev_get_id(vdev));
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).timestamp_us)) as *mut u64, qdf_get_time_of_the_day_us());
    core::ptr::write_unaligned(((&raw mut (*(((&raw mut (stat).cmn)) as *mut cstats_cmn)).time_tick)) as *mut u64, qdf_get_log_timestamp());
    core::ptr::write_unaligned(((&raw mut (stat).freq)) as *mut u16, ((((*((*((*(req)).bss)).entry)).channel).chan_freq) as u16));
    core::ptr::write_unaligned(((&raw mut (stat).ssid_len)) as *mut u8, ((((*(cm_req)).connect_req).req).ssid).length);
    qdf_mem_copy((((((&raw mut (stat).ssid)) as *mut [u8; 33])) as *mut core::ffi::c_void), (((((&raw mut ((((*(cm_req)).connect_req).req).ssid).ssid)) as *mut u8)) as *const core::ffi::c_void), ((((((*(cm_req)).connect_req).req).ssid).length) as u32));
    {
        (*((((&raw mut (stat).bssid)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (*((((&raw mut ((*((*((*(req)).bss)).entry)).bssid).bytes)) as *mut u8)).wrapping_offset(((0 as i32)) as isize));
        (*((((&raw mut (stat).bssid)) as *mut u8)).wrapping_offset(((1 as i32)) as isize)) = (*((((&raw mut ((*((*((*(req)).bss)).entry)).bssid).bytes)) as *mut u8)).wrapping_offset(((1 as i32)) as isize));
        (*((((&raw mut (stat).bssid)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) = (*((((&raw mut ((*((*((*(req)).bss)).entry)).bssid).bytes)) as *mut u8)).wrapping_offset(((2 as i32)) as isize));
        (*((((&raw mut (stat).bssid)) as *mut u8)).wrapping_offset(((3 as i32)) as isize)) = (*((((&raw mut ((*((*((*(req)).bss)).entry)).bssid).bytes)) as *mut u8)).wrapping_offset(((5 as i32)) as isize));
    }
    wlan_cp_stats_cstats_write_to_buff((0 as u32), (((((&raw mut (stat))) as *mut cstats_sta_connect_req)) as *mut core::ffi::c_void), (((62u64)) as u32));
}

