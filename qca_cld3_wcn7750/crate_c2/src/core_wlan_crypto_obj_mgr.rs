// ===========================================================================
// LAYER 1: Module Core Logic — wlan_crypto_obj_mgr
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/crypto/src/wlan_crypto_obj_mgr.c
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
    pub static mut crypto_lock: qdf_lock_s = unsafe { core::mem::zeroed() };
}
use __globals::crypto_lock;

// source line 50
#[inline(always)]
unsafe extern "C" fn crypto_log2_ceil(mut value: u32) -> i32 {
    let mut tmp: u32 = value;
    let mut log2: i32 = ((1 as i32)).wrapping_neg();
    qdf_trace_msg((((28 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: crypto log value %d \0".as_ptr()) as *const u8), ((b"crypto_log2_ceil\0".as_ptr()) as *const u8), value);
    '__kf_loop_1: while (tmp) != 0 {
        { let __old = log2; let __nv = (__old).wrapping_add(1); log2 = __nv; __old };
        { let __old = tmp; let __nv = (__old >> (((1 as i32)) as u32)); tmp = __nv; __nv };
    }
    if (((((((1 as i32)) << ((log2) as u32))) as u32)) != (value)) {
        { let __old = log2; let __nv = (__old).wrapping_add(1); log2 = __nv; __old };
    }
    return log2;
}

// source line 65
unsafe extern "C" fn wlan_crypto_hash_init(mut psoc: *mut crypto_psoc_priv_obj) -> u32 {
    let mut log2: i32 = 0 as i32;
    let mut hash_elems: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    log2 = crypto_log2_ceil((((16 as i32)) as u32));
    hash_elems = (((1 as i32)) << ((log2) as u32));
    ((*(psoc)).crypto_key_holder).mask = ((((hash_elems).wrapping_sub((1 as i32)))) as u32);
    ((*(psoc)).crypto_key_holder).idx_bits = ((log2) as u32);
    ((*(psoc)).crypto_key_holder).bins = ((__qdf_mem_malloc(((((hash_elems) as u64)).wrapping_mul((16u64))), ((b"wlan_crypto_hash_init\0".as_ptr()) as *const u8), (((79 as i32)) as u32))) as *mut __anon_rec_5f6fd92b1111);
    if (!(!(((*(psoc)).crypto_key_holder).bins).is_null())) {
        return (((2 as i32)) as u32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (hash_elems))) { break '__kf_loop_1; }
            (*(((((((*(psoc)).crypto_key_holder).bins).wrapping_offset((i) as isize))) as *mut __anon_rec_5f6fd92b1111))).tqh_first = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key_entry);
            (*(((((((*(psoc)).crypto_key_holder).bins).wrapping_offset((i) as isize))) as *mut __anon_rec_5f6fd92b1111))).tqh_last = (((&raw mut (*(((((((*(psoc)).crypto_key_holder).bins).wrapping_offset((i) as isize))) as *mut __anon_rec_5f6fd92b1111))).tqh_first)) as *mut *mut wlan_crypto_key_entry);
        }
    }
    qdf_mutex_create((((&raw mut (*(psoc)).crypto_key_lock)) as *mut qdf_lock_s), ((b"wlan_crypto_hash_init\0".as_ptr()) as *const u8), (87 as i32));
    return (0 as u32);
}

// source line 92
#[inline(always)]
unsafe extern "C" fn crypto_hash_index(mut psoc: *mut crypto_psoc_priv_obj, mut mac_addr: *mut crypto_align_mac_addr, mut link_id: u8) -> u32 {
    let mut index: u32 = ((((((((((*(mac_addr)).align2).bytes_ab) as i32)) ^ (((((*(mac_addr)).align2).bytes_cd) as i32)))) ^ (((((*(mac_addr)).align2).bytes_ef) as i32)))) as u32);
    { let __old = index; let __nv = (__old ^ (((link_id) as u32))); index = __nv; __nv };
    { let __old = index; let __nv = (__old ^ (((index) >> ((((*(psoc)).crypto_key_holder).idx_bits) as u32)))); index = __nv; __nv };
    { let __old = index; let __nv = (__old & (((*(psoc)).crypto_key_holder).mask)); index = __nv; __nv };
    return index;
}

// source line 108
#[inline(always)]
unsafe extern "C" fn crypto_is_mac_addr_same(mut mac_addr1: *mut crypto_align_mac_addr, mut mac_addr2: *mut crypto_align_mac_addr) -> i32 {
    return ((((((((*(mac_addr1)).align4).bytes_abcd) == (((*(mac_addr2)).align4).bytes_abcd))) as i32)) & (((((((((*(mac_addr1)).align4).bytes_ef) as i32)) == (((((*(mac_addr2)).align4).bytes_ef) as i32)))) as i32)));
}

// source line 125
#[unsafe(no_mangle)]
pub unsafe extern "C" fn crypto_hash_find_by_linkid_and_macaddr(mut psoc: *mut crypto_psoc_priv_obj, mut link_id: u8, mut mac_addr: *mut u8) -> *mut wlan_crypto_key_entry {
    let mut local_mac_addr_aligned: crypto_align_mac_addr = core::mem::zeroed::<crypto_align_mac_addr>();
    let mut local_mac_addr: *mut crypto_align_mac_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_align_mac_addr);
    let mut index: u32 = 0 as u32;
    let mut hash_entry: *mut wlan_crypto_key_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key_entry);
    qdf_mem_copy((((((((((&raw mut (local_mac_addr_aligned).raw)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), ((mac_addr) as *const core::ffi::c_void), (((6 as i32)) as u32));
    local_mac_addr = (((&raw mut (local_mac_addr_aligned))) as *mut crypto_align_mac_addr);
    index = crypto_hash_index(psoc, local_mac_addr, link_id);
    {
        hash_entry = (*(((((((*(psoc)).crypto_key_holder).bins).wrapping_offset((index) as isize))) as *mut __anon_rec_5f6fd92b1111))).tqh_first;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut wlan_crypto_key_entry = ((*(hash_entry)).hash_list_elem).tqe_next; hash_entry = __v; __v }; }
            if !(!(hash_entry).is_null()) { break '__kf_loop_1; }
            if ((((((link_id) as i32)) == ((((*(hash_entry)).link_id) as i32)))) && ((crypto_is_mac_addr_same(local_mac_addr, (((&raw mut (*(hash_entry)).mac_addr)) as *mut crypto_align_mac_addr))) != 0)) {
                __qdf_trace_noop((((28 as i32)) as u32), ((b"crypto found entry link id %d mac addr%pM\0".as_ptr()) as *const u8), (((*(hash_entry)).link_id) as i32), mac_addr);
                return hash_entry;
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key_entry);
}

// source line 155
#[inline(always)]
unsafe extern "C" fn crypto_hash_add(mut psoc: *mut crypto_psoc_priv_obj, mut hash_entry: *mut wlan_crypto_key_entry, mut link_id: u8) {
    let mut index: u32 = crypto_hash_index(psoc, (((&raw mut (*(hash_entry)).mac_addr)) as *mut crypto_align_mac_addr), link_id);
    __qdf_trace_noop((((28 as i32)) as u32), ((b"crypto hash add index %d \0".as_ptr()) as *const u8), index);
    qdf_mutex_acquire((((&raw mut (*(psoc)).crypto_key_lock)) as *mut qdf_lock_s));
    {
        ((*(hash_entry)).hash_list_elem).tqe_next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key_entry);
        ((*(hash_entry)).hash_list_elem).tqe_prev = (*(((((((*(psoc)).crypto_key_holder).bins).wrapping_offset((index) as isize))) as *mut __anon_rec_5f6fd92b1111))).tqh_last;
        (*((*(((((((*(psoc)).crypto_key_holder).bins).wrapping_offset((index) as isize))) as *mut __anon_rec_5f6fd92b1111))).tqh_last)) = hash_entry;
        (*(((((((*(psoc)).crypto_key_holder).bins).wrapping_offset((index) as isize))) as *mut __anon_rec_5f6fd92b1111))).tqh_last = (((&raw mut ((*(hash_entry)).hash_list_elem).tqe_next)) as *mut *mut wlan_crypto_key_entry);
    }
    qdf_mutex_release((((&raw mut (*(psoc)).crypto_key_lock)) as *mut qdf_lock_s));
}

// source line 179
unsafe extern "C" fn wlan_crypto_add_key_entry(mut psoc: *mut wlan_objmgr_psoc, mut new_entry: *mut wlan_crypto_key_entry) -> u32 {
    let mut crypto_psoc_obj: *mut crypto_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_psoc_priv_obj);
    let mut link_id: u8 = 0 as u8;
    let mut crypto_entry: *mut wlan_crypto_key_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key_entry);
    let mut status: u32 = 0 as u32;
    '__lbl_rel_lock: {
        link_id = (*(new_entry)).link_id;
        crypto_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key_entry);
        status = (0 as u32);
        crypto_psoc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((14 as i32)) as u32))) as *mut crypto_psoc_priv_obj);
        if (!(!(crypto_psoc_obj).is_null())) {
            qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_psoc_obj NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_add_key_entry\0".as_ptr()) as *const u8));
            return (((16 as i32)) as u32);
        }
        qdf_mutex_acquire((((&raw mut (*(crypto_psoc_obj)).crypto_key_lock)) as *mut qdf_lock_s));
        if core::hint::unlikely(((qdf_atomic_read((((&raw mut (*(crypto_psoc_obj)).crypto_key_cnt)) as *mut atomic_t))) >= ((1024 as i32)))) {
            qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: max crypto hash entry limit reached mac_addr: %pM\0".as_ptr()) as *const u8), ((b"wlan_crypto_add_key_entry\0".as_ptr()) as *const u8), (((&raw mut ((*(new_entry)).mac_addr).raw)) as *mut u8));
            status = (((2 as i32)) as u32);
            break '__lbl_rel_lock;
        }
        __qdf_trace_noop((((28 as i32)) as u32), ((b"crypto add entry link id %d mac_addr: %pM\0".as_ptr()) as *const u8), ((link_id) as i32), (((&raw mut ((*(new_entry)).mac_addr).raw)) as *mut u8));
        crypto_entry = crypto_hash_find_by_linkid_and_macaddr(crypto_psoc_obj, link_id, (((&raw mut ((*(new_entry)).mac_addr).raw)) as *mut u8));
        if core::hint::unlikely(!(crypto_entry).is_null()) {
            wlan_crypto_free_key_by_link_id(psoc, (((((&raw mut ((*(new_entry)).mac_addr).raw)) as *mut u8)) as *mut qdf_mac_addr), link_id);
        }
        crypto_entry = ((__qdf_mem_malloc((168u64), ((b"wlan_crypto_add_key_entry\0".as_ptr()) as *const u8), (((219 as i32)) as u32))) as *mut wlan_crypto_key_entry);
        if (!(!(crypto_entry).is_null())) {
            status = (((2 as i32)) as u32);
            break '__lbl_rel_lock;
        }
        (*(crypto_entry)) = (*(new_entry));
        crypto_hash_add(crypto_psoc_obj, crypto_entry, link_id);
        qdf_atomic_inc((((&raw mut (*(crypto_psoc_obj)).crypto_key_cnt)) as *mut atomic_t));
        (*(crypto_entry)).is_active = ((1 as i32)) != 0;
    } // label: rel_lock
    qdf_mutex_release((((&raw mut (*(crypto_psoc_obj)).crypto_key_lock)) as *mut qdf_lock_s));
    return status;
    0 as u32
}

// source line 238
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_key_event_handler(mut psoc: *mut wlan_objmgr_psoc, mut keys: *mut wlan_crypto_key_entry, mut num_keys: u8) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut i: u8 = 0 as u8;
    wlan_crypto_aquire_lock();
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((num_keys) as i32)))) { break '__kf_loop_1; }
            status = wlan_crypto_add_key_entry(psoc, ((((keys).wrapping_offset((i) as isize))) as *mut wlan_crypto_key_entry));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to add key entry for link:%d\0".as_ptr()) as *const u8), ((b"wlan_crypto_key_event_handler\0".as_ptr()) as *const u8), ((((*(keys).wrapping_offset((i) as isize))).link_id) as i32));
                wlan_crypto_free_key((((&raw mut ((*(keys).wrapping_offset((i) as isize))).keys)) as *mut wlan_crypto_keys));
                qdf_mem_zero(((((((keys).wrapping_offset((i) as isize))) as *mut wlan_crypto_key_entry)) as *mut core::ffi::c_void), (((168u64)) as u32));
            }
        }
    }
    wlan_crypto_release_lock();
    return status;
}

// source line 263
#[unsafe(no_mangle)]
pub unsafe extern "C" fn crypto_add_entry(mut psoc: *mut crypto_psoc_priv_obj, mut link_id: u8, mut mac_addr: *mut u8, mut crypto_key: *mut wlan_crypto_key, mut key_index: u8) -> u32 {
    let mut crypto_entry: *mut wlan_crypto_key_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key_entry);
    let mut status: u32 = 0 as u32;
    let mut igtk_key_idx: u8 = 0 as u8;
    let mut bigtk_key_idx: u8 = 0 as u8;
    '__lbl_rel_lock: {
        crypto_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key_entry);
        status = (0 as u32);
        __qdf_trace_noop((((28 as i32)) as u32), ((b"crypto add entry link id %d mac_addr: %pM\0".as_ptr()) as *const u8), ((link_id) as i32), mac_addr);
        qdf_mutex_acquire((((&raw mut (*(psoc)).crypto_key_lock)) as *mut qdf_lock_s));
        if core::hint::unlikely(((qdf_atomic_read((((&raw mut (*(psoc)).crypto_key_cnt)) as *mut atomic_t))) >= ((1024 as i32)))) {
            qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: max crypto hash entry limit reached mac_addr: %pM\0".as_ptr()) as *const u8), ((b"crypto_add_entry\0".as_ptr()) as *const u8), mac_addr);
            status = (((2 as i32)) as u32);
            break '__lbl_rel_lock;
        }
        crypto_entry = crypto_hash_find_by_linkid_and_macaddr(psoc, link_id, mac_addr);
        if core::hint::likely((!(!(crypto_entry).is_null()))) {
            crypto_entry = ((__qdf_mem_malloc((168u64), ((b"crypto_add_entry\0".as_ptr()) as *const u8), (((290 as i32)) as u32))) as *mut wlan_crypto_key_entry);
            if core::hint::unlikely((!(!(crypto_entry).is_null()))) {
                status = (((2 as i32)) as u32);
                break '__lbl_rel_lock;
            }
            qdf_copy_macaddr((((((((((&raw mut ((*(crypto_entry)).mac_addr).raw)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut qdf_mac_addr), ((((mac_addr) as *mut qdf_mac_addr)) as *const qdf_mac_addr));
            (*(crypto_entry)).link_id = link_id;
            crypto_hash_add(psoc, crypto_entry, link_id);
            qdf_atomic_inc((((&raw mut (*(psoc)).crypto_key_cnt)) as *mut atomic_t));
            (*(crypto_entry)).is_active = ((1 as i32)) != 0;
        }
        if (!(is_valid_keyix(((key_index) as u16)))) {
            qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid key index %d\0".as_ptr()) as *const u8), ((b"crypto_add_entry\0".as_ptr()) as *const u8), ((key_index) as i32));
            status = (((4 as i32)) as u32);
            break '__lbl_rel_lock;
        }
        if ((((key_index) as i32)) < ((4 as i32))) {
            if ((!((*((((&raw mut ((*(crypto_entry)).keys).key)) as *mut *mut wlan_crypto_key)).wrapping_offset((key_index) as isize))).is_null()) && ((((*((((&raw mut ((*(crypto_entry)).keys).key)) as *mut *mut wlan_crypto_key)).wrapping_offset((key_index) as isize))) != (crypto_key)))) {
                qdf_trace_msg((((28 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: crypto key addr1:%pK addr2:%pK key index %d, link id %d mac_addr: %pM\0".as_ptr()) as *const u8), ((b"crypto_add_entry\0".as_ptr()) as *const u8), (*((((&raw mut ((*(crypto_entry)).keys).key)) as *mut *mut wlan_crypto_key)).wrapping_offset((key_index) as isize)), crypto_key, ((key_index) as i32), ((link_id) as i32), mac_addr);
                __qdf_mem_free((((*((((&raw mut ((*(crypto_entry)).keys).key)) as *mut *mut wlan_crypto_key)).wrapping_offset((key_index) as isize))) as *mut core::ffi::c_void));
            }
            (*((((&raw mut ((*(crypto_entry)).keys).key)) as *mut *mut wlan_crypto_key)).wrapping_offset((key_index) as isize)) = crypto_key;
        } else {
            if is_igtk(((key_index) as u16)) {
                igtk_key_idx = ((((((key_index) as i32)).wrapping_sub((4 as i32)))) as u8);
                if ((!((*((((&raw mut ((*(crypto_entry)).keys).igtk_key)) as *mut *mut wlan_crypto_key)).wrapping_offset((igtk_key_idx) as isize))).is_null()) && ((((*((((&raw mut ((*(crypto_entry)).keys).igtk_key)) as *mut *mut wlan_crypto_key)).wrapping_offset((igtk_key_idx) as isize))) != (crypto_key)))) {
                    qdf_trace_msg((((28 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: crypto key addr1:%pK addr2:%pK key index %d, link id %d mac_addr: %pM\0".as_ptr()) as *const u8), ((b"crypto_add_entry\0".as_ptr()) as *const u8), (*((((&raw mut ((*(crypto_entry)).keys).igtk_key)) as *mut *mut wlan_crypto_key)).wrapping_offset((igtk_key_idx) as isize)), crypto_key, ((key_index) as i32), ((link_id) as i32), mac_addr);
                    __qdf_mem_free((((*((((&raw mut ((*(crypto_entry)).keys).igtk_key)) as *mut *mut wlan_crypto_key)).wrapping_offset((igtk_key_idx) as isize))) as *mut core::ffi::c_void));
                }
                (*((((&raw mut ((*(crypto_entry)).keys).igtk_key)) as *mut *mut wlan_crypto_key)).wrapping_offset((igtk_key_idx) as isize)) = crypto_key;
                ((*(crypto_entry)).keys).def_igtk_tx_keyid = igtk_key_idx;
                ((*(crypto_entry)).keys).igtk_key_type = (*(crypto_key)).cipher_type;
            } else {
                bigtk_key_idx = ((((((((key_index) as i32)).wrapping_sub((4 as i32)))).wrapping_sub((2 as i32)))) as u8);
                if ((!((*((((&raw mut ((*(crypto_entry)).keys).bigtk_key)) as *mut *mut wlan_crypto_key)).wrapping_offset((bigtk_key_idx) as isize))).is_null()) && ((((*((((&raw mut ((*(crypto_entry)).keys).bigtk_key)) as *mut *mut wlan_crypto_key)).wrapping_offset((bigtk_key_idx) as isize))) != (crypto_key)))) {
                    qdf_trace_msg((((28 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: crypto key addr1:%pK addr2:%pK key index %d, link id %d mac_addr: %pM\0".as_ptr()) as *const u8), ((b"crypto_add_entry\0".as_ptr()) as *const u8), (*((((&raw mut ((*(crypto_entry)).keys).bigtk_key)) as *mut *mut wlan_crypto_key)).wrapping_offset((bigtk_key_idx) as isize)), crypto_key, ((key_index) as i32), ((link_id) as i32), mac_addr);
                    __qdf_mem_free((((*((((&raw mut ((*(crypto_entry)).keys).bigtk_key)) as *mut *mut wlan_crypto_key)).wrapping_offset((bigtk_key_idx) as isize))) as *mut core::ffi::c_void));
                }
                (*((((&raw mut ((*(crypto_entry)).keys).bigtk_key)) as *mut *mut wlan_crypto_key)).wrapping_offset((bigtk_key_idx) as isize)) = crypto_key;
                ((*(crypto_entry)).keys).def_bigtk_tx_keyid = bigtk_key_idx;
            }
        }
    } // label: rel_lock
    qdf_mutex_release((((&raw mut (*(psoc)).crypto_key_lock)) as *mut qdf_lock_s));
    return status;
    0 as u32
}

// source line 364
unsafe extern "C" fn crypto_remove_entry(mut psoc: *mut crypto_psoc_priv_obj, mut crypto_entry: *mut wlan_crypto_key_entry, mut ptr: *mut core::ffi::c_void) {
    let mut i: i32 = (0 as i32);
    let mut index: u32 = crypto_hash_index(psoc, (((&raw mut (*(crypto_entry)).mac_addr)) as *mut crypto_align_mac_addr), (*(crypto_entry)).link_id);
    let mut free_list: *mut __anon_rec_ffe0e68315d8 = ((ptr) as *mut __anon_rec_ffe0e68315d8);
    qdf_trace_msg((((28 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: crypto remove entry key index %d link id %d\0".as_ptr()) as *const u8), ((b"crypto_remove_entry\0".as_ptr()) as *const u8), index, (((*(crypto_entry)).link_id) as i32));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            if !((*((((&raw mut ((*(crypto_entry)).keys).key)) as *mut *mut wlan_crypto_key)).wrapping_offset((i) as isize))).is_null() {
                __qdf_mem_free((((*((((&raw mut ((*(crypto_entry)).keys).key)) as *mut *mut wlan_crypto_key)).wrapping_offset((i) as isize))) as *mut core::ffi::c_void));
                (*((((&raw mut ((*(crypto_entry)).keys).key)) as *mut *mut wlan_crypto_key)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_2; }
            if !((*((((&raw mut ((*(crypto_entry)).keys).igtk_key)) as *mut *mut wlan_crypto_key)).wrapping_offset((i) as isize))).is_null() {
                __qdf_mem_free((((*((((&raw mut ((*(crypto_entry)).keys).igtk_key)) as *mut *mut wlan_crypto_key)).wrapping_offset((i) as isize))) as *mut core::ffi::c_void));
                (*((((&raw mut ((*(crypto_entry)).keys).igtk_key)) as *mut *mut wlan_crypto_key)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_3; }
            if !((*((((&raw mut ((*(crypto_entry)).keys).bigtk_key)) as *mut *mut wlan_crypto_key)).wrapping_offset((i) as isize))).is_null() {
                __qdf_mem_free((((*((((&raw mut ((*(crypto_entry)).keys).bigtk_key)) as *mut *mut wlan_crypto_key)).wrapping_offset((i) as isize))) as *mut core::ffi::c_void));
                (*((((&raw mut ((*(crypto_entry)).keys).bigtk_key)) as *mut *mut wlan_crypto_key)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
            }
        }
    }
    ((*(crypto_entry)).keys).def_tx_keyid = (0 as u8);
    ((*(crypto_entry)).keys).def_igtk_tx_keyid = (0 as u8);
    ((*(crypto_entry)).keys).def_bigtk_tx_keyid = (0 as u8);
    {
        if ((((*(crypto_entry)).hash_list_elem).tqe_next) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key_entry))) {
            ((*(((*(crypto_entry)).hash_list_elem).tqe_next)).hash_list_elem).tqe_prev = ((*(crypto_entry)).hash_list_elem).tqe_prev;
        } else {
            (*(((((((*(psoc)).crypto_key_holder).bins).wrapping_offset((index) as isize))) as *mut __anon_rec_5f6fd92b1111))).tqh_last = ((*(crypto_entry)).hash_list_elem).tqe_prev;
        }
        (*(((*(crypto_entry)).hash_list_elem).tqe_prev)) = ((*(crypto_entry)).hash_list_elem).tqe_next;
        {
            ((*(crypto_entry)).hash_list_elem).tqe_next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key_entry);
        }
        {
            ((*(crypto_entry)).hash_list_elem).tqe_prev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut wlan_crypto_key_entry);
        }
    }
    {
        ((*(crypto_entry)).hash_list_elem).tqe_next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key_entry);
        ((*(crypto_entry)).hash_list_elem).tqe_prev = (*(free_list)).tqh_last;
        (*((*(free_list)).tqh_last)) = crypto_entry;
        (*(free_list)).tqh_last = (((&raw mut ((*(crypto_entry)).hash_list_elem).tqe_next)) as *mut *mut wlan_crypto_key_entry);
    }
}

// source line 407
unsafe extern "C" fn crypto_free_list(mut psoc: *mut crypto_psoc_priv_obj, mut ptr: *mut core::ffi::c_void) {
    let mut crypto_entry: *mut wlan_crypto_key_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key_entry);
    let mut hash_entry_next: *mut wlan_crypto_key_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key_entry);
    let mut free_list: *mut __anon_rec_adb72439cebe = ((ptr) as *mut __anon_rec_adb72439cebe);
    {
        crypto_entry = (*(free_list)).tqh_first;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut wlan_crypto_key_entry = hash_entry_next; crypto_entry = __v; __v }; }
            if !(((!(crypto_entry).is_null()) && (({ { let __v: *mut wlan_crypto_key_entry = ((*(crypto_entry)).hash_list_elem).tqe_next; hash_entry_next = __v; __v }; (1 as i32) }) != 0))) { break '__kf_loop_1; }
            __qdf_trace_noop((((28 as i32)) as u32), ((b"crypto delete for link_id %d mac_addr %pM\0".as_ptr()) as *const u8), (((*(crypto_entry)).link_id) as i32), (((&raw mut ((*(crypto_entry)).mac_addr).raw)) as *mut u8));
            __qdf_mem_free(((crypto_entry) as *mut core::ffi::c_void));
            if (!((qdf_atomic_read((((&raw mut (*(psoc)).crypto_key_cnt)) as *mut atomic_t))) != 0)) {
                __qdf_trace_noop((((28 as i32)) as u32), ((b"Invalid crypto_key_cnt\0".as_ptr()) as *const u8));
            } else {
                qdf_atomic_dec((((&raw mut (*(psoc)).crypto_key_cnt)) as *mut atomic_t));
            }
        }
    }
}

// source line 426
#[unsafe(no_mangle)]
pub unsafe extern "C" fn crypto_flush_entries(mut psoc: *mut wlan_objmgr_psoc) {
    let mut index: u32 = 0 as u32;
    let mut hash_entry: *mut wlan_crypto_key_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key_entry);
    let mut hash_entry_next: *mut wlan_crypto_key_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key_entry);
    let mut crypto_priv: *mut crypto_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_psoc_priv_obj);
    let mut free_list: __anon_rec_5bb719b52d2b = core::mem::zeroed::<__anon_rec_5bb719b52d2b>();
    {
        (*((((&raw mut (free_list))) as *mut __anon_rec_5bb719b52d2b))).tqh_first = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key_entry);
        (*((((&raw mut (free_list))) as *mut __anon_rec_5bb719b52d2b))).tqh_last = (((&raw mut (*((((&raw mut (free_list))) as *mut __anon_rec_5bb719b52d2b))).tqh_first)) as *mut *mut wlan_crypto_key_entry);
    }
    crypto_priv = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((14 as i32)) as u32))) as *mut crypto_psoc_priv_obj);
    if (!(!(crypto_priv).is_null())) {
        return;
    }
    if (!((((*(crypto_priv)).crypto_key_holder).mask) != 0)) {
        return;
    }
    if (!(!(((*(crypto_priv)).crypto_key_holder).bins).is_null())) {
        return;
    }
    if (!((qdf_atomic_read((((&raw mut (*(crypto_priv)).crypto_key_cnt)) as *mut atomic_t))) != 0)) {
        return;
    }
    qdf_mutex_acquire((((&raw mut (*(crypto_priv)).crypto_key_lock)) as *mut qdf_lock_s));
    {
        index = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old }; }
            if !(((index) <= (((*(crypto_priv)).crypto_key_holder).mask))) { break '__kf_loop_1; }
            if (!((((*(((((((*(crypto_priv)).crypto_key_holder).bins).wrapping_offset((index) as isize))) as *mut __anon_rec_5f6fd92b1111))).tqh_first) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key_entry))))) {
                {
                    hash_entry = (*(((((((*(crypto_priv)).crypto_key_holder).bins).wrapping_offset((index) as isize))) as *mut __anon_rec_5f6fd92b1111))).tqh_first;
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut wlan_crypto_key_entry = hash_entry_next; hash_entry = __v; __v }; }
                        if !(((!(hash_entry).is_null()) && (({ { let __v: *mut wlan_crypto_key_entry = ((*(hash_entry)).hash_list_elem).tqe_next; hash_entry_next = __v; __v }; (1 as i32) }) != 0))) { break '__kf_loop_2; }
                        crypto_remove_entry(crypto_priv, hash_entry, (((((&raw mut (free_list))) as *mut __anon_rec_5bb719b52d2b)) as *mut core::ffi::c_void));
                    }
                }
            }
        }
    }
    crypto_free_list(crypto_priv, (((((&raw mut (free_list))) as *mut __anon_rec_5bb719b52d2b)) as *mut core::ffi::c_void));
    qdf_mutex_release((((&raw mut (*(crypto_priv)).crypto_key_lock)) as *mut qdf_lock_s));
}

// source line 472
unsafe extern "C" fn wlan_crypto_hash_deinit(mut psoc: *mut wlan_objmgr_psoc) {
    let mut crypto_priv: *mut crypto_psoc_priv_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((14 as i32)) as u32))) as *mut crypto_psoc_priv_obj);
    if (!(!(crypto_priv).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get crypto obj in psoc\0".as_ptr()) as *const u8), ((b"wlan_crypto_hash_deinit\0".as_ptr()) as *const u8));
        return;
    }
    crypto_flush_entries(psoc);
    __qdf_mem_free(((((*(crypto_priv)).crypto_key_holder).bins) as *mut core::ffi::c_void));
    ((*(crypto_priv)).crypto_key_holder).bins = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __anon_rec_5f6fd92b1111);
    qdf_mutex_destroy((((&raw mut (*(crypto_priv)).crypto_key_lock)) as *mut qdf_lock_s));
}

// source line 489
unsafe extern "C" fn wlan_crypto_psoc_obj_create_handler(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut crypto_psoc_obj: *mut crypto_psoc_priv_obj = ((__qdf_mem_malloc((64u64), ((b"wlan_crypto_psoc_obj_create_handler\0".as_ptr()) as *const u8), (((496 as i32)) as u32))) as *mut crypto_psoc_priv_obj);
    if (!(!(crypto_psoc_obj).is_null())) {
        return (((2 as i32)) as u32);
    }
    status = wlan_objmgr_psoc_component_obj_attach(psoc, (((14 as i32)) as u32), ((crypto_psoc_obj) as *mut core::ffi::c_void), (0 as u32));
    if (((0 as u32)) != (status)) {
        __qdf_mem_free(((crypto_psoc_obj) as *mut core::ffi::c_void));
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to attach crypto psoc priv object\0".as_ptr()) as *const u8), ((b"wlan_crypto_psoc_obj_create_handler\0".as_ptr()) as *const u8));
        return status;
    }
    status = wlan_crypto_hash_init(crypto_psoc_obj);
    if (((0 as u32)) != (status)) {
        wlan_objmgr_psoc_component_obj_detach(psoc, (((14 as i32)) as u32), ((crypto_psoc_obj) as *mut core::ffi::c_void));
        __qdf_mem_free(((crypto_psoc_obj) as *mut core::ffi::c_void));
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to hash init\0".as_ptr()) as *const u8), ((b"wlan_crypto_psoc_obj_create_handler\0".as_ptr()) as *const u8));
    }
    return status;
}

// source line 523
unsafe extern "C" fn wlan_crypto_psoc_obj_destroy_handler(mut psoc: *mut wlan_objmgr_psoc, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut crypto_psoc_obj: *mut crypto_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_psoc_priv_obj);
    wlan_crypto_hash_deinit(psoc);
    crypto_psoc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((14 as i32)) as u32))) as *mut crypto_psoc_priv_obj);
    if (!(!(crypto_psoc_obj).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to get crypto obj in psoc\0".as_ptr()) as *const u8), ((b"wlan_crypto_psoc_obj_destroy_handler\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    status = wlan_objmgr_psoc_component_obj_detach(psoc, (((14 as i32)) as u32), ((crypto_psoc_obj) as *mut core::ffi::c_void));
    if (((0 as u32)) != (status)) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to detach crypto psoc priv object\0".as_ptr()) as *const u8), ((b"wlan_crypto_psoc_obj_destroy_handler\0".as_ptr()) as *const u8));
    }
    __qdf_mem_free(((crypto_psoc_obj) as *mut core::ffi::c_void));
    return status;
}

// source line 550
unsafe extern "C" fn wlan_crypto_register_all_ciphers(mut crypto_param: *mut wlan_crypto_params) -> u32 {
    if ((((*(crypto_param)).cipher_caps) & ((((32 as i32)) as u32)))) != 0 {
        (*((((&raw mut (wlan_crypto_cipher_ops))) as *mut *const wlan_crypto_cipher)).wrapping_offset(((0 as i32)) as isize)) = wep_register();
    }
    if ((((*(crypto_param)).cipher_caps) & ((((128 as i32)) as u32)))) != 0 {
        (*((((&raw mut (wlan_crypto_cipher_ops))) as *mut *const wlan_crypto_cipher)).wrapping_offset(((1 as i32)) as isize)) = tkip_register();
    }
    if ((((*(crypto_param)).cipher_caps) & ((((16 as i32)) as u32)))) != 0 {
        (*((((&raw mut (wlan_crypto_cipher_ops))) as *mut *const wlan_crypto_cipher)).wrapping_offset(((3 as i32)) as isize)) = ccmp_register();
        (*((((&raw mut (wlan_crypto_cipher_ops))) as *mut *const wlan_crypto_cipher)).wrapping_offset(((7 as i32)) as isize)) = ccmp256_register();
        (*((((&raw mut (wlan_crypto_cipher_ops))) as *mut *const wlan_crypto_cipher)).wrapping_offset(((9 as i32)) as isize)) = gcmp_register();
        (*((((&raw mut (wlan_crypto_cipher_ops))) as *mut *const wlan_crypto_cipher)).wrapping_offset(((10 as i32)) as isize)) = gcmp256_register();
    }
    if ((((*(crypto_param)).cipher_caps) & ((((2048 as i32)) as u32)))) != 0 {
        (*((((&raw mut (wlan_crypto_cipher_ops))) as *mut *const wlan_crypto_cipher)).wrapping_offset(((4 as i32)) as isize)) = wapi_register();
    }
    if ((((*(crypto_param)).cipher_caps) & ((((65536 as i32)) as u32)))) != 0 {
        (*((((&raw mut (wlan_crypto_cipher_ops))) as *mut *const wlan_crypto_cipher)).wrapping_offset(((14 as i32)) as isize)) = fils_register();
    }
    return (0 as u32);
}

// source line 584
unsafe extern "C" fn wlan_crypto_vdev_obj_create_handler(mut vdev: *mut wlan_objmgr_vdev, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut crypto_priv: *mut wlan_crypto_comp_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_comp_priv);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut crypto_param: *mut wlan_crypto_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_params);
    let mut status: u32 = 0 as u32;
    if (!(!(vdev).is_null())) {
        return (((4 as i32)) as u32);
    }
    crypto_priv = ((__qdf_mem_malloc((440u64), ((b"wlan_crypto_vdev_obj_create_handler\0".as_ptr()) as *const u8), (((596 as i32)) as u32))) as *mut wlan_crypto_comp_priv);
    if (!(!(crypto_priv).is_null())) {
        return (((2 as i32)) as u32);
    }
    crypto_param = (((&raw mut (*(crypto_priv)).crypto_params)) as *mut wlan_crypto_params);
    (*(crypto_param)).authmodeset = (0 as u32);
    (*(crypto_param)).ucastcipherset = (0 as u32);
    (*(crypto_param)).mcastcipherset = (0 as u32);
    (*(crypto_param)).mgmtcipherset = (0 as u32);
    (*(crypto_param)).key_mgmt = (0 as u32);
    (*(crypto_param)).cipher_caps = (0 as u32);
    pdev = wlan_vdev_get_pdev(vdev);
    wlan_pdev_obj_lock(pdev);
    if (wlan_pdev_nif_fw_cap_get(pdev, (((1 as i32)) as u32))) != 0 {
        { let __lp = ((&raw mut (*(crypto_param)).cipher_caps)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((32 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if (wlan_pdev_nif_fw_cap_get(pdev, (((2 as i32)) as u32))) != 0 {
        { let __lp = ((&raw mut (*(crypto_param)).cipher_caps)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((128 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if (wlan_pdev_nif_fw_cap_get(pdev, (((4 as i32)) as u32))) != 0 {
        { let __lp = ((&raw mut (*(crypto_param)).cipher_caps)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((16 as i32)) as u32))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(crypto_param)).cipher_caps)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((256 as i32)) as u32))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(crypto_param)).cipher_caps)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((512 as i32)) as u32))); *__lp = __nv; __nv };
        { let __lp = ((&raw mut (*(crypto_param)).cipher_caps)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1024 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if (wlan_pdev_nif_fw_cap_get(pdev, (((32 as i32)) as u32))) != 0 {
        { let __lp = ((&raw mut (*(crypto_param)).cipher_caps)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((64 as i32)) as u32))); *__lp = __nv; __nv };
    }
    if (wlan_pdev_nif_fw_cap_get(pdev, (((131072 as i32)) as u32))) != 0 {
        { let __lp = ((&raw mut (*(crypto_param)).cipher_caps)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((2048 as i32)) as u32))); *__lp = __nv; __nv };
    }
    { let __lp = ((&raw mut (*(crypto_param)).cipher_caps)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((65536 as i32)) as u32))); *__lp = __nv; __nv };
    wlan_pdev_obj_unlock(pdev);
    wlan_crypto_register_all_ciphers(crypto_param);
    status = wlan_objmgr_vdev_component_obj_attach(vdev, (((14 as i32)) as u32), ((crypto_priv) as *mut core::ffi::c_void), (0 as u32));
    if ((status) != ((0 as u32))) {
        __qdf_mem_free(((crypto_priv) as *mut core::ffi::c_void));
    }
    return status;
}

// source line 641
unsafe extern "C" fn wlan_crypto_peer_obj_create_handler(mut peer: *mut wlan_objmgr_peer, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut crypto_priv: *mut wlan_crypto_comp_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_comp_priv);
    let mut crypto_param: *mut wlan_crypto_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_params);
    let mut status: u32 = 0 as u32;
    if (!(!(peer).is_null())) {
        return (((4 as i32)) as u32);
    }
    crypto_priv = ((__qdf_mem_malloc((440u64), ((b"wlan_crypto_peer_obj_create_handler\0".as_ptr()) as *const u8), (((652 as i32)) as u32))) as *mut wlan_crypto_comp_priv);
    if (!(!(crypto_priv).is_null())) {
        return (((2 as i32)) as u32);
    }
    status = wlan_objmgr_peer_component_obj_attach(peer, (((14 as i32)) as u32), ((crypto_priv) as *mut core::ffi::c_void), (0 as u32));
    if ((status) == ((0 as u32))) {
        crypto_param = (((&raw mut (*(crypto_priv)).crypto_params)) as *mut wlan_crypto_params);
        (*(crypto_param)).authmodeset = (0 as u32);
        (*(crypto_param)).ucastcipherset = (0 as u32);
        (*(crypto_param)).mcastcipherset = (0 as u32);
        (*(crypto_param)).mgmtcipherset = (0 as u32);
        (*(crypto_param)).key_mgmt = (0 as u32);
        (*(crypto_param)).cipher_caps = (0 as u32);
        if ((wlan_vdev_get_selfpeer(((*(peer)).peer_objmgr).vdev)) != (peer)) {
            wlan_crypto_set_peer_wep_keys(wlan_peer_get_vdev(peer), peer);
        }
    } else {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: peer obj failed status %d\0".as_ptr()) as *const u8), ((b"wlan_crypto_peer_obj_create_handler\0".as_ptr()) as *const u8), status);
        __qdf_mem_free(((crypto_priv) as *mut core::ffi::c_void));
    }
    return status;
}

// source line 680
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_free_key(mut crypto_key: *mut wlan_crypto_keys) {
    let mut i: u8 = 0 as u8;
    if (!(!(crypto_key).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: given key ptr is NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_free_key\0".as_ptr()) as *const u8));
        return;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((4 as i32)))) { break '__kf_loop_1; }
            if !((*((((&raw mut (*(crypto_key)).key)) as *mut *mut wlan_crypto_key)).wrapping_offset((i) as isize))).is_null() {
                __qdf_mem_free((((*((((&raw mut (*(crypto_key)).key)) as *mut *mut wlan_crypto_key)).wrapping_offset((i) as isize))) as *mut core::ffi::c_void));
                (*((((&raw mut (*(crypto_key)).key)) as *mut *mut wlan_crypto_key)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
            }
        }
    }
    {
        i = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_2; }
            if !((*((((&raw mut (*(crypto_key)).igtk_key)) as *mut *mut wlan_crypto_key)).wrapping_offset((i) as isize))).is_null() {
                __qdf_mem_free((((*((((&raw mut (*(crypto_key)).igtk_key)) as *mut *mut wlan_crypto_key)).wrapping_offset((i) as isize))) as *mut core::ffi::c_void));
                (*((((&raw mut (*(crypto_key)).igtk_key)) as *mut *mut wlan_crypto_key)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
            }
        }
    }
    {
        i = (0 as u8);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((2 as i32)))) { break '__kf_loop_3; }
            if !((*((((&raw mut (*(crypto_key)).bigtk_key)) as *mut *mut wlan_crypto_key)).wrapping_offset((i) as isize))).is_null() {
                __qdf_mem_free((((*((((&raw mut (*(crypto_key)).bigtk_key)) as *mut *mut wlan_crypto_key)).wrapping_offset((i) as isize))) as *mut core::ffi::c_void));
                (*((((&raw mut (*(crypto_key)).bigtk_key)) as *mut *mut wlan_crypto_key)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key);
            }
        }
    }
    (*(crypto_key)).def_tx_keyid = (0 as u8);
    (*(crypto_key)).def_igtk_tx_keyid = (0 as u8);
    (*(crypto_key)).def_bigtk_tx_keyid = (0 as u8);
}

// source line 717
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_free_vdev_key(mut vdev: *mut wlan_objmgr_vdev) {
    let mut crypto_priv: *mut wlan_crypto_comp_priv = ((wlan_get_vdev_crypto_obj(vdev)) as *mut wlan_crypto_comp_priv);
    if (!(!(crypto_priv).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_priv NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_free_vdev_key\0".as_ptr()) as *const u8));
        return;
    }
    wlan_crypto_free_key((((&raw mut (*(crypto_priv)).crypto_key)) as *mut wlan_crypto_keys));
}

// source line 731
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_aquire_lock() {
    qdf_mutex_acquire((((&raw mut (crypto_lock))) as *mut qdf_lock_s));
}

// source line 736
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_release_lock() {
    qdf_mutex_release((((&raw mut (crypto_lock))) as *mut qdf_lock_s));
}

// source line 742
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_crypto_free_key_by_link_id(mut psoc: *mut wlan_objmgr_psoc, mut link_addr: *mut qdf_mac_addr, mut link_id: u8) {
    let mut hash_entry: *mut wlan_crypto_key_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key_entry);
    let mut crypto_psoc_obj: *mut crypto_psoc_priv_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut crypto_psoc_priv_obj);
    let mut free_list: __anon_rec_a8c007ba0ce6 = core::mem::zeroed::<__anon_rec_a8c007ba0ce6>();
    {
        (*((((&raw mut (free_list))) as *mut __anon_rec_a8c007ba0ce6))).tqh_first = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_key_entry);
        (*((((&raw mut (free_list))) as *mut __anon_rec_a8c007ba0ce6))).tqh_last = (((&raw mut (*((((&raw mut (free_list))) as *mut __anon_rec_a8c007ba0ce6))).tqh_first)) as *mut *mut wlan_crypto_key_entry);
    }
    crypto_psoc_obj = ((wlan_objmgr_psoc_get_comp_private_obj(psoc, (((14 as i32)) as u32))) as *mut crypto_psoc_priv_obj);
    if (!(!(crypto_psoc_obj).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_psoc_obj NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_free_key_by_link_id\0".as_ptr()) as *const u8));
        return;
    }
    if (!((((*(crypto_psoc_obj)).crypto_key_holder).mask) != 0)) {
        return;
    }
    if (!(!(((*(crypto_psoc_obj)).crypto_key_holder).bins).is_null())) {
        return;
    }
    if (!((qdf_atomic_read((((&raw mut (*(crypto_psoc_obj)).crypto_key_cnt)) as *mut atomic_t))) != 0)) {
        return;
    }
    qdf_mutex_acquire((((&raw mut (*(crypto_psoc_obj)).crypto_key_lock)) as *mut qdf_lock_s));
    hash_entry = crypto_hash_find_by_linkid_and_macaddr(crypto_psoc_obj, link_id, ((link_addr) as *mut u8));
    if !(hash_entry).is_null() {
        crypto_remove_entry(crypto_psoc_obj, hash_entry, (((((&raw mut (free_list))) as *mut __anon_rec_a8c007ba0ce6)) as *mut core::ffi::c_void));
        crypto_free_list(crypto_psoc_obj, (((((&raw mut (free_list))) as *mut __anon_rec_a8c007ba0ce6)) as *mut core::ffi::c_void));
    }
    qdf_mutex_release((((&raw mut (*(crypto_psoc_obj)).crypto_key_lock)) as *mut qdf_lock_s));
}

// source line 782
unsafe extern "C" fn wlan_crypto_vdev_obj_destroy_handler(mut vdev: *mut wlan_objmgr_vdev, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut crypto_priv: *mut wlan_crypto_comp_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_comp_priv);
    if (!(!(vdev).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Vdev NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_vdev_obj_destroy_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    crypto_priv = ((wlan_get_vdev_crypto_obj(vdev)) as *mut wlan_crypto_comp_priv);
    if (!(!(crypto_priv).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_priv NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_vdev_obj_destroy_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wlan_objmgr_vdev_component_obj_detach(vdev, (((14 as i32)) as u32), ((crypto_priv) as *mut core::ffi::c_void));
    wlan_crypto_pmksa_flush((((&raw mut (*(crypto_priv)).crypto_params)) as *mut wlan_crypto_params));
    wlan_crypto_free_key((((&raw mut (*(crypto_priv)).crypto_key)) as *mut wlan_crypto_keys));
    __qdf_mem_free(((crypto_priv) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 812
unsafe extern "C" fn wlan_crypto_peer_obj_destroy_handler(mut peer: *mut wlan_objmgr_peer, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut crypto_priv: *mut wlan_crypto_comp_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_crypto_comp_priv);
    if (!(!(peer).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Peer NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_peer_obj_destroy_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    crypto_priv = ((wlan_get_peer_crypto_obj(peer)) as *mut wlan_crypto_comp_priv);
    if (!(!(crypto_priv).is_null())) {
        qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: crypto_priv NULL\0".as_ptr()) as *const u8), ((b"wlan_crypto_peer_obj_destroy_handler\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    wlan_objmgr_peer_component_obj_detach(peer, (((14 as i32)) as u32), ((crypto_priv) as *mut core::ffi::c_void));
    wlan_crypto_free_key((((&raw mut (*(crypto_priv)).crypto_key)) as *mut wlan_crypto_keys));
    __qdf_mem_free(((crypto_priv) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 838
unsafe extern "C" fn register_psoc_create_handler() -> i32 {
    let mut status: u32 = (0 as u32);
    status = wlan_objmgr_register_psoc_create_handler((((14 as i32)) as u32), Some(wlan_crypto_psoc_obj_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return ((status) as i32);
}

// source line 849
unsafe extern "C" fn register_psoc_destroy_handler() -> i32 {
    let mut status: u32 = (0 as u32);
    status = wlan_objmgr_register_psoc_destroy_handler((((14 as i32)) as u32), Some(wlan_crypto_psoc_obj_destroy_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return ((status) as i32);
}

// source line 860
unsafe extern "C" fn unregister_psoc_create_handler() -> i32 {
    let mut status: u32 = (0 as u32);
    status = wlan_objmgr_unregister_psoc_create_handler((((14 as i32)) as u32), Some(wlan_crypto_psoc_obj_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return ((status) as i32);
}

// source line 871
unsafe extern "C" fn unregister_psoc_destroy_handler() -> i32 {
    let mut status: u32 = (0 as u32);
    status = wlan_objmgr_unregister_psoc_destroy_handler((((14 as i32)) as u32), Some(wlan_crypto_psoc_obj_destroy_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return ((status) as i32);
}

// source line 882
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __wlan_crypto_init() -> u32 {
    let mut status: u32 = 0 as u32;
    '__lbl_register_success: {
        '__lbl_err_vdev_create: {
            '__lbl_err_peer_create: {
                '__lbl_err_psoc_delete: {
                    '__lbl_err_vdev_delete: {
                        '__lbl_err_peer_delete: {
                            status = (0 as u32);
                            qdf_mutex_create((((&raw mut (crypto_lock))) as *mut qdf_lock_s), ((b"__wlan_crypto_init\0".as_ptr()) as *const u8), (887 as i32));
                            status = ((register_psoc_create_handler()) as u32);
                            if (((0 as u32)) != (status)) {
                                qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc creation failure\0".as_ptr()) as *const u8), ((b"__wlan_crypto_init\0".as_ptr()) as *const u8));
                                return status;
                            }
                            status = wlan_objmgr_register_vdev_create_handler((((14 as i32)) as u32), Some(wlan_crypto_vdev_obj_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                            if ((status) != ((0 as u32))) {
                                break '__lbl_err_vdev_create;
                            }
                            status = wlan_objmgr_register_peer_create_handler((((14 as i32)) as u32), Some(wlan_crypto_peer_obj_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                            if ((status) != ((0 as u32))) {
                                break '__lbl_err_peer_create;
                            }
                            status = ((register_psoc_destroy_handler()) as u32);
                            if (((0 as u32)) != (status)) {
                                qdf_trace_msg((((28 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc destroy failure\0".as_ptr()) as *const u8), ((b"__wlan_crypto_init\0".as_ptr()) as *const u8));
                                break '__lbl_err_psoc_delete;
                            }
                            status = wlan_objmgr_register_vdev_destroy_handler((((14 as i32)) as u32), Some(wlan_crypto_vdev_obj_destroy_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                            if ((status) != ((0 as u32))) {
                                break '__lbl_err_vdev_delete;
                            }
                            status = wlan_objmgr_register_peer_destroy_handler((((14 as i32)) as u32), Some(wlan_crypto_peer_obj_destroy_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                            if ((status) != ((0 as u32))) {
                                break '__lbl_err_peer_delete;
                            }
                            break '__lbl_register_success;
                        } // label: err_peer_delete
                        wlan_objmgr_unregister_vdev_destroy_handler((((14 as i32)) as u32), Some(wlan_crypto_vdev_obj_destroy_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                    } // label: err_vdev_delete
                    unregister_psoc_destroy_handler();
                } // label: err_psoc_delete
                wlan_objmgr_unregister_peer_create_handler((((14 as i32)) as u32), Some(wlan_crypto_peer_obj_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            } // label: err_peer_create
            wlan_objmgr_unregister_vdev_create_handler((((14 as i32)) as u32), Some(wlan_crypto_vdev_obj_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        } // label: err_vdev_create
        unregister_psoc_create_handler();
    } // label: register_success
    return status;
    0 as u32
}

// source line 943
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __wlan_crypto_deinit() -> u32 {
    if ((unregister_psoc_create_handler()) != ((0 as i32))) {
        return (((16 as i32)) as u32);
    }
    if ((wlan_objmgr_unregister_vdev_create_handler((((14 as i32)) as u32), Some(wlan_crypto_vdev_obj_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) != ((0 as u32))) {
        return (((16 as i32)) as u32);
    }
    if ((wlan_objmgr_unregister_peer_create_handler((((14 as i32)) as u32), Some(wlan_crypto_peer_obj_create_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) != ((0 as u32))) {
        return (((16 as i32)) as u32);
    }
    if ((wlan_objmgr_unregister_vdev_destroy_handler((((14 as i32)) as u32), Some(wlan_crypto_vdev_obj_destroy_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) != ((0 as u32))) {
        return (((16 as i32)) as u32);
    }
    if ((wlan_objmgr_unregister_peer_destroy_handler((((14 as i32)) as u32), Some(wlan_crypto_peer_obj_destroy_handler), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) != ((0 as u32))) {
        return (((16 as i32)) as u32);
    }
    if ((unregister_psoc_destroy_handler()) != ((0 as i32))) {
        return (((16 as i32)) as u32);
    }
    qdf_mutex_destroy((((&raw mut (crypto_lock))) as *mut qdf_lock_s));
    return (0 as u32);
}

