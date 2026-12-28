// ===========================================================================
// LAYER 1: Module Core Logic — rmnet_ctl_ipa
// Source: qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/rmnet_ctl_ipa.c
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
    pub static mut rmnet_ctl_ipa3_ctx: *mut rmnet_ctl_ipa3_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_ctl_ipa3_context);
    pub static mut rmnet_ctl_wakeup_work: delayed_work = unsafe { { let mut __init: delayed_work = core::mem::zeroed();
__init.work.data.counter = (((4503599625273344 as u64)) as i64);
__init.work.entry.next = (((&raw mut ((rmnet_ctl_wakeup_work).work).entry)) as *mut list_head);
__init.work.entry.prev = (((&raw mut ((rmnet_ctl_wakeup_work).work).entry)) as *mut list_head);
__init.work.func = Some(rmnet_ctl_wakeup_ipa);
__init.timer.entry.next = (((((16045481047390946048 as u64)) as *mut core::ffi::c_void)) as *mut hlist_node);
__init.timer.function = Some(delayed_work_timer_fn);
__init.timer.flags = (((2097152 as i32)) as u32);
__init } };
}
use __globals::rmnet_ctl_ipa3_ctx;
use __globals::rmnet_ctl_wakeup_work;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_register_rmnet_ctl_cb: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_register_rmnet_ctl_cb ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_unregister_rmnet_ctl_cb: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_unregister_rmnet_ctl_cb ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_rmnet_ctl_xmit: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_rmnet_ctl_xmit ; .previous");

// source line 80
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_rmnet_ctl_init() -> i32 {
    let mut buff: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    if (!(!(ipa3_ctx).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d ipa3_ctx was not initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_rmnet_ctl_init\0".as_ptr()) as *const u8), (85 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ipa3_ctx was not initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_rmnet_ctl_init\0".as_ptr()) as *const u8), (85 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ipa3_ctx was not initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_rmnet_ctl_init\0".as_ptr()) as *const u8), (85 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((((ipa_get_ep_mapping((((104 as i32)) as u32))) == (((1 as i32)).wrapping_neg()))) || (((ipa_get_ep_mapping((((105 as i32)) as u32))) == (((1 as i32)).wrapping_neg())))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d invalid low lat endpoints\n\0".as_ptr()) as *const u8), ((b"ipa3_rmnet_ctl_init\0".as_ptr()) as *const u8), (92 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid low lat endpoints\n\0".as_ptr()) as *const u8), ((b"ipa3_rmnet_ctl_init\0".as_ptr()) as *const u8), (92 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid low lat endpoints\n\0".as_ptr()) as *const u8), ((b"ipa3_rmnet_ctl_init\0".as_ptr()) as *const u8), (92 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    rmnet_ctl_ipa3_ctx = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((704u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((704u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut rmnet_ctl_ipa3_context);
    if (!(!(rmnet_ctl_ipa3_ctx).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    snprintf((((&raw mut (buff))) as *mut u8), (((32 as i32)) as u64), ((b"rmnet_ctlwq\0".as_ptr()) as *const u8));
    (*(rmnet_ctl_ipa3_ctx)).wq = { { let mut _res: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = alloc_workqueue_noprof((((((&raw mut (buff))) as *mut u8)) as *const u8), (((74 as i32)) as u32), (1 as i32));
    {
    }
} else {
    _res = alloc_workqueue_noprof((((((&raw mut (buff))) as *mut u8)) as *const u8), (((74 as i32)) as u32), (1 as i32));
}
_res } };
    if (!(!((*(rmnet_ctl_ipa3_ctx)).wq).is_null())) {
        kfree(((rmnet_ctl_ipa3_ctx) as *const core::ffi::c_void));
        rmnet_ctl_ipa3_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_ctl_ipa3_context);
        return ((12 as i32)).wrapping_neg();
    }
    memset((((((&raw mut (*(rmnet_ctl_ipa3_ctx)).apps_to_ipa_low_lat_ep_cfg)) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
    memset((((((&raw mut (*(rmnet_ctl_ipa3_ctx)).ipa_to_apps_low_lat_ep_cfg)) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
    skb_queue_head_init((((&raw mut (*(rmnet_ctl_ipa3_ctx)).tx_queue)) as *mut sk_buff_head));
    (*(rmnet_ctl_ipa3_ctx)).state = (0 as u32);
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(rmnet_ctl_ipa3_ctx)).lock)) as *mut mutex), ((b"&rmnet_ctl_ipa3_ctx->lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    {
        spinlock_check((((&raw mut (*(rmnet_ctl_ipa3_ctx)).tx_lock)) as *mut spinlock));
        (*((((&raw mut (*(rmnet_ctl_ipa3_ctx)).tx_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    (*(rmnet_ctl_ipa3_ctx)).pipe_state = (0 as u8);
    return (0 as i32);
}

// source line 122
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_register_rmnet_ctl_cb(mut ipa_rmnet_ctl_ready_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, mut user_data1: *mut core::ffi::c_void, mut ipa_rmnet_ctl_stop_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, mut user_data2: *mut core::ffi::c_void, mut ipa_rmnet_ctl_rx_notify_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void)>, mut user_data3: *mut core::ffi::c_void) -> i32 {
    if (!(!(ipa3_ctx).is_null())) {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rmnet_ctl_ctx haven't initialized\n\0".as_ptr()) as *const u8), ((b"ipa_register_rmnet_ctl_cb\0".as_ptr()) as *const u8), (133 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rmnet_ctl_ctx haven't initialized\n\0".as_ptr()) as *const u8), ((b"ipa_register_rmnet_ctl_cb\0".as_ptr()) as *const u8), (133 as i32));
                    }
                }
            }
        }
        return ((11 as i32)).wrapping_neg();
    }
    if (!((*(ipa3_ctx)).rmnet_ctl_enable)) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d low lat pipes are not supported\0".as_ptr()) as *const u8), ((b"ipa_register_rmnet_ctl_cb\0".as_ptr()) as *const u8), (138 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d low lat pipes are not supported\0".as_ptr()) as *const u8), ((b"ipa_register_rmnet_ctl_cb\0".as_ptr()) as *const u8), (138 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d low lat pipes are not supported\0".as_ptr()) as *const u8), ((b"ipa_register_rmnet_ctl_cb\0".as_ptr()) as *const u8), (138 as i32));
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    if (!(!(rmnet_ctl_ipa3_ctx).is_null())) {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rmnet_ctl_ctx haven't initialized\n\0".as_ptr()) as *const u8), ((b"ipa_register_rmnet_ctl_cb\0".as_ptr()) as *const u8), (143 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rmnet_ctl_ctx haven't initialized\n\0".as_ptr()) as *const u8), ((b"ipa_register_rmnet_ctl_cb\0".as_ptr()) as *const u8), (143 as i32));
                    }
                }
            }
        }
        return ((11 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(rmnet_ctl_ipa3_ctx)).lock)) as *mut mutex));
    if (((((*(rmnet_ctl_ipa3_ctx)).state) != ((0 as u32)))) && ((((*(rmnet_ctl_ipa3_ctx)).state) != ((((2 as i32)) as u32))))) {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rmnet_ctl registered already\n\0".as_ptr()) as *const u8), ((b"ipa_register_rmnet_ctl_cb\0".as_ptr()) as *const u8), (150 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rmnet_ctl registered already\n\0".as_ptr()) as *const u8), ((b"ipa_register_rmnet_ctl_cb\0".as_ptr()) as *const u8), (150 as i32));
                    }
                }
            }
        }
        mutex_unlock((((&raw mut (*(rmnet_ctl_ipa3_ctx)).lock)) as *mut mutex));
        return ((17 as i32)).wrapping_neg();
    }
    ((*(rmnet_ctl_ipa3_ctx)).cb_info).ready_cb = ipa_rmnet_ctl_ready_cb;
    ((*(rmnet_ctl_ipa3_ctx)).cb_info).ready_cb_user_data = user_data1;
    ((*(rmnet_ctl_ipa3_ctx)).cb_info).stop_cb = ipa_rmnet_ctl_stop_cb;
    ((*(rmnet_ctl_ipa3_ctx)).cb_info).stop_cb_user_data = user_data2;
    ((*(rmnet_ctl_ipa3_ctx)).cb_info).rx_notify_cb = ipa_rmnet_ctl_rx_notify_cb;
    ((*(rmnet_ctl_ipa3_ctx)).cb_info).rx_notify_cb_user_data = user_data3;
    if (((*(rmnet_ctl_ipa3_ctx)).state) == ((0 as u32))) {
        (*(rmnet_ctl_ipa3_ctx)).state = (((1 as i32)) as u32);
    } else {
        ((ipa_rmnet_ctl_ready_cb).unwrap_unchecked())(user_data1);
        (*(rmnet_ctl_ipa3_ctx)).state = (((3 as i32)) as u32);
    }
    ipa3_rmnet_ctl_register_pm_client();
    mutex_unlock((((&raw mut (*(rmnet_ctl_ipa3_ctx)).lock)) as *mut mutex));
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rmnet_ctl registered successfually\n\0".as_ptr()) as *const u8), ((b"ipa_register_rmnet_ctl_cb\0".as_ptr()) as *const u8), (168 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rmnet_ctl registered successfually\n\0".as_ptr()) as *const u8), ((b"ipa_register_rmnet_ctl_cb\0".as_ptr()) as *const u8), (168 as i32));
                }
            }
        }
    }
    return (0 as i32);
}

// source line 173
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_unregister_rmnet_ctl_cb() -> i32 {
    if (!(!(ipa3_ctx).is_null())) {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d IPA driver haven't initialized\n\0".as_ptr()) as *const u8), ((b"ipa_unregister_rmnet_ctl_cb\0".as_ptr()) as *const u8), (177 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d IPA driver haven't initialized\n\0".as_ptr()) as *const u8), ((b"ipa_unregister_rmnet_ctl_cb\0".as_ptr()) as *const u8), (177 as i32));
                    }
                }
            }
        }
        return ((11 as i32)).wrapping_neg();
    }
    if (!((*(ipa3_ctx)).rmnet_ctl_enable)) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d low lat pipe is disabled\0".as_ptr()) as *const u8), ((b"ipa_unregister_rmnet_ctl_cb\0".as_ptr()) as *const u8), (182 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d low lat pipe is disabled\0".as_ptr()) as *const u8), ((b"ipa_unregister_rmnet_ctl_cb\0".as_ptr()) as *const u8), (182 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d low lat pipe is disabled\0".as_ptr()) as *const u8), ((b"ipa_unregister_rmnet_ctl_cb\0".as_ptr()) as *const u8), (182 as i32));
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    if (!(!(rmnet_ctl_ipa3_ctx).is_null())) {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rmnet_ctl_ctx haven't initialized\n\0".as_ptr()) as *const u8), ((b"ipa_unregister_rmnet_ctl_cb\0".as_ptr()) as *const u8), (187 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rmnet_ctl_ctx haven't initialized\n\0".as_ptr()) as *const u8), ((b"ipa_unregister_rmnet_ctl_cb\0".as_ptr()) as *const u8), (187 as i32));
                    }
                }
            }
        }
        return ((11 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(rmnet_ctl_ipa3_ctx)).lock)) as *mut mutex));
    if (((((*(rmnet_ctl_ipa3_ctx)).state) != ((((1 as i32)) as u32)))) && ((((*(rmnet_ctl_ipa3_ctx)).state) != ((((3 as i32)) as u32))))) {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rmnet_ctl unregistered already\n\0".as_ptr()) as *const u8), ((b"ipa_unregister_rmnet_ctl_cb\0".as_ptr()) as *const u8), (194 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rmnet_ctl unregistered already\n\0".as_ptr()) as *const u8), ((b"ipa_unregister_rmnet_ctl_cb\0".as_ptr()) as *const u8), (194 as i32));
                    }
                }
            }
        }
        mutex_unlock((((&raw mut (*(rmnet_ctl_ipa3_ctx)).lock)) as *mut mutex));
        return (0 as i32);
    }
    ((*(rmnet_ctl_ipa3_ctx)).cb_info).ready_cb = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void)>::None);
    ((*(rmnet_ctl_ipa3_ctx)).cb_info).ready_cb_user_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    ((*(rmnet_ctl_ipa3_ctx)).cb_info).stop_cb = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void)>::None);
    ((*(rmnet_ctl_ipa3_ctx)).cb_info).stop_cb_user_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    ((*(rmnet_ctl_ipa3_ctx)).cb_info).rx_notify_cb = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void)>::None);
    ((*(rmnet_ctl_ipa3_ctx)).cb_info).rx_notify_cb_user_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (((*(rmnet_ctl_ipa3_ctx)).state) == ((((1 as i32)) as u32))) {
        (*(rmnet_ctl_ipa3_ctx)).state = (0 as u32);
    } else {
        (*(rmnet_ctl_ipa3_ctx)).state = (((2 as i32)) as u32);
    }
    ipa3_rmnet_ctl_deregister_pm_client();
    mutex_unlock((((&raw mut (*(rmnet_ctl_ipa3_ctx)).lock)) as *mut mutex));
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rmnet_ctl unregistered successfually\n\0".as_ptr()) as *const u8), ((b"ipa_unregister_rmnet_ctl_cb\0".as_ptr()) as *const u8), (212 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rmnet_ctl unregistered successfually\n\0".as_ptr()) as *const u8), ((b"ipa_unregister_rmnet_ctl_cb\0".as_ptr()) as *const u8), (212 as i32));
                }
            }
        }
    }
    return (0 as i32);
}

// source line 217
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_setup_apps_low_lat_cons_pipe(mut rmnet_config: bool, mut ingress_param: *mut rmnet_ingress_param) -> i32 {
    let mut ipa_low_lat_ep_cfg: *mut ipa_sys_connect_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_sys_connect_params);
    let mut ret: i32 = (0 as i32);
    let mut ep_idx: i32 = 0 as i32;
    if (!((*(ipa3_ctx)).rmnet_ctl_enable)) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d low lat pipe is disabled\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_low_lat_cons_pipe\0".as_ptr()) as *const u8), (225 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d low lat pipe is disabled\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_low_lat_cons_pipe\0".as_ptr()) as *const u8), (225 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d low lat pipe is disabled\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_low_lat_cons_pipe\0".as_ptr()) as *const u8), (225 as i32));
                    }
                }
            }
        }
        return (0 as i32);
    }
    ep_idx = ipa_get_ep_mapping((((105 as i32)) as u32));
    if ((ep_idx) == (((1 as i32)).wrapping_neg())) {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Low lat datapath not supported\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_low_lat_cons_pipe\0".as_ptr()) as *const u8), (231 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Low lat datapath not supported\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_low_lat_cons_pipe\0".as_ptr()) as *const u8), (231 as i32));
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    if (((((*(rmnet_ctl_ipa3_ctx)).state) != ((0 as u32)))) && ((((*(rmnet_ctl_ipa3_ctx)).state) != ((((1 as i32)) as u32))))) {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rmnet_ctl in bad state %d\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_low_lat_cons_pipe\0".as_ptr()) as *const u8), (237 as i32), (*(rmnet_ctl_ipa3_ctx)).state);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rmnet_ctl in bad state %d\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_low_lat_cons_pipe\0".as_ptr()) as *const u8), (237 as i32), (*(rmnet_ctl_ipa3_ctx)).state);
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    ipa_low_lat_ep_cfg = (((&raw mut (*(rmnet_ctl_ipa3_ctx)).ipa_to_apps_low_lat_ep_cfg)) as *mut ipa_sys_connect_params);
    (((*(ipa_low_lat_ep_cfg)).ipa_ep_cfg).aggr).aggr_en = (0 as u32);
    if (((((rmnet_config) as i32)) != 0) && (!(ingress_param).is_null())) {
        if ((*(ingress_param)).cs_offload_en) != 0 {
            (((*(ipa_low_lat_ep_cfg)).ipa_ep_cfg).cfg).cs_offload_en = (((1 as i32)) as u32);
        } else {
            (((*(ipa_low_lat_ep_cfg)).ipa_ep_cfg).cfg).cs_offload_en = (0 as u32);
        }
        (*(ipa_low_lat_ep_cfg)).ext_ioctl_v2 = ((1 as i32)) != 0;
        (*(ipa_low_lat_ep_cfg)).int_modt = (*(ingress_param)).int_modt;
        (*(ipa_low_lat_ep_cfg)).int_modc = (*(ingress_param)).int_modc;
        (*(ipa_low_lat_ep_cfg)).buff_size = (*(ingress_param)).buff_size;
        (((*(ipa_low_lat_ep_cfg)).ipa_ep_cfg).aggr).aggr_byte_limit = (*(ingress_param)).agg_byte_limit;
        (((*(ipa_low_lat_ep_cfg)).ipa_ep_cfg).aggr).aggr_pkt_limit = (*(ingress_param)).agg_pkt_limit;
        (((*(ipa_low_lat_ep_cfg)).ipa_ep_cfg).aggr).aggr_time_limit = (*(ingress_param)).agg_time_limit;
    } else {
        (*(ipa_low_lat_ep_cfg)).ext_ioctl_v2 = ((0 as i32)) != 0;
        (((*(ipa_low_lat_ep_cfg)).ipa_ep_cfg).cfg).cs_offload_en = (((1 as i32)) as u32);
        (((*(ipa_low_lat_ep_cfg)).ipa_ep_cfg).aggr).aggr_byte_limit = (0 as u32);
        (((*(ipa_low_lat_ep_cfg)).ipa_ep_cfg).aggr).aggr_pkt_limit = (0 as u32);
    }
    (((*(ipa_low_lat_ep_cfg)).ipa_ep_cfg).hdr).hdr_len = (((8 as i32)) as u32);
    (((*(ipa_low_lat_ep_cfg)).ipa_ep_cfg).hdr).hdr_ofst_metadata_valid = (((1 as i32)) as u32);
    (((*(ipa_low_lat_ep_cfg)).ipa_ep_cfg).hdr).hdr_ofst_metadata = (((1 as i32)) as u32);
    (((*(ipa_low_lat_ep_cfg)).ipa_ep_cfg).hdr).hdr_ofst_pkt_size_valid = (((1 as i32)) as u32);
    (((*(ipa_low_lat_ep_cfg)).ipa_ep_cfg).hdr).hdr_ofst_pkt_size = (((2 as i32)) as u32);
    (((*(ipa_low_lat_ep_cfg)).ipa_ep_cfg).hdr_ext).hdr_total_len_or_pad_valid = ((1 as i32)) != 0;
    (((*(ipa_low_lat_ep_cfg)).ipa_ep_cfg).hdr_ext).hdr_total_len_or_pad = (0 as u32);
    (((*(ipa_low_lat_ep_cfg)).ipa_ep_cfg).hdr_ext).hdr_payload_len_inc_padding = ((1 as i32)) != 0;
    (((*(ipa_low_lat_ep_cfg)).ipa_ep_cfg).hdr_ext).hdr_total_len_or_pad_offset = (0 as u32);
    (((*(ipa_low_lat_ep_cfg)).ipa_ep_cfg).hdr_ext).hdr_little_endian = ((0 as i32)) != 0;
    (((*(ipa_low_lat_ep_cfg)).ipa_ep_cfg).metadata_mask).metadata_mask = (4278190080 as u32);
    (*(ipa_low_lat_ep_cfg)).client = (((105 as i32)) as u32);
    (*(ipa_low_lat_ep_cfg)).notify = Some(apps_rmnet_ctl_receive_notify);
    (*(ipa_low_lat_ep_cfg)).r#priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (*(ipa_low_lat_ep_cfg)).desc_fifo_sz = (((2048 as i32)) as u32);
    ret = ipa_setup_sys_pipe((((&raw mut (*(rmnet_ctl_ipa3_ctx)).ipa_to_apps_low_lat_ep_cfg)) as *mut ipa_sys_connect_params), (((&raw mut (*(rmnet_ctl_ipa3_ctx)).ipa3_to_apps_low_lat_hdl)) as *mut u32));
    if (ret) != 0 {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Low lat pipe setup fails\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_low_lat_cons_pipe\0".as_ptr()) as *const u8), (306 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Low lat pipe setup fails\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_low_lat_cons_pipe\0".as_ptr()) as *const u8), (306 as i32));
                    }
                }
            }
        }
        return ret;
    }
    { let __lp = ((&raw mut (*(rmnet_ctl_ipa3_ctx)).pipe_state)) as *mut u8; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u8))); *__lp = __nv; __nv };
    if (((*(rmnet_ctl_ipa3_ctx)).cb_info).ready_cb).is_some() {
        ((((*(rmnet_ctl_ipa3_ctx)).cb_info).ready_cb).unwrap_unchecked())(((*(rmnet_ctl_ipa3_ctx)).cb_info).ready_cb_user_data);
    }
    mutex_lock((((&raw mut (*(rmnet_ctl_ipa3_ctx)).lock)) as *mut mutex));
    if (((*(rmnet_ctl_ipa3_ctx)).state) == ((0 as u32))) {
        (*(rmnet_ctl_ipa3_ctx)).state = (((2 as i32)) as u32);
    } else {
        (*(rmnet_ctl_ipa3_ctx)).state = (((3 as i32)) as u32);
    }
    mutex_unlock((((&raw mut (*(rmnet_ctl_ipa3_ctx)).lock)) as *mut mutex));
    return (0 as i32);
}

// source line 331
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_setup_apps_low_lat_prod_pipe(mut rmnet_config: bool, mut egress_param: *mut rmnet_egress_param) -> i32 {
    let mut ipa_low_lat_ep_cfg: *mut ipa_sys_connect_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_sys_connect_params);
    let mut ret: i32 = (0 as i32);
    let mut ep_idx: i32 = 0 as i32;
    if (!((*(ipa3_ctx)).rmnet_ctl_enable)) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d Low lat pipe is disabled\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_low_lat_prod_pipe\0".as_ptr()) as *const u8), (339 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Low lat pipe is disabled\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_low_lat_prod_pipe\0".as_ptr()) as *const u8), (339 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Low lat pipe is disabled\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_low_lat_prod_pipe\0".as_ptr()) as *const u8), (339 as i32));
                    }
                }
            }
        }
        return (0 as i32);
    }
    ep_idx = ipa_get_ep_mapping((((104 as i32)) as u32));
    if ((ep_idx) == (((1 as i32)).wrapping_neg())) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d low lat pipe not supported\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_low_lat_prod_pipe\0".as_ptr()) as *const u8), (345 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d low lat pipe not supported\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_low_lat_prod_pipe\0".as_ptr()) as *const u8), (345 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d low lat pipe not supported\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_low_lat_prod_pipe\0".as_ptr()) as *const u8), (345 as i32));
                    }
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    ipa_low_lat_ep_cfg = (((&raw mut (*(rmnet_ctl_ipa3_ctx)).apps_to_ipa_low_lat_ep_cfg)) as *mut ipa_sys_connect_params);
    if (((((rmnet_config) as i32)) != 0) && (!(egress_param).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d Configuring low lat prod with rmnet config\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_low_lat_prod_pipe\0".as_ptr()) as *const u8), (352 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Configuring low lat prod with rmnet config\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_low_lat_prod_pipe\0".as_ptr()) as *const u8), (352 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Configuring low lat prod with rmnet config\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_low_lat_prod_pipe\0".as_ptr()) as *const u8), (352 as i32));
                    }
                }
            }
        }
        (*(ipa_low_lat_ep_cfg)).ext_ioctl_v2 = ((1 as i32)) != 0;
        (*(ipa_low_lat_ep_cfg)).int_modt = (*(egress_param)).int_modt;
        (*(ipa_low_lat_ep_cfg)).int_modc = (*(egress_param)).int_modc;
        if ((*(egress_param)).cs_offload_en) != 0 {
            (((*(ipa_low_lat_ep_cfg)).ipa_ep_cfg).hdr).hdr_len = (((8 as i32)) as u32);
            (((*(ipa_low_lat_ep_cfg)).ipa_ep_cfg).cfg).cs_offload_en = (((1 as i32)) as u32);
            (((*(ipa_low_lat_ep_cfg)).ipa_ep_cfg).cfg).cs_metadata_hdr_offset = (((1 as i32)) as u8);
            (((*(ipa_low_lat_ep_cfg)).ipa_ep_cfg).hdr).hdr_ofst_metadata_valid = (((1 as i32)) as u32);
            (((*(ipa_low_lat_ep_cfg)).ipa_ep_cfg).hdr).hdr_ofst_metadata = (0 as u32);
        } else {
            (((*(ipa_low_lat_ep_cfg)).ipa_ep_cfg).cfg).cs_offload_en = (0 as u32);
        }
        if (!(((*(egress_param)).aggr_en) != 0)) {
            (((*(ipa_low_lat_ep_cfg)).ipa_ep_cfg).aggr).aggr_en = (0 as u32);
        }
    } else {
        {
            { {
}
_printk(((b"\x013ipa %s:%d Configuring low lat prod without rmnet config\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_low_lat_prod_pipe\0".as_ptr()) as *const u8), (377 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Configuring low lat prod without rmnet config\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_low_lat_prod_pipe\0".as_ptr()) as *const u8), (377 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Configuring low lat prod without rmnet config\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_low_lat_prod_pipe\0".as_ptr()) as *const u8), (377 as i32));
                    }
                }
            }
        }
        (*(ipa_low_lat_ep_cfg)).ext_ioctl_v2 = ((0 as i32)) != 0;
        (((*(ipa_low_lat_ep_cfg)).ipa_ep_cfg).hdr).hdr_len = (((8 as i32)) as u32);
        (((*(ipa_low_lat_ep_cfg)).ipa_ep_cfg).cfg).cs_offload_en = (((1 as i32)) as u32);
        (((*(ipa_low_lat_ep_cfg)).ipa_ep_cfg).aggr).aggr_en = (0 as u32);
        (((*(ipa_low_lat_ep_cfg)).ipa_ep_cfg).cfg).cs_metadata_hdr_offset = (((1 as i32)) as u8);
        (((*(ipa_low_lat_ep_cfg)).ipa_ep_cfg).hdr).hdr_ofst_metadata_valid = (((1 as i32)) as u32);
        (((*(ipa_low_lat_ep_cfg)).ipa_ep_cfg).hdr).hdr_ofst_metadata = (0 as u32);
    }
    (((*(ipa_low_lat_ep_cfg)).ipa_ep_cfg).mode).dst = (((53 as i32)) as u32);
    (((*(ipa_low_lat_ep_cfg)).ipa_ep_cfg).mode).mode = (((3 as i32)) as u32);
    (*(ipa_low_lat_ep_cfg)).client = (((104 as i32)) as u32);
    (*(ipa_low_lat_ep_cfg)).notify = Some(apps_rmnet_ctl_tx_complete_notify);
    (*(ipa_low_lat_ep_cfg)).desc_fifo_sz = (((8192 as i32)) as u32);
    (*(ipa_low_lat_ep_cfg)).r#priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    ret = ipa_setup_sys_pipe(ipa_low_lat_ep_cfg, (((&raw mut (*(rmnet_ctl_ipa3_ctx)).apps_to_ipa3_low_lat_hdl)) as *mut u32));
    if (ret) != 0 {
        {
            { {
}
_printk(((b"\x013ipa %s:%d failed to config apps low lat prod pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_low_lat_prod_pipe\0".as_ptr()) as *const u8), (406 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to config apps low lat prod pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_low_lat_prod_pipe\0".as_ptr()) as *const u8), (406 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to config apps low lat prod pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_low_lat_prod_pipe\0".as_ptr()) as *const u8), (406 as i32));
                    }
                }
            }
        }
        return ret;
    }
    { let __lp = ((&raw mut (*(rmnet_ctl_ipa3_ctx)).pipe_state)) as *mut u8; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u8))); *__lp = __nv; __nv };
    return (0 as i32);
}

// source line 413
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_teardown_apps_low_lat_pipes() -> i32 {
    let mut ret: i32 = (0 as i32);
    if (((((((*(rmnet_ctl_ipa3_ctx)).state) != ((((2 as i32)) as u32)))) && ((((*(rmnet_ctl_ipa3_ctx)).state) != ((((3 as i32)) as u32)))))) && ((((((*(rmnet_ctl_ipa3_ctx)).pipe_state) as i32)) == ((0 as i32))))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d rmnet_ctl in bad state %d\n\0".as_ptr()) as *const u8), ((b"ipa3_teardown_apps_low_lat_pipes\0".as_ptr()) as *const u8), (421 as i32), (*(rmnet_ctl_ipa3_ctx)).state) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rmnet_ctl in bad state %d\n\0".as_ptr()) as *const u8), ((b"ipa3_teardown_apps_low_lat_pipes\0".as_ptr()) as *const u8), (421 as i32), (*(rmnet_ctl_ipa3_ctx)).state);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rmnet_ctl in bad state %d\n\0".as_ptr()) as *const u8), ((b"ipa3_teardown_apps_low_lat_pipes\0".as_ptr()) as *const u8), (421 as i32), (*(rmnet_ctl_ipa3_ctx)).state);
                    }
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    if (((((((*(rmnet_ctl_ipa3_ctx)).pipe_state) as i32)) == ((2 as i32)))) || ((((*(rmnet_ctl_ipa3_ctx)).state) == ((((3 as i32)) as u32))))) {
        if (((*(rmnet_ctl_ipa3_ctx)).cb_info).stop_cb).is_some() {
            ((((*(rmnet_ctl_ipa3_ctx)).cb_info).stop_cb).unwrap_unchecked())(((*(rmnet_ctl_ipa3_ctx)).cb_info).stop_cb_user_data);
        } else {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Invalid stop_cb\n\0".as_ptr()) as *const u8), ((b"ipa3_teardown_apps_low_lat_pipes\0".as_ptr()) as *const u8), (430 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Invalid stop_cb\n\0".as_ptr()) as *const u8), ((b"ipa3_teardown_apps_low_lat_pipes\0".as_ptr()) as *const u8), (430 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Invalid stop_cb\n\0".as_ptr()) as *const u8), ((b"ipa3_teardown_apps_low_lat_pipes\0".as_ptr()) as *const u8), (430 as i32));
                        }
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        if (((*(rmnet_ctl_ipa3_ctx)).state) == ((((2 as i32)) as u32))) {
            (*(rmnet_ctl_ipa3_ctx)).state = (0 as u32);
        } else {
            (*(rmnet_ctl_ipa3_ctx)).state = (((1 as i32)) as u32);
        }
    }
    if ((((((*(rmnet_ctl_ipa3_ctx)).pipe_state) as i32)) & ((2 as i32)))) != 0 {
        ret = ipa_teardown_sys_pipe((*(rmnet_ctl_ipa3_ctx)).ipa3_to_apps_low_lat_hdl);
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Failed to teardown APPS->IPA low lat pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_teardown_apps_low_lat_pipes\0".as_ptr()) as *const u8), (442 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed to teardown APPS->IPA low lat pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_teardown_apps_low_lat_pipes\0".as_ptr()) as *const u8), (442 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed to teardown APPS->IPA low lat pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_teardown_apps_low_lat_pipes\0".as_ptr()) as *const u8), (442 as i32));
                        }
                    }
                }
            }
            return ret;
        }
        (*(rmnet_ctl_ipa3_ctx)).ipa3_to_apps_low_lat_hdl = ((((1 as i32)).wrapping_neg()) as u32);
        { let __lp = ((&raw mut (*(rmnet_ctl_ipa3_ctx)).pipe_state)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((2 as i32)))) as u8))); *__lp = __nv; __nv };
    }
    if ((((((*(rmnet_ctl_ipa3_ctx)).pipe_state) as i32)) & ((1 as i32)))) != 0 {
        ret = ipa_teardown_sys_pipe((*(rmnet_ctl_ipa3_ctx)).apps_to_ipa3_low_lat_hdl);
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Failed to teardown APPS->IPA low lat pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_teardown_apps_low_lat_pipes\0".as_ptr()) as *const u8), (453 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed to teardown APPS->IPA low lat pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_teardown_apps_low_lat_pipes\0".as_ptr()) as *const u8), (453 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed to teardown APPS->IPA low lat pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_teardown_apps_low_lat_pipes\0".as_ptr()) as *const u8), (453 as i32));
                        }
                    }
                }
            }
            return ret;
        }
        (*(rmnet_ctl_ipa3_ctx)).apps_to_ipa3_low_lat_hdl = ((((1 as i32)).wrapping_neg()) as u32);
        { let __lp = ((&raw mut (*(rmnet_ctl_ipa3_ctx)).pipe_state)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((1 as i32)))) as u8))); *__lp = __nv; __nv };
    }
    return ret;
}

// source line 462
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_rmnet_ctl_xmit(mut skb: *mut sk_buff) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut len: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    '__lbl_out: {
        if (!((*(ipa3_ctx)).rmnet_ctl_enable)) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d low lat pipe not supported\n\0".as_ptr()) as *const u8), ((b"ipa_rmnet_ctl_xmit\0".as_ptr()) as *const u8), (469 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d low lat pipe not supported\n\0".as_ptr()) as *const u8), ((b"ipa_rmnet_ctl_xmit\0".as_ptr()) as *const u8), (469 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d low lat pipe not supported\n\0".as_ptr()) as *const u8), ((b"ipa_rmnet_ctl_xmit\0".as_ptr()) as *const u8), (469 as i32));
                        }
                    }
                }
            }
            kfree_skb(skb);
            return (0 as i32);
        }
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(rmnet_ctl_ipa3_ctx)).tx_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        if ((skb_queue_len((((((&raw mut (*(rmnet_ctl_ipa3_ctx)).tx_queue)) as *mut sk_buff_head)) as *const sk_buff_head))) >= ((((512 as i32)) as u32))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d rmnet_ctl tx queue full\n\0".as_ptr()) as *const u8), ((b"ipa_rmnet_ctl_xmit\0".as_ptr()) as *const u8), (478 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rmnet_ctl tx queue full\n\0".as_ptr()) as *const u8), ((b"ipa_rmnet_ctl_xmit\0".as_ptr()) as *const u8), (478 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rmnet_ctl tx queue full\n\0".as_ptr()) as *const u8), ((b"ipa_rmnet_ctl_xmit\0".as_ptr()) as *const u8), (478 as i32));
                        }
                    }
                }
            }
            { let __lp = ((&raw mut ((*(rmnet_ctl_ipa3_ctx)).stats).tx_pkt_dropped)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            { let __lp = ((&raw mut ((*(rmnet_ctl_ipa3_ctx)).stats).tx_byte_dropped)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(skb)).len) as u64)); *__lp = __nv; __nv };
            spin_unlock_irqrestore((((&raw mut (*(rmnet_ctl_ipa3_ctx)).tx_lock)) as *mut spinlock), flags);
            kfree_skb(skb);
            return ((11 as i32)).wrapping_neg();
        }
        if (((*(rmnet_ctl_ipa3_ctx)).state) != ((((3 as i32)) as u32))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d bad rmnet_ctl state %d\n\0".as_ptr()) as *const u8), ((b"ipa_rmnet_ctl_xmit\0".as_ptr()) as *const u8), (490 as i32), (*(rmnet_ctl_ipa3_ctx)).state) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad rmnet_ctl state %d\n\0".as_ptr()) as *const u8), ((b"ipa_rmnet_ctl_xmit\0".as_ptr()) as *const u8), (490 as i32), (*(rmnet_ctl_ipa3_ctx)).state);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad rmnet_ctl state %d\n\0".as_ptr()) as *const u8), ((b"ipa_rmnet_ctl_xmit\0".as_ptr()) as *const u8), (490 as i32), (*(rmnet_ctl_ipa3_ctx)).state);
                        }
                    }
                }
            }
            { let __lp = ((&raw mut ((*(rmnet_ctl_ipa3_ctx)).stats).tx_pkt_dropped)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            { let __lp = ((&raw mut ((*(rmnet_ctl_ipa3_ctx)).stats).tx_byte_dropped)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(skb)).len) as u64)); *__lp = __nv; __nv };
            spin_unlock_irqrestore((((&raw mut (*(rmnet_ctl_ipa3_ctx)).tx_lock)) as *mut spinlock), flags);
            kfree_skb(skb);
            return (0 as i32);
        }
        if ((skb_queue_len((((((&raw mut (*(rmnet_ctl_ipa3_ctx)).tx_queue)) as *mut sk_buff_head)) as *const sk_buff_head))) != ((0 as u32))) {
            skb_queue_tail((((&raw mut (*(rmnet_ctl_ipa3_ctx)).tx_queue)) as *mut sk_buff_head), skb);
            spin_unlock_irqrestore((((&raw mut (*(rmnet_ctl_ipa3_ctx)).tx_lock)) as *mut spinlock), flags);
            return (0 as i32);
        }
        if (atomic_read((((((&raw mut (*(ipa3_ctx)).is_suspend_mode_enabled)) as *mut atomic_t)) as *const atomic_t))) != 0 {
            { {
}
_printk(((b"\x013ipa %s:%d User %s sent data in suspend mode.\n\0".as_ptr()) as *const u8), ((b"ipa_rmnet_ctl_xmit\0".as_ptr()) as *const u8), (509 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d User %s sent data in suspend mode.\n\0".as_ptr()) as *const u8), ((b"ipa_rmnet_ctl_xmit\0".as_ptr()) as *const u8), (509 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d User %s sent data in suspend mode.\n\0".as_ptr()) as *const u8), ((b"ipa_rmnet_ctl_xmit\0".as_ptr()) as *const u8), (509 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8));
                    }
                }
            }
        }
        ret = ipa_pm_activate((*(rmnet_ctl_ipa3_ctx)).rmnet_ctl_pm_hdl);
        if ((ret) == (((115 as i32)).wrapping_neg())) {
            skb_queue_tail((((&raw mut (*(rmnet_ctl_ipa3_ctx)).tx_queue)) as *mut sk_buff_head), skb);
            queue_delayed_work((*(rmnet_ctl_ipa3_ctx)).wq, (((&raw mut (rmnet_ctl_wakeup_work))) as *mut delayed_work), (0 as u64));
            spin_unlock_irqrestore((((&raw mut (*(rmnet_ctl_ipa3_ctx)).tx_lock)) as *mut spinlock), flags);
            return (0 as i32);
        } else {
            if (ret) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d [%s] fatal: ipa pm activate failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_rmnet_ctl_xmit\0".as_ptr()) as *const u8), (526 as i32), ((b"ipa_rmnet_ctl_xmit\0".as_ptr()) as *const u8), ret) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d [%s] fatal: ipa pm activate failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_rmnet_ctl_xmit\0".as_ptr()) as *const u8), (526 as i32), ((b"ipa_rmnet_ctl_xmit\0".as_ptr()) as *const u8), ret);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d [%s] fatal: ipa pm activate failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_rmnet_ctl_xmit\0".as_ptr()) as *const u8), (526 as i32), ((b"ipa_rmnet_ctl_xmit\0".as_ptr()) as *const u8), ret);
                            }
                        }
                    }
                }
                { let __lp = ((&raw mut ((*(rmnet_ctl_ipa3_ctx)).stats).tx_pkt_dropped)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                { let __lp = ((&raw mut ((*(rmnet_ctl_ipa3_ctx)).stats).tx_byte_dropped)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(skb)).len) as u64)); *__lp = __nv; __nv };
                spin_unlock_irqrestore((((&raw mut (*(rmnet_ctl_ipa3_ctx)).tx_lock)) as *mut spinlock), flags);
                kfree_skb(skb);
                return (0 as i32);
            }
        }
        spin_unlock_irqrestore((((&raw mut (*(rmnet_ctl_ipa3_ctx)).tx_lock)) as *mut spinlock), flags);
        len = (((*(skb)).len) as i32);
        ret = ipa_tx_dp((((104 as i32)) as u32), skb, (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_tx_meta));
        if (ret) != 0 {
            if ((ret) == (((32 as i32)).wrapping_neg())) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d Low lat fatal: pipe is not valid\n\0".as_ptr()) as *const u8), ((b"ipa_rmnet_ctl_xmit\0".as_ptr()) as *const u8), (545 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Low lat fatal: pipe is not valid\n\0".as_ptr()) as *const u8), ((b"ipa_rmnet_ctl_xmit\0".as_ptr()) as *const u8), (545 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Low lat fatal: pipe is not valid\n\0".as_ptr()) as *const u8), ((b"ipa_rmnet_ctl_xmit\0".as_ptr()) as *const u8), (545 as i32));
                            }
                        }
                    }
                }
                {
                    {
                        (1 as i32);
                        flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(rmnet_ctl_ipa3_ctx)).tx_lock)) as *mut spinlock)));
                    }
                    {
                    }
                    {
                    }
                }
                { let __lp = ((&raw mut ((*(rmnet_ctl_ipa3_ctx)).stats).tx_pkt_dropped)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                { let __lp = ((&raw mut ((*(rmnet_ctl_ipa3_ctx)).stats).tx_byte_dropped)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(skb)).len) as u64)); *__lp = __nv; __nv };
                spin_unlock_irqrestore((((&raw mut (*(rmnet_ctl_ipa3_ctx)).tx_lock)) as *mut spinlock), flags);
                kfree_skb(skb);
                return (0 as i32);
            }
            {
                {
                    (1 as i32);
                    flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(rmnet_ctl_ipa3_ctx)).tx_lock)) as *mut spinlock)));
                }
                {
                }
                {
                }
            }
            skb_queue_head((((&raw mut (*(rmnet_ctl_ipa3_ctx)).tx_queue)) as *mut sk_buff_head), skb);
            ret = (0 as i32);
            break '__lbl_out;
        }
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(rmnet_ctl_ipa3_ctx)).tx_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        atomic_inc((((&raw mut ((*(rmnet_ctl_ipa3_ctx)).stats).outstanding_pkts)) as *mut atomic_t));
        { let __lp = ((&raw mut ((*(rmnet_ctl_ipa3_ctx)).stats).tx_pkt_sent)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        { let __lp = ((&raw mut ((*(rmnet_ctl_ipa3_ctx)).stats).tx_byte_sent)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as u64)); *__lp = __nv; __nv };
        ret = (0 as i32);
    } // label: out
    if ((atomic_read((((((&raw mut ((*(rmnet_ctl_ipa3_ctx)).stats).outstanding_pkts)) as *mut atomic_t)) as *const atomic_t))) == ((0 as i32))) {
        ipa_pm_deferred_deactivate((*(rmnet_ctl_ipa3_ctx)).rmnet_ctl_pm_hdl);
    }
    spin_unlock_irqrestore((((&raw mut (*(rmnet_ctl_ipa3_ctx)).tx_lock)) as *mut spinlock), flags);
    return ret;
    0 as i32
}

// source line 578
unsafe extern "C" fn rmnet_ctl_wakeup_ipa(mut work: *mut work_struct) {
    let mut ret: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut len: i32 = 0 as i32;
    '__lbl_out: {
        '__lbl_delayed_work: {
            len = (0 as i32);
            ret = ipa_pm_activate_sync((*(rmnet_ctl_ipa3_ctx)).rmnet_ctl_pm_hdl);
            if (ret) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d [%s] fatal: ipa pm activate failed %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ctl_wakeup_ipa\0".as_ptr()) as *const u8), (589 as i32), ((b"rmnet_ctl_wakeup_ipa\0".as_ptr()) as *const u8), ret) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d [%s] fatal: ipa pm activate failed %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ctl_wakeup_ipa\0".as_ptr()) as *const u8), (589 as i32), ((b"rmnet_ctl_wakeup_ipa\0".as_ptr()) as *const u8), ret);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d [%s] fatal: ipa pm activate failed %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ctl_wakeup_ipa\0".as_ptr()) as *const u8), (589 as i32), ((b"rmnet_ctl_wakeup_ipa\0".as_ptr()) as *const u8), ret);
                            }
                        }
                    }
                }
                queue_delayed_work((*(rmnet_ctl_ipa3_ctx)).wq, (((&raw mut (rmnet_ctl_wakeup_work))) as *mut delayed_work), msecs_to_jiffies((((1 as i32)) as u32)));
                return;
            }
            {
                {
                    (1 as i32);
                    flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(rmnet_ctl_ipa3_ctx)).tx_lock)) as *mut spinlock)));
                }
                {
                }
                {
                }
            }
            '__kf_loop_1: while ((skb_queue_len((((((&raw mut (*(rmnet_ctl_ipa3_ctx)).tx_queue)) as *mut sk_buff_head)) as *const sk_buff_head))) > ((0 as u32))) {
                skb = skb_dequeue((((&raw mut (*(rmnet_ctl_ipa3_ctx)).tx_queue)) as *mut sk_buff_head));
                if ((skb) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff))) {
                    continue '__kf_loop_1;
                }
                len = (((*(skb)).len) as i32);
                spin_unlock_irqrestore((((&raw mut (*(rmnet_ctl_ipa3_ctx)).tx_lock)) as *mut spinlock), flags);
                ret = ipa_tx_dp((((104 as i32)) as u32), skb, (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_tx_meta));
                if (ret) != 0 {
                    if ((ret) == (((32 as i32)).wrapping_neg())) {
                        {
                            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"rmnet_ctl_wakeup_ipa\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Low lat fatal: pipe is not valid\n\0".as_ptr()) as *const u8), ((b"rmnet_ctl_wakeup_ipa\0".as_ptr()) as *const u8), (612 as i32)) };
}
 };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Low lat fatal: pipe is not valid\n\0".as_ptr()) as *const u8), ((b"rmnet_ctl_wakeup_ipa\0".as_ptr()) as *const u8), (612 as i32));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Low lat fatal: pipe is not valid\n\0".as_ptr()) as *const u8), ((b"rmnet_ctl_wakeup_ipa\0".as_ptr()) as *const u8), (612 as i32));
                                    }
                                }
                            }
                        }
                        {
                            {
                                (1 as i32);
                                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(rmnet_ctl_ipa3_ctx)).tx_lock)) as *mut spinlock)));
                            }
                            {
                            }
                            {
                            }
                        }
                        { let __lp = ((&raw mut ((*(rmnet_ctl_ipa3_ctx)).stats).tx_pkt_dropped)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        { let __lp = ((&raw mut ((*(rmnet_ctl_ipa3_ctx)).stats).tx_byte_dropped)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(skb)).len) as u64)); *__lp = __nv; __nv };
                        kfree_skb(skb);
                        continue '__kf_loop_1;
                    }
                    {
                        {
                            (1 as i32);
                            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(rmnet_ctl_ipa3_ctx)).tx_lock)) as *mut spinlock)));
                        }
                        {
                        }
                        {
                        }
                    }
                    skb_queue_head((((&raw mut (*(rmnet_ctl_ipa3_ctx)).tx_queue)) as *mut sk_buff_head), skb);
                    spin_unlock_irqrestore((((&raw mut (*(rmnet_ctl_ipa3_ctx)).tx_lock)) as *mut spinlock), flags);
                    break '__lbl_delayed_work;
                }
                atomic_inc((((&raw mut ((*(rmnet_ctl_ipa3_ctx)).stats).outstanding_pkts)) as *mut atomic_t));
                {
                    {
                        (1 as i32);
                        flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(rmnet_ctl_ipa3_ctx)).tx_lock)) as *mut spinlock)));
                    }
                    {
                    }
                    {
                    }
                }
                { let __lp = ((&raw mut ((*(rmnet_ctl_ipa3_ctx)).stats).tx_pkt_sent)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                { let __lp = ((&raw mut ((*(rmnet_ctl_ipa3_ctx)).stats).tx_byte_sent)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as u64)); *__lp = __nv; __nv };
            }
            spin_unlock_irqrestore((((&raw mut (*(rmnet_ctl_ipa3_ctx)).tx_lock)) as *mut spinlock), flags);
            break '__lbl_out;
        } // label: delayed_work
        queue_delayed_work((*(rmnet_ctl_ipa3_ctx)).wq, (((&raw mut (rmnet_ctl_wakeup_work))) as *mut delayed_work), msecs_to_jiffies((((1 as i32)) as u32)));
    } // label: out
    if ((atomic_read((((((&raw mut ((*(rmnet_ctl_ipa3_ctx)).stats).outstanding_pkts)) as *mut atomic_t)) as *const atomic_t))) == ((0 as i32))) {
        ipa_pm_deferred_deactivate((*(rmnet_ctl_ipa3_ctx)).rmnet_ctl_pm_hdl);
    }
}

// source line 658
unsafe extern "C" fn apps_rmnet_ctl_tx_complete_notify(mut r#priv: *mut core::ffi::c_void, mut evt: u32, mut data: u64) {
    let mut skb: *mut sk_buff = ((data) as *mut sk_buff);
    let mut flags: u64 = 0 as u64;
    if ((evt) != ((((1 as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d unsupported evt on Tx callback, Drop the packet\n\0".as_ptr()) as *const u8), ((b"apps_rmnet_ctl_tx_complete_notify\0".as_ptr()) as *const u8), (665 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d unsupported evt on Tx callback, Drop the packet\n\0".as_ptr()) as *const u8), ((b"apps_rmnet_ctl_tx_complete_notify\0".as_ptr()) as *const u8), (665 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d unsupported evt on Tx callback, Drop the packet\n\0".as_ptr()) as *const u8), ((b"apps_rmnet_ctl_tx_complete_notify\0".as_ptr()) as *const u8), (665 as i32));
                    }
                }
            }
        }
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(rmnet_ctl_ipa3_ctx)).tx_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        { let __lp = ((&raw mut ((*(rmnet_ctl_ipa3_ctx)).stats).tx_pkt_dropped)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        { let __lp = ((&raw mut ((*(rmnet_ctl_ipa3_ctx)).stats).tx_byte_dropped)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(skb)).len) as u64)); *__lp = __nv; __nv };
        spin_unlock_irqrestore((((&raw mut (*(rmnet_ctl_ipa3_ctx)).tx_lock)) as *mut spinlock), flags);
        kfree_skb(skb);
        return;
    }
    atomic_dec((((&raw mut ((*(rmnet_ctl_ipa3_ctx)).stats).outstanding_pkts)) as *mut atomic_t));
    if ((atomic_read((((((&raw mut ((*(rmnet_ctl_ipa3_ctx)).stats).outstanding_pkts)) as *mut atomic_t)) as *const atomic_t))) == ((0 as i32))) {
        ipa_pm_deferred_deactivate((*(rmnet_ctl_ipa3_ctx)).rmnet_ctl_pm_hdl);
    }
    kfree_skb(skb);
}

// source line 695
unsafe extern "C" fn apps_rmnet_ctl_receive_notify(mut r#priv: *mut core::ffi::c_void, mut evt: u32, mut data: u64) {
    let mut rx_notify_cb_rx_data: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut low_lat_data: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut len: i32 = 0 as i32;
    '__lbl_fail: {
        low_lat_data = ((data) as *mut sk_buff);
        if ((low_lat_data) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Rx packet is invalid\0".as_ptr()) as *const u8), ((b"apps_rmnet_ctl_receive_notify\0".as_ptr()) as *const u8), (704 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Rx packet is invalid\0".as_ptr()) as *const u8), ((b"apps_rmnet_ctl_receive_notify\0".as_ptr()) as *const u8), (704 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Rx packet is invalid\0".as_ptr()) as *const u8), ((b"apps_rmnet_ctl_receive_notify\0".as_ptr()) as *const u8), (704 as i32));
                        }
                    }
                }
            }
            return;
        }
        len = (((*(low_lat_data)).len) as i32);
        if ((evt) == ((0 as u32))) {
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Rx packet was received\0".as_ptr()) as *const u8), ((b"apps_rmnet_ctl_receive_notify\0".as_ptr()) as *const u8), (709 as i32));
                    }
                }
            }
            rx_notify_cb_rx_data = ((data) as *mut core::ffi::c_void);
            if (((*(rmnet_ctl_ipa3_ctx)).cb_info).rx_notify_cb).is_some() {
                ((((*(rmnet_ctl_ipa3_ctx)).cb_info).rx_notify_cb).unwrap_unchecked())(((*(rmnet_ctl_ipa3_ctx)).cb_info).rx_notify_cb_user_data, rx_notify_cb_rx_data);
            } else {
                break '__lbl_fail;
            }
            { let __lp = ((&raw mut ((*(rmnet_ctl_ipa3_ctx)).stats).rx_pkt_rcvd)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            { let __lp = ((&raw mut ((*(rmnet_ctl_ipa3_ctx)).stats).rx_byte_rcvd)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as u64)); *__lp = __nv; __nv };
        } else {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Invalid evt %d received in rmnet_ctl\n\0".as_ptr()) as *const u8), ((b"apps_rmnet_ctl_receive_notify\0".as_ptr()) as *const u8), (721 as i32), evt) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Invalid evt %d received in rmnet_ctl\n\0".as_ptr()) as *const u8), ((b"apps_rmnet_ctl_receive_notify\0".as_ptr()) as *const u8), (721 as i32), evt);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Invalid evt %d received in rmnet_ctl\n\0".as_ptr()) as *const u8), ((b"apps_rmnet_ctl_receive_notify\0".as_ptr()) as *const u8), (721 as i32), evt);
                        }
                    }
                }
            }
            break '__lbl_fail;
        }
        return;
    } // label: fail
    kfree_skb(low_lat_data);
    { let __lp = ((&raw mut ((*(rmnet_ctl_ipa3_ctx)).stats).rx_pkt_dropped)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
}

// source line 732
unsafe extern "C" fn ipa3_rmnet_ctl_register_pm_client() -> i32 {
    let mut result: i32 = 0 as i32;
    let mut pm_reg: ipa_pm_register_params = core::mem::zeroed::<ipa_pm_register_params>();
    memset((((((&raw mut (pm_reg))) as *mut ipa_pm_register_params)) as *mut core::ffi::c_void), (0 as i32), (32u64));
    (pm_reg).name = ((b"rmnet_ctl\0".as_ptr()) as *const u8);
    (pm_reg).group = (((1 as i32)) as u32);
    result = ipa_pm_register((((&raw mut (pm_reg))) as *mut ipa_pm_register_params), (((&raw mut (*(rmnet_ctl_ipa3_ctx)).rmnet_ctl_pm_hdl)) as *mut u32));
    if (result) != 0 {
        {
            { {
}
_printk(((b"\x013ipa %s:%d failed to create IPA PM client %d\n\0".as_ptr()) as *const u8), ((b"ipa3_rmnet_ctl_register_pm_client\0".as_ptr()) as *const u8), (742 as i32), result) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to create IPA PM client %d\n\0".as_ptr()) as *const u8), ((b"ipa3_rmnet_ctl_register_pm_client\0".as_ptr()) as *const u8), (742 as i32), result);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to create IPA PM client %d\n\0".as_ptr()) as *const u8), ((b"ipa3_rmnet_ctl_register_pm_client\0".as_ptr()) as *const u8), (742 as i32), result);
                    }
                }
            }
        }
        return result;
    }
    {
        { {
}
_printk(((b"\x013ipa %s:%d %s register done\n\0".as_ptr()) as *const u8), ((b"ipa3_rmnet_ctl_register_pm_client\0".as_ptr()) as *const u8), (746 as i32), (pm_reg).name) };
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d %s register done\n\0".as_ptr()) as *const u8), ((b"ipa3_rmnet_ctl_register_pm_client\0".as_ptr()) as *const u8), (746 as i32), (pm_reg).name);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d %s register done\n\0".as_ptr()) as *const u8), ((b"ipa3_rmnet_ctl_register_pm_client\0".as_ptr()) as *const u8), (746 as i32), (pm_reg).name);
                }
            }
        }
    }
    return (0 as i32);
}

// source line 751
unsafe extern "C" fn ipa3_rmnet_ctl_deregister_pm_client() {
    ipa_pm_deactivate_sync((*(rmnet_ctl_ipa3_ctx)).rmnet_ctl_pm_hdl);
    ipa_pm_deregister((*(rmnet_ctl_ipa3_ctx)).rmnet_ctl_pm_hdl);
}

