// ===========================================================================
// LAYER 1: Module Core Logic — rmnet_offload_engine
// Source: qcom/opensource/datarmnet-ext/offload/rmnet_offload_engine.c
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
    pub static mut rmnet_offload_flow_table: [hlist_head; 32] = unsafe { { let mut __init: [hlist_head; 32] = core::mem::zeroed();
{ let mut __ri_1: usize = 0; while __ri_1 <= 31 {
__init[__ri_1].first = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
__ri_1 += 1; } }
__init } };
    pub static rmnet_offload_engine_hook: rmnet_module_hook_register_info = unsafe { { let mut __init: rmnet_module_hook_register_info = core::mem::zeroed();
__init.hooknum = (1 as i32);
__init.func = ((rmnet_offload_engine_chain_flush as *const ()) as *mut core::ffi::c_void);
__init } };
}
use __globals::rmnet_offload_flow_table;
use __globals::rmnet_offload_engine_hook;

// source line 28
unsafe extern "C" fn rmnet_offload_engine_flush_by_protocol(mut l4_proto: u8, mut flush_list: *mut list_head) -> u32 {
    let mut flow_cursor: *mut rmnet_offload_flow = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_offload_flow);
    let mut bkt_cursor: i32 = 0 as i32;
    let mut flushed: u32 = (0 as u32);
    {
        { { let __v: i32 = (0 as i32); bkt_cursor = __v; __v }; { let __v: *mut rmnet_offload_flow = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_offload_flow); flow_cursor = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = bkt_cursor; let __nv = (__old).wrapping_add(1); bkt_cursor = __nv; __old }; }
            if !(((((flow_cursor) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_offload_flow)))) && (((((bkt_cursor) as u64)) < ((32 as u64)))))) { break '__kf_loop_1; }
            {
                flow_cursor = { let mut ____ptr: *mut hlist_node = (*((((((((&raw mut (rmnet_offload_flow_table))) as *mut hlist_head)).wrapping_offset((bkt_cursor) as isize))) as *mut hlist_head))).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_offload_flow) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_offload_flow) }) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut rmnet_offload_flow = { let mut ____ptr: *mut hlist_node = ((*(flow_cursor)).rof_flow_list).next;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_offload_flow) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_offload_flow) }) }; flow_cursor = __v; __v }; }
                    if !(!(flow_cursor).is_null()) { break '__kf_loop_2; }
                    if ((((((*(flow_cursor)).rof_pkts_held) as i32)) != 0) && (((((((*(flow_cursor)).rof_hdrs).roh_trans_proto) as i32)) == (((l4_proto) as i32))))) {
                        { let __old = flushed; let __nv = (__old).wrapping_add(1); flushed = __nv; __old };
                        rmnet_offload_engine_flush_flow(flow_cursor, flush_list);
                    }
                }
            }
        }
    }
    return flushed;
}

// source line 48
unsafe extern "C" fn rmnet_offload_engine_optimize_protocol(mut l4_proto: u8) -> bool {
    let mut engine_mode: u64 = rmnet_offload_knob_get((((2 as i32)) as u32));
    if ((engine_mode) == ((0 as u64))) {
        return ((1 as i32)) != 0;
    }
    if ((((engine_mode) == ((((1 as i32)) as u64)))) && (((((l4_proto) as i32)) == ((6 as i32))))) {
        return ((1 as i32)) != 0;
    }
    if ((((engine_mode) == ((((2 as i32)) as u64)))) && (((((l4_proto) as i32)) == ((17 as i32))))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 68
unsafe extern "C" fn rmnet_offload_engine_ip_mismatch(mut flow: *mut rmnet_offload_flow, mut pkt: *mut rmnet_offload_info) -> bool {
    if (!(((*(flow)).rof_pkts_held) != 0)) {
        return ((0 as i32)) != 0;
    }
    if ((((((*(pkt)).roi_hdrs).roh_ip_proto) as i32)) == ((4 as i32))) {
        let mut flow_hdr: *mut rmnet_offload_header_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_offload_header_info);
        let mut pkt_hdr: *mut rmnet_offload_header_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_offload_header_info);
        flow_hdr = (((&raw mut (*(flow)).rof_hdrs)) as *mut rmnet_offload_header_info);
        pkt_hdr = (((&raw mut (*(pkt)).roi_hdrs)) as *mut rmnet_offload_header_info);
        if ((((((((((((*(flow_hdr)).roh_ip_ttl) as i32)) ^ ((((*(pkt_hdr)).roh_ip_ttl) as i32)))) != 0) || (((((((*(flow_hdr)).roh_ip_tos) as i32)) ^ ((((*(pkt_hdr)).roh_ip_tos) as i32)))) != 0))) || (((((((*(flow_hdr)).roh_ip_frag_off) as i32)) ^ ((((*(pkt_hdr)).roh_ip_frag_off) as i32)))) != 0))) || (((((((*(flow_hdr)).roh_ip_len) as i32)) ^ ((((*(pkt_hdr)).roh_ip_len) as i32)))) != 0)) {
            return ((1 as i32)) != 0;
        }
    } else {
        if ((((((*(pkt)).roi_hdrs).roh_ip_proto) as i32)) == ((6 as i32))) {
            let mut flow_word: u32 = 0 as u32;
            let mut pkt_word: u32 = 0 as u32;
            let mut word_mismatch: u32 = 0 as u32;
            flow_word = rmnet_offload_header_info::__fld_get_roh_flag_word((((&raw mut (*(flow)).rof_hdrs)) as *const rmnet_offload_header_info));
            pkt_word = rmnet_offload_header_info::__fld_get_roh_flag_word((((&raw mut (*(pkt)).roi_hdrs)) as *const rmnet_offload_header_info));
            word_mismatch = ((flow_word) ^ (pkt_word));
            if (((word_mismatch) & ((61455 as u32)))) != 0 {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 100
unsafe extern "C" fn rmnet_offload_engine_flow_match(mut flow: *mut rmnet_offload_flow, mut pkt: *mut rmnet_offload_info) -> bool {
    let mut flow_hdr: *mut rmnet_offload_header_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_offload_header_info);
    let mut pkt_hdr: *mut rmnet_offload_header_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_offload_header_info);
    flow_hdr = (((&raw mut (*(flow)).rof_hdrs)) as *mut rmnet_offload_header_info);
    pkt_hdr = (((&raw mut (*(pkt)).roi_hdrs)) as *mut rmnet_offload_header_info);
    if (!(((*(flow)).rof_pkts_held) != 0)) {
        return (((*(flow)).rof_hash_key) == ((*(pkt)).roi_hash_key));
    }
    if (((((*(flow_hdr)).roh_trans_proto) as i32)) != ((((*(pkt_hdr)).roh_trans_proto) as i32))) {
        return ((0 as i32)) != 0;
    }
    if ((((((((*(flow_hdr)).roh_sport) as i32)) ^ ((((*(pkt_hdr)).roh_sport) as i32)))) != 0) || (((((((*(flow_hdr)).roh_dport) as i32)) ^ ((((*(pkt_hdr)).roh_dport) as i32)))) != 0)) {
        return ((0 as i32)) != 0;
    }
    if (((((*(pkt_hdr)).roh_ip_proto) as i32)) == ((4 as i32))) {
        if ((((((*(flow_hdr)).roh_saddr4) ^ ((*(pkt_hdr)).roh_saddr4))) != 0) || (((((*(flow_hdr)).roh_daddr4) ^ ((*(pkt_hdr)).roh_daddr4))) != 0)) {
            return ((0 as i32)) != 0;
        }
    } else {
        if (((((*(pkt_hdr)).roh_ip_proto) as i32)) == ((6 as i32))) {
            if (((memcmp(((((rmnet_offload_header_info::__fld_ptr_roh_saddr6(((flow_hdr) as *mut rmnet_offload_header_info))) as *mut u32)) as *const core::ffi::c_void), ((((rmnet_offload_header_info::__fld_ptr_roh_saddr6(((pkt_hdr) as *mut rmnet_offload_header_info))) as *mut u32)) as *const core::ffi::c_void), (16u64))) != 0) || ((memcmp(((((rmnet_offload_header_info::__fld_ptr_roh_daddr6(((flow_hdr) as *mut rmnet_offload_header_info))) as *mut u32)) as *const core::ffi::c_void), ((((rmnet_offload_header_info::__fld_ptr_roh_daddr6(((pkt_hdr) as *mut rmnet_offload_header_info))) as *mut u32)) as *const core::ffi::c_void), (16u64))) != 0)) {
                return ((0 as i32)) != 0;
            }
        } else {
            return ((0 as i32)) != 0;
        }
    }
    return ((1 as i32)) != 0;
}

// source line 146
unsafe extern "C" fn rmnet_offload_engine_recycle() -> *mut rmnet_offload_flow {
    let mut rmnet_offload: *mut rmnet_offload_state = rmnet_offload_state_get();
    let mut state: *mut rmnet_offload_engine_state = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_offload_engine_state);
    let mut new_flow: *mut rmnet_offload_flow = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_offload_flow);
    let mut flush_list: list_head = core::mem::zeroed::<list_head>();
    flush_list = { let mut __init: list_head = core::mem::zeroed();
__init.next = (((&raw mut (flush_list))) as *mut list_head);
__init.prev = (((&raw mut (flush_list))) as *mut list_head);
__init };
    state = (((&raw mut (*(rmnet_offload)).engine_state)) as *mut rmnet_offload_engine_state);
    if (((((*(state)).roe_nodes_used) as i32)) < ((50 as i32))) {
        new_flow = (((((((&raw mut (*(state)).roe_flow_pool)) as *mut rmnet_offload_flow)).wrapping_offset(((*(state)).roe_nodes_used) as isize))) as *mut rmnet_offload_flow);
        { let __lp = ((&raw mut (*(state)).roe_nodes_used)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        return new_flow;
    }
    new_flow = (((((((&raw mut (*(state)).roe_flow_pool)) as *mut rmnet_offload_flow)).wrapping_offset(((*(state)).roe_recycle_idx) as isize))) as *mut rmnet_offload_flow);
    { let __lp = ((&raw mut (*(state)).roe_recycle_idx)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    { let __lp = ((&raw mut (*(state)).roe_recycle_idx)) as *mut u8; let __old = *__lp; let __nv = { let __b: u8 = (((50 as i32)) as u8); if __b == 0 { core::hint::unreachable_unchecked() } __old % __b }; *__lp = __nv; __nv };
    hash_del((((&raw mut (*(new_flow)).rof_flow_list)) as *mut hlist_node));
    if ((*(new_flow)).rof_pkts_held) != 0 {
        rmnet_offload_stats_update((((8 as i32)) as u32));
        rmnet_offload_engine_flush_flow(new_flow, (((&raw mut (flush_list))) as *mut list_head));
    }
    rmnet_offload_deliver_descs((((&raw mut (flush_list))) as *mut list_head));
    return new_flow;
}

// source line 184
unsafe extern "C" fn rmnet_offload_engine_chain_flush() {
    let mut flush_list: list_head = core::mem::zeroed::<list_head>();
    flush_list = { let mut __init: list_head = core::mem::zeroed();
__init.next = (((&raw mut (flush_list))) as *mut list_head);
__init.prev = (((&raw mut (flush_list))) as *mut list_head);
__init };
    rmnet_offload_lock();
    if (rmnet_offload_engine_flush_all_flows((((&raw mut (flush_list))) as *mut list_head))) != 0 {
        rmnet_offload_stats_update((((9 as i32)) as u32));
    }
    rmnet_offload_unlock();
    rmnet_offload_deliver_descs((((&raw mut (flush_list))) as *mut list_head));
}

// source line 204
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_offload_engine_enable_chain_flush() {
    rmnet_module_hook_register((((&raw const (rmnet_offload_engine_hook))) as *const rmnet_module_hook_register_info), (1 as i32));
}

// source line 210
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_offload_engine_disable_chain_flush() {
    rmnet_module_hook_unregister_no_sync((((&raw const (rmnet_offload_engine_hook))) as *const rmnet_module_hook_register_info), (1 as i32));
}

// source line 216
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_offload_engine_mode_change(mut old_mode: u64, mut new_mode: u64) -> i32 {
    let mut flush_list: list_head = core::mem::zeroed::<list_head>();
    flush_list = { let mut __init: list_head = core::mem::zeroed();
__init.next = (((&raw mut (flush_list))) as *mut list_head);
__init.prev = (((&raw mut (flush_list))) as *mut list_head);
__init };
    let mut flushed: u32 = (0 as u32);
    if ((((old_mode) == ((((3 as i32)) as u64)))) || (((new_mode) == ((0 as u64))))) {
        return (0 as i32);
    }
    match ((new_mode) as i128) {
        1 => '__kf_sw_1: {
            flushed = rmnet_offload_engine_flush_by_protocol((((17 as i32)) as u8), (((&raw mut (flush_list))) as *mut list_head));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            flushed = rmnet_offload_engine_flush_by_protocol((((6 as i32)) as u8), (((&raw mut (flush_list))) as *mut list_head));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            flushed = rmnet_offload_engine_flush_all_flows((((&raw mut (flush_list))) as *mut list_head));
            break '__kf_sw_1;
        },
        _ => {}
    }
    __rmnet_offload_stats_update((((11 as i32)) as u32), ((flushed) as u64));
    rmnet_offload_deliver_descs((((&raw mut (flush_list))) as *mut list_head));
    return (0 as i32);
}

// source line 252
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_offload_engine_flush_flow(mut flow: *mut rmnet_offload_flow, mut flush_list: *mut list_head) {
    let mut rmnet_offload: *mut rmnet_offload_state = rmnet_offload_state_get();
    let mut head_frag: *mut rmnet_frag_descriptor = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_frag_descriptor);
    let mut frag_iter: *mut rmnet_frag_descriptor = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_frag_descriptor);
    let mut tmp: *mut rmnet_frag_descriptor = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_frag_descriptor);
    let mut flow_hdr: *mut rmnet_offload_header_info = (((&raw mut (*(flow)).rof_hdrs)) as *mut rmnet_offload_header_info);
    let mut hlen: u32 = (((((((*(flow_hdr)).roh_ip_len) as i32)).wrapping_add((((*(flow_hdr)).roh_trans_len) as i32)))) as u32);
    if (!(((*(flow)).rof_pkts_held) != 0)) {
        return;
    }
    head_frag = { {
}
((((((((*((((&raw mut (*(flow)).rof_pkts)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_frag_descriptor) };
    if (!(((*(head_frag)).gso_segs) != 0)) {
        (*(head_frag)).gso_segs = (((1 as i32)) as u16);
    }
    (*(head_frag)).gso_size = (*(flow)).rof_gso_len;
    frag_iter = head_frag;
    {
        { { let __v: *mut rmnet_frag_descriptor = { {
}
(((((((((*(frag_iter)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_frag_descriptor) }; frag_iter = __v; __v }; { let __v: *mut rmnet_frag_descriptor = { {
}
(((((((((*(frag_iter)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_frag_descriptor) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut rmnet_frag_descriptor = tmp; frag_iter = __v; __v }; { let __v: *mut rmnet_frag_descriptor = { {
}
(((((((((*(tmp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_frag_descriptor) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(frag_iter)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(flow)).rof_pkts)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            let mut dlen: u32 = (((*(frag_iter)).len).wrapping_sub(hlen));
            if (!((rmnet_frag_descriptor_add_frags_from(head_frag, frag_iter, hlen, dlen)) != 0)) {
                { let __lp = ((&raw mut (*(head_frag)).gso_segs)) as *mut u16; let __old = *__lp; let __nv = __old.wrapping_add((({ let __kf_elvis = (((*(frag_iter)).gso_segs) as i32); if (__kf_elvis) != 0 { __kf_elvis } else { (1 as i32) } }) as u16)); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (*(head_frag)).coal_bytes)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(frag_iter)).coal_bytes); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (*(head_frag)).coal_bufsize)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(frag_iter)).coal_bufsize); *__lp = __nv; __nv };
            }
            rmnet_recycle_frag_descriptor(frag_iter, (*(rmnet_offload)).core_port);
        }
    }
    (*(head_frag)).hash = (*(flow)).rof_hash_key;
    list_del_init((((&raw mut (*(head_frag)).list)) as *mut list_head));
    list_add_tail((((&raw mut (*(head_frag)).list)) as *mut list_head), flush_list);
    (*(flow)).rof_pkts_held = (0 as u8);
    (*(flow)).rof_len = (0 as u16);
}

// source line 300
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_offload_engine_flush_by_hash(mut hash_val: u32, mut flush_list: *mut list_head) {
    let mut flow: *mut rmnet_offload_flow = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_offload_flow);
    {
        flow = { let mut ____ptr: *mut hlist_node = (*((((((((&raw mut (rmnet_offload_flow_table))) as *mut hlist_head)).wrapping_offset((hash_32(hash_val, (((5 as i32)) as u32))) as isize))) as *mut hlist_head))).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_offload_flow) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_offload_flow) }) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut rmnet_offload_flow = { let mut ____ptr: *mut hlist_node = ((*(flow)).rof_flow_list).next;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_offload_flow) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_offload_flow) }) }; flow = __v; __v }; }
            if !(!(flow).is_null()) { break '__kf_loop_1; }
            if (((((*(flow)).rof_hash_key) == (hash_val))) && (((((*(flow)).rof_pkts_held) as i32)) != 0)) {
                rmnet_offload_engine_flush_flow(flow, flush_list);
            }
        }
    }
}

// source line 313
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_offload_engine_flush_all_flows(mut flush_list: *mut list_head) -> u32 {
    let mut flow: *mut rmnet_offload_flow = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_offload_flow);
    let mut bkt_cursor: i32 = 0 as i32;
    let mut flushed: u32 = (0 as u32);
    {
        { { let __v: i32 = (0 as i32); bkt_cursor = __v; __v }; { let __v: *mut rmnet_offload_flow = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_offload_flow); flow = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = bkt_cursor; let __nv = (__old).wrapping_add(1); bkt_cursor = __nv; __old }; }
            if !(((((flow) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_offload_flow)))) && (((((bkt_cursor) as u64)) < ((32 as u64)))))) { break '__kf_loop_1; }
            {
                flow = { let mut ____ptr: *mut hlist_node = (*((((((((&raw mut (rmnet_offload_flow_table))) as *mut hlist_head)).wrapping_offset((bkt_cursor) as isize))) as *mut hlist_head))).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_offload_flow) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_offload_flow) }) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut rmnet_offload_flow = { let mut ____ptr: *mut hlist_node = ((*(flow)).rof_flow_list).next;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_offload_flow) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_offload_flow) }) }; flow = __v; __v }; }
                    if !(!(flow).is_null()) { break '__kf_loop_2; }
                    if ((*(flow)).rof_pkts_held) != 0 {
                        { let __old = flushed; let __nv = (__old).wrapping_add(1); flushed = __nv; __old };
                        rmnet_offload_engine_flush_flow(flow, flush_list);
                    }
                }
            }
        }
    }
    return flushed;
}

// source line 331
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_offload_engine_add_flow_pkt(mut flow: *mut rmnet_offload_flow, mut pkt: *mut rmnet_offload_info) {
    if (*(pkt)).roi_first_pkt {
        memcpy((((((&raw mut (*(flow)).rof_hdrs)) as *mut rmnet_offload_header_info)) as *mut core::ffi::c_void), (((((&raw mut (*(pkt)).roi_hdrs)) as *mut rmnet_offload_header_info)) as *const core::ffi::c_void), (52u64));
        (*(flow)).rof_hash_key = (*(pkt)).roi_hash_key;
        (*(flow)).rof_gso_len = (({ let __kf_elvis = (((*((*(pkt)).roi_frag_desc)).gso_size) as i32); if (__kf_elvis) != 0 { __kf_elvis } else { (((*(pkt)).roi_payload_len) as i32) } }) as u16);
    }
    if ((((((*(pkt)).roi_hdrs).roh_trans_proto) as i32)) == ((6 as i32))) {
        { let __lp = ((&raw mut ((*(flow)).rof_hdrs).roh_tcp_seq)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((*(pkt)).roi_payload_len) as u32)); *__lp = __nv; __nv };
    }
    list_add_tail((((&raw mut (*((*(pkt)).roi_frag_desc)).list)) as *mut list_head), (((&raw mut (*(flow)).rof_pkts)) as *mut list_head));
    { let __lp = ((&raw mut (*(flow)).rof_pkts_held)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    { let __lp = ((&raw mut (*(flow)).rof_len)) as *mut u16; let __old = *__lp; let __nv = __old.wrapping_add((((((*(pkt)).roi_payload_len) as i32)) as u16)); *__lp = __nv; __nv };
}

// source line 354
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_offload_engine_ingress(mut pkt: *mut rmnet_offload_info, mut flush_list: *mut list_head) -> bool {
    let mut flow: *mut rmnet_offload_flow = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_offload_flow);
    let mut flow_node_found: bool = false;
    let mut pkt_proto: u8 = 0 as u8;
    let mut ____ptr: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    let mut ____ptr__1: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    let mut ip_flush: bool = false;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                flow_node_found = ((0 as i32)) != 0;
                pkt_proto = ((*(pkt)).roi_hdrs).roh_trans_proto;
                if (!(rmnet_offload_engine_optimize_protocol(pkt_proto))) {
                    rmnet_offload_stats_update((((10 as i32)) as u32));
                    return ((0 as i32)) != 0;
                }
                flow = { let mut ____ptr: *mut hlist_node = (*((((((((&raw mut (rmnet_offload_flow_table))) as *mut hlist_head)).wrapping_offset((hash_32((*(pkt)).roi_hash_key, (((5 as i32)) as u32))) as isize))) as *mut hlist_head))).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_offload_flow) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_offload_flow) }) };
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_fcond_0
            1 => {
                if (!(!(flow).is_null())) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                if (!(rmnet_offload_engine_flow_match(flow, pkt))) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: node_found
            2 => {
                ip_flush = rmnet_offload_engine_ip_mismatch(flow, pkt);
                (*(pkt)).roi_first_pkt = ((1 as i32)) != 0;
                flow_node_found = ((1 as i32)) != 0;
                match ((((pkt_proto) as i32)) as i128) {
                    6 => '__kf_sw_1: {
                        return rmnet_offload_engine_tcp_ingress(flow, pkt, ip_flush, flush_list);
                    },
                    17 => '__kf_sw_1: {
                        return rmnet_offload_engine_udp_ingress(flow, pkt, ip_flush, flush_list);
                    },
                    _ => '__kf_sw_1: {
                        return ((0 as i32)) != 0;
                    },
                }
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_fstep_0
            3 => {
                flow = { let mut ____ptr__1: *mut hlist_node = ((*(flow)).rof_flow_list).next;
(if !(____ptr__1).is_null() { { {
}
(((((((____ptr__1) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_offload_flow) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_offload_flow) }) };
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_fend_0
            4 => {
                if (!(flow_node_found)) {
                    flow = rmnet_offload_engine_recycle();
                    (*(flow)).rof_hash_key = (*(pkt)).roi_hash_key;
                    hlist_add_head((((&raw mut (*(flow)).rof_flow_list)) as *mut hlist_node), (((((((&raw mut (rmnet_offload_flow_table))) as *mut hlist_head)).wrapping_offset((hash_32((*(flow)).rof_hash_key, (((5 as i32)) as u32))) as isize))) as *mut hlist_head));
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                return ((0 as i32)) != 0;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    false
}

// source line 410
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_offload_engine_exit() {
    let mut flow: *mut rmnet_offload_flow = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_offload_flow);
    let mut tmp: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    let mut bkt_cursor: i32 = 0 as i32;
    {
        { { let __v: i32 = (0 as i32); bkt_cursor = __v; __v }; { let __v: *mut rmnet_offload_flow = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_offload_flow); flow = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = bkt_cursor; let __nv = (__old).wrapping_add(1); bkt_cursor = __nv; __old }; }
            if !(((((flow) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_offload_flow)))) && (((((bkt_cursor) as u64)) < ((32 as u64)))))) { break '__kf_loop_1; }
            {
                flow = { let mut ____ptr: *mut hlist_node = (*((((((((&raw mut (rmnet_offload_flow_table))) as *mut hlist_head)).wrapping_offset((bkt_cursor) as isize))) as *mut hlist_head))).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_offload_flow) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_offload_flow) }) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut rmnet_offload_flow = { let mut ____ptr: *mut hlist_node = tmp;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_offload_flow) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_offload_flow) }) }; flow = __v; __v }; }
                    if !(((!(flow).is_null()) && (((1 as i32)) != 0))) { break '__kf_loop_2; }
                    hash_del((((&raw mut (*(flow)).rof_flow_list)) as *mut hlist_node));
                }
            }
        }
    }
}

// source line 423
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_offload_engine_init() -> i32 {
    let mut rmnet_offload: *mut rmnet_offload_state = rmnet_offload_state_get();
    let mut i: u8 = 0 as u8;
    {
        i = (0 as u8);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < ((50 as i32)))) { break '__kf_loop_1; }
            let mut flow: *mut rmnet_offload_flow = (((((((&raw mut ((*(rmnet_offload)).engine_state).roe_flow_pool)) as *mut rmnet_offload_flow)).wrapping_offset((i) as isize))) as *mut rmnet_offload_flow);
            INIT_LIST_HEAD((((&raw mut (*(flow)).rof_pkts)) as *mut list_head));
            INIT_HLIST_NODE((((&raw mut (*(flow)).rof_flow_list)) as *mut hlist_node));
        }
    }
    return (0 as i32);
}

