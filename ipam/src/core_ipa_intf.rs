// ===========================================================================
// LAYER 1: Module Core Logic — ipa_intf
// Source: qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipa_intf.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_register_intf: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_register_intf ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_deregister_intf: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_deregister_intf ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_send_msg: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_send_msg ; .previous");

// source line 52
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_register_intf(mut name: *const u8, mut tx: *const ipa_tx_intf, mut rx: *const ipa_rx_intf) -> i32 {
    return ipa3_register_intf_ext(name, tx, rx, (core::ptr::null_mut::<core::ffi::c_void>() as *const ipa_ext_intf));
}

// source line 74
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_register_intf_ext(mut name: *const u8, mut tx: *const ipa_tx_intf, mut rx: *const ipa_rx_intf, mut ext: *const ipa_ext_intf) -> i32 {
    let mut intf: *mut ipa3_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_intf);
    let mut len: u32 = 0 as u32;
    if ((((name) == ((core::ptr::null_mut::<core::ffi::c_void>() as *const u8)))) || (((((((tx) == ((core::ptr::null_mut::<core::ffi::c_void>() as *const ipa_tx_intf)))) && (((rx) == ((core::ptr::null_mut::<core::ffi::c_void>() as *const ipa_rx_intf)))))) && (((ext) == ((core::ptr::null_mut::<core::ffi::c_void>() as *const ipa_ext_intf))))))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_register_intf_ext\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d invalid params name=%pK tx=%pK rx=%pK ext=%pK\n\0".as_ptr()) as *const u8), ((b"ipa3_register_intf_ext\0".as_ptr()) as *const u8), (83 as i32), name, tx, rx, ext) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid params name=%pK tx=%pK rx=%pK ext=%pK\n\0".as_ptr()) as *const u8), ((b"ipa3_register_intf_ext\0".as_ptr()) as *const u8), (83 as i32), name, tx, rx, ext);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid params name=%pK tx=%pK rx=%pK ext=%pK\n\0".as_ptr()) as *const u8), ((b"ipa3_register_intf_ext\0".as_ptr()) as *const u8), (83 as i32), name, tx, rx, ext);
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((!(tx).is_null()) && ((((*(tx)).num_props) > ((((35 as i32)) as u32))))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_register_intf_ext\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d invalid tx num_props=%d max=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_register_intf_ext\0".as_ptr()) as *const u8), (89 as i32), (*(tx)).num_props, (35 as i32)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid tx num_props=%d max=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_register_intf_ext\0".as_ptr()) as *const u8), (89 as i32), (*(tx)).num_props, (35 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid tx num_props=%d max=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_register_intf_ext\0".as_ptr()) as *const u8), (89 as i32), (*(tx)).num_props, (35 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((!(rx).is_null()) && ((((*(rx)).num_props) > ((((35 as i32)) as u32))))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_register_intf_ext\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d invalid rx num_props=%d max=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_register_intf_ext\0".as_ptr()) as *const u8), (95 as i32), (*(rx)).num_props, (35 as i32)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid rx num_props=%d max=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_register_intf_ext\0".as_ptr()) as *const u8), (95 as i32), (*(rx)).num_props, (35 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid rx num_props=%d max=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_register_intf_ext\0".as_ptr()) as *const u8), (95 as i32), (*(rx)).num_props, (35 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((!(ext).is_null()) && ((((*(ext)).num_props) > ((((35 as i32)) as u32))))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_register_intf_ext\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d invalid ext num_props=%d max=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_register_intf_ext\0".as_ptr()) as *const u8), (101 as i32), (*(ext)).num_props, (35 as i32)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid ext num_props=%d max=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_register_intf_ext\0".as_ptr()) as *const u8), (101 as i32), (*(ext)).num_props, (35 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid ext num_props=%d max=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_register_intf_ext\0".as_ptr()) as *const u8), (101 as i32), (*(ext)).num_props, (35 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    len = (((96u64)) as u32);
    intf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa3_intf);
    if ((intf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_intf))) {
        return ((12 as i32)).wrapping_neg();
    }
    sized_strscpy((((&raw mut (*(intf)).name)) as *mut u8), name, (((32 as i32)) as u64));
    if !(tx).is_null() {
        (*(intf)).num_tx_props = (*(tx)).num_props;
        len = (((((((*(tx)).num_props) as u64)).wrapping_mul((200u64)))) as u32);
        (*(intf)).tx = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = kmemdup_noprof((((*(tx)).prop) as *const core::ffi::c_void), ((len) as u64), (3264 as u32));
    {
    }
} else {
    _res = kmemdup_noprof((((*(tx)).prop) as *const core::ffi::c_void), ((len) as u64), (3264 as u32));
}
_res } }) as *mut ipa_ioc_tx_intf_prop);
        if (((*(intf)).tx) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_tx_intf_prop))) {
            kfree(((intf) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
    }
    if !(rx).is_null() {
        (*(intf)).num_rx_props = (*(rx)).num_props;
        len = (((((((*(rx)).num_props) as u64)).wrapping_mul((164u64)))) as u32);
        (*(intf)).rx = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = kmemdup_noprof((((*(rx)).prop) as *const core::ffi::c_void), ((len) as u64), (3264 as u32));
    {
    }
} else {
    _res = kmemdup_noprof((((*(rx)).prop) as *const core::ffi::c_void), ((len) as u64), (3264 as u32));
}
_res } }) as *mut ipa_ioc_rx_intf_prop);
        if (((*(intf)).rx) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_rx_intf_prop))) {
            kfree((((*(intf)).tx) as *const core::ffi::c_void));
            kfree(((intf) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        memcpy((((*(intf)).rx) as *mut core::ffi::c_void), (((*(rx)).prop) as *const core::ffi::c_void), ((len) as u64));
    }
    if !(ext).is_null() {
        (*(intf)).num_ext_props = (*(ext)).num_props;
        len = (((((((*(ext)).num_props) as u64)).wrapping_mul((216u64)))) as u32);
        (*(intf)).ext = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = kmemdup_noprof((((*(ext)).prop) as *const core::ffi::c_void), ((len) as u64), (3264 as u32));
    {
    }
} else {
    _res = kmemdup_noprof((((*(ext)).prop) as *const core::ffi::c_void), ((len) as u64), (3264 as u32));
}
_res } }) as *mut ipa_ioc_ext_intf_prop);
        if (((*(intf)).ext) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_ext_intf_prop))) {
            kfree((((*(intf)).rx) as *const core::ffi::c_void));
            kfree((((*(intf)).tx) as *const core::ffi::c_void));
            kfree(((intf) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        memcpy((((*(intf)).ext) as *mut core::ffi::c_void), (((*(ext)).prop) as *const core::ffi::c_void), ((len) as u64));
    }
    if ((!(ext).is_null()) && (((((*(ext)).excp_pipe_valid) as i32)) != 0)) {
        (*(intf)).excp_pipe = (*(ext)).excp_pipe;
    } else {
        (*(intf)).excp_pipe = (((33 as i32)) as u32);
    }
    mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    list_add_tail((((&raw mut (*(intf)).link)) as *mut list_head), (((&raw mut (*(ipa3_ctx)).intf_list)) as *mut list_head));
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    return (0 as i32);
}

// source line 169
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_deregister_intf(mut name: *const u8) -> i32 {
    let mut entry: *mut ipa3_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_intf);
    let mut next: *mut ipa3_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_intf);
    let mut result: i32 = ((22 as i32)).wrapping_neg();
    if ((((name) == ((core::ptr::null_mut::<core::ffi::c_void>() as *const u8)))) || (((strnlen(name, (((32 as i32)) as u64))) == ((((32 as i32)) as u64))))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_deregister_intf\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d invalid param name=%s\n\0".as_ptr()) as *const u8), ((b"ipa_deregister_intf\0".as_ptr()) as *const u8), (177 as i32), name) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid param name=%s\n\0".as_ptr()) as *const u8), ((b"ipa_deregister_intf\0".as_ptr()) as *const u8), (177 as i32), name);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid param name=%s\n\0".as_ptr()) as *const u8), ((b"ipa_deregister_intf\0".as_ptr()) as *const u8), (177 as i32), name);
                    }
                }
            }
        }
        return result;
    }
    mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    {
        { { let __v: *mut ipa3_intf = { {
}
((((((((*((((&raw mut (*(ipa3_ctx)).intf_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_intf) }; entry = __v; __v }; { let __v: *mut ipa3_intf = { {
}
(((((((((*(entry)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_intf) }; next = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut ipa3_intf = next; entry = __v; __v }; { let __v: *mut ipa3_intf = { {
}
(((((((((*(next)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_intf) }; next = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ipa3_ctx)).intf_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!((strcmp((((((&raw mut (*(entry)).name)) as *mut u8)) as *const u8), name)) != 0)) {
                list_del((((&raw mut (*(entry)).link)) as *mut list_head));
                kfree((((*(entry)).ext) as *const core::ffi::c_void));
                kfree((((*(entry)).rx) as *const core::ffi::c_void));
                kfree((((*(entry)).tx) as *const core::ffi::c_void));
                kfree(((entry) as *const core::ffi::c_void));
                result = (0 as i32);
                break '__kf_loop_1;
            }
        }
    }
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    return result;
}

// source line 211
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_query_intf(mut lookup: *mut ipa_ioc_query_intf) -> i32 {
    let mut entry: *mut ipa3_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_intf);
    let mut result: i32 = ((22 as i32)).wrapping_neg();
    if ((lookup) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_query_intf))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_query_intf\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d invalid param lookup=%pK\n\0".as_ptr()) as *const u8), ((b"ipa3_query_intf\0".as_ptr()) as *const u8), (217 as i32), lookup) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid param lookup=%pK\n\0".as_ptr()) as *const u8), ((b"ipa3_query_intf\0".as_ptr()) as *const u8), (217 as i32), lookup);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid param lookup=%pK\n\0".as_ptr()) as *const u8), ((b"ipa3_query_intf\0".as_ptr()) as *const u8), (217 as i32), lookup);
                    }
                }
            }
        }
        return result;
    }
    (*((((&raw mut (*(lookup)).name)) as *mut u8)).wrapping_offset(((31 as i32)) as isize)) = (0 as u8);
    if ((strnlen((((((&raw mut (*(lookup)).name)) as *mut u8)) as *const u8), (((32 as i32)) as u64))) == ((((32 as i32)) as u64))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_query_intf\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Interface name too long. (%s)\n\0".as_ptr()) as *const u8), ((b"ipa3_query_intf\0".as_ptr()) as *const u8), (224 as i32), (((&raw mut (*(lookup)).name)) as *mut u8)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Interface name too long. (%s)\n\0".as_ptr()) as *const u8), ((b"ipa3_query_intf\0".as_ptr()) as *const u8), (224 as i32), (((&raw mut (*(lookup)).name)) as *mut u8));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Interface name too long. (%s)\n\0".as_ptr()) as *const u8), ((b"ipa3_query_intf\0".as_ptr()) as *const u8), (224 as i32), (((&raw mut (*(lookup)).name)) as *mut u8));
                    }
                }
            }
        }
        return result;
    }
    mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    {
        entry = { {
}
((((((((*((((&raw mut (*(ipa3_ctx)).intf_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_intf) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut ipa3_intf = { {
}
(((((((((*(entry)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_intf) }; entry = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ipa3_ctx)).intf_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!((strcmp((((((&raw mut (*(entry)).name)) as *mut u8)) as *const u8), (((((&raw mut (*(lookup)).name)) as *mut u8)) as *const u8))) != 0)) {
                (*(lookup)).num_tx_props = (*(entry)).num_tx_props;
                (*(lookup)).num_rx_props = (*(entry)).num_rx_props;
                (*(lookup)).num_ext_props = (*(entry)).num_ext_props;
                (*(lookup)).excp_pipe = (*(entry)).excp_pipe;
                result = (0 as i32);
                break '__kf_loop_1;
            }
        }
    }
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    return result;
}

// source line 254
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_query_intf_tx_props(mut tx: *mut ipa_ioc_query_intf_tx_props) -> i32 {
    let mut entry: *mut ipa3_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_intf);
    let mut result: i32 = ((22 as i32)).wrapping_neg();
    if ((tx) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_query_intf_tx_props))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_query_intf_tx_props\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d null args: tx\n\0".as_ptr()) as *const u8), ((b"ipa3_query_intf_tx_props\0".as_ptr()) as *const u8), (260 as i32)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d null args: tx\n\0".as_ptr()) as *const u8), ((b"ipa3_query_intf_tx_props\0".as_ptr()) as *const u8), (260 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d null args: tx\n\0".as_ptr()) as *const u8), ((b"ipa3_query_intf_tx_props\0".as_ptr()) as *const u8), (260 as i32));
                    }
                }
            }
        }
        return result;
    }
    (*((((&raw mut (*(tx)).name)) as *mut u8)).wrapping_offset(((31 as i32)) as isize)) = (0 as u8);
    if ((strnlen((((((&raw mut (*(tx)).name)) as *mut u8)) as *const u8), (((32 as i32)) as u64))) == ((((32 as i32)) as u64))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_query_intf_tx_props\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Interface name too long. (%s)\n\0".as_ptr()) as *const u8), ((b"ipa3_query_intf_tx_props\0".as_ptr()) as *const u8), (266 as i32), (((&raw mut (*(tx)).name)) as *mut u8)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Interface name too long. (%s)\n\0".as_ptr()) as *const u8), ((b"ipa3_query_intf_tx_props\0".as_ptr()) as *const u8), (266 as i32), (((&raw mut (*(tx)).name)) as *mut u8));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Interface name too long. (%s)\n\0".as_ptr()) as *const u8), ((b"ipa3_query_intf_tx_props\0".as_ptr()) as *const u8), (266 as i32), (((&raw mut (*(tx)).name)) as *mut u8));
                    }
                }
            }
        }
        return result;
    }
    mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    {
        entry = { {
}
((((((((*((((&raw mut (*(ipa3_ctx)).intf_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_intf) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut ipa3_intf = { {
}
(((((((((*(entry)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_intf) }; entry = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ipa3_ctx)).intf_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!((strcmp((((((&raw mut (*(entry)).name)) as *mut u8)) as *const u8), (((((&raw mut (*(tx)).name)) as *mut u8)) as *const u8))) != 0)) {
                if (((*(entry)).num_tx_props) != ((*(tx)).num_tx_props)) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d invalid entry number(%u %u)\n\0".as_ptr()) as *const u8), ((b"ipa3_query_intf_tx_props\0".as_ptr()) as *const u8), (277 as i32), (*(entry)).num_tx_props, (*(tx)).num_tx_props) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid entry number(%u %u)\n\0".as_ptr()) as *const u8), ((b"ipa3_query_intf_tx_props\0".as_ptr()) as *const u8), (277 as i32), (*(entry)).num_tx_props, (*(tx)).num_tx_props);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid entry number(%u %u)\n\0".as_ptr()) as *const u8), ((b"ipa3_query_intf_tx_props\0".as_ptr()) as *const u8), (277 as i32), (*(entry)).num_tx_props, (*(tx)).num_tx_props);
                                }
                            }
                        }
                    }
                    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
                    return result;
                }
                memcpy((((((&raw mut (*(tx)).tx)) as *mut ipa_ioc_tx_intf_prop)) as *mut core::ffi::c_void), (((*(entry)).tx) as *const core::ffi::c_void), (((((*(entry)).num_tx_props) as u64)).wrapping_mul((200u64))));
                result = (0 as i32);
                break '__kf_loop_1;
            }
        }
    }
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    return result;
}

// source line 302
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_query_intf_rx_props(mut rx: *mut ipa_ioc_query_intf_rx_props) -> i32 {
    let mut entry: *mut ipa3_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_intf);
    let mut result: i32 = ((22 as i32)).wrapping_neg();
    if ((rx) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_query_intf_rx_props))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_query_intf_rx_props\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d null args: rx\n\0".as_ptr()) as *const u8), ((b"ipa3_query_intf_rx_props\0".as_ptr()) as *const u8), (308 as i32)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d null args: rx\n\0".as_ptr()) as *const u8), ((b"ipa3_query_intf_rx_props\0".as_ptr()) as *const u8), (308 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d null args: rx\n\0".as_ptr()) as *const u8), ((b"ipa3_query_intf_rx_props\0".as_ptr()) as *const u8), (308 as i32));
                    }
                }
            }
        }
        return result;
    }
    (*((((&raw mut (*(rx)).name)) as *mut u8)).wrapping_offset(((31 as i32)) as isize)) = (0 as u8);
    if ((strnlen((((((&raw mut (*(rx)).name)) as *mut u8)) as *const u8), (((32 as i32)) as u64))) == ((((32 as i32)) as u64))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_query_intf_rx_props\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Interface name too long. (%s)\n\0".as_ptr()) as *const u8), ((b"ipa3_query_intf_rx_props\0".as_ptr()) as *const u8), (314 as i32), (((&raw mut (*(rx)).name)) as *mut u8)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Interface name too long. (%s)\n\0".as_ptr()) as *const u8), ((b"ipa3_query_intf_rx_props\0".as_ptr()) as *const u8), (314 as i32), (((&raw mut (*(rx)).name)) as *mut u8));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Interface name too long. (%s)\n\0".as_ptr()) as *const u8), ((b"ipa3_query_intf_rx_props\0".as_ptr()) as *const u8), (314 as i32), (((&raw mut (*(rx)).name)) as *mut u8));
                    }
                }
            }
        }
        return result;
    }
    mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    {
        entry = { {
}
((((((((*((((&raw mut (*(ipa3_ctx)).intf_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_intf) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut ipa3_intf = { {
}
(((((((((*(entry)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_intf) }; entry = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ipa3_ctx)).intf_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!((strcmp((((((&raw mut (*(entry)).name)) as *mut u8)) as *const u8), (((((&raw mut (*(rx)).name)) as *mut u8)) as *const u8))) != 0)) {
                if (((*(entry)).num_rx_props) != ((*(rx)).num_rx_props)) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d invalid entry number(%u %u)\n\0".as_ptr()) as *const u8), ((b"ipa3_query_intf_rx_props\0".as_ptr()) as *const u8), (325 as i32), (*(entry)).num_rx_props, (*(rx)).num_rx_props) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid entry number(%u %u)\n\0".as_ptr()) as *const u8), ((b"ipa3_query_intf_rx_props\0".as_ptr()) as *const u8), (325 as i32), (*(entry)).num_rx_props, (*(rx)).num_rx_props);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid entry number(%u %u)\n\0".as_ptr()) as *const u8), ((b"ipa3_query_intf_rx_props\0".as_ptr()) as *const u8), (325 as i32), (*(entry)).num_rx_props, (*(rx)).num_rx_props);
                                }
                            }
                        }
                    }
                    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
                    return result;
                }
                memcpy((((((&raw mut (*(rx)).rx)) as *mut ipa_ioc_rx_intf_prop)) as *mut core::ffi::c_void), (((*(entry)).rx) as *const core::ffi::c_void), (((((*(entry)).num_rx_props) as u64)).wrapping_mul((164u64))));
                result = (0 as i32);
                break '__kf_loop_1;
            }
        }
    }
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    return result;
}

// source line 350
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_query_intf_ext_props(mut ext: *mut ipa_ioc_query_intf_ext_props) -> i32 {
    let mut entry: *mut ipa3_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_intf);
    let mut result: i32 = ((22 as i32)).wrapping_neg();
    if ((ext) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_query_intf_ext_props))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_query_intf_ext_props\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d invalid param ext=%pK\n\0".as_ptr()) as *const u8), ((b"ipa3_query_intf_ext_props\0".as_ptr()) as *const u8), (356 as i32), ext) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid param ext=%pK\n\0".as_ptr()) as *const u8), ((b"ipa3_query_intf_ext_props\0".as_ptr()) as *const u8), (356 as i32), ext);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid param ext=%pK\n\0".as_ptr()) as *const u8), ((b"ipa3_query_intf_ext_props\0".as_ptr()) as *const u8), (356 as i32), ext);
                    }
                }
            }
        }
        return result;
    }
    mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    {
        entry = { {
}
((((((((*((((&raw mut (*(ipa3_ctx)).intf_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_intf) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut ipa3_intf = { {
}
(((((((((*(entry)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((32 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_intf) }; entry = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ipa3_ctx)).intf_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!((strcmp((((((&raw mut (*(entry)).name)) as *mut u8)) as *const u8), (((((&raw mut (*(ext)).name)) as *mut u8)) as *const u8))) != 0)) {
                if (((*(entry)).num_ext_props) != ((*(ext)).num_ext_props)) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d invalid entry number(%u %u)\n\0".as_ptr()) as *const u8), ((b"ipa3_query_intf_ext_props\0".as_ptr()) as *const u8), (367 as i32), (*(entry)).num_ext_props, (*(ext)).num_ext_props) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid entry number(%u %u)\n\0".as_ptr()) as *const u8), ((b"ipa3_query_intf_ext_props\0".as_ptr()) as *const u8), (367 as i32), (*(entry)).num_ext_props, (*(ext)).num_ext_props);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid entry number(%u %u)\n\0".as_ptr()) as *const u8), ((b"ipa3_query_intf_ext_props\0".as_ptr()) as *const u8), (367 as i32), (*(entry)).num_ext_props, (*(ext)).num_ext_props);
                                }
                            }
                        }
                    }
                    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
                    return result;
                }
                memcpy((((((&raw mut (*(ext)).ext)) as *mut ipa_ioc_ext_intf_prop)) as *mut core::ffi::c_void), (((*(entry)).ext) as *const core::ffi::c_void), (((((*(entry)).num_ext_props) as u64)).wrapping_mul((216u64))));
                result = (0 as i32);
                break '__kf_loop_1;
            }
        }
    }
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    return result;
}

// source line 381
unsafe extern "C" fn ipa_send_msg_free(mut buff: *mut core::ffi::c_void, mut len: u32, mut r#type: u32) {
    kfree(((buff) as *const core::ffi::c_void));
}

// source line 386
unsafe extern "C" fn wlan_msg_process(mut meta: *mut ipa_msg_meta, mut buff: *mut core::ffi::c_void) -> i32 {
    let mut msg_dup: *mut ipa3_push_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_push_msg);
    let mut event_ex_cur_con: *mut ipa_wlan_msg_ex = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wlan_msg_ex);
    let mut event_ex_list: *mut ipa_wlan_msg_ex = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wlan_msg_ex);
    let mut event_ex_cur_discon: *mut ipa_wlan_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wlan_msg);
    let mut data_dup: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut entry: *mut ipa3_push_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_push_msg);
    let mut next: *mut ipa3_push_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_push_msg);
    let mut cnt: i32 = (0 as i32);
    let mut total: i32 = (0 as i32);
    let mut max: i32 = (0 as i32);
    let mut mac: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    let mut mac2: [u8; 6] = core::mem::zeroed::<[u8; 6]>();
    if (!(!(buff).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(meta)).msg_type) as i32)) == ((10 as i32))) {
        event_ex_cur_con = ((buff) as *mut ipa_wlan_msg_ex);
        {
            cnt = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old }; }
                if !(((cnt) < ((((*(event_ex_cur_con)).num_of_attribs) as i32)))) { break '__kf_loop_1; }
                if ((((*((((&raw mut (*(event_ex_cur_con)).attribs)) as *mut ipa_wlan_hdr_attrib_val)).wrapping_offset((cnt) as isize))).attrib_type) == ((0 as u32))) {
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d %02x:%02x:%02x:%02x:%02x:%02x,(%d)\n\0".as_ptr()) as *const u8), ((b"wlan_msg_process\0".as_ptr()) as *const u8), (414 as i32), (((*((((&raw mut (((*((((&raw mut (*(event_ex_cur_con)).attribs)) as *mut ipa_wlan_hdr_attrib_val)).wrapping_offset((cnt) as isize))).u).mac_addr)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (((*((((&raw mut (*(event_ex_cur_con)).attribs)) as *mut ipa_wlan_hdr_attrib_val)).wrapping_offset((cnt) as isize))).u).mac_addr)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (((*((((&raw mut (*(event_ex_cur_con)).attribs)) as *mut ipa_wlan_hdr_attrib_val)).wrapping_offset((cnt) as isize))).u).mac_addr)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32), (((*((((&raw mut (((*((((&raw mut (*(event_ex_cur_con)).attribs)) as *mut ipa_wlan_hdr_attrib_val)).wrapping_offset((cnt) as isize))).u).mac_addr)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32), (((*((((&raw mut (((*((((&raw mut (*(event_ex_cur_con)).attribs)) as *mut ipa_wlan_hdr_attrib_val)).wrapping_offset((cnt) as isize))).u).mac_addr)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32), (((*((((&raw mut (((*((((&raw mut (*(event_ex_cur_con)).attribs)) as *mut ipa_wlan_hdr_attrib_val)).wrapping_offset((cnt) as isize))).u).mac_addr)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32), (((*(meta)).msg_type) as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d %02x:%02x:%02x:%02x:%02x:%02x,(%d)\n\0".as_ptr()) as *const u8), ((b"wlan_msg_process\0".as_ptr()) as *const u8), (414 as i32), (((*((((&raw mut (((*((((&raw mut (*(event_ex_cur_con)).attribs)) as *mut ipa_wlan_hdr_attrib_val)).wrapping_offset((cnt) as isize))).u).mac_addr)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32), (((*((((&raw mut (((*((((&raw mut (*(event_ex_cur_con)).attribs)) as *mut ipa_wlan_hdr_attrib_val)).wrapping_offset((cnt) as isize))).u).mac_addr)) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32), (((*((((&raw mut (((*((((&raw mut (*(event_ex_cur_con)).attribs)) as *mut ipa_wlan_hdr_attrib_val)).wrapping_offset((cnt) as isize))).u).mac_addr)) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32), (((*((((&raw mut (((*((((&raw mut (*(event_ex_cur_con)).attribs)) as *mut ipa_wlan_hdr_attrib_val)).wrapping_offset((cnt) as isize))).u).mac_addr)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32), (((*((((&raw mut (((*((((&raw mut (*(event_ex_cur_con)).attribs)) as *mut ipa_wlan_hdr_attrib_val)).wrapping_offset((cnt) as isize))).u).mac_addr)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32), (((*((((&raw mut (((*((((&raw mut (*(event_ex_cur_con)).attribs)) as *mut ipa_wlan_hdr_attrib_val)).wrapping_offset((cnt) as isize))).u).mac_addr)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32), (((*(meta)).msg_type) as i32));
                                }
                            }
                        }
                    }
                }
            }
        }
        mutex_lock((((&raw mut (*(ipa3_ctx)).msg_wlan_client_lock)) as *mut mutex));
        msg_dup = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa3_push_msg);
        if ((msg_dup) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_push_msg))) {
            mutex_unlock((((&raw mut (*(ipa3_ctx)).msg_wlan_client_lock)) as *mut mutex));
            return ((12 as i32)).wrapping_neg();
        }
        (*(msg_dup)).meta = (*(meta));
        if (((((((*(meta)).msg_len) as i32)) > ((0 as i32)))) && (!(buff).is_null())) {
            data_dup = { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = kmemdup_noprof(((buff) as *const core::ffi::c_void), (((*(meta)).msg_len) as u64), (3264 as u32));
    {
    }
} else {
    _res = kmemdup_noprof(((buff) as *const core::ffi::c_void), (((*(meta)).msg_len) as u64), (3264 as u32));
}
_res } };
            if ((data_dup) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
                kfree(((msg_dup) as *const core::ffi::c_void));
                mutex_unlock((((&raw mut (*(ipa3_ctx)).msg_wlan_client_lock)) as *mut mutex));
                return ((12 as i32)).wrapping_neg();
            }
            memcpy(data_dup, ((buff) as *const core::ffi::c_void), (((*(meta)).msg_len) as u64));
            (*(msg_dup)).buff = data_dup;
            (*(msg_dup)).callback = Some(ipa_send_msg_free);
        } else {
            {
                { {
}
_printk(((b"\x013ipa %s:%d msg_len %d\n\0".as_ptr()) as *const u8), ((b"wlan_msg_process\0".as_ptr()) as *const u8), (436 as i32), (((*(meta)).msg_len) as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d msg_len %d\n\0".as_ptr()) as *const u8), ((b"wlan_msg_process\0".as_ptr()) as *const u8), (436 as i32), (((*(meta)).msg_len) as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d msg_len %d\n\0".as_ptr()) as *const u8), ((b"wlan_msg_process\0".as_ptr()) as *const u8), (436 as i32), (((*(meta)).msg_len) as i32));
                        }
                    }
                }
            }
            kfree(((msg_dup) as *const core::ffi::c_void));
            mutex_unlock((((&raw mut (*(ipa3_ctx)).msg_wlan_client_lock)) as *mut mutex));
            return ((12 as i32)).wrapping_neg();
        }
        list_add_tail((((&raw mut (*(msg_dup)).link)) as *mut list_head), (((&raw mut (*(ipa3_ctx)).msg_wlan_client_list)) as *mut list_head));
        mutex_unlock((((&raw mut (*(ipa3_ctx)).msg_wlan_client_lock)) as *mut mutex));
    }
    if (((((*(meta)).msg_type) as i32)) == ((1 as i32))) {
        event_ex_cur_discon = ((buff) as *mut ipa_wlan_msg);
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Mac %pM, msg %d\n\0".as_ptr()) as *const u8), ((b"wlan_msg_process\0".as_ptr()) as *const u8), (451 as i32), (((&raw mut (*(event_ex_cur_discon)).mac_addr)) as *mut u8), (((*(meta)).msg_type) as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Mac %pM, msg %d\n\0".as_ptr()) as *const u8), ((b"wlan_msg_process\0".as_ptr()) as *const u8), (451 as i32), (((&raw mut (*(event_ex_cur_discon)).mac_addr)) as *mut u8), (((*(meta)).msg_type) as i32));
                    }
                }
            }
        }
        memcpy((((((&raw mut (mac2))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (*(event_ex_cur_discon)).mac_addr)) as *mut u8)) as *const core::ffi::c_void), (6u64));
        mutex_lock((((&raw mut (*(ipa3_ctx)).msg_wlan_client_lock)) as *mut mutex));
        {
            { { let __v: *mut ipa3_push_msg = { {
}
((((((((*((((&raw mut (*(ipa3_ctx)).msg_wlan_client_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_push_msg) }; entry = __v; __v }; { let __v: *mut ipa3_push_msg = { {
}
(((((((((*(entry)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_push_msg) }; next = __v; __v } };
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut ipa3_push_msg = next; entry = __v; __v }; { let __v: *mut ipa3_push_msg = { {
}
(((((((((*(next)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_push_msg) }; next = __v; __v } }; }
                if !((!((list_is_head((((((&raw mut (*(entry)).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ipa3_ctx)).msg_wlan_client_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                event_ex_list = (((*(entry)).buff) as *mut ipa_wlan_msg_ex);
                max = (((*(event_ex_list)).num_of_attribs) as i32);
                {
                    cnt = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old }; }
                        if !(((cnt) < (max))) { break '__kf_loop_3; }
                        memcpy((((((&raw mut (mac))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (((*((((&raw mut (*(event_ex_list)).attribs)) as *mut ipa_wlan_hdr_attrib_val)).wrapping_offset((cnt) as isize))).u).mac_addr)) as *mut u8)) as *const core::ffi::c_void), (6u64));
                        if ((((*((((&raw mut (*(event_ex_list)).attribs)) as *mut ipa_wlan_hdr_attrib_val)).wrapping_offset((cnt) as isize))).attrib_type) == ((0 as u32))) {
                            (0 as i32);
                            if ((memcmp((((((&raw mut (mac2))) as *mut u8)) as *const core::ffi::c_void), (((((&raw mut (mac))) as *mut u8)) as *const core::ffi::c_void), (6u64))) == ((0 as i32))) {
                                {
                                    (0 as i32);
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d clean %d\n\0".as_ptr()) as *const u8), ((b"wlan_msg_process\0".as_ptr()) as *const u8), (473 as i32), total);
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d clean %d\n\0".as_ptr()) as *const u8), ((b"wlan_msg_process\0".as_ptr()) as *const u8), (473 as i32), total);
                                            }
                                        }
                                    }
                                }
                                list_del((((&raw mut (*(entry)).link)) as *mut list_head));
                                kfree(((entry) as *const core::ffi::c_void));
                                break '__kf_loop_3;
                            }
                        }
                    }
                }
                { let __old = total; let __nv = (__old).wrapping_add(1); total = __nv; __old };
            }
        }
        mutex_unlock((((&raw mut (*(ipa3_ctx)).msg_wlan_client_lock)) as *mut mutex));
    }
    return (0 as i32);
}

// source line 502
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_send_msg(mut meta: *mut ipa_msg_meta, mut buff: *mut core::ffi::c_void, mut callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32, u32)>) -> i32 {
    let mut msg: *mut ipa3_push_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_push_msg);
    let mut data: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if ((((((meta) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_msg_meta)))) || (((((buff) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)))) && (((((match (callback) { Some(__f) => __f as usize, None => 0usize }) as u64)) != ((0 as u64)))))))) || (((((buff) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)))) && (((((match (callback) { Some(__f) => __f as usize, None => 0usize }) as u64)) == ((0 as u64))))))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_send_msg\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d invalid param meta=%pK buff=%pK, callback=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_send_msg\0".as_ptr()) as *const u8), (511 as i32), meta, buff, callback) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid param meta=%pK buff=%pK, callback=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_send_msg\0".as_ptr()) as *const u8), (511 as i32), meta, buff, callback);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid param meta=%pK buff=%pK, callback=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_send_msg\0".as_ptr()) as *const u8), (511 as i32), meta, buff, callback);
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(meta)).msg_type) as i32)) >= ((58 as i32))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_send_msg\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d unsupported message type %d\n\0".as_ptr()) as *const u8), ((b"ipa_send_msg\0".as_ptr()) as *const u8), (516 as i32), (((*(meta)).msg_type) as i32)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d unsupported message type %d\n\0".as_ptr()) as *const u8), ((b"ipa_send_msg\0".as_ptr()) as *const u8), (516 as i32), (((*(meta)).msg_type) as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d unsupported message type %d\n\0".as_ptr()) as *const u8), ((b"ipa_send_msg\0".as_ptr()) as *const u8), (516 as i32), (((*(meta)).msg_type) as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((((((*(ipa3_ctx)).ipa_wdi_opt_dpath) as i32)) != 0) && ((((((((((((((((((*(meta)).msg_type) as i32)) == ((8 as i32)))) || ((((((*(meta)).msg_type) as i32)) == ((6 as i32)))))) || ((((((*(meta)).msg_type) as i32)) == ((10 as i32)))))) || ((((((*(meta)).msg_type) as i32)) == ((0 as i32)))))) || ((((((*(meta)).msg_type) as i32)) == ((9 as i32)))))) || ((((((*(meta)).msg_type) as i32)) == ((7 as i32)))))) || ((((((*(meta)).msg_type) as i32)) == ((1 as i32))))))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_send_msg\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Opt data path enabled, ignore message type %d\n\0".as_ptr()) as *const u8), ((b"ipa_send_msg\0".as_ptr()) as *const u8), (522 as i32), (((*(meta)).msg_type) as i32)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Opt data path enabled, ignore message type %d\n\0".as_ptr()) as *const u8), ((b"ipa_send_msg\0".as_ptr()) as *const u8), (522 as i32), (((*(meta)).msg_type) as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Opt data path enabled, ignore message type %d\n\0".as_ptr()) as *const u8), ((b"ipa_send_msg\0".as_ptr()) as *const u8), (522 as i32), (((*(meta)).msg_type) as i32));
                    }
                }
            }
        }
        if !(buff).is_null() {
            ((callback).unwrap_unchecked())(buff, (((*(meta)).msg_len) as u32), (((*(meta)).msg_type) as u32));
        }
        return (0 as i32);
    }
    msg = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa3_push_msg);
    if ((msg) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_push_msg))) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(msg)).meta = (*(meta));
    if (((((((*(meta)).msg_len) as i32)) > ((0 as i32)))) && (!(buff).is_null())) {
        data = { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = kmemdup_noprof(((buff) as *const core::ffi::c_void), (((*(meta)).msg_len) as u64), (3264 as u32));
    {
    }
} else {
    _res = kmemdup_noprof(((buff) as *const core::ffi::c_void), (((*(meta)).msg_len) as u64), (3264 as u32));
}
_res } };
        if ((data) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
            kfree(((msg) as *const core::ffi::c_void));
            return ((12 as i32)).wrapping_neg();
        }
        (*(msg)).buff = data;
        (*(msg)).callback = Some(ipa_send_msg_free);
    }
    mutex_lock((((&raw mut (*(ipa3_ctx)).msg_lock)) as *mut mutex));
    list_add_tail((((&raw mut (*(msg)).link)) as *mut list_head), (((&raw mut (*(ipa3_ctx)).msg_list)) as *mut list_head));
    if (wlan_msg_process(meta, buff)) != 0 {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_send_msg\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d wlan_msg_process failed\n\0".as_ptr()) as *const u8), ((b"ipa_send_msg\0".as_ptr()) as *const u8), (547 as i32)) };
}
 };
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d wlan_msg_process failed\n\0".as_ptr()) as *const u8), ((b"ipa_send_msg\0".as_ptr()) as *const u8), (547 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d wlan_msg_process failed\n\0".as_ptr()) as *const u8), ((b"ipa_send_msg\0".as_ptr()) as *const u8), (547 as i32));
                }
            }
        }
    }
    mutex_unlock((((&raw mut (*(ipa3_ctx)).msg_lock)) as *mut mutex));
    { let __lp = ((((((&raw mut ((*(ipa3_ctx)).stats).msg_w)) as *mut u32)).wrapping_offset(((*(meta)).msg_type) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
    __wake_up((((&raw mut (*(ipa3_ctx)).msg_waitq)) as *mut wait_queue_head), (((3 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if !(buff).is_null() {
        ((callback).unwrap_unchecked())(buff, (((*(meta)).msg_len) as u32), (((*(meta)).msg_type) as u32));
    }
    return (0 as i32);
}

// source line 570
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_resend_wlan_msg() -> i32 {
    let mut event_ex_list: *mut ipa_wlan_msg_ex = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_wlan_msg_ex);
    let mut entry: *mut ipa3_push_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_push_msg);
    let mut next: *mut ipa3_push_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_push_msg);
    let mut cnt: i32 = (0 as i32);
    let mut total: i32 = (0 as i32);
    let mut msg: *mut ipa3_push_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_push_msg);
    let mut data: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa3_resend_wlan_msg\0".as_ptr()) as *const u8), (579 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d \n\0".as_ptr()) as *const u8), ((b"ipa3_resend_wlan_msg\0".as_ptr()) as *const u8), (579 as i32));
                }
            }
        }
    }
    mutex_lock((((&raw mut (*(ipa3_ctx)).msg_wlan_client_lock)) as *mut mutex));
    {
        { { let __v: *mut ipa3_push_msg = { {
}
((((((((*((((&raw mut (*(ipa3_ctx)).msg_wlan_client_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_push_msg) }; entry = __v; __v }; { let __v: *mut ipa3_push_msg = { {
}
(((((((((*(entry)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_push_msg) }; next = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut ipa3_push_msg = next; entry = __v; __v }; { let __v: *mut ipa3_push_msg = { {
}
(((((((((*(next)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_push_msg) }; next = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ipa3_ctx)).msg_wlan_client_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            event_ex_list = (((*(entry)).buff) as *mut ipa_wlan_msg_ex);
            {
                cnt = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old }; }
                    if !(((cnt) < ((((*(event_ex_list)).num_of_attribs) as i32)))) { break '__kf_loop_2; }
                    if ((((*((((&raw mut (*(event_ex_list)).attribs)) as *mut ipa_wlan_hdr_attrib_val)).wrapping_offset((cnt) as isize))).attrib_type) == ((0 as u32))) {
                        {
                            (0 as i32);
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d %d-Mac %pM\n\0".as_ptr()) as *const u8), ((b"ipa3_resend_wlan_msg\0".as_ptr()) as *const u8), (590 as i32), total, (((&raw mut (((*((((&raw mut (*(event_ex_list)).attribs)) as *mut ipa_wlan_hdr_attrib_val)).wrapping_offset((cnt) as isize))).u).mac_addr)) as *mut u8));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d %d-Mac %pM\n\0".as_ptr()) as *const u8), ((b"ipa3_resend_wlan_msg\0".as_ptr()) as *const u8), (590 as i32), total, (((&raw mut (((*((((&raw mut (*(event_ex_list)).attribs)) as *mut ipa_wlan_hdr_attrib_val)).wrapping_offset((cnt) as isize))).u).mac_addr)) as *mut u8));
                                    }
                                }
                            }
                        }
                    }
                }
            }
            msg = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa3_push_msg);
            if ((msg) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_push_msg))) {
                mutex_unlock((((&raw mut (*(ipa3_ctx)).msg_wlan_client_lock)) as *mut mutex));
                return ((12 as i32)).wrapping_neg();
            }
            (*(msg)).meta = (*(entry)).meta;
            data = { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = kmemdup_noprof((((*(entry)).buff) as *const core::ffi::c_void), ((((*(entry)).meta).msg_len) as u64), (3264 as u32));
    {
    }
} else {
    _res = kmemdup_noprof((((*(entry)).buff) as *const core::ffi::c_void), ((((*(entry)).meta).msg_len) as u64), (3264 as u32));
}
_res } };
            if ((data) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
                kfree(((msg) as *const core::ffi::c_void));
                mutex_unlock((((&raw mut (*(ipa3_ctx)).msg_wlan_client_lock)) as *mut mutex));
                return ((12 as i32)).wrapping_neg();
            }
            (*(msg)).buff = data;
            (*(msg)).callback = Some(ipa_send_msg_free);
            mutex_lock((((&raw mut (*(ipa3_ctx)).msg_lock)) as *mut mutex));
            list_add_tail((((&raw mut (*(msg)).link)) as *mut list_head), (((&raw mut (*(ipa3_ctx)).msg_list)) as *mut list_head));
            mutex_unlock((((&raw mut (*(ipa3_ctx)).msg_lock)) as *mut mutex));
            __wake_up((((&raw mut (*(ipa3_ctx)).msg_waitq)) as *mut wait_queue_head), (((3 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            { let __old = total; let __nv = (__old).wrapping_add(1); total = __nv; __old };
        }
    }
    mutex_unlock((((&raw mut (*(ipa3_ctx)).msg_wlan_client_lock)) as *mut mutex));
    return (0 as i32);
}

// source line 631
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_register_pull_msg(mut meta: *mut ipa_msg_meta, mut callback: Option<unsafe extern "C" fn(*mut core::ffi::c_void, u32, u32) -> i32>) -> i32 {
    let mut msg: *mut ipa3_pull_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_pull_msg);
    if ((((meta) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_msg_meta)))) || (((((match (callback) { Some(__f) => __f as usize, None => 0usize }) as u64)) == ((0 as u64))))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_register_pull_msg\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d invalid param meta=%pK callback=%pK\n\0".as_ptr()) as *const u8), ((b"ipa3_register_pull_msg\0".as_ptr()) as *const u8), (637 as i32), meta, callback) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid param meta=%pK callback=%pK\n\0".as_ptr()) as *const u8), ((b"ipa3_register_pull_msg\0".as_ptr()) as *const u8), (637 as i32), meta, callback);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid param meta=%pK callback=%pK\n\0".as_ptr()) as *const u8), ((b"ipa3_register_pull_msg\0".as_ptr()) as *const u8), (637 as i32), meta, callback);
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    msg = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((32u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa3_pull_msg);
    if ((msg) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_pull_msg))) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(msg)).meta = (*(meta));
    (*(msg)).callback = callback;
    mutex_lock((((&raw mut (*(ipa3_ctx)).msg_lock)) as *mut mutex));
    list_add_tail((((&raw mut (*(msg)).link)) as *mut list_head), (((&raw mut (*(ipa3_ctx)).pull_msg_list)) as *mut list_head));
    mutex_unlock((((&raw mut (*(ipa3_ctx)).msg_lock)) as *mut mutex));
    return (0 as i32);
}

// source line 665
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_deregister_pull_msg(mut meta: *mut ipa_msg_meta) -> i32 {
    let mut entry: *mut ipa3_pull_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_pull_msg);
    let mut next: *mut ipa3_pull_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_pull_msg);
    let mut result: i32 = ((22 as i32)).wrapping_neg();
    if ((meta) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_msg_meta))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_deregister_pull_msg\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d null arg: meta\n\0".as_ptr()) as *const u8), ((b"ipa3_deregister_pull_msg\0".as_ptr()) as *const u8), (672 as i32)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d null arg: meta\n\0".as_ptr()) as *const u8), ((b"ipa3_deregister_pull_msg\0".as_ptr()) as *const u8), (672 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d null arg: meta\n\0".as_ptr()) as *const u8), ((b"ipa3_deregister_pull_msg\0".as_ptr()) as *const u8), (672 as i32));
                    }
                }
            }
        }
        return result;
    }
    mutex_lock((((&raw mut (*(ipa3_ctx)).msg_lock)) as *mut mutex));
    {
        { { let __v: *mut ipa3_pull_msg = { {
}
((((((((*((((&raw mut (*(ipa3_ctx)).pull_msg_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_pull_msg) }; entry = __v; __v }; { let __v: *mut ipa3_pull_msg = { {
}
(((((((((*(entry)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_pull_msg) }; next = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut ipa3_pull_msg = next; entry = __v; __v }; { let __v: *mut ipa3_pull_msg = { {
}
(((((((((*(next)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_pull_msg) }; next = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ipa3_ctx)).pull_msg_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((((((((*(entry)).meta).msg_len) as i32)) == ((((*(meta)).msg_len) as i32)))) && (((((((*(entry)).meta).msg_type) as i32)) == ((((*(meta)).msg_type) as i32))))) {
                list_del((((&raw mut (*(entry)).link)) as *mut list_head));
                kfree(((entry) as *const core::ffi::c_void));
                result = (0 as i32);
                break '__kf_loop_1;
            }
        }
    }
    mutex_unlock((((&raw mut (*(ipa3_ctx)).msg_lock)) as *mut mutex));
    return result;
}

// source line 707
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_read(mut filp: *mut file, mut buf: *mut u8, mut count: u64, mut f_pos: *mut i64) -> i64 {
    let mut start: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut msg: *mut ipa3_push_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_push_msg);
    let mut ret: i32 = 0 as i32;
    let mut wait: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    wait = { let mut __init: wait_queue_entry = core::mem::zeroed();
__init.private = ((get_current()) as *mut core::ffi::c_void);
__init.func = Some(woken_wake_function);
__init.entry.next = (((&raw mut (wait).entry)) as *mut list_head);
__init.entry.prev = (((&raw mut (wait).entry)) as *mut list_head);
__init };
    let mut locked: i32 = 0 as i32;
    start = buf;
    add_wait_queue((((&raw mut (*(ipa3_ctx)).msg_waitq)) as *mut wait_queue_head), (((&raw mut (wait))) as *mut wait_queue_entry));
    '__kf_loop_1: while ((1 as i32)) != 0 {
        mutex_lock((((&raw mut (*(ipa3_ctx)).msg_lock)) as *mut mutex));
        locked = (1 as i32);
        if (!((list_empty((((((&raw mut (*(ipa3_ctx)).msg_list)) as *mut list_head)) as *const list_head))) != 0)) {
            msg = { {
}
((((((((*((((&raw mut (*(ipa3_ctx)).msg_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((24 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_push_msg) };
            list_del((((&raw mut (*(msg)).link)) as *mut list_head));
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d msg=%pK\n\0".as_ptr()) as *const u8), ((b"ipa3_read\0".as_ptr()) as *const u8), (729 as i32), msg);
                }
            }
        }
        if !(msg).is_null() {
            locked = (0 as i32);
            mutex_unlock((((&raw mut (*(ipa3_ctx)).msg_lock)) as *mut mutex));
            if (copy_to_user(((buf) as *mut core::ffi::c_void), (((((&raw mut (*(msg)).meta)) as *mut ipa_msg_meta)) as *const core::ffi::c_void), (4u64))) != 0 {
                ret = ((14 as i32)).wrapping_neg();
                kfree(((msg) as *const core::ffi::c_void));
                msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_push_msg);
                break '__kf_loop_1;
            }
            { let __old = buf; let __nv = __old.wrapping_offset(((4u64)) as isize); buf = __nv; __nv };
            if !((*(msg)).buff).is_null() {
                if (copy_to_user(((buf) as *mut core::ffi::c_void), (((*(msg)).buff) as *const core::ffi::c_void), ((((*(msg)).meta).msg_len) as u64))) != 0 {
                    ret = ((14 as i32)).wrapping_neg();
                    kfree(((msg) as *const core::ffi::c_void));
                    msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_push_msg);
                    break '__kf_loop_1;
                }
                { let __old = buf; let __nv = __old.wrapping_offset((((((*(msg)).meta).msg_len) as i32)) as isize); buf = __nv; __nv };
                (((*(msg)).callback).unwrap_unchecked())((*(msg)).buff, ((((*(msg)).meta).msg_len) as u32), ((((*(msg)).meta).msg_type) as u32));
            }
            { let __lp = ((((((&raw mut ((*(ipa3_ctx)).stats).msg_r)) as *mut u32)).wrapping_offset((((*(msg)).meta).msg_type) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
            kfree(((msg) as *const core::ffi::c_void));
            msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_push_msg);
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
        locked = (0 as i32);
        mutex_unlock((((&raw mut (*(ipa3_ctx)).msg_lock)) as *mut mutex));
        wait_woken((((&raw mut (wait))) as *mut wait_queue_entry), (((1 as i32)) as u32), (((9223372036854775807 as u64)) as i64));
    }
    remove_wait_queue((((&raw mut (*(ipa3_ctx)).msg_waitq)) as *mut wait_queue_head), (((&raw mut (wait))) as *mut wait_queue_entry));
    if ((((start) != (buf))) && (((ret) != (((14 as i32)).wrapping_neg())))) {
        ret = ((((((((buf) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as i32);
    }
    if (locked) != 0 {
        mutex_unlock((((&raw mut (*(ipa3_ctx)).msg_lock)) as *mut mutex));
    }
    return ((ret) as i64);
}

// source line 800
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_pull_msg(mut meta: *mut ipa_msg_meta, mut buff: *mut u8, mut count: u64) -> i32 {
    let mut entry: *mut ipa3_pull_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_pull_msg);
    let mut result: i32 = ((22 as i32)).wrapping_neg();
    if ((((((meta) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_msg_meta)))) || (((buff) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)))))) || ((!((count) != 0)))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_pull_msg\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d invalid param name=%pK buff=%pK count=%zu\n\0".as_ptr()) as *const u8), ((b"ipa3_pull_msg\0".as_ptr()) as *const u8), (807 as i32), meta, buff, count) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid param name=%pK buff=%pK count=%zu\n\0".as_ptr()) as *const u8), ((b"ipa3_pull_msg\0".as_ptr()) as *const u8), (807 as i32), meta, buff, count);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid param name=%pK buff=%pK count=%zu\n\0".as_ptr()) as *const u8), ((b"ipa3_pull_msg\0".as_ptr()) as *const u8), (807 as i32), meta, buff, count);
                    }
                }
            }
        }
        return result;
    }
    mutex_lock((((&raw mut (*(ipa3_ctx)).msg_lock)) as *mut mutex));
    {
        entry = { {
}
((((((((*((((&raw mut (*(ipa3_ctx)).pull_msg_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_pull_msg) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut ipa3_pull_msg = { {
}
(((((((((*(entry)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_pull_msg) }; entry = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ipa3_ctx)).pull_msg_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((((((((*(entry)).meta).msg_len) as i32)) == ((((*(meta)).msg_len) as i32)))) && (((((((*(entry)).meta).msg_type) as i32)) == ((((*(meta)).msg_type) as i32))))) {
                result = (((*(entry)).callback).unwrap_unchecked())(((buff) as *mut core::ffi::c_void), ((count) as u32), (((*(meta)).msg_type) as u32));
                break '__kf_loop_1;
            }
        }
    }
    mutex_unlock((((&raw mut (*(ipa3_ctx)).msg_lock)) as *mut mutex));
    return result;
}

