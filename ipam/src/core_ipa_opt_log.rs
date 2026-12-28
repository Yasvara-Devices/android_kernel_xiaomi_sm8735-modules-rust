// ===========================================================================
// LAYER 1: Module Core Logic — ipa_opt_log
// Source: qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipa_opt_log.c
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
    #[unsafe(no_mangle)]
    pub static mut ipa3_opt_log_ctx: *mut ipa_opt_log_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_opt_log_context);
    pub static ipa_opt_log_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(ipa_opt_log_open);
__init.release = Some(ipa_opt_log_release);
__init.read = Some(ipa_opt_log_read);
__init } };
}
pub use __globals::ipa3_opt_log_ctx;
use __globals::ipa_opt_log_fops;

// source line 14
unsafe extern "C" fn delete_first_node() {
    let mut msg: *mut ipa3_push_msg_wdi = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_push_msg_wdi);
    if (!((list_empty((((((&raw mut (*(ipa3_opt_log_ctx)).opt_log_msg_list)) as *mut list_head)) as *const list_head))) != 0)) {
        msg = { {
}
((((((((*((((&raw mut (*(ipa3_opt_log_ctx)).opt_log_msg_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_push_msg_wdi) };
        if !(msg).is_null() {
            list_del((((&raw mut (*(msg)).link)) as *mut list_head));
            kfree((((*(msg)).buff) as *const core::ffi::c_void));
            kfree(((msg) as *const core::ffi::c_void));
            { let __lp = ((&raw mut ((*(ipa3_opt_log_ctx)).stats).opt_log_drop_pkt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            if (atomic_read((((((&raw mut ((*(ipa3_opt_log_ctx)).stats).numer_in_queue)) as *mut atomic_t)) as *const atomic_t))) != 0 {
                atomic_dec((((&raw mut ((*(ipa3_opt_log_ctx)).stats).numer_in_queue)) as *mut atomic_t));
            }
        }
    } else {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d List Empty\n\0".as_ptr()) as *const u8), ((b"delete_first_node\0".as_ptr()) as *const u8), (30 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d List Empty\n\0".as_ptr()) as *const u8), ((b"delete_first_node\0".as_ptr()) as *const u8), (30 as i32));
                    }
                }
            }
        }
    }
}

// source line 33
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_send_opt_log_msg(mut input_string: *const u8) -> i32 {
    let mut msg: *mut ipa3_push_msg_wdi = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_push_msg_wdi);
    let mut data: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut str_len: u64 = 0 as u64;
    if (!((opt_log_state_bit_mask::__bf_get_opt_log_open((((&raw mut (*(ipa3_opt_log_ctx)).opt_log_state)) as *const opt_log_state_bit_mask))) != 0)) {
        return ((6 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Processing wdi message data\n\0".as_ptr()) as *const u8), ((b"ipa3_send_opt_log_msg\0".as_ptr()) as *const u8), (42 as i32));
            }
        }
    }
    if ((input_string) == ((core::ptr::null_mut::<core::ffi::c_void>() as *const u8))) {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Input string is NULL\n\0".as_ptr()) as *const u8), ((b"ipa3_send_opt_log_msg\0".as_ptr()) as *const u8), (44 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Input string is NULL\n\0".as_ptr()) as *const u8), ((b"ipa3_send_opt_log_msg\0".as_ptr()) as *const u8), (44 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    str_len = strlen(input_string);
    msg = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa3_push_msg_wdi);
    if ((msg) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_push_msg_wdi))) {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Memory allocation failed\n\0".as_ptr()) as *const u8), ((b"ipa3_send_opt_log_msg\0".as_ptr()) as *const u8), (51 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Memory allocation failed\n\0".as_ptr()) as *const u8), ((b"ipa3_send_opt_log_msg\0".as_ptr()) as *const u8), (51 as i32));
                    }
                }
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    data = { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = kmemdup_noprof(((input_string) as *const core::ffi::c_void), ((str_len).wrapping_add((((1 as i32)) as u64))), (3264 as u32));
    {
    }
} else {
    _res = kmemdup_noprof(((input_string) as *const core::ffi::c_void), ((str_len).wrapping_add((((1 as i32)) as u64))), (3264 as u32));
}
_res } };
    if ((data) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
        kfree(((msg) as *const core::ffi::c_void));
        return ((12 as i32)).wrapping_neg();
    }
    (*(msg)).buff = data;
    (*(msg)).len = ((str_len) as i32);
    mutex_lock((((&raw mut (*(ipa3_opt_log_ctx)).opt_log_msg_lock)) as *mut mutex));
    if ((atomic_read((((((&raw mut ((*(ipa3_opt_log_ctx)).stats).numer_in_queue)) as *mut atomic_t)) as *const atomic_t))) >= ((128 as i32))) {
        delete_first_node();
    }
    list_add_tail((((&raw mut (*(msg)).link)) as *mut list_head), (((&raw mut (*(ipa3_opt_log_ctx)).opt_log_msg_list)) as *mut list_head));
    atomic_inc((((&raw mut ((*(ipa3_opt_log_ctx)).stats).numer_in_queue)) as *mut atomic_t));
    mutex_unlock((((&raw mut (*(ipa3_opt_log_ctx)).opt_log_msg_lock)) as *mut mutex));
    __wake_up((((&raw mut (*(ipa3_opt_log_ctx)).opt_log_msg_waitq)) as *mut wait_queue_head), (((3 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    { let __lp = ((&raw mut ((*(ipa3_opt_log_ctx)).stats).opt_log_rx_pkt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
    return (0 as i32);
}

// source line 77
unsafe extern "C" fn ipa_opt_log_open(mut inode: *mut inode, mut filp: *mut file) -> i32 {
    let mut ret: i32 = (0 as i32);
    mutex_lock((((&raw mut (*(ipa3_opt_log_ctx)).ctx_lock)) as *mut mutex));
    if (opt_log_state_bit_mask::__bf_get_opt_log_init((((&raw mut (*(ipa3_opt_log_ctx)).opt_log_state)) as *const opt_log_state_bit_mask))) != 0 {
        ((*(ipa3_opt_log_ctx)).stats).opt_log_drop_pkt = (0 as u32);
        atomic_set((((&raw mut ((*(ipa3_opt_log_ctx)).stats).numer_in_queue)) as *mut atomic_t), (0 as i32));
        ((*(ipa3_opt_log_ctx)).stats).opt_log_rx_pkt = (0 as u32);
        ((*(ipa3_opt_log_ctx)).stats).opt_log_tx_diag_pkt = (0 as u32);
        opt_log_state_bit_mask::__bf_set_opt_log_open((((&raw mut (*(ipa3_opt_log_ctx)).opt_log_state)) as *mut opt_log_state_bit_mask), (((1 as i32)) as u32));
        ret = (0 as i32);
    } else {
        {
            { {
}
_printk(((b"\x013ipa %s:%d Trying to open opt log char device before initializing it\n\0".as_ptr()) as *const u8), ((b"ipa_opt_log_open\0".as_ptr()) as *const u8), (91 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Trying to open opt log char device before initializing it\n\0".as_ptr()) as *const u8), ((b"ipa_opt_log_open\0".as_ptr()) as *const u8), (91 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Trying to open opt log char device before initializing it\n\0".as_ptr()) as *const u8), ((b"ipa_opt_log_open\0".as_ptr()) as *const u8), (91 as i32));
                    }
                }
            }
        }
        ret = ((19 as i32)).wrapping_neg();
    }
    mutex_unlock((((&raw mut (*(ipa3_opt_log_ctx)).ctx_lock)) as *mut mutex));
    return ret;
}

// source line 98
unsafe extern "C" fn ipa_opt_log_release(mut inode: *mut inode, mut filp: *mut file) -> i32 {
    mutex_lock((((&raw mut (*(ipa3_opt_log_ctx)).ctx_lock)) as *mut mutex));
    opt_log_state_bit_mask::__bf_set_opt_log_open((((&raw mut (*(ipa3_opt_log_ctx)).opt_log_state)) as *mut opt_log_state_bit_mask), (0 as u32));
    mutex_unlock((((&raw mut (*(ipa3_opt_log_ctx)).ctx_lock)) as *mut mutex));
    return (1 as i32);
}

// source line 105
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_opt_log_cleanup() {
    opt_log_state_bit_mask::__bf_set_opt_log_open((((&raw mut (*(ipa3_opt_log_ctx)).opt_log_state)) as *mut opt_log_state_bit_mask), (0 as u32));
    memset((((((&raw mut (*(ipa3_opt_log_ctx)).opt_log_state)) as *mut opt_log_state_bit_mask)) as *mut core::ffi::c_void), (0 as i32), (4u64));
    ((*(ipa3_opt_log_ctx)).stats).opt_log_drop_pkt = (0 as u32);
    atomic_set((((&raw mut ((*(ipa3_opt_log_ctx)).stats).numer_in_queue)) as *mut atomic_t), (0 as i32));
    ((*(ipa3_opt_log_ctx)).stats).opt_log_rx_pkt = (0 as u32);
    ((*(ipa3_opt_log_ctx)).stats).opt_log_tx_diag_pkt = (0 as u32);
}

// source line 133
unsafe extern "C" fn ipa_opt_log_read(mut filp: *mut file, mut buf: *mut u8, mut count: u64, mut f_pos: *mut i64) -> i64 {
    let mut ret: i32 = (0 as i32);
    let mut start: *mut u8 = buf;
    let mut msg: *mut ipa3_push_msg_wdi = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_push_msg_wdi);
    let mut wait: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    wait = { let mut __init: wait_queue_entry = core::mem::zeroed();
__init.private = ((get_current()) as *mut core::ffi::c_void);
__init.func = Some(woken_wake_function);
__init.entry.next = (((&raw mut (wait).entry)) as *mut list_head);
__init.entry.prev = (((&raw mut (wait).entry)) as *mut list_head);
__init };
    add_wait_queue((((&raw mut (*(ipa3_opt_log_ctx)).opt_log_msg_waitq)) as *mut wait_queue_head), (((&raw mut (wait))) as *mut wait_queue_entry));
    '__kf_loop_1: while ((1 as i32)) != 0 {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Writing message to opt log\n\0".as_ptr()) as *const u8), ((b"ipa_opt_log_read\0".as_ptr()) as *const u8), (144 as i32));
                }
            }
        }
        if (!((opt_log_state_bit_mask::__bf_get_opt_log_open((((&raw mut (*(ipa3_opt_log_ctx)).opt_log_state)) as *const opt_log_state_bit_mask))) != 0)) {
            break '__kf_loop_1;
        }
        mutex_lock((((&raw mut (*(ipa3_opt_log_ctx)).opt_log_msg_lock)) as *mut mutex));
        msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_push_msg_wdi);
        if (!((list_empty((((((&raw mut (*(ipa3_opt_log_ctx)).opt_log_msg_list)) as *mut list_head)) as *const list_head))) != 0)) {
            msg = { {
}
((((((((*((((&raw mut (*(ipa3_opt_log_ctx)).opt_log_msg_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_push_msg_wdi) };
            list_del((((&raw mut (*(msg)).link)) as *mut list_head));
            if (atomic_read((((((&raw mut ((*(ipa3_opt_log_ctx)).stats).numer_in_queue)) as *mut atomic_t)) as *const atomic_t))) != 0 {
                atomic_dec((((&raw mut ((*(ipa3_opt_log_ctx)).stats).numer_in_queue)) as *mut atomic_t));
            }
        }
        mutex_unlock((((&raw mut (*(ipa3_opt_log_ctx)).opt_log_msg_lock)) as *mut mutex));
        if ((msg) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_push_msg_wdi))) {
            if (((((*(msg)).len) as u64)) > (count)) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d Message length greater than count\n\0".as_ptr()) as *const u8), ((b"ipa_opt_log_read\0".as_ptr()) as *const u8), (162 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Message length greater than count\n\0".as_ptr()) as *const u8), ((b"ipa_opt_log_read\0".as_ptr()) as *const u8), (162 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Message length greater than count\n\0".as_ptr()) as *const u8), ((b"ipa_opt_log_read\0".as_ptr()) as *const u8), (162 as i32));
                            }
                        }
                    }
                }
                kfree((((*(msg)).buff) as *const core::ffi::c_void));
                kfree(((msg) as *const core::ffi::c_void));
                msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_push_msg_wdi);
                ret = ((11 as i32)).wrapping_neg();
                break '__kf_loop_1;
            }
            if !((*(msg)).buff).is_null() {
                if (copy_to_user(((buf) as *mut core::ffi::c_void), (((*(msg)).buff) as *const core::ffi::c_void), (((*(msg)).len) as u64))) != 0 {
                    ret = ((14 as i32)).wrapping_neg();
                    kfree((((*(msg)).buff) as *const core::ffi::c_void));
                    kfree(((msg) as *const core::ffi::c_void));
                    msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_push_msg_wdi);
                    ret = ((11 as i32)).wrapping_neg();
                    break '__kf_loop_1;
                }
                { let __old = buf; let __nv = __old.wrapping_offset(((*(msg)).len) as isize); buf = __nv; __nv };
                { let __old = count; let __nv = __old.wrapping_sub((((*(msg)).len) as u64)); count = __nv; __nv };
                kfree((((*(msg)).buff) as *const core::ffi::c_void));
            }
            { let __lp = ((&raw mut ((*(ipa3_opt_log_ctx)).stats).opt_log_tx_diag_pkt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
            kfree(((msg) as *const core::ffi::c_void));
            msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_push_msg_wdi);
        }
        ret = ((11 as i32)).wrapping_neg();
        if ((((*(filp)).f_flags) & ((((2048 as i32)) as u32)))) != 0 {
            break '__kf_loop_1;
        }
        ret = ((4 as i32)).wrapping_neg();
        if (signal_pending(get_current())) != 0 {
            break '__kf_loop_1;
        }
        if ((start) != (buf)) {
            break '__kf_loop_1;
        }
        wait_woken((((&raw mut (wait))) as *mut wait_queue_entry), (((1 as i32)) as u32), (((9223372036854775807 as u64)) as i64));
    }
    remove_wait_queue((((&raw mut (*(ipa3_opt_log_ctx)).opt_log_msg_waitq)) as *mut wait_queue_head), (((&raw mut (wait))) as *mut wait_queue_entry));
    if ((((start) != (buf))) && (((ret) != (((14 as i32)).wrapping_neg())))) {
        ret = ((((((((buf) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as i32);
    }
    return ((ret) as i64);
}

// source line 213
#[unsafe(no_mangle)]
pub unsafe extern "C" fn opt_log_file_test() -> i32 {
    return (1 as i32);
}

// source line 217
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_opt_log_init() -> i32 {
    let mut result: i32 = 0 as i32;
    let mut cdev: *mut cdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdev);
    let mut opt_log_cdev: *mut ipa3_opt_log_char_device_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_opt_log_char_device_context);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__1: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__2: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_fail_mem_ctx: {
        '__lbl_create_char_dev0_fail: {
            '__lbl_alloc_chrdev0_region_fail: {
                '__lbl_device0_create_fail: {
                    '__lbl_cdev0_add_fail: {
                        result = (0 as i32);
                        ipa3_opt_log_ctx = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((240u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((240u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_opt_log_context);
                        if (!(!(ipa3_opt_log_ctx).is_null())) {
                            result = ((12 as i32)).wrapping_neg();
                            break '__lbl_fail_mem_ctx;
                        }
                        opt_log_cdev = (((&raw mut (*(ipa3_opt_log_ctx)).opt_log_cdev)) as *mut ipa3_opt_log_char_device_context);
                        INIT_LIST_HEAD((((&raw mut (*(ipa3_opt_log_ctx)).opt_log_msg_list)) as *mut list_head));
                        {
                            __init_waitqueue_head((((&raw mut (*(ipa3_opt_log_ctx)).opt_log_msg_waitq)) as *mut wait_queue_head), ((b"&ipa3_opt_log_ctx->opt_log_msg_waitq\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                        }
                        {
                            __mutex_init((((&raw mut (*(ipa3_opt_log_ctx)).opt_log_msg_lock)) as *mut mutex), ((b"&ipa3_opt_log_ctx->opt_log_msg_lock\0".as_ptr()) as *const u8), (((&raw mut (__key__1))) as *mut lock_class_key));
                        }
                        {
                            __mutex_init((((&raw mut (*(ipa3_opt_log_ctx)).ctx_lock)) as *mut mutex), ((b"&ipa3_opt_log_ctx->ctx_lock\0".as_ptr()) as *const u8), (((&raw mut (__key__2))) as *mut lock_class_key));
                        }
                        (*(opt_log_cdev)).class = class_create(((b"ipa_events\0".as_ptr()) as *const u8));
                        if __kforge_is_err((((*(opt_log_cdev)).class) as *const core::ffi::c_void)) {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d Error: opt_log_cdev->class NULL\n\0".as_ptr()) as *const u8), ((b"ipa_opt_log_init\0".as_ptr()) as *const u8), (238 as i32)) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Error: opt_log_cdev->class NULL\n\0".as_ptr()) as *const u8), ((b"ipa_opt_log_init\0".as_ptr()) as *const u8), (238 as i32));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Error: opt_log_cdev->class NULL\n\0".as_ptr()) as *const u8), ((b"ipa_opt_log_init\0".as_ptr()) as *const u8), (238 as i32));
                                        }
                                    }
                                }
                            }
                            result = ((19 as i32)).wrapping_neg();
                            break '__lbl_create_char_dev0_fail;
                        }
                        result = alloc_chrdev_region((((&raw mut (*(opt_log_cdev)).dev_num)) as *mut u32), (0 as u32), (((1 as i32)) as u32), ((b"ipa_events\0".as_ptr()) as *const u8));
                        if (result) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d alloc_chrdev_region error for ipa opt log\n\0".as_ptr()) as *const u8), ((b"ipa_opt_log_init\0".as_ptr()) as *const u8), (245 as i32)) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d alloc_chrdev_region error for ipa opt log\n\0".as_ptr()) as *const u8), ((b"ipa_opt_log_init\0".as_ptr()) as *const u8), (245 as i32));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d alloc_chrdev_region error for ipa opt log\n\0".as_ptr()) as *const u8), ((b"ipa_opt_log_init\0".as_ptr()) as *const u8), (245 as i32));
                                        }
                                    }
                                }
                            }
                            result = ((19 as i32)).wrapping_neg();
                            break '__lbl_alloc_chrdev0_region_fail;
                        }
                        (*(opt_log_cdev)).dev = device_create((((*(opt_log_cdev)).class) as *const class), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device), (*(opt_log_cdev)).dev_num, ((ipa3_ctx) as *mut core::ffi::c_void), ((b"ipa_events\0".as_ptr()) as *const u8));
                        if __kforge_is_err((((*(opt_log_cdev)).dev) as *const core::ffi::c_void)) {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d device_create err:%ld\n\0".as_ptr()) as *const u8), ((b"ipa_opt_log_init\0".as_ptr()) as *const u8), (253 as i32), __kforge_ptr_err((((*(opt_log_cdev)).dev) as *const core::ffi::c_void))) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d device_create err:%ld\n\0".as_ptr()) as *const u8), ((b"ipa_opt_log_init\0".as_ptr()) as *const u8), (253 as i32), __kforge_ptr_err((((*(opt_log_cdev)).dev) as *const core::ffi::c_void)));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d device_create err:%ld\n\0".as_ptr()) as *const u8), ((b"ipa_opt_log_init\0".as_ptr()) as *const u8), (253 as i32), __kforge_ptr_err((((*(opt_log_cdev)).dev) as *const core::ffi::c_void)));
                                        }
                                    }
                                }
                            }
                            result = ((__kforge_ptr_err((((*(opt_log_cdev)).dev) as *const core::ffi::c_void))) as i32);
                            break '__lbl_device0_create_fail;
                        }
                        cdev = (((&raw mut (*(opt_log_cdev)).cdev)) as *mut cdev);
                        cdev_init(cdev, (((&raw const (ipa_opt_log_fops))) as *const file_operations));
                        (*(cdev)).owner = (((&raw mut (__this_module))) as *mut module);
                        (*(cdev)).ops = (((&raw const (ipa_opt_log_fops))) as *const file_operations);
                        result = cdev_add(cdev, (*(opt_log_cdev)).dev_num, (((1 as i32)) as u32));
                        if (result) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d cdev_add err=%d\n\0".as_ptr()) as *const u8), ((b"ipa_opt_log_init\0".as_ptr()) as *const u8), (265 as i32), (result).wrapping_neg()) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d cdev_add err=%d\n\0".as_ptr()) as *const u8), ((b"ipa_opt_log_init\0".as_ptr()) as *const u8), (265 as i32), (result).wrapping_neg());
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d cdev_add err=%d\n\0".as_ptr()) as *const u8), ((b"ipa_opt_log_init\0".as_ptr()) as *const u8), (265 as i32), (result).wrapping_neg());
                                        }
                                    }
                                }
                            }
                            break '__lbl_cdev0_add_fail;
                        }
                        opt_log_state_bit_mask::__bf_set_opt_log_init((((&raw mut (*(ipa3_opt_log_ctx)).opt_log_state)) as *mut opt_log_state_bit_mask), (((1 as i32)) as u32));
                        return (0 as i32);
                    } // label: cdev0_add_fail
                    device_destroy((((*(opt_log_cdev)).class) as *const class), (*(opt_log_cdev)).dev_num);
                } // label: device0_create_fail
                unregister_chrdev_region((*(opt_log_cdev)).dev_num, (((1 as i32)) as u32));
            } // label: alloc_chrdev0_region_fail
            class_destroy((((*(opt_log_cdev)).class) as *const class));
        } // label: create_char_dev0_fail
        kfree(((ipa3_opt_log_ctx) as *const core::ffi::c_void));
        ipa3_opt_log_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_opt_log_context);
    } // label: fail_mem_ctx
    return result;
    0 as i32
}

