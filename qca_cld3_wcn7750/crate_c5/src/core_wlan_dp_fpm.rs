// ===========================================================================
// LAYER 1: Module Core Logic — wlan_dp_fpm
// Source: qcom/opensource/wlan/qcacld-3.0/components/dp/core/src/wlan_dp_fpm.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 47
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_dp_sawfish_update_metadata(mut dp_intf: *mut wlan_dp_intf, mut skb: *mut sk_buff) -> i32 {
    let mut sk: *mut sock = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sock);
    let mut flow: flow_info = { let mut __init: flow_info = core::mem::zeroed();
__init };
    let mut peer_id: u16 = 0 as u16;
    let mut sk_tx_flow_id: u16 = 0 as u16;
    let mut status: i32 = (4 as i32);
    let mut eth_hdr: *mut generic_ethhdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut generic_ethhdr);
    let mut pkt: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if (!(!((*(dp_intf)).spm_intf_ctx).is_null())) {
        return (11 as i32);
    }
    sk = (*(skb)).sk;
    if core::hint::unlikely((!(qdf_nbuf_sock_is_valid_fullsock(skb)))) {
        (*(skb)).mark = (((251658240 as i32)) as u32);
        return (4 as i32);
    }
    sk_tx_flow_id = ((sock::__bf_get_sk_txtime_unused(((sk) as *const sock))) as u16);
    if core::hint::unlikely((!((sk_tx_flow_id) != 0))) {
        if (((((((((qdf_nbuf_data_is_ipv6_pkt((*(skb)).data)) as i32)) != 0) || ((((qdf_nbuf_data_is_dns_query(skb)) as i32)) != 0))) || ((((qdf_nbuf_data_is_dns_response(skb)) as i32)) != 0))) || ((((qdf_nbuf_data_is_ipv4_dhcp_pkt((*(skb)).data)) as i32)) != 0)) {
            (*(skb)).mark = (((251658240 as i32)) as u32);
            return (4 as i32);
        }
        dp_fim_parse_skb_flow_info(skb, (((&raw mut (flow))) as *mut flow_info));
        if core::hint::unlikely((((!(((flow).flags) != 0))) || (((((((flow).flags) as u64)) & ((128 as u64)))) != 0))) {
            (*(skb)).mark = (((251658240 as i32)) as u32);
            return (4 as i32);
        }
        pkt = (*(skb)).data;
        eth_hdr = ((pkt) as *mut generic_ethhdr);
        peer_id = cdp_get_peer_id((*((*(dp_intf)).dp_ctx)).cdp_soc, (((255 as i32)) as u8), (((&raw mut ((*(eth_hdr)).eth_II).h_dest)) as *mut u8));
        status = ((wlan_dp_spm_get_flow_id_origin(dp_intf, (((&raw mut (sk_tx_flow_id))) as *mut u16), (((&raw mut (flow))) as *mut flow_info), ((sk) as u64), peer_id)) as i32);
        if core::hint::unlikely(((((sk_tx_flow_id) as i32)) > ((63 as i32)))) {
            return (4 as i32);
        }
        sock::__bf_set_sk_txtime_unused(((sk) as *mut sock), ((sk_tx_flow_id) as u8));
    }
    status = ((wlan_dp_spm_svc_get_metadata(dp_intf, skb, sk_tx_flow_id, ((sk) as u64))) as i32);
    if core::hint::unlikely(((status) != ((0 as i32)))) {
        sock::__bf_set_sk_txtime_unused(((sk) as *mut sock), (0 as u8));
        return (4 as i32);
    }
    return (0 as i32);
}

// source line 121
unsafe extern "C" fn fpm_policy_event_notifier_init(mut fpm: *mut fpm_table) {
    {
        {
            spinlock_check((((&raw mut (*((((&raw mut (*(fpm)).fpm_policy_event_notif_head)) as *mut atomic_notifier_head))).lock)) as *mut spinlock));
            (*((((&raw mut (*((((&raw mut (*(fpm)).fpm_policy_event_notif_head)) as *mut atomic_notifier_head))).lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
        }
        (*((((&raw mut (*(fpm)).fpm_policy_event_notif_head)) as *mut atomic_notifier_head))).head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut notifier_block);
    }
}

// source line 126
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fpm_policy_event_register_notifier(mut dp_intf: *mut wlan_dp_intf, mut nb: *mut qdf_notif_block) -> u32 {
    let mut fpm_ctx: *mut fpm_table = (*(dp_intf)).fpm_ctx;
    let mut head: *mut atomic_notifier_head = (((&raw mut (*(fpm_ctx)).fpm_policy_event_notif_head)) as *mut atomic_notifier_head);
    return qdf_register_atomic_notifier_chain(head, nb);
}

// source line 135
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fpm_policy_event_unregister_notifier(mut dp_intf: *mut wlan_dp_intf, mut nb: *mut qdf_notif_block) -> u32 {
    let mut fpm_ctx: *mut fpm_table = (*(dp_intf)).fpm_ctx;
    let mut head: *mut atomic_notifier_head = (((&raw mut (*(fpm_ctx)).fpm_policy_event_notif_head)) as *mut atomic_notifier_head);
    return qdf_unregister_atomic_notifier_chain(head, nb);
}

// source line 144
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fpm_is_tid_override(mut nbuf: *mut sk_buff, mut tid: *mut u8) -> bool {
    if (((((((*(nbuf)).mark) & ((((251658240 as i32)) as u32)))) >> (((24 as i32)) as u32))) == ((((12 as i32)) as u32))) {
        (*(tid)) = (((((*(nbuf)).mark) & ((((15 as i32)) as u32)))) as u8);
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 154
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fpm_check_tid_override_tagged(mut nbuf: *mut sk_buff) -> bool {
    return (((((((*(nbuf)).mark) & ((((251658240 as i32)) as u32)))) >> (((24 as i32)) as u32))) == ((((12 as i32)) as u32)));
}

// source line 159
unsafe extern "C" fn fpm_policy_event_notifier_call(mut fpm: *mut fpm_table, mut v: u64, mut data: *mut core::ffi::c_void) -> u32 {
    return qdf_atomic_notfier_call((((&raw mut (*(fpm)).fpm_policy_event_notif_head)) as *mut atomic_notifier_head), v, data);
}

// source line 167
unsafe extern "C" fn fpm_policy_node_delete(mut fpm: *mut fpm_table, mut policy: *mut dp_policy) -> u32 {
    let mut data: policy_notifier_data = { let mut __init: policy_notifier_data = core::mem::zeroed();
__init };
    (data).flow = (*(policy)).flow;
    (data).policy_id = (*(policy)).policy_id;
    (data).prio = (*(policy)).prio;
    fpm_policy_event_notifier_call(fpm, (((2 as i32)) as u64), (((((&raw mut (data))) as *mut policy_notifier_data)) as *mut core::ffi::c_void));
    hlist_del_rcu((((&raw mut (*(policy)).node)) as *mut hlist_node));
    { let __lp = ((&raw mut (*(fpm)).policy_id_bitmap)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((((1 as u64)) << (((*(policy)).policy_id) as u32))))) as u32))); *__lp = __nv; __nv };
    { let __lp = ((&raw mut (*(fpm)).policy_count)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    if ((((((*(policy)).flags) as u64)) & ((2 as u64)))) != 0 {
        dp_svc_dec_policy_ref_cnt_by_id((*(policy)).svc_id);
    }
    return (0 as u32);
}

// source line 186
unsafe extern "C" fn fpm_free_cb(mut rp: *mut callback_head) {
    let mut r#fn: *mut dp_policy = { {
}
(((((((rp) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_policy) };
    __qdf_mem_free(((r#fn) as *mut core::ffi::c_void));
}

// source line 194
#[inline(always)]
unsafe extern "C" fn fpm_hash_table_delete_node(mut fpm: *mut fpm_table, mut policy_id: u64) -> u32 {
    let mut hash_idx: u16 = 0 as u16;
    let mut policy: *mut dp_policy = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_policy);
    let mut lhead: *mut hlist_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_head);
    let mut ret: i32 = (4 as i32);
    let mut tmp: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    qdf_spin_lock_bh((((&raw mut (*(fpm)).lock)) as *mut qdf_spinlock), ((b"fpm_hash_table_delete_node\0".as_ptr()) as *const u8));
    {
        hash_idx = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = hash_idx; let __nv = (__old).wrapping_add(1); hash_idx = __nv; __old }; }
            if !(((((hash_idx) as i32)) < ((8 as i32)))) { break '__kf_loop_1; }
            lhead = (((((((&raw mut (*(fpm)).policy_tab)) as *mut hlist_head)).wrapping_offset((hash_idx) as isize))) as *mut hlist_head);
            {
                policy = { let mut ____ptr: *mut hlist_node = (*(lhead)).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_policy) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_policy) }) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut dp_policy = { let mut ____ptr: *mut hlist_node = tmp;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_policy) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_policy) }) }; policy = __v; __v }; }
                    if !(((!(policy).is_null()) && (((1 as i32)) != 0))) { break '__kf_loop_2; }
                    if ((policy_id) == ((*(policy)).policy_id)) {
                        ret = ((fpm_policy_node_delete(fpm, policy)) as i32);
                        qdf_call_rcu((((&raw mut (*(policy)).rcu)) as *mut callback_head), Some(fpm_free_cb));
                    }
                }
            }
        }
    }
    qdf_spin_unlock_bh((((&raw mut (*(fpm)).lock)) as *mut qdf_spinlock));
    return ((ret) as u32);
}

// source line 218
#[inline(always)]
unsafe extern "C" fn fpm_hash_table_delete_all_node(mut fpm: *mut fpm_table) {
    let mut hash_idx: u16 = 0 as u16;
    let mut policy: *mut dp_policy = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_policy);
    let mut lhead: *mut hlist_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_head);
    let mut tmp: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    qdf_spin_lock_bh((((&raw mut (*(fpm)).lock)) as *mut qdf_spinlock), ((b"fpm_hash_table_delete_all_node\0".as_ptr()) as *const u8));
    {
        hash_idx = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = hash_idx; let __nv = (__old).wrapping_add(1); hash_idx = __nv; __old }; }
            if !(((((hash_idx) as i32)) < ((8 as i32)))) { break '__kf_loop_1; }
            lhead = (((((((&raw mut (*(fpm)).policy_tab)) as *mut hlist_head)).wrapping_offset((hash_idx) as isize))) as *mut hlist_head);
            {
                policy = { let mut ____ptr: *mut hlist_node = (*(lhead)).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_policy) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_policy) }) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut dp_policy = { let mut ____ptr: *mut hlist_node = tmp;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_policy) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_policy) }) }; policy = __v; __v }; }
                    if !(((!(policy).is_null()) && (((1 as i32)) != 0))) { break '__kf_loop_2; }
                    fpm_policy_node_delete(fpm, policy);
                    qdf_call_rcu((((&raw mut (*(policy)).rcu)) as *mut callback_head), Some(fpm_free_cb));
                }
            }
        }
    }
    qdf_spin_unlock_bh((((&raw mut (*(fpm)).lock)) as *mut qdf_spinlock));
}

// source line 238
unsafe extern "C" fn fpm_hash_table_init(mut hl_arr: *mut hlist_head, mut len: u32) {
    let mut idx: u32 = 0 as u32;
    {
        idx = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((idx) < (len))) { break '__kf_loop_1; }
            (*(((((hl_arr).wrapping_offset((idx) as isize))) as *mut hlist_head))).first = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
        }
    }
}

// source line 246
unsafe extern "C" fn fpm_policy_attach(mut fpm: *mut fpm_table) -> u32 {
    qdf_spinlock_create((((&raw mut (*(fpm)).lock)) as *mut qdf_spinlock), ((b"fpm_policy_attach\0".as_ptr()) as *const u8), (248 as i32));
    fpm_hash_table_init((((&raw mut (*(fpm)).policy_tab)) as *mut hlist_head), (((8 as u64)) as u32));
    fpm_policy_event_notifier_init(fpm);
    return (0 as u32);
}

// source line 255
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_fpm_init(mut dp_intf: *mut wlan_dp_intf) -> u32 {
    let mut fpm_ctx: *mut fpm_table = ((__qdf_mem_malloc((104u64), ((b"dp_fpm_init\0".as_ptr()) as *const u8), (((259 as i32)) as u32))) as *mut fpm_table);
    if (!(!(fpm_ctx).is_null())) {
        return (((2 as i32)) as u32);
    }
    fpm_policy_attach(fpm_ctx);
    (*(dp_intf)).fpm_ctx = fpm_ctx;
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: init success\0".as_ptr()) as *const u8), ((b"dp_fpm_init\0".as_ptr()) as *const u8));
    return (0 as u32);
}

// source line 269
unsafe extern "C" fn fpm_policy_detach(mut fpm: *mut fpm_table) {
    fpm_hash_table_delete_all_node(fpm);
    qdf_spinlock_destroy((((&raw mut (*(fpm)).lock)) as *mut qdf_spinlock));
}

// source line 275
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_fpm_deinit(mut dp_intf: *mut wlan_dp_intf) {
    fpm_policy_detach((*(dp_intf)).fpm_ctx);
    __qdf_mem_free((((*(dp_intf)).fpm_ctx) as *mut core::ffi::c_void));
    (*(dp_intf)).fpm_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fpm_table);
    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: deinit success\0".as_ptr()) as *const u8), ((b"dp_fpm_deinit\0".as_ptr()) as *const u8));
}

// source line 283
unsafe extern "C" fn fpm_policy_update_map(mut policy: *mut dp_policy, mut new_policy: *mut dp_policy) -> u32 {
    if ((((((*(policy)).flags) as u64)) & ((1 as u64)))) != 0 {
        (*(policy)).target_tid = (*(new_policy)).target_tid;
    }
    if ((((((*(policy)).flags) as u64)) & ((2 as u64)))) != 0 {
        if ((dp_svc_inc_policy_ref_cnt_by_id((*(new_policy)).svc_id)) != ((0 as u32))) {
            return (((4 as i32)) as u32);
        }
        if ((dp_svc_dec_policy_ref_cnt_by_id((*(policy)).svc_id)) != ((0 as u32))) {
            dp_svc_dec_policy_ref_cnt_by_id((*(new_policy)).svc_id);
            return (((16 as i32)) as u32);
        }
        (*(policy)).svc_id = (*(new_policy)).svc_id;
    }
    (*(new_policy)).policy_id = (*(policy)).policy_id;
    (*(new_policy)).prio = (*(policy)).prio;
    return (0 as u32);
}

// source line 306
unsafe extern "C" fn fpm_policy_update_with_policyid(mut fpm: *mut fpm_table, mut new_policy: *mut dp_policy) -> u32 {
    let mut policy: *mut dp_policy = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_policy);
    let mut lhead: *mut hlist_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_head);
    let mut hash_idx: u16 = 0 as u16;
    let mut status: u32 = 0 as u32;
    let mut ____ptr: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    let mut __UNIQUE_ID_rcu_1190: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    let mut ____ptr__1: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    let mut __UNIQUE_ID_rcu_1192: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    '__lbl_out: {
        policy = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_policy);
        status = (((17 as i32)) as u32);
        qdf_rcu_read_lock_bh();
        {
            hash_idx = (0 as u16);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = hash_idx; let __nv = (__old).wrapping_add(1); hash_idx = __nv; __old }; }
                if !(((((hash_idx) as i32)) < ((8 as i32)))) { break '__kf_loop_1; }
                lhead = (((((((&raw mut (*(fpm)).policy_tab)) as *mut hlist_head)).wrapping_offset((hash_idx) as isize))) as *mut hlist_head);
                {
                    { {  }; { let __v: *mut dp_policy = { let mut ____ptr: *mut hlist_node = { let mut __UNIQUE_ID_rcu_1190: *mut hlist_node = { {
    {
    }
}
core::ptr::read_volatile(((((((((&raw mut (*(lhead)).first)) as *mut *mut hlist_node)) as *mut *mut hlist_node)) as *const *mut hlist_node)) as *const *mut hlist_node) };
__UNIQUE_ID_rcu_1190 };
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_policy) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_policy) }) }; policy = __v; __v } };
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut dp_policy = { let mut ____ptr__1: *mut hlist_node = { let mut __UNIQUE_ID_rcu_1192: *mut hlist_node = { {
    {
    }
}
core::ptr::read_volatile(((((((((&raw mut (*((((&raw mut (*(policy)).node)) as *mut hlist_node))).next)) as *mut *mut hlist_node)) as *mut *mut hlist_node)) as *const *mut hlist_node)) as *const *mut hlist_node) };
__UNIQUE_ID_rcu_1192 };
(if !(____ptr__1).is_null() { { {
}
(((((((____ptr__1) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_policy) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_policy) }) }; policy = __v; __v }; }
                        if !(!(policy).is_null()) { break '__kf_loop_2; }
                        if (((*(policy)).policy_id) == ((*(new_policy)).policy_id)) {
                            status = fpm_policy_update_map(policy, new_policy);
                            break '__lbl_out;
                        }
                    }
                }
            }
        }
    } // label: out
    qdf_rcu_read_unlock_bh();
    return status;
    0 as u32
}

// source line 331
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fpm_policy_update(mut fpm: *mut fpm_table, mut policy: *mut dp_policy) -> u32 {
    let mut data: policy_notifier_data = { let mut __init: policy_notifier_data = core::mem::zeroed();
__init };
    let mut ret: u32 = 0 as u32;
    if (!(!(fpm).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fpm_ctx is NULL\0".as_ptr()) as *const u8), ((b"fpm_policy_update\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    if (!(!(policy).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: policy is NULL\0".as_ptr()) as *const u8), ((b"fpm_policy_update\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    qdf_spin_lock_bh((((&raw mut (*(fpm)).lock)) as *mut qdf_spinlock), ((b"fpm_policy_update\0".as_ptr()) as *const u8));
    ret = fpm_policy_update_with_policyid(fpm, policy);
    match ((ret) as i128) {
        17 => '__kf_sw_1: {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: no policy found with policy_id:%llx\0".as_ptr()) as *const u8), ((b"fpm_policy_update\0".as_ptr()) as *const u8), (*(policy)).policy_id);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: new svc_id:%u is not valid\0".as_ptr()) as *const u8), ((b"fpm_policy_update\0".as_ptr()) as *const u8), (((*(policy)).svc_id) as i32));
            break '__kf_sw_1;
        },
        16 => '__kf_sw_1: {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: svc_id update failed\0".as_ptr()) as *const u8), ((b"fpm_policy_update\0".as_ptr()) as *const u8));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            (data).flow = (*(policy)).flow;
            (data).policy_id = (*(policy)).policy_id;
            (data).prio = (*(policy)).prio;
            fpm_policy_event_notifier_call(fpm, (((3 as i32)) as u64), (((((&raw mut (data))) as *mut policy_notifier_data)) as *mut core::ffi::c_void));
            break '__kf_sw_1;
        },
    }
    qdf_spin_unlock_bh((((&raw mut (*(fpm)).lock)) as *mut qdf_spinlock));
    return ret;
}

// source line 371
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fpm_flow_regex_match(mut flow: *mut flow_info, mut tflow: *mut flow_info) -> bool {
    if ((((((*(flow)).flags) as u64)) & ((1 as u64)))) != 0 {
        if ((((((*(flow)).flags) as u64)) & ((4 as u64)))) != 0 {
            if ((((*(flow)).src_ip).ipv4_addr) != (((*(tflow)).src_ip).ipv4_addr)) {
                return ((0 as i32)) != 0;
            }
        }
        if ((((((*(flow)).flags) as u64)) & ((8 as u64)))) != 0 {
            if ((((*(flow)).dst_ip).ipv4_addr) != (((*(tflow)).dst_ip).ipv4_addr)) {
                return ((0 as i32)) != 0;
            }
        }
    } else {
        if ((((((*(flow)).flags) as u64)) & ((2 as u64)))) != 0 {
            if ((((((*(flow)).flags) as u64)) & ((4 as u64)))) != 0 {
                if (qdf_mem_cmp((((((&raw mut ((*(flow)).src_ip).ipv6_addr)) as *mut u32)) as *const core::ffi::c_void), (((((&raw mut ((*(tflow)).src_ip).ipv6_addr)) as *mut u32)) as *const core::ffi::c_void), (16u64))) != 0 {
                    return ((0 as i32)) != 0;
                }
            }
            if ((((((*(flow)).flags) as u64)) & ((8 as u64)))) != 0 {
                if (qdf_mem_cmp((((((&raw mut ((*(flow)).dst_ip).ipv6_addr)) as *mut u32)) as *const core::ffi::c_void), (((((&raw mut ((*(tflow)).dst_ip).ipv6_addr)) as *mut u32)) as *const core::ffi::c_void), (16u64))) != 0 {
                    return ((0 as i32)) != 0;
                }
            }
        }
    }
    if ((((((*(flow)).flags) as u64)) & ((16 as u64)))) != 0 {
        if (((((*(flow)).src_port) as i32)) != ((((*(tflow)).src_port) as i32))) {
            return ((0 as i32)) != 0;
        }
    }
    if ((((((*(flow)).flags) as u64)) & ((32 as u64)))) != 0 {
        if (((((*(flow)).dst_port) as i32)) != ((((*(tflow)).dst_port) as i32))) {
            return ((0 as i32)) != 0;
        }
    }
    if ((((((*(flow)).flags) as u64)) & ((64 as u64)))) != 0 {
        if (((((*(flow)).proto) as i32)) != ((((*(tflow)).proto) as i32))) {
            return ((0 as i32)) != 0;
        }
    }
    return ((1 as i32)) != 0;
}

// source line 406
unsafe extern "C" fn fpm_is_duplicate_policy(mut fpm: *mut fpm_table, mut tpolicy: *mut dp_policy) -> bool {
    let mut policy: *mut dp_policy = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_policy);
    let mut lhead: *mut hlist_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_head);
    let mut hash_idx: u16 = 0 as u16;
    qdf_rcu_read_lock_bh();
    {
        hash_idx = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = hash_idx; let __nv = (__old).wrapping_add(1); hash_idx = __nv; __old }; }
            if !(((((hash_idx) as i32)) < ((8 as i32)))) { break '__kf_loop_1; }
            lhead = (((((((&raw mut (*(fpm)).policy_tab)) as *mut hlist_head)).wrapping_offset((hash_idx) as isize))) as *mut hlist_head);
            {
                { {  }; { let __v: *mut dp_policy = { let mut ____ptr: *mut hlist_node = { let mut __UNIQUE_ID_rcu_1194: *mut hlist_node = { {
    {
    }
}
core::ptr::read_volatile(((((((((&raw mut (*(lhead)).first)) as *mut *mut hlist_node)) as *mut *mut hlist_node)) as *const *mut hlist_node)) as *const *mut hlist_node) };
__UNIQUE_ID_rcu_1194 };
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_policy) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_policy) }) }; policy = __v; __v } };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut dp_policy = { let mut ____ptr: *mut hlist_node = { let mut __UNIQUE_ID_rcu_1196: *mut hlist_node = { {
    {
    }
}
core::ptr::read_volatile(((((((((&raw mut (*((((&raw mut (*(policy)).node)) as *mut hlist_node))).next)) as *mut *mut hlist_node)) as *mut *mut hlist_node)) as *const *mut hlist_node)) as *const *mut hlist_node) };
__UNIQUE_ID_rcu_1196 };
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_policy) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_policy) }) }; policy = __v; __v }; }
                    if !(!(policy).is_null()) { break '__kf_loop_2; }
                    if ((((((*(tpolicy)).flow).flags) == (((*(policy)).flow).flags))) && ((((fpm_flow_regex_match((((&raw mut (*(tpolicy)).flow)) as *mut flow_info), (((&raw mut (*(policy)).flow)) as *mut flow_info))) as i32)) != 0)) {
                        qdf_rcu_read_unlock_bh();
                        return ((1 as i32)) != 0;
                    }
                }
            }
        }
    }
    qdf_rcu_read_unlock_bh();
    return ((0 as i32)) != 0;
}

// source line 431
#[inline(always)]
unsafe extern "C" fn fpm_hash_table_insert_node(mut fpm: *mut fpm_table, mut hash_idx: u8, mut policy: *mut dp_policy) {
    hlist_add_head_rcu((((&raw mut (*(policy)).node)) as *mut hlist_node), (((((((&raw mut (*(fpm)).policy_tab)) as *mut hlist_head)).wrapping_offset((hash_idx) as isize))) as *mut hlist_head));
}

// source line 439
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fpm_policy_add(mut fpm: *mut fpm_table, mut policy: *mut dp_policy) -> u32 {
    let mut new_policy: *mut dp_policy = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_policy);
    let mut data: policy_notifier_data = core::mem::zeroed::<policy_notifier_data>();
    let mut policy_id: u64 = 0 as u64;
    let mut i: u8 = 0 as u8;
    let mut ret: u32 = 0 as u32;
    '__lbl_exit: {
        data = { let mut __init: policy_notifier_data = core::mem::zeroed();
__init };
        policy_id = (((255 as i32)) as u64);
        ret = (0 as u32);
        if (!(!(fpm).is_null())) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fpm_ctx is NULL\0".as_ptr()) as *const u8), ((b"fpm_policy_add\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        if (!(!(policy).is_null())) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: policy is NULL\0".as_ptr()) as *const u8), ((b"fpm_policy_add\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: new_policy:[flags:0x%x][prio:%u][policy_id:0x%llx][src_ip:%x][dst_ip:%x][src_port:%u][dst_port:%u][proto:%u][tid:%u][svc:%u]\0".as_ptr()) as *const u8), ((b"fpm_policy_add\0".as_ptr()) as *const u8), (*(policy)).flags, (((*(policy)).prio) as i32), (*(policy)).policy_id, (((*(policy)).flow).src_ip).ipv4_addr, (((*(policy)).flow).dst_ip).ipv4_addr, ((((*(policy)).flow).src_port) as i32), ((((*(policy)).flow).dst_port) as i32), ((((*(policy)).flow).proto) as i32), (((*(policy)).target_tid) as i32), (((*(policy)).svc_id) as i32));
        if (((((*(fpm)).policy_count) as i32)) == ((32 as i32))) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: count reached to max:%u\0".as_ptr()) as *const u8), ((b"fpm_policy_add\0".as_ptr()) as *const u8), (32 as i32));
            return (((4 as i32)) as u32);
        }
        if fpm_is_duplicate_policy(fpm, policy) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: duplicate entry is not allowed\0".as_ptr()) as *const u8), ((b"fpm_policy_add\0".as_ptr()) as *const u8));
            return (((4 as i32)) as u32);
        }
        qdf_spin_lock_bh((((&raw mut (*(fpm)).lock)) as *mut qdf_spinlock), ((b"fpm_policy_add\0".as_ptr()) as *const u8));
        {
            i = (0 as u8);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as i32)) < ((32 as i32)))) { break '__kf_loop_1; }
                if (!(((((((*(fpm)).policy_id_bitmap) as u64)) & ((((1 as u64)) << ((((i) as i32)) as u32))))) != 0)) {
                    policy_id = ((i) as u64);
                    { let __lp = ((&raw mut (*(fpm)).policy_id_bitmap)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as u64)) << ((((i) as i32)) as u32))) as u32))); *__lp = __nv; __nv };
                    break '__kf_loop_1;
                }
            }
        }
        if ((policy_id) == ((((255 as i32)) as u64))) {
            ret = (((4 as i32)) as u32);
            break '__lbl_exit;
        }
        if ((((((*(policy)).flags) as u64)) & ((2 as u64)))) != 0 {
            if ((dp_svc_inc_policy_ref_cnt_by_id((*(policy)).svc_id)) != ((0 as u32))) {
                qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: no service class found with svc_id:%d\0".as_ptr()) as *const u8), ((b"fpm_policy_add\0".as_ptr()) as *const u8), (((*(policy)).svc_id) as i32));
                { let __lp = ((&raw mut (*(fpm)).policy_id_bitmap)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((((1 as u64)) << ((policy_id) as u32))))) as u32))); *__lp = __nv; __nv };
                ret = (((4 as i32)) as u32);
                break '__lbl_exit;
            }
        }
        (*(policy)).policy_id = policy_id;
        new_policy = ((__qdf_mem_malloc((104u64), ((b"fpm_policy_add\0".as_ptr()) as *const u8), (((502 as i32)) as u32))) as *mut dp_policy);
        if (!(!(new_policy).is_null())) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: failed to allocate memory for new policy\0".as_ptr()) as *const u8), ((b"fpm_policy_add\0".as_ptr()) as *const u8));
            ret = (((2 as i32)) as u32);
            break '__lbl_exit;
        }
        qdf_mem_copy(((new_policy) as *mut core::ffi::c_void), ((policy) as *const core::ffi::c_void), (((104u64)) as u32));
        fpm_hash_table_insert_node(fpm, (*(policy)).prio, new_policy);
        { let __lp = ((&raw mut (*(fpm)).policy_count)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        (data).flow = (*(new_policy)).flow;
        (data).policy_id = (*(new_policy)).policy_id;
        (data).prio = (*(new_policy)).prio;
        fpm_policy_event_notifier_call(fpm, (((1 as i32)) as u64), (((((&raw mut (data))) as *mut policy_notifier_data)) as *mut core::ffi::c_void));
    } // label: exit
    qdf_spin_unlock_bh((((&raw mut (*(fpm)).lock)) as *mut qdf_spinlock));
    return ret;
    0 as u32
}

// source line 523
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fpm_policy_rem(mut fpm: *mut fpm_table, mut policy_id: u64) -> u32 {
    if (!(!(fpm).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fpm_ctx is NULL\0".as_ptr()) as *const u8), ((b"fpm_policy_rem\0".as_ptr()) as *const u8));
        return (((4 as i32)) as u32);
    }
    return fpm_hash_table_delete_node(fpm, policy_id);
}

// source line 533
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fpm_policy_get(mut fpm: *mut fpm_table, mut policies: *mut dp_policy, mut max_count: u8) -> u8 {
    let mut policy: *mut dp_policy = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_policy);
    let mut lhead: *mut hlist_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_head);
    let mut hash_idx: u16 = 0 as u16;
    let mut count: u8 = (0 as u8);
    if (!(!(fpm).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fpm_ctx is NULL\0".as_ptr()) as *const u8), ((b"fpm_policy_get\0".as_ptr()) as *const u8));
        return count;
    }
    if (!(!(policies).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: policies is NULL\0".as_ptr()) as *const u8), ((b"fpm_policy_get\0".as_ptr()) as *const u8));
        return count;
    }
    qdf_rcu_read_lock_bh();
    {
        hash_idx = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = hash_idx; let __nv = (__old).wrapping_add(1); hash_idx = __nv; __old }; }
            if !(((((hash_idx) as i32)) < ((8 as i32)))) { break '__kf_loop_1; }
            lhead = (((((((&raw mut (*(fpm)).policy_tab)) as *mut hlist_head)).wrapping_offset((hash_idx) as isize))) as *mut hlist_head);
            {
                { {  }; { let __v: *mut dp_policy = { let mut ____ptr: *mut hlist_node = { let mut __UNIQUE_ID_rcu_1198: *mut hlist_node = { {
    {
    }
}
core::ptr::read_volatile(((((((((&raw mut (*(lhead)).first)) as *mut *mut hlist_node)) as *mut *mut hlist_node)) as *const *mut hlist_node)) as *const *mut hlist_node) };
__UNIQUE_ID_rcu_1198 };
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_policy) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_policy) }) }; policy = __v; __v } };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut dp_policy = { let mut ____ptr: *mut hlist_node = { let mut __UNIQUE_ID_rcu_1200: *mut hlist_node = { {
    {
    }
}
core::ptr::read_volatile(((((((((&raw mut (*((((&raw mut (*(policy)).node)) as *mut hlist_node))).next)) as *mut *mut hlist_node)) as *mut *mut hlist_node)) as *const *mut hlist_node)) as *const *mut hlist_node) };
__UNIQUE_ID_rcu_1200 };
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_policy) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_policy) }) }; policy = __v; __v }; }
                    if !(!(policy).is_null()) { break '__kf_loop_2; }
                    if ((((((count) as i32)).wrapping_add((1 as i32)))) < (((max_count) as i32))) {
                        qdf_mem_copy(((((((policies).wrapping_offset(({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }) as isize))) as *mut dp_policy)) as *mut core::ffi::c_void), ((policy) as *const core::ffi::c_void), (((104u64)) as u32));
                    }
                }
            }
        }
    }
    qdf_rcu_read_unlock_bh();
    return count;
}

// source line 567
unsafe extern "C" fn fpm_get_metadata(mut policy: *mut dp_policy, mut skb: *mut sk_buff, mut metadata: *mut u32) -> u32 {
    let mut status: u32 = 0 as u32;
    if ((((((*(policy)).flags) as u64)) & ((2 as u64)))) != 0 {
        status = dp_svc_get_meta_data_by_id((*(policy)).svc_id, skb, metadata);
        if ((status) == ((0 as u32))) {
            return (0 as u32);
        }
    } else {
        if ((((((*(policy)).flags) as u64)) & ((1 as u64)))) != 0 {
            (*(metadata)) = (((((201326592 as i32)) | ((((*(policy)).target_tid) as i32)))) as u32);
            return (0 as u32);
        }
    }
    return (((1 as i32)) as u32);
}

// source line 587
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fpm_policy_flow_match(mut dp_intf: *mut wlan_dp_intf, mut skb: *mut sk_buff, mut metadata: *mut u32, mut flow: *mut flow_info, mut policy_id: *mut u32) -> u32 {
    let mut fpm: *mut fpm_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fpm_table);
    let mut policy: *mut dp_policy = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_policy);
    let mut lhead: *mut hlist_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_head);
    let mut hash_idx: i16 = 0 as i16;
    let mut found: u32 = 0 as u32;
    let mut ____ptr: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    let mut __UNIQUE_ID_rcu_1202: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    let mut ____ptr__1: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    let mut __UNIQUE_ID_rcu_1204: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    '__lbl_out: {
        policy = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_policy);
        found = (((1 as i32)) as u32);
        if (!(!(dp_intf).is_null())) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dp_intf is null\0".as_ptr()) as *const u8), ((b"fpm_policy_flow_match\0".as_ptr()) as *const u8));
            return (((3 as i32)) as u32);
        }
        if (!(!((*(dp_intf)).fpm_ctx).is_null())) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fpm_ctx is null\0".as_ptr()) as *const u8), ((b"fpm_policy_flow_match\0".as_ptr()) as *const u8));
            return (((3 as i32)) as u32);
        }
        if (!(!(flow).is_null())) {
            qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: flow is null\0".as_ptr()) as *const u8), ((b"fpm_policy_flow_match\0".as_ptr()) as *const u8));
            return (((3 as i32)) as u32);
        }
        fpm = (*(dp_intf)).fpm_ctx;
        qdf_rcu_read_lock_bh();
        {
            hash_idx = (((7 as i32)) as i16);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = hash_idx; let __nv = (__old).wrapping_sub(1); hash_idx = __nv; __old }; }
                if !(((((hash_idx) as i32)) >= ((0 as i32)))) { break '__kf_loop_1; }
                lhead = (((((((&raw mut (*(fpm)).policy_tab)) as *mut hlist_head)).wrapping_offset((hash_idx) as isize))) as *mut hlist_head);
                {
                    { {  }; { let __v: *mut dp_policy = { let mut ____ptr: *mut hlist_node = { let mut __UNIQUE_ID_rcu_1202: *mut hlist_node = { {
    {
    }
}
core::ptr::read_volatile(((((((((&raw mut (*(lhead)).first)) as *mut *mut hlist_node)) as *mut *mut hlist_node)) as *const *mut hlist_node)) as *const *mut hlist_node) };
__UNIQUE_ID_rcu_1202 };
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_policy) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_policy) }) }; policy = __v; __v } };
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut dp_policy = { let mut ____ptr__1: *mut hlist_node = { let mut __UNIQUE_ID_rcu_1204: *mut hlist_node = { {
    {
    }
}
core::ptr::read_volatile(((((((((&raw mut (*((((&raw mut (*(policy)).node)) as *mut hlist_node))).next)) as *mut *mut hlist_node)) as *mut *mut hlist_node)) as *const *mut hlist_node)) as *const *mut hlist_node) };
__UNIQUE_ID_rcu_1204 };
(if !(____ptr__1).is_null() { { {
}
(((((((____ptr__1) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_policy) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_policy) }) }; policy = __v; __v }; }
                        if !(!(policy).is_null()) { break '__kf_loop_2; }
                        if fpm_flow_regex_match((((&raw mut (*(policy)).flow)) as *mut flow_info), flow) {
                            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: flow matched policy_id:%llu\0".as_ptr()) as *const u8), ((b"fpm_policy_flow_match\0".as_ptr()) as *const u8), (*(policy)).policy_id);
                            (*(policy_id)) = (((*(policy)).policy_id) as u32);
                            found = fpm_get_metadata(policy, skb, metadata);
                            break '__lbl_out;
                        }
                    }
                }
            }
        }
    } // label: out
    qdf_rcu_read_unlock_bh();
    return found;
    0 as u32
}

// source line 632
#[unsafe(no_mangle)]
pub unsafe extern "C" fn dp_fpm_display_policy(mut dp_intf: *mut wlan_dp_intf) {
    let mut fpm: *mut fpm_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fpm_table);
    let mut policy: *mut dp_policy = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_policy);
    let mut lhead: *mut hlist_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_head);
    let mut hash_idx: u16 = 0 as u16;
    if (!(!(dp_intf).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dp_intf is null\0".as_ptr()) as *const u8), ((b"dp_fpm_display_policy\0".as_ptr()) as *const u8));
        return;
    }
    if (!(!((*(dp_intf)).fpm_ctx).is_null())) {
        qdf_trace_msg((((69 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: fpm_ctx is null\0".as_ptr()) as *const u8), ((b"dp_fpm_display_policy\0".as_ptr()) as *const u8));
        return;
    }
    fpm = (*(dp_intf)).fpm_ctx;
    qdf_rcu_read_lock_bh();
    {
        hash_idx = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = hash_idx; let __nv = (__old).wrapping_add(1); hash_idx = __nv; __old }; }
            if !(((((hash_idx) as i32)) < ((8 as i32)))) { break '__kf_loop_1; }
            lhead = (((((((&raw mut (*(fpm)).policy_tab)) as *mut hlist_head)).wrapping_offset((hash_idx) as isize))) as *mut hlist_head);
            {
                { {  }; { let __v: *mut dp_policy = { let mut ____ptr: *mut hlist_node = { let mut __UNIQUE_ID_rcu_1206: *mut hlist_node = { {
    {
    }
}
core::ptr::read_volatile(((((((((&raw mut (*(lhead)).first)) as *mut *mut hlist_node)) as *mut *mut hlist_node)) as *const *mut hlist_node)) as *const *mut hlist_node) };
__UNIQUE_ID_rcu_1206 };
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_policy) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_policy) }) }; policy = __v; __v } };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut dp_policy = { let mut ____ptr: *mut hlist_node = { let mut __UNIQUE_ID_rcu_1208: *mut hlist_node = { {
    {
    }
}
core::ptr::read_volatile(((((((((&raw mut (*((((&raw mut (*(policy)).node)) as *mut hlist_node))).next)) as *mut *mut hlist_node)) as *mut *mut hlist_node)) as *const *mut hlist_node)) as *const *mut hlist_node) };
__UNIQUE_ID_rcu_1208 };
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut dp_policy) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_policy) }) }; policy = __v; __v }; }
                    if !(!(policy).is_null()) { break '__kf_loop_2; }
                    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: policy_id:0x%llx prio:%u\0".as_ptr()) as *const u8), ((b"dp_fpm_display_policy\0".as_ptr()) as *const u8), (*(policy)).policy_id, (((*(policy)).prio) as i32));
                    qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: pflags:0x%x flow_flags:0x%x svc_id:%u tid:%u\0".as_ptr()) as *const u8), ((b"dp_fpm_display_policy\0".as_ptr()) as *const u8), (*(policy)).flags, ((*(policy)).flow).flags, (((*(policy)).svc_id) as i32), (((*(policy)).target_tid) as i32));
                    if (((((((*(policy)).flow).flags) as u64)) & ((1 as u64)))) != 0 {
                        if (((((((*(policy)).flow).flags) as u64)) & ((4 as u64)))) != 0 {
                            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: src_ip:0x%x\0".as_ptr()) as *const u8), ((b"dp_fpm_display_policy\0".as_ptr()) as *const u8), (((*(policy)).flow).src_ip).ipv4_addr);
                        }
                        if (((((((*(policy)).flow).flags) as u64)) & ((4 as u64)))) != 0 {
                            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: dst_ip:0x%x\0".as_ptr()) as *const u8), ((b"dp_fpm_display_policy\0".as_ptr()) as *const u8), (((*(policy)).flow).dst_ip).ipv4_addr);
                        }
                        if (((((((*(policy)).flow).flags) as u64)) & ((4 as u64)))) != 0 {
                            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: srcport:%u\0".as_ptr()) as *const u8), ((b"dp_fpm_display_policy\0".as_ptr()) as *const u8), ((((*(policy)).flow).src_port) as i32));
                        }
                        if (((((((*(policy)).flow).flags) as u64)) & ((4 as u64)))) != 0 {
                            qdf_trace_msg((((69 as i32)) as u32), (((5 as i32)) as u32), ((b"%s: dstport:%u\0".as_ptr()) as *const u8), ((b"dp_fpm_display_policy\0".as_ptr()) as *const u8), ((((*(policy)).flow).dst_port) as i32));
                        }
                    }
                }
            }
        }
    }
    qdf_rcu_read_unlock_bh();
}

