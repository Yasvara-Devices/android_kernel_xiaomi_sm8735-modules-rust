// ===========================================================================
// LAYER 1: Module Core Logic — dph_hash_table
// Source: qcom/opensource/wlan/qcacld-3.0/core/mac/src/dph/dph_hash_table.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 39
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dph_hash_table_init(mut mac: *mut mac_context, mut hash_table: *mut dph_hash_table) {
    let mut i: u16 = 0 as u16;
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(hash_table)).size) as i32)))) { break '__kf_loop_1; }
            (*((*(hash_table)).pHashTable).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDphHashNode);
        }
    }
    {
        i = (0 as u16);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(hash_table)).size) as i32)))) { break '__kf_loop_2; }
            sDphHashNode::__bf_set_valid((((((*(hash_table)).pDphNodeArray).wrapping_offset((i) as isize))) as *mut sDphHashNode), (0 as u8));
            sDphHashNode::__bf_set_added((((((*(hash_table)).pDphNodeArray).wrapping_offset((i) as isize))) as *mut sDphHashNode), (0 as u8));
            ((*((*(hash_table)).pDphNodeArray).wrapping_offset((i) as isize))).assocId = i;
        }
    }
}

// source line 73
unsafe extern "C" fn hash_function(mut mac: *mut mac_context, mut staAddr: *mut u8, mut numSta: u16) -> u16 {
    let mut i: i32 = 0 as i32;
    let mut sum: u16 = (0 as u16);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
            { let __old = sum; let __nv = __old.wrapping_add((((((*(staAddr).wrapping_offset((i) as isize))) as i32)) as u16)); sum = __nv; __nv };
        }
    }
    return (({ let __a: i32 = ((sum) as i32); let __b: i32 = ((numSta) as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) as u16);
}

// source line 104
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dph_lookup_hash_entry(mut mac: *mut mac_context, mut staAddr: *mut u8, mut pAssocId: *mut u16, mut hash_table: *mut dph_hash_table) -> *mut sDphHashNode {
    let mut ptr: *mut sDphHashNode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDphHashNode);
    let mut index: u16 = hash_function(mac, staAddr, (*(hash_table)).size);
    if (!(!((*(hash_table)).pHashTable).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pHashTable is NULL\0".as_ptr()) as *const u8), ((b"dph_lookup_hash_entry\0".as_ptr()) as *const u8));
        return ptr;
    }
    {
        ptr = (*((*(hash_table)).pHashTable).wrapping_offset((index) as isize));
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut sDphHashNode = (*(ptr)).next; ptr = __v; __v }; }
            if !(!(ptr).is_null()) { break '__kf_loop_1; }
            if (dph_compare_mac_addr(staAddr, (((&raw mut (*(ptr)).staAddr)) as *mut u8))) != 0 {
                (*(pAssocId)) = (*(ptr)).assocId;
                break '__kf_loop_1;
            }
        }
    }
    return ptr;
}

// source line 145
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dph_lookup_hash_entry_by_mld_addr(mut mac: *mut mac_context, mut mld_addr: *mut u8, mut pAssocId: *mut u16, mut hash_table: *mut dph_hash_table) -> *mut sDphHashNode {
    let mut ptr: *mut sDphHashNode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDphHashNode);
    let mut i: u16 = (0 as u16);
    if (!(!((*(hash_table)).pHashTable).is_null())) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: pHashTable is NULL\0".as_ptr()) as *const u8), ((b"dph_lookup_hash_entry_by_mld_addr\0".as_ptr()) as *const u8));
        return ptr;
    }
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((((*(hash_table)).size) as i32)))) { break '__kf_loop_1; }
            {
                ptr = (*((*(hash_table)).pHashTable).wrapping_offset((i) as isize));
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut sDphHashNode = (*(ptr)).next; ptr = __v; __v }; }
                    if !(!(ptr).is_null()) { break '__kf_loop_2; }
                    if (dph_compare_mac_addr(mld_addr, (((&raw mut (*(ptr)).mld_addr)) as *mut u8))) != 0 {
                        (*(pAssocId)) = (*(ptr)).assocId;
                        return ptr;
                    }
                }
            }
        }
    }
    return ptr;
}

// source line 189
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dph_get_hash_entry(mut mac: *mut mac_context, mut peerIdx: u16, mut hash_table: *mut dph_hash_table) -> *mut sDphHashNode {
    if ((((peerIdx) as i32)) < ((((*(hash_table)).size) as i32))) {
        if (sDphHashNode::__bf_get_added((((((*(hash_table)).pDphNodeArray).wrapping_offset((peerIdx) as isize))) as *const sDphHashNode))) != 0 {
            return (((((*(hash_table)).pDphNodeArray).wrapping_offset((peerIdx) as isize))) as *mut sDphHashNode);
        } else {
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDphHashNode);
        }
    } else {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDphHashNode);
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDphHashNode)
}

// source line 202
#[inline(always)]
unsafe extern "C" fn get_node(mut mac: *mut mac_context, mut assocId: u8, mut hash_table: *mut dph_hash_table) -> *mut sDphHashNode {
    return (((((*(hash_table)).pDphNodeArray).wrapping_offset((assocId) as isize))) as *mut sDphHashNode);
}

// source line 220
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dph_init_sta_state(mut mac: *mut mac_context, mut staAddr: *mut u8, mut assocId: u16, mut hash_table: *mut dph_hash_table) -> *mut sDphHashNode {
    let mut sta: *mut sDphHashNode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDphHashNode);
    let mut pnext: *mut sDphHashNode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDphHashNode);
    if ((((assocId) as i32)) >= ((((*(hash_table)).size) as i32))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid Assoc Id %d\0".as_ptr()) as *const u8), ((b"dph_init_sta_state\0".as_ptr()) as *const u8), ((assocId) as i32));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDphHashNode);
    }
    sta = get_node(mac, ((assocId) as u8), hash_table);
    pnext = (*(sta)).next;
    qdf_mem_zero(((((sta) as *mut u8)) as *mut core::ffi::c_void), (((1248u64)) as u32));
    (*(sta)).next = pnext;
    (*(sta)).assocId = assocId;
    qdf_mem_copy((((((&raw mut (*(sta)).staAddr)) as *mut u8)) as *mut core::ffi::c_void), ((staAddr) as *const core::ffi::c_void), (((6u64)) as u32));
    sDphHashNode::__bf_set_added(((sta) as *mut sDphHashNode), (((1 as i32)) as u8));
    (*(sta)).is_disassoc_deauth_in_progress = (0 as u8);
    (*(sta)).sta_deletion_in_progress = ((0 as i32)) != 0;
    sDphHashNode::__bf_set_valid(((sta) as *mut sDphHashNode), (((1 as i32)) as u8));
    return sta;
}

// source line 269
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dph_add_hash_entry(mut mac: *mut mac_context, mut staAddr: *mut u8, mut assocId: u16, mut hash_table: *mut dph_hash_table) -> *mut sDphHashNode {
    let mut ptr: *mut sDphHashNode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDphHashNode);
    let mut node: *mut sDphHashNode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDphHashNode);
    let mut index: u16 = hash_function(mac, staAddr, (*(hash_table)).size);
    __qdf_trace_noop((((53 as i32)) as u32), ((b"assocId: %d index: %d STA addr: %pM\0".as_ptr()) as *const u8), ((assocId) as i32), ((index) as i32), staAddr);
    if ((((assocId) as i32)) >= ((((*(hash_table)).size) as i32))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid STA id %d\0".as_ptr()) as *const u8), ((b"dph_add_hash_entry\0".as_ptr()) as *const u8), ((assocId) as i32));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDphHashNode);
    }
    if (sDphHashNode::__bf_get_added((((((*(hash_table)).pDphNodeArray).wrapping_offset((assocId) as isize))) as *const sDphHashNode))) != 0 {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: already added STA %d\0".as_ptr()) as *const u8), ((b"dph_add_hash_entry\0".as_ptr()) as *const u8), ((assocId) as i32));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDphHashNode);
    }
    {
        ptr = (*((*(hash_table)).pHashTable).wrapping_offset((index) as isize));
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut sDphHashNode = (*(ptr)).next; ptr = __v; __v }; }
            if !(!(ptr).is_null()) { break '__kf_loop_1; }
            if ((ptr) == ((*(ptr)).next)) {
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Infinite Loop\0".as_ptr()) as *const u8), ((b"dph_add_hash_entry\0".as_ptr()) as *const u8));
                return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDphHashNode);
            }
            if (((((dph_compare_mac_addr(staAddr, (((&raw mut (*(ptr)).staAddr)) as *mut u8))) as i32)) != 0) || ((((((*(ptr)).assocId) as i32)) == (((assocId) as i32))))) {
                break '__kf_loop_1;
            }
        }
    }
    if !(ptr).is_null() {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: assocId %d hashIndex %d entry exists\0".as_ptr()) as *const u8), ((b"dph_add_hash_entry\0".as_ptr()) as *const u8), ((assocId) as i32), ((index) as i32));
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDphHashNode);
    } else {
        if ((dph_init_sta_state(mac, staAddr, assocId, hash_table)) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sDphHashNode))) {
            qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: could not Init STA id: %d\0".as_ptr()) as *const u8), ((b"dph_add_hash_entry\0".as_ptr()) as *const u8), ((assocId) as i32));
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDphHashNode);
        }
        ((*((*(hash_table)).pDphNodeArray).wrapping_offset((assocId) as isize))).next = (*((*(hash_table)).pHashTable).wrapping_offset((index) as isize));
        (*((*(hash_table)).pHashTable).wrapping_offset((index) as isize)) = (((((*(hash_table)).pDphNodeArray).wrapping_offset((assocId) as isize))) as *mut sDphHashNode);
        node = (*((*(hash_table)).pHashTable).wrapping_offset((index) as isize));
        return node;
    }
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDphHashNode)
}

// source line 341
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dph_delete_hash_entry(mut mac: *mut mac_context, mut staAddr: *mut u8, mut assocId: u16, mut hash_table: *mut dph_hash_table) -> u32 {
    let mut ptr: *mut sDphHashNode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDphHashNode);
    let mut prev: *mut sDphHashNode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDphHashNode);
    let mut index: u16 = hash_function(mac, staAddr, (*(hash_table)).size);
    __qdf_trace_noop((((53 as i32)) as u32), ((b"assocId: %d index: %d STA addr: %pM\0".as_ptr()) as *const u8), ((assocId) as i32), ((index) as i32), staAddr);
    if ((((assocId) as i32)) >= ((((*(hash_table)).size) as i32))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: invalid STA id %d\0".as_ptr()) as *const u8), ((b"dph_delete_hash_entry\0".as_ptr()) as *const u8), ((assocId) as i32));
        return (((16 as i32)) as u32);
    }
    if ((((sDphHashNode::__bf_get_added((((((*(hash_table)).pDphNodeArray).wrapping_offset((assocId) as isize))) as *const sDphHashNode))) as i32)) == ((0 as i32))) {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: STA %d never added\0".as_ptr()) as *const u8), ((b"dph_delete_hash_entry\0".as_ptr()) as *const u8), ((assocId) as i32));
        return (((16 as i32)) as u32);
    }
    {
        { { let __v: *mut sDphHashNode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDphHashNode); prev = __v; __v }; { let __v: *mut sDphHashNode = (*((*(hash_table)).pHashTable).wrapping_offset((index) as isize)); ptr = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut sDphHashNode = ptr; prev = __v; __v }; { let __v: *mut sDphHashNode = (*(ptr)).next; ptr = __v; __v } }; }
            if !(!(ptr).is_null()) { break '__kf_loop_1; }
            if (dph_compare_mac_addr(staAddr, (((&raw mut (*(ptr)).staAddr)) as *mut u8))) != 0 {
                break '__kf_loop_1;
            }
            if ((prev) == (ptr)) {
                qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Infinite Loop\0".as_ptr()) as *const u8), ((b"dph_delete_hash_entry\0".as_ptr()) as *const u8));
                return (((16 as i32)) as u32);
            }
        }
    }
    if !(ptr).is_null() {
        sDphHashNode::__bf_set_valid(((ptr) as *mut sDphHashNode), (0 as u8));
        memset((((((&raw mut (*(ptr)).staAddr)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (6u64));
        if ((prev) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sDphHashNode))) {
            (*((*(hash_table)).pHashTable).wrapping_offset((index) as isize)) = (*(ptr)).next;
        } else {
            (*(prev)).next = (*(ptr)).next;
        }
        sDphHashNode::__bf_set_added(((ptr) as *mut sDphHashNode), (0 as u8));
        (*(ptr)).is_disassoc_deauth_in_progress = (0 as u8);
        (*(ptr)).sta_deletion_in_progress = ((0 as i32)) != 0;
        sDphHashNode::__bf_set_ocv_enabled(((ptr) as *mut sDphHashNode), (0 as u8));
        (*(ptr)).last_ocv_done_freq = (0 as u32);
        (*(ptr)).next = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sDphHashNode);
    } else {
        qdf_trace_msg((((53 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Entry not present STA addr: %pM\0".as_ptr()) as *const u8), ((b"dph_delete_hash_entry\0".as_ptr()) as *const u8), staAddr);
        return (((16 as i32)) as u32);
    }
    return (0 as u32);
}

