// ===========================================================================
// LAYER 1: Module Core Logic — msm_cvp
// Source: qcom/opensource/eva-kernel/msm/eva/msm_cvp.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_eva_t5_trace_tracing_eva_frame_from_sw"]
    fn trace_tracing_eva_frame_from_sw(aon_cycles: u64, name: *const u8, session_id: u32, stream_id: u32, packet_id: u32, transaction_id: u32, ktid: u64);
    #[link_name = "__kabi_wrap_msm_eva_t5_trace_tracing_mark_write"]
    fn trace_tracing_mark_write(pid: i32, name: *const u8, trace_begin: bool);
}

// source line 31
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_sessObj_from_idr(mut inst: *mut msm_cvp_inst) -> *mut core::ffi::c_void {
    let mut sessObj: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    if (((!(!(inst).is_null()))) || ((!(!((*(inst)).core).is_null())))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"get_sessObj_from_idr\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    core = (*(inst)).core;
    mutex_lock((((&raw mut (*(core)).idr_mtx)) as *mut mutex));
    sessObj = idr_find((((((&raw mut (*(core)).sess_idr)) as *mut idr)) as *const idr), (((*(inst)).sess_id) as u64));
    mutex_unlock((((&raw mut (*(core)).idr_mtx)) as *mut mutex));
    if (!(!(sessObj).is_null())) {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Could not find the sess obj for given idr id\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"get_sessObj_from_idr\0".as_ptr()) as *const u8)) };
                }
            }
        }
    }
    return sessObj;
}

// source line 52
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_sessId_from_idr(mut session: *mut core::ffi::c_void) -> u32 {
    let mut ptr: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut sess_id: u32 = (0 as u32);
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    core = (*(cvp_driver)).cvp_core;
    mutex_lock((((&raw mut (*(core)).idr_mtx)) as *mut mutex));
    {
        sess_id = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = sess_id; let __nv = __old.wrapping_add((1 as u32)); sess_id = __nv; __nv }; }
            if !((({ let __v: *mut core::ffi::c_void = idr_get_next((((&raw mut (*(core)).sess_idr)) as *mut idr), (((((&raw mut (sess_id))) as *mut u32)) as *mut i32)); ptr = __v; __v }) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)))) { break '__kf_loop_1; }
            if ((ptr) == (session)) {
                mutex_unlock((((&raw mut (*(core)).idr_mtx)) as *mut mutex));
                return sess_id;
            }
        }
    }
    mutex_unlock((((&raw mut (*(core)).idr_mtx)) as *mut mutex));
    return ((((1 as i32)).wrapping_neg()) as u32);
}

// source line 70
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_get_session_info(mut inst: *mut msm_cvp_inst, mut session: *mut u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut s: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    if (((((!(!(inst).is_null()))) || ((!(!((*(inst)).core).is_null()))))) || ((!(!(session).is_null())))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_get_session_info\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    s = cvp_get_inst_validate((*(inst)).core, ((inst) as *mut core::ffi::c_void));
    if (!(!(s).is_null())) {
        return ((104 as i32)).wrapping_neg();
    }
    (*(session)) = (*(inst)).sess_id;
    {
        if (((msm_cvp_debug) & ((8192 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s: id 0x%x\n\0".as_ptr()) as *const u8), get_debug_level_str((8192 as i32)), ((b"msm_cvp_get_session_info\0".as_ptr()) as *const u8), (*(session))) };
                }
            }
        }
    }
    cvp_put_inst(s);
    return rc;
}

// source line 93
unsafe extern "C" fn cvp_msg_pending(mut sq: *mut cvp_session_queue, mut msg: *mut *mut cvp_session_msg, mut ktid: *mut u64) -> bool {
    let mut mptr: *mut cvp_session_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_session_msg);
    let mut dummy: *mut cvp_session_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_session_msg);
    let mut result: bool = ((0 as i32)) != 0;
    trace_tracing_mark_write((*(get_current())).tgid, ((b"cvp_msg_pending\0".as_ptr()) as *const u8), ((1 as i32)) != 0);
    if (!(!(sq).is_null())) {
        return ((0 as i32)) != 0;
    }
    spin_lock((((&raw mut (*(sq)).lock)) as *mut spinlock));
    if (((((*(sq)).state) == ((0 as u32)))) || ((((*(sq)).state) == ((((4 as i32)) as u32))))) {
        spin_unlock((((&raw mut (*(sq)).lock)) as *mut spinlock));
        (*(msg)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_session_msg);
        return ((1 as i32)) != 0;
    }
    result = (list_empty((((((&raw mut (*(sq)).msgs)) as *mut list_head)) as *const list_head))) != 0;
    if (!(result)) {
        mptr = { {
}
((((((((*((((&raw mut (*(sq)).msgs)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_session_msg) };
        if (!(!(ktid).is_null())) {
            if !(mptr).is_null() {
                list_del_init((((&raw mut (*(mptr)).node)) as *mut list_head));
                { let __lp = ((&raw mut (*(sq)).msg_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            }
        } else {
            result = ((1 as i32)) != 0;
            {
                { { let __v: *mut cvp_session_msg = { {
}
((((((((*((((&raw mut (*(sq)).msgs)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_session_msg) }; mptr = __v; __v }; { let __v: *mut cvp_session_msg = { {
}
(((((((((*(mptr)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_session_msg) }; dummy = __v; __v } };
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut cvp_session_msg = dummy; mptr = __v; __v }; { let __v: *mut cvp_session_msg = { {
}
(((((((((*(dummy)).node).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_session_msg) }; dummy = __v; __v } }; }
                    if !((!((list_is_head((((((&raw mut (*(mptr)).node)) as *mut list_head)) as *const list_head), (((((&raw mut (*(sq)).msgs)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                    if (((*(ktid))) == (core::ptr::read_unaligned(((&raw mut (*(((&raw mut ((*(mptr)).pkt).client_data)) as *mut cvp_hfi_client)).kdata)) as *const u64))) {
                        list_del_init((((&raw mut (*(mptr)).node)) as *mut list_head));
                        { let __lp = ((&raw mut (*(sq)).msg_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                        result = ((0 as i32)) != 0;
                        break '__kf_loop_1;
                    }
                }
            }
            if result {
                mptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_session_msg);
            }
        }
    }
    spin_unlock((((&raw mut (*(sq)).lock)) as *mut spinlock));
    (*(msg)) = mptr;
    trace_tracing_mark_write((*(get_current())).tgid, ((b"cvp_msg_pending\0".as_ptr()) as *const u8), ((0 as i32)) != 0);
    return (!(result));
}

// source line 138
unsafe extern "C" fn cvp_wait_process_message(mut inst: *mut msm_cvp_inst, mut sq: *mut cvp_session_queue, mut ktid: *mut u64, mut timeout: u64, mut out: *mut eva_kmd_hfi_packet) -> i32 {
    let mut msg: *mut cvp_session_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_session_msg);
    let mut hdr: *mut cvp_hfi_msg_session_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_msg_session_hdr);
    let mut rc: i32 = 0 as i32;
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
                msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_session_msg);
                rc = (0 as i32);
                trace_tracing_mark_write((*(get_current())).tgid, ((b"cvp_wait_process_message\0".as_ptr()) as *const u8), ((1 as i32)) != 0);
                if (({ let mut __ret: i64 = ((timeout) as i64);
{
    {
    }
}
if (!(({ let mut __cond: bool = cvp_msg_pending(sq, (((&raw mut (msg))) as *mut *mut cvp_session_msg), ktid);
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
__ret__1 = ((timeout) as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_201: loop {
        __int = prepare_to_wait_event((((&raw mut (*(sq)).wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (2 as i32));
        if ({ let mut __cond__2: bool = cvp_msg_pending(sq, (((&raw mut (msg))) as *mut *mut cvp_session_msg), ktid);
if (((((__cond__2) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__2) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_201;
        }
        if ((((false) || (((0 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        __ret__1 = schedule_timeout(__ret__1);
        if ({ let mut __cond__3: bool = cvp_msg_pending(sq, (((&raw mut (msg))) as *mut *mut cvp_session_msg), ktid);
if (((((__cond__3) as i32)) != 0) && ((!((__ret__1) != 0)))) {
    __ret__1 = (((1 as i32)) as i64);
}
(((((((__cond__3) as i32)) != 0) || ((!((__ret__1) != 0))))) as i32) }) != 0 {
            break '__kf_loop_201;
        }
    }
}
finish_wait((((&raw mut (*(sq)).wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__1 };
}
__ret }) == ((0 as i64))) {
                    {
                        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: session queue wait timeout and session_id = %#x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), (*(inst)).sess_id) };
                                }
                            }
                        }
                    }
                    if ((((((!(inst).is_null()) && (!((*(inst)).core).is_null()))) && (!((*((*(inst)).core)).dev_ops).is_null()))) && ((((*(inst)).state) != ((((9 as i32)) as u32))))) {
                        print_hfi_queue_info((*((*(inst)).core)).dev_ops);
                    }
                    rc = ((110 as i32)).wrapping_neg();
                    handle_session_timeout(inst, ((1 as i32)) != 0);
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                if ((msg) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_session_msg))) {
                    {
                        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: queue state %d, msg cnt %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"cvp_wait_process_message\0".as_ptr()) as *const u8), (*(sq)).state, (*(sq)).msg_count) };
                                }
                            }
                        }
                    }
                    if (((((*(inst)).state) >= ((((7 as i32)) as u32)))) || ((((((*(sq)).state) != ((((1 as i32)) as u32)))) && ((((*(sq)).state) != ((((2 as i32)) as u32))))))) {
                        rc = ((104 as i32)).wrapping_neg();
                        __kforge_lbl = 1; continue '__kforge_sm;
                    }
                    msm_cvp_comm_kill_session(inst);
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                if (!(!(out).is_null())) {
                    cvp_kmem_cache_free((((&raw mut (*(cvp_driver)).msg_cache)) as *mut cvp_kmem_cache), ((msg) as *mut core::ffi::c_void));
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                hdr = (((((&raw mut (*(msg)).pkt)) as *mut cvp_hfi_msg_session_hdr_ext)) as *mut cvp_hfi_msg_session_hdr);
                trace_tracing_mark_write((*(get_current())).tgid, ((b"before and after memcpy\0".as_ptr()) as *const u8), ((1 as i32)) != 0);
                memcpy(((out) as *mut core::ffi::c_void), (((((&raw mut (*(msg)).pkt)) as *mut cvp_hfi_msg_session_hdr_ext)) as *const core::ffi::c_void), ((get_msg_size(hdr)) as u64));
                trace_tracing_mark_write((*(get_current())).tgid, ((b"before and after memcpy\0".as_ptr()) as *const u8), ((0 as i32)) != 0);
                if ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(hdr)).client_data)) as *mut cvp_hfi_client)).kdata)) as *const u64)) >= ((512 as u64))) {
                    msm_cvp_unmap_frame(inst, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(hdr)).client_data)) as *mut cvp_hfi_client)).kdata)) as *const u64));
                }
                cvp_kmem_cache_free((((&raw mut (*(cvp_driver)).msg_cache)) as *mut cvp_kmem_cache), ((msg) as *mut core::ffi::c_void));
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: exit
            1 => {
                trace_tracing_mark_write((*(get_current())).tgid, ((b"cvp_wait_process_message\0".as_ptr()) as *const u8), ((0 as i32)) != 0);
                return rc;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 192
unsafe extern "C" fn msm_cvp_session_receive_hfi(mut inst: *mut msm_cvp_inst, mut out_pkt: *mut eva_kmd_hfi_packet) -> i32 {
    let mut wait_time: u64 = 0 as u64;
    let mut sq: *mut cvp_session_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_session_queue);
    let mut s: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    let mut rc: i32 = (0 as i32);
    let mut msg_hdr: *mut cvp_hfi_msg_session_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_msg_session_hdr);
    trace_tracing_mark_write((*(get_current())).tgid, ((b"msm_cvp_session_receive_hfi\0".as_ptr()) as *const u8), ((1 as i32)) != 0);
    if (!(!(inst).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s invalid session\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_session_receive_hfi\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    s = cvp_get_inst_validate((*(inst)).core, ((inst) as *mut core::ffi::c_void));
    if (!(!(s).is_null())) {
        return ((104 as i32)).wrapping_neg();
    }
    wait_time = msecs_to_jiffies(((((*((*(inst)).core)).resources).msm_cvp_hw_rsp_timeout) as u32));
    sq = (((&raw mut (*(inst)).session_queue)) as *mut cvp_session_queue);
    rc = cvp_wait_process_message(inst, sq, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u64), wait_time, out_pkt);
    msg_hdr = ((out_pkt) as *mut cvp_hfi_msg_session_hdr);
    { if ((((((((msm_cvp_debug) & ((65536 as i32)))) == ((65536 as i32)))) && (((core::ptr::read_unaligned(((&raw mut (*(msg_hdr)).packet_type)) as *const u32)) > ((((67244032 as i32)) as u32)))))) && (((((core::ptr::read_unaligned(((&raw mut (*(msg_hdr)).size)) as *const u32)) as u64)) >= ((48u64))))) {
    let mut aon_cycles: u64 = (0 as u64);
    let mut pkt_id: u32 = (0 as u32);
    let mut stream_id: u32 = (0 as u32);
    let mut t_id: u32 = (0 as u32);
    let mut ktid: u64 = (0 as u64);
    let mut session_id: u32 = core::ptr::read_unaligned(((&raw mut (*(msg_hdr)).session_id)) as *const u32);
    pkt_id = core::ptr::read_unaligned(((&raw mut (*(msg_hdr)).packet_type)) as *const u32);
    stream_id = core::ptr::read_unaligned(((&raw mut (*(msg_hdr)).stream_idx)) as *const u32);
    t_id = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(msg_hdr)).client_data)) as *mut cvp_hfi_client)).transaction_id)) as *const u32);
    aon_cycles = get_aon_time();
    ktid = ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(msg_hdr)).client_data)) as *mut cvp_hfi_client)).kdata)) as *const u64)) & ((9223372036854775807 as u64)));
    trace_tracing_eva_frame_from_sw(aon_cycles, ((b"EVA_KMD_REV_END\0".as_ptr()) as *const u8), session_id, stream_id, pkt_id, t_id, ktid);
    {
        if (((msm_cvp_debug) & ((4 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: tracing_eva_frame_from_sw: AON_TIMESTAMP: %llu %s session_id = 0x%x stream_id = 0x%x packet_id = 0x%x transaction_id = 0x%x ktid = 0x%x\n\0".as_ptr()) as *const u8), get_debug_level_str((4 as i32)), aon_cycles, ((b"EVA_KMD_REV_END\0".as_ptr()) as *mut u8), session_id, stream_id, pkt_id, t_id, ktid) };
                }
            }
        }
    }
}
 };
    cvp_put_inst(inst);
    trace_tracing_mark_write((*(get_current())).tgid, ((b"msm_cvp_session_receive_hfi\0".as_ptr()) as *const u8), ((0 as i32)) != 0);
    return rc;
}

// source line 225
unsafe extern "C" fn msm_cvp_session_process_hfi(mut inst: *mut msm_cvp_inst, mut in_pkt: *mut eva_kmd_hfi_packet, mut in_offset: u32, mut in_buf_num: u32) -> i32 {
    let mut pkt_idx: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut offset: u32 = 0 as u32;
    let mut buf_num: u32 = 0 as u32;
    let mut signal: u32 = 0 as u32;
    let mut sq: *mut cvp_session_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_session_queue);
    let mut s: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    let mut pkt_hdr: *mut cvp_hfi_cmd_session_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_cmd_session_hdr);
    let mut is_config_pkt: bool = false;
    let mut cmd_hdr: *mut cvp_hfi_cmd_session_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_cmd_session_hdr);
    let mut aon_cycles: u64 = 0 as u64;
    let mut sess_id: u32 = 0 as u32;
    let mut pkt_id: u32 = 0 as u32;
    let mut stream_id: u32 = 0 as u32;
    let mut t_id: u32 = 0 as u32;
    let mut ktid: u64 = 0 as u64;
    '__lbl_exit: {
        rc = (0 as i32);
        offset = (0 as u32);
        buf_num = (0 as u32);
        cmd_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_cmd_session_hdr);
        trace_tracing_mark_write((*(get_current())).tgid, ((b"msm_cvp_session_process_hfi\0".as_ptr()) as *const u8), ((1 as i32)) != 0);
        if (((((!(!(inst).is_null()))) || ((!(!((*(inst)).core).is_null()))))) || ((!(!(in_pkt).is_null())))) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_session_process_hfi\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        if (((*(inst)).state) == ((((9 as i32)) as u32))) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: sess %pK INVALIDim reject new HFIs\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), inst) };
                        }
                    }
                }
            }
            return ((104 as i32)).wrapping_neg();
        }
        s = cvp_get_inst_validate((*(inst)).core, ((inst) as *mut core::ffi::c_void));
        if (!(!(s).is_null())) {
            return ((104 as i32)).wrapping_neg();
        }
        sq = (((&raw mut (*(inst)).session_queue)) as *mut cvp_session_queue);
        spin_lock((((&raw mut (*(sq)).lock)) as *mut spinlock));
        if (((*(sq)).state) > ((((3 as i32)) as u32))) {
            spin_unlock((((&raw mut (*(sq)).lock)) as *mut spinlock));
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid session %pK cannot accept HFI commands\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), inst) };
                        }
                    }
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        spin_unlock((((&raw mut (*(sq)).lock)) as *mut spinlock));
        pkt_hdr = ((in_pkt) as *mut cvp_hfi_cmd_session_hdr);
        {
            if (((msm_cvp_debug) & ((8 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s: pkt_type %08x sess_id %08x trans_id %u ktid %llu\n\0".as_ptr()) as *const u8), get_debug_level_str((8 as i32)), ((b"msm_cvp_session_process_hfi\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(pkt_hdr)).packet_type)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(pkt_hdr)).session_id)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(pkt_hdr)).client_data)) as *mut cvp_hfi_client)).transaction_id)) as *const u32), ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(pkt_hdr)).client_data)) as *mut cvp_hfi_client)).kdata)) as *const u64)) & ((9223372036854775807 as u64)))) };
                    }
                }
            }
        }
        pkt_idx = get_pkt_index(((in_pkt) as *mut cvp_hal_session_cmd_pkt));
        if ((pkt_idx) < ((0 as i32))) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s incorrect packet %d, %x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_session_process_hfi\0".as_ptr()) as *const u8), (*((((&raw mut (*(in_pkt)).pkt_data)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(in_pkt)).pkt_data)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) };
                        }
                    }
                }
            }
            break '__lbl_exit;
        } else {
            signal = ((*((((&raw const (cvp_hfi_defs))) as *const msm_cvp_hfi_defs)).wrapping_offset((pkt_idx) as isize))).resp;
            is_config_pkt = ((*((((&raw const (cvp_hfi_defs))) as *const msm_cvp_hfi_defs)).wrapping_offset((pkt_idx) as isize))).is_config_pkt;
        }
        if is_config_pkt {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_cvp_session_process_hfi\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: inst %pK config %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, ((b"sess\0".as_ptr()) as *mut u8), inst, (((&raw const ((*((((&raw const (cvp_hfi_defs))) as *const msm_cvp_hfi_defs)).wrapping_offset((pkt_idx) as isize))).name)) as *const u8)) };
}
 };
        }
        if ((signal) == ((0 as u32))) {
            spin_lock((((&raw mut (*(sq)).lock)) as *mut spinlock));
            if (((((*(sq)).state) != ((((2 as i32)) as u32)))) && ((!(is_config_pkt)))) {
                spin_unlock((((&raw mut (*(sq)).lock)) as *mut spinlock));
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid queue state %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_session_process_hfi\0".as_ptr()) as *const u8), (*(sq)).state) };
                            }
                        }
                    }
                }
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_exit;
            }
            spin_unlock((((&raw mut (*(sq)).lock)) as *mut spinlock));
        }
        if (((in_offset) != 0) && ((in_buf_num) != 0)) {
            offset = in_offset;
            buf_num = in_buf_num;
        }
        if (!(is_buf_param_valid(buf_num, offset))) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Incorrect buffer num and offset in cmd\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                        }
                    }
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        rc = msm_cvp_proc_oob(inst, in_pkt);
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: failed to process OOB buffer\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_session_process_hfi\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            break '__lbl_exit;
        }
        cmd_hdr = ((in_pkt) as *mut cvp_hfi_cmd_session_hdr);
        { if ((((((((msm_cvp_debug) & ((65536 as i32)))) == ((65536 as i32)))) && (((core::ptr::read_unaligned(((&raw mut (*(cmd_hdr)).packet_type)) as *const u32)) > ((((67178496 as i32)) as u32)))))) && (((((core::ptr::read_unaligned(((&raw mut (*(cmd_hdr)).size)) as *const u32)) as u64)) >= ((44u64))))) {
    let mut aon_cycles: u64 = (0 as u64);
    let mut sess_id: u32 = (0 as u32);
    let mut pkt_id: u32 = (0 as u32);
    let mut stream_id: u32 = (0 as u32);
    let mut t_id: u32 = (0 as u32);
    let mut ktid: u64 = (0 as u64);
    sess_id = core::ptr::read_unaligned(((&raw mut (*(cmd_hdr)).session_id)) as *const u32);
    pkt_id = core::ptr::read_unaligned(((&raw mut (*(cmd_hdr)).packet_type)) as *const u32);
    stream_id = core::ptr::read_unaligned(((&raw mut (*(cmd_hdr)).stream_idx)) as *const u32);
    t_id = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cmd_hdr)).client_data)) as *mut cvp_hfi_client)).transaction_id)) as *const u32);
    aon_cycles = get_aon_time();
    ktid = ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cmd_hdr)).client_data)) as *mut cvp_hfi_client)).kdata)) as *const u64)) & ((9223372036854775807 as u64)));
    trace_tracing_eva_frame_from_sw(aon_cycles, ((b"EVA_KMD_FWD_BEGIN\0".as_ptr()) as *const u8), sess_id, stream_id, pkt_id, t_id, ktid);
    {
        if (((msm_cvp_debug) & ((4 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: tracing_eva_frame_from_sw: AON_TIMESTAMP: %llu %s session_id = 0x%x stream_id = 0x%x packet_id = 0x%x transaction_id = 0x%x ktid = 0x%x\n\0".as_ptr()) as *const u8), get_debug_level_str((4 as i32)), aon_cycles, ((b"EVA_KMD_FWD_BEGIN\0".as_ptr()) as *mut u8), sess_id, stream_id, pkt_id, t_id, ktid) };
                }
            }
        }
    }
}
 };
        rc = cvp_enqueue_pkt(inst, in_pkt, offset, buf_num);
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to enqueue pkt, inst %pK pkt_type %08x ktid %llu transaction_id %u\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), inst, core::ptr::read_unaligned(((&raw mut (*(pkt_hdr)).packet_type)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(pkt_hdr)).client_data)) as *mut cvp_hfi_client)).kdata)) as *const u64), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(pkt_hdr)).client_data)) as *mut cvp_hfi_client)).transaction_id)) as *const u32)) };
                        }
                    }
                }
            }
        }
    } // label: exit
    cvp_put_inst(inst);
    trace_tracing_mark_write((*(get_current())).tgid, ((b"msm_cvp_session_process_hfi\0".as_ptr()) as *const u8), ((0 as i32)) != 0);
    return rc;
    0 as i32
}

// source line 343
unsafe extern "C" fn cvp_fence_wait(mut q: *mut cvp_fence_queue, mut fence: *mut *mut cvp_fence_command, mut state: *mut u32) -> bool {
    let mut f: *mut cvp_fence_command = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_fence_command);
    if (!(!(q).is_null())) {
        return ((0 as i32)) != 0;
    }
    (*(fence)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_fence_command);
    '__kf_loop_1: while (!((mutex_trylock((((&raw mut (*(q)).lock)) as *mut mutex))) != 0)) {
        usleep_range((((100 as i32)) as u64), (((200 as i32)) as u64));
    }
    (*(state)) = (*(q)).state;
    if (((*(state))) != ((((2 as i32)) as u32))) {
        mutex_unlock((((&raw mut (*(q)).lock)) as *mut mutex));
        return ((1 as i32)) != 0;
    }
    if (list_empty((((((&raw mut (*(q)).wait_list)) as *mut list_head)) as *const list_head))) != 0 {
        mutex_unlock((((&raw mut (*(q)).lock)) as *mut mutex));
        return ((0 as i32)) != 0;
    }
    f = { {
}
((((((((*((((&raw mut (*(q)).wait_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_fence_command) };
    list_del_init((((&raw mut (*(f)).list)) as *mut list_head));
    list_add_tail((((&raw mut (*(f)).list)) as *mut list_head), (((&raw mut (*(q)).sched_list)) as *mut list_head));
    mutex_unlock((((&raw mut (*(q)).lock)) as *mut mutex));
    (*(fence)) = f;
    return ((1 as i32)) != 0;
}

// source line 378
unsafe extern "C" fn cvp_fence_proc(mut inst: *mut msm_cvp_inst, mut fc: *mut cvp_fence_command, mut pkt: *mut cvp_hfi_cmd_session_hdr) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut timeout: u64 = 0 as u64;
    let mut ktid: u64 = 0 as u64;
    let mut synx_state: i32 = 0 as i32;
    let mut ops_tbl: *mut cvp_hfi_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_ops);
    let mut sq: *mut cvp_session_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_session_queue);
    let mut hfi_err: u32 = 0 as u32;
    let mut hdr: cvp_hfi_msg_session_hdr_ext = core::mem::zeroed::<cvp_hfi_msg_session_hdr_ext>();
    '__lbl_exit: {
        rc = (0 as i32);
        synx_state = (2 as i32);
        hfi_err = (0 as u32);
        trace_tracing_mark_write((*(get_current())).tgid, ((b"cvp_fence_proc\0".as_ptr()) as *const u8), ((1 as i32)) != 0);
        {
            if (((msm_cvp_debug) & ((128 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s %s\n\0".as_ptr()) as *const u8), get_debug_level_str((128 as i32)), (((&raw mut (*(get_current())).comm)) as *mut u8), ((b"cvp_fence_proc\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        if (((!(!(inst).is_null()))) || ((!(!((*(inst)).core).is_null())))) {
            return ((22 as i32)).wrapping_neg();
        }
        ops_tbl = (*((*(inst)).core)).dev_ops;
        sq = (((&raw mut (*(inst)).session_queue_fence)) as *mut cvp_session_queue);
        ktid = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(pkt)).client_data)) as *mut cvp_hfi_client)).kdata)) as *const u64);
        trace_tracing_mark_write((*(get_current())).tgid, ((b"cvp_synx_ops CVP_INPUT_SYNX\0".as_ptr()) as *const u8), ((1 as i32)) != 0);
        rc = (((*((*((*(inst)).core)).synx_ftbl)).cvp_synx_ops).unwrap_unchecked())(inst, (((1 as i32)) as u32), fc, (((((&raw mut (synx_state))) as *mut i32)) as *mut u32));
        trace_tracing_mark_write((*(get_current())).tgid, ((b"cvp_synx_ops CVP_INPUT_SYNX\0".as_ptr()) as *const u8), ((0 as i32)) != 0);
        if (rc) != 0 {
            msm_cvp_unmap_frame(inst, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(pkt)).client_data)) as *mut cvp_hfi_client)).kdata)) as *const u64));
            break '__lbl_exit;
        }
        trace_tracing_mark_write((*(get_current())).tgid, ((b"call_hfi_op -- session_send\0".as_ptr()) as *const u8), ((1 as i32)) != 0);
        rc = (if ((!(ops_tbl).is_null()) && (((*(ops_tbl)).session_send).is_some())) { (((*(ops_tbl)).session_send).unwrap_unchecked())((*(inst)).session, ((pkt) as *mut eva_kmd_hfi_packet)) } else { (0 as i32) });
        trace_tracing_mark_write((*(get_current())).tgid, ((b"call_hfi_op -- session_send\0".as_ptr()) as *const u8), ((0 as i32)) != 0);
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s %s: Failed in call_hfi_op %d, %x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), (((&raw mut (*(get_current())).comm)) as *mut u8), ((b"cvp_fence_proc\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(pkt)).size)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(pkt)).packet_type)) as *const u32)) };
                        }
                    }
                }
            }
            synx_state = (4 as i32);
            break '__lbl_exit;
        }
        timeout = msecs_to_jiffies(((((*((*(inst)).core)).resources).msm_cvp_hw_rsp_timeout) as u32));
        rc = cvp_wait_process_message(inst, sq, (((&raw mut (ktid))) as *mut u64), timeout, (((((&raw mut (hdr))) as *mut cvp_hfi_msg_session_hdr_ext)) as *mut eva_kmd_hfi_packet));
        hfi_err = core::ptr::read_unaligned(((&raw mut (hdr).error_type)) as *const u32);
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s %s: msg timeout rc: %d, sess_id: 0x%x, tran_id: %d\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), (((&raw mut (*(get_current())).comm)) as *mut u8), ((b"cvp_fence_proc\0".as_ptr()) as *const u8), rc, core::ptr::read_unaligned(((&raw mut (*(pkt)).session_id)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(pkt)).client_data)) as *mut cvp_hfi_client)).data1)) as *const u32)) };
                        }
                    }
                }
            }
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: pkt_type: 0x%x, frame_id: %llu, ktid: %llu\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), core::ptr::read_unaligned(((&raw mut (*(pkt)).packet_type)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(pkt)).client_data)) as *mut cvp_hfi_client)).transaction_id)) as *const u32), ktid) };
                        }
                    }
                }
            }
            synx_state = (4 as i32);
            break '__lbl_exit;
        }
        if ((hfi_err) == ((((4124 as i32)) as u32))) {
            {
                if (((msm_cvp_debug) & ((128 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: %s %s: cvp_wait_process_message flushed\n\0".as_ptr()) as *const u8), get_debug_level_str((128 as i32)), (((&raw mut (*(get_current())).comm)) as *mut u8), ((b"cvp_fence_proc\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            synx_state = (4 as i32);
        } else {
            if ((hfi_err) == ((((4107 as i32)) as u32))) {
                {
                    if (((msm_cvp_debug) & ((4 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016msm_cvp: %4s: %s %s: cvp_wait_process_msg non-fatal %d\n\0".as_ptr()) as *const u8), get_debug_level_str((4 as i32)), (((&raw mut (*(get_current())).comm)) as *mut u8), ((b"cvp_fence_proc\0".as_ptr()) as *const u8), hfi_err) };
                            }
                        }
                    }
                }
                synx_state = (2 as i32);
            } else {
                if ((hfi_err) != ((0 as u32))) {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s %s: cvp_wait_process_message hfi err %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), (((&raw mut (*(get_current())).comm)) as *mut u8), ((b"cvp_fence_proc\0".as_ptr()) as *const u8), hfi_err) };
                                }
                            }
                        }
                    }
                    synx_state = (4 as i32);
                }
            }
        }
    } // label: exit
    trace_tracing_mark_write((*(get_current())).tgid, ((b"cvp_synx_ops CVP_OUTPUT_SYNX\0".as_ptr()) as *const u8), ((1 as i32)) != 0);
    (*(fc)).msg_pkt = (((((&raw mut (hdr))) as *mut cvp_hfi_msg_session_hdr_ext)) as *mut cvp_hfi_msg_session_hdr);
    rc = (((*((*((*(inst)).core)).synx_ftbl)).cvp_synx_ops).unwrap_unchecked())(inst, (((2 as i32)) as u32), fc, (((((&raw mut (synx_state))) as *mut i32)) as *mut u32));
    trace_tracing_mark_write((*(get_current())).tgid, ((b"cvp_synx_ops CVP_OUTPUT_SYNX\0".as_ptr()) as *const u8), ((0 as i32)) != 0);
    trace_tracing_mark_write((*(get_current())).tgid, ((b"cvp_fence_proc\0".as_ptr()) as *const u8), ((0 as i32)) != 0);
    return rc;
    0 as i32
}

// source line 461
unsafe extern "C" fn cvp_alloc_fence_data(mut f: *mut *mut cvp_fence_command, mut size: u32) -> i32 {
    let mut fcmd: *mut cvp_fence_command = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_fence_command);
    let mut alloc_size: i32 = (((296u64)) as i32);
    fcmd = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((320u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((320u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut cvp_fence_command);
    if (!(!(fcmd).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    alloc_size = (((if ((((alloc_size) as u32)) >= (size)) { ((alloc_size) as u32) } else { size })) as i32);
    (*(fcmd)).pkt = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((alloc_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((alloc_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut cvp_hfi_cmd_session_hdr);
    if (!(!((*(fcmd)).pkt).is_null())) {
        kfree(((fcmd) as *const core::ffi::c_void));
        return ((12 as i32)).wrapping_neg();
    }
    (*(f)) = fcmd;
    return (0 as i32);
}

// source line 481
unsafe extern "C" fn cvp_free_fence_data(mut f: *mut cvp_fence_command) {
    kfree((((*(f)).pkt) as *const core::ffi::c_void));
    (*(f)).pkt = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_cmd_session_hdr);
    kfree(((f) as *const core::ffi::c_void));
    f = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_fence_command);
}

// source line 489
unsafe extern "C" fn cvp_fence_thread(mut data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut num_fences: i32 = 0 as i32;
    let mut inst: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    let mut q: *mut cvp_fence_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_fence_queue);
    let mut state: u32 = 0 as u32;
    let mut f: *mut cvp_fence_command = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_fence_command);
    let mut pkt: *mut cvp_hfi_cmd_session_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_cmd_session_hdr);
    let mut synx: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut ktid: u64 = 0 as u64;
    let mut __ret: i32 = 0 as i32;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                rc = (0 as i32);
                ktid = (0 as u64);
                trace_tracing_mark_write((*(get_current())).tgid, ((b"cvp_fence_thread\0".as_ptr()) as *const u8), ((1 as i32)) != 0);
                {
                    if (((msm_cvp_debug) & ((128 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016msm_cvp: %4s: Enter %s\n\0".as_ptr()) as *const u8), get_debug_level_str((128 as i32)), (((&raw mut (*(get_current())).comm)) as *mut u8)) };
                            }
                        }
                    }
                }
                inst = ((data) as *mut msm_cvp_inst);
                if (((((!(!(inst).is_null()))) || ((!(!((*(inst)).core).is_null()))))) || ((!(!((*((*(inst)).core)).dev_ops).is_null())))) {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s invalid inst %pK\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), (((&raw mut (*(get_current())).comm)) as *mut u8), inst) };
                                }
                            }
                        }
                    }
                    rc = ((22 as i32)).wrapping_neg();
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                q = (((&raw mut (*(inst)).fence_cmd_queue)) as *mut cvp_fence_queue);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: wait
            1 => {
                {
                    if (((msm_cvp_debug) & ((128 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016msm_cvp: %4s: %s starts wait\n\0".as_ptr()) as *const u8), get_debug_level_str((128 as i32)), (((&raw mut (*(get_current())).comm)) as *mut u8)) };
                            }
                        }
                    }
                }
                f = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_fence_command);
                { let mut __ret: i32 = (0 as i32);
{
    {
    }
}
if (!(cvp_fence_wait(q, (((&raw mut (f))) as *mut *mut cvp_fence_command), (((&raw mut (state))) as *mut u32)))) {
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
    '__kf_loop_201: loop {
        __int = prepare_to_wait_event((((&raw mut (*(q)).wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if cvp_fence_wait(q, (((&raw mut (f))) as *mut *mut cvp_fence_command), (((&raw mut (state))) as *mut u32)) {
            break '__kf_loop_201;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        schedule();
        if cvp_fence_wait(q, (((&raw mut (f))) as *mut *mut cvp_fence_command), (((&raw mut (state))) as *mut u32)) {
            break '__kf_loop_201;
        }
    }
}
finish_wait((((&raw mut (*(q)).wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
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
                if ((state) != ((((2 as i32)) as u32))) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                if (!(!(f).is_null())) {
                    usleep_range((((100 as i32)) as u64), (((200 as i32)) as u64));
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                pkt = (*(f)).pkt;
                synx = (((&raw mut (*(f)).synx)) as *mut u32);
                num_fences = (((((*(f)).num_fences).wrapping_sub((*(f)).output_index))) as i32);
                if (num_fences) != 0 {
                    ktid = ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(pkt)).client_data)) as *mut cvp_hfi_client)).kdata)) as *const u64)) & ((9223372036854775807 as u64)));
                }
                {
                    if (((msm_cvp_debug) & ((128 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016msm_cvp: %4s: %s pkt type %d on ktid %llu frameID %llu\n\0".as_ptr()) as *const u8), get_debug_level_str((128 as i32)), (((&raw mut (*(get_current())).comm)) as *mut u8), core::ptr::read_unaligned(((&raw mut (*(pkt)).packet_type)) as *const u32), ktid, (*(f)).frame_id) };
                            }
                        }
                    }
                }
                rc = cvp_fence_proc(inst, f, pkt);
                mutex_lock((((&raw mut (*(q)).lock)) as *mut mutex));
                (((*((*((*(inst)).core)).synx_ftbl)).cvp_release_synx).unwrap_unchecked())(inst, f);
                list_del_init((((&raw mut (*(f)).list)) as *mut list_head));
                state = (*(q)).state;
                mutex_unlock((((&raw mut (*(q)).lock)) as *mut mutex));
                {
                    if (((msm_cvp_debug) & ((128 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016msm_cvp: %4s: %s done with %d ktid %llu frameID %llu rc %d\n\0".as_ptr()) as *const u8), get_debug_level_str((128 as i32)), (((&raw mut (*(get_current())).comm)) as *mut u8), core::ptr::read_unaligned(((&raw mut (*(pkt)).packet_type)) as *const u32), ktid, (*(f)).frame_id, rc) };
                            }
                        }
                    }
                }
                cvp_free_fence_data(f);
                if (((rc) != 0) && (((state) != ((((2 as i32)) as u32))))) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: exit
            2 => {
                {
                    if (((msm_cvp_debug) & ((128 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016msm_cvp: %4s: %s exit\n\0".as_ptr()) as *const u8), get_debug_level_str((128 as i32)), (((&raw mut (*(get_current())).comm)) as *mut u8)) };
                            }
                        }
                    }
                }
                cvp_put_inst(inst);
                trace_tracing_mark_write((*(get_current())).tgid, ((b"cvp_fence_thread\0".as_ptr()) as *const u8), ((0 as i32)) != 0);
                return rc;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 563
unsafe extern "C" fn msm_cvp_session_process_hfi_fence(mut inst: *mut msm_cvp_inst, mut arg: *mut eva_kmd_arg) -> i32 {
    {
        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Deprecated IOCTL command %s\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"msm_cvp_session_process_hfi_fence\0".as_ptr()) as *const u8)) };
                }
            }
        }
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 571
unsafe extern "C" fn cvp_populate_fences(mut in_pkt: *mut eva_kmd_hfi_packet, mut offset: u32, mut num: u32, mut inst: *mut msm_cvp_inst) -> i32 {
    let mut i: u32 = 0 as u32;
    let mut buf_offset: u32 = 0 as u32;
    let mut fence_cnt: u32 = 0 as u32;
    let mut fences: [eva_kmd_fence; 64] = core::mem::zeroed::<[eva_kmd_fence; 64]>();
    let mut f: *mut cvp_fence_command = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_fence_command);
    let mut cmd_hdr: *mut cvp_hfi_cmd_session_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_cmd_session_hdr);
    let mut q: *mut cvp_fence_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_fence_queue);
    let mut mode: u32 = 0 as u32;
    let mut buf: *mut cvp_buf_type = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_buf_type);
    let mut r#override: bool = false;
    let mut total_fence_count: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    '__lbl_exit: {
        '__lbl_free_exit: {
            '__lbl_fence_cmd_queue: {
                '__lbl_kernel_fence: {
                    '__lbl_soc_fence: {
                        total_fence_count = (0 as u32);
                        cmd_hdr = ((in_pkt) as *mut cvp_hfi_cmd_session_hdr);
                        rc = (0 as i32);
                        trace_tracing_mark_write((*(get_current())).tgid, ((b"cvp_populate_fences\0".as_ptr()) as *const u8), ((1 as i32)) != 0);
                        if (((!((offset) != 0))) || ((!((num) != 0)))) {
                            return (0 as i32);
                        }
                        if ((((offset) as u64)) < ((11 as u64))) {
                            {
                                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                                        {
                                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Incorrect offset in cmd %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_populate_fences\0".as_ptr()) as *const u8), offset) };
                                        }
                                    }
                                }
                            }
                            rc = ((22 as i32)).wrapping_neg();
                            break '__lbl_exit;
                        }
                        r#override = (get_pkt_fenceoverride(((in_pkt) as *mut cvp_hal_session_cmd_pkt))) != 0;
                        {
                            if (((msm_cvp_debug) & ((128 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s:Fence Override is %d\n\0".as_ptr()) as *const u8), get_debug_level_str((128 as i32)), ((b"cvp_populate_fences\0".as_ptr()) as *const u8), ((r#override) as i32)) };
                                    }
                                }
                            }
                        }
                        {
                            if (((msm_cvp_debug) & ((128 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s:Kernel Fence is %d\n\0".as_ptr()) as *const u8), get_debug_level_str((128 as i32)), ((b"cvp_populate_fences\0".as_ptr()) as *const u8), cvp_kernel_fence_enabled) };
                                    }
                                }
                            }
                        }
                        q = (((&raw mut (*(inst)).fence_cmd_queue)) as *mut cvp_fence_queue);
                        mutex_lock((((&raw mut (*(q)).lock)) as *mut mutex));
                        mode = (*(q)).mode;
                        mutex_unlock((((&raw mut (*(q)).lock)) as *mut mutex));
                        if ((mode) == ((((1 as i32)) as u32))) {
                            {
                                if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                                        {
                                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: flush in progress\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"cvp_populate_fences\0".as_ptr()) as *const u8)) };
                                        }
                                    }
                                }
                            }
                            rc = ((16 as i32)).wrapping_neg();
                            break '__lbl_exit;
                        }
                        rc = cvp_alloc_fence_data((((&raw mut (f))) as *mut *mut cvp_fence_command), core::ptr::read_unaligned(((&raw mut (*(cmd_hdr)).size)) as *const u32));
                        if (rc) != 0 {
                            {
                                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                                        {
                                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Failed to alloc fence data\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_populate_fences\0".as_ptr()) as *const u8)) };
                                        }
                                    }
                                }
                            }
                            break '__lbl_exit;
                        }
                        (*(f)).r#type = core::ptr::read_unaligned(((&raw mut (*(cmd_hdr)).packet_type)) as *const u32);
                        (*(f)).mode = (0 as u32);
                        (*(f)).signature = (4277009102 as u32);
                        (*(f)).num_fences = (0 as u32);
                        (*(f)).output_index = (0 as u32);
                        buf_offset = offset;
                        if ((cvp_kernel_fence_enabled) == ((0 as i32))) {
                            break '__lbl_soc_fence;
                        } else {
                            if ((cvp_kernel_fence_enabled) == ((1 as i32))) {
                                break '__lbl_kernel_fence;
                            } else {
                                if ((cvp_kernel_fence_enabled) == ((2 as i32))) {
                                    if ((((r#override) as i32)) == ((1 as i32))) {
                                        break '__lbl_kernel_fence;
                                    } else {
                                        if ((((r#override) as i32)) == ((0 as i32))) {
                                            break '__lbl_soc_fence;
                                        } else {
                                            {
                                                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                                                        {
                                                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid params\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_populate_fences\0".as_ptr()) as *const u8)) };
                                                        }
                                                    }
                                                }
                                            }
                                            rc = ((22 as i32)).wrapping_neg();
                                            break '__lbl_free_exit;
                                        }
                                    }
                                } else {
                                    {
                                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                                {
                                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid params\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_populate_fences\0".as_ptr()) as *const u8)) };
                                                }
                                            }
                                        }
                                    }
                                    rc = ((22 as i32)).wrapping_neg();
                                    break '__lbl_free_exit;
                                }
                            }
                        }
                    } // label: soc_fence
                    {
                        i = (0 as u32);
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < (num))) { break '__kf_loop_1; }
                            buf = (((((((((&raw mut (*(in_pkt)).pkt_data)) as *mut u32)).wrapping_offset((buf_offset) as isize))) as *mut u32)) as *mut cvp_buf_type);
                            { let __old = buf_offset; let __nv = __old.wrapping_add((((11 as u64)) as u32)); buf_offset = __nv; __nv };
                            if ((((*(buf)).input_handle) != 0) || (((*(buf)).output_handle) != 0)) {
                                { let __lp = ((&raw mut (*(f)).num_fences)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                                if ((*(buf)).input_handle) != 0 {
                                    { let __lp = ((&raw mut (*(f)).output_index)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                                }
                            }
                        }
                    }
                    (*(f)).signature = (2965027518 as u32);
                    if ((*(f)).num_fences) != 0 {
                        break '__lbl_fence_cmd_queue;
                    }
                    break '__lbl_free_exit;
                } // label: kernel_fence
                {
                    i = (0 as u32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < (num))) { break '__kf_loop_2; }
                        buf = (((((((((&raw mut (*(in_pkt)).pkt_data)) as *mut u32)).wrapping_offset((buf_offset) as isize))) as *mut u32)) as *mut cvp_buf_type);
                        { let __old = buf_offset; let __nv = __old.wrapping_add((((11 as u64)) as u32)); buf_offset = __nv; __nv };
                        if ((*(buf)).input_handle) != 0 {
                            ((*((((&raw mut (fences))) as *mut eva_kmd_fence)).wrapping_offset(((*(f)).num_fences) as isize))).h_synx = (*(buf)).input_handle;
                            { let __lp = ((&raw mut (*(f)).num_fences)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                            { let __lp = ((&raw mut (*(buf)).fence_type)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((1 as i32)))) as u32))); *__lp = __nv; __nv };
                            (*(buf)).input_handle = (0 as u32);
                            { let __old = total_fence_count; let __nv = (__old).wrapping_add(1); total_fence_count = __nv; __old };
                        }
                        if ((*(buf)).output_handle) != 0 {
                            { let __old = total_fence_count; let __nv = (__old).wrapping_add(1); total_fence_count = __nv; __old };
                        }
                    }
                }
                if ((total_fence_count) > ((((64 as i32)) as u32))) {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Invalid total_fence_count %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), total_fence_count) };
                                }
                            }
                        }
                    }
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_free_exit;
                }
                (*(f)).output_index = (*(f)).num_fences;
                {
                    if (((msm_cvp_debug) & ((128 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016msm_cvp: %4s: %s:Input Fence passed - Number of Fences is %d\n\0".as_ptr()) as *const u8), get_debug_level_str((128 as i32)), ((b"cvp_populate_fences\0".as_ptr()) as *const u8), (*(f)).num_fences) };
                            }
                        }
                    }
                }
                buf_offset = offset;
                {
                    i = (0 as u32);
                    let mut __kf_first_3: bool = true;
                    '__kf_loop_3: loop {
                        if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < (num))) { break '__kf_loop_3; }
                        buf = (((((((((&raw mut (*(in_pkt)).pkt_data)) as *mut u32)).wrapping_offset((buf_offset) as isize))) as *mut u32)) as *mut cvp_buf_type);
                        { let __old = buf_offset; let __nv = __old.wrapping_add((((11 as u64)) as u32)); buf_offset = __nv; __nv };
                        if ((*(buf)).output_handle) != 0 {
                            ((*((((&raw mut (fences))) as *mut eva_kmd_fence)).wrapping_offset(((*(f)).num_fences) as isize))).h_synx = (*(buf)).output_handle;
                            { let __lp = ((&raw mut (*(f)).num_fences)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                            { let __lp = ((&raw mut (*(buf)).fence_type)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((2 as i32)))) as u32))); *__lp = __nv; __nv };
                            (*(buf)).output_handle = (0 as u32);
                        }
                    }
                }
                {
                    if (((msm_cvp_debug) & ((128 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016msm_cvp: %4s: %s:Output Fence passed - Number of Fences is %d\n\0".as_ptr()) as *const u8), get_debug_level_str((128 as i32)), ((b"cvp_populate_fences\0".as_ptr()) as *const u8), (*(f)).num_fences) };
                            }
                        }
                    }
                }
                if (((*(f)).num_fences) == ((0 as u32))) {
                    break '__lbl_free_exit;
                }
                rc = (((*((*((*(inst)).core)).synx_ftbl)).cvp_import_synx).unwrap_unchecked())(inst, f, (((((&raw mut (fences))) as *mut eva_kmd_fence)) as *mut u32));
                if (rc) != 0 {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Failed to import fences\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_populate_fences\0".as_ptr()) as *const u8)) };
                                }
                            }
                        }
                    }
                    break '__lbl_free_exit;
                }
            } // label: fence_cmd_queue
            fence_cnt = (*(f)).num_fences;
            memcpy((((*(f)).pkt) as *mut core::ffi::c_void), ((cmd_hdr) as *const core::ffi::c_void), ((core::ptr::read_unaligned(((&raw mut (*(cmd_hdr)).size)) as *const u32)) as u64));
            { let __up = ((&raw mut (*(((&raw mut (*((*(f)).pkt)).client_data)) as *mut cvp_hfi_client)).kdata)) as *mut u64; let __old = core::ptr::read_unaligned(__up); let __nv = (__old | ((9223372036854775808 as u64))); core::ptr::write_unaligned(__up, __nv); __nv };
            mutex_lock((((&raw mut (*(q)).lock)) as *mut mutex));
            list_add_tail((((&raw mut (*(f)).list)) as *mut list_head), (((&raw mut ((*(inst)).fence_cmd_queue).wait_list)) as *mut list_head));
            mutex_unlock((((&raw mut (*(q)).lock)) as *mut mutex));
            __wake_up((((&raw mut ((*(inst)).fence_cmd_queue).wq)) as *mut wait_queue_head), (((3 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
            return ((fence_cnt) as i32);
        } // label: free_exit
        cvp_free_fence_data(f);
    } // label: exit
    trace_tracing_mark_write((*(get_current())).tgid, ((b"cvp_populate_fences\0".as_ptr()) as *const u8), ((0 as i32)) != 0);
    return rc;
    0 as i32
}

// source line 749
unsafe extern "C" fn cvp_enqueue_pkt(mut inst: *mut msm_cvp_inst, mut in_pkt: *mut eva_kmd_hfi_packet, mut in_offset: u32, mut in_buf_num: u32) -> i32 {
    let mut ops_tbl: *mut cvp_hfi_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_ops);
    let mut cmd_hdr: *mut cvp_hfi_cmd_session_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_cmd_session_hdr);
    let mut pkt_type: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut map_type: u32 = 0 as u32;
    let mut fd_arr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut offset: u32 = 0 as u32;
    let mut buf: *mut cvp_buf_type = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_buf_type);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit: {
        rc = (0 as i32);
        i = (0 as i32);
        fd_arr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        offset = (0 as u32);
        trace_tracing_mark_write((*(get_current())).tgid, ((b"cvp_enqueue_pkt\0".as_ptr()) as *const u8), ((1 as i32)) != 0);
        ops_tbl = (*((*(inst)).core)).dev_ops;
        pkt_type = (((*((((&raw mut (*(in_pkt)).pkt_data)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as i32);
        map_type = cvp_find_map_type(pkt_type);
        cmd_hdr = ((in_pkt) as *mut cvp_hfi_cmd_session_hdr);
        core::ptr::write_unaligned(((&raw mut (*(((&raw mut (*(cmd_hdr)).client_data)) as *mut cvp_hfi_client)).kdata)) as *mut u64, (0 as u64));
        {
            if (((msm_cvp_debug) & ((8 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s: pkt_type %08x sess_id %08x trans_id %u ktid %llu\n\0".as_ptr()) as *const u8), get_debug_level_str((8 as i32)), ((b"cvp_enqueue_pkt\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(cmd_hdr)).packet_type)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(cmd_hdr)).session_id)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cmd_hdr)).client_data)) as *mut cvp_hfi_client)).transaction_id)) as *const u32), ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cmd_hdr)).client_data)) as *mut cvp_hfi_client)).kdata)) as *const u64)) & ((9223372036854775807 as u64)))) };
                    }
                }
            }
        }
        if ((map_type) == ((((1 as i32)) as u32))) {
            fd_arr = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vmalloc_noprof((((4u64)).wrapping_mul(((in_buf_num) as u64))));
    {
    }
} else {
    _res = vmalloc_noprof((((4u64)).wrapping_mul(((in_buf_num) as u64))));
}
_res } }) as *mut u32);
            if (!(!(fd_arr).is_null())) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: fd array allocation failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_enqueue_pkt\0".as_ptr()) as *const u8)) };
                            }
                        }
                    }
                }
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_exit;
            } else {
                memset(((fd_arr) as *mut core::ffi::c_void), ((1 as i32)).wrapping_neg(), (((4u64)).wrapping_mul(((in_buf_num) as u64))));
            }
            rc = msm_cvp_map_user_persist(inst, in_pkt, in_offset, in_buf_num, fd_arr);
        } else {
            if ((map_type) == ((((2 as i32)) as u32))) {
                rc = msm_cvp_unmap_user_persist(inst, in_pkt, in_offset, in_buf_num);
            } else {
                rc = msm_cvp_map_frame(inst, in_pkt, in_offset, in_buf_num);
            }
        }
        if (rc) != 0 {
            break '__lbl_exit;
        }
        rc = cvp_populate_fences(in_pkt, in_offset, in_buf_num, inst);
        if ((rc) == ((0 as i32))) {
            trace_tracing_mark_write((*(get_current())).tgid, ((b" call_hfi_op  -- session_send\0".as_ptr()) as *const u8), ((1 as i32)) != 0);
            rc = (if ((!(ops_tbl).is_null()) && (((*(ops_tbl)).session_send).is_some())) { (((*(ops_tbl)).session_send).unwrap_unchecked())((*(inst)).session, in_pkt) } else { (0 as i32) });
            trace_tracing_mark_write((*(get_current())).tgid, ((b" call_hfi_op  -- session_send\0".as_ptr()) as *const u8), ((0 as i32)) != 0);
            if (rc) != 0 {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Failed in call_hfi_op %d, %x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_enqueue_pkt\0".as_ptr()) as *const u8), (*((((&raw mut (*(in_pkt)).pkt_data)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(in_pkt)).pkt_data)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) };
                            }
                        }
                    }
                }
                if ((map_type) == ((((3 as i32)) as u32))) {
                    msm_cvp_unmap_frame(inst, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cmd_hdr)).client_data)) as *mut cvp_hfi_client)).kdata)) as *const u64));
                } else {
                    if ((map_type) == ((((1 as i32)) as u32))) {
                        offset = in_offset;
                        {
                            i = (0 as i32);
                            let mut __kf_first_1: bool = true;
                            '__kf_loop_1: loop {
                                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((((i) as u32)) < (in_buf_num))) { break '__kf_loop_1; }
                                buf = (((((((((&raw mut (*(in_pkt)).pkt_data)) as *mut u32)).wrapping_offset((offset) as isize))) as *mut u32)) as *mut cvp_buf_type);
                                { let __old = offset; let __nv = __old.wrapping_add((((11 as u64)) as u32)); offset = __nv; __nv };
                                if (((!(((*(buf)).size) != 0))) || ((((*(fd_arr).wrapping_offset((i) as isize))) < ((0 as u32))))) {
                                    continue '__kf_loop_1;
                                }
                                (*(buf)).fd = (((*(fd_arr).wrapping_offset((i) as isize))) as i32);
                            }
                        }
                        rc = msm_cvp_unmap_user_persist(inst, in_pkt, in_offset, in_buf_num);
                    }
                }
            }
        } else {
            if ((rc) > ((0 as i32))) {
                {
                    if (((msm_cvp_debug) & ((128 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016msm_cvp: %4s: Going fenced path\n\0".as_ptr()) as *const u8), get_debug_level_str((128 as i32))) };
                            }
                        }
                    }
                }
                rc = (0 as i32);
            } else {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Failed to populate fences\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_enqueue_pkt\0".as_ptr()) as *const u8)) };
                            }
                        }
                    }
                }
                if ((map_type) == ((((3 as i32)) as u32))) {
                    msm_cvp_unmap_frame(inst, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*(cmd_hdr)).client_data)) as *mut cvp_hfi_client)).kdata)) as *const u64));
                } else {
                    if ((map_type) == ((((1 as i32)) as u32))) {
                        offset = in_offset;
                        {
                            i = (0 as i32);
                            let mut __kf_first_2: bool = true;
                            '__kf_loop_2: loop {
                                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((((i) as u32)) < (in_buf_num))) { break '__kf_loop_2; }
                                buf = (((((((((&raw mut (*(in_pkt)).pkt_data)) as *mut u32)).wrapping_offset((offset) as isize))) as *mut u32)) as *mut cvp_buf_type);
                                { let __old = offset; let __nv = __old.wrapping_add((((11 as u64)) as u32)); offset = __nv; __nv };
                                if (((!(((*(buf)).size) != 0))) || ((((*(fd_arr).wrapping_offset((i) as isize))) < ((0 as u32))))) {
                                    continue '__kf_loop_2;
                                }
                                (*(buf)).fd = (((*(fd_arr).wrapping_offset((i) as isize))) as i32);
                            }
                        }
                        rc = msm_cvp_unmap_user_persist(inst, in_pkt, in_offset, in_buf_num);
                    }
                }
            }
        }
    } // label: exit
    trace_tracing_mark_write((*(get_current())).tgid, ((b"cvp_enqueue_pkt\0".as_ptr()) as *const u8), ((0 as i32)) != 0);
    if ((map_type) == ((((1 as i32)) as u32))) {
        vfree(((fd_arr) as *const core::ffi::c_void));
    }
    return rc;
    0 as i32
}

// source line 854
#[inline(always)]
unsafe extern "C" fn div_by_1dot5(mut a: u32) -> i32 {
    let mut i: u64 = ((((a) << (((1 as i32)) as u32))) as u64);
    return (({ let __a: u32 = ((i) as u32); let __b: u32 = (((3 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
}

// source line 861
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_session_delete(mut inst: *mut msm_cvp_inst) -> i32 {
    return (0 as i32);
}

// source line 924
unsafe extern "C" fn msm_cvp_secure_sess_check(mut inst: *mut msm_cvp_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    return rc;
}

// source line 995
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_session_create(mut inst: *mut msm_cvp_inst) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut rc1: i32 = 0 as i32;
    let mut sq: *mut cvp_session_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_session_queue);
    let mut instance_count: u32 = 0 as u32;
    let mut core: *mut msm_cvp_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
    '__lbl_fail_create: {
        '__lbl_fail_init: {
            rc = (0 as i32);
            rc1 = (0 as i32);
            core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_core);
            core = (*(cvp_driver)).cvp_core;
            trace_tracing_mark_write((*(get_current())).tgid, ((b"msm_cvp_session_create\0".as_ptr()) as *const u8), ((1 as i32)) != 0);
            if (((!(!(inst).is_null()))) || ((!(!((*(inst)).core).is_null())))) {
                return ((22 as i32)).wrapping_neg();
            }
            if (((*(inst)).state) >= ((((7 as i32)) as u32))) {
                return ((104 as i32)).wrapping_neg();
            }
            if (((((*(inst)).state) != ((((3 as i32)) as u32)))) || ((((*(inst)).state) > ((((5 as i32)) as u32))))) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s Incorrect CVP state %d to create session\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_session_create\0".as_ptr()) as *const u8), (*(inst)).state) };
                            }
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            if msm_cvp_check_for_inst_overload((*(inst)).core, (((((&raw mut (rc))) as *mut i32)) as *mut u32)) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Instance num reached Max, rejecting session\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                            }
                        }
                    }
                }
                mutex_lock((((&raw mut (*(core)).lock)) as *mut mutex));
                {
                    inst = { {
}
((((((((*((((&raw mut (*(core)).instances)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_inst) };
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut msm_cvp_inst = { {
}
(((((((((*(inst)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_inst) }; inst = __v; __v }; }
                        if !((!((list_is_head((((((&raw mut (*(inst)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(core)).instances)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                        cvp_print_inst((((1 as i32)) as u32), inst);
                    }
                }
                mutex_unlock((((&raw mut (*(core)).lock)) as *mut mutex));
                return ((28 as i32)).wrapping_neg();
            }
            rc = msm_cvp_comm_try_state(inst, (5 as i32));
            if (rc) != 0 {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to move instance to open done state\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                            }
                        }
                    }
                }
                if msm_cvp_check_for_inst_overload(core, (((&raw mut (instance_count))) as *mut u32)) {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Instance num reached Max, rejecting session\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                                }
                            }
                        }
                    }
                    mutex_lock((((&raw mut (*(core)).lock)) as *mut mutex));
                    {
                        inst = { {
}
((((((((*((((&raw mut (*(core)).instances)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_inst) };
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut msm_cvp_inst = { {
}
(((((((((*(inst)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_cvp_inst) }; inst = __v; __v }; }
                            if !((!((list_is_head((((((&raw mut (*(inst)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(core)).instances)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                            cvp_print_inst((((1 as i32)) as u32), inst);
                        }
                    }
                    mutex_unlock((((&raw mut (*(core)).lock)) as *mut mutex));
                }
                break '__lbl_fail_create;
            }
            rc = msm_cvp_secure_sess_check(inst);
            if (rc) != 0 {
                {
                    if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: Failed to create session\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"msm_cvp_session_create\0".as_ptr()) as *const u8)) };
                            }
                        }
                    }
                }
                break '__lbl_fail_create;
            }
            rc = cvp_comm_set_arp_buffers(inst);
            if (rc) != 0 {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed to set ARP buffers\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                            }
                        }
                    }
                }
                break '__lbl_fail_init;
            }
            (((*((*((*(inst)).core)).synx_ftbl)).cvp_sess_init_synx).unwrap_unchecked())(inst);
            sq = (((&raw mut (*(inst)).session_queue)) as *mut cvp_session_queue);
            spin_lock((((&raw mut (*(sq)).lock)) as *mut spinlock));
            (*(sq)).state = (((1 as i32)) as u32);
            spin_unlock((((&raw mut (*(sq)).lock)) as *mut spinlock));
            trace_tracing_mark_write((*(get_current())).tgid, ((b"msm_cvp_session_create\0".as_ptr()) as *const u8), ((0 as i32)) != 0);
            return rc;
        } // label: fail_init
        rc1 = msm_cvp_comm_try_state(inst, (7 as i32));
        if (rc1) != 0 {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: close failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_session_create\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
    } // label: fail_create
    return rc;
    0 as i32
}

// source line 1074
unsafe extern "C" fn session_state_check_init(mut inst: *mut msm_cvp_inst) -> i32 {
    mutex_lock((((&raw mut (*(inst)).lock)) as *mut mutex));
    if (((((*(inst)).state) == ((((4 as i32)) as u32)))) || ((((*(inst)).state) == ((((5 as i32)) as u32))))) {
        mutex_unlock((((&raw mut (*(inst)).lock)) as *mut mutex));
        return (0 as i32);
    }
    mutex_unlock((((&raw mut (*(inst)).lock)) as *mut mutex));
    return msm_cvp_session_create(inst);
}

// source line 1086
unsafe extern "C" fn cvp_fence_thread_start(mut inst: *mut msm_cvp_inst) -> i32 {
    let mut tnum: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut tname: [u8; 16] = core::mem::zeroed::<[u8; 16]>();
    let mut thread: *mut task_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut task_struct);
    let mut q: *mut cvp_fence_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_fence_queue);
    let mut sq: *mut cvp_session_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_session_queue);
    let mut __k: *mut task_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut task_struct);
    '__lbl_exit: {
        tnum = (0 as u32);
        i = (0 as u32);
        rc = (0 as i32);
        if (!((((*(inst)).prop).fthread_nr) != 0)) {
            return (0 as i32);
        }
        q = (((&raw mut (*(inst)).fence_cmd_queue)) as *mut cvp_fence_queue);
        mutex_lock((((&raw mut (*(q)).lock)) as *mut mutex));
        (*(q)).state = (((2 as i32)) as u32);
        mutex_unlock((((&raw mut (*(q)).lock)) as *mut mutex));
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
                if !(((i) < (((*(inst)).prop).fthread_nr))) { break '__kf_loop_1; }
                if (!(!(cvp_get_inst_validate((*(inst)).core, ((inst) as *mut core::ffi::c_void))).is_null())) {
                    rc = ((104 as i32)).wrapping_neg();
                    break '__lbl_exit;
                }
                snprintf((((&raw mut (tname))) as *mut u8), (16u64), ((b"fthread_%d\0".as_ptr()) as *const u8), { let __old = tnum; let __nv = (__old).wrapping_add(1); tnum = __nv; __old });
                thread = { let mut __k: *mut task_struct = kthread_create_on_node(Some(cvp_fence_thread), ((inst) as *mut core::ffi::c_void), ((1 as i32)).wrapping_neg(), (((&raw mut (tname))) as *mut u8));
if (!(__kforge_is_err(((__k) as *const core::ffi::c_void)))) {
    wake_up_process(__k);
}
__k };
                if (!(!(thread).is_null())) {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s create %s fail\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_fence_thread_start\0".as_ptr()) as *const u8), (((&raw mut (tname))) as *mut u8)) };
                                }
                            }
                        }
                    }
                    rc = ((10 as i32)).wrapping_neg();
                    break '__lbl_exit;
                }
            }
        }
        sq = (((&raw mut (*(inst)).session_queue_fence)) as *mut cvp_session_queue);
        spin_lock((((&raw mut (*(sq)).lock)) as *mut spinlock));
        (*(sq)).state = (((2 as i32)) as u32);
        spin_unlock((((&raw mut (*(sq)).lock)) as *mut spinlock));
    } // label: exit
    if (rc) != 0 {
        mutex_lock((((&raw mut (*(q)).lock)) as *mut mutex));
        (*(q)).state = (((3 as i32)) as u32);
        mutex_unlock((((&raw mut (*(q)).lock)) as *mut mutex));
        __wake_up((((&raw mut (*(q)).wq)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    }
    return rc;
    0 as i32
}

// source line 1134
unsafe extern "C" fn cvp_fence_thread_stop(mut inst: *mut msm_cvp_inst) -> i32 {
    let mut q: *mut cvp_fence_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_fence_queue);
    let mut sq: *mut cvp_session_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_session_queue);
    if (!((((*(inst)).prop).fthread_nr) != 0)) {
        return (0 as i32);
    }
    q = (((&raw mut (*(inst)).fence_cmd_queue)) as *mut cvp_fence_queue);
    mutex_lock((((&raw mut (*(q)).lock)) as *mut mutex));
    (*(q)).state = (((3 as i32)) as u32);
    mutex_unlock((((&raw mut (*(q)).lock)) as *mut mutex));
    sq = (((&raw mut (*(inst)).session_queue_fence)) as *mut cvp_session_queue);
    spin_lock((((&raw mut (*(sq)).lock)) as *mut spinlock));
    (*(sq)).state = (((3 as i32)) as u32);
    spin_unlock((((&raw mut (*(sq)).lock)) as *mut spinlock));
    __wake_up((((&raw mut (*(q)).wq)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    __wake_up((((&raw mut (*(sq)).wq)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 1159
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_session_start(mut inst: *mut msm_cvp_inst, mut arg: *mut eva_kmd_arg) -> i32 {
    let mut sq: *mut cvp_session_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_session_queue);
    let mut ops_tbl: *mut cvp_hfi_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_ops);
    let mut rc: i32 = 0 as i32;
    let mut old_state: u32 = 0 as u32;
    let mut ktid: u64 = 0 as u64;
    '__lbl_exit: {
        '__lbl_restore_state: {
            '__lbl_stop_thread: {
                trace_tracing_mark_write((*(get_current())).tgid, ((b"msm_cvp_session_start\0".as_ptr()) as *const u8), ((1 as i32)) != 0);
                if (((!(!(inst).is_null()))) || ((!(!((*(inst)).core).is_null())))) {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_session_start\0".as_ptr()) as *const u8)) };
                                }
                            }
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                }
                sq = (((&raw mut (*(inst)).session_queue)) as *mut cvp_session_queue);
                spin_lock((((&raw mut (*(sq)).lock)) as *mut spinlock));
                if ((*(sq)).msg_count) != 0 {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: session start failed queue not empty%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), (*(sq)).msg_count) };
                                }
                            }
                        }
                    }
                    spin_unlock((((&raw mut (*(sq)).lock)) as *mut spinlock));
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_exit;
                }
                old_state = (*(sq)).state;
                (*(sq)).state = (((2 as i32)) as u32);
                spin_unlock((((&raw mut (*(sq)).lock)) as *mut spinlock));
                ops_tbl = (*((*(inst)).core)).dev_ops;
                if ((((((*(inst)).prop).r#type) == ((((4 as i32)) as u32)))) || (((((*(inst)).prop).r#type) == ((((2 as i32)) as u32))))) {
                    spin_lock((((&raw mut (((*((*(inst)).core)).resources).pm_qos).lock)) as *mut spinlock));
                    { let __lp = ((&raw mut (((*((*(inst)).core)).resources).pm_qos).off_vote_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    spin_unlock((((&raw mut (((*((*(inst)).core)).resources).pm_qos).lock)) as *mut spinlock));
                    (if ((!(ops_tbl).is_null()) && (((*(ops_tbl)).pm_qos_update).is_some())) { (((*(ops_tbl)).pm_qos_update).unwrap_unchecked())((*(ops_tbl)).hfi_device_data) } else { (0 as i32) });
                }
                rc = cvp_fence_thread_start(inst);
                if (rc) != 0 {
                    break '__lbl_restore_state;
                }
                ktid = ((atomic64_inc_return((((&raw mut (*((*(inst)).core)).kernel_trans_id)) as *mut atomic64_t))) as u64);
                { let __old = ktid; let __nv = (__old & ((9223372036854775807 as u64))); ktid = __nv; __nv };
                rc = (if ((!(ops_tbl).is_null()) && (((*(ops_tbl)).session_start).is_some())) { (((*(ops_tbl)).session_start).unwrap_unchecked())((*(inst)).session, ktid) } else { (0 as i32) });
                if (rc) != 0 {
                    {
                        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: session start failed rc %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"msm_cvp_session_start\0".as_ptr()) as *const u8), rc) };
                                }
                            }
                        }
                    }
                    break '__lbl_stop_thread;
                }
                rc = wait_for_sess_signal_receipt(inst, (((15 as i32)) as u32));
                if (rc) != 0 {
                    {
                        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: wait for signal failed, rc %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"msm_cvp_session_start\0".as_ptr()) as *const u8), rc) };
                                }
                            }
                        }
                    }
                    break '__lbl_stop_thread;
                }
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_cvp_session_start\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: session %llx (%#x) started\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, ((b"sess\0".as_ptr()) as *mut u8), inst, (*(inst)).sess_id) };
}
 };
                trace_tracing_mark_write((*(get_current())).tgid, ((b"msm_cvp_session_start\0".as_ptr()) as *const u8), ((0 as i32)) != 0);
                return (0 as i32);
            } // label: stop_thread
            cvp_fence_thread_stop(inst);
        } // label: restore_state
        spin_lock((((&raw mut (*(sq)).lock)) as *mut spinlock));
        (*(sq)).state = old_state;
        spin_unlock((((&raw mut (*(sq)).lock)) as *mut spinlock));
    } // label: exit
    return rc;
    0 as i32
}

// source line 1239
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_session_flush_stop(mut inst: *mut msm_cvp_inst) -> i32 {
    let mut sq: *mut cvp_session_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_session_queue);
    let mut s: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    let mut ops_tbl: *mut cvp_hfi_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_ops);
    let mut ktid: u64 = 0 as u64;
    let mut rc: i32 = 0 as i32;
    '__lbl_exit: {
        '__lbl_stop_thread: {
            if (((!(!(inst).is_null()))) || ((!(!((*(inst)).core).is_null())))) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_session_flush_stop\0".as_ptr()) as *const u8)) };
                            }
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            s = cvp_get_inst_validate((*(inst)).core, ((inst) as *mut core::ffi::c_void));
            if (!(!(s).is_null())) {
                return ((104 as i32)).wrapping_neg();
            }
            sq = (((&raw mut (*(inst)).session_queue)) as *mut cvp_session_queue);
            spin_lock((((&raw mut (*(sq)).lock)) as *mut spinlock));
            if (((*(sq)).state) == ((((3 as i32)) as u32))) {
                {
                    if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Session %llx (%#x) already stopped\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), inst, (*(inst)).sess_id) };
                            }
                        }
                    }
                }
                spin_unlock((((&raw mut (*(sq)).lock)) as *mut spinlock));
                rc = (0 as i32);
                break '__lbl_exit;
            }
            spin_unlock((((&raw mut (*(sq)).lock)) as *mut spinlock));
            ops_tbl = (*((*(inst)).core)).dev_ops;
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_cvp_session_flush_stop\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: flush stop session: %pK session_id = %#x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, ((b"sess\0".as_ptr()) as *mut u8), inst, (*(inst)).sess_id) };
}
 };
            rc = cvp_session_flush_all(inst);
            if (rc) != 0 {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: cannot flush session %llx (%#x) rc %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_session_flush_stop\0".as_ptr()) as *const u8), inst, (*(inst)).sess_id, rc) };
                            }
                        }
                    }
                }
                break '__lbl_stop_thread;
            }
            ktid = ((atomic64_inc_return((((&raw mut (*((*(inst)).core)).kernel_trans_id)) as *mut atomic64_t))) as u64);
            { let __old = ktid; let __nv = (__old & ((9223372036854775807 as u64))); ktid = __nv; __nv };
            rc = (if ((!(ops_tbl).is_null()) && (((*(ops_tbl)).session_stop).is_some())) { (((*(ops_tbl)).session_stop).unwrap_unchecked())((*(inst)).session, ktid) } else { (0 as i32) });
            if (rc) != 0 {
                {
                    if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: session stop failed rc %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"msm_cvp_session_flush_stop\0".as_ptr()) as *const u8), rc) };
                            }
                        }
                    }
                }
                break '__lbl_stop_thread;
            }
            rc = wait_for_sess_signal_receipt(inst, (((16 as i32)) as u32));
            if (rc) != 0 {
                {
                    if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: wait for signal failed, rc %d and session_id = %#x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"msm_cvp_session_flush_stop\0".as_ptr()) as *const u8), rc, (*(inst)).sess_id) };
                            }
                        }
                    }
                }
                break '__lbl_stop_thread;
            }
        } // label: stop_thread
        spin_lock((((&raw mut (*(sq)).lock)) as *mut spinlock));
        if (!((rc) != 0)) {
            (*(sq)).state = (((3 as i32)) as u32);
        } else {
            (*(sq)).state = (((4 as i32)) as u32);
        }
        spin_unlock((((&raw mut (*(sq)).lock)) as *mut spinlock));
        __wake_up((((&raw mut ((*(inst)).session_queue).wq)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        cvp_fence_thread_stop(inst);
    } // label: exit
    cvp_put_inst(s);
    return rc;
    0 as i32
}

// source line 1320
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_session_stop(mut inst: *mut msm_cvp_inst, mut arg: *mut eva_kmd_arg) -> i32 {
    let mut sq: *mut cvp_session_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_session_queue);
    let mut sc: *mut eva_kmd_session_control = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_session_control);
    let mut s: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    let mut ops_tbl: *mut cvp_hfi_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_ops);
    let mut ktid: u64 = 0 as u64;
    let mut rc: i32 = 0 as i32;
    '__lbl_exit: {
        '__lbl_stop_thread: {
            sc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_session_control);
            trace_tracing_mark_write((*(get_current())).tgid, ((b"msm_cvp_session_stop\0".as_ptr()) as *const u8), ((1 as i32)) != 0);
            if (((!(!(inst).is_null()))) || ((!(!((*(inst)).core).is_null())))) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_session_stop\0".as_ptr()) as *const u8)) };
                            }
                        }
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
            if !(arg).is_null() {
                sc = (((&raw mut ((*(arg)).data).session_ctrl)) as *mut eva_kmd_session_control);
            }
            s = cvp_get_inst_validate((*(inst)).core, ((inst) as *mut core::ffi::c_void));
            if (!(!(s).is_null())) {
                return ((104 as i32)).wrapping_neg();
            }
            sq = (((&raw mut (*(inst)).session_queue)) as *mut cvp_session_queue);
            spin_lock((((&raw mut (*(sq)).lock)) as *mut spinlock));
            if (((*(sq)).state) == ((((3 as i32)) as u32))) {
                {
                    if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Session %llx (%#x) already stopped\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), inst, (*(inst)).sess_id) };
                            }
                        }
                    }
                }
                spin_unlock((((&raw mut (*(sq)).lock)) as *mut spinlock));
                rc = (0 as i32);
                break '__lbl_exit;
            }
            if (((((*(sq)).state) != ((((4 as i32)) as u32)))) && (((*(sq)).msg_count) != 0)) {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: session stop incorrect: queue not empty%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), (*(sq)).msg_count) };
                            }
                        }
                    }
                }
                if !(sc).is_null() {
                    (*((((&raw mut (*(sc)).ctrl_data)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (*(sq)).msg_count;
                }
                spin_unlock((((&raw mut (*(sq)).lock)) as *mut spinlock));
                rc = ((117 as i32)).wrapping_neg();
                break '__lbl_exit;
            }
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"msm_cvp_session_stop\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Stop session: %pK session_id = %#x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, ((b"sess\0".as_ptr()) as *mut u8), inst, (*(inst)).sess_id) };
}
 };
            spin_unlock((((&raw mut (*(sq)).lock)) as *mut spinlock));
            ops_tbl = (*((*(inst)).core)).dev_ops;
            ktid = ((atomic64_inc_return((((&raw mut (*((*(inst)).core)).kernel_trans_id)) as *mut atomic64_t))) as u64);
            { let __old = ktid; let __nv = (__old & ((9223372036854775807 as u64))); ktid = __nv; __nv };
            rc = (if ((!(ops_tbl).is_null()) && (((*(ops_tbl)).session_stop).is_some())) { (((*(ops_tbl)).session_stop).unwrap_unchecked())((*(inst)).session, ktid) } else { (0 as i32) });
            if (rc) != 0 {
                {
                    if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: session stop failed rc %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"msm_cvp_session_stop\0".as_ptr()) as *const u8), rc) };
                            }
                        }
                    }
                }
                break '__lbl_stop_thread;
            }
            rc = wait_for_sess_signal_receipt(inst, (((16 as i32)) as u32));
            if (rc) != 0 {
                {
                    if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: wait for signal failed, rc %d and session_id = %#x, retry flush_stop\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), ((b"msm_cvp_session_stop\0".as_ptr()) as *const u8), rc, (*(inst)).sess_id) };
                            }
                        }
                    }
                }
                rc = msm_cvp_session_flush_stop(inst);
                break '__lbl_exit;
            }
        } // label: stop_thread
        spin_lock((((&raw mut (*(sq)).lock)) as *mut spinlock));
        if (!((rc) != 0)) {
            (*(sq)).state = (((3 as i32)) as u32);
        } else {
            (*(sq)).state = (((4 as i32)) as u32);
        }
        spin_unlock((((&raw mut (*(sq)).lock)) as *mut spinlock));
        __wake_up((((&raw mut ((*(inst)).session_queue).wq)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        cvp_fence_thread_stop(inst);
    } // label: exit
    cvp_put_inst(s);
    trace_tracing_mark_write((*(get_current())).tgid, ((b"msm_cvp_session_stop\0".as_ptr()) as *const u8), ((0 as i32)) != 0);
    return rc;
    0 as i32
}

// source line 1408
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_session_queue_stop(mut inst: *mut msm_cvp_inst) -> i32 {
    let mut sq: *mut cvp_session_queue = (((&raw mut (*(inst)).session_queue)) as *mut cvp_session_queue);
    spin_lock((((&raw mut (*(sq)).lock)) as *mut spinlock));
    if (((*(sq)).state) == ((((3 as i32)) as u32))) {
        spin_unlock((((&raw mut (*(sq)).lock)) as *mut spinlock));
        return (0 as i32);
    }
    (*(sq)).state = (((3 as i32)) as u32);
    {
        if (((msm_cvp_debug) & ((8192 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: Stop session queue: %pK session_id = %#x\n\0".as_ptr()) as *const u8), get_debug_level_str((8192 as i32)), inst, (*(inst)).sess_id) };
                }
            }
        }
    }
    spin_unlock((((&raw mut (*(sq)).lock)) as *mut spinlock));
    __wake_up((((&raw mut ((*(inst)).session_queue).wq)) as *mut wait_queue_head), (((3 as i32)) as u32), (0 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return cvp_fence_thread_stop(inst);
}

// source line 1432
unsafe extern "C" fn msm_cvp_session_ctrl(mut inst: *mut msm_cvp_inst, mut arg: *mut eva_kmd_arg) -> i32 {
    let mut ctrl: *mut eva_kmd_session_control = (((&raw mut ((*(arg)).data).session_ctrl)) as *mut eva_kmd_session_control);
    let mut rc: i32 = (0 as i32);
    let mut ctrl_type: u32 = 0 as u32;
    trace_tracing_mark_write((*(get_current())).tgid, ((b"msm_cvp_session_ctrl\0".as_ptr()) as *const u8), ((1 as i32)) != 0);
    ctrl_type = (*(ctrl)).ctrl_type;
    if (((!(!(inst).is_null()))) && (((ctrl_type) != ((((1 as i32)) as u32))))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s invalid session\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_session_ctrl\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    match ((ctrl_type) as i128) {
        4 => '__kf_sw_1: {
            rc = msm_cvp_session_stop(inst, arg);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            rc = msm_cvp_session_start(inst, arg);
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            rc = msm_cvp_session_create(inst);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            rc = msm_cvp_session_delete(inst);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s Unsupported session ctrl%d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_session_ctrl\0".as_ptr()) as *const u8), (*(ctrl)).ctrl_type) };
                        }
                    }
                }
            }
            rc = ((22 as i32)).wrapping_neg();
        },
    }
    trace_tracing_mark_write((*(get_current())).tgid, ((b"msm_cvp_session_ctrl\0".as_ptr()) as *const u8), ((0 as i32)) != 0);
    return rc;
}

// source line 1470
unsafe extern "C" fn msm_cvp_get_sysprop(mut inst: *mut msm_cvp_inst, mut arg: *mut eva_kmd_arg) -> i32 {
    let mut props: *mut eva_kmd_sys_properties = (((&raw mut ((*(arg)).data).sys_properties)) as *mut eva_kmd_sys_properties);
    let mut ops_tbl: *mut cvp_hfi_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_ops);
    let mut hfi: *mut iris_hfi_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut iris_hfi_device);
    let mut session_prop: *mut cvp_session_prop = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_session_prop);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    if (((((!(!(inst).is_null()))) || ((!(!((*(inst)).core).is_null()))))) || ((!(!((*((*(inst)).core)).dev_ops).is_null())))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_get_sysprop\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    ops_tbl = (*((*(inst)).core)).dev_ops;
    hfi = (((*(ops_tbl)).hfi_device_data) as *mut iris_hfi_device);
    if (((*(props)).prop_num) > ((((64 as i32)) as u32))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Too many properties %d to get\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), (*(props)).prop_num) };
                    }
                }
            }
        }
        return ((7 as i32)).wrapping_neg();
    }
    session_prop = (((&raw mut (*(inst)).prop)) as *mut cvp_session_prop);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(props)).prop_num))) { break '__kf_loop_1; }
            match ((((*((((&raw mut (*(props)).prop_data)) as *mut eva_kmd_sys_property)).wrapping_offset((i) as isize))).prop_type) as i128) {
                1 => '__kf_sw_2: {
                    {
                        ((*((((&raw mut (*(props)).prop_data)) as *mut eva_kmd_sys_property)).wrapping_offset((i) as isize))).data = (*(hfi)).version;
                        break '__kf_sw_2;
                    }
                },
                7 => '__kf_sw_2: {
                    {
                        ((*((((&raw mut (*(props)).prop_data)) as *mut eva_kmd_sys_property)).wrapping_offset((i) as isize))).data = (*(session_prop)).dump_offset;
                        break '__kf_sw_2;
                    }
                },
                8 => '__kf_sw_2: {
                    {
                        ((*((((&raw mut (*(props)).prop_data)) as *mut eva_kmd_sys_property)).wrapping_offset((i) as isize))).data = (*(session_prop)).dump_size;
                        break '__kf_sw_2;
                    }
                },
                9 => '__kf_sw_2: {
                    {
                        get_dma_buf((((*(hfi)).sfr).mem_data).dma_buf);
                        rc = dma_buf_fd((((*(hfi)).sfr).mem_data).dma_buf, (524288 as i32));
                        if ((rc) < ((0 as i32))) {
                            {
                                if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                                        {
                                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Failed get dma_buf fd %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), rc) };
                                        }
                                    }
                                }
                            }
                            dma_buf_put((((*(hfi)).sfr).mem_data).dma_buf);
                            break '__kf_sw_2;
                        }
                        ((*((((&raw mut (*(props)).prop_data)) as *mut eva_kmd_sys_property)).wrapping_offset((i) as isize))).data = ((rc) as u32);
                        rc = (0 as i32);
                        break '__kf_sw_2;
                    }
                },
                10 => '__kf_sw_2: {
                    {
                        ((*((((&raw mut (*(props)).prop_data)) as *mut eva_kmd_sys_property)).wrapping_offset((i) as isize))).data = (*(inst)).session_error_code;
                        break '__kf_sw_2;
                    }
                },
                16 => '__kf_sw_2: {
                    {
                        ((*((((&raw mut (*(props)).prop_data)) as *mut eva_kmd_sys_property)).wrapping_offset((i) as isize))).data = msm_cvp_get_hw_aggregate_cycles((0 as u32));
                        break '__kf_sw_2;
                    }
                },
                17 => '__kf_sw_2: {
                    {
                        ((*((((&raw mut (*(props)).prop_data)) as *mut eva_kmd_sys_property)).wrapping_offset((i) as isize))).data = msm_cvp_get_hw_aggregate_cycles((((3 as i32)) as u32));
                        break '__kf_sw_2;
                    }
                },
                18 => '__kf_sw_2: {
                    {
                        ((*((((&raw mut (*(props)).prop_data)) as *mut eva_kmd_sys_property)).wrapping_offset((i) as isize))).data = msm_cvp_get_hw_aggregate_cycles((((2 as i32)) as u32));
                        break '__kf_sw_2;
                    }
                },
                19 => '__kf_sw_2: {
                    {
                        ((*((((&raw mut (*(props)).prop_data)) as *mut eva_kmd_sys_property)).wrapping_offset((i) as isize))).data = msm_cvp_get_hw_aggregate_cycles((((1 as i32)) as u32));
                        break '__kf_sw_2;
                    }
                },
                34 => '__kf_sw_2: {
                    {
                        ((*((((&raw mut (*(props)).prop_data)) as *mut eva_kmd_sys_property)).wrapping_offset((i) as isize))).data = msm_cvp_get_hw_aggregate_cycles((((4 as i32)) as u32));
                        break '__kf_sw_2;
                    }
                },
                37 => '__kf_sw_2: {
                    {
                        ((*((((&raw mut (*(props)).prop_data)) as *mut eva_kmd_sys_property)).wrapping_offset((i) as isize))).data = msm_cvp_get_hw_aggregate_cycles((((5 as i32)) as u32));
                        break '__kf_sw_2;
                    }
                },
                40 => '__kf_sw_2: {
                    {
                        ((*((((&raw mut (*(props)).prop_data)) as *mut eva_kmd_sys_property)).wrapping_offset((i) as isize))).data = msm_cvp_get_hw_aggregate_cycles((((6 as i32)) as u32));
                        break '__kf_sw_2;
                    }
                },
                43 => '__kf_sw_2: {
                    {
                        ((*((((&raw mut (*(props)).prop_data)) as *mut eva_kmd_sys_property)).wrapping_offset((i) as isize))).data = msm_cvp_get_hw_aggregate_cycles((((7 as i32)) as u32));
                        break '__kf_sw_2;
                    }
                },
                46 => '__kf_sw_2: {
                    {
                        ((*((((&raw mut (*(props)).prop_data)) as *mut eva_kmd_sys_property)).wrapping_offset((i) as isize))).data = msm_cvp_get_hw_aggregate_cycles((((8 as i32)) as u32));
                        break '__kf_sw_2;
                    }
                },
                _ => '__kf_sw_2: {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: unrecognized sys property %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((*((((&raw mut (*(props)).prop_data)) as *mut eva_kmd_sys_property)).wrapping_offset((i) as isize))).prop_type) };
                                }
                            }
                        }
                    }
                    rc = ((14 as i32)).wrapping_neg();
                },
            }
        }
    }
    return rc;
}

// source line 1596
unsafe extern "C" fn cvp_session_name_copy_u32(mut idx: u32, mut session_prop: *mut cvp_session_prop, mut val: *mut u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    if ((idx) > ((((252 as i32)) as u32))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Session name exceed maximum length %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), (256 as i32)) };
                    }
                }
            }
        }
        memset((((((&raw mut (*(session_prop)).session_name)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((256 as i32)) as u64));
        rc = ((7 as i32)).wrapping_neg();
    } else {
        memcpy((((((((((&raw mut (*(session_prop)).session_name)) as *mut u8)).wrapping_offset((idx) as isize))) as *mut u8)) as *mut core::ffi::c_void), ((val) as *const core::ffi::c_void), (4u64));
    }
    return rc;
}

// source line 1614
unsafe extern "C" fn msm_cvp_set_sysprop(mut inst: *mut msm_cvp_inst, mut arg: *mut eva_kmd_arg) -> i32 {
    let mut props: *mut eva_kmd_sys_properties = (((&raw mut ((*(arg)).data).sys_properties)) as *mut eva_kmd_sys_properties);
    let mut prop_array: *mut eva_kmd_sys_property = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_sys_property);
    let mut session_prop: *mut cvp_session_prop = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_session_prop);
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    if (!(!(inst).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_set_sysprop\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(props)).prop_num) > ((((64 as i32)) as u32))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Too many properties %d to set\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), (*(props)).prop_num) };
                    }
                }
            }
        }
        return ((7 as i32)).wrapping_neg();
    }
    prop_array = (((((((&raw mut (((*(arg)).data).sys_properties).prop_data)) as *mut eva_kmd_sys_property)).wrapping_offset(((0 as i32)) as isize))) as *mut eva_kmd_sys_property);
    session_prop = (((&raw mut (*(inst)).prop)) as *mut cvp_session_prop);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(props)).prop_num))) { break '__kf_loop_1; }
            match ((((*(prop_array).wrapping_offset((i) as isize))).prop_type) as i128) {
                2 => '__kf_sw_2: {
                    (*(session_prop)).r#type = ((*(prop_array).wrapping_offset((i) as isize))).data;
                    break '__kf_sw_2;
                },
                3 => '__kf_sw_2: {
                    (*(session_prop)).kernel_mask = ((*(prop_array).wrapping_offset((i) as isize))).data;
                    break '__kf_sw_2;
                },
                4 => '__kf_sw_2: {
                    (*(session_prop)).priority = ((*(prop_array).wrapping_offset((i) as isize))).data;
                    break '__kf_sw_2;
                },
                5 => '__kf_sw_2: {
                    (*(session_prop)).is_secure = ((*(prop_array).wrapping_offset((i) as isize))).data;
                    break '__kf_sw_2;
                },
                6 => '__kf_sw_2: {
                    (*(session_prop)).dsp_mask = ((*(prop_array).wrapping_offset((i) as isize))).data;
                    break '__kf_sw_2;
                },
                16 => '__kf_sw_2: {
                    (*((((&raw mut (*(session_prop)).cycles)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((*(prop_array).wrapping_offset((i) as isize))).data;
                    break '__kf_sw_2;
                },
                17 => '__kf_sw_2: {
                    (*((((&raw mut (*(session_prop)).cycles)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = ((div_by_1dot5(((*(prop_array).wrapping_offset((i) as isize))).data)) as u32);
                    break '__kf_sw_2;
                },
                18 => '__kf_sw_2: {
                    (*((((&raw mut (*(session_prop)).cycles)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = ((*(prop_array).wrapping_offset((i) as isize))).data;
                    break '__kf_sw_2;
                },
                19 => '__kf_sw_2: {
                    (*((((&raw mut (*(session_prop)).cycles)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = ((*(prop_array).wrapping_offset((i) as isize))).data;
                    break '__kf_sw_2;
                },
                34 => '__kf_sw_2: {
                    (*((((&raw mut (*(session_prop)).cycles)) as *mut u32)).wrapping_offset(((4 as i32)) as isize)) = ((*(prop_array).wrapping_offset((i) as isize))).data;
                    break '__kf_sw_2;
                },
                37 => '__kf_sw_2: {
                    (*((((&raw mut (*(session_prop)).cycles)) as *mut u32)).wrapping_offset(((5 as i32)) as isize)) = ((*(prop_array).wrapping_offset((i) as isize))).data;
                    break '__kf_sw_2;
                },
                40 => '__kf_sw_2: {
                    (*((((&raw mut (*(session_prop)).cycles)) as *mut u32)).wrapping_offset(((6 as i32)) as isize)) = ((*(prop_array).wrapping_offset((i) as isize))).data;
                    break '__kf_sw_2;
                },
                43 => '__kf_sw_2: {
                    (*((((&raw mut (*(session_prop)).cycles)) as *mut u32)).wrapping_offset(((7 as i32)) as isize)) = ((*(prop_array).wrapping_offset((i) as isize))).data;
                    break '__kf_sw_2;
                },
                46 => '__kf_sw_2: {
                    (*((((&raw mut (*(session_prop)).cycles)) as *mut u32)).wrapping_offset(((8 as i32)) as isize)) = ((*(prop_array).wrapping_offset((i) as isize))).data;
                    break '__kf_sw_2;
                },
                20 => '__kf_sw_2: {
                    (*(session_prop)).fw_cycles = ((div_by_1dot5(((*(prop_array).wrapping_offset((i) as isize))).data)) as u32);
                    break '__kf_sw_2;
                },
                21 => '__kf_sw_2: {
                    (*(session_prop)).ddr_bw = ((*(prop_array).wrapping_offset((i) as isize))).data;
                    break '__kf_sw_2;
                },
                22 => '__kf_sw_2: {
                    (*(session_prop)).ddr_cache = ((*(prop_array).wrapping_offset((i) as isize))).data;
                    break '__kf_sw_2;
                },
                23 => '__kf_sw_2: {
                    (*((((&raw mut (*(session_prop)).op_cycles)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((*(prop_array).wrapping_offset((i) as isize))).data;
                    break '__kf_sw_2;
                },
                24 => '__kf_sw_2: {
                    (*((((&raw mut (*(session_prop)).op_cycles)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = ((div_by_1dot5(((*(prop_array).wrapping_offset((i) as isize))).data)) as u32);
                    break '__kf_sw_2;
                },
                25 => '__kf_sw_2: {
                    (*((((&raw mut (*(session_prop)).op_cycles)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = ((*(prop_array).wrapping_offset((i) as isize))).data;
                    break '__kf_sw_2;
                },
                26 => '__kf_sw_2: {
                    (*((((&raw mut (*(session_prop)).op_cycles)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = ((*(prop_array).wrapping_offset((i) as isize))).data;
                    break '__kf_sw_2;
                },
                35 => '__kf_sw_2: {
                    (*((((&raw mut (*(session_prop)).op_cycles)) as *mut u32)).wrapping_offset(((4 as i32)) as isize)) = ((*(prop_array).wrapping_offset((i) as isize))).data;
                    break '__kf_sw_2;
                },
                38 => '__kf_sw_2: {
                    (*((((&raw mut (*(session_prop)).op_cycles)) as *mut u32)).wrapping_offset(((5 as i32)) as isize)) = ((*(prop_array).wrapping_offset((i) as isize))).data;
                    break '__kf_sw_2;
                },
                41 => '__kf_sw_2: {
                    (*((((&raw mut (*(session_prop)).op_cycles)) as *mut u32)).wrapping_offset(((6 as i32)) as isize)) = ((*(prop_array).wrapping_offset((i) as isize))).data;
                    break '__kf_sw_2;
                },
                44 => '__kf_sw_2: {
                    (*((((&raw mut (*(session_prop)).op_cycles)) as *mut u32)).wrapping_offset(((7 as i32)) as isize)) = ((*(prop_array).wrapping_offset((i) as isize))).data;
                    break '__kf_sw_2;
                },
                47 => '__kf_sw_2: {
                    (*((((&raw mut (*(session_prop)).op_cycles)) as *mut u32)).wrapping_offset(((8 as i32)) as isize)) = ((*(prop_array).wrapping_offset((i) as isize))).data;
                    break '__kf_sw_2;
                },
                27 => '__kf_sw_2: {
                    (*(session_prop)).fw_op_cycles = ((div_by_1dot5(((*(prop_array).wrapping_offset((i) as isize))).data)) as u32);
                    break '__kf_sw_2;
                },
                28 => '__kf_sw_2: {
                    (*(session_prop)).ddr_op_bw = ((*(prop_array).wrapping_offset((i) as isize))).data;
                    break '__kf_sw_2;
                },
                29 => '__kf_sw_2: {
                    (*(session_prop)).ddr_op_cache = ((*(prop_array).wrapping_offset((i) as isize))).data;
                    break '__kf_sw_2;
                },
                30 => '__kf_sw_2: {
                    (*((((&raw mut (*(session_prop)).fps)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = ((*(prop_array).wrapping_offset((i) as isize))).data;
                    break '__kf_sw_2;
                },
                31 => '__kf_sw_2: {
                    (*((((&raw mut (*(session_prop)).fps)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = ((*(prop_array).wrapping_offset((i) as isize))).data;
                    break '__kf_sw_2;
                },
                32 => '__kf_sw_2: {
                    (*((((&raw mut (*(session_prop)).fps)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)) = ((*(prop_array).wrapping_offset((i) as isize))).data;
                    break '__kf_sw_2;
                },
                33 => '__kf_sw_2: {
                    (*((((&raw mut (*(session_prop)).fps)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)) = ((*(prop_array).wrapping_offset((i) as isize))).data;
                    break '__kf_sw_2;
                },
                36 => '__kf_sw_2: {
                    (*((((&raw mut (*(session_prop)).fps)) as *mut u32)).wrapping_offset(((4 as i32)) as isize)) = ((*(prop_array).wrapping_offset((i) as isize))).data;
                    break '__kf_sw_2;
                },
                39 => '__kf_sw_2: {
                    (*((((&raw mut (*(session_prop)).fps)) as *mut u32)).wrapping_offset(((5 as i32)) as isize)) = ((*(prop_array).wrapping_offset((i) as isize))).data;
                    break '__kf_sw_2;
                },
                42 => '__kf_sw_2: {
                    (*((((&raw mut (*(session_prop)).fps)) as *mut u32)).wrapping_offset(((6 as i32)) as isize)) = ((*(prop_array).wrapping_offset((i) as isize))).data;
                    break '__kf_sw_2;
                },
                45 => '__kf_sw_2: {
                    (*((((&raw mut (*(session_prop)).fps)) as *mut u32)).wrapping_offset(((7 as i32)) as isize)) = ((*(prop_array).wrapping_offset((i) as isize))).data;
                    break '__kf_sw_2;
                },
                48 => '__kf_sw_2: {
                    (*((((&raw mut (*(session_prop)).fps)) as *mut u32)).wrapping_offset(((8 as i32)) as isize)) = ((*(prop_array).wrapping_offset((i) as isize))).data;
                    break '__kf_sw_2;
                },
                7 => '__kf_sw_2: {
                    (*(session_prop)).dump_offset = ((*(prop_array).wrapping_offset((i) as isize))).data;
                    break '__kf_sw_2;
                },
                8 => '__kf_sw_2: {
                    (*(session_prop)).dump_size = ((*(prop_array).wrapping_offset((i) as isize))).data;
                    break '__kf_sw_2;
                },
                49 => '__kf_sw_2: {
                    {
                        let mut idx: u32 = ((((i).wrapping_mul((4 as i32)))) as u32);
                        rc = cvp_session_name_copy_u32(idx, session_prop, (((&raw mut ((*(prop_array).wrapping_offset((i) as isize))).data)) as *mut u32));
                        break '__kf_sw_2;
                    }
                },
                _ => '__kf_sw_2: {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: unrecognized sys property to set %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((*(prop_array).wrapping_offset((i) as isize))).prop_type) };
                                }
                            }
                        }
                    }
                    rc = ((14 as i32)).wrapping_neg();
                },
            }
        }
    }
    return rc;
}

// source line 1781
unsafe extern "C" fn cvp_drain_fence_sched_list(mut inst: *mut msm_cvp_inst) -> i32 {
    let mut wait_time: u64 = 0 as u64;
    let mut q: *mut cvp_fence_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_fence_queue);
    let mut f: *mut cvp_fence_command = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_fence_command);
    let mut rc: i32 = 0 as i32;
    let mut count: i32 = 0 as i32;
    let mut max_count: i32 = 0 as i32;
    let mut ktid: u64 = 0 as u64;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                rc = (0 as i32);
                count = (0 as i32);
                max_count = (0 as i32);
                q = (((&raw mut (*(inst)).fence_cmd_queue)) as *mut cvp_fence_queue);
                if (!(!(q).is_null())) {
                    return ((22 as i32)).wrapping_neg();
                }
                if (list_empty((((((&raw mut (*(q)).sched_list)) as *mut list_head)) as *const list_head))) != 0 {
                    return rc;
                }
                mutex_lock((((&raw mut (*(q)).lock)) as *mut mutex));
                {
                    f = { {
}
((((((((*((((&raw mut (*(q)).sched_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_fence_command) };
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cvp_fence_command = { {
}
(((((((((*(f)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_fence_command) }; f = __v; __v }; }
                        if !((!((list_is_head((((((&raw mut (*(f)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(q)).sched_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                        ktid = ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*((*(f)).pkt)).client_data)) as *mut cvp_hfi_client)).kdata)) as *const u64)) & ((9223372036854775807 as u64)));
                        {
                            if (((msm_cvp_debug) & ((128 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s: frame %llu %llu is in sched_list\n\0".as_ptr()) as *const u8), get_debug_level_str((128 as i32)), ((b"cvp_drain_fence_sched_list\0".as_ptr()) as *const u8), ktid, (*(f)).frame_id) };
                                    }
                                }
                            }
                        }
                        { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __nv };
                    }
                }
                mutex_unlock((((&raw mut (*(q)).lock)) as *mut mutex));
                wait_time = ((((count).wrapping_mul((1000 as i32)))) as u64);
                { let __old = wait_time; let __nv = __old.wrapping_mul(((((*((*(inst)).core)).resources).msm_cvp_hw_rsp_timeout) as u64)); wait_time = __nv; __nv };
                {
                    if (((msm_cvp_debug) & ((128 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016msm_cvp: %4s: %s: wait %d us for %d fence command\n\0".as_ptr()) as *const u8), get_debug_level_str((128 as i32)), ((b"cvp_drain_fence_sched_list\0".as_ptr()) as *const u8), wait_time, count) };
                            }
                        }
                    }
                }
                count = (0 as i32);
                max_count = (({ let __a: u64 = wait_time; let __b: u64 = (((100 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as i32);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: retry
            1 => {
                mutex_lock((((&raw mut (*(q)).lock)) as *mut mutex));
                if (list_empty((((((&raw mut (*(q)).sched_list)) as *mut list_head)) as *const list_head))) != 0 {
                    mutex_unlock((((&raw mut (*(q)).lock)) as *mut mutex));
                    return rc;
                }
                mutex_unlock((((&raw mut (*(q)).lock)) as *mut mutex));
                usleep_range((((100 as i32)) as u64), (((200 as i32)) as u64));
                { let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __nv };
                if ((count) < (max_count)) {
                    __kforge_lbl = 1; continue '__kforge_sm;
                } else {
                    rc = ((110 as i32)).wrapping_neg();
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: timed out!\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_drain_fence_sched_list\0".as_ptr()) as *const u8)) };
                                }
                            }
                        }
                    }
                }
                return rc;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 1835
unsafe extern "C" fn cvp_clean_fence_queue(mut inst: *mut msm_cvp_inst, mut synx_state: i32) {
    let mut q: *mut cvp_fence_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_fence_queue);
    let mut f: *mut cvp_fence_command = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_fence_command);
    let mut d: *mut cvp_fence_command = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_fence_command);
    let mut ktid: u64 = 0 as u64;
    '__lbl_check_sched: {
        q = (((&raw mut (*(inst)).fence_cmd_queue)) as *mut cvp_fence_queue);
        if (!(!(q).is_null())) {
            return;
        }
        mutex_lock((((&raw mut (*(q)).lock)) as *mut mutex));
        (*(q)).mode = (((1 as i32)) as u32);
        if (list_empty((((((&raw mut (*(q)).wait_list)) as *mut list_head)) as *const list_head))) != 0 {
            break '__lbl_check_sched;
        }
        {
            { { let __v: *mut cvp_fence_command = { {
}
((((((((*((((&raw mut (*(q)).wait_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_fence_command) }; f = __v; __v }; { let __v: *mut cvp_fence_command = { {
}
(((((((((*(f)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_fence_command) }; d = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut cvp_fence_command = d; f = __v; __v }; { let __v: *mut cvp_fence_command = { {
}
(((((((((*(d)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_fence_command) }; d = __v; __v } }; }
                if !((!((list_is_head((((((&raw mut (*(f)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(q)).wait_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                ktid = ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*((*(f)).pkt)).client_data)) as *mut cvp_hfi_client)).kdata)) as *const u64)) & ((9223372036854775807 as u64)));
                {
                    if (((msm_cvp_debug) & ((128 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016msm_cvp: %4s: %s: (%#x) flush frame %llu %llu wait_list\n\0".as_ptr()) as *const u8), get_debug_level_str((128 as i32)), ((b"cvp_clean_fence_queue\0".as_ptr()) as *const u8), (*(inst)).sess_id, ktid, (*(f)).frame_id) };
                            }
                        }
                    }
                }
                list_del_init((((&raw mut (*(f)).list)) as *mut list_head));
                msm_cvp_unmap_frame(inst, core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*((*(f)).pkt)).client_data)) as *mut cvp_hfi_client)).kdata)) as *const u64));
                (((*((*((*(inst)).core)).synx_ftbl)).cvp_cancel_synx).unwrap_unchecked())(inst, (((2 as i32)) as u32), f, synx_state);
                (((*((*((*(inst)).core)).synx_ftbl)).cvp_release_synx).unwrap_unchecked())(inst, f);
                cvp_free_fence_data(f);
            }
        }
    } // label: check_sched
    if (list_empty((((((&raw mut (*(q)).sched_list)) as *mut list_head)) as *const list_head))) != 0 {
        mutex_unlock((((&raw mut (*(q)).lock)) as *mut mutex));
        return;
    }
    {
        f = { {
}
((((((((*((((&raw mut (*(q)).sched_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_fence_command) };
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut cvp_fence_command = { {
}
(((((((((*(f)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_fence_command) }; f = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(f)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(q)).sched_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
            ktid = ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*((*(f)).pkt)).client_data)) as *mut cvp_hfi_client)).kdata)) as *const u64)) & ((9223372036854775807 as u64)));
            {
                if (((msm_cvp_debug) & ((128 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: %s: (%#x)flush frame %llu %llu sched_list\n\0".as_ptr()) as *const u8), get_debug_level_str((128 as i32)), ((b"cvp_clean_fence_queue\0".as_ptr()) as *const u8), (*(inst)).sess_id, ktid, (*(f)).frame_id) };
                        }
                    }
                }
            }
            (((*((*((*(inst)).core)).synx_ftbl)).cvp_cancel_synx).unwrap_unchecked())(inst, (((1 as i32)) as u32), f, synx_state);
        }
    }
    mutex_unlock((((&raw mut (*(q)).lock)) as *mut mutex));
}

// source line 1884
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_clean_session_queues(mut inst: *mut msm_cvp_inst) -> i32 {
    let mut q: *mut cvp_fence_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_fence_queue);
    let mut count: u32 = 0 as u32;
    let mut max_retries: u32 = 0 as u32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                count = (0 as u32);
                max_retries = (((100 as i32)) as u32);
                q = (((&raw mut (*(inst)).fence_cmd_queue)) as *mut cvp_fence_queue);
                mutex_lock((((&raw mut (*(q)).lock)) as *mut mutex));
                if (((((*(q)).state) == ((((2 as i32)) as u32)))) || ((((*(q)).state) == ((((1 as i32)) as u32))))) {
                    mutex_unlock((((&raw mut (*(q)).lock)) as *mut mutex));
                    cvp_clean_fence_queue(inst, (4 as i32));
                } else {
                    {
                        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Incorrect fence cmd queue state %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), (*(q)).state) };
                                }
                            }
                        }
                    }
                    mutex_unlock((((&raw mut (*(q)).lock)) as *mut mutex));
                }
                cvp_fence_thread_stop(inst);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: retry
            1 => {
                mutex_lock((((&raw mut (*(q)).lock)) as *mut mutex));
                if (list_empty((((((&raw mut (*(q)).sched_list)) as *mut list_head)) as *const list_head))) != 0 {
                    mutex_unlock((((&raw mut (*(q)).lock)) as *mut mutex));
                    return (0 as i32);
                }
                mutex_unlock((((&raw mut (*(q)).lock)) as *mut mutex));
                usleep_range((((500 as i32)) as u64), (((1000 as i32)) as u64));
                if (({ let __old = count; let __nv = (__old).wrapping_add(1); count = __nv; __nv }) > (max_retries)) {
                    return ((16 as i32)).wrapping_neg();
                }
                __kforge_lbl = 1; continue '__kforge_sm;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 1917
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_session_flush_all(mut inst: *mut msm_cvp_inst) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut s: *mut msm_cvp_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_cvp_inst);
    let mut q: *mut cvp_fence_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_fence_queue);
    let mut ops_tbl: *mut cvp_hfi_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hfi_ops);
    let mut ktid: u64 = 0 as u64;
    '__lbl_exit: {
        rc = (0 as i32);
        trace_tracing_mark_write((*(get_current())).tgid, ((b"cvp_session_flush_all\0".as_ptr()) as *const u8), ((1 as i32)) != 0);
        if (((!(!(inst).is_null()))) || ((!(!((*(inst)).core).is_null())))) {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_session_flush_all\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        s = cvp_get_inst_validate((*(inst)).core, ((inst) as *mut core::ffi::c_void));
        if (!(!(s).is_null())) {
            return ((104 as i32)).wrapping_neg();
        }
        {
            if (((msm_cvp_debug) & ((8192 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: session %llx (%#x)flush all starts\n\0".as_ptr()) as *const u8), get_debug_level_str((8192 as i32)), inst, (*(inst)).sess_id) };
                    }
                }
            }
        }
        q = (((&raw mut (*(inst)).fence_cmd_queue)) as *mut cvp_fence_queue);
        ops_tbl = (*((*(inst)).core)).dev_ops;
        cvp_clean_fence_queue(inst, (4 as i32));
        {
            if (((msm_cvp_debug) & ((8192 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s: (%#x) send flush to fw\n\0".as_ptr()) as *const u8), get_debug_level_str((8192 as i32)), ((b"cvp_session_flush_all\0".as_ptr()) as *const u8), (*(inst)).sess_id) };
                    }
                }
            }
        }
        ktid = ((atomic64_inc_return((((&raw mut (*((*(inst)).core)).kernel_trans_id)) as *mut atomic64_t))) as u64);
        { let __old = ktid; let __nv = (__old & ((9223372036854775807 as u64))); ktid = __nv; __nv };
        rc = (if ((!(ops_tbl).is_null()) && (((*(ops_tbl)).session_flush).is_some())) { (((*(ops_tbl)).session_flush).unwrap_unchecked())((*(inst)).session, ktid) } else { (0 as i32) });
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: continue flush without fw. rc %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_session_flush_all\0".as_ptr()) as *const u8), rc) };
                        }
                    }
                }
            }
            break '__lbl_exit;
        }
        rc = wait_for_sess_signal_receipt(inst, (((18 as i32)) as u32));
        if (rc) != 0 {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: wait for signal failed, rc %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_session_flush_all\0".as_ptr()) as *const u8), rc) };
                    }
                }
            }
        } else {
            if (((msm_cvp_debug) & ((8192 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s: (%#x) received flush from fw\n\0".as_ptr()) as *const u8), get_debug_level_str((8192 as i32)), ((b"cvp_session_flush_all\0".as_ptr()) as *const u8), (*(inst)).sess_id) };
                    }
                }
            }
        }
    } // label: exit
    if (!((rc) != 0)) {
        rc = cvp_drain_fence_sched_list(inst);
        mutex_lock((((&raw mut (*(q)).lock)) as *mut mutex));
        (*(q)).mode = (0 as u32);
        mutex_unlock((((&raw mut (*(q)).lock)) as *mut mutex));
    }
    cvp_put_inst(s);
    trace_tracing_mark_write((*(get_current())).tgid, ((b"cvp_session_flush_all\0".as_ptr()) as *const u8), ((0 as i32)) != 0);
    return rc;
    0 as i32
}

// source line 1978
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_handle_syscall(mut inst: *mut msm_cvp_inst, mut arg: *mut eva_kmd_arg) -> i32 {
    let mut rc: i32 = (0 as i32);
    trace_tracing_mark_write((*(get_current())).tgid, ((b"msm_cvp_handle_syscall\0".as_ptr()) as *const u8), ((1 as i32)) != 0);
    if (((!(!(inst).is_null()))) || ((!(!(arg).is_null())))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid args\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_handle_syscall\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        if (((msm_cvp_debug) & ((16384 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s: arg->type = %x\0".as_ptr()) as *const u8), get_debug_level_str((16384 as i32)), ((b"msm_cvp_handle_syscall\0".as_ptr()) as *const u8), (*(arg)).r#type) };
                }
            }
        }
    }
    if (((((((*(arg)).r#type) != ((((268439620 as i32)) as u32)))) && ((((*(arg)).r#type) != ((((268439618 as i32)) as u32)))))) && ((((*(arg)).r#type) != ((((268439619 as i32)) as u32))))) {
        rc = session_state_check_init(inst);
        if (rc) != 0 {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Incorrect session state %d for command %#x\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), (*(inst)).state, (*(arg)).r#type) };
                        }
                    }
                }
            }
            return rc;
        }
    }
    match (((*(arg)).r#type) as i128) {
        268439553 => '__kf_sw_1: {
            {
                let mut session: *mut eva_kmd_session_info = (((&raw mut ((*(arg)).data).session)) as *mut eva_kmd_session_info);
                rc = msm_cvp_get_session_info(inst, (((&raw mut (*(session)).session_id)) as *mut u32));
                break '__kf_sw_1;
            }
        },
        268439569 => '__kf_sw_1: {
            {
                rc = msm_cvp_update_power(inst);
                break '__kf_sw_1;
            }
        },
        268439555 => '__kf_sw_1: {
            {
                let mut buf: *mut eva_kmd_buffer = (((&raw mut ((*(arg)).data).regbuf)) as *mut eva_kmd_buffer);
                rc = msm_cvp_register_buffer(inst, buf);
                break '__kf_sw_1;
            }
        },
        268439556 => '__kf_sw_1: {
            {
                let mut buf: *mut eva_kmd_buffer = (((&raw mut ((*(arg)).data).unregbuf)) as *mut eva_kmd_buffer);
                rc = msm_cvp_unregister_buffer(inst, buf);
                break '__kf_sw_1;
            }
        },
        268439617 => '__kf_sw_1: {
            {
                let mut out_pkt: *mut eva_kmd_hfi_packet = (((&raw mut ((*(arg)).data).hfi_pkt)) as *mut eva_kmd_hfi_packet);
                rc = msm_cvp_session_receive_hfi(inst, out_pkt);
                break '__kf_sw_1;
            }
        },
        268439616 => '__kf_sw_1: {
            {
                let mut in_pkt: *mut eva_kmd_hfi_packet = (((&raw mut ((*(arg)).data).hfi_pkt)) as *mut eva_kmd_hfi_packet);
                rc = msm_cvp_session_process_hfi(inst, in_pkt, (*(arg)).buf_offset, (*(arg)).buf_num);
                break '__kf_sw_1;
            }
        },
        268439621 => '__kf_sw_1: {
            {
                rc = msm_cvp_session_process_hfi_fence(inst, arg);
                break '__kf_sw_1;
            }
        },
        268439620 => '__kf_sw_1: {
            rc = msm_cvp_session_ctrl(inst, arg);
            break '__kf_sw_1;
        },
        268439619 => '__kf_sw_1: {
            rc = msm_cvp_get_sysprop(inst, arg);
            break '__kf_sw_1;
        },
        268439618 => '__kf_sw_1: {
            rc = msm_cvp_set_sysprop(inst, arg);
            break '__kf_sw_1;
        },
        268439622 => '__kf_sw_1: {
            rc = cvp_session_flush_all(inst);
            break '__kf_sw_1;
        },
        268439623 => '__kf_sw_1: {
            {
                if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: EVA_KMD_FLUSH_FRAME IOCTL deprecated\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32))) };
                        }
                    }
                }
            }
            rc = (0 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                if (((msm_cvp_debug) & ((16384 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: %s: unknown arg type %#x\n\0".as_ptr()) as *const u8), get_debug_level_str((16384 as i32)), ((b"msm_cvp_handle_syscall\0".as_ptr()) as *const u8), (*(arg)).r#type) };
                        }
                    }
                }
            }
            rc = ((524 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
    }
    trace_tracing_mark_write((*(get_current())).tgid, ((b"msm_cvp_handle_syscall\0".as_ptr()) as *const u8), ((0 as i32)) != 0);
    return rc;
}

// source line 2080
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_session_deinit(mut inst: *mut msm_cvp_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut session: *mut cvp_hal_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_hal_session);
    if (((!(!(inst).is_null()))) || ((!(!((*(inst)).core).is_null())))) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_session_deinit\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        if (((msm_cvp_debug) & ((8192 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s: inst %pK (%#x)\n\0".as_ptr()) as *const u8), get_debug_level_str((8192 as i32)), ((b"msm_cvp_session_deinit\0".as_ptr()) as *const u8), inst, (*(inst)).sess_id) };
                }
            }
        }
    }
    session = ((get_sessObj_from_idr(inst)) as *mut cvp_hal_session);
    if (((!(!(session).is_null()))) || (((session) != ((((*(inst)).session) as *mut cvp_hal_session))))) {
        return rc;
    }
    rc = msm_cvp_comm_try_state(inst, (7 as i32));
    if (rc) != 0 {
        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: close failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_session_deinit\0".as_ptr()) as *const u8)) };
                }
            }
        }
    }
    rc = msm_cvp_session_deinit_buffers(inst);
    return rc;
}

// source line 2104
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_cvp_session_init(mut inst: *mut msm_cvp_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(inst).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: invalid params\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"msm_cvp_session_init\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        if (((msm_cvp_debug) & ((8192 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s: inst %pK (%#x)\n\0".as_ptr()) as *const u8), get_debug_level_str((8192 as i32)), ((b"msm_cvp_session_init\0".as_ptr()) as *const u8), inst, (*(inst)).sess_id) };
                }
            }
        }
    }
    ((*(inst)).clk_data).min_freq = (((1000 as i32)) as u64);
    ((*(inst)).clk_data).ddr_bw = (((1000 as i32)) as u32);
    ((*(inst)).clk_data).sys_cache_bw = (((1000 as i32)) as u32);
    ((*(inst)).prop).r#type = (((1 as i32)) as u32);
    ((*(inst)).prop).kernel_mask = (4294967295 as u32);
    ((*(inst)).prop).priority = (0 as u32);
    ((*(inst)).prop).is_secure = (0 as u32);
    ((*(inst)).prop).dsp_mask = (0 as u32);
    ((*(inst)).prop).fthread_nr = (((3 as i32)) as u32);
    return rc;
}

