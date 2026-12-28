// ===========================================================================
// LAYER 1: Module Core Logic — btfm_codec_btadv_interface
// Source: qcom/opensource/bt-kernel/btfmcodec/btfm_codec_btadv_interface.c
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
    pub static log_lvl: u8 = (((3 as i32)) as u8);
    pub static mut transport_type_text: [*mut u8; 3] = unsafe { { let mut __init: [*mut u8; 3] = core::mem::zeroed();
__init[0] = ((b"BT\0".as_ptr()) as *mut u8);
__init[1] = ((b"BTADV\0".as_ptr()) as *mut u8);
__init[2] = ((b"NONE\0".as_ptr()) as *mut u8);
__init } };
}
use __globals::log_lvl;
use __globals::transport_type_text;

// source line 10
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btfmcodec_initiate_hwep_shutdown(mut __loc_btfmcodec_dev: *mut btfmcodec_char_device) {
    let mut rsp_wait_q: *mut wait_queue_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wait_queue_head);
    let mut ret: i32 = 0 as i32;
    let mut status: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut __ret: i64 = 0 as i64;
    let mut __cond: bool = false;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __cond__2: bool = false;
    let mut __cond__3: bool = false;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                rsp_wait_q = (((((((&raw mut (*(__loc_btfmcodec_dev)).rsp_wait_q)) as *mut wait_queue_head)).wrapping_offset(((4 as i32)) as isize))) as *mut wait_queue_head);
                status = (((((((&raw mut (*(__loc_btfmcodec_dev)).status)) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as *mut u8);
                (*(status)) = (0 as u8);
                {
                    if ((((log_lvl) as i32)) >= ((8 as i32))) {
                        { {
}
_printk(((b"\x013%s: queuing work to shutdown\n\0".as_ptr()) as *const u8), ((b"btfmcodec_initiate_hwep_shutdown\0".as_ptr()) as *const u8)) };
                    } else {
                        { {
}
_printk(((b"\x016%s: queuing work to shutdown\n\0".as_ptr()) as *const u8), ((b"btfmcodec_initiate_hwep_shutdown\0".as_ptr()) as *const u8)) };
                    }
                }
                schedule_work((((&raw mut (*(__loc_btfmcodec_dev)).wq_hwep_shutdown)) as *mut work_struct));
                {
                    if ((((log_lvl) as i32)) >= ((8 as i32))) {
                        { {
}
_printk(((b"\x013%s: waiting here for shutdown\n\0".as_ptr()) as *const u8), ((b"btfmcodec_initiate_hwep_shutdown\0".as_ptr()) as *const u8)) };
                    } else {
                        { {
}
_printk(((b"\x016%s: waiting here for shutdown\n\0".as_ptr()) as *const u8), ((b"btfmcodec_initiate_hwep_shutdown\0".as_ptr()) as *const u8)) };
                    }
                }
                ret = (({ let mut __ret: i64 = ((msecs_to_jiffies((((5000 as i32)) as u32))) as i64);
{
    {
    }
}
if (!(({ let mut __cond: bool = (((((*(status))) as i32)) != ((0 as i32)));
if (((((__cond) as i32)) != 0) && ((!((__ret) != 0)))) {
    __ret = (((1 as i32)) as i64);
}
(((((((__cond) as i32)) != 0) || ((!((__ret) != 0))))) as i32) }) != 0)) {
    __ret = { let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__1: i64 = 0 as i64;
let mut __int: i64 = 0 as i64;
let mut __cond__2: bool = false;
let mut __cond__3: bool = false;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__1 = ((msecs_to_jiffies((((5000 as i32)) as u32))) as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_201: loop {
        __int = prepare_to_wait_event(((rsp_wait_q) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if ({ let mut __cond__2: bool = (((((*(status))) as i32)) != ((0 as i32)));
if (((((__cond__2) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__2) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_201;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        __ret__1 = schedule_timeout(__ret__1);
        if ({ let mut __cond__3: bool = (((((*(status))) as i32)) != ((0 as i32)));
if (((((__cond__3) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__3) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_201;
        }
    }
}
finish_wait(((rsp_wait_q) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__1 };
}
__ret }) as i32);
                if ((ret) == ((0 as i32))) {
                    { {
}
_printk(((b"\x013%s: failed to recevie to complete hwep_shutdown\n\0".as_ptr()) as *const u8), ((b"btfmcodec_initiate_hwep_shutdown\0".as_ptr()) as *const u8)) };
                    flush_work((((&raw mut (*(__loc_btfmcodec_dev)).wq_hwep_shutdown)) as *mut work_struct));
                } else {
                    if (((((*(status))) as i32)) == ((1 as i32))) {
                        { {
}
_printk(((b"\x013%s: sucessfully closed hwep\n\0".as_ptr()) as *const u8), ((b"btfmcodec_initiate_hwep_shutdown\0".as_ptr()) as *const u8)) };
                        return;
                    } else {
                        if (((((((*(status))) as i32)) == ((2 as i32)))) || ((((((*(status))) as i32)) == ((3 as i32))))) {
                            { {
}
_printk(((b"\x013%s: Failed to close hwep\n\0".as_ptr()) as *const u8), ((b"btfmcodec_initiate_hwep_shutdown\0".as_ptr()) as *const u8)) };
                            return;
                        }
                    }
                }
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 41
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btfmcodec_move_to_next_state(mut state: *mut btfmcodec_state_machine) {
    mutex_lock((((&raw mut (*(state)).state_machine_lock)) as *mut mutex));
    if (((((*(state)).current_state) == ((((1 as i32)) as u32)))) || ((((*(state)).current_state) == ((((3 as i32)) as u32))))) {
        { let __lp = ((&raw mut (*(state)).current_state)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
        {
            if ((((log_lvl) as i32)) >= ((8 as i32))) {
                { {
}
_printk(((b"\x013%s: moving from %s to %s\n\0".as_ptr()) as *const u8), ((b"btfmcodec_move_to_next_state\0".as_ptr()) as *const u8), coverttostring((((*(state)).current_state).wrapping_sub((((1 as i32)) as u32)))), coverttostring((*(state)).current_state)) };
            } else {
                { {
}
_printk(((b"\x016%s: moving from %s to %s\n\0".as_ptr()) as *const u8), ((b"btfmcodec_move_to_next_state\0".as_ptr()) as *const u8), coverttostring((((*(state)).current_state).wrapping_sub((((1 as i32)) as u32)))), coverttostring((*(state)).current_state)) };
            }
        }
    } else {
        { {
}
_printk(((b"\x013%s: State machine might have gone bad. reseting to default\n\0".as_ptr()) as *const u8), ((b"btfmcodec_move_to_next_state\0".as_ptr()) as *const u8)) };
        (*(state)).current_state = (0 as u32);
    }
    (*(state)).prev_state = (0 as u32);
    mutex_unlock((((&raw mut (*(state)).state_machine_lock)) as *mut mutex));
}

// source line 59
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btfmcodec_revert_current_state(mut state: *mut btfmcodec_state_machine) {
    mutex_lock((((&raw mut (*(state)).state_machine_lock)) as *mut mutex));
    {
        if ((((log_lvl) as i32)) >= ((8 as i32))) {
            { {
}
_printk(((b"\x013%s: reverting from %s to %s\n\0".as_ptr()) as *const u8), ((b"btfmcodec_revert_current_state\0".as_ptr()) as *const u8), coverttostring((*(state)).current_state), coverttostring((*(state)).prev_state)) };
        } else {
            { {
}
_printk(((b"\x016%s: reverting from %s to %s\n\0".as_ptr()) as *const u8), ((b"btfmcodec_revert_current_state\0".as_ptr()) as *const u8), coverttostring((*(state)).current_state), coverttostring((*(state)).prev_state)) };
        }
    }
    (*(state)).current_state = (*(state)).prev_state;
    (*(state)).prev_state = (0 as u32);
    mutex_unlock((((&raw mut (*(state)).state_machine_lock)) as *mut mutex));
}

// source line 69
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btfmcodec_set_current_state(mut state: *mut btfmcodec_state_machine, mut current_state: u32) {
    mutex_lock((((&raw mut (*(state)).state_machine_lock)) as *mut mutex));
    {
        if ((((log_lvl) as i32)) >= ((8 as i32))) {
            { {
}
_printk(((b"\x013%s: moving from %s to %s\n\0".as_ptr()) as *const u8), ((b"btfmcodec_set_current_state\0".as_ptr()) as *const u8), coverttostring((*(state)).current_state), coverttostring(current_state)) };
        } else {
            { {
}
_printk(((b"\x016%s: moving from %s to %s\n\0".as_ptr()) as *const u8), ((b"btfmcodec_set_current_state\0".as_ptr()) as *const u8), coverttostring((*(state)).current_state), coverttostring(current_state)) };
        }
    }
    (*(state)).prev_state = (*(state)).current_state;
    (*(state)).current_state = current_state;
    mutex_unlock((((&raw mut (*(state)).state_machine_lock)) as *mut mutex));
}

// source line 80
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btfmcodec_get_current_transport(mut state: *mut btfmcodec_state_machine) -> u32 {
    let mut current_state: u32 = 0 as u32;
    mutex_lock((((&raw mut (*(state)).state_machine_lock)) as *mut mutex));
    current_state = (*(state)).current_state;
    mutex_unlock((((&raw mut (*(state)).state_machine_lock)) as *mut mutex));
    return current_state;
}

// source line 91
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btfmcodec_get_prev_transport(mut state: *mut btfmcodec_state_machine) -> u32 {
    let mut prev_state: u32 = 0 as u32;
    mutex_lock((((&raw mut (*(state)).state_machine_lock)) as *mut mutex));
    prev_state = (*(state)).prev_state;
    mutex_unlock((((&raw mut (*(state)).state_machine_lock)) as *mut mutex));
    return prev_state;
}

// source line 101
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btfmcodec_frame_transport_switch_ind_pkt(mut __loc_btfmcodec_dev: *mut btfmcodec_char_device, mut active_transport: u8, mut status: u8) -> i32 {
    let mut rsp: btm_ctrl_pkt = core::mem::zeroed::<btm_ctrl_pkt>();
    core::ptr::write_unaligned(((&raw mut (rsp).opcode)) as *mut u32, (((1476395010 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut (rsp).len)) as *mut u32, (((2 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut (rsp).active_transport)) as *mut u8, active_transport);
    core::ptr::write_unaligned(((&raw mut (rsp).status)) as *mut u8, status);
    return btfmcodec_dev_enqueue_pkt(__loc_btfmcodec_dev, (((((&raw mut (rsp))) as *mut btm_ctrl_pkt)) as *mut core::ffi::c_void), ((((core::ptr::read_unaligned(((&raw mut (rsp).len)) as *const u32)).wrapping_add((((8 as i32)) as u32)))) as i32));
}

// source line 115
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btfmcodec_frame_prepare_bearer_rsp_pkt(mut __loc_btfmcodec_dev: *mut btfmcodec_char_device, mut active_transport: u8, mut status: u8) -> i32 {
    let mut rsp: btm_ctrl_pkt = core::mem::zeroed::<btm_ctrl_pkt>();
    core::ptr::write_unaligned(((&raw mut (rsp).opcode)) as *mut u32, (((1342177281 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut (rsp).len)) as *mut u32, (((2 as i32)) as u32));
    core::ptr::write_unaligned(((&raw mut (rsp).active_transport)) as *mut u8, active_transport);
    core::ptr::write_unaligned(((&raw mut (rsp).status)) as *mut u8, status);
    return btfmcodec_dev_enqueue_pkt(__loc_btfmcodec_dev, (((((&raw mut (rsp))) as *mut btm_ctrl_pkt)) as *mut core::ffi::c_void), ((((core::ptr::read_unaligned(((&raw mut (rsp).len)) as *const u32)).wrapping_add((((8 as i32)) as u32)))) as i32));
}

// source line 129
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btfmcodec_wait_for_bearer_ind(mut __loc_btfmcodec_dev: *mut btfmcodec_char_device) -> i32 {
    let mut rsp_wait_q: *mut wait_queue_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wait_queue_head);
    let mut ret: i32 = 0 as i32;
    let mut status: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut __ret: i64 = 0 as i64;
    let mut __cond: bool = false;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __cond__2: bool = false;
    let mut __cond__3: bool = false;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                rsp_wait_q = (((((((&raw mut (*(__loc_btfmcodec_dev)).rsp_wait_q)) as *mut wait_queue_head)).wrapping_offset(((3 as i32)) as isize))) as *mut wait_queue_head);
                status = (((((((&raw mut (*(__loc_btfmcodec_dev)).status)) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as *mut u8);
                ret = (({ let mut __ret: i64 = ((msecs_to_jiffies((((25000 as i32)) as u32))) as i64);
{
    {
    }
}
if (!(({ let mut __cond: bool = (((((((*(status))) as i32)) != ((0 as i32)))) || (((skb_queue_empty((((((&raw mut (*(__loc_btfmcodec_dev)).trans_rxq)) as *mut sk_buff_head)) as *const sk_buff_head))) != ((1 as i32)))));
if (((((__cond) as i32)) != 0) && ((!((__ret) != 0)))) {
    __ret = (((1 as i32)) as i64);
}
(((((((__cond) as i32)) != 0) || ((!((__ret) != 0))))) as i32) }) != 0)) {
    __ret = { let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__1: i64 = 0 as i64;
let mut __int: i64 = 0 as i64;
let mut __cond__2: bool = false;
let mut __cond__3: bool = false;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__1 = ((msecs_to_jiffies((((25000 as i32)) as u32))) as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_201: loop {
        __int = prepare_to_wait_event(((rsp_wait_q) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if ({ let mut __cond__2: bool = (((((((*(status))) as i32)) != ((0 as i32)))) || (((skb_queue_empty((((((&raw mut (*(__loc_btfmcodec_dev)).trans_rxq)) as *mut sk_buff_head)) as *const sk_buff_head))) != ((1 as i32)))));
if (((((__cond__2) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__2) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_201;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        __ret__1 = schedule_timeout(__ret__1);
        if ({ let mut __cond__3: bool = (((((((*(status))) as i32)) != ((0 as i32)))) || (((skb_queue_empty((((((&raw mut (*(__loc_btfmcodec_dev)).trans_rxq)) as *mut sk_buff_head)) as *const sk_buff_head))) != ((1 as i32)))));
if (((((__cond__3) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__3) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_201;
        }
    }
}
finish_wait(((rsp_wait_q) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__1 };
}
__ret }) as i32);
                if (!((skb_queue_empty((((((&raw mut (*(__loc_btfmcodec_dev)).trans_rxq)) as *mut sk_buff_head)) as *const sk_buff_head))) != 0)) {
                    {
                        if ((((log_lvl) as i32)) >= ((8 as i32))) {
                            { {
}
_printk(((b"\x013%s: %s: new transport is waiting to process\n\0".as_ptr()) as *const u8), ((b"btfmcodec_wait_for_bearer_ind\0".as_ptr()) as *const u8), ((b"btfmcodec_wait_for_bearer_ind\0".as_ptr()) as *const u8)) };
                        } else {
                            { {
}
_printk(((b"\x016%s: %s: new transport is waiting to process\n\0".as_ptr()) as *const u8), ((b"btfmcodec_wait_for_bearer_ind\0".as_ptr()) as *const u8), ((b"btfmcodec_wait_for_bearer_ind\0".as_ptr()) as *const u8)) };
                        }
                    }
                    ret = ((1 as i32)).wrapping_neg();
                    return ret;
                }
                if ((ret) == ((0 as i32))) {
                    { {
}
_printk(((b"\x013%s: failed to recevie BTM_BEARER_SWITCH_IND\n\0".as_ptr()) as *const u8), ((b"btfmcodec_wait_for_bearer_ind\0".as_ptr()) as *const u8)) };
                    ret = ((3 as i32)).wrapping_neg();
                } else {
                    if (((((*(status))) as i32)) == ((1 as i32))) {
                        ret = (0 as i32);
                    } else {
                        if (((((*(status))) as i32)) == ((2 as i32))) {
                            { {
}
_printk(((b"\x013%s: Rx BTM_BEARER_SWITCH_IND with failure status\n\0".as_ptr()) as *const u8), ((b"btfmcodec_wait_for_bearer_ind\0".as_ptr()) as *const u8)) };
                            ret = ((1 as i32)).wrapping_neg();
                        } else {
                            if (((((*(status))) as i32)) == ((3 as i32))) {
                                { {
}
_printk(((b"\x013%s: client killed so moving further\n\0".as_ptr()) as *const u8), ((b"btfmcodec_wait_for_bearer_ind\0".as_ptr()) as *const u8)) };
                                ret = ((1 as i32)).wrapping_neg();
                            }
                        }
                    }
                }
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 165
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btfmcodec_initiate_hwep_configuration(mut __loc_btfmcodec_dev: *mut btfmcodec_char_device) -> i32 {
    let mut rsp_wait_q: *mut wait_queue_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wait_queue_head);
    let mut status: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: i32 = 0 as i32;
    let mut __ret: i64 = 0 as i64;
    let mut __cond: bool = false;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __cond__2: bool = false;
    let mut __cond__3: bool = false;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                rsp_wait_q = (((((((&raw mut (*(__loc_btfmcodec_dev)).rsp_wait_q)) as *mut wait_queue_head)).wrapping_offset(((5 as i32)) as isize))) as *mut wait_queue_head);
                status = (((((((&raw mut (*(__loc_btfmcodec_dev)).status)) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as *mut u8);
                schedule_work((((&raw mut (*(__loc_btfmcodec_dev)).wq_hwep_configure)) as *mut work_struct));
                (*(status)) = (0 as u8);
                ret = (({ let mut __ret: i64 = ((msecs_to_jiffies((((5000 as i32)) as u32))) as i64);
{
    {
    }
}
if (!(({ let mut __cond: bool = (((((*(status))) as i32)) != ((0 as i32)));
if (((((__cond) as i32)) != 0) && ((!((__ret) != 0)))) {
    __ret = (((1 as i32)) as i64);
}
(((((((__cond) as i32)) != 0) || ((!((__ret) != 0))))) as i32) }) != 0)) {
    __ret = { let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__1: i64 = 0 as i64;
let mut __int: i64 = 0 as i64;
let mut __cond__2: bool = false;
let mut __cond__3: bool = false;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__1 = ((msecs_to_jiffies((((5000 as i32)) as u32))) as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_201: loop {
        __int = prepare_to_wait_event(((rsp_wait_q) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if ({ let mut __cond__2: bool = (((((*(status))) as i32)) != ((0 as i32)));
if (((((__cond__2) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__2) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_201;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        __ret__1 = schedule_timeout(__ret__1);
        if ({ let mut __cond__3: bool = (((((*(status))) as i32)) != ((0 as i32)));
if (((((__cond__3) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__3) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_201;
        }
    }
}
finish_wait(((rsp_wait_q) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__1 };
}
__ret }) as i32);
                if ((ret) == ((0 as i32))) {
                    { {
}
_printk(((b"\x013%s: failed to recevie complete hwep configure\n\0".as_ptr()) as *const u8), ((b"btfmcodec_initiate_hwep_configuration\0".as_ptr()) as *const u8)) };
                    flush_work((((&raw mut (*(__loc_btfmcodec_dev)).wq_hwep_configure)) as *mut work_struct));
                    ret = ((1 as i32)).wrapping_neg();
                } else {
                    if (((((*(status))) as i32)) == ((1 as i32))) {
                        ret = (0 as i32);
                    } else {
                        if (((((((*(status))) as i32)) == ((2 as i32)))) || ((((((*(status))) as i32)) == ((3 as i32))))) {
                            { {
}
_printk(((b"\x013%s: Failed to close hwep moving back to previous state\n\0".as_ptr()) as *const u8), ((b"btfmcodec_initiate_hwep_configuration\0".as_ptr()) as *const u8)) };
                            ret = ((1 as i32)).wrapping_neg();
                        }
                    }
                }
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 196
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btfmcodec_configure_hwep(mut __loc_btfmcodec_dev: *mut btfmcodec_char_device) {
    let mut __loc_btfmcodec: *mut btfmcodec_data = (((*(__loc_btfmcodec_dev)).btfmcodec) as *mut btfmcodec_data);
    let mut state: *mut btfmcodec_state_machine = (((&raw mut (*(__loc_btfmcodec)).states)) as *mut btfmcodec_state_machine);
    let mut ret: i32 = 0 as i32;
    let mut status: u8 = (0 as u8);
    ret = btfmcodec_initiate_hwep_configuration(__loc_btfmcodec_dev);
    if ((ret) < ((0 as i32))) {
        status = (((4 as i32)) as u8);
        btfmcodec_revert_current_state(state);
    }
    ret = btfmcodec_frame_prepare_bearer_rsp_pkt(__loc_btfmcodec_dev, ((btfmcodec_get_current_transport(state)) as u8), status);
    if ((((status) as i32)) != ((0 as i32))) {
        return;
    }
    if ((ret) == ((0 as i32))) {
        ret = btfmcodec_wait_for_bearer_ind(__loc_btfmcodec_dev);
        if ((ret) < ((0 as i32))) {
            { {
}
_printk(((b"\x013%s: moving back to previous state\n\0".as_ptr()) as *const u8), ((b"btfmcodec_configure_hwep\0".as_ptr()) as *const u8)) };
            btfmcodec_revert_current_state(state);
            btfmcodec_initiate_hwep_shutdown(__loc_btfmcodec_dev);
            if ((ret) == (((3 as i32)).wrapping_neg())) {
                btfmcodec_frame_transport_switch_ind_pkt(__loc_btfmcodec_dev, (((1 as i32)) as u8), (((3 as i32)) as u8));
            }
        } else {
            btfmcodec_move_to_next_state(state);
        }
    } else {
    }
}

// source line 237
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btfmcodec_prepare_bearer(mut __loc_btfmcodec_dev: *mut btfmcodec_char_device, mut new_transport: u32) {
    let mut __loc_btfmcodec: *mut btfmcodec_data = (((*(__loc_btfmcodec_dev)).btfmcodec) as *mut btfmcodec_data);
    let mut state: *mut btfmcodec_state_machine = (((&raw mut (*(__loc_btfmcodec)).states)) as *mut btfmcodec_state_machine);
    let mut current_state: u32 = 0 as u32;
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    if ((((new_transport) as u64)) > ((3 as u64))) {
        btfmcodec_frame_prepare_bearer_rsp_pkt(__loc_btfmcodec_dev, ((btfmcodec_get_current_transport(state)) as u8), (((2 as i32)) as u8));
        return;
    }
    {
        if ((((log_lvl) as i32)) >= ((8 as i32))) {
            { {
}
_printk(((b"\x013%s: Rx to switch from transport type %s to %s\n\0".as_ptr()) as *const u8), ((b"btfmcodec_prepare_bearer\0".as_ptr()) as *const u8), coverttostring(btfmcodec_get_current_transport(state)), (*((((&raw mut (transport_type_text))) as *mut *mut u8)).wrapping_offset((((new_transport).wrapping_sub((((1 as i32)) as u32)))) as isize))) };
        } else {
            { {
}
_printk(((b"\x016%s: Rx to switch from transport type %s to %s\n\0".as_ptr()) as *const u8), ((b"btfmcodec_prepare_bearer\0".as_ptr()) as *const u8), coverttostring(btfmcodec_get_current_transport(state)), (*((((&raw mut (transport_type_text))) as *mut *mut u8)).wrapping_offset((((new_transport).wrapping_sub((((1 as i32)) as u32)))) as isize))) };
        }
    }
    current_state = btfmcodec_get_current_transport(state);
    if ((new_transport) == ((((1 as i32)) as u32))) {
        if ((((current_state) == ((((2 as i32)) as u32)))) || (((current_state) == ((((1 as i32)) as u32))))) {
            btfmcodec_frame_prepare_bearer_rsp_pkt(__loc_btfmcodec_dev, ((current_state) as u8), (0 as u8));
            return;
        } else {
            if ((((((current_state) == ((((4 as i32)) as u32)))) || (((current_state) == ((((3 as i32)) as u32)))))) || (((current_state) == ((0 as u32))))) {
                if btfmcodec_is_valid_cache_avb(__loc_btfmcodec) {
                    {
                        if ((((log_lvl) as i32)) >= ((8 as i32))) {
                            { {
}
_printk(((b"\x013%s: detected BTADV audio Gaming usecase to BT usecase\n\0".as_ptr()) as *const u8), ((b"btfmcodec_prepare_bearer\0".as_ptr()) as *const u8)) };
                        } else {
                            { {
}
_printk(((b"\x016%s: detected BTADV audio Gaming usecase to BT usecase\n\0".as_ptr()) as *const u8), ((b"btfmcodec_prepare_bearer\0".as_ptr()) as *const u8)) };
                        }
                    }
                    btfmcodec_set_current_state(state, (((1 as i32)) as u32));
                    btfmcodec_configure_hwep(__loc_btfmcodec_dev);
                } else {
                    if ((current_state) != ((0 as u32))) {
                        if ((((log_lvl) as i32)) >= ((8 as i32))) {
                            { {
}
_printk(((b"\x013%s: detected BTADV Audio lossless to IDLE\n\0".as_ptr()) as *const u8), ((b"btfmcodec_prepare_bearer\0".as_ptr()) as *const u8)) };
                        } else {
                            { {
}
_printk(((b"\x016%s: detected BTADV Audio lossless to IDLE\n\0".as_ptr()) as *const u8), ((b"btfmcodec_prepare_bearer\0".as_ptr()) as *const u8)) };
                        }
                    }
                    {
                        if ((((log_lvl) as i32)) >= ((8 as i32))) {
                            { {
}
_printk(((b"\x013%s: moving to IDLE as no config available\n\0".as_ptr()) as *const u8), ((b"btfmcodec_prepare_bearer\0".as_ptr()) as *const u8)) };
                        } else {
                            { {
}
_printk(((b"\x016%s: moving to IDLE as no config available\n\0".as_ptr()) as *const u8), ((b"btfmcodec_prepare_bearer\0".as_ptr()) as *const u8)) };
                        }
                    }
                    btfmcodec_set_current_state(state, (0 as u32));
                    btfmcodec_frame_prepare_bearer_rsp_pkt(__loc_btfmcodec_dev, ((btfmcodec_get_current_transport(state)) as u8), (0 as u8));
                }
            }
        }
    } else {
        if ((new_transport) == ((((2 as i32)) as u32))) {
            if ((((current_state) == ((((3 as i32)) as u32)))) || (((current_state) == ((((4 as i32)) as u32))))) {
                btfmcodec_frame_prepare_bearer_rsp_pkt(__loc_btfmcodec_dev, ((current_state) as u8), (0 as u8));
                return;
            } else {
                btfmcodec_set_current_state(state, (((3 as i32)) as u32));
                if btfmcodec_is_valid_cache_avb(__loc_btfmcodec) {
                    {
                        if ((((log_lvl) as i32)) >= ((8 as i32))) {
                            { {
}
_printk(((b"\x013%s: detected BT to BTADV audio Gaming usecase\n\0".as_ptr()) as *const u8), ((b"btfmcodec_prepare_bearer\0".as_ptr()) as *const u8)) };
                        } else {
                            { {
}
_printk(((b"\x016%s: detected BT to BTADV audio Gaming usecase\n\0".as_ptr()) as *const u8), ((b"btfmcodec_prepare_bearer\0".as_ptr()) as *const u8)) };
                        }
                    }
                } else {
                    {
                        if ((((log_lvl) as i32)) >= ((8 as i32))) {
                            { {
}
_printk(((b"\x013%s: detected IDLE to BTADV audio lossless usecase\n\0".as_ptr()) as *const u8), ((b"btfmcodec_prepare_bearer\0".as_ptr()) as *const u8)) };
                        } else {
                            { {
}
_printk(((b"\x016%s: detected IDLE to BTADV audio lossless usecase\n\0".as_ptr()) as *const u8), ((b"btfmcodec_prepare_bearer\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
                ret = btfmcodec_frame_prepare_bearer_rsp_pkt(__loc_btfmcodec_dev, (((3 as i32)) as u8), (0 as u8));
                if ((ret) < ((0 as i32))) {
                    return;
                }
                ret = btfmcodec_wait_for_bearer_ind(__loc_btfmcodec_dev);
                if ((ret) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013%s: moving back to previous state\n\0".as_ptr()) as *const u8), ((b"btfmcodec_prepare_bearer\0".as_ptr()) as *const u8)) };
                    if ((btfmcodec_get_current_transport(state)) == ((0 as u32))) {
                        {
                            if ((((log_lvl) as i32)) >= ((8 as i32))) {
                                { {
}
_printk(((b"\x013%s: state moved to IDLE\n\0".as_ptr()) as *const u8), ((b"btfmcodec_prepare_bearer\0".as_ptr()) as *const u8)) };
                            } else {
                                { {
}
_printk(((b"\x016%s: state moved to IDLE\n\0".as_ptr()) as *const u8), ((b"btfmcodec_prepare_bearer\0".as_ptr()) as *const u8)) };
                            }
                        }
                    } else {
                        if ((current_state) == (btfmcodec_get_prev_transport(state))) {
                            btfmcodec_revert_current_state(state);
                        }
                    }
                    if ((ret) == (((3 as i32)).wrapping_neg())) {
                        btfmcodec_frame_transport_switch_ind_pkt(__loc_btfmcodec_dev, (((2 as i32)) as u8), (((3 as i32)) as u8));
                    }
                } else {
                    btfmcodec_move_to_next_state(state);
                }
                if ((ret) < ((0 as i32))) {
                    return;
                }
                if ((((current_state) != ((0 as u32)))) && ((((btfmcodec_is_valid_cache_avb(__loc_btfmcodec)) as i32)) != 0)) {
                    {
                        if ((((log_lvl) as i32)) >= ((8 as i32))) {
                            { {
}
_printk(((b"\x013%s: Initiating BT port close...\n\0".as_ptr()) as *const u8), ((b"btfmcodec_prepare_bearer\0".as_ptr()) as *const u8)) };
                        } else {
                            { {
}
_printk(((b"\x016%s: Initiating BT port close...\n\0".as_ptr()) as *const u8), ((b"btfmcodec_prepare_bearer\0".as_ptr()) as *const u8)) };
                        }
                    }
                    btfmcodec_initiate_hwep_shutdown(__loc_btfmcodec_dev);
                }
            }
        } else {
            if ((new_transport) == ((((3 as i32)) as u32))) {
                if ((((current_state) != ((((1 as i32)) as u32)))) && (((current_state) != ((((2 as i32)) as u32))))) {
                    btfmcodec_set_current_state(state, (0 as u32));
                }
                btfmcodec_frame_prepare_bearer_rsp_pkt(__loc_btfmcodec_dev, ((current_state) as u8), (0 as u8));
                return;
            }
        }
    }
}

// source line 339
#[unsafe(no_mangle)]
pub unsafe extern "C" fn btfmcodec_wq_prepare_bearer(mut work: *mut work_struct) {
    let mut __loc_btfmcodec_dev: *mut btfmcodec_char_device = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((352 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut btfmcodec_char_device) };
    let mut transport: i32 = btfmcodec_dequeue_transport(__loc_btfmcodec_dev);
    {
        if ((((log_lvl) as i32)) >= ((8 as i32))) {
            { {
}
_printk(((b"\x013%s: %s new transport:%d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_wq_prepare_bearer\0".as_ptr()) as *const u8), ((b"btfmcodec_wq_prepare_bearer\0".as_ptr()) as *const u8), transport) };
        } else {
            { {
}
_printk(((b"\x016%s: %s new transport:%d\n\0".as_ptr()) as *const u8), ((b"btfmcodec_wq_prepare_bearer\0".as_ptr()) as *const u8), ((b"btfmcodec_wq_prepare_bearer\0".as_ptr()) as *const u8), transport) };
        }
    }
    if ((transport) == ((255 as i32))) {
        { {
}
_printk(((b"\x013%s: invalid transport\n\0".as_ptr()) as *const u8), ((b"btfmcodec_wq_prepare_bearer\0".as_ptr()) as *const u8)) };
    } else {
        btfmcodec_prepare_bearer(__loc_btfmcodec_dev, ((transport) as u32));
    }
}

