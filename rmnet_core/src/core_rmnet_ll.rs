// ===========================================================================
// LAYER 1: Module Core Logic — rmnet_ll
// Source: qcom/opensource/datarmnet/core/rmnet_ll.c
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
    pub static mut rmnet_ll_ipa_ready_status: i32 = ((-1i128) as i32);
    pub static mut rmnet_ll_stats: rmnet_ll_stats = unsafe { core::mem::zeroed() };
    #[unsafe(no_mangle)]
    pub static mut rmnet_ll_tx_lock: spinlock = unsafe { { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init } };
}
use __globals::rmnet_ll_ipa_ready_status;
use __globals::rmnet_ll_stats;
pub use __globals::rmnet_ll_tx_lock;

// source line 33
unsafe extern "C" fn rmnet_ll_buffers_submit(mut ll_ep: *mut rmnet_ll_endpoint, mut buf_list: *mut list_head) {
    let mut ll_buf: *mut rmnet_ll_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_ll_buffer);
    {
        ll_buf = { {
}
((((((((*(buf_list)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_ll_buffer) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut rmnet_ll_buffer = { {
}
(((((((((*(ll_buf)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_ll_buffer) }; ll_buf = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(ll_buf)).list)) as *mut list_head)) as *const list_head), ((buf_list) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (*(ll_buf)).submitted {
                continue '__kf_loop_1;
            }
            if (((!(((rmnet_ll_client).buffer_queue).is_some()))) || (((((rmnet_ll_client).buffer_queue).unwrap_unchecked())(ll_ep, ll_buf)) != 0)) {
                { let __lp = ((&raw mut (rmnet_ll_stats).rx_queue_err)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                if (*(ll_buf)).temp_alloc {
                    put_page((*(ll_buf)).page);
                }
            } else {
                (*(ll_buf)).submitted = ((1 as i32)) != 0;
                { let __lp = ((&raw mut (rmnet_ll_stats).rx_queue)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
        }
    }
}

// source line 56
unsafe extern "C" fn rmnet_ll_buffer_alloc(mut ll_ep: *mut rmnet_ll_endpoint, mut gfp: u32) -> *mut rmnet_ll_buffer {
    let mut ll_buf: *mut rmnet_ll_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_ll_buffer);
    let mut page: *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
    let mut addr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    page = { { let mut _res: *mut page = (core::ptr::null_mut::<core::ffi::c_void>() as *mut page);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __dev_alloc_pages_noprof(gfp, (*(ll_ep)).page_order);
    {
    }
} else {
    _res = __dev_alloc_pages_noprof(gfp, (*(ll_ep)).page_order);
}
_res } };
    if (!(!(page).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_ll_buffer);
    }
    addr = lowmem_page_address(((page) as *const page));
    ll_buf = (((((addr) as *mut u8).wrapping_offset(((*(ll_ep)).buf_len) as isize) as *mut core::ffi::c_void)) as *mut rmnet_ll_buffer);
    (*(ll_buf)).page = page;
    (*(ll_buf)).submitted = ((0 as i32)) != 0;
    INIT_LIST_HEAD((((&raw mut (*(ll_buf)).list)) as *mut list_head));
    return ll_buf;
}

// source line 75
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_ll_buffer_pool_alloc(mut ll_ep: *mut rmnet_ll_endpoint) -> i32 {
    {
        spinlock_check((((&raw mut ((*(ll_ep)).buf_pool).pool_lock)) as *mut spinlock));
        (*((((&raw mut ((*(ll_ep)).buf_pool).pool_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    INIT_LIST_HEAD((((&raw mut ((*(ll_ep)).buf_pool).buf_list)) as *mut list_head));
    ((*(ll_ep)).buf_pool).last = (((*(ll_ep)).buf_pool).buf_list).next;
    ((*(ll_ep)).buf_pool).pool_size = (0 as u32);
    return (0 as i32);
}

// source line 84
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_ll_buffer_pool_free(mut ll_ep: *mut rmnet_ll_endpoint) {
    let mut ll_buf: *mut rmnet_ll_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_ll_buffer);
    let mut tmp: *mut rmnet_ll_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_ll_buffer);
    {
        { { let __v: *mut rmnet_ll_buffer = { {
}
((((((((*((((&raw mut ((*(ll_ep)).buf_pool).buf_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_ll_buffer) }; ll_buf = __v; __v }; { let __v: *mut rmnet_ll_buffer = { {
}
(((((((((*(ll_buf)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_ll_buffer) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut rmnet_ll_buffer = tmp; ll_buf = __v; __v }; { let __v: *mut rmnet_ll_buffer = { {
}
(((((((((*(tmp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_ll_buffer) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(ll_buf)).list)) as *mut list_head)) as *const list_head), (((((&raw mut ((*(ll_ep)).buf_pool).buf_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            list_del((((&raw mut (*(ll_buf)).list)) as *mut list_head));
            put_page((*(ll_buf)).page);
        }
    }
    ((*(ll_ep)).buf_pool).last = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
}

// source line 95
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_ll_buffers_recycle(mut ll_ep: *mut rmnet_ll_endpoint) {
    let mut ll_buf: *mut rmnet_ll_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_ll_buffer);
    let mut tmp: *mut rmnet_ll_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_ll_buffer);
    let mut buf_list: list_head = core::mem::zeroed::<list_head>();
    let mut num_tre: i32 = 0 as i32;
    let mut count: i32 = 0 as i32;
    let mut iter: i32 = 0 as i32;
    '__lbl_out: {
        buf_list = { let mut __init: list_head = core::mem::zeroed();
__init.next = (((&raw mut (buf_list))) as *mut list_head);
__init.prev = (((&raw mut (buf_list))) as *mut list_head);
__init };
        count = (0 as i32);
        iter = (0 as i32);
        if (!(((rmnet_ll_client).query_free_descriptors).is_some())) {
            break '__lbl_out;
        }
        num_tre = (((rmnet_ll_client).query_free_descriptors).unwrap_unchecked())(ll_ep);
        if (!((num_tre) != 0)) {
            break '__lbl_out;
        }
        {
            { { let __v: *mut rmnet_ll_buffer = { {
}
((((((((*(((*(ll_ep)).buf_pool).last)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_ll_buffer) }; ll_buf = __v; __v }; { let __v: *mut rmnet_ll_buffer = { {
}
(((((((((*(ll_buf)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_ll_buffer) }; tmp = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut rmnet_ll_buffer = tmp; ll_buf = __v; __v }; { let __v: *mut rmnet_ll_buffer = { {
}
(((((((((*(tmp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rmnet_ll_buffer) }; tmp = __v; __v } }; }
                if !((!((list_is_head((((((&raw mut (*(ll_buf)).list)) as *mut list_head)) as *const list_head), ((((*(ll_ep)).buf_pool).last) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if (((({ let __old = iter; let __nv = (__old).wrapping_add(1); iter = __nv; __nv }) > ((16 as i32)))) || (((count) == (num_tre)))) {
                    break '__kf_loop_1;
                }
                if (*(ll_buf)).submitted {
                    continue '__kf_loop_1;
                }
                { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old };
                list_move_tail((((&raw mut (*(ll_buf)).list)) as *mut list_head), (((&raw mut (buf_list))) as *mut list_head));
            }
        }
        ((*(ll_ep)).buf_pool).last = (((&raw mut (*(ll_buf)).list)) as *mut list_head);
        if (count) != 0 {
            rmnet_ll_buffers_submit(ll_ep, (((&raw mut (buf_list))) as *mut list_head));
            list_splice_tail_init((((&raw mut (buf_list))) as *mut list_head), ((*(ll_ep)).buf_pool).last);
        }
        {
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __old }; }
                if !(((count) < (num_tre))) { break '__kf_loop_2; }
                ll_buf = rmnet_ll_buffer_alloc(ll_ep, (2080 as u32));
                if (!(!(ll_buf).is_null())) {
                    break '__kf_loop_2;
                }
                list_add_tail((((&raw mut (*(ll_buf)).list)) as *mut list_head), (((&raw mut (buf_list))) as *mut list_head));
                (*(ll_buf)).temp_alloc = ((1 as i32)) != 0;
                { let __lp = ((&raw mut (rmnet_ll_stats).rx_tmp_allocs)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            }
        }
        if (!((list_empty((((((&raw mut (buf_list))) as *mut list_head)) as *const list_head))) != 0)) {
            rmnet_ll_buffers_submit(ll_ep, (((&raw mut (buf_list))) as *mut list_head));
        }
    } // label: out
    return;
}

// source line 146
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_ll_send_skb(mut skb: *mut sk_buff) -> i32 {
    let mut rc: i32 = 0 as i32;
    spin_lock_bh((((&raw mut (rmnet_ll_tx_lock))) as *mut spinlock));
    rc = (((rmnet_ll_client).tx).unwrap_unchecked())(skb);
    spin_unlock_bh((((&raw mut (rmnet_ll_tx_lock))) as *mut spinlock));
    if (rc) != 0 {
        { let __lp = ((&raw mut (rmnet_ll_stats).tx_queue_err)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    } else {
        { let __lp = ((&raw mut (rmnet_ll_stats).tx_queue)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
    return rc;
}

// source line 161
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_ll_get_stats() -> *mut rmnet_ll_stats {
    return (((&raw mut (rmnet_ll_stats))) as *mut rmnet_ll_stats);
}

// source line 166
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_ll_get_ipa_ready_status() -> *mut i32 {
    return (((&raw mut (rmnet_ll_ipa_ready_status))) as *mut i32);
}

// source line 171
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_ll_init() -> i32 {
    return (((rmnet_ll_client).init).unwrap_unchecked())();
}

// source line 176
#[unsafe(no_mangle)]
pub unsafe extern "C" fn rmnet_ll_exit() {
    (((rmnet_ll_client).exit).unwrap_unchecked())();
}

