// ===========================================================================
// LAYER 1: Module Core Logic — msm_vidc_state
// Source: qcom/opensource/video-driver/driver/vidc/src/msm_vidc_state.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_video_t22_trace_msm_vidc_common_state_change"]
    fn trace_msm_vidc_common_state_change(inst: *mut msm_vidc_inst, func: *const u8, old_state: *const u8, new_state: *const u8);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut core_state_name_arr: [*const u8; 4] = unsafe { { let mut __init: [*const u8; 4] = core::mem::zeroed();
__init[0] = ((b"CORE_DEINIT\0".as_ptr()) as *const u8);
__init[1] = ((b"CORE_INIT_WAIT\0".as_ptr()) as *const u8);
__init[2] = ((b"CORE_INIT\0".as_ptr()) as *const u8);
__init[3] = ((b"CORE_ERROR\0".as_ptr()) as *const u8);
__init } };
    pub static mut event_name_arr: [*const u8; 9] = unsafe { { let mut __init: [*const u8; 9] = core::mem::zeroed();
__init[0] = ((b"TRY_FMT\0".as_ptr()) as *const u8);
__init[1] = ((b"S_FMT\0".as_ptr()) as *const u8);
__init[2] = ((b"REQBUFS\0".as_ptr()) as *const u8);
__init[3] = ((b"S_CTRL\0".as_ptr()) as *const u8);
__init[4] = ((b"STREAMON\0".as_ptr()) as *const u8);
__init[5] = ((b"STREAMOFF\0".as_ptr()) as *const u8);
__init[6] = ((b"CMD_START\0".as_ptr()) as *const u8);
__init[7] = ((b"CMD_STOP\0".as_ptr()) as *const u8);
__init[8] = ((b"BUF_QUEUE\0".as_ptr()) as *const u8);
__init } };
    pub static mut state_name_arr: [*const u8; 6] = unsafe { { let mut __init: [*const u8; 6] = core::mem::zeroed();
__init[0] = ((b"OPEN\0".as_ptr()) as *const u8);
__init[1] = ((b"INPUT_STREAMING\0".as_ptr()) as *const u8);
__init[2] = ((b"OUTPUT_STREAMING\0".as_ptr()) as *const u8);
__init[3] = ((b"STREAMING\0".as_ptr()) as *const u8);
__init[4] = ((b"CLOSE\0".as_ptr()) as *const u8);
__init[5] = ((b"ERROR\0".as_ptr()) as *const u8);
__init } };
}
use __globals::core_state_name_arr;
use __globals::event_name_arr;
use __globals::state_name_arr;

// source line 17
#[unsafe(no_mangle)]
pub unsafe extern "C" fn core_in_valid_state(mut core: *mut msm_vidc_core) -> bool {
    return (((((*(core)).state) == ((((2 as i32)) as u32)))) || ((((*(core)).state) == ((((1 as i32)) as u32)))));
}

// source line 23
#[unsafe(no_mangle)]
pub unsafe extern "C" fn is_core_state(mut core: *mut msm_vidc_core, mut state: u32) -> bool {
    return (((*(core)).state) == (state));
}

// source line 28
#[unsafe(no_mangle)]
pub unsafe extern "C" fn is_drc_pending(mut inst: *mut msm_vidc_inst) -> bool {
    return (((((is_sub_state(inst, (((2 as i32)) as u32))) as i32)) != 0) && ((((is_sub_state(inst, (((8 as i32)) as u32))) as i32)) != 0));
}

// source line 34
#[unsafe(no_mangle)]
pub unsafe extern "C" fn is_drain_pending(mut inst: *mut msm_vidc_inst) -> bool {
    return (((((is_sub_state(inst, (((1 as i32)) as u32))) as i32)) != 0) && ((((is_sub_state(inst, (((4 as i32)) as u32))) as i32)) != 0));
}

// source line 43
#[unsafe(no_mangle)]
pub unsafe extern "C" fn core_state_name(mut state: u32) -> *const u8 {
    let mut name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    '__lbl_exit: {
        name = ((b"UNKNOWN STATE\0".as_ptr()) as *const u8);
        if ((((state) as u64)) >= ((4 as u64))) {
            break '__lbl_exit;
        }
        name = (*((((&raw mut (core_state_name_arr))) as *const *const u8)).wrapping_offset((state) as isize));
    } // label: exit
    return name;
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 59
unsafe extern "C" fn event_name(mut event: u32) -> *const u8 {
    let mut name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    '__lbl_exit: {
        name = ((b"UNKNOWN EVENT\0".as_ptr()) as *const u8);
        if ((((event) as u64)) >= ((9 as u64))) {
            break '__lbl_exit;
        }
        name = (*((((&raw mut (event_name_arr))) as *const *const u8)).wrapping_offset((event) as isize));
    } // label: exit
    return name;
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 72
unsafe extern "C" fn __strict_inst_check(mut inst: *mut msm_vidc_inst, mut function: *const u8) -> i32 {
    let mut fatal: bool = (!(mutex_is_locked((((&raw mut (*(inst)).lock)) as *mut mutex))));
    { let mut __ret_warn_on: i32 = (((!((!(fatal))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_msm_video_msm_vidc_state_3();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
    return (if (((fatal) as i32)) != 0 { ((22 as i32)).wrapping_neg() } else { (0 as i32) });
}

// source line 81
unsafe extern "C" fn msm_vidc_core_deinit_state(mut core: *mut msm_vidc_core, mut r#type: u32, mut data: *mut msm_vidc_event_data) -> i32 {
    let mut rc: i32 = (0 as i32);
    match ((r#type) as i128) {
        2 => '__kf_sw_1: {
            {
                let mut req_sub_state: u32 = 0 as u32;
                let mut allow_mask: u32 = ((((1 as i32)).wrapping_neg()) as u32);
                req_sub_state = ((*(data)).edata).uval;
                if (!((((req_sub_state) & (allow_mask))) != 0)) {
                    {
                        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid substate update request %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_core_deinit_state\0".as_ptr()) as *const u8), req_sub_state) };
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                }
                { let __lp = ((&raw mut (*(core)).sub_state)) as *mut u32; let __old = *__lp; let __nv = (__old | (((req_sub_state) & (allow_mask)))); *__lp = __nv; __nv };
                return rc;
            }
        },
        _ => '__kf_sw_1: {
            {
                {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: unexpected core event type %u\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_core_deinit_state\0".as_ptr()) as *const u8), r#type) };
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
        },
    }
    return rc;
}

// source line 116
unsafe extern "C" fn msm_vidc_core_init_wait_state(mut core: *mut msm_vidc_core, mut r#type: u32, mut data: *mut msm_vidc_event_data) -> i32 {
    let mut rc: i32 = (0 as i32);
    match ((r#type) as i128) {
        2 => '__kf_sw_1: {
            {
                let mut req_sub_state: u32 = 0 as u32;
                let mut allow_mask: u32 = ((((1 as i32)).wrapping_neg()) as u32);
                req_sub_state = ((*(data)).edata).uval;
                if (!((((req_sub_state) & (allow_mask))) != 0)) {
                    {
                        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid substate update request %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_core_init_wait_state\0".as_ptr()) as *const u8), req_sub_state) };
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                }
                { let __lp = ((&raw mut (*(core)).sub_state)) as *mut u32; let __old = *__lp; let __nv = (__old | (((req_sub_state) & (allow_mask)))); *__lp = __nv; __nv };
                return rc;
            }
        },
        _ => '__kf_sw_1: {
            {
                {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: unexpected core event type %u\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_core_init_wait_state\0".as_ptr()) as *const u8), r#type) };
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
        },
    }
    return rc;
}

// source line 151
unsafe extern "C" fn msm_vidc_core_init_state(mut core: *mut msm_vidc_core, mut r#type: u32, mut data: *mut msm_vidc_event_data) -> i32 {
    let mut rc: i32 = (0 as i32);
    match ((r#type) as i128) {
        2 => '__kf_sw_1: {
            {
                let mut req_sub_state: u32 = 0 as u32;
                let mut allow_mask: u32 = ((((1 as i32)).wrapping_neg()) as u32);
                req_sub_state = ((*(data)).edata).uval;
                if (!((((req_sub_state) & (allow_mask))) != 0)) {
                    {
                        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid substate update request %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_core_init_state\0".as_ptr()) as *const u8), req_sub_state) };
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                }
                { let __lp = ((&raw mut (*(core)).sub_state)) as *mut u32; let __old = *__lp; let __nv = (__old | (((req_sub_state) & (allow_mask)))); *__lp = __nv; __nv };
                return rc;
            }
        },
        _ => '__kf_sw_1: {
            {
                {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: unexpected core event type %u\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_core_init_state\0".as_ptr()) as *const u8), r#type) };
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
        },
    }
    return rc;
}

// source line 186
unsafe extern "C" fn msm_vidc_core_error_state(mut core: *mut msm_vidc_core, mut r#type: u32, mut data: *mut msm_vidc_event_data) -> i32 {
    let mut rc: i32 = (0 as i32);
    match ((r#type) as i128) {
        2 => '__kf_sw_1: {
            {
                let mut req_sub_state: u32 = 0 as u32;
                let mut allow_mask: u32 = ((((1 as i32)).wrapping_neg()) as u32);
                req_sub_state = ((*(data)).edata).uval;
                if (!((((req_sub_state) & (allow_mask))) != 0)) {
                    {
                        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid substate update request %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_core_error_state\0".as_ptr()) as *const u8), req_sub_state) };
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                }
                { let __lp = ((&raw mut (*(core)).sub_state)) as *mut u32; let __old = *__lp; let __nv = (__old | (((req_sub_state) & (allow_mask)))); *__lp = __nv; __nv };
                return rc;
            }
        },
        _ => '__kf_sw_1: {
            {
                {
                    if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: unexpected core event type %u\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_core_error_state\0".as_ptr()) as *const u8), r#type) };
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
        },
    }
    return rc;
}

// source line 228
unsafe extern "C" fn msm_vidc_get_core_state_handle(mut req_state: u32) -> *mut msm_vidc_core_state_handle {
    let mut cnt: i32 = 0 as i32;
    let mut core_state_handle: *mut msm_vidc_core_state_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core_state_handle);
    static mut state_handle: [msm_vidc_core_state_handle; 4] = unsafe { { let mut __init: [msm_vidc_core_state_handle; 4] = core::mem::zeroed();
__init[0].state = (0 as u32);
__init[0].handle = Some(msm_vidc_core_deinit_state);
__init[1].state = (((1 as i32)) as u32);
__init[1].handle = Some(msm_vidc_core_init_wait_state);
__init[2].state = (((2 as i32)) as u32);
__init[2].handle = Some(msm_vidc_core_init_state);
__init[3].state = (((3 as i32)) as u32);
__init[3].handle = Some(msm_vidc_core_error_state);
__init } };
    {
        cnt = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old }; }
            if !(((((cnt) as u64)) < ((4 as u64)))) { break '__kf_loop_1; }
            if ((((*((((&raw mut (state_handle))) as *mut msm_vidc_core_state_handle)).wrapping_offset((cnt) as isize))).state) == (req_state)) {
                core_state_handle = (((((((&raw mut (state_handle))) as *mut msm_vidc_core_state_handle)).wrapping_offset((cnt) as isize))) as *mut msm_vidc_core_state_handle);
                break '__kf_loop_1;
            }
        }
    }
    if ((((cnt) as u64)) == ((4 as u64))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid core state \"%s\" requested\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_get_core_state_handle\0".as_ptr()) as *const u8), core_state_name(req_state)) };
            }
        }
        return core_state_handle;
    }
    return core_state_handle;
}

// source line 257
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_update_core_state(mut core: *mut msm_vidc_core, mut request_state: u32, mut func: *const u8) -> i32 {
    let mut state_handle: *mut msm_vidc_core_state_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core_state_handle);
    let mut rc: i32 = (0 as i32);
    state_handle = msm_vidc_get_core_state_handle(request_state);
    if (!(!(state_handle).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: core state changed to %s from %s\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), func, core_state_name((*(state_handle)).state), core_state_name((*(core)).state)) };
        }
    }
    (*(core)).state = (*(state_handle)).state;
    (*(core)).state_handle = (*(state_handle)).handle;
    return rc;
}

// source line 284
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_allow_core_state_change(mut core: *mut msm_vidc_core, mut req_state: u32) -> u32 {
    let mut cnt: i32 = 0 as i32;
    let mut allow: u32 = (0 as u32);
    static mut state: [msm_vidc_core_state_allow; 16] = unsafe { { let mut __init: [msm_vidc_core_state_allow; 16] = core::mem::zeroed();
__init[0].from = (0 as u32);
__init[0].to = (0 as u32);
__init[0].allow = (((4 as i32)) as u32);
__init[1].from = (0 as u32);
__init[1].to = (((1 as i32)) as u32);
__init[1].allow = (((1 as i32)) as u32);
__init[2].from = (0 as u32);
__init[2].to = (((2 as i32)) as u32);
__init[2].allow = (0 as u32);
__init[3].from = (0 as u32);
__init[3].to = (((3 as i32)) as u32);
__init[3].allow = (((4 as i32)) as u32);
__init[4].from = (((1 as i32)) as u32);
__init[4].to = (0 as u32);
__init[4].allow = (0 as u32);
__init[5].from = (((1 as i32)) as u32);
__init[5].to = (((1 as i32)) as u32);
__init[5].allow = (((4 as i32)) as u32);
__init[6].from = (((1 as i32)) as u32);
__init[6].to = (((2 as i32)) as u32);
__init[6].allow = (((1 as i32)) as u32);
__init[7].from = (((1 as i32)) as u32);
__init[7].to = (((3 as i32)) as u32);
__init[7].allow = (((1 as i32)) as u32);
__init[8].from = (((2 as i32)) as u32);
__init[8].to = (0 as u32);
__init[8].allow = (((1 as i32)) as u32);
__init[9].from = (((2 as i32)) as u32);
__init[9].to = (((1 as i32)) as u32);
__init[9].allow = (0 as u32);
__init[10].from = (((2 as i32)) as u32);
__init[10].to = (((2 as i32)) as u32);
__init[10].allow = (((4 as i32)) as u32);
__init[11].from = (((2 as i32)) as u32);
__init[11].to = (((3 as i32)) as u32);
__init[11].allow = (((1 as i32)) as u32);
__init[12].from = (((3 as i32)) as u32);
__init[12].to = (0 as u32);
__init[12].allow = (((1 as i32)) as u32);
__init[13].from = (((3 as i32)) as u32);
__init[13].to = (((1 as i32)) as u32);
__init[13].allow = (((4 as i32)) as u32);
__init[14].from = (((3 as i32)) as u32);
__init[14].to = (((2 as i32)) as u32);
__init[14].allow = (((4 as i32)) as u32);
__init[15].from = (((3 as i32)) as u32);
__init[15].to = (((3 as i32)) as u32);
__init[15].allow = (((4 as i32)) as u32);
__init } };
    {
        cnt = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old }; }
            if !(((((cnt) as u64)) < ((16 as u64)))) { break '__kf_loop_1; }
            if ((((((*((((&raw mut (state))) as *mut msm_vidc_core_state_allow)).wrapping_offset((cnt) as isize))).from) == ((*(core)).state))) && (((((*((((&raw mut (state))) as *mut msm_vidc_core_state_allow)).wrapping_offset((cnt) as isize))).to) == (req_state)))) {
                allow = ((*((((&raw mut (state))) as *mut msm_vidc_core_state_allow)).wrapping_offset((cnt) as isize))).allow;
                break '__kf_loop_1;
            }
        }
    }
    return allow;
}

// source line 320
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_change_core_state(mut core: *mut msm_vidc_core, mut request_state: u32, mut func: *const u8) -> i32 {
    let mut allow: u32 = 0 as u32;
    let mut rc: i32 = (0 as i32);
    rc = __strict_check(core, func);
    if (rc) != 0 {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s(): core was not locked\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), func) };
            }
        }
        return rc;
    }
    if (((*(core)).state) == (request_state)) {
        return (0 as i32);
    }
    allow = msm_vidc_allow_core_state_change(core, request_state);
    if ((allow) == ((((4 as i32)) as u32))) {
        {
            if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: %s core state change %s -> %s\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), func, allow_name(allow), core_state_name((*(core)).state), core_state_name(request_state)) };
            }
        }
        return (0 as i32);
    } else {
        if ((allow) == ((0 as u32))) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: %s core state change %s -> %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), func, allow_name(allow), core_state_name((*(core)).state), core_state_name(request_state)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
    }
    rc = msm_vidc_update_core_state(core, request_state, func);
    if (rc) != 0 {
        return rc;
    }
    return rc;
}

// source line 359
#[unsafe(no_mangle)]
pub unsafe extern "C" fn is_core_sub_state(mut core: *mut msm_vidc_core, mut sub_state: u32) -> bool {
    return (!((!(((((*(core)).sub_state) & (sub_state))) != 0))));
}

// source line 365
#[unsafe(no_mangle)]
pub unsafe extern "C" fn core_sub_state_name(mut sub_state: u32) -> *const u8 {
    match ((sub_state) as i128) {
        0 => '__kf_sw_1: {
            return ((b"NONE \0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"GDSC_HANDOFF \0".as_ptr()) as *const u8);
        },
        4 => '__kf_sw_1: {
            return ((b"PM_SUSPEND \0".as_ptr()) as *const u8);
        },
        8 => '__kf_sw_1: {
            return ((b"FW_PWR_CTRL \0".as_ptr()) as *const u8);
        },
        1 => '__kf_sw_1: {
            return ((b"POWER_ENABLE \0".as_ptr()) as *const u8);
        },
        16 => '__kf_sw_1: {
            return ((b"PAGE_FAULT \0".as_ptr()) as *const u8);
        },
        32 => '__kf_sw_1: {
            return ((b"CPU_WATCHDOG \0".as_ptr()) as *const u8);
        },
        64 => '__kf_sw_1: {
            return ((b"VIDEO_UNRESPONSIVE \0".as_ptr()) as *const u8);
        },
        128 => '__kf_sw_1: {
            return ((b"MAX \0".as_ptr()) as *const u8);
        },
        _ => {}
    }
    return ((b"UNKNOWN \0".as_ptr()) as *const u8);
}

// source line 382
unsafe extern "C" fn prepare_core_sub_state_name(mut sub_state: u32, mut buf: *mut u8, mut size: u32) -> i32 {
    let mut i: i32 = (0 as i32);
    if (((!(!(buf).is_null()))) || ((!((size) != 0)))) {
        return ((22 as i32)).wrapping_neg();
    }
    sized_strscpy(buf, ((b"\x00\0".as_ptr()) as *const u8), ((size) as u64));
    if ((sub_state) == ((0 as u32))) {
        sized_strscpy(buf, ((b"CORE_SUBSTATE_NONE\0".as_ptr()) as *const u8), ((size) as u64));
        return (0 as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !((((((1 as u64)) << ((i) as u32))) < ((((128 as i32)) as u64)))) { break '__kf_loop_1; }
            if (((((sub_state) as u64)) & ((((1 as u64)) << ((i) as u32))))) != 0 {
                strlcat(buf, core_sub_state_name((((((1 as u64)) << ((i) as u32))) as u32)), ((size) as u64));
            }
        }
    }
    return (0 as i32);
}

// source line 404
unsafe extern "C" fn msm_vidc_update_core_sub_state(mut core: *mut msm_vidc_core, mut sub_state: u32, mut func: *const u8) -> i32 {
    let mut data: msm_vidc_event_data = core::mem::zeroed::<msm_vidc_event_data>();
    let mut sub_state_name: [u8; 128] = core::mem::zeroed::<[u8; 128]>();
    let mut ret: i32 = (0 as i32);
    let mut rc: i32 = (0 as i32);
    if (!((sub_state) != 0)) {
        return (0 as i32);
    }
    memset((((((&raw mut (data))) as *mut msm_vidc_event_data)) as *mut core::ffi::c_void), (0 as i32), (8u64));
    ((data).edata).uval = sub_state;
    rc = (((*(core)).state_handle).unwrap_unchecked())(core, (((2 as i32)) as u32), (((&raw mut (data))) as *mut msm_vidc_event_data));
    if (rc) != 0 {
        ret = prepare_core_sub_state_name(sub_state, (((&raw mut (sub_state_name))) as *mut u8), (((127 as u64)) as u32));
        if (!((ret) != 0)) {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: state %s, requested invalid core substate %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), func, core_state_name((*(core)).state), (((&raw mut (sub_state_name))) as *mut u8)) };
            }
        }
        return rc;
    }
    return rc;
}

// source line 431
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_change_core_sub_state(mut core: *mut msm_vidc_core, mut clear_sub_state: u32, mut set_sub_state: u32, mut func: *const u8) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut prev_sub_state: u32 = 0 as u32;
    rc = __strict_check(core, func);
    if (rc) != 0 {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s(): core was not locked\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), func) };
            }
        }
        return rc;
    }
    if (!(((*(core)).state_handle).is_some())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid core state handle\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_change_core_sub_state\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((clear_sub_state) == (set_sub_state)) {
        return (0 as i32);
    }
    if ((((set_sub_state) > ((((128 as i32)) as u32)))) || (((clear_sub_state) > ((((128 as i32)) as u32))))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid sub states. clear %#x or set %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), func, clear_sub_state, set_sub_state) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    prev_sub_state = (*(core)).sub_state;
    rc = msm_vidc_update_core_sub_state(core, set_sub_state, func);
    if (rc) != 0 {
        return rc;
    }
    if (((((*(core)).sub_state) & (set_sub_state))) != (set_sub_state)) {
        if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: all substates not updated %#x, expected %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), func, (((*(core)).sub_state) & (set_sub_state)), set_sub_state) };
        }
    }
    { let __lp = ((&raw mut (*(core)).sub_state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!(clear_sub_state)))); *__lp = __nv; __nv };
    if (((*(core)).sub_state) != (prev_sub_state)) {
        rc = prepare_core_sub_state_name((*(core)).sub_state, (((&raw mut (*(core)).sub_state_name)) as *mut u8), (((127 as u64)) as u32));
        if (!((rc) != 0)) {
            if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: core sub state changed to %s\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), func, (((&raw mut (*(core)).sub_state_name)) as *mut u8)) };
            }
        }
    }
    return (0 as i32);
}

// source line 493
#[unsafe(no_mangle)]
pub unsafe extern "C" fn state_name(mut state: u32) -> *const u8 {
    let mut name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    '__lbl_exit: {
        name = ((b"UNKNOWN STATE\0".as_ptr()) as *const u8);
        if ((((state) as u64)) >= ((6 as u64))) {
            break '__lbl_exit;
        }
        name = (*((((&raw mut (state_name_arr))) as *const *const u8)).wrapping_offset((state) as isize));
    } // label: exit
    return name;
    (core::ptr::null_mut::<core::ffi::c_void>() as *const u8)
}

// source line 506
#[unsafe(no_mangle)]
pub unsafe extern "C" fn is_state(mut inst: *mut msm_vidc_inst, mut state: u32) -> bool {
    return (((*(inst)).state) == (state));
}

// source line 511
#[unsafe(no_mangle)]
pub unsafe extern "C" fn is_sub_state(mut inst: *mut msm_vidc_inst, mut sub_state: u32) -> bool {
    return ((((*(inst)).sub_state) & (sub_state))) != 0;
}

// source line 516
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sub_state_name(mut sub_state: u32) -> *const u8 {
    match ((sub_state) as i128) {
        1 => '__kf_sw_1: {
            return ((b"DRAIN \0".as_ptr()) as *const u8);
        },
        2 => '__kf_sw_1: {
            return ((b"DRC \0".as_ptr()) as *const u8);
        },
        4 => '__kf_sw_1: {
            return ((b"DRAIN_LAST_BUFFER \0".as_ptr()) as *const u8);
        },
        8 => '__kf_sw_1: {
            return ((b"DRC_LAST_BUFFER \0".as_ptr()) as *const u8);
        },
        16 => '__kf_sw_1: {
            return ((b"INPUT_PAUSE \0".as_ptr()) as *const u8);
        },
        32 => '__kf_sw_1: {
            return ((b"OUTPUT_PAUSE \0".as_ptr()) as *const u8);
        },
        64 => '__kf_sw_1: {
            return ((b"FIRST_IPSC \0".as_ptr()) as *const u8);
        },
        _ => {}
    }
    return ((b"SUB_STATE_NONE\0".as_ptr()) as *const u8);
}

// source line 531
unsafe extern "C" fn prepare_sub_state_name(mut sub_state: u32, mut buf: *mut u8, mut size: u32) -> i32 {
    let mut i: i32 = (0 as i32);
    if (((!(!(buf).is_null()))) || ((!((size) != 0)))) {
        return ((22 as i32)).wrapping_neg();
    }
    sized_strscpy(buf, ((b"\x00\0".as_ptr()) as *const u8), ((size) as u64));
    if ((sub_state) == ((0 as u32))) {
        sized_strscpy(buf, ((b"SUB_STATE_NONE\0".as_ptr()) as *const u8), ((size) as u64));
        return (0 as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((7 as i32)))) { break '__kf_loop_1; }
            if (((((sub_state) as u64)) & ((((1 as u64)) << ((i) as u32))))) != 0 {
                strlcat(buf, sub_state_name((((((1 as u64)) << ((i) as u32))) as u32)), ((size) as u64));
            }
        }
    }
    return (0 as i32);
}

// source line 559
unsafe extern "C" fn msm_vidc_allow_state_change(mut inst: *mut msm_vidc_inst, mut req_state: u32) -> u32 {
    let mut cnt: i32 = 0 as i32;
    let mut allow: u32 = (0 as u32);
    static mut state: [msm_vidc_state_allow; 36] = unsafe { { let mut __init: [msm_vidc_state_allow; 36] = core::mem::zeroed();
__init[0].from = (0 as u32);
__init[0].to = (0 as u32);
__init[0].allow = (((4 as i32)) as u32);
__init[1].from = (0 as u32);
__init[1].to = (((1 as i32)) as u32);
__init[1].allow = (((1 as i32)) as u32);
__init[2].from = (0 as u32);
__init[2].to = (((2 as i32)) as u32);
__init[2].allow = (((1 as i32)) as u32);
__init[3].from = (0 as u32);
__init[3].to = (((3 as i32)) as u32);
__init[3].allow = (0 as u32);
__init[4].from = (0 as u32);
__init[4].to = (((4 as i32)) as u32);
__init[4].allow = (((1 as i32)) as u32);
__init[5].from = (0 as u32);
__init[5].to = (((5 as i32)) as u32);
__init[5].allow = (((1 as i32)) as u32);
__init[6].from = (((1 as i32)) as u32);
__init[6].to = (0 as u32);
__init[6].allow = (((1 as i32)) as u32);
__init[7].from = (((1 as i32)) as u32);
__init[7].to = (((1 as i32)) as u32);
__init[7].allow = (((4 as i32)) as u32);
__init[8].from = (((1 as i32)) as u32);
__init[8].to = (((2 as i32)) as u32);
__init[8].allow = (0 as u32);
__init[9].from = (((1 as i32)) as u32);
__init[9].to = (((3 as i32)) as u32);
__init[9].allow = (((1 as i32)) as u32);
__init[10].from = (((1 as i32)) as u32);
__init[10].to = (((4 as i32)) as u32);
__init[10].allow = (((1 as i32)) as u32);
__init[11].from = (((1 as i32)) as u32);
__init[11].to = (((5 as i32)) as u32);
__init[11].allow = (((1 as i32)) as u32);
__init[12].from = (((2 as i32)) as u32);
__init[12].to = (0 as u32);
__init[12].allow = (((1 as i32)) as u32);
__init[13].from = (((2 as i32)) as u32);
__init[13].to = (((1 as i32)) as u32);
__init[13].allow = (0 as u32);
__init[14].from = (((2 as i32)) as u32);
__init[14].to = (((2 as i32)) as u32);
__init[14].allow = (((4 as i32)) as u32);
__init[15].from = (((2 as i32)) as u32);
__init[15].to = (((3 as i32)) as u32);
__init[15].allow = (((1 as i32)) as u32);
__init[16].from = (((2 as i32)) as u32);
__init[16].to = (((4 as i32)) as u32);
__init[16].allow = (((1 as i32)) as u32);
__init[17].from = (((2 as i32)) as u32);
__init[17].to = (((5 as i32)) as u32);
__init[17].allow = (((1 as i32)) as u32);
__init[18].from = (((3 as i32)) as u32);
__init[18].to = (0 as u32);
__init[18].allow = (0 as u32);
__init[19].from = (((3 as i32)) as u32);
__init[19].to = (((1 as i32)) as u32);
__init[19].allow = (((1 as i32)) as u32);
__init[20].from = (((3 as i32)) as u32);
__init[20].to = (((2 as i32)) as u32);
__init[20].allow = (((1 as i32)) as u32);
__init[21].from = (((3 as i32)) as u32);
__init[21].to = (((3 as i32)) as u32);
__init[21].allow = (((4 as i32)) as u32);
__init[22].from = (((3 as i32)) as u32);
__init[22].to = (((4 as i32)) as u32);
__init[22].allow = (((1 as i32)) as u32);
__init[23].from = (((3 as i32)) as u32);
__init[23].to = (((5 as i32)) as u32);
__init[23].allow = (((1 as i32)) as u32);
__init[24].from = (((4 as i32)) as u32);
__init[24].to = (0 as u32);
__init[24].allow = (0 as u32);
__init[25].from = (((4 as i32)) as u32);
__init[25].to = (((1 as i32)) as u32);
__init[25].allow = (0 as u32);
__init[26].from = (((4 as i32)) as u32);
__init[26].to = (((2 as i32)) as u32);
__init[26].allow = (0 as u32);
__init[27].from = (((4 as i32)) as u32);
__init[27].to = (((3 as i32)) as u32);
__init[27].allow = (0 as u32);
__init[28].from = (((4 as i32)) as u32);
__init[28].to = (((4 as i32)) as u32);
__init[28].allow = (((4 as i32)) as u32);
__init[29].from = (((4 as i32)) as u32);
__init[29].to = (((5 as i32)) as u32);
__init[29].allow = (((4 as i32)) as u32);
__init[30].from = (((5 as i32)) as u32);
__init[30].to = (0 as u32);
__init[30].allow = (((4 as i32)) as u32);
__init[31].from = (((5 as i32)) as u32);
__init[31].to = (((1 as i32)) as u32);
__init[31].allow = (((4 as i32)) as u32);
__init[32].from = (((5 as i32)) as u32);
__init[32].to = (((2 as i32)) as u32);
__init[32].allow = (((4 as i32)) as u32);
__init[33].from = (((5 as i32)) as u32);
__init[33].to = (((3 as i32)) as u32);
__init[33].allow = (((4 as i32)) as u32);
__init[34].from = (((5 as i32)) as u32);
__init[34].to = (((4 as i32)) as u32);
__init[34].allow = (((4 as i32)) as u32);
__init[35].from = (((5 as i32)) as u32);
__init[35].to = (((5 as i32)) as u32);
__init[35].allow = (((4 as i32)) as u32);
__init } };
    {
        cnt = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old }; }
            if !(((((cnt) as u64)) < ((36 as u64)))) { break '__kf_loop_1; }
            if ((((((*((((&raw mut (state))) as *mut msm_vidc_state_allow)).wrapping_offset((cnt) as isize))).from) == ((*(inst)).state))) && (((((*((((&raw mut (state))) as *mut msm_vidc_state_allow)).wrapping_offset((cnt) as isize))).to) == (req_state)))) {
                allow = ((*((((&raw mut (state))) as *mut msm_vidc_state_allow)).wrapping_offset((cnt) as isize))).allow;
                break '__kf_loop_1;
            }
        }
    }
    return allow;
}

// source line 620
unsafe extern "C" fn msm_vidc_open_state(mut inst: *mut msm_vidc_inst, mut event: u32, mut data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = __strict_inst_check(inst, ((b"msm_vidc_open_state\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s(): inst was not locked\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_open_state\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    match ((event) as i128) {
        0 => '__kf_sw_1: {
            {
                let mut f: *mut v4l2_format = ((data) as *mut v4l2_format);
                rc = msm_vidc_try_fmt(inst, f);
                if (rc) != 0 {
                    return rc;
                }
                break '__kf_sw_1;
            }
        },
        1 => '__kf_sw_1: {
            {
                let mut f: *mut v4l2_format = ((data) as *mut v4l2_format);
                rc = msm_vidc_s_fmt(inst, f);
                if (rc) != 0 {
                    return rc;
                }
                break '__kf_sw_1;
            }
        },
        3 => '__kf_sw_1: {
            {
                let mut ctrl: *mut v4l2_ctrl = ((data) as *mut v4l2_ctrl);
                rc = msm_vidc_s_ctrl(inst, ctrl);
                if (rc) != 0 {
                    return rc;
                }
                break '__kf_sw_1;
            }
        },
        2 => '__kf_sw_1: {
            {
                let mut b: *mut v4l2_requestbuffers = ((data) as *mut v4l2_requestbuffers);
                rc = msm_vidc_reqbufs(inst, b);
                if (rc) != 0 {
                    return rc;
                }
                break '__kf_sw_1;
            }
        },
        4 => '__kf_sw_1: {
            {
                let mut q: *mut vb2_queue = ((data) as *mut vb2_queue);
                rc = msm_vidc_start_streaming(inst, q);
                if (rc) != 0 {
                    return rc;
                }
                break '__kf_sw_1;
            }
        },
        5 => '__kf_sw_1: {
            {
                let mut q: *mut vb2_queue = ((data) as *mut vb2_queue);
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: streamoff of (%s) ignored in state (%s)\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_open_state\0".as_ptr()) as *const u8), v4l2_type_name((*(q)).r#type), state_name((*(inst)).state)) };
                    }
                }
                break '__kf_sw_1;
            }
        },
        6 => '__kf_sw_1: {
            {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: (%s) not allowed, sub_state (%s)\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_open_state\0".as_ptr()) as *const u8), event_name(event), (((&raw mut (*(inst)).sub_state_name)) as *mut u8)) };
                    }
                }
                return ((16 as i32)).wrapping_neg();
            }
        },
        7 => '__kf_sw_1: {
            {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: (%s) ignored, sub_state (%s)\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_open_state\0".as_ptr()) as *const u8), event_name(event), (((&raw mut (*(inst)).sub_state_name)) as *mut u8)) };
                    }
                }
                break '__kf_sw_1;
            }
        },
        8 => '__kf_sw_1: {
            {
                let mut buf: *mut msm_vidc_buffer = ((data) as *mut msm_vidc_buffer);
                print_vidc_buffer((((4 as i32)) as u32), ((b"low \0".as_ptr()) as *const u8), ((b"qbuf deferred\0".as_ptr()) as *const u8), inst, buf);
                break '__kf_sw_1;
            }
        },
        _ => '__kf_sw_1: {
            {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: unexpected event %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_open_state\0".as_ptr()) as *const u8), event_name(event)) };
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
        },
    }
    return rc;
}

// source line 725
unsafe extern "C" fn msm_vidc_input_streaming_state(mut inst: *mut msm_vidc_inst, mut event: u32, mut data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = __strict_inst_check(inst, ((b"msm_vidc_input_streaming_state\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s(): inst was not locked\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_input_streaming_state\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    match ((event) as i128) {
        8 => '__kf_sw_1: {
            {
                let mut buf: *mut msm_vidc_buffer = ((data) as *mut msm_vidc_buffer);
                if (((((*(buf)).r#type) == ((((3 as i32)) as u32)))) || ((((*(buf)).r#type) == ((((4 as i32)) as u32))))) {
                    print_vidc_buffer((((4 as i32)) as u32), ((b"low \0".as_ptr()) as *const u8), ((b"qbuf deferred\0".as_ptr()) as *const u8), inst, buf);
                    return (0 as i32);
                }
                if (((!(is_input_buffer((*(buf)).r#type)))) && ((!(is_output_buffer((*(buf)).r#type))))) {
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid buf type %u\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_input_streaming_state\0".as_ptr()) as *const u8), (*(buf)).r#type) };
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                }
                if is_output_buffer((*(buf)).r#type) {
                    print_vidc_buffer((((4 as i32)) as u32), ((b"low \0".as_ptr()) as *const u8), ((b"qbuf deferred\0".as_ptr()) as *const u8), inst, buf);
                    return (0 as i32);
                }
                rc = msm_vidc_buf_queue(inst, buf);
                if (rc) != 0 {
                    return rc;
                }
                break '__kf_sw_1;
            }
        },
        0 => '__kf_sw_1: {
            {
                let mut f: *mut v4l2_format = ((data) as *mut v4l2_format);
                if (((((*(f)).r#type) == ((((10 as i32)) as u32)))) || ((((*(f)).r#type) == ((((14 as i32)) as u32))))) {
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: (%s) not allowed for (%s) port\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_input_streaming_state\0".as_ptr()) as *const u8), event_name(event), v4l2_type_name((*(f)).r#type)) };
                        }
                    }
                    return ((16 as i32)).wrapping_neg();
                }
                rc = msm_vidc_try_fmt(inst, f);
                if (rc) != 0 {
                    return rc;
                }
                break '__kf_sw_1;
            }
        },
        1 => '__kf_sw_1: {
            {
                let mut f: *mut v4l2_format = ((data) as *mut v4l2_format);
                if (((((*(f)).r#type) == ((((10 as i32)) as u32)))) || ((((*(f)).r#type) == ((((14 as i32)) as u32))))) {
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: (%s) not allowed for (%s) port\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_input_streaming_state\0".as_ptr()) as *const u8), event_name(event), v4l2_type_name((*(f)).r#type)) };
                        }
                    }
                    return ((16 as i32)).wrapping_neg();
                }
                rc = msm_vidc_s_fmt(inst, f);
                if (rc) != 0 {
                    return rc;
                }
                break '__kf_sw_1;
            }
        },
        3 => '__kf_sw_1: {
            {
                let mut ctrl: *mut v4l2_ctrl = ((data) as *mut v4l2_ctrl);
                let mut cap_id: u32 = msm_vidc_get_cap_id(inst, (*(ctrl)).id);
                if ((cap_id) == ((0 as u32))) {
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid cap_id %u\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_input_streaming_state\0".as_ptr()) as *const u8), cap_id) };
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                }
                if is_decode_session(inst) {
                    if (!((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).flags) & ((((1 as i32)) as u32)))) != 0)) {
                        {
                            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: cap_id %#x (%s) not allowed in state %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_input_streaming_state\0".as_ptr()) as *const u8), cap_id, cap_name(cap_id), state_name((*(inst)).state)) };
                            }
                        }
                        return ((22 as i32)).wrapping_neg();
                    }
                }
                rc = msm_vidc_s_ctrl(inst, ctrl);
                if (rc) != 0 {
                    return rc;
                }
                break '__kf_sw_1;
            }
        },
        2 => '__kf_sw_1: {
            {
                let mut b: *mut v4l2_requestbuffers = ((data) as *mut v4l2_requestbuffers);
                if (((((*(b)).r#type) == ((((10 as i32)) as u32)))) || ((((*(b)).r#type) == ((((14 as i32)) as u32))))) {
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: (%s) not allowed for (%s) port\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_input_streaming_state\0".as_ptr()) as *const u8), event_name(event), v4l2_type_name((*(b)).r#type)) };
                        }
                    }
                    return ((16 as i32)).wrapping_neg();
                }
                rc = msm_vidc_reqbufs(inst, b);
                if (rc) != 0 {
                    return rc;
                }
                break '__kf_sw_1;
            }
        },
        4 => '__kf_sw_1: {
            {
                let mut q: *mut vb2_queue = ((data) as *mut vb2_queue);
                if (((((*(q)).r#type) == ((((10 as i32)) as u32)))) || ((((*(q)).r#type) == ((((14 as i32)) as u32))))) {
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: (%s) not allowed for (%s) type\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_input_streaming_state\0".as_ptr()) as *const u8), event_name(event), v4l2_type_name((*(q)).r#type)) };
                        }
                    }
                    return ((16 as i32)).wrapping_neg();
                }
                rc = msm_vidc_start_streaming(inst, q);
                if (rc) != 0 {
                    return rc;
                }
                break '__kf_sw_1;
            }
        },
        5 => '__kf_sw_1: {
            {
                let mut q: *mut vb2_queue = ((data) as *mut vb2_queue);
                if (((((*(q)).r#type) == ((((9 as i32)) as u32)))) || ((((*(q)).r#type) == ((((13 as i32)) as u32))))) {
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: streamoff of (%s) ignored in state (%s)\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_input_streaming_state\0".as_ptr()) as *const u8), v4l2_type_name((*(q)).r#type), state_name((*(inst)).state)) };
                        }
                    }
                    return (0 as i32);
                }
                if (((*(q)).r#type) == ((((14 as i32)) as u32))) {
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: streamoff of (%s) not allowed in state (%s)\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_input_streaming_state\0".as_ptr()) as *const u8), v4l2_type_name((*(q)).r#type), state_name((*(inst)).state)) };
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                }
                if (((*(q)).r#type) != ((((10 as i32)) as u32))) {
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid type %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_input_streaming_state\0".as_ptr()) as *const u8), (*(q)).r#type) };
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                }
                rc = msm_vidc_stop_streaming(inst, q);
                if (rc) != 0 {
                    return rc;
                }
                break '__kf_sw_1;
            }
        },
        6 => '__kf_sw_1: {
            {
                if (((!(is_drc_pending(inst)))) && ((!(is_drain_pending(inst))))) {
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: (%s) not allowed, sub_state (%s)\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_input_streaming_state\0".as_ptr()) as *const u8), event_name(event), (((&raw mut (*(inst)).sub_state_name)) as *mut u8)) };
                        }
                    }
                    return ((16 as i32)).wrapping_neg();
                }
                rc = msm_vidc_start_cmd(inst);
                if (rc) != 0 {
                    return rc;
                }
                break '__kf_sw_1;
            }
        },
        7 => '__kf_sw_1: {
            {
                if is_sub_state(inst, (((1 as i32)) as u32)) {
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: drain (%s) not allowed, sub_state (%s)\n\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_input_streaming_state\0".as_ptr()) as *const u8), event_name(event), (((&raw mut (*(inst)).sub_state_name)) as *mut u8)) };
                        }
                    }
                    return ((16 as i32)).wrapping_neg();
                }
                rc = msm_vidc_stop_cmd(inst);
                if (rc) != 0 {
                    return rc;
                }
                break '__kf_sw_1;
            }
        },
        _ => '__kf_sw_1: {
            {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: unexpected event %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_input_streaming_state\0".as_ptr()) as *const u8), event_name(event)) };
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
        },
    }
    return rc;
}

// source line 923
unsafe extern "C" fn msm_vidc_output_streaming_state(mut inst: *mut msm_vidc_inst, mut event: u32, mut data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = __strict_inst_check(inst, ((b"msm_vidc_output_streaming_state\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s(): inst was not locked\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_output_streaming_state\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    match ((event) as i128) {
        8 => '__kf_sw_1: {
            {
                let mut buf: *mut msm_vidc_buffer = ((data) as *mut msm_vidc_buffer);
                if (((((*(buf)).r#type) == ((((3 as i32)) as u32)))) || ((((*(buf)).r#type) == ((((4 as i32)) as u32))))) {
                    print_vidc_buffer((((4 as i32)) as u32), ((b"low \0".as_ptr()) as *const u8), ((b"qbuf deferred\0".as_ptr()) as *const u8), inst, buf);
                    return (0 as i32);
                }
                if (((!(is_input_buffer((*(buf)).r#type)))) && ((!(is_output_buffer((*(buf)).r#type))))) {
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid buf type %u\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_output_streaming_state\0".as_ptr()) as *const u8), (*(buf)).r#type) };
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                }
                if is_input_buffer((*(buf)).r#type) {
                    print_vidc_buffer((((4 as i32)) as u32), ((b"low \0".as_ptr()) as *const u8), ((b"qbuf deferred\0".as_ptr()) as *const u8), inst, buf);
                    return (0 as i32);
                }
                rc = msm_vidc_buf_queue(inst, buf);
                if (rc) != 0 {
                    return rc;
                }
                break '__kf_sw_1;
            }
        },
        0 => '__kf_sw_1: {
            {
                let mut f: *mut v4l2_format = ((data) as *mut v4l2_format);
                if (((((*(f)).r#type) == ((((9 as i32)) as u32)))) || ((((*(f)).r#type) == ((((13 as i32)) as u32))))) {
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: (%s) not allowed for (%s) port\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_output_streaming_state\0".as_ptr()) as *const u8), event_name(event), v4l2_type_name((*(f)).r#type)) };
                        }
                    }
                    return ((16 as i32)).wrapping_neg();
                }
                rc = msm_vidc_try_fmt(inst, f);
                if (rc) != 0 {
                    return rc;
                }
                break '__kf_sw_1;
            }
        },
        1 => '__kf_sw_1: {
            {
                let mut f: *mut v4l2_format = ((data) as *mut v4l2_format);
                if (((((*(f)).r#type) == ((((9 as i32)) as u32)))) || ((((*(f)).r#type) == ((((13 as i32)) as u32))))) {
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: (%s) not allowed for (%s) port\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_output_streaming_state\0".as_ptr()) as *const u8), event_name(event), v4l2_type_name((*(f)).r#type)) };
                        }
                    }
                    return ((16 as i32)).wrapping_neg();
                }
                rc = msm_vidc_s_fmt(inst, f);
                if (rc) != 0 {
                    return rc;
                }
                break '__kf_sw_1;
            }
        },
        3 => '__kf_sw_1: {
            {
                let mut ctrl: *mut v4l2_ctrl = ((data) as *mut v4l2_ctrl);
                let mut cap_id: u32 = msm_vidc_get_cap_id(inst, (*(ctrl)).id);
                if ((cap_id) == ((0 as u32))) {
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid cap_id %u\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_output_streaming_state\0".as_ptr()) as *const u8), cap_id) };
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                }
                if is_encode_session(inst) {
                    if (!((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).flags) & ((((1 as i32)) as u32)))) != 0)) {
                        {
                            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: cap_id %#x not allowed in state %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_output_streaming_state\0".as_ptr()) as *const u8), cap_id, state_name((*(inst)).state)) };
                            }
                        }
                        return ((22 as i32)).wrapping_neg();
                    }
                }
                rc = msm_vidc_s_ctrl(inst, ctrl);
                if (rc) != 0 {
                    return rc;
                }
                break '__kf_sw_1;
            }
        },
        2 => '__kf_sw_1: {
            {
                let mut b: *mut v4l2_requestbuffers = ((data) as *mut v4l2_requestbuffers);
                if (((((*(b)).r#type) == ((((9 as i32)) as u32)))) || ((((*(b)).r#type) == ((((13 as i32)) as u32))))) {
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: (%s) not allowed for (%s) port\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_output_streaming_state\0".as_ptr()) as *const u8), event_name(event), v4l2_type_name((*(b)).r#type)) };
                        }
                    }
                    return ((16 as i32)).wrapping_neg();
                }
                rc = msm_vidc_reqbufs(inst, b);
                if (rc) != 0 {
                    return rc;
                }
                break '__kf_sw_1;
            }
        },
        4 => '__kf_sw_1: {
            {
                let mut q: *mut vb2_queue = ((data) as *mut vb2_queue);
                if (((((*(q)).r#type) == ((((9 as i32)) as u32)))) || ((((*(q)).r#type) == ((((13 as i32)) as u32))))) {
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: (%s) not allowed for (%s) type\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_output_streaming_state\0".as_ptr()) as *const u8), event_name(event), v4l2_type_name((*(q)).r#type)) };
                        }
                    }
                    return ((16 as i32)).wrapping_neg();
                }
                rc = msm_vidc_start_streaming(inst, q);
                if (rc) != 0 {
                    return rc;
                }
                break '__kf_sw_1;
            }
        },
        5 => '__kf_sw_1: {
            {
                let mut q: *mut vb2_queue = ((data) as *mut vb2_queue);
                if (((((*(q)).r#type) == ((((10 as i32)) as u32)))) || ((((*(q)).r#type) == ((((14 as i32)) as u32))))) {
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: streamoff of (%s) ignored in state (%s)\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_output_streaming_state\0".as_ptr()) as *const u8), v4l2_type_name((*(q)).r#type), state_name((*(inst)).state)) };
                        }
                    }
                    return (0 as i32);
                }
                if (((*(q)).r#type) == ((((13 as i32)) as u32))) {
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: streamoff of (%s) not allowed in state (%s)\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_output_streaming_state\0".as_ptr()) as *const u8), v4l2_type_name((*(q)).r#type), state_name((*(inst)).state)) };
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                }
                if (((*(q)).r#type) != ((((9 as i32)) as u32))) {
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid type %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_output_streaming_state\0".as_ptr()) as *const u8), (*(q)).r#type) };
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                }
                rc = msm_vidc_stop_streaming(inst, q);
                if (rc) != 0 {
                    return rc;
                }
                break '__kf_sw_1;
            }
        },
        6 => '__kf_sw_1: {
            {
                if (((!(is_drc_pending(inst)))) && ((!(is_drain_pending(inst))))) {
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: (%s) not allowed, sub_state (%s)\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_output_streaming_state\0".as_ptr()) as *const u8), event_name(event), (((&raw mut (*(inst)).sub_state_name)) as *mut u8)) };
                        }
                    }
                    return ((16 as i32)).wrapping_neg();
                }
                rc = msm_vidc_start_cmd(inst);
                if (rc) != 0 {
                    return rc;
                }
                break '__kf_sw_1;
            }
        },
        7 => '__kf_sw_1: {
            {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: drain (%s) not allowed, sub state %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_output_streaming_state\0".as_ptr()) as *const u8), event_name(event), (((&raw mut (*(inst)).sub_state_name)) as *mut u8)) };
                    }
                }
                return ((16 as i32)).wrapping_neg();
            }
        },
        _ => '__kf_sw_1: {
            {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: unexpected event %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_output_streaming_state\0".as_ptr()) as *const u8), event_name(event)) };
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
        },
    }
    return rc;
}

// source line 1112
unsafe extern "C" fn msm_vidc_streaming_state(mut inst: *mut msm_vidc_inst, mut event: u32, mut data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = __strict_inst_check(inst, ((b"msm_vidc_streaming_state\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s(): inst was not locked\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_streaming_state\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    match ((event) as i128) {
        8 => '__kf_sw_1: {
            {
                let mut buf: *mut msm_vidc_buffer = ((data) as *mut msm_vidc_buffer);
                if (((((*(buf)).r#type) == ((((3 as i32)) as u32)))) || ((((*(buf)).r#type) == ((((4 as i32)) as u32))))) {
                    print_vidc_buffer((((4 as i32)) as u32), ((b"low \0".as_ptr()) as *const u8), ((b"qbuf deferred\0".as_ptr()) as *const u8), inst, buf);
                    return (0 as i32);
                }
                if (((!(is_input_buffer((*(buf)).r#type)))) && ((!(is_output_buffer((*(buf)).r#type))))) {
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid buf type %u\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_streaming_state\0".as_ptr()) as *const u8), (*(buf)).r#type) };
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                }
                rc = msm_vidc_buf_queue(inst, buf);
                if (rc) != 0 {
                    return rc;
                }
                break '__kf_sw_1;
            }
        },
        3 => '__kf_sw_1: {
            {
                let mut ctrl: *mut v4l2_ctrl = ((data) as *mut v4l2_ctrl);
                let mut cap_id: u32 = msm_vidc_get_cap_id(inst, (*(ctrl)).id);
                if ((cap_id) == ((0 as u32))) {
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid cap_id %u\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_streaming_state\0".as_ptr()) as *const u8), cap_id) };
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                }
                if (!((((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset((cap_id) as isize))).flags) & ((((1 as i32)) as u32)))) != 0)) {
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: cap_id %#x not allowed in state %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_streaming_state\0".as_ptr()) as *const u8), cap_id, state_name((*(inst)).state)) };
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                }
                rc = msm_vidc_s_ctrl(inst, ctrl);
                if (rc) != 0 {
                    return rc;
                }
                break '__kf_sw_1;
            }
        },
        5 => '__kf_sw_1: {
            {
                let mut q: *mut vb2_queue = ((data) as *mut vb2_queue);
                if (((((*(q)).r#type) == ((((14 as i32)) as u32)))) || ((((*(q)).r#type) == ((((13 as i32)) as u32))))) {
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: streamoff of (%s) not allowed in state (%s)\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_streaming_state\0".as_ptr()) as *const u8), v4l2_type_name((*(q)).r#type), state_name((*(inst)).state)) };
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                }
                if (((((*(q)).r#type) != ((((10 as i32)) as u32)))) && ((((*(q)).r#type) != ((((9 as i32)) as u32))))) {
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid type %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_streaming_state\0".as_ptr()) as *const u8), (*(q)).r#type) };
                        }
                    }
                    return ((22 as i32)).wrapping_neg();
                }
                rc = msm_vidc_stop_streaming(inst, q);
                if (rc) != 0 {
                    return rc;
                }
                break '__kf_sw_1;
            }
        },
        6 => '__kf_sw_1: {
            {
                if (((!(is_drc_pending(inst)))) && ((!(is_drain_pending(inst))))) {
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: (%s) not allowed, sub_state (%s)\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_streaming_state\0".as_ptr()) as *const u8), event_name(event), (((&raw mut (*(inst)).sub_state_name)) as *mut u8)) };
                        }
                    }
                    return ((16 as i32)).wrapping_neg();
                }
                rc = msm_vidc_start_cmd(inst);
                if (rc) != 0 {
                    return rc;
                }
                break '__kf_sw_1;
            }
        },
        7 => '__kf_sw_1: {
            {
                if is_sub_state(inst, (((1 as i32)) as u32)) {
                    {
                        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: drain (%s) not allowed, sub_state (%s)\n\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_streaming_state\0".as_ptr()) as *const u8), event_name(event), (((&raw mut (*(inst)).sub_state_name)) as *mut u8)) };
                        }
                    }
                    return ((16 as i32)).wrapping_neg();
                }
                rc = msm_vidc_stop_cmd(inst);
                if (rc) != 0 {
                    return rc;
                }
                break '__kf_sw_1;
            }
        },
        _ => '__kf_sw_1: {
            {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: unexpected event %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_streaming_state\0".as_ptr()) as *const u8), event_name(event)) };
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
        },
    }
    return rc;
}

// source line 1228
unsafe extern "C" fn msm_vidc_close_state(mut inst: *mut msm_vidc_inst, mut event: u32, mut data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = __strict_inst_check(inst, ((b"msm_vidc_close_state\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s(): inst was not locked\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_close_state\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    match ((event) as i128) {
        5 => '__kf_sw_1: {
            {
                let mut q: *mut vb2_queue = ((data) as *mut vb2_queue);
                rc = msm_vidc_stop_streaming(inst, q);
                if (rc) != 0 {
                    return rc;
                }
                break '__kf_sw_1;
            }
        },
        _ => '__kf_sw_1: {
            {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: unexpected event %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_close_state\0".as_ptr()) as *const u8), event_name(event)) };
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
        },
    }
    return rc;
}

// source line 1259
unsafe extern "C" fn msm_vidc_error_state(mut inst: *mut msm_vidc_inst, mut event: u32, mut data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = __strict_inst_check(inst, ((b"msm_vidc_error_state\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s(): inst was not locked\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_error_state\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    match ((event) as i128) {
        5 => '__kf_sw_1: {
            {
                let mut q: *mut vb2_queue = ((data) as *mut vb2_queue);
                rc = msm_vidc_stop_streaming(inst, q);
                if (rc) != 0 {
                    return rc;
                }
                break '__kf_sw_1;
            }
        },
        _ => '__kf_sw_1: {
            {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: unexpected event %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_error_state\0".as_ptr()) as *const u8), event_name(event)) };
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
        },
    }
    return rc;
}

// source line 1296
unsafe extern "C" fn msm_vidc_get_state_handle(mut inst: *mut msm_vidc_inst, mut req_state: u32) -> *mut msm_vidc_state_handle {
    let mut cnt: i32 = 0 as i32;
    let mut inst_state_handle: *mut msm_vidc_state_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_state_handle);
    static mut state_handle: [msm_vidc_state_handle; 6] = unsafe { { let mut __init: [msm_vidc_state_handle; 6] = core::mem::zeroed();
__init[0].state = (0 as u32);
__init[0].handle = Some(msm_vidc_open_state);
__init[1].state = (((1 as i32)) as u32);
__init[1].handle = Some(msm_vidc_input_streaming_state);
__init[2].state = (((2 as i32)) as u32);
__init[2].handle = Some(msm_vidc_output_streaming_state);
__init[3].state = (((3 as i32)) as u32);
__init[3].handle = Some(msm_vidc_streaming_state);
__init[4].state = (((4 as i32)) as u32);
__init[4].handle = Some(msm_vidc_close_state);
__init[5].state = (((5 as i32)) as u32);
__init[5].handle = Some(msm_vidc_error_state);
__init } };
    {
        cnt = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old }; }
            if !(((((cnt) as u64)) < ((6 as u64)))) { break '__kf_loop_1; }
            if ((((*((((&raw mut (state_handle))) as *mut msm_vidc_state_handle)).wrapping_offset((cnt) as isize))).state) == (req_state)) {
                inst_state_handle = (((((((&raw mut (state_handle))) as *mut msm_vidc_state_handle)).wrapping_offset((cnt) as isize))) as *mut msm_vidc_state_handle);
                break '__kf_loop_1;
            }
        }
    }
    if ((((cnt) as u64)) == ((6 as u64))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid state %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_get_state_handle\0".as_ptr()) as *const u8), state_name(req_state)) };
            }
        }
        return inst_state_handle;
    }
    return inst_state_handle;
}

// source line 1327
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_update_state(mut inst: *mut msm_vidc_inst, mut request_state: u32, mut func: *const u8) -> i32 {
    let mut state_handle: *mut msm_vidc_state_handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_state_handle);
    let mut rc: i32 = (0 as i32);
    state_handle = msm_vidc_get_state_handle(inst, request_state);
    if (!(!(state_handle).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((request_state) == ((((5 as i32)) as u32))) {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: state changed to %s from %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), func, state_name(request_state), state_name((*(inst)).state)) };
        }
    } else {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: state changed to %s from %s\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), func, state_name(request_state), state_name((*(inst)).state)) };
        }
    }
    trace_msm_vidc_common_state_change(inst, func, state_name((*(inst)).state), state_name(request_state));
    (*(inst)).state = (*(state_handle)).state;
    (*(inst)).event_handle = (*(state_handle)).handle;
    return rc;
}

// source line 1355
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_change_state(mut inst: *mut msm_vidc_inst, mut request_state: u32, mut func: *const u8) -> i32 {
    let mut allow: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    if is_session_error(inst) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: inst is in bad state, can not change state to %s\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), func, state_name(request_state)) };
            }
        }
        return (0 as i32);
    }
    if (((*(inst)).state) == (request_state)) {
        return (0 as i32);
    }
    allow = msm_vidc_allow_state_change(inst, request_state);
    if ((allow) != ((((1 as i32)) as u32))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: %s state change %s -> %s\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), func, allow_name(allow), state_name((*(inst)).state), state_name(request_state)) };
            }
        }
        return (if ((allow) == ((0 as u32))) { ((22 as i32)).wrapping_neg() } else { (0 as i32) });
    }
    rc = msm_vidc_update_state(inst, request_state, func);
    if (rc) != 0 {
        return rc;
    }
    return (0 as i32);
}

// source line 1395
unsafe extern "C" fn msm_vidc_set_sub_state(mut inst: *mut msm_vidc_inst, mut sub_state: u32, mut func: *const u8) -> i32 {
    let mut sub_state_name: [u8; 128] = core::mem::zeroed::<[u8; 128]>();
    let mut cnt: i32 = 0 as i32;
    let mut rc: i32 = (0 as i32);
    static mut sub_state_allow: [msm_vidc_sub_state_allow; 8] = unsafe { { let mut __init: [msm_vidc_sub_state_allow; 8] = core::mem::zeroed();
__init[0].state = (0 as u32);
__init[0].allow = (0 as u32);
__init[0].sub_state_mask = (((63 as i32)) as u32);
__init[1].state = (((1 as i32)) as u32);
__init[1].allow = (0 as u32);
__init[1].sub_state_mask = (((44 as i32)) as u32);
__init[2].state = (((1 as i32)) as u32);
__init[2].allow = (((1 as i32)) as u32);
__init[2].sub_state_mask = (((83 as i32)) as u32);
__init[3].state = (((2 as i32)) as u32);
__init[3].allow = (0 as u32);
__init[3].sub_state_mask = (((19 as i32)) as u32);
__init[4].state = (((2 as i32)) as u32);
__init[4].allow = (((1 as i32)) as u32);
__init[4].sub_state_mask = (((44 as i32)) as u32);
__init[5].state = (((3 as i32)) as u32);
__init[5].allow = (((1 as i32)) as u32);
__init[5].sub_state_mask = (((63 as i32)) as u32);
__init[6].state = (((4 as i32)) as u32);
__init[6].allow = (((1 as i32)) as u32);
__init[6].sub_state_mask = (((63 as i32)) as u32);
__init[7].state = (((5 as i32)) as u32);
__init[7].allow = (((1 as i32)) as u32);
__init[7].sub_state_mask = (((63 as i32)) as u32);
__init } };
    if (!((sub_state) != 0)) {
        return (0 as i32);
    }
    {
        cnt = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old }; }
            if !(((((cnt) as u64)) < ((8 as u64)))) { break '__kf_loop_1; }
            if ((((*((((&raw mut (sub_state_allow))) as *mut msm_vidc_sub_state_allow)).wrapping_offset((cnt) as isize))).state) != ((*(inst)).state)) {
                continue '__kf_loop_1;
            }
            if ((((*((((&raw mut (sub_state_allow))) as *mut msm_vidc_sub_state_allow)).wrapping_offset((cnt) as isize))).allow) != ((0 as u32))) {
                continue '__kf_loop_1;
            }
            if (((((*((((&raw mut (sub_state_allow))) as *mut msm_vidc_sub_state_allow)).wrapping_offset((cnt) as isize))).sub_state_mask) & (sub_state))) != 0 {
                prepare_sub_state_name(sub_state, (((&raw mut (sub_state_name))) as *mut u8), (((128u64)) as u32));
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: state (%s), disallow substate (%s)\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), func, state_name((*(inst)).state), (((&raw mut (sub_state_name))) as *mut u8)) };
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    {
        cnt = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old }; }
            if !(((((cnt) as u64)) < ((8 as u64)))) { break '__kf_loop_2; }
            if ((((*((((&raw mut (sub_state_allow))) as *mut msm_vidc_sub_state_allow)).wrapping_offset((cnt) as isize))).state) != ((*(inst)).state)) {
                continue '__kf_loop_2;
            }
            if ((((*((((&raw mut (sub_state_allow))) as *mut msm_vidc_sub_state_allow)).wrapping_offset((cnt) as isize))).allow) != ((((4 as i32)) as u32))) {
                continue '__kf_loop_2;
            }
            if (((((*((((&raw mut (sub_state_allow))) as *mut msm_vidc_sub_state_allow)).wrapping_offset((cnt) as isize))).sub_state_mask) & (sub_state))) != 0 {
                prepare_sub_state_name(sub_state, (((&raw mut (sub_state_name))) as *mut u8), (((128u64)) as u32));
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: state (%s), ignore substate (%s)\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), func, state_name((*(inst)).state), (((&raw mut (sub_state_name))) as *mut u8)) };
                    }
                }
                { let __old = sub_state; let __nv = (__old & ((!(((((*((((&raw mut (sub_state_allow))) as *mut msm_vidc_sub_state_allow)).wrapping_offset((cnt) as isize))).sub_state_mask) & (sub_state)))))); sub_state = __nv; __nv };
                break '__kf_loop_2;
            }
        }
    }
    {
        cnt = (0 as i32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old }; }
            if !(((((cnt) as u64)) < ((8 as u64)))) { break '__kf_loop_3; }
            if ((((*((((&raw mut (sub_state_allow))) as *mut msm_vidc_sub_state_allow)).wrapping_offset((cnt) as isize))).state) != ((*(inst)).state)) {
                continue '__kf_loop_3;
            }
            if ((((*((((&raw mut (sub_state_allow))) as *mut msm_vidc_sub_state_allow)).wrapping_offset((cnt) as isize))).allow) != ((((1 as i32)) as u32))) {
                continue '__kf_loop_3;
            }
            if ((((((*((((&raw mut (sub_state_allow))) as *mut msm_vidc_sub_state_allow)).wrapping_offset((cnt) as isize))).sub_state_mask) & (sub_state))) != (sub_state)) {
                prepare_sub_state_name(sub_state, (((&raw mut (sub_state_name))) as *mut u8), (((128u64)) as u32));
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: state (%s), not all substates allowed (%s)\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), func, state_name((*(inst)).state), (((&raw mut (sub_state_name))) as *mut u8)) };
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    { let __lp = ((&raw mut (*(inst)).sub_state)) as *mut u32; let __old = *__lp; let __nv = (__old | (sub_state)); *__lp = __nv; __nv };
    return rc;
}

// source line 1513
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_change_sub_state(mut inst: *mut msm_vidc_inst, mut clear_sub_state: u32, mut set_sub_state: u32, mut func: *const u8) -> i32 {
    let mut prev_sub_state: u32 = 0 as u32;
    let mut rc: i32 = (0 as i32);
    if is_session_error(inst) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: inst is in bad state, can not change sub state\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), func) };
            }
        }
        return (0 as i32);
    }
    if (((!((clear_sub_state) != 0))) && ((!((set_sub_state) != 0)))) {
        return (0 as i32);
    }
    if (((((((clear_sub_state) & (set_sub_state))) != 0) || (((set_sub_state) > ((((127 as i32)) as u32)))))) || (((clear_sub_state) > ((((127 as i32)) as u32))))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid sub states to clear %#x or set %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), func, clear_sub_state, set_sub_state) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    prev_sub_state = (*(inst)).sub_state;
    rc = msm_vidc_set_sub_state(inst, set_sub_state, ((b"msm_vidc_change_sub_state\0".as_ptr()) as *const u8));
    if (rc) != 0 {
        return rc;
    }
    { let __lp = ((&raw mut (*(inst)).sub_state)) as *mut u32; let __old = *__lp; let __nv = (__old & ((!(clear_sub_state)))); *__lp = __nv; __nv };
    if (((*(inst)).sub_state) != (prev_sub_state)) {
        rc = prepare_sub_state_name((*(inst)).sub_state, (((&raw mut (*(inst)).sub_state_name)) as *mut u8), (((128u64)) as u32));
        if (!((rc) != 0)) {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: state %s and sub state changed to %s\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), func, state_name((*(inst)).state), (((&raw mut (*(inst)).sub_state_name)) as *mut u8)) };
            }
        }
    }
    return (0 as i32);
}

