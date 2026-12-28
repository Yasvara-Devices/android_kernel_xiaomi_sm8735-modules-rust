// ===========================================================================
// LAYER 1: Module Core Logic — rmnet_genl
// Source: qcom/opensource/datarmnet/core/rmnet_genl.c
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
    pub static mut rmnet_genl_attr_policy: [nla_policy; 6] = unsafe { { let mut __init: [nla_policy; 6] = core::mem::zeroed();
__init[2].r#type = (((14 as i32)) as u8);
__init[3].r#type = (((11 as i32)) as u8);
__init[3].validation_type = (((1 as i32)) as u8);
__init[3].min = (((528u64)) as i16);
__init[3].max = (((528u64)) as i16);
__init[4].r#type = (((11 as i32)) as u8);
__init[4].validation_type = (((1 as i32)) as u8);
__init[4].min = (((400u64)) as i16);
__init[4].max = (((400u64)) as i16);
__init[5].r#type = (((11 as i32)) as u8);
__init[5].validation_type = (((1 as i32)) as u8);
__init[5].min = (((2u64)) as i16);
__init[5].max = (((2u64)) as i16);
__init[1].r#type = (((10 as i32)) as u8);
__init[1].len = (((255 as i32)) as u16);
__init } };
    pub static rmnet_core_genl_ops: [genl_ops; 3] = unsafe { { let mut __init: [genl_ops; 3] = core::mem::zeroed();
__init[0].cmd = (((1 as i32)) as u8);
__init[0].doit = Some(rmnet_core_genl_pid_bps_req_hdlr);
__init[0].dumpit = (Option::<unsafe extern "C" fn(*mut sk_buff, *mut netlink_callback) -> i32>::None);
__init[0].flags = (0 as u8);
__init[1].cmd = (((2 as i32)) as u8);
__init[1].doit = Some(rmnet_core_genl_pid_boost_req_hdlr);
__init[1].dumpit = (Option::<unsafe extern "C" fn(*mut sk_buff, *mut netlink_callback) -> i32>::None);
__init[1].flags = (0 as u8);
__init[2].cmd = (((3 as i32)) as u8);
__init[2].doit = Some(rmnet_core_genl_tether_info_req_hdlr);
__init[2].dumpit = (Option::<unsafe extern "C" fn(*mut sk_buff, *mut netlink_callback) -> i32>::None);
__init[2].flags = (0 as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut rmnet_core_genl_family: genl_family = unsafe { { let mut __init: genl_family = core::mem::zeroed();
__init.hdrsize = (0 as u32);
__init.name[0] = 82u8;
__init.name[1] = 77u8;
__init.name[2] = 78u8;
__init.name[3] = 69u8;
__init.name[4] = 84u8;
__init.name[5] = 95u8;
__init.name[6] = 67u8;
__init.name[7] = 79u8;
__init.name[8] = 82u8;
__init.name[9] = 69u8;
__init.version = (((1 as i32)) as u32);
__init.maxattr = (((5 as i32)) as u32);
__init.policy = (((((&raw mut (rmnet_genl_attr_policy))) as *mut nla_policy)) as *const nla_policy);
__init.ops = (((&raw const (rmnet_core_genl_ops))) as *const genl_ops);
__init.n_ops = (((3 as u64)) as u8);
__init } };
    #[unsafe(no_mangle)]
    pub static mut rmnet_pid_ht: [hlist_head; 256] = unsafe { { let mut __init: [hlist_head; 256] = core::mem::zeroed();
{ let mut __ri_1: usize = 0; while __ri_1 <= 255 {
__init[__ri_1].first = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
__ri_1 += 1; } }
__init } };
    pub static mut rmnet_pid_ht_splock: spinlock = unsafe { { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init } };
    #[unsafe(no_mangle)]
    pub static mut rmnet_core_userspace_connected: i32 = 0 as i32;
}
use __globals::rmnet_genl_attr_policy;
use __globals::rmnet_core_genl_ops;
pub use __globals::rmnet_core_genl_family;
pub use __globals::rmnet_pid_ht;
use __globals::rmnet_pid_ht_splock;
pub use __globals::rmnet_core_userspace_connected;

// source line 86
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_update_pid_and_check_boost(mut pid: i32, mut len: u32, mut boost_enable: *mut i32, mut boost_period: *mut u64) {
    let mut tmp: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    let mut node_p: *mut rmnet_pid_node_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_pid_node_s);
    let mut ht_flags: u64 = 0 as u64;
    let mut is_match_found: u8 = (0 as u8);
    let mut tx_bytes: u64 = (0 as u64);
    (*(boost_enable)) = (0 as i32);
    (*(boost_period)) = (0 as u64);
    {
        {
            (1 as i32);
            ht_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (rmnet_pid_ht_splock))) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            {
                node_p = { let mut ____ptr: *mut hlist_node = (*((((((((&raw mut (rmnet_pid_ht))) as *mut hlist_head)).wrapping_offset((hash_32(((pid) as u32), (((8 as i32)) as u32))) as isize))) as *mut hlist_head))).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_pid_node_s) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_pid_node_s) }) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut rmnet_pid_node_s = { let mut ____ptr: *mut hlist_node = tmp;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_pid_node_s) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_pid_node_s) }) }; node_p = __v; __v }; }
                    if !(((!(node_p).is_null()) && (((1 as i32)) != 0))) { break '__kf_loop_2; }
                    if ((pid) != ((*(node_p)).pid)) {
                        continue '__kf_loop_2;
                    }
                    is_match_found = (((1 as i32)) as u8);
                    { let __lp = ((&raw mut (*(node_p)).tx_bytes)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as u64)); *__lp = __nv; __nv };
                    tx_bytes = (*(node_p)).tx_bytes;
                    if ((*(node_p)).sched_boost_enable) != 0 {
                        {
                        }
                        (*(node_p)).sched_boost_enable = (0 as i32);
                        (*(boost_enable)) = (1 as i32);
                        (*(boost_period)) = (*(node_p)).sched_boost_period_ms;
                        (*(node_p)).sched_boost_remaining_ms = (((*(boost_period))) as i32);
                    }
                    break '__kf_loop_2;
                }
            }
            if (is_match_found) != 0 {
                break '__kf_loop_1;
            }
            node_p = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((72u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((72u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut rmnet_pid_node_s);
            if (!(!(node_p).is_null())) {
                break '__kf_loop_1;
            }
            (*(node_p)).pid = pid;
            (*(node_p)).tx_bytes = ((len) as u64);
            (*(node_p)).sched_boost_enable = (0 as i32);
            (*(node_p)).sched_boost_period_ms = (0 as u64);
            (*(node_p)).sched_boost_remaining_ms = (0 as i32);
            hlist_add_head_rcu((((&raw mut (*(node_p)).list)) as *mut hlist_node), (((((((&raw mut (rmnet_pid_ht))) as *mut hlist_head)).wrapping_offset((hash_32(((pid) as u32), (((8 as i32)) as u32))) as isize))) as *mut hlist_head));
            break '__kf_loop_1;
        }
        if !(((0 as i32)) != 0) { break '__kf_loop_1; }
    }
    spin_unlock_irqrestore((((&raw mut (rmnet_pid_ht_splock))) as *mut spinlock), ht_flags);
}

// source line 144
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_boost_for_pid(mut pid: i32, mut boost_enable: i32, mut boost_period: u64) {
    let mut tmp: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    let mut node_p: *mut rmnet_pid_node_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_pid_node_s);
    let mut ht_flags: u64 = 0 as u64;
    {
        {
            (1 as i32);
            ht_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (rmnet_pid_ht_splock))) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            {
                node_p = { let mut ____ptr: *mut hlist_node = (*((((((((&raw mut (rmnet_pid_ht))) as *mut hlist_head)).wrapping_offset((hash_32(((pid) as u32), (((8 as i32)) as u32))) as isize))) as *mut hlist_head))).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_pid_node_s) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_pid_node_s) }) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut rmnet_pid_node_s = { let mut ____ptr: *mut hlist_node = tmp;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_pid_node_s) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_pid_node_s) }) }; node_p = __v; __v }; }
                    if !(((!(node_p).is_null()) && (((1 as i32)) != 0))) { break '__kf_loop_2; }
                    if ((pid) != ((*(node_p)).pid)) {
                        continue '__kf_loop_2;
                    }
                    {
                    }
                    (*(node_p)).sched_boost_enable = boost_enable;
                    (*(node_p)).sched_boost_period_ms = boost_period;
                    break '__kf_loop_2;
                }
            }
            break '__kf_loop_1;
        }
        if !(((0 as i32)) != 0) { break '__kf_loop_1; }
    }
    spin_unlock_irqrestore((((&raw mut (rmnet_pid_ht_splock))) as *mut spinlock), ht_flags);
}

// source line 172
unsafe extern "C" fn rmnet_create_pid_bps_resp(mut pid_bps_resp_ptr: *mut rmnet_core_pid_bps_resp) {
    let mut time: timespec64 = core::mem::zeroed::<timespec64>();
    let mut tmp: *mut hlist_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hlist_node);
    let mut node_p: *mut rmnet_pid_node_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_pid_node_s);
    let mut ht_flags: u64 = 0 as u64;
    let mut tx_bytes_cur: u64 = 0 as u64;
    let mut byte_diff: u64 = 0 as u64;
    let mut time_diff_ns: u64 = 0 as u64;
    let mut tmp_bits: u64 = 0 as u64;
    let mut i: i32 = 0 as i32;
    let mut bkt: u16 = 0 as u16;
    ktime_get_real_ts64((((&raw mut (time))) as *mut timespec64));
    (*(pid_bps_resp_ptr)).timestamp = (((((((time).tv_sec).wrapping_mul((((1000000000 as i32)) as i64)))).wrapping_add((time).tv_nsec))) as u64);
    {
        {
            (1 as i32);
            ht_flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (rmnet_pid_ht_splock))) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            i = (0 as i32);
            {
                { { let __v: u16 = (0 as u16); bkt = __v; __v }; { let __v: *mut rmnet_pid_node_s = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_pid_node_s); node_p = __v; __v } };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = bkt; let __nv = (__old).wrapping_add(1); bkt = __nv; __old }; }
                    if !(((((node_p) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_pid_node_s)))) && (((((bkt) as u64)) < ((256 as u64)))))) { break '__kf_loop_2; }
                    {
                        node_p = { let mut ____ptr: *mut hlist_node = (*((((((((&raw mut (rmnet_pid_ht))) as *mut hlist_head)).wrapping_offset((bkt) as isize))) as *mut hlist_head))).first;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_pid_node_s) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_pid_node_s) }) };
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { let __v: *mut rmnet_pid_node_s = { let mut ____ptr: *mut hlist_node = tmp;
(if !(____ptr).is_null() { { {
}
(((((((____ptr) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_pid_node_s) } } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_pid_node_s) }) }; node_p = __v; __v }; }
                            if !(((!(node_p).is_null()) && (((1 as i32)) != 0))) { break '__kf_loop_3; }
                            tx_bytes_cur = (*(node_p)).tx_bytes;
                            if ((tx_bytes_cur) <= ((*(node_p)).tx_bytes_last_query)) {
                                hash_del((((&raw mut (*(node_p)).list)) as *mut hlist_node));
                                kfree(((node_p) as *const core::ffi::c_void));
                                continue '__kf_loop_3;
                            }
                            byte_diff = (((*(node_p)).tx_bytes).wrapping_sub((*(node_p)).tx_bytes_last_query));
                            time_diff_ns = (((*(pid_bps_resp_ptr)).timestamp).wrapping_sub((((*(node_p)).timstamp_last_query) as u64)));
                            tmp_bits = ((byte_diff).wrapping_mul((((8 as i32)) as u64)));
                            { let mut __base: u32 = (({ let mut __quotient: u64 = time_diff_ns;
{ let mut __base: u32 = (((1000000000 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = __quotient; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
__quotient = { let __a: u64 = __quotient; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
__quotient }) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp_bits; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp_bits = { let __a: u64 = tmp_bits; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem };
                            (*(node_p)).tx_bps = tmp_bits;
                            if (((*(node_p)).sched_boost_remaining_ms) >= ((1000 as i32))) {
                                { let __lp = ((&raw mut (*(node_p)).sched_boost_remaining_ms)) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_sub((1000 as i32)); *__lp = __nv; __nv };
                                {
                                }
                            } else {
                                (*(node_p)).sched_boost_remaining_ms = (0 as i32);
                            }
                            ((*((((&raw mut (*(pid_bps_resp_ptr)).list)) as *mut rmnet_core_pid_bps_info)).wrapping_offset((i) as isize))).pid = (((*(node_p)).pid) as u32);
                            ((*((((&raw mut (*(pid_bps_resp_ptr)).list)) as *mut rmnet_core_pid_bps_info)).wrapping_offset((i) as isize))).tx_bps = (*(node_p)).tx_bps;
                            ((*((((&raw mut (*(pid_bps_resp_ptr)).list)) as *mut rmnet_core_pid_bps_info)).wrapping_offset((i) as isize))).boost_remaining_ms = (((*(node_p)).sched_boost_remaining_ms) as u32);
                            (*(node_p)).timstamp_last_query = (((*(pid_bps_resp_ptr)).timestamp) as i64);
                            (*(node_p)).tx_bytes_last_query = tx_bytes_cur;
                            { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                            if ((i) >= ((32 as i32))) {
                                break '__kf_loop_3;
                            }
                        }
                    }
                }
            }
            break '__kf_loop_1;
        }
        if !(((0 as i32)) != 0) { break '__kf_loop_1; }
    }
    spin_unlock_irqrestore((((&raw mut (rmnet_pid_ht_splock))) as *mut spinlock), ht_flags);
    (*(pid_bps_resp_ptr)).list_len = ((i) as u16);
}

// source line 250
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_core_genl_send_resp(mut info: *mut genl_info, mut pid_bps_resp: *mut rmnet_core_pid_bps_resp) -> i32 {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut msg_head: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut rc: i32 = 0 as i32;
    '__lbl_out: {
        if (((!(!(info).is_null()))) || ((!(!(pid_bps_resp).is_null())))) {
            {
            }
            break '__lbl_out;
        }
        skb = genlmsg_new((528u64), (3264 as u32));
        if (!(!(skb).is_null())) {
            break '__lbl_out;
        }
        msg_head = genlmsg_put(skb, (0 as u32), (((*(info)).snd_seq).wrapping_add((((1 as i32)) as u32))), (((((&raw mut (rmnet_core_genl_family))) as *mut genl_family)) as *const genl_family), (0 as i32), (((1 as i32)) as u8));
        if (!(!(msg_head).is_null())) {
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        rc = nla_put(skb, (3 as i32), (((528u64)) as i32), ((pid_bps_resp) as *const core::ffi::c_void));
        if ((rc) != ((0 as i32))) {
            break '__lbl_out;
        }
        genlmsg_end(skb, msg_head);
        rc = genlmsg_unicast(genl_info_net(((info) as *const genl_info)), skb, (*(info)).snd_portid);
        if ((rc) != ((0 as i32))) {
            break '__lbl_out;
        }
        {
        }
        return (0 as i32);
    } // label: out
    {
    }
    rmnet_core_userspace_connected = (0 as i32);
    return ((1 as i32)).wrapping_neg();
    0 as i32
}

// source line 295
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_core_genl_pid_bps_req_hdlr(mut skb_2: *mut sk_buff, mut info: *mut genl_info) -> i32 {
    let mut na: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut pid_bps_req: rmnet_core_pid_bps_req = core::mem::zeroed::<rmnet_core_pid_bps_req>();
    let mut pid_bps_resp: rmnet_core_pid_bps_resp = core::mem::zeroed::<rmnet_core_pid_bps_resp>();
    let mut is_req_valid: i32 = (0 as i32);
    {
    }
    if (!(!(info).is_null())) {
        {
        }
        (pid_bps_resp).valid = (0 as u8);
    } else {
        na = (*((*(info)).attrs).wrapping_offset(((3 as i32)) as isize));
        if !(na).is_null() {
            if ((nla_memcpy((((((&raw mut (pid_bps_req))) as *mut rmnet_core_pid_bps_req)) as *mut core::ffi::c_void), ((na) as *const nlattr), (((528u64)) as i32))) > ((0 as i32))) {
                is_req_valid = (1 as i32);
            } else {
                {
                }
            }
        } else {
            {
            }
        }
    }
    if (!((rmnet_core_userspace_connected) != 0)) {
        rmnet_core_userspace_connected = (1 as i32);
    }
    memset((((((&raw mut (pid_bps_resp))) as *mut rmnet_core_pid_bps_resp)) as *mut core::ffi::c_void), (0 as i32), (528u64));
    if (is_req_valid) != 0 {
        rmnet_create_pid_bps_resp((((&raw mut (pid_bps_resp))) as *mut rmnet_core_pid_bps_resp));
    }
    (pid_bps_resp).valid = (((1 as i32)) as u8);
    rmnet_core_genl_send_resp(info, (((&raw mut (pid_bps_resp))) as *mut rmnet_core_pid_bps_resp));
    return (0 as i32);
}

// source line 341
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_core_genl_pid_boost_req_hdlr(mut skb_2: *mut sk_buff, mut info: *mut genl_info) -> i32 {
    let mut na: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut pid_boost_req: rmnet_core_pid_boost_req = core::mem::zeroed::<rmnet_core_pid_boost_req>();
    let mut is_req_valid: i32 = (0 as i32);
    let mut boost_pid_cnt: u16 = (((32 as i32)) as u16);
    let mut i: u16 = (0 as u16);
    {
    }
    if (!(!(info).is_null())) {
        {
        }
        return ((1 as i32)).wrapping_neg();
    }
    na = (*((*(info)).attrs).wrapping_offset(((4 as i32)) as isize));
    if !(na).is_null() {
        if ((nla_memcpy((((((&raw mut (pid_boost_req))) as *mut rmnet_core_pid_boost_req)) as *mut core::ffi::c_void), ((na) as *const nlattr), (((400u64)) as i32))) > ((0 as i32))) {
            is_req_valid = (1 as i32);
        } else {
            {
            }
            return ((1 as i32)).wrapping_neg();
        }
    } else {
        {
        }
        return ((1 as i32)).wrapping_neg();
    }
    if (((((pid_boost_req).list_len) as i32)) < ((32 as i32))) {
        boost_pid_cnt = (pid_boost_req).list_len;
    }
    if (!(((pid_boost_req).valid) != 0)) {
        boost_pid_cnt = (0 as u16);
    }
    {
        i = (0 as u16);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as i32)) < (((boost_pid_cnt) as i32)))) { break '__kf_loop_1; }
            if (((*((((&raw mut (pid_boost_req).list)) as *mut rmnet_core_pid_boost_info)).wrapping_offset((i) as isize))).boost_enabled) != 0 {
                rmnet_boost_for_pid(((((*((((&raw mut (pid_boost_req).list)) as *mut rmnet_core_pid_boost_info)).wrapping_offset((i) as isize))).pid) as i32), (1 as i32), ((((*((((&raw mut (pid_boost_req).list)) as *mut rmnet_core_pid_boost_info)).wrapping_offset((i) as isize))).boost_period) as u64));
            }
        }
    }
    return (0 as i32);
}

// source line 388
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_core_genl_tether_info_req_hdlr(mut skb_2: *mut sk_buff, mut info: *mut genl_info) -> i32 {
    let mut na: *mut nlattr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlattr);
    let mut tether_info_req: rmnet_core_tether_info_req = core::mem::zeroed::<rmnet_core_tether_info_req>();
    let mut is_req_valid: i32 = (0 as i32);
    {
    }
    if (!(!(info).is_null())) {
        {
        }
        return ((1 as i32)).wrapping_neg();
    }
    na = (*((*(info)).attrs).wrapping_offset(((5 as i32)) as isize));
    if !(na).is_null() {
        if ((nla_memcpy((((((&raw mut (tether_info_req))) as *mut rmnet_core_tether_info_req)) as *mut core::ffi::c_void), ((na) as *const nlattr), (((2u64)) as i32))) > ((0 as i32))) {
            is_req_valid = (1 as i32);
        } else {
            {
            }
            return ((1 as i32)).wrapping_neg();
        }
    } else {
        {
        }
        return ((1 as i32)).wrapping_neg();
    }
    if (!(((tether_info_req).valid) != 0)) {
        {
        }
        return ((1 as i32)).wrapping_neg();
    }
    rmnet_module_hook_perf_tether_cmd((((1 as i32)) as u8), (((tether_info_req).tether_filters_en) as u64));
    {
    }
    return (0 as i32);
}

// source line 431
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_core_genl_init() -> i32 {
    let mut ret: i32 = genl_register_family((((&raw mut (rmnet_core_genl_family))) as *mut genl_family));
    if ((ret) != ((0 as i32))) {
        {
        }
        genl_unregister_family((((((&raw mut (rmnet_core_genl_family))) as *mut genl_family)) as *const genl_family));
        return ((1 as i32)).wrapping_neg();
    }
    {
    }
    return (0 as i32);
}

// source line 449
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_core_genl_deinit() -> i32 {
    let mut ret: i32 = genl_unregister_family((((((&raw mut (rmnet_core_genl_family))) as *mut genl_family)) as *const genl_family));
    if ((ret) != ((0 as i32))) {
    }
    return (0 as i32);
}

