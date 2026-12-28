// ===========================================================================
// LAYER 1: Module Core Logic — ipa_odl
// Source: qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipa_odl.c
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
    pub static mut ipa3_odl_ctx: *mut ipa_odl_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_odl_context);
    pub static mut odl_ctl_msg_wq: wait_queue_head = unsafe { { let mut __init: wait_queue_head = core::mem::zeroed();
__init.lock.rlock.raw_lock.val.counter = (0 as i32);
__init.head.next = (((&raw mut (odl_ctl_msg_wq).head)) as *mut list_head);
__init.head.prev = (((&raw mut (odl_ctl_msg_wq).head)) as *mut list_head);
__init } };
    pub static ipa_odl_ctl_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(ipa_odl_ctl_fops_open);
__init.release = Some(ipa_odl_ctl_fops_release);
__init.read = Some(ipa_odl_ctl_fops_read);
__init.unlocked_ioctl = Some(ipa_odl_ctl_fops_ioctl);
__init.poll = Some(ipa_odl_ctl_fops_poll);
__init } };
    pub static ipa_adpl_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(ipa_adpl_open);
__init.release = Some(ipa_adpl_release);
__init.read = Some(ipa_adpl_read);
__init.unlocked_ioctl = Some(ipa_adpl_ioctl);
__init } };
}
pub use __globals::ipa3_odl_ctx;
use __globals::odl_ctl_msg_wq;
use __globals::ipa_odl_ctl_fops;
use __globals::ipa_adpl_fops;

// source line 17
unsafe extern "C" fn print_ipa_odl_state_bit_mask() {
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ipa3_odl_ctx->odl_state.odl_init --> %d\n\0".as_ptr()) as *const u8), ((b"print_ipa_odl_state_bit_mask\0".as_ptr()) as *const u8), (20 as i32), ((odl_state_bit_mask::__bf_get_odl_init((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *const odl_state_bit_mask))) as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ipa3_odl_ctx->odl_state.odl_init --> %d\n\0".as_ptr()) as *const u8), ((b"print_ipa_odl_state_bit_mask\0".as_ptr()) as *const u8), (20 as i32), ((odl_state_bit_mask::__bf_get_odl_init((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *const odl_state_bit_mask))) as i32));
                }
            }
        }
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ipa3_odl_ctx->odl_state.odl_open --> %d\n\0".as_ptr()) as *const u8), ((b"print_ipa_odl_state_bit_mask\0".as_ptr()) as *const u8), (22 as i32), ((odl_state_bit_mask::__bf_get_odl_open((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *const odl_state_bit_mask))) as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ipa3_odl_ctx->odl_state.odl_open --> %d\n\0".as_ptr()) as *const u8), ((b"print_ipa_odl_state_bit_mask\0".as_ptr()) as *const u8), (22 as i32), ((odl_state_bit_mask::__bf_get_odl_open((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *const odl_state_bit_mask))) as i32));
                }
            }
        }
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ipa3_odl_ctx->odl_state.adpl_open --> %d\n\0".as_ptr()) as *const u8), ((b"print_ipa_odl_state_bit_mask\0".as_ptr()) as *const u8), (24 as i32), ((odl_state_bit_mask::__bf_get_adpl_open((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *const odl_state_bit_mask))) as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ipa3_odl_ctx->odl_state.adpl_open --> %d\n\0".as_ptr()) as *const u8), ((b"print_ipa_odl_state_bit_mask\0".as_ptr()) as *const u8), (24 as i32), ((odl_state_bit_mask::__bf_get_adpl_open((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *const odl_state_bit_mask))) as i32));
                }
            }
        }
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ipa3_odl_ctx->odl_state.aggr_byte_limit_sent --> %d\n\0".as_ptr()) as *const u8), ((b"print_ipa_odl_state_bit_mask\0".as_ptr()) as *const u8), (26 as i32), ((odl_state_bit_mask::__bf_get_aggr_byte_limit_sent((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *const odl_state_bit_mask))) as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ipa3_odl_ctx->odl_state.aggr_byte_limit_sent --> %d\n\0".as_ptr()) as *const u8), ((b"print_ipa_odl_state_bit_mask\0".as_ptr()) as *const u8), (26 as i32), ((odl_state_bit_mask::__bf_get_aggr_byte_limit_sent((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *const odl_state_bit_mask))) as i32));
                }
            }
        }
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ipa3_odl_ctx->odl_state.odl_ep_setup --> %d\n\0".as_ptr()) as *const u8), ((b"print_ipa_odl_state_bit_mask\0".as_ptr()) as *const u8), (28 as i32), ((odl_state_bit_mask::__bf_get_odl_ep_setup((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *const odl_state_bit_mask))) as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ipa3_odl_ctx->odl_state.odl_ep_setup --> %d\n\0".as_ptr()) as *const u8), ((b"print_ipa_odl_state_bit_mask\0".as_ptr()) as *const u8), (28 as i32), ((odl_state_bit_mask::__bf_get_odl_ep_setup((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *const odl_state_bit_mask))) as i32));
                }
            }
        }
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ipa3_odl_ctx->odl_state.odl_setup_done_sent --> %d\n\0".as_ptr()) as *const u8), ((b"print_ipa_odl_state_bit_mask\0".as_ptr()) as *const u8), (30 as i32), ((odl_state_bit_mask::__bf_get_odl_setup_done_sent((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *const odl_state_bit_mask))) as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ipa3_odl_ctx->odl_state.odl_setup_done_sent --> %d\n\0".as_ptr()) as *const u8), ((b"print_ipa_odl_state_bit_mask\0".as_ptr()) as *const u8), (30 as i32), ((odl_state_bit_mask::__bf_get_odl_setup_done_sent((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *const odl_state_bit_mask))) as i32));
                }
            }
        }
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ipa3_odl_ctx->odl_state.odl_ep_info_sent --> %d\n\0".as_ptr()) as *const u8), ((b"print_ipa_odl_state_bit_mask\0".as_ptr()) as *const u8), (32 as i32), ((odl_state_bit_mask::__bf_get_odl_ep_info_sent((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *const odl_state_bit_mask))) as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ipa3_odl_ctx->odl_state.odl_ep_info_sent --> %d\n\0".as_ptr()) as *const u8), ((b"print_ipa_odl_state_bit_mask\0".as_ptr()) as *const u8), (32 as i32), ((odl_state_bit_mask::__bf_get_odl_ep_info_sent((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *const odl_state_bit_mask))) as i32));
                }
            }
        }
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ipa3_odl_ctx->odl_state.odl_connected --> %d\n\0".as_ptr()) as *const u8), ((b"print_ipa_odl_state_bit_mask\0".as_ptr()) as *const u8), (34 as i32), ((odl_state_bit_mask::__bf_get_odl_connected((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *const odl_state_bit_mask))) as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ipa3_odl_ctx->odl_state.odl_connected --> %d\n\0".as_ptr()) as *const u8), ((b"print_ipa_odl_state_bit_mask\0".as_ptr()) as *const u8), (34 as i32), ((odl_state_bit_mask::__bf_get_odl_connected((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *const odl_state_bit_mask))) as i32));
                }
            }
        }
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ipa3_odl_ctx->odl_state.odl_disconnected --> %d\n\n\0".as_ptr()) as *const u8), ((b"print_ipa_odl_state_bit_mask\0".as_ptr()) as *const u8), (36 as i32), ((odl_state_bit_mask::__bf_get_odl_disconnected((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *const odl_state_bit_mask))) as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ipa3_odl_ctx->odl_state.odl_disconnected --> %d\n\n\0".as_ptr()) as *const u8), ((b"print_ipa_odl_state_bit_mask\0".as_ptr()) as *const u8), (36 as i32), ((odl_state_bit_mask::__bf_get_odl_disconnected((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *const odl_state_bit_mask))) as i32));
                }
            }
        }
    }
}

// source line 39
unsafe extern "C" fn ipa_odl_ctl_fops_open(mut inode: *mut inode, mut filp: *mut file) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (odl_state_bit_mask::__bf_get_odl_init((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *const odl_state_bit_mask))) != 0 {
        odl_state_bit_mask::__bf_set_odl_open((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *mut odl_state_bit_mask), (((1 as i32)) as u32));
    } else {
        {
            { {
}
_printk(((b"\x013ipa %s:%d Before odl init trying to open odl ctl pipe\n\0".as_ptr()) as *const u8), ((b"ipa_odl_ctl_fops_open\0".as_ptr()) as *const u8), (46 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Before odl init trying to open odl ctl pipe\n\0".as_ptr()) as *const u8), ((b"ipa_odl_ctl_fops_open\0".as_ptr()) as *const u8), (46 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Before odl init trying to open odl ctl pipe\n\0".as_ptr()) as *const u8), ((b"ipa_odl_ctl_fops_open\0".as_ptr()) as *const u8), (46 as i32));
                    }
                }
            }
        }
        print_ipa_odl_state_bit_mask();
        ret = ((19 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 54
unsafe extern "C" fn ipa_odl_ctl_fops_release(mut inode: *mut inode, mut filp: *mut file) -> i32 {
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d QTI closed ipa_odl_ctl node\n\0".as_ptr()) as *const u8), ((b"ipa_odl_ctl_fops_release\0".as_ptr()) as *const u8), (56 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d QTI closed ipa_odl_ctl node\n\0".as_ptr()) as *const u8), ((b"ipa_odl_ctl_fops_release\0".as_ptr()) as *const u8), (56 as i32));
                }
            }
        }
    }
    odl_state_bit_mask::__bf_set_odl_open((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *mut odl_state_bit_mask), (0 as u32));
    return (0 as i32);
}

// source line 84
unsafe extern "C" fn ipa_odl_ctl_fops_read(mut filp: *mut file, mut buf: *mut u8, mut count: u64, mut f_pos: *mut i64) -> i64 {
    let mut start: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut data: u8 = 0 as u8;
    let mut ret: i32 = 0 as i32;
    let mut new_state: bool = false;
    static mut old_state: bool = false;
    '__lbl_send_failed: {
        ret = (0 as i32);
        new_state = ((0 as i32)) != 0;
        start = buf;
        (*(ipa3_odl_ctx)).odl_ctl_msg_wq_flag = ((0 as i32)) != 0;
        if (((!((odl_state_bit_mask::__bf_get_adpl_open((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *const odl_state_bit_mask))) != 0))) && ((!((odl_state_bit_mask::__bf_get_odl_disconnected((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *const odl_state_bit_mask))) != 0)))) {
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed to send data odl pipe already disconnected\n\0".as_ptr()) as *const u8), ((b"ipa_odl_ctl_fops_read\0".as_ptr()) as *const u8), (98 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed to send data odl pipe already disconnected\n\0".as_ptr()) as *const u8), ((b"ipa_odl_ctl_fops_read\0".as_ptr()) as *const u8), (98 as i32));
                        }
                    }
                }
            }
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_send_failed;
        }
        if (odl_state_bit_mask::__bf_get_odl_ep_setup((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *const odl_state_bit_mask))) != 0 {
            new_state = ((1 as i32)) != 0;
        } else {
            if (odl_state_bit_mask::__bf_get_odl_disconnected((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *const odl_state_bit_mask))) != 0 {
                new_state = ((0 as i32)) != 0;
            } else {
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Failed to send data odl already running\n\0".as_ptr()) as *const u8), ((b"ipa_odl_ctl_fops_read\0".as_ptr()) as *const u8), (108 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Failed to send data odl already running\n\0".as_ptr()) as *const u8), ((b"ipa_odl_ctl_fops_read\0".as_ptr()) as *const u8), (108 as i32));
                            }
                        }
                    }
                }
                ret = ((14 as i32)).wrapping_neg();
                break '__lbl_send_failed;
            }
        }
        if ((((old_state) as i32)) != (((new_state) as i32))) {
            old_state = new_state;
            if new_state {
                data = (((1 as i32)) as u8);
            } else {
                if (!(new_state)) {
                    data = (0 as u8);
                }
            }
            if (copy_to_user(((buf) as *mut core::ffi::c_void), (((((&raw mut (data))) as *mut u8)) as *const core::ffi::c_void), (1u64))) != 0 {
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Cpoying data to user failed\n\0".as_ptr()) as *const u8), ((b"ipa_odl_ctl_fops_read\0".as_ptr()) as *const u8), (123 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Cpoying data to user failed\n\0".as_ptr()) as *const u8), ((b"ipa_odl_ctl_fops_read\0".as_ptr()) as *const u8), (123 as i32));
                            }
                        }
                    }
                }
                ret = ((14 as i32)).wrapping_neg();
                break '__lbl_send_failed;
            }
            { let __old = buf; let __nv = __old.wrapping_offset(((1u64)) as isize); buf = __nv; __nv };
            if ((((data) as i32)) == ((1 as i32))) {
                odl_state_bit_mask::__bf_set_odl_setup_done_sent((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *mut odl_state_bit_mask), (((1 as i32)) as u32));
            }
        }
        if ((((start) != (buf))) && (((ret) != (((14 as i32)).wrapping_neg())))) {
            ret = ((((((((buf) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as i32);
        }
    } // label: send_failed
    return ((ret) as i64);
    0 as i64
}

// source line 142
unsafe extern "C" fn ipa_odl_ctl_fops_poll(mut file: *mut file, mut wait: *mut poll_table_struct) -> u32 {
    let mut mask: u32 = (0 as u32);
    poll_wait(file, (((&raw mut (odl_ctl_msg_wq))) as *mut wait_queue_head), wait);
    if (*(ipa3_odl_ctx)).odl_ctl_msg_wq_flag {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Sending read mask to odl control pipe\n\0".as_ptr()) as *const u8), ((b"ipa_odl_ctl_fops_poll\0".as_ptr()) as *const u8), (149 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Sending read mask to odl control pipe\n\0".as_ptr()) as *const u8), ((b"ipa_odl_ctl_fops_poll\0".as_ptr()) as *const u8), (149 as i32));
                    }
                }
            }
        }
        { let __old = mask; let __nv = (__old | ((((65 as i32)) as u32))); mask = __nv; __nv };
    }
    return mask;
}

// source line 155
unsafe extern "C" fn ipa_odl_ctl_fops_ioctl(mut filp: *mut file, mut cmd: u32, mut arg: u64) -> i64 {
    let mut ep_info: ipa_odl_ep_info = core::mem::zeroed::<ipa_odl_ep_info>();
    let mut status: ipa_odl_modem_config = core::mem::zeroed::<ipa_odl_modem_config>();
    let mut retval: i32 = 0 as i32;
    '__lbl_fail: {
        ep_info = { let mut __init: ipa_odl_ep_info = core::mem::zeroed();
__init.cons_pipe_num = (0 as u32);
__init };
        retval = (0 as i32);
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Calling odl ioctl cmd = %d\n\0".as_ptr()) as *const u8), ((b"ipa_odl_ctl_fops_ioctl\0".as_ptr()) as *const u8), (162 as i32), cmd);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Calling odl ioctl cmd = %d\n\0".as_ptr()) as *const u8), ((b"ipa_odl_ctl_fops_ioctl\0".as_ptr()) as *const u8), (162 as i32), cmd);
                    }
                }
            }
        }
        if (!((odl_state_bit_mask::__bf_get_odl_setup_done_sent((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *const odl_state_bit_mask))) != 0)) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d Before complete the odl setup trying calling ioctl\n\0".as_ptr()) as *const u8), ((b"ipa_odl_ctl_fops_ioctl\0".as_ptr()) as *const u8), (164 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Before complete the odl setup trying calling ioctl\n\0".as_ptr()) as *const u8), ((b"ipa_odl_ctl_fops_ioctl\0".as_ptr()) as *const u8), (164 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Before complete the odl setup trying calling ioctl\n\0".as_ptr()) as *const u8), ((b"ipa_odl_ctl_fops_ioctl\0".as_ptr()) as *const u8), (164 as i32));
                        }
                    }
                }
            }
            print_ipa_odl_state_bit_mask();
            retval = ((19 as i32)).wrapping_neg();
            break '__lbl_fail;
        }
        match ((cmd) as i128) {
            3222327101 => '__kf_sw_1: {
                (ep_info).ep_type = (((2 as i32)) as u32);
                (ep_info).peripheral_iface_id = (((3 as i32)) as u32);
                (ep_info).cons_pipe_num = ((((1 as i32)).wrapping_neg()) as u32);
                (ep_info).prod_pipe_num = (*(ipa3_odl_ctx)).odl_client_hdl;
                if (copy_to_user(((arg) as *mut core::ffi::c_void), (((((&raw mut (ep_info))) as *mut ipa_odl_ep_info)) as *const core::ffi::c_void), (16u64))) != 0 {
                    retval = ((14 as i32)).wrapping_neg();
                    break '__lbl_fail;
                }
                odl_state_bit_mask::__bf_set_odl_ep_info_sent((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *mut odl_state_bit_mask), (((1 as i32)) as u32));
                break '__kf_sw_1;
            },
            3221344063 => '__kf_sw_1: {
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Received the IPA_IOC_ODL_QUERY_MODEM_CONFIG :\n\0".as_ptr()) as *const u8), ((b"ipa_odl_ctl_fops_ioctl\0".as_ptr()) as *const u8), (186 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Received the IPA_IOC_ODL_QUERY_MODEM_CONFIG :\n\0".as_ptr()) as *const u8), ((b"ipa_odl_ctl_fops_ioctl\0".as_ptr()) as *const u8), (186 as i32));
                            }
                        }
                    }
                }
                if (copy_from_user((((((&raw mut (status))) as *mut ipa_odl_modem_config)) as *mut core::ffi::c_void), ((arg) as *const core::ffi::c_void), (1u64))) != 0 {
                    retval = ((14 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                if (((((status).config_status) as i32)) == ((1 as i32))) {
                    odl_state_bit_mask::__bf_set_odl_connected((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *mut odl_state_bit_mask), (((1 as i32)) as u32));
                }
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d status.config_status = %d odl_connected = %d\n\0".as_ptr()) as *const u8), ((b"ipa_odl_ctl_fops_ioctl\0".as_ptr()) as *const u8), (195 as i32), (((status).config_status) as i32), ((odl_state_bit_mask::__bf_get_odl_connected((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *const odl_state_bit_mask))) as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d status.config_status = %d odl_connected = %d\n\0".as_ptr()) as *const u8), ((b"ipa_odl_ctl_fops_ioctl\0".as_ptr()) as *const u8), (195 as i32), (((status).config_status) as i32), ((odl_state_bit_mask::__bf_get_odl_connected((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *const odl_state_bit_mask))) as i32));
                            }
                        }
                    }
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                retval = ((515 as i32)).wrapping_neg();
                break '__kf_sw_1;
            },
        }
    } // label: fail
    return ((retval) as i64);
    0 as i64
}

// source line 206
unsafe extern "C" fn delete_first_node() {
    let mut msg: *mut ipa3_push_msg_odl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_push_msg_odl);
    if (!((list_empty((((((&raw mut (*(ipa3_odl_ctx)).adpl_msg_list)) as *mut list_head)) as *const list_head))) != 0)) {
        msg = { {
}
((((((((*((((&raw mut (*(ipa3_odl_ctx)).adpl_msg_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_push_msg_odl) };
        if !(msg).is_null() {
            list_del((((&raw mut (*(msg)).link)) as *mut list_head));
            kfree((((*(msg)).buff) as *const core::ffi::c_void));
            kfree(((msg) as *const core::ffi::c_void));
            { let __lp = ((&raw mut ((*(ipa3_odl_ctx)).stats).odl_drop_pkt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            if (atomic_read((((((&raw mut ((*(ipa3_odl_ctx)).stats).numer_in_queue)) as *mut atomic_t)) as *const atomic_t))) != 0 {
                atomic_dec((((&raw mut ((*(ipa3_odl_ctx)).stats).numer_in_queue)) as *mut atomic_t));
            }
        }
    } else {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d List Empty\n\0".as_ptr()) as *const u8), ((b"delete_first_node\0".as_ptr()) as *const u8), (222 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d List Empty\n\0".as_ptr()) as *const u8), ((b"delete_first_node\0".as_ptr()) as *const u8), (222 as i32));
                    }
                }
            }
        }
    }
}

// source line 226
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_send_adpl_msg(mut skb_data: u64) -> i32 {
    let mut msg: *mut ipa3_push_msg_odl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_push_msg_odl);
    let mut skb: *mut sk_buff = ((skb_data) as *mut sk_buff);
    let mut data: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Processing DPL data\n\0".as_ptr()) as *const u8), ((b"ipa3_send_adpl_msg\0".as_ptr()) as *const u8), (232 as i32));
            }
        }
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
_res } }) as *mut ipa3_push_msg_odl);
    if ((msg) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_push_msg_odl))) {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Memory allocation failed\n\0".as_ptr()) as *const u8), ((b"ipa3_send_adpl_msg\0".as_ptr()) as *const u8), (235 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Memory allocation failed\n\0".as_ptr()) as *const u8), ((b"ipa3_send_adpl_msg\0".as_ptr()) as *const u8), (235 as i32));
                    }
                }
            }
        }
        return ((12 as i32)).wrapping_neg();
    }
    data = { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = kmemdup_noprof((((*(skb)).data) as *const core::ffi::c_void), (((*(skb)).len) as u64), (3264 as u32));
    {
    }
} else {
    _res = kmemdup_noprof((((*(skb)).data) as *const core::ffi::c_void), (((*(skb)).len) as u64), (3264 as u32));
}
_res } };
    if ((data) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
        kfree(((msg) as *const core::ffi::c_void));
        return ((12 as i32)).wrapping_neg();
    }
    memcpy(data, (((*(skb)).data) as *const core::ffi::c_void), (((*(skb)).len) as u64));
    (*(msg)).buff = data;
    (*(msg)).len = (((*(skb)).len) as i32);
    mutex_lock((((&raw mut (*(ipa3_odl_ctx)).adpl_msg_lock)) as *mut mutex));
    if ((atomic_read((((((&raw mut ((*(ipa3_odl_ctx)).stats).numer_in_queue)) as *mut atomic_t)) as *const atomic_t))) >= ((1024 as i32))) {
        delete_first_node();
    }
    list_add_tail((((&raw mut (*(msg)).link)) as *mut list_head), (((&raw mut (*(ipa3_odl_ctx)).adpl_msg_list)) as *mut list_head));
    atomic_inc((((&raw mut ((*(ipa3_odl_ctx)).stats).numer_in_queue)) as *mut atomic_t));
    mutex_unlock((((&raw mut (*(ipa3_odl_ctx)).adpl_msg_lock)) as *mut mutex));
    __wake_up((((&raw mut (*(ipa3_odl_ctx)).adpl_msg_waitq)) as *mut wait_queue_head), (((3 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    { let __lp = ((&raw mut ((*(ipa3_odl_ctx)).stats).odl_rx_pkt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
    return (0 as i32);
}

// source line 269
unsafe extern "C" fn odl_ipa_packet_receive_notify(mut r#priv: *mut core::ffi::c_void, mut evt: u32, mut data: u64) {
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Rx packet was received\n\0".as_ptr()) as *const u8), ((b"odl_ipa_packet_receive_notify\0".as_ptr()) as *const u8), (273 as i32));
            }
        }
    }
    if ((evt) == ((0 as u32))) {
        ipa3_send_adpl_msg(data);
    } else {
        { {
}
_printk(((b"\x013ipa %s:%d Invalid evt %d received in wan_ipa_receive\n\0".as_ptr()) as *const u8), ((b"odl_ipa_packet_receive_notify\0".as_ptr()) as *const u8), (277 as i32), evt) };
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Invalid evt %d received in wan_ipa_receive\n\0".as_ptr()) as *const u8), ((b"odl_ipa_packet_receive_notify\0".as_ptr()) as *const u8), (277 as i32), evt);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Invalid evt %d received in wan_ipa_receive\n\0".as_ptr()) as *const u8), ((b"odl_ipa_packet_receive_notify\0".as_ptr()) as *const u8), (277 as i32), evt);
                }
            }
        }
    }
}

// source line 280
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_setup_odl_pipe() -> i32 {
    let mut ipa_odl_ep_cfg: *mut ipa_sys_connect_params = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_sys_connect_params);
    let mut ret: i32 = 0 as i32;
    ipa_odl_ep_cfg = (((&raw mut (*(ipa3_odl_ctx)).odl_sys_param)) as *mut ipa_sys_connect_params);
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Setting up the odl endpoint\n\0".as_ptr()) as *const u8), ((b"ipa_setup_odl_pipe\0".as_ptr()) as *const u8), (287 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Setting up the odl endpoint\n\0".as_ptr()) as *const u8), ((b"ipa_setup_odl_pipe\0".as_ptr()) as *const u8), (287 as i32));
                }
            }
        }
    }
    (((*(ipa_odl_ep_cfg)).ipa_ep_cfg).cfg).cs_offload_en = (0 as u32);
    (((*(ipa_odl_ep_cfg)).ipa_ep_cfg).aggr).aggr_en = (((1 as i32)) as u32);
    (((*(ipa_odl_ep_cfg)).ipa_ep_cfg).aggr).aggr_hard_byte_limit_en = (((1 as i32)) as u32);
    (((*(ipa_odl_ep_cfg)).ipa_ep_cfg).aggr).aggr = (((4 as i32)) as u32);
    (((*(ipa_odl_ep_cfg)).ipa_ep_cfg).aggr).aggr_byte_limit = (((15 as i32)) as u32);
    (((*(ipa_odl_ep_cfg)).ipa_ep_cfg).aggr).aggr_pkt_limit = (0 as u32);
    (((*(ipa_odl_ep_cfg)).ipa_ep_cfg).hdr).hdr_len = (((4 as i32)) as u32);
    (((*(ipa_odl_ep_cfg)).ipa_ep_cfg).hdr).hdr_ofst_metadata_valid = (((1 as i32)) as u32);
    (((*(ipa_odl_ep_cfg)).ipa_ep_cfg).hdr).hdr_ofst_metadata = (((1 as i32)) as u32);
    (((*(ipa_odl_ep_cfg)).ipa_ep_cfg).hdr).hdr_ofst_pkt_size_valid = (((1 as i32)) as u32);
    (((*(ipa_odl_ep_cfg)).ipa_ep_cfg).hdr).hdr_ofst_pkt_size = (((2 as i32)) as u32);
    (((*(ipa_odl_ep_cfg)).ipa_ep_cfg).hdr_ext).hdr_total_len_or_pad_valid = ((1 as i32)) != 0;
    (((*(ipa_odl_ep_cfg)).ipa_ep_cfg).hdr_ext).hdr_total_len_or_pad = (0 as u32);
    (((*(ipa_odl_ep_cfg)).ipa_ep_cfg).hdr_ext).hdr_payload_len_inc_padding = ((1 as i32)) != 0;
    (((*(ipa_odl_ep_cfg)).ipa_ep_cfg).hdr_ext).hdr_total_len_or_pad_offset = (0 as u32);
    (((*(ipa_odl_ep_cfg)).ipa_ep_cfg).hdr_ext).hdr_little_endian = ((0 as i32)) != 0;
    (((*(ipa_odl_ep_cfg)).ipa_ep_cfg).metadata_mask).metadata_mask = (4278190080 as u32);
    (*(ipa_odl_ep_cfg)).client = (((83 as i32)) as u32);
    (*(ipa_odl_ep_cfg)).notify = Some(odl_ipa_packet_receive_notify);
    (*(ipa_odl_ep_cfg)).napi_obj = (core::ptr::null_mut::<core::ffi::c_void>() as *mut napi_struct);
    (*(ipa_odl_ep_cfg)).desc_fifo_sz = (((1536 as i32)) as u32);
    (*(ipa3_odl_ctx)).odl_client_hdl = ((((1 as i32)).wrapping_neg()) as u32);
    if (((((*(ipa3_ctx)).platform_type) == ((((2 as i32)) as u32)))) && ((ipa3_is_mhip_offload_enabled()) != 0)) {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d MHIP enabled: bypass aggr + csum offload for ODL\0".as_ptr()) as *const u8), ((b"ipa_setup_odl_pipe\0".as_ptr()) as *const u8), (323 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d MHIP enabled: bypass aggr + csum offload for ODL\0".as_ptr()) as *const u8), ((b"ipa_setup_odl_pipe\0".as_ptr()) as *const u8), (323 as i32));
                    }
                }
            }
        }
        (((*(ipa_odl_ep_cfg)).ipa_ep_cfg).aggr).aggr_en = (0 as u32);
        (((*(ipa_odl_ep_cfg)).ipa_ep_cfg).cfg).cs_offload_en = (0 as u32);
        (((*(ipa_odl_ep_cfg)).ipa_ep_cfg).hdr).hdr_len = (0 as u32);
    }
    ret = ipa_setup_sys_pipe(ipa_odl_ep_cfg, (((&raw mut (*(ipa3_odl_ctx)).odl_client_hdl)) as *mut u32));
    return ret;
}

// source line 343
unsafe extern "C" fn ipa3_odl_register_pm() -> i32 {
    let mut result: i32 = (0 as i32);
    let mut pm_reg: ipa_pm_register_params = core::mem::zeroed::<ipa_pm_register_params>();
    memset((((((&raw mut (pm_reg))) as *mut ipa_pm_register_params)) as *mut core::ffi::c_void), (0 as i32), (32u64));
    (pm_reg).name = ((b"ODL\0".as_ptr()) as *const u8);
    (pm_reg).group = (0 as u32);
    (pm_reg).skip_clk_vote = ((1 as i32)) != 0;
    result = ipa_pm_register((((&raw mut (pm_reg))) as *mut ipa_pm_register_params), (((&raw mut (*(ipa3_odl_ctx)).odl_pm_hdl)) as *mut u32));
    if (result) != 0 {
        {
            { {
}
_printk(((b"\x013ipa %s:%d failed to create IPA PM client %d\n\0".as_ptr()) as *const u8), ((b"ipa3_odl_register_pm\0".as_ptr()) as *const u8), (354 as i32), result) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to create IPA PM client %d\n\0".as_ptr()) as *const u8), ((b"ipa3_odl_register_pm\0".as_ptr()) as *const u8), (354 as i32), result);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to create IPA PM client %d\n\0".as_ptr()) as *const u8), ((b"ipa3_odl_register_pm\0".as_ptr()) as *const u8), (354 as i32), result);
                    }
                }
            }
        }
        return result;
    }
    return result;
}

// source line 360
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_odl_pipe_open() -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut holb_cfg: ipa_ep_cfg_holb = core::mem::zeroed::<ipa_ep_cfg_holb>();
    '__lbl_fail: {
        ret = (0 as i32);
        if (((*(ipa3_ctx)).ipa_hw_type) < ((((15 as i32)) as u32))) {
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ODL not supported\n\0".as_ptr()) as *const u8), ((b"ipa3_odl_pipe_open\0".as_ptr()) as *const u8), (366 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ODL not supported\n\0".as_ptr()) as *const u8), ((b"ipa3_odl_pipe_open\0".as_ptr()) as *const u8), (366 as i32));
                        }
                    }
                }
            }
            return (0 as i32);
        }
        if (!((odl_state_bit_mask::__bf_get_adpl_open((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *const odl_state_bit_mask))) != 0)) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d adpl pipe not configured\n\0".as_ptr()) as *const u8), ((b"ipa3_odl_pipe_open\0".as_ptr()) as *const u8), (371 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d adpl pipe not configured\n\0".as_ptr()) as *const u8), ((b"ipa3_odl_pipe_open\0".as_ptr()) as *const u8), (371 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d adpl pipe not configured\n\0".as_ptr()) as *const u8), ((b"ipa3_odl_pipe_open\0".as_ptr()) as *const u8), (371 as i32));
                        }
                    }
                }
            }
            return (0 as i32);
        }
        if (atomic_read((((((&raw mut (*(ipa3_ctx)).is_ssr)) as *mut atomic_t)) as *const atomic_t))) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d SSR in progress ODL pipe configuration not allowed\n\0".as_ptr()) as *const u8), ((b"ipa3_odl_pipe_open\0".as_ptr()) as *const u8), (376 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d SSR in progress ODL pipe configuration not allowed\n\0".as_ptr()) as *const u8), ((b"ipa3_odl_pipe_open\0".as_ptr()) as *const u8), (376 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d SSR in progress ODL pipe configuration not allowed\n\0".as_ptr()) as *const u8), ((b"ipa3_odl_pipe_open\0".as_ptr()) as *const u8), (376 as i32));
                        }
                    }
                }
            }
            return (0 as i32);
        }
        memset((((((&raw mut (holb_cfg))) as *mut ipa_ep_cfg_holb)) as *mut core::ffi::c_void), (0 as i32), (16u64));
        (holb_cfg).tmr_val = (0 as u32);
        (holb_cfg).en = (((1 as i32)) as u16);
        ret = ipa_setup_odl_pipe();
        if (ret) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d  Setup endpoint config failed\n\0".as_ptr()) as *const u8), ((b"ipa3_odl_pipe_open\0".as_ptr()) as *const u8), (386 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d  Setup endpoint config failed\n\0".as_ptr()) as *const u8), ((b"ipa3_odl_pipe_open\0".as_ptr()) as *const u8), (386 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d  Setup endpoint config failed\n\0".as_ptr()) as *const u8), ((b"ipa3_odl_pipe_open\0".as_ptr()) as *const u8), (386 as i32));
                        }
                    }
                }
            }
            odl_state_bit_mask::__bf_set_adpl_open((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *mut odl_state_bit_mask), (0 as u32));
            break '__lbl_fail;
        }
        ipa3_cfg_ep_holb_by_client((((83 as i32)) as u32), (((((&raw mut (holb_cfg))) as *mut ipa_ep_cfg_holb)) as *const ipa_ep_cfg_holb));
        odl_state_bit_mask::__bf_set_odl_ep_setup((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *mut odl_state_bit_mask), (((1 as i32)) as u32));
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Setup endpoint config success\n\0".as_ptr()) as *const u8), ((b"ipa3_odl_pipe_open\0".as_ptr()) as *const u8), (392 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Setup endpoint config success\n\0".as_ptr()) as *const u8), ((b"ipa3_odl_pipe_open\0".as_ptr()) as *const u8), (392 as i32));
                    }
                }
            }
        }
        ((*(ipa3_odl_ctx)).stats).odl_drop_pkt = (0 as u32);
        atomic_set((((&raw mut ((*(ipa3_odl_ctx)).stats).numer_in_queue)) as *mut atomic_t), (0 as i32));
        ((*(ipa3_odl_ctx)).stats).odl_rx_pkt = (0 as u32);
        ((*(ipa3_odl_ctx)).stats).odl_tx_diag_pkt = (0 as u32);
        if (ipa3_is_mhip_offload_enabled()) != 0 {
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d MHIP is enabled, continue\n\0".as_ptr()) as *const u8), ((b"ipa3_odl_pipe_open\0".as_ptr()) as *const u8), (403 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d MHIP is enabled, continue\n\0".as_ptr()) as *const u8), ((b"ipa3_odl_pipe_open\0".as_ptr()) as *const u8), (403 as i32));
                        }
                    }
                }
            }
            odl_state_bit_mask::__bf_set_odl_open((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *mut odl_state_bit_mask), (((1 as i32)) as u32));
            odl_state_bit_mask::__bf_set_odl_setup_done_sent((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *mut odl_state_bit_mask), (((1 as i32)) as u32));
            odl_state_bit_mask::__bf_set_odl_ep_info_sent((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *mut odl_state_bit_mask), (((1 as i32)) as u32));
            odl_state_bit_mask::__bf_set_odl_connected((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *mut odl_state_bit_mask), (((1 as i32)) as u32));
            odl_state_bit_mask::__bf_set_odl_disconnected((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *mut odl_state_bit_mask), (0 as u32));
            ret = ipa3_mpm_enable_adpl_over_odl(((1 as i32)) != 0);
            if (ret) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d mpm failed to enable ADPL over ODL %d\n\0".as_ptr()) as *const u8), ((b"ipa3_odl_pipe_open\0".as_ptr()) as *const u8), (413 as i32), ret) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d mpm failed to enable ADPL over ODL %d\n\0".as_ptr()) as *const u8), ((b"ipa3_odl_pipe_open\0".as_ptr()) as *const u8), (413 as i32), ret);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d mpm failed to enable ADPL over ODL %d\n\0".as_ptr()) as *const u8), ((b"ipa3_odl_pipe_open\0".as_ptr()) as *const u8), (413 as i32), ret);
                            }
                        }
                    }
                }
                return ret;
            }
        } else {
            (*(ipa3_odl_ctx)).odl_ctl_msg_wq_flag = ((1 as i32)) != 0;
            {
                { {
}
_printk(((b"\x013ipa %s:%d Wake up odl ctl\n\0".as_ptr()) as *const u8), ((b"ipa3_odl_pipe_open\0".as_ptr()) as *const u8), (418 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Wake up odl ctl\n\0".as_ptr()) as *const u8), ((b"ipa3_odl_pipe_open\0".as_ptr()) as *const u8), (418 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Wake up odl ctl\n\0".as_ptr()) as *const u8), ((b"ipa3_odl_pipe_open\0".as_ptr()) as *const u8), (418 as i32));
                        }
                    }
                }
            }
            __wake_up((((&raw mut (odl_ctl_msg_wq))) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            if (odl_state_bit_mask::__bf_get_odl_disconnected((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *const odl_state_bit_mask))) != 0 {
                odl_state_bit_mask::__bf_set_odl_disconnected((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *mut odl_state_bit_mask), (0 as u32));
            }
        }
    } // label: fail
    return ret;
    0 as i32
}

// source line 427
unsafe extern "C" fn ipa_adpl_open(mut inode: *mut inode, mut filp: *mut file) -> i32 {
    let mut ret: i32 = (0 as i32);
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Called the function :\n\0".as_ptr()) as *const u8), ((b"ipa_adpl_open\0".as_ptr()) as *const u8), (431 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Called the function :\n\0".as_ptr()) as *const u8), ((b"ipa_adpl_open\0".as_ptr()) as *const u8), (431 as i32));
                }
            }
        }
    }
    mutex_lock((((&raw mut (*(ipa3_odl_ctx)).pipe_lock)) as *mut mutex));
    if (((((odl_state_bit_mask::__bf_get_odl_init((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *const odl_state_bit_mask))) as i32)) != 0) && ((!((odl_state_bit_mask::__bf_get_adpl_open((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *const odl_state_bit_mask))) != 0)))) {
        ret = ipa_pm_activate_sync((*(ipa3_odl_ctx)).odl_pm_hdl);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013ipa %s:%d failed to activate pm\n\0".as_ptr()) as *const u8), ((b"ipa_adpl_open\0".as_ptr()) as *const u8), (438 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to activate pm\n\0".as_ptr()) as *const u8), ((b"ipa_adpl_open\0".as_ptr()) as *const u8), (438 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to activate pm\n\0".as_ptr()) as *const u8), ((b"ipa_adpl_open\0".as_ptr()) as *const u8), (438 as i32));
                    }
                }
            }
        }
        odl_state_bit_mask::__bf_set_adpl_open((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *mut odl_state_bit_mask), (((1 as i32)) as u32));
        ret = ipa3_odl_pipe_open();
    } else {
        {
            { {
}
_printk(((b"\x013ipa %s:%d Before odl init trying to open adpl pipe\n\0".as_ptr()) as *const u8), ((b"ipa_adpl_open\0".as_ptr()) as *const u8), (442 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Before odl init trying to open adpl pipe\n\0".as_ptr()) as *const u8), ((b"ipa_adpl_open\0".as_ptr()) as *const u8), (442 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Before odl init trying to open adpl pipe\n\0".as_ptr()) as *const u8), ((b"ipa_adpl_open\0".as_ptr()) as *const u8), (442 as i32));
                    }
                }
            }
        }
        print_ipa_odl_state_bit_mask();
        ret = ((19 as i32)).wrapping_neg();
    }
    mutex_unlock((((&raw mut (*(ipa3_odl_ctx)).pipe_lock)) as *mut mutex));
    return ret;
}

// source line 451
unsafe extern "C" fn ipa_adpl_release(mut inode: *mut inode, mut filp: *mut file) -> i32 {
    let mut ret: i32 = (0 as i32);
    mutex_lock((((&raw mut (*(ipa3_odl_ctx)).pipe_lock)) as *mut mutex));
    ret = ipa_pm_deactivate_sync((*(ipa3_odl_ctx)).odl_pm_hdl);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013ipa %s:%d failed to activate pm\n\0".as_ptr()) as *const u8), ((b"ipa_adpl_release\0".as_ptr()) as *const u8), (458 as i32)) };
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to activate pm\n\0".as_ptr()) as *const u8), ((b"ipa_adpl_release\0".as_ptr()) as *const u8), (458 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to activate pm\n\0".as_ptr()) as *const u8), ((b"ipa_adpl_release\0".as_ptr()) as *const u8), (458 as i32));
                }
            }
        }
    }
    ipa3_odl_pipe_cleanup(((0 as i32)) != 0);
    if (ipa3_is_mhip_offload_enabled()) != 0 {
        ret = ipa3_mpm_enable_adpl_over_odl(((0 as i32)) != 0);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013ipa %s:%d mpm failed to disable ADPL over ODL\n\0".as_ptr()) as *const u8), ((b"ipa_adpl_release\0".as_ptr()) as *const u8), (465 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d mpm failed to disable ADPL over ODL\n\0".as_ptr()) as *const u8), ((b"ipa_adpl_release\0".as_ptr()) as *const u8), (465 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d mpm failed to disable ADPL over ODL\n\0".as_ptr()) as *const u8), ((b"ipa_adpl_release\0".as_ptr()) as *const u8), (465 as i32));
                    }
                }
            }
        }
    }
    mutex_unlock((((&raw mut (*(ipa3_odl_ctx)).pipe_lock)) as *mut mutex));
    return ret;
}

// source line 473
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_odl_pipe_open_from_ssr() {
    mutex_lock((((&raw mut (*(ipa3_odl_ctx)).pipe_lock)) as *mut mutex));
    ipa3_odl_pipe_open();
    mutex_unlock((((&raw mut (*(ipa3_odl_ctx)).pipe_lock)) as *mut mutex));
}

// source line 480
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_odl_pipe_cleanup_from_ssr() {
    mutex_lock((((&raw mut (*(ipa3_odl_ctx)).pipe_lock)) as *mut mutex));
    ipa3_odl_pipe_cleanup(((1 as i32)) != 0);
    mutex_unlock((((&raw mut (*(ipa3_odl_ctx)).pipe_lock)) as *mut mutex));
}

// source line 487
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_odl_pipe_cleanup(mut is_ssr: bool) {
    let mut ipa_odl_opened: bool = ((0 as i32)) != 0;
    if (((*(ipa3_ctx)).ipa_hw_type) < ((((15 as i32)) as u32))) {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ODL not supported\n\0".as_ptr()) as *const u8), ((b"ipa3_odl_pipe_cleanup\0".as_ptr()) as *const u8), (492 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ODL not supported\n\0".as_ptr()) as *const u8), ((b"ipa3_odl_pipe_cleanup\0".as_ptr()) as *const u8), (492 as i32));
                    }
                }
            }
        }
        return;
    }
    if (!((odl_state_bit_mask::__bf_get_adpl_open((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *const odl_state_bit_mask))) != 0)) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d adpl pipe not configured\n\0".as_ptr()) as *const u8), ((b"ipa3_odl_pipe_cleanup\0".as_ptr()) as *const u8), (497 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d adpl pipe not configured\n\0".as_ptr()) as *const u8), ((b"ipa3_odl_pipe_cleanup\0".as_ptr()) as *const u8), (497 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d adpl pipe not configured\n\0".as_ptr()) as *const u8), ((b"ipa3_odl_pipe_cleanup\0".as_ptr()) as *const u8), (497 as i32));
                    }
                }
            }
        }
        return;
    }
    if (!((odl_state_bit_mask::__bf_get_odl_ep_setup((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *const odl_state_bit_mask))) != 0)) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d adpl pipe setup not done\n\0".as_ptr()) as *const u8), ((b"ipa3_odl_pipe_cleanup\0".as_ptr()) as *const u8), (502 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d adpl pipe setup not done\n\0".as_ptr()) as *const u8), ((b"ipa3_odl_pipe_cleanup\0".as_ptr()) as *const u8), (502 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d adpl pipe setup not done\n\0".as_ptr()) as *const u8), ((b"ipa3_odl_pipe_cleanup\0".as_ptr()) as *const u8), (502 as i32));
                    }
                }
            }
        }
        return;
    }
    if (odl_state_bit_mask::__bf_get_odl_open((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *const odl_state_bit_mask))) != 0 {
        ipa_odl_opened = ((1 as i32)) != 0;
    }
    memset((((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *mut odl_state_bit_mask)) as *mut core::ffi::c_void), (0 as i32), (4u64));
    odl_state_bit_mask::__bf_set_odl_init((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *mut odl_state_bit_mask), (((1 as i32)) as u32));
    ipa_teardown_sys_pipe((*(ipa3_odl_ctx)).odl_client_hdl);
    (*(ipa3_odl_ctx)).odl_client_hdl = ((((1 as i32)).wrapping_neg()) as u32);
    if ipa_odl_opened {
        odl_state_bit_mask::__bf_set_odl_open((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *mut odl_state_bit_mask), (((1 as i32)) as u32));
    }
    if is_ssr {
        odl_state_bit_mask::__bf_set_adpl_open((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *mut odl_state_bit_mask), (((1 as i32)) as u32));
    } else {
        odl_state_bit_mask::__bf_set_adpl_open((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *mut odl_state_bit_mask), (0 as u32));
    }
    odl_state_bit_mask::__bf_set_odl_disconnected((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *mut odl_state_bit_mask), (((1 as i32)) as u32));
    odl_state_bit_mask::__bf_set_odl_ep_setup((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *mut odl_state_bit_mask), (0 as u32));
    odl_state_bit_mask::__bf_set_aggr_byte_limit_sent((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *mut odl_state_bit_mask), (0 as u32));
    odl_state_bit_mask::__bf_set_odl_connected((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *mut odl_state_bit_mask), (0 as u32));
    (*(ipa3_odl_ctx)).odl_ctl_msg_wq_flag = ((1 as i32)) != 0;
    ((*(ipa3_odl_ctx)).stats).odl_drop_pkt = (0 as u32);
    atomic_set((((&raw mut ((*(ipa3_odl_ctx)).stats).numer_in_queue)) as *mut atomic_t), (0 as i32));
    ((*(ipa3_odl_ctx)).stats).odl_rx_pkt = (0 as u32);
    ((*(ipa3_odl_ctx)).stats).odl_tx_diag_pkt = (0 as u32);
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Wake up odl ctl\n\0".as_ptr()) as *const u8), ((b"ipa3_odl_pipe_cleanup\0".as_ptr()) as *const u8), (539 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Wake up odl ctl\n\0".as_ptr()) as *const u8), ((b"ipa3_odl_pipe_cleanup\0".as_ptr()) as *const u8), (539 as i32));
                }
            }
        }
    }
    __wake_up((((&raw mut (odl_ctl_msg_wq))) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 561
unsafe extern "C" fn ipa_adpl_read(mut filp: *mut file, mut buf: *mut u8, mut count: u64, mut f_pos: *mut i64) -> i64 {
    let mut ret: i32 = (0 as i32);
    let mut start: *mut u8 = buf;
    let mut msg: *mut ipa3_push_msg_odl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_push_msg_odl);
    let mut wait: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    wait = { let mut __init: wait_queue_entry = core::mem::zeroed();
__init.private = ((get_current()) as *mut core::ffi::c_void);
__init.func = Some(woken_wake_function);
__init.entry.next = (((&raw mut (wait).entry)) as *mut list_head);
__init.entry.prev = (((&raw mut (wait).entry)) as *mut list_head);
__init };
    add_wait_queue((((&raw mut (*(ipa3_odl_ctx)).adpl_msg_waitq)) as *mut wait_queue_head), (((&raw mut (wait))) as *mut wait_queue_entry));
    '__kf_loop_1: while ((1 as i32)) != 0 {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Writing message to adpl pipe\n\0".as_ptr()) as *const u8), ((b"ipa_adpl_read\0".as_ptr()) as *const u8), (571 as i32));
                }
            }
        }
        if (!((odl_state_bit_mask::__bf_get_odl_open((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *const odl_state_bit_mask))) != 0)) {
            break '__kf_loop_1;
        }
        mutex_lock((((&raw mut (*(ipa3_odl_ctx)).adpl_msg_lock)) as *mut mutex));
        msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_push_msg_odl);
        if (!((list_empty((((((&raw mut (*(ipa3_odl_ctx)).adpl_msg_list)) as *mut list_head)) as *const list_head))) != 0)) {
            msg = { {
}
((((((((*((((&raw mut (*(ipa3_odl_ctx)).adpl_msg_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_push_msg_odl) };
            list_del((((&raw mut (*(msg)).link)) as *mut list_head));
            if (atomic_read((((((&raw mut ((*(ipa3_odl_ctx)).stats).numer_in_queue)) as *mut atomic_t)) as *const atomic_t))) != 0 {
                atomic_dec((((&raw mut ((*(ipa3_odl_ctx)).stats).numer_in_queue)) as *mut atomic_t));
            }
        }
        mutex_unlock((((&raw mut (*(ipa3_odl_ctx)).adpl_msg_lock)) as *mut mutex));
        if ((msg) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_push_msg_odl))) {
            if (((((*(msg)).len) as u64)) > (count)) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d Message length greater than count\n\0".as_ptr()) as *const u8), ((b"ipa_adpl_read\0".as_ptr()) as *const u8), (589 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Message length greater than count\n\0".as_ptr()) as *const u8), ((b"ipa_adpl_read\0".as_ptr()) as *const u8), (589 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Message length greater than count\n\0".as_ptr()) as *const u8), ((b"ipa_adpl_read\0".as_ptr()) as *const u8), (589 as i32));
                            }
                        }
                    }
                }
                kfree((((*(msg)).buff) as *const core::ffi::c_void));
                kfree(((msg) as *const core::ffi::c_void));
                msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_push_msg_odl);
                ret = ((11 as i32)).wrapping_neg();
                break '__kf_loop_1;
            }
            if !((*(msg)).buff).is_null() {
                if (copy_to_user(((buf) as *mut core::ffi::c_void), (((*(msg)).buff) as *const core::ffi::c_void), (((*(msg)).len) as u64))) != 0 {
                    ret = ((14 as i32)).wrapping_neg();
                    kfree((((*(msg)).buff) as *const core::ffi::c_void));
                    kfree(((msg) as *const core::ffi::c_void));
                    msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_push_msg_odl);
                    ret = ((11 as i32)).wrapping_neg();
                    break '__kf_loop_1;
                }
                { let __old = buf; let __nv = __old.wrapping_offset(((*(msg)).len) as isize); buf = __nv; __nv };
                { let __old = count; let __nv = __old.wrapping_sub((((*(msg)).len) as u64)); count = __nv; __nv };
                kfree((((*(msg)).buff) as *const core::ffi::c_void));
            }
            { let __lp = ((&raw mut ((*(ipa3_odl_ctx)).stats).odl_tx_diag_pkt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv };
            kfree(((msg) as *const core::ffi::c_void));
            msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_push_msg_odl);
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
    remove_wait_queue((((&raw mut (*(ipa3_odl_ctx)).adpl_msg_waitq)) as *mut wait_queue_head), (((&raw mut (wait))) as *mut wait_queue_entry));
    if ((((start) != (buf))) && (((ret) != (((14 as i32)).wrapping_neg())))) {
        ret = ((((((((buf) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as i32);
    }
    return ((ret) as i64);
}

// source line 635
unsafe extern "C" fn ipa_adpl_ioctl(mut filp: *mut file, mut cmd: u32, mut arg: u64) -> i64 {
    let mut odl_pipe_info: odl_agg_pipe_info = core::mem::zeroed::<odl_agg_pipe_info>();
    let mut retval: i32 = 0 as i32;
    '__lbl_fail: {
        retval = (0 as i32);
        if (!((odl_state_bit_mask::__bf_get_odl_connected((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *const odl_state_bit_mask))) != 0)) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d ODL config in progress not allowed ioctl\n\0".as_ptr()) as *const u8), ((b"ipa_adpl_ioctl\0".as_ptr()) as *const u8), (642 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ODL config in progress not allowed ioctl\n\0".as_ptr()) as *const u8), ((b"ipa_adpl_ioctl\0".as_ptr()) as *const u8), (642 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ODL config in progress not allowed ioctl\n\0".as_ptr()) as *const u8), ((b"ipa_adpl_ioctl\0".as_ptr()) as *const u8), (642 as i32));
                        }
                    }
                }
            }
            print_ipa_odl_state_bit_mask();
            retval = ((19 as i32)).wrapping_neg();
            break '__lbl_fail;
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Calling adpl ioctl\n\0".as_ptr()) as *const u8), ((b"ipa_adpl_ioctl\0".as_ptr()) as *const u8), (647 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Calling adpl ioctl\n\0".as_ptr()) as *const u8), ((b"ipa_adpl_ioctl\0".as_ptr()) as *const u8), (647 as i32));
                    }
                }
            }
        }
        match ((cmd) as i128) {
            3221409598 => '__kf_sw_1: {
                (odl_pipe_info).agg_byte_limit = ((((((((*(ipa3_odl_ctx)).odl_sys_param).ipa_ep_cfg).aggr).aggr_byte_limit).wrapping_mul((((1024 as i32)) as u32)))) as u16);
                if (copy_to_user(((arg) as *mut core::ffi::c_void), (((((&raw mut (odl_pipe_info))) as *mut odl_agg_pipe_info)) as *const core::ffi::c_void), (2u64))) != 0 {
                    retval = ((14 as i32)).wrapping_neg();
                    break '__lbl_fail;
                }
                odl_state_bit_mask::__bf_set_aggr_byte_limit_sent((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *mut odl_state_bit_mask), (((1 as i32)) as u32));
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                retval = ((515 as i32)).wrapping_neg();
                print_ipa_odl_state_bit_mask();
                break '__kf_sw_1;
            },
        }
    } // label: fail
    return ((retval) as i64);
    0 as i64
}

// source line 689
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_odl_init() -> i32 {
    let mut result: i32 = 0 as i32;
    let mut cdev: *mut cdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdev);
    let mut r#loop: i32 = 0 as i32;
    let mut odl_cdev: *mut ipa3_odl_char_device_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_odl_char_device_context);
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
                        '__lbl_create_char_dev1_fail: {
                            '__lbl_alloc_chrdev1_region_fail: {
                                '__lbl_device1_create_fail: {
                                    '__lbl_cdev1_add_fail: {
                                        result = (0 as i32);
                                        r#loop = (0 as i32);
                                        ipa3_odl_ctx = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((632u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((632u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa_odl_context);
                                        if (!(!(ipa3_odl_ctx).is_null())) {
                                            result = ((12 as i32)).wrapping_neg();
                                            break '__lbl_fail_mem_ctx;
                                        }
                                        odl_cdev = (((&raw mut (*(ipa3_odl_ctx)).odl_cdev)) as *mut ipa3_odl_char_device_context);
                                        INIT_LIST_HEAD((((&raw mut (*(ipa3_odl_ctx)).adpl_msg_list)) as *mut list_head));
                                        {
                                            __init_waitqueue_head((((&raw mut (*(ipa3_odl_ctx)).adpl_msg_waitq)) as *mut wait_queue_head), ((b"&ipa3_odl_ctx->adpl_msg_waitq\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                                        }
                                        {
                                            __mutex_init((((&raw mut (*(ipa3_odl_ctx)).adpl_msg_lock)) as *mut mutex), ((b"&ipa3_odl_ctx->adpl_msg_lock\0".as_ptr()) as *const u8), (((&raw mut (__key__1))) as *mut lock_class_key));
                                        }
                                        {
                                            __mutex_init((((&raw mut (*(ipa3_odl_ctx)).pipe_lock)) as *mut mutex), ((b"&ipa3_odl_ctx->pipe_lock\0".as_ptr()) as *const u8), (((&raw mut (__key__2))) as *mut lock_class_key));
                                        }
                                        ((*(odl_cdev).wrapping_offset((r#loop) as isize))).class = class_create(((b"ipa_adpl\0".as_ptr()) as *const u8));
                                        if __kforge_is_err(((((*(odl_cdev).wrapping_offset((r#loop) as isize))).class) as *const core::ffi::c_void)) {
                                            {
                                                { {
}
_printk(((b"\x013ipa %s:%d Error: odl_cdev->class NULL\n\0".as_ptr()) as *const u8), ((b"ipa_odl_init\0".as_ptr()) as *const u8), (711 as i32)) };
                                                if !(ipa3_ctx).is_null() {
                                                    {
                                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Error: odl_cdev->class NULL\n\0".as_ptr()) as *const u8), ((b"ipa_odl_init\0".as_ptr()) as *const u8), (711 as i32));
                                                        }
                                                    }
                                                    {
                                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Error: odl_cdev->class NULL\n\0".as_ptr()) as *const u8), ((b"ipa_odl_init\0".as_ptr()) as *const u8), (711 as i32));
                                                        }
                                                    }
                                                }
                                            }
                                            result = ((19 as i32)).wrapping_neg();
                                            break '__lbl_create_char_dev0_fail;
                                        }
                                        result = alloc_chrdev_region((((&raw mut ((*(odl_cdev).wrapping_offset((r#loop) as isize))).dev_num)) as *mut u32), (0 as u32), (((1 as i32)) as u32), ((b"ipa_adpl\0".as_ptr()) as *const u8));
                                        if (result) != 0 {
                                            {
                                                { {
}
_printk(((b"\x013ipa %s:%d alloc_chrdev_region error for ipa adpl pipe\n\0".as_ptr()) as *const u8), ((b"ipa_odl_init\0".as_ptr()) as *const u8), (718 as i32)) };
                                                if !(ipa3_ctx).is_null() {
                                                    {
                                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d alloc_chrdev_region error for ipa adpl pipe\n\0".as_ptr()) as *const u8), ((b"ipa_odl_init\0".as_ptr()) as *const u8), (718 as i32));
                                                        }
                                                    }
                                                    {
                                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d alloc_chrdev_region error for ipa adpl pipe\n\0".as_ptr()) as *const u8), ((b"ipa_odl_init\0".as_ptr()) as *const u8), (718 as i32));
                                                        }
                                                    }
                                                }
                                            }
                                            result = ((19 as i32)).wrapping_neg();
                                            break '__lbl_alloc_chrdev0_region_fail;
                                        }
                                        ((*(odl_cdev).wrapping_offset((r#loop) as isize))).dev = device_create(((((*(odl_cdev).wrapping_offset((r#loop) as isize))).class) as *const class), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device), ((*(odl_cdev).wrapping_offset((r#loop) as isize))).dev_num, ((ipa3_ctx) as *mut core::ffi::c_void), ((b"ipa_adpl\0".as_ptr()) as *const u8));
                                        if __kforge_is_err(((((*(odl_cdev).wrapping_offset((r#loop) as isize))).dev) as *const core::ffi::c_void)) {
                                            {
                                                { {
}
_printk(((b"\x013ipa %s:%d device_create err:%ld\n\0".as_ptr()) as *const u8), ((b"ipa_odl_init\0".as_ptr()) as *const u8), (726 as i32), __kforge_ptr_err(((((*(odl_cdev).wrapping_offset((r#loop) as isize))).dev) as *const core::ffi::c_void))) };
                                                if !(ipa3_ctx).is_null() {
                                                    {
                                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d device_create err:%ld\n\0".as_ptr()) as *const u8), ((b"ipa_odl_init\0".as_ptr()) as *const u8), (726 as i32), __kforge_ptr_err(((((*(odl_cdev).wrapping_offset((r#loop) as isize))).dev) as *const core::ffi::c_void)));
                                                        }
                                                    }
                                                    {
                                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d device_create err:%ld\n\0".as_ptr()) as *const u8), ((b"ipa_odl_init\0".as_ptr()) as *const u8), (726 as i32), __kforge_ptr_err(((((*(odl_cdev).wrapping_offset((r#loop) as isize))).dev) as *const core::ffi::c_void)));
                                                        }
                                                    }
                                                }
                                            }
                                            result = ((__kforge_ptr_err(((((*(odl_cdev).wrapping_offset((r#loop) as isize))).dev) as *const core::ffi::c_void))) as i32);
                                            break '__lbl_device0_create_fail;
                                        }
                                        cdev = (((&raw mut ((*(odl_cdev).wrapping_offset((r#loop) as isize))).cdev)) as *mut cdev);
                                        cdev_init(cdev, (((&raw const (ipa_adpl_fops))) as *const file_operations));
                                        (*(cdev)).owner = (((&raw mut (__this_module))) as *mut module);
                                        (*(cdev)).ops = (((&raw const (ipa_adpl_fops))) as *const file_operations);
                                        result = cdev_add(cdev, ((*(odl_cdev).wrapping_offset((r#loop) as isize))).dev_num, (((1 as i32)) as u32));
                                        if (result) != 0 {
                                            {
                                                { {
}
_printk(((b"\x013ipa %s:%d cdev_add err=%d\n\0".as_ptr()) as *const u8), ((b"ipa_odl_init\0".as_ptr()) as *const u8), (738 as i32), (result).wrapping_neg()) };
                                                if !(ipa3_ctx).is_null() {
                                                    {
                                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d cdev_add err=%d\n\0".as_ptr()) as *const u8), ((b"ipa_odl_init\0".as_ptr()) as *const u8), (738 as i32), (result).wrapping_neg());
                                                        }
                                                    }
                                                    {
                                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d cdev_add err=%d\n\0".as_ptr()) as *const u8), ((b"ipa_odl_init\0".as_ptr()) as *const u8), (738 as i32), (result).wrapping_neg());
                                                        }
                                                    }
                                                }
                                            }
                                            break '__lbl_cdev0_add_fail;
                                        }
                                        { let __old = r#loop; let __nv = (__old).wrapping_add(1); r#loop = __nv; __old };
                                        ((*(odl_cdev).wrapping_offset((r#loop) as isize))).class = class_create(((b"ipa_odl_ctl\0".as_ptr()) as *const u8));
                                        if __kforge_is_err(((((*(odl_cdev).wrapping_offset((r#loop) as isize))).class) as *const core::ffi::c_void)) {
                                            {
                                                { {
}
_printk(((b"\x013ipa %s:%d Error: odl_cdev->class NULL\n\0".as_ptr()) as *const u8), ((b"ipa_odl_init\0".as_ptr()) as *const u8), (747 as i32)) };
                                                if !(ipa3_ctx).is_null() {
                                                    {
                                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Error: odl_cdev->class NULL\n\0".as_ptr()) as *const u8), ((b"ipa_odl_init\0".as_ptr()) as *const u8), (747 as i32));
                                                        }
                                                    }
                                                    {
                                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Error: odl_cdev->class NULL\n\0".as_ptr()) as *const u8), ((b"ipa_odl_init\0".as_ptr()) as *const u8), (747 as i32));
                                                        }
                                                    }
                                                }
                                            }
                                            result = ((19 as i32)).wrapping_neg();
                                            break '__lbl_create_char_dev1_fail;
                                        }
                                        result = alloc_chrdev_region((((&raw mut ((*(odl_cdev).wrapping_offset((r#loop) as isize))).dev_num)) as *mut u32), (0 as u32), (((1 as i32)) as u32), ((b"ipa_odl_ctl\0".as_ptr()) as *const u8));
                                        if (result) != 0 {
                                            {
                                                { {
}
_printk(((b"\x013ipa %s:%d alloc_chrdev_region error for ipa odl ctl pipe\n\0".as_ptr()) as *const u8), ((b"ipa_odl_init\0".as_ptr()) as *const u8), (755 as i32)) };
                                                if !(ipa3_ctx).is_null() {
                                                    {
                                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d alloc_chrdev_region error for ipa odl ctl pipe\n\0".as_ptr()) as *const u8), ((b"ipa_odl_init\0".as_ptr()) as *const u8), (755 as i32));
                                                        }
                                                    }
                                                    {
                                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d alloc_chrdev_region error for ipa odl ctl pipe\n\0".as_ptr()) as *const u8), ((b"ipa_odl_init\0".as_ptr()) as *const u8), (755 as i32));
                                                        }
                                                    }
                                                }
                                            }
                                            break '__lbl_alloc_chrdev1_region_fail;
                                        }
                                        ((*(odl_cdev).wrapping_offset((r#loop) as isize))).dev = device_create(((((*(odl_cdev).wrapping_offset((r#loop) as isize))).class) as *const class), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device), ((*(odl_cdev).wrapping_offset((r#loop) as isize))).dev_num, ((ipa3_ctx) as *mut core::ffi::c_void), ((b"ipa_odl_ctl\0".as_ptr()) as *const u8));
                                        if __kforge_is_err(((((*(odl_cdev).wrapping_offset((r#loop) as isize))).dev) as *const core::ffi::c_void)) {
                                            {
                                                { {
}
_printk(((b"\x013ipa %s:%d device_create err:%ld\n\0".as_ptr()) as *const u8), ((b"ipa_odl_init\0".as_ptr()) as *const u8), (762 as i32), __kforge_ptr_err(((((*(odl_cdev).wrapping_offset((r#loop) as isize))).dev) as *const core::ffi::c_void))) };
                                                if !(ipa3_ctx).is_null() {
                                                    {
                                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d device_create err:%ld\n\0".as_ptr()) as *const u8), ((b"ipa_odl_init\0".as_ptr()) as *const u8), (762 as i32), __kforge_ptr_err(((((*(odl_cdev).wrapping_offset((r#loop) as isize))).dev) as *const core::ffi::c_void)));
                                                        }
                                                    }
                                                    {
                                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d device_create err:%ld\n\0".as_ptr()) as *const u8), ((b"ipa_odl_init\0".as_ptr()) as *const u8), (762 as i32), __kforge_ptr_err(((((*(odl_cdev).wrapping_offset((r#loop) as isize))).dev) as *const core::ffi::c_void)));
                                                        }
                                                    }
                                                }
                                            }
                                            result = ((__kforge_ptr_err(((((*(odl_cdev).wrapping_offset((r#loop) as isize))).dev) as *const core::ffi::c_void))) as i32);
                                            break '__lbl_device1_create_fail;
                                        }
                                        cdev = (((&raw mut ((*(odl_cdev).wrapping_offset((r#loop) as isize))).cdev)) as *mut cdev);
                                        cdev_init(cdev, (((&raw const (ipa_odl_ctl_fops))) as *const file_operations));
                                        (*(cdev)).owner = (((&raw mut (__this_module))) as *mut module);
                                        (*(cdev)).ops = (((&raw const (ipa_odl_ctl_fops))) as *const file_operations);
                                        result = cdev_add(cdev, ((*(odl_cdev).wrapping_offset((r#loop) as isize))).dev_num, (((1 as i32)) as u32));
                                        if (result) != 0 {
                                            {
                                                { {
}
_printk(((b"\x013ipa %s:%d :cdev_add err=%d\n\0".as_ptr()) as *const u8), ((b"ipa_odl_init\0".as_ptr()) as *const u8), (774 as i32), (result).wrapping_neg()) };
                                                if !(ipa3_ctx).is_null() {
                                                    {
                                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d :cdev_add err=%d\n\0".as_ptr()) as *const u8), ((b"ipa_odl_init\0".as_ptr()) as *const u8), (774 as i32), (result).wrapping_neg());
                                                        }
                                                    }
                                                    {
                                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d :cdev_add err=%d\n\0".as_ptr()) as *const u8), ((b"ipa_odl_init\0".as_ptr()) as *const u8), (774 as i32), (result).wrapping_neg());
                                                        }
                                                    }
                                                }
                                            }
                                            break '__lbl_cdev1_add_fail;
                                        }
                                        odl_state_bit_mask::__bf_set_odl_init((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *mut odl_state_bit_mask), (((1 as i32)) as u32));
                                        result = ipa3_odl_register_pm();
                                        if (result) != 0 {
                                            {
                                                { {
}
_printk(((b"\x013ipa-wan %s:%d ipa3_odl_register_pm failed, ret: %d\n\0".as_ptr()) as *const u8), ((b"ipa_odl_init\0".as_ptr()) as *const u8), (784 as i32), result) };
                                                {
                                                    if !(ipa3_get_ipc_logbuf()).is_null() {
                                                        ipc_log_string(ipa3_get_ipc_logbuf(), ((b"ipa-wan %s:%d ipa3_odl_register_pm failed, ret: %d\n\0".as_ptr()) as *const u8), ((b"ipa_odl_init\0".as_ptr()) as *const u8), (784 as i32), result);
                                                    }
                                                }
                                                {
                                                    if !(ipa3_get_ipc_logbuf_low()).is_null() {
                                                        ipc_log_string(ipa3_get_ipc_logbuf_low(), ((b"ipa-wan %s:%d ipa3_odl_register_pm failed, ret: %d\n\0".as_ptr()) as *const u8), ((b"ipa_odl_init\0".as_ptr()) as *const u8), (784 as i32), result);
                                                    }
                                                }
                                            }
                                        }
                                        return (0 as i32);
                                    } // label: cdev1_add_fail
                                    device_destroy(((((*(odl_cdev).wrapping_offset(((1 as i32)) as isize))).class) as *const class), ((*(odl_cdev).wrapping_offset(((1 as i32)) as isize))).dev_num);
                                } // label: device1_create_fail
                                unregister_chrdev_region(((*(odl_cdev).wrapping_offset(((1 as i32)) as isize))).dev_num, (((1 as i32)) as u32));
                            } // label: alloc_chrdev1_region_fail
                            class_destroy(((((*(odl_cdev).wrapping_offset(((1 as i32)) as isize))).class) as *const class));
                        } // label: create_char_dev1_fail
                    } // label: cdev0_add_fail
                    device_destroy(((((*(odl_cdev).wrapping_offset(((0 as i32)) as isize))).class) as *const class), ((*(odl_cdev).wrapping_offset(((0 as i32)) as isize))).dev_num);
                } // label: device0_create_fail
                unregister_chrdev_region(((*(odl_cdev).wrapping_offset(((0 as i32)) as isize))).dev_num, (((1 as i32)) as u32));
            } // label: alloc_chrdev0_region_fail
            class_destroy(((((*(odl_cdev).wrapping_offset(((0 as i32)) as isize))).class) as *const class));
        } // label: create_char_dev0_fail
        kfree(((ipa3_odl_ctx) as *const core::ffi::c_void));
        ipa3_odl_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_odl_context);
    } // label: fail_mem_ctx
    return result;
    0 as i32
}

// source line 807
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_odl_cleanup() {
    let mut odl_cdev: *mut ipa3_odl_char_device_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_odl_char_device_context);
    if (!(!(ipa3_odl_ctx).is_null())) {
        return;
    }
    odl_cdev = (((&raw mut (*(ipa3_odl_ctx)).odl_cdev)) as *mut ipa3_odl_char_device_context);
    ipa_pm_deregister((*(ipa3_odl_ctx)).odl_pm_hdl);
    device_destroy(((((*(odl_cdev).wrapping_offset(((1 as i32)) as isize))).class) as *const class), ((*(odl_cdev).wrapping_offset(((1 as i32)) as isize))).dev_num);
    unregister_chrdev_region(((*(odl_cdev).wrapping_offset(((1 as i32)) as isize))).dev_num, (((1 as i32)) as u32));
    class_destroy(((((*(odl_cdev).wrapping_offset(((1 as i32)) as isize))).class) as *const class));
    device_destroy(((((*(odl_cdev).wrapping_offset(((0 as i32)) as isize))).class) as *const class), ((*(odl_cdev).wrapping_offset(((0 as i32)) as isize))).dev_num);
    unregister_chrdev_region(((*(odl_cdev).wrapping_offset(((0 as i32)) as isize))).dev_num, (((1 as i32)) as u32));
    class_destroy(((((*(odl_cdev).wrapping_offset(((0 as i32)) as isize))).class) as *const class));
    kfree(((ipa3_odl_ctx) as *const core::ffi::c_void));
    ipa3_odl_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_odl_context);
}

// source line 827
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_is_odl_connected() -> bool {
    return (odl_state_bit_mask::__bf_get_odl_connected((((&raw mut (*(ipa3_odl_ctx)).odl_state)) as *const odl_state_bit_mask))) != 0;
}

