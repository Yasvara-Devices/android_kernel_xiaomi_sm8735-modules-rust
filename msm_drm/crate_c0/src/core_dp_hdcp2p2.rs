// ===========================================================================
// LAYER 1: Module Core Logic — dp_hdcp2p2
// Source: qcom/opensource/display-drivers/msm/dp/dp_hdcp2p2.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 76
#[inline(always)]
unsafe extern "C" fn dp_hdcp2p2_valid_handle(mut ctrl: *mut dp_hdcp2p2_ctrl) -> i32 {
    if (!(!(ctrl).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_hdcp2p2_valid_handle\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*(ctrl)).lib_ctx).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]HDCP library needs to be acquired\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]HDCP library needs to be acquired\n\0".as_ptr()) as *const u8), ((b"dp_hdcp2p2_valid_handle\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*(ctrl)).lib).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid lib ops data\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid lib ops data\n\0".as_ptr()) as *const u8), ((b"dp_hdcp2p2_valid_handle\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 109
unsafe extern "C" fn dp_hdcp2p2_copy_buf(mut ctrl: *mut dp_hdcp2p2_ctrl, mut data: *mut hdcp_transport_wakeup_data) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut num_messages: u32 = (0 as u32);
    if (((!(!(data).is_null()))) || ((!(!((*(data)).message_data).is_null())))) {
        return (0 as i32);
    }
    mutex_lock((((&raw mut (*(ctrl)).msg_lock)) as *mut mutex));
    num_messages = (*((*(data)).message_data)).num_messages;
    (*(ctrl)).total_message_length = (0 as u32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (num_messages))) { break '__kf_loop_1; }
            { let __lp = ((&raw mut (*(ctrl)).total_message_length)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(((*((((&raw const (*((*(data)).message_data)).messages)) as *const sde_hdcp_2x_msg_part)).wrapping_offset((i) as isize))).length); *__lp = __nv; __nv };
        }
    }
    memcpy((((((&raw mut (*(ctrl)).msg_part)) as *mut sde_hdcp_2x_msg_part)) as *mut core::ffi::c_void), (((((&raw const (*((*(data)).message_data)).messages)) as *const sde_hdcp_2x_msg_part)) as *const core::ffi::c_void), (64u64));
    (*(ctrl)).rx_status = (*((*(data)).message_data)).rx_status;
    (*(ctrl)).abort_mask = (*(data)).abort_mask;
    if (!(((*(ctrl)).total_message_length) != 0)) {
        mutex_unlock((((&raw mut (*(ctrl)).msg_lock)) as *mut mutex));
        return (0 as i32);
    }
    ((*(ctrl)).response).data = (*(data)).buf;
    ((*(ctrl)).response).length = (*(ctrl)).total_message_length;
    ((*(ctrl)).request).data = (*(data)).buf;
    ((*(ctrl)).request).length = (*(ctrl)).total_message_length;
    (*(ctrl)).transaction_delay = (*(data)).transaction_delay;
    (*(ctrl)).transaction_timeout = (*(data)).transaction_timeout;
    mutex_unlock((((&raw mut (*(ctrl)).msg_lock)) as *mut mutex));
    return (0 as i32);
}

// source line 151
unsafe extern "C" fn dp_hdcp2p2_send_auth_status(mut ctrl: *mut dp_hdcp2p2_ctrl) {
    ((((*(ctrl)).init_data).notify_status).unwrap_unchecked())(((*(ctrl)).init_data).cb_data, ((atomic_read((((((&raw mut (*(ctrl)).auth_state)) as *mut atomic_t)) as *const atomic_t))) as u32));
}

// source line 157
unsafe extern "C" fn dp_hdcp2p2_set_interrupts(mut ctrl: *mut dp_hdcp2p2_ctrl, mut enable: bool) {
    let mut base: *mut core::ffi::c_void = (*(((*(ctrl)).init_data).dp_ahb)).base;
    let mut intr: *mut dp_hdcp2p2_interrupts = (*(ctrl)).intr;
    if (atomic_read((((((&raw mut (*(ctrl)).abort)) as *mut atomic_t)) as *const atomic_t))) != 0 {
        return;
    }
    '__kf_loop_1: while ((!(intr).is_null()) && (((*(intr)).reg) != 0)) {
        let mut int_set: *mut dp_hdcp2p2_int_set = (*(intr)).int_set;
        let mut interrupts: u32 = (0 as u32);
        '__kf_loop_2: while ((!(int_set).is_null()) && (((*(int_set)).interrupt) != 0)) {
            { let __old = interrupts; let __nv = (__old | ((*(int_set)).interrupt)); interrupts = __nv; __nv };
            { let __old = int_set; let __nv = (__old).wrapping_offset(1); int_set = __nv; __old };
        }
        if enable {
            writel_relaxed(((readl_relaxed((((((base) as *mut u8).wrapping_offset(((*(intr)).reg) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void))) | (interrupts)), (((((base) as *mut u8).wrapping_offset(((*(intr)).reg) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        } else {
            writel_relaxed(((readl_relaxed((((((base) as *mut u8).wrapping_offset(((*(intr)).reg) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void))) & ((!(interrupts)))), (((((base) as *mut u8).wrapping_offset(((*(intr)).reg) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
        }
        { let __old = intr; let __nv = (__old).wrapping_offset(1); intr = __nv; __old };
    }
}

// source line 184
unsafe extern "C" fn dp_hdcp2p2_wakeup(mut data: *mut hdcp_transport_wakeup_data) -> i32 {
    let mut ctrl: *mut dp_hdcp2p2_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_hdcp2p2_ctrl);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut __tmp: *mut __anon_rec_76ead945d92b = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __anon_rec_76ead945d92b);
    let mut __val: u32 = 0 as u32;
    let mut __ret: u32 = 0 as u32;
    let mut __recsize: u64 = 0 as u64;
    let mut __kfifo: *mut __kfifo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __kfifo);
    let mut __tmpq: *mut __anon_rec_76ead945d92b = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __anon_rec_76ead945d92b);
    let mut __tmpl: *mut __anon_rec_76ead945d92b = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __anon_rec_76ead945d92b);
    let mut __tmp__2: *mut __anon_rec_76ead945d92b = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __anon_rec_76ead945d92b);
    let mut __val__3: u32 = 0 as u32;
    let mut __ret__4: u32 = 0 as u32;
    let mut __recsize__5: u64 = 0 as u64;
    let mut __kfifo__6: *mut __kfifo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __kfifo);
    let mut __tmpq__7: *mut __anon_rec_76ead945d92b = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __anon_rec_76ead945d92b);
    let mut __tmpl__8: *mut __anon_rec_76ead945d92b = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __anon_rec_76ead945d92b);
    let mut __tmp__9: *mut __anon_rec_76ead945d92b = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __anon_rec_76ead945d92b);
    let mut __val__10: u32 = 0 as u32;
    let mut __ret__11: u32 = 0 as u32;
    let mut __recsize__12: u64 = 0 as u64;
    let mut __kfifo__13: *mut __kfifo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __kfifo);
    let mut __tmpq__14: *mut __anon_rec_76ead945d92b = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __anon_rec_76ead945d92b);
    let mut __tmpl__15: *mut __anon_rec_76ead945d92b = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __anon_rec_76ead945d92b);
    '__lbl_exit: {
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_hdcp2p2_wakeup\0".as_ptr()) as *const u8), (188 as i32), (8 as i32), (4369 as i32), (3235823343 as u32));
        if (!(!(data).is_null())) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_hdcp2p2_wakeup\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            return ((22 as i32)).wrapping_neg();
        }
        ctrl = (((*(data)).context) as *mut dp_hdcp2p2_ctrl);
        if (!(!(ctrl).is_null())) {
            {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]invalid ctrl\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid ctrl\n\0".as_ptr()) as *const u8), ((b"dp_hdcp2p2_wakeup\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            return ((22 as i32)).wrapping_neg();
        }
        if (dp_hdcp2p2_copy_buf(ctrl, data)) != 0 {
            break '__lbl_exit;
        }
        (*(ctrl)).polling = ((0 as i32)) != 0;
        match (((*(data)).cmd) as i128) {
            3 => '__kf_sw_1: {
                atomic_set((((&raw mut (*(ctrl)).auth_state)) as *mut atomic_t), (2 as i32));
                { let mut __tmp: *mut __anon_rec_76ead945d92b = (((&raw mut (*(ctrl)).cmd_q)) as *mut __anon_rec_76ead945d92b);
let mut __val: u32 = (*(data)).cmd;
let mut __ret: u32 = 0 as u32;
let mut __recsize: u64 = (0u64);
let mut __kfifo: *mut __kfifo = (((&raw mut (*(__tmp)).kfifo)) as *mut __kfifo);
if (__recsize) != 0 {
    __ret = __kfifo_in_r(__kfifo, (((((&raw mut (__val))) as *mut u32)) as *const core::ffi::c_void), (((4u64)) as u32), __recsize);
} else {
    __ret = (((!(({ let mut __tmpq: *mut __anon_rec_76ead945d92b = __tmp;
(((({ let mut __tmpl: *mut __anon_rec_76ead945d92b = __tmpq;
((((*(__tmpl)).kfifo).r#in).wrapping_sub(((*(__tmpl)).kfifo).out)) }) > (((*(__tmpq)).kfifo).mask))) as i32) }) != 0))) as u32);
    if (__ret) != 0 {
        (*((((&raw mut (*(__tmp)).buf)) as *mut u32)).wrapping_offset(((((*(__kfifo)).r#in) & (((*(__tmp)).kfifo).mask))) as isize)) = (*((((&raw mut (__val))) as *mut u32)));
        {
            {
            }
            core::arch::asm!("dmb ishst", options(nostack));
        }
        { let __lp = ((&raw mut (*(__kfifo)).r#in)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
}
__ret };
                __wake_up((((&raw mut (*(ctrl)).wait_q)) as *mut wait_queue_head), (((3 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                break '__kf_sw_1;
            },
            4 => '__kf_sw_1: {
                atomic_set((((&raw mut (*(ctrl)).auth_state)) as *mut atomic_t), (3 as i32));
                { let mut __tmp__2: *mut __anon_rec_76ead945d92b = (((&raw mut (*(ctrl)).cmd_q)) as *mut __anon_rec_76ead945d92b);
let mut __val__3: u32 = (*(data)).cmd;
let mut __ret__4: u32 = 0 as u32;
let mut __recsize__5: u64 = (0u64);
let mut __kfifo__6: *mut __kfifo = (((&raw mut (*(__tmp__2)).kfifo)) as *mut __kfifo);
if (__recsize__5) != 0 {
    __ret__4 = __kfifo_in_r(__kfifo__6, (((((&raw mut (__val__3))) as *mut u32)) as *const core::ffi::c_void), (((4u64)) as u32), __recsize__5);
} else {
    __ret__4 = (((!(({ let mut __tmpq__7: *mut __anon_rec_76ead945d92b = __tmp__2;
(((({ let mut __tmpl__8: *mut __anon_rec_76ead945d92b = __tmpq__7;
((((*(__tmpl__8)).kfifo).r#in).wrapping_sub(((*(__tmpl__8)).kfifo).out)) }) > (((*(__tmpq__7)).kfifo).mask))) as i32) }) != 0))) as u32);
    if (__ret__4) != 0 {
        (*((((&raw mut (*(__tmp__2)).buf)) as *mut u32)).wrapping_offset(((((*(__kfifo__6)).r#in) & (((*(__tmp__2)).kfifo).mask))) as isize)) = (*((((&raw mut (__val__3))) as *mut u32)));
        {
            {
            }
            core::arch::asm!("dmb ishst", options(nostack));
        }
        { let __lp = ((&raw mut (*(__kfifo__6)).r#in)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
}
__ret__4 };
                kthread_park((*(ctrl)).thread);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                { let mut __tmp__9: *mut __anon_rec_76ead945d92b = (((&raw mut (*(ctrl)).cmd_q)) as *mut __anon_rec_76ead945d92b);
let mut __val__10: u32 = (*(data)).cmd;
let mut __ret__11: u32 = 0 as u32;
let mut __recsize__12: u64 = (0u64);
let mut __kfifo__13: *mut __kfifo = (((&raw mut (*(__tmp__9)).kfifo)) as *mut __kfifo);
if (__recsize__12) != 0 {
    __ret__11 = __kfifo_in_r(__kfifo__13, (((((&raw mut (__val__10))) as *mut u32)) as *const core::ffi::c_void), (((4u64)) as u32), __recsize__12);
} else {
    __ret__11 = (((!(({ let mut __tmpq__14: *mut __anon_rec_76ead945d92b = __tmp__9;
(((({ let mut __tmpl__15: *mut __anon_rec_76ead945d92b = __tmpq__14;
((((*(__tmpl__15)).kfifo).r#in).wrapping_sub(((*(__tmpl__15)).kfifo).out)) }) > (((*(__tmpq__14)).kfifo).mask))) as i32) }) != 0))) as u32);
    if (__ret__11) != 0 {
        (*((((&raw mut (*(__tmp__9)).buf)) as *mut u32)).wrapping_offset(((((*(__kfifo__13)).r#in) & (((*(__tmp__9)).kfifo).mask))) as isize)) = (*((((&raw mut (__val__10))) as *mut u32)));
        {
            {
            }
            core::arch::asm!("dmb ishst", options(nostack));
        }
        { let __lp = ((&raw mut (*(__kfifo__13)).r#in)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
}
__ret__11 };
                __wake_up((((&raw mut (*(ctrl)).wait_q)) as *mut wait_queue_head), (((3 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                break '__kf_sw_1;
            },
        }
    } // label: exit
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_hdcp2p2_wakeup\0".as_ptr()) as *const u8), (222 as i32), (8 as i32), (8738 as i32), (*(data)).cmd, (3235823343 as u32));
    return (0 as i32);
    0 as i32
}

// source line 226
#[inline(always)]
unsafe extern "C" fn dp_hdcp2p2_wakeup_lib(mut ctrl: *mut dp_hdcp2p2_ctrl, mut data: *mut sde_hdcp_2x_wakeup_data) {
    let mut rc: i32 = (0 as i32);
    if ((((((((!(ctrl).is_null()) && (!((*(ctrl)).lib).is_null()))) && (((*((*(ctrl)).lib)).wakeup).is_some()))) && (!(data).is_null()))) && ((((*(data)).cmd) != ((0 as u32))))) {
        rc = (((*((*(ctrl)).lib)).wakeup).unwrap_unchecked())(data);
        if (rc) != 0 {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]error sending %s to lib\n\0".as_ptr()) as *const u8), (*(get_current())).pid, sde_hdcp_2x_cmd_to_str((*(data)).cmd));
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]error sending %s to lib\n\0".as_ptr()) as *const u8), ((b"dp_hdcp2p2_wakeup_lib\0".as_ptr()) as *const u8), (*(get_current())).pid, sde_hdcp_2x_cmd_to_str((*(data)).cmd)) };
        }
    }
}

// source line 240
unsafe extern "C" fn dp_hdcp2p2_reset(mut ctrl: *mut dp_hdcp2p2_ctrl) {
    if (!(!(ctrl).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_hdcp2p2_reset\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    (*(ctrl)).sink_status = (0 as u32);
    atomic_set((((&raw mut (*(ctrl)).auth_state)) as *mut atomic_t), (0 as i32));
}

// source line 251
unsafe extern "C" fn dp_hdcp2p2_register(mut input: *mut core::ffi::c_void, mut mst_enabled: bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut ctrl: *mut dp_hdcp2p2_ctrl = ((input) as *mut dp_hdcp2p2_ctrl);
    let mut cdata: sde_hdcp_2x_wakeup_data = { let mut __init: sde_hdcp_2x_wakeup_data = core::mem::zeroed();
__init.cmd = (((1 as i32)) as u32);
__init };
    rc = dp_hdcp2p2_valid_handle(ctrl);
    if (rc) != 0 {
        return rc;
    }
    if mst_enabled {
        (cdata).device_type = (((32771 as i32)) as u32);
    } else {
        (cdata).device_type = (((32770 as i32)) as u32);
    }
    (cdata).context = (*(ctrl)).lib_ctx;
    rc = (((*((*(ctrl)).lib)).wakeup).unwrap_unchecked())((((&raw mut (cdata))) as *mut sde_hdcp_2x_wakeup_data));
    return rc;
}

// source line 272
unsafe extern "C" fn dp_hdcp2p2_on(mut input: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut ctrl: *mut dp_hdcp2p2_ctrl = ((input) as *mut dp_hdcp2p2_ctrl);
    let mut cdata: sde_hdcp_2x_wakeup_data = { let mut __init: sde_hdcp_2x_wakeup_data = core::mem::zeroed();
__init.cmd = (0 as u32);
__init };
    rc = dp_hdcp2p2_valid_handle(ctrl);
    if (rc) != 0 {
        return rc;
    }
    (cdata).cmd = (((3 as i32)) as u32);
    (cdata).context = (*(ctrl)).lib_ctx;
    rc = (((*((*(ctrl)).lib)).wakeup).unwrap_unchecked())((((&raw mut (cdata))) as *mut sde_hdcp_2x_wakeup_data));
    if (rc) != 0 {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[e][%-4d]Unable to start the HDCP 2.2 library (%d)\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
        }
        { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Unable to start the HDCP 2.2 library (%d)\n\0".as_ptr()) as *const u8), ((b"dp_hdcp2p2_on\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
    }
    return rc;
}

// source line 291
unsafe extern "C" fn dp_hdcp2p2_off(mut input: *mut core::ffi::c_void) {
    let mut rc: i32 = 0 as i32;
    let mut ctrl: *mut dp_hdcp2p2_ctrl = ((input) as *mut dp_hdcp2p2_ctrl);
    let mut cdata: sde_hdcp_2x_wakeup_data = { let mut __init: sde_hdcp_2x_wakeup_data = core::mem::zeroed();
__init.cmd = (((2 as i32)) as u32);
__init };
    rc = dp_hdcp2p2_valid_handle(ctrl);
    if (rc) != 0 {
        return;
    }
    dp_hdcp2p2_set_interrupts(ctrl, ((0 as i32)) != 0);
    dp_hdcp2p2_reset(ctrl);
    kthread_park((*(ctrl)).thread);
    (cdata).context = (*(ctrl)).lib_ctx;
    (((*((*(ctrl)).lib)).wakeup).unwrap_unchecked())((((&raw mut (cdata))) as *mut sde_hdcp_2x_wakeup_data));
}

// source line 311
unsafe extern "C" fn dp_hdcp2p2_authenticate(mut input: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut ctrl: *mut dp_hdcp2p2_ctrl = ((input) as *mut dp_hdcp2p2_ctrl);
    let mut cdata: hdcp_transport_wakeup_data = { let mut __init: hdcp_transport_wakeup_data = core::mem::zeroed();
__init.cmd = (((7 as i32)) as u32);
__init };
    rc = dp_hdcp2p2_valid_handle(ctrl);
    if (rc) != 0 {
        return rc;
    }
    dp_hdcp2p2_set_interrupts(ctrl, ((1 as i32)) != 0);
    (*(ctrl)).sink_status = (((1 as i32)) as u32);
    atomic_set((((&raw mut (*(ctrl)).auth_state)) as *mut atomic_t), (1 as i32));
    if kthread_should_park() {
        kthread_park((*(ctrl)).thread);
    }
    { let mut __tmp: *mut __anon_rec_76ead945d92b = (((&raw mut (*(ctrl)).cmd_q)) as *mut __anon_rec_76ead945d92b);
{ let __lp = ((&raw mut ((*(__tmp)).kfifo).r#in)) as *mut u32; let __v: u32 = { let __lp = ((&raw mut ((*(__tmp)).kfifo).out)) as *mut u32; let __v: u32 = (0 as u32); *__lp = __v; __v }; *__lp = __v; __v } };
    kthread_unpark((*(ctrl)).thread);
    (cdata).context = input;
    dp_hdcp2p2_wakeup((((&raw mut (cdata))) as *mut hdcp_transport_wakeup_data));
    return rc;
}

// source line 337
unsafe extern "C" fn dp_hdcp2p2_reauthenticate(mut input: *mut core::ffi::c_void) -> i32 {
    let mut ctrl: *mut dp_hdcp2p2_ctrl = ((input) as *mut dp_hdcp2p2_ctrl);
    if (!(!(ctrl).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_hdcp2p2_reauthenticate\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    dp_hdcp2p2_reset(((input) as *mut dp_hdcp2p2_ctrl));
    return dp_hdcp2p2_authenticate(input);
}

// source line 351
unsafe extern "C" fn dp_hdcp2p2_min_level_change(mut client_ctx: *mut core::ffi::c_void, mut min_enc_level: u8) {
    let mut ctrl: *mut dp_hdcp2p2_ctrl = ((client_ctx) as *mut dp_hdcp2p2_ctrl);
    let mut cdata: sde_hdcp_2x_wakeup_data = { let mut __init: sde_hdcp_2x_wakeup_data = core::mem::zeroed();
__init.cmd = (((14 as i32)) as u32);
__init };
    if (!(!(ctrl).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_hdcp2p2_min_level_change\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    (cdata).context = (*(ctrl)).lib_ctx;
    (cdata).min_enc_level = min_enc_level;
    dp_hdcp2p2_wakeup_lib(ctrl, (((&raw mut (cdata))) as *mut sde_hdcp_2x_wakeup_data));
}

// source line 368
unsafe extern "C" fn dp_hdcp2p2_aux_read_message(mut ctrl: *mut dp_hdcp2p2_ctrl) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut max_size: i32 = 0 as i32;
    let mut read_size: i32 = 0 as i32;
    let mut bytes_read: i32 = 0 as i32;
    let mut size: i32 = 0 as i32;
    let mut offset: i32 = 0 as i32;
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut diff_ms: i64 = 0 as i64;
    let mut start_read: i64 = 0 as i64;
    let mut finish_read: i64 = 0 as i64;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut __UNIQUE_ID_x__719: i32 = 0 as i32;
    let mut __UNIQUE_ID_y__720: i32 = 0 as i32;
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__4: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_exit: {
        rc = (0 as i32);
        max_size = (16 as i32);
        read_size = (0 as i32);
        bytes_read = (0 as i32);
        size = ((((*(ctrl)).request).length) as i32);
        offset = (((*((((&raw mut (*(ctrl)).msg_part)) as *mut sde_hdcp_2x_msg_part))).offset) as i32);
        buf = ((*(ctrl)).request).data;
        if ((((atomic_read((((((&raw mut (*(ctrl)).auth_state)) as *mut atomic_t)) as *const atomic_t))) == ((0 as i32)))) || (((atomic_read((((((&raw mut (*(ctrl)).auth_state)) as *mut atomic_t)) as *const atomic_t))) == ((3 as i32))))) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid hdcp state\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid hdcp state\n\0".as_ptr()) as *const u8), ((b"dp_hdcp2p2_aux_read_message\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        if (!(!(buf).is_null())) {
            {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]invalid request buffer\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid request buffer\n\0".as_ptr()) as *const u8), ((b"dp_hdcp2p2_aux_read_message\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        {
            {
                ipc_logging_context__2 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__2, ((b"[d][%-4d]offset(0x%x), size(%d)\n\0".as_ptr()) as *const u8), (*(get_current())).pid, offset, size);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]offset(0x%x), size(%d)\n\0".as_ptr()) as *const u8), (*(get_current())).pid, offset, size);
                } else {
                    (0 as i32);
                }
            }
        }
        start_read = ktime_get();
        '__kf_loop_1: loop {
            '__kf_dw_1: {
                read_size = { let mut __UNIQUE_ID_x__719: i32 = size;
let mut __UNIQUE_ID_y__720: i32 = max_size;
{
    {
    }
}
(if ((__UNIQUE_ID_x__719) < (__UNIQUE_ID_y__720)) { __UNIQUE_ID_x__719 } else { __UNIQUE_ID_y__720 }) };
                bytes_read = ((drm_dp_dpcd_read(((*(ctrl)).init_data).drm_aux, ((offset) as u32), ((buf) as *mut core::ffi::c_void), ((read_size) as u64))) as i32);
                if ((bytes_read) != (read_size)) {
                    {
                        {
                            ipc_logging_context__3 = get_ipc_log_context();
                            ipc_log_string(ipc_logging_context__3, ((b"[e][%-4d]fail: offset(0x%x), size(0x%x), rc(0x%x)\n\0".as_ptr()) as *const u8), (*(get_current())).pid, offset, read_size, bytes_read);
                        }
                        { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]fail: offset(0x%x), size(0x%x), rc(0x%x)\n\0".as_ptr()) as *const u8), ((b"dp_hdcp2p2_aux_read_message\0".as_ptr()) as *const u8), (*(get_current())).pid, offset, read_size, bytes_read) };
                    }
                    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_hdcp2p2_aux_read_message\0".as_ptr()) as *const u8), (403 as i32), (8 as i32), (4369 as i32), offset, read_size, bytes_read, (3235823343 as u32));
                    rc = ((22 as i32)).wrapping_neg();
                    break '__kf_loop_1;
                }
                { let __old = buf; let __nv = __old.wrapping_offset((read_size) as isize); buf = __nv; __nv };
                { let __old = offset; let __nv = __old.wrapping_add(read_size); offset = __nv; __nv };
                { let __old = size; let __nv = __old.wrapping_sub(read_size); size = __nv; __nv };
            }
            if !(((size) > ((0 as i32)))) { break '__kf_loop_1; }
        }
        finish_read = ktime_get();
        diff_ms = ktime_ms_delta(finish_read, start_read);
        if ((((*(ctrl)).transaction_timeout) != 0) && (((diff_ms) > ((((*(ctrl)).transaction_timeout) as i64))))) {
            {
                {
                    ipc_logging_context__4 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__4, ((b"[e][%-4d]HDCP read timeout exceeded (%lldms > %ums)\n\0".as_ptr()) as *const u8), (*(get_current())).pid, diff_ms, (*(ctrl)).transaction_timeout);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]HDCP read timeout exceeded (%lldms > %ums)\n\0".as_ptr()) as *const u8), ((b"dp_hdcp2p2_aux_read_message\0".as_ptr()) as *const u8), (*(get_current())).pid, diff_ms, (*(ctrl)).transaction_timeout) };
            }
            rc = ((110 as i32)).wrapping_neg();
        }
    } // label: exit
    return rc;
    0 as i32
}

// source line 424
unsafe extern "C" fn dp_hdcp2p2_aux_write_message(mut ctrl: *mut dp_hdcp2p2_ctrl, mut buf: *mut u8, mut size: i32, mut offset: u32, mut timeout: u32) -> i32 {
    let mut max_size: i32 = (16 as i32);
    let mut rc: i32 = (0 as i32);
    let mut write_size: i32 = (0 as i32);
    let mut bytes_written: i32 = (0 as i32);
    {
        {
            let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
            ipc_log_string(ipc_logging_context, ((b"[d][%-4d]offset(0x%x), size(%d)\n\0".as_ptr()) as *const u8), (*(get_current())).pid, offset, size);
        }
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]offset(0x%x), size(%d)\n\0".as_ptr()) as *const u8), (*(get_current())).pid, offset, size);
            } else {
                (0 as i32);
            }
        }
    }
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            write_size = { let mut __UNIQUE_ID_x__722: i32 = size;
let mut __UNIQUE_ID_y__723: i32 = max_size;
{
    {
    }
}
(if ((__UNIQUE_ID_x__722) < (__UNIQUE_ID_y__723)) { __UNIQUE_ID_x__722 } else { __UNIQUE_ID_y__723 }) };
            bytes_written = ((drm_dp_dpcd_write(((*(ctrl)).init_data).drm_aux, offset, ((buf) as *mut core::ffi::c_void), ((write_size) as u64))) as i32);
            if ((bytes_written) != (write_size)) {
                {
                    {
                        let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context, ((b"[e][%-4d]fail: offset(0x%x), size(0x%x), rc(0x%x)\n\0".as_ptr()) as *const u8), (*(get_current())).pid, offset, write_size, bytes_written);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]fail: offset(0x%x), size(0x%x), rc(0x%x)\n\0".as_ptr()) as *const u8), ((b"dp_hdcp2p2_aux_write_message\0".as_ptr()) as *const u8), (*(get_current())).pid, offset, write_size, bytes_written) };
                }
                sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_hdcp2p2_aux_write_message\0".as_ptr()) as *const u8), (443 as i32), (8 as i32), (4369 as i32), offset, write_size, bytes_written, (3235823343 as u32));
                rc = ((22 as i32)).wrapping_neg();
                break '__kf_loop_1;
            }
            { let __old = buf; let __nv = __old.wrapping_offset((write_size) as isize); buf = __nv; __nv };
            { let __old = offset; let __nv = __old.wrapping_add(((write_size) as u32)); offset = __nv; __nv };
            { let __old = size; let __nv = __old.wrapping_sub(write_size); size = __nv; __nv };
        }
        if !(((size) > ((0 as i32)))) { break '__kf_loop_1; }
    }
    return rc;
}

// source line 456
unsafe extern "C" fn dp_hdcp2p2_feature_supported(mut input: *mut core::ffi::c_void) -> bool {
    let mut rc: i32 = 0 as i32;
    let mut ctrl: *mut dp_hdcp2p2_ctrl = ((input) as *mut dp_hdcp2p2_ctrl);
    let mut lib: *mut sde_hdcp_2x_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hdcp_2x_ops);
    let mut supported: bool = ((0 as i32)) != 0;
    rc = dp_hdcp2p2_valid_handle(ctrl);
    if (rc) != 0 {
        return supported;
    }
    lib = (*(ctrl)).lib;
    if ((*(lib)).feature_supported).is_some() {
        supported = (((*(lib)).feature_supported).unwrap_unchecked())((*(ctrl)).lib_ctx);
    }
    return supported;
}

// source line 475
unsafe extern "C" fn dp_hdcp2p2_force_encryption(mut data: *mut core::ffi::c_void, mut enable: bool) {
    let mut rc: i32 = 0 as i32;
    let mut ctrl: *mut dp_hdcp2p2_ctrl = ((data) as *mut dp_hdcp2p2_ctrl);
    let mut lib: *mut sde_hdcp_2x_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_hdcp_2x_ops);
    rc = dp_hdcp2p2_valid_handle(ctrl);
    if (rc) != 0 {
        return;
    }
    lib = (*(ctrl)).lib;
    if ((*(lib)).force_encryption).is_some() {
        (((*(lib)).force_encryption).unwrap_unchecked())((*(ctrl)).lib_ctx, enable);
    }
}

// source line 490
unsafe extern "C" fn dp_hdcp2p2_send_msg(mut ctrl: *mut dp_hdcp2p2_ctrl) {
    let mut rc: i32 = 0 as i32;
    let mut cdata: sde_hdcp_2x_wakeup_data = core::mem::zeroed::<sde_hdcp_2x_wakeup_data>();
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_exit: {
        rc = (0 as i32);
        cdata = { let mut __init: sde_hdcp_2x_wakeup_data = core::mem::zeroed();
__init.cmd = (0 as u32);
__init };
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_hdcp2p2_send_msg\0".as_ptr()) as *const u8), (495 as i32), (8 as i32), (4369 as i32), (3235823343 as u32));
        if (!(!(ctrl).is_null())) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_hdcp2p2_send_msg\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        (cdata).context = (*(ctrl)).lib_ctx;
        if ((atomic_read((((((&raw mut (*(ctrl)).auth_state)) as *mut atomic_t)) as *const atomic_t))) == ((0 as i32))) {
            {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]hdcp is off\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]hdcp is off\n\0".as_ptr()) as *const u8), ((b"dp_hdcp2p2_send_msg\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            break '__lbl_exit;
        }
        mutex_lock((((&raw mut (*(ctrl)).msg_lock)) as *mut mutex));
        rc = dp_hdcp2p2_aux_write_message(ctrl, ((*(ctrl)).response).data, ((((*(ctrl)).response).length) as i32), (*((((&raw mut (*(ctrl)).msg_part)) as *mut sde_hdcp_2x_msg_part))).offset, (*(ctrl)).transaction_delay);
        if (rc) != 0 {
            {
                {
                    ipc_logging_context__2 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__2, ((b"[e][%-4d]Error sending msg to sink %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Error sending msg to sink %d\n\0".as_ptr()) as *const u8), ((b"dp_hdcp2p2_send_msg\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
            }
            mutex_unlock((((&raw mut (*(ctrl)).msg_lock)) as *mut mutex));
            break '__lbl_exit;
        }
        (cdata).cmd = (((6 as i32)) as u32);
        (cdata).timeout = (*(ctrl)).transaction_delay;
        mutex_unlock((((&raw mut (*(ctrl)).msg_lock)) as *mut mutex));
    } // label: exit
    if ((rc) == (((110 as i32)).wrapping_neg())) {
        (cdata).cmd = (((8 as i32)) as u32);
    } else {
        if (rc) != 0 {
            (cdata).cmd = (((7 as i32)) as u32);
        }
    }
    dp_hdcp2p2_wakeup_lib(ctrl, (((&raw mut (cdata))) as *mut sde_hdcp_2x_wakeup_data));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_hdcp2p2_send_msg\0".as_ptr()) as *const u8), (531 as i32), (8 as i32), (8738 as i32), (cdata).cmd, (3235823343 as u32));
}

// source line 534
unsafe extern "C" fn dp_hdcp2p2_get_msg_from_sink(mut ctrl: *mut dp_hdcp2p2_ctrl) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut cdata: sde_hdcp_2x_wakeup_data = core::mem::zeroed::<sde_hdcp_2x_wakeup_data>();
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_exit: {
        rc = (0 as i32);
        cdata = { let mut __init: sde_hdcp_2x_wakeup_data = core::mem::zeroed();
__init.cmd = (0 as u32);
__init };
        (cdata).context = (*(ctrl)).lib_ctx;
        rc = dp_hdcp2p2_aux_read_message(ctrl);
        if (rc) != 0 {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]error reading message %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, rc);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]error reading message %d\n\0".as_ptr()) as *const u8), ((b"dp_hdcp2p2_get_msg_from_sink\0".as_ptr()) as *const u8), (*(get_current())).pid, rc) };
            }
            break '__lbl_exit;
        }
        (cdata).total_message_length = (*(ctrl)).total_message_length;
        (cdata).timeout = (*(ctrl)).transaction_delay;
    } // label: exit
    if ((rc) == (((110 as i32)).wrapping_neg())) {
        (cdata).cmd = (((11 as i32)) as u32);
    } else {
        if (rc) != 0 {
            (cdata).cmd = (((10 as i32)) as u32);
        } else {
            (cdata).cmd = (((9 as i32)) as u32);
        }
    }
    dp_hdcp2p2_wakeup_lib(ctrl, (((&raw mut (cdata))) as *mut sde_hdcp_2x_wakeup_data));
    return rc;
    0 as i32
}

// source line 562
unsafe extern "C" fn dp_hdcp2p2_recv_msg(mut ctrl: *mut dp_hdcp2p2_ctrl) {
    let mut cdata: sde_hdcp_2x_wakeup_data = { let mut __init: sde_hdcp_2x_wakeup_data = core::mem::zeroed();
__init.cmd = (0 as u32);
__init };
    (cdata).context = (*(ctrl)).lib_ctx;
    if ((atomic_read((((((&raw mut (*(ctrl)).auth_state)) as *mut atomic_t)) as *const atomic_t))) == ((0 as i32))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]hdcp is off\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]hdcp is off\n\0".as_ptr()) as *const u8), ((b"dp_hdcp2p2_recv_msg\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    if ((*(ctrl)).transaction_delay) != 0 {
        msleep((*(ctrl)).transaction_delay);
    }
    dp_hdcp2p2_get_msg_from_sink(ctrl);
}

// source line 579
unsafe extern "C" fn dp_hdcp2p2_link_check(mut ctrl: *mut dp_hdcp2p2_ctrl) {
    let mut rc: i32 = 0 as i32;
    let mut cdata: sde_hdcp_2x_wakeup_data = core::mem::zeroed::<sde_hdcp_2x_wakeup_data>();
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_exit: {
        rc = (0 as i32);
        cdata = { let mut __init: sde_hdcp_2x_wakeup_data = core::mem::zeroed();
__init.cmd = (0 as u32);
__init };
        if (!(!(ctrl).is_null())) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_hdcp2p2_link_check\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            return;
        }
        if ((((atomic_read((((((&raw mut (*(ctrl)).auth_state)) as *mut atomic_t)) as *const atomic_t))) == ((3 as i32)))) || (((atomic_read((((((&raw mut (*(ctrl)).auth_state)) as *mut atomic_t)) as *const atomic_t))) == ((0 as i32))))) {
            {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]invalid hdcp state\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid hdcp state\n\0".as_ptr()) as *const u8), ((b"dp_hdcp2p2_link_check\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            return;
        }
        (cdata).context = (*(ctrl)).lib_ctx;
        if ((((((*(ctrl)).sink_rx_status) as i32)) & ((((*(ctrl)).abort_mask) as i32)))) != 0 {
            if ((((((*(ctrl)).sink_rx_status) as u64)) & ((8 as u64)))) != 0 {
                {
                    ipc_logging_context__2 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__2, ((b"[w][%-4d]reauth_req set by sink\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x014[drm:%s][msm-dp-warn][%-4d]reauth_req set by sink\n\0".as_ptr()) as *const u8), ((b"dp_hdcp2p2_link_check\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            if ((((((*(ctrl)).sink_rx_status) as u64)) & ((16 as u64)))) != 0 {
                {
                    ipc_logging_context__3 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__3, ((b"[w][%-4d]link failure reported by sink\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x014[drm:%s][msm-dp-warn][%-4d]link failure reported by sink\n\0".as_ptr()) as *const u8), ((b"dp_hdcp2p2_link_check\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            (*(ctrl)).sink_rx_status = (0 as u8);
            (*(ctrl)).rx_status = (0 as u8);
            rc = ((67 as i32)).wrapping_neg();
            (cdata).cmd = (((13 as i32)) as u32);
            atomic_set((((&raw mut (*(ctrl)).auth_state)) as *mut atomic_t), (3 as i32));
            break '__lbl_exit;
        }
        if ((((((*(ctrl)).polling) as i32)) != 0) && (((((((*(ctrl)).sink_rx_status) as i32)) & ((((*(ctrl)).rx_status) as i32)))) != 0)) {
            (*(ctrl)).sink_rx_status = (0 as u8);
            (*(ctrl)).rx_status = (0 as u8);
            dp_hdcp2p2_get_msg_from_sink(ctrl);
            (*(ctrl)).polling = ((0 as i32)) != 0;
        }
    } // label: exit
    if (rc) != 0 {
        dp_hdcp2p2_wakeup_lib(ctrl, (((&raw mut (cdata))) as *mut sde_hdcp_2x_wakeup_data));
    }
}

// source line 628
unsafe extern "C" fn dp_hdcp2p2_start_auth(mut ctrl: *mut dp_hdcp2p2_ctrl) {
    let mut cdata: sde_hdcp_2x_wakeup_data = { let mut __init: sde_hdcp_2x_wakeup_data = core::mem::zeroed();
__init.cmd = (((4 as i32)) as u32);
__init };
    (cdata).context = (*(ctrl)).lib_ctx;
    if ((atomic_read((((((&raw mut (*(ctrl)).auth_state)) as *mut atomic_t)) as *const atomic_t))) == ((1 as i32))) {
        dp_hdcp2p2_wakeup_lib(ctrl, (((&raw mut (cdata))) as *mut sde_hdcp_2x_wakeup_data));
    }
}

// source line 637
unsafe extern "C" fn dp_hdcp2p2_read_rx_status(mut ctrl: *mut dp_hdcp2p2_ctrl, mut rx_status: *mut u8) -> i32 {
    let mut cp_irq_dpcd_offset: u32 = 0 as u32;
    let mut rxstatus_dpcd_offset: u32 = 0 as u32;
    let mut bytes_to_read: i64 = 0 as i64;
    let mut bytes_read: i64 = 0 as i64;
    let mut buf: u8 = 0 as u8;
    let mut rc: i32 = 0 as i32;
    let mut cp_irq: bool = false;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_error: {
        cp_irq_dpcd_offset = (((513 as i32)) as u32);
        rxstatus_dpcd_offset = (((431251 as i32)) as u32);
        bytes_to_read = (((1 as i32)) as i64);
        bytes_read = (0 as i64);
        buf = (0 as u8);
        rc = (0 as i32);
        cp_irq = ((0 as i32)) != 0;
        (*(rx_status)) = (0 as u8);
        bytes_read = drm_dp_dpcd_read(((*(ctrl)).init_data).drm_aux, cp_irq_dpcd_offset, (((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), ((bytes_to_read) as u64));
        if ((bytes_read) != (bytes_to_read)) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]cp irq read failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]cp irq read failed\n\0".as_ptr()) as *const u8), ((b"dp_hdcp2p2_read_rx_status\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            rc = ((bytes_read) as i32);
            break '__lbl_error;
        }
        cp_irq = (((((buf) as u64)) & ((4 as u64)))) != 0;
        {
            {
                ipc_logging_context__1 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__1, ((b"[d][%-4d]cp_irq=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((cp_irq) as i32));
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]cp_irq=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, ((cp_irq) as i32));
                } else {
                    (0 as i32);
                }
            }
        }
        buf = (0 as u8);
        if cp_irq {
            bytes_read = drm_dp_dpcd_read(((*(ctrl)).init_data).drm_aux, rxstatus_dpcd_offset, (((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), ((bytes_to_read) as u64));
            if ((bytes_read) != (bytes_to_read)) {
                {
                    {
                        ipc_logging_context__2 = get_ipc_log_context();
                        ipc_log_string(ipc_logging_context__2, ((b"[e][%-4d]rxstatus read failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    }
                    { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]rxstatus read failed\n\0".as_ptr()) as *const u8), ((b"dp_hdcp2p2_read_rx_status\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                }
                rc = ((bytes_read) as i32);
                break '__lbl_error;
            }
            (*(rx_status)) = buf;
            {
                {
                    ipc_logging_context__3 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__3, ((b"[d][%-4d]rx_status=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(rx_status))) as i32));
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]rx_status=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(rx_status))) as i32));
                    } else {
                        (0 as i32);
                    }
                }
            }
        }
    } // label: error
    return rc;
    0 as i32
}

// source line 678
unsafe extern "C" fn dp_hdcp2p2_cp_irq(mut input: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut retries: i32 = 0 as i32;
    let mut ctrl: *mut dp_hdcp2p2_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_hdcp2p2_ctrl);
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut __tmp: *mut __anon_rec_76ead945d92b = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __anon_rec_76ead945d92b);
    let mut __val: u32 = 0 as u32;
    let mut __ret: u32 = 0 as u32;
    let mut __recsize: u64 = 0 as u64;
    let mut __kfifo: *mut __kfifo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __kfifo);
    let mut __tmpq: *mut __anon_rec_76ead945d92b = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __anon_rec_76ead945d92b);
    let mut __tmpl: *mut __anon_rec_76ead945d92b = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __anon_rec_76ead945d92b);
    '__lbl_exit: {
        retries = (30 as i32);
        ctrl = ((input) as *mut dp_hdcp2p2_ctrl);
        sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_hdcp2p2_cp_irq\0".as_ptr()) as *const u8), (682 as i32), (8 as i32), (4369 as i32), (3235823343 as u32));
        rc = dp_hdcp2p2_valid_handle(ctrl);
        if (rc) != 0 {
            return rc;
        }
        if ((((atomic_read((((((&raw mut (*(ctrl)).auth_state)) as *mut atomic_t)) as *const atomic_t))) == ((3 as i32)))) || (((atomic_read((((((&raw mut (*(ctrl)).auth_state)) as *mut atomic_t)) as *const atomic_t))) == ((0 as i32))))) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[d][%-4d]invalid hdcp state\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]invalid hdcp state\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    } else {
                        (0 as i32);
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        (*(ctrl)).sink_rx_status = (0 as u8);
        rc = dp_hdcp2p2_read_rx_status(ctrl, (((&raw mut (*(ctrl)).sink_rx_status)) as *mut u8));
        if (rc) != 0 {
            {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]failed to read rx status\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]failed to read rx status\n\0".as_ptr()) as *const u8), ((b"dp_hdcp2p2_cp_irq\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            return rc;
        }
        {
            {
                ipc_logging_context__2 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__2, ((b"[d][%-4d]sink_rx_status=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(ctrl)).sink_rx_status) as i32));
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]sink_rx_status=0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*(ctrl)).sink_rx_status) as i32));
                } else {
                    (0 as i32);
                }
            }
        }
        if (!(((*(ctrl)).sink_rx_status) != 0)) {
            {
                {
                    ipc_logging_context__3 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__3, ((b"[d][%-4d]not a hdcp 2.2 irq\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                {
                    if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                        __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]not a hdcp 2.2 irq\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                    } else {
                        (0 as i32);
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        if ((((((*(ctrl)).sink_rx_status) as i32)) & ((((*(ctrl)).abort_mask) as i32)))) != 0 {
            break '__lbl_exit;
        }
        '__kf_loop_1: while (((!((*(ctrl)).polling))) && (({ let __old = retries; let __nv = (__old).wrapping_sub(1); retries = __nv; __old }) != 0)) {
            msleep((((20 as i32)) as u32));
        }
    } // label: exit
    { let mut __tmp: *mut __anon_rec_76ead945d92b = (((&raw mut (*(ctrl)).cmd_q)) as *mut __anon_rec_76ead945d92b);
let mut __val: u32 = (((6 as i32)) as u32);
let mut __ret: u32 = 0 as u32;
let mut __recsize: u64 = (0u64);
let mut __kfifo: *mut __kfifo = (((&raw mut (*(__tmp)).kfifo)) as *mut __kfifo);
if (__recsize) != 0 {
    __ret = __kfifo_in_r(__kfifo, (((((&raw mut (__val))) as *mut u32)) as *const core::ffi::c_void), (((4u64)) as u32), __recsize);
} else {
    __ret = (((!(({ let mut __tmpq: *mut __anon_rec_76ead945d92b = __tmp;
(((({ let mut __tmpl: *mut __anon_rec_76ead945d92b = __tmpq;
((((*(__tmpl)).kfifo).r#in).wrapping_sub(((*(__tmpl)).kfifo).out)) }) > (((*(__tmpq)).kfifo).mask))) as i32) }) != 0))) as u32);
    if (__ret) != 0 {
        (*((((&raw mut (*(__tmp)).buf)) as *mut u32)).wrapping_offset(((((*(__kfifo)).r#in) & (((*(__tmp)).kfifo).mask))) as isize)) = (*((((&raw mut (__val))) as *mut u32)));
        {
            {
            }
            core::arch::asm!("dmb ishst", options(nostack));
        }
        { let __lp = ((&raw mut (*(__kfifo)).r#in)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
}
__ret };
    __wake_up((((&raw mut (*(ctrl)).wait_q)) as *mut wait_queue_head), (((3 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    sde_evtlog_log(sde_dbg_base_evtlog, ((b"dp_hdcp2p2_cp_irq\0".as_ptr()) as *const u8), (737 as i32), (8 as i32), (8738 as i32), (3235823343 as u32));
    return (0 as i32);
    0 as i32
}

// source line 742
unsafe extern "C" fn dp_hdcp2p2_isr(mut input: *mut core::ffi::c_void) -> i32 {
    let mut ctrl: *mut dp_hdcp2p2_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_hdcp2p2_ctrl);
    let mut rc: i32 = 0 as i32;
    let mut io: *mut dss_io_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dss_io_data);
    let mut intr: *mut dp_hdcp2p2_interrupts = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_hdcp2p2_interrupts);
    let mut hdcp_int_val: u32 = 0 as u32;
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut int_set: *mut dp_hdcp2p2_int_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_hdcp2p2_int_set);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_end: {
        ctrl = ((input) as *mut dp_hdcp2p2_ctrl);
        rc = (0 as i32);
        hdcp_int_val = (0 as u32);
        if (((!(!(ctrl).is_null()))) || ((!(!(((*(ctrl)).init_data).dp_ahb).is_null())))) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_hdcp2p2_isr\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        io = ((*(ctrl)).init_data).dp_ahb;
        intr = (*(ctrl)).intr;
        '__kf_loop_1: while ((!(intr).is_null()) && (((*(intr)).reg) != 0)) {
            int_set = (*(intr)).int_set;
            hdcp_int_val = readl_relaxed(((((((*(io)).base) as *mut u8).wrapping_offset(((*(intr)).reg) as isize) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
            '__kf_loop_2: while ((!(int_set).is_null()) && (((*(int_set)).interrupt) != 0)) {
                if (((hdcp_int_val) & ((((*(int_set)).interrupt) >> (((2 as i32)) as u32))))) != 0 {
                    {
                        {
                            ipc_logging_context__1 = get_ipc_log_context();
                            ipc_log_string(ipc_logging_context__1, ((b"[d][%-4d]%s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(int_set)).name);
                        }
                        {
                            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]%s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(int_set)).name);
                            } else {
                                (0 as i32);
                            }
                        }
                    }
                    if ((*(int_set)).func).is_some() {
                        (((*(int_set)).func).unwrap_unchecked())(ctrl);
                    }
                    writel_relaxed(((hdcp_int_val) | ((((*(int_set)).interrupt) >> (((1 as i32)) as u32)))), ((((((*(io)).base) as *mut u8).wrapping_offset(((*(intr)).reg) as isize) as *mut core::ffi::c_void)) as *mut core::ffi::c_void));
                }
                { let __old = int_set; let __nv = (__old).wrapping_offset(1); int_set = __nv; __old };
            }
            { let __old = intr; let __nv = (__old).wrapping_offset(1); intr = __nv; __old };
        }
    } // label: end
    return rc;
    0 as i32
}

// source line 782
unsafe extern "C" fn dp_hdcp2p2_supported(mut input: *mut core::ffi::c_void) -> bool {
    let mut ctrl: *mut dp_hdcp2p2_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_hdcp2p2_ctrl);
    let mut rxcaps_dpcd_offset: u32 = 0 as u32;
    let mut bytes_read: i64 = 0 as i64;
    let mut buf: [u8; 3] = core::mem::zeroed::<[u8; 3]>();
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__2: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_error: {
        ctrl = ((input) as *mut dp_hdcp2p2_ctrl);
        rxcaps_dpcd_offset = (((430621 as i32)) as u32);
        bytes_read = (0 as i64);
        {
            {
                ipc_logging_context = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[d][%-4d]Checking sink capability\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]Checking sink capability\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                } else {
                    (0 as i32);
                }
            }
        }
        bytes_read = drm_dp_dpcd_read(((*(ctrl)).init_data).drm_aux, rxcaps_dpcd_offset, (((((&raw mut (buf))) as *mut [u8; 3])) as *mut core::ffi::c_void), (((3 as i32)) as u64));
        if ((bytes_read) != ((((3 as i32)) as i64))) {
            {
                {
                    ipc_logging_context__1 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__1, ((b"[e][%-4d]RxCaps read failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]RxCaps read failed\n\0".as_ptr()) as *const u8), ((b"dp_hdcp2p2_supported\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            break '__lbl_error;
        }
        {
            {
                ipc_logging_context__2 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__2, ((b"[d][%-4d]HDCP_CAPABLE=%lu\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u64)) & ((2 as u64)))) >> (((1 as i32)) as u32)));
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]HDCP_CAPABLE=%lu\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u64)) & ((2 as u64)))) >> (((1 as i32)) as u32)));
                } else {
                    (0 as i32);
                }
            }
        }
        {
            {
                ipc_logging_context__3 = get_ipc_log_context();
                ipc_log_string(ipc_logging_context__3, ((b"[d][%-4d]VERSION=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32));
            }
            {
                if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                    __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-dp-debug][%-4d]VERSION=%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32));
                } else {
                    (0 as i32);
                }
            }
        }
        if ((((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as u64)) & ((2 as u64)))) != 0) && ((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((2 as i32))))) {
            return ((1 as i32)) != 0;
        }
    } // label: error
    return ((0 as i32)) != 0;
    false
}

// source line 807
unsafe extern "C" fn dp_hdcp2p2_change_streams(mut ctrl: *mut dp_hdcp2p2_ctrl, mut cdata: *mut sde_hdcp_2x_wakeup_data) -> i32 {
    if (((((!(!(ctrl).is_null()))) || ((((((*(cdata)).num_streams) as i32)) == ((0 as i32)))))) || ((!(!((*(cdata)).streams).is_null())))) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"dp_hdcp2p2_change_streams\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*(ctrl)).lib_ctx).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]HDCP library needs to be acquired\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]HDCP library needs to be acquired\n\0".as_ptr()) as *const u8), ((b"dp_hdcp2p2_change_streams\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!((*(ctrl)).lib).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid lib ops data\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid lib ops data\n\0".as_ptr()) as *const u8), ((b"dp_hdcp2p2_change_streams\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*(cdata)).context = (*(ctrl)).lib_ctx;
    return (((*((*(ctrl)).lib)).wakeup).unwrap_unchecked())(cdata);
}

// source line 830
unsafe extern "C" fn dp_hdcp2p2_register_streams(mut input: *mut core::ffi::c_void, mut num_streams: u8, mut streams: *mut stream_info) -> i32 {
    let mut ctrl: *mut dp_hdcp2p2_ctrl = ((input) as *mut dp_hdcp2p2_ctrl);
    let mut cdata: sde_hdcp_2x_wakeup_data = { let mut __init: sde_hdcp_2x_wakeup_data = core::mem::zeroed();
__init.cmd = (((15 as i32)) as u32);
__init };
    (cdata).streams = streams;
    (cdata).num_streams = num_streams;
    return dp_hdcp2p2_change_streams(ctrl, (((&raw mut (cdata))) as *mut sde_hdcp_2x_wakeup_data));
}

// source line 841
unsafe extern "C" fn dp_hdcp2p2_deregister_streams(mut input: *mut core::ffi::c_void, mut num_streams: u8, mut streams: *mut stream_info) -> i32 {
    let mut ctrl: *mut dp_hdcp2p2_ctrl = ((input) as *mut dp_hdcp2p2_ctrl);
    let mut cdata: sde_hdcp_2x_wakeup_data = { let mut __init: sde_hdcp_2x_wakeup_data = core::mem::zeroed();
__init.cmd = (((16 as i32)) as u32);
__init };
    (cdata).streams = streams;
    (cdata).num_streams = num_streams;
    return dp_hdcp2p2_change_streams(ctrl, (((&raw mut (cdata))) as *mut sde_hdcp_2x_wakeup_data));
}

// source line 852
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_dp_hdcp2p2_deinit(mut input: *mut core::ffi::c_void) {
    let mut ctrl: *mut dp_hdcp2p2_ctrl = ((input) as *mut dp_hdcp2p2_ctrl);
    let mut cdata: sde_hdcp_2x_wakeup_data = { let mut __init: sde_hdcp_2x_wakeup_data = core::mem::zeroed();
__init.cmd = (0 as u32);
__init };
    if (!(!(ctrl).is_null())) {
        {
            {
                let mut ipc_logging_context: *mut core::ffi::c_void = get_ipc_log_context();
                ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            }
            { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"sde_dp_hdcp2p2_deinit\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        }
        return;
    }
    if ((atomic_read((((((&raw mut (*(ctrl)).auth_state)) as *mut atomic_t)) as *const atomic_t))) != ((3 as i32))) {
        (cdata).cmd = (((5 as i32)) as u32);
        (cdata).context = (*(ctrl)).lib_ctx;
        dp_hdcp2p2_wakeup_lib(ctrl, (((&raw mut (cdata))) as *mut sde_hdcp_2x_wakeup_data));
    }
    sde_hdcp_2x_deregister((*(ctrl)).lib_ctx);
    kthread_stop((*(ctrl)).thread);
    mutex_destroy((((&raw mut (*(ctrl)).mutex)) as *mut mutex));
    mutex_destroy((((&raw mut (*(ctrl)).msg_lock)) as *mut mutex));
    kfree(((ctrl) as *const core::ffi::c_void));
}

// source line 877
unsafe extern "C" fn dp_hdcp2p2_main(mut data: *mut core::ffi::c_void) -> i32 {
    let mut ctrl: *mut dp_hdcp2p2_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_hdcp2p2_ctrl);
    let mut cmd: u32 = 0 as u32;
    let mut __tmpq: *mut __anon_rec_76ead945d92b = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __anon_rec_76ead945d92b);
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __tmpq__1: *mut __anon_rec_76ead945d92b = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __anon_rec_76ead945d92b);
    let mut __tmpq__2: *mut __anon_rec_76ead945d92b = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __anon_rec_76ead945d92b);
    let mut __tmpq__3: *mut __anon_rec_76ead945d92b = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __anon_rec_76ead945d92b);
    let mut __tmp: *mut __anon_rec_76ead945d92b = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __anon_rec_76ead945d92b);
    let mut __val: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __ret__4: u32 = 0 as u32;
    let mut __recsize: u64 = 0 as u64;
    let mut __kfifo: *mut __kfifo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __kfifo);
    let mut __tmpq__5: *mut __anon_rec_76ead945d92b = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __anon_rec_76ead945d92b);
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                ctrl = ((data) as *mut dp_hdcp2p2_ctrl);
                '__kf_loop_1: while ((1 as i32)) != 0 {
                    {
                        {
                            {
                            }
                        }
                        if (!((((((!(({ let mut __tmpq: *mut __anon_rec_76ead945d92b = (((&raw mut (*(ctrl)).cmd_q)) as *mut __anon_rec_76ead945d92b);
((((((*(__tmpq)).kfifo).r#in) == (((*(__tmpq)).kfifo).out))) as i32) }) != 0))) || ((((kthread_should_stop()) as i32)) != 0))) || ((((kthread_should_park()) as i32)) != 0)))) {
                            { let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret: i64 = 0 as i64;
let mut __int: i64 = 0 as i64;
let mut __tmpq__1: *mut __anon_rec_76ead945d92b = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __anon_rec_76ead945d92b);
let mut __tmpq__2: *mut __anon_rec_76ead945d92b = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __anon_rec_76ead945d92b);
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
{
}
__ret = (0 as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_102: loop {
        __int = prepare_to_wait_event((((&raw mut (*(ctrl)).wait_q)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1026 as i32));
        if (((((!(({ let mut __tmpq__1: *mut __anon_rec_76ead945d92b = (((&raw mut (*(ctrl)).cmd_q)) as *mut __anon_rec_76ead945d92b);
((((((*(__tmpq__1)).kfifo).r#in) == (((*(__tmpq__1)).kfifo).out))) as i32) }) != 0))) || ((((kthread_should_stop()) as i32)) != 0))) || ((((kthread_should_park()) as i32)) != 0)) {
            break '__kf_loop_102;
        }
        if ((((false) || (((0 as i32)) != 0))) && ((__int) != 0)) {
            __ret = __int;
            __kforge_lbl_1 = 1; continue '__kforge_sm_1;
        }
        schedule();
        if (((((!(({ let mut __tmpq__2: *mut __anon_rec_76ead945d92b = (((&raw mut (*(ctrl)).cmd_q)) as *mut __anon_rec_76ead945d92b);
((((((*(__tmpq__2)).kfifo).r#in) == (((*(__tmpq__2)).kfifo).out))) as i32) }) != 0))) || ((((kthread_should_stop()) as i32)) != 0))) || ((((kthread_should_park()) as i32)) != 0)) {
            break '__kf_loop_102;
        }
    }
}
finish_wait((((&raw mut (*(ctrl)).wait_q)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_1 = 1; continue '__kforge_sm_1;
}
1 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__ret };
                        }
                    }
                    if kthread_should_stop() {
                        break '__kf_loop_1;
                    }
                    if ((({ let mut __tmpq__3: *mut __anon_rec_76ead945d92b = (((&raw mut (*(ctrl)).cmd_q)) as *mut __anon_rec_76ead945d92b);
((((((*(__tmpq__3)).kfifo).r#in) == (((*(__tmpq__3)).kfifo).out))) as i32) }) != 0) && ((((kthread_should_park()) as i32)) != 0)) {
                        kthread_parkme();
                        continue '__kf_loop_1;
                    }
                    if (!((__kfifo_uint_must_check_helper({ let mut __tmp: *mut __anon_rec_76ead945d92b = (((&raw mut (*(ctrl)).cmd_q)) as *mut __anon_rec_76ead945d92b);
let mut __val: *mut u32 = (((&raw mut (cmd))) as *mut u32);
let mut __ret__4: u32 = 0 as u32;
let mut __recsize: u64 = (0u64);
let mut __kfifo: *mut __kfifo = (((&raw mut (*(__tmp)).kfifo)) as *mut __kfifo);
if (__recsize) != 0 {
    __ret__4 = __kfifo_out_r(__kfifo, ((__val) as *mut core::ffi::c_void), (((4u64)) as u32), __recsize);
} else {
    __ret__4 = (((!(({ let mut __tmpq__5: *mut __anon_rec_76ead945d92b = __tmp;
((((((*(__tmpq__5)).kfifo).r#in) == (((*(__tmpq__5)).kfifo).out))) as i32) }) != 0))) as u32);
    if (__ret__4) != 0 {
        (*(__val)) = (*((((&raw mut (*(__tmp)).buf)) as *mut u32)).wrapping_offset(((((*(__kfifo)).out) & (((*(__tmp)).kfifo).mask))) as isize));
        {
            {
            }
            core::arch::asm!("dmb ishst", options(nostack));
        }
        { let __lp = ((&raw mut (*(__kfifo)).out)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    }
}
__ret__4 })) != 0)) {
                        continue '__kf_loop_1;
                    }
                    match ((cmd) as i128) {
                        1 => '__kf_sw_2: {
                            dp_hdcp2p2_send_msg(ctrl);
                            break '__kf_sw_2;
                        },
                        2 => '__kf_sw_2: {
                            if ((*(ctrl)).rx_status) != 0 {
                                (*(ctrl)).polling = ((1 as i32)) != 0;
                            } else {
                                dp_hdcp2p2_recv_msg(ctrl);
                            }
                            break '__kf_sw_2;
                        },
                        3 => '__kf_sw_2: {
                            dp_hdcp2p2_send_auth_status(ctrl);
                            break '__kf_sw_2;
                        },
                        4 => '__kf_sw_2: {
                            dp_hdcp2p2_set_interrupts(ctrl, ((0 as i32)) != 0);
                            dp_hdcp2p2_send_auth_status(ctrl);
                            break '__kf_sw_2;
                        },
                        5 => '__kf_sw_2: {
                            (*(ctrl)).polling = ((1 as i32)) != 0;
                            break '__kf_sw_2;
                        },
                        6 => '__kf_sw_2: {
                            dp_hdcp2p2_link_check(ctrl);
                            break '__kf_sw_2;
                        },
                        7 => '__kf_sw_2: {
                            dp_hdcp2p2_start_auth(ctrl);
                            break '__kf_sw_2;
                        },
                        _ => '__kf_sw_2: {
                            break '__kf_sw_2;
                        },
                    }
                }
                return (0 as i32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 933
unsafe extern "C" fn dp_hdcp2p2_abort(mut input: *mut core::ffi::c_void, mut abort: bool) {
    let mut ctrl: *mut dp_hdcp2p2_ctrl = ((input) as *mut dp_hdcp2p2_ctrl);
    atomic_set((((&raw mut (*(ctrl)).abort)) as *mut atomic_t), ((abort) as i32));
}

// source line 940
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_dp_hdcp2p2_init(mut init_data: *mut sde_hdcp_init_data) -> *mut core::ffi::c_void {
    let mut rc: i32 = 0 as i32;
    let mut ctrl: *mut dp_hdcp2p2_ctrl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dp_hdcp2p2_ctrl);
    let mut register_data: sde_hdcp_2x_register_data = core::mem::zeroed::<sde_hdcp_2x_register_data>();
    let mut ipc_logging_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut __tmp: *mut __anon_rec_76ead945d92b = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __anon_rec_76ead945d92b);
    let mut __kfifo: *mut __kfifo = (core::ptr::null_mut::<core::ffi::c_void>() as *mut __kfifo);
    let mut ipc_logging_context__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut __k: *mut task_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut task_struct);
    let mut ipc_logging_context__4: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    static mut ops: sde_hdcp_ops = unsafe { { let mut __init: sde_hdcp_ops = core::mem::zeroed();
__init.isr = Some(dp_hdcp2p2_isr);
__init.reauthenticate = Some(dp_hdcp2p2_reauthenticate);
__init.authenticate = Some(dp_hdcp2p2_authenticate);
__init.feature_supported = Some(dp_hdcp2p2_feature_supported);
__init.force_encryption = Some(dp_hdcp2p2_force_encryption);
__init.sink_support = Some(dp_hdcp2p2_supported);
__init.set_mode = Some(dp_hdcp2p2_register);
__init.on = Some(dp_hdcp2p2_on);
__init.off = Some(dp_hdcp2p2_off);
__init.abort = Some(dp_hdcp2p2_abort);
__init.cp_irq = Some(dp_hdcp2p2_cp_irq);
__init.register_streams = Some(dp_hdcp2p2_register_streams);
__init.deregister_streams = Some(dp_hdcp2p2_deregister_streams);
__init } };
    static mut client_ops: hdcp_transport_ops = unsafe { { let mut __init: hdcp_transport_ops = core::mem::zeroed();
__init.wakeup = Some(dp_hdcp2p2_wakeup);
__init } };
    static mut int_set1: [dp_hdcp2p2_int_set; 5] = unsafe { { let mut __init: [dp_hdcp2p2_int_set; 5] = core::mem::zeroed();
__init[0].interrupt = (((131072 as u64)) as u32);
__init[0].name = ((b"authentication successful\0".as_ptr()) as *mut u8);
__init[0].func = (Option::<unsafe extern "C" fn(*mut dp_hdcp2p2_ctrl)>::None);
__init[1].interrupt = (((1048576 as u64)) as u32);
__init[1].name = ((b"authentication failed\0".as_ptr()) as *mut u8);
__init[1].func = (Option::<unsafe extern "C" fn(*mut dp_hdcp2p2_ctrl)>::None);
__init[2].interrupt = (((16777216 as u64)) as u32);
__init[2].name = ((b"encryption enabled\0".as_ptr()) as *mut u8);
__init[2].func = (Option::<unsafe extern "C" fn(*mut dp_hdcp2p2_ctrl)>::None);
__init[3].interrupt = (((134217728 as u64)) as u32);
__init[3].name = ((b"encryption disabled\0".as_ptr()) as *mut u8);
__init[3].func = (Option::<unsafe extern "C" fn(*mut dp_hdcp2p2_ctrl)>::None);
__init[4].interrupt = (0 as u32);
__init } };
    static mut int_set2: [dp_hdcp2p2_int_set; 2] = unsafe { { let mut __init: [dp_hdcp2p2_int_set; 2] = core::mem::zeroed();
__init[0].interrupt = (((4 as u64)) as u32);
__init[0].name = ((b"key fifo underflow\0".as_ptr()) as *mut u8);
__init[0].func = (Option::<unsafe extern "C" fn(*mut dp_hdcp2p2_ctrl)>::None);
__init[1].interrupt = (0 as u32);
__init } };
    static mut intr: [dp_hdcp2p2_interrupts; 3] = unsafe { { let mut __init: [dp_hdcp2p2_interrupts; 3] = core::mem::zeroed();
__init[0].reg = (((36 as i32)) as u32);
__init[0].int_set = (((&raw mut (int_set1))) as *mut dp_hdcp2p2_int_set);
__init[1].reg = (((40 as i32)) as u32);
__init[1].int_set = (((&raw mut (int_set2))) as *mut dp_hdcp2p2_int_set);
__init[2].reg = (0 as u32);
__init } };
    static mut hdcp2x_ops: sde_hdcp_2x_ops = unsafe { core::mem::zeroed() };
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__1: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__2: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_error: {
        register_data = { let mut __init: sde_hdcp_2x_register_data = core::mem::zeroed();
__init.client_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdcp_transport_ops);
__init };
        if (((((((!(!(init_data).is_null()))) || ((!(!((*(init_data)).cb_data).is_null()))))) || ((!(((*(init_data)).notify_status).is_some()))))) || ((!(!((*(init_data)).drm_aux).is_null())))) {
            {
                {
                    ipc_logging_context = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context, ((b"[e][%-4d]invalid input\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"sde_dp_hdcp2p2_init\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            return __kforge_err_ptr((((((22 as i32)).wrapping_neg()) as i64)) as i64);
        }
        ctrl = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((440u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((440u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut dp_hdcp2p2_ctrl);
        if (!(!(ctrl).is_null())) {
            return __kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64);
        }
        (*(ctrl)).init_data = (*(init_data));
        (*(ctrl)).lib = (((&raw mut (hdcp2x_ops))) as *mut sde_hdcp_2x_ops);
        ((*(ctrl)).response).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        ((*(ctrl)).request).data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        (*(ctrl)).sink_status = (0 as u32);
        (*(ctrl)).intr = (((&raw mut (intr))) as *mut dp_hdcp2p2_interrupts);
        { let mut __tmp: *mut __anon_rec_76ead945d92b = (((&raw mut (*(ctrl)).cmd_q)) as *mut __anon_rec_76ead945d92b);
let mut __kfifo: *mut __kfifo = (((&raw mut (*(__tmp)).kfifo)) as *mut __kfifo);
(*(__kfifo)).r#in = (0 as u32);
(*(__kfifo)).out = (0 as u32);
(*(__kfifo)).mask = (((7 as u64)) as u32);
(*(__kfifo)).esize = (((4u64)) as u32);
{ let __lp = ((&raw mut (*(__kfifo)).data)) as *mut *mut core::ffi::c_void; let __v: *mut core::ffi::c_void = (((((&raw mut (*(__tmp)).buf)) as *mut u32)) as *mut core::ffi::c_void); *__lp = __v; __v } };
        {
            __init_waitqueue_head((((&raw mut (*(ctrl)).wait_q)) as *mut wait_queue_head), ((b"&ctrl->wait_q\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
        }
        atomic_set((((&raw mut (*(ctrl)).auth_state)) as *mut atomic_t), (0 as i32));
        (*(ctrl)).ops = (((&raw mut (ops))) as *mut sde_hdcp_ops);
        {
            __mutex_init((((&raw mut (*(ctrl)).mutex)) as *mut mutex), ((b"&ctrl->mutex\0".as_ptr()) as *const u8), (((&raw mut (__key__1))) as *mut lock_class_key));
        }
        {
            __mutex_init((((&raw mut (*(ctrl)).msg_lock)) as *mut mutex), ((b"&ctrl->msg_lock\0".as_ptr()) as *const u8), (((&raw mut (__key__2))) as *mut lock_class_key));
        }
        (register_data).hdcp_data = (((&raw mut (*(ctrl)).lib_ctx)) as *mut *mut core::ffi::c_void);
        (register_data).client_ops = (((&raw mut (client_ops))) as *mut hdcp_transport_ops);
        (register_data).ops = (((&raw mut (hdcp2x_ops))) as *mut sde_hdcp_2x_ops);
        (register_data).client_data = ((ctrl) as *mut core::ffi::c_void);
        rc = sde_hdcp_2x_register((((&raw mut (register_data))) as *mut sde_hdcp_2x_register_data));
        if (rc) != 0 {
            {
                {
                    ipc_logging_context__3 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__3, ((b"[e][%-4d]Unable to register with HDCP 2.2 library\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]Unable to register with HDCP 2.2 library\n\0".as_ptr()) as *const u8), ((b"sde_dp_hdcp2p2_init\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            break '__lbl_error;
        }
        msm_hdcp_register_cb((*(init_data)).msm_hdcp_dev, ((ctrl) as *mut core::ffi::c_void), Some(dp_hdcp2p2_min_level_change));
        (*(ctrl)).thread = { let mut __k: *mut task_struct = kthread_create_on_node(Some(dp_hdcp2p2_main), ((ctrl) as *mut core::ffi::c_void), ((1 as i32)).wrapping_neg(), ((b"dp_hdcp2p2\0".as_ptr()) as *mut u8));
if (!(__kforge_is_err(((__k) as *const core::ffi::c_void)))) {
    wake_up_process(__k);
}
__k };
        if __kforge_is_err((((*(ctrl)).thread) as *const core::ffi::c_void)) {
            {
                {
                    ipc_logging_context__4 = get_ipc_log_context();
                    ipc_log_string(ipc_logging_context__4, ((b"[e][%-4d]unable to start DP hdcp2p2 thread\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-dp-err][%-4d]unable to start DP hdcp2p2 thread\n\0".as_ptr()) as *const u8), ((b"sde_dp_hdcp2p2_init\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            }
            rc = ((__kforge_ptr_err((((*(ctrl)).thread) as *const core::ffi::c_void))) as i32);
            (*(ctrl)).thread = (core::ptr::null_mut::<core::ffi::c_void>() as *mut task_struct);
            break '__lbl_error;
        }
        return ((ctrl) as *mut core::ffi::c_void);
    } // label: error
    kfree(((ctrl) as *const core::ffi::c_void));
    return __kforge_err_ptr((((rc) as i64)) as i64);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)
}

// source line 1039
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_dp_hdcp2p2_get(mut input: *mut core::ffi::c_void) -> *mut sde_hdcp_ops {
    return (*(((input) as *mut dp_hdcp2p2_ctrl))).ops;
}

