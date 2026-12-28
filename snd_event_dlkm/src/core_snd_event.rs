// ===========================================================================
// LAYER 1: Module Core Logic — snd_event
// Source: qcom/opensource/audio-kernel/soc/snd_event.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    pub static mut snd_event_mutex: mutex = unsafe { { let mut __init: mutex = core::mem::zeroed();
__init.owner.counter = (0 as i64);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut mutex_waiter);
__init } };
    pub static mut snd_event_client_list: list_head = unsafe { { let mut __init: list_head = core::mem::zeroed();
__init.next = (((&raw mut (snd_event_client_list))) as *mut list_head);
__init.prev = (((&raw mut (snd_event_client_list))) as *mut list_head);
__init } };
    pub static mut master: *mut snd_master = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_master);
}
use __globals::snd_event_mutex;
use __globals::snd_event_client_list;
use __globals::master;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_snd_event_client_register: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad snd_event_client_register ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_snd_event_client_deregister: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad snd_event_client_deregister ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_snd_event_mstr_add_client: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad snd_event_mstr_add_client ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_snd_event_master_register: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad snd_event_master_register ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_snd_event_master_deregister: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad snd_event_master_deregister ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_snd_event_notify: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad snd_event_notify ; .previous");

// source line 51
unsafe extern "C" fn find_snd_event_client(mut dev: *mut device) -> *mut snd_event_client {
    let mut c: *mut snd_event_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_event_client);
    {
        c = { {
}
((((((((*((((&raw mut (snd_event_client_list))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut snd_event_client) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut snd_event_client = { {
}
(((((((((*(c)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut snd_event_client) }; c = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(c)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (snd_event_client_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((*(c)).dev) == (dev))) && (!((*(c)).ops).is_null())) {
                return c;
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_event_client);
}

// source line 62
unsafe extern "C" fn check_and_update_fwk_state() -> i32 {
    let mut new_fwk_state: bool = false;
    let mut c: *mut snd_event_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_event_client);
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    '__lbl_exit: {
        '__lbl_dev_en_failed: {
            '__lbl_mstr_en_failed: {
                new_fwk_state = ((1 as i32)) != 0;
                ret = (0 as i32);
                i = (0 as i32);
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u64)) < ((*((*(master)).clients)).num_clients))) { break '__kf_loop_1; }
                        c = ((*((*((*(master)).clients)).cl_arr).wrapping_offset((i) as isize))).clnt;
                        { let __old = new_fwk_state; let __nv = (__old & (((((*(c)).state) as i32)) != 0)); new_fwk_state = __nv; __nv };
                    }
                }
                { let __old = new_fwk_state; let __nv = (__old & (((((*(master)).state) as i32)) != 0)); new_fwk_state = __nv; __nv };
                if ((((((*(master)).fwk_state) as i32)) ^ (((new_fwk_state) as i32)))) != 0 {
                    if new_fwk_state {
                        {
                            i = (0 as i32);
                            let mut __kf_first_2: bool = true;
                            '__kf_loop_2: loop {
                                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((((i) as u64)) < ((*((*(master)).clients)).num_clients))) { break '__kf_loop_2; }
                                c = ((*((*((*(master)).clients)).cl_arr).wrapping_offset((i) as isize))).clnt;
                                if ((*((*(c)).ops)).enable).is_some() {
                                    ret = (((*((*(c)).ops)).enable).unwrap_unchecked())((*(c)).dev, (*(c)).data);
                                    if (ret) != 0 {
                                        {
                                            if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"check_and_update_fwk_state\0".as_ptr()) as *const u8))) != 0 {
                                                { {
}
_dev_err((((*(c)).dev) as *const device), ((b"%s: enable failed\n\0".as_ptr()) as *const u8), ((b"check_and_update_fwk_state\0".as_ptr()) as *const u8));
 };
                                            }
                                        }
                                        break '__lbl_dev_en_failed;
                                    }
                                }
                            }
                        }
                        if ((*((*(master)).ops)).enable).is_some() {
                            ret = (((*((*(master)).ops)).enable).unwrap_unchecked())((*(master)).dev, (*(master)).data);
                            if (ret) != 0 {
                                {
                                    if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"check_and_update_fwk_state\0".as_ptr()) as *const u8))) != 0 {
                                        { {
}
_dev_err((((*(master)).dev) as *const device), ((b"%s: enable failed\n\0".as_ptr()) as *const u8), ((b"check_and_update_fwk_state\0".as_ptr()) as *const u8));
 };
                                    }
                                }
                                break '__lbl_mstr_en_failed;
                            }
                        }
                    } else {
                        if ((*((*(master)).ops)).disable).is_some() {
                            (((*((*(master)).ops)).disable).unwrap_unchecked())((*(master)).dev, (*(master)).data);
                        }
                        {
                            i = (0 as i32);
                            let mut __kf_first_3: bool = true;
                            '__kf_loop_3: loop {
                                if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((((i) as u64)) < ((*((*(master)).clients)).num_clients))) { break '__kf_loop_3; }
                                c = ((*((*((*(master)).clients)).cl_arr).wrapping_offset((i) as isize))).clnt;
                                if ((*((*(c)).ops)).disable).is_some() {
                                    (((*((*(c)).ops)).disable).unwrap_unchecked())((*(c)).dev, (*(c)).data);
                                }
                            }
                        }
                    }
                    (*(master)).fwk_state = new_fwk_state;
                }
                break '__lbl_exit;
            } // label: mstr_en_failed
            i = (((*((*(master)).clients)).num_clients) as i32);
        } // label: dev_en_failed
        {
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
                if !(((i) > ((0 as i32)))) { break '__kf_loop_4; }
                c = ((*((*((*(master)).clients)).cl_arr).wrapping_offset((((i).wrapping_sub((1 as i32)))) as isize))).clnt;
                if ((*((*(c)).ops)).disable).is_some() {
                    (((*((*(c)).ops)).disable).unwrap_unchecked())((*(c)).dev, (*(c)).data);
                }
            }
        }
    } // label: exit
    return ret;
    0 as i32
}

// source line 125
unsafe extern "C" fn snd_event_find_clients(mut __loc_master: *mut snd_master) -> i32 {
    let mut clients: *mut snd_event_clients = (*(__loc_master)).clients;
    let mut i: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((*(clients)).num_clients))) { break '__kf_loop_1; }
            let mut c_arr: *mut snd_event_client_array = (((((*(clients)).cl_arr).wrapping_offset((i) as isize))) as *mut snd_event_client_array);
            let mut c: *mut snd_event_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_event_client);
            if !((*(c_arr)).dev).is_null() {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"snd_event_find_clients\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: client already present dev=%pK\n\0".as_ptr()) as *const u8), ((b"snd_event_find_clients\0".as_ptr()) as *const u8), (*(c_arr)).dev) };
}
 };
                continue '__kf_loop_1;
            }
            {
                c = { {
}
((((((((*((((&raw mut (snd_event_client_list))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut snd_event_client) };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut snd_event_client = { {
}
(((((((((*(c)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut snd_event_client) }; c = __v; __v }; }
                    if !((!((list_is_head((((((&raw mut (*(c)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (snd_event_client_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                    if (*(c)).attached {
                        continue '__kf_loop_2;
                    }
                    if ((((*(c_arr)).compare).unwrap_unchecked())((*(c)).dev, (*(c_arr)).data)) != 0 {
                        {  };
                        (*(c_arr)).dev = (*(c)).dev;
                        (*(c_arr)).clnt = c;
                        (*(c)).attached = ((1 as i32)) != 0;
                        break '__kf_loop_2;
                    }
                }
            }
            if (!(!((*(c_arr)).dev).is_null())) {
                {  };
                ret = ((6 as i32)).wrapping_neg();
                break '__kf_loop_1;
            }
        }
    }
    return ret;
}

// source line 178
#[unsafe(no_mangle)]
pub unsafe extern "C" fn snd_event_client_register(mut dev: *mut device, mut snd_ev_ops: *const snd_event_ops, mut data: *mut core::ffi::c_void) -> i32 {
    let mut c: *mut snd_event_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_event_client);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit: {
        if (!(!(dev).is_null())) {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"snd_event_client_register\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: dev is NULL\n\0".as_ptr()) as *const u8), ((b"snd_event_client_register\0".as_ptr()) as *const u8)) };
}
 };
            return ((22 as i32)).wrapping_neg();
        }
        c = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((48u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((48u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut snd_event_client);
        if (!(!(c).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        (*(c)).dev = dev;
        (*(c)).ops = snd_ev_ops;
        (*(c)).data = data;
        {  };
        mutex_lock((((&raw mut (snd_event_mutex))) as *mut mutex));
        list_add_tail((((&raw mut (*(c)).node)) as *mut list_head), (((&raw mut (snd_event_client_list))) as *mut list_head));
        if ((!(master).is_null()) && ((!((*(master)).clients_found)))) {
            if (snd_event_find_clients(master)) != 0 {
                {  };
                break '__lbl_exit;
            }
            (*(master)).clients_found = ((1 as i32)) != 0;
        }
    } // label: exit
    mutex_unlock((((&raw mut (snd_event_mutex))) as *mut mutex));
    return (0 as i32);
    0 as i32
}

// source line 225
#[unsafe(no_mangle)]
pub unsafe extern "C" fn snd_event_client_deregister(mut dev: *mut device) -> i32 {
    let mut c: *mut snd_event_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_event_client);
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut d: *mut snd_event_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_event_client);
    let mut dev_found: bool = false;
    '__lbl_exit: {
        ret = (0 as i32);
        i = (0 as i32);
        if (!(!(dev).is_null())) {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"snd_event_client_deregister\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: dev is NULL\n\0".as_ptr()) as *const u8), ((b"snd_event_client_deregister\0".as_ptr()) as *const u8)) };
}
 };
            return ((22 as i32)).wrapping_neg();
        }
        {  };
        mutex_lock((((&raw mut (snd_event_mutex))) as *mut mutex));
        if (list_empty((((((&raw mut (snd_event_client_list))) as *mut list_head)) as *const list_head))) != 0 {
            {  };
            ret = ((19 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        c = find_snd_event_client(dev);
        if (((!(!(c).is_null()))) || ((((*(c)).dev) != (dev)))) {
            {  };
            ret = ((19 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        (*(c)).state = ((0 as i32)) != 0;
        if !(master).is_null() {
            dev_found = ((0 as i32)) != 0;
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u64)) < ((*((*(master)).clients)).num_clients))) { break '__kf_loop_1; }
                    d = ((*((*((*(master)).clients)).cl_arr).wrapping_offset((i) as isize))).clnt;
                    if (((*(c)).dev) == ((*(d)).dev)) {
                        dev_found = ((1 as i32)) != 0;
                        break '__kf_loop_1;
                    }
                }
            }
            if dev_found {
                if (*(master)).clients_found {
                    ret = check_and_update_fwk_state();
                    (*(master)).clients_found = ((0 as i32)) != 0;
                }
                ((*((*((*(master)).clients)).cl_arr).wrapping_offset((i) as isize))).dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
            }
        }
        list_del((((&raw mut (*(c)).node)) as *mut list_head));
        kfree(((c) as *const core::ffi::c_void));
    } // label: exit
    mutex_unlock((((&raw mut (snd_event_mutex))) as *mut mutex));
    return ret;
    0 as i32
}

// source line 292
#[unsafe(no_mangle)]
pub unsafe extern "C" fn snd_event_mstr_add_client(mut snd_clients: *mut *mut snd_event_clients, mut compare: Option<unsafe extern "C" fn(*mut device, *mut core::ffi::c_void) -> i32>, mut data: *mut core::ffi::c_void) {
    let mut client: *mut snd_event_clients = (*(snd_clients));
    if __kforge_is_err(((client) as *const core::ffi::c_void)) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"snd_event_mstr_add_client\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: snd_clients is invalid\n\0".as_ptr()) as *const u8), ((b"snd_event_mstr_add_client\0".as_ptr()) as *const u8)) };
}
 };
        return;
    }
    if (!(!(client).is_null())) {
        client = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((16u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut snd_event_clients);
        if (!(!(client).is_null())) {
            (*(snd_clients)) = ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut snd_event_clients);
            return;
        }
        (*(client)).cl_arr = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut snd_event_client_array);
        if (!(!((*(client)).cl_arr).is_null())) {
            (*(snd_clients)) = ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut snd_event_clients);
            return;
        }
        (*(snd_clients)) = client;
    } else {
        let mut new: *mut snd_event_client_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_event_client_array);
        new = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = krealloc_node_align_noprof((((*(client)).cl_arr) as *const core::ffi::c_void), (((((*(client)).num_clients).wrapping_add((((1 as i32)) as u64)))).wrapping_mul((32u64))), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = krealloc_node_align_noprof((((*(client)).cl_arr) as *const core::ffi::c_void), (((((*(client)).num_clients).wrapping_add((((1 as i32)) as u64)))).wrapping_mul((32u64))), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } }) as *mut snd_event_client_array);
        if (!(!(new).is_null())) {
            (*(snd_clients)) = ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut snd_event_clients);
            return;
        }
        (*(client)).cl_arr = new;
    }
    ((*((*(client)).cl_arr).wrapping_offset(((*(client)).num_clients) as isize))).dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    ((*((*(client)).cl_arr).wrapping_offset(((*(client)).num_clients) as isize))).data = data;
    ((*((*(client)).cl_arr).wrapping_offset(((*(client)).num_clients) as isize))).compare = compare;
    { let __lp = ((&raw mut (*(client)).num_clients)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
}

// source line 354
#[unsafe(no_mangle)]
pub unsafe extern "C" fn snd_event_master_register(mut dev: *mut device, mut ops: *const snd_event_ops, mut clients: *mut snd_event_clients, mut data: *mut core::ffi::c_void) -> i32 {
    let mut new_master: *mut snd_master = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_master);
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit: {
        ret = (0 as i32);
        if (!(!(dev).is_null())) {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"snd_event_master_register\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: dev is NULL\n\0".as_ptr()) as *const u8), ((b"snd_event_master_register\0".as_ptr()) as *const u8)) };
}
 };
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (snd_event_mutex))) as *mut mutex));
        if !(master).is_null() {
            { {
}
_dev_err(((dev) as *const device), ((b"%s: master already allocated with %pK\n\0".as_ptr()) as *const u8), ((b"snd_event_master_register\0".as_ptr()) as *const u8), (*(master)).dev);
 };
            ret = ((114 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        mutex_unlock((((&raw mut (snd_event_mutex))) as *mut mutex));
        if (((!(!(clients).is_null()))) || ((((__kforge_is_err(((clients) as *const core::ffi::c_void))) as i32)) != 0)) {
            { {
}
_dev_err(((dev) as *const device), ((b"%s: Invalid clients ptr\n\0".as_ptr()) as *const u8), ((b"snd_event_master_register\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        new_master = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut snd_master);
        if (!(!(new_master).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        (*(new_master)).dev = dev;
        (*(new_master)).ops = ops;
        (*(new_master)).data = data;
        (*(new_master)).clients = clients;
        {  };
        mutex_lock((((&raw mut (snd_event_mutex))) as *mut mutex));
        master = new_master;
        ret = snd_event_find_clients(master);
        if (ret) != 0 {
            {  };
            ret = (0 as i32);
            break '__lbl_exit;
        }
        (*(master)).clients_found = ((1 as i32)) != 0;
    } // label: exit
    mutex_unlock((((&raw mut (snd_event_mutex))) as *mut mutex));
    return ret;
    0 as i32
}

// source line 417
#[unsafe(no_mangle)]
pub unsafe extern "C" fn snd_event_master_deregister(mut dev: *mut device) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_exit: {
        ret = (0 as i32);
        if (!(!(dev).is_null())) {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"snd_event_master_deregister\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: dev is NULL\n\0".as_ptr()) as *const u8), ((b"snd_event_master_deregister\0".as_ptr()) as *const u8)) };
}
 };
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (snd_event_mutex))) as *mut mutex));
        if (!(!(master).is_null())) {
            {  };
            ret = ((19 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        if (((*(master)).dev) != (dev)) {
            {  };
            ret = ((6 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        (*(master)).state = ((0 as i32)) != 0;
        if ((!(master).is_null()) && (((((*(master)).clients_found) as i32)) != 0)) {
            ret = check_and_update_fwk_state();
        }
        kfree((((*((*(master)).clients)).cl_arr) as *const core::ffi::c_void));
        kfree((((*(master)).clients) as *const core::ffi::c_void));
        kfree(((master) as *const core::ffi::c_void));
        master = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_master);
    } // label: exit
    mutex_unlock((((&raw mut (snd_event_mutex))) as *mut mutex));
    return ret;
    0 as i32
}

// source line 462
#[unsafe(no_mangle)]
pub unsafe extern "C" fn snd_event_notify(mut dev: *mut device, mut state: u32) -> i32 {
    let mut c: *mut snd_event_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut snd_event_client);
    let mut ret: i32 = 0 as i32;
    static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    static mut _rs__2: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
    '__lbl_exit: {
        ret = (0 as i32);
        if (!(!(dev).is_null())) {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"snd_event_notify\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013%s: dev is NULL\n\0".as_ptr()) as *const u8), ((b"snd_event_notify\0".as_ptr()) as *const u8)) };
}
 };
            return ((22 as i32)).wrapping_neg();
        }
        {  };
        mutex_lock((((&raw mut (snd_event_mutex))) as *mut mutex));
        if (((list_empty((((((&raw mut (snd_event_client_list))) as *mut list_head)) as *const list_head))) != 0) && ((!(!(master).is_null())))) {
            {
                if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"snd_event_notify\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err(((dev) as *const device), ((b"%s: No device registered\n\0".as_ptr()) as *const u8), ((b"snd_event_notify\0".as_ptr()) as *const u8));
 };
                }
            }
            ret = ((19 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        c = find_snd_event_client(dev);
        if (((!(!(c).is_null()))) && ((((!(!(master).is_null()))) || ((((*(master)).dev) != (dev)))))) {
            {
                if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"snd_event_notify\0".as_ptr()) as *const u8))) != 0 {
                    { {
}
_dev_err(((dev) as *const device), ((b"%s: No snd dev entry found\n\0".as_ptr()) as *const u8), ((b"snd_event_notify\0".as_ptr()) as *const u8));
 };
                }
            }
            ret = ((6 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        if !(c).is_null() {
            (*(c)).state = (!((!((state) != 0))));
        } else {
            (*(master)).state = (!((!((state) != 0))));
        }
        if ((!(master).is_null()) && (((((*(master)).clients_found) as i32)) != 0)) {
            ret = check_and_update_fwk_state();
        }
    } // label: exit
    mutex_unlock((((&raw mut (snd_event_mutex))) as *mut mutex));
    return ret;
    0 as i32
}

