// ===========================================================================
// LAYER 1: Module Core Logic — wlan_logging_sock_svc
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/utils/logging/src/wlan_logging_sock_svc.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_qca_cld3_wcn7750_c1_t52_init_completion"]
    fn init_completion(x: *mut completion);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    #[unsafe(no_mangle)]
    pub static mut panic_wifilog_ratelimit: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (600 as i32);
__init.burst = (500 as i32);
__init.flags = (0 as u32);
__init } };
    #[unsafe(no_mangle)]
    pub static mut gwlan_logging: wlan_logging = unsafe { core::mem::zeroed() };
    pub static mut gpkt_stats_buffers: *mut pkt_stats_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pkt_stats_msg);
    pub static mut gplog_msg: [log_msg; 256] = [unsafe { core::mem::zeroed() }; 256];
    pub static mut panic_nb: notifier_block = unsafe { { let mut __init: notifier_block = core::mem::zeroed();
__init.notifier_call = Some(wlan_logging_panic_handler);
__init } };
    pub static mut gtx_count: u8 = 0 as u8;
    pub static mut grx_count: u8 = 0 as u8;
}
pub use __globals::panic_wifilog_ratelimit;
pub use __globals::gwlan_logging;
use __globals::gpkt_stats_buffers;
use __globals::gplog_msg;
use __globals::panic_nb;
use __globals::gtx_count;
use __globals::grx_count;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_set_console_log_levels: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_set_console_log_levels ; .previous");

// source line 263
#[inline(always)]
unsafe extern "C" fn allocate_log_msg_buffer() -> u32 {
    qdf_minidump_log((((((&raw mut (gwlan_logging))) as *mut wlan_logging)) as *mut core::ffi::c_void), (376u64), ((b"gwlan_logging\0".as_ptr()) as *const u8));
    qdf_minidump_log((((((&raw mut (gplog_msg))) as *mut log_msg)) as *mut core::ffi::c_void), (532480u64), ((b"wlan_logs\0".as_ptr()) as *const u8));
    qdf_ssr_driver_dump_register_region(((b"gwlan_logging\0".as_ptr()) as *mut u8), (((((&raw mut (gwlan_logging))) as *mut wlan_logging)) as *mut core::ffi::c_void), (376u64));
    qdf_ssr_driver_dump_register_region(((b"wlan_logs\0".as_ptr()) as *mut u8), (((((&raw mut (gplog_msg))) as *mut log_msg)) as *mut core::ffi::c_void), (532480u64));
    return (0 as u32);
}

// source line 275
#[inline(always)]
unsafe extern "C" fn free_log_msg_buffer() {
    qdf_ssr_driver_dump_unregister_region(((b"wlan_logs\0".as_ptr()) as *mut u8));
    qdf_ssr_driver_dump_unregister_region(((b"gwlan_logging\0".as_ptr()) as *mut u8));
    qdf_minidump_remove((((((&raw mut (gplog_msg))) as *mut log_msg)) as *mut core::ffi::c_void), (532480u64), ((b"wlan_logs\0".as_ptr()) as *const u8));
    qdf_minidump_remove((((((&raw mut (gwlan_logging))) as *mut wlan_logging)) as *mut core::ffi::c_void), (376u64), ((b"gwlan_logging\0".as_ptr()) as *const u8));
}

// source line 286
unsafe extern "C" fn wlan_queue_logmsg_for_app() -> i32 {
    let mut ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: i32 = (0 as i32);
    ptr = (((((((&raw mut (*((gwlan_logging).pcur_node)).logbuf)) as *mut u8)).wrapping_offset(((4u64)) as isize))) as *mut u8);
    (*(ptr).wrapping_offset(((*((gwlan_logging).pcur_node)).filled_length) as isize)) = (0 as u8);
    (*((((((&raw mut (*((gwlan_logging).pcur_node)).logbuf)) as *mut u8)) as *mut u16))) = (((89 as i32)) as u16);
    (*(((((((&raw mut (*((gwlan_logging).pcur_node)).logbuf)) as *mut u8)).wrapping_offset(((2 as i32)) as isize)) as *mut u16))) = (((*((gwlan_logging).pcur_node)).filled_length) as u16);
    list_add_tail((((&raw mut (*((gwlan_logging).pcur_node)).node)) as *mut list_head), (((&raw mut (gwlan_logging).filled_list)) as *mut list_head));
    if (!((list_empty((((((&raw mut (gwlan_logging).free_list)) as *mut list_head)) as *const list_head))) != 0)) {
        (gwlan_logging).pcur_node = ((((gwlan_logging).free_list).next) as *mut log_msg);
        list_del_init(((gwlan_logging).free_list).next);
    } else {
        if (!((list_empty((((((&raw mut (gwlan_logging).filled_list)) as *mut list_head)) as *const list_head))) != 0)) {
            (gwlan_logging).pcur_node = ((((gwlan_logging).filled_list).next) as *mut log_msg);
            { let __lp = ((&raw mut (gwlan_logging).drop_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
            list_del_init(((gwlan_logging).filled_list).next);
            ret = (1 as i32);
        }
    }
    (*((gwlan_logging).pcur_node)).filled_length = (0 as u32);
    return ret;
}

// source line 322
unsafe extern "C" fn current_process_name() -> *const u8 {
    if (((((preempt_count()) as u64)) & ((251658240 as u64)))) != 0 {
        return ((b"irq\0".as_ptr()) as *const u8);
    }
    if (((((preempt_count()) as u64)) & ((65280 as u64)))) != 0 {
        return ((b"soft_irq\0".as_ptr()) as *const u8);
    }
    return (((((&raw mut (*(get_current())).comm)) as *mut u8)) as *const u8);
}

// source line 352
unsafe extern "C" fn wlan_add_user_log_time_stamp(mut tbuf: *mut u8, mut tbuf_sz: u64, mut ts: u64) -> i32 {
    let mut time_buf: [u8; 20] = core::mem::zeroed::<[u8; 20]>();
    qdf_get_time_of_the_day_in_hr_min_sec_usec((((&raw mut (time_buf))) as *mut u8), (((20u64)) as i32));
    return scnprintf(tbuf, tbuf_sz, ((b"[%.6s][0x%llx]%s\0".as_ptr()) as *const u8), current_process_name(), ts, (((&raw mut (time_buf))) as *mut u8));
}

// source line 371
#[inline(always)]
unsafe extern "C" fn wlan_panic_on_excessive_logging() {
}

// source line 388
#[inline(always)]
unsafe extern "C" fn log_to_console(mut level: u32, mut timestamp: *const u8, mut msg: *const u8) {
    match ((level) as i128) {
        1 => '__kf_sw_1: {
            { {
}
_printk(((b"\x011%s %s\n\0".as_ptr()) as *const u8), timestamp, msg) };
            wlan_panic_on_excessive_logging();
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            { {
}
_printk(((b"\x013%s %s\n\0".as_ptr()) as *const u8), timestamp, msg) };
            wlan_panic_on_excessive_logging();
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            { {
}
_printk(((b"\x014%s %s\n\0".as_ptr()) as *const u8), timestamp, msg) };
            wlan_panic_on_excessive_logging();
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            { {
}
_printk(((b"\x016%s %s\n\0".as_ptr()) as *const u8), timestamp, msg) };
            wlan_panic_on_excessive_logging();
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            break '__kf_sw_1;
        },
    }
}

// source line 418
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_log_to_user(mut log_level: u32, mut to_be_sent: *mut u8, mut length: i32) -> i32 {
    let mut ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut tbuf: [u8; 60] = core::mem::zeroed::<[u8; 60]>();
    let mut tlen: i32 = 0 as i32;
    let mut total_log_len: i32 = 0 as i32;
    let mut pfilled_length: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut wake_up_thread: bool = ((0 as i32)) != 0;
    let mut flags: u64 = 0 as u64;
    let mut ts: u64 = qdf_get_log_timestamp();
    tlen = wlan_add_user_log_time_stamp((((&raw mut (tbuf))) as *mut u8), (60u64), ts);
    if (!((gwlan_logging).is_active)) {
        log_to_console(log_level, (((((&raw mut (tbuf))) as *mut u8)) as *const u8), ((to_be_sent) as *const u8));
        return (0 as i32);
    }
    total_log_len = ((((((length).wrapping_add(tlen))).wrapping_add((1 as i32)))).wrapping_add((1 as i32)));
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (gwlan_logging).spin_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if (!(!((gwlan_logging).pcur_node).is_null())) {
        spin_unlock_irqrestore((((&raw mut (gwlan_logging).spin_lock)) as *mut spinlock), flags);
        return ((5 as i32)).wrapping_neg();
    }
    pfilled_length = (((&raw mut (*((gwlan_logging).pcur_node)).filled_length)) as *mut u32);
    if (((((((2048 as i32)) as u64)).wrapping_sub((((((*(pfilled_length))) as u64)).wrapping_add((24u64)))))) < (((total_log_len) as u64))) {
        wake_up_thread = ((1 as i32)) != 0;
        wlan_queue_logmsg_for_app();
        pfilled_length = (((&raw mut (*((gwlan_logging).pcur_node)).filled_length)) as *mut u32);
    }
    ptr = (((((((&raw mut (*((gwlan_logging).pcur_node)).logbuf)) as *mut u8)).wrapping_offset(((4u64)) as isize))) as *mut u8);
    if core::hint::unlikely((((((2048 as i32)) as u64)) < ((((24u64)).wrapping_add(((total_log_len) as u64)))))) {
        length = (((((((2024 as u64)).wrapping_sub(((tlen) as u64)))).wrapping_sub((((2 as i32)) as u64)))) as i32);
        {
            {
            }
        }
    }
    memcpy(((((((ptr).wrapping_offset(((*(pfilled_length))) as isize))) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (tbuf))) as *mut u8)) as *const core::ffi::c_void), ((tlen) as u64));
    memcpy(((((((ptr).wrapping_offset(((((*(pfilled_length))).wrapping_add(((tlen) as u32)))) as isize))) as *mut u8)) as *mut core::ffi::c_void), ((to_be_sent) as *const core::ffi::c_void), ((length) as u64));
    { let __lp = (pfilled_length) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((((tlen).wrapping_add(length))) as u32)); *__lp = __nv; __nv };
    (*(ptr).wrapping_offset(((*(pfilled_length))) as isize)) = (((10 as i32)) as u8);
    { let __lp = (pfilled_length) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
    spin_unlock_irqrestore((((&raw mut (gwlan_logging).spin_lock)) as *mut spinlock), flags);
    if wake_up_thread {
        qdf_atomic_set_bit((1 as i32), (((((&raw mut (gwlan_logging).event_flag)) as *mut u64)) as *mut u64));
        __wake_up((((&raw mut (gwlan_logging).wait_queue)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    }
    if ((((((gwlan_logging).console_log_levels) as u64)) & ((((1 as u64)) << ((log_level) as u32))))) != 0 {
        log_to_console(log_level, (((((&raw mut (tbuf))) as *mut u8)) as *const u8), ((to_be_sent) as *const u8));
    }
    return (0 as i32);
}

// source line 508
unsafe extern "C" fn nl_srv_bcast_host_logs(mut skb: *mut sk_buff) -> i32 {
    return nl_srv_bcast(skb, (1 as i32), (28 as i32));
}

// source line 526
unsafe extern "C" fn pkt_stats_fill_headers(mut skb: *mut sk_buff) -> i32 {
    let mut cds_pktlog: host_log_pktlog_info = core::mem::zeroed::<host_log_pktlog_info>();
    let mut cds_pkt_size: i32 = (((24u64)) as i32);
    let mut msg_header: sAniNlMsg = core::mem::zeroed::<sAniNlMsg>();
    let mut extra_header_len: i32 = 0 as i32;
    let mut nl_payload_len: i32 = 0 as i32;
    static mut nlmsg_seq: i32 = 0 as i32;
    let mut diag_type: i32 = 0 as i32;
    qdf_mem_zero((((((&raw mut (cds_pktlog))) as *mut host_log_pktlog_info)) as *mut core::ffi::c_void), ((cds_pkt_size) as u32));
    (cds_pktlog).version = (((1 as i32)) as u32);
    (cds_pktlog).buf_len = (*(skb)).len;
    (cds_pktlog).seq_no = { let __lp = ((&raw mut (gwlan_logging).pkt_stats_msg_idx)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    host_diag_log_set_code((((((&raw mut (cds_pktlog))) as *mut host_log_pktlog_info)) as *mut core::ffi::c_void), (((6368 as i32)) as u16));
    host_diag_log_set_length((((((&raw mut (cds_pktlog).log_hdr)) as *mut log_hdr_type)) as *mut core::ffi::c_void), (((((*(skb)).len).wrapping_add(((cds_pkt_size) as u32)))) as u16));
    if core::hint::unlikely(((skb_headroom(((skb) as *const sk_buff))) < (((cds_pkt_size) as u32)))) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"VPKT [%d]: Insufficient headroom, head[%pK], data[%pK], req[%zu]\0".as_ptr()) as *const u8), (546 as i32), (*(skb)).head, (*(skb)).data, (24u64));
        return ((5 as i32)).wrapping_neg();
    }
    qdf_mem_copy(skb_push(skb, ((cds_pkt_size) as u32)), (((((&raw mut (cds_pktlog))) as *mut host_log_pktlog_info)) as *const core::ffi::c_void), ((cds_pkt_size) as u32));
    if core::hint::unlikely(((((skb_headroom(((skb) as *const sk_buff))) as u64)) < ((4u64)))) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"VPKT [%d]: Insufficient headroom, head[%pK], data[%pK], req[%zu]\0".as_ptr()) as *const u8), (556 as i32), (*(skb)).head, (*(skb)).data, (4u64));
        return ((5 as i32)).wrapping_neg();
    }
    diag_type = (1 as i32);
    qdf_mem_copy(skb_push(skb, (((4u64)) as u32)), (((((&raw mut (diag_type))) as *mut i32)) as *const core::ffi::c_void), (((4u64)) as u32));
    extra_header_len = (((24 as u64)) as i32);
    nl_payload_len = ((((((extra_header_len) as u32)).wrapping_add((*(skb)).len))) as i32);
    ((msg_header).nlh).nlmsg_type = (((17 as i32)) as u16);
    ((msg_header).nlh).nlmsg_len = ((nl_payload_len) as u32);
    ((msg_header).nlh).nlmsg_flags = (((1 as i32)) as u16);
    ((msg_header).nlh).nlmsg_pid = (0 as u32);
    ((msg_header).nlh).nlmsg_seq = (({ let __old = nlmsg_seq; let __nv = (__old).wrapping_add(1); nlmsg_seq = __nv; __old }) as u32);
    (msg_header).radio = (0 as i32);
    ((msg_header).wmsg).r#type = (((20560 as i32)) as u16);
    ((msg_header).wmsg).length = ((((__fswab16((((*(skb)).len) as u16))) as i32)) as u16);
    if core::hint::unlikely(((((skb_headroom(((skb) as *const sk_buff))) as u64)) < ((24u64)))) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"VPKT [%d]: Insufficient headroom, head[%pK], data[%pK], req[%zu]\0".as_ptr()) as *const u8), (579 as i32), (*(skb)).head, (*(skb)).data, (24u64));
        return ((5 as i32)).wrapping_neg();
    }
    qdf_mem_copy(skb_push(skb, (((24u64)) as u32)), (((((&raw mut (msg_header))) as *mut sAniNlMsg)) as *const core::ffi::c_void), (((24u64)) as u32));
    return (0 as i32);
}

// source line 598
unsafe extern "C" fn nl_srv_bcast_diag(mut skb: *mut sk_buff) -> i32 {
    return nl_srv_bcast(skb, (4 as i32), (17 as i32));
}

// source line 615
unsafe extern "C" fn pktlog_send_per_pkt_stats_to_user() -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut pstats_msg: *mut pkt_stats_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pkt_stats_msg);
    let mut flags: u64 = 0 as u64;
    let mut skb_new: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut free_old_skb: bool = false;
    static mut rate_limit: i32 = 0 as i32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                ret = ((1 as i32)).wrapping_neg();
                skb_new = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
                free_old_skb = ((0 as i32)) != 0;
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_wcond_0
            1 => {
                if (!((((!((list_empty((((((&raw mut (gwlan_logging).pkt_stat_filled_list)) as *mut list_head)) as *const list_head))) != 0))) && ((!((gwlan_logging).exit)))))) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                skb_new = dev_alloc_skb((((4096 as i32)) as u32));
                if (!(!(skb_new).is_null())) {
                    if (!((rate_limit) != 0)) {
                        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dev_alloc_skb() failed for msg size[%d] drop count = %u\0".as_ptr()) as *const u8), ((b"pktlog_send_per_pkt_stats_to_user\0".as_ptr()) as *const u8), (4096 as i32), (gwlan_logging).drop_count);
                    }
                    rate_limit = (1 as i32);
                    ret = ((12 as i32)).wrapping_neg();
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                {
                    {
                        (1 as i32);
                        flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (gwlan_logging).pkt_stats_lock)) as *mut spinlock)));
                    }
                    {
                    }
                    {
                    }
                }
                pstats_msg = ((((gwlan_logging).pkt_stat_filled_list).next) as *mut pkt_stats_msg);
                list_del_init(((gwlan_logging).pkt_stat_filled_list).next);
                spin_unlock_irqrestore((((&raw mut (gwlan_logging).pkt_stats_lock)) as *mut spinlock), flags);
                ret = pkt_stats_fill_headers((*(pstats_msg)).skb);
                if ((ret) < ((0 as i32))) {
                    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to fill headers %d\0".as_ptr()) as *const u8), ((b"pktlog_send_per_pkt_stats_to_user\0".as_ptr()) as *const u8), ret);
                    free_old_skb = ((1 as i32)) != 0;
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                ret = nl_srv_bcast_diag((*(pstats_msg)).skb);
                if ((ret) < ((0 as i32))) {
                    qdf_trace_msg((((56 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Send Failed %d drop_count = %u\0".as_ptr()) as *const u8), ((b"pktlog_send_per_pkt_stats_to_user\0".as_ptr()) as *const u8), ret, { let __lp = ((&raw mut (gwlan_logging).pkt_stat_drop_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv });
                } else {
                    ret = (0 as i32);
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: err
            2 => {
                if free_old_skb {
                    consume_skb((*(pstats_msg)).skb);
                }
                {
                    {
                        (1 as i32);
                        flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (gwlan_logging).pkt_stats_lock)) as *mut spinlock)));
                    }
                    {
                    }
                    {
                    }
                }
                (*(pstats_msg)).skb = skb_new;
                list_add_tail((((&raw mut (*(pstats_msg)).node)) as *mut list_head), (((&raw mut (gwlan_logging).pkt_stat_free_list)) as *mut list_head));
                spin_unlock_irqrestore((((&raw mut (gwlan_logging).pkt_stats_lock)) as *mut spinlock), flags);
                ret = (0 as i32);
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_wend_0
            3 => {
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 685
unsafe extern "C" fn send_filled_buffers_to_user() -> i32 {
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    let mut plog_msg: *mut log_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut log_msg);
    let mut payload_len: i32 = 0 as i32;
    let mut tot_msg_len: i32 = 0 as i32;
    let mut wnl: *mut sAniNlMsg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sAniNlMsg);
    let mut skb: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut nlh: *mut nlmsghdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut nlmsghdr);
    static mut nlmsg_seq: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    static mut rate_limit: i32 = 0 as i32;
    '__kf_loop_1: while (((!((list_empty((((((&raw mut (gwlan_logging).filled_list)) as *mut list_head)) as *const list_head))) != 0))) && ((!((gwlan_logging).exit)))) {
        skb = dev_alloc_skb((((2048 as i32)) as u32));
        if (!(!(skb).is_null())) {
            if (!((rate_limit) != 0)) {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: dev_alloc_skb() failed for msg size[%d] drop count = %u\0".as_ptr()) as *const u8), ((b"send_filled_buffers_to_user\0".as_ptr()) as *const u8), (2048 as i32), (gwlan_logging).drop_count);
            }
            rate_limit = (1 as i32);
            ret = ((12 as i32)).wrapping_neg();
            break '__kf_loop_1;
        }
        rate_limit = (0 as i32);
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (gwlan_logging).spin_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        plog_msg = ((((gwlan_logging).filled_list).next) as *mut log_msg);
        list_del_init(((gwlan_logging).filled_list).next);
        spin_unlock_irqrestore((((&raw mut (gwlan_logging).spin_lock)) as *mut spinlock), flags);
        payload_len = (((((((((*(plog_msg)).filled_length) as u64)).wrapping_add((4u64)))).wrapping_add((4u64)))) as i32);
        tot_msg_len = ((((((((((((payload_len).wrapping_add((((16 as u64)) as i32)))) as u32)).wrapping_add((4 as u32)))).wrapping_sub((((1 as i32)) as u32)))) & ((!((3 as u32)))))) as i32);
        nlh = nlmsg_put(skb, (0 as u32), (({ let __old = nlmsg_seq; let __nv = (__old).wrapping_add(1); nlmsg_seq = __nv; __old }) as u32), (28 as i32), payload_len, (1 as i32));
        if (!(!(nlh).is_null())) {
            {
                {
                    (1 as i32);
                    flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (gwlan_logging).spin_lock)) as *mut spinlock)));
                }
                {
                }
                {
                }
            }
            list_add_tail((((&raw mut (*(plog_msg)).node)) as *mut list_head), (((&raw mut (gwlan_logging).free_list)) as *mut list_head));
            spin_unlock_irqrestore((((&raw mut (gwlan_logging).spin_lock)) as *mut spinlock), flags);
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: drop_count = %u\0".as_ptr()) as *const u8), ((b"send_filled_buffers_to_user\0".as_ptr()) as *const u8), { let __lp = ((&raw mut (gwlan_logging).drop_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv });
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: nlmsg_put() failed for msg size[%d]\0".as_ptr()) as *const u8), ((b"send_filled_buffers_to_user\0".as_ptr()) as *const u8), tot_msg_len);
            consume_skb(skb);
            skb = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
            ret = ((22 as i32)).wrapping_neg();
            continue '__kf_loop_1;
        }
        wnl = ((nlh) as *mut sAniNlMsg);
        (*(wnl)).radio = (((*(plog_msg)).radio) as i32);
        memcpy((((nlmsg_data(((nlh) as *const nlmsghdr))) as *mut u8).wrapping_offset(((4u64)) as isize) as *mut core::ffi::c_void), (((((&raw mut (*(plog_msg)).logbuf)) as *mut u8)) as *const core::ffi::c_void), (((((*(plog_msg)).filled_length) as u64)).wrapping_add((4u64))));
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (gwlan_logging).spin_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        list_add_tail((((&raw mut (*(plog_msg)).node)) as *mut list_head), (((&raw mut (gwlan_logging).free_list)) as *mut list_head));
        spin_unlock_irqrestore((((&raw mut (gwlan_logging).spin_lock)) as *mut spinlock), flags);
        ret = nl_srv_bcast_host_logs(skb);
        if ((((ret) < ((0 as i32)))) && ((!(({ let __a: u32 = (gwlan_logging).drop_count; let __b: u32 = (((64 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0)))) {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Send Failed %d drop_count = %u\0".as_ptr()) as *const u8), ((b"send_filled_buffers_to_user\0".as_ptr()) as *const u8), ret, { let __lp = ((&raw mut (gwlan_logging).drop_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv });
        }
    }
    return ret;
}

// source line 775
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_report_log_completion(mut is_fatal: u32, mut indicator: u32, mut reason_code: u32, mut ring_id: u8) {
    let mut wlan_diag_event: host_event_wlan_log_complete = core::mem::zeroed::<host_event_wlan_log_complete>();
    (wlan_diag_event).is_fatal = is_fatal;
    (wlan_diag_event).indicator = indicator;
    (wlan_diag_event).reason_code = reason_code;
    (wlan_diag_event).reserved = ((ring_id) as u32);
    {
        host_diag_event_report_payload((((2727 as i32)) as u16), (((16u64)) as u16), (((((&raw mut (wlan_diag_event))) as *mut host_event_wlan_log_complete)) as *mut core::ffi::c_void));
    }
}

// source line 801
unsafe extern "C" fn send_flush_completion_to_user(mut ring_id: u8) {
    let mut is_fatal: u32 = 0 as u32;
    let mut indicator: u32 = 0 as u32;
    let mut reason_code: u32 = 0 as u32;
    let mut recovery_needed: bool = false;
    cds_get_and_reset_log_completion((((&raw mut (is_fatal))) as *mut u32), (((&raw mut (indicator))) as *mut u32), (((&raw mut (reason_code))) as *mut u32), (((&raw mut (recovery_needed))) as *mut bool));
    qdf_trace_msg((((51 as i32)) as u32), (((8 as i32)) as u32), ((b"%s: Sending flush done to userspace reason code %d\0".as_ptr()) as *const u8), ((b"send_flush_completion_to_user\0".as_ptr()) as *const u8), reason_code);
    wlan_report_log_completion(is_fatal, indicator, reason_code, ring_id);
    if recovery_needed {
        __cds_trigger_recovery((((33 as i32)) as u32), ((b"send_flush_completion_to_user\0".as_ptr()) as *const u8), (((817 as i32)) as u32));
    }
}

// source line 821
unsafe extern "C" fn wlan_logging_set_flush_log_completion() {
    qdf_event_set((((&raw mut (gwlan_logging).flush_log_completion)) as *mut qdf_evt));
}

// source line 826
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_logging_wait_for_flush_log_completion() -> u32 {
    qdf_event_reset((((&raw mut (gwlan_logging).flush_log_completion)) as *mut qdf_evt));
    return qdf_wait_for_event_completion((((&raw mut (gwlan_logging).flush_log_completion)) as *mut qdf_evt), (((3000 as i32)) as u32));
}

// source line 835
unsafe extern "C" fn setup_flush_timer() {
    qdf_spin_lock((((&raw mut (gwlan_logging).flush_timer_lock)) as *mut qdf_spinlock), ((b"setup_flush_timer\0".as_ptr()) as *const u8));
    if (((!((gwlan_logging).is_flush_timer_initialized))) || ((((gwlan_logging).flush_timer_period) == ((0 as u32))))) {
        qdf_spin_unlock((((&raw mut (gwlan_logging).flush_timer_lock)) as *mut qdf_spinlock));
        return;
    }
    qdf_timer_mod((((&raw mut (gwlan_logging).flush_timer)) as *mut __qdf_timer_t), (((gwlan_logging).flush_timer_period) as i32));
    qdf_spin_unlock((((&raw mut (gwlan_logging).flush_timer_lock)) as *mut qdf_spinlock));
}

// source line 856
#[inline(always)]
unsafe extern "C" fn wlan_logging_send_connectivity_event() -> u32 {
    return (((11 as i32)) as u32);
}

// source line 863
unsafe extern "C" fn wlan_logging_cstats_send_host_buf_to_usr() -> i32 {
    return ucfg_cp_stats_cstats_send_buffer_to_user((0 as u32));
}

// source line 868
unsafe extern "C" fn wlan_logging_cstats_send_fw_buf_to_usr() -> i32 {
    return ucfg_cp_stats_cstats_send_buffer_to_user((((1 as i32)) as u32));
}

// source line 890
unsafe extern "C" fn wlan_logging_thread(mut Arg: *mut core::ffi::c_void) -> i32 {
    let mut ret_wait_status: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut flags: u64 = 0 as u64;
    let mut __ret: i32 = 0 as i32;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                ret_wait_status = (0 as i32);
                ret = (0 as i32);
                (gwlan_logging).start_ts = qdf_get_log_timestamp();
                '__kf_loop_1: while (!((gwlan_logging).exit)) {
                    setup_flush_timer();
                    ret_wait_status = { let mut __ret: i32 = (0 as i32);
{
    {
    }
}
if (!((((((((((((!((list_empty((((((&raw mut (gwlan_logging).filled_list)) as *mut list_head)) as *const list_head))) != 0))) || ((qdf_atomic_test_bit((1 as i32), (((((&raw mut (gwlan_logging).event_flag)) as *mut u64)) as *mut u64))) != 0))) || ((qdf_atomic_test_bit((2 as i32), (((((&raw mut (gwlan_logging).event_flag)) as *mut u64)) as *mut u64))) != 0))) || ((qdf_atomic_test_bit((3 as i32), (((((&raw mut (gwlan_logging).event_flag)) as *mut u64)) as *mut u64))) != 0))) || ((qdf_atomic_test_bit((4 as i32), (((((&raw mut (gwlan_logging).event_flag)) as *mut u64)) as *mut u64))) != 0))) || (((((gwlan_logging).exit) as i32)) != 0)))) {
    __ret = (({ let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__1: i64 = 0 as i64;
let mut __int: i64 = 0 as i64;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__1 = (0 as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_202: loop {
        __int = prepare_to_wait_event((((&raw mut (gwlan_logging).wait_queue)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if (((((((((((!((list_empty((((((&raw mut (gwlan_logging).filled_list)) as *mut list_head)) as *const list_head))) != 0))) || ((qdf_atomic_test_bit((1 as i32), (((((&raw mut (gwlan_logging).event_flag)) as *mut u64)) as *mut u64))) != 0))) || ((qdf_atomic_test_bit((2 as i32), (((((&raw mut (gwlan_logging).event_flag)) as *mut u64)) as *mut u64))) != 0))) || ((qdf_atomic_test_bit((3 as i32), (((((&raw mut (gwlan_logging).event_flag)) as *mut u64)) as *mut u64))) != 0))) || ((qdf_atomic_test_bit((4 as i32), (((((&raw mut (gwlan_logging).event_flag)) as *mut u64)) as *mut u64))) != 0))) || (((((gwlan_logging).exit) as i32)) != 0)) {
            break '__kf_loop_202;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        schedule();
        if (((((((((((!((list_empty((((((&raw mut (gwlan_logging).filled_list)) as *mut list_head)) as *const list_head))) != 0))) || ((qdf_atomic_test_bit((1 as i32), (((((&raw mut (gwlan_logging).event_flag)) as *mut u64)) as *mut u64))) != 0))) || ((qdf_atomic_test_bit((2 as i32), (((((&raw mut (gwlan_logging).event_flag)) as *mut u64)) as *mut u64))) != 0))) || ((qdf_atomic_test_bit((3 as i32), (((((&raw mut (gwlan_logging).event_flag)) as *mut u64)) as *mut u64))) != 0))) || ((qdf_atomic_test_bit((4 as i32), (((((&raw mut (gwlan_logging).event_flag)) as *mut u64)) as *mut u64))) != 0))) || (((((gwlan_logging).exit) as i32)) != 0)) {
            break '__kf_loop_202;
        }
    }
}
finish_wait((((&raw mut (gwlan_logging).wait_queue)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__1 }) as i32);
}
__ret };
                    if ((ret_wait_status) == (((512 as i32)).wrapping_neg())) {
                        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: wait_event_interruptible returned -ERESTARTSYS\0".as_ptr()) as *const u8), ((b"wlan_logging_thread\0".as_ptr()) as *const u8));
                        break '__kf_loop_1;
                    }
                    if (gwlan_logging).exit {
                        break '__kf_loop_1;
                    }
                    if (qdf_atomic_test_and_clear_bit((1 as i32), (((((&raw mut (gwlan_logging).event_flag)) as *mut u64)) as *mut u64))) != 0 {
                        ret = send_filled_buffers_to_user();
                        if ((((12 as i32)).wrapping_neg()) == (ret)) {
                            msleep((((200 as i32)) as u32));
                        }
                        if (((((4 as i32)) as u32)) == (cds_get_log_indicator())) {
                            send_flush_completion_to_user((((3 as i32)) as u8));
                        }
                    }
                    if (qdf_atomic_test_and_clear_bit((2 as i32), (((((&raw mut (gwlan_logging).event_flag)) as *mut u64)) as *mut u64))) != 0 {
                        ret = pktlog_send_per_pkt_stats_to_user();
                        if ((((12 as i32)).wrapping_neg()) == (ret)) {
                            msleep((((200 as i32)) as u32));
                        }
                    }
                    if (((qdf_atomic_test_bit((5 as i32), (((((&raw mut (gwlan_logging).event_flag)) as *mut u64)) as *mut u64))) != 0) && (((((gwlan_logging).is_flush_complete) as i32)) != 0)) {
                        qdf_atomic_test_and_clear_bit((5 as i32), (((((&raw mut (gwlan_logging).event_flag)) as *mut u64)) as *mut u64));
                        ret = wlan_logging_cstats_send_host_buf_to_usr();
                        if ((((12 as i32)).wrapping_neg()) == (ret)) {
                            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No memory to flush stats\0".as_ptr()) as *const u8), ((b"wlan_logging_thread\0".as_ptr()) as *const u8));
                            msleep((((200 as i32)) as u32));
                        }
                    }
                    if (((qdf_atomic_test_bit((6 as i32), (((((&raw mut (gwlan_logging).event_flag)) as *mut u64)) as *mut u64))) != 0) && (((((gwlan_logging).is_flush_complete) as i32)) != 0)) {
                        qdf_atomic_test_and_clear_bit((6 as i32), (((((&raw mut (gwlan_logging).event_flag)) as *mut u64)) as *mut u64));
                        ret = wlan_logging_cstats_send_fw_buf_to_usr();
                        if ((((12 as i32)).wrapping_neg()) == (ret)) {
                            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: No memory to flush stats\0".as_ptr()) as *const u8), ((b"wlan_logging_thread\0".as_ptr()) as *const u8));
                            msleep((((200 as i32)) as u32));
                        }
                    }
                    if (qdf_atomic_test_and_clear_bit((3 as i32), (((((&raw mut (gwlan_logging).event_flag)) as *mut u64)) as *mut u64))) != 0 {
                        if (((((gwlan_logging).is_flush_complete) as i32)) == ((1 as i32))) {
                            __qdf_trace_noop((((56 as i32)) as u32), ((b"reset is_flush_complete\0".as_ptr()) as *const u8));
                            (gwlan_logging).is_flush_complete = ((0 as i32)) != 0;
                            send_flush_completion_to_user((((3 as i32)) as u8));
                            wlan_logging_set_flush_log_completion();
                        } else {
                            __qdf_trace_noop((((56 as i32)) as u32), ((b"set is_flush_complete\0".as_ptr()) as *const u8));
                            (gwlan_logging).is_flush_complete = ((1 as i32)) != 0;
                            {
                                {
                                    (1 as i32);
                                    flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (gwlan_logging).spin_lock)) as *mut spinlock)));
                                }
                                {
                                }
                                {
                                }
                            }
                            wlan_queue_logmsg_for_app();
                            spin_unlock_irqrestore((((&raw mut (gwlan_logging).spin_lock)) as *mut spinlock), flags);
                            qdf_atomic_set_bit((1 as i32), (((((&raw mut (gwlan_logging).event_flag)) as *mut u64)) as *mut u64));
                            qdf_atomic_set_bit((2 as i32), (((((&raw mut (gwlan_logging).event_flag)) as *mut u64)) as *mut u64));
                            qdf_atomic_set_bit((3 as i32), (((((&raw mut (gwlan_logging).event_flag)) as *mut u64)) as *mut u64));
                            if (gwlan_logging).is_dump_in_progress {
                                __qdf_trace_noop((((56 as i32)) as u32), ((b"setting chipset stats event flags\0".as_ptr()) as *const u8));
                                (gwlan_logging).is_dump_in_progress = ((0 as i32)) != 0;
                                qdf_atomic_set_bit((5 as i32), (((((&raw mut (gwlan_logging).event_flag)) as *mut u64)) as *mut u64));
                                qdf_atomic_set_bit((6 as i32), (((((&raw mut (gwlan_logging).event_flag)) as *mut u64)) as *mut u64));
                            }
                            __wake_up((((&raw mut (gwlan_logging).wait_queue)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                        }
                    }
                    wlan_logging_send_connectivity_event();
                    qdf_atomic_clear_bit((4 as i32), (((((&raw mut (gwlan_logging).event_flag)) as *mut u64)) as *mut u64));
                }
                (gwlan_logging).exit_ts = qdf_get_log_timestamp();
                kthread_complete_and_exit((((&raw mut (gwlan_logging).shutdown_comp)) as *mut completion), (0 as i64));
                return (0 as i32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 1032
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_logging_set_active(mut active: bool) {
    (gwlan_logging).is_active = active;
}

// source line 1037
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_set_console_log_levels(mut console_log_levels: u32) {
    (gwlan_logging).console_log_levels = console_log_levels;
}

// source line 1044
unsafe extern "C" fn flush_log_buffers_timer(mut dummy: *mut core::ffi::c_void) {
    wlan_flush_host_logs_for_fatal();
}

// source line 1049
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_logging_set_flush_timer(mut milliseconds: u32) -> i32 {
    if ((milliseconds) > ((((3600000 as i32)) as u32))) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: ERROR! value should be (0 - %d)\n\0".as_ptr()) as *const u8), ((b"wlan_logging_set_flush_timer\0".as_ptr()) as *const u8), (3600000 as i32));
        return ((22 as i32)).wrapping_neg();
    }
    if (!((gwlan_logging).is_active)) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: WLAN-Logging not active\0".as_ptr()) as *const u8), ((b"wlan_logging_set_flush_timer\0".as_ptr()) as *const u8));
        return ((22 as i32)).wrapping_neg();
    }
    qdf_spin_lock((((&raw mut (gwlan_logging).flush_timer_lock)) as *mut qdf_spinlock), ((b"wlan_logging_set_flush_timer\0".as_ptr()) as *const u8));
    if (!((gwlan_logging).is_flush_timer_initialized)) {
        qdf_spin_unlock((((&raw mut (gwlan_logging).flush_timer_lock)) as *mut qdf_spinlock));
        return ((22 as i32)).wrapping_neg();
    }
    (gwlan_logging).flush_timer_period = milliseconds;
    if (milliseconds) != 0 {
        qdf_timer_mod((((&raw mut (gwlan_logging).flush_timer)) as *mut __qdf_timer_t), (((gwlan_logging).flush_timer_period) as i32));
    }
    qdf_spin_unlock((((&raw mut (gwlan_logging).flush_timer_lock)) as *mut qdf_spinlock));
    return (0 as i32);
}

// source line 1076
unsafe extern "C" fn panic_wifilog_ratelimit_print() -> i32 {
    return ___ratelimit((((&raw mut (panic_wifilog_ratelimit))) as *mut ratelimit_state), ((b"panic_wifilog_ratelimit_print\0".as_ptr()) as *const u8));
}

// source line 1086
unsafe extern "C" fn wlan_logging_dump_last_logs() {
    let mut log: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut plog_msg: *mut log_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut log_msg);
    let mut textbuf: [u8; 500] = core::mem::zeroed::<[u8; 500]>();
    let mut filled_length: u32 = 0 as u32;
    let mut text_len: u32 = 0 as u32;
    let mut flags: u64 = 0 as u64;
    { {
}
_printk(((b"\x013\n\0".as_ptr()) as *const u8)) };
    '__kf_loop_1: while (!((list_empty((((((&raw mut (gwlan_logging).panic_list)) as *mut list_head)) as *const list_head))) != 0)) {
        plog_msg = ((((gwlan_logging).panic_list).next) as *mut log_msg);
        list_del_init(((gwlan_logging).panic_list).next);
        log = (((((((&raw mut (*(plog_msg)).logbuf)) as *mut u8)).wrapping_offset(((4u64)) as isize))) as *mut u8);
        filled_length = (*(plog_msg)).filled_length;
        '__kf_loop_2: while (filled_length) != 0 {
            text_len = qdf_str_copy_all_before_char(log, filled_length, (((&raw mut (textbuf))) as *mut u8), (((499 as u64)) as u32), (((10 as i32)) as u8));
            (*((((&raw mut (textbuf))) as *mut u8)).wrapping_offset((text_len) as isize)) = (0 as u8);
            if (panic_wifilog_ratelimit_print()) != 0 {
                { {
}
_printk(((b"\x013%s\n\0".as_ptr()) as *const u8), (((&raw mut (textbuf))) as *mut u8)) };
            }
            if (((((*(log).wrapping_offset((text_len) as isize))) as i32)) == ((10 as i32))) {
                { let __old = text_len; let __nv = __old.wrapping_add((((1 as i32)) as u32)); text_len = __nv; __nv };
            }
            { let __old = log; let __nv = __old.wrapping_offset((text_len) as isize); log = __nv; __nv };
            { let __old = filled_length; let __nv = __old.wrapping_sub(text_len); filled_length = __nv; __nv };
        }
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (gwlan_logging).spin_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        list_add_tail((((&raw mut (*(plog_msg)).node)) as *mut list_head), (((&raw mut (gwlan_logging).free_list)) as *mut list_head));
        spin_unlock_irqrestore((((&raw mut (gwlan_logging).spin_lock)) as *mut spinlock), flags);
    }
}

// source line 1130
unsafe extern "C" fn wlan_logging_panic_handler(mut this: *mut notifier_block, mut event: u64, mut ptr: *mut core::ffi::c_void) -> i32 {
    let mut log: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut plog_msg: *mut log_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut log_msg);
    let mut flags: u64 = 0 as u64;
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (gwlan_logging).spin_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    '__kf_loop_1: while (!((list_empty((((((&raw mut (gwlan_logging).filled_list)) as *mut list_head)) as *const list_head))) != 0)) {
        plog_msg = ((((gwlan_logging).filled_list).next) as *mut log_msg);
        list_del_init(((gwlan_logging).filled_list).next);
        list_add_tail((((&raw mut (*(plog_msg)).node)) as *mut list_head), (((&raw mut (gwlan_logging).panic_list)) as *mut list_head));
    }
    if ((!((gwlan_logging).pcur_node).is_null()) && (((*((gwlan_logging).pcur_node)).filled_length) != 0)) {
        plog_msg = (gwlan_logging).pcur_node;
        log = (((((((&raw mut (*(plog_msg)).logbuf)) as *mut u8)).wrapping_offset(((4u64)) as isize))) as *mut u8);
        (*(log).wrapping_offset(((*(plog_msg)).filled_length) as isize)) = (0 as u8);
        list_add_tail((((&raw mut (*((gwlan_logging).pcur_node)).node)) as *mut list_head), (((&raw mut (gwlan_logging).panic_list)) as *mut list_head));
        if (!((list_empty((((((&raw mut (gwlan_logging).free_list)) as *mut list_head)) as *const list_head))) != 0)) {
            (gwlan_logging).pcur_node = ((((gwlan_logging).free_list).next) as *mut log_msg);
            list_del_init(((gwlan_logging).free_list).next);
            (*((gwlan_logging).pcur_node)).filled_length = (0 as u32);
        } else {
            (gwlan_logging).pcur_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut log_msg);
        }
    }
    spin_unlock_irqrestore((((&raw mut (gwlan_logging).spin_lock)) as *mut spinlock), flags);
    wlan_logging_dump_last_logs();
    return (0 as i32);
}

// source line 1173
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_logging_notifier_init(mut dump_at_kernel_enable: bool) -> i32 {
    let mut ret: i32 = 0 as i32;
    if ((((((gwlan_logging).is_active) as i32)) != 0) && ((!(dump_at_kernel_enable)))) {
        ret = atomic_notifier_chain_register((((&raw mut (panic_notifier_list))) as *mut atomic_notifier_head), (((&raw mut (panic_nb))) as *mut notifier_block));
        if (ret) != 0 {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to register panic notifier\0".as_ptr()) as *const u8), ((b"wlan_logging_notifier_init\0".as_ptr()) as *const u8));
            return ((22 as i32)).wrapping_neg();
        }
    }
    return (0 as i32);
}

// source line 1191
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_logging_notifier_deinit(mut dump_at_kernel_enable: bool) -> i32 {
    if ((((((gwlan_logging).is_active) as i32)) != 0) && ((!(dump_at_kernel_enable)))) {
        atomic_notifier_chain_unregister((((&raw mut (panic_notifier_list))) as *mut atomic_notifier_head), (((&raw mut (panic_nb))) as *mut notifier_block));
    }
    return (0 as i32);
}

// source line 1202
unsafe extern "C" fn flush_timer_init() {
    qdf_spinlock_create((((&raw mut (gwlan_logging).flush_timer_lock)) as *mut qdf_spinlock), ((b"flush_timer_init\0".as_ptr()) as *const u8), (1204 as i32));
    qdf_timer_init((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut (gwlan_logging).flush_timer)) as *mut __qdf_timer_t), Some(flush_log_buffers_timer), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (0 as u32));
    (gwlan_logging).is_flush_timer_initialized = ((1 as i32)) != 0;
    (gwlan_logging).flush_timer_period = (0 as u32);
}

// source line 1212
unsafe extern "C" fn flush_timer_deinit() {
    (gwlan_logging).is_flush_timer_initialized = ((0 as i32)) != 0;
    qdf_spin_lock((((&raw mut (gwlan_logging).flush_timer_lock)) as *mut qdf_spinlock), ((b"flush_timer_deinit\0".as_ptr()) as *const u8));
    qdf_timer_stop((((&raw mut (gwlan_logging).flush_timer)) as *mut __qdf_timer_t));
    qdf_timer_free((((&raw mut (gwlan_logging).flush_timer)) as *mut __qdf_timer_t));
    qdf_spin_unlock((((&raw mut (gwlan_logging).flush_timer_lock)) as *mut qdf_spinlock));
    qdf_spinlock_destroy((((&raw mut (gwlan_logging).flush_timer_lock)) as *mut qdf_spinlock));
}

// source line 1222
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_logging_sock_init_svc() -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut pkt_stats_size: i32 = 0 as i32;
    let mut irq_flag: u64 = 0 as u64;
    let mut status: u32 = 0 as u32;
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_err1: {
        '__lbl_err2: {
            '__lbl_err3: {
                i = (0 as i32);
                {
                    spinlock_check((((&raw mut (gwlan_logging).spin_lock)) as *mut spinlock));
                    (*((((&raw mut (gwlan_logging).spin_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
                }
                {
                    spinlock_check((((&raw mut (gwlan_logging).pkt_stats_lock)) as *mut spinlock));
                    (*((((&raw mut (gwlan_logging).pkt_stats_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
                }
                (gwlan_logging).console_log_levels = (0 as u32);
                (gwlan_logging).num_buf = (((256 as i32)) as u32);
                (gwlan_logging).buffer_length = (((2048 as i32)) as u32);
                if ((allocate_log_msg_buffer()) != ((0 as u32))) {
                    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Could not allocate memory for log_msg\0".as_ptr()) as *const u8), ((b"wlan_logging_sock_init_svc\0".as_ptr()) as *const u8));
                    return ((12 as i32)).wrapping_neg();
                }
                {
                    {
                        (1 as i32);
                        irq_flag = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (gwlan_logging).spin_lock)) as *mut spinlock)));
                    }
                    {
                    }
                    {
                    }
                }
                INIT_LIST_HEAD((((&raw mut (gwlan_logging).free_list)) as *mut list_head));
                INIT_LIST_HEAD((((&raw mut (gwlan_logging).filled_list)) as *mut list_head));
                INIT_LIST_HEAD((((&raw mut (gwlan_logging).panic_list)) as *mut list_head));
                {
                    i = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < ((gwlan_logging).num_buf))) { break '__kf_loop_1; }
                        list_add((((&raw mut ((*((((&raw mut (gplog_msg))) as *mut log_msg)).wrapping_offset((i) as isize))).node)) as *mut list_head), (((&raw mut (gwlan_logging).free_list)) as *mut list_head));
                        ((*((((&raw mut (gplog_msg))) as *mut log_msg)).wrapping_offset((i) as isize))).index = ((i) as u32);
                    }
                }
                (gwlan_logging).pcur_node = ((((gwlan_logging).free_list).next) as *mut log_msg);
                list_del_init(((gwlan_logging).free_list).next);
                spin_unlock_irqrestore((((&raw mut (gwlan_logging).spin_lock)) as *mut spinlock), irq_flag);
                flush_timer_init();
                pkt_stats_size = (((24u64)) as i32);
                gpkt_stats_buffers = ((__qdf_mem_valloc((((((16 as i32)).wrapping_mul(pkt_stats_size))) as u64), ((b"wlan_logging_sock_init_svc\0".as_ptr()) as *const u8), (((1258 as i32)) as u32))) as *mut pkt_stats_msg);
                if (!(!(gpkt_stats_buffers).is_null())) {
                    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Could not allocate memory for Pkt stats\0".as_ptr()) as *const u8), ((b"wlan_logging_sock_init_svc\0".as_ptr()) as *const u8));
                    break '__lbl_err1;
                }
                qdf_mem_zero(((gpkt_stats_buffers) as *mut core::ffi::c_void), (((((16 as i32)).wrapping_mul(pkt_stats_size))) as u32));
                {
                    {
                        (1 as i32);
                        irq_flag = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (gwlan_logging).pkt_stats_lock)) as *mut spinlock)));
                    }
                    {
                    }
                    {
                    }
                }
                (gwlan_logging).pkt_stats_msg_idx = (0 as u32);
                INIT_LIST_HEAD((((&raw mut (gwlan_logging).pkt_stat_free_list)) as *mut list_head));
                INIT_LIST_HEAD((((&raw mut (gwlan_logging).pkt_stat_filled_list)) as *mut list_head));
                spin_unlock_irqrestore((((&raw mut (gwlan_logging).pkt_stats_lock)) as *mut spinlock), irq_flag);
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((16 as i32)))) { break '__kf_loop_2; }
                        ((*(gpkt_stats_buffers).wrapping_offset((i) as isize))).skb = dev_alloc_skb((((2112 as u64)) as u32));
                        if (!(!(((*(gpkt_stats_buffers).wrapping_offset((i) as isize))).skb).is_null())) {
                            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Memory alloc failed for skb\0".as_ptr()) as *const u8), ((b"wlan_logging_sock_init_svc\0".as_ptr()) as *const u8));
                            {
                                j = (0 as i32);
                                let mut __kf_first_3: bool = true;
                                '__kf_loop_3: loop {
                                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                    if !(((j) < (i))) { break '__kf_loop_3; }
                                    consume_skb(((*(gpkt_stats_buffers).wrapping_offset((j) as isize))).skb);
                                }
                            }
                            break '__lbl_err2;
                        }
                        {
                            {
                                (1 as i32);
                                irq_flag = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (gwlan_logging).pkt_stats_lock)) as *mut spinlock)));
                            }
                            {
                            }
                            {
                            }
                        }
                        list_add((((&raw mut ((*(gpkt_stats_buffers).wrapping_offset((i) as isize))).node)) as *mut list_head), (((&raw mut (gwlan_logging).pkt_stat_free_list)) as *mut list_head));
                        spin_unlock_irqrestore((((&raw mut (gwlan_logging).pkt_stats_lock)) as *mut spinlock), irq_flag);
                    }
                }
                {
                    {
                        (1 as i32);
                        irq_flag = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (gwlan_logging).pkt_stats_lock)) as *mut spinlock)));
                    }
                    {
                    }
                    {
                    }
                }
                (gwlan_logging).pkt_stats_pcur_node = ((((gwlan_logging).pkt_stat_free_list).next) as *mut pkt_stats_msg);
                list_del_init(((gwlan_logging).pkt_stat_free_list).next);
                spin_unlock_irqrestore((((&raw mut (gwlan_logging).pkt_stats_lock)) as *mut spinlock), irq_flag);
                {
                    __init_waitqueue_head((((&raw mut (gwlan_logging).wait_queue)) as *mut wait_queue_head), ((b"&gwlan_logging.wait_queue\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                }
                (gwlan_logging).exit = ((0 as i32)) != 0;
                qdf_atomic_clear_bit((1 as i32), (((((&raw mut (gwlan_logging).event_flag)) as *mut u64)) as *mut u64));
                qdf_atomic_clear_bit((2 as i32), (((((&raw mut (gwlan_logging).event_flag)) as *mut u64)) as *mut u64));
                qdf_atomic_clear_bit((3 as i32), (((((&raw mut (gwlan_logging).event_flag)) as *mut u64)) as *mut u64));
                qdf_atomic_clear_bit((4 as i32), (((((&raw mut (gwlan_logging).event_flag)) as *mut u64)) as *mut u64));
                qdf_atomic_clear_bit((5 as i32), (((((&raw mut (gwlan_logging).event_flag)) as *mut u64)) as *mut u64));
                qdf_atomic_clear_bit((6 as i32), (((((&raw mut (gwlan_logging).event_flag)) as *mut u64)) as *mut u64));
                init_completion((((&raw mut (gwlan_logging).shutdown_comp)) as *mut completion));
                (gwlan_logging).thread = kthread_create_on_node(Some(wlan_logging_thread), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), ((1 as i32)).wrapping_neg(), ((b"wlan_logging_thread\0".as_ptr()) as *mut u8));
                if __kforge_is_err((((gwlan_logging).thread) as *const core::ffi::c_void)) {
                    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Could not Create LogMsg Thread Controller\0".as_ptr()) as *const u8), ((b"wlan_logging_sock_init_svc\0".as_ptr()) as *const u8));
                    break '__lbl_err3;
                }
                wake_up_process((gwlan_logging).thread);
                (gwlan_logging).wakup_ts = qdf_get_log_timestamp();
                (gwlan_logging).is_active = ((1 as i32)) != 0;
                (gwlan_logging).is_flush_complete = ((0 as i32)) != 0;
                (gwlan_logging).is_dump_in_progress = ((0 as i32)) != 0;
                status = qdf_event_create((((&raw mut (gwlan_logging).flush_log_completion)) as *mut qdf_evt));
                if (!((((0 as u32)) == (status)))) {
                    qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Flush log completion event init failed\0".as_ptr()) as *const u8), ((b"wlan_logging_sock_init_svc\0".as_ptr()) as *const u8));
                    break '__lbl_err3;
                }
                return (0 as i32);
            } // label: err3
            {
                i = (0 as i32);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((16 as i32)))) { break '__kf_loop_4; }
                    if !(((*(gpkt_stats_buffers).wrapping_offset((i) as isize))).skb).is_null() {
                        consume_skb(((*(gpkt_stats_buffers).wrapping_offset((i) as isize))).skb);
                    }
                }
            }
        } // label: err2
        {
            {
                (1 as i32);
                irq_flag = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (gwlan_logging).pkt_stats_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        (gwlan_logging).pkt_stats_pcur_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pkt_stats_msg);
        spin_unlock_irqrestore((((&raw mut (gwlan_logging).pkt_stats_lock)) as *mut spinlock), irq_flag);
        __qdf_mem_vfree(((gpkt_stats_buffers) as *mut core::ffi::c_void));
        gpkt_stats_buffers = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pkt_stats_msg);
    } // label: err1
    flush_timer_deinit();
    {
        {
            (1 as i32);
            irq_flag = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (gwlan_logging).spin_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    (gwlan_logging).pcur_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut log_msg);
    spin_unlock_irqrestore((((&raw mut (gwlan_logging).spin_lock)) as *mut spinlock), irq_flag);
    free_log_msg_buffer();
    return ((12 as i32)).wrapping_neg();
    0 as i32
}

// source line 1348
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_logging_sock_deinit_svc() -> i32 {
    let mut irq_flag: u64 = 0 as u64;
    let mut i: i32 = 0 as i32;
    if (!(!((gwlan_logging).pcur_node).is_null())) {
        return (0 as i32);
    }
    qdf_event_destroy((((&raw mut (gwlan_logging).flush_log_completion)) as *mut qdf_evt));
    (gwlan_logging).reinitcompletion_ts = qdf_get_log_timestamp();
    reinit_completion((((&raw mut (gwlan_logging).shutdown_comp)) as *mut completion));
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    (gwlan_logging).exit = ((1 as i32)) != 0;
    {
        {
        }
        core::arch::asm!("dsb st", options(nostack));
    }
    (gwlan_logging).set_exit_ts = qdf_get_log_timestamp();
    (gwlan_logging).is_active = ((0 as i32)) != 0;
    cds_set_multicast_logging((0 as u8));
    (gwlan_logging).is_flush_complete = ((0 as i32)) != 0;
    (gwlan_logging).is_dump_in_progress = ((0 as i32)) != 0;
    qdf_atomic_clear_bit((1 as i32), (((((&raw mut (gwlan_logging).event_flag)) as *mut u64)) as *mut u64));
    qdf_atomic_clear_bit((2 as i32), (((((&raw mut (gwlan_logging).event_flag)) as *mut u64)) as *mut u64));
    qdf_atomic_clear_bit((3 as i32), (((((&raw mut (gwlan_logging).event_flag)) as *mut u64)) as *mut u64));
    qdf_atomic_clear_bit((4 as i32), (((((&raw mut (gwlan_logging).event_flag)) as *mut u64)) as *mut u64));
    qdf_atomic_clear_bit((5 as i32), (((((&raw mut (gwlan_logging).event_flag)) as *mut u64)) as *mut u64));
    qdf_atomic_clear_bit((6 as i32), (((((&raw mut (gwlan_logging).event_flag)) as *mut u64)) as *mut u64));
    __wake_up((((&raw mut (gwlan_logging).wait_queue)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    wait_for_completion((((&raw mut (gwlan_logging).shutdown_comp)) as *mut completion));
    {
        {
            (1 as i32);
            irq_flag = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (gwlan_logging).pkt_stats_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    (gwlan_logging).pkt_stats_pcur_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pkt_stats_msg);
    (gwlan_logging).pkt_stats_msg_idx = (0 as u32);
    (gwlan_logging).pkt_stat_drop_cnt = (0 as u32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((16 as i32)))) { break '__kf_loop_1; }
            if !(((*(gpkt_stats_buffers).wrapping_offset((i) as isize))).skb).is_null() {
                consume_skb(((*(gpkt_stats_buffers).wrapping_offset((i) as isize))).skb);
            }
        }
    }
    spin_unlock_irqrestore((((&raw mut (gwlan_logging).pkt_stats_lock)) as *mut spinlock), irq_flag);
    __qdf_mem_vfree(((gpkt_stats_buffers) as *mut core::ffi::c_void));
    gpkt_stats_buffers = (core::ptr::null_mut::<core::ffi::c_void>() as *mut pkt_stats_msg);
    flush_timer_deinit();
    {
        {
            (1 as i32);
            irq_flag = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (gwlan_logging).spin_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    (gwlan_logging).pcur_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut log_msg);
    spin_unlock_irqrestore((((&raw mut (gwlan_logging).spin_lock)) as *mut spinlock), irq_flag);
    free_log_msg_buffer();
    return (0 as i32);
}

// source line 1415
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_logging_set_per_pkt_stats() {
    if (((((gwlan_logging).is_active) as i32)) == ((0 as i32))) {
        return;
    }
    qdf_atomic_set_bit((2 as i32), (((((&raw mut (gwlan_logging).event_flag)) as *mut u64)) as *mut u64));
    __wake_up((((&raw mut (gwlan_logging).wait_queue)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 1424
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_logging_set_connectivity_log() {
    if (((((gwlan_logging).is_active) as i32)) == ((0 as i32))) {
        return;
    }
    qdf_atomic_set_bit((4 as i32), (((((&raw mut (gwlan_logging).event_flag)) as *mut u64)) as *mut u64));
    __wake_up((((&raw mut (gwlan_logging).wait_queue)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 1443
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_logging_set_fw_flush_complete() {
    if (!((gwlan_logging).is_active)) {
        return;
    }
    qdf_atomic_set_bit((3 as i32), (((((&raw mut (gwlan_logging).event_flag)) as *mut u64)) as *mut u64));
    __wake_up((((&raw mut (gwlan_logging).wait_queue)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 1461
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_flush_host_logs_for_fatal() {
    let mut flags: u64 = 0 as u64;
    if (((gwlan_logging).flush_timer_period) == ((0 as u32))) {
        qdf_trace_msg((((56 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: Flush all host logs Setting HOST_LOG_POST_MAS\0".as_ptr()) as *const u8), ((b"wlan_flush_host_logs_for_fatal\0".as_ptr()) as *const u8));
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (gwlan_logging).spin_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    wlan_queue_logmsg_for_app();
    spin_unlock_irqrestore((((&raw mut (gwlan_logging).spin_lock)) as *mut spinlock), flags);
    qdf_atomic_set_bit((1 as i32), (((((&raw mut (gwlan_logging).event_flag)) as *mut u64)) as *mut u64));
    __wake_up((((&raw mut (gwlan_logging).wait_queue)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 1488
unsafe extern "C" fn wlan_get_pkt_stats_free_node() -> i32 {
    let mut ret: i32 = (0 as i32);
    list_add_tail((((&raw mut (*((gwlan_logging).pkt_stats_pcur_node)).node)) as *mut list_head), (((&raw mut (gwlan_logging).pkt_stat_filled_list)) as *mut list_head));
    if (!((list_empty((((((&raw mut (gwlan_logging).pkt_stat_free_list)) as *mut list_head)) as *const list_head))) != 0)) {
        (gwlan_logging).pkt_stats_pcur_node = ((((gwlan_logging).pkt_stat_free_list).next) as *mut pkt_stats_msg);
        list_del_init(((gwlan_logging).pkt_stat_free_list).next);
    } else {
        if (!((list_empty((((((&raw mut (gwlan_logging).pkt_stat_filled_list)) as *mut list_head)) as *const list_head))) != 0)) {
            (gwlan_logging).pkt_stats_pcur_node = ((((gwlan_logging).pkt_stat_filled_list).next) as *mut pkt_stats_msg);
            { let __lp = ((&raw mut (gwlan_logging).pkt_stat_drop_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
            if (((((cds_is_multicast_logging()) as i32)) != 0) && ((!(({ let __a: u32 = (gwlan_logging).pkt_stat_drop_cnt; let __b: u32 = (((64 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0)))) {
                qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: drop_count = %u\0".as_ptr()) as *const u8), ((b"wlan_get_pkt_stats_free_node\0".as_ptr()) as *const u8), (gwlan_logging).pkt_stat_drop_cnt);
            }
            list_del_init(((gwlan_logging).pkt_stat_filled_list).next);
            ret = (1 as i32);
        }
    }
    skb_trim((*((gwlan_logging).pkt_stats_pcur_node)).skb, (0 as u32));
    return ret;
}

// source line 1535
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_pkt_stats_to_logger_thread(mut pl_hdr: *mut core::ffi::c_void, mut pkt_dump: *mut core::ffi::c_void, mut data: *mut core::ffi::c_void) {
    let mut pktlog_hdr: *mut ath_pktlog_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ath_pktlog_hdr);
    let mut pkt_stats_dump: *mut packet_dump = (core::ptr::null_mut::<core::ffi::c_void>() as *mut packet_dump);
    let mut total_stats_len: i32 = (0 as i32);
    let mut wake_up_thread: bool = ((0 as i32)) != 0;
    let mut flags: u64 = 0 as u64;
    let mut ptr: *mut sk_buff = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sk_buff);
    let mut hdr_size: i32 = 0 as i32;
    pktlog_hdr = ((pl_hdr) as *mut ath_pktlog_hdr);
    if (!(!(pktlog_hdr).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid pkt_stats_header\0".as_ptr()) as *const u8), ((b"wlan_pkt_stats_to_logger_thread\0".as_ptr()) as *const u8));
        return;
    }
    pkt_stats_dump = ((pkt_dump) as *mut packet_dump);
    total_stats_len = (((((16u64)).wrapping_add(((core::ptr::read_unaligned(((&raw mut (*(pktlog_hdr)).size)) as *const u16)) as u64)))) as i32);
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (gwlan_logging).pkt_stats_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if (!(!((gwlan_logging).pkt_stats_pcur_node).is_null())) {
        spin_unlock_irqrestore((((&raw mut (gwlan_logging).pkt_stats_lock)) as *mut spinlock), flags);
        return;
    }
    hdr_size = (((48 as u64)) as i32);
    if ((((total_stats_len).wrapping_add(hdr_size))) >= (skb_tailroom((((*((gwlan_logging).pkt_stats_pcur_node)).skb) as *const sk_buff)))) {
        wake_up_thread = ((1 as i32)) != 0;
        wlan_get_pkt_stats_free_node();
    }
    ptr = (*((gwlan_logging).pkt_stats_pcur_node)).skb;
    qdf_mem_copy(skb_put(ptr, (((16u64)) as u32)), ((pktlog_hdr) as *const core::ffi::c_void), (((16u64)) as u32));
    if !(pkt_stats_dump).is_null() {
        qdf_mem_copy(skb_put(ptr, (((8u64)) as u32)), ((pkt_stats_dump) as *const core::ffi::c_void), (((8u64)) as u32));
        { let __up = ((&raw mut (*(pktlog_hdr)).size)) as *mut u16; let __old = core::ptr::read_unaligned(__up); let __nv = __old.wrapping_sub((((8u64)) as u16)); core::ptr::write_unaligned(__up, __nv); __nv };
    }
    if !(data).is_null() {
        qdf_mem_copy(skb_put(ptr, ((core::ptr::read_unaligned(((&raw mut (*(pktlog_hdr)).size)) as *const u16)) as u32)), ((data) as *const core::ffi::c_void), ((core::ptr::read_unaligned(((&raw mut (*(pktlog_hdr)).size)) as *const u16)) as u32));
    }
    if ((!(pkt_stats_dump).is_null()) && (((((core::ptr::read_unaligned(((&raw mut (*(pkt_stats_dump)).r#type)) as *const u8)) as i32)) == ((2 as i32))))) {
        wake_up_thread = ((1 as i32)) != 0;
        wlan_get_pkt_stats_free_node();
    }
    spin_unlock_irqrestore((((&raw mut (gwlan_logging).pkt_stats_lock)) as *mut spinlock), flags);
    if (((1 as i32)) == (((wake_up_thread) as i32))) {
        qdf_atomic_set_bit((2 as i32), (((((&raw mut (gwlan_logging).event_flag)) as *mut u64)) as *mut u64));
        __wake_up((((&raw mut (gwlan_logging).wait_queue)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    }
}

// source line 1614
#[inline(always)]
unsafe extern "C" fn qdf_hal_tx_status_map(mut status: u32) -> u32 {
    match ((status) as i128) {
        1 => '__kf_sw_1: {
            return (0 as u32);
        },
        2 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((1 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((9 as i32)) as u32);
        },
        5 => '__kf_sw_1: {
            return (((6 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (((9 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 1640
#[inline(always)]
unsafe extern "C" fn qdf_hal_rx_status_map(mut status: u32) -> u32 {
    match ((status) as i128) {
        1 => '__kf_sw_1: {
            return (0 as u32);
        },
        2 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        4 => '__kf_sw_1: {
            return (((10 as i32)) as u32);
        },
        5 => '__kf_sw_1: {
            return (((6 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (((10 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 1664
#[inline(always)]
unsafe extern "C" fn qdf_hal_pkt_type_map(mut r#type: u32) -> u32 {
    match ((r#type) as i128) {
        0 => '__kf_sw_1: {
            return (((3 as i32)) as u32);
        },
        1 => '__kf_sw_1: {
            return (((4 as i32)) as u32);
        },
        2 => '__kf_sw_1: {
            return (((5 as i32)) as u32);
        },
        3 => '__kf_sw_1: {
            return (((6 as i32)) as u32);
        },
        _ => '__kf_sw_1: {
            return (((7 as i32)) as u32);
        },
    }
    0 as u32
}

// source line 1694
unsafe extern "C" fn send_packetdump(mut soc: *mut cdp_soc_t, mut vdev_id: u8, mut netbuf: *mut sk_buff, mut status: u8, mut r#type: u8) {
    let mut pktlog_hdr: ath_pktlog_hdr = { let mut __init: ath_pktlog_hdr = core::mem::zeroed();
__init.flags = (0 as u16);
__init };
    let mut pd_hdr: packet_dump = { let mut __init: packet_dump = core::mem::zeroed();
__init.status = (0 as u8);
__init };
    if (!(!(netbuf).is_null())) {
        qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Invalid netbuf\0".as_ptr()) as *const u8), ((b"send_packetdump\0".as_ptr()) as *const u8));
        return;
    }
    if (((3 as i32)) != (cdp_get_opmode(soc, vdev_id))) {
        return;
    }
    { let __up = ((&raw mut (pktlog_hdr).flags)) as *mut u16; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((32768 as i32)) as u16))); core::ptr::write_unaligned(__up, __nv); __nv };
    core::ptr::write_unaligned(((&raw mut (pktlog_hdr).log_type)) as *mut u16, (((11 as i32)) as u16));
    core::ptr::write_unaligned(((&raw mut (pktlog_hdr).size)) as *mut u16, (((((8u64)).wrapping_add((((*(netbuf)).len) as u64)))) as u16));
    core::ptr::write_unaligned(((&raw mut (pd_hdr).status)) as *mut u8, status);
    core::ptr::write_unaligned(((&raw mut (pd_hdr).r#type)) as *mut u8, r#type);
    core::ptr::write_unaligned(((&raw mut (pd_hdr).driver_ts)) as *mut u32, ((qdf_get_monotonic_boottime()) as u32));
    if ((((((r#type) as i32)) == ((3 as i32)))) || (((((r#type) as i32)) == ((4 as i32))))) {
        { let __old = gtx_count; let __nv = (__old).wrapping_add(1); gtx_count = __nv; __old };
    } else {
        if ((((((r#type) as i32)) == ((5 as i32)))) || (((((r#type) as i32)) == ((6 as i32))))) {
            { let __old = grx_count; let __nv = (__old).wrapping_add(1); grx_count = __nv; __old };
        }
    }
    wlan_pkt_stats_to_logger_thread((((((&raw mut (pktlog_hdr))) as *mut ath_pktlog_hdr)) as *mut core::ffi::c_void), (((((&raw mut (pd_hdr))) as *mut packet_dump)) as *mut core::ffi::c_void), (((*(netbuf)).data) as *mut core::ffi::c_void));
}

// source line 1738
unsafe extern "C" fn send_packetdump_monitor(mut r#type: u8) {
    let mut pktlog_hdr: ath_pktlog_hdr = { let mut __init: ath_pktlog_hdr = core::mem::zeroed();
__init.flags = (0 as u16);
__init };
    let mut pd_hdr: packet_dump = { let mut __init: packet_dump = core::mem::zeroed();
__init.status = (0 as u8);
__init };
    { let __up = ((&raw mut (pktlog_hdr).flags)) as *mut u16; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((((32768 as i32)) as u16))); core::ptr::write_unaligned(__up, __nv); __nv };
    core::ptr::write_unaligned(((&raw mut (pktlog_hdr).log_type)) as *mut u16, (((11 as i32)) as u16));
    core::ptr::write_unaligned(((&raw mut (pktlog_hdr).size)) as *mut u16, (((8u64)) as u16));
    core::ptr::write_unaligned(((&raw mut (pd_hdr).r#type)) as *mut u8, r#type);
    qdf_trace_msg((((51 as i32)) as u32), (((8 as i32)) as u32), ((b"fate Tx-Rx %s: type: %d\0".as_ptr()) as *const u8), ((b"send_packetdump_monitor\0".as_ptr()) as *const u8), ((r#type) as i32));
    wlan_pkt_stats_to_logger_thread((((((&raw mut (pktlog_hdr))) as *mut ath_pktlog_hdr)) as *mut core::ffi::c_void), (((((&raw mut (pd_hdr))) as *mut packet_dump)) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 1756
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_deregister_txrx_packetdump(mut pdev_id: u8) {
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"wlan_deregister_txrx_packetdump\0".as_ptr()) as *const u8));
    if (!(!(soc).is_null())) {
        return;
    }
    if (((((gtx_count) as i32)) != 0) || ((((grx_count) as i32)) != 0)) {
        cdp_deregister_packetdump_cb(((soc) as *mut cdp_soc_t), pdev_id);
        wma_deregister_packetdump_callback();
        send_packetdump_monitor((((2 as i32)) as u8));
        csr_packetdump_timer_stop();
        gtx_count = (0 as u8);
        grx_count = (0 as u8);
    } else {
        qdf_trace_msg((((51 as i32)) as u32), (((8 as i32)) as u32), ((b"%s: deregistered packetdump already\0".as_ptr()) as *const u8), ((b"wlan_deregister_txrx_packetdump\0".as_ptr()) as *const u8));
    }
}

// source line 1788
unsafe extern "C" fn check_txrx_packetdump_count(mut pdev_id: u8) -> bool {
    if ((((((gtx_count) as i32)) == ((32 as i32)))) || (((((grx_count) as i32)) == ((32 as i32))))) {
        qdf_trace_msg((((51 as i32)) as u32), (((8 as i32)) as u32), ((b"%s gtx_count: %d grx_count: %d deregister packetdump\0".as_ptr()) as *const u8), ((b"check_txrx_packetdump_count\0".as_ptr()) as *const u8), ((gtx_count) as i32), ((grx_count) as i32));
        wlan_deregister_txrx_packetdump(pdev_id);
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 1816
unsafe extern "C" fn tx_packetdump_cb(mut soc: *mut cdp_soc_t, mut pdev_id: u8, mut vdev_id: u8, mut netbuf: *mut sk_buff, mut status: u32, mut r#type: u32) {
    let mut temp: bool = false;
    let mut tx_status: u32 = qdf_hal_tx_status_map(status);
    let mut pkt_type: u32 = qdf_hal_pkt_type_map(r#type);
    if (!(!(soc).is_null())) {
        return;
    }
    temp = check_txrx_packetdump_count(pdev_id);
    if temp {
        return;
    }
    send_packetdump(soc, vdev_id, netbuf, ((tx_status) as u8), ((pkt_type) as u8));
}

// source line 1852
unsafe extern "C" fn rx_packetdump_cb(mut soc: *mut cdp_soc_t, mut pdev_id: u8, mut vdev_id: u8, mut netbuf: *mut sk_buff, mut status: u32, mut r#type: u32) {
    let mut temp: bool = false;
    let mut rx_status: u32 = qdf_hal_rx_status_map(status);
    let mut pkt_type: u32 = qdf_hal_pkt_type_map(r#type);
    if (!(!(soc).is_null())) {
        return;
    }
    temp = check_txrx_packetdump_count(pdev_id);
    if temp {
        return;
    }
    send_packetdump(soc, vdev_id, netbuf, ((rx_status) as u8), ((pkt_type) as u8));
}

// source line 1872
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_register_txrx_packetdump(mut pdev_id: u8) {
    let mut soc: *mut core::ffi::c_void = __cds_get_context((((71 as i32)) as u32), ((b"wlan_register_txrx_packetdump\0".as_ptr()) as *const u8));
    if (!(!(soc).is_null())) {
        return;
    }
    cdp_register_packetdump_cb(((soc) as *mut cdp_soc_t), pdev_id, Some(tx_packetdump_cb), Some(rx_packetdump_cb));
    wma_register_packetdump_callback(Some(tx_packetdump_cb), Some(rx_packetdump_cb));
    send_packetdump_monitor((((1 as i32)) as u8));
    gtx_count = (0 as u8);
    grx_count = (0 as u8);
    csr_packetdump_timer_start();
}

// source line 1892
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_set_chipset_stats_bit(mut is_drv_dump_in_progress_valid: bool, mut dump_in_progress: u8) {
    let mut final_dump_inprogress_val: u8 = (0 as u8);
    let mut status: u32 = 0 as u32;
    if is_drv_dump_in_progress_valid {
        final_dump_inprogress_val = dump_in_progress;
    } else {
        status = qdf_get_dump_inprogress((((&raw mut (final_dump_inprogress_val))) as *mut u8));
        if (((0 as u32)) != (status)) {
            qdf_trace_msg((((56 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: Failed to get dump_inprogress from cnss\0".as_ptr()) as *const u8), ((b"wlan_set_chipset_stats_bit\0".as_ptr()) as *const u8));
            return;
        }
    }
    if (final_dump_inprogress_val) != 0 {
        __qdf_trace_noop((((56 as i32)) as u32), ((b"setting chipset stats event flags\0".as_ptr()) as *const u8));
        (gwlan_logging).is_dump_in_progress = ((1 as i32)) != 0;
        qdf_atomic_set_bit((5 as i32), (((((&raw mut (gwlan_logging).event_flag)) as *mut u64)) as *mut u64));
        qdf_atomic_set_bit((6 as i32), (((((&raw mut (gwlan_logging).event_flag)) as *mut u64)) as *mut u64));
    }
}

