// ===========================================================================
// LAYER 1: Module Core Logic — wlan_scan_11d
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/scan/core/src/wlan_scan_11d.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 41
unsafe extern "C" fn wlan_pdevid_get_cc_db(mut psoc: *mut wlan_objmgr_psoc, mut pdev_id: u8) -> *mut scan_country_code_db {
    let mut scan_obj: *mut wlan_scan_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_scan_obj);
    if ((((pdev_id) as i32)) > ((1 as i32))) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid pdev_id %d\0".as_ptr()) as *const u8), ((b"wlan_pdevid_get_cc_db\0".as_ptr()) as *const u8), ((pdev_id) as i32));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_country_code_db);
    }
    scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"wlan_pdevid_get_cc_db\0".as_ptr()) as *const u8), (((50 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_country_code_db);
    }
    return (((((*(scan_obj)).cc_db).wrapping_offset((pdev_id) as isize))) as *mut scan_country_code_db);
}

// source line 65
unsafe extern "C" fn wlan_pdev_get_cc_db(mut psoc: *mut wlan_objmgr_psoc, mut pdev: *mut wlan_objmgr_pdev) -> *mut scan_country_code_db {
    let mut pdev_id: u8 = 0 as u8;
    if (!(!(pdev).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pdev is NULL\0".as_ptr()) as *const u8), ((b"wlan_pdev_get_cc_db\0".as_ptr()) as *const u8));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_country_code_db);
    }
    pdev_id = wlan_objmgr_pdev_get_pdev_id(pdev);
    return wlan_pdevid_get_cc_db(psoc, pdev_id);
}

// source line 86
unsafe extern "C" fn scm_11d_elected_country_algo_fcc(mut cc_db: *mut scan_country_code_db) -> bool {
    let mut i: u8 = 0 as u8;
    let mut country_idx: u8 = 0 as u8;
    let mut max_votes: u16 = 0 as u16;
    let mut found: bool = false;
    '__lbl_algo_done: {
        found = ((0 as i32)) != 0;
        if (!(((*(cc_db)).num_country_codes) != 0)) {
            qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No AP with 11d Country code is present in scan list\0".as_ptr()) as *const u8), ((b"scm_11d_elected_country_algo_fcc\0".as_ptr()) as *const u8));
            return ((0 as i32)) != 0;
        }
        max_votes = ((*((((&raw mut (*(cc_db)).votes)) as *mut scan_country_code_votes)).wrapping_offset(((0 as i32)) as isize))).votes;
        if wlan_reg_is_us((((&raw mut ((*((((&raw mut (*(cc_db)).votes)) as *mut scan_country_code_votes)).wrapping_offset(((0 as i32)) as isize))).cc)) as *mut u8)) {
            found = ((1 as i32)) != 0;
            country_idx = (0 as u8);
            break '__lbl_algo_done;
        } else {
            if ((((max_votes) as i32)) >= ((3 as i32))) {
                found = ((1 as i32)) != 0;
                country_idx = (0 as u8);
            }
        }
        {
            i = (((1 as i32)) as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((((*(cc_db)).num_country_codes) as i32)))) { break '__kf_loop_1; }
                if wlan_reg_is_us((((&raw mut ((*((((&raw mut (*(cc_db)).votes)) as *mut scan_country_code_votes)).wrapping_offset((i) as isize))).cc)) as *mut u8)) {
                    found = ((1 as i32)) != 0;
                    country_idx = i;
                    break '__lbl_algo_done;
                }
                if ((((((max_votes) as i32)) < (((((*((((&raw mut (*(cc_db)).votes)) as *mut scan_country_code_votes)).wrapping_offset((i) as isize))).votes) as i32)))) && (((((((*((((&raw mut (*(cc_db)).votes)) as *mut scan_country_code_votes)).wrapping_offset((i) as isize))).votes) as i32)) >= ((3 as i32))))) {
                    __qdf_trace_noop((((21 as i32)) as u32), ((b"Votes for Country %c%c : %d\0".as_ptr()) as *const u8), (((*((((&raw mut ((*((((&raw mut (*(cc_db)).votes)) as *mut scan_country_code_votes)).wrapping_offset((i) as isize))).cc)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut ((*((((&raw mut (*(cc_db)).votes)) as *mut scan_country_code_votes)).wrapping_offset((i) as isize))).cc)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), ((((*((((&raw mut (*(cc_db)).votes)) as *mut scan_country_code_votes)).wrapping_offset((i) as isize))).votes) as i32));
                    max_votes = ((*((((&raw mut (*(cc_db)).votes)) as *mut scan_country_code_votes)).wrapping_offset((i) as isize))).votes;
                    country_idx = i;
                    found = ((1 as i32)) != 0;
                }
            }
        }
    } // label: algo_done
    if found {
        qdf_mem_copy((((((&raw mut (*(cc_db)).elected_cc)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*((((&raw mut (*(cc_db)).votes)) as *mut scan_country_code_votes)).wrapping_offset((country_idx) as isize))).cc)) as *mut u8)) as *const core::ffi::c_void), (((3 as i32)) as u32));
        __qdf_trace_noop((((21 as i32)) as u32), ((b"Selected Country is %c%c With count %d\0".as_ptr()) as *const u8), (((*((((&raw mut ((*((((&raw mut (*(cc_db)).votes)) as *mut scan_country_code_votes)).wrapping_offset((country_idx) as isize))).cc)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut ((*((((&raw mut (*(cc_db)).votes)) as *mut scan_country_code_votes)).wrapping_offset((country_idx) as isize))).cc)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), ((((*((((&raw mut (*(cc_db)).votes)) as *mut scan_country_code_votes)).wrapping_offset((country_idx) as isize))).votes) as i32));
    }
    return found;
    false
}

// source line 149
unsafe extern "C" fn scm_11d_elected_country_info(mut cc_db: *mut scan_country_code_db) -> bool {
    let mut i: u8 = 0 as u8;
    let mut j: u8 = (0 as u8);
    let mut max_votes: u8 = 0 as u8;
    if (!(((*(cc_db)).num_country_codes) != 0)) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No AP with 11d Country code is present in scan list\0".as_ptr()) as *const u8), ((b"scm_11d_elected_country_info\0".as_ptr()) as *const u8));
        return ((0 as i32)) != 0;
    }
    max_votes = ((((*((((&raw mut (*(cc_db)).votes)) as *mut scan_country_code_votes)).wrapping_offset(((0 as i32)) as isize))).votes) as u8);
    {
        i = (((1 as i32)) as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(cc_db)).num_country_codes) as i32)))) { break '__kf_loop_1; }
            if ((((max_votes) as i32)) < (((((*((((&raw mut (*(cc_db)).votes)) as *mut scan_country_code_votes)).wrapping_offset((i) as isize))).votes) as i32))) {
                __qdf_trace_noop((((21 as i32)) as u32), ((b"Votes for Country %c%c : %d\0".as_ptr()) as *const u8), (((*((((&raw mut ((*((((&raw mut (*(cc_db)).votes)) as *mut scan_country_code_votes)).wrapping_offset((i) as isize))).cc)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut ((*((((&raw mut (*(cc_db)).votes)) as *mut scan_country_code_votes)).wrapping_offset((i) as isize))).cc)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), ((((*((((&raw mut (*(cc_db)).votes)) as *mut scan_country_code_votes)).wrapping_offset((i) as isize))).votes) as i32));
                max_votes = ((((*((((&raw mut (*(cc_db)).votes)) as *mut scan_country_code_votes)).wrapping_offset((i) as isize))).votes) as u8);
                j = i;
            }
        }
    }
    qdf_mem_copy((((((&raw mut (*(cc_db)).elected_cc)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut ((*((((&raw mut (*(cc_db)).votes)) as *mut scan_country_code_votes)).wrapping_offset((j) as isize))).cc)) as *mut u8)) as *const core::ffi::c_void), (((3 as i32)) as u32));
    __qdf_trace_noop((((21 as i32)) as u32), ((b"Selected Country is %c%c With count %d\0".as_ptr()) as *const u8), (((*((((&raw mut ((*((((&raw mut (*(cc_db)).votes)) as *mut scan_country_code_votes)).wrapping_offset((j) as isize))).cc)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut ((*((((&raw mut (*(cc_db)).votes)) as *mut scan_country_code_votes)).wrapping_offset((j) as isize))).cc)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), ((((*((((&raw mut (*(cc_db)).votes)) as *mut scan_country_code_votes)).wrapping_offset((j) as isize))).votes) as i32));
    return ((1 as i32)) != 0;
}

// source line 197
unsafe extern "C" fn scm_11d_set_country_code(mut pdev: *mut wlan_objmgr_pdev, mut elected_cc: *mut u8, mut current_cc: *mut u8) -> bool {
    __qdf_trace_noop((((21 as i32)) as u32), ((b"elected country %c%c, current country %c%c\0".as_ptr()) as *const u8), (((*(elected_cc).wrapping_offset(((0 as i32)) as isize))) as i32), (((*(elected_cc).wrapping_offset(((1 as i32)) as isize))) as i32), (((*(current_cc).wrapping_offset(((0 as i32)) as isize))) as i32), (((*(current_cc).wrapping_offset(((1 as i32)) as isize))) as i32));
    if (!((qdf_mem_cmp(((elected_cc) as *const core::ffi::c_void), ((current_cc) as *const core::ffi::c_void), (((3 as i32)) as u64))) != 0)) {
        return ((1 as i32)) != 0;
    }
    wlan_reg_set_11d_country(pdev, elected_cc);
    return ((1 as i32)) != 0;
}

// source line 216
unsafe extern "C" fn scm_11d_reset_cc_db(mut cc_db: *mut scan_country_code_db) {
    qdf_mem_zero((((((&raw mut (*(cc_db)).votes)) as *mut scan_country_code_votes)) as *mut core::ffi::c_void), (((600u64)) as u32));
    qdf_mem_zero((((((&raw mut (*(cc_db)).elected_cc)) as *mut u8)) as *mut core::ffi::c_void), (((3u64)) as u32));
    (*(cc_db)).num_country_codes = (0 as u8);
}

// source line 223
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scm_11d_cc_db_init(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut cc_db: *mut scan_country_code_db = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_country_code_db);
    let mut scan_obj: *mut wlan_scan_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_scan_obj);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"scm_11d_cc_db_init\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"scm_11d_cc_db_init\0".as_ptr()) as *const u8), (((233 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scan_obj is NULL\0".as_ptr()) as *const u8), ((b"scm_11d_cc_db_init\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    cc_db = ((qdf_mem_malloc_atomic_fl((604 as u64), ((b"scm_11d_cc_db_init\0".as_ptr()) as *const u8), (((240 as i32)) as u32))) as *mut scan_country_code_db);
    if (!(!(cc_db).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: alloc country code db error\0".as_ptr()) as *const u8), ((b"scm_11d_cc_db_init\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    qdf_mem_zero(((cc_db) as *mut core::ffi::c_void), (((604 as u64)) as u32));
    (*(scan_obj)).cc_db = cc_db;
    return (0 as u32);
}

// source line 254
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scm_11d_cc_db_deinit(mut psoc: *mut wlan_objmgr_psoc) -> u32 {
    let mut scan_obj: *mut wlan_scan_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_scan_obj);
    if (!(!(psoc).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: psoc is NULL\0".as_ptr()) as *const u8), ((b"scm_11d_cc_db_deinit\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    scan_obj = wlan_psoc_get_scan_obj_fl(psoc, ((b"scm_11d_cc_db_deinit\0".as_ptr()) as *const u8), (((263 as i32)) as u32));
    if (!(!(scan_obj).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scan_obj is NULL\0".as_ptr()) as *const u8), ((b"scm_11d_cc_db_deinit\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    __qdf_mem_free((((*(scan_obj)).cc_db) as *mut core::ffi::c_void));
    return (0 as u32);
}

// source line 283
unsafe extern "C" fn scm_11d_handle_country_info(mut arg: *mut core::ffi::c_void, mut scan_entry: *mut scan_cache_entry) -> u32 {
    let mut i: u8 = 0 as u8;
    let mut r#match: bool = ((0 as i32)) != 0;
    let mut num_country_codes: u8 = 0 as u8;
    let mut cc_ie: *mut wlan_country_ie = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_country_ie);
    let mut cc_db: *mut scan_country_code_db = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_country_code_db);
    cc_ie = util_scan_entry_country(scan_entry);
    cc_db = ((arg) as *mut scan_country_code_db);
    if (!(!(cc_db).is_null())) {
        return (((4 as i32)) as u32);
    }
    if (!(!(cc_ie).is_null())) {
        return (0 as u32);
    }
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((3 as i32)))) { break '__kf_loop_1; }
            (*((((&raw mut (*(cc_ie)).cc)) as *mut u8)).wrapping_offset((i) as isize)) = __toupper((*((((&raw mut (*(cc_ie)).cc)) as *mut u8)).wrapping_offset((i) as isize)));
        }
    }
    num_country_codes = (*(cc_db)).num_country_codes;
    {
        i = (0 as u8);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((num_country_codes) as i32)))) { break '__kf_loop_2; }
            r#match = (!((qdf_mem_cmp((((((&raw mut ((*((((&raw mut (*(cc_db)).votes)) as *mut scan_country_code_votes)).wrapping_offset((i) as isize))).cc)) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut (*(cc_ie)).cc)) as *mut u8)) as *const core::ffi::c_void), (((2 as i32)) as u64))) != 0));
            if r#match {
                break '__kf_loop_2;
            }
        }
    }
    if r#match {
        { let __lp = ((&raw mut ((*((((&raw mut (*(cc_db)).votes)) as *mut scan_country_code_votes)).wrapping_offset((i) as isize))).votes)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return (0 as u32);
    }
    if ((((num_country_codes) as i32)) >= ((100 as i32))) {
        __qdf_trace_noop((((21 as i32)) as u32), ((b"country code db already full: %d\0".as_ptr()) as *const u8), ((num_country_codes) as i32));
        return (0 as u32);
    }
    qdf_mem_copy((((((&raw mut ((*((((&raw mut (*(cc_db)).votes)) as *mut scan_country_code_votes)).wrapping_offset((num_country_codes) as isize))).cc)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(cc_ie)).cc)) as *mut u8)) as *const core::ffi::c_void), (((3 as i32)) as u32));
    ((*((((&raw mut (*(cc_db)).votes)) as *mut scan_country_code_votes)).wrapping_offset((num_country_codes) as isize))).votes = (((1 as i32)) as u16);
    { let __lp = ((&raw mut (*(cc_db)).num_country_codes)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return (0 as u32);
}

// source line 341
unsafe extern "C" fn scm_11d_dump_cc_db(mut cc_db: *mut scan_country_code_db) {
    let mut i: u32 = 0 as u32;
    let mut buf_len: u32 = 0 as u32;
    let mut num: u32 = (0 as u32);
    let mut cc: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut cc_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if (((!(!(cc_db).is_null()))) || ((!(((*(cc_db)).num_country_codes) != 0)))) {
        return;
    }
    buf_len = (((if (((((*(cc_db)).num_country_codes) as i32)) < ((100 as i32))) { (((*(cc_db)).num_country_codes) as i32) } else { (100 as i32) })) as u32);
    buf_len = ((((buf_len).wrapping_mul((((10 as i32)) as u32)))).wrapping_add((((1 as i32)) as u32)));
    cc_buf = ((__qdf_mem_malloc(((buf_len) as u64), ((b"scm_11d_dump_cc_db\0".as_ptr()) as *const u8), (((351 as i32)) as u32))) as *mut u8);
    if (!(!(cc_buf).is_null())) {
        return;
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(cc_db)).num_country_codes) as u32)))) { break '__kf_loop_1; }
            cc = (((&raw mut ((*((((&raw mut (*(cc_db)).votes)) as *mut scan_country_code_votes)).wrapping_offset((i) as isize))).cc)) as *mut u8);
            { let __old = num; let __nv = __old.wrapping_add(((scnprintf((cc_buf).wrapping_offset((num) as isize), ((((buf_len).wrapping_sub(num))) as u64), ((b" %c%c:%d\0".as_ptr()) as *const u8), (((*(cc).wrapping_offset(((0 as i32)) as isize))) as i32), (((*(cc).wrapping_offset(((1 as i32)) as isize))) as i32), ((((*((((&raw mut (*(cc_db)).votes)) as *mut scan_country_code_votes)).wrapping_offset((i) as isize))).votes) as i32))) as u32)); num = __nv; __nv };
        }
    }
    __qdf_trace_noop((((21 as i32)) as u32), ((b"%s\0".as_ptr()) as *const u8), cc_buf);
    __qdf_mem_free(((cc_buf) as *mut core::ffi::c_void));
}

// source line 364
#[unsafe(no_mangle)]
pub unsafe extern "C" fn scm_11d_decide_country_code(mut vdev: *mut wlan_objmgr_vdev) {
    let mut current_cc: [u8; 3] = core::mem::zeroed::<[u8; 3]>();
    let mut found: bool = false;
    let mut cc_db: *mut scan_country_code_db = (core::ptr::null_mut::<core::ffi::c_void>() as *mut scan_country_code_db);
    let mut pdev: *mut wlan_objmgr_pdev = wlan_vdev_get_pdev(vdev);
    let mut psoc: *mut wlan_objmgr_psoc = wlan_pdev_get_psoc(pdev);
    if (!(wlan_reg_11d_enabled_on_host(psoc))) {
        return;
    }
    if (((0 as u32)) == (ucfg_reg_get_cc_and_src(psoc, (((&raw mut (current_cc))) as *mut u8)))) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fail to get current country code\0".as_ptr()) as *const u8), ((b"scm_11d_decide_country_code\0".as_ptr()) as *const u8));
        return;
    }
    cc_db = wlan_pdev_get_cc_db(psoc, pdev);
    if (!(!(cc_db).is_null())) {
        qdf_trace_msg((((21 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: scan_db is NULL\0".as_ptr()) as *const u8), ((b"scm_11d_decide_country_code\0".as_ptr()) as *const u8));
        return;
    }
    scm_iterate_scan_db(pdev, Some(scm_11d_handle_country_info), ((cc_db) as *mut core::ffi::c_void));
    scm_11d_dump_cc_db(cc_db);
    if (((((wlan_reg_is_us((((&raw mut (current_cc))) as *mut u8))) as i32)) != 0) || ((((wlan_reg_is_world((((&raw mut (current_cc))) as *mut u8))) as i32)) != 0)) {
        found = scm_11d_elected_country_algo_fcc(cc_db);
    } else {
        found = scm_11d_elected_country_info(cc_db);
    }
    if found {
        scm_11d_set_country_code(pdev, (((&raw mut (*(cc_db)).elected_cc)) as *mut u8), (((&raw mut (current_cc))) as *mut u8));
    }
    scm_11d_reset_cc_db(cc_db);
}

