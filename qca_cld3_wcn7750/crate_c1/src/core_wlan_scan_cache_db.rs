// ===========================================================================
// LAYER 1: Module Core Logic — wlan_scan_cache_db
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/scan/core/src/wlan_scan_cache_db.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 63
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scm_get_rnr_channel_db(mut psoc: *mut wlan_objmgr_psoc) -> *mut channel_list_db {
    let mut scan_obj: *mut wlan_scan_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_scan_obj);
    scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"scm_get_rnr_channel_db\0".as_ptr()) as *const u8), (((67 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut channel_list_db);
    }
    return (((&raw mut (*(scan_obj)).rnr_channel_db)) as *mut channel_list_db);
}

// source line 75
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scm_get_chan_meta(mut psoc: *mut wlan_objmgr_psoc, mut chan_freq: u32) -> *mut meta_rnr_channel {
    let mut i: i32 = 0 as i32;
    let mut rnr_channel_db: *mut channel_list_db = (core::ptr::null_mut::<core::ffi::c_void>() as *mut channel_list_db);
    if (((((!(!(psoc).is_null()))) || ((!((chan_freq) != 0))))) || ((!(wlan_reg_is_6ghz_chan_freq(((chan_freq) as u16)))))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut meta_rnr_channel);
    }
    rnr_channel_db = scm_get_rnr_channel_db(psoc);
    if (!(!(rnr_channel_db).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut meta_rnr_channel);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((60 as u64)))) { break '__kf_loop_1; }
            if ((((*((((&raw mut (*(rnr_channel_db)).channel)) as *mut meta_rnr_channel)).wrapping_offset((i) as isize))).chan_freq) == (chan_freq)) {
                return (((((((&raw mut (*(rnr_channel_db)).channel)) as *mut meta_rnr_channel)).wrapping_offset((i) as isize))) as *mut meta_rnr_channel);
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut meta_rnr_channel);
}

// source line 95
unsafe extern "C" fn scm_is_rnr_present(mut chan: *mut meta_rnr_channel, mut bssid: *mut qdf_mac_addr, mut short_ssid: u32) -> bool {
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut rnr_node: *mut scan_rnr_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_rnr_node);
    let mut status: u32 = 0 as u32;
    if (((!(!(chan).is_null()))) || ((((qdf_list_empty((((&raw mut (*(chan)).rnr_list)) as *mut qdf_list_s))) as i32)) != 0)) {
        return ((0 as i32)) != 0;
    }
    qdf_list_peek_front((((&raw mut (*(chan)).rnr_list)) as *mut qdf_list_s), (((&raw mut (cur_node))) as *mut *mut list_head));
    '__kf_loop_1: while !(cur_node).is_null() {
        rnr_node = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut scan_rnr_node) };
        if (((((qdf_is_macaddr_equal((((((&raw mut ((*(rnr_node)).entry).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr), ((bssid) as *const qdf_mac_addr))) as i32)) != 0) && (((((*(rnr_node)).entry).short_ssid) == (short_ssid)))) {
            return ((1 as i32)) != 0;
        }
        status = qdf_list_peek_next((((&raw mut (*(chan)).rnr_list)) as *mut qdf_list_s), cur_node, (((&raw mut (next_node))) as *mut *mut list_head));
        if (((0 as u32)) != (status)) {
            break '__kf_loop_1;
        }
        cur_node = next_node;
        next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    }
    return ((0 as i32)) != 0;
}

// source line 126
unsafe extern "C" fn scm_add_rnr_channel_db(mut pdev: *mut wlan_objmgr_pdev, mut entry: *mut scan_cache_entry) {
    let mut chan_freq: u32 = 0 as u32;
    let mut is_6g_bss: u8 = 0 as u8;
    let mut i: u8 = 0 as u8;
    let mut cc: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut channel: *mut meta_rnr_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut meta_rnr_channel);
    let mut rnr_bss: *mut rnr_bss_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rnr_bss_info);
    let mut rnr_node: *mut scan_rnr_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_rnr_node);
    let mut cc_ie: *mut wlan_country_ie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_country_ie);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut scan_obj: *mut wlan_scan_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_scan_obj);
    '__lbl_rel_lock: {
        psoc = wlan_pdev_get_psoc(pdev);
        if (!(!(psoc).is_null())) {
            return;
        }
        scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"scm_add_rnr_channel_db\0".as_ptr()) as *const u8), (((143 as i32)) as u32));
        if (!(!(scan_obj).is_null())) {
            return;
        }
        chan_freq = ((*(entry)).channel).chan_freq;
        is_6g_bss = ((wlan_reg_is_6ghz_chan_freq(((chan_freq) as u16))) as u8);
        if (!((((((is_6g_bss) as i32)) != 0) || (!(((*(entry)).ie_list).rnrie).is_null())))) {
            return;
        }
        __qdf_trace_noop((((21 as i32)) as u32), ((b"BSS freq %d BSSID: %pM\0".as_ptr()) as *const u8), chan_freq, (((&raw mut ((*(entry)).bssid).bytes)) as *mut u8));
        if (is_6g_bss) != 0 {
            qdf_mutex_acquire((((&raw mut ((*(scan_obj)).rnr_channel_db).rnr_db_lock)) as *mut qdf_lock_s));
            channel = scm_get_chan_meta(psoc, chan_freq);
            if (!(!(channel).is_null())) {
                __qdf_trace_noop((((21 as i32)) as u32), ((b"Failed to get chan Meta freq %d\0".as_ptr()) as *const u8), chan_freq);
                qdf_mutex_release((((&raw mut ((*(scan_obj)).rnr_channel_db).rnr_db_lock)) as *mut qdf_lock_s));
                return;
            }
            { let __lp = ((&raw mut (*(channel)).bss_beacon_probe_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            (*(channel)).beacon_probe_last_time_found = (*(entry)).scan_entry_time;
            qdf_mutex_release((((&raw mut ((*(scan_obj)).rnr_channel_db).rnr_db_lock)) as *mut qdf_lock_s));
        }
        if (!(!(((*(entry)).ie_list).rnrie).is_null())) {
            return;
        }
        cc_ie = util_scan_entry_country(entry);
        if ((!(cc_ie).is_null()) && ((((core::ptr::read_unaligned(((&raw mut (*(cc_ie)).len)) as *const u8)) as i32)) != 0)) {
            cc = (((&raw mut (*(cc_ie)).cc)) as *mut u8);
        } else {
            cc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        }
        qdf_mutex_acquire((((&raw mut ((*(scan_obj)).rnr_channel_db).rnr_db_lock)) as *mut qdf_lock_s));
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((33 as i32)))) { break '__kf_loop_1; }
                rnr_bss = (((((((&raw mut ((*(entry)).rnr).bss_info)) as *mut rnr_bss_info)).wrapping_offset((i) as isize))) as *mut rnr_bss_info);
                if (!(((*(rnr_bss)).channel_number) != 0)) {
                    continue '__kf_loop_1;
                }
                chan_freq = wlan_reg_chan_opclass_to_freq_prefer_global(pdev, ((cc) as *const u8), (((*(rnr_bss)).channel_number) as u8), (((*(rnr_bss)).operating_class) as u8));
                if (!((chan_freq) != 0)) {
                    __qdf_trace_noop_ret((((21 as i32)) as u32), ((b"Invalid op_class %d\0".as_ptr()) as *const u8), (*(rnr_bss)).operating_class);
                }
                channel = scm_get_chan_meta(psoc, chan_freq);
                if (!(!(channel).is_null())) {
                    __qdf_trace_noop((((21 as i32)) as u32), ((b"Failed to get chan Meta freq %d\0".as_ptr()) as *const u8), chan_freq);
                    continue '__kf_loop_1;
                }
                { let __lp = ((&raw mut (*(channel)).bss_beacon_probe_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                if (((((((((*(rnr_bss)).bss_params) as i32)) >> (((2 as i32)) as u32))) & ((3 as i32)))) == ((1 as i32))) {
                    __qdf_trace_noop((((21 as i32)) as u32), ((b"skip nontx freq %d: %pM short ssid %x\0".as_ptr()) as *const u8), chan_freq, (((&raw mut ((*(rnr_bss)).bssid).bytes)) as *mut u8), (*(rnr_bss)).short_ssid);
                    continue '__kf_loop_1;
                }
                if ((qdf_list_size((((&raw mut (*(channel)).rnr_list)) as *mut qdf_list_s))) >= ((((15 as i32)) as u32))) {
                    __qdf_trace_noop((((21 as i32)) as u32), ((b"List is full\0".as_ptr()) as *const u8));
                    break '__lbl_rel_lock;
                }
                if scm_is_rnr_present(channel, (((&raw mut (*(rnr_bss)).bssid)) as *mut qdf_mac_addr), (*(rnr_bss)).short_ssid) {
                    __qdf_trace_noop((((21 as i32)) as u32), ((b"skip dup freq %d: %pM short ssid %x\0".as_ptr()) as *const u8), chan_freq, (((&raw mut ((*(rnr_bss)).bssid).bytes)) as *mut u8), (*(rnr_bss)).short_ssid);
                    continue '__kf_loop_1;
                }
                rnr_node = ((__qdf_mem_malloc((40u64), ((b"scm_add_rnr_channel_db\0".as_ptr()) as *const u8), (((227 as i32)) as u32))) as *mut scan_rnr_node);
                if (!(!(rnr_node).is_null())) {
                    break '__lbl_rel_lock;
                }
                ((*(rnr_node)).entry).timestamp = (*(entry)).scan_entry_time;
                if (!(qdf_is_macaddr_zero((((((&raw mut (*(rnr_bss)).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)))) {
                    qdf_mem_copy((((((&raw mut ((*(rnr_node)).entry).bssid)) as *mut qdf_mac_addr)) as *mut core::ffi::c_void), (((((&raw mut (*(rnr_bss)).bssid)) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (((6 as i32)) as u32));
                }
                if ((*(rnr_bss)).short_ssid) != 0 {
                    ((*(rnr_node)).entry).short_ssid = (*(rnr_bss)).short_ssid;
                }
                if ((*(rnr_bss)).bss_params) != 0 {
                    ((*(rnr_node)).entry).bss_params = (*(rnr_bss)).bss_params;
                }
                __qdf_trace_noop((((21 as i32)) as u32), ((b"Add freq %d: %pM short ssid %x\0".as_ptr()) as *const u8), chan_freq, (((&raw mut ((*(rnr_bss)).bssid).bytes)) as *mut u8), (*(rnr_bss)).short_ssid);
                qdf_list_insert_back((((&raw mut (*(channel)).rnr_list)) as *mut qdf_list_s), (((&raw mut (*(rnr_node)).node)) as *mut list_head));
            }
        }
    } // label: rel_lock
    qdf_mutex_release((((&raw mut ((*(scan_obj)).rnr_channel_db).rnr_db_lock)) as *mut qdf_lock_s));
}

// source line 251
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scm_filter_rnr_flag_pno(mut vdev: *mut wlan_objmgr_vdev, mut short_ssid: u32, mut pno_chan_list: *mut chan_list) {
    let mut i: u8 = 0 as u8;
    let mut freq: u32 = 0 as u32;
    let mut chan: *mut meta_rnr_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut meta_rnr_channel);
    let mut rnr_node: *mut scan_rnr_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_rnr_node);
    let mut scan_mode: u32 = 0 as u32;
    let mut scan_obj: *mut wlan_scan_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_scan_obj);
    let mut psoc: *mut wlan_objmgr_psoc = wlan_vdev_get_psoc(vdev);
    if (!(!(psoc).is_null())) {
        return;
    }
    scan_obj = wlan_vdev_get_scan_obj(vdev);
    if (!(!(scan_obj).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scan_obj is NULL\0".as_ptr()) as *const u8), ((b"scm_filter_rnr_flag_pno\0".as_ptr()) as *const u8));
        return;
    }
    scan_mode = ((*(scan_obj)).scan_def).scan_mode_6g;
    if ((((((scan_mode) == ((0 as u32)))) || (((scan_mode) == ((((2 as i32)) as u32)))))) || (((scan_mode) == ((((5 as i32)) as u32))))) {
        return;
    }
    qdf_mutex_acquire((((&raw mut ((*(scan_obj)).rnr_channel_db).rnr_db_lock)) as *mut qdf_lock_s));
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(pno_chan_list)).num_chan) as i32)))) { break '__kf_loop_1; }
            freq = ((*((((&raw mut (*(pno_chan_list)).chan)) as *mut chan_info)).wrapping_offset((i) as isize))).freq;
            chan = scm_get_chan_meta(psoc, freq);
            if (((!(!(chan).is_null()))) || ((((qdf_list_empty((((&raw mut (*(chan)).rnr_list)) as *mut qdf_list_s))) as i32)) != 0)) {
                continue '__kf_loop_1;
            }
            {
                rnr_node = { {
}
((((((((*((((&raw mut (*((((&raw mut (*(chan)).rnr_list)) as *mut qdf_list_s))).anchor)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut scan_rnr_node) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut scan_rnr_node = { {
}
(((((((((*(rnr_node)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut scan_rnr_node) }; rnr_node = __v; __v }; }
                    if !((!((list_is_head((((((&raw mut (*(rnr_node)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*((((&raw mut (*(chan)).rnr_list)) as *mut qdf_list_s))).anchor)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                    if (!(!(rnr_node).is_null())) {
                        continue '__kf_loop_2;
                    }
                    if (((*(rnr_node)).entry).short_ssid) != 0 {
                        if ((((*(rnr_node)).entry).short_ssid) == (short_ssid)) {
                            { let __lp = ((&raw mut ((*((((&raw mut (*(pno_chan_list)).chan)) as *mut chan_info)).wrapping_offset((i) as isize))).flags)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((1 as i32)))) as u32))); *__lp = __nv; __nv };
                            break '__kf_loop_2;
                        }
                    }
                }
            }
        }
    }
    qdf_mutex_release((((&raw mut ((*(scan_obj)).rnr_channel_db).rnr_db_lock)) as *mut qdf_lock_s));
}

// source line 323
unsafe extern "C" fn scm_del_scan_node(mut list: *mut qdf_list_s, mut scan_node: *mut scan_cache_node) {
    let mut status: u32 = qdf_list_remove_node(list, (((&raw mut (*(scan_node)).node)) as *mut list_head));
    if (((0 as u32)) == (status)) {
        util_scan_free_cache_entry((*(scan_node)).entry);
        __qdf_mem_free(((scan_node) as *mut core::ffi::c_void));
    }
}

// source line 345
unsafe extern "C" fn scm_del_scan_node_from_db(mut scan_db: *mut scan_dbs, mut scan_node: *mut scan_cache_node) -> u32 {
    let mut status: u32 = (0 as u32);
    let mut hash_idx: u8 = 0 as u8;
    if (!(!(scan_node).is_null())) {
        return (((4 as i32)) as u32);
    }
    hash_idx = (({ let __a: i32 = (((*((((((&raw mut ((*((*(scan_node)).entry)).bssid).bytes)) as *mut u8)) as *const u8)).wrapping_offset(((5 as i32)) as isize))) as i32); let __b: i32 = (64 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as u8);
    scm_del_scan_node((((((((&raw mut (*(scan_db)).scan_hash_tbl)) as *mut qdf_list_s)).wrapping_offset((hash_idx) as isize))) as *mut qdf_list_s), scan_node);
    { let __lp = ((&raw mut (*(scan_db)).num_entries)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    return status;
}

// source line 367
unsafe extern "C" fn scm_scan_entry_get_ref(mut scan_node: *mut scan_cache_node) {
    if (!(!(scan_node).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scan_node is NULL\0".as_ptr()) as *const u8), ((b"scm_scan_entry_get_ref\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return;
    }
    qdf_atomic_inc((((&raw mut (*(scan_node)).ref_cnt)) as *mut atomic_t));
}

// source line 386
unsafe extern "C" fn scm_scan_entry_put_ref(mut scan_db: *mut scan_dbs, mut scan_node: *mut scan_cache_node, mut lock_needed: bool) {
    if (!(!(scan_node).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scan_node is NULL\0".as_ptr()) as *const u8), ((b"scm_scan_entry_put_ref\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return;
    }
    if lock_needed {
        qdf_spin_lock_bh((((&raw mut (*(scan_db)).scan_db_lock)) as *mut qdf_spinlock), ((b"scm_scan_entry_put_ref\0".as_ptr()) as *const u8));
    }
    if (!((qdf_atomic_read((((&raw mut (*(scan_node)).ref_cnt)) as *mut atomic_t))) != 0)) {
        if lock_needed {
            qdf_spin_unlock_bh((((&raw mut (*(scan_db)).scan_db_lock)) as *mut qdf_spinlock));
        }
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scan_node ref cnt is 0\0".as_ptr()) as *const u8), ((b"scm_scan_entry_put_ref\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return;
    }
    if (qdf_atomic_dec_and_test((((&raw mut (*(scan_node)).ref_cnt)) as *mut atomic_t))) != 0 {
        scm_del_scan_node_from_db(scan_db, scan_node);
    }
    if lock_needed {
        qdf_spin_unlock_bh((((&raw mut (*(scan_db)).scan_db_lock)) as *mut qdf_spinlock));
    }
}

// source line 425
unsafe extern "C" fn scm_scan_entry_del(mut scan_db: *mut scan_dbs, mut scan_node: *mut scan_cache_node) {
    if (!(!(scan_node).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scan node is NULL\0".as_ptr()) as *const u8), ((b"scm_scan_entry_del\0".as_ptr()) as *const u8));
        {
            {
            }
        }
        return;
    }
    if (((*(scan_node)).cookie) != ((((306772034 as i32)) as u32))) {
        __qdf_trace_noop((((21 as i32)) as u32), ((b"node is already deleted\0".as_ptr()) as *const u8));
        return;
    }
    if (!((qdf_atomic_read((((&raw mut (*(scan_node)).ref_cnt)) as *mut atomic_t))) != 0)) {
        __qdf_trace_noop((((21 as i32)) as u32), ((b"node is already deleted ref 0\0".as_ptr()) as *const u8));
        return;
    }
    (*(scan_node)).cookie = (0 as u32);
    scm_scan_entry_put_ref(scan_db, scan_node, ((0 as i32)) != 0);
}

// source line 458
unsafe extern "C" fn scm_add_scan_node(mut scan_db: *mut scan_dbs, mut scan_node: *mut scan_cache_node, mut dup_node: *mut scan_cache_node) {
    let mut hash_idx: u8 = (({ let __a: i32 = (((*((((((&raw mut ((*((*(scan_node)).entry)).bssid).bytes)) as *mut u8)) as *const u8)).wrapping_offset(((5 as i32)) as isize))) as i32); let __b: i32 = (64 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as u8);
    qdf_atomic_init((((&raw mut (*(scan_node)).ref_cnt)) as *mut atomic_t));
    (*(scan_node)).cookie = (((306772034 as i32)) as u32);
    scm_scan_entry_get_ref(scan_node);
    if (!(!(dup_node).is_null())) {
        qdf_list_insert_back((((((((&raw mut (*(scan_db)).scan_hash_tbl)) as *mut qdf_list_s)).wrapping_offset((hash_idx) as isize))) as *mut qdf_list_s), (((&raw mut (*(scan_node)).node)) as *mut list_head));
    } else {
        qdf_list_insert_before((((((((&raw mut (*(scan_db)).scan_hash_tbl)) as *mut qdf_list_s)).wrapping_offset((hash_idx) as isize))) as *mut qdf_list_s), (((&raw mut (*(scan_node)).node)) as *mut list_head), (((&raw mut (*(dup_node)).node)) as *mut list_head));
    }
    { let __lp = ((&raw mut (*(scan_db)).num_entries)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
}

// source line 494
unsafe extern "C" fn scm_get_next_valid_node(mut list: *mut qdf_list_s, mut cur_node: *mut list_head) -> *mut list_head {
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut temp_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut scan_node: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    if !(cur_node).is_null() {
        qdf_list_peek_next(list, cur_node, (((&raw mut (next_node))) as *mut *mut list_head));
    } else {
        qdf_list_peek_front(list, (((&raw mut (next_node))) as *mut *mut list_head));
    }
    '__kf_loop_1: while !(next_node).is_null() {
        scan_node = { {
}
(((((((next_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut scan_cache_node) };
        if (((*(scan_node)).cookie) == ((((306772034 as i32)) as u32))) {
            return next_node;
        }
        qdf_list_peek_next(list, next_node, (((&raw mut (temp_node))) as *mut *mut list_head));
        next_node = temp_node;
        temp_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    }
    return next_node;
}

// source line 536
unsafe extern "C" fn scm_get_next_node(mut scan_db: *mut scan_dbs, mut list: *mut qdf_list_s, mut cur_node: *mut scan_cache_node) -> *mut scan_cache_node {
    let mut next_node: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    let mut next_list: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    qdf_spin_lock_bh((((&raw mut (*(scan_db)).scan_db_lock)) as *mut qdf_spinlock), ((b"scm_get_next_node\0".as_ptr()) as *const u8));
    if !(cur_node).is_null() {
        next_list = scm_get_next_valid_node(list, (((&raw mut (*(cur_node)).node)) as *mut list_head));
        scm_scan_entry_put_ref(scan_db, cur_node, ((0 as i32)) != 0);
    } else {
        next_list = scm_get_next_valid_node(list, (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head));
    }
    if !(next_list).is_null() {
        next_node = { {
}
(((((((next_list) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut scan_cache_node) };
        scm_scan_entry_get_ref(next_node);
    }
    qdf_spin_unlock_bh((((&raw mut (*(scan_db)).scan_db_lock)) as *mut qdf_spinlock));
    return next_node;
}

// source line 570
unsafe extern "C" fn scm_check_and_age_out(mut scan_db: *mut scan_dbs, mut node: *mut scan_cache_node, mut scan_aging_time: u64) {
    if ((util_scan_entry_age((*(node)).entry)) >= (scan_aging_time)) {
        __qdf_trace_noop((((21 as i32)) as u32), ((b"Aging out BSSID: %pM with age %lu ms\0".as_ptr()) as *const u8), (((&raw mut ((*((*(node)).entry)).bssid).bytes)) as *mut u8), util_scan_entry_age((*(node)).entry));
        qdf_spin_lock_bh((((&raw mut (*(scan_db)).scan_db_lock)) as *mut qdf_spinlock), ((b"scm_check_and_age_out\0".as_ptr()) as *const u8));
        scm_scan_entry_del(scan_db, node);
        qdf_spin_unlock_bh((((&raw mut (*(scan_db)).scan_db_lock)) as *mut qdf_spinlock));
    }
}

// source line 585
unsafe extern "C" fn scm_bss_is_connected(mut entry: *mut scan_cache_entry) -> bool {
    if ((((*(entry)).mlme_info).assoc_state) == ((((2 as i32)) as u32))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 599
unsafe extern "C" fn scm_get_conn_node(mut scan_db: *mut scan_dbs) -> *mut scan_cache_node {
    let mut i: i32 = 0 as i32;
    let mut cur_node: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    let mut next_node: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((64 as i32)))) { break '__kf_loop_1; }
            cur_node = scm_get_next_node(scan_db, (((((((&raw mut (*(scan_db)).scan_hash_tbl)) as *mut qdf_list_s)).wrapping_offset((i) as isize))) as *mut qdf_list_s), (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node));
            '__kf_loop_2: while !(cur_node).is_null() {
                if scm_bss_is_connected((*(cur_node)).entry) {
                    return cur_node;
                }
                next_node = scm_get_next_node(scan_db, (((((((&raw mut (*(scan_db)).scan_hash_tbl)) as *mut qdf_list_s)).wrapping_offset((i) as isize))) as *mut qdf_list_s), cur_node);
                cur_node = next_node;
                next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
}

// source line 622
unsafe extern "C" fn scm_bss_is_nontx_of_conn_bss(mut conn_node: *mut scan_cache_node, mut cur_node: *mut scan_cache_node) -> bool {
    if (((((((*((*(cur_node)).entry)).mbssid_info).profile_num) as i32)) != 0) && ((!((memcmp((((((&raw mut ((*((*(conn_node)).entry)).mbssid_info).trans_bssid)) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut ((*((*(cur_node)).entry)).mbssid_info).trans_bssid)) as *mut u8)) as *const core::ffi::c_void), (((6 as i32)) as u64))) != 0)))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 634
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scm_age_out_entries(mut psoc: *mut wlan_objmgr_psoc, mut scan_db: *mut scan_dbs) {
    let mut i: i32 = 0 as i32;
    let mut cur_node: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    let mut next_node: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    let mut conn_node: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    let mut def_param: *mut scan_default_params = wlan_scan_psoc_get_def_params(psoc);
    if (!(!(def_param).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wlan_scan_psoc_get_def_params failed\0".as_ptr()) as *const u8), ((b"scm_age_out_entries\0".as_ptr()) as *const u8));
        return;
    }
    conn_node = scm_get_conn_node(scan_db);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((64 as i32)))) { break '__kf_loop_1; }
            cur_node = scm_get_next_node(scan_db, (((((((&raw mut (*(scan_db)).scan_hash_tbl)) as *mut qdf_list_s)).wrapping_offset((i) as isize))) as *mut qdf_list_s), (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node));
            '__kf_loop_2: while !(cur_node).is_null() {
                if (((!(!(conn_node).is_null()))) || ((((!(scm_bss_is_connected((*(cur_node)).entry)))) && ((!(scm_bss_is_nontx_of_conn_bss(conn_node, cur_node))))))) {
                    scm_check_and_age_out(scan_db, cur_node, (*(def_param)).scan_cache_aging_time);
                }
                next_node = scm_get_next_node(scan_db, (((((((&raw mut (*(scan_db)).scan_hash_tbl)) as *mut qdf_list_s)).wrapping_offset((i) as isize))) as *mut qdf_list_s), cur_node);
                cur_node = next_node;
                next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
            }
        }
    }
    if !(conn_node).is_null() {
        scm_scan_entry_put_ref(scan_db, conn_node, ((1 as i32)) != 0);
    }
}

// source line 682
unsafe extern "C" fn scm_flush_oldest_entry(mut scan_db: *mut scan_dbs) -> u32 {
    let mut i: i32 = 0 as i32;
    let mut oldest_node: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    let mut cur_node: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((64 as i32)))) { break '__kf_loop_1; }
            cur_node = scm_get_next_node(scan_db, (((((((&raw mut (*(scan_db)).scan_hash_tbl)) as *mut qdf_list_s)).wrapping_offset((i) as isize))) as *mut qdf_list_s), (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node));
            '__kf_loop_2: while !(cur_node).is_null() {
                if (((!(!(oldest_node).is_null()))) || (((util_scan_entry_age((*(oldest_node)).entry)) < (util_scan_entry_age((*(cur_node)).entry))))) {
                    if !(oldest_node).is_null() {
                        scm_scan_entry_put_ref(scan_db, oldest_node, ((1 as i32)) != 0);
                    }
                    qdf_spin_lock_bh((((&raw mut (*(scan_db)).scan_db_lock)) as *mut qdf_spinlock), ((b"scm_flush_oldest_entry\0".as_ptr()) as *const u8));
                    oldest_node = cur_node;
                    scm_scan_entry_get_ref(oldest_node);
                    qdf_spin_unlock_bh((((&raw mut (*(scan_db)).scan_db_lock)) as *mut qdf_spinlock));
                }
                cur_node = scm_get_next_node(scan_db, (((((((&raw mut (*(scan_db)).scan_hash_tbl)) as *mut qdf_list_s)).wrapping_offset((i) as isize))) as *mut qdf_list_s), cur_node);
            }
        }
    }
    if !(oldest_node).is_null() {
        __qdf_trace_noop((((21 as i32)) as u32), ((b"Flush oldest BSSID: %pM with age %lu ms\0".as_ptr()) as *const u8), (((&raw mut ((*((*(oldest_node)).entry)).bssid).bytes)) as *mut u8), util_scan_entry_age((*(oldest_node)).entry));
        qdf_spin_lock_bh((((&raw mut (*(scan_db)).scan_db_lock)) as *mut qdf_spinlock), ((b"scm_flush_oldest_entry\0".as_ptr()) as *const u8));
        scm_scan_entry_del(scan_db, oldest_node);
        scm_scan_entry_put_ref(scan_db, oldest_node, ((0 as i32)) != 0);
        qdf_spin_unlock_bh((((&raw mut (*(scan_db)).scan_db_lock)) as *mut qdf_spinlock));
    }
    return (0 as u32);
}

// source line 738
unsafe extern "C" fn scm_update_alt_wcn_ie(mut from: *mut scan_cache_entry, mut dst: *mut scan_cache_entry) {
    let mut alt_wcn_ie_len: u32 = 0 as u32;
    if (((((*(from)).frm_subtype) as i32)) == ((((*(dst)).frm_subtype) as i32))) {
        return;
    }
    if (((!(!(((*(from)).ie_list).wcn).is_null()))) && ((!(!(((*(dst)).ie_list).wcn).is_null())))) {
        return;
    }
    if (!(!(((*(from)).ie_list).wcn).is_null())) {
        return;
    }
    alt_wcn_ie_len = (((((2 as i32)).wrapping_add((((*(((*(from)).ie_list).wcn).wrapping_offset(((1 as i32)) as isize))) as i32)))) as u32);
    if ((alt_wcn_ie_len) > ((((257 as i32)) as u32))) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid IE len\0".as_ptr()) as *const u8), ((b"scm_update_alt_wcn_ie\0".as_ptr()) as *const u8));
        return;
    }
    if (!(!(((*(dst)).alt_wcn_ie).ptr).is_null())) {
        ((*(dst)).alt_wcn_ie).ptr = ((qdf_mem_malloc_atomic_fl((((257 as i32)) as u64), ((b"scm_update_alt_wcn_ie\0".as_ptr()) as *const u8), (((762 as i32)) as u32))) as *mut u8);
        if (!(!(((*(dst)).alt_wcn_ie).ptr).is_null())) {
            qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to allocate memory\0".as_ptr()) as *const u8), ((b"scm_update_alt_wcn_ie\0".as_ptr()) as *const u8));
            return;
        }
    }
    qdf_mem_copy(((((*(dst)).alt_wcn_ie).ptr) as *mut core::ffi::c_void), ((((*(from)).ie_list).wcn) as *const core::ffi::c_void), alt_wcn_ie_len);
    ((*(dst)).alt_wcn_ie).len = alt_wcn_ie_len;
}

// source line 781
#[inline(always)]
unsafe extern "C" fn scm_update_mlme_info(mut src: *mut scan_cache_entry, mut dest: *mut scan_cache_entry) {
    qdf_mem_copy((((((&raw mut (*(dest)).mlme_info)) as *mut mlme_info)) as *mut core::ffi::c_void), (((((&raw mut (*(src)).mlme_info)) as *mut mlme_info)) as *const core::ffi::c_void), (((32u64)) as u32));
}

// source line 802
unsafe extern "C" fn scm_copy_info_from_dup_entry(mut pdev: *mut wlan_objmgr_pdev, mut scan_obj: *mut wlan_scan_obj, mut scan_db: *mut scan_dbs, mut scan_params: *mut scan_cache_entry, mut scan_node: *mut scan_cache_node) {
    let mut scan_entry: *mut scan_cache_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_entry);
    let mut time_gap: u64 = 0 as u64;
    scan_entry = (*(scan_node)).entry;
    if (((((((*(scan_params)).frm_subtype) as i32)) == ((80 as i32)))) && (((((*(scan_entry)).is_hidden_ssid) as i32)) != 0)) {
        (*(scan_params)).is_hidden_ssid = ((1 as i32)) != 0;
    }
    if ((((((((*(scan_entry)).is_hidden_ssid) as i32)) != 0) && ((((((*(scan_params)).frm_subtype) as i32)) == ((128 as i32)))))) && ((!(util_scan_is_null_ssid((((&raw mut (*(scan_params)).ssid)) as *mut wlan_ssid)))))) {
        if (((*(scan_obj)).cb).unlink_bss).is_some() {
            __qdf_trace_noop((((21 as i32)) as u32), ((b"Hidden AP %pM switch to non-hidden SSID, So unlink the entry\0".as_ptr()) as *const u8), (((&raw mut ((*(scan_entry)).bssid).bytes)) as *mut u8));
            ((((*(scan_obj)).cb).unlink_bss).unwrap_unchecked())(pdev, scan_entry);
        }
    }
    if (((((util_scan_is_null_ssid((((&raw mut (*(scan_params)).ssid)) as *mut wlan_ssid))) as i32)) != 0) && ((((((*(scan_entry)).ssid).length) as i32)) != 0)) {
        time_gap = ((qdf_mc_timer_get_system_time()).wrapping_sub((*(scan_entry)).hidden_ssid_timestamp));
        if ((time_gap) <= ((((4294967295 as u32)) as u64))) {
            (*(scan_params)).hidden_ssid_timestamp = (*(scan_entry)).hidden_ssid_timestamp;
            ((*(scan_params)).ssid).length = ((*(scan_entry)).ssid).length;
            qdf_mem_copy((((((&raw mut ((*(scan_params)).ssid).ssid)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*(scan_entry)).ssid).ssid)) as *mut u8)) as *const core::ffi::c_void), ((((*(scan_entry)).ssid).length) as u32));
        }
    }
    time_gap = (((*(scan_params)).scan_entry_time).wrapping_sub((*(scan_entry)).rssi_timestamp));
    if (((((((((((((((((((*(scan_params)).frm_subtype) as i32)) == ((128 as i32)))) || ((((((*(scan_params)).frm_subtype) as i32)) == ((80 as i32)))))) && ((!(!(util_scan_entry_htinfo(scan_params)).is_null()))))) && ((!(!(util_scan_entry_ds_param(scan_params)).is_null()))))) && ((!(!(util_scan_entry_vhtop(scan_params)).is_null()))))) && ((!(!(util_scan_entry_heop(scan_params)).is_null()))))) && (((((*(scan_params)).channel).chan_freq) != (((*(scan_entry)).channel).chan_freq))))) && ((((((((*(scan_params)).rssi_raw) as i32)) < (((80 as i32)).wrapping_neg()))) || (((((time_gap) < ((((5000 as i32)) as u64)))) && ((((((((*(scan_params)).rssi_raw) as i32)).wrapping_add((40 as i32)))) < ((((*(scan_entry)).rssi_raw) as i32))))))))) {
        ((*(scan_params)).channel).chan_freq = ((*(scan_entry)).channel).chan_freq;
        (*(scan_params)).channel_mismatch = ((1 as i32)) != 0;
    }
    if (*(scan_params)).channel_mismatch {
        (*(scan_params)).snr = (*(scan_entry)).snr;
        (*(scan_params)).avg_snr = (*(scan_entry)).avg_snr;
        (*(scan_params)).rssi_raw = (*(scan_entry)).rssi_raw;
        (*(scan_params)).avg_rssi = (*(scan_entry)).avg_rssi;
        (*(scan_params)).rssi_timestamp = (*(scan_entry)).rssi_timestamp;
    } else {
        if ((time_gap) > ((((5000 as i32)) as u64))) {
            (*(scan_params)).avg_rssi = (((((*(scan_params)).rssi_raw) as i32)).wrapping_mul((128 as i32)));
            (*(scan_params)).avg_snr = (((((((*(scan_params)).snr) as u64)).wrapping_mul((128 as u64)))) as u32);
        } else {
            (*(scan_params)).avg_snr = (*(scan_entry)).avg_snr;
            (*(scan_params)).avg_rssi = (*(scan_entry)).avg_rssi;
            {
                if (((((*(scan_params)).rssi_raw) as i32)) < (((20 as i32)).wrapping_neg())) {
                    (*(scan_params)).avg_rssi = (if (((*(scan_params)).avg_rssi) != ((295 as i32))) { (((((((((*(scan_params)).avg_rssi) << (((3 as i32)) as u32))).wrapping_add((((((*(scan_params)).rssi_raw) as i32)).wrapping_mul((128 as i32)))))).wrapping_sub((*(scan_params)).avg_rssi))) >> (((3 as i32)) as u32)) } else { (((((*(scan_params)).rssi_raw) as i32)).wrapping_mul((128 as i32))) });
                }
            }
            {
                if (((((*(scan_params)).snr) as i32)) > ((0 as i32))) {
                    (*(scan_params)).avg_snr = (((if (((*(scan_params)).avg_snr) != ((((127 as i32)) as u32))) { (((((((((((*(scan_params)).avg_snr) << (((3 as i32)) as u32))) as u64)).wrapping_add((((((*(scan_params)).snr) as u64)).wrapping_mul((128 as u64)))))).wrapping_sub((((*(scan_params)).avg_snr) as u64)))) >> (((3 as i32)) as u32)) } else { (((((*(scan_params)).snr) as u64)).wrapping_mul((128 as u64))) })) as u32);
                }
            }
        }
        (*(scan_params)).rssi_timestamp = (*(scan_params)).scan_entry_time;
    }
    scm_update_alt_wcn_ie(scan_entry, scan_params);
    scm_update_mlme_info(scan_entry, scan_params);
    if (!((scan_cache_entry::__bf_get_is_gen_entry(((scan_params) as *const scan_cache_entry))) != 0)) {
        scan_cache_entry::__bf_set_is_gen_entry(((scan_params) as *mut scan_cache_entry), scan_cache_entry::__bf_get_is_gen_entry(((scan_entry) as *const scan_cache_entry)));
    }
}

// source line 959
unsafe extern "C" fn scm_find_duplicate(mut pdev: *mut wlan_objmgr_pdev, mut scan_obj: *mut wlan_scan_obj, mut scan_db: *mut scan_dbs, mut entry: *mut scan_cache_entry, mut dup_node: *mut *mut scan_cache_node) -> bool {
    let mut hash_idx: u8 = 0 as u8;
    let mut cur_node: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    let mut next_node: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    hash_idx = (({ let __a: i32 = (((*((((((&raw mut ((*(entry)).bssid).bytes)) as *mut u8)) as *const u8)).wrapping_offset(((5 as i32)) as isize))) as i32); let __b: i32 = (64 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as u8);
    cur_node = scm_get_next_node(scan_db, (((((((&raw mut (*(scan_db)).scan_hash_tbl)) as *mut qdf_list_s)).wrapping_offset((hash_idx) as isize))) as *mut qdf_list_s), (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node));
    '__kf_loop_1: while !(cur_node).is_null() {
        if util_is_scan_entry_match(entry, (*(cur_node)).entry) {
            scm_copy_info_from_dup_entry(pdev, scan_obj, scan_db, entry, cur_node);
            (*(dup_node)) = cur_node;
            return ((1 as i32)) != 0;
        }
        next_node = scm_get_next_node(scan_db, (((((((&raw mut (*(scan_db)).scan_hash_tbl)) as *mut qdf_list_s)).wrapping_offset((hash_idx) as isize))) as *mut qdf_list_s), cur_node);
        cur_node = next_node;
        next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    }
    return ((0 as i32)) != 0;
}

// source line 999
unsafe extern "C" fn scm_dump_scan_entry(mut pdev: *mut wlan_objmgr_pdev, mut scan_params: *mut scan_cache_entry) {
    let mut security_type: u8 = 0 as u8;
    let mut log_str: [u8; 101] = { let mut __init: [u8; 101] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut str_len: u32 = (((101 as i32)) as u32);
    let mut pdev_id: u8 = wlan_objmgr_pdev_get_pdev_id(pdev);
    let mut len: u32 = (0 as u32);
    if (pdev_id) != 0 {
        { let __old = len; let __nv = __old.wrapping_add(((scnprintf(((((&raw mut (log_str))) as *mut u8)).wrapping_offset((len) as isize), ((((str_len).wrapping_sub(len))) as u64), ((b"pdev %d \0".as_ptr()) as *const u8), ((pdev_id) as i32))) as u32)); len = __nv; __nv };
    }
    security_type = (*(scan_params)).security_type;
    if (security_type) != 0 {
        { let __old = len; let __nv = __old.wrapping_add(((scnprintf(((((&raw mut (log_str))) as *mut u8)).wrapping_offset((len) as isize), ((((str_len).wrapping_sub(len))) as u64), ((b"%s%s%s%s%s\0".as_ptr()) as *const u8), (if (((((security_type) as i32)) & ((2 as i32)))) != 0 { ((b"[WPA]\0".as_ptr()) as *mut u8) } else { ((b"\0".as_ptr()) as *mut u8) }), (if (((((security_type) as i32)) & ((8 as i32)))) != 0 { ((b"[RSN]\0".as_ptr()) as *mut u8) } else { ((b"\0".as_ptr()) as *mut u8) }), (if (((((security_type) as i32)) & ((4 as i32)))) != 0 { ((b"[WAPI]\0".as_ptr()) as *mut u8) } else { ((b"\0".as_ptr()) as *mut u8) }), (if (((((security_type) as i32)) & ((1 as i32)))) != 0 { ((b"[WEP]\0".as_ptr()) as *mut u8) } else { ((b"\0".as_ptr()) as *mut u8) }), (if (((((security_type) as i32)) & ((16 as i32)))) != 0 { ((b"[RSNO]\0".as_ptr()) as *mut u8) } else { ((b"\0".as_ptr()) as *mut u8) }))) as u32)); len = __nv; __nv };
    }
    if (*(scan_params)).is_hidden_ssid {
        { let __old = len; let __nv = __old.wrapping_add(((scnprintf(((((&raw mut (log_str))) as *mut u8)).wrapping_offset((len) as isize), ((((str_len).wrapping_sub(len))) as u64), ((b"[hidden]\0".as_ptr()) as *const u8))) as u32)); len = __nv; __nv };
    }
    if (*(scan_params)).channel_mismatch {
        { let __old = len; let __nv = __old.wrapping_add(((scnprintf(((((&raw mut (log_str))) as *mut u8)).wrapping_offset((len) as isize), ((((str_len).wrapping_sub(len))) as u64), ((b"[Chan mismatch]\0".as_ptr()) as *const u8))) as u32)); len = __nv; __nv };
    }
    if ((((!(((*(scan_params)).ie_list).csa).is_null()) || (!(((*(scan_params)).ie_list).xcsa).is_null()))) || (!(((*(scan_params)).ie_list).cswrp).is_null())) {
        { let __old = len; let __nv = __old.wrapping_add(((scnprintf(((((&raw mut (log_str))) as *mut u8)).wrapping_offset((len) as isize), ((((str_len).wrapping_sub(len))) as u64), ((b"[CSA IE]\0".as_ptr()) as *const u8))) as u32)); len = __nv; __nv };
    }
    { let __old = len; let __nv = __old.wrapping_add(util_scan_get_ml_info(scan_params, (((&raw mut (log_str))) as *mut u8), str_len, len)); len = __nv; __nv };
    __qdf_trace_noop((((21 as i32)) as u32), ((b"Rcvd %s(%d): %pM \"%.*s\" freq %d rssi %d tsf %u seq %d snr %d phy %d gen %d %s\0".as_ptr()) as *const u8), (if (((((*(scan_params)).frm_subtype) as i32)) == ((80 as i32))) { ((b"prb rsp\0".as_ptr()) as *mut u8) } else { ((b"bcn\0".as_ptr()) as *mut u8) }), ((*(scan_params)).raw_frame).len, (((&raw mut ((*(scan_params)).bssid).bytes)) as *mut u8), ((((*(scan_params)).ssid).length) as i32), (((&raw mut ((*(scan_params)).ssid).ssid)) as *mut u8), ((*(scan_params)).channel).chan_freq, (((*(scan_params)).rssi_raw) as i32), (*(scan_params)).tsf_delta, (((*(scan_params)).seq_num) as i32), (((*(scan_params)).snr) as i32), (*(scan_params)).phy_mode, ((scan_cache_entry::__bf_get_is_gen_entry(((scan_params) as *const scan_cache_entry))) as i32), (((&raw mut (log_str))) as *mut u8));
}

// source line 1068
unsafe extern "C" fn scm_add_update_entry(mut psoc: *mut wlan_objmgr_psoc, mut pdev: *mut wlan_objmgr_pdev, mut scan_params: *mut scan_cache_entry, mut is_gen_entry: bool) -> u32 {
    let mut dup_node: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    let mut scan_node: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    let mut is_dup_found: bool = ((0 as i32)) != 0;
    let mut status: u32 = 0 as u32;
    let mut scan_db: *mut scan_dbs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_dbs);
    let mut scan_obj: *mut wlan_scan_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_scan_obj);
    scan_db = wlan_pdev_get_scan_db(psoc, pdev);
    if (!(!(scan_db).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scan_db is NULL\0".as_ptr()) as *const u8), ((b"scm_add_update_entry\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"scm_add_update_entry\0".as_ptr()) as *const u8), (((1085 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scan_obj is NULL\0".as_ptr()) as *const u8), ((b"scm_add_update_entry\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (((((((*(scan_params)).frm_subtype) as i32)) == ((80 as i32)))) && ((!(!(((*(scan_params)).ie_list).ssid).is_null())))) {
        __qdf_trace_noop((((21 as i32)) as u32), ((b"Probe resp doesn't contain SSID\0".as_ptr()) as *const u8));
    }
    is_dup_found = scm_find_duplicate(pdev, scan_obj, scan_db, scan_params, (((&raw mut (dup_node))) as *mut *mut scan_cache_node));
    if (((!(is_gen_entry))) || ((!(is_dup_found)))) {
        scan_cache_entry::__bf_set_is_gen_entry(((scan_params) as *mut scan_cache_entry), ((is_gen_entry) as u8));
    }
    scm_dump_scan_entry(pdev, scan_params);
    if (((*(scan_obj)).cb).inform_beacon).is_some() {
        ((((*(scan_obj)).cb).inform_beacon).unwrap_unchecked())(pdev, scan_params);
    }
    if (((*(scan_db)).num_entries) >= ((((500 as i32)) as u32))) {
        status = scm_flush_oldest_entry(scan_db);
        if (((0 as u32)) != (status)) {
            if is_dup_found {
                scm_scan_entry_put_ref(scan_db, dup_node, ((1 as i32)) != 0);
            }
            return status;
        }
    }
    scan_node = ((__qdf_mem_malloc((32u64), ((b"scm_add_update_entry\0".as_ptr()) as *const u8), (((1127 as i32)) as u32))) as *mut scan_cache_node);
    if (!(!(scan_node).is_null())) {
        if is_dup_found {
            scm_scan_entry_put_ref(scan_db, dup_node, ((1 as i32)) != 0);
        }
        return (((2 as i32)) as u32);
    }
    (*(scan_node)).entry = scan_params;
    qdf_spin_lock_bh((((&raw mut (*(scan_db)).scan_db_lock)) as *mut qdf_spinlock), ((b"scm_add_update_entry\0".as_ptr()) as *const u8));
    scm_add_scan_node(scan_db, scan_node, dup_node);
    if is_dup_found {
        scm_scan_entry_del(scan_db, dup_node);
        scm_scan_entry_put_ref(scan_db, dup_node, ((0 as i32)) != 0);
    }
    qdf_spin_unlock_bh((((&raw mut (*(scan_db)).scan_db_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 1158
unsafe extern "C" fn scm_is_bss_allowed_for_country(mut psoc: *mut wlan_objmgr_psoc, mut scan_entry: *mut scan_cache_entry) -> bool {
    let mut cc_ie: *mut wlan_country_ie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_country_ie);
    let mut programmed_country: [u8; 3] = core::mem::zeroed::<[u8; 3]>();
    if wlan_reg_is_6ghz_chan_freq(((((*(scan_entry)).channel).chan_freq) as u16)) {
        cc_ie = util_scan_entry_country(scan_entry);
        if (!(!(cc_ie).is_null())) {
            return ((0 as i32)) != 0;
        }
        wlan_reg_read_current_country(psoc, (((&raw mut (programmed_country))) as *mut u8));
        if ((!(cc_ie).is_null()) && ((qdf_mem_cmp((((((&raw mut (*(cc_ie)).cc)) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut (programmed_country))) as *mut u8)) as *const core::ffi::c_void), (((2 as i32)) as u64))) != 0)) {
            if wlan_reg_is_us((((&raw mut (programmed_country))) as *mut u8)) {
                return ((0 as i32)) != 0;
            }
        }
    }
    return ((1 as i32)) != 0;
}

// source line 1198
unsafe extern "C" fn scm_skip_bcn_ch_mismatch_check_by_oui(mut psoc: *mut wlan_objmgr_psoc, mut scan_entry: *mut scan_cache_entry, mut bcn: *mut scan_bcn_probe_event) -> bool {
    let mut attr: action_oui_search_attr = core::mem::zeroed::<action_oui_search_attr>();
    qdf_mem_zero((((((&raw mut (attr))) as *mut action_oui_search_attr)) as *mut core::ffi::c_void), (((32u64)) as u32));
    (attr).ie_data = util_scan_entry_ie_data(scan_entry);
    (attr).ie_length = ((util_scan_entry_ie_len(scan_entry)) as u32);
    if (!(wlan_action_oui_search(psoc, (((&raw mut (attr))) as *mut action_oui_search_attr), (((25 as i32)) as u32)))) {
        return ((0 as i32)) != 0;
    }
    __qdf_trace_noop((((21 as i32)) as u32), ((b"%pM: frame(%d) chan mismatch no-drop by oui, seq %d frame freq %d rx data freq %d RSSI %d\0".as_ptr()) as *const u8), (((&raw mut ((*(scan_entry)).bssid).bytes)) as *mut u8), (*(bcn)).frm_type, (((*(scan_entry)).seq_num) as i32), ((*(scan_entry)).channel).chan_freq, (*((*(bcn)).rx_data)).chan_freq, (((*(scan_entry)).rssi_raw) as i32));
    return ((1 as i32)) != 0;
}

// source line 1231
unsafe extern "C" fn scm_is_p2p_wildcard_ssid(mut scan_entry: *mut scan_cache_entry) -> bool {
    static wildcard_ssid: [u8; 8] = [68u8, 73u8, 82u8, 69u8, 67u8, 84u8, 45u8, 0u8];
    let mut len: u8 = (((7 as u64)) as u8);
    if (!((*(scan_entry)).is_p2p)) {
        return ((0 as i32)) != 0;
    }
    if (((!((qdf_mem_cmp((((((&raw mut ((*(scan_entry)).ssid).ssid)) as *mut u8)) as *const core::ffi::c_void), (((((&raw const (wildcard_ssid))) as *const u8)) as *const core::ffi::c_void), ((len) as u64))) != 0))) && (((((((*(scan_entry)).ssid).length) as i32)) == (((len) as i32))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1246
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __scm_handle_bcn_probe(mut bcn: *mut scan_bcn_probe_event) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut pdev: *mut wlan_objmgr_pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
    let mut scan_entry: *mut scan_cache_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_entry);
    let mut scan_obj: *mut wlan_scan_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_scan_obj);
    let mut scan_list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut status: u32 = 0 as u32;
    let mut list_count: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut scan_node: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    let mut hdr: *mut wlan_frame_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_frame_hdr);
    let mut sec_params: wlan_crypto_params = core::mem::zeroed::<wlan_crypto_params>();
    let mut mbssid_info: *mut scan_mbssid_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_mbssid_info);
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
    '__lbl_free_nbuf: {
        pdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_pdev);
        scan_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
        status = (0 as u32);
        next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
        hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_frame_hdr);
        if (!(!(bcn).is_null())) {
            qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: bcn is NULL\0".as_ptr()) as *const u8), ((b"__scm_handle_bcn_probe\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        if (!(!((*(bcn)).rx_data).is_null())) {
            qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: rx_data is NULL\0".as_ptr()) as *const u8), ((b"__scm_handle_bcn_probe\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_free_nbuf;
        }
        if (!(!((*(bcn)).buf).is_null())) {
            qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: buf is NULL\0".as_ptr()) as *const u8), ((b"__scm_handle_bcn_probe\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_free_nbuf;
        }
        hdr = ((qdf_nbuf_data((*(bcn)).buf)) as *mut wlan_frame_hdr);
        psoc = (*(bcn)).psoc;
        pdev = wlan_objmgr_get_pdev_by_id(psoc, (*((*(bcn)).rx_data)).pdev_id, (((12 as i32)) as u32));
        if (!(!(pdev).is_null())) {
            qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL for pdev %d\0".as_ptr()) as *const u8), ((b"__scm_handle_bcn_probe\0".as_ptr()) as *const u8), (((*((*(bcn)).rx_data)).pdev_id) as i32));
            status = (((4 as i32)) as u32);
            break '__lbl_free_nbuf;
        }
        scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"__scm_handle_bcn_probe\0".as_ptr()) as *const u8), (((1285 as i32)) as u32));
        if (!(!(scan_obj).is_null())) {
            status = (((4 as i32)) as u32);
            break '__lbl_free_nbuf;
        }
        if ((qdf_nbuf_len((*(bcn)).buf)) <= ((36 as u64))) {
            __qdf_trace_noop((((21 as i32)) as u32), ((b"invalid beacon/probe length\0".as_ptr()) as *const u8));
            status = (((4 as i32)) as u32);
            break '__lbl_free_nbuf;
        }
        if (((((*(bcn)).frm_type) == ((((128 as i32)) as u32)))) && ((((wlan_reg_is_dfs_for_freq(pdev, (*((*(bcn)).rx_data)).chan_freq)) as i32)) != 0)) {
            util_scan_add_hidden_ssid(pdev, (*(bcn)).buf);
        }
        scan_list = util_scan_unpack_beacon_frame(pdev, qdf_nbuf_data((*(bcn)).buf), qdf_nbuf_len((*(bcn)).buf), (*(bcn)).frm_type, (*(bcn)).rx_data);
        if (((!(!(scan_list).is_null()))) || ((((qdf_list_empty(scan_list)) as i32)) != 0)) {
            __qdf_trace_noop((((21 as i32)) as u32), ((b"%pM: failed to unpack %d frame\0".as_ptr()) as *const u8), (((&raw mut (*(hdr)).i_addr3)) as *mut u8), (*(bcn)).frm_type);
            status = (((4 as i32)) as u32);
            break '__lbl_free_nbuf;
        }
        list_count = qdf_list_size(scan_list);
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (list_count))) { break '__kf_loop_1; }
                status = qdf_list_remove_front(scan_list, (((&raw mut (next_node))) as *mut *mut list_head));
                if (((((0 as u32)) != (status))) || ((!(!(next_node).is_null())))) {
                    __qdf_trace_noop((((21 as i32)) as u32), ((b"%pM: list remove failure i %d, lsize %d\0".as_ptr()) as *const u8), (((&raw mut (*(hdr)).i_addr3)) as *mut u8), i, list_count);
                    status = (((4 as i32)) as u32);
                    break '__lbl_free_nbuf;
                }
                scan_node = { {
}
(((((((next_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut scan_cache_node) };
                scan_entry = (*(scan_node)).entry;
                if ((((((((*(scan_obj)).drop_bcn_on_chan_mismatch) as i32)) != 0) && (((((*(scan_entry)).channel_mismatch) as i32)) != 0))) && ((!(scm_skip_bcn_ch_mismatch_check_by_oui(psoc, scan_entry, bcn))))) {
                    __qdf_trace_noop((((21 as i32)) as u32), ((b"%pM: Drop frame(%d) for chan mismatch, seq %d frame freq %d rx data freq %d RSSI %d\0".as_ptr()) as *const u8), (((&raw mut ((*(scan_entry)).bssid).bytes)) as *mut u8), (*(bcn)).frm_type, (((*(scan_entry)).seq_num) as i32), ((*(scan_entry)).channel).chan_freq, (*((*(bcn)).rx_data)).chan_freq, (((*(scan_entry)).rssi_raw) as i32));
                    util_scan_free_cache_entry(scan_entry);
                    __qdf_mem_free(((scan_node) as *mut core::ffi::c_void));
                    continue '__kf_loop_1;
                }
                if ((((((*(scan_obj)).drop_bcn_on_invalid_freq) as i32)) != 0) && ((!(wlan_reg_is_freq_enabled(pdev, ((*(scan_entry)).channel).chan_freq, ((-1i128) as i32)))))) {
                    __qdf_trace_noop((((21 as i32)) as u32), ((b"%pM: Drop frame(%d) for invalid freq %d seq %d RSSI %d\0".as_ptr()) as *const u8), (((&raw mut ((*(scan_entry)).bssid).bytes)) as *mut u8), (*(bcn)).frm_type, ((*(scan_entry)).channel).chan_freq, (((*(scan_entry)).seq_num) as i32), (((*(scan_entry)).rssi_raw) as i32));
                    util_scan_free_cache_entry(scan_entry);
                    __qdf_mem_free(((scan_node) as *mut core::ffi::c_void));
                    continue '__kf_loop_1;
                }
                if !(util_scan_entry_rsn(scan_entry)).is_null() {
                    status = util_scan_is_valid_rsn_present(scan_entry, (((&raw mut (sec_params))) as *mut wlan_crypto_params));
                    if (((((0 as u32)) != (status))) && ((!(scm_is_p2p_wildcard_ssid(scan_entry))))) {
                        __qdf_trace_noop((((21 as i32)) as u32), ((b"%pM: Drop frame(%d) with invalid RSN IE freq %d, parse status %d\0".as_ptr()) as *const u8), (((&raw mut ((*(scan_entry)).bssid).bytes)) as *mut u8), (*(bcn)).frm_type, ((*(scan_entry)).channel).chan_freq, status);
                        util_scan_free_cache_entry(scan_entry);
                        __qdf_mem_free(((scan_node) as *mut core::ffi::c_void));
                        continue '__kf_loop_1;
                    }
                }
                if (((((wlan_cm_get_check_6ghz_security(psoc)) as i32)) != 0) && ((((wlan_reg_is_6ghz_chan_freq(((((*(scan_entry)).channel).chan_freq) as u16))) as i32)) != 0)) {
                    if (!(!(util_scan_entry_rsn(scan_entry)).is_null())) {
                        { static mut __last_ticks: u64 = 0 as u64;
let mut __ticks: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((21 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: %pM: Drop frame(%d) with No RSN IE in 6GHz(%d)\0".as_ptr()) as *const u8), ((b"__scm_handle_bcn_probe\0".as_ptr()) as *const u8), (((&raw mut ((*(scan_entry)).bssid).bytes)) as *mut u8), (*(bcn)).frm_type, ((*(scan_entry)).channel).chan_freq);
    __last_ticks = __ticks;
    rate_limited = ((0 as i32)) != 0;
}
rate_limited };
                        util_scan_free_cache_entry(scan_entry);
                        __qdf_mem_free(((scan_node) as *mut core::ffi::c_void));
                        continue '__kf_loop_1;
                    }
                    status = util_scan_is_valid_rsn_present(scan_entry, (((&raw mut (sec_params))) as *mut wlan_crypto_params));
                    if (((0 as u32)) != (status)) {
                        { static mut __last_ticks__1: u64 = 0 as u64;
let mut __ticks__2: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__3: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__1).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__2))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((21 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: %pM: Drop frame(%d) with invalid RSN IE in 6GHz(%d), parse status %d\0".as_ptr()) as *const u8), ((b"__scm_handle_bcn_probe\0".as_ptr()) as *const u8), (((&raw mut ((*(scan_entry)).bssid).bytes)) as *mut u8), (*(bcn)).frm_type, ((*(scan_entry)).channel).chan_freq, status);
    __last_ticks__1 = __ticks__2;
    rate_limited__3 = ((0 as i32)) != 0;
}
rate_limited__3 };
                        util_scan_free_cache_entry(scan_entry);
                        __qdf_mem_free(((scan_node) as *mut core::ffi::c_void));
                        continue '__kf_loop_1;
                    }
                    if ((((((((((sec_params).ucastcipherset) & ((((131072 as i32)) as u32)))) != 0) || (((((sec_params).ucastcipherset) & ((((2 as i32)) as u32)))) != 0))) || (((((sec_params).ucastcipherset) & ((((32768 as i32)) as u32)))) != 0))) || (((((sec_params).ucastcipherset) & ((((65536 as i32)) as u32)))) != 0)) {
                        { static mut __last_ticks__4: u64 = 0 as u64;
let mut __ticks__5: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__6: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__4).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__5))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((21 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: %pM: Drop frame(%d) with Invalid sec type %0X for 6GHz(%d)\0".as_ptr()) as *const u8), ((b"__scm_handle_bcn_probe\0".as_ptr()) as *const u8), (((&raw mut ((*(scan_entry)).bssid).bytes)) as *mut u8), (*(bcn)).frm_type, (sec_params).ucastcipherset, ((*(scan_entry)).channel).chan_freq);
    __last_ticks__4 = __ticks__5;
    rate_limited__6 = ((0 as i32)) != 0;
}
rate_limited__6 };
                        util_scan_free_cache_entry(scan_entry);
                        __qdf_mem_free(((scan_node) as *mut core::ffi::c_void));
                        continue '__kf_loop_1;
                    }
                    if (!(wlan_cm_6ghz_allowed_for_akm(psoc, (sec_params).key_mgmt, (sec_params).rsn_caps, ((util_scan_entry_rsnxe(scan_entry)) as *const u8), (0 as u8), ((0 as i32)) != 0))) {
                        { static mut __last_ticks__7: u64 = 0 as u64;
let mut __ticks__8: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__9: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__7).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__8))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((21 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: %pM: Drop frame(%d) with Invalid AKM suite %0X for 6GHz(%d)\0".as_ptr()) as *const u8), ((b"__scm_handle_bcn_probe\0".as_ptr()) as *const u8), (((&raw mut ((*(scan_entry)).bssid).bytes)) as *mut u8), (*(bcn)).frm_type, (sec_params).key_mgmt, ((*(scan_entry)).channel).chan_freq);
    __last_ticks__7 = __ticks__8;
    rate_limited__9 = ((0 as i32)) != 0;
}
rate_limited__9 };
                        util_scan_free_cache_entry(scan_entry);
                        __qdf_mem_free(((scan_node) as *mut core::ffi::c_void));
                        continue '__kf_loop_1;
                    }
                }
                mbssid_info = (((&raw mut (*(scan_entry)).mbssid_info)) as *mut scan_mbssid_info);
                if (!(qdf_is_macaddr_zero((((((((&raw mut (*(mbssid_info)).non_trans_bssid)) as *mut [u8; 6])) as *mut qdf_mac_addr)) as *const qdf_mac_addr)))) {
                    scan_cache_entry::__bf_set_is_gen_entry(((scan_entry) as *mut scan_cache_entry), (((1 as i32)) as u8));
                    (*(bcn)).is_gen_entry = ((1 as i32)) != 0;
                }
                (*(scan_entry)).non_intersected_phymode = (*(scan_entry)).phy_mode;
                if (((*(scan_obj)).cb).update_beacon).is_some() {
                    ((((*(scan_obj)).cb).update_beacon).unwrap_unchecked())(pdev, scan_entry);
                }
                if (((((!(wlan_cm_get_standard_6ghz_conn_policy(psoc)))) && ((!(scm_is_bss_allowed_for_country(psoc, scan_entry)))))) && ((((wlan_cm_get_check_6ghz_security(psoc)) as i32)) != 0)) {
                    { static mut __last_ticks__10: u64 = 0 as u64;
let mut __ticks__11: u64 = core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64);
let mut rate_limited__12: bool = ((1 as i32)) != 0;
if ((((((1 as i32)) != 0) && (((1 as i32)) != 0))) && (((((((((__last_ticks__10).wrapping_add((((150 as i32)) as u64)))).wrapping_sub(__ticks__11))) as i64)) < ((0 as i64))))) {
    qdf_trace_msg((((21 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: %pM: Drop frame(%d) freq %d, as country not present OR VLP mode not supported for US\0".as_ptr()) as *const u8), ((b"__scm_handle_bcn_probe\0".as_ptr()) as *const u8), (((&raw mut ((*(scan_entry)).bssid).bytes)) as *mut u8), (*(bcn)).frm_type, ((*(scan_entry)).channel).chan_freq);
    __last_ticks__10 = __ticks__11;
    rate_limited__12 = ((0 as i32)) != 0;
}
rate_limited__12 };
                    util_scan_free_cache_entry(scan_entry);
                    __qdf_mem_free(((scan_node) as *mut core::ffi::c_void));
                    continue '__kf_loop_1;
                }
                status = scm_add_update_entry(psoc, pdev, scan_entry, (*(bcn)).is_gen_entry);
                if (((0 as u32)) != (status)) {
                    __qdf_trace_noop((((21 as i32)) as u32), ((b"%pM: Failed to add entry for frame(%d) seq %d freq %d\0".as_ptr()) as *const u8), (((&raw mut ((*(scan_entry)).bssid).bytes)) as *mut u8), (*(bcn)).frm_type, (((*(scan_entry)).seq_num) as i32), ((*(scan_entry)).channel).chan_freq);
                    util_scan_free_cache_entry(scan_entry);
                    __qdf_mem_free(((scan_node) as *mut core::ffi::c_void));
                    continue '__kf_loop_1;
                }
                if (*(bcn)).save_rnr_info {
                    scm_add_rnr_channel_db(pdev, scan_entry);
                }
                __qdf_mem_free(((scan_node) as *mut core::ffi::c_void));
            }
        }
    } // label: free_nbuf
    if !(scan_list).is_null() {
        __qdf_mem_free(((scan_list) as *mut core::ffi::c_void));
    }
    if !((*(bcn)).psoc).is_null() {
        wlan_objmgr_psoc_release_ref((*(bcn)).psoc, (((12 as i32)) as u32));
    }
    if !(pdev).is_null() {
        wlan_objmgr_pdev_release_ref(pdev, (((12 as i32)) as u32));
    }
    if !((*(bcn)).rx_data).is_null() {
        __qdf_mem_free((((*(bcn)).rx_data) as *mut core::ffi::c_void));
    }
    if !((*(bcn)).buf).is_null() {
        qdf_nbuf_free((*(bcn)).buf);
    }
    __qdf_mem_free(((bcn) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 1503
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scm_handle_bcn_probe(mut msg: *mut scheduler_msg) -> u32 {
    if (!(!(msg).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: msg is NULL\0".as_ptr()) as *const u8), ((b"scm_handle_bcn_probe\0".as_ptr()) as *const u8));
        return (((29 as i32)) as u32);
    }
    return __scm_handle_bcn_probe((((*(msg)).bodyptr) as *mut scan_bcn_probe_event));
}

// source line 1524
unsafe extern "C" fn scm_scan_apply_filter_get_entry(mut psoc: *mut wlan_objmgr_psoc, mut db_entry: *mut scan_cache_entry, mut filter: *mut scan_filter, mut scan_list: *mut qdf_list_s) -> u32 {
    let mut scan_node: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    let mut security: security_info = { let mut __init: security_info = core::mem::zeroed();
__init.authmodeset = (0 as u32);
__init };
    let mut r#match: bool = false;
    if (!(!(filter).is_null())) {
        r#match = ((1 as i32)) != 0;
    } else {
        r#match = scm_filter_match(psoc, db_entry, filter, (((&raw mut (security))) as *mut security_info));
    }
    if (!(r#match)) {
        return (0 as u32);
    }
    scan_node = ((qdf_mem_malloc_atomic_fl((32u64), ((b"scm_scan_apply_filter_get_entry\0".as_ptr()) as *const u8), (((1542 as i32)) as u32))) as *mut scan_cache_node);
    if (!(!(scan_node).is_null())) {
        return (((2 as i32)) as u32);
    }
    (*(scan_node)).entry = util_scan_copy_cache_entry(db_entry);
    if (!(!((*(scan_node)).entry).is_null())) {
        __qdf_mem_free(((scan_node) as *mut core::ffi::c_void));
        return (((2 as i32)) as u32);
    }
    qdf_mem_copy((((((&raw mut (*((*(scan_node)).entry)).neg_sec_info)) as *mut security_info)) as *mut core::ffi::c_void), (((((&raw mut (security))) as *mut security_info)) as *const core::ffi::c_void), (((24u64)) as u32));
    qdf_list_insert_front(scan_list, (((&raw mut (*(scan_node)).node)) as *mut list_head));
    return (0 as u32);
}

// source line 1571
unsafe extern "C" fn scm_get_results(mut psoc: *mut wlan_objmgr_psoc, mut scan_db: *mut scan_dbs, mut filter: *mut scan_filter, mut scan_list: *mut qdf_list_s) {
    let mut i: i32 = 0 as i32;
    let mut count: i32 = 0 as i32;
    let mut cur_node: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    let mut next_node: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((64 as i32)))) { break '__kf_loop_1; }
            cur_node = scm_get_next_node(scan_db, (((((((&raw mut (*(scan_db)).scan_hash_tbl)) as *mut qdf_list_s)).wrapping_offset((i) as isize))) as *mut qdf_list_s), (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node));
            count = ((qdf_list_size((((((((&raw mut (*(scan_db)).scan_hash_tbl)) as *mut qdf_list_s)).wrapping_offset((i) as isize))) as *mut qdf_list_s))) as i32);
            if (!((count) != 0)) {
                continue '__kf_loop_1;
            }
            '__kf_loop_2: while !(cur_node).is_null() {
                scm_scan_apply_filter_get_entry(psoc, (*(cur_node)).entry, filter, scan_list);
                next_node = scm_get_next_node(scan_db, (((((((&raw mut (*(scan_db)).scan_hash_tbl)) as *mut qdf_list_s)).wrapping_offset((i) as isize))) as *mut qdf_list_s), cur_node);
                cur_node = next_node;
            }
        }
    }
}

// source line 1595
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scm_purge_scan_results(mut scan_list: *mut qdf_list_s) -> u32 {
    let mut status: u32 = 0 as u32;
    let mut cur_node: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    let mut cur_lst: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_lst: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    if (!(!(scan_list).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scan_result is NULL\0".as_ptr()) as *const u8), ((b"scm_purge_scan_results\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    status = qdf_list_peek_front(scan_list, (((&raw mut (cur_lst))) as *mut *mut list_head));
    '__kf_loop_1: while !(cur_lst).is_null() {
        qdf_list_peek_next(scan_list, cur_lst, (((&raw mut (next_lst))) as *mut *mut list_head));
        cur_node = { {
}
(((((((cur_lst) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut scan_cache_node) };
        status = qdf_list_remove_node(scan_list, cur_lst);
        if (((0 as u32)) == (status)) {
            util_scan_free_cache_entry((*(cur_node)).entry);
            __qdf_mem_free(((cur_node) as *mut core::ffi::c_void));
        }
        cur_lst = next_lst;
        next_lst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    }
    qdf_list_destroy(scan_list);
    __qdf_mem_free(((scan_list) as *mut core::ffi::c_void));
    return status;
}

// source line 1629
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scm_get_scan_result(mut pdev: *mut wlan_objmgr_pdev, mut filter: *mut scan_filter) -> *mut qdf_list_s {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut scan_db: *mut scan_dbs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_dbs);
    let mut tmp_list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"scm_get_scan_result\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"scm_get_scan_result\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    }
    scan_db = wlan_pdev_get_scan_db(psoc, pdev);
    if (!(!(scan_db).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scan_db is NULL\0".as_ptr()) as *const u8), ((b"scm_get_scan_result\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    }
    tmp_list = ((qdf_mem_malloc_atomic_fl((24u64), ((b"scm_get_scan_result\0".as_ptr()) as *const u8), (((1653 as i32)) as u32))) as *mut qdf_list_s);
    if (!(!(tmp_list).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed tp allocate scan_result\0".as_ptr()) as *const u8), ((b"scm_get_scan_result\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    }
    qdf_list_create(tmp_list, (((500 as i32)) as u32));
    scm_age_out_entries(psoc, scan_db);
    scm_get_results(psoc, scan_db, filter, tmp_list);
    return tmp_list;
}

// source line 1675
unsafe extern "C" fn scm_iterate_db_and_call_func(mut scan_db: *mut scan_dbs, mut func: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut scan_cache_entry) -> u32>, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut i: i32 = 0 as i32;
    let mut status: u32 = (0 as u32);
    let mut cur_node: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    let mut next_node: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    if (!((func).is_some())) {
        return (((4 as i32)) as u32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((64 as i32)))) { break '__kf_loop_1; }
            cur_node = scm_get_next_node(scan_db, (((((((&raw mut (*(scan_db)).scan_hash_tbl)) as *mut qdf_list_s)).wrapping_offset((i) as isize))) as *mut qdf_list_s), (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node));
            '__kf_loop_2: while !(cur_node).is_null() {
                status = ((func).unwrap_unchecked())(arg, (*(cur_node)).entry);
                if (((0 as u32)) != (status)) {
                    scm_scan_entry_put_ref(scan_db, cur_node, ((1 as i32)) != 0);
                    return status;
                }
                next_node = scm_get_next_node(scan_db, (((((((&raw mut (*(scan_db)).scan_hash_tbl)) as *mut qdf_list_s)).wrapping_offset((i) as isize))) as *mut qdf_list_s), cur_node);
                cur_node = next_node;
            }
        }
    }
    return status;
}

// source line 1706
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scm_iterate_scan_db(mut pdev: *mut wlan_objmgr_pdev, mut func: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut scan_cache_entry) -> u32>, mut arg: *mut core::ffi::c_void) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut scan_db: *mut scan_dbs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_dbs);
    let mut status: u32 = 0 as u32;
    if (!((func).is_some())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: func is NULL\0".as_ptr()) as *const u8), ((b"scm_iterate_scan_db\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"scm_iterate_scan_db\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"scm_iterate_scan_db\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    scan_db = wlan_pdev_get_scan_db(psoc, pdev);
    if (!(!(scan_db).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scan_db is NULL\0".as_ptr()) as *const u8), ((b"scm_iterate_scan_db\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    scm_age_out_entries(psoc, scan_db);
    status = scm_iterate_db_and_call_func(scan_db, func, arg);
    return status;
}

// source line 1751
unsafe extern "C" fn scm_scan_apply_filter_flush_entry(mut psoc: *mut wlan_objmgr_psoc, mut scan_db: *mut scan_dbs, mut db_node: *mut scan_cache_node, mut filter: *mut scan_filter) -> u32 {
    let mut security: security_info = { let mut __init: security_info = core::mem::zeroed();
__init.authmodeset = (0 as u32);
__init };
    let mut r#match: bool = false;
    if (!(!(filter).is_null())) {
        r#match = ((1 as i32)) != 0;
    } else {
        r#match = scm_filter_match(psoc, (*(db_node)).entry, filter, (((&raw mut (security))) as *mut security_info));
    }
    if (!(r#match)) {
        return (0 as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(scan_db)).scan_db_lock)) as *mut qdf_spinlock), ((b"scm_scan_apply_filter_flush_entry\0".as_ptr()) as *const u8));
    scm_scan_entry_del(scan_db, db_node);
    qdf_spin_unlock_bh((((&raw mut (*(scan_db)).scan_db_lock)) as *mut qdf_spinlock));
    return (0 as u32);
}

// source line 1784
unsafe extern "C" fn scm_flush_scan_entries(mut psoc: *mut wlan_objmgr_psoc, mut scan_db: *mut scan_dbs, mut filter: *mut scan_filter, mut pdev_id: u8) {
    let mut i: i32 = 0 as i32;
    let mut cur_node: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    let mut next_node: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((64 as i32)))) { break '__kf_loop_1; }
            cur_node = scm_get_next_node(scan_db, (((((((&raw mut (*(scan_db)).scan_hash_tbl)) as *mut qdf_list_s)).wrapping_offset((i) as isize))) as *mut qdf_list_s), (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node));
            '__kf_loop_2: while !(cur_node).is_null() {
                scm_scan_apply_filter_flush_entry(psoc, scan_db, cur_node, filter);
                next_node = scm_get_next_node(scan_db, (((((((&raw mut (*(scan_db)).scan_hash_tbl)) as *mut qdf_list_s)).wrapping_offset((i) as isize))) as *mut qdf_list_s), cur_node);
                cur_node = next_node;
            }
        }
    }
    if (!(!(filter).is_null())) {
        scm_reset_scan_chan_info(psoc, pdev_id);
    }
}

// source line 1807
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scm_flush_results(mut pdev: *mut wlan_objmgr_pdev, mut filter: *mut scan_filter) -> u32 {
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut scan_db: *mut scan_dbs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_dbs);
    let mut status: u32 = (0 as u32);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"scm_flush_results\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"scm_flush_results\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    scan_db = wlan_pdev_get_scan_db(psoc, pdev);
    if (!(!(scan_db).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scan_db is NULL\0".as_ptr()) as *const u8), ((b"scm_flush_results\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    scm_flush_scan_entries(psoc, scan_db, filter, wlan_objmgr_pdev_get_pdev_id(pdev));
    return status;
}

// source line 1847
unsafe extern "C" fn scm_filter_channels(mut pdev: *mut wlan_objmgr_pdev, mut scan_db: *mut scan_dbs, mut db_node: *mut scan_cache_node, mut chan_freq_list: *mut u32, mut num_chan: u32) {
    let mut i: i32 = 0 as i32;
    let mut r#match: bool = ((0 as i32)) != 0;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (num_chan))) { break '__kf_loop_1; }
            if (((*(chan_freq_list).wrapping_offset((i) as isize))) == (util_scan_entry_channel_frequency((*(db_node)).entry))) {
                r#match = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    if (!(r#match)) {
        qdf_spin_lock_bh((((&raw mut (*(scan_db)).scan_db_lock)) as *mut qdf_spinlock), ((b"scm_filter_channels\0".as_ptr()) as *const u8));
        scm_scan_entry_del(scan_db, db_node);
        qdf_spin_unlock_bh((((&raw mut (*(scan_db)).scan_db_lock)) as *mut qdf_spinlock));
    }
}

// source line 1870
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scm_filter_valid_channel(mut pdev: *mut wlan_objmgr_pdev, mut chan_freq_list: *mut u32, mut num_chan: u32) {
    let mut i: i32 = 0 as i32;
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut scan_db: *mut scan_dbs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_dbs);
    let mut cur_node: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    let mut next_node: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    __qdf_trace_noop((((21 as i32)) as u32), ((b"num_chan = %d\0".as_ptr()) as *const u8), num_chan);
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"scm_filter_valid_channel\0".as_ptr()) as *const u8));
        return;
    }
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"scm_filter_valid_channel\0".as_ptr()) as *const u8));
        return;
    }
    scan_db = wlan_pdev_get_scan_db(psoc, pdev);
    if (!(!(scan_db).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scan_db is NULL\0".as_ptr()) as *const u8), ((b"scm_filter_valid_channel\0".as_ptr()) as *const u8));
        return;
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((64 as i32)))) { break '__kf_loop_1; }
            cur_node = scm_get_next_node(scan_db, (((((((&raw mut (*(scan_db)).scan_hash_tbl)) as *mut qdf_list_s)).wrapping_offset((i) as isize))) as *mut qdf_list_s), (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node));
            '__kf_loop_2: while !(cur_node).is_null() {
                scm_filter_channels(pdev, scan_db, cur_node, chan_freq_list, num_chan);
                next_node = scm_get_next_node(scan_db, (((((((&raw mut (*(scan_db)).scan_hash_tbl)) as *mut qdf_list_s)).wrapping_offset((i) as isize))) as *mut qdf_list_s), cur_node);
                cur_node = next_node;
            }
        }
    }
}

// source line 1911
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scm_scan_register_mbssid_cb(mut psoc: *mut wlan_objmgr_psoc, mut cb: Option<unsafe extern "C" fn(*mut u8, u32, u8, *mut u8) -> u32>) -> u32 {
    let mut scan_obj: *mut wlan_scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"scm_scan_register_mbssid_cb\0".as_ptr()) as *const u8), (((1916 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scan obj is NULL\0".as_ptr()) as *const u8), ((b"scm_scan_register_mbssid_cb\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    ((*(scan_obj)).cb).inform_mbssid_bcn_prb_rsp = cb;
    return (0 as u32);
}

// source line 1927
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scm_scan_register_bcn_cb(mut psoc: *mut wlan_objmgr_psoc, mut cb: Option<unsafe extern "C" fn(*mut wlan_objmgr_pdev, *mut scan_cache_entry)>, mut r#type: u32) -> u32 {
    let mut scan_obj: *mut wlan_scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"scm_scan_register_bcn_cb\0".as_ptr()) as *const u8), (((1932 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scan obj is NULL\0".as_ptr()) as *const u8), ((b"scm_scan_register_bcn_cb\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            ((*(scan_obj)).cb).inform_beacon = cb;
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            ((*(scan_obj)).cb).update_beacon = cb;
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            ((*(scan_obj)).cb).unlink_bss = cb;
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid cb type %d\0".as_ptr()) as *const u8), ((b"scm_scan_register_bcn_cb\0".as_ptr()) as *const u8), r#type);
        },
    }
    return (0 as u32);
}

// source line 1954
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scm_reset_scan_chan_info(mut psoc: *mut wlan_objmgr_psoc, mut pdev_id: u8) {
    let mut scan_obj: *mut wlan_scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"scm_reset_scan_chan_info\0".as_ptr()) as *const u8), (((1958 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        return;
    }
    __qdf_trace_noop((((21 as i32)) as u32), ((b"pdev %d, Reset all channel info\0".as_ptr()) as *const u8), ((pdev_id) as i32));
    qdf_mem_zero((((((&raw mut ((*((((&raw mut (*(scan_obj)).pdev_info)) as *mut pdev_scan_info)).wrapping_offset((pdev_id) as isize))).chan_scan_info)) as *mut chan_list_scan_info)) as *mut core::ffi::c_void), (((820u64)) as u32));
}

// source line 1967
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scm_db_init(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut scan_db: *mut scan_dbs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_dbs);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"scm_db_init\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((1 as i32)))) { break '__kf_loop_1; }
            scan_db = wlan_pdevid_get_scan_db(psoc, ((i) as u8));
            if (!(!(scan_db).is_null())) {
                qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scan_db is NULL %d\0".as_ptr()) as *const u8), ((b"scm_db_init\0".as_ptr()) as *const u8), i);
                continue '__kf_loop_1;
            }
            (*(scan_db)).num_entries = (0 as u32);
            qdf_spinlock_create((((&raw mut (*(scan_db)).scan_db_lock)) as *mut qdf_spinlock), ((b"scm_db_init\0".as_ptr()) as *const u8), (1985 as i32));
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((64 as i32)))) { break '__kf_loop_2; }
                    qdf_list_create((((((((&raw mut (*(scan_db)).scan_hash_tbl)) as *mut qdf_list_s)).wrapping_offset((j) as isize))) as *mut qdf_list_s), (((500 as i32)) as u32));
                }
            }
            scm_reset_scan_chan_info(psoc, ((i) as u8));
        }
    }
    return (0 as u32);
}

// source line 1994
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scm_db_deinit(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut scan_db: *mut scan_dbs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_dbs);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scan obj is NULL\0".as_ptr()) as *const u8), ((b"scm_db_deinit\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((1 as i32)))) { break '__kf_loop_1; }
            scan_db = wlan_pdevid_get_scan_db(psoc, ((i) as u8));
            if (!(!(scan_db).is_null())) {
                qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scan_db is NULL %d\0".as_ptr()) as *const u8), ((b"scm_db_deinit\0".as_ptr()) as *const u8), i);
                continue '__kf_loop_1;
            }
            scm_flush_scan_entries(psoc, scan_db, (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_filter), ((i) as u8));
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((64 as i32)))) { break '__kf_loop_2; }
                    qdf_list_destroy((((((((&raw mut (*(scan_db)).scan_hash_tbl)) as *mut qdf_list_s)).wrapping_offset((j) as isize))) as *mut qdf_list_s));
                }
            }
            qdf_spinlock_destroy((((&raw mut (*(scan_db)).scan_db_lock)) as *mut qdf_spinlock));
        }
    }
    return (0 as u32);
}

// source line 2022
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scm_channel_list_db_init(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut min_freq: u32 = 0 as u32;
    let mut max_freq: u32 = 0 as u32;
    let mut rnr_channel_db: *mut channel_list_db = (core::ptr::null_mut::<core::ffi::c_void>() as *mut channel_list_db);
    min_freq = ((wlan_reg_min_6ghz_chan_freq()) as u32);
    max_freq = ((wlan_reg_max_6ghz_chan_freq()) as u32);
    qdf_trace_msg((((21 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: min_freq %d max_freq %d\0".as_ptr()) as *const u8), ((b"scm_channel_list_db_init\0".as_ptr()) as *const u8), min_freq, max_freq);
    i = min_freq;
    rnr_channel_db = scm_get_rnr_channel_db(psoc);
    if (!(!(rnr_channel_db).is_null())) {
        return (((4 as i32)) as u32);
    }
    {
        j = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((((j) as u64)) < ((60 as u64)))) { break '__kf_loop_1; }
            if ((((i) >= (min_freq))) && (((i) <= (max_freq)))) {
                ((*((((&raw mut (*(rnr_channel_db)).channel)) as *mut meta_rnr_channel)).wrapping_offset((j) as isize))).chan_freq = i;
            }
            { let __old = i; let __nv = __old.wrapping_add((((20 as i32)) as u32)); i = __nv; __nv };
            qdf_list_create((((&raw mut ((*((((&raw mut (*(rnr_channel_db)).channel)) as *mut meta_rnr_channel)).wrapping_offset((j) as isize))).rnr_list)) as *mut qdf_list_s), (((15 as i32)) as u32));
        }
    }
    qdf_mutex_create((((&raw mut (*(rnr_channel_db)).rnr_db_lock)) as *mut qdf_lock_s), ((b"scm_channel_list_db_init\0".as_ptr()) as *const u8), (2046 as i32));
    return (0 as u32);
}

// source line 2051
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scm_channel_list_db_deinit(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut i: i32 = 0 as i32;
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut channel: *mut meta_rnr_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut meta_rnr_channel);
    let mut rnr_node: *mut scan_rnr_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_rnr_node);
    let mut rnr_channel_db: *mut channel_list_db = scm_get_rnr_channel_db(psoc);
    if (!(!(rnr_channel_db).is_null())) {
        return (((4 as i32)) as u32);
    }
    qdf_mutex_destroy((((&raw mut (*(rnr_channel_db)).rnr_db_lock)) as *mut qdf_lock_s));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((60 as u64)))) { break '__kf_loop_1; }
            channel = (((((((&raw mut (*(rnr_channel_db)).channel)) as *mut meta_rnr_channel)).wrapping_offset((i) as isize))) as *mut meta_rnr_channel);
            (*(channel)).chan_freq = (0 as u32);
            (*(channel)).beacon_probe_last_time_found = (0 as u64);
            (*(channel)).bss_beacon_probe_count = (0 as u32);
            (*(channel)).saved_profile_count = (0 as u32);
            cur_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
            qdf_list_peek_front((((&raw mut (*(channel)).rnr_list)) as *mut qdf_list_s), (((&raw mut (cur_node))) as *mut *mut list_head));
            '__kf_loop_2: while !(cur_node).is_null() {
                next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
                qdf_list_peek_next((((&raw mut (*(channel)).rnr_list)) as *mut qdf_list_s), cur_node, (((&raw mut (next_node))) as *mut *mut list_head));
                rnr_node = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut scan_rnr_node) };
                qdf_list_remove_node((((&raw mut (*(channel)).rnr_list)) as *mut qdf_list_s), (((&raw mut (*(rnr_node)).node)) as *mut list_head));
                __qdf_mem_free(((rnr_node) as *mut core::ffi::c_void));
                cur_node = next_node;
                next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
            }
            qdf_list_destroy((((&raw mut (*(channel)).rnr_list)) as *mut qdf_list_s));
        }
    }
    return (0 as u32);
}

// source line 2092
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scm_rnr_db_flush(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut i: i32 = 0 as i32;
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut next_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut channel: *mut meta_rnr_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut meta_rnr_channel);
    let mut rnr_node: *mut scan_rnr_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_rnr_node);
    let mut rnr_channel_db: *mut channel_list_db = scm_get_rnr_channel_db(psoc);
    if (!(!(rnr_channel_db).is_null())) {
        return (((4 as i32)) as u32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((60 as u64)))) { break '__kf_loop_1; }
            channel = (((((((&raw mut (*(rnr_channel_db)).channel)) as *mut meta_rnr_channel)).wrapping_offset((i) as isize))) as *mut meta_rnr_channel);
            cur_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
            qdf_list_peek_front((((&raw mut (*(channel)).rnr_list)) as *mut qdf_list_s), (((&raw mut (cur_node))) as *mut *mut list_head));
            '__kf_loop_2: while !(cur_node).is_null() {
                next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
                qdf_list_peek_next((((&raw mut (*(channel)).rnr_list)) as *mut qdf_list_s), cur_node, (((&raw mut (next_node))) as *mut *mut list_head));
                rnr_node = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut scan_rnr_node) };
                qdf_list_remove_node((((&raw mut (*(channel)).rnr_list)) as *mut qdf_list_s), (((&raw mut (*(rnr_node)).node)) as *mut list_head));
                __qdf_mem_free(((rnr_node) as *mut core::ffi::c_void));
                cur_node = next_node;
                next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
            }
            (*(channel)).beacon_probe_last_time_found = (0 as u64);
            (*(channel)).bss_beacon_probe_count = (0 as u32);
        }
    }
    return (0 as u32);
}

// source line 2130
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scm_update_rnr_from_scan_cache(mut pdev: *mut wlan_objmgr_pdev) {
    let mut i: u8 = 0 as u8;
    let mut scan_db: *mut scan_dbs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_dbs);
    let mut cur_node: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    let mut next_node: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut entry: *mut scan_cache_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_entry);
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"scm_update_rnr_from_scan_cache\0".as_ptr()) as *const u8));
        return;
    }
    scan_db = wlan_pdev_get_scan_db(psoc, pdev);
    if (!(!(scan_db).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scan_db is NULL\0".as_ptr()) as *const u8), ((b"scm_update_rnr_from_scan_cache\0".as_ptr()) as *const u8));
        return;
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((64 as i32)))) { break '__kf_loop_1; }
            cur_node = scm_get_next_node(scan_db, (((((((&raw mut (*(scan_db)).scan_hash_tbl)) as *mut qdf_list_s)).wrapping_offset((i) as isize))) as *mut qdf_list_s), (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node));
            '__kf_loop_2: while !(cur_node).is_null() {
                entry = (*(cur_node)).entry;
                scm_add_rnr_channel_db(pdev, entry);
                next_node = scm_get_next_node(scan_db, (((((((&raw mut (*(scan_db)).scan_hash_tbl)) as *mut qdf_list_s)).wrapping_offset((i) as isize))) as *mut qdf_list_s), cur_node);
                cur_node = next_node;
                next_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
            }
        }
    }
}

// source line 2167
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scm_update_scan_mlme_info(mut pdev: *mut wlan_objmgr_pdev, mut entry: *mut scan_cache_entry) -> u32 {
    let mut hash_idx: u8 = 0 as u8;
    let mut scan_db: *mut scan_dbs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_dbs);
    let mut cur_node: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    let mut next_node: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"scm_update_scan_mlme_info\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    scan_db = wlan_pdev_get_scan_db(psoc, pdev);
    if (!(!(scan_db).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scan_db is NULL\0".as_ptr()) as *const u8), ((b"scm_update_scan_mlme_info\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    hash_idx = (({ let __a: i32 = (((*((((((&raw mut ((*(entry)).bssid).bytes)) as *mut u8)) as *const u8)).wrapping_offset(((5 as i32)) as isize))) as i32); let __b: i32 = (64 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as u8);
    cur_node = scm_get_next_node(scan_db, (((((((&raw mut (*(scan_db)).scan_hash_tbl)) as *mut qdf_list_s)).wrapping_offset((hash_idx) as isize))) as *mut qdf_list_s), (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node));
    '__kf_loop_1: while !(cur_node).is_null() {
        if util_is_scan_entry_match(entry, (*(cur_node)).entry) {
            qdf_spin_lock_bh((((&raw mut (*(scan_db)).scan_db_lock)) as *mut qdf_spinlock), ((b"scm_update_scan_mlme_info\0".as_ptr()) as *const u8));
            scm_update_mlme_info(entry, (*(cur_node)).entry);
            qdf_spin_unlock_bh((((&raw mut (*(scan_db)).scan_db_lock)) as *mut qdf_spinlock));
            scm_scan_entry_put_ref(scan_db, cur_node, ((1 as i32)) != 0);
            return (0 as u32);
        }
        next_node = scm_get_next_node(scan_db, (((((((&raw mut (*(scan_db)).scan_hash_tbl)) as *mut qdf_list_s)).wrapping_offset((hash_idx) as isize))) as *mut qdf_list_s), cur_node);
        cur_node = next_node;
    }
    return (((4 as i32)) as u32);
}

// source line 2211
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scm_scan_update_mlme_by_bssinfo(mut pdev: *mut wlan_objmgr_pdev, mut bss_info: *mut bss_info, mut mlme: *mut mlme_info) -> u32 {
    let mut hash_idx: u8 = 0 as u8;
    let mut scan_db: *mut scan_dbs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_dbs);
    let mut cur_node: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    let mut next_node: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    let mut psoc: *mut wlan_objmgr_psoc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_psoc);
    let mut entry: *mut scan_cache_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_entry);
    psoc = wlan_pdev_get_psoc(pdev);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"scm_scan_update_mlme_by_bssinfo\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    scan_db = wlan_pdev_get_scan_db(psoc, pdev);
    if (!(!(scan_db).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scan_db is NULL\0".as_ptr()) as *const u8), ((b"scm_scan_update_mlme_by_bssinfo\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    hash_idx = (({ let __a: i32 = (((*((((((&raw mut ((*(bss_info)).bssid).bytes)) as *mut u8)) as *const u8)).wrapping_offset(((5 as i32)) as isize))) as i32); let __b: i32 = (64 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as u8);
    cur_node = scm_get_next_node(scan_db, (((((((&raw mut (*(scan_db)).scan_hash_tbl)) as *mut qdf_list_s)).wrapping_offset((hash_idx) as isize))) as *mut qdf_list_s), (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node));
    '__kf_loop_1: while !(cur_node).is_null() {
        entry = (*(cur_node)).entry;
        if (((((((qdf_is_macaddr_equal((((((&raw mut (*(bss_info)).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr), (((((&raw mut (*(entry)).bssid)) as *mut qdf_mac_addr)) as *const qdf_mac_addr))) as i32)) != 0) && ((((util_is_ssid_match((((&raw mut (*(bss_info)).ssid)) as *mut wlan_ssid), (((&raw mut (*(entry)).ssid)) as *mut wlan_ssid))) as i32)) != 0))) && ((((*(bss_info)).freq) == (((*(entry)).channel).chan_freq)))) {
            qdf_spin_lock_bh((((&raw mut (*(scan_db)).scan_db_lock)) as *mut qdf_spinlock), ((b"scm_scan_update_mlme_by_bssinfo\0".as_ptr()) as *const u8));
            qdf_mem_copy((((((&raw mut (*(entry)).mlme_info)) as *mut mlme_info)) as *mut core::ffi::c_void), ((mlme) as *const core::ffi::c_void), (((32u64)) as u32));
            __qdf_trace_noop((((21 as i32)) as u32), ((b"BSSID: %pM set assoc_state to %d with age %lu ms\0".as_ptr()) as *const u8), (((&raw mut ((*(entry)).bssid).bytes)) as *mut u8), (*(mlme)).assoc_state, util_scan_entry_age(entry));
            scm_scan_entry_put_ref(scan_db, cur_node, ((0 as i32)) != 0);
            qdf_spin_unlock_bh((((&raw mut (*(scan_db)).scan_db_lock)) as *mut qdf_spinlock));
            return (0 as u32);
        }
        next_node = scm_get_next_node(scan_db, (((((((&raw mut (*(scan_db)).scan_hash_tbl)) as *mut qdf_list_s)).wrapping_offset((hash_idx) as isize))) as *mut qdf_list_s), cur_node);
        cur_node = next_node;
    }
    return (((4 as i32)) as u32);
}

// source line 2261
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scm_get_last_scan_time_per_channel(mut vdev: *mut wlan_objmgr_vdev, mut freq: u32) -> u32 {
    let mut scan: *mut wlan_scan_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_scan_obj);
    let mut chan_info: *mut chan_list_scan_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut chan_list_scan_info);
    let mut pdev_id: u8 = 0 as u8;
    let mut i: i32 = 0 as i32;
    scan = wlan_vdev_get_scan_obj(vdev);
    if (!(!(scan).is_null())) {
        return (0 as u32);
    }
    pdev_id = wlan_scan_vdev_get_pdev_id(vdev);
    chan_info = (((&raw mut ((*((((&raw mut (*(scan)).pdev_info)) as *mut pdev_scan_info)).wrapping_offset((pdev_id) as isize))).chan_scan_info)) as *mut chan_list_scan_info);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(chan_info)).num_chan) as i32)))) { break '__kf_loop_1; }
            if ((((*((((&raw mut (*(chan_info)).ch_scan_info)) as *mut chan_list_info)).wrapping_offset((i) as isize))).freq) == (freq)) {
                return ((*((((&raw mut (*(chan_info)).ch_scan_info)) as *mut chan_list_info)).wrapping_offset((i) as isize))).last_scan_time;
            }
        }
    }
    return (0 as u32);
}

// source line 2285
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scm_scan_get_scan_entry_by_mac_freq(mut pdev: *mut wlan_objmgr_pdev, mut bssid: *mut qdf_mac_addr, mut freq: u16) -> *mut scan_cache_entry {
    let mut scan_filter: *mut scan_filter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_filter);
    let mut list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut first_node: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut scan_entry: *mut scan_cache_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_entry);
    '__lbl_done: {
        list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
        first_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
        cur_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
        scan_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_entry);
        scan_filter = ((__qdf_mem_malloc((728u64), ((b"scm_scan_get_scan_entry_by_mac_freq\0".as_ptr()) as *const u8), (((2295 as i32)) as u32))) as *mut scan_filter);
        if (!(!(scan_filter).is_null())) {
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_entry);
        }
        (*(scan_filter)).num_of_bssid = (((1 as i32)) as u8);
        (*((((&raw mut (*(scan_filter)).chan_freq_list)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((freq) as u32);
        (*(scan_filter)).num_of_channels = (((1 as i32)) as u16);
        qdf_copy_macaddr((((((((&raw mut (*(scan_filter)).bssid_list)) as *mut qdf_mac_addr)).wrapping_offset(((0 as i32)) as isize))) as *mut qdf_mac_addr), ((bssid) as *const qdf_mac_addr));
        list = scm_get_scan_result(pdev, scan_filter);
        __qdf_mem_free(((scan_filter) as *mut core::ffi::c_void));
        if (((!(!(list).is_null()))) || (((!(list).is_null()) && ((!((qdf_list_size(list)) != 0)))))) {
            __qdf_trace_noop((((21 as i32)) as u32), ((b"Scan entry for bssid:%pMand freq %d not found\0".as_ptr()) as *const u8), (((&raw mut (*(bssid)).bytes)) as *mut u8), ((freq) as i32));
            break '__lbl_done;
        }
        qdf_list_peek_front(list, (((&raw mut (cur_node))) as *mut *mut list_head));
        first_node = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut scan_cache_node) };
        if ((!(first_node).is_null()) && (!((*(first_node)).entry).is_null())) {
            scan_entry = util_scan_copy_cache_entry((*(first_node)).entry);
        }
    } // label: done
    if !(list).is_null() {
        scm_purge_scan_results(list);
    }
    return scan_entry;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_entry)
}

// source line 2334
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scm_scan_get_entry_by_mac_addr(mut pdev: *mut wlan_objmgr_pdev, mut bssid: *mut qdf_mac_addr, mut frame: *mut element_info) -> u32 {
    let mut scan_filter: *mut scan_filter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_filter);
    let mut list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut first_node: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut status: u32 = 0 as u32;
    '__lbl_done: {
        list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
        first_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
        cur_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
        status = (0 as u32);
        scan_filter = ((__qdf_mem_malloc((728u64), ((b"scm_scan_get_entry_by_mac_addr\0".as_ptr()) as *const u8), (((2344 as i32)) as u32))) as *mut scan_filter);
        if (!(!(scan_filter).is_null())) {
            return (((2 as i32)) as u32);
        }
        (*(scan_filter)).num_of_bssid = (((1 as i32)) as u8);
        qdf_copy_macaddr((((((((&raw mut (*(scan_filter)).bssid_list)) as *mut qdf_mac_addr)).wrapping_offset(((0 as i32)) as isize))) as *mut qdf_mac_addr), ((bssid) as *const qdf_mac_addr));
        list = scm_get_scan_result(pdev, scan_filter);
        __qdf_mem_free(((scan_filter) as *mut core::ffi::c_void));
        if (((!(!(list).is_null()))) || (((!(list).is_null()) && ((!((qdf_list_size(list)) != 0)))))) {
            status = (((4 as i32)) as u32);
            break '__lbl_done;
        }
        qdf_list_peek_front(list, (((&raw mut (cur_node))) as *mut *mut list_head));
        first_node = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut scan_cache_node) };
        if ((!(first_node).is_null()) && (!((*(first_node)).entry).is_null())) {
            (*(frame)).len = ((*((*(first_node)).entry)).raw_frame).len;
            (*(frame)).ptr = ((__qdf_mem_malloc((((*(frame)).len) as u64), ((b"scm_scan_get_entry_by_mac_addr\0".as_ptr()) as *const u8), (((2368 as i32)) as u32))) as *mut u8);
            if (!(!((*(frame)).ptr).is_null())) {
                status = (((2 as i32)) as u32);
                break '__lbl_done;
            }
            qdf_mem_copy((((*(frame)).ptr) as *mut core::ffi::c_void), ((((*((*(first_node)).entry)).raw_frame).ptr) as *const core::ffi::c_void), (*(frame)).len);
        }
    } // label: done
    if !(list).is_null() {
        scm_purge_scan_results(list);
    }
    return status;
    0 as u32
}

// source line 2386
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scm_scan_get_entry_by_bssid_and_security(mut pdev: *mut wlan_objmgr_pdev, mut bssid: *mut qdf_mac_addr, mut vdev_id: u8) -> *mut scan_cache_entry {
    let mut filter: *mut scan_filter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_filter);
    let mut list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut first_node: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut scan_entry: *mut scan_cache_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_entry);
    let mut vdev: *mut wlan_objmgr_vdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_objmgr_vdev);
    '__lbl_done: {
        list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
        first_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
        cur_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
        scan_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_entry);
        filter = ((__qdf_mem_malloc((728u64), ((b"scm_scan_get_entry_by_bssid_and_security\0".as_ptr()) as *const u8), (((2397 as i32)) as u32))) as *mut scan_filter);
        if (!(!(filter).is_null())) {
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_entry);
        }
        (*(filter)).num_of_bssid = (((1 as i32)) as u8);
        qdf_copy_macaddr((((((((&raw mut (*(filter)).bssid_list)) as *mut qdf_mac_addr)).wrapping_offset(((0 as i32)) as isize))) as *mut qdf_mac_addr), ((bssid) as *const qdf_mac_addr));
        vdev = wlan_objmgr_get_vdev_by_id_from_pdev(pdev, vdev_id, (((12 as i32)) as u32));
        if (!(!(vdev).is_null())) {
            __qdf_mem_free(((filter) as *mut core::ffi::c_void));
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_entry);
        }
        (*(filter)).authmodeset = ((wlan_crypto_get_param(vdev, (0 as u32))) as u32);
        (*(filter)).ucastcipherset = ((wlan_crypto_get_param(vdev, (((1 as i32)) as u32))) as u32);
        (*(filter)).key_mgmt = ((wlan_crypto_get_param(vdev, (((7 as i32)) as u32))) as u32);
        (*(filter)).mcastcipherset = ((wlan_crypto_get_param(vdev, (((2 as i32)) as u32))) as u32);
        (*(filter)).mgmtcipherset = ((wlan_crypto_get_param(vdev, (((3 as i32)) as u32))) as u32);
        scan_filter::__bf_set_ignore_pmf_cap(((filter) as *mut scan_filter), (((1 as i32)) as u16));
        (*(filter)).mrsno_gen = wlan_vdev_get_rsno_gen_supported(vdev);
        list = scm_get_scan_result(pdev, filter);
        __qdf_mem_free(((filter) as *mut core::ffi::c_void));
        if (((!(!(list).is_null()))) || (((!(list).is_null()) && ((!((qdf_list_size(list)) != 0)))))) {
            __qdf_trace_noop((((21 as i32)) as u32), ((b"Scan entry for bssid:%pMnot found\0".as_ptr()) as *const u8), (((&raw mut (*(bssid)).bytes)) as *mut u8));
            break '__lbl_done;
        }
        qdf_list_peek_front(list, (((&raw mut (cur_node))) as *mut *mut list_head));
        first_node = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut scan_cache_node) };
        if ((!(first_node).is_null()) && (!((*(first_node)).entry).is_null())) {
            scan_entry = util_scan_copy_cache_entry((*(first_node)).entry);
        }
    } // label: done
    if !(list).is_null() {
        scm_purge_scan_results(list);
    }
    wlan_objmgr_vdev_release_ref(vdev, (((12 as i32)) as u32));
    return scan_entry;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_entry)
}

// source line 2447
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scm_get_mld_addr_by_link_addr(mut pdev: *mut wlan_objmgr_pdev, mut link_addr: *mut qdf_mac_addr, mut mld_mac_addr: *mut qdf_mac_addr) -> u32 {
    let mut entry: *mut scan_cache_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_entry);
    entry = scm_scan_get_entry_by_bssid(pdev, link_addr);
    if (!(!(entry).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scan entry not found for link addr: %pM\0".as_ptr()) as *const u8), ((b"scm_get_mld_addr_by_link_addr\0".as_ptr()) as *const u8), (((&raw mut (*(link_addr)).bytes)) as *mut u8));
        return (((16 as i32)) as u32);
    }
    if qdf_is_macaddr_zero((((((&raw mut ((*(entry)).ml_info).mld_mac_addr)) as *mut qdf_mac_addr)) as *const qdf_mac_addr)) {
        util_scan_free_cache_entry(entry);
        return (((16 as i32)) as u32);
    }
    qdf_mem_copy(((mld_mac_addr) as *mut core::ffi::c_void), (((((&raw mut ((*(entry)).ml_info).mld_mac_addr)) as *mut qdf_mac_addr)) as *const core::ffi::c_void), (((6 as i32)) as u32));
    util_scan_free_cache_entry(entry);
    return (0 as u32);
}

// source line 2475
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scm_scan_get_entry_by_bssid(mut pdev: *mut wlan_objmgr_pdev, mut bssid: *mut qdf_mac_addr) -> *mut scan_cache_entry {
    let mut scan_filter: *mut scan_filter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_filter);
    let mut list: *mut qdf_list_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
    let mut first_node: *mut scan_cache_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
    let mut cur_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut entry: *mut scan_cache_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_entry);
    let mut scan_entry: *mut scan_cache_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_entry);
    '__lbl_exit: {
        list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_list_s);
        first_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_node);
        cur_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
        entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_entry);
        scan_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_entry);
        if (!(!(pdev).is_null())) {
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_entry);
        }
        scan_filter = ((__qdf_mem_malloc((728u64), ((b"scm_scan_get_entry_by_bssid\0".as_ptr()) as *const u8), (((2487 as i32)) as u32))) as *mut scan_filter);
        if (!(!(scan_filter).is_null())) {
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_entry);
        }
        (*(scan_filter)).num_of_bssid = (((1 as i32)) as u8);
        qdf_mem_copy((((((&raw mut ((*((((&raw mut (*(scan_filter)).bssid_list)) as *mut qdf_mac_addr)).wrapping_offset(((0 as i32)) as isize))).bytes)) as *mut u8)) as *mut core::ffi::c_void), ((bssid) as *const core::ffi::c_void), (((6u64)) as u32));
        list = scm_get_scan_result(pdev, scan_filter);
        __qdf_mem_free(((scan_filter) as *mut core::ffi::c_void));
        if (((!(!(list).is_null()))) || ((!((qdf_list_size(list)) != 0)))) {
            __qdf_trace_noop((((21 as i32)) as u32), ((b"Scan entry for bssid: %pM not found\0".as_ptr()) as *const u8), (((&raw mut (*(bssid)).bytes)) as *mut u8));
            break '__lbl_exit;
        }
        qdf_list_peek_front(list, (((&raw mut (cur_node))) as *mut *mut list_head));
        first_node = { {
}
(((((((cur_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut scan_cache_node) };
        if ((!(first_node).is_null()) && (!((*(first_node)).entry).is_null())) {
            entry = (*(first_node)).entry;
            scan_entry = util_scan_copy_cache_entry(entry);
        }
    } // label: exit
    if !(list).is_null() {
        scm_purge_scan_results(list);
    }
    return scan_entry;
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_cache_entry)
}

// source line 2517
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scm_scan_entries_contain_cmn_akm(mut entry1: *mut scan_cache_entry, mut entry2: *mut scan_cache_entry) -> bool {
    let mut akm_type: u32 = 0 as u32;
    let mut key_mgmt: u32 = 0 as u32;
    let mut entry1_sec_info: *mut security_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut security_info);
    let mut entry2_sec_info: *mut security_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut security_info);
    if (((!(!(((*(entry1)).ie_list).rsn).is_null()))) && ((!(!(((*(entry2)).ie_list).rsn).is_null())))) {
        return ((1 as i32)) != 0;
    }
    if (((!(!(((*(entry1)).ie_list).rsn).is_null()))) || ((!(!(((*(entry2)).ie_list).rsn).is_null())))) {
        return ((0 as i32)) != 0;
    }
    entry1_sec_info = (((&raw mut (*(entry1)).neg_sec_info)) as *mut security_info);
    entry2_sec_info = (((&raw mut (*(entry2)).neg_sec_info)) as *mut security_info);
    if (((((*(entry1_sec_info)).rsn_gen_selected) as i32)) != ((((*(entry2_sec_info)).rsn_gen_selected) as i32))) {
        __qdf_trace_noop((((21 as i32)) as u32), ((b"RSN generation mismatch %x %x\0".as_ptr()) as *const u8), (((*(entry1_sec_info)).rsn_gen_selected) as i32), (((*(entry2_sec_info)).rsn_gen_selected) as i32));
        return ((0 as i32)) != 0;
    }
    if ((((((((*(entry1_sec_info)).rsn_caps) as i32)) & ((128 as i32)))) ^ ((((((*(entry2_sec_info)).rsn_caps) as i32)) & ((128 as i32)))))) != 0 {
        __qdf_trace_noop((((21 as i32)) as u32), ((b"MFPC capability is not equal 0x%x, 0x%x\0".as_ptr()) as *const u8), (((*(entry1_sec_info)).rsn_caps) as i32), (((*(entry2_sec_info)).rsn_caps) as i32));
        return ((0 as i32)) != 0;
    }
    if (!((((((*(entry1_sec_info)).ucastcipherset) & ((*(entry2_sec_info)).ucastcipherset))) != ((0 as u32))))) {
        __qdf_trace_noop((((21 as i32)) as u32), ((b"Intersected UC cipher bitmap NULL 0x%x, 0x%x\0".as_ptr()) as *const u8), (*(entry1_sec_info)).ucastcipherset, (*(entry2_sec_info)).ucastcipherset);
        return ((0 as i32)) != 0;
    }
    if (!((((((*(entry1_sec_info)).mcastcipherset) & ((*(entry2_sec_info)).mcastcipherset))) != ((0 as u32))))) {
        __qdf_trace_noop((((21 as i32)) as u32), ((b"Intersected MC cipher bitmap NULL 0x%x, 0x%x\0".as_ptr()) as *const u8), (*(entry1_sec_info)).mcastcipherset, (*(entry2_sec_info)).mcastcipherset);
        return ((0 as i32)) != 0;
    }
    key_mgmt = (*(entry1_sec_info)).key_mgmt;
    akm_type = wlan_crypto_get_secure_akm_available(key_mgmt);
    if ((akm_type) == ((((29 as i32)) as u32))) {
        __qdf_trace_noop((((21 as i32)) as u32), ((b"No matching AKM 0x%x\0".as_ptr()) as *const u8), key_mgmt);
        return ((0 as i32)) != 0;
    } else {
        if (!(((((*(entry2_sec_info)).key_mgmt) & ((((((1 as i32)) << ((akm_type) as u32))) as u32)))) != 0)) {
            __qdf_trace_noop((((21 as i32)) as u32), ((b"Intersected AKM bitmap NULL 0x%x, 0x%x\0".as_ptr()) as *const u8), (*(entry1_sec_info)).key_mgmt, (*(entry2_sec_info)).key_mgmt);
            return ((0 as i32)) != 0;
        } else {
            key_mgmt = (0 as u32);
            { let __old = key_mgmt; let __nv = (__old | ((((((1 as i32)) << ((akm_type) as u32))) as u32))); key_mgmt = __nv; __nv };
        }
    }
    if (!((((((((((key_mgmt) & ((((1024 as i32)) as u32)))) != 0) || ((((key_mgmt) & ((((2048 as i32)) as u32)))) != 0))) || ((((key_mgmt) & ((((134217728 as i32)) as u32)))) != 0))) || ((((key_mgmt) & ((((268435456 as i32)) as u32)))) != 0)))) {
        return ((1 as i32)) != 0;
    }
    if (((((util_scan_entry_sae_h2e_capable(entry1)) as i32)) ^ (((util_scan_entry_sae_h2e_capable(entry2)) as i32)))) != 0 {
        __qdf_trace_noop((((21 as i32)) as u32), ((b"SAE-H2E capability mismatch\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

