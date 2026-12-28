// ===========================================================================
// LAYER 1: Module Core Logic — rmnet_ll_qmap
// Source: qcom/opensource/datarmnet/core/rmnet_ll_qmap.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_rmnet_core_t15_trace_dfc_ll_switch"]
    fn trace_dfc_ll_switch(cmd: *const u8, r#type: u8, num_bearer: u8, bearers: *mut core::ffi::c_void);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut ll_wq_lock: spinlock = unsafe { { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init } };
    pub static mut ll_wq: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
}
use __globals::ll_wq_lock;
use __globals::ll_wq;

// source line 98
unsafe extern "C" fn ll_ack_fn(mut work: *mut work_struct) {
    let mut ack_work: *mut ll_ack_work = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ll_ack_work);
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut nlh: *mut nlmsghdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlmsghdr);
    let mut errmsg: *mut nlmsgerr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlmsgerr);
    let mut flags: u32 = 0 as u32;
    '__lbl_out: {
        flags = (((256 as i32)) as u32);
        ack_work = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ll_ack_work) };
        skb = nlmsg_new((20u64), (3264 as u32));
        if (!(!(skb).is_null())) {
            break '__lbl_out;
        }
        nlh = __nlmsg_put(skb, (*(ack_work)).nl_pid, (*(ack_work)).nl_seq, (2 as i32), (((20u64)) as i32), ((flags) as i32));
        errmsg = ((nlmsg_data(((nlh) as *const nlmsghdr))) as *mut nlmsgerr);
        (*(errmsg)).error = (0 as i32);
        ((*(errmsg)).msg).nlmsg_len = (((16u64)) as u32);
        ((*(errmsg)).msg).nlmsg_type = (((*(ack_work)).bearer_id) as u16);
        ((*(errmsg)).msg).nlmsg_flags = (((*(ack_work)).status_code) as u16);
        ((*(errmsg)).msg).nlmsg_seq = (((*(ack_work)).current_ch) as u32);
        ((*(errmsg)).msg).nlmsg_pid = (*(ack_work)).nl_pid;
        nlmsg_end(skb, nlh);
        rtnl_unicast(skb, (((&raw mut (init_net))) as *mut net), (*(ack_work)).nl_pid);
    } // label: out
    kfree(((ack_work) as *const core::ffi::c_void));
}

// source line 129
unsafe extern "C" fn ll_send_nl_ack(mut bearer: *mut rmnet_bearer_map) {
    let mut ack_work: *mut ll_ack_work = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ll_ack_work);
    if (!((((((*(bearer)).ch_switch).flags) & ((((1 as i32)) as u32)))) != 0)) {
        return;
    }
    ack_work = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((48u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((48u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ll_ack_work);
    if (!(!(ack_work).is_null())) {
        return;
    }
    (*(ack_work)).nl_pid = ((*(bearer)).ch_switch).nl_pid;
    (*(ack_work)).nl_seq = ((*(bearer)).ch_switch).nl_seq;
    (*(ack_work)).bearer_id = (*(bearer)).bearer_id;
    (*(ack_work)).status_code = ((*(bearer)).ch_switch).status_code;
    (*(ack_work)).current_ch = ((*(bearer)).ch_switch).current_ch;
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(ack_work)).work)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(ack_work)).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(ack_work)).work)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(ack_work)).work)) as *mut work_struct))).func = Some(ll_ack_fn);
        }
    }
    spin_lock_bh((((&raw mut (ll_wq_lock))) as *mut spinlock));
    if !(ll_wq).is_null() {
        queue_work(ll_wq, (((&raw mut (*(ack_work)).work)) as *mut work_struct));
    } else {
        kfree(((ack_work) as *const core::ffi::c_void));
    }
    spin_unlock_bh((((&raw mut (ll_wq_lock))) as *mut spinlock));
}

// source line 155
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_ll_wq_init() {
    { let mut __ret_warn_on: i32 = (((!((!(!(ll_wq).is_null()))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_rmnet_core_rmnet_ll_qmap_15();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    ll_wq = { { let mut _res: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = alloc_workqueue_noprof(((b"rmnet_ll_wq\0".as_ptr()) as *const u8), (((131074 as i32)) as u32), (1 as i32));
    {
    }
} else {
    _res = alloc_workqueue_noprof(((b"rmnet_ll_wq\0".as_ptr()) as *const u8), (((131074 as i32)) as u32), (1 as i32));
}
_res } };
}

// source line 161
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_ll_wq_exit() {
    let mut tmp: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    spin_lock_bh((((&raw mut (ll_wq_lock))) as *mut spinlock));
    if !(ll_wq).is_null() {
        tmp = ll_wq;
        ll_wq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    }
    spin_unlock_bh((((&raw mut (ll_wq_lock))) as *mut spinlock));
    if !(tmp).is_null() {
        destroy_workqueue(tmp);
    }
}

// source line 180
unsafe extern "C" fn ll_qmap_maybe_set_ch(mut qos: *mut qos_info, mut bearer: *mut rmnet_bearer_map, mut status: u8) {
    let mut ch: u8 = 0 as u8;
    if ((((status) as i32)) == ((2 as i32))) {
        ch = (0 as u8);
    } else {
        if ((((status) as i32)) == ((3 as i32))) {
            ch = (((1 as i32)) as u8);
        } else {
            return;
        }
    }
    ((*(bearer)).ch_switch).current_ch = ch;
    if (((*(bearer)).mq_idx) < ((((16 as i32)) as u32))) {
        ((*((((&raw mut (*(qos)).mq)) as *mut mq_map)).wrapping_offset(((*(bearer)).mq_idx) as isize))).is_ll_ch = (ch) != 0;
    }
}

// source line 197
unsafe extern "C" fn ll_switch_complete(mut bearer: *mut rmnet_bearer_map, mut status: u8) {
    ((*(bearer)).ch_switch).status_code = status;
    if ((((((status) as i32)) == ((4 as i32)))) && ((((((*(bearer)).ch_switch).retry_left) as i32)) != 0)) {
        ((*(bearer)).ch_switch).state = (((3 as i32)) as u32);
        mod_timer((((&raw mut ((*(bearer)).ch_switch).guard_timer)) as *mut timer_list), ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add((((3000 as i32)) as u64))));
        { let __lp = ((&raw mut ((*(bearer)).ch_switch).retry_left)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    } else {
        ((*(bearer)).ch_switch).timer_quit = ((1 as i32)) != 0;
        timer_delete((((&raw mut ((*(bearer)).ch_switch).guard_timer)) as *mut timer_list));
        ((*(bearer)).ch_switch).state = (0 as u32);
        ((*(bearer)).ch_switch).retry_left = (0 as u8);
        ll_send_nl_ack(bearer);
        ((*(bearer)).ch_switch).flags = (0 as u32);
    }
}

// source line 219
unsafe extern "C" fn ll_qmap_handle_switch_resp(mut skb: *mut sk_buff) -> i32 {
    let mut cmd: *mut qmap_ll_switch_resp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qmap_ll_switch_resp);
    let mut bearer: *mut rmnet_bearer_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_bearer_map);
    let mut qos: *mut qos_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qos_info);
    let mut dev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut i: i32 = 0 as i32;
    if (((((*(skb)).len) as u64)) < ((16u64))) {
        return ((1 as i32)).wrapping_neg();
    }
    cmd = (((*(skb)).data) as *mut qmap_ll_switch_resp);
    if (!(((*(cmd)).num_bearers) != 0)) {
        return ((1 as i32)).wrapping_neg();
    }
    if (((((*(skb)).len) as u64)) < ((((16u64)).wrapping_add((((((*(cmd)).num_bearers) as u64)).wrapping_mul((4u64))))))) {
        return ((1 as i32)).wrapping_neg();
    }
    dev = rmnet_qmap_get_dev(((*(cmd)).hdr).mux_id);
    if (!(!(dev).is_null())) {
        return ((1 as i32)).wrapping_neg();
    }
    qos = ((rmnet_get_qos_pt(dev)) as *mut qos_info);
    if (!(!(qos).is_null())) {
        return ((1 as i32)).wrapping_neg();
    }
    trace_dfc_ll_switch(((b"ACK\0".as_ptr()) as *const u8), (0 as u8), (*(cmd)).num_bearers, (((((&raw mut (*(cmd)).bearer)) as *mut qmap_ll_bearer)) as *mut core::ffi::c_void));
    spin_lock_bh((((&raw mut (*(qos)).qos_lock)) as *mut spinlock));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(cmd)).num_bearers) as i32)))) { break '__kf_loop_1; }
            bearer = qmi_rmnet_get_bearer_map(qos, ((*((((&raw mut (*(cmd)).bearer)) as *mut qmap_ll_bearer)).wrapping_offset((i) as isize))).bearer_id);
            if (!(!(bearer).is_null())) {
                continue '__kf_loop_1;
            }
            ll_qmap_maybe_set_ch(qos, bearer, ((*((((&raw mut (*(cmd)).bearer)) as *mut qmap_ll_bearer)).wrapping_offset((i) as isize))).status);
            if ((((((*(bearer)).ch_switch).state) == ((((1 as i32)) as u32)))) && (((((*(bearer)).ch_switch).switch_txid) == (((*(cmd)).hdr).tx_id)))) {
                if ((((((*((((&raw mut (*(cmd)).bearer)) as *mut qmap_ll_bearer)).wrapping_offset((i) as isize))).status) as i32)) == ((1 as i32))) {
                    ((*(bearer)).ch_switch).state = (((2 as i32)) as u32);
                } else {
                    ll_switch_complete(bearer, ((*((((&raw mut (*(cmd)).bearer)) as *mut qmap_ll_bearer)).wrapping_offset((i) as isize))).status);
                }
            }
        }
    }
    spin_unlock_bh((((&raw mut (*(qos)).qos_lock)) as *mut spinlock));
    return ((1 as i32)).wrapping_neg();
}

// source line 274
unsafe extern "C" fn ll_qmap_handle_switch_status(mut skb: *mut sk_buff) -> i32 {
    let mut cmd: *mut qmap_ll_switch_status = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qmap_ll_switch_status);
    let mut bearer: *mut rmnet_bearer_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_bearer_map);
    let mut qos: *mut qos_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qos_info);
    let mut dev: *mut net_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut net_device);
    let mut i: i32 = 0 as i32;
    if (((((*(skb)).len) as u64)) < ((16u64))) {
        return (3 as i32);
    }
    cmd = (((*(skb)).data) as *mut qmap_ll_switch_status);
    if (!(((*(cmd)).num_bearers) != 0)) {
        return (1 as i32);
    }
    if (((((*(skb)).len) as u64)) < ((((16u64)).wrapping_add((((((*(cmd)).num_bearers) as u64)).wrapping_mul((4u64))))))) {
        return (3 as i32);
    }
    dev = rmnet_qmap_get_dev(((*(cmd)).hdr).mux_id);
    if (!(!(dev).is_null())) {
        return (1 as i32);
    }
    qos = ((rmnet_get_qos_pt(dev)) as *mut qos_info);
    if (!(!(qos).is_null())) {
        return (1 as i32);
    }
    trace_dfc_ll_switch(((b"STS\0".as_ptr()) as *const u8), (0 as u8), (*(cmd)).num_bearers, (((((&raw mut (*(cmd)).bearer)) as *mut qmap_ll_bearer)) as *mut core::ffi::c_void));
    spin_lock_bh((((&raw mut (*(qos)).qos_lock)) as *mut spinlock));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((*(cmd)).num_bearers) as i32)))) { break '__kf_loop_1; }
            bearer = qmi_rmnet_get_bearer_map(qos, ((*((((&raw mut (*(cmd)).bearer)) as *mut qmap_ll_bearer)).wrapping_offset((i) as isize))).bearer_id);
            if (!(!(bearer).is_null())) {
                continue '__kf_loop_1;
            }
            ll_qmap_maybe_set_ch(qos, bearer, ((*((((&raw mut (*(cmd)).bearer)) as *mut qmap_ll_bearer)).wrapping_offset((i) as isize))).status);
            if ((((*(bearer)).ch_switch).state) == ((((2 as i32)) as u32))) {
                ll_switch_complete(bearer, ((*((((&raw mut (*(cmd)).bearer)) as *mut qmap_ll_bearer)).wrapping_offset((i) as isize))).status);
            }
        }
    }
    spin_unlock_bh((((&raw mut (*(qos)).qos_lock)) as *mut spinlock));
    return (1 as i32);
}

// source line 322
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ll_qmap_cmd_handler(mut skb: *mut sk_buff) -> i32 {
    let mut cmd: *mut qmap_cmd_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qmap_cmd_hdr);
    let mut rc: i32 = ((1 as i32)).wrapping_neg();
    cmd = (((*(skb)).data) as *mut qmap_cmd_hdr);
    if (((((*(cmd)).cmd_name) as i32)) == ((25 as i32))) {
        if ((((qmap_cmd_hdr::__bf_get_cmd_type(((cmd) as *const qmap_cmd_hdr))) as i32)) != ((1 as i32))) {
            return rc;
        }
    } else {
        if ((((qmap_cmd_hdr::__bf_get_cmd_type(((cmd) as *const qmap_cmd_hdr))) as i32)) != ((0 as i32))) {
            return rc;
        }
    }
    match (((((*(cmd)).cmd_name) as i32)) as i128) {
        25 => '__kf_sw_1: {
            rc = ll_qmap_handle_switch_resp(skb);
            break '__kf_sw_1;
        },
        26 => '__kf_sw_1: {
            rc = ll_qmap_handle_switch_status(skb);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            if ((((qmap_cmd_hdr::__bf_get_cmd_type(((cmd) as *const qmap_cmd_hdr))) as i32)) == ((0 as i32))) {
                rc = (2 as i32);
            }
        },
    }
    return rc;
}

// source line 353
unsafe extern "C" fn ll_qmap_send_switch(mut mux_id: u8, mut channel: u8, mut num_bearers: u8, mut bearer_list: *mut u8, mut txid: *mut u32) -> i32 {
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut ll_switch: *mut qmap_ll_switch = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qmap_ll_switch);
    let mut len: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    if (((((!((num_bearers) != 0))) || (((((num_bearers) as i32)) > ((15 as i32)))))) || ((!(!(bearer_list).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    len = (((((16u64)).wrapping_add(((((num_bearers) as u64)).wrapping_mul((4u64)))))) as u32);
    skb = alloc_skb(len, (2080 as u32));
    if (!(!(skb).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(skb)).protocol = (((((((63744 as i32)) as u16)) as i32)) as u16);
    ll_switch = ((skb_put(skb, len)) as *mut qmap_ll_switch);
    memset(((ll_switch) as *mut core::ffi::c_void), (0 as i32), ((len) as u64));
    qmap_cmd_hdr::__bf_set_cd_bit((((&raw mut (*(ll_switch)).hdr)) as *mut qmap_cmd_hdr), (((1 as i32)) as u8));
    ((*(ll_switch)).hdr).mux_id = mux_id;
    ((*(ll_switch)).hdr).pkt_len = ((((__fswab16(((((((len) as u64)).wrapping_sub((4u64)))) as u16))) as i32)) as u16);
    ((*(ll_switch)).hdr).cmd_name = (((25 as i32)) as u8);
    qmap_cmd_hdr::__bf_set_cmd_type((((&raw mut (*(ll_switch)).hdr)) as *mut qmap_cmd_hdr), (0 as u8));
    ((*(ll_switch)).hdr).tx_id = __fswab32(((rmnet_qmap_next_txid()) as u32));
    (*(ll_switch)).cmd_ver = (((1 as i32)) as u8);
    if ((((channel) as i32)) == ((255 as i32))) {
        (*(ll_switch)).request_type = (((3 as i32)) as u8);
    } else {
        if ((((channel) as i32)) == ((1 as i32))) {
            (*(ll_switch)).request_type = (((1 as i32)) as u8);
        } else {
            (*(ll_switch)).request_type = (((2 as i32)) as u8);
        }
    }
    (*(ll_switch)).num_bearers = num_bearers;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (((num_bearers) as i32)))) { break '__kf_loop_1; }
            ((*((((&raw mut (*(ll_switch)).bearer)) as *mut qmap_ll_bearer)).wrapping_offset((i) as isize))).bearer_id = (*(bearer_list).wrapping_offset((i) as isize));
        }
    }
    if !(txid).is_null() {
        (*(txid)) = ((*(ll_switch)).hdr).tx_id;
    }
    trace_dfc_ll_switch(((b"REQ\0".as_ptr()) as *const u8), (*(ll_switch)).request_type, (*(ll_switch)).num_bearers, (((((&raw mut (*(ll_switch)).bearer)) as *mut qmap_ll_bearer)) as *mut core::ffi::c_void));
    return rmnet_qmap_send(skb, (((255 as i32)) as u8), ((0 as i32)) != 0);
}

// source line 406
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_ll_switch(mut dev: *mut net_device, mut tcm: *mut tcmsg, mut attrlen: i32) -> i32 {
    let mut switch_to_ch: u8 = 0 as u8;
    let mut num_bearers: u8 = 0 as u8;
    let mut bearer_list: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut flags: u32 = 0 as u32;
    let mut qos: *mut qos_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qos_info);
    let mut bearer: *mut rmnet_bearer_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_bearer_map);
    let mut txid: u32 = 0 as u32;
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    '__lbl_out: {
        rc = ((22 as i32)).wrapping_neg();
        if (((!(!(dev).is_null()))) || ((!(!(tcm).is_null())))) {
            return ((22 as i32)).wrapping_neg();
        }
        switch_to_ch = (*(tcm)).tcm__pad1;
        num_bearers = (((*(tcm)).tcm__pad2) as u8);
        flags = (*(tcm)).tcm_info;
        if ((((((switch_to_ch) as i32)) != ((255 as i32)))) && (((((switch_to_ch) as i32)) >= ((2 as i32))))) {
            return ((95 as i32)).wrapping_neg();
        }
        if (((!((num_bearers) != 0))) || (((((num_bearers) as i32)) > ((15 as i32))))) {
            return ((22 as i32)).wrapping_neg();
        }
        if ((((((attrlen) as u64)).wrapping_sub((20u64)))) < (((num_bearers) as u64))) {
            return ((22 as i32)).wrapping_neg();
        }
        bearer_list = (((tcm) as *mut u8)).wrapping_offset(((20u64)) as isize);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (((num_bearers) as i32)))) { break '__kf_loop_1; }
                {
                    j = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < (((num_bearers) as i32)))) { break '__kf_loop_2; }
                        if ((((j) != (i))) && ((((((*(bearer_list).wrapping_offset((i) as isize))) as i32)) == ((((*(bearer_list).wrapping_offset((j) as isize))) as i32))))) {
                            return ((22 as i32)).wrapping_neg();
                        }
                    }
                }
            }
        }
        qos = ((rmnet_get_qos_pt(dev)) as *mut qos_info);
        if (!(!(qos).is_null())) {
            return ((22 as i32)).wrapping_neg();
        }
        spin_lock_bh((((&raw mut (*(qos)).qos_lock)) as *mut spinlock));
        {
            i = (0 as i32);
            let mut __kf_first_3: bool = true;
            '__kf_loop_3: loop {
                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (((num_bearers) as i32)))) { break '__kf_loop_3; }
                bearer = qmi_rmnet_get_bearer_map(qos, (*(bearer_list).wrapping_offset((i) as isize)));
                if (!(!(bearer).is_null())) {
                    rc = ((14 as i32)).wrapping_neg();
                    break '__lbl_out;
                }
                if ((((*(bearer)).ch_switch).state) != ((0 as u32))) {
                    rc = ((16 as i32)).wrapping_neg();
                    break '__lbl_out;
                }
            }
        }
        rc = ll_qmap_send_switch((*(qos)).mux_id, switch_to_ch, num_bearers, bearer_list, (((&raw mut (txid))) as *mut u32));
        if (rc) != 0 {
            break '__lbl_out;
        }
        {
            i = (0 as i32);
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (((num_bearers) as i32)))) { break '__kf_loop_4; }
                bearer = qmi_rmnet_get_bearer_map(qos, (*(bearer_list).wrapping_offset((i) as isize)));
                if (!(!(bearer).is_null())) {
                    continue '__kf_loop_4;
                }
                ((*(bearer)).ch_switch).switch_to_ch = switch_to_ch;
                ((*(bearer)).ch_switch).switch_txid = txid;
                ((*(bearer)).ch_switch).state = (((1 as i32)) as u32);
                ((*(bearer)).ch_switch).status_code = (((255 as i32)) as u8);
                ((*(bearer)).ch_switch).retry_left = (((if (((flags) & ((((2 as i32)) as u32)))) != 0 { (3 as i32) } else { (0 as i32) })) as u8);
                ((*(bearer)).ch_switch).flags = flags;
                ((*(bearer)).ch_switch).timer_quit = ((0 as i32)) != 0;
                mod_timer((((&raw mut ((*(bearer)).ch_switch).guard_timer)) as *mut timer_list), ((core::ptr::read_volatile(((&raw mut (jiffies))) as *const u64)).wrapping_add((((1500 as i32)) as u64))));
                ((*(bearer)).ch_switch).nl_pid = (*(tcm)).tcm_handle;
                ((*(bearer)).ch_switch).nl_seq = (*(tcm)).tcm_parent;
            }
        }
    } // label: out
    spin_unlock_bh((((&raw mut (*(qos)).qos_lock)) as *mut spinlock));
    return rc;
    0 as i32
}

// source line 497
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_ll_guard_fn(mut t: *mut timer_list) {
    let mut ch_switch: *mut rmnet_ch_switch = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_ch_switch);
    let mut bearer: *mut rmnet_bearer_map = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_bearer_map);
    let mut switch_status: i32 = 0 as i32;
    let mut txid: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    '__lbl_out: {
        '__lbl_send_err: {
            switch_status = (254 as i32);
            ch_switch = { {
}
(((((((t) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_ch_switch) };
            bearer = { {
}
(((((((ch_switch) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((128 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_bearer_map) };
            spin_lock_bh((((&raw mut (*((*(bearer)).qos)).qos_lock)) as *mut spinlock));
            if (((((((*(bearer)).ch_switch).timer_quit) as i32)) != 0) || (((((*(bearer)).ch_switch).state) == ((0 as u32))))) {
                break '__lbl_out;
            }
            if ((((*(bearer)).ch_switch).state) == ((((3 as i32)) as u32))) {
                if ((((((*(bearer)).ch_switch).current_ch) as i32)) == (((((*(bearer)).ch_switch).switch_to_ch) as i32))) {
                    switch_status = (253 as i32);
                    break '__lbl_send_err;
                }
                rc = ll_qmap_send_switch((*((*(bearer)).qos)).mux_id, ((*(bearer)).ch_switch).switch_to_ch, (((1 as i32)) as u8), (((&raw mut (*(bearer)).bearer_id)) as *mut u8), (((&raw mut (txid))) as *mut u32));
                if (!((rc) != 0)) {
                    ((*(bearer)).ch_switch).switch_txid = txid;
                    ((*(bearer)).ch_switch).state = (((1 as i32)) as u32);
                    ((*(bearer)).ch_switch).status_code = (((255 as i32)) as u8);
                    break '__lbl_out;
                }
            }
        } // label: send_err
        ((*(bearer)).ch_switch).state = (0 as u32);
        ((*(bearer)).ch_switch).status_code = ((switch_status) as u8);
        ((*(bearer)).ch_switch).retry_left = (0 as u8);
        ll_send_nl_ack(bearer);
        ((*(bearer)).ch_switch).flags = (0 as u32);
    } // label: out
    spin_unlock_bh((((&raw mut (*((*(bearer)).qos)).qos_lock)) as *mut spinlock));
}

