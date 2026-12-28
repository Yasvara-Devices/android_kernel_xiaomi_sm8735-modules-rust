// ===========================================================================
// LAYER 1: Module Core Logic — wlan_dp_fim
// Source: qcom/opensource/wlan/qcacld-3.0/components/dp/core/src/wlan_dp_fim.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 31
unsafe extern "C" fn dp_fim_get_hash_idx(mut hash32: u32) -> u8 {
    return ((((((((((((hash32) & ((4278190080 as u32)))) >> (((24 as i32)) as u32))) ^ (((((hash32) & ((((16711680 as i32)) as u32)))) >> (((16 as i32)) as u32))))) ^ (((((hash32) & ((((65280 as i32)) as u32)))) >> (((8 as i32)) as u32))))) ^ (((hash32) & ((((255 as i32)) as u32)))))) as u8);
}

// source line 44
unsafe extern "C" fn dp_fim_hash_table_init(mut ht: *mut fim_hash_table, mut len: u32) {
    let mut hash_list: *mut hlist_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_head);
    let mut idx: u32 = 0 as u32;
    hash_list = (((&raw mut (*(ht)).hlist_hash_table_head)) as *mut hlist_head);
    {
        idx = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((idx) < (len))) { break '__kf_loop_1; }
            (*(((((hash_list).wrapping_offset((idx) as isize))) as *mut hlist_head))).first = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
        }
    }
}

// source line 63
#[inline(always)]
unsafe extern "C" fn dp_fim_flow_exact_match(mut fi: *mut flow_info, mut flow: *mut flow_info) -> bool {
    if (((((*(fi)).proto) as i32)) == ((((((((((8 as i32)) as u16)) as i32)) as u16)) as i32))) {
        if ((((((((((((*(flow)).src_ip).ipv4_addr) == (((*(fi)).src_ip).ipv4_addr))) && (((((*(flow)).dst_ip).ipv4_addr) == (((*(fi)).dst_ip).ipv4_addr))))) && ((((((*(flow)).src_port) as i32)) == ((((*(fi)).src_port) as i32)))))) && ((((((*(flow)).dst_port) as i32)) == ((((*(fi)).dst_port) as i32)))))) && ((((((*(flow)).proto) as i32)) == ((((*(fi)).proto) as i32))))) {
            return ((1 as i32)) != 0;
        }
    } else {
        if (((((*(fi)).proto) as i32)) == ((((((((((56710 as i32)) as u16)) as i32)) as u16)) as i32))) {
            if ((((((qdf_mem_cmp((((((&raw mut ((*(flow)).dst_ip).ipv6_addr)) as *mut [u32; 4])) as *const core::ffi::c_void), (((((&raw mut ((*(fi)).dst_ip).ipv6_addr)) as *mut [u32; 4])) as *const core::ffi::c_void), (16u64))) == ((0 as i32)))) && (((qdf_mem_cmp((((((&raw mut ((*(flow)).dst_ip).ipv6_addr)) as *mut [u32; 4])) as *const core::ffi::c_void), (((((&raw mut ((*(fi)).dst_ip).ipv6_addr)) as *mut [u32; 4])) as *const core::ffi::c_void), (16u64))) == ((0 as i32)))))) && ((((*(flow)).flow_label) == ((*(fi)).flow_label)))) {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 96
#[inline(always)]
unsafe extern "C" fn dp_fim_hash_table_match(mut ht: *mut fim_hash_table, mut skb: *mut sk_buff, mut hash: u32, mut flags: u32, mut flow: *mut flow_info) -> *mut fim_node {
    let mut r#fn: *mut fim_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fim_node);
    let mut lhead: *mut hlist_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_head);
    let mut hash_idx: u8 = 0 as u8;
    let mut found: bool = ((0 as i32)) != 0;
    hash_idx = dp_fim_get_hash_idx(hash);
    lhead = (((((((&raw mut (*(ht)).hlist_hash_table_head)) as *mut hlist_head)).wrapping_offset((hash_idx) as isize))) as *mut hlist_head);
    {
        { {  }; { let __v: *mut fim_node = { let mut ____ptr: *mut hlist_node = { let mut __UNIQUE_ID_rcu_1184: *mut hlist_node = { {
    {
    }
}
core::ptr::read_volatile(((((((((&raw mut (*(lhead)).first)) as *mut *mut hlist_node)) as *mut *mut hlist_node)) as *const *mut hlist_node)) as *const *mut hlist_node) };
__UNIQUE_ID_rcu_1184 };
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fim_node) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut fim_node) }) }; r#fn = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut fim_node = { let mut ____ptr: *mut hlist_node = { let mut __UNIQUE_ID_rcu_1186: *mut hlist_node = { {
    {
    }
}
core::ptr::read_volatile(((((((((&raw mut (*((((&raw mut (*(r#fn)).hnode)) as *mut hlist_node))).next)) as *mut *mut hlist_node)) as *mut *mut hlist_node)) as *const *mut hlist_node)) as *const *mut hlist_node) };
__UNIQUE_ID_rcu_1186 };
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fim_node) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut fim_node) }) }; r#fn = __v; __v }; }
            if !(!(r#fn).is_null()) { break '__kf_loop_1; }
            if (((((flags) as u64)) & ((1 as u64)))) != 0 {
                if (((((*(r#fn)).sk) == ((*(skb)).sk))) && ((((*(r#fn)).hash) == (hash)))) {
                    (*(r#fn)).last_timestamp = qdf_system_ticks();
                    found = ((1 as i32)) != 0;
                    break '__kf_loop_1;
                }
            } else {
                if dp_fim_flow_exact_match(flow, (((&raw mut (*(r#fn)).flow)) as *mut flow_info)) {
                    (*(r#fn)).last_timestamp = qdf_system_ticks();
                    found = ((1 as i32)) != 0;
                    break '__kf_loop_1;
                }
            }
        }
    }
    if found {
        return r#fn;
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut fim_node);
}

// source line 138
#[inline(always)]
unsafe extern "C" fn dp_fim_hash_table_insert_node(mut fim_ctx: *mut fim_vdev_ctx, mut hash: u32, mut r#fn: *mut fim_node) {
    let mut hash_idx: u8 = dp_fim_get_hash_idx(hash);
    qdf_spin_lock_bh((((&raw mut ((*(fim_ctx)).ht).lock)) as *mut qdf_spinlock), ((b"dp_fim_hash_table_insert_node\0".as_ptr()) as *const u8));
    hlist_add_head_rcu((((&raw mut (*(r#fn)).hnode)) as *mut hlist_node), (((((((&raw mut ((*(fim_ctx)).ht).hlist_hash_table_head)) as *mut hlist_head)).wrapping_offset((hash_idx) as isize))) as *mut hlist_head));
    {
        if core::hint::likely(!(fim_ctx).is_null()) {
            { let __lp = ((&raw mut ((*(fim_ctx)).stats).num_flow_node)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
        }
    }
    qdf_spin_unlock_bh((((&raw mut ((*(fim_ctx)).ht).lock)) as *mut qdf_spinlock));
}

// source line 150
unsafe extern "C" fn dp_fim_free_cb(mut rp: *mut callback_head) {
    let mut r#fn: *mut fim_node = { {
}
(((((((rp) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fim_node) };
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: FIM: reclaim node for policy_id:%llx metadata:%x\0".as_ptr()) as *const u8), ((b"dp_fim_free_cb\0".as_ptr()) as *const u8), (*(r#fn)).policy_id, (*(r#fn)).metadata);
    __qdf_mem_free(((r#fn) as *mut core::ffi::c_void));
}

// source line 160
#[inline(always)]
unsafe extern "C" fn dp_fim_is_delete_node(mut flow: *mut flow_info, mut policy: *mut policy_notifier_data, mut r#type: u32, mut r#fn: *mut fim_node) -> bool {
    let mut ret: bool = false;
    '__lbl_invalid: {
        ret = ((0 as i32)) != 0;
        if (!(!(r#fn).is_null())) {
            break '__lbl_invalid;
        }
        match ((r#type) as i128) {
            0 => '__kf_sw_1: {
                ret = ((1 as i32)) != 0;
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                if qdf_system_time_after(qdf_system_ticks(), (((*(r#fn)).last_timestamp).wrapping_add(qdf_system_msecs_to_ticks((((120000 as i32)) as u32))))) {
                    ret = ((1 as i32)) != 0;
                }
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                if (((!(!(policy).is_null()))) || ((!(!(flow).is_null())))) {
                    break '__lbl_invalid;
                }
                if (((*(r#fn)).policy_id) == ((*(policy)).policy_id)) {
                    ret = ((1 as i32)) != 0;
                }
                break '__kf_sw_1;
            },
            4 => '__kf_sw_1: {
                if (((!(!(policy).is_null()))) || ((!(!(flow).is_null())))) {
                    break '__lbl_invalid;
                }
                if (((((*(policy)).prio) as i32)) >= ((((*(r#fn)).prio) as i32))) {
                    if fpm_flow_regex_match(flow, (((&raw mut (*(r#fn)).flow)) as *mut flow_info)) {
                        ret = ((1 as i32)) != 0;
                    }
                }
                break '__kf_sw_1;
            },
            3 => '__kf_sw_1: {
                if (!(!(flow).is_null())) {
                    break '__lbl_invalid;
                }
                if fpm_flow_regex_match(flow, (((&raw mut (*(r#fn)).flow)) as *mut flow_info)) {
                    ret = ((1 as i32)) != 0;
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                break '__kf_sw_1;
            },
        }
    } // label: invalid
    return ret;
    false
}

// source line 212
#[inline(always)]
unsafe extern "C" fn dp_fim_hash_table_delete_node(mut fim_ctx: *mut fim_vdev_ctx, mut flow: *mut flow_info, mut policy: *mut policy_notifier_data, mut r#type: u32) {
    let mut r#fn: *mut fim_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fim_node);
    let mut lhead: *mut hlist_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_head);
    let mut tmp: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    let mut hash_idx: u16 = 0 as u16;
    qdf_spin_lock_bh((((&raw mut ((*(fim_ctx)).ht).lock)) as *mut qdf_spinlock), ((b"dp_fim_hash_table_delete_node\0".as_ptr()) as *const u8));
    {
        hash_idx = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = hash_idx; let __nv = (__old).wrapping_add(1); hash_idx = __nv; __old }; }
            if !(((((hash_idx) as i32)) < ((256 as i32)))) { break '__kf_loop_1; }
            lhead = (((((((&raw mut ((*(fim_ctx)).ht).hlist_hash_table_head)) as *mut hlist_head)).wrapping_offset((hash_idx) as isize))) as *mut hlist_head);
            {
                r#fn = { let mut ____ptr: *mut hlist_node = (*(lhead)).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fim_node) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut fim_node) }) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut fim_node = { let mut ____ptr: *mut hlist_node = tmp;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fim_node) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut fim_node) }) }; r#fn = __v; __v }; }
                    if !(((!(r#fn).is_null()) && (((1 as i32)) != 0))) { break '__kf_loop_2; }
                    if dp_fim_is_delete_node(flow, policy, r#type, r#fn) {
                        hlist_del_rcu((((&raw mut (*(r#fn)).hnode)) as *mut hlist_node));
                        {
                            if core::hint::likely(!(fim_ctx).is_null()) {
                                { let __lp = ((&raw mut ((*(fim_ctx)).stats).num_flow_node)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub((((1 as i32)) as u32)); *__lp = __nv; __nv };
                            }
                        }
                        qdf_call_rcu((((&raw mut (*(r#fn)).rcu)) as *mut callback_head), Some(dp_fim_free_cb));
                    }
                }
            }
        }
    }
    qdf_spin_unlock_bh((((&raw mut ((*(fim_ctx)).ht).lock)) as *mut qdf_spinlock));
}

// source line 236
#[inline(always)]
unsafe extern "C" fn dp_fim_is_proto_supported(mut skb: *mut sk_buff) -> bool {
    if ((((!((*(skb)).sk).is_null()) && ((((((qdf_nbuf_sock_is_ipv4_pkt(skb)) as i32)) != 0) || ((((qdf_nbuf_sock_is_ipv6_pkt(skb)) as i32)) != 0))))) && ((((((qdf_nbuf_sock_is_udp_pkt(skb)) as i32)) != 0) || ((((qdf_nbuf_sock_is_tcp_pkt(skb)) as i32)) != 0)))) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 247
unsafe extern "C" fn dp_fim_flow_expiry_timer_cb(mut arg: *mut core::ffi::c_void) {
    let mut fim_ctx: *mut fim_vdev_ctx = ((arg) as *mut fim_vdev_ctx);
    if (!(!(fim_ctx).is_null())) {
        return;
    }
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: FIM timer expiry\0".as_ptr()) as *const u8), ((b"dp_fim_flow_expiry_timer_cb\0".as_ptr()) as *const u8));
    dp_fim_hash_table_delete_node(fim_ctx, (core::ptr::null_mut::<core::ffi::c_void>() as *mut flow_info), (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_notifier_data), (((1 as i32)) as u32));
    if (*(fim_ctx)).fim_enable {
        qdf_timer_mod((((&raw mut (*(fim_ctx)).flow_expiry_timer)) as *mut __qdf_timer_t), (120000 as i32));
    }
}

// source line 261
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_fim_update_metadata(mut dp_intf: *mut wlan_dp_intf, mut skb: *mut sk_buff) -> u32 {
    let mut fim_ctx: *mut fim_vdev_ctx = (*(dp_intf)).fim_ctx;
    let mut ht: *mut fim_hash_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fim_hash_table);
    let mut hash: u32 = 0 as u32;
    let mut metadata: u32 = (0 as u32);
    let mut policy_id: u32 = (0 as u32);
    let mut match_flags: u8 = (0 as u8);
    let mut r#fn: *mut fim_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fim_node);
    let mut flow: flow_info = { let mut __init: flow_info = core::mem::zeroed();
__init };
    let mut sk: *mut sock = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sock);
    let mut status: u32 = 0 as u32;
    if core::hint::unlikely((((!(!(skb).is_null()))) || ((!(!(fim_ctx).is_null()))))) {
        return (((4 as i32)) as u32);
    }
    if (!((*(fim_ctx)).fim_enable)) {
        (*(skb)).mark = (((251658240 as i32)) as u32);
        return (((4 as i32)) as u32);
    }
    sk = (*(skb)).sk;
    if core::hint::unlikely((((!(!(sk).is_null()))) || ((!(((*(sk)).sk_txhash) != 0))))) {
        {
            if core::hint::likely(!(fim_ctx).is_null()) {
                { let __lp = ((&raw mut ((*(fim_ctx)).stats).sk_invalid)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            }
        }
        dp_fim_parse_skb_flow_info(skb, (((&raw mut (flow))) as *mut flow_info));
        if (((!(((flow).flags) != 0))) || (((((((flow).flags) as u64)) & ((128 as u64)))) != 0)) {
            {
                if core::hint::likely(!(fim_ctx).is_null()) {
                    { let __lp = ((&raw mut ((*(fim_ctx)).stats).pkt_not_support)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                }
            }
            (*(skb)).mark = (((251658240 as i32)) as u32);
            return (((4 as i32)) as u32);
        }
        hash = skb_get_hash(skb);
    } else {
        {
            if core::hint::likely(!(fim_ctx).is_null()) {
                { let __lp = ((&raw mut ((*(fim_ctx)).stats).sk_valid)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            }
        }
        if (!(dp_fim_is_proto_supported(skb))) {
            {
                if core::hint::likely(!(fim_ctx).is_null()) {
                    { let __lp = ((&raw mut ((*(fim_ctx)).stats).pkt_not_support)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                }
            }
            (*(skb)).mark = (((251658240 as i32)) as u32);
            return (((4 as i32)) as u32);
        }
        hash = (*(sk)).sk_txhash;
        { let __old = match_flags; let __nv = (__old | ((((1 as u64)) as u8))); match_flags = __nv; __nv };
    }
    ht = (((&raw mut (*(fim_ctx)).ht)) as *mut fim_hash_table);
    qdf_rcu_read_lock_bh();
    r#fn = dp_fim_hash_table_match(ht, skb, hash, ((match_flags) as u32), (((&raw mut (flow))) as *mut flow_info));
    if core::hint::likely(!(r#fn).is_null()) {
        (*(skb)).mark = (*(r#fn)).metadata;
        {
            if core::hint::likely(!(r#fn).is_null()) {
                { let __lp = ((&raw mut ((*(r#fn)).stats).num_pkt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            }
        }
        qdf_rcu_read_unlock_bh();
    } else {
        qdf_rcu_read_unlock_bh();
        if (((((match_flags) as u64)) & ((1 as u64)))) != 0 {
            dp_fim_parse_skb_flow_info(skb, (((&raw mut (flow))) as *mut flow_info));
        }
        if (((!(((flow).flags) != 0))) || (((((((flow).flags) as u64)) & ((128 as u64)))) != 0)) {
            {
                if core::hint::likely(!(fim_ctx).is_null()) {
                    { let __lp = ((&raw mut ((*(fim_ctx)).stats).pkt_not_support)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                }
            }
            return (((4 as i32)) as u32);
        }
        status = fpm_policy_flow_match(dp_intf, skb, (((&raw mut (metadata))) as *mut u32), (((&raw mut (flow))) as *mut flow_info), (((&raw mut (policy_id))) as *mut u32));
        if ((status) == ((((1 as i32)) as u32))) {
            metadata = (((251658240 as i32)) as u32);
            policy_id = (3735928559 as u32);
        }
        r#fn = ((__qdf_mem_malloc((120u64), ((b"dp_fim_update_metadata\0".as_ptr()) as *const u8), (((329 as i32)) as u32))) as *mut fim_node);
        if (!(!(r#fn).is_null())) {
            return (((2 as i32)) as u32);
        }
        qdf_mem_copy((((((&raw mut (*(r#fn)).flow)) as *mut flow_info)) as *mut core::ffi::c_void), (((((&raw mut (flow))) as *mut flow_info)) as *const core::ffi::c_void), (((48u64)) as u32));
        (*(r#fn)).metadata = metadata;
        (*(r#fn)).sk = sk;
        (*(r#fn)).hash = hash;
        (*(r#fn)).last_timestamp = qdf_system_ticks();
        (*(r#fn)).policy_id = ((policy_id) as u64);
        (*(skb)).mark = (*(r#fn)).metadata;
        {
            if core::hint::likely(!(r#fn).is_null()) {
                { let __lp = ((&raw mut ((*(r#fn)).stats).num_pkt)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
            }
        }
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: New FIM node policy_id:0x%llx metadata:%x srcport:%d dstport:%d proto:%d flags:0x%x timestamp:%lu num_pkt:%d\0".as_ptr()) as *const u8), ((b"dp_fim_update_metadata\0".as_ptr()) as *const u8), (*(r#fn)).policy_id, (*(skb)).mark, ((((*(r#fn)).flow).src_port) as i32), ((((*(r#fn)).flow).dst_port) as i32), ((((*(r#fn)).flow).proto) as i32), ((*(r#fn)).flow).flags, (*(r#fn)).last_timestamp, ((*(r#fn)).stats).num_pkt);
        if (((((*(skb)).protocol) as i32)) == ((((((((((56710 as i32)) as u16)) as i32)) as u16)) as i32))) {
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: src_ip:%pI6 dst_ip:%pI6\0".as_ptr()) as *const u8), ((b"dp_fim_update_metadata\0".as_ptr()) as *const u8), (((&raw mut (((*(r#fn)).flow).src_ip).ipv6_addr)) as *mut u32), (((&raw mut (((*(r#fn)).flow).dst_ip).ipv6_addr)) as *mut u32));
        } else {
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: src_ip:%pI4 dst_ip:%pI4\0".as_ptr()) as *const u8), ((b"dp_fim_update_metadata\0".as_ptr()) as *const u8), (((&raw mut (((*(r#fn)).flow).src_ip).ipv4_addr)) as *mut u32), (((&raw mut (((*(r#fn)).flow).dst_ip).ipv4_addr)) as *mut u32));
        }
        dp_fim_hash_table_insert_node(fim_ctx, hash, r#fn);
    }
    return (0 as u32);
}

// source line 364
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_fim_display_hash_table(mut dp_intf: *mut wlan_dp_intf) {
    let mut fim_ctx: *mut fim_vdev_ctx = (*(dp_intf)).fim_ctx;
    let mut ht: *mut fim_hash_table = (((&raw mut (*(fim_ctx)).ht)) as *mut fim_hash_table);
    let mut hash_idx: u16 = 0 as u16;
    let mut lhead: *mut hlist_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_head);
    let mut r#fn: *mut fim_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fim_node);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: fim hash table - current_timestamp %lu\0".as_ptr()) as *const u8), ((b"dp_fim_display_hash_table\0".as_ptr()) as *const u8), qdf_system_ticks());
    qdf_rcu_read_lock_bh();
    {
        hash_idx = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = hash_idx; let __nv = (__old).wrapping_add(1); hash_idx = __nv; __old }; }
            if !(((((hash_idx) as i32)) < ((256 as i32)))) { break '__kf_loop_1; }
            lhead = (((((((&raw mut (*(ht)).hlist_hash_table_head)) as *mut hlist_head)).wrapping_offset((hash_idx) as isize))) as *mut hlist_head);
            {
                { {  }; { let __v: *mut fim_node = { let mut ____ptr: *mut hlist_node = { let mut __UNIQUE_ID_rcu_1188: *mut hlist_node = { {
    {
    }
}
core::ptr::read_volatile(((((((((&raw mut (*(lhead)).first)) as *mut *mut hlist_node)) as *mut *mut hlist_node)) as *const *mut hlist_node)) as *const *mut hlist_node) };
__UNIQUE_ID_rcu_1188 };
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fim_node) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut fim_node) }) }; r#fn = __v; __v } };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut fim_node = { let mut ____ptr: *mut hlist_node = { let mut __UNIQUE_ID_rcu_1190: *mut hlist_node = { {
    {
    }
}
core::ptr::read_volatile(((((((((&raw mut (*((((&raw mut (*(r#fn)).hnode)) as *mut hlist_node))).next)) as *mut *mut hlist_node)) as *mut *mut hlist_node)) as *const *mut hlist_node)) as *const *mut hlist_node) };
__UNIQUE_ID_rcu_1190 };
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut fim_node) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut fim_node) }) }; r#fn = __v; __v }; }
                    if !(!(r#fn).is_null()) { break '__kf_loop_2; }
                    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: hash_id:%d src_ip:%x dst_ip:%x srcport:%d dstport:%d proto:%d flags:0x%x policy_id:%llx timestamp:%lu num_pkt:%d metadata:%x\0".as_ptr()) as *const u8), ((b"dp_fim_display_hash_table\0".as_ptr()) as *const u8), ((hash_idx) as i32), (((*(r#fn)).flow).src_ip).ipv4_addr, (((*(r#fn)).flow).dst_ip).ipv4_addr, ((((*(r#fn)).flow).src_port) as i32), ((((*(r#fn)).flow).dst_port) as i32), ((((*(r#fn)).flow).proto) as i32), ((*(r#fn)).flow).flags, (*(r#fn)).policy_id, (*(r#fn)).last_timestamp, ((*(r#fn)).stats).num_pkt, (*(r#fn)).metadata);
                }
            }
        }
    }
    qdf_rcu_read_unlock_bh();
}

// source line 392
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_fim_clear_hash_table(mut dp_intf: *mut wlan_dp_intf) {
    let mut fim_ctx: *mut fim_vdev_ctx = (*(dp_intf)).fim_ctx;
    dp_fim_hash_table_delete_node(fim_ctx, (core::ptr::null_mut::<core::ffi::c_void>() as *mut flow_info), (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_notifier_data), (0 as u32));
}

// source line 399
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_fim_display_stats(mut dp_intf: *mut wlan_dp_intf) {
    let mut fim_ctx: *mut fim_vdev_ctx = (*(dp_intf)).fim_ctx;
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: FIM Stats:\0".as_ptr()) as *const u8), ((b"dp_fim_display_stats\0".as_ptr()) as *const u8));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: fim_enable:%d\0".as_ptr()) as *const u8), ((b"dp_fim_display_stats\0".as_ptr()) as *const u8), (((*(fim_ctx)).fim_enable) as i32));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: policy_added:%d\0".as_ptr()) as *const u8), ((b"dp_fim_display_stats\0".as_ptr()) as *const u8), ((*(fim_ctx)).stats).policy_added);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: policy_removed:%d\0".as_ptr()) as *const u8), ((b"dp_fim_display_stats\0".as_ptr()) as *const u8), ((*(fim_ctx)).stats).policy_removed);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: policy_update:%d\0".as_ptr()) as *const u8), ((b"dp_fim_display_stats\0".as_ptr()) as *const u8), ((*(fim_ctx)).stats).policy_update);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: flow_node:%d\0".as_ptr()) as *const u8), ((b"dp_fim_display_stats\0".as_ptr()) as *const u8), ((*(fim_ctx)).stats).num_flow_node);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: pkt_not_support:%d\0".as_ptr()) as *const u8), ((b"dp_fim_display_stats\0".as_ptr()) as *const u8), ((*(fim_ctx)).stats).pkt_not_support);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: sk_valid_cnt:%d\0".as_ptr()) as *const u8), ((b"dp_fim_display_stats\0".as_ptr()) as *const u8), ((*(fim_ctx)).stats).sk_valid);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: sk_invalid_cnt:%d\0".as_ptr()) as *const u8), ((b"dp_fim_display_stats\0".as_ptr()) as *const u8), ((*(fim_ctx)).stats).sk_invalid);
}

// source line 414
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_fim_clear_stats(mut dp_intf: *mut wlan_dp_intf) {
    let mut fim_ctx: *mut fim_vdev_ctx = (*(dp_intf)).fim_ctx;
    qdf_mem_zero((((((&raw mut (*(fim_ctx)).stats)) as *mut fim_stats)) as *mut core::ffi::c_void), (((28u64)) as u32));
}

// source line 430
unsafe extern "C" fn dp_fim_policy_update_notifier(mut block: *mut notifier_block, mut state: u64, mut data: *mut core::ffi::c_void) -> i32 {
    let mut policy: *mut policy_notifier_data = ((data) as *mut policy_notifier_data);
    let mut dp_intf: *mut wlan_dp_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_dp_intf);
    let mut flow: *mut flow_info = (((&raw mut (*(policy)).flow)) as *mut flow_info);
    let mut notif_block: *mut qdf_notif_block = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_notif_block);
    let mut fim_ctx: *mut fim_vdev_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fim_vdev_ctx);
    let mut stats: *mut fim_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fim_stats);
    if (((!(!(data).is_null()))) || ((!(!(block).is_null())))) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: notifier called with invalid data\0".as_ptr()) as *const u8), ((b"dp_fim_policy_update_notifier\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    notif_block = { {
}
(((((((block) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qdf_notif_block) };
    dp_intf = (((*(notif_block)).priv_data) as *mut wlan_dp_intf);
    if (!(!(dp_intf).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dp_intf is null\0".as_ptr()) as *const u8), ((b"dp_fim_policy_update_notifier\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    fim_ctx = (*(dp_intf)).fim_ctx;
    if (!(!(fim_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fim_ctx is null\0".as_ptr()) as *const u8), ((b"dp_fim_policy_update_notifier\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: policy notifier called state:%lu id:%llu prio:%hhu\0".as_ptr()) as *const u8), ((b"dp_fim_policy_update_notifier\0".as_ptr()) as *const u8), state, (*(policy)).policy_id, (((*(policy)).prio) as i32));
    match ((state) as i128) {
        1 => '__kf_sw_1: {
            dp_fim_hash_table_delete_node(fim_ctx, flow, policy, (((4 as i32)) as u32));
            {
                if core::hint::likely(!(fim_ctx).is_null()) {
                    { let __lp = ((&raw mut ((*(fim_ctx)).stats).policy_added)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                }
            }
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            dp_fim_hash_table_delete_node(fim_ctx, flow, policy, (((2 as i32)) as u32));
            {
                if core::hint::likely(!(fim_ctx).is_null()) {
                    { let __lp = ((&raw mut ((*(fim_ctx)).stats).policy_removed)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                }
            }
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            dp_fim_hash_table_delete_node(fim_ctx, flow, policy, (((2 as i32)) as u32));
            {
                if core::hint::likely(!(fim_ctx).is_null()) {
                    { let __lp = ((&raw mut ((*(fim_ctx)).stats).policy_update)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: not supported state:%lu\0".as_ptr()) as *const u8), ((b"dp_fim_policy_update_notifier\0".as_ptr()) as *const u8), state);
        },
    }
    stats = (((&raw mut (*(fim_ctx)).stats)) as *mut fim_stats);
    if (((*(stats)).policy_added) != ((*(stats)).policy_removed)) {
        (*(fim_ctx)).fim_enable = ((1 as i32)) != 0;
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Enable FIM for dp_intf:%pM\0".as_ptr()) as *const u8), ((b"dp_fim_policy_update_notifier\0".as_ptr()) as *const u8), (((&raw mut ((*(dp_intf)).mac_addr).bytes)) as *mut u8));
        qdf_timer_mod((((&raw mut (*(fim_ctx)).flow_expiry_timer)) as *mut __qdf_timer_t), (120000 as i32));
    } else {
        if (((*(stats)).policy_added) == ((*(stats)).policy_removed)) {
            (*(fim_ctx)).fim_enable = ((0 as i32)) != 0;
            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: Disable FIM for dp_intf:%pM\0".as_ptr()) as *const u8), ((b"dp_fim_policy_update_notifier\0".as_ptr()) as *const u8), (((&raw mut ((*(dp_intf)).mac_addr).bytes)) as *mut u8));
        }
    }
    return (0 as i32);
}

// source line 498
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_fim_init(mut dp_intf: *mut wlan_dp_intf) -> u32 {
    let mut fim_ctx: *mut fim_vdev_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fim_vdev_ctx);
    let mut ht: *mut fim_hash_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fim_hash_table);
    let mut nb: *mut qdf_notif_block = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_notif_block);
    fim_ctx = ((__qdf_mem_malloc((2192u64), ((b"dp_fim_init\0".as_ptr()) as *const u8), (((504 as i32)) as u32))) as *mut fim_vdev_ctx);
    if (!(!(fim_ctx).is_null())) {
        return (((2 as i32)) as u32);
    }
    ht = (((&raw mut (*(fim_ctx)).ht)) as *mut fim_hash_table);
    qdf_spinlock_create((((&raw mut (*(ht)).lock)) as *mut qdf_spinlock), ((b"dp_fim_init\0".as_ptr()) as *const u8), (510 as i32));
    dp_fim_hash_table_init(ht, (((256 as u64)) as u32));
    nb = (((&raw mut (*(fim_ctx)).fim_policy_update_notifier)) as *mut qdf_notif_block);
    ((*(nb)).notif_block).notifier_call = Some(dp_fim_policy_update_notifier);
    (*(nb)).priv_data = ((dp_intf) as *mut core::ffi::c_void);
    fpm_policy_event_register_notifier(dp_intf, nb);
    qdf_timer_init((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut (*(fim_ctx)).flow_expiry_timer)) as *mut __qdf_timer_t), Some(dp_fim_flow_expiry_timer_cb), ((fim_ctx) as *mut core::ffi::c_void), (0 as u32));
    (*(dp_intf)).fim_ctx = fim_ctx;
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: FIM module initialized for dp_intf:%pM\0".as_ptr()) as *const u8), ((b"dp_fim_init\0".as_ptr()) as *const u8), (((&raw mut ((*(dp_intf)).mac_addr).bytes)) as *mut u8));
    return (0 as u32);
}

// source line 528
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_fim_deinit(mut dp_intf: *mut wlan_dp_intf) -> u32 {
    let mut fim_ctx: *mut fim_vdev_ctx = (*(dp_intf)).fim_ctx;
    let mut nb: *mut qdf_notif_block = (((&raw mut (*(fim_ctx)).fim_policy_update_notifier)) as *mut qdf_notif_block);
    (*(fim_ctx)).fim_enable = ((0 as i32)) != 0;
    qdf_timer_stop((((&raw mut (*(fim_ctx)).flow_expiry_timer)) as *mut __qdf_timer_t));
    qdf_timer_free((((&raw mut (*(fim_ctx)).flow_expiry_timer)) as *mut __qdf_timer_t));
    fpm_policy_event_unregister_notifier(dp_intf, nb);
    dp_fim_hash_table_delete_node(fim_ctx, (core::ptr::null_mut::<core::ffi::c_void>() as *mut flow_info), (core::ptr::null_mut::<core::ffi::c_void>() as *mut policy_notifier_data), (0 as u32));
    __qdf_mem_free((((*(dp_intf)).fim_ctx) as *mut core::ffi::c_void));
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: FIM module uninitialized for dp_intf:%pM\0".as_ptr()) as *const u8), ((b"dp_fim_deinit\0".as_ptr()) as *const u8), (((&raw mut ((*(dp_intf)).mac_addr).bytes)) as *mut u8));
    return (0 as u32);
}

