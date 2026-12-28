// ===========================================================================
// LAYER 1: Module Core Logic — qdf_event
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/qdf/linux/src/qdf_event.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_t71_init_completion"]
    fn init_completion(x: *mut completion);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut qdf_wait_event_list: qdf_list_s = unsafe { core::mem::zeroed() };
    pub static mut qdf_wait_event_lock: qdf_spinlock = unsafe { core::mem::zeroed() };
}
use __globals::qdf_wait_event_list;
use __globals::qdf_wait_event_lock;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_event_create: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_event_create ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_event_set: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_event_set ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_event_set_all: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_event_set_all ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_event_reset: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_event_reset ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_event_destroy: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_event_destroy ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_wait_single_event: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_wait_single_event ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_complete_wait_events: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_complete_wait_events ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_wait_for_event_completion: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_wait_for_event_completion ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_event_list_init: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_event_list_init ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_qdf_event_list_destroy: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad qdf_event_list_destroy ; .previous");

// source line 62
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_event_create(mut event: *mut qdf_evt) -> u32 {
    {
        if (!(!(event).is_null())) {
        }
    }
    if (!(!(event).is_null())) {
        return (((5 as i32)) as u32);
    }
    {
        if (!((((*(event)).cookie) != ((((305402420 as i32)) as u32))))) {
        }
    }
    if (((*(event)).cookie) == ((((305402420 as i32)) as u32))) {
        return (((8 as i32)) as u32);
    }
    init_completion((((&raw mut (*(event)).complete)) as *mut completion));
    (*(event)).cookie = (((305402420 as i32)) as u32);
    return (0 as u32);
}

// source line 81
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_event_set(mut event: *mut qdf_evt) -> u32 {
    {
        if (!(!(event).is_null())) {
        }
    }
    if (!(!(event).is_null())) {
        return (((5 as i32)) as u32);
    }
    {
        if (!((((*(event)).cookie) == ((((305402420 as i32)) as u32))))) {
        }
    }
    if (((*(event)).cookie) != ((((305402420 as i32)) as u32))) {
        return (((4 as i32)) as u32);
    }
    (*(event)).done = ((1 as i32)) != 0;
    complete((((&raw mut (*(event)).complete)) as *mut completion));
    return (0 as u32);
}

// source line 100
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_event_set_all(mut event: *mut qdf_evt) -> u32 {
    {
        if (!(!(event).is_null())) {
        }
    }
    if (!(!(event).is_null())) {
        return (((5 as i32)) as u32);
    }
    {
        if (!((((*(event)).cookie) == ((((305402420 as i32)) as u32))))) {
        }
    }
    if (((*(event)).cookie) != ((((305402420 as i32)) as u32))) {
        return (((4 as i32)) as u32);
    }
    (*(event)).done = ((1 as i32)) != 0;
    complete_all((((&raw mut (*(event)).complete)) as *mut completion));
    return (0 as u32);
}

// source line 134
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_event_reset(mut event: *mut qdf_evt) -> u32 {
    {
        if (!(!(event).is_null())) {
        }
    }
    if (!(!(event).is_null())) {
        return (((5 as i32)) as u32);
    }
    {
        if (!((((*(event)).cookie) == ((((305402420 as i32)) as u32))))) {
        }
    }
    if (((*(event)).cookie) != ((((305402420 as i32)) as u32))) {
        return (((4 as i32)) as u32);
    }
    (*(event)).done = ((0 as i32)) != 0;
    (*(event)).force_set = ((0 as i32)) != 0;
    reinit_completion((((&raw mut (*(event)).complete)) as *mut completion));
    return (0 as u32);
}

// source line 174
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_event_destroy(mut event: *mut qdf_evt) -> u32 {
    {
        if (!(!(event).is_null())) {
        }
    }
    if (!(!(event).is_null())) {
        return (((5 as i32)) as u32);
    }
    {
        if (!((((*(event)).cookie) == ((((305402420 as i32)) as u32))))) {
        }
    }
    if (((*(event)).cookie) != ((((305402420 as i32)) as u32))) {
        return (((4 as i32)) as u32);
    }
    complete_all((((&raw mut (*(event)).complete)) as *mut completion));
    memset(((event) as *mut core::ffi::c_void), (0 as i32), (40u64));
    return (0 as u32);
}

// source line 207
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_wait_single_event(mut event: *mut qdf_evt, mut timeout: u32) -> u32 {
    {
        if (!((!((((((preempt_count()) as u64)) & ((4278255360 as u64)))) != 0)))) {
        }
    }
    if (((((preempt_count()) as u64)) & ((4278255360 as u64)))) != 0 {
        return (((5 as i32)) as u32);
    }
    {
        if (!(!(event).is_null())) {
        }
    }
    if (!(!(event).is_null())) {
        return (((5 as i32)) as u32);
    }
    {
        if (!((((*(event)).cookie) == ((((305402420 as i32)) as u32))))) {
        }
    }
    if (((*(event)).cookie) != ((((305402420 as i32)) as u32))) {
        return (((4 as i32)) as u32);
    }
    if (timeout) != 0 {
        let mut ret: i64 = ((wait_for_completion_timeout((((&raw mut (*(event)).complete)) as *mut completion), ((((qdf_timer_get_multiplier()) as u64)).wrapping_mul(msecs_to_jiffies(timeout))))) as i64);
        if ((ret) <= ((0 as i64))) {
            return (((15 as i32)) as u32);
        }
    } else {
        wait_for_completion((((&raw mut (*(event)).complete)) as *mut completion));
    }
    return (0 as u32);
}

// source line 248
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_complete_wait_events() {
    let mut event_node: *mut qdf_evt_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_evt_node);
    let mut list_node: *mut list_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head);
    let mut status: u32 = 0 as u32;
    if qdf_list_empty((((&raw mut (qdf_wait_event_list))) as *mut qdf_list_s)) {
        return;
    }
    qdf_spin_lock((((&raw mut (qdf_wait_event_lock))) as *mut qdf_spinlock), ((b"qdf_complete_wait_events\0".as_ptr()) as *const u8));
    qdf_list_peek_front((((&raw mut (qdf_wait_event_list))) as *mut qdf_list_s), (((&raw mut (list_node))) as *mut *mut list_head));
    '__kf_loop_1: while !(list_node).is_null() {
        event_node = { {
}
(((((((list_node) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut qdf_evt_node) };
        if (!((*((*(event_node)).pevent)).done)) {
            (*((*(event_node)).pevent)).force_set = ((1 as i32)) != 0;
            qdf_event_set((*(event_node)).pevent);
        }
        status = qdf_list_peek_next((((&raw mut (qdf_wait_event_list))) as *mut qdf_list_s), (((&raw mut (*(event_node)).node)) as *mut list_head), (((&raw mut (list_node))) as *mut *mut list_head));
        if (!((((0 as u32)) == (status)))) {
            break '__kf_loop_1;
        }
    }
    qdf_spin_unlock((((&raw mut (qdf_wait_event_lock))) as *mut qdf_spinlock));
}

// source line 294
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_wait_for_event_completion(mut event: *mut qdf_evt, mut timeout: u32) -> u32 {
    let mut event_node: *mut qdf_evt_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut qdf_evt_node);
    let mut status: u32 = 0 as u32;
    let mut ret: i64 = 0 as i64;
    '__lbl_free_node: {
        '__lbl_list_remove: {
            {
                if (!((!((((((preempt_count()) as u64)) & ((4278255360 as u64)))) != 0)))) {
                }
            }
            if (((((preempt_count()) as u64)) & ((4278255360 as u64)))) != 0 {
                return (((5 as i32)) as u32);
            }
            {
                if (!(!(event).is_null())) {
                }
            }
            if (!(!(event).is_null())) {
                return (((5 as i32)) as u32);
            }
            {
                if (!((((*(event)).cookie) == ((((305402420 as i32)) as u32))))) {
                }
            }
            if (((*(event)).cookie) != ((((305402420 as i32)) as u32))) {
                return (((4 as i32)) as u32);
            }
            event_node = ((__qdf_mem_malloc((24u64), ((b"qdf_wait_for_event_completion\0".as_ptr()) as *const u8), (((312 as i32)) as u32))) as *mut qdf_evt_node);
            if (!(!(event_node).is_null())) {
                return (((2 as i32)) as u32);
            }
            (*(event_node)).pevent = event;
            qdf_spin_lock((((&raw mut (qdf_wait_event_lock))) as *mut qdf_spinlock), ((b"qdf_wait_for_event_completion\0".as_ptr()) as *const u8));
            status = qdf_list_insert_back((((&raw mut (qdf_wait_event_list))) as *mut qdf_list_s), (((&raw mut (*(event_node)).node)) as *mut list_head));
            qdf_spin_unlock((((&raw mut (qdf_wait_event_lock))) as *mut qdf_spinlock));
            if (((0 as u32)) != (status)) {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to insert event into tracking list\0".as_ptr()) as *const u8), ((b"qdf_wait_for_event_completion\0".as_ptr()) as *const u8));
                break '__lbl_free_node;
            }
            if (timeout) != 0 {
                ret = ((wait_for_completion_timeout((((&raw mut (*(event)).complete)) as *mut completion), ((((qdf_timer_get_multiplier()) as u64)).wrapping_mul(msecs_to_jiffies(timeout))))) as i64);
                if ((ret) <= ((0 as i64))) {
                    status = (((15 as i32)) as u32);
                    break '__lbl_list_remove;
                }
            } else {
                wait_for_completion((((&raw mut (*(event)).complete)) as *mut completion));
            }
            if (*(event)).force_set {
                status = (((5 as i32)) as u32);
            }
        } // label: list_remove
        qdf_spin_lock((((&raw mut (qdf_wait_event_lock))) as *mut qdf_spinlock), ((b"qdf_wait_for_event_completion\0".as_ptr()) as *const u8));
        qdf_list_remove_node((((&raw mut (qdf_wait_event_list))) as *mut qdf_list_s), (((&raw mut (*(event_node)).node)) as *mut list_head));
        qdf_spin_unlock((((&raw mut (qdf_wait_event_lock))) as *mut qdf_spinlock));
    } // label: free_node
    __qdf_mem_free(((event_node) as *mut core::ffi::c_void));
    return status;
    0 as u32
}

// source line 367
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_event_list_init() {
    qdf_list_create((((&raw mut (qdf_wait_event_list))) as *mut qdf_list_s), (((10 as i32)) as u32));
    qdf_spinlock_create((((&raw mut (qdf_wait_event_lock))) as *mut qdf_spinlock), ((b"qdf_event_list_init\0".as_ptr()) as *const u8), (370 as i32));
}

// source line 382
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qdf_event_list_destroy() {
    qdf_list_destroy((((&raw mut (qdf_wait_event_list))) as *mut qdf_list_s));
    qdf_spinlock_destroy((((&raw mut (qdf_wait_event_lock))) as *mut qdf_spinlock));
}

