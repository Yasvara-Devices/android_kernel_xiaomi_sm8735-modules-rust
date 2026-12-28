// ===========================================================================
// LAYER 1: Module Core Logic — ipa_eth
// Source: qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_clients/ipa_eth.c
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
    pub static mut ipa_eth_ctx: *mut ipa_eth_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_eth_context);
    pub static mut uc_rdy_cb: notifier_block = unsafe { { let mut __init: notifier_block = core::mem::zeroed();
__init.notifier_call = Some(ipa_eth_uc_rdy_cb);
__init } };
    pub static mut ipa_eth_ready_notify: work_struct = unsafe { { let mut __init: work_struct = core::mem::zeroed();
__init.data.counter = (((4503599625273344 as u64)) as i64);
__init.entry.next = (((&raw mut (ipa_eth_ready_notify).entry)) as *mut list_head);
__init.entry.prev = (((&raw mut (ipa_eth_ready_notify).entry)) as *mut list_head);
__init.func = Some(ipa_eth_ready_notify_work);
__init } };
    pub static mut pipe_connected: [bool; 8] = [false; 8];
}
use __globals::ipa_eth_ctx;
use __globals::uc_rdy_cb;
use __globals::ipa_eth_ready_notify;
use __globals::pipe_connected;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_eth_register_ready_cb: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_eth_register_ready_cb ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_eth_unregister_ready_cb: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_eth_unregister_ready_cb ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_eth_client_conn_pipes: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_eth_client_conn_pipes ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_eth_client_disconn_pipes: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_eth_client_disconn_pipes ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_eth_client_conn_evt: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_eth_client_conn_evt ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_eth_client_disconn_evt: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_eth_client_disconn_evt ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_eth_client_reg_intf: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_eth_client_reg_intf ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_eth_client_unreg_intf: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_eth_client_unreg_intf ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_eth_client_set_perf_profile: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_eth_client_set_perf_profile ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_eth_get_ipa_client_type_from_eth_type: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_eth_get_ipa_client_type_from_eth_type ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_eth_client_exist: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_eth_client_exist ; .previous");

// source line 92
unsafe extern "C" fn client_to_pipe_index(mut client_type: u32) -> u8 {
    match ((client_type) as i128) {
        49 => '__kf_sw_1: {
            return (0 as u8);
            break '__kf_sw_1;
        },
        48 => '__kf_sw_1: {
            return (((1 as i32)) as u8);
            break '__kf_sw_1;
        },
        109 => '__kf_sw_1: {
            return (((2 as i32)) as u8);
            break '__kf_sw_1;
        },
        108 => '__kf_sw_1: {
            return (((3 as i32)) as u8);
            break '__kf_sw_1;
        },
        103 => '__kf_sw_1: {
            return (((4 as i32)) as u8);
            break '__kf_sw_1;
        },
        102 => '__kf_sw_1: {
            return (((5 as i32)) as u8);
            break '__kf_sw_1;
        },
        117 => '__kf_sw_1: {
            return (((6 as i32)) as u8);
            break '__kf_sw_1;
        },
        116 => '__kf_sw_1: {
            return (((7 as i32)) as u8);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa %s:%d invalid eth client_type\n\0".as_ptr()) as *const u8), ((b"client_to_pipe_index\0".as_ptr()) as *const u8), (120 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid eth client_type\n\0".as_ptr()) as *const u8), ((b"client_to_pipe_index\0".as_ptr()) as *const u8), (120 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid eth client_type\n\0".as_ptr()) as *const u8), ((b"client_to_pipe_index\0".as_ptr()) as *const u8), (120 as i32));
                        }
                    }
                }
            }
            ipa_assert();
        },
    }
    return (0 as u8);
}

// source line 126
unsafe extern "C" fn ipa_eth_init_internal() -> i32 {
    let mut buff: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_wq_err: {
        if !(ipa_eth_ctx).is_null() {
            return (0 as i32);
        }
        ipa_eth_ctx = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((288u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((288u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_eth_context);
        if ((ipa_eth_ctx) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_eth_context))) {
            {
                { {
}
_printk(((b"\x013ipa_eth %s:%d fail to alloc eth ctx\n\0".as_ptr()) as *const u8), ((b"ipa_eth_init_internal\0".as_ptr()) as *const u8), (137 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d fail to alloc eth ctx\n\0".as_ptr()) as *const u8), ((b"ipa_eth_init_internal\0".as_ptr()) as *const u8), (137 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d fail to alloc eth ctx\n\0".as_ptr()) as *const u8), ((b"ipa_eth_init_internal\0".as_ptr()) as *const u8), (137 as i32));
                    }
                }
            }
            return ((12 as i32)).wrapping_neg();
        }
        snprintf((((&raw mut (buff))) as *mut u8), (((32 as i32)) as u64), ((b"ipa_eth_wq\0".as_ptr()) as *const u8));
        (*(ipa_eth_ctx)).wq = { { let mut _res__1: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = alloc_workqueue_noprof((((((&raw mut (buff))) as *mut u8)) as *const u8), (((74 as i32)) as u32), (1 as i32));
    {
    }
} else {
    _res__1 = alloc_workqueue_noprof((((((&raw mut (buff))) as *mut u8)) as *const u8), (((74 as i32)) as u32), (1 as i32));
}
_res__1 } };
        if (!(!((*(ipa_eth_ctx)).wq).is_null())) {
            break '__lbl_wq_err;
        }
        {
            __mutex_init((((&raw mut (*(ipa_eth_ctx)).lock)) as *mut mutex), ((b"&ipa_eth_ctx->lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
        }
        INIT_LIST_HEAD((((&raw mut (*(ipa_eth_ctx)).ready_cb_list)) as *mut list_head));
        (*(ipa_eth_ctx)).is_eth_ready = ((0 as i32)) != 0;
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((6 as i32)))) { break '__kf_loop_1; }
                {
                    j = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < ((2 as i32)))) { break '__kf_loop_2; }
                        ((*((((((((&raw mut (*(ipa_eth_ctx)).client)) as *mut [ipa_eth_per_client_info; 2])).wrapping_offset((i) as isize))) as *mut ipa_eth_per_client_info)).wrapping_offset((j) as isize))).pm_hdl = (0 as u32);
                        ((*((((((((&raw mut (*(ipa_eth_ctx)).client)) as *mut [ipa_eth_per_client_info; 2])).wrapping_offset((i) as isize))) as *mut ipa_eth_per_client_info)).wrapping_offset((j) as isize))).existed = ((0 as i32)) != 0;
                        atomic_set((((&raw mut ((*((((((((&raw mut (*(ipa_eth_ctx)).client)) as *mut [ipa_eth_per_client_info; 2])).wrapping_offset((i) as isize))) as *mut ipa_eth_per_client_info)).wrapping_offset((j) as isize))).ref_cnt)) as *mut atomic_t), (0 as i32));
                    }
                }
            }
        }
        idr_init((((&raw mut (*(ipa_eth_ctx)).idr)) as *mut idr));
        {
            spinlock_check((((&raw mut (*(ipa_eth_ctx)).idr_lock)) as *mut spinlock));
            (*((((&raw mut (*(ipa_eth_ctx)).idr_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
        }
        INIT_LIST_HEAD((((&raw mut (*(ipa_eth_ctx)).head_intf_list)) as *mut list_head));
        (*(ipa_eth_ctx)).client_priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        ipa3_eth_debugfs_init();
        return (0 as i32);
    } // label: wq_err
    kfree(((ipa_eth_ctx) as *const core::ffi::c_void));
    ipa_eth_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_eth_context);
    return ((12 as i32)).wrapping_neg();
    0 as i32
}

// source line 170
unsafe extern "C" fn ipa_eth_cleanup_internal() -> i32 {
    let mut entry: *mut ipa_eth_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_eth_intf);
    let mut next: *mut ipa_eth_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_eth_intf);
    if (!(!(ipa_eth_ctx).is_null())) {
        return (0 as i32);
    }
    {
        { { let __v: *mut ipa_eth_intf = { {
}
((((((((*((((&raw mut (*(ipa_eth_ctx)).head_intf_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_eth_intf) }; entry = __v; __v }; { let __v: *mut ipa_eth_intf = { {
}
(((((((((*(entry)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_eth_intf) }; next = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut ipa_eth_intf = next; entry = __v; __v }; { let __v: *mut ipa_eth_intf = { {
}
(((((((((*(next)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_eth_intf) }; next = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ipa_eth_ctx)).head_intf_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            list_del((((&raw mut (*(entry)).link)) as *mut list_head));
            kfree(((entry) as *const core::ffi::c_void));
        }
    }
    mutex_destroy((((&raw mut (*(ipa_eth_ctx)).lock)) as *mut mutex));
    destroy_workqueue((*(ipa_eth_ctx)).wq);
    kfree(((ipa_eth_ctx) as *const core::ffi::c_void));
    ipa_eth_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_eth_context);
    return (0 as i32);
}

// source line 191
unsafe extern "C" fn ipa_eth_uc_rdy_cb(mut nb: *mut notifier_block, mut action: u64, mut data: *mut core::ffi::c_void) -> i32 {
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d IPA uC is ready for eth\0".as_ptr()) as *const u8), ((b"ipa_eth_uc_rdy_cb\0".as_ptr()) as *const u8), (194 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d IPA uC is ready for eth\0".as_ptr()) as *const u8), ((b"ipa_eth_uc_rdy_cb\0".as_ptr()) as *const u8), (194 as i32));
            }
        }
    }
    queue_work((*(ipa_eth_ctx)).wq, (((&raw mut (ipa_eth_ready_notify))) as *mut work_struct));
    return (1 as i32);
}

// source line 199
unsafe extern "C" fn ipa_eth_ready_notify_work(mut work: *mut work_struct) {
    let mut entry: *mut ipa_eth_ready_cb_wrapper = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_eth_ready_cb_wrapper);
    let mut next: *mut ipa_eth_ready_cb_wrapper = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_eth_ready_cb_wrapper);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d ipa_eth ready notify\n\0".as_ptr()) as *const u8), ((b"ipa_eth_ready_notify_work\0".as_ptr()) as *const u8), (204 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d ipa_eth ready notify\n\0".as_ptr()) as *const u8), ((b"ipa_eth_ready_notify_work\0".as_ptr()) as *const u8), (204 as i32));
            }
        }
    }
    mutex_lock((((&raw mut (*(ipa_eth_ctx)).lock)) as *mut mutex));
    (*(ipa_eth_ctx)).is_eth_ready = ((1 as i32)) != 0;
    {
        { { let __v: *mut ipa_eth_ready_cb_wrapper = { {
}
((((((((*((((&raw mut (*(ipa_eth_ctx)).ready_cb_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_eth_ready_cb_wrapper) }; entry = __v; __v }; { let __v: *mut ipa_eth_ready_cb_wrapper = { {
}
(((((((((*(entry)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_eth_ready_cb_wrapper) }; next = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut ipa_eth_ready_cb_wrapper = next; entry = __v; __v }; { let __v: *mut ipa_eth_ready_cb_wrapper = { {
}
(((((((((*(next)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_eth_ready_cb_wrapper) }; next = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ipa_eth_ctx)).ready_cb_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((!((*(entry)).info).is_null()) && (((*((*(entry)).info)).notify).is_some())) {
                (((*((*(entry)).info)).notify).unwrap_unchecked())((*((*(entry)).info)).userdata);
            }
            list_del((((&raw mut (*(entry)).link)) as *mut list_head));
            kfree(((entry) as *const core::ffi::c_void));
        }
    }
    mutex_unlock((((&raw mut (*(ipa_eth_ctx)).lock)) as *mut mutex));
}

// source line 218
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_eth_register_ready_cb(mut ready_info: *mut ipa_eth_ready) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut ready_cb: *mut ipa_eth_ready_cb_wrapper = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_eth_ready_cb_wrapper);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err_uc: {
        if (!(!(ready_info).is_null())) {
            {
                { {
}
_printk(((b"\x013ipa_eth %s:%d null ready_info\0".as_ptr()) as *const u8), ((b"ipa_eth_register_ready_cb\0".as_ptr()) as *const u8), (225 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d null ready_info\0".as_ptr()) as *const u8), ((b"ipa_eth_register_ready_cb\0".as_ptr()) as *const u8), (225 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d null ready_info\0".as_ptr()) as *const u8), ((b"ipa_eth_register_ready_cb\0".as_ptr()) as *const u8), (225 as i32));
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        if (!(!(ipa_eth_ctx).is_null())) {
            rc = ipa_eth_init_internal();
            if (rc) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_eth %s:%d initialization failure\n\0".as_ptr()) as *const u8), ((b"ipa_eth_register_ready_cb\0".as_ptr()) as *const u8), (233 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d initialization failure\n\0".as_ptr()) as *const u8), ((b"ipa_eth_register_ready_cb\0".as_ptr()) as *const u8), (233 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d initialization failure\n\0".as_ptr()) as *const u8), ((b"ipa_eth_register_ready_cb\0".as_ptr()) as *const u8), (233 as i32));
                        }
                    }
                }
                return rc;
            }
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d ipa_eth register ready cb\n\0".as_ptr()) as *const u8), ((b"ipa_eth_register_ready_cb\0".as_ptr()) as *const u8), (236 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d ipa_eth register ready cb\n\0".as_ptr()) as *const u8), ((b"ipa_eth_register_ready_cb\0".as_ptr()) as *const u8), (236 as i32));
                    }
                }
            }
            mutex_lock((((&raw mut (*(ipa_eth_ctx)).lock)) as *mut mutex));
            ready_cb = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof((24u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof((24u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_eth_ready_cb_wrapper);
            if (!(!(ready_cb).is_null())) {
                mutex_unlock((((&raw mut (*(ipa_eth_ctx)).lock)) as *mut mutex));
                ipa_eth_cleanup_internal();
                return ((12 as i32)).wrapping_neg();
            }
            (*(ready_cb)).info = ready_info;
            list_add_tail((((&raw mut (*(ready_cb)).link)) as *mut list_head), (((&raw mut (*(ipa_eth_ctx)).ready_cb_list)) as *mut list_head));
            mutex_unlock((((&raw mut (*(ipa_eth_ctx)).lock)) as *mut mutex));
            rc = ipa3_uc_register_ready_cb((((&raw mut (uc_rdy_cb))) as *mut notifier_block));
            if (rc) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_eth %s:%d Failed to register ready cb\n\0".as_ptr()) as *const u8), ((b"ipa_eth_register_ready_cb\0".as_ptr()) as *const u8), (251 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d Failed to register ready cb\n\0".as_ptr()) as *const u8), ((b"ipa_eth_register_ready_cb\0".as_ptr()) as *const u8), (251 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d Failed to register ready cb\n\0".as_ptr()) as *const u8), ((b"ipa_eth_register_ready_cb\0".as_ptr()) as *const u8), (251 as i32));
                        }
                    }
                }
                break '__lbl_err_uc;
            }
        } else {
            {
                { {
}
_printk(((b"\x013ipa_eth %s:%d multiple eth register happens\n\0".as_ptr()) as *const u8), ((b"ipa_eth_register_ready_cb\0".as_ptr()) as *const u8), (256 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d multiple eth register happens\n\0".as_ptr()) as *const u8), ((b"ipa_eth_register_ready_cb\0".as_ptr()) as *const u8), (256 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d multiple eth register happens\n\0".as_ptr()) as *const u8), ((b"ipa_eth_register_ready_cb\0".as_ptr()) as *const u8), (256 as i32));
                    }
                }
            }
            mutex_lock((((&raw mut (*(ipa_eth_ctx)).lock)) as *mut mutex));
            ready_cb = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kmalloc_noprof((24u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kmalloc_noprof((24u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut ipa_eth_ready_cb_wrapper);
            if (!(!(ready_cb).is_null())) {
                mutex_unlock((((&raw mut (*(ipa_eth_ctx)).lock)) as *mut mutex));
                return ((12 as i32)).wrapping_neg();
            }
            (*(ready_cb)).info = ready_info;
            list_add_tail((((&raw mut (*(ready_cb)).link)) as *mut list_head), (((&raw mut (*(ipa_eth_ctx)).ready_cb_list)) as *mut list_head));
            if (ipa3_uc_loaded_check()) != 0 {
                queue_work((*(ipa_eth_ctx)).wq, (((&raw mut (ipa_eth_ready_notify))) as *mut work_struct));
            }
            mutex_unlock((((&raw mut (*(ipa_eth_ctx)).lock)) as *mut mutex));
        }
        if (ipa3_uc_loaded_check()) != 0 {
            (*(ready_info)).is_eth_ready = ((1 as i32)) != 0;
        }
        return (0 as i32);
    } // label: err_uc
    list_del((((&raw mut (*(ready_cb)).link)) as *mut list_head));
    ipa_eth_cleanup_internal();
    return rc;
    0 as i32
}

// source line 285
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_eth_unregister_ready_cb(mut ready_info: *mut ipa_eth_ready) -> i32 {
    let mut entry: *mut ipa_eth_ready_cb_wrapper = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_eth_ready_cb_wrapper);
    let mut find_ready_info: bool = ((0 as i32)) != 0;
    if (!(!(ready_info).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_eth %s:%d null ready_info\0".as_ptr()) as *const u8), ((b"ipa_eth_unregister_ready_cb\0".as_ptr()) as *const u8), (292 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d null ready_info\0".as_ptr()) as *const u8), ((b"ipa_eth_unregister_ready_cb\0".as_ptr()) as *const u8), (292 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d null ready_info\0".as_ptr()) as *const u8), ((b"ipa_eth_unregister_ready_cb\0".as_ptr()) as *const u8), (292 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    if (!(!(ipa_eth_ctx).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_eth %s:%d unregister called before register\n\0".as_ptr()) as *const u8), ((b"ipa_eth_unregister_ready_cb\0".as_ptr()) as *const u8), (297 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d unregister called before register\n\0".as_ptr()) as *const u8), ((b"ipa_eth_unregister_ready_cb\0".as_ptr()) as *const u8), (297 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d unregister called before register\n\0".as_ptr()) as *const u8), ((b"ipa_eth_unregister_ready_cb\0".as_ptr()) as *const u8), (297 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d ipa_eth unregister ready cb\n\0".as_ptr()) as *const u8), ((b"ipa_eth_unregister_ready_cb\0".as_ptr()) as *const u8), (301 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d ipa_eth unregister ready cb\n\0".as_ptr()) as *const u8), ((b"ipa_eth_unregister_ready_cb\0".as_ptr()) as *const u8), (301 as i32));
            }
        }
    }
    mutex_lock((((&raw mut (*(ipa_eth_ctx)).lock)) as *mut mutex));
    {
        entry = { {
}
((((((((*((((&raw mut (*(ipa_eth_ctx)).ready_cb_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_eth_ready_cb_wrapper) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut ipa_eth_ready_cb_wrapper = { {
}
(((((((((*(entry)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_eth_ready_cb_wrapper) }; entry = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ipa_eth_ctx)).ready_cb_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (!(!(entry).is_null())) {
                break '__kf_loop_1;
            }
            if (((*(entry)).info) == (ready_info)) {
                list_del((((&raw mut (*(entry)).link)) as *mut list_head));
                find_ready_info = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    if (!(find_ready_info)) {
        {
            { {
}
_printk(((b"\x013ipa_eth %s:%d unable to unregsiter, no ready_info\n\0".as_ptr()) as *const u8), ((b"ipa_eth_unregister_ready_cb\0".as_ptr()) as *const u8), (314 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d unable to unregsiter, no ready_info\n\0".as_ptr()) as *const u8), ((b"ipa_eth_unregister_ready_cb\0".as_ptr()) as *const u8), (314 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d unable to unregsiter, no ready_info\n\0".as_ptr()) as *const u8), ((b"ipa_eth_unregister_ready_cb\0".as_ptr()) as *const u8), (314 as i32));
                }
            }
        }
        mutex_unlock((((&raw mut (*(ipa_eth_ctx)).lock)) as *mut mutex));
        return ((14 as i32)).wrapping_neg();
    }
    if (list_empty((((((&raw mut (*(ipa_eth_ctx)).ready_cb_list)) as *mut list_head)) as *const list_head))) != 0 {
        mutex_unlock((((&raw mut (*(ipa_eth_ctx)).lock)) as *mut mutex));
        ipa_eth_cleanup_internal();
        return (0 as i32);
    }
    (*(ready_info)).is_eth_ready = ((0 as i32)) != 0;
    mutex_unlock((((&raw mut (*(ipa_eth_ctx)).lock)) as *mut mutex));
    return (0 as i32);
}

// source line 330
unsafe extern "C" fn ipa_eth_pipe_hdl_alloc(mut ptr: *mut core::ffi::c_void) -> u32 {
    let mut hdl: u32 = 0 as u32;
    idr_preload((3264 as u32));
    spin_lock((((&raw mut (*(ipa_eth_ctx)).idr_lock)) as *mut spinlock));
    hdl = ((idr_alloc((((&raw mut (*(ipa_eth_ctx)).idr)) as *mut idr), ptr, (0 as i32), (0 as i32), (10240 as u32))) as u32);
    spin_unlock((((&raw mut (*(ipa_eth_ctx)).idr_lock)) as *mut spinlock));
    idr_preload_end();
    return hdl;
}

// source line 343
unsafe extern "C" fn ipa_eth_pipe_hdl_remove(mut hdl: u32) {
    spin_lock((((&raw mut (*(ipa_eth_ctx)).idr_lock)) as *mut spinlock));
    idr_remove((((&raw mut (*(ipa_eth_ctx)).idr)) as *mut idr), ((hdl) as u64));
    spin_unlock((((&raw mut (*(ipa_eth_ctx)).idr_lock)) as *mut spinlock));
}

// source line 351
unsafe extern "C" fn ipa_eth_get_ipa_client_type_from_pipe(mut pipe: *mut ipa_eth_client_pipe_info) -> u32 {
    let mut client: *mut ipa_eth_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_eth_client);
    let mut ipa_client_type: i32 = (134 as i32);
    if (!(!(pipe).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_eth %s:%d invalid pipe\n\0".as_ptr()) as *const u8), ((b"ipa_eth_get_ipa_client_type_from_pipe\0".as_ptr()) as *const u8), (358 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d invalid pipe\n\0".as_ptr()) as *const u8), ((b"ipa_eth_get_ipa_client_type_from_pipe\0".as_ptr()) as *const u8), (358 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d invalid pipe\n\0".as_ptr()) as *const u8), ((b"ipa_eth_get_ipa_client_type_from_pipe\0".as_ptr()) as *const u8), (358 as i32));
                }
            }
        }
        return ((ipa_client_type) as u32);
    }
    client = (*(pipe)).client_info;
    if (!(!(client).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_eth %s:%d invalid client\n\0".as_ptr()) as *const u8), ((b"ipa_eth_get_ipa_client_type_from_pipe\0".as_ptr()) as *const u8), (364 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d invalid client\n\0".as_ptr()) as *const u8), ((b"ipa_eth_get_ipa_client_type_from_pipe\0".as_ptr()) as *const u8), (364 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d invalid client\n\0".as_ptr()) as *const u8), ((b"ipa_eth_get_ipa_client_type_from_pipe\0".as_ptr()) as *const u8), (364 as i32));
                }
            }
        }
        return ((ipa_client_type) as u32);
    }
    match (((*(client)).client_type) as i128) {
        0 | 1 => '__kf_sw_1: {
            if (((((*(client)).traffic_type) == ((0 as u32)))) && ((((((*(client)).inst_id) as i32)) == ((0 as i32))))) {
                if (((*(pipe)).dir) == ((0 as u32))) {
                    ipa_client_type = (103 as i32);
                } else {
                    ipa_client_type = (102 as i32);
                }
            }
            break '__kf_sw_1;
        },
        2 | 3 => '__kf_sw_1: {
            if (((((*(client)).traffic_type) == ((0 as u32)))) && ((((((*(client)).inst_id) as i32)) == ((0 as i32))))) {
                if (((*(pipe)).dir) == ((0 as u32))) {
                    ipa_client_type = (109 as i32);
                } else {
                    ipa_client_type = (108 as i32);
                }
            }
            break '__kf_sw_1;
        },
        4 | 5 => '__kf_sw_1: {
            if (((((*(client)).traffic_type) == ((0 as u32)))) && ((((((*(client)).inst_id) as i32)) == ((0 as i32))))) {
                if (((*(pipe)).dir) == ((0 as u32))) {
                    ipa_client_type = (49 as i32);
                } else {
                    ipa_client_type = (48 as i32);
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa_eth %s:%d invalid client type%d\n\0".as_ptr()) as *const u8), ((b"ipa_eth_get_ipa_client_type_from_pipe\0".as_ptr()) as *const u8), (431 as i32), (*(client)).client_type) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d invalid client type%d\n\0".as_ptr()) as *const u8), ((b"ipa_eth_get_ipa_client_type_from_pipe\0".as_ptr()) as *const u8), (431 as i32), (*(client)).client_type);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d invalid client type%d\n\0".as_ptr()) as *const u8), ((b"ipa_eth_get_ipa_client_type_from_pipe\0".as_ptr()) as *const u8), (431 as i32), (*(client)).client_type);
                    }
                }
            }
        },
    }
    return ((ipa_client_type) as u32);
}

// source line 437
unsafe extern "C" fn ipa_eth_get_pipe_from_hdl(mut hdl: u32) -> *mut ipa_eth_client_pipe_info {
    let mut pipe: *mut ipa_eth_client_pipe_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_eth_client_pipe_info);
    spin_lock((((&raw mut (*(ipa_eth_ctx)).idr_lock)) as *mut spinlock));
    pipe = ((idr_find((((((&raw mut (*(ipa_eth_ctx)).idr)) as *mut idr)) as *const idr), ((hdl) as u64))) as *mut ipa_eth_client_pipe_info);
    spin_unlock((((&raw mut (*(ipa_eth_ctx)).idr_lock)) as *mut spinlock));
    return pipe;
}

// source line 449
unsafe extern "C" fn ipa_eth_client_connect_pipe(mut pipe: *mut ipa_eth_client_pipe_info) -> i32 {
    let mut client_type: u32 = 0 as u32;
    let mut client: *mut ipa_eth_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_eth_client);
    let mut ret: i32 = 0 as i32;
    if (!(!(pipe).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_eth %s:%d invalid pipe\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_connect_pipe\0".as_ptr()) as *const u8), (457 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d invalid pipe\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_connect_pipe\0".as_ptr()) as *const u8), (457 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d invalid pipe\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_connect_pipe\0".as_ptr()) as *const u8), (457 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    client = (*(pipe)).client_info;
    if (!(!(client).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_eth %s:%d invalid client\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_connect_pipe\0".as_ptr()) as *const u8), (462 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d invalid client\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_connect_pipe\0".as_ptr()) as *const u8), (462 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d invalid client\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_connect_pipe\0".as_ptr()) as *const u8), (462 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    client_type = ipa_eth_get_ipa_client_type_from_pipe(pipe);
    if ((client_type) == ((((134 as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013ipa_eth %s:%d invalid client type\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_connect_pipe\0".as_ptr()) as *const u8), (468 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d invalid client type\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_connect_pipe\0".as_ptr()) as *const u8), (468 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d invalid client type\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_connect_pipe\0".as_ptr()) as *const u8), (468 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    if (*((((&raw mut (pipe_connected))) as *mut bool)).wrapping_offset((client_to_pipe_index(client_type)) as isize)) {
        {
            { {
}
_printk(((b"\x013ipa_eth %s:%d client already connected\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_connect_pipe\0".as_ptr()) as *const u8), (473 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d client already connected\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_connect_pipe\0".as_ptr()) as *const u8), (473 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d client already connected\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_connect_pipe\0".as_ptr()) as *const u8), (473 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    (*(pipe)).pipe_hdl = ipa_eth_pipe_hdl_alloc(((pipe) as *mut core::ffi::c_void));
    ret = ipa3_eth_connect(pipe, client_type);
    if (!((ret) != 0)) {
        (*((((&raw mut (pipe_connected))) as *mut bool)).wrapping_offset((client_to_pipe_index(client_type)) as isize)) = ((1 as i32)) != 0;
    }
    return ret;
}

// source line 487
unsafe extern "C" fn ipa_eth_client_disconnect_pipe(mut pipe: *mut ipa_eth_client_pipe_info) -> i32 {
    let mut client_type: u32 = 0 as u32;
    let mut client: *mut ipa_eth_client = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_eth_client);
    let mut result: i32 = 0 as i32;
    if (!(!(pipe).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_eth %s:%d invalid pipe\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_disconnect_pipe\0".as_ptr()) as *const u8), (495 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d invalid pipe\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_disconnect_pipe\0".as_ptr()) as *const u8), (495 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d invalid pipe\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_disconnect_pipe\0".as_ptr()) as *const u8), (495 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    client = (*(pipe)).client_info;
    if (!(!(client).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_eth %s:%d invalid client\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_disconnect_pipe\0".as_ptr()) as *const u8), (501 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d invalid client\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_disconnect_pipe\0".as_ptr()) as *const u8), (501 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d invalid client\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_disconnect_pipe\0".as_ptr()) as *const u8), (501 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    client_type = ipa_eth_get_ipa_client_type_from_pipe(pipe);
    if ((client_type) == ((((134 as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013ipa_eth %s:%d invalid client type\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_disconnect_pipe\0".as_ptr()) as *const u8), (507 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d invalid client type\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_disconnect_pipe\0".as_ptr()) as *const u8), (507 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d invalid client type\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_disconnect_pipe\0".as_ptr()) as *const u8), (507 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    if (!((*((((&raw mut (pipe_connected))) as *mut bool)).wrapping_offset((client_to_pipe_index(client_type)) as isize)))) {
        {
            { {
}
_printk(((b"\x013ipa_eth %s:%d client not connected\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_disconnect_pipe\0".as_ptr()) as *const u8), (512 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d client not connected\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_disconnect_pipe\0".as_ptr()) as *const u8), (512 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d client not connected\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_disconnect_pipe\0".as_ptr()) as *const u8), (512 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    result = ipa3_eth_disconnect(pipe, client_type);
    if (result) != 0 {
        return result;
    }
    (*((((&raw mut (pipe_connected))) as *mut bool)).wrapping_offset((client_to_pipe_index(client_type)) as isize)) = ((0 as i32)) != 0;
    ipa_eth_pipe_hdl_remove((*(pipe)).pipe_hdl);
    return (0 as i32);
}

// source line 527
unsafe extern "C" fn ipa_eth_commit_partial_hdr(mut hdr: *mut ipa_ioc_add_hdr, mut netdev_name: *const u8, mut hdr_info: *mut ipa_eth_hdr_info) -> i32 {
    let mut i: i32 = 0 as i32;
    if (((((!(!(hdr).is_null()))) || ((!(!(hdr_info).is_null()))))) || ((!(!(netdev_name).is_null())))) {
        {
            { {
}
_printk(((b"\x013ipa_eth %s:%d Invalid input\n\0".as_ptr()) as *const u8), ((b"ipa_eth_commit_partial_hdr\0".as_ptr()) as *const u8), (535 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d Invalid input\n\0".as_ptr()) as *const u8), ((b"ipa_eth_commit_partial_hdr\0".as_ptr()) as *const u8), (535 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d Invalid input\n\0".as_ptr()) as *const u8), ((b"ipa_eth_commit_partial_hdr\0".as_ptr()) as *const u8), (535 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*(hdr)).commit = (0 as u8);
    (*(hdr)).num_hdrs = (((2 as i32)) as u8);
    snprintf((((&raw mut ((*((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset(((0 as i32)) as isize))).name)) as *mut u8), (32u64), ((b"%s_ipv4\0".as_ptr()) as *const u8), netdev_name);
    snprintf((((&raw mut ((*((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset(((1 as i32)) as isize))).name)) as *mut u8), (32u64), ((b"%s_ipv6\0".as_ptr()) as *const u8), netdev_name);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2 as i32)))) { break '__kf_loop_1; }
            ((*((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset((i) as isize))).hdr_len = ((*(hdr_info).wrapping_offset((i) as isize))).hdr_len;
            memcpy((((((&raw mut ((*((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset((i) as isize))).hdr)) as *mut u8)) as *mut core::ffi::c_void), ((((*(hdr_info).wrapping_offset((i) as isize))).hdr) as *const core::ffi::c_void), ((((*((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset((i) as isize))).hdr_len) as u64));
            ((*((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset((i) as isize))).r#type = ((*(hdr_info).wrapping_offset((i) as isize))).hdr_type;
            ((*((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset((i) as isize))).is_partial = (((1 as i32)) as u8);
            ((*((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset((i) as isize))).is_eth2_ofst_valid = (((1 as i32)) as u8);
            ((*((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset((i) as isize))).eth2_ofst = ((((*(hdr_info).wrapping_offset((i) as isize))).dst_mac_addr_offset) as u16);
        }
    }
    if (ipa_add_hdr(hdr)) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_eth %s:%d fail to add partial headers\n\0".as_ptr()) as *const u8), ((b"ipa_eth_commit_partial_hdr\0".as_ptr()) as *const u8), (556 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d fail to add partial headers\n\0".as_ptr()) as *const u8), ((b"ipa_eth_commit_partial_hdr\0".as_ptr()) as *const u8), (556 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d fail to add partial headers\n\0".as_ptr()) as *const u8), ((b"ipa_eth_commit_partial_hdr\0".as_ptr()) as *const u8), (556 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 564
unsafe extern "C" fn ipa_eth_pm_cb(mut p: *mut core::ffi::c_void, mut event: u32) {
    {
        { {
}
_printk(((b"\x013ipa_eth %s:%d received pm event %d\n\0".as_ptr()) as *const u8), ((b"ipa_eth_pm_cb\0".as_ptr()) as *const u8), (566 as i32), event) };
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d received pm event %d\n\0".as_ptr()) as *const u8), ((b"ipa_eth_pm_cb\0".as_ptr()) as *const u8), (566 as i32), event);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d received pm event %d\n\0".as_ptr()) as *const u8), ((b"ipa_eth_pm_cb\0".as_ptr()) as *const u8), (566 as i32), event);
            }
        }
    }
}

// source line 569
unsafe extern "C" fn ipa_eth_pm_register(mut client: *mut ipa_eth_client) -> i32 {
    let mut pm_params: ipa_pm_register_params = core::mem::zeroed::<ipa_pm_register_params>();
    let mut client_type: i32 = 0 as i32;
    let mut inst_id: i32 = 0 as i32;
    let mut name: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut pipe: *mut ipa_eth_client_pipe_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_eth_client_pipe_info);
    let mut rc: i32 = 0 as i32;
    '__lbl_add_pipe_list: {
        if (((!(!(client).is_null()))) || ((((*(client)).client_type) >= ((((6 as i32)) as u32))))) {
            {
                { {
}
_printk(((b"\x013ipa_eth %s:%d null client or eth client doesn't exist\0".as_ptr()) as *const u8), ((b"ipa_eth_pm_register\0".as_ptr()) as *const u8), (579 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d null client or eth client doesn't exist\0".as_ptr()) as *const u8), ((b"ipa_eth_pm_register\0".as_ptr()) as *const u8), (579 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d null client or eth client doesn't exist\0".as_ptr()) as *const u8), ((b"ipa_eth_pm_register\0".as_ptr()) as *const u8), (579 as i32));
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        client_type = (((*(client)).client_type) as i32);
        inst_id = (((*(client)).inst_id) as i32);
        if (atomic_read((((((&raw mut ((*((((((((&raw mut (*(ipa_eth_ctx)).client)) as *mut [ipa_eth_per_client_info; 2])).wrapping_offset((client_type) as isize))) as *mut ipa_eth_per_client_info)).wrapping_offset((inst_id) as isize))).ref_cnt)) as *mut atomic_t)) as *const atomic_t))) != 0 {
            break '__lbl_add_pipe_list;
        }
        memset((((((&raw mut (pm_params))) as *mut ipa_pm_register_params)) as *mut core::ffi::c_void), (0 as i32), (32u64));
        snprintf((((&raw mut (name))) as *mut u8), (((32 as i32)) as u64), ((b"ipa_eth_%d_%d\0".as_ptr()) as *const u8), client_type, inst_id);
        (pm_params).name = (((((&raw mut (name))) as *mut u8)) as *const u8);
        (pm_params).callback = Some(ipa_eth_pm_cb);
        (pm_params).user_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        (pm_params).group = (0 as u32);
        if (ipa_pm_register((((&raw mut (pm_params))) as *mut ipa_pm_register_params), (((&raw mut ((*((((((((&raw mut (*(ipa_eth_ctx)).client)) as *mut [ipa_eth_per_client_info; 2])).wrapping_offset((client_type) as isize))) as *mut ipa_eth_per_client_info)).wrapping_offset((inst_id) as isize))).pm_hdl)) as *mut u32))) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_eth %s:%d fail to register ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_eth_pm_register\0".as_ptr()) as *const u8), (598 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d fail to register ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_eth_pm_register\0".as_ptr()) as *const u8), (598 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d fail to register ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_eth_pm_register\0".as_ptr()) as *const u8), (598 as i32));
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        rc = ipa_pm_activate_sync(((*((((((((&raw mut (*(ipa_eth_ctx)).client)) as *mut [ipa_eth_per_client_info; 2])).wrapping_offset((client_type) as isize))) as *mut ipa_eth_per_client_info)).wrapping_offset((inst_id) as isize))).pm_hdl);
        if (rc) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_eth %s:%d fail to activate ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_eth_pm_register\0".as_ptr()) as *const u8), (605 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d fail to activate ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_eth_pm_register\0".as_ptr()) as *const u8), (605 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d fail to activate ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_eth_pm_register\0".as_ptr()) as *const u8), (605 as i32));
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
    } // label: add_pipe_list
    {
        pipe = { {
}
((((((((*((((&raw mut (*(client)).pipe_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_eth_client_pipe_info) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut ipa_eth_client_pipe_info = { {
}
(((((((((*(pipe)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_eth_client_pipe_info) }; pipe = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(pipe)).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*(client)).pipe_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(pipe)).dir) == ((((1 as i32)) as u32))) {
                continue '__kf_loop_1;
            }
            rc = ipa_pm_associate_ipa_cons_to_client(((*((((((((&raw mut (*(ipa_eth_ctx)).client)) as *mut [ipa_eth_per_client_info; 2])).wrapping_offset((client_type) as isize))) as *mut ipa_eth_per_client_info)).wrapping_offset((inst_id) as isize))).pm_hdl, ipa_eth_get_ipa_client_type_from_pipe(pipe));
            if (rc) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_eth %s:%d fail to associate cons with PM %d\n\0".as_ptr()) as *const u8), ((b"ipa_eth_pm_register\0".as_ptr()) as *const u8), (617 as i32), rc) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d fail to associate cons with PM %d\n\0".as_ptr()) as *const u8), ((b"ipa_eth_pm_register\0".as_ptr()) as *const u8), (617 as i32), rc);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d fail to associate cons with PM %d\n\0".as_ptr()) as *const u8), ((b"ipa_eth_pm_register\0".as_ptr()) as *const u8), (617 as i32), rc);
                        }
                    }
                }
                ipa_pm_deregister(((*((((((((&raw mut (*(ipa_eth_ctx)).client)) as *mut [ipa_eth_per_client_info; 2])).wrapping_offset((client_type) as isize))) as *mut ipa_eth_per_client_info)).wrapping_offset((inst_id) as isize))).pm_hdl);
                ((*((((((((&raw mut (*(ipa_eth_ctx)).client)) as *mut [ipa_eth_per_client_info; 2])).wrapping_offset((client_type) as isize))) as *mut ipa_eth_per_client_info)).wrapping_offset((inst_id) as isize))).pm_hdl = (0 as u32);
                ipa_assert();
                return rc;
            }
        }
    }
    atomic_inc((((&raw mut ((*((((((((&raw mut (*(ipa_eth_ctx)).client)) as *mut [ipa_eth_per_client_info; 2])).wrapping_offset((client_type) as isize))) as *mut ipa_eth_per_client_info)).wrapping_offset((inst_id) as isize))).ref_cnt)) as *mut atomic_t));
    return (0 as i32);
    0 as i32
}

// source line 630
unsafe extern "C" fn ipa_eth_pm_deregister(mut client: *mut ipa_eth_client) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut client_type: i32 = 0 as i32;
    let mut inst_id: i32 = 0 as i32;
    if (((!(!(client).is_null()))) || ((((*(client)).client_type) >= ((((6 as i32)) as u32))))) {
        {
            { {
}
_printk(((b"\x013ipa_eth %s:%d null client or client type not defined\0".as_ptr()) as *const u8), ((b"ipa_eth_pm_deregister\0".as_ptr()) as *const u8), (637 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d null client or client type not defined\0".as_ptr()) as *const u8), ((b"ipa_eth_pm_deregister\0".as_ptr()) as *const u8), (637 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d null client or client type not defined\0".as_ptr()) as *const u8), ((b"ipa_eth_pm_deregister\0".as_ptr()) as *const u8), (637 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    client_type = (((*(client)).client_type) as i32);
    inst_id = (((*(client)).inst_id) as i32);
    if ((atomic_read((((((&raw mut ((*((((((((&raw mut (*(ipa_eth_ctx)).client)) as *mut [ipa_eth_per_client_info; 2])).wrapping_offset((client_type) as isize))) as *mut ipa_eth_per_client_info)).wrapping_offset((inst_id) as isize))).ref_cnt)) as *mut atomic_t)) as *const atomic_t))) == ((1 as i32))) {
        rc = ipa_pm_deactivate_sync(((*((((((((&raw mut (*(ipa_eth_ctx)).client)) as *mut [ipa_eth_per_client_info; 2])).wrapping_offset((client_type) as isize))) as *mut ipa_eth_per_client_info)).wrapping_offset((inst_id) as isize))).pm_hdl);
        if (rc) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_eth %s:%d fail to deactivate ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_eth_pm_deregister\0".as_ptr()) as *const u8), (648 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d fail to deactivate ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_eth_pm_deregister\0".as_ptr()) as *const u8), (648 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d fail to deactivate ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_eth_pm_deregister\0".as_ptr()) as *const u8), (648 as i32));
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        if (ipa_pm_deregister(((*((((((((&raw mut (*(ipa_eth_ctx)).client)) as *mut [ipa_eth_per_client_info; 2])).wrapping_offset((client_type) as isize))) as *mut ipa_eth_per_client_info)).wrapping_offset((inst_id) as isize))).pm_hdl)) != 0 {
            {
                { {
}
_printk(((b"\x013ipa_eth %s:%d fail to deregister ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_eth_pm_deregister\0".as_ptr()) as *const u8), (653 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d fail to deregister ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_eth_pm_deregister\0".as_ptr()) as *const u8), (653 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d fail to deregister ipa pm\n\0".as_ptr()) as *const u8), ((b"ipa_eth_pm_deregister\0".as_ptr()) as *const u8), (653 as i32));
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
    }
    atomic_dec((((&raw mut ((*((((((((&raw mut (*(ipa_eth_ctx)).client)) as *mut [ipa_eth_per_client_info; 2])).wrapping_offset((client_type) as isize))) as *mut ipa_eth_per_client_info)).wrapping_offset((inst_id) as isize))).ref_cnt)) as *mut atomic_t));
    return (0 as i32);
}

// source line 661
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_eth_client_conn_pipes(mut client: *mut ipa_eth_client) -> i32 {
    let mut pipe: *mut ipa_eth_client_pipe_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_eth_client_pipe_info);
    let mut rc: i32 = 0 as i32;
    let mut client_type: i32 = 0 as i32;
    let mut inst_id: i32 = 0 as i32;
    let mut traff_type: i32 = 0 as i32;
    if (((!(!(client).is_null()))) || ((((*(client)).client_type) >= ((((6 as i32)) as u32))))) {
        {
            { {
}
_printk(((b"\x013ipa_eth %s:%d null client or client type not defined\0".as_ptr()) as *const u8), ((b"ipa_eth_client_conn_pipes\0".as_ptr()) as *const u8), (669 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d null client or client type not defined\0".as_ptr()) as *const u8), ((b"ipa_eth_client_conn_pipes\0".as_ptr()) as *const u8), (669 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d null client or client type not defined\0".as_ptr()) as *const u8), ((b"ipa_eth_client_conn_pipes\0".as_ptr()) as *const u8), (669 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    if (!(!(ipa_eth_ctx).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_eth %s:%d connect called before register readiness\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_conn_pipes\0".as_ptr()) as *const u8), (673 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d connect called before register readiness\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_conn_pipes\0".as_ptr()) as *const u8), (673 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d connect called before register readiness\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_conn_pipes\0".as_ptr()) as *const u8), (673 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    if (!((*(ipa_eth_ctx)).is_eth_ready)) {
        {
            { {
}
_printk(((b"\x013ipa_eth %s:%d conn called before IPA eth ready\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_conn_pipes\0".as_ptr()) as *const u8), (678 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d conn called before IPA eth ready\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_conn_pipes\0".as_ptr()) as *const u8), (678 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d conn called before IPA eth ready\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_conn_pipes\0".as_ptr()) as *const u8), (678 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    (*(ipa_eth_ctx)).client_priv = (*(client)).r#priv;
    client_type = (((*(client)).client_type) as i32);
    inst_id = (((*(client)).inst_id) as i32);
    traff_type = (((*(client)).traffic_type) as i32);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d ipa_eth conn client %d inst %d, traffic %d\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_conn_pipes\0".as_ptr()) as *const u8), (686 as i32), client_type, inst_id, traff_type);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d ipa_eth conn client %d inst %d, traffic %d\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_conn_pipes\0".as_ptr()) as *const u8), (686 as i32), client_type, inst_id, traff_type);
            }
        }
    }
    mutex_lock((((&raw mut (*(ipa_eth_ctx)).lock)) as *mut mutex));
    rc = ipa_eth_pm_register(client);
    if (rc) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_eth %s:%d pm register failed\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_conn_pipes\0".as_ptr()) as *const u8), (690 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d pm register failed\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_conn_pipes\0".as_ptr()) as *const u8), (690 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d pm register failed\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_conn_pipes\0".as_ptr()) as *const u8), (690 as i32));
                }
            }
        }
        mutex_unlock((((&raw mut (*(ipa_eth_ctx)).lock)) as *mut mutex));
        return ((14 as i32)).wrapping_neg();
    }
    {
        pipe = { {
}
((((((((*((((&raw mut (*(client)).pipe_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_eth_client_pipe_info) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut ipa_eth_client_pipe_info = { {
}
(((((((((*(pipe)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_eth_client_pipe_info) }; pipe = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(pipe)).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*(client)).pipe_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            rc = ipa_eth_client_connect_pipe(pipe);
            if (rc) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_eth %s:%d pipe connect fails\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_conn_pipes\0".as_ptr()) as *const u8), (698 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d pipe connect fails\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_conn_pipes\0".as_ptr()) as *const u8), (698 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d pipe connect fails\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_conn_pipes\0".as_ptr()) as *const u8), (698 as i32));
                        }
                    }
                }
                ipa_assert();
            }
        }
    }
    if (!(((*((((((((&raw mut (*(ipa_eth_ctx)).client)) as *mut [ipa_eth_per_client_info; 2])).wrapping_offset((client_type) as isize))) as *mut ipa_eth_per_client_info)).wrapping_offset((inst_id) as isize))).existed)) {
        ipa3_eth_debugfs_add_node(client);
        ((*((((((((&raw mut (*(ipa_eth_ctx)).client)) as *mut [ipa_eth_per_client_info; 2])).wrapping_offset((client_type) as isize))) as *mut ipa_eth_per_client_info)).wrapping_offset((inst_id) as isize))).existed = ((1 as i32)) != 0;
    }
    mutex_unlock((((&raw mut (*(ipa_eth_ctx)).lock)) as *mut mutex));
    return (0 as i32);
}

// source line 711
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_eth_client_disconn_pipes(mut client: *mut ipa_eth_client) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut pipe: *mut ipa_eth_client_pipe_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_eth_client_pipe_info);
    let mut holb: ipa_ep_cfg_holb = core::mem::zeroed::<ipa_ep_cfg_holb>();
    if (!(!(client).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_eth %s:%d null client\0".as_ptr()) as *const u8), ((b"ipa_eth_client_disconn_pipes\0".as_ptr()) as *const u8), (719 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d null client\0".as_ptr()) as *const u8), ((b"ipa_eth_client_disconn_pipes\0".as_ptr()) as *const u8), (719 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d null client\0".as_ptr()) as *const u8), ((b"ipa_eth_client_disconn_pipes\0".as_ptr()) as *const u8), (719 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    if (!(!(ipa_eth_ctx).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa_eth %s:%d disconn called before register readiness\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_disconn_pipes\0".as_ptr()) as *const u8), (724 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d disconn called before register readiness\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_disconn_pipes\0".as_ptr()) as *const u8), (724 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d disconn called before register readiness\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_disconn_pipes\0".as_ptr()) as *const u8), (724 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    if (!((*(ipa_eth_ctx)).is_eth_ready)) {
        {
            { {
}
_printk(((b"\x013ipa_eth %s:%d disconn called before IPA eth ready\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_disconn_pipes\0".as_ptr()) as *const u8), (729 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d disconn called before IPA eth ready\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_disconn_pipes\0".as_ptr()) as *const u8), (729 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d disconn called before IPA eth ready\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_disconn_pipes\0".as_ptr()) as *const u8), (729 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d ipa_eth disconn client %d inst %d, traffic %d\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_disconn_pipes\0".as_ptr()) as *const u8), (734 as i32), (*(client)).client_type, (((*(client)).inst_id) as i32), (*(client)).traffic_type);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d ipa_eth disconn client %d inst %d, traffic %d\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_disconn_pipes\0".as_ptr()) as *const u8), (734 as i32), (*(client)).client_type, (((*(client)).inst_id) as i32), (*(client)).traffic_type);
            }
        }
    }
    mutex_lock((((&raw mut (*(ipa_eth_ctx)).lock)) as *mut mutex));
    {
        pipe = { {
}
((((((((*((((&raw mut (*(client)).pipe_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_eth_client_pipe_info) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut ipa_eth_client_pipe_info = { {
}
(((((((((*(pipe)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_eth_client_pipe_info) }; pipe = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(pipe)).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*(client)).pipe_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(pipe)).dir) == ((0 as u32))) {
                {
                    (0 as i32);
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d Set holb on pipe = %d, pipe->dir = %d \n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_disconn_pipes\0".as_ptr()) as *const u8), (744 as i32), ipa_get_ep_mapping(ipa_eth_get_ipa_client_type_from_pipe(pipe)), (*(pipe)).dir);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d Set holb on pipe = %d, pipe->dir = %d \n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_disconn_pipes\0".as_ptr()) as *const u8), (744 as i32), ipa_get_ep_mapping(ipa_eth_get_ipa_client_type_from_pipe(pipe)), (*(pipe)).dir);
                        }
                    }
                }
                (holb).en = (((1 as i32)) as u16);
                (holb).tmr_val = (0 as u32);
                ipa3_cfg_ep_holb(((ipa_get_ep_mapping(ipa_eth_get_ipa_client_type_from_pipe(pipe))) as u32), (((((&raw mut (holb))) as *mut ipa_ep_cfg_holb)) as *const ipa_ep_cfg_holb));
            }
        }
    }
    {
        pipe = { {
}
((((((((*((((&raw mut (*(client)).pipe_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_eth_client_pipe_info) };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut ipa_eth_client_pipe_info = { {
}
(((((((((*(pipe)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_eth_client_pipe_info) }; pipe = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(pipe)).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*(client)).pipe_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            rc = ipa_eth_client_disconnect_pipe(pipe);
            if (rc) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_eth %s:%d pipe connect fails\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_disconn_pipes\0".as_ptr()) as *const u8), (756 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d pipe connect fails\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_disconn_pipes\0".as_ptr()) as *const u8), (756 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d pipe connect fails\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_disconn_pipes\0".as_ptr()) as *const u8), (756 as i32));
                        }
                    }
                }
                ipa_assert();
            }
        }
    }
    if (ipa_eth_pm_deregister(client)) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_eth %s:%d pm deregister failed\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_disconn_pipes\0".as_ptr()) as *const u8), (761 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d pm deregister failed\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_disconn_pipes\0".as_ptr()) as *const u8), (761 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d pm deregister failed\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_disconn_pipes\0".as_ptr()) as *const u8), (761 as i32));
                }
            }
        }
        mutex_unlock((((&raw mut (*(ipa_eth_ctx)).lock)) as *mut mutex));
        return ((14 as i32)).wrapping_neg();
    }
    mutex_unlock((((&raw mut (*(ipa_eth_ctx)).lock)) as *mut mutex));
    return (0 as i32);
}

// source line 770
unsafe extern "C" fn ipa_eth_msg_free_cb(mut buff: *mut core::ffi::c_void, mut len: u32, mut r#type: u32) {
    kfree(((buff) as *const core::ffi::c_void));
}

// source line 775
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_eth_client_conn_evt(mut msg: *mut ipa_ecm_msg) -> i32 {
    let mut msg_meta: ipa_msg_meta = core::mem::zeroed::<ipa_msg_meta>();
    let mut eth_msg: *mut ipa_ecm_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ecm_msg);
    let mut ret: i32 = 0 as i32;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d enter\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_conn_evt\0".as_ptr()) as *const u8), (781 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d enter\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_conn_evt\0".as_ptr()) as *const u8), (781 as i32));
            }
        }
    }
    eth_msg = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((36u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((36u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_ecm_msg);
    if ((eth_msg) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ecm_msg))) {
        return ((12 as i32)).wrapping_neg();
    }
    memcpy(((eth_msg) as *mut core::ffi::c_void), ((msg) as *const core::ffi::c_void), (36u64));
    memset((((((&raw mut (msg_meta))) as *mut ipa_msg_meta)) as *mut core::ffi::c_void), (0 as i32), (4u64));
    (msg_meta).msg_len = (((36u64)) as u16);
    (msg_meta).msg_type = (((19 as i32)) as u8);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d send IPA_PERIPHERAL_CONNECT, len:%d, buff %pK\0".as_ptr()) as *const u8), ((b"ipa_eth_client_conn_evt\0".as_ptr()) as *const u8), (791 as i32), (((msg_meta).msg_len) as i32), eth_msg);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d send IPA_PERIPHERAL_CONNECT, len:%d, buff %pK\0".as_ptr()) as *const u8), ((b"ipa_eth_client_conn_evt\0".as_ptr()) as *const u8), (791 as i32), (((msg_meta).msg_len) as i32), eth_msg);
            }
        }
    }
    ret = ipa_send_msg((((&raw mut (msg_meta))) as *mut ipa_msg_meta), ((eth_msg) as *mut core::ffi::c_void), Some(ipa_eth_msg_free_cb));
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_conn_evt\0".as_ptr()) as *const u8), (794 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_conn_evt\0".as_ptr()) as *const u8), (794 as i32));
            }
        }
    }
    return ret;
}

// source line 800
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_eth_client_disconn_evt(mut msg: *mut ipa_ecm_msg) -> i32 {
    let mut msg_meta: ipa_msg_meta = core::mem::zeroed::<ipa_msg_meta>();
    let mut eth_msg: *mut ipa_ecm_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ecm_msg);
    let mut ret: i32 = 0 as i32;
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d enter\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_disconn_evt\0".as_ptr()) as *const u8), (806 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d enter\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_disconn_evt\0".as_ptr()) as *const u8), (806 as i32));
            }
        }
    }
    eth_msg = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((36u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((36u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_ecm_msg);
    if ((eth_msg) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ecm_msg))) {
        return ((12 as i32)).wrapping_neg();
    }
    memcpy(((eth_msg) as *mut core::ffi::c_void), ((msg) as *const core::ffi::c_void), (36u64));
    memset((((((&raw mut (msg_meta))) as *mut ipa_msg_meta)) as *mut core::ffi::c_void), (0 as i32), (4u64));
    (msg_meta).msg_len = (((36u64)) as u16);
    (msg_meta).msg_type = (((20 as i32)) as u8);
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d send PERIPHERAL_DISCONNECT, len:%d, buff %pK\0".as_ptr()) as *const u8), ((b"ipa_eth_client_disconn_evt\0".as_ptr()) as *const u8), (816 as i32), (((msg_meta).msg_len) as i32), eth_msg);
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d send PERIPHERAL_DISCONNECT, len:%d, buff %pK\0".as_ptr()) as *const u8), ((b"ipa_eth_client_disconn_evt\0".as_ptr()) as *const u8), (816 as i32), (((msg_meta).msg_len) as i32), eth_msg);
            }
        }
    }
    ret = ipa_send_msg((((&raw mut (msg_meta))) as *mut ipa_msg_meta), ((eth_msg) as *mut core::ffi::c_void), Some(ipa_eth_msg_free_cb));
    {
        (0 as i32);
        {
            if !(ipa3_get_ipc_logbuf()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_disconn_evt\0".as_ptr()) as *const u8), (819 as i32));
            }
        }
        {
            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d exit\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_disconn_evt\0".as_ptr()) as *const u8), (819 as i32));
            }
        }
    }
    return ret;
}

// source line 825
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_eth_client_reg_intf(mut intf: *mut ipa_eth_intf_info) -> i32 {
    let mut new_intf: *mut ipa_eth_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_eth_intf);
    let mut entry: *mut ipa_eth_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_eth_intf);
    let mut hdr: *mut ipa_ioc_add_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_add_hdr);
    let mut tx: ipa_tx_intf = core::mem::zeroed::<ipa_tx_intf>();
    let mut rx: ipa_rx_intf = core::mem::zeroed::<ipa_rx_intf>();
    let mut tx_client: [u32; 134] = core::mem::zeroed::<[u32; 134]>();
    let mut rx_client: [u32; 134] = core::mem::zeroed::<[u32; 134]>();
    let mut tx_prop: *mut ipa_ioc_tx_intf_prop = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_tx_intf_prop);
    let mut rx_prop: *mut ipa_ioc_rx_intf_prop = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_rx_intf_prop);
    let mut pipe: *mut ipa_eth_client_pipe_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_eth_client_pipe_info);
    let mut len: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_fail_alloc_hdr: {
        '__lbl_fail_commit_hdr: {
            tx_client = { let mut __init: [u32; 134] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
            rx_client = { let mut __init: [u32; 134] = core::mem::zeroed();
__init[0] = (0 as u32);
__init };
            tx_prop = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_tx_intf_prop);
            rx_prop = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_rx_intf_prop);
            ret = (0 as i32);
            if ((intf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_eth_intf_info))) {
                {
                    { {
}
_printk(((b"\x013ipa_eth %s:%d invalid params intf=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_reg_intf\0".as_ptr()) as *const u8), (848 as i32), intf) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d invalid params intf=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_reg_intf\0".as_ptr()) as *const u8), (848 as i32), intf);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d invalid params intf=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_reg_intf\0".as_ptr()) as *const u8), (848 as i32), intf);
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            if (!(!(ipa_eth_ctx).is_null())) {
                {
                    { {
}
_printk(((b"\x013ipa_eth %s:%d disconn called before register readiness\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_reg_intf\0".as_ptr()) as *const u8), (852 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d disconn called before register readiness\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_reg_intf\0".as_ptr()) as *const u8), (852 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d disconn called before register readiness\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_reg_intf\0".as_ptr()) as *const u8), (852 as i32));
                        }
                    }
                }
                return ((14 as i32)).wrapping_neg();
            }
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d register interface for netdev %s\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_reg_intf\0".as_ptr()) as *const u8), (890 as i32), (*(intf)).netdev_name);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d register interface for netdev %s\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_reg_intf\0".as_ptr()) as *const u8), (890 as i32), (*(intf)).netdev_name);
                    }
                }
            }
            mutex_lock((((&raw mut (*(ipa_eth_ctx)).lock)) as *mut mutex));
            {
                entry = { {
}
((((((((*((((&raw mut (*(ipa_eth_ctx)).head_intf_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_eth_intf) };
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut ipa_eth_intf = { {
}
(((((((((*(entry)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_eth_intf) }; entry = __v; __v }; }
                    if !((!((list_is_head((((((&raw mut (*(entry)).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ipa_eth_ctx)).head_intf_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                    if ((strcmp((((((&raw mut (*(entry)).netdev_name)) as *mut u8)) as *const u8), (*(intf)).netdev_name)) == ((0 as i32))) {
                        {
                            (0 as i32);
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d intf was added before.\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_reg_intf\0".as_ptr()) as *const u8), (899 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d intf was added before.\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_reg_intf\0".as_ptr()) as *const u8), (899 as i32));
                                }
                            }
                        }
                        mutex_unlock((((&raw mut (*(ipa_eth_ctx)).lock)) as *mut mutex));
                        return (0 as i32);
                    }
                }
            }
            new_intf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((64u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((64u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_eth_intf);
            if ((new_intf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_eth_intf))) {
                {
                    { {
}
_printk(((b"\x013ipa_eth %s:%d fail to alloc new intf\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_reg_intf\0".as_ptr()) as *const u8), (943 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d fail to alloc new intf\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_reg_intf\0".as_ptr()) as *const u8), (943 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d fail to alloc new intf\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_reg_intf\0".as_ptr()) as *const u8), (943 as i32));
                        }
                    }
                }
                mutex_unlock((((&raw mut (*(ipa_eth_ctx)).lock)) as *mut mutex));
                return ((12 as i32)).wrapping_neg();
            }
            INIT_LIST_HEAD((((&raw mut (*(new_intf)).link)) as *mut list_head));
            sized_strscpy((((&raw mut (*(new_intf)).netdev_name)) as *mut u8), (*(intf)).netdev_name, (32 as u64));
            (*(new_intf)).hdr_len = ((*((((&raw mut (*(intf)).hdr)) as *mut ipa_eth_hdr_info)).wrapping_offset(((0 as i32)) as isize))).hdr_len;
            len = (((620 as u64)) as u32);
            hdr = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof(((len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof(((len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut ipa_ioc_add_hdr);
            if ((hdr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_add_hdr))) {
                {
                    { {
}
_printk(((b"\x013ipa_eth %s:%d fail to alloc %d bytes\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_reg_intf\0".as_ptr()) as *const u8), (960 as i32), len) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d fail to alloc %d bytes\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_reg_intf\0".as_ptr()) as *const u8), (960 as i32), len);
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d fail to alloc %d bytes\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_reg_intf\0".as_ptr()) as *const u8), (960 as i32), len);
                        }
                    }
                }
                ret = ((14 as i32)).wrapping_neg();
                break '__lbl_fail_alloc_hdr;
            }
            if (ipa_eth_commit_partial_hdr(hdr, (*(intf)).netdev_name, (((&raw mut (*(intf)).hdr)) as *mut ipa_eth_hdr_info))) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_eth %s:%d fail to commit partial headers\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_reg_intf\0".as_ptr()) as *const u8), (970 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d fail to commit partial headers\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_reg_intf\0".as_ptr()) as *const u8), (970 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d fail to commit partial headers\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_reg_intf\0".as_ptr()) as *const u8), (970 as i32));
                        }
                    }
                }
                ret = ((14 as i32)).wrapping_neg();
                break '__lbl_fail_commit_hdr;
            }
            (*((((&raw mut (*(new_intf)).partial_hdr_hdl)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((*((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset(((0 as i32)) as isize))).hdr_hdl;
            (*((((&raw mut (*(new_intf)).partial_hdr_hdl)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = ((*((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset(((1 as i32)) as isize))).hdr_hdl;
            {
                (0 as i32);
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d IPv4 hdr hdl: %d IPv6 hdr hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_reg_intf\0".as_ptr()) as *const u8), (978 as i32), ((*((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset(((0 as i32)) as isize))).hdr_hdl, ((*((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset(((1 as i32)) as isize))).hdr_hdl);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d IPv4 hdr hdl: %d IPv6 hdr hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_reg_intf\0".as_ptr()) as *const u8), (978 as i32), ((*((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset(((0 as i32)) as isize))).hdr_hdl, ((*((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset(((1 as i32)) as isize))).hdr_hdl);
                    }
                }
            }
            memset((((((&raw mut (tx))) as *mut ipa_tx_intf)) as *mut core::ffi::c_void), (0 as i32), (16u64));
            memset((((((&raw mut (rx))) as *mut ipa_rx_intf)) as *mut core::ffi::c_void), (0 as i32), (16u64));
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((*(intf)).pipe_hdl_list_size))) { break '__kf_loop_2; }
                    pipe = ipa_eth_get_pipe_from_hdl((*((*(intf)).pipe_hdl_list).wrapping_offset((i) as isize)));
                    if (((*(pipe)).dir) == ((0 as u32))) {
                        (*((((&raw mut (tx_client))) as *mut u32)).wrapping_offset(((tx).num_props) as isize)) = ipa_eth_get_ipa_client_type_from_pipe(pipe);
                        { let __lp = ((&raw mut (tx).num_props)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    } else {
                        (*((((&raw mut (rx_client))) as *mut u32)).wrapping_offset(((rx).num_props) as isize)) = ipa_eth_get_ipa_client_type_from_pipe(pipe);
                        { let __lp = ((&raw mut (rx).num_props)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    }
                }
            }
            if ((tx).num_props) != 0 {
                tx_prop = (({ { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = _kmalloc_noprof((((((200u64)).wrapping_mul((((tx).num_props) as u64)))).wrapping_mul((((2 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__3 = _kmalloc_noprof((((((200u64)).wrapping_mul((((tx).num_props) as u64)))).wrapping_mul((((2 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__3 } }) as *mut ipa_ioc_tx_intf_prop);
                if (!(!(tx_prop).is_null())) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d failed to allocate memory\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_reg_intf\0".as_ptr()) as *const u8), (1004 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to allocate memory\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_reg_intf\0".as_ptr()) as *const u8), (1004 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to allocate memory\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_reg_intf\0".as_ptr()) as *const u8), (1004 as i32));
                                }
                            }
                        }
                    }
                    ret = ((12 as i32)).wrapping_neg();
                    break '__lbl_fail_commit_hdr;
                }
                memset(((tx_prop) as *mut core::ffi::c_void), (0 as i32), (((((200u64)).wrapping_mul((((tx).num_props) as u64)))).wrapping_mul((((2 as i32)) as u64))));
                (tx).prop = tx_prop;
                {
                    i = (0 as i32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < ((tx).num_props))) { break '__kf_loop_3; }
                        ((*(tx_prop).wrapping_offset((i) as isize))).ip = (0 as u32);
                        ((*(tx_prop).wrapping_offset((i) as isize))).dst_pipe = (*((((&raw mut (tx_client))) as *mut u32)).wrapping_offset((i) as isize));
                        ((*(tx_prop).wrapping_offset((i) as isize))).hdr_l2_type = ((*((((&raw mut (*(intf)).hdr)) as *mut ipa_eth_hdr_info)).wrapping_offset(((0 as i32)) as isize))).hdr_type;
                        sized_strscpy((((&raw mut ((*(tx_prop).wrapping_offset((i) as isize))).hdr_name)) as *mut u8), (((((&raw mut ((*((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset(((0 as i32)) as isize))).name)) as *mut u8)) as *const u8), (32 as u64));
                        ((*(tx_prop).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))).ip = (((1 as i32)) as u32);
                        ((*(tx_prop).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))).dst_pipe = (*((((&raw mut (tx_client))) as *mut u32)).wrapping_offset((i) as isize));
                        ((*(tx_prop).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))).hdr_l2_type = ((*((((&raw mut (*(intf)).hdr)) as *mut ipa_eth_hdr_info)).wrapping_offset(((1 as i32)) as isize))).hdr_type;
                        sized_strscpy((((&raw mut ((*(tx_prop).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))).hdr_name)) as *mut u8), (((((&raw mut ((*((((&raw mut (*(hdr)).hdr)) as *mut ipa_hdr_add)).wrapping_offset(((1 as i32)) as isize))).name)) as *mut u8)) as *const u8), (32 as u64));
                    }
                }
            }
            if ((rx).num_props) != 0 {
                rx_prop = (({ { let mut _res__5: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__6: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__5 = _kmalloc_noprof((((((164u64)).wrapping_mul((((rx).num_props) as u64)))).wrapping_mul((((2 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__5 = _kmalloc_noprof((((((164u64)).wrapping_mul((((rx).num_props) as u64)))).wrapping_mul((((2 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__5 } }) as *mut ipa_ioc_rx_intf_prop);
                if (!(!(rx_prop).is_null())) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d failed to allocate memory\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_reg_intf\0".as_ptr()) as *const u8), (1039 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to allocate memory\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_reg_intf\0".as_ptr()) as *const u8), (1039 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to allocate memory\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_reg_intf\0".as_ptr()) as *const u8), (1039 as i32));
                                }
                            }
                        }
                    }
                    ret = ((12 as i32)).wrapping_neg();
                    break '__lbl_fail_commit_hdr;
                }
                memset(((rx_prop) as *mut core::ffi::c_void), (0 as i32), (((((164u64)).wrapping_mul((((rx).num_props) as u64)))).wrapping_mul((((2 as i32)) as u64))));
                (rx).prop = rx_prop;
                {
                    i = (0 as i32);
                    let mut __kf_first_4: bool = true;
                    '__kf_loop_4: loop {
                        if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < ((rx).num_props))) { break '__kf_loop_4; }
                        ((*(rx_prop).wrapping_offset((i) as isize))).ip = (0 as u32);
                        ((*(rx_prop).wrapping_offset((i) as isize))).src_pipe = (*((((&raw mut (rx_client))) as *mut u32)).wrapping_offset((i) as isize));
                        ((*(rx_prop).wrapping_offset((i) as isize))).hdr_l2_type = ((*((((&raw mut (*(intf)).hdr)) as *mut ipa_eth_hdr_info)).wrapping_offset(((0 as i32)) as isize))).hdr_type;
                        ((*(rx_prop).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))).ip = (((1 as i32)) as u32);
                        ((*(rx_prop).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))).src_pipe = (*((((&raw mut (rx_client))) as *mut u32)).wrapping_offset((i) as isize));
                        ((*(rx_prop).wrapping_offset((((i).wrapping_add((1 as i32)))) as isize))).hdr_l2_type = ((*((((&raw mut (*(intf)).hdr)) as *mut ipa_eth_hdr_info)).wrapping_offset(((1 as i32)) as isize))).hdr_type;
                    }
                }
                { let __lp = ((&raw mut (tx).num_props)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_mul((((2 as i32)) as u32)); *__lp = __nv; __nv };
                { let __lp = ((&raw mut (rx).num_props)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_mul((((2 as i32)) as u32)); *__lp = __nv; __nv };
            }
            if (ipa_register_intf((*(intf)).netdev_name, (((((&raw mut (tx))) as *mut ipa_tx_intf)) as *const ipa_tx_intf), (((((&raw mut (rx))) as *mut ipa_rx_intf)) as *const ipa_rx_intf))) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa_eth %s:%d fail to add interface prop\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_reg_intf\0".as_ptr()) as *const u8), (1070 as i32)) };
                    {
                        if !(ipa3_get_ipc_logbuf()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d fail to add interface prop\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_reg_intf\0".as_ptr()) as *const u8), (1070 as i32));
                        }
                    }
                    {
                        if !(ipa3_get_ipc_logbuf_low()).is_null() {
                            ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d fail to add interface prop\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_reg_intf\0".as_ptr()) as *const u8), (1070 as i32));
                        }
                    }
                }
                ret = ((14 as i32)).wrapping_neg();
                break '__lbl_fail_commit_hdr;
            }
            list_add((((&raw mut (*(new_intf)).link)) as *mut list_head), (((&raw mut (*(ipa_eth_ctx)).head_intf_list)) as *mut list_head));
            kfree(((hdr) as *const core::ffi::c_void));
            kfree(((tx_prop) as *const core::ffi::c_void));
            kfree(((rx_prop) as *const core::ffi::c_void));
            mutex_unlock((((&raw mut (*(ipa_eth_ctx)).lock)) as *mut mutex));
            return (0 as i32);
        } // label: fail_commit_hdr
        kfree(((hdr) as *const core::ffi::c_void));
        kfree(((tx_prop) as *const core::ffi::c_void));
        kfree(((rx_prop) as *const core::ffi::c_void));
    } // label: fail_alloc_hdr
    kfree(((new_intf) as *const core::ffi::c_void));
    mutex_unlock((((&raw mut (*(ipa_eth_ctx)).lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 1101
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_eth_client_unreg_intf(mut intf: *mut ipa_eth_intf_info) -> i32 {
    let mut len: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut hdr: *mut ipa_ioc_del_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_del_hdr);
    let mut entry: *mut ipa_eth_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_eth_intf);
    let mut next: *mut ipa_eth_intf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_eth_intf);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_fail: {
        ret = (0 as i32);
        hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_del_hdr);
        if ((intf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_eth_intf_info))) {
            {
                { {
}
_printk(((b"\x013ipa_eth %s:%d invalid params intf=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_unreg_intf\0".as_ptr()) as *const u8), (1112 as i32), intf) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d invalid params intf=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_unreg_intf\0".as_ptr()) as *const u8), (1112 as i32), intf);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d invalid params intf=%pK\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_unreg_intf\0".as_ptr()) as *const u8), (1112 as i32), intf);
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        if (!(!(ipa_eth_ctx).is_null())) {
            {
                { {
}
_printk(((b"\x013ipa_eth %s:%d disconn called before register readiness\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_unreg_intf\0".as_ptr()) as *const u8), (1116 as i32)) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d disconn called before register readiness\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_unreg_intf\0".as_ptr()) as *const u8), (1116 as i32));
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d disconn called before register readiness\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_unreg_intf\0".as_ptr()) as *const u8), (1116 as i32));
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        {
            (0 as i32);
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d unregister interface for netdev %s\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_unreg_intf\0".as_ptr()) as *const u8), (1127 as i32), (*(intf)).netdev_name);
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d unregister interface for netdev %s\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_unreg_intf\0".as_ptr()) as *const u8), (1127 as i32), (*(intf)).netdev_name);
                }
            }
        }
        mutex_lock((((&raw mut (*(ipa_eth_ctx)).lock)) as *mut mutex));
        {
            { { let __v: *mut ipa_eth_intf = { {
}
((((((((*((((&raw mut (*(ipa_eth_ctx)).head_intf_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_eth_intf) }; entry = __v; __v }; { let __v: *mut ipa_eth_intf = { {
}
(((((((((*(entry)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_eth_intf) }; next = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut ipa_eth_intf = next; entry = __v; __v }; { let __v: *mut ipa_eth_intf = { {
}
(((((((((*(next)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa_eth_intf) }; next = __v; __v } }; }
                if !((!((list_is_head((((((&raw mut (*(entry)).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*(ipa_eth_ctx)).head_intf_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if ((strcmp((((((&raw mut (*(entry)).netdev_name)) as *mut u8)) as *const u8), (*(intf)).netdev_name)) == ((0 as i32))) {
                    len = (((20 as u64)) as i32);
                    hdr = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_ioc_del_hdr);
                    if ((hdr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_del_hdr))) {
                        {
                            { {
}
_printk(((b"\x013ipa_eth %s:%d fail to alloc %d bytes\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_unreg_intf\0".as_ptr()) as *const u8), (1141 as i32), len) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d fail to alloc %d bytes\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_unreg_intf\0".as_ptr()) as *const u8), (1141 as i32), len);
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d fail to alloc %d bytes\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_unreg_intf\0".as_ptr()) as *const u8), (1141 as i32), len);
                                }
                            }
                        }
                        mutex_unlock((((&raw mut (*(ipa_eth_ctx)).lock)) as *mut mutex));
                        return ((12 as i32)).wrapping_neg();
                    }
                    (*(hdr)).commit = (((1 as i32)) as u8);
                    (*(hdr)).num_hdls = (((2 as i32)) as u8);
                    ((*((((&raw mut (*(hdr)).hdl)) as *mut ipa_hdr_del)).wrapping_offset(((0 as i32)) as isize))).hdl = (*((((&raw mut (*(entry)).partial_hdr_hdl)) as *mut u32)).wrapping_offset(((0 as i32)) as isize));
                    ((*((((&raw mut (*(hdr)).hdl)) as *mut ipa_hdr_del)).wrapping_offset(((1 as i32)) as isize))).hdl = (*((((&raw mut (*(entry)).partial_hdr_hdl)) as *mut u32)).wrapping_offset(((1 as i32)) as isize));
                    {
                        (0 as i32);
                        {
                            if !(ipa3_get_ipc_logbuf()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d IPv4 hdr hdl: %d IPv6 hdr hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_unreg_intf\0".as_ptr()) as *const u8), (1151 as i32), ((*((((&raw mut (*(hdr)).hdl)) as *mut ipa_hdr_del)).wrapping_offset(((0 as i32)) as isize))).hdl, ((*((((&raw mut (*(hdr)).hdl)) as *mut ipa_hdr_del)).wrapping_offset(((1 as i32)) as isize))).hdl);
                            }
                        }
                        {
                            if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d IPv4 hdr hdl: %d IPv6 hdr hdl: %d\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_unreg_intf\0".as_ptr()) as *const u8), (1151 as i32), ((*((((&raw mut (*(hdr)).hdl)) as *mut ipa_hdr_del)).wrapping_offset(((0 as i32)) as isize))).hdl, ((*((((&raw mut (*(hdr)).hdl)) as *mut ipa_hdr_del)).wrapping_offset(((1 as i32)) as isize))).hdl);
                            }
                        }
                    }
                    if (ipa_del_hdr(hdr)) != 0 {
                        {
                            { {
}
_printk(((b"\x013ipa_eth %s:%d fail to delete partial header\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_unreg_intf\0".as_ptr()) as *const u8), (1154 as i32)) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d fail to delete partial header\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_unreg_intf\0".as_ptr()) as *const u8), (1154 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d fail to delete partial header\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_unreg_intf\0".as_ptr()) as *const u8), (1154 as i32));
                                }
                            }
                        }
                        ret = ((14 as i32)).wrapping_neg();
                        break '__lbl_fail;
                    }
                    if (ipa_deregister_intf((((((&raw mut (*(entry)).netdev_name)) as *mut u8)) as *const u8))) != 0 {
                        {
                            { {
}
_printk(((b"\x013ipa_eth %s:%d fail to del interface props\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_unreg_intf\0".as_ptr()) as *const u8), (1160 as i32)) };
                            {
                                if !(ipa3_get_ipc_logbuf()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d fail to del interface props\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_unreg_intf\0".as_ptr()) as *const u8), (1160 as i32));
                                }
                            }
                            {
                                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d fail to del interface props\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_unreg_intf\0".as_ptr()) as *const u8), (1160 as i32));
                                }
                            }
                        }
                        ret = ((14 as i32)).wrapping_neg();
                        break '__lbl_fail;
                    }
                    list_del((((&raw mut (*(entry)).link)) as *mut list_head));
                    kfree(((entry) as *const core::ffi::c_void));
                    break '__kf_loop_1;
                }
            }
        }
    } // label: fail
    kfree(((hdr) as *const core::ffi::c_void));
    mutex_unlock((((&raw mut (*(ipa_eth_ctx)).lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 1185
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_eth_client_set_perf_profile(mut client: *mut ipa_eth_client, mut profile: *mut ipa_eth_perf_profile) -> i32 {
    let mut client_type: i32 = 0 as i32;
    let mut inst_id: i32 = 0 as i32;
    if (((((!(!(profile).is_null()))) || ((!(!(client).is_null()))))) || ((((*(client)).client_type) >= ((((6 as i32)) as u32))))) {
        {
            { {
}
_printk(((b"\x013ipa_eth %s:%d Invalid input\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_set_perf_profile\0".as_ptr()) as *const u8), (1191 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d Invalid input\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_set_perf_profile\0".as_ptr()) as *const u8), (1191 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d Invalid input\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_set_perf_profile\0".as_ptr()) as *const u8), (1191 as i32));
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    client_type = (((*(client)).client_type) as i32);
    inst_id = (((*(client)).inst_id) as i32);
    if (ipa_pm_set_throughput(((*((((((((&raw mut (*(ipa_eth_ctx)).client)) as *mut [ipa_eth_per_client_info; 2])).wrapping_offset((client_type) as isize))) as *mut ipa_eth_per_client_info)).wrapping_offset((inst_id) as isize))).pm_hdl, (((*(profile)).max_supported_bw_mbps) as i32))) != 0 {
        {
            { {
}
_printk(((b"\x013ipa_eth %s:%d fail to set pm throughput\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_set_perf_profile\0".as_ptr()) as *const u8), (1201 as i32)) };
            {
                if !(ipa3_get_ipc_logbuf()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d fail to set pm throughput\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_set_perf_profile\0".as_ptr()) as *const u8), (1201 as i32));
                }
            }
            {
                if !(ipa3_get_ipc_logbuf_low()).is_null() {
                    ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d fail to set pm throughput\n\0".as_ptr()) as *const u8), ((b"ipa_eth_client_set_perf_profile\0".as_ptr()) as *const u8), (1201 as i32));
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1209
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_eth_get_ipa_client_type_from_eth_type(mut eth_client_type: u32, mut dir: u32) -> u32 {
    let mut ipa_client_type: i32 = (134 as i32);
    match ((eth_client_type) as i128) {
        0 | 1 => '__kf_sw_1: {
            if ((dir) == ((0 as u32))) {
                ipa_client_type = (103 as i32);
            } else {
                ipa_client_type = (102 as i32);
            }
            break '__kf_sw_1;
        },
        2 | 3 => '__kf_sw_1: {
            if ((dir) == ((0 as u32))) {
                ipa_client_type = (109 as i32);
            } else {
                ipa_client_type = (108 as i32);
            }
            break '__kf_sw_1;
        },
        4 | 5 => '__kf_sw_1: {
            if ((dir) == ((0 as u32))) {
                ipa_client_type = (49 as i32);
            } else {
                ipa_client_type = (48 as i32);
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013ipa_eth %s:%d invalid client type%d\n\0".as_ptr()) as *const u8), ((b"ipa_eth_get_ipa_client_type_from_eth_type\0".as_ptr()) as *const u8), (1250 as i32), eth_client_type) };
                {
                    if !(ipa3_get_ipc_logbuf()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa_eth %s:%d invalid client type%d\n\0".as_ptr()) as *const u8), ((b"ipa_eth_get_ipa_client_type_from_eth_type\0".as_ptr()) as *const u8), (1250 as i32), eth_client_type);
                    }
                }
                {
                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa_eth %s:%d invalid client type%d\n\0".as_ptr()) as *const u8), ((b"ipa_eth_get_ipa_client_type_from_eth_type\0".as_ptr()) as *const u8), (1250 as i32), eth_client_type);
                    }
                }
            }
        },
    }
    return ((ipa_client_type) as u32);
}

// source line 1256
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_eth_client_exist(mut eth_client_type: u32, mut inst_id: i32) -> bool {
    if !(ipa_eth_ctx).is_null() {
        return ((*((((((((&raw mut (*(ipa_eth_ctx)).client)) as *mut [ipa_eth_per_client_info; 2])).wrapping_offset((eth_client_type) as isize))) as *mut ipa_eth_per_client_info)).wrapping_offset((inst_id) as isize))).existed;
    } else {
        return ((0 as i32)) != 0;
    }
    false
}

