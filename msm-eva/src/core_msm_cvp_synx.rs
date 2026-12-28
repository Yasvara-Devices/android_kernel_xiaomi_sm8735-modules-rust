// ===========================================================================
// LAYER 1: Module Core Logic — msm_cvp_synx
// Source: qcom/opensource/eva-kernel/msm/eva/msm_cvp_synx.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_eva_t17_trace_tracing_eva_frame_from_sw"]
    fn trace_tracing_eva_frame_from_sw(aon_cycles: u64, name: *const u8, session_id: u32, stream_id: u32, packet_id: u32, transaction_id: u32, ktid: u64);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut cvp_synx: msm_cvp_synx_ops = unsafe { { let mut __init: msm_cvp_synx_ops = core::mem::zeroed();
__init.cvp_sess_init_synx = Some(cvp_sess_init_synx_v2);
__init.cvp_sess_deinit_synx = Some(cvp_sess_deinit_synx_v2);
__init.cvp_release_synx = Some(cvp_release_synx_v2);
__init.cvp_import_synx = Some(cvp_import_synx_v2);
__init.cvp_synx_ops = Some(cvp_synx_ops_v2);
__init.cvp_cancel_synx = Some(cvp_cancel_synx_v2);
__init.cvp_dump_fence_queue = Some(cvp_dump_fence_queue_v2);
__init } };
}
use __globals::cvp_synx;

// source line 16
unsafe extern "C" fn cvp_sess_init_synx_v2(mut inst: *mut msm_cvp_inst) -> i32 {
    let mut params: synx_initialization_params = { let mut __init: synx_initialization_params = core::mem::zeroed();
__init.name = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
__init };
    (params).name = ((b"cvp-kernel-client\0".as_ptr()) as *const u8);
    (params).id = (((8 as i32)) as u32);
    (*(inst)).synx_session_id = synx_initialize((((&raw mut (params))) as *mut synx_initialization_params));
    if IS_ERR_OR_NULL((((((&raw mut (*(inst)).synx_session_id)) as *mut *mut synx_session)) as *const core::ffi::c_void)) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s synx_initialize failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_sess_init_synx_v2\0".as_ptr()) as *const u8)) };
                    }
                }
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 32
unsafe extern "C" fn cvp_sess_deinit_synx_v2(mut inst: *mut msm_cvp_inst) -> i32 {
    if (!(!(inst).is_null())) {
        {
            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                if ((msm_cvp_debug_out) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: Used invalid sess in deinit_synx\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32))) };
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    synx_uninitialize((*(inst)).synx_session_id);
    return (0 as i32);
}

// source line 42
unsafe extern "C" fn cvp_dump_fence_queue_v2(mut inst: *mut msm_cvp_inst) {
    let mut q: *mut cvp_fence_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_fence_queue);
    let mut f: *mut cvp_fence_command = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cvp_fence_command);
    let mut ssid: *mut synx_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_session);
    let mut i: i32 = 0 as i32;
    q = (((&raw mut (*(inst)).fence_cmd_queue)) as *mut cvp_fence_queue);
    ssid = (*(inst)).synx_session_id;
    mutex_lock((((&raw mut (*(q)).lock)) as *mut mutex));
    {
        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: inst %x fence q mode %d, ssid %pK\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), (*(inst)).sess_id, (*(q)).mode, ssid) };
                }
            }
        }
    }
    {
        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: fence cmdq wait list:\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32))) };
                }
            }
        }
    }
    {
        f = { {
}
((((((((*((((&raw mut (*(q)).wait_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_fence_command) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cvp_fence_command = { {
}
(((((((((*(f)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_fence_command) }; f = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(f)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(q)).wait_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            {
                if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: frame pkt type 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), core::ptr::read_unaligned(((&raw mut (*((*(f)).pkt)).packet_type)) as *const u32)) };
                        }
                    }
                }
            }
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(f)).output_index))) { break '__kf_loop_2; }
                    if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: idx %d client hdl %d, state %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), i, (*((((&raw mut (*(f)).synx)) as *mut u32)).wrapping_offset((i) as isize)), synx_get_status(ssid, (*((((&raw mut (*(f)).synx)) as *mut u32)).wrapping_offset((i) as isize)))) };
                            }
                        }
                    }
                }
            }
        }
    }
    {
        if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: fence cmdq schedule list:\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32))) };
                }
            }
        }
    }
    {
        f = { {
}
((((((((*((((&raw mut (*(q)).sched_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_fence_command) };
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __v: *mut cvp_fence_command = { {
}
(((((((((*(f)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cvp_fence_command) }; f = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(f)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(q)).sched_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
            {
                if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: frame pkt type 0x%x\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), core::ptr::read_unaligned(((&raw mut (*((*(f)).pkt)).packet_type)) as *const u32)) };
                        }
                    }
                }
            }
            {
                i = (0 as i32);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(f)).output_index))) { break '__kf_loop_4; }
                    if (((msm_cvp_debug) & ((2 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: idx %d client hdl %d, state %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((2 as i32)), i, (*((((&raw mut (*(f)).synx)) as *mut u32)).wrapping_offset((i) as isize)), synx_get_status(ssid, (*((((&raw mut (*(f)).synx)) as *mut u32)).wrapping_offset((i) as isize)))) };
                            }
                        }
                    }
                }
            }
        }
    }
    mutex_unlock((((&raw mut (*(q)).lock)) as *mut mutex));
}

// source line 77
unsafe extern "C" fn cvp_import_synx_v2(mut inst: *mut msm_cvp_inst, mut fc: *mut cvp_fence_command, mut fence: *mut u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut rr: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut fs: *mut eva_kmd_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut eva_kmd_fence);
    let mut params: synx_import_params = { let mut __init: synx_import_params = core::mem::zeroed();
__init.r#type = (0 as u32);
__init };
    let mut h_synx: u32 = 0 as u32;
    let mut ssid: *mut synx_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_session);
    fs = ((fence) as *mut eva_kmd_fence);
    ssid = (*(inst)).synx_session_id;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((((i) as u32)) < ((*(fc)).num_fences))) { break '__kf_loop_1; }
            h_synx = ((*(fs).wrapping_offset((i) as isize))).h_synx;
            if (h_synx) != 0 {
                (params).r#type = (((1 as i32)) as u32);
                ((params).indv).fence = (((((&raw mut (h_synx))) as *mut u32)) as *mut core::ffi::c_void);
                ((params).indv).flags = (((5 as i32)) as u32);
                ((params).indv).new_h_synx = (((((((&raw mut (*(fc)).synx)) as *mut u32)).wrapping_offset((i) as isize))) as *mut u32);
                rc = synx_import(ssid, (((&raw mut (params))) as *mut synx_import_params));
                if (rc) != 0 {
                    {
                        if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: %u synx_import failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_import_synx_v2\0".as_ptr()) as *const u8), h_synx) };
                                }
                            }
                        }
                    }
                    rr = rc;
                }
            }
        }
    }
    return rr;
}

// source line 114
unsafe extern "C" fn cvp_release_synx_v2(mut inst: *mut msm_cvp_inst, mut fc: *mut cvp_fence_command) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut h_synx: u32 = 0 as u32;
    let mut ssid: *mut synx_session = (*(inst)).synx_session_id;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((((i) as u32)) < ((*(fc)).num_fences))) { break '__kf_loop_1; }
            h_synx = (*((((&raw mut (*(fc)).synx)) as *mut u32)).wrapping_offset((i) as isize));
            if (h_synx) != 0 {
                rc = synx_release(ssid, h_synx);
                if (rc) != 0 {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: synx_release %d, %d failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_release_synx_v2\0".as_ptr()) as *const u8), h_synx, i) };
                            }
                        }
                    }
                }
            }
        }
    }
    return rc;
}

// source line 136
unsafe extern "C" fn cvp_cancel_synx_impl(mut inst: *mut msm_cvp_inst, mut r#type: u32, mut fc: *mut cvp_fence_command, mut synx_state: i32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut h_synx: u32 = 0 as u32;
    let mut ssid: *mut synx_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_session);
    let mut start: i32 = (0 as i32);
    let mut end: i32 = (0 as i32);
    ssid = (*(inst)).synx_session_id;
    if ((r#type) == ((((1 as i32)) as u32))) {
        start = (0 as i32);
        end = (((*(fc)).output_index) as i32);
    } else {
        if ((r#type) == ((((2 as i32)) as u32))) {
            start = (((*(fc)).output_index) as i32);
            end = (((*(fc)).num_fences) as i32);
        } else {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s Incorrect synx type\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_cancel_synx_impl\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
    }
    {
        i = start;
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((i) < (end))) { break '__kf_loop_1; }
            h_synx = (*((((&raw mut (*(fc)).synx)) as *mut u32)).wrapping_offset((i) as isize));
            if (h_synx) != 0 {
                rc = synx_signal(ssid, h_synx, ((synx_state) as u32));
                {
                    if (((msm_cvp_debug) & ((128 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016msm_cvp: %4s: Cancel synx %d session %llx\n\0".as_ptr()) as *const u8), get_debug_level_str((128 as i32)), h_synx, inst) };
                            }
                        }
                    }
                }
                if (rc) != 0 {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: synx_signal %d %d %d failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_cancel_synx_impl\0".as_ptr()) as *const u8), h_synx, i, synx_state) };
                            }
                        }
                    }
                }
            }
        }
    }
    return rc;
}

// source line 178
unsafe extern "C" fn cvp_cancel_synx_v2(mut inst: *mut msm_cvp_inst, mut r#type: u32, mut fc: *mut cvp_fence_command, mut synx_state: i32) -> i32 {
    return cvp_cancel_synx_impl(inst, r#type, fc, synx_state);
}

// source line 184
unsafe extern "C" fn cvp_wait_synx(mut ssid: *mut synx_session, mut synx: *mut u32, mut num_synx: u32, mut synx_state: *mut u32, mut fc: *mut cvp_fence_command) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut rc: i32 = (0 as i32);
    let mut timeout_ms: u64 = (((2000 as i32)) as u64);
    let mut h_synx: u32 = 0 as u32;
    '__kf_loop_1: while ((((i) as u32)) < (num_synx)) {
        h_synx = (*(synx).wrapping_offset((i) as isize));
        if (h_synx) != 0 {
            rc = synx_wait(ssid, h_synx, timeout_ms);
            if (rc) != 0 {
                (*(synx_state)) = ((synx_get_status(ssid, h_synx)) as u32);
                if (((*(synx_state))) == ((((2 as i32)) as u32))) {
                    {
                        if (((msm_cvp_debug) & ((128 as i32)))) != 0 {
                            if ((msm_cvp_debug_out) == ((0 as i32))) {
                                {
                                    { {
}
_printk(((b"\x016msm_cvp: %4s: %s: SYNX SIGNAl STATE SUCCESS \n\0".as_ptr()) as *const u8), get_debug_level_str((128 as i32)), ((b"cvp_wait_synx\0".as_ptr()) as *const u8)) };
                                }
                            }
                        }
                    }
                    { if ((((((((msm_cvp_debug) & ((65536 as i32)))) == ((65536 as i32)))) && (((core::ptr::read_unaligned(((&raw mut (*((*(fc)).pkt)).packet_type)) as *const u32)) > ((((67178496 as i32)) as u32)))))) && (((((core::ptr::read_unaligned(((&raw mut (*((*(fc)).pkt)).size)) as *const u32)) as u64)) >= ((44u64))))) {
    let mut aon_cycles: u64 = (0 as u64);
    let mut sess_id: u32 = (0 as u32);
    let mut pkt_id: u32 = (0 as u32);
    let mut stream_id: u32 = (0 as u32);
    let mut t_id: u32 = (0 as u32);
    let mut ktid: u64 = (0 as u64);
    sess_id = core::ptr::read_unaligned(((&raw mut (*((*(fc)).pkt)).session_id)) as *const u32);
    pkt_id = core::ptr::read_unaligned(((&raw mut (*((*(fc)).pkt)).packet_type)) as *const u32);
    stream_id = core::ptr::read_unaligned(((&raw mut (*((*(fc)).pkt)).stream_idx)) as *const u32);
    t_id = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*((*(fc)).pkt)).client_data)) as *mut cvp_hfi_client)).transaction_id)) as *const u32);
    aon_cycles = get_aon_time();
    ktid = ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*((*(fc)).pkt)).client_data)) as *mut cvp_hfi_client)).kdata)) as *const u64)) & ((9223372036854775807 as u64)));
    trace_tracing_eva_frame_from_sw(aon_cycles, ((b"EVA_KMD_SYNX_WAIT_SUCCESS\0".as_ptr()) as *const u8), sess_id, stream_id, pkt_id, t_id, ktid);
    {
        if (((msm_cvp_debug) & ((4 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: tracing_eva_frame_from_sw: AON_TIMESTAMP: %llu %s session_id = 0x%x stream_id = 0x%x packet_id = 0x%x transaction_id = 0x%x ktid = 0x%x\n\0".as_ptr()) as *const u8), get_debug_level_str((4 as i32)), aon_cycles, ((b"EVA_KMD_SYNX_WAIT_SUCCESS\0".as_ptr()) as *mut u8), sess_id, stream_id, pkt_id, t_id, ktid) };
                }
            }
        }
    }
}
 };
                    rc = (0 as i32);
                    { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                    continue '__kf_loop_1;
                } else {
                    if (((*(synx_state))) == ((((4 as i32)) as u32))) {
                        {
                            if (((msm_cvp_debug) & ((128 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016msm_cvp: %4s: %s: synx_wait %d cancel %d state %d\n\0".as_ptr()) as *const u8), get_debug_level_str((128 as i32)), (((&raw mut (*(get_current())).comm)) as *mut u8), i, rc, (*(synx_state))) };
                                    }
                                }
                            }
                        }
                    } else {
                        {
                            if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                                if ((msm_cvp_debug_out) == ((0 as i32))) {
                                    {
                                        { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: synx_wait %d failed %d state %d\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), (((&raw mut (*(get_current())).comm)) as *mut u8), i, rc, (*(synx_state))) };
                                    }
                                }
                            }
                        }
                        (*(synx_state)) = (((4 as i32)) as u32);
                    }
                }
                return rc;
            } else {
                rc = (0 as i32);
            }
            {
                if (((msm_cvp_debug) & ((128 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: Wait synx %u returned succes\n\0".as_ptr()) as *const u8), get_debug_level_str((128 as i32)), h_synx) };
                        }
                    }
                }
            }
        }
        { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv };
    }
    return rc;
}

// source line 233
unsafe extern "C" fn cvp_signal_synx(mut ssid: *mut synx_session, mut synx: *mut u32, mut num_synx: u32, mut synx_state: u32, mut fc: *mut cvp_fence_command) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut rc: i32 = (0 as i32);
    let mut h_synx: u32 = 0 as u32;
    '__kf_loop_1: while ((((i) as u32)) < (num_synx)) {
        h_synx = (*(synx).wrapping_offset((i) as isize));
        if (h_synx) != 0 {
            rc = synx_signal(ssid, h_synx, synx_state);
            if (rc) != 0 {
                {
                    if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                        if ((msm_cvp_debug_out) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s: synx signaled %u %d failed\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), (((&raw mut (*(get_current())).comm)) as *mut u8), h_synx, i) };
                            }
                        }
                    }
                }
                synx_state = (((4 as i32)) as u32);
            }
            {
                if (((msm_cvp_debug) & ((128 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016msm_cvp: %4s: Signaled synx %u state %d\n\0".as_ptr()) as *const u8), get_debug_level_str((128 as i32)), h_synx, synx_state) };
                        }
                    }
                }
            }
            { if ((((((((msm_cvp_debug) & ((65536 as i32)))) == ((65536 as i32)))) && (((core::ptr::read_unaligned(((&raw mut (*((*(fc)).msg_pkt)).packet_type)) as *const u32)) > ((((67244032 as i32)) as u32)))))) && (((((core::ptr::read_unaligned(((&raw mut (*((*(fc)).msg_pkt)).size)) as *const u32)) as u64)) >= ((48u64))))) {
    let mut aon_cycles: u64 = (0 as u64);
    let mut pkt_id: u32 = (0 as u32);
    let mut stream_id: u32 = (0 as u32);
    let mut t_id: u32 = (0 as u32);
    let mut ktid: u64 = (0 as u64);
    let mut session_id: u32 = core::ptr::read_unaligned(((&raw mut (*((*(fc)).msg_pkt)).session_id)) as *const u32);
    pkt_id = core::ptr::read_unaligned(((&raw mut (*((*(fc)).msg_pkt)).packet_type)) as *const u32);
    stream_id = core::ptr::read_unaligned(((&raw mut (*((*(fc)).msg_pkt)).stream_idx)) as *const u32);
    t_id = core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*((*(fc)).msg_pkt)).client_data)) as *mut cvp_hfi_client)).transaction_id)) as *const u32);
    aon_cycles = get_aon_time();
    ktid = ((core::ptr::read_unaligned(((&raw mut (*(((&raw mut (*((*(fc)).msg_pkt)).client_data)) as *mut cvp_hfi_client)).kdata)) as *const u64)) & ((9223372036854775807 as u64)));
    trace_tracing_eva_frame_from_sw(aon_cycles, ((b"EVA_KMD_SYNX_SIGNAL_SUCCESS\0".as_ptr()) as *const u8), session_id, stream_id, pkt_id, t_id, ktid);
    {
        if (((msm_cvp_debug) & ((4 as i32)))) != 0 {
            if ((msm_cvp_debug_out) == ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x016msm_cvp: %4s: tracing_eva_frame_from_sw: AON_TIMESTAMP: %llu %s session_id = 0x%x stream_id = 0x%x packet_id = 0x%x transaction_id = 0x%x ktid = 0x%x\n\0".as_ptr()) as *const u8), get_debug_level_str((4 as i32)), aon_cycles, ((b"EVA_KMD_SYNX_SIGNAL_SUCCESS\0".as_ptr()) as *mut u8), session_id, stream_id, pkt_id, t_id, ktid) };
                }
            }
        }
    }
}
 };
        }
        { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv };
    }
    return rc;
}

// source line 258
unsafe extern "C" fn cvp_synx_ops_v2(mut inst: *mut msm_cvp_inst, mut r#type: u32, mut fc: *mut cvp_fence_command, mut synx_state: *mut u32) -> i32 {
    let mut ssid: *mut synx_session = (core::ptr::null_mut::<core::ffi::c_void>() as *mut synx_session);
    if (((*(fc)).signature) == ((2965027518 as u32))) {
        return (0 as i32);
    }
    ssid = (*(inst)).synx_session_id;
    if ((r#type) == ((((1 as i32)) as u32))) {
        return cvp_wait_synx(ssid, (((&raw mut (*(fc)).synx)) as *mut u32), (*(fc)).output_index, synx_state, fc);
    } else {
        if ((r#type) == ((((2 as i32)) as u32))) {
            return cvp_signal_synx(ssid, (((((((&raw mut (*(fc)).synx)) as *mut u32)).wrapping_offset(((*(fc)).output_index) as isize))) as *mut u32), (((*(fc)).num_fences).wrapping_sub((*(fc)).output_index)), (*(synx_state)), fc);
        } else {
            {
                if (((msm_cvp_debug) & ((1 as i32)))) != 0 {
                    if ((msm_cvp_debug_out) == ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x016[%d,%d] msm_cvp: %4s: %s Incorrect SYNX type\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, get_debug_level_str((1 as i32)), ((b"cvp_synx_ops_v2\0".as_ptr()) as *const u8)) };
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
    }
    0 as i32
}

// source line 345
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cvp_synx_ftbl_init(mut core: *mut msm_cvp_core) {
    if (!(!(core).is_null())) {
        return;
    }
    (*(core)).synx_ftbl = (((&raw mut (cvp_synx))) as *mut msm_cvp_synx_ops);
}

