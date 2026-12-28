// ===========================================================================
// LAYER 1: Module Core Logic — wlan_sm_engine
// Source: qcom/opensource/wlan/qca-wifi-host-cmn/umac/cmn_services/sm_engine/src/wlan_sm_engine.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_sm_dispatch: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_sm_dispatch ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_sm_transition_to: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_sm_transition_to ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_sm_create: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_sm_create ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_sm_delete: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_sm_delete ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_sm_get_current_state: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_sm_get_current_state ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_wlan_sm_get_current_state_name: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad wlan_sm_get_current_state_name ; .previous");

// source line 31
unsafe extern "C" fn wlan_sm_get_state_substate_info(mut sm: *mut wlan_sm, mut state: u8, mut cur_state: *mut u8, mut cur_sub_state: *mut u8) {
    let mut state_info: *mut wlan_sm_state_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_sm_state_info);
    if (((!(!(cur_state).is_null()))) || ((!(!(cur_sub_state).is_null())))) {
        return;
    }
    state_info = (*(sm)).state_info;
    if ((((((*(state_info).wrapping_offset((state) as isize))).parent_state) as i32)) != ((255 as i32))) {
        (*(cur_state)) = ((*(state_info).wrapping_offset((state) as isize))).parent_state;
    } else {
        (*(cur_state)) = state;
    }
    if ((((((*(state_info).wrapping_offset((state) as isize))).parent_state) as i32)) != ((255 as i32))) {
        (*(cur_sub_state)) = state;
    } else {
        (*(cur_sub_state)) = (0 as u8);
    }
}

// source line 55
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_sm_dispatch(mut sm: *mut wlan_sm, mut event: u16, mut event_data_len: u16, mut event_data: *mut core::ffi::c_void) -> u32 {
    let mut event_handled: bool = ((0 as i32)) != 0;
    let mut state: u8 = 0 as u8;
    let mut event_name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut cur_state: u8 = 0 as u8;
    let mut cur_sub_st: u8 = 0 as u8;
    if (!(!(sm).is_null())) {
        qdf_trace_msg((((103 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SM is NULL\0".as_ptr()) as *const u8), ((b"wlan_sm_dispatch\0".as_ptr()) as *const u8));
        return (((16 as i32)) as u32);
    }
    state = (*(sm)).cur_state;
    wlan_sm_get_state_substate_info(sm, state, (((&raw mut (cur_state))) as *mut u8), (((&raw mut (cur_sub_st))) as *mut u8));
    if ((((event) as i32)) == ((255 as i32))) {
        qdf_trace_msg((((103 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s: invalid event %d\0".as_ptr()) as *const u8), ((b"wlan_sm_dispatch\0".as_ptr()) as *const u8), (((&raw mut (*(sm)).name)) as *mut u8), ((event) as i32));
        return (((16 as i32)) as u32);
    }
    (*(sm)).last_event = ((event) as u8);
    wlan_sm_save_history(sm, (((2 as i32)) as u32), (*(sm)).cur_state, (*(sm)).cur_state, event);
    if !((*(sm)).event_names).is_null() {
        if ((((event) as u32)) < ((*(sm)).num_event_names)) {
            event_name = (*((*(sm)).event_names).wrapping_offset((event) as isize));
        }
        __qdf_trace_noop((((103 as i32)) as u32), ((b"%s: %s-%s, %s\0".as_ptr()) as *const u8), (((&raw mut (*(sm)).name)) as *mut u8), ((*((*(sm)).state_info).wrapping_offset((cur_state) as isize))).name, (if (((cur_sub_st) as i32)) != 0 { ((*((*(sm)).state_info).wrapping_offset((cur_sub_st) as isize))).name } else { ((b"IDLE\0".as_ptr()) as *const u8) }), (if !(event_name).is_null() { event_name } else { ((b"UNKNOWN_EVENT\0".as_ptr()) as *const u8) }));
    } else {
        __qdf_trace_noop((((103 as i32)) as u32), ((b"%s: %s ev [%d]\0".as_ptr()) as *const u8), (((&raw mut (*(sm)).name)) as *mut u8), ((*((*(sm)).state_info).wrapping_offset((state) as isize))).name, ((event) as i32));
    }
    if ((((state) as i32)) != ((255 as i32))) {
        event_handled = ((((*((*(sm)).state_info).wrapping_offset((state) as isize))).wlan_sm_event).unwrap_unchecked())((*(sm)).ctx, event, event_data_len, event_data);
        if (!(event_handled)) {
            qdf_trace_msg((((103 as i32)) as u32), (((4 as i32)) as u32), ((b"%s: event %d not handled in state %s\0".as_ptr()) as *const u8), (((&raw mut (*(sm)).name)) as *mut u8), ((event) as i32), ((*((*(sm)).state_info).wrapping_offset(((*(sm)).cur_state) as isize))).name);
            return (((4 as i32)) as u32);
        }
    }
    return (0 as u32);
}

// source line 110
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_sm_transition_to(mut sm: *mut wlan_sm, mut state: u8) {
    let mut state_info: *mut wlan_sm_state_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_sm_state_info);
    let mut new_state: u8 = 0 as u8;
    let mut old_state: u8 = 0 as u8;
    let mut new_sub_st: u8 = 0 as u8;
    let mut ol_sub_st: u8 = 0 as u8;
    let mut cur_state: u8 = 0 as u8;
    if (!(!(sm).is_null())) {
        qdf_trace_msg((((103 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: SM is NULL\0".as_ptr()) as *const u8), ((b"wlan_sm_transition_to\0".as_ptr()) as *const u8));
        return;
    }
    state_info = (*(sm)).state_info;
    cur_state = (*(sm)).cur_state;
    if (qdf_atomic_read((((&raw mut (*(sm)).in_state_transition)) as *mut atomic_t))) != 0 {
        qdf_trace_msg((((103 as i32)) as u32), (((1 as i32)) as u32), ((b"%s: %s: can not call state transition from entry/exit routines\0".as_ptr()) as *const u8), ((b"wlan_sm_transition_to\0".as_ptr()) as *const u8), (((&raw mut (*(sm)).name)) as *mut u8));
        {
            {
            }
        }
        return;
    }
    qdf_atomic_set((((&raw mut (*(sm)).in_state_transition)) as *mut atomic_t), (1 as i32));
    wlan_sm_save_history(sm, (((1 as i32)) as u32), (*(sm)).cur_state, state, (((255 as i32)) as u16));
    if ((((((((state) as i32)) == ((255 as i32)))) || (((((state) as i32)) >= ((200 as i32)))))) || (((((state) as i32)) >= ((((*(sm)).num_states) as i32))))) {
        qdf_trace_msg((((103 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s: to state %d needs to be a valid state current_state=%d\0".as_ptr()) as *const u8), ((b"wlan_sm_transition_to\0".as_ptr()) as *const u8), (((&raw mut (*(sm)).name)) as *mut u8), ((cur_state) as i32), ((state) as i32));
        return;
    }
    wlan_sm_get_state_substate_info(sm, cur_state, (((&raw mut (old_state))) as *mut u8), (((&raw mut (ol_sub_st))) as *mut u8));
    wlan_sm_get_state_substate_info(sm, state, (((&raw mut (new_state))) as *mut u8), (((&raw mut (new_sub_st))) as *mut u8));
    __qdf_trace_noop((((103 as i32)) as u32), ((b"%s: %s > %s, %s > %s\0".as_ptr()) as *const u8), (((&raw mut (*(sm)).name)) as *mut u8), ((*(state_info).wrapping_offset((old_state) as isize))).name, ((*(state_info).wrapping_offset((new_state) as isize))).name, (if (((ol_sub_st) as i32)) != 0 { ((*(state_info).wrapping_offset((ol_sub_st) as isize))).name } else { ((b"IDLE\0".as_ptr()) as *const u8) }), (if (((new_sub_st) as i32)) != 0 { ((*(state_info).wrapping_offset((new_sub_st) as isize))).name } else { ((b"IDLE\0".as_ptr()) as *const u8) }));
    '__kf_loop_1: while ((((cur_state) as i32)) != ((255 as i32))) {
        if (((*(state_info).wrapping_offset((cur_state) as isize))).wlan_sm_exit).is_some() {
            ((((*(state_info).wrapping_offset((cur_state) as isize))).wlan_sm_exit).unwrap_unchecked())((*(sm)).ctx);
        }
        cur_state = ((*(state_info).wrapping_offset((cur_state) as isize))).parent_state;
    }
    cur_state = state;
    '__kf_loop_2: while ((((cur_state) as i32)) != ((255 as i32))) {
        if (((*(state_info).wrapping_offset((cur_state) as isize))).wlan_sm_entry).is_some() {
            ((((*(state_info).wrapping_offset((cur_state) as isize))).wlan_sm_entry).unwrap_unchecked())((*(sm)).ctx);
        }
        (*(sm)).cur_state = cur_state;
        cur_state = ((*(state_info).wrapping_offset((cur_state) as isize))).initial_substate;
        if ((((cur_state) as i32)) != ((255 as i32))) {
            __qdf_trace_noop((((103 as i32)) as u32), ((b"%s: Initial sub state %s\0".as_ptr()) as *const u8), (((&raw mut (*(sm)).name)) as *mut u8), ((*(state_info).wrapping_offset((cur_state) as isize))).name);
        }
    }
    qdf_atomic_set((((&raw mut (*(sm)).in_state_transition)) as *mut atomic_t), (0 as i32));
}

// source line 198
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_sm_reset(mut sm: *mut wlan_sm, mut init_state: u8) {
    (*(sm)).cur_state = init_state;
}

// source line 203
unsafe extern "C" fn wlan_sm_validate_state_info(mut name: *const u8, mut state_info: *const wlan_sm_state_info, mut i: u8) -> u32 {
    let mut state_visited: [bool; 200] = { let mut __init: [bool; 200] = core::mem::zeroed();
__init[0] = ((0 as i32)) != 0;
__init };
    let mut state: u8 = 0 as u8;
    let mut next_state: u8 = 0 as u8;
    if ((((((((*(state_info).wrapping_offset((i) as isize))).state) as i32)) >= ((200 as i32)))) || (((((((*(state_info).wrapping_offset((i) as isize))).state) as i32)) != (((i) as i32))))) {
        qdf_trace_msg((((103 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s: entry %d has invalid state %d\0".as_ptr()) as *const u8), ((b"wlan_sm_validate_state_info\0".as_ptr()) as *const u8), name, ((i) as i32), ((((*(state_info).wrapping_offset((i) as isize))).state) as i32));
        return (((16 as i32)) as u32);
    }
    state = ((*(state_info).wrapping_offset((i) as isize))).state;
    '__kf_loop_1: while ((((state) as i32)) != ((255 as i32))) {
        if (*((((&raw mut (state_visited))) as *mut bool)).wrapping_offset((state) as isize)) {
            qdf_trace_msg((((103 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s: detected a loop with entry %d\0".as_ptr()) as *const u8), ((b"wlan_sm_validate_state_info\0".as_ptr()) as *const u8), name, ((i) as i32));
            return (((16 as i32)) as u32);
        }
        (*((((&raw mut (state_visited))) as *mut bool)).wrapping_offset((state) as isize)) = ((1 as i32)) != 0;
        next_state = ((*(state_info).wrapping_offset((state) as isize))).parent_state;
        if ((((next_state) as i32)) != ((255 as i32))) {
            if (!((((*(state_info).wrapping_offset((next_state) as isize))).has_substates) != 0)) {
                qdf_trace_msg((((103 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s: state %d is marked as parent of %d but is not a super state\0".as_ptr()) as *const u8), ((b"wlan_sm_validate_state_info\0".as_ptr()) as *const u8), name, ((next_state) as i32), ((state) as i32));
                return (((16 as i32)) as u32);
            }
        }
        state = next_state;
    }
    return (0 as u32);
}

// source line 244
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_sm_create(mut name: *const u8, mut ctx: *mut core::ffi::c_void, mut init_state: u8, mut state_info: *mut wlan_sm_state_info, mut num_states: u8, mut event_names: *mut *const u8, mut num_event_names: u32) -> *mut wlan_sm {
    let mut sm: *mut wlan_sm = (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_sm);
    let mut i: u32 = 0 as u32;
    if ((((num_states) as i32)) > ((200 as i32))) {
        qdf_trace_msg((((103 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s: Num states exceeded\0".as_ptr()) as *const u8), ((b"wlan_sm_create\0".as_ptr()) as *const u8), name);
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_sm);
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((i) < (((num_states) as u32)))) { break '__kf_loop_1; }
            if ((wlan_sm_validate_state_info(name, ((state_info) as *const wlan_sm_state_info), ((i) as u8))) != ((0 as u32))) {
                qdf_trace_msg((((103 as i32)) as u32), (((2 as i32)) as u32), ((b"%s: %s: states validation failed\0".as_ptr()) as *const u8), ((b"wlan_sm_create\0".as_ptr()) as *const u8), name);
                return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_sm);
            }
        }
    }
    sm = ((__qdf_mem_malloc((112u64), ((b"wlan_sm_create\0".as_ptr()) as *const u8), (((272 as i32)) as u32))) as *mut wlan_sm);
    if (!(!(sm).is_null())) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut wlan_sm);
    }
    wlan_sm_history_init(sm);
    (*(sm)).cur_state = init_state;
    (*(sm)).num_states = num_states;
    (*(sm)).state_info = state_info;
    (*(sm)).ctx = ctx;
    (*(sm)).last_event = (((255 as i32)) as u8);
    qdf_atomic_set((((&raw mut (*(sm)).in_state_transition)) as *mut atomic_t), (0 as i32));
    (*(sm)).event_names = event_names;
    (*(sm)).num_event_names = num_event_names;
    qdf_str_lcopy((((&raw mut (*(sm)).name)) as *mut u8), name, (((64 as i32)) as u32));
    __qdf_trace_noop((((103 as i32)) as u32), ((b"%s: sm creation successful\0".as_ptr()) as *const u8), name);
    return sm;
}

// source line 296
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_sm_delete(mut sm: *mut wlan_sm) {
    wlan_sm_history_delete(sm);
    __qdf_mem_free(((sm) as *mut core::ffi::c_void));
}

// source line 304
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_sm_get_lastevent(mut sm: *mut wlan_sm) -> u8 {
    return (*(sm)).last_event;
}

// source line 309
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_sm_get_current_state(mut sm: *mut wlan_sm) -> u8 {
    return (*(sm)).cur_state;
}

// source line 316
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_sm_get_state_name(mut sm: *mut wlan_sm, mut state: u8) -> *const u8 {
    return ((*((*(sm)).state_info).wrapping_offset((state) as isize))).name;
}

// source line 321
#[unsafe(no_mangle)]
pub unsafe extern "C" fn wlan_sm_get_current_state_name(mut sm: *mut wlan_sm) -> *const u8 {
    return ((*((*(sm)).state_info).wrapping_offset(((*(sm)).cur_state) as isize))).name;
}

