// ===========================================================================
// LAYER 1: Module Core Logic — rmnet_ll_ipa
// Source: qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/rmnet_ll_ipa.c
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
    pub static mut rmnet_ll_ipa3_ctx: *mut rmnet_ll_ipa3_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_ll_ipa3_context);
    pub static mut rmnet_ll_wakeup_work: delayed_work = unsafe { { let mut __init: delayed_work = core::mem::zeroed();
__init.work.data.counter = (((4503599625273344 as u64)) as i64);
__init.work.entry.next = (((&raw mut ((rmnet_ll_wakeup_work).work).entry)) as *mut list_head);
__init.work.entry.prev = (((&raw mut ((rmnet_ll_wakeup_work).work).entry)) as *mut list_head);
__init.work.func = Some(rmnet_ll_wakeup_ipa);
__init.timer.entry.next = (((((16045481047390946048 as u64)) as *mut core::ffi::c_void)) as *mut hlist_node);
__init.timer.function = Some(delayed_work_timer_fn);
__init.timer.flags = (((2097152 as i32)) as u32);
__init } };
    pub static mut dbg_buff: [u8; 4097] = [0 as u8; 4097];
    pub static debugfs_files: [rmnet_ll_ipa3_debugfs_file; 2] = unsafe { { let mut __init: [rmnet_ll_ipa3_debugfs_file; 2] = core::mem::zeroed();
__init[0].name = ((b"stats\0".as_ptr()) as *const u8);
__init[0].mode = (((292 as i32)) as u16);
__init[0].data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[0].fops.read = Some(rmnet_ll_ipa3_read_stats);
__init[1].name = ((b"free_credit_threshld\0".as_ptr()) as *const u8);
__init[1].mode = (((436 as i32)) as u16);
__init[1].data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
__init[1].fops.read = Some(rmnet_ll_ipa3_read_free_credit_threshld);
__init[1].fops.write = Some(rmnet_ll_ipa3_write_free_credit_threshld);
__init } };
}
use __globals::rmnet_ll_ipa3_ctx;
use __globals::rmnet_ll_wakeup_work;
use __globals::dbg_buff;
use __globals::debugfs_files;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_register_rmnet_ll_cb: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_register_rmnet_ll_cb ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_unregister_rmnet_ll_cb: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_unregister_rmnet_ll_cb ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_rmnet_ll_xmit: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_rmnet_ll_xmit ; .previous");

// source line 105
unsafe extern "C" fn rmnet_ll_ipa3_read_stats(mut file: *mut file, mut ubuf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut nbytes: i32 = 0 as i32;
    let mut cnt: i32 = (0 as i32);
    nbytes = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"Queue Leng=%u\noutstanding_pkts=%u\ntx_pkt_sent=%u\nrx_pkt_rcvd=%u\ntx_byte_sent=%llu\nrx_byte_rcvd=%llu\ntx_pkt_dropped=%u\nrx_pkt_dropped=%u\ntx_byte_dropped=%llu\nrx_byte_dropped=%llu\n\0".as_ptr()) as *const u8), skb_queue_len((((((&raw mut (*(rmnet_ll_ipa3_ctx)).tx_queue)) as *mut sk_buff_head)) as *const sk_buff_head)), atomic_read((((((&raw mut ((*(rmnet_ll_ipa3_ctx)).stats).outstanding_pkts)) as *mut atomic_t)) as *const atomic_t)), ((*(rmnet_ll_ipa3_ctx)).stats).tx_pkt_sent, ((*(rmnet_ll_ipa3_ctx)).stats).rx_pkt_rcvd, ((*(rmnet_ll_ipa3_ctx)).stats).tx_byte_sent, ((*(rmnet_ll_ipa3_ctx)).stats).rx_byte_rcvd, ((*(rmnet_ll_ipa3_ctx)).stats).tx_pkt_dropped, ((*(rmnet_ll_ipa3_ctx)).stats).rx_pkt_dropped, ((*(rmnet_ll_ipa3_ctx)).stats).tx_byte_dropped, ((*(rmnet_ll_ipa3_ctx)).stats).rx_byte_dropped);
    { let __old = cnt; let __nv = __old.wrapping_add(nbytes); cnt = __nv; __nv };
    return simple_read_from_buffer(((ubuf) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (dbg_buff))) as *mut u8)) as *const core::ffi::c_void), ((cnt) as u64));
}

// source line 138
unsafe extern "C" fn rmnet_ll_ipa3_read_free_credit_threshld(mut file: *mut file, mut buf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut nbytes: i32 = scnprintf((((&raw mut (dbg_buff))) as *mut u8), (((4096 as i32)) as u64), ((b"Free credit Threshold = %d\n\0".as_ptr()) as *const u8), (*(rmnet_ll_ipa3_ctx)).free_credit_thrshld);
    return simple_read_from_buffer(((buf) as *mut core::ffi::c_void), count, ppos, (((((&raw mut (dbg_buff))) as *mut u8)) as *const core::ffi::c_void), ((nbytes) as u64));
}

// source line 148
unsafe extern "C" fn rmnet_ll_ipa3_write_free_credit_threshld(mut file: *mut file, mut buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut free_credit_thrshld: u32 = (0 as u32);
    if ((count) >= ((4097u64))) {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    ret = kstrtou32_from_user(buf, count, (0 as u32), (((&raw mut (free_credit_thrshld))) as *mut u32));
    if (ret) != 0 {
        return ((ret) as i64);
    }
    if ((((free_credit_thrshld) != ((0 as u32)))) && (((free_credit_thrshld) <= ((((128 as i32)) as u32))))) {
        (*(rmnet_ll_ipa3_ctx)).free_credit_thrshld = free_credit_thrshld;
    } else {
        { {
}
_printk(((b"\x013ipa %s:%d Invalid value \n\0".as_ptr()) as *const u8), ((b"rmnet_ll_ipa3_write_free_credit_threshld\0".as_ptr()) as *const u8), (165 as i32)) };
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Invalid value \n\0".as_ptr()) as *const u8), ((b"rmnet_ll_ipa3_write_free_credit_threshld\0".as_ptr()) as *const u8), (165 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Invalid value \n\0".as_ptr()) as *const u8), ((b"rmnet_ll_ipa3_write_free_credit_threshld\0".as_ptr()) as *const u8), (165 as i32));
                }
            }
        }
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Updated free credit threshold = %d\0".as_ptr()) as *const u8), ((b"rmnet_ll_ipa3_write_free_credit_threshld\0".as_ptr()) as *const u8), (168 as i32), (*(rmnet_ll_ipa3_ctx)).free_credit_thrshld);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Updated free credit threshold = %d\0".as_ptr()) as *const u8), ((b"rmnet_ll_ipa3_write_free_credit_threshld\0".as_ptr()) as *const u8), (168 as i32), (*(rmnet_ll_ipa3_ctx)).free_credit_thrshld);
                }
            }
        }
    }
    return ((count) as i64);
}

// source line 189
unsafe extern "C" fn rmnet_ll_ipa3_debugfs_remove() {
    if __kforge_is_err(((((*(rmnet_ll_ipa3_ctx)).dbgfs).dent) as *const core::ffi::c_void)) {
        return;
    }
    debugfs_remove(((*(rmnet_ll_ipa3_ctx)).dbgfs).dent);
    memset((((((&raw mut (*(rmnet_ll_ipa3_ctx)).dbgfs)) as *mut rmnet_ll_ipa3_debugfs)) as *mut core::ffi::c_void), (0 as i32), (8u64));
}

// source line 199
unsafe extern "C" fn rmnet_ll_ipa3_debugfs_init() {
    let mut dbgfs: *mut rmnet_ll_ipa3_debugfs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_ll_ipa3_debugfs);
    let mut file: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    let mut debugfs_files_num: u64 = 0 as u64;
    let mut i: u64 = 0 as u64;
    let mut curr: *const rmnet_ll_ipa3_debugfs_file = (core::ptr::null_mut::<core::ffi::c_void>() as *const rmnet_ll_ipa3_debugfs_file);
    '__lbl_fail: {
        dbgfs = (((&raw mut (*(rmnet_ll_ipa3_ctx)).dbgfs)) as *mut rmnet_ll_ipa3_debugfs);
        debugfs_files_num = (2 as u64);
        (*(dbgfs)).dent = debugfs_create_dir(((b"rmnet_ll_ipa\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry));
        if __kforge_is_err((((*(dbgfs)).dent) as *const core::ffi::c_void)) {
            { {
}
_printk(((b"\x013fail to create folder in debug_fs\n\0".as_ptr()) as *const u8)) };
            return;
        }
        {
            i = (0 as u64);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
                if !(((i) < (debugfs_files_num))) { break '__kf_loop_1; }
                curr = (((((((&raw const (debugfs_files))) as *const rmnet_ll_ipa3_debugfs_file)).wrapping_offset((i) as isize))) as *const rmnet_ll_ipa3_debugfs_file);
                file = debugfs_create_file_full((*(curr)).name, (*(curr)).mode, (*(dbgfs)).dent, (*(curr)).data, (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (*(curr)).fops)) as *const file_operations));
                if (((!(!(file).is_null()))) || ((((__kforge_is_err(((file) as *const core::ffi::c_void))) as i32)) != 0)) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d fail to create file for debug_fs %s\n\0".as_ptr()) as *const u8), ((b"rmnet_ll_ipa3_debugfs_init\0".as_ptr()) as *const u8), (220 as i32), (*(curr)).name) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to create file for debug_fs %s\n\0".as_ptr()) as *const u8), ((b"rmnet_ll_ipa3_debugfs_init\0".as_ptr()) as *const u8), (220 as i32), (*(curr)).name);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to create file for debug_fs %s\n\0".as_ptr()) as *const u8), ((b"rmnet_ll_ipa3_debugfs_init\0".as_ptr()) as *const u8), (220 as i32), (*(curr)).name);
                                }
                            }
                        }
                    }
                    break '__lbl_fail;
                }
            }
        }
        return;
    } // label: fail
    rmnet_ll_ipa3_debugfs_remove();
}

// source line 235
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_rmnet_ll_init() -> i32 {
    let mut buff: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    if (!(!(ipa3_ctx).is_null())) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d ipa3_ctx was not initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_rmnet_ll_init\0".as_ptr()) as *const u8), (240 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ipa3_ctx was not initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_rmnet_ll_init\0".as_ptr()) as *const u8), (240 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ipa3_ctx was not initialized\n\0".as_ptr()) as *const u8), ((b"ipa3_rmnet_ll_init\0".as_ptr()) as *const u8), (240 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((((ipa_get_ep_mapping((((120 as i32)) as u32))) == (((1 as i32)).wrapping_neg()))) || (((ipa_get_ep_mapping((((121 as i32)) as u32))) == (((1 as i32)).wrapping_neg())))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d invalid low lat data endpoints\n\0".as_ptr()) as *const u8), ((b"ipa3_rmnet_ll_init\0".as_ptr()) as *const u8), (247 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid low lat data endpoints\n\0".as_ptr()) as *const u8), ((b"ipa3_rmnet_ll_init\0".as_ptr()) as *const u8), (247 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid low lat data endpoints\n\0".as_ptr()) as *const u8), ((b"ipa3_rmnet_ll_init\0".as_ptr()) as *const u8), (247 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    rmnet_ll_ipa3_ctx = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((720u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((720u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut rmnet_ll_ipa3_context);
    if (!(!(rmnet_ll_ipa3_ctx).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    snprintf((((&raw mut (buff))) as *mut u8), (((32 as i32)) as u64), ((b"rmnet_llwq\0".as_ptr()) as *const u8));
    (*(rmnet_ll_ipa3_ctx)).wq = { { let mut _res: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = alloc_workqueue_noprof((((((&raw mut (buff))) as *mut u8)) as *const u8), (((74 as i32)) as u32), (1 as i32));
    {
    }
} else {
    _res = alloc_workqueue_noprof((((((&raw mut (buff))) as *mut u8)) as *const u8), (((74 as i32)) as u32), (1 as i32));
}
_res } };
    if (!(!((*(rmnet_ll_ipa3_ctx)).wq).is_null())) {
        kfree(((rmnet_ll_ipa3_ctx) as *const core::ffi::c_void));
        rmnet_ll_ipa3_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rmnet_ll_ipa3_context);
        return ((12 as i32)).wrapping_neg();
    }
    memset((((((&raw mut (*(rmnet_ll_ipa3_ctx)).apps_to_ipa_low_lat_data_ep_cfg)) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
    memset((((((&raw mut (*(rmnet_ll_ipa3_ctx)).ipa_to_apps_low_lat_data_ep_cfg)) as *mut ipa_sys_connect_params)) as *mut core::ffi::c_void), (0 as i32), (256u64));
    skb_queue_head_init((((&raw mut (*(rmnet_ll_ipa3_ctx)).tx_queue)) as *mut sk_buff_head));
    (*(rmnet_ll_ipa3_ctx)).state = (0 as u32);
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(rmnet_ll_ipa3_ctx)).lock)) as *mut mutex), ((b"&rmnet_ll_ipa3_ctx->lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    {
        spinlock_check((((&raw mut (*(rmnet_ll_ipa3_ctx)).tx_lock)) as *mut spinlock));
        (*((((&raw mut (*(rmnet_ll_ipa3_ctx)).tx_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    (*(rmnet_ll_ipa3_ctx)).pipe_state = (0 as u8);
    (*(rmnet_ll_ipa3_ctx)).free_credit_thrshld = (((64 as i32)) as u32);
    rmnet_ll_ipa3_debugfs_init();
    return (0 as i32);
}

// source line 279
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_register_rmnet_ll_cb(mut ipa_rmnet_ll_ready_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, mut user_data1: *mut core::ffi::c_void, mut ipa_rmnet_ll_stop_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void)>, mut user_data2: *mut core::ffi::c_void, mut ipa_rmnet_ll_rx_notify_cb: Option<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void)>, mut user_data3: *mut core::ffi::c_void) -> i32 {
    if (!(!(ipa3_ctx).is_null())) {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rmnet_ll_ctx haven't initialized\n\0".as_ptr()) as *const u8), ((b"ipa_register_rmnet_ll_cb\0".as_ptr()) as *const u8), (290 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rmnet_ll_ctx haven't initialized\n\0".as_ptr()) as *const u8), ((b"ipa_register_rmnet_ll_cb\0".as_ptr()) as *const u8), (290 as i32));
                    }
                }
            }
        }
        return ((11 as i32)).wrapping_neg();
    }
    if (!((*(ipa3_ctx)).rmnet_ll_enable)) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d low lat data pipes are not supported\0".as_ptr()) as *const u8), ((b"ipa_register_rmnet_ll_cb\0".as_ptr()) as *const u8), (295 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d low lat data pipes are not supported\0".as_ptr()) as *const u8), ((b"ipa_register_rmnet_ll_cb\0".as_ptr()) as *const u8), (295 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d low lat data pipes are not supported\0".as_ptr()) as *const u8), ((b"ipa_register_rmnet_ll_cb\0".as_ptr()) as *const u8), (295 as i32));
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    if (!(!(rmnet_ll_ipa3_ctx).is_null())) {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rmnet_ll_ctx haven't initialized\n\0".as_ptr()) as *const u8), ((b"ipa_register_rmnet_ll_cb\0".as_ptr()) as *const u8), (300 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rmnet_ll_ctx haven't initialized\n\0".as_ptr()) as *const u8), ((b"ipa_register_rmnet_ll_cb\0".as_ptr()) as *const u8), (300 as i32));
                    }
                }
            }
        }
        return ((11 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(rmnet_ll_ipa3_ctx)).lock)) as *mut mutex));
    if (((((*(rmnet_ll_ipa3_ctx)).state) != ((0 as u32)))) && ((((*(rmnet_ll_ipa3_ctx)).state) != ((((2 as i32)) as u32))))) {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rmnet_ll registered already\n\0".as_ptr()) as *const u8), ((b"ipa_register_rmnet_ll_cb\0".as_ptr()) as *const u8), (307 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rmnet_ll registered already\n\0".as_ptr()) as *const u8), ((b"ipa_register_rmnet_ll_cb\0".as_ptr()) as *const u8), (307 as i32));
                    }
                }
            }
        }
        mutex_unlock((((&raw mut (*(rmnet_ll_ipa3_ctx)).lock)) as *mut mutex));
        return ((17 as i32)).wrapping_neg();
    }
    ((*(rmnet_ll_ipa3_ctx)).cb_info).ready_cb = ipa_rmnet_ll_ready_cb;
    ((*(rmnet_ll_ipa3_ctx)).cb_info).ready_cb_user_data = user_data1;
    ((*(rmnet_ll_ipa3_ctx)).cb_info).stop_cb = ipa_rmnet_ll_stop_cb;
    ((*(rmnet_ll_ipa3_ctx)).cb_info).stop_cb_user_data = user_data2;
    ((*(rmnet_ll_ipa3_ctx)).cb_info).rx_notify_cb = ipa_rmnet_ll_rx_notify_cb;
    ((*(rmnet_ll_ipa3_ctx)).cb_info).rx_notify_cb_user_data = user_data3;
    if (((*(rmnet_ll_ipa3_ctx)).state) == ((0 as u32))) {
        (*(rmnet_ll_ipa3_ctx)).state = (((1 as i32)) as u32);
    } else {
        ((ipa_rmnet_ll_ready_cb).unwrap_unchecked())(user_data1);
        (*(rmnet_ll_ipa3_ctx)).state = (((3 as i32)) as u32);
    }
    ipa3_rmnet_ll_register_pm_client();
    mutex_unlock((((&raw mut (*(rmnet_ll_ipa3_ctx)).lock)) as *mut mutex));
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rmnet_ll registered successfually\n\0".as_ptr()) as *const u8), ((b"ipa_register_rmnet_ll_cb\0".as_ptr()) as *const u8), (325 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rmnet_ll registered successfually\n\0".as_ptr()) as *const u8), ((b"ipa_register_rmnet_ll_cb\0".as_ptr()) as *const u8), (325 as i32));
                }
            }
        }
    }
    return (0 as i32);
}

// source line 330
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_unregister_rmnet_ll_cb() -> i32 {
    if (!(!(ipa3_ctx).is_null())) {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d IPA driver haven't initialized\n\0".as_ptr()) as *const u8), ((b"ipa_unregister_rmnet_ll_cb\0".as_ptr()) as *const u8), (334 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d IPA driver haven't initialized\n\0".as_ptr()) as *const u8), ((b"ipa_unregister_rmnet_ll_cb\0".as_ptr()) as *const u8), (334 as i32));
                    }
                }
            }
        }
        return ((11 as i32)).wrapping_neg();
    }
    if (!((*(ipa3_ctx)).rmnet_ll_enable)) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d low lat data pipe is disabled\0".as_ptr()) as *const u8), ((b"ipa_unregister_rmnet_ll_cb\0".as_ptr()) as *const u8), (339 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d low lat data pipe is disabled\0".as_ptr()) as *const u8), ((b"ipa_unregister_rmnet_ll_cb\0".as_ptr()) as *const u8), (339 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d low lat data pipe is disabled\0".as_ptr()) as *const u8), ((b"ipa_unregister_rmnet_ll_cb\0".as_ptr()) as *const u8), (339 as i32));
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    if (!(!(rmnet_ll_ipa3_ctx).is_null())) {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rmnet_ll_ctx haven't initialized\n\0".as_ptr()) as *const u8), ((b"ipa_unregister_rmnet_ll_cb\0".as_ptr()) as *const u8), (344 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rmnet_ll_ctx haven't initialized\n\0".as_ptr()) as *const u8), ((b"ipa_unregister_rmnet_ll_cb\0".as_ptr()) as *const u8), (344 as i32));
                    }
                }
            }
        }
        return ((11 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(rmnet_ll_ipa3_ctx)).lock)) as *mut mutex));
    if (((((*(rmnet_ll_ipa3_ctx)).state) != ((((1 as i32)) as u32)))) && ((((*(rmnet_ll_ipa3_ctx)).state) != ((((3 as i32)) as u32))))) {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rmnet_ll unregistered already\n\0".as_ptr()) as *const u8), ((b"ipa_unregister_rmnet_ll_cb\0".as_ptr()) as *const u8), (351 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rmnet_ll unregistered already\n\0".as_ptr()) as *const u8), ((b"ipa_unregister_rmnet_ll_cb\0".as_ptr()) as *const u8), (351 as i32));
                    }
                }
            }
        }
        mutex_unlock((((&raw mut (*(rmnet_ll_ipa3_ctx)).lock)) as *mut mutex));
        return (0 as i32);
    }
    ((*(rmnet_ll_ipa3_ctx)).cb_info).ready_cb = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void)>::None);
    ((*(rmnet_ll_ipa3_ctx)).cb_info).ready_cb_user_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    ((*(rmnet_ll_ipa3_ctx)).cb_info).stop_cb = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void)>::None);
    ((*(rmnet_ll_ipa3_ctx)).cb_info).stop_cb_user_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    ((*(rmnet_ll_ipa3_ctx)).cb_info).rx_notify_cb = (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, *mut core::ffi::c_void)>::None);
    ((*(rmnet_ll_ipa3_ctx)).cb_info).rx_notify_cb_user_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (((*(rmnet_ll_ipa3_ctx)).state) == ((((1 as i32)) as u32))) {
        (*(rmnet_ll_ipa3_ctx)).state = (0 as u32);
    } else {
        (*(rmnet_ll_ipa3_ctx)).state = (((2 as i32)) as u32);
    }
    ipa3_rmnet_ll_deregister_pm_client();
    mutex_unlock((((&raw mut (*(rmnet_ll_ipa3_ctx)).lock)) as *mut mutex));
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rmnet_ll unregistered successfually\n\0".as_ptr()) as *const u8), ((b"ipa_unregister_rmnet_ll_cb\0".as_ptr()) as *const u8), (369 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rmnet_ll unregistered successfually\n\0".as_ptr()) as *const u8), ((b"ipa_unregister_rmnet_ll_cb\0".as_ptr()) as *const u8), (369 as i32));
                }
            }
        }
    }
    return (0 as i32);
}

// source line 374
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_setup_apps_low_lat_data_cons_pipe(mut ingress_param: *mut rmnet_ingress_param, mut dev: *mut net_device) -> i32 {
    let mut ipa_low_lat_data_ep_cfg: *mut ipa_sys_connect_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_sys_connect_params);
    let mut ret: i32 = (0 as i32);
    let mut ep_idx: i32 = 0 as i32;
    if (!((*(ipa3_ctx)).rmnet_ll_enable)) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d low lat data pipe is disabled\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_low_lat_data_cons_pipe\0".as_ptr()) as *const u8), (383 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d low lat data pipe is disabled\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_low_lat_data_cons_pipe\0".as_ptr()) as *const u8), (383 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d low lat data pipe is disabled\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_low_lat_data_cons_pipe\0".as_ptr()) as *const u8), (383 as i32));
                    }
                }
            }
        }
        return (0 as i32);
    }
    ep_idx = ipa_get_ep_mapping((((121 as i32)) as u32));
    if ((ep_idx) == (((1 as i32)).wrapping_neg())) {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Low lat datapath not supported\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_low_lat_data_cons_pipe\0".as_ptr()) as *const u8), (389 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Low lat datapath not supported\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_low_lat_data_cons_pipe\0".as_ptr()) as *const u8), (389 as i32));
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    if (((((*(rmnet_ll_ipa3_ctx)).state) != ((0 as u32)))) && ((((*(rmnet_ll_ipa3_ctx)).state) != ((((1 as i32)) as u32))))) {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rmnet_ll in bad state %d\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_low_lat_data_cons_pipe\0".as_ptr()) as *const u8), (395 as i32), (*(rmnet_ll_ipa3_ctx)).state);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rmnet_ll in bad state %d\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_low_lat_data_cons_pipe\0".as_ptr()) as *const u8), (395 as i32), (*(rmnet_ll_ipa3_ctx)).state);
                    }
                }
            }
        }
        return ((6 as i32)).wrapping_neg();
    }
    ipa_low_lat_data_ep_cfg = (((&raw mut (*(rmnet_ll_ipa3_ctx)).ipa_to_apps_low_lat_data_ep_cfg)) as *mut ipa_sys_connect_params);
    (((*(ipa_low_lat_data_ep_cfg)).ipa_ep_cfg).aggr).aggr_en = (((1 as i32)) as u32);
    if !(ingress_param).is_null() {
        if ((*(ingress_param)).cs_offload_en) != 0 {
            (((*(ipa_low_lat_data_ep_cfg)).ipa_ep_cfg).cfg).cs_offload_en = (((1 as i32)) as u32);
        } else {
            (((*(ipa_low_lat_data_ep_cfg)).ipa_ep_cfg).cfg).cs_offload_en = (0 as u32);
        }
        (*(ipa_low_lat_data_ep_cfg)).ext_ioctl_v2 = ((1 as i32)) != 0;
        (*(ipa_low_lat_data_ep_cfg)).int_modt = (*(ingress_param)).int_modt;
        (*(ipa_low_lat_data_ep_cfg)).int_modc = (*(ingress_param)).int_modc;
        (*(ipa_low_lat_data_ep_cfg)).buff_size = (*(ingress_param)).buff_size;
        (((*(ipa_low_lat_data_ep_cfg)).ipa_ep_cfg).aggr).aggr_byte_limit = (*(ingress_param)).agg_byte_limit;
        (((*(ipa_low_lat_data_ep_cfg)).ipa_ep_cfg).aggr).aggr_pkt_limit = (*(ingress_param)).agg_pkt_limit;
        (((*(ipa_low_lat_data_ep_cfg)).ipa_ep_cfg).aggr).aggr_time_limit = (*(ingress_param)).agg_time_limit;
    } else {
        (*(ipa_low_lat_data_ep_cfg)).ext_ioctl_v2 = ((0 as i32)) != 0;
        (((*(ipa_low_lat_data_ep_cfg)).ipa_ep_cfg).cfg).cs_offload_en = (((1 as i32)) as u32);
        (((*(ipa_low_lat_data_ep_cfg)).ipa_ep_cfg).aggr).aggr_byte_limit = (0 as u32);
        (((*(ipa_low_lat_data_ep_cfg)).ipa_ep_cfg).aggr).aggr_pkt_limit = (0 as u32);
    }
    (((*(ipa_low_lat_data_ep_cfg)).ipa_ep_cfg).hdr).hdr_len = (((8 as i32)) as u32);
    (((*(ipa_low_lat_data_ep_cfg)).ipa_ep_cfg).hdr).hdr_ofst_metadata_valid = (((1 as i32)) as u32);
    (((*(ipa_low_lat_data_ep_cfg)).ipa_ep_cfg).hdr).hdr_ofst_metadata = (((1 as i32)) as u32);
    (((*(ipa_low_lat_data_ep_cfg)).ipa_ep_cfg).hdr).hdr_ofst_pkt_size_valid = (((1 as i32)) as u32);
    (((*(ipa_low_lat_data_ep_cfg)).ipa_ep_cfg).hdr).hdr_ofst_pkt_size = (((2 as i32)) as u32);
    (((*(ipa_low_lat_data_ep_cfg)).ipa_ep_cfg).hdr_ext).hdr_total_len_or_pad_valid = ((1 as i32)) != 0;
    (((*(ipa_low_lat_data_ep_cfg)).ipa_ep_cfg).hdr_ext).hdr_total_len_or_pad = (0 as u32);
    (((*(ipa_low_lat_data_ep_cfg)).ipa_ep_cfg).hdr_ext).hdr_payload_len_inc_padding = ((1 as i32)) != 0;
    (((*(ipa_low_lat_data_ep_cfg)).ipa_ep_cfg).hdr_ext).hdr_total_len_or_pad_offset = (0 as u32);
    (((*(ipa_low_lat_data_ep_cfg)).ipa_ep_cfg).hdr_ext).hdr_little_endian = ((0 as i32)) != 0;
    (((*(ipa_low_lat_data_ep_cfg)).ipa_ep_cfg).metadata_mask).metadata_mask = (4278190080 as u32);
    (*(ipa_low_lat_data_ep_cfg)).client = (((121 as i32)) as u32);
    (*(ipa_low_lat_data_ep_cfg)).notify = Some(apps_rmnet_ll_receive_notify);
    (*(ipa_low_lat_data_ep_cfg)).r#priv = ((dev) as *mut core::ffi::c_void);
    (*(ipa_low_lat_data_ep_cfg)).desc_fifo_sz = (((2048 as i32)) as u32);
    (*(ipa_low_lat_data_ep_cfg)).r#priv = ((dev) as *mut core::ffi::c_void);
    ret = ipa_setup_sys_pipe((((&raw mut (*(rmnet_ll_ipa3_ctx)).ipa_to_apps_low_lat_data_ep_cfg)) as *mut ipa_sys_connect_params), (((&raw mut (*(rmnet_ll_ipa3_ctx)).ipa3_to_apps_low_lat_data_hdl)) as *mut u32));
    if (ret) != 0 {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Low lat data pipe setup fails\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_low_lat_data_cons_pipe\0".as_ptr()) as *const u8), (465 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Low lat data pipe setup fails\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_low_lat_data_cons_pipe\0".as_ptr()) as *const u8), (465 as i32));
                    }
                }
            }
        }
        return ret;
    }
    { let __lp = ((&raw mut (*(rmnet_ll_ipa3_ctx)).pipe_state)) as *mut u8; let __old = *__lp; let __nv = (__old | ((((2 as i32)) as u8))); *__lp = __nv; __nv };
    if (((*(rmnet_ll_ipa3_ctx)).cb_info).ready_cb).is_some() {
        ((((*(rmnet_ll_ipa3_ctx)).cb_info).ready_cb).unwrap_unchecked())(((*(rmnet_ll_ipa3_ctx)).cb_info).ready_cb_user_data);
    }
    mutex_lock((((&raw mut (*(rmnet_ll_ipa3_ctx)).lock)) as *mut mutex));
    if (((*(rmnet_ll_ipa3_ctx)).state) == ((0 as u32))) {
        (*(rmnet_ll_ipa3_ctx)).state = (((2 as i32)) as u32);
    } else {
        (*(rmnet_ll_ipa3_ctx)).state = (((3 as i32)) as u32);
    }
    atomic_set((((&raw mut (*(rmnet_ll_ipa3_ctx)).under_flow_controlled_state)) as *mut atomic_t), (0 as i32));
    mutex_unlock((((&raw mut (*(rmnet_ll_ipa3_ctx)).lock)) as *mut mutex));
    return (0 as i32);
}

// source line 491
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_setup_apps_low_lat_data_prod_pipe(mut egress_param: *mut rmnet_egress_param, mut dev: *mut net_device) -> i32 {
    let mut ipa_low_lat_data_ep_cfg: *mut ipa_sys_connect_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_sys_connect_params);
    let mut ret: i32 = (0 as i32);
    let mut ep_idx: i32 = 0 as i32;
    if (!((*(ipa3_ctx)).rmnet_ll_enable)) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d Low lat pipe is disabled\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_low_lat_data_prod_pipe\0".as_ptr()) as *const u8), (500 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Low lat pipe is disabled\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_low_lat_data_prod_pipe\0".as_ptr()) as *const u8), (500 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Low lat pipe is disabled\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_low_lat_data_prod_pipe\0".as_ptr()) as *const u8), (500 as i32));
                    }
                }
            }
        }
        return (0 as i32);
    }
    ep_idx = ipa_get_ep_mapping((((120 as i32)) as u32));
    if ((ep_idx) == (((1 as i32)).wrapping_neg())) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d low lat data pipe not supported\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_low_lat_data_prod_pipe\0".as_ptr()) as *const u8), (506 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d low lat data pipe not supported\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_low_lat_data_prod_pipe\0".as_ptr()) as *const u8), (506 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d low lat data pipe not supported\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_low_lat_data_prod_pipe\0".as_ptr()) as *const u8), (506 as i32));
                    }
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    ipa_low_lat_data_ep_cfg = (((&raw mut (*(rmnet_ll_ipa3_ctx)).apps_to_ipa_low_lat_data_ep_cfg)) as *mut ipa_sys_connect_params);
    if !(egress_param).is_null() {
        {
            { {
}
_printk(((b"\x013ipa %s:%d Configuring low lat data prod with rmnet config\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_low_lat_data_prod_pipe\0".as_ptr()) as *const u8), (513 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Configuring low lat data prod with rmnet config\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_low_lat_data_prod_pipe\0".as_ptr()) as *const u8), (513 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Configuring low lat data prod with rmnet config\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_low_lat_data_prod_pipe\0".as_ptr()) as *const u8), (513 as i32));
                    }
                }
            }
        }
        (*(ipa_low_lat_data_ep_cfg)).ext_ioctl_v2 = ((1 as i32)) != 0;
        (*(ipa_low_lat_data_ep_cfg)).int_modt = (*(egress_param)).int_modt;
        (*(ipa_low_lat_data_ep_cfg)).int_modc = (*(egress_param)).int_modc;
        if ((*(egress_param)).cs_offload_en) != 0 {
            (((*(ipa_low_lat_data_ep_cfg)).ipa_ep_cfg).hdr).hdr_len = (((8 as i32)) as u32);
            (((*(ipa_low_lat_data_ep_cfg)).ipa_ep_cfg).cfg).cs_offload_en = (((1 as i32)) as u32);
            (((*(ipa_low_lat_data_ep_cfg)).ipa_ep_cfg).cfg).cs_metadata_hdr_offset = (((1 as i32)) as u8);
            (((*(ipa_low_lat_data_ep_cfg)).ipa_ep_cfg).hdr).hdr_ofst_metadata_valid = (((1 as i32)) as u32);
            (((*(ipa_low_lat_data_ep_cfg)).ipa_ep_cfg).hdr).hdr_ofst_metadata = (0 as u32);
        } else {
            (((*(ipa_low_lat_data_ep_cfg)).ipa_ep_cfg).cfg).cs_offload_en = (0 as u32);
        }
        if ((*(egress_param)).aggr_en) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Enabling deaggr on low_lat_prod\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_low_lat_data_prod_pipe\0".as_ptr()) as *const u8), (534 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Enabling deaggr on low_lat_prod\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_low_lat_data_prod_pipe\0".as_ptr()) as *const u8), (534 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Enabling deaggr on low_lat_prod\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_low_lat_data_prod_pipe\0".as_ptr()) as *const u8), (534 as i32));
                        }
                    }
                }
            }
            (((*(ipa_low_lat_data_ep_cfg)).ipa_ep_cfg).aggr).aggr_en = (((2 as i32)) as u32);
            (((*(ipa_low_lat_data_ep_cfg)).ipa_ep_cfg).aggr).aggr = (((6 as i32)) as u32);
            (((*(ipa_low_lat_data_ep_cfg)).ipa_ep_cfg).deaggr).packet_offset_valid = ((0 as i32)) != 0;
        } else {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Not enabling deaggr on low_lat_prod\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_low_lat_data_prod_pipe\0".as_ptr()) as *const u8), (541 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Not enabling deaggr on low_lat_prod\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_low_lat_data_prod_pipe\0".as_ptr()) as *const u8), (541 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Not enabling deaggr on low_lat_prod\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_low_lat_data_prod_pipe\0".as_ptr()) as *const u8), (541 as i32));
                        }
                    }
                }
            }
            (((*(ipa_low_lat_data_ep_cfg)).ipa_ep_cfg).aggr).aggr_en = (0 as u32);
        }
    } else {
        {
            { {
}
_printk(((b"\x013ipa %s:%d Configuring low lat data prod without rmnet config\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_low_lat_data_prod_pipe\0".as_ptr()) as *const u8), (546 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Configuring low lat data prod without rmnet config\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_low_lat_data_prod_pipe\0".as_ptr()) as *const u8), (546 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Configuring low lat data prod without rmnet config\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_low_lat_data_prod_pipe\0".as_ptr()) as *const u8), (546 as i32));
                    }
                }
            }
        }
        (*(ipa_low_lat_data_ep_cfg)).ext_ioctl_v2 = ((0 as i32)) != 0;
        (((*(ipa_low_lat_data_ep_cfg)).ipa_ep_cfg).hdr).hdr_len = (((8 as i32)) as u32);
        (((*(ipa_low_lat_data_ep_cfg)).ipa_ep_cfg).cfg).cs_offload_en = (((1 as i32)) as u32);
        (((*(ipa_low_lat_data_ep_cfg)).ipa_ep_cfg).aggr).aggr_en = (0 as u32);
        (((*(ipa_low_lat_data_ep_cfg)).ipa_ep_cfg).cfg).cs_metadata_hdr_offset = (((1 as i32)) as u8);
        (((*(ipa_low_lat_data_ep_cfg)).ipa_ep_cfg).hdr).hdr_ofst_metadata_valid = (((1 as i32)) as u32);
        (((*(ipa_low_lat_data_ep_cfg)).ipa_ep_cfg).hdr).hdr_ofst_metadata = (0 as u32);
    }
    (((*(ipa_low_lat_data_ep_cfg)).ipa_ep_cfg).metadata_mask).metadata_mask = (0 as u32);
    (((*(ipa_low_lat_data_ep_cfg)).ipa_ep_cfg).hdr).hdr_ofst_metadata = (((65536 as i32)) as u32);
    (((*(ipa_low_lat_data_ep_cfg)).ipa_ep_cfg).deaggr).syspipe_err_detection = ((1 as i32)) != 0;
    (((*(ipa_low_lat_data_ep_cfg)).ipa_ep_cfg).mode).dst = (((120 as i32)) as u32);
    (*(ipa_low_lat_data_ep_cfg)).client = (((120 as i32)) as u32);
    (*(ipa_low_lat_data_ep_cfg)).notify = Some(apps_rmnet_ll_tx_complete_notify);
    (*(ipa_low_lat_data_ep_cfg)).r#priv = ((dev) as *mut core::ffi::c_void);
    (*(ipa_low_lat_data_ep_cfg)).desc_fifo_sz = (((8192 as i32)) as u32);
    ret = ipa_setup_sys_pipe(ipa_low_lat_data_ep_cfg, (((&raw mut (*(rmnet_ll_ipa3_ctx)).apps_to_ipa3_low_lat_data_hdl)) as *mut u32));
    if (ret) != 0 {
        {
            { {
}
_printk(((b"\x013ipa %s:%d failed to config apps low lat dtaa prod pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_low_lat_data_prod_pipe\0".as_ptr()) as *const u8), (578 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to config apps low lat dtaa prod pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_low_lat_data_prod_pipe\0".as_ptr()) as *const u8), (578 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to config apps low lat dtaa prod pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_setup_apps_low_lat_data_prod_pipe\0".as_ptr()) as *const u8), (578 as i32));
                    }
                }
            }
        }
        return ret;
    }
    { let __lp = ((&raw mut (*(rmnet_ll_ipa3_ctx)).pipe_state)) as *mut u8; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u8))); *__lp = __nv; __nv };
    return (0 as i32);
}

// source line 585
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_teardown_apps_low_lat_data_pipes() -> i32 {
    let mut ret: i32 = (0 as i32);
    if (((((((*(rmnet_ll_ipa3_ctx)).state) != ((((2 as i32)) as u32)))) && ((((*(rmnet_ll_ipa3_ctx)).state) != ((((3 as i32)) as u32)))))) && ((((((*(rmnet_ll_ipa3_ctx)).pipe_state) as i32)) == ((0 as i32))))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d rmnet_ll in bad state %d\n\0".as_ptr()) as *const u8), ((b"ipa3_teardown_apps_low_lat_data_pipes\0".as_ptr()) as *const u8), (593 as i32), (*(rmnet_ll_ipa3_ctx)).state) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rmnet_ll in bad state %d\n\0".as_ptr()) as *const u8), ((b"ipa3_teardown_apps_low_lat_data_pipes\0".as_ptr()) as *const u8), (593 as i32), (*(rmnet_ll_ipa3_ctx)).state);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rmnet_ll in bad state %d\n\0".as_ptr()) as *const u8), ((b"ipa3_teardown_apps_low_lat_data_pipes\0".as_ptr()) as *const u8), (593 as i32), (*(rmnet_ll_ipa3_ctx)).state);
                    }
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    if (((((((*(rmnet_ll_ipa3_ctx)).pipe_state) as i32)) == ((2 as i32)))) || ((((*(rmnet_ll_ipa3_ctx)).state) == ((((3 as i32)) as u32))))) {
        if (((*(rmnet_ll_ipa3_ctx)).cb_info).stop_cb).is_some() {
            ((((*(rmnet_ll_ipa3_ctx)).cb_info).stop_cb).unwrap_unchecked())(((*(rmnet_ll_ipa3_ctx)).cb_info).stop_cb_user_data);
        } else {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Invalid stop_cb\n\0".as_ptr()) as *const u8), ((b"ipa3_teardown_apps_low_lat_data_pipes\0".as_ptr()) as *const u8), (602 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Invalid stop_cb\n\0".as_ptr()) as *const u8), ((b"ipa3_teardown_apps_low_lat_data_pipes\0".as_ptr()) as *const u8), (602 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Invalid stop_cb\n\0".as_ptr()) as *const u8), ((b"ipa3_teardown_apps_low_lat_data_pipes\0".as_ptr()) as *const u8), (602 as i32));
                        }
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        if (((*(rmnet_ll_ipa3_ctx)).state) == ((((2 as i32)) as u32))) {
            (*(rmnet_ll_ipa3_ctx)).state = (0 as u32);
        } else {
            (*(rmnet_ll_ipa3_ctx)).state = (((1 as i32)) as u32);
        }
    }
    if ((((((*(rmnet_ll_ipa3_ctx)).pipe_state) as i32)) & ((2 as i32)))) != 0 {
        ret = ipa_teardown_sys_pipe((*(rmnet_ll_ipa3_ctx)).ipa3_to_apps_low_lat_data_hdl);
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Failed to teardown APPS->IPA low lat data pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_teardown_apps_low_lat_data_pipes\0".as_ptr()) as *const u8), (614 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed to teardown APPS->IPA low lat data pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_teardown_apps_low_lat_data_pipes\0".as_ptr()) as *const u8), (614 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed to teardown APPS->IPA low lat data pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_teardown_apps_low_lat_data_pipes\0".as_ptr()) as *const u8), (614 as i32));
                        }
                    }
                }
            }
            return ret;
        }
        (*(rmnet_ll_ipa3_ctx)).ipa3_to_apps_low_lat_data_hdl = ((((1 as i32)).wrapping_neg()) as u32);
        { let __lp = ((&raw mut (*(rmnet_ll_ipa3_ctx)).pipe_state)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((2 as i32)))) as u8))); *__lp = __nv; __nv };
    }
    if ((((((*(rmnet_ll_ipa3_ctx)).pipe_state) as i32)) & ((1 as i32)))) != 0 {
        ret = ipa_teardown_sys_pipe((*(rmnet_ll_ipa3_ctx)).apps_to_ipa3_low_lat_data_hdl);
        if ((ret) < ((0 as i32))) {
            return ret;
            {
                { {
}
_printk(((b"\x013ipa %s:%d Failed to teardown APPS->IPA low lat data pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_teardown_apps_low_lat_data_pipes\0".as_ptr()) as *const u8), (626 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed to teardown APPS->IPA low lat data pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_teardown_apps_low_lat_data_pipes\0".as_ptr()) as *const u8), (626 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed to teardown APPS->IPA low lat data pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_teardown_apps_low_lat_data_pipes\0".as_ptr()) as *const u8), (626 as i32));
                        }
                    }
                }
            }
        }
        (*(rmnet_ll_ipa3_ctx)).apps_to_ipa3_low_lat_data_hdl = ((((1 as i32)).wrapping_neg()) as u32);
        { let __lp = ((&raw mut (*(rmnet_ll_ipa3_ctx)).pipe_state)) as *mut u8; let __old = *__lp; let __nv = (__old & ((((!((1 as i32)))) as u8))); *__lp = __nv; __nv };
    }
    return ret;
}

// source line 634
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_rmnet_ll_xmit(mut skb: *mut sk_buff) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut len: i32 = 0 as i32;
    let mut free_desc: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    '__lbl_out: {
        free_desc = (0 as i32);
        if (!((*(ipa3_ctx)).rmnet_ll_enable)) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d low lat data pipe not supported\n\0".as_ptr()) as *const u8), ((b"ipa_rmnet_ll_xmit\0".as_ptr()) as *const u8), (641 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d low lat data pipe not supported\n\0".as_ptr()) as *const u8), ((b"ipa_rmnet_ll_xmit\0".as_ptr()) as *const u8), (641 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d low lat data pipe not supported\n\0".as_ptr()) as *const u8), ((b"ipa_rmnet_ll_xmit\0".as_ptr()) as *const u8), (641 as i32));
                        }
                    }
                }
            }
            kfree_skb(skb);
            return ((19 as i32)).wrapping_neg();
        }
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(rmnet_ll_ipa3_ctx)).tx_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        if (((*(rmnet_ll_ipa3_ctx)).state) != ((((3 as i32)) as u32))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d bad rmnet_ll state %d\n\0".as_ptr()) as *const u8), ((b"ipa_rmnet_ll_xmit\0".as_ptr()) as *const u8), (650 as i32), (*(rmnet_ll_ipa3_ctx)).state) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad rmnet_ll state %d\n\0".as_ptr()) as *const u8), ((b"ipa_rmnet_ll_xmit\0".as_ptr()) as *const u8), (650 as i32), (*(rmnet_ll_ipa3_ctx)).state);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad rmnet_ll state %d\n\0".as_ptr()) as *const u8), ((b"ipa_rmnet_ll_xmit\0".as_ptr()) as *const u8), (650 as i32), (*(rmnet_ll_ipa3_ctx)).state);
                        }
                    }
                }
            }
            { let __lp = ((&raw mut ((*(rmnet_ll_ipa3_ctx)).stats).tx_pkt_dropped)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            { let __lp = ((&raw mut ((*(rmnet_ll_ipa3_ctx)).stats).tx_byte_dropped)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(skb)).len) as u64)); *__lp = __nv; __nv };
            spin_unlock_irqrestore((((&raw mut (*(rmnet_ll_ipa3_ctx)).tx_lock)) as *mut spinlock), flags);
            kfree_skb(skb);
            return ((22 as i32)).wrapping_neg();
        }
        if (((((!((atomic_read((((((&raw mut (*(rmnet_ll_ipa3_ctx)).under_flow_controlled_state)) as *mut atomic_t)) as *const atomic_t))) != 0))) && (((atomic_read((((((&raw mut ((*(rmnet_ll_ipa3_ctx)).stats).outstanding_pkts)) as *mut atomic_t)) as *const atomic_t))) >= ((0 as i32)))))) && (((((((atomic_read((((((&raw mut ((*(rmnet_ll_ipa3_ctx)).stats).outstanding_pkts)) as *mut atomic_t)) as *const atomic_t))) as u32)).wrapping_add(skb_queue_len((((((&raw mut (*(rmnet_ll_ipa3_ctx)).tx_queue)) as *mut sk_buff_head)) as *const sk_buff_head))))) >= ((((510 as i32)) as u32))))) {
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d IPA LL TX queue full, %d + %d\n\0".as_ptr()) as *const u8), ((b"ipa_rmnet_ll_xmit\0".as_ptr()) as *const u8), (672 as i32), atomic_read((((((&raw mut ((*(rmnet_ll_ipa3_ctx)).stats).outstanding_pkts)) as *mut atomic_t)) as *const atomic_t)), skb_queue_len((((((&raw mut (*(rmnet_ll_ipa3_ctx)).tx_queue)) as *mut sk_buff_head)) as *const sk_buff_head)));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d IPA LL TX queue full, %d + %d\n\0".as_ptr()) as *const u8), ((b"ipa_rmnet_ll_xmit\0".as_ptr()) as *const u8), (672 as i32), atomic_read((((((&raw mut ((*(rmnet_ll_ipa3_ctx)).stats).outstanding_pkts)) as *mut atomic_t)) as *const atomic_t)), skb_queue_len((((((&raw mut (*(rmnet_ll_ipa3_ctx)).tx_queue)) as *mut sk_buff_head)) as *const sk_buff_head)));
                        }
                    }
                }
            }
            atomic_set((((&raw mut (*(rmnet_ll_ipa3_ctx)).under_flow_controlled_state)) as *mut atomic_t), (1 as i32));
            spin_unlock_irqrestore((((&raw mut (*(rmnet_ll_ipa3_ctx)).tx_lock)) as *mut spinlock), flags);
            return ((11 as i32)).wrapping_neg();
        }
        if ((skb_queue_len((((((&raw mut (*(rmnet_ll_ipa3_ctx)).tx_queue)) as *mut sk_buff_head)) as *const sk_buff_head))) != ((0 as u32))) {
            skb_queue_tail((((&raw mut (*(rmnet_ll_ipa3_ctx)).tx_queue)) as *mut sk_buff_head), skb);
            free_desc = (((((((510 as i32)) as u32)).wrapping_sub(((((atomic_read((((((&raw mut ((*(rmnet_ll_ipa3_ctx)).stats).outstanding_pkts)) as *mut atomic_t)) as *const atomic_t))) as u32)).wrapping_add(skb_queue_len((((((&raw mut (*(rmnet_ll_ipa3_ctx)).tx_queue)) as *mut sk_buff_head)) as *const sk_buff_head))))))) as i32);
            spin_unlock_irqrestore((((&raw mut (*(rmnet_ll_ipa3_ctx)).tx_lock)) as *mut spinlock), flags);
            return (if ((free_desc) > ((0 as i32))) { free_desc } else { (0 as i32) });
        }
        if (atomic_read((((((&raw mut (*(ipa3_ctx)).is_suspend_mode_enabled)) as *mut atomic_t)) as *const atomic_t))) != 0 {
            { {
}
_printk(((b"\x013ipa %s:%d User %s sent data in suspend mode.\n\0".as_ptr()) as *const u8), ((b"ipa_rmnet_ll_xmit\0".as_ptr()) as *const u8), (691 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d User %s sent data in suspend mode.\n\0".as_ptr()) as *const u8), ((b"ipa_rmnet_ll_xmit\0".as_ptr()) as *const u8), (691 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d User %s sent data in suspend mode.\n\0".as_ptr()) as *const u8), ((b"ipa_rmnet_ll_xmit\0".as_ptr()) as *const u8), (691 as i32), (((&raw mut (*(get_current())).comm)) as *mut u8));
                    }
                }
            }
        }
        ret = ipa_pm_activate((*(rmnet_ll_ipa3_ctx)).rmnet_ll_pm_hdl);
        if ((ret) == (((115 as i32)).wrapping_neg())) {
            skb_queue_tail((((&raw mut (*(rmnet_ll_ipa3_ctx)).tx_queue)) as *mut sk_buff_head), skb);
            queue_delayed_work((*(rmnet_ll_ipa3_ctx)).wq, (((&raw mut (rmnet_ll_wakeup_work))) as *mut delayed_work), (0 as u64));
            free_desc = (((((((510 as i32)) as u32)).wrapping_sub(((((atomic_read((((((&raw mut ((*(rmnet_ll_ipa3_ctx)).stats).outstanding_pkts)) as *mut atomic_t)) as *const atomic_t))) as u32)).wrapping_add(skb_queue_len((((((&raw mut (*(rmnet_ll_ipa3_ctx)).tx_queue)) as *mut sk_buff_head)) as *const sk_buff_head))))))) as i32);
            spin_unlock_irqrestore((((&raw mut (*(rmnet_ll_ipa3_ctx)).tx_lock)) as *mut spinlock), flags);
            return (if ((free_desc) > ((0 as i32))) { free_desc } else { (0 as i32) });
        } else {
            if (ret) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d [%s] fatal: ipa pm activate failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_rmnet_ll_xmit\0".as_ptr()) as *const u8), (711 as i32), ((b"ipa_rmnet_ll_xmit\0".as_ptr()) as *const u8), ret) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d [%s] fatal: ipa pm activate failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_rmnet_ll_xmit\0".as_ptr()) as *const u8), (711 as i32), ((b"ipa_rmnet_ll_xmit\0".as_ptr()) as *const u8), ret);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d [%s] fatal: ipa pm activate failed %d\n\0".as_ptr()) as *const u8), ((b"ipa_rmnet_ll_xmit\0".as_ptr()) as *const u8), (711 as i32), ((b"ipa_rmnet_ll_xmit\0".as_ptr()) as *const u8), ret);
                            }
                        }
                    }
                }
                { let __lp = ((&raw mut ((*(rmnet_ll_ipa3_ctx)).stats).tx_pkt_dropped)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                { let __lp = ((&raw mut ((*(rmnet_ll_ipa3_ctx)).stats).tx_byte_dropped)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(skb)).len) as u64)); *__lp = __nv; __nv };
                spin_unlock_irqrestore((((&raw mut (*(rmnet_ll_ipa3_ctx)).tx_lock)) as *mut spinlock), flags);
                kfree_skb(skb);
                return ((1 as i32)).wrapping_neg();
            }
        }
        spin_unlock_irqrestore((((&raw mut (*(rmnet_ll_ipa3_ctx)).tx_lock)) as *mut spinlock), flags);
        len = (((*(skb)).len) as i32);
        ret = ipa_tx_dp((((120 as i32)) as u32), skb, (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_tx_meta));
        if (ret) != 0 {
            if ((ret) == (((32 as i32)).wrapping_neg())) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d Low lat data fatal: pipe is not valid\n\0".as_ptr()) as *const u8), ((b"ipa_rmnet_ll_xmit\0".as_ptr()) as *const u8), (730 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Low lat data fatal: pipe is not valid\n\0".as_ptr()) as *const u8), ((b"ipa_rmnet_ll_xmit\0".as_ptr()) as *const u8), (730 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Low lat data fatal: pipe is not valid\n\0".as_ptr()) as *const u8), ((b"ipa_rmnet_ll_xmit\0".as_ptr()) as *const u8), (730 as i32));
                            }
                        }
                    }
                }
                {
                    {
                        (1 as i32);
                        flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(rmnet_ll_ipa3_ctx)).tx_lock)) as *mut spinlock)));
                    }
                    {
                    }
                    {
                    }
                }
                { let __lp = ((&raw mut ((*(rmnet_ll_ipa3_ctx)).stats).tx_pkt_dropped)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                { let __lp = ((&raw mut ((*(rmnet_ll_ipa3_ctx)).stats).tx_byte_dropped)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(skb)).len) as u64)); *__lp = __nv; __nv };
                spin_unlock_irqrestore((((&raw mut (*(rmnet_ll_ipa3_ctx)).tx_lock)) as *mut spinlock), flags);
                kfree_skb(skb);
                return ret;
            }
            {
                {
                    (1 as i32);
                    flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(rmnet_ll_ipa3_ctx)).tx_lock)) as *mut spinlock)));
                }
                {
                }
                {
                }
            }
            skb_queue_head((((&raw mut (*(rmnet_ll_ipa3_ctx)).tx_queue)) as *mut sk_buff_head), skb);
            queue_delayed_work((*(rmnet_ll_ipa3_ctx)).wq, (((&raw mut (rmnet_ll_wakeup_work))) as *mut delayed_work), (0 as u64));
            free_desc = (((((((510 as i32)) as u32)).wrapping_sub(((((atomic_read((((((&raw mut ((*(rmnet_ll_ipa3_ctx)).stats).outstanding_pkts)) as *mut atomic_t)) as *const atomic_t))) as u32)).wrapping_add(skb_queue_len((((((&raw mut (*(rmnet_ll_ipa3_ctx)).tx_queue)) as *mut sk_buff_head)) as *const sk_buff_head))))))) as i32);
            break '__lbl_out;
        }
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(rmnet_ll_ipa3_ctx)).tx_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        atomic_inc((((&raw mut ((*(rmnet_ll_ipa3_ctx)).stats).outstanding_pkts)) as *mut atomic_t));
        free_desc = (((((((510 as i32)) as u32)).wrapping_sub(((((atomic_read((((((&raw mut ((*(rmnet_ll_ipa3_ctx)).stats).outstanding_pkts)) as *mut atomic_t)) as *const atomic_t))) as u32)).wrapping_add(skb_queue_len((((((&raw mut (*(rmnet_ll_ipa3_ctx)).tx_queue)) as *mut sk_buff_head)) as *const sk_buff_head))))))) as i32);
        { let __lp = ((&raw mut ((*(rmnet_ll_ipa3_ctx)).stats).tx_pkt_sent)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        { let __lp = ((&raw mut ((*(rmnet_ll_ipa3_ctx)).stats).tx_byte_sent)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as u64)); *__lp = __nv; __nv };
    } // label: out
    if ((atomic_read((((((&raw mut ((*(rmnet_ll_ipa3_ctx)).stats).outstanding_pkts)) as *mut atomic_t)) as *const atomic_t))) == ((0 as i32))) {
        ipa_pm_deferred_deactivate((*(rmnet_ll_ipa3_ctx)).rmnet_ll_pm_hdl);
    }
    spin_unlock_irqrestore((((&raw mut (*(rmnet_ll_ipa3_ctx)).tx_lock)) as *mut spinlock), flags);
    return (if ((free_desc) > ((0 as i32))) { free_desc } else { (0 as i32) });
    0 as i32
}

// source line 768
unsafe extern "C" fn rmnet_ll_wakeup_ipa(mut work: *mut work_struct) {
    let mut ret: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut len: i32 = 0 as i32;
    '__lbl_out: {
        '__lbl_delayed_work: {
            len = (0 as i32);
            ret = ipa_pm_activate_sync((*(rmnet_ll_ipa3_ctx)).rmnet_ll_pm_hdl);
            if (ret) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d [%s] fatal: ipa pm activate failed %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ll_wakeup_ipa\0".as_ptr()) as *const u8), (779 as i32), ((b"rmnet_ll_wakeup_ipa\0".as_ptr()) as *const u8), ret) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d [%s] fatal: ipa pm activate failed %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ll_wakeup_ipa\0".as_ptr()) as *const u8), (779 as i32), ((b"rmnet_ll_wakeup_ipa\0".as_ptr()) as *const u8), ret);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d [%s] fatal: ipa pm activate failed %d\n\0".as_ptr()) as *const u8), ((b"rmnet_ll_wakeup_ipa\0".as_ptr()) as *const u8), (779 as i32), ((b"rmnet_ll_wakeup_ipa\0".as_ptr()) as *const u8), ret);
                            }
                        }
                    }
                }
                queue_delayed_work((*(rmnet_ll_ipa3_ctx)).wq, (((&raw mut (rmnet_ll_wakeup_work))) as *mut delayed_work), msecs_to_jiffies((((1 as i32)) as u32)));
                return;
            }
            {
                {
                    (1 as i32);
                    flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(rmnet_ll_ipa3_ctx)).tx_lock)) as *mut spinlock)));
                }
                {
                }
                {
                }
            }
            '__kf_loop_1: while ((skb_queue_len((((((&raw mut (*(rmnet_ll_ipa3_ctx)).tx_queue)) as *mut sk_buff_head)) as *const sk_buff_head))) > ((0 as u32))) {
                skb = skb_dequeue((((&raw mut (*(rmnet_ll_ipa3_ctx)).tx_queue)) as *mut sk_buff_head));
                if ((skb) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff))) {
                    continue '__kf_loop_1;
                }
                len = (((*(skb)).len) as i32);
                spin_unlock_irqrestore((((&raw mut (*(rmnet_ll_ipa3_ctx)).tx_lock)) as *mut spinlock), flags);
                ret = ipa_tx_dp((((120 as i32)) as u32), skb, (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_tx_meta));
                if (ret) != 0 {
                    if ((ret) == (((32 as i32)).wrapping_neg())) {
                        {
                            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"rmnet_ll_wakeup_ipa\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Low lat data fatal: pipe is not valid\n\0".as_ptr()) as *const u8), ((b"rmnet_ll_wakeup_ipa\0".as_ptr()) as *const u8), (802 as i32)) };
}
 };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Low lat data fatal: pipe is not valid\n\0".as_ptr()) as *const u8), ((b"rmnet_ll_wakeup_ipa\0".as_ptr()) as *const u8), (802 as i32));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Low lat data fatal: pipe is not valid\n\0".as_ptr()) as *const u8), ((b"rmnet_ll_wakeup_ipa\0".as_ptr()) as *const u8), (802 as i32));
                                    }
                                }
                            }
                        }
                        {
                            {
                                (1 as i32);
                                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(rmnet_ll_ipa3_ctx)).tx_lock)) as *mut spinlock)));
                            }
                            {
                            }
                            {
                            }
                        }
                        { let __lp = ((&raw mut ((*(rmnet_ll_ipa3_ctx)).stats).tx_pkt_dropped)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                        { let __lp = ((&raw mut ((*(rmnet_ll_ipa3_ctx)).stats).tx_byte_dropped)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(skb)).len) as u64)); *__lp = __nv; __nv };
                        kfree_skb(skb);
                        continue '__kf_loop_1;
                    }
                    {
                        {
                            (1 as i32);
                            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(rmnet_ll_ipa3_ctx)).tx_lock)) as *mut spinlock)));
                        }
                        {
                        }
                        {
                        }
                    }
                    skb_queue_head((((&raw mut (*(rmnet_ll_ipa3_ctx)).tx_queue)) as *mut sk_buff_head), skb);
                    spin_unlock_irqrestore((((&raw mut (*(rmnet_ll_ipa3_ctx)).tx_lock)) as *mut spinlock), flags);
                    break '__lbl_delayed_work;
                }
                atomic_inc((((&raw mut ((*(rmnet_ll_ipa3_ctx)).stats).outstanding_pkts)) as *mut atomic_t));
                {
                    {
                        (1 as i32);
                        flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(rmnet_ll_ipa3_ctx)).tx_lock)) as *mut spinlock)));
                    }
                    {
                    }
                    {
                    }
                }
                { let __lp = ((&raw mut ((*(rmnet_ll_ipa3_ctx)).stats).tx_pkt_sent)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                { let __lp = ((&raw mut ((*(rmnet_ll_ipa3_ctx)).stats).tx_byte_sent)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as u64)); *__lp = __nv; __nv };
            }
            spin_unlock_irqrestore((((&raw mut (*(rmnet_ll_ipa3_ctx)).tx_lock)) as *mut spinlock), flags);
            break '__lbl_out;
        } // label: delayed_work
        queue_delayed_work((*(rmnet_ll_ipa3_ctx)).wq, (((&raw mut (rmnet_ll_wakeup_work))) as *mut delayed_work), msecs_to_jiffies((((1 as i32)) as u32)));
    } // label: out
    if ((atomic_read((((((&raw mut ((*(rmnet_ll_ipa3_ctx)).stats).outstanding_pkts)) as *mut atomic_t)) as *const atomic_t))) == ((0 as i32))) {
        ipa_pm_deferred_deactivate((*(rmnet_ll_ipa3_ctx)).rmnet_ll_pm_hdl);
    }
}

// source line 848
unsafe extern "C" fn apps_rmnet_ll_tx_complete_notify(mut r#priv: *mut core::ffi::c_void, mut evt: u32, mut data: u64) {
    let mut skb: *mut sk_buff = ((data) as *mut sk_buff);
    let mut flags: u64 = 0 as u64;
    let mut pending_credits: u32 = (0 as u32);
    if ((evt) != ((((1 as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d unsupported evt on Tx callback, Drop the packet\n\0".as_ptr()) as *const u8), ((b"apps_rmnet_ll_tx_complete_notify\0".as_ptr()) as *const u8), (856 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d unsupported evt on Tx callback, Drop the packet\n\0".as_ptr()) as *const u8), ((b"apps_rmnet_ll_tx_complete_notify\0".as_ptr()) as *const u8), (856 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d unsupported evt on Tx callback, Drop the packet\n\0".as_ptr()) as *const u8), ((b"apps_rmnet_ll_tx_complete_notify\0".as_ptr()) as *const u8), (856 as i32));
                    }
                }
            }
        }
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(rmnet_ll_ipa3_ctx)).tx_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        { let __lp = ((&raw mut ((*(rmnet_ll_ipa3_ctx)).stats).tx_pkt_dropped)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        { let __lp = ((&raw mut ((*(rmnet_ll_ipa3_ctx)).stats).tx_byte_dropped)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add((((*(skb)).len) as u64)); *__lp = __nv; __nv };
        spin_unlock_irqrestore((((&raw mut (*(rmnet_ll_ipa3_ctx)).tx_lock)) as *mut spinlock), flags);
        dev_kfree_skb_any(skb);
        return;
    }
    dev_kfree_skb_any(skb);
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(rmnet_ll_ipa3_ctx)).tx_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    atomic_dec((((&raw mut ((*(rmnet_ll_ipa3_ctx)).stats).outstanding_pkts)) as *mut atomic_t));
    if ((atomic_read((((((&raw mut ((*(rmnet_ll_ipa3_ctx)).stats).outstanding_pkts)) as *mut atomic_t)) as *const atomic_t))) == ((0 as i32))) {
        ipa_pm_deferred_deactivate((*(rmnet_ll_ipa3_ctx)).rmnet_ll_pm_hdl);
    }
    if (atomic_read((((((&raw mut (*(rmnet_ll_ipa3_ctx)).under_flow_controlled_state)) as *mut atomic_t)) as *const atomic_t))) != 0 {
        pending_credits = ((((atomic_read((((((&raw mut ((*(rmnet_ll_ipa3_ctx)).stats).outstanding_pkts)) as *mut atomic_t)) as *const atomic_t))) as u32)).wrapping_add(skb_queue_len((((((&raw mut (*(rmnet_ll_ipa3_ctx)).tx_queue)) as *mut sk_buff_head)) as *const sk_buff_head))));
        if (((((((510 as i32)) as u32)) >= (pending_credits))) && ((((((((510 as i32)) as u32)).wrapping_sub(pending_credits))) >= ((*(rmnet_ll_ipa3_ctx)).free_credit_thrshld)))) {
            atomic_set((((&raw mut (*(rmnet_ll_ipa3_ctx)).under_flow_controlled_state)) as *mut atomic_t), (0 as i32));
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d IPA LL flow control lifted, %d + %d, %d\n\0".as_ptr()) as *const u8), ((b"apps_rmnet_ll_tx_complete_notify\0".as_ptr()) as *const u8), (893 as i32), atomic_read((((((&raw mut ((*(rmnet_ll_ipa3_ctx)).stats).outstanding_pkts)) as *mut atomic_t)) as *const atomic_t)), skb_queue_len((((((&raw mut (*(rmnet_ll_ipa3_ctx)).tx_queue)) as *mut sk_buff_head)) as *const sk_buff_head)), atomic_read((((((&raw mut (*(rmnet_ll_ipa3_ctx)).under_flow_controlled_state)) as *mut atomic_t)) as *const atomic_t)));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d IPA LL flow control lifted, %d + %d, %d\n\0".as_ptr()) as *const u8), ((b"apps_rmnet_ll_tx_complete_notify\0".as_ptr()) as *const u8), (893 as i32), atomic_read((((((&raw mut ((*(rmnet_ll_ipa3_ctx)).stats).outstanding_pkts)) as *mut atomic_t)) as *const atomic_t)), skb_queue_len((((((&raw mut (*(rmnet_ll_ipa3_ctx)).tx_queue)) as *mut sk_buff_head)) as *const sk_buff_head)), atomic_read((((((&raw mut (*(rmnet_ll_ipa3_ctx)).under_flow_controlled_state)) as *mut atomic_t)) as *const atomic_t)));
                        }
                    }
                }
            }
            spin_unlock_irqrestore((((&raw mut (*(rmnet_ll_ipa3_ctx)).tx_lock)) as *mut spinlock), flags);
            if (((*(rmnet_ll_ipa3_ctx)).cb_info).rx_notify_cb).is_some() {
                ((((*(rmnet_ll_ipa3_ctx)).cb_info).rx_notify_cb).unwrap_unchecked())((((((2 as i32)) as u64)) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            }
        } else {
            spin_unlock_irqrestore((((&raw mut (*(rmnet_ll_ipa3_ctx)).tx_lock)) as *mut spinlock), flags);
        }
    } else {
        spin_unlock_irqrestore((((&raw mut (*(rmnet_ll_ipa3_ctx)).tx_lock)) as *mut spinlock), flags);
    }
}

// source line 920
unsafe extern "C" fn apps_rmnet_ll_receive_notify(mut r#priv: *mut core::ffi::c_void, mut evt: u32, mut data: u64) {
    let mut rx_notify_cb_rx_data: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut low_lat_data: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut len: i32 = 0 as i32;
    '__lbl_fail: {
        low_lat_data = ((data) as *mut sk_buff);
        if ((low_lat_data) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff))) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Rx packet is invalid\0".as_ptr()) as *const u8), ((b"apps_rmnet_ll_receive_notify\0".as_ptr()) as *const u8), (929 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Rx packet is invalid\0".as_ptr()) as *const u8), ((b"apps_rmnet_ll_receive_notify\0".as_ptr()) as *const u8), (929 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Rx packet is invalid\0".as_ptr()) as *const u8), ((b"apps_rmnet_ll_receive_notify\0".as_ptr()) as *const u8), (929 as i32));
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
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Rx packet was received\0".as_ptr()) as *const u8), ((b"apps_rmnet_ll_receive_notify\0".as_ptr()) as *const u8), (934 as i32));
                    }
                }
            }
            rx_notify_cb_rx_data = ((data) as *mut core::ffi::c_void);
            if (((*(rmnet_ll_ipa3_ctx)).cb_info).rx_notify_cb).is_some() {
                ((((*(rmnet_ll_ipa3_ctx)).cb_info).rx_notify_cb).unwrap_unchecked())((((((1 as i32)) as u64)) as *mut core::ffi::c_void), rx_notify_cb_rx_data);
            } else {
                break '__lbl_fail;
            }
            { let __lp = ((&raw mut ((*(rmnet_ll_ipa3_ctx)).stats).rx_pkt_rcvd)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            { let __lp = ((&raw mut ((*(rmnet_ll_ipa3_ctx)).stats).rx_byte_rcvd)) as *mut u64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as u64)); *__lp = __nv; __nv };
        } else {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Invalid evt %d received in rmnet_ll\n\0".as_ptr()) as *const u8), ((b"apps_rmnet_ll_receive_notify\0".as_ptr()) as *const u8), (946 as i32), evt) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Invalid evt %d received in rmnet_ll\n\0".as_ptr()) as *const u8), ((b"apps_rmnet_ll_receive_notify\0".as_ptr()) as *const u8), (946 as i32), evt);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Invalid evt %d received in rmnet_ll\n\0".as_ptr()) as *const u8), ((b"apps_rmnet_ll_receive_notify\0".as_ptr()) as *const u8), (946 as i32), evt);
                        }
                    }
                }
            }
            break '__lbl_fail;
        }
        return;
    } // label: fail
    kfree_skb(low_lat_data);
    { let __lp = ((&raw mut ((*(rmnet_ll_ipa3_ctx)).stats).rx_pkt_dropped)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
}

// source line 957
unsafe extern "C" fn ipa3_rmnet_ll_register_pm_client() -> i32 {
    let mut result: i32 = 0 as i32;
    let mut pm_reg: ipa_pm_register_params = core::mem::zeroed::<ipa_pm_register_params>();
    memset((((((&raw mut (pm_reg))) as *mut ipa_pm_register_params)) as *mut core::ffi::c_void), (0 as i32), (32u64));
    (pm_reg).name = ((b"rmnet_ll\0".as_ptr()) as *const u8);
    (pm_reg).group = (((1 as i32)) as u32);
    result = ipa_pm_register((((&raw mut (pm_reg))) as *mut ipa_pm_register_params), (((&raw mut (*(rmnet_ll_ipa3_ctx)).rmnet_ll_pm_hdl)) as *mut u32));
    if (result) != 0 {
        {
            { {
}
_printk(((b"\x013ipa %s:%d failed to create IPA PM client %d\n\0".as_ptr()) as *const u8), ((b"ipa3_rmnet_ll_register_pm_client\0".as_ptr()) as *const u8), (967 as i32), result) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to create IPA PM client %d\n\0".as_ptr()) as *const u8), ((b"ipa3_rmnet_ll_register_pm_client\0".as_ptr()) as *const u8), (967 as i32), result);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to create IPA PM client %d\n\0".as_ptr()) as *const u8), ((b"ipa3_rmnet_ll_register_pm_client\0".as_ptr()) as *const u8), (967 as i32), result);
                    }
                }
            }
        }
        return result;
    }
    {
        { {
}
_printk(((b"\x013ipa %s:%d %s register done\n\0".as_ptr()) as *const u8), ((b"ipa3_rmnet_ll_register_pm_client\0".as_ptr()) as *const u8), (971 as i32), (pm_reg).name) };
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d %s register done\n\0".as_ptr()) as *const u8), ((b"ipa3_rmnet_ll_register_pm_client\0".as_ptr()) as *const u8), (971 as i32), (pm_reg).name);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d %s register done\n\0".as_ptr()) as *const u8), ((b"ipa3_rmnet_ll_register_pm_client\0".as_ptr()) as *const u8), (971 as i32), (pm_reg).name);
                }
            }
        }
    }
    return (0 as i32);
}

// source line 976
unsafe extern "C" fn ipa3_rmnet_ll_deregister_pm_client() {
    ipa_pm_deactivate_sync((*(rmnet_ll_ipa3_ctx)).rmnet_ll_pm_hdl);
    ipa_pm_deregister((*(rmnet_ll_ipa3_ctx)).rmnet_ll_pm_hdl);
}

