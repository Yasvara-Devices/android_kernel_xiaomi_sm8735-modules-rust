// ===========================================================================
// LAYER 1: Module Core Logic — rmnet_ll_ipa
// Source: qcom/opensource/datarmnet/core/rmnet_ll_ipa.c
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
    pub static mut rmnet_ll_ipa_ep: *mut rmnet_ll_endpoint = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_ll_endpoint);
    pub static mut tx_pending_list: sk_buff_head = unsafe { core::mem::zeroed() };
    #[unsafe(no_mangle)]
    pub static mut tx_pending_task: tasklet_struct = unsafe { { let mut __init: tasklet_struct = core::mem::zeroed();
__init.count.counter = (0 as i32);
__init.callback = Some(rmnet_ll_ipa_tx_pending);
__init.use_callback = ((1 as i32)) != 0;
__init } };
    #[unsafe(no_mangle)]
    pub static mut rmnet_ll_client: rmnet_ll_client_ops = unsafe { { let mut __init: rmnet_ll_client_ops = core::mem::zeroed();
__init.tx = Some(rmnet_ll_ipa_tx);
__init.init = Some(rmnet_ll_ipa_init);
__init.exit = Some(rmnet_ll_ipa_exit);
__init } };
}
use __globals::rmnet_ll_ipa_ep;
use __globals::tx_pending_list;
pub use __globals::tx_pending_task;
pub use __globals::rmnet_ll_client;

// source line 39
unsafe extern "C" fn rmnet_ll_ipa_tx_pending(mut t: *mut tasklet_struct) {
    let mut stats: *mut rmnet_ll_stats = rmnet_ll_get_stats();
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut rc: i32 = 0 as i32;
    spin_lock_bh((((&raw mut (rmnet_ll_tx_lock))) as *mut spinlock));
    '__kf_loop_1: while !({ let __v: *mut sk_buff = __skb_dequeue((((&raw mut (tx_pending_list))) as *mut sk_buff_head)); skb = __v; __v }).is_null() {
        rc = ipa_rmnet_ll_xmit(skb);
        if ((rc) == (((11 as i32)).wrapping_neg())) {
            { let __lp = ((&raw mut (*(stats)).tx_disabled)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            __skb_queue_head((((&raw mut (tx_pending_list))) as *mut sk_buff_head), skb);
            break '__kf_loop_1;
        }
        if ((rc) >= ((0 as i32))) {
            { let __lp = ((&raw mut (*(stats)).tx_fc_sent)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        } else {
            { let __lp = ((&raw mut (*(stats)).tx_fc_err)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
    }
    spin_unlock_bh((((&raw mut (rmnet_ll_tx_lock))) as *mut spinlock));
}

// source line 63
unsafe extern "C" fn rmnet_ll_ipa_rx(mut arg: *mut core::ffi::c_void, mut rx_data: *mut core::ffi::c_void) {
    let mut ll_ep: *mut rmnet_ll_endpoint = rmnet_ll_ipa_ep;
    let mut stats: *mut rmnet_ll_stats = rmnet_ll_get_stats();
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut tmp: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    if ((arg) == ((((((2 as i32)) as u64)) as *mut core::ffi::c_void))) {
        { let __lp = ((&raw mut (*(stats)).tx_enabled)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        tasklet_schedule((((&raw mut (tx_pending_task))) as *mut tasklet_struct));
        return;
    }
    if core::hint::unlikely(((arg) != ((((((1 as i32)) as u64)) as *mut core::ffi::c_void)))) {
        { {
}
_printk(((b"\x013%s: invalid arg %lu\n\0".as_ptr()) as *const u8), ((b"rmnet_ll_ipa_rx\0".as_ptr()) as *const u8), ((arg) as u64)) };
        return;
    }
    skb = ((rx_data) as *mut sk_buff);
    (*(skb)).dev = (*(ll_ep)).phys_dev;
    (*(skb)).protocol = (((((((63744 as i32)) as u16)) as i32)) as u16);
    skb_record_rx_queue(skb, (((1 as i32)) as u16));
    tmp = skb;
    '__kf_loop_1: while !(tmp).is_null() {
        (*(tmp)).priority = (((55834 as i32)) as u32);
        if ((tmp) == (skb)) {
            tmp = (*(((skb_end_pointer(((tmp) as *const sk_buff))) as *mut skb_shared_info))).frag_list;
        } else {
            tmp = (*(tmp)).next;
        }
    }
    { let __lp = ((&raw mut (*(stats)).rx_pkts)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    netif_rx(skb);
}

// source line 100
unsafe extern "C" fn rmnet_ll_ipa_probe(mut arg: *mut core::ffi::c_void) {
    let mut ll_ep: *mut rmnet_ll_endpoint = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_ll_endpoint);
    ll_ep = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((72u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((72u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut rmnet_ll_endpoint);
    if (!(!(ll_ep).is_null())) {
        { {
}
_printk(((b"\x013%s(): allocating LL CTX failed\n\0".as_ptr()) as *const u8), ((b"rmnet_ll_ipa_probe\0".as_ptr()) as *const u8)) };
        return;
    }
    (*(ll_ep)).phys_dev = dev_get_by_name((((&raw mut (init_net))) as *mut net), ((b"rmnet_ipa0\0".as_ptr()) as *const u8));
    if (!(!((*(ll_ep)).phys_dev).is_null())) {
        { {
}
_printk(((b"\x013%s(): Invalid physical device\n\0".as_ptr()) as *const u8), ((b"rmnet_ll_ipa_probe\0".as_ptr()) as *const u8)) };
        kfree(((ll_ep) as *const core::ffi::c_void));
        return;
    }
    (*(((arg) as *mut *mut rmnet_ll_endpoint))) = ll_ep;
}

// source line 120
unsafe extern "C" fn rmnet_ll_ipa_remove(mut arg: *mut core::ffi::c_void) {
    let mut ll_ep: *mut *mut rmnet_ll_endpoint = ((arg) as *mut *mut rmnet_ll_endpoint);
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    dev_put((*((*(ll_ep)))).phys_dev);
    kfree((((*(ll_ep))) as *const core::ffi::c_void));
    (*(ll_ep)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_ll_endpoint);
    spin_lock_bh((((&raw mut (rmnet_ll_tx_lock))) as *mut spinlock));
    '__kf_loop_1: while !({ let __v: *mut sk_buff = __skb_dequeue((((&raw mut (tx_pending_list))) as *mut sk_buff_head)); skb = __v; __v }).is_null() {
        kfree_skb(skb);
    }
    spin_unlock_bh((((&raw mut (rmnet_ll_tx_lock))) as *mut spinlock));
}

// source line 135
unsafe extern "C" fn rmnet_ll_ipa_ready(mut __unused: *mut core::ffi::c_void) {
    let mut rc: i32 = 0 as i32;
    let mut status: *mut i32 = rmnet_ll_get_ipa_ready_status();
    rc = ipa_register_rmnet_ll_cb(Some(rmnet_ll_ipa_probe), (((((&raw mut (rmnet_ll_ipa_ep))) as *mut *mut rmnet_ll_endpoint)) as *mut core::ffi::c_void), Some(rmnet_ll_ipa_remove), (((((&raw mut (rmnet_ll_ipa_ep))) as *mut *mut rmnet_ll_endpoint)) as *mut core::ffi::c_void), Some(rmnet_ll_ipa_rx), (((((&raw mut (rmnet_ll_ipa_ep))) as *mut *mut rmnet_ll_endpoint)) as *mut core::ffi::c_void));
    if (rc) != 0 {
        { {
}
_printk(((b"\x013%s(): Registering IPA LL callback failed with rc %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ll_ipa_ready\0".as_ptr()) as *const u8), rc) };
        if ((rc) != (((6 as i32)).wrapping_neg())) {
            (*(status)) = ((-1i128) as i32);
        } else {
            (*(status)) = ((-6i128) as i32);
        }
        return;
    }
    (*(status)) = (0 as i32);
}

// source line 159
unsafe extern "C" fn rmnet_ll_ipa_tx(mut skb: *mut sk_buff) -> i32 {
    let mut stats: *mut rmnet_ll_stats = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_ll_stats);
    let mut rc: i32 = 0 as i32;
    '__lbl_queue_skb: {
        stats = rmnet_ll_get_stats();
        if (!(!(rmnet_ll_ipa_ep).is_null())) {
            return ((19 as i32)).wrapping_neg();
        }
        if (!((skb_queue_empty((((((&raw mut (tx_pending_list))) as *mut sk_buff_head)) as *const sk_buff_head))) != 0)) {
            break '__lbl_queue_skb;
        }
        rc = ipa_rmnet_ll_xmit(skb);
        if ((rc) >= ((0 as i32))) {
            return (0 as i32);
        }
        if ((rc) != (((11 as i32)).wrapping_neg())) {
            return rc;
        }
        { let __lp = ((&raw mut (*(stats)).tx_disabled)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    } // label: queue_skb
    if ((skb_queue_len((((((&raw mut (tx_pending_list))) as *mut sk_buff_head)) as *const sk_buff_head))) >= ((((1000 as i32)) as u32))) {
        kfree_skb(skb);
        return ((12 as i32)).wrapping_neg();
    }
    __skb_queue_tail((((&raw mut (tx_pending_list))) as *mut sk_buff_head), skb);
    { let __lp = ((&raw mut (*(stats)).tx_fc_queued)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return (0 as i32);
    0 as i32
}

// source line 195
unsafe extern "C" fn rmnet_ll_ipa_init() -> i32 {
    let mut rc: i32 = 0 as i32;
    __skb_queue_head_init((((&raw mut (tx_pending_list))) as *mut sk_buff_head));
    rc = ipa_register_ipa_ready_cb(Some(rmnet_ll_ipa_ready), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if ((rc) == (((17 as i32)).wrapping_neg())) {
        rmnet_ll_ipa_ready((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        rc = (0 as i32);
    }
    return rc;
}

// source line 210
unsafe extern "C" fn rmnet_ll_ipa_exit() -> i32 {
    if !(rmnet_ll_ipa_ep).is_null() {
        ipa_unregister_rmnet_ll_cb();
        rmnet_ll_ipa_ep = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_ll_endpoint);
    }
    return (0 as i32);
}

