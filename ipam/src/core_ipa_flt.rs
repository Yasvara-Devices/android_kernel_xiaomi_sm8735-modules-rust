// ===========================================================================
// LAYER 1: Module Core Logic — ipa_flt
// Source: qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipa_flt.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 41
unsafe extern "C" fn ipa3_generate_flt_hw_rule(mut ip: u32, mut entry: *mut ipa3_flt_entry, mut buf: *mut u8) -> i32 {
    let mut gen_params: ipahal_flt_rule_gen_params = core::mem::zeroed::<ipahal_flt_rule_gen_params>();
    let mut res: i32 = (0 as i32);
    memset((((((&raw mut (gen_params))) as *mut ipahal_flt_rule_gen_params)) as *mut core::ffi::c_void), (0 as i32), (32u64));
    if (((*(entry)).rule).hashable) != 0 {
        if ((((((((((*(entry)).rule).attrib).attrib_mask) as u64)) & ((134217728 as u64)))) != 0) && ((!((((*(entry)).rule).eq_attrib_type) != 0)))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_generate_flt_hw_rule\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d PURE_ACK rule atrb used with hash rule\n\0".as_ptr()) as *const u8), ((b"ipa3_generate_flt_hw_rule\0".as_ptr()) as *const u8), (52 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d PURE_ACK rule atrb used with hash rule\n\0".as_ptr()) as *const u8), ((b"ipa3_generate_flt_hw_rule\0".as_ptr()) as *const u8), (52 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d PURE_ACK rule atrb used with hash rule\n\0".as_ptr()) as *const u8), ((b"ipa3_generate_flt_hw_rule\0".as_ptr()) as *const u8), (52 as i32));
                        }
                    }
                }
            }
            (0 as i32);
            return ((1 as i32)).wrapping_neg();
        }
        if (((((((*(ipa3_ctx)).ipa_hw_type) >= ((((17 as i32)) as u32)))) && ((((((*(entry)).rule).eq_attrib_type) as i32)) != 0))) && (((((((*(entry)).rule).eq_attrib).tos_eq_present) as i32)) != 0)) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_generate_flt_hw_rule\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d PURE_ACK rule eq used with hash rule\n\0".as_ptr()) as *const u8), ((b"ipa3_generate_flt_hw_rule\0".as_ptr()) as *const u8), (64 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d PURE_ACK rule eq used with hash rule\n\0".as_ptr()) as *const u8), ((b"ipa3_generate_flt_hw_rule\0".as_ptr()) as *const u8), (64 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d PURE_ACK rule eq used with hash rule\n\0".as_ptr()) as *const u8), ((b"ipa3_generate_flt_hw_rule\0".as_ptr()) as *const u8), (64 as i32));
                        }
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
    }
    (gen_params).ipt = ip;
    if ((!((*(entry)).rt_tbl).is_null()) && ((!(ipa3_check_idr_if_freed((((*(entry)).rt_tbl) as *mut core::ffi::c_void)))))) {
        (gen_params).rt_tbl_idx = (*((*(entry)).rt_tbl)).idx;
    } else {
        (gen_params).rt_tbl_idx = ((*(entry)).rule).rt_tbl_idx;
    }
    (gen_params).priority = (((*(entry)).prio) as u32);
    (gen_params).id = (((*(entry)).rule_id) as u32);
    (gen_params).rule = (((((&raw mut (*(entry)).rule)) as *mut ipa_flt_rule_i)) as *const ipa_flt_rule_i);
    (gen_params).cnt_idx = (*(entry)).cnt_idx;
    res = ipahal_flt_generate_hw_rule((((&raw mut (gen_params))) as *mut ipahal_flt_rule_gen_params), (((&raw mut (*(entry)).hw_len)) as *mut u32), buf);
    if (res) != 0 {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_generate_flt_hw_rule\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d failed to generate flt h/w rule\n\0".as_ptr()) as *const u8), ((b"ipa3_generate_flt_hw_rule\0".as_ptr()) as *const u8), (82 as i32)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to generate flt h/w rule\n\0".as_ptr()) as *const u8), ((b"ipa3_generate_flt_hw_rule\0".as_ptr()) as *const u8), (82 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to generate flt h/w rule\n\0".as_ptr()) as *const u8), ((b"ipa3_generate_flt_hw_rule\0".as_ptr()) as *const u8), (82 as i32));
                    }
                }
            }
        }
        return res;
    }
    return (0 as i32);
}

// source line 89
unsafe extern "C" fn __ipa_reap_sys_flt_tbls(mut ip: u32, mut rlt: u32) {
    let mut tbl: *mut ipa3_flt_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_flt_tbl);
    let mut i: i32 = 0 as i32;
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d reaping sys flt tbls ip=%d rlt=%d\n\0".as_ptr()) as *const u8), ((b"__ipa_reap_sys_flt_tbls\0".as_ptr()) as *const u8), (94 as i32), ip, rlt);
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(ipa3_ctx)).ipa_num_pipes))) { break '__kf_loop_1; }
            if (!(ipa_is_ep_support_flt(i))) {
                continue '__kf_loop_1;
            }
            tbl = (((((((((((&raw mut (*(ipa3_ctx)).flt_tbl)) as *mut [ipa3_flt_tbl; 2])).wrapping_offset((i) as isize))) as *mut ipa3_flt_tbl)).wrapping_offset((ip) as isize))) as *mut ipa3_flt_tbl);
            if (((*((((&raw mut (*(tbl)).prev_mem)) as *mut ipa_mem_buffer)).wrapping_offset((rlt) as isize))).phys_base) != 0 {
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d reaping flt tbl (prev) pipe=%d\n\0".as_ptr()) as *const u8), ((b"__ipa_reap_sys_flt_tbls\0".as_ptr()) as *const u8), (102 as i32), i);
                        }
                    }
                }
                ipahal_free_dma_mem((((((((&raw mut (*(tbl)).prev_mem)) as *mut ipa_mem_buffer)).wrapping_offset((rlt) as isize))) as *mut ipa_mem_buffer));
            }
            if (list_empty((((((&raw mut (*(tbl)).head_flt_rule_list)) as *mut list_head)) as *const list_head))) != 0 {
                if (((*((((&raw mut (*(tbl)).curr_mem)) as *mut ipa_mem_buffer)).wrapping_offset((rlt) as isize))).phys_base) != 0 {
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d reaping flt tbl (curr) pipe=%d\n\0".as_ptr()) as *const u8), ((b"__ipa_reap_sys_flt_tbls\0".as_ptr()) as *const u8), (109 as i32), i);
                            }
                        }
                    }
                    ipahal_free_dma_mem((((((((&raw mut (*(tbl)).curr_mem)) as *mut ipa_mem_buffer)).wrapping_offset((rlt) as isize))) as *mut ipa_mem_buffer));
                }
            }
        }
    }
}

// source line 126
unsafe extern "C" fn ipa_prep_flt_tbl_for_cmt(mut ip: u32, mut tbl: *mut ipa3_flt_tbl, mut pipe_idx: i32) -> i32 {
    let mut entry: *mut ipa3_flt_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_flt_entry);
    let mut prio_i: i32 = 0 as i32;
    let mut max_prio: i32 = 0 as i32;
    let mut hdr_width: u32 = 0 as u32;
    (*((((&raw mut (*(tbl)).sz)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (0 as u32);
    (*((((&raw mut (*(tbl)).sz)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (0 as u32);
    max_prio = ipahal_get_rule_max_priority();
    prio_i = max_prio;
    {
        entry = { {
}
((((((((*((((&raw mut (*(tbl)).head_flt_rule_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_flt_entry) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut ipa3_flt_entry = { {
}
(((((((((*(entry)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_flt_entry) }; entry = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*(tbl)).head_flt_rule_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(entry)).rule).max_prio) != 0 {
                (*(entry)).prio = ((max_prio) as u16);
            } else {
                if (ipahal_rule_decrease_priority((((&raw mut (prio_i))) as *mut i32))) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d cannot decrease rule priority - %d\n\0".as_ptr()) as *const u8), ((b"ipa_prep_flt_tbl_for_cmt\0".as_ptr()) as *const u8), (147 as i32), prio_i) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d cannot decrease rule priority - %d\n\0".as_ptr()) as *const u8), ((b"ipa_prep_flt_tbl_for_cmt\0".as_ptr()) as *const u8), (147 as i32), prio_i);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d cannot decrease rule priority - %d\n\0".as_ptr()) as *const u8), ((b"ipa_prep_flt_tbl_for_cmt\0".as_ptr()) as *const u8), (147 as i32), prio_i);
                                }
                            }
                        }
                    }
                    return ((1 as i32)).wrapping_neg();
                }
                (*(entry)).prio = ((prio_i) as u16);
            }
            if (ipa3_generate_flt_hw_rule(ip, entry, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d failed to calculate HW FLT rule size\n\0".as_ptr()) as *const u8), ((b"ipa_prep_flt_tbl_for_cmt\0".as_ptr()) as *const u8), (154 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to calculate HW FLT rule size\n\0".as_ptr()) as *const u8), ((b"ipa_prep_flt_tbl_for_cmt\0".as_ptr()) as *const u8), (154 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to calculate HW FLT rule size\n\0".as_ptr()) as *const u8), ((b"ipa_prep_flt_tbl_for_cmt\0".as_ptr()) as *const u8), (154 as i32));
                            }
                        }
                    }
                }
                return ((1 as i32)).wrapping_neg();
            }
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d pipe %d rule_id(handle) %u hw_len %d priority %u\n\0".as_ptr()) as *const u8), ((b"ipa_prep_flt_tbl_for_cmt\0".as_ptr()) as *const u8), (158 as i32), pipe_idx, (((*(entry)).rule_id) as i32), (*(entry)).hw_len, (((*(entry)).prio) as i32));
                    }
                }
            }
            if (((*(entry)).rule).hashable) != 0 {
                { let __lp = ((((((&raw mut (*(tbl)).sz)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(entry)).hw_len); *__lp = __nv; __nv };
            } else {
                { let __lp = ((((((&raw mut (*(tbl)).sz)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*(entry)).hw_len); *__lp = __nv; __nv };
            }
        }
    }
    if (((((*((((&raw mut (*(tbl)).sz)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))).wrapping_add((*((((&raw mut (*(tbl)).sz)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))))) == ((0 as u32))) {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d flt tbl pipe %d is with zero total size\n\0".as_ptr()) as *const u8), ((b"ipa_prep_flt_tbl_for_cmt\0".as_ptr()) as *const u8), (169 as i32), pipe_idx);
                }
            }
        }
        return (0 as i32);
    }
    hdr_width = ipahal_get_hw_tbl_hdr_width();
    if ((*((((&raw mut (*(tbl)).sz)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) != 0 {
        { let __lp = ((((((&raw mut (*(tbl)).sz)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(hdr_width); *__lp = __nv; __nv };
    }
    if ((*((((&raw mut (*(tbl)).sz)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) != 0 {
        { let __lp = ((((((&raw mut (*(tbl)).sz)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(hdr_width); *__lp = __nv; __nv };
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d FLT tbl pipe idx %d hash sz %u non-hash sz %u\n\0".as_ptr()) as *const u8), ((b"ipa_prep_flt_tbl_for_cmt\0".as_ptr()) as *const u8), (182 as i32), pipe_idx, (*((((&raw mut (*(tbl)).sz)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(tbl)).sz)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
            }
        }
    }
    return (0 as i32);
}

// source line 202
unsafe extern "C" fn ipa_translate_flt_tbl_to_hw_fmt(mut ip: u32, mut rlt: u32, mut base: *mut u8, mut hdr: *mut u8, mut body_ofst: u32) -> i32 {
    let mut offset: u64 = 0 as u64;
    let mut body_i: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut res: i32 = 0 as i32;
    let mut entry: *mut ipa3_flt_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_flt_entry);
    let mut tbl_mem_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut tbl_mem: ipa_mem_buffer = core::mem::zeroed::<ipa_mem_buffer>();
    let mut tbl: *mut ipa3_flt_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_flt_tbl);
    let mut i: i32 = 0 as i32;
    let mut hdr_idx: i32 = 0 as i32;
    let mut __ret_warn_on: i32 = 0 as i32;
    '__lbl_err: {
        '__lbl_hdr_update_fail: {
            hdr_idx = (0 as i32);
            body_i = base;
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < ((*(ipa3_ctx)).ipa_num_pipes))) { break '__kf_loop_1; }
                    if (!(ipa_is_ep_support_flt(i))) {
                        continue '__kf_loop_1;
                    }
                    tbl = (((((((((((&raw mut (*(ipa3_ctx)).flt_tbl)) as *mut [ipa3_flt_tbl; 2])).wrapping_offset((i) as isize))) as *mut ipa3_flt_tbl)).wrapping_offset((ip) as isize))) as *mut ipa3_flt_tbl);
                    if (((*((((&raw mut (*(tbl)).sz)) as *mut u32)).wrapping_offset((rlt) as isize))) == ((0 as u32))) {
                        { let __old = hdr_idx; let __nv = (__old).wrapping_add(1); hdr_idx = __nv; __old };
                        continue '__kf_loop_1;
                    }
                    if ((((((*((((&raw mut (*(tbl)).in_sys)) as *mut bool)).wrapping_offset((rlt) as isize))) as i32)) != 0) || (((((*((((&raw mut (*(tbl)).force_sys)) as *mut bool)).wrapping_offset((rlt) as isize))) as i32)) != 0)) {
                        (tbl_mem).size = (((*((((&raw mut (*(tbl)).sz)) as *mut u32)).wrapping_offset((rlt) as isize))).wrapping_sub(ipahal_get_hw_tbl_hdr_width()));
                        { let __lp = ((&raw mut (tbl_mem).size)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(ipahal_get_hw_prefetch_buf_size()); *__lp = __nv; __nv };
                        if (ipahal_fltrt_allocate_hw_sys_tbl((((&raw mut (tbl_mem))) as *mut ipa_mem_buffer))) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d fail to alloc sys tbl of size %d\n\0".as_ptr()) as *const u8), ((b"ipa_translate_flt_tbl_to_hw_fmt\0".as_ptr()) as *const u8), (233 as i32), (tbl_mem).size) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to alloc sys tbl of size %d\n\0".as_ptr()) as *const u8), ((b"ipa_translate_flt_tbl_to_hw_fmt\0".as_ptr()) as *const u8), (233 as i32), (tbl_mem).size);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to alloc sys tbl of size %d\n\0".as_ptr()) as *const u8), ((b"ipa_translate_flt_tbl_to_hw_fmt\0".as_ptr()) as *const u8), (233 as i32), (tbl_mem).size);
                                        }
                                    }
                                }
                            }
                            break '__lbl_err;
                        }
                        if (ipahal_fltrt_write_addr_to_hdr((tbl_mem).phys_base, ((hdr) as *mut core::ffi::c_void), ((hdr_idx) as u32), ((1 as i32)) != 0)) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d fail to wrt sys tbl addr to hdr\n\0".as_ptr()) as *const u8), ((b"ipa_translate_flt_tbl_to_hw_fmt\0".as_ptr()) as *const u8), (239 as i32)) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to wrt sys tbl addr to hdr\n\0".as_ptr()) as *const u8), ((b"ipa_translate_flt_tbl_to_hw_fmt\0".as_ptr()) as *const u8), (239 as i32));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to wrt sys tbl addr to hdr\n\0".as_ptr()) as *const u8), ((b"ipa_translate_flt_tbl_to_hw_fmt\0".as_ptr()) as *const u8), (239 as i32));
                                        }
                                    }
                                }
                            }
                            break '__lbl_hdr_update_fail;
                        }
                        tbl_mem_buf = (((tbl_mem).base) as *mut u8);
                        {
                            entry = { {
}
((((((((*((((&raw mut (*(tbl)).head_flt_rule_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_flt_entry) };
                            let mut __kf_first_2: bool = true;
                            '__kf_loop_2: loop {
                                if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut ipa3_flt_entry = { {
}
(((((((((*(entry)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_flt_entry) }; entry = __v; __v }; }
                                if !((!((list_is_head((((((&raw mut (*(entry)).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*(tbl)).head_flt_rule_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                                if (((((if (((((*(entry)).rule).hashable) as i32)) != 0 { (0 as i32) } else { (1 as i32) })) as u32)) != (rlt)) {
                                    continue '__kf_loop_2;
                                }
                                res = ipa3_generate_flt_hw_rule(ip, entry, tbl_mem_buf);
                                if (res) != 0 {
                                    {
                                        { {
}
_printk(((b"\x013ipa %s:%d failed to gen HW FLT rule\n\0".as_ptr()) as *const u8), ((b"ipa_translate_flt_tbl_to_hw_fmt\0".as_ptr()) as *const u8), (253 as i32)) };
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to gen HW FLT rule\n\0".as_ptr()) as *const u8), ((b"ipa_translate_flt_tbl_to_hw_fmt\0".as_ptr()) as *const u8), (253 as i32));
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to gen HW FLT rule\n\0".as_ptr()) as *const u8), ((b"ipa_translate_flt_tbl_to_hw_fmt\0".as_ptr()) as *const u8), (253 as i32));
                                                }
                                            }
                                        }
                                    }
                                    break '__lbl_hdr_update_fail;
                                }
                                { let __old = tbl_mem_buf; let __nv = __old.wrapping_offset(((*(entry)).hw_len) as isize); tbl_mem_buf = __nv; __nv };
                            }
                        }
                        if (((*((((&raw mut (*(tbl)).curr_mem)) as *mut ipa_mem_buffer)).wrapping_offset((rlt) as isize))).phys_base) != 0 {
                            { let mut __ret_warn_on: i32 = (((!((!((((*((((&raw mut (*(tbl)).prev_mem)) as *mut ipa_mem_buffer)).wrapping_offset((rlt) as isize))).phys_base) != 0))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_flt_19();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                            (*((((&raw mut (*(tbl)).prev_mem)) as *mut ipa_mem_buffer)).wrapping_offset((rlt) as isize)) = (*((((&raw mut (*(tbl)).curr_mem)) as *mut ipa_mem_buffer)).wrapping_offset((rlt) as isize));
                        }
                        (*((((&raw mut (*(tbl)).curr_mem)) as *mut ipa_mem_buffer)).wrapping_offset((rlt) as isize)) = tbl_mem;
                    } else {
                        offset = ((((((((((body_i) as usize as isize).wrapping_sub((base) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)).wrapping_add(((body_ofst) as i64)))) as u64);
                        if (ipahal_fltrt_write_addr_to_hdr(offset, ((hdr) as *mut core::ffi::c_void), ((hdr_idx) as u32), ((0 as i32)) != 0)) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d fail to wrt lcl tbl ofst to hdr\n\0".as_ptr()) as *const u8), ((b"ipa_translate_flt_tbl_to_hw_fmt\0".as_ptr()) as *const u8), (270 as i32)) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to wrt lcl tbl ofst to hdr\n\0".as_ptr()) as *const u8), ((b"ipa_translate_flt_tbl_to_hw_fmt\0".as_ptr()) as *const u8), (270 as i32));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to wrt lcl tbl ofst to hdr\n\0".as_ptr()) as *const u8), ((b"ipa_translate_flt_tbl_to_hw_fmt\0".as_ptr()) as *const u8), (270 as i32));
                                        }
                                    }
                                }
                            }
                            break '__lbl_hdr_update_fail;
                        }
                        {
                            entry = { {
}
((((((((*((((&raw mut (*(tbl)).head_flt_rule_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_flt_entry) };
                            let mut __kf_first_3: bool = true;
                            '__kf_loop_3: loop {
                                if __kf_first_3 { __kf_first_3 = false; } else { { let __v: *mut ipa3_flt_entry = { {
}
(((((((((*(entry)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_flt_entry) }; entry = __v; __v }; }
                                if !((!((list_is_head((((((&raw mut (*(entry)).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*(tbl)).head_flt_rule_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
                                if (((((if (((((*(entry)).rule).hashable) as i32)) != 0 { (0 as i32) } else { (1 as i32) })) as u32)) != (rlt)) {
                                    continue '__kf_loop_3;
                                }
                                res = ipa3_generate_flt_hw_rule(ip, entry, body_i);
                                if (res) != 0 {
                                    {
                                        { {
}
_printk(((b"\x013ipa %s:%d failed to gen HW FLT rule\n\0".as_ptr()) as *const u8), ((b"ipa_translate_flt_tbl_to_hw_fmt\0".as_ptr()) as *const u8), (282 as i32)) };
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to gen HW FLT rule\n\0".as_ptr()) as *const u8), ((b"ipa_translate_flt_tbl_to_hw_fmt\0".as_ptr()) as *const u8), (282 as i32));
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to gen HW FLT rule\n\0".as_ptr()) as *const u8), ((b"ipa_translate_flt_tbl_to_hw_fmt\0".as_ptr()) as *const u8), (282 as i32));
                                                }
                                            }
                                        }
                                    }
                                    break '__lbl_err;
                                }
                                { let __old = body_i; let __nv = __old.wrapping_offset(((*(entry)).hw_len) as isize); body_i = __nv; __nv };
                            }
                        }
                        { let __old = body_i; let __nv = __old.wrapping_offset((ipahal_get_lcl_tbl_addr_alignment()) as isize); body_i = __nv; __nv };
                        body_i = ((((((body_i) as i64)) & ((((!(ipahal_get_lcl_tbl_addr_alignment()))) as i64)))) as *mut u8);
                    }
                    { let __old = hdr_idx; let __nv = (__old).wrapping_add(1); hdr_idx = __nv; __old };
                }
            }
            return (0 as i32);
        } // label: hdr_update_fail
        ipahal_free_dma_mem((((&raw mut (tbl_mem))) as *mut ipa_mem_buffer));
    } // label: err
    return ((1 as i32)).wrapping_neg();
    0 as i32
}

// source line 317
unsafe extern "C" fn ipa_generate_flt_hw_tbl_img(mut ip: u32, mut alloc_params: *mut ipahal_fltrt_alloc_imgs_params) -> i32 {
    let mut hash_bdy_start_ofst: u32 = 0 as u32;
    let mut nhash_bdy_start_ofst: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    '__lbl_allocate_failed: {
        '__lbl_translate_fail: {
            rc = (0 as i32);
            if ((ip) == ((0 as u32))) {
                nhash_bdy_start_ofst = (((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).apps_v4_flt_nhash_ofst).wrapping_sub((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v4_flt_nhash_ofst));
                hash_bdy_start_ofst = (((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).apps_v4_flt_hash_ofst).wrapping_sub((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v4_flt_hash_ofst));
            } else {
                nhash_bdy_start_ofst = (((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).apps_v6_flt_nhash_ofst).wrapping_sub((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v6_flt_nhash_ofst));
                hash_bdy_start_ofst = (((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).apps_v6_flt_hash_ofst).wrapping_sub((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v6_flt_hash_ofst));
            }
            if (ipahal_fltrt_allocate_hw_tbl_imgs(alloc_params)) != 0 {
                {
                    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_generate_flt_hw_tbl_img\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d fail to allocate FLT HW TBL images. IP %d\n\0".as_ptr()) as *const u8), ((b"ipa_generate_flt_hw_tbl_img\0".as_ptr()) as *const u8), (336 as i32), ip) };
}
 };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to allocate FLT HW TBL images. IP %d\n\0".as_ptr()) as *const u8), ((b"ipa_generate_flt_hw_tbl_img\0".as_ptr()) as *const u8), (336 as i32), ip);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to allocate FLT HW TBL images. IP %d\n\0".as_ptr()) as *const u8), ((b"ipa_generate_flt_hw_tbl_img\0".as_ptr()) as *const u8), (336 as i32), ip);
                            }
                        }
                    }
                }
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_allocate_failed;
            }
            if (ipa_translate_flt_tbl_to_hw_fmt(ip, (0 as u32), ((((*(alloc_params)).hash_bdy).base) as *mut u8), ((((*(alloc_params)).hash_hdr).base) as *mut u8), hash_bdy_start_ofst)) != 0 {
                {
                    { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"ipa_generate_flt_hw_tbl_img\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d fail to translate hashable flt tbls to hw format\n\0".as_ptr()) as *const u8), ((b"ipa_generate_flt_hw_tbl_img\0".as_ptr()) as *const u8), (344 as i32)) };
}
 };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to translate hashable flt tbls to hw format\n\0".as_ptr()) as *const u8), ((b"ipa_generate_flt_hw_tbl_img\0".as_ptr()) as *const u8), (344 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to translate hashable flt tbls to hw format\n\0".as_ptr()) as *const u8), ((b"ipa_generate_flt_hw_tbl_img\0".as_ptr()) as *const u8), (344 as i32));
                            }
                        }
                    }
                }
                rc = ((1 as i32)).wrapping_neg();
                break '__lbl_translate_fail;
            }
            if (ipa_translate_flt_tbl_to_hw_fmt(ip, (((1 as i32)) as u32), ((((*(alloc_params)).nhash_bdy).base) as *mut u8), ((((*(alloc_params)).nhash_hdr).base) as *mut u8), nhash_bdy_start_ofst)) != 0 {
                {
                    { static mut _rs__2: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"ipa_generate_flt_hw_tbl_img\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d fail to translate non-hash flt tbls to hw format\n\0".as_ptr()) as *const u8), ((b"ipa_generate_flt_hw_tbl_img\0".as_ptr()) as *const u8), (351 as i32)) };
}
 };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to translate non-hash flt tbls to hw format\n\0".as_ptr()) as *const u8), ((b"ipa_generate_flt_hw_tbl_img\0".as_ptr()) as *const u8), (351 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to translate non-hash flt tbls to hw format\n\0".as_ptr()) as *const u8), ((b"ipa_generate_flt_hw_tbl_img\0".as_ptr()) as *const u8), (351 as i32));
                            }
                        }
                    }
                }
                rc = ((1 as i32)).wrapping_neg();
                break '__lbl_translate_fail;
            }
            return rc;
        } // label: translate_fail
        if (((*(alloc_params)).hash_hdr).size) != 0 {
            ipahal_free_dma_mem((((&raw mut (*(alloc_params)).hash_hdr)) as *mut ipa_mem_buffer));
        }
        ipahal_free_dma_mem((((&raw mut (*(alloc_params)).nhash_hdr)) as *mut ipa_mem_buffer));
        if (((*(alloc_params)).hash_bdy).size) != 0 {
            ipahal_free_dma_mem((((&raw mut (*(alloc_params)).hash_bdy)) as *mut ipa_mem_buffer));
        }
        if (((*(alloc_params)).nhash_bdy).size) != 0 {
            ipahal_free_dma_mem((((&raw mut (*(alloc_params)).nhash_bdy)) as *mut ipa_mem_buffer));
        }
    } // label: allocate_failed
    return rc;
    0 as i32
}

// source line 379
unsafe extern "C" fn ipa_flt_valid_lcl_tbl_size(mut ipt: u32, mut rlt: u32, mut aligned_sz_lcl_tbls: u32) -> bool {
    let mut avail: u16 = 0 as u16;
    if ((ipt) == ((0 as u32))) {
        avail = (((if ((rlt) == ((0 as u32))) { (*((*((*(ipa3_ctx)).ctrl)).mem_partition)).apps_v4_flt_hash_size } else { (*((*((*(ipa3_ctx)).ctrl)).mem_partition)).apps_v4_flt_nhash_size })) as u16);
    } else {
        avail = (((if ((rlt) == ((0 as u32))) { (*((*((*(ipa3_ctx)).ctrl)).mem_partition)).apps_v6_flt_hash_size } else { (*((*((*(ipa3_ctx)).ctrl)).mem_partition)).apps_v6_flt_nhash_size })) as u16);
    }
    if ((aligned_sz_lcl_tbls) <= (((avail) as u32))) {
        return ((1 as i32)) != 0;
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d tbl too big, needed %d avail %d ipt %d rlt %d\n\0".as_ptr()) as *const u8), ((b"ipa_flt_valid_lcl_tbl_size\0".as_ptr()) as *const u8), (397 as i32), aligned_sz_lcl_tbls, ((avail) as i32), ipt, rlt);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d tbl too big, needed %d avail %d ipt %d rlt %d\n\0".as_ptr()) as *const u8), ((b"ipa_flt_valid_lcl_tbl_size\0".as_ptr()) as *const u8), (397 as i32), aligned_sz_lcl_tbls, ((avail) as i32), ipt, rlt);
                }
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 412
unsafe extern "C" fn ipa_flt_alloc_cmd_buffers(mut ip: u32, mut entries: u16, mut desc: *mut *mut ipa3_desc, mut cmd_pyld: *mut *mut *mut ipahal_imm_cmd_pyld) -> i32 {
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_fail_desc_alloc: {
        '__lbl_fail_cmd_alloc: {
            (*(desc)) = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_array_noprof(((entries) as u64), (104u64), (2336 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_array_noprof(((entries) as u64), (104u64), (2336 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ipa3_desc);
            if (((*(desc))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_desc))) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d fail to alloc desc blob ip %d\n\0".as_ptr()) as *const u8), ((b"ipa_flt_alloc_cmd_buffers\0".as_ptr()) as *const u8), (417 as i32), ip) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to alloc desc blob ip %d\n\0".as_ptr()) as *const u8), ((b"ipa_flt_alloc_cmd_buffers\0".as_ptr()) as *const u8), (417 as i32), ip);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to alloc desc blob ip %d\n\0".as_ptr()) as *const u8), ((b"ipa_flt_alloc_cmd_buffers\0".as_ptr()) as *const u8), (417 as i32), ip);
                            }
                        }
                    }
                }
                break '__lbl_fail_desc_alloc;
            }
            (*(cmd_pyld)) = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kmalloc_array_noprof(((entries) as u64), (8u64), (2336 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kmalloc_array_noprof(((entries) as u64), (8u64), (2336 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut *mut ipahal_imm_cmd_pyld);
            if (((*(cmd_pyld))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut ipahal_imm_cmd_pyld))) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d fail to alloc cmd pyld blob ip %d\n\0".as_ptr()) as *const u8), ((b"ipa_flt_alloc_cmd_buffers\0".as_ptr()) as *const u8), (423 as i32), ip) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to alloc cmd pyld blob ip %d\n\0".as_ptr()) as *const u8), ((b"ipa_flt_alloc_cmd_buffers\0".as_ptr()) as *const u8), (423 as i32), ip);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to alloc cmd pyld blob ip %d\n\0".as_ptr()) as *const u8), ((b"ipa_flt_alloc_cmd_buffers\0".as_ptr()) as *const u8), (423 as i32), ip);
                            }
                        }
                    }
                }
                break '__lbl_fail_cmd_alloc;
            }
            return (0 as i32);
        } // label: fail_cmd_alloc
        kfree((((*(desc))) as *const core::ffi::c_void));
    } // label: fail_desc_alloc
    return ((12 as i32)).wrapping_neg();
    0 as i32
}

// source line 442
unsafe extern "C" fn ipa_flt_skip_pipe_config(mut pipe: i32) -> bool {
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    if ipa_is_modem_pipe(pipe) {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d skip %d - modem owned pipe\n\0".as_ptr()) as *const u8), ((b"ipa_flt_skip_pipe_config\0".as_ptr()) as *const u8), (447 as i32), pipe);
                }
            }
        }
        return ((1 as i32)) != 0;
    }
    if (*((((&raw mut (*(ipa3_ctx)).skip_ep_cfg_shadow)) as *mut bool)).wrapping_offset((pipe) as isize)) {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d skip %d\n\0".as_ptr()) as *const u8), ((b"ipa_flt_skip_pipe_config\0".as_ptr()) as *const u8), (452 as i32), pipe);
                }
            }
        }
        return ((1 as i32)) != 0;
    }
    ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((pipe) as isize))) as *mut ipa3_ep_context);
    if ((((((ipa_get_ep_mapping((((34 as i32)) as u32))) == (pipe))) && (((((*(ipa3_ctx)).modem_cfg_emb_pipe_flt) as i32)) != 0))) && ((((*(ep)).client) == ((((34 as i32)) as u32))))) {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d skip %d\n\0".as_ptr()) as *const u8), ((b"ipa_flt_skip_pipe_config\0".as_ptr()) as *const u8), (461 as i32), pipe);
                }
            }
        }
        return ((1 as i32)) != 0;
    }
    if ((((((ipa_get_ep_mapping((((120 as i32)) as u32))) == (pipe))) && (((((*(ipa3_ctx)).modem_cfg_emb_pipe_flt) as i32)) != 0))) && ((((*(ep)).client) == ((((120 as i32)) as u32))))) {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d skip %d\n\0".as_ptr()) as *const u8), ((b"ipa_flt_skip_pipe_config\0".as_ptr()) as *const u8), (468 as i32), pipe);
                }
            }
        }
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 484
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __ipa_commit_flt_v3(mut ip: u32) -> i32 {
    let mut alloc_params: ipahal_fltrt_alloc_imgs_params = core::mem::zeroed::<ipahal_fltrt_alloc_imgs_params>();
    let mut rc: i32 = 0 as i32;
    let mut desc: *mut ipa3_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_desc);
    let mut desc_to_send: *mut ipa3_desc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_desc);
    let mut reg_write_cmd: ipahal_imm_cmd_register_write = core::mem::zeroed::<ipahal_imm_cmd_register_write>();
    let mut mem_cmd: ipahal_imm_cmd_dma_shared_mem = core::mem::zeroed::<ipahal_imm_cmd_dma_shared_mem>();
    let mut cmd_pyld: *mut *mut ipahal_imm_cmd_pyld = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut ipahal_imm_cmd_pyld);
    let mut num_cmd: i32 = 0 as i32;
    let mut remaining_num_cmd: i32 = 0 as i32;
    let mut num_cmd_to_send: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut hdr_idx: i32 = 0 as i32;
    let mut lcl_hash_hdr: u32 = 0 as u32;
    let mut lcl_nhash_hdr: u32 = 0 as u32;
    let mut lcl_hash_bdy: u32 = 0 as u32;
    let mut lcl_nhash_bdy: u32 = 0 as u32;
    let mut lcl_hash: bool = false;
    let mut lcl_nhash: bool = false;
    let mut valmask: ipahal_reg_valmask = core::mem::zeroed::<ipahal_reg_valmask>();
    let mut tbl_hdr_width: u32 = 0 as u32;
    let mut tbl: *mut ipa3_flt_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_flt_tbl);
    let mut lcl_tbl: *mut ipa3_flt_tbl_nhash_lcl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_flt_tbl_nhash_lcl);
    let mut entries: u16 = 0 as u16;
    let mut reg_write_coal_close: ipahal_imm_cmd_register_write = core::mem::zeroed::<ipahal_imm_cmd_register_write>();
    let mut offset: u32 = 0 as u32;
    let mut flush_cache: ipahal_reg_fltrt_cache_flush = core::mem::zeroed::<ipahal_reg_fltrt_cache_flush>();
    let mut flush_hash: ipahal_reg_fltrt_hash_flush = core::mem::zeroed::<ipahal_reg_fltrt_hash_flush>();
    '__lbl_prep_failed: {
        '__lbl_fail_size_valid: {
            '__lbl_fail_reg_write_construct: {
                '__lbl_fail_imm_cmd_construct: {
                    rc = (0 as i32);
                    reg_write_cmd = { let mut __init: ipahal_imm_cmd_register_write = core::mem::zeroed();
__init.offset = (0 as u32);
__init };
                    mem_cmd = { let mut __init: ipahal_imm_cmd_dma_shared_mem = core::mem::zeroed();
__init.system_addr = (0 as u64);
__init };
                    num_cmd = (0 as i32);
                    remaining_num_cmd = (0 as i32);
                    num_cmd_to_send = (0 as i32);
                    tbl_hdr_width = ipahal_get_hw_tbl_hdr_width();
                    memset((((((&raw mut (alloc_params))) as *mut ipahal_fltrt_alloc_imgs_params)) as *mut core::ffi::c_void), (0 as i32), (120u64));
                    (alloc_params).ipt = ip;
                    (alloc_params).tbls_num = (*(ipa3_ctx)).ep_flt_num;
                    if ((ip) == ((0 as u32))) {
                        lcl_hash_hdr = (((((((*(ipa3_ctx)).smem_restricted_bytes) as u32)).wrapping_add((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v4_flt_hash_ofst))).wrapping_add(tbl_hdr_width));
                        lcl_nhash_hdr = (((((((*(ipa3_ctx)).smem_restricted_bytes) as u32)).wrapping_add((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v4_flt_nhash_ofst))).wrapping_add(tbl_hdr_width));
                        lcl_hash_bdy = (((((*(ipa3_ctx)).smem_restricted_bytes) as u32)).wrapping_add((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).apps_v4_flt_hash_ofst));
                        lcl_nhash_bdy = (((((*(ipa3_ctx)).smem_restricted_bytes) as u32)).wrapping_add((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).apps_v4_flt_nhash_ofst));
                        lcl_hash = (*((((&raw mut (*(ipa3_ctx)).flt_tbl_hash_lcl)) as *mut bool)).wrapping_offset(((0 as i32)) as isize));
                        lcl_nhash = (*((((&raw mut (*(ipa3_ctx)).flt_tbl_nhash_lcl)) as *mut bool)).wrapping_offset(((0 as i32)) as isize));
                    } else {
                        lcl_hash_hdr = (((((((*(ipa3_ctx)).smem_restricted_bytes) as u32)).wrapping_add((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v6_flt_hash_ofst))).wrapping_add(tbl_hdr_width));
                        lcl_nhash_hdr = (((((((*(ipa3_ctx)).smem_restricted_bytes) as u32)).wrapping_add((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v6_flt_nhash_ofst))).wrapping_add(tbl_hdr_width));
                        lcl_hash_bdy = (((((*(ipa3_ctx)).smem_restricted_bytes) as u32)).wrapping_add((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).apps_v6_flt_hash_ofst));
                        lcl_nhash_bdy = (((((*(ipa3_ctx)).smem_restricted_bytes) as u32)).wrapping_add((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).apps_v6_flt_nhash_ofst));
                        lcl_hash = (*((((&raw mut (*(ipa3_ctx)).flt_tbl_hash_lcl)) as *mut bool)).wrapping_offset(((1 as i32)) as isize));
                        lcl_nhash = (*((((&raw mut (*(ipa3_ctx)).flt_tbl_nhash_lcl)) as *mut bool)).wrapping_offset(((1 as i32)) as isize));
                    }
                    {
                        i = (0 as i32);
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as u32)) < ((*(ipa3_ctx)).ipa_num_pipes))) { break '__kf_loop_1; }
                            if (!(ipa_is_ep_support_flt(i))) {
                                continue '__kf_loop_1;
                            }
                            tbl = (((((((((((&raw mut (*(ipa3_ctx)).flt_tbl)) as *mut [ipa3_flt_tbl; 2])).wrapping_offset((i) as isize))) as *mut ipa3_flt_tbl)).wrapping_offset((ip) as isize))) as *mut ipa3_flt_tbl);
                            if (ipa_prep_flt_tbl_for_cmt(ip, tbl, i)) != 0 {
                                rc = ((1 as i32)).wrapping_neg();
                                break '__lbl_prep_failed;
                            }
                            (*((((&raw mut (*(tbl)).force_sys)) as *mut bool)).wrapping_offset(((1 as i32)) as isize)) = ((0 as i32)) != 0;
                            if (((!((*((((&raw mut (*(tbl)).in_sys)) as *mut bool)).wrapping_offset(((0 as i32)) as isize))))) && (((*((((&raw mut (*(tbl)).sz)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) != 0)) {
                                { let __lp = ((&raw mut (alloc_params).num_lcl_hash_tbls)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                                { let __lp = ((&raw mut (alloc_params).total_sz_lcl_hash_tbls)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut (*(tbl)).sz)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))); *__lp = __nv; __nv };
                                { let __lp = ((&raw mut (alloc_params).total_sz_lcl_hash_tbls)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub(tbl_hdr_width); *__lp = __nv; __nv };
                            }
                            if (((!((*((((&raw mut (*(tbl)).in_sys)) as *mut bool)).wrapping_offset(((1 as i32)) as isize))))) && (((*((((&raw mut (*(tbl)).sz)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) != 0)) {
                                { let __lp = ((&raw mut (alloc_params).num_lcl_nhash_tbls)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                                { let __lp = ((&raw mut (alloc_params).total_sz_lcl_nhash_tbls)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((*((((&raw mut (*(tbl)).sz)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))); *__lp = __nv; __nv };
                                { let __lp = ((&raw mut (alloc_params).total_sz_lcl_nhash_tbls)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub(tbl_hdr_width); *__lp = __nv; __nv };
                            }
                        }
                    }
                    if (!(ipa_flt_valid_lcl_tbl_size(ip, (0 as u32), ipa_fltrt_get_aligned_lcl_bdy_size((alloc_params).num_lcl_hash_tbls, (alloc_params).total_sz_lcl_hash_tbls)))) {
                        {
                            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__ipa_commit_flt_v3\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Hash filter table for IP:%d too big to fit in lcl memory\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_flt_v3\0".as_ptr()) as *const u8), (571 as i32), ip) };
}
 };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Hash filter table for IP:%d too big to fit in lcl memory\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_flt_v3\0".as_ptr()) as *const u8), (571 as i32), ip);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Hash filter table for IP:%d too big to fit in lcl memory\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_flt_v3\0".as_ptr()) as *const u8), (571 as i32), ip);
                                    }
                                }
                            }
                        }
                        rc = ((14 as i32)).wrapping_neg();
                        break '__lbl_fail_size_valid;
                    }
                    {
                        lcl_tbl = { {
}
((((((((*((((((((&raw mut (*(ipa3_ctx)).flt_tbl_nhash_lcl_list)) as *mut list_head)).wrapping_offset((ip) as isize))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_flt_tbl_nhash_lcl) };
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut ipa3_flt_tbl_nhash_lcl = { {
}
(((((((((*(lcl_tbl)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_flt_tbl_nhash_lcl) }; lcl_tbl = __v; __v }; }
                            if !((!((list_is_head((((((&raw mut (*(lcl_tbl)).link)) as *mut list_head)) as *const list_head), (((((((((&raw mut (*(ipa3_ctx)).flt_tbl_nhash_lcl_list)) as *mut list_head)).wrapping_offset((ip) as isize))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                            if (((((ipa_flt_valid_lcl_tbl_size(ip, (((1 as i32)) as u32), ipa_fltrt_get_aligned_lcl_bdy_size((alloc_params).num_lcl_nhash_tbls, (alloc_params).total_sz_lcl_nhash_tbls))) as i32)) != 0) || ((((alloc_params).num_lcl_nhash_tbls) == ((0 as u32))))) {
                                break '__kf_loop_2;
                            }
                            {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d SRAM partition is too small, move one non-hash table in DDR. IP:%d alloc_params.total_sz_lcl_nhash_tbls = %u\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_flt_v3\0".as_ptr()) as *const u8), (586 as i32), ip, (alloc_params).total_sz_lcl_nhash_tbls);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d SRAM partition is too small, move one non-hash table in DDR. IP:%d alloc_params.total_sz_lcl_nhash_tbls = %u\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_flt_v3\0".as_ptr()) as *const u8), (586 as i32), ip, (alloc_params).total_sz_lcl_nhash_tbls);
                                        }
                                    }
                                }
                            }
                            (*((((&raw mut (*((*(lcl_tbl)).tbl)).force_sys)) as *mut bool)).wrapping_offset(((1 as i32)) as isize)) = ((1 as i32)) != 0;
                            { let __lp = ((&raw mut (alloc_params).num_lcl_nhash_tbls)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                            { let __lp = ((&raw mut (alloc_params).total_sz_lcl_nhash_tbls)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_sub((*((((&raw mut (*((*(lcl_tbl)).tbl)).sz)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))); *__lp = __nv; __nv };
                            { let __lp = ((&raw mut (alloc_params).total_sz_lcl_nhash_tbls)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(tbl_hdr_width); *__lp = __nv; __nv };
                        }
                    }
                    if (ipa_generate_flt_hw_tbl_img(ip, (((&raw mut (alloc_params))) as *mut ipahal_fltrt_alloc_imgs_params))) != 0 {
                        {
                            { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"__ipa_commit_flt_v3\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d fail to generate FLT HW TBL image. IP %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_flt_v3\0".as_ptr()) as *const u8), (597 as i32), ip) };
}
 };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to generate FLT HW TBL image. IP %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_flt_v3\0".as_ptr()) as *const u8), (597 as i32), ip);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to generate FLT HW TBL image. IP %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_flt_v3\0".as_ptr()) as *const u8), (597 as i32), ip);
                                    }
                                }
                            }
                        }
                        rc = ((14 as i32)).wrapping_neg();
                        break '__lbl_prep_failed;
                    }
                    entries = (((((((*(ipa3_ctx)).ep_flt_num).wrapping_mul((((2 as i32)) as u32)))).wrapping_add((((4 as i32)) as u32)))) as u16);
                    if (ipa_flt_alloc_cmd_buffers(ip, entries, (((&raw mut (desc))) as *mut *mut ipa3_desc), (((&raw mut (cmd_pyld))) as *mut *mut *mut ipahal_imm_cmd_pyld))) != 0 {
                        rc = ((12 as i32)).wrapping_neg();
                        break '__lbl_fail_size_valid;
                    }
                    if ((((ipa_get_ep_mapping((((95 as i32)) as u32))) != (((1 as i32)).wrapping_neg()))) && ((!((*(ipa3_ctx)).ulso_wa)))) {
                        offset = (0 as u32);
                        i = ipa_get_ep_mapping((((95 as i32)) as u32));
                        (reg_write_coal_close).skip_pipeline_clear = ((0 as i32)) != 0;
                        (reg_write_coal_close).pipeline_clear_options = (0 as u32);
                        if (((*(ipa3_ctx)).ipa_hw_type) < ((((21 as i32)) as u32))) {
                            offset = ipahal_get_reg_ofst((((44 as i32)) as u32));
                        } else {
                            offset = ipahal_get_ep_reg_offset((((133 as i32)) as u32), ((i) as u32));
                        }
                        (reg_write_coal_close).offset = offset;
                        ipahal_get_aggr_force_close_valmask(i, (((&raw mut (valmask))) as *mut ipahal_reg_valmask));
                        (reg_write_coal_close).value = (valmask).val;
                        (reg_write_coal_close).value_mask = (valmask).mask;
                        (*(cmd_pyld).wrapping_offset((num_cmd) as isize)) = ipahal_construct_imm_cmd((((7 as i32)) as u32), (((((&raw mut (reg_write_coal_close))) as *mut ipahal_imm_cmd_register_write)) as *const core::ffi::c_void), ((0 as i32)) != 0);
                        if (!(!((*(cmd_pyld).wrapping_offset((num_cmd) as isize))).is_null())) {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d failed to construct coal close IC\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_flt_v3\0".as_ptr()) as *const u8), (634 as i32)) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to construct coal close IC\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_flt_v3\0".as_ptr()) as *const u8), (634 as i32));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to construct coal close IC\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_flt_v3\0".as_ptr()) as *const u8), (634 as i32));
                                        }
                                    }
                                }
                            }
                            rc = ((12 as i32)).wrapping_neg();
                            break '__lbl_fail_reg_write_construct;
                        }
                        ipa3_init_imm_cmd_desc(((((desc).wrapping_offset((num_cmd) as isize))) as *mut ipa3_desc), (*(cmd_pyld).wrapping_offset((num_cmd) as isize)));
                        { let __old = num_cmd; let __nv = (__old).wrapping_add(1); num_cmd = __nv; __nv };
                    }
                    if (!((*(ipa3_ctx)).ipa_fltrt_not_hashable)) {
                        if (((*(ipa3_ctx)).ipa_hw_type) >= ((((21 as i32)) as u32))) {
                            memset((((((&raw mut (flush_cache))) as *mut ipahal_reg_fltrt_cache_flush)) as *mut core::ffi::c_void), (0 as i32), (2u64));
                            (flush_cache).flt = ((1 as i32)) != 0;
                            ipahal_get_fltrt_cache_flush_valmask((((&raw mut (flush_cache))) as *mut ipahal_reg_fltrt_cache_flush), (((&raw mut (valmask))) as *mut ipahal_reg_valmask));
                            (reg_write_cmd).offset = ipahal_get_reg_ofst((((140 as i32)) as u32));
                        } else {
                            memset((((((&raw mut (flush_hash))) as *mut ipahal_reg_fltrt_hash_flush)) as *mut core::ffi::c_void), (0 as i32), (4u64));
                            if ((ip) == ((0 as u32))) {
                                (flush_hash).v4_flt = ((1 as i32)) != 0;
                            } else {
                                (flush_hash).v6_flt = ((1 as i32)) != 0;
                            }
                            ipahal_get_fltrt_hash_flush_valmask((((&raw mut (flush_hash))) as *mut ipahal_reg_fltrt_hash_flush), (((&raw mut (valmask))) as *mut ipahal_reg_valmask));
                            (reg_write_cmd).offset = ipahal_get_reg_ofst((((67 as i32)) as u32));
                        }
                        (reg_write_cmd).skip_pipeline_clear = ((0 as i32)) != 0;
                        (reg_write_cmd).pipeline_clear_options = (0 as u32);
                        (reg_write_cmd).value = (valmask).val;
                        (reg_write_cmd).value_mask = (valmask).mask;
                        (*(cmd_pyld).wrapping_offset((num_cmd) as isize)) = ipahal_construct_imm_cmd((((7 as i32)) as u32), (((((&raw mut (reg_write_cmd))) as *mut ipahal_imm_cmd_register_write)) as *const core::ffi::c_void), ((0 as i32)) != 0);
                        if (!(!((*(cmd_pyld).wrapping_offset((num_cmd) as isize))).is_null())) {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d fail construct register_write imm cmd: IP %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_flt_v3\0".as_ptr()) as *const u8), (679 as i32), ip) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail construct register_write imm cmd: IP %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_flt_v3\0".as_ptr()) as *const u8), (679 as i32), ip);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail construct register_write imm cmd: IP %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_flt_v3\0".as_ptr()) as *const u8), (679 as i32), ip);
                                        }
                                    }
                                }
                            }
                            rc = ((14 as i32)).wrapping_neg();
                            break '__lbl_fail_imm_cmd_construct;
                        }
                        ipa3_init_imm_cmd_desc(((((desc).wrapping_offset((num_cmd) as isize))) as *mut ipa3_desc), (*(cmd_pyld).wrapping_offset((num_cmd) as isize)));
                        { let __old = num_cmd; let __nv = (__old).wrapping_add(1); num_cmd = __nv; __nv };
                    }
                    hdr_idx = (0 as i32);
                    {
                        i = (0 as i32);
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) as u32)) < ((*(ipa3_ctx)).ipa_num_pipes))) { break '__kf_loop_3; }
                            if (!(ipa_is_ep_support_flt(i))) {
                                {
                                    (0 as i32);
                                    if !(ipa3_ctx).is_null() {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d skip %d - not filtering pipe\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_flt_v3\0".as_ptr()) as *const u8), (690 as i32), i);
                                        }
                                    }
                                }
                                continue '__kf_loop_3;
                            }
                            if ipa_flt_skip_pipe_config(i) {
                                { let __old = hdr_idx; let __nv = (__old).wrapping_add(1); hdr_idx = __nv; __old };
                                continue '__kf_loop_3;
                            }
                            if ((((num_cmd).wrapping_add((1 as i32)))) >= (((entries) as i32))) {
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d number of commands is out of range: IP = %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_flt_v3\0".as_ptr()) as *const u8), (701 as i32), ip) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d number of commands is out of range: IP = %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_flt_v3\0".as_ptr()) as *const u8), (701 as i32), ip);
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d number of commands is out of range: IP = %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_flt_v3\0".as_ptr()) as *const u8), (701 as i32), ip);
                                            }
                                        }
                                    }
                                }
                                rc = ((105 as i32)).wrapping_neg();
                                break '__lbl_fail_imm_cmd_construct;
                            }
                            {
                                (0 as i32);
                                if !(ipa3_ctx).is_null() {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Prepare imm cmd for hdr at index %d for pipe %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_flt_v3\0".as_ptr()) as *const u8), (707 as i32), hdr_idx, i);
                                    }
                                }
                            }
                            (mem_cmd).is_read = ((0 as i32)) != 0;
                            (mem_cmd).skip_pipeline_clear = ((0 as i32)) != 0;
                            (mem_cmd).pipeline_clear_options = (0 as u32);
                            (mem_cmd).size = tbl_hdr_width;
                            (mem_cmd).system_addr = ((((alloc_params).nhash_hdr).phys_base).wrapping_add(((((((hdr_idx) as u32)).wrapping_mul(tbl_hdr_width))) as u64)));
                            (mem_cmd).local_addr = ((lcl_nhash_hdr).wrapping_add(((((hdr_idx) as u32)).wrapping_mul(tbl_hdr_width))));
                            (*(cmd_pyld).wrapping_offset((num_cmd) as isize)) = ipahal_construct_imm_cmd((((11 as i32)) as u32), (((((&raw mut (mem_cmd))) as *mut ipahal_imm_cmd_dma_shared_mem)) as *const core::ffi::c_void), ((0 as i32)) != 0);
                            if (!(!((*(cmd_pyld).wrapping_offset((num_cmd) as isize))).is_null())) {
                                {
                                    { {
}
_printk(((b"\x013ipa %s:%d fail construct dma_shared_mem cmd: IP = %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_flt_v3\0".as_ptr()) as *const u8), (721 as i32), ip) };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail construct dma_shared_mem cmd: IP = %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_flt_v3\0".as_ptr()) as *const u8), (721 as i32), ip);
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail construct dma_shared_mem cmd: IP = %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_flt_v3\0".as_ptr()) as *const u8), (721 as i32), ip);
                                            }
                                        }
                                    }
                                }
                                rc = ((12 as i32)).wrapping_neg();
                                break '__lbl_fail_imm_cmd_construct;
                            }
                            ipa3_init_imm_cmd_desc(((((desc).wrapping_offset((num_cmd) as isize))) as *mut ipa3_desc), (*(cmd_pyld).wrapping_offset((num_cmd) as isize)));
                            { let __old = num_cmd; let __nv = (__old).wrapping_add(1); num_cmd = __nv; __nv };
                            if (!((*(ipa3_ctx)).ipa_fltrt_not_hashable)) {
                                (mem_cmd).is_read = ((0 as i32)) != 0;
                                (mem_cmd).skip_pipeline_clear = ((0 as i32)) != 0;
                                (mem_cmd).pipeline_clear_options = (0 as u32);
                                (mem_cmd).size = tbl_hdr_width;
                                (mem_cmd).system_addr = ((((alloc_params).hash_hdr).phys_base).wrapping_add(((((((hdr_idx) as u32)).wrapping_mul(tbl_hdr_width))) as u64)));
                                (mem_cmd).local_addr = ((lcl_hash_hdr).wrapping_add(((((hdr_idx) as u32)).wrapping_mul(tbl_hdr_width))));
                                (*(cmd_pyld).wrapping_offset((num_cmd) as isize)) = ipahal_construct_imm_cmd((((11 as i32)) as u32), (((((&raw mut (mem_cmd))) as *mut ipahal_imm_cmd_dma_shared_mem)) as *const core::ffi::c_void), ((0 as i32)) != 0);
                                if (!(!((*(cmd_pyld).wrapping_offset((num_cmd) as isize))).is_null())) {
                                    {
                                        { {
}
_printk(((b"\x013ipa %s:%d fail construct dma_shared_mem cmd: IP = %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_flt_v3\0".as_ptr()) as *const u8), (747 as i32), ip) };
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail construct dma_shared_mem cmd: IP = %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_flt_v3\0".as_ptr()) as *const u8), (747 as i32), ip);
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail construct dma_shared_mem cmd: IP = %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_flt_v3\0".as_ptr()) as *const u8), (747 as i32), ip);
                                                }
                                            }
                                        }
                                    }
                                    rc = ((12 as i32)).wrapping_neg();
                                    break '__lbl_fail_imm_cmd_construct;
                                }
                                ipa3_init_imm_cmd_desc(((((desc).wrapping_offset((num_cmd) as isize))) as *mut ipa3_desc), (*(cmd_pyld).wrapping_offset((num_cmd) as isize)));
                                { let __old = num_cmd; let __nv = (__old).wrapping_add(1); num_cmd = __nv; __nv };
                            }
                            { let __old = hdr_idx; let __nv = (__old).wrapping_add(1); hdr_idx = __nv; __nv };
                        }
                    }
                    if (((((lcl_nhash) as i32)) != 0) && ((((alloc_params).num_lcl_nhash_tbls) > ((0 as u32))))) {
                        if ((num_cmd) >= (((entries) as i32))) {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d number of commands is out of range: IP = %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_flt_v3\0".as_ptr()) as *const u8), (761 as i32), ip) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d number of commands is out of range: IP = %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_flt_v3\0".as_ptr()) as *const u8), (761 as i32), ip);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d number of commands is out of range: IP = %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_flt_v3\0".as_ptr()) as *const u8), (761 as i32), ip);
                                        }
                                    }
                                }
                            }
                            rc = ((105 as i32)).wrapping_neg();
                            break '__lbl_fail_imm_cmd_construct;
                        }
                        (mem_cmd).is_read = ((0 as i32)) != 0;
                        (mem_cmd).skip_pipeline_clear = ((0 as i32)) != 0;
                        (mem_cmd).pipeline_clear_options = (0 as u32);
                        (mem_cmd).size = ((alloc_params).nhash_bdy).size;
                        (mem_cmd).system_addr = ((alloc_params).nhash_bdy).phys_base;
                        (mem_cmd).local_addr = lcl_nhash_bdy;
                        (*(cmd_pyld).wrapping_offset((num_cmd) as isize)) = ipahal_construct_imm_cmd((((11 as i32)) as u32), (((((&raw mut (mem_cmd))) as *mut ipahal_imm_cmd_dma_shared_mem)) as *const core::ffi::c_void), ((0 as i32)) != 0);
                        if (!(!((*(cmd_pyld).wrapping_offset((num_cmd) as isize))).is_null())) {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d fail construct dma_shared_mem cmd: IP = %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_flt_v3\0".as_ptr()) as *const u8), (776 as i32), ip) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail construct dma_shared_mem cmd: IP = %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_flt_v3\0".as_ptr()) as *const u8), (776 as i32), ip);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail construct dma_shared_mem cmd: IP = %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_flt_v3\0".as_ptr()) as *const u8), (776 as i32), ip);
                                        }
                                    }
                                }
                            }
                            rc = ((12 as i32)).wrapping_neg();
                            break '__lbl_fail_imm_cmd_construct;
                        }
                        ipa3_init_imm_cmd_desc(((((desc).wrapping_offset((num_cmd) as isize))) as *mut ipa3_desc), (*(cmd_pyld).wrapping_offset((num_cmd) as isize)));
                        { let __old = num_cmd; let __nv = (__old).wrapping_add(1); num_cmd = __nv; __nv };
                    }
                    if lcl_hash {
                        if ((num_cmd) >= (((entries) as i32))) {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d number of commands is out of range: IP = %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_flt_v3\0".as_ptr()) as *const u8), (786 as i32), ip) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d number of commands is out of range: IP = %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_flt_v3\0".as_ptr()) as *const u8), (786 as i32), ip);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d number of commands is out of range: IP = %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_flt_v3\0".as_ptr()) as *const u8), (786 as i32), ip);
                                        }
                                    }
                                }
                            }
                            rc = ((105 as i32)).wrapping_neg();
                            break '__lbl_fail_imm_cmd_construct;
                        }
                        (mem_cmd).is_read = ((0 as i32)) != 0;
                        (mem_cmd).skip_pipeline_clear = ((0 as i32)) != 0;
                        (mem_cmd).pipeline_clear_options = (0 as u32);
                        (mem_cmd).size = ((alloc_params).hash_bdy).size;
                        (mem_cmd).system_addr = ((alloc_params).hash_bdy).phys_base;
                        (mem_cmd).local_addr = lcl_hash_bdy;
                        (*(cmd_pyld).wrapping_offset((num_cmd) as isize)) = ipahal_construct_imm_cmd((((11 as i32)) as u32), (((((&raw mut (mem_cmd))) as *mut ipahal_imm_cmd_dma_shared_mem)) as *const core::ffi::c_void), ((0 as i32)) != 0);
                        if (!(!((*(cmd_pyld).wrapping_offset((num_cmd) as isize))).is_null())) {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d fail construct dma_shared_mem cmd: IP = %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_flt_v3\0".as_ptr()) as *const u8), (801 as i32), ip) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail construct dma_shared_mem cmd: IP = %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_flt_v3\0".as_ptr()) as *const u8), (801 as i32), ip);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail construct dma_shared_mem cmd: IP = %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_flt_v3\0".as_ptr()) as *const u8), (801 as i32), ip);
                                        }
                                    }
                                }
                            }
                            rc = ((12 as i32)).wrapping_neg();
                            break '__lbl_fail_imm_cmd_construct;
                        }
                        ipa3_init_imm_cmd_desc(((((desc).wrapping_offset((num_cmd) as isize))) as *mut ipa3_desc), (*(cmd_pyld).wrapping_offset((num_cmd) as isize)));
                        { let __old = num_cmd; let __nv = (__old).wrapping_add(1); num_cmd = __nv; __nv };
                    }
                    remaining_num_cmd = num_cmd;
                    desc_to_send = desc;
                    '__kf_loop_4: while ((remaining_num_cmd) > ((0 as i32))) {
                        num_cmd_to_send = (if ((remaining_num_cmd) > ((10 as i32))) { (10 as i32) } else { remaining_num_cmd });
                        { let __old = remaining_num_cmd; let __nv = __old.wrapping_sub(num_cmd_to_send); remaining_num_cmd = __nv; __nv };
                        if (ipa3_send_cmd(((num_cmd_to_send) as u16), desc_to_send)) != 0 {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d fail to send immediate command batch\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_flt_v3\0".as_ptr()) as *const u8), (823 as i32)) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to send immediate command batch\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_flt_v3\0".as_ptr()) as *const u8), (823 as i32));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to send immediate command batch\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_flt_v3\0".as_ptr()) as *const u8), (823 as i32));
                                        }
                                    }
                                }
                            }
                            rc = ((14 as i32)).wrapping_neg();
                            break '__lbl_fail_imm_cmd_construct;
                        }
                        { let __old = desc_to_send; let __nv = __old.wrapping_offset((num_cmd_to_send) as isize); desc_to_send = __nv; __nv };
                    }
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Hashable HEAD\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_flt_v3\0".as_ptr()) as *const u8), (830 as i32));
                            }
                        }
                    }
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Non-Hashable HEAD\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_flt_v3\0".as_ptr()) as *const u8), (834 as i32));
                            }
                        }
                    }
                    if (((alloc_params).hash_bdy).size) != 0 {
                        {
                            (0 as i32);
                            if !(ipa3_ctx).is_null() {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Hashable BODY\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_flt_v3\0".as_ptr()) as *const u8), (839 as i32));
                                }
                            }
                        }
                    }
                    if (((alloc_params).nhash_bdy).size) != 0 {
                        {
                            (0 as i32);
                            if !(ipa3_ctx).is_null() {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Non-Hashable BODY\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_flt_v3\0".as_ptr()) as *const u8), (846 as i32));
                                }
                            }
                        }
                    }
                    __ipa_reap_sys_flt_tbls(ip, (0 as u32));
                    __ipa_reap_sys_flt_tbls(ip, (((1 as i32)) as u32));
                } // label: fail_imm_cmd_construct
                {
                    i = (0 as i32);
                    let mut __kf_first_5: bool = true;
                    '__kf_loop_5: loop {
                        if __kf_first_5 { __kf_first_5 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < (num_cmd))) { break '__kf_loop_5; }
                        ipahal_destroy_imm_cmd((*(cmd_pyld).wrapping_offset((i) as isize)));
                    }
                }
            } // label: fail_reg_write_construct
            kfree(((desc) as *const core::ffi::c_void));
            kfree(((cmd_pyld) as *const core::ffi::c_void));
        } // label: fail_size_valid
        if (((alloc_params).hash_hdr).size) != 0 {
            ipahal_free_dma_mem((((&raw mut (alloc_params).hash_hdr)) as *mut ipa_mem_buffer));
        }
        ipahal_free_dma_mem((((&raw mut (alloc_params).nhash_hdr)) as *mut ipa_mem_buffer));
        if (((alloc_params).hash_bdy).size) != 0 {
            ipahal_free_dma_mem((((&raw mut (alloc_params).hash_bdy)) as *mut ipa_mem_buffer));
        }
        if (((alloc_params).nhash_bdy).size) != 0 {
            ipahal_free_dma_mem((((&raw mut (alloc_params).nhash_bdy)) as *mut ipa_mem_buffer));
        }
    } // label: prep_failed
    return rc;
    0 as i32
}

// source line 873
unsafe extern "C" fn __ipa_validate_flt_rule(mut rule: *const ipa_flt_rule_i, mut rt_tbl: *mut *mut ipa3_rt_tbl, mut ip: u32) -> i32 {
    let mut index: i32 = 0 as i32;
    '__lbl_error: {
        if (((*(rule)).action) != ((((3 as i32)) as u32))) {
            if (!(((*(rule)).eq_attrib_type) != 0)) {
                if (!(((*(rule)).rt_tbl_hdl) != 0)) {
                    {
                        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__ipa_validate_flt_rule\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d invalid RT tbl\n\0".as_ptr()) as *const u8), ((b"__ipa_validate_flt_rule\0".as_ptr()) as *const u8), (881 as i32)) };
}
 };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid RT tbl\n\0".as_ptr()) as *const u8), ((b"__ipa_validate_flt_rule\0".as_ptr()) as *const u8), (881 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid RT tbl\n\0".as_ptr()) as *const u8), ((b"__ipa_validate_flt_rule\0".as_ptr()) as *const u8), (881 as i32));
                                }
                            }
                        }
                    }
                    break '__lbl_error;
                }
                (*(rt_tbl)) = ((ipa3_id_find((*(rule)).rt_tbl_hdl)) as *mut ipa3_rt_tbl);
                if (((*(rt_tbl))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_tbl))) {
                    {
                        { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"__ipa_validate_flt_rule\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d RT tbl not found\n\0".as_ptr()) as *const u8), ((b"__ipa_validate_flt_rule\0".as_ptr()) as *const u8), (887 as i32)) };
}
 };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d RT tbl not found\n\0".as_ptr()) as *const u8), ((b"__ipa_validate_flt_rule\0".as_ptr()) as *const u8), (887 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d RT tbl not found\n\0".as_ptr()) as *const u8), ((b"__ipa_validate_flt_rule\0".as_ptr()) as *const u8), (887 as i32));
                                }
                            }
                        }
                    }
                    break '__lbl_error;
                }
                if (((*((*(rt_tbl)))).cookie) != ((((1468208645 as i32)) as u32))) {
                    {
                        { static mut _rs__2: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"__ipa_validate_flt_rule\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d RT table cookie is invalid\n\0".as_ptr()) as *const u8), ((b"__ipa_validate_flt_rule\0".as_ptr()) as *const u8), (892 as i32)) };
}
 };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d RT table cookie is invalid\n\0".as_ptr()) as *const u8), ((b"__ipa_validate_flt_rule\0".as_ptr()) as *const u8), (892 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d RT table cookie is invalid\n\0".as_ptr()) as *const u8), ((b"__ipa_validate_flt_rule\0".as_ptr()) as *const u8), (892 as i32));
                                }
                            }
                        }
                    }
                    break '__lbl_error;
                }
            } else {
                if (((*(rule)).rt_tbl_idx) > ((if ((ip) == ((0 as u32))) { (*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v4_modem_rt_index_hi } else { (*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v6_modem_rt_index_hi }))) {
                    {
                        { static mut _rs__3: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__3))) as *mut ratelimit_state), ((b"__ipa_validate_flt_rule\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d invalid RT tbl\n\0".as_ptr()) as *const u8), ((b"__ipa_validate_flt_rule\0".as_ptr()) as *const u8), (899 as i32)) };
}
 };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid RT tbl\n\0".as_ptr()) as *const u8), ((b"__ipa_validate_flt_rule\0".as_ptr()) as *const u8), (899 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid RT tbl\n\0".as_ptr()) as *const u8), ((b"__ipa_validate_flt_rule\0".as_ptr()) as *const u8), (899 as i32));
                                }
                            }
                        }
                    }
                    break '__lbl_error;
                }
            }
        } else {
            if (((*(rule)).rt_tbl_idx) > ((0 as u32))) {
                {
                    { static mut _rs__4: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__4))) as *mut ratelimit_state), ((b"__ipa_validate_flt_rule\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d invalid RT tbl\n\0".as_ptr()) as *const u8), ((b"__ipa_validate_flt_rule\0".as_ptr()) as *const u8), (905 as i32)) };
}
 };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid RT tbl\n\0".as_ptr()) as *const u8), ((b"__ipa_validate_flt_rule\0".as_ptr()) as *const u8), (905 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid RT tbl\n\0".as_ptr()) as *const u8), ((b"__ipa_validate_flt_rule\0".as_ptr()) as *const u8), (905 as i32));
                            }
                        }
                    }
                }
                break '__lbl_error;
            }
        }
        if (((*(ipa3_ctx)).ipa_hw_type) >= ((((14 as i32)) as u32))) {
            if ((*(rule)).pdn_idx) != 0 {
                if (((((*(rule)).action) == ((((3 as i32)) as u32)))) || ((((*(rule)).action) == ((0 as u32))))) {
                    {
                        { static mut _rs__5: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__5))) as *mut ratelimit_state), ((b"__ipa_validate_flt_rule\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d PDN index should be 0 when action is not pass to NAT\n\0".as_ptr()) as *const u8), ((b"__ipa_validate_flt_rule\0".as_ptr()) as *const u8), (915 as i32)) };
}
 };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d PDN index should be 0 when action is not pass to NAT\n\0".as_ptr()) as *const u8), ((b"__ipa_validate_flt_rule\0".as_ptr()) as *const u8), (915 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d PDN index should be 0 when action is not pass to NAT\n\0".as_ptr()) as *const u8), ((b"__ipa_validate_flt_rule\0".as_ptr()) as *const u8), (915 as i32));
                                }
                            }
                        }
                    }
                    break '__lbl_error;
                } else {
                    if (((((*(rule)).pdn_idx) as i32)) >= (ipa3_get_max_pdn())) {
                        {
                            { static mut _rs__6: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__6))) as *mut ratelimit_state), ((b"__ipa_validate_flt_rule\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d PDN index %d is too large\n\0".as_ptr()) as *const u8), ((b"__ipa_validate_flt_rule\0".as_ptr()) as *const u8), (920 as i32), (((*(rule)).pdn_idx) as i32)) };
}
 };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d PDN index %d is too large\n\0".as_ptr()) as *const u8), ((b"__ipa_validate_flt_rule\0".as_ptr()) as *const u8), (920 as i32), (((*(rule)).pdn_idx) as i32));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d PDN index %d is too large\n\0".as_ptr()) as *const u8), ((b"__ipa_validate_flt_rule\0".as_ptr()) as *const u8), (920 as i32), (((*(rule)).pdn_idx) as i32));
                                    }
                                }
                            }
                        }
                        break '__lbl_error;
                    }
                }
            }
        }
        if ((*(rule)).rule_id) != 0 {
            if (((((((*(rule)).rule_id) as u32)) < (ipahal_get_rule_id_hi_bit()))) || ((((((*(rule)).rule_id) as u32)) >= (((((ipahal_get_rule_id_hi_bit()) << (((1 as i32)) as u32))).wrapping_sub((((1 as i32)) as u32))))))) {
                {
                    { static mut _rs__7: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__7))) as *mut ratelimit_state), ((b"__ipa_validate_flt_rule\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d invalid rule_id provided 0x%x\nrule_id with bit 0x%x are auto generated\n\0".as_ptr()) as *const u8), ((b"__ipa_validate_flt_rule\0".as_ptr()) as *const u8), (932 as i32), (((*(rule)).rule_id) as i32), ipahal_get_rule_id_hi_bit()) };
}
 };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid rule_id provided 0x%x\nrule_id with bit 0x%x are auto generated\n\0".as_ptr()) as *const u8), ((b"__ipa_validate_flt_rule\0".as_ptr()) as *const u8), (932 as i32), (((*(rule)).rule_id) as i32), ipahal_get_rule_id_hi_bit());
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid rule_id provided 0x%x\nrule_id with bit 0x%x are auto generated\n\0".as_ptr()) as *const u8), ((b"__ipa_validate_flt_rule\0".as_ptr()) as *const u8), (932 as i32), (((*(rule)).rule_id) as i32), ipahal_get_rule_id_hi_bit());
                            }
                        }
                    }
                }
                break '__lbl_error;
            }
        }
        if (((*(ipa3_ctx)).ipa_hw_type) >= ((((17 as i32)) as u32))) {
            if ((((((*(rule)).enable_stats) as i32)) != 0) && (((((*(rule)).cnt_idx) as i32)) != 0)) {
                if (!(ipahal_is_rule_cnt_id_valid((*(rule)).cnt_idx))) {
                    {
                        { static mut _rs__8: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__8))) as *mut ratelimit_state), ((b"__ipa_validate_flt_rule\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d invalid cnt_idx %hhu out of range\n\0".as_ptr()) as *const u8), ((b"__ipa_validate_flt_rule\0".as_ptr()) as *const u8), (942 as i32), (((*(rule)).cnt_idx) as i32)) };
}
 };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid cnt_idx %hhu out of range\n\0".as_ptr()) as *const u8), ((b"__ipa_validate_flt_rule\0".as_ptr()) as *const u8), (942 as i32), (((*(rule)).cnt_idx) as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid cnt_idx %hhu out of range\n\0".as_ptr()) as *const u8), ((b"__ipa_validate_flt_rule\0".as_ptr()) as *const u8), (942 as i32), (((*(rule)).cnt_idx) as i32));
                                }
                            }
                        }
                    }
                    break '__lbl_error;
                }
                index = (((((*(rule)).cnt_idx) as i32)).wrapping_sub((1 as i32)));
                if (!((*((((&raw mut ((*(ipa3_ctx)).flt_rt_counters).used_hw)) as *mut bool)).wrapping_offset((index) as isize)))) {
                    {
                        { static mut _rs__9: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__9))) as *mut ratelimit_state), ((b"__ipa_validate_flt_rule\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d invalid cnt_idx %hhu not alloc by driver\n\0".as_ptr()) as *const u8), ((b"__ipa_validate_flt_rule\0".as_ptr()) as *const u8), (949 as i32), (((*(rule)).cnt_idx) as i32)) };
}
 };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid cnt_idx %hhu not alloc by driver\n\0".as_ptr()) as *const u8), ((b"__ipa_validate_flt_rule\0".as_ptr()) as *const u8), (949 as i32), (((*(rule)).cnt_idx) as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid cnt_idx %hhu not alloc by driver\n\0".as_ptr()) as *const u8), ((b"__ipa_validate_flt_rule\0".as_ptr()) as *const u8), (949 as i32), (((*(rule)).cnt_idx) as i32));
                                }
                            }
                        }
                    }
                    break '__lbl_error;
                }
            }
        } else {
            if ((*(rule)).enable_stats) != 0 {
                {
                    { static mut _rs__10: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__10))) as *mut ratelimit_state), ((b"__ipa_validate_flt_rule\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d enable_stats won't support on ipa_hw_type %d\n\0".as_ptr()) as *const u8), ((b"__ipa_validate_flt_rule\0".as_ptr()) as *const u8), (957 as i32), (*(ipa3_ctx)).ipa_hw_type) };
}
 };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d enable_stats won't support on ipa_hw_type %d\n\0".as_ptr()) as *const u8), ((b"__ipa_validate_flt_rule\0".as_ptr()) as *const u8), (957 as i32), (*(ipa3_ctx)).ipa_hw_type);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d enable_stats won't support on ipa_hw_type %d\n\0".as_ptr()) as *const u8), ((b"__ipa_validate_flt_rule\0".as_ptr()) as *const u8), (957 as i32), (*(ipa3_ctx)).ipa_hw_type);
                            }
                        }
                    }
                }
                break '__lbl_error;
            }
        }
        return (0 as i32);
    } // label: error
    return ((1 as i32)).wrapping_neg();
    0 as i32
}

// source line 967
unsafe extern "C" fn __ipa_create_flt_entry(mut entry: *mut *mut ipa3_flt_entry, mut rule: *const ipa_flt_rule_i, mut rt_tbl: *mut ipa3_rt_tbl, mut tbl: *mut ipa3_flt_tbl, mut user: bool) -> i32 {
    let mut id: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_error: {
        '__lbl_rule_id_fail: {
            (*(entry)) = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = kmem_cache_alloc_noprof((*(ipa3_ctx)).flt_rule_cache, (3520 as u32));
    {
    }
} else {
    _res = kmem_cache_alloc_noprof((*(ipa3_ctx)).flt_rule_cache, (3520 as u32));
}
_res } }) as *mut ipa3_flt_entry);
            if (!(!((*(entry))).is_null())) {
                break '__lbl_error;
            }
            INIT_LIST_HEAD((((&raw mut (*((*(entry)))).link)) as *mut list_head));
            (*((*(entry)))).rule = (*(rule));
            (*((*(entry)))).cookie = (((1468208646 as i32)) as u32);
            (*((*(entry)))).rt_tbl = rt_tbl;
            (*((*(entry)))).tbl = tbl;
            if ((*(rule)).rule_id) != 0 {
                id = (((*(rule)).rule_id) as i32);
            } else {
                id = ipa3_alloc_rule_id((*(tbl)).rule_ids);
                if ((id) < ((0 as i32))) {
                    {
                        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__ipa_create_flt_entry\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d failed to allocate rule id\n\0".as_ptr()) as *const u8), ((b"__ipa_create_flt_entry\0".as_ptr()) as *const u8), (986 as i32)) };
}
 };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to allocate rule id\n\0".as_ptr()) as *const u8), ((b"__ipa_create_flt_entry\0".as_ptr()) as *const u8), (986 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to allocate rule id\n\0".as_ptr()) as *const u8), ((b"__ipa_create_flt_entry\0".as_ptr()) as *const u8), (986 as i32));
                                }
                            }
                        }
                    }
                    (0 as i32);
                    break '__lbl_rule_id_fail;
                }
            }
            (*((*(entry)))).rule_id = ((id) as u16);
            (*((*(entry)))).ipacm_installed = user;
            if ((*(rule)).enable_stats) != 0 {
                (*((*(entry)))).cnt_idx = (*(rule)).cnt_idx;
            } else {
                (*((*(entry)))).cnt_idx = (0 as u8);
            }
            return (0 as i32);
        } // label: rule_id_fail
        kmem_cache_free((*(ipa3_ctx)).flt_rule_cache, (((*(entry))) as *mut core::ffi::c_void));
    } // label: error
    return ((1 as i32)).wrapping_neg();
    0 as i32
}

// source line 1005
unsafe extern "C" fn __ipa_finish_flt_rule_add(mut tbl: *mut ipa3_flt_tbl, mut entry: *mut ipa3_flt_entry, mut rule_hdl: *mut u32) -> i32 {
    let mut id: i32 = 0 as i32;
    '__lbl_ipa_insert_failed: {
        if (((*(tbl)).rule_cnt) < ((((512 as i32)) as u32))) {
            { let __lp = ((&raw mut (*(tbl)).rule_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        } else {
            return ((22 as i32)).wrapping_neg();
        }
        if !((*(entry)).rt_tbl).is_null() {
            { let __lp = ((&raw mut (*((*(entry)).rt_tbl)).ref_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
        id = ipa3_id_alloc(((entry) as *mut core::ffi::c_void));
        if ((id) < ((0 as i32))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__ipa_finish_flt_rule_add\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d failed to add to tree\n\0".as_ptr()) as *const u8), ((b"__ipa_finish_flt_rule_add\0".as_ptr()) as *const u8), (1018 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to add to tree\n\0".as_ptr()) as *const u8), ((b"__ipa_finish_flt_rule_add\0".as_ptr()) as *const u8), (1018 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to add to tree\n\0".as_ptr()) as *const u8), ((b"__ipa_finish_flt_rule_add\0".as_ptr()) as *const u8), (1018 as i32));
                        }
                    }
                }
            }
            (0 as i32);
            break '__lbl_ipa_insert_failed;
        }
        (*(rule_hdl)) = ((id) as u32);
        (*(entry)).id = id;
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d add flt rule rule_cnt=%d\n\0".as_ptr()) as *const u8), ((b"__ipa_finish_flt_rule_add\0".as_ptr()) as *const u8), (1024 as i32), (*(tbl)).rule_cnt);
                }
            }
        }
        return (0 as i32);
    } // label: ipa_insert_failed
    if !((*(entry)).rt_tbl).is_null() {
        { let __lp = ((&raw mut (*((*(entry)).rt_tbl)).ref_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    }
    { let __lp = ((&raw mut (*(tbl)).rule_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    return ((1 as i32)).wrapping_neg();
    0 as i32
}

// source line 1034
unsafe extern "C" fn __ipa_add_flt_rule(mut tbl: *mut ipa3_flt_tbl, mut ip: u32, mut rule: *const ipa_flt_rule_i, mut add_rear: u8, mut rule_hdl: *mut u32, mut user: bool) -> i32 {
    let mut entry: *mut ipa3_flt_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_flt_entry);
    let mut rt_tbl: *mut ipa3_rt_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_tbl);
    '__lbl_error: {
        '__lbl_ipa_insert_failed: {
            rt_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_tbl);
            if (__ipa_validate_flt_rule(rule, (((&raw mut (rt_tbl))) as *mut *mut ipa3_rt_tbl), ip)) != 0 {
                break '__lbl_error;
            }
            if (__ipa_create_flt_entry((((&raw mut (entry))) as *mut *mut ipa3_flt_entry), rule, rt_tbl, tbl, user)) != 0 {
                break '__lbl_error;
            }
            if (add_rear) != 0 {
                if (*(tbl)).sticky_rear {
                    list_add_tail((((&raw mut (*(entry)).link)) as *mut list_head), ((*(tbl)).head_flt_rule_list).prev);
                } else {
                    list_add_tail((((&raw mut (*(entry)).link)) as *mut list_head), (((&raw mut (*(tbl)).head_flt_rule_list)) as *mut list_head));
                }
            } else {
                list_add((((&raw mut (*(entry)).link)) as *mut list_head), (((&raw mut (*(tbl)).head_flt_rule_list)) as *mut list_head));
            }
            if (__ipa_finish_flt_rule_add(tbl, entry, rule_hdl)) != 0 {
                break '__lbl_ipa_insert_failed;
            }
            return (0 as i32);
        } // label: ipa_insert_failed
        list_del((((&raw mut (*(entry)).link)) as *mut list_head));
        if (((((((*(entry)).rule_id) as u32)) < (ipahal_get_rule_id_hi_bit()))) && ((((((*(entry)).rule_id) as u32)) >= (ipahal_get_low_rule_id())))) {
            idr_remove((*((*(entry)).tbl)).rule_ids, (((*(entry)).rule_id) as u64));
        }
        kmem_cache_free((*(ipa3_ctx)).flt_rule_cache, ((entry) as *mut core::ffi::c_void));
    } // label: error
    return ((1 as i32)).wrapping_neg();
    0 as i32
}

// source line 1073
unsafe extern "C" fn __ipa_add_flt_rule_after(mut tbl: *mut ipa3_flt_tbl, mut rule: *const ipa_flt_rule_i, mut rule_hdl: *mut u32, mut ip: u32, mut add_after_entry: *mut *mut ipa3_flt_entry) -> i32 {
    let mut entry: *mut ipa3_flt_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_flt_entry);
    let mut rt_tbl: *mut ipa3_rt_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_tbl);
    '__lbl_error: {
        '__lbl_ipa_insert_failed: {
            rt_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_tbl);
            if (!(!((*(add_after_entry))).is_null())) {
                break '__lbl_error;
            }
            if ((((rule) == ((core::ptr::null_mut::<core::ffi::c_void>() as *const ipa_flt_rule_i)))) || (((rule_hdl) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))))) {
                {
                    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__ipa_add_flt_rule_after\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d bad parms rule=%pK rule_hdl=%pK\n\0".as_ptr()) as *const u8), ((b"__ipa_add_flt_rule_after\0".as_ptr()) as *const u8), (1087 as i32), rule, rule_hdl) };
}
 };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad parms rule=%pK rule_hdl=%pK\n\0".as_ptr()) as *const u8), ((b"__ipa_add_flt_rule_after\0".as_ptr()) as *const u8), (1087 as i32), rule, rule_hdl);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad parms rule=%pK rule_hdl=%pK\n\0".as_ptr()) as *const u8), ((b"__ipa_add_flt_rule_after\0".as_ptr()) as *const u8), (1087 as i32), rule, rule_hdl);
                            }
                        }
                    }
                }
                break '__lbl_error;
            }
            if (__ipa_validate_flt_rule(rule, (((&raw mut (rt_tbl))) as *mut *mut ipa3_rt_tbl), ip)) != 0 {
                break '__lbl_error;
            }
            if (__ipa_create_flt_entry((((&raw mut (entry))) as *mut *mut ipa3_flt_entry), rule, rt_tbl, tbl, ((1 as i32)) != 0)) != 0 {
                break '__lbl_error;
            }
            list_add((((&raw mut (*(entry)).link)) as *mut list_head), (((&raw mut (*((*(add_after_entry)))).link)) as *mut list_head));
            if (__ipa_finish_flt_rule_add(tbl, entry, rule_hdl)) != 0 {
                break '__lbl_ipa_insert_failed;
            }
            (*(add_after_entry)) = entry;
            return (0 as i32);
        } // label: ipa_insert_failed
        list_del((((&raw mut (*(entry)).link)) as *mut list_head));
        if (((((((*(entry)).rule_id) as u32)) < (ipahal_get_rule_id_hi_bit()))) && ((((((*(entry)).rule_id) as u32)) >= (ipahal_get_low_rule_id())))) {
            idr_remove((*((*(entry)).tbl)).rule_ids, (((*(entry)).rule_id) as u64));
        }
        kmem_cache_free((*(ipa3_ctx)).flt_rule_cache, ((entry) as *mut core::ffi::c_void));
    } // label: error
    (*(add_after_entry)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_flt_entry);
    return ((1 as i32)).wrapping_neg();
    0 as i32
}

// source line 1122
unsafe extern "C" fn __ipa_del_flt_rule(mut rule_hdl: u32) -> i32 {
    let mut entry: *mut ipa3_flt_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_flt_entry);
    let mut id: i32 = 0 as i32;
    entry = ((ipa3_id_find(rule_hdl)) as *mut ipa3_flt_entry);
    if ((entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_flt_entry))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__ipa_del_flt_rule\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d lookup failed\n\0".as_ptr()) as *const u8), ((b"__ipa_del_flt_rule\0".as_ptr()) as *const u8), (1129 as i32)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d lookup failed\n\0".as_ptr()) as *const u8), ((b"__ipa_del_flt_rule\0".as_ptr()) as *const u8), (1129 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d lookup failed\n\0".as_ptr()) as *const u8), ((b"__ipa_del_flt_rule\0".as_ptr()) as *const u8), (1129 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(entry)).cookie) != ((((1468208646 as i32)) as u32))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__ipa_del_flt_rule\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d bad params\n\0".as_ptr()) as *const u8), ((b"__ipa_del_flt_rule\0".as_ptr()) as *const u8), (1134 as i32)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad params\n\0".as_ptr()) as *const u8), ((b"__ipa_del_flt_rule\0".as_ptr()) as *const u8), (1134 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad params\n\0".as_ptr()) as *const u8), ((b"__ipa_del_flt_rule\0".as_ptr()) as *const u8), (1134 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    id = (*(entry)).id;
    list_del((((&raw mut (*(entry)).link)) as *mut list_head));
    { let __lp = ((&raw mut (*((*(entry)).tbl)).rule_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    if ((!((*(entry)).rt_tbl).is_null()) && ((!(ipa3_check_idr_if_freed((((*(entry)).rt_tbl) as *mut core::ffi::c_void)))))) {
        { let __lp = ((&raw mut (*((*(entry)).rt_tbl)).ref_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d del flt rule rule_cnt=%d rule_id=%d\n\0".as_ptr()) as *const u8), ((b"__ipa_del_flt_rule\0".as_ptr()) as *const u8), (1144 as i32), (*((*(entry)).tbl)).rule_cnt, (((*(entry)).rule_id) as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d del flt rule rule_cnt=%d rule_id=%d\n\0".as_ptr()) as *const u8), ((b"__ipa_del_flt_rule\0".as_ptr()) as *const u8), (1144 as i32), (*((*(entry)).tbl)).rule_cnt, (((*(entry)).rule_id) as i32));
                }
            }
        }
    }
    (*(entry)).cookie = (0 as u32);
    if (((((((*(entry)).rule_id) as u32)) < (ipahal_get_rule_id_hi_bit()))) && ((((((*(entry)).rule_id) as u32)) >= (ipahal_get_low_rule_id())))) {
        idr_remove((*((*(entry)).tbl)).rule_ids, (((*(entry)).rule_id) as u64));
    }
    kmem_cache_free((*(ipa3_ctx)).flt_rule_cache, ((entry) as *mut core::ffi::c_void));
    ipa3_id_remove(((id) as u32));
    return (0 as i32);
}

// source line 1159
unsafe extern "C" fn __ipa_mdfy_flt_rule(mut frule: *mut ipa_flt_rule_mdfy_i, mut ip: u32) -> i32 {
    let mut entry: *mut ipa3_flt_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_flt_entry);
    let mut rt_tbl: *mut ipa3_rt_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_tbl);
    '__lbl_error: {
        rt_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_tbl);
        entry = ((ipa3_id_find((*(frule)).rule_hdl)) as *mut ipa3_flt_entry);
        if ((entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_flt_entry))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__ipa_mdfy_flt_rule\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d lookup failed\n\0".as_ptr()) as *const u8), ((b"__ipa_mdfy_flt_rule\0".as_ptr()) as *const u8), (1167 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d lookup failed\n\0".as_ptr()) as *const u8), ((b"__ipa_mdfy_flt_rule\0".as_ptr()) as *const u8), (1167 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d lookup failed\n\0".as_ptr()) as *const u8), ((b"__ipa_mdfy_flt_rule\0".as_ptr()) as *const u8), (1167 as i32));
                        }
                    }
                }
            }
            break '__lbl_error;
        }
        if (((*(entry)).cookie) != ((((1468208646 as i32)) as u32))) {
            {
                { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"__ipa_mdfy_flt_rule\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d bad params\n\0".as_ptr()) as *const u8), ((b"__ipa_mdfy_flt_rule\0".as_ptr()) as *const u8), (1172 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad params\n\0".as_ptr()) as *const u8), ((b"__ipa_mdfy_flt_rule\0".as_ptr()) as *const u8), (1172 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad params\n\0".as_ptr()) as *const u8), ((b"__ipa_mdfy_flt_rule\0".as_ptr()) as *const u8), (1172 as i32));
                        }
                    }
                }
            }
            break '__lbl_error;
        }
        if (__ipa_validate_flt_rule((((((&raw mut (*(frule)).rule)) as *mut ipa_flt_rule_i)) as *const ipa_flt_rule_i), (((&raw mut (rt_tbl))) as *mut *mut ipa3_rt_tbl), ip)) != 0 {
            break '__lbl_error;
        }
        if !((*(entry)).rt_tbl).is_null() {
            { let __lp = ((&raw mut (*((*(entry)).rt_tbl)).ref_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        }
        (*(entry)).rule = (*(frule)).rule;
        (*(entry)).rt_tbl = rt_tbl;
        if !((*(entry)).rt_tbl).is_null() {
            { let __lp = ((&raw mut (*((*(entry)).rt_tbl)).ref_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
        (*(entry)).hw_len = (0 as u32);
        (*(entry)).prio = (0 as u16);
        if (((*(frule)).rule).enable_stats) != 0 {
            (*(entry)).cnt_idx = ((*(frule)).rule).cnt_idx;
        } else {
            (*(entry)).cnt_idx = (0 as u8);
        }
        return (0 as i32);
    } // label: error
    return ((1 as i32)).wrapping_neg();
    0 as i32
}

// source line 1199
unsafe extern "C" fn __ipa_add_flt_get_ep_idx(mut ep: u32, mut ipa_ep_idx: *mut i32) -> i32 {
    (*(ipa_ep_idx)) = ipa_get_ep_mapping(ep);
    if (((((*(ipa_ep_idx))) < ((0 as i32)))) || ((((((*(ipa_ep_idx))) as u32)) >= (ipa3_get_max_num_pipes())))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__ipa_add_flt_get_ep_idx\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d ep not valid ep=%d\n\0".as_ptr()) as *const u8), ((b"__ipa_add_flt_get_ep_idx\0".as_ptr()) as *const u8), (1203 as i32), ep) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ep not valid ep=%d\n\0".as_ptr()) as *const u8), ((b"__ipa_add_flt_get_ep_idx\0".as_ptr()) as *const u8), (1203 as i32), ep);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ep not valid ep=%d\n\0".as_ptr()) as *const u8), ((b"__ipa_add_flt_get_ep_idx\0".as_ptr()) as *const u8), (1203 as i32), ep);
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((((*((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset(((*(ipa_ep_idx))) as isize))).valid) == ((0 as i32))) {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__ipa_add_flt_get_ep_idx\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d ep not connected ep_idx=%d\n\0".as_ptr()) as *const u8), ((b"__ipa_add_flt_get_ep_idx\0".as_ptr()) as *const u8), (1207 as i32), (*(ipa_ep_idx))) };
}
 };
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ep not connected ep_idx=%d\n\0".as_ptr()) as *const u8), ((b"__ipa_add_flt_get_ep_idx\0".as_ptr()) as *const u8), (1207 as i32), (*(ipa_ep_idx)));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ep not connected ep_idx=%d\n\0".as_ptr()) as *const u8), ((b"__ipa_add_flt_get_ep_idx\0".as_ptr()) as *const u8), (1207 as i32), (*(ipa_ep_idx)));
                }
            }
        }
    }
    if (!(ipa_is_ep_support_flt((*(ipa_ep_idx))))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__ipa_add_flt_get_ep_idx\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d ep do not support filtering ep=%d\n\0".as_ptr()) as *const u8), ((b"__ipa_add_flt_get_ep_idx\0".as_ptr()) as *const u8), (1210 as i32), ep) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ep do not support filtering ep=%d\n\0".as_ptr()) as *const u8), ((b"__ipa_add_flt_get_ep_idx\0".as_ptr()) as *const u8), (1210 as i32), ep);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ep do not support filtering ep=%d\n\0".as_ptr()) as *const u8), ((b"__ipa_add_flt_get_ep_idx\0".as_ptr()) as *const u8), (1210 as i32), ep);
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1217
unsafe extern "C" fn __ipa_add_ep_flt_rule(mut ip: u32, mut ep: u32, mut rule: *const ipa_flt_rule_i, mut add_rear: u8, mut rule_hdl: *mut u32, mut user: bool) -> i32 {
    let mut tbl: *mut ipa3_flt_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_flt_tbl);
    let mut ipa_ep_idx: i32 = 0 as i32;
    if ((((((rule) == ((core::ptr::null_mut::<core::ffi::c_void>() as *const ipa_flt_rule_i)))) || (((rule_hdl) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u32)))))) || (((ep) >= ((((134 as i32)) as u32))))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__ipa_add_ep_flt_rule\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d bad parms rule=%pK rule_hdl=%pK ep=%d\n\0".as_ptr()) as *const u8), ((b"__ipa_add_ep_flt_rule\0".as_ptr()) as *const u8), (1226 as i32), rule, rule_hdl, ep) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad parms rule=%pK rule_hdl=%pK ep=%d\n\0".as_ptr()) as *const u8), ((b"__ipa_add_ep_flt_rule\0".as_ptr()) as *const u8), (1226 as i32), rule, rule_hdl, ep);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad parms rule=%pK rule_hdl=%pK ep=%d\n\0".as_ptr()) as *const u8), ((b"__ipa_add_ep_flt_rule\0".as_ptr()) as *const u8), (1226 as i32), rule, rule_hdl, ep);
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (__ipa_add_flt_get_ep_idx(ep, (((&raw mut (ipa_ep_idx))) as *mut i32))) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    if ((((ipa_ep_idx) as u32)) >= (ipa3_get_max_num_pipes())) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__ipa_add_ep_flt_rule\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d invalid ipa_ep_idx=%d\n\0".as_ptr()) as *const u8), ((b"__ipa_add_ep_flt_rule\0".as_ptr()) as *const u8), (1234 as i32), ipa_ep_idx) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid ipa_ep_idx=%d\n\0".as_ptr()) as *const u8), ((b"__ipa_add_ep_flt_rule\0".as_ptr()) as *const u8), (1234 as i32), ipa_ep_idx);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid ipa_ep_idx=%d\n\0".as_ptr()) as *const u8), ((b"__ipa_add_ep_flt_rule\0".as_ptr()) as *const u8), (1234 as i32), ipa_ep_idx);
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    tbl = (((((((((((&raw mut (*(ipa3_ctx)).flt_tbl)) as *mut [ipa3_flt_tbl; 2])).wrapping_offset((ipa_ep_idx) as isize))) as *mut ipa3_flt_tbl)).wrapping_offset((ip) as isize))) as *mut ipa3_flt_tbl);
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d add ep flt rule ip=%d ep=%d\n\0".as_ptr()) as *const u8), ((b"__ipa_add_ep_flt_rule\0".as_ptr()) as *const u8), (1239 as i32), ip, ep);
            }
        }
    }
    return __ipa_add_flt_rule(tbl, ip, rule, add_rear, rule_hdl, user);
}

// source line 1244
unsafe extern "C" fn __ipa_convert_flt_rule_in(mut rule_in: ipa_flt_rule, mut rule_out: *mut ipa_flt_rule_i) {
    memset(((rule_out) as *mut core::ffi::c_void), (0 as i32), (368u64));
    memcpy(((rule_out) as *mut core::ffi::c_void), (((((&raw mut (rule_in))) as *mut ipa_flt_rule)) as *const core::ffi::c_void), (360u64));
}

// source line 1258
unsafe extern "C" fn __ipa_convert_flt_rule_out(mut rule_in: ipa_flt_rule_i, mut rule_out: *mut ipa_flt_rule) {
    memset(((rule_out) as *mut core::ffi::c_void), (0 as i32), (360u64));
    memcpy(((rule_out) as *mut core::ffi::c_void), (((((&raw mut (rule_in))) as *mut ipa_flt_rule_i)) as *const core::ffi::c_void), (360u64));
}

// source line 1272
unsafe extern "C" fn __ipa_convert_flt_mdfy_in(mut rule_in: ipa_flt_rule_mdfy, mut rule_out: *mut ipa_flt_rule_mdfy_i) {
    memset(((rule_out) as *mut core::ffi::c_void), (0 as i32), (376u64));
    memcpy((((((&raw mut (*(rule_out)).rule)) as *mut ipa_flt_rule_i)) as *mut core::ffi::c_void), (((((&raw mut (rule_in).rule)) as *mut ipa_flt_rule)) as *const core::ffi::c_void), (360u64));
    (*(rule_out)).rule_hdl = (rule_in).rule_hdl;
    (*(rule_out)).status = (rule_in).status;
}

// source line 1289
unsafe extern "C" fn __ipa_convert_flt_mdfy_out(mut rule_in: ipa_flt_rule_mdfy_i, mut rule_out: *mut ipa_flt_rule_mdfy) {
    memset(((rule_out) as *mut core::ffi::c_void), (0 as i32), (368u64));
    memcpy((((((&raw mut (*(rule_out)).rule)) as *mut ipa_flt_rule)) as *mut core::ffi::c_void), (((((&raw mut (rule_in).rule)) as *mut ipa_flt_rule_i)) as *const core::ffi::c_void), (360u64));
    (*(rule_out)).rule_hdl = (rule_in).rule_hdl;
    (*(rule_out)).status = (rule_in).status;
}

// source line 1315
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_add_flt_rule(mut rules: *mut ipa_ioc_add_flt_rule) -> i32 {
    return ipa3_add_flt_rule_usr(rules, ((0 as i32)) != 0);
}

// source line 1329
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_add_flt_rule_v2(mut rules: *mut ipa_ioc_add_flt_rule_v2) -> i32 {
    return ipa3_add_flt_rule_usr_v2(rules, ((0 as i32)) != 0);
}

// source line 1345
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_add_flt_rule_usr(mut rules: *mut ipa_ioc_add_flt_rule, mut user_only: bool) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut result: i32 = 0 as i32;
    let mut rule: ipa_flt_rule_i = core::mem::zeroed::<ipa_flt_rule_i>();
    '__lbl_bail: {
        if ((((((rules) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_add_flt_rule)))) || ((((((*(rules)).num_rules) as i32)) == ((0 as i32)))))) || ((((*(rules)).ip) >= ((((2 as i32)) as u32))))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_add_flt_rule_usr\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d bad parm\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_usr\0".as_ptr()) as *const u8), (1353 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad parm\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_usr\0".as_ptr()) as *const u8), (1353 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad parm\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_usr\0".as_ptr()) as *const u8), (1353 as i32));
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(rules)).num_rules) as i32)))) { break '__kf_loop_1; }
                if (!(((*(rules)).global) != 0)) {
                    if (*(ipa3_ctx)).ipa_fltrt_not_hashable {
                        (((*((((&raw mut (*(rules)).rules)) as *mut ipa_flt_rule_add)).wrapping_offset((i) as isize))).rule).hashable = (0 as u8);
                    }
                    __ipa_convert_flt_rule_in(((*((((&raw mut (*(rules)).rules)) as *mut ipa_flt_rule_add)).wrapping_offset((i) as isize))).rule, (((&raw mut (rule))) as *mut ipa_flt_rule_i));
                    result = __ipa_add_ep_flt_rule((*(rules)).ip, (*(rules)).ep, (((((&raw mut (rule))) as *mut ipa_flt_rule_i)) as *const ipa_flt_rule_i), ((*((((&raw mut (*(rules)).rules)) as *mut ipa_flt_rule_add)).wrapping_offset((i) as isize))).at_rear, (((&raw mut ((*((((&raw mut (*(rules)).rules)) as *mut ipa_flt_rule_add)).wrapping_offset((i) as isize))).flt_rule_hdl)) as *mut u32), user_only);
                    __ipa_convert_flt_rule_out(rule, (((&raw mut ((*((((&raw mut (*(rules)).rules)) as *mut ipa_flt_rule_add)).wrapping_offset((i) as isize))).rule)) as *mut ipa_flt_rule));
                } else {
                    result = ((1 as i32)).wrapping_neg();
                }
                if (result) != 0 {
                    {
                        { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"ipa3_add_flt_rule_usr\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d failed to add flt rule %d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_usr\0".as_ptr()) as *const u8), (1378 as i32), i) };
}
 };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to add flt rule %d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_usr\0".as_ptr()) as *const u8), (1378 as i32), i);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to add flt rule %d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_usr\0".as_ptr()) as *const u8), (1378 as i32), i);
                                }
                            }
                        }
                    }
                    ((*((((&raw mut (*(rules)).rules)) as *mut ipa_flt_rule_add)).wrapping_offset((i) as isize))).status = ((1 as i32)).wrapping_neg();
                } else {
                    ((*((((&raw mut (*(rules)).rules)) as *mut ipa_flt_rule_add)).wrapping_offset((i) as isize))).status = (0 as i32);
                }
            }
        }
        if ((*(rules)).global) != 0 {
            {
                { static mut _rs__2: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"ipa3_add_flt_rule_usr\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d no support for global filter rules\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_usr\0".as_ptr()) as *const u8), (1386 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d no support for global filter rules\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_usr\0".as_ptr()) as *const u8), (1386 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d no support for global filter rules\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_usr\0".as_ptr()) as *const u8), (1386 as i32));
                        }
                    }
                }
            }
            result = ((1 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        if ((*(rules)).commit) != 0 {
            if ((((*((*(ipa3_ctx)).ctrl)).ipa3_commit_flt).unwrap_unchecked())((*(rules)).ip)) != 0 {
                result = ((1 as i32)).wrapping_neg();
                break '__lbl_bail;
            }
        }
        result = (0 as i32);
    } // label: bail
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    return result;
    0 as i32
}

// source line 1413
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_add_flt_rule_usr_v2(mut rules: *mut ipa_ioc_add_flt_rule_v2, mut user_only: bool) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut result: i32 = 0 as i32;
    '__lbl_bail: {
        if ((((((rules) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_add_flt_rule_v2)))) || ((((((*(rules)).num_rules) as i32)) == ((0 as i32)))))) || ((((*(rules)).ip) >= ((((2 as i32)) as u32))))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_add_flt_rule_usr_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d bad parm\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_usr_v2\0".as_ptr()) as *const u8), (1421 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad parm\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_usr_v2\0".as_ptr()) as *const u8), (1421 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad parm\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_usr_v2\0".as_ptr()) as *const u8), (1421 as i32));
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(rules)).num_rules) as i32)))) { break '__kf_loop_1; }
                if (!(((*(rules)).global) != 0)) {
                    if (*(ipa3_ctx)).ipa_fltrt_not_hashable {
                        (((*((((*(rules)).rules) as *mut ipa_flt_rule_add_i)).wrapping_offset((i) as isize))).rule).hashable = (0 as u8);
                    }
                    result = __ipa_add_ep_flt_rule((*(rules)).ip, (*(rules)).ep, (((((&raw mut ((*((((*(rules)).rules) as *mut ipa_flt_rule_add_i)).wrapping_offset((i) as isize))).rule)) as *mut ipa_flt_rule_i)) as *const ipa_flt_rule_i), ((*((((*(rules)).rules) as *mut ipa_flt_rule_add_i)).wrapping_offset((i) as isize))).at_rear, (((&raw mut ((*((((*(rules)).rules) as *mut ipa_flt_rule_add_i)).wrapping_offset((i) as isize))).flt_rule_hdl)) as *mut u32), user_only);
                } else {
                    result = ((1 as i32)).wrapping_neg();
                }
                if (result) != 0 {
                    {
                        { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"ipa3_add_flt_rule_usr_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d failed to add flt rule %d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_usr_v2\0".as_ptr()) as *const u8), (1447 as i32), i) };
}
 };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to add flt rule %d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_usr_v2\0".as_ptr()) as *const u8), (1447 as i32), i);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to add flt rule %d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_usr_v2\0".as_ptr()) as *const u8), (1447 as i32), i);
                                }
                            }
                        }
                    }
                    ((*((((*(rules)).rules) as *mut ipa_flt_rule_add_i)).wrapping_offset((i) as isize))).status = ((1 as i32)).wrapping_neg();
                } else {
                    ((*((((*(rules)).rules) as *mut ipa_flt_rule_add_i)).wrapping_offset((i) as isize))).status = (0 as i32);
                }
            }
        }
        if ((*(rules)).global) != 0 {
            {
                { static mut _rs__2: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"ipa3_add_flt_rule_usr_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d no support for global filter rules\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_usr_v2\0".as_ptr()) as *const u8), (1457 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d no support for global filter rules\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_usr_v2\0".as_ptr()) as *const u8), (1457 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d no support for global filter rules\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_usr_v2\0".as_ptr()) as *const u8), (1457 as i32));
                        }
                    }
                }
            }
            result = ((1 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        if ((*(rules)).commit) != 0 {
            if ((((*((*(ipa3_ctx)).ctrl)).ipa3_commit_flt).unwrap_unchecked())((*(rules)).ip)) != 0 {
                result = ((1 as i32)).wrapping_neg();
                break '__lbl_bail;
            }
        }
        result = (0 as i32);
    } // label: bail
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    return result;
    0 as i32
}

// source line 1482
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_add_flt_rule_after(mut rules: *mut ipa_ioc_add_flt_rule_after) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut result: i32 = 0 as i32;
    let mut tbl: *mut ipa3_flt_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_flt_tbl);
    let mut ipa_ep_idx: i32 = 0 as i32;
    let mut entry: *mut ipa3_flt_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_flt_entry);
    let mut rule: ipa_flt_rule_i = core::mem::zeroed::<ipa_flt_rule_i>();
    '__lbl_bail: {
        if ((((((rules) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_add_flt_rule_after)))) || ((((((*(rules)).num_rules) as i32)) == ((0 as i32)))))) || ((((*(rules)).ip) >= ((((2 as i32)) as u32))))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_add_flt_rule_after\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d bad parm\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after\0".as_ptr()) as *const u8), (1493 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad parm\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after\0".as_ptr()) as *const u8), (1493 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad parm\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after\0".as_ptr()) as *const u8), (1493 as i32));
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        if (((*(rules)).ep) >= ((((134 as i32)) as u32))) {
            {
                { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"ipa3_add_flt_rule_after\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d bad parms ep=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after\0".as_ptr()) as *const u8), (1498 as i32), (*(rules)).ep) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad parms ep=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after\0".as_ptr()) as *const u8), (1498 as i32), (*(rules)).ep);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad parms ep=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after\0".as_ptr()) as *const u8), (1498 as i32), (*(rules)).ep);
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
        if (__ipa_add_flt_get_ep_idx((*(rules)).ep, (((&raw mut (ipa_ep_idx))) as *mut i32))) != 0 {
            result = ((22 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        if ((((((ipa_ep_idx) as u32)) >= (ipa3_get_max_num_pipes()))) || (((ipa_ep_idx) < ((0 as i32))))) {
            {
                { static mut _rs__2: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"ipa3_add_flt_rule_after\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d invalid ipa_ep_idx=%u\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after\0".as_ptr()) as *const u8), (1510 as i32), ipa_ep_idx) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid ipa_ep_idx=%u\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after\0".as_ptr()) as *const u8), (1510 as i32), ipa_ep_idx);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid ipa_ep_idx=%u\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after\0".as_ptr()) as *const u8), (1510 as i32), ipa_ep_idx);
                        }
                    }
                }
            }
            result = ((22 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        tbl = (((((((((((&raw mut (*(ipa3_ctx)).flt_tbl)) as *mut [ipa3_flt_tbl; 2])).wrapping_offset((ipa_ep_idx) as isize))) as *mut ipa3_flt_tbl)).wrapping_offset(((*(rules)).ip) as isize))) as *mut ipa3_flt_tbl);
        entry = ((ipa3_id_find((*(rules)).add_after_hdl)) as *mut ipa3_flt_entry);
        if ((entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_flt_entry))) {
            {
                { static mut _rs__3: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__3))) as *mut ratelimit_state), ((b"ipa3_add_flt_rule_after\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d lookup failed\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after\0".as_ptr()) as *const u8), (1519 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d lookup failed\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after\0".as_ptr()) as *const u8), (1519 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d lookup failed\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after\0".as_ptr()) as *const u8), (1519 as i32));
                        }
                    }
                }
            }
            result = ((22 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        if (((*(entry)).cookie) != ((((1468208646 as i32)) as u32))) {
            {
                { static mut _rs__4: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__4))) as *mut ratelimit_state), ((b"ipa3_add_flt_rule_after\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Invalid cookie value =  %u flt hdl id = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after\0".as_ptr()) as *const u8), (1526 as i32), (*(entry)).cookie, (*(rules)).add_after_hdl) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Invalid cookie value =  %u flt hdl id = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after\0".as_ptr()) as *const u8), (1526 as i32), (*(entry)).cookie, (*(rules)).add_after_hdl);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Invalid cookie value =  %u flt hdl id = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after\0".as_ptr()) as *const u8), (1526 as i32), (*(entry)).cookie, (*(rules)).add_after_hdl);
                        }
                    }
                }
            }
            result = ((22 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        if (((*(entry)).tbl) != (tbl)) {
            {
                { static mut _rs__5: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__5))) as *mut ratelimit_state), ((b"ipa3_add_flt_rule_after\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d given entry does not match the table\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after\0".as_ptr()) as *const u8), (1532 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d given entry does not match the table\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after\0".as_ptr()) as *const u8), (1532 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d given entry does not match the table\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after\0".as_ptr()) as *const u8), (1532 as i32));
                        }
                    }
                }
            }
            result = ((22 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        if (*(tbl)).sticky_rear {
            if (((((&raw mut (*(entry)).link)) as *mut list_head)) == (((*(tbl)).head_flt_rule_list).prev)) {
                {
                    { static mut _rs__6: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__6))) as *mut ratelimit_state), ((b"ipa3_add_flt_rule_after\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d cannot add rule at end of a sticky table\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after\0".as_ptr()) as *const u8), (1539 as i32)) };
}
 };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d cannot add rule at end of a sticky table\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after\0".as_ptr()) as *const u8), (1539 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d cannot add rule at end of a sticky table\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after\0".as_ptr()) as *const u8), (1539 as i32));
                            }
                        }
                    }
                }
                result = ((22 as i32)).wrapping_neg();
                break '__lbl_bail;
            }
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d add ep flt rule ip=%d ep=%d after hdl %d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after\0".as_ptr()) as *const u8), (1545 as i32), (*(rules)).ip, (*(rules)).ep, (*(rules)).add_after_hdl);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d add ep flt rule ip=%d ep=%d after hdl %d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after\0".as_ptr()) as *const u8), (1545 as i32), (*(rules)).ip, (*(rules)).ep, (*(rules)).add_after_hdl);
                    }
                }
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(rules)).num_rules) as i32)))) { break '__kf_loop_1; }
                if (*(ipa3_ctx)).ipa_fltrt_not_hashable {
                    (((*((((&raw mut (*(rules)).rules)) as *mut ipa_flt_rule_add)).wrapping_offset((i) as isize))).rule).hashable = (0 as u8);
                }
                __ipa_convert_flt_rule_in(((*((((&raw mut (*(rules)).rules)) as *mut ipa_flt_rule_add)).wrapping_offset((i) as isize))).rule, (((&raw mut (rule))) as *mut ipa_flt_rule_i));
                result = __ipa_add_flt_rule_after(tbl, (((((&raw mut (rule))) as *mut ipa_flt_rule_i)) as *const ipa_flt_rule_i), (((&raw mut ((*((((&raw mut (*(rules)).rules)) as *mut ipa_flt_rule_add)).wrapping_offset((i) as isize))).flt_rule_hdl)) as *mut u32), (*(rules)).ip, (((&raw mut (entry))) as *mut *mut ipa3_flt_entry));
                __ipa_convert_flt_rule_out(rule, (((&raw mut ((*((((&raw mut (*(rules)).rules)) as *mut ipa_flt_rule_add)).wrapping_offset((i) as isize))).rule)) as *mut ipa_flt_rule));
                if (result) != 0 {
                    {
                        { static mut _rs__7: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__7))) as *mut ratelimit_state), ((b"ipa3_add_flt_rule_after\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d failed to add flt rule %d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after\0".as_ptr()) as *const u8), (1571 as i32), i) };
}
 };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to add flt rule %d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after\0".as_ptr()) as *const u8), (1571 as i32), i);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to add flt rule %d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after\0".as_ptr()) as *const u8), (1571 as i32), i);
                                }
                            }
                        }
                    }
                    ((*((((&raw mut (*(rules)).rules)) as *mut ipa_flt_rule_add)).wrapping_offset((i) as isize))).status = ((1 as i32)).wrapping_neg();
                } else {
                    ((*((((&raw mut (*(rules)).rules)) as *mut ipa_flt_rule_add)).wrapping_offset((i) as isize))).status = (0 as i32);
                }
            }
        }
        if ((*(rules)).commit) != 0 {
            if ((((*((*(ipa3_ctx)).ctrl)).ipa3_commit_flt).unwrap_unchecked())((*(rules)).ip)) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d failed to commit flt rules\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after\0".as_ptr()) as *const u8), (1580 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to commit flt rules\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after\0".as_ptr()) as *const u8), (1580 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to commit flt rules\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after\0".as_ptr()) as *const u8), (1580 as i32));
                            }
                        }
                    }
                }
                result = ((1 as i32)).wrapping_neg();
                break '__lbl_bail;
            }
        }
        result = (0 as i32);
    } // label: bail
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    return result;
    0 as i32
}

// source line 1600
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_add_flt_rule_after_v2(mut rules: *mut ipa_ioc_add_flt_rule_after_v2) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut result: i32 = 0 as i32;
    let mut tbl: *mut ipa3_flt_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_flt_tbl);
    let mut ipa_ep_idx: i32 = 0 as i32;
    let mut entry: *mut ipa3_flt_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_flt_entry);
    '__lbl_bail: {
        if ((((((rules) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_add_flt_rule_after_v2)))) || ((((((*(rules)).num_rules) as i32)) == ((0 as i32)))))) || ((((*(rules)).ip) >= ((((2 as i32)) as u32))))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_add_flt_rule_after_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d bad parm\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after_v2\0".as_ptr()) as *const u8), (1611 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad parm\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after_v2\0".as_ptr()) as *const u8), (1611 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad parm\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after_v2\0".as_ptr()) as *const u8), (1611 as i32));
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        if (((*(rules)).ep) >= ((((134 as i32)) as u32))) {
            {
                { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"ipa3_add_flt_rule_after_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d bad parms ep=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after_v2\0".as_ptr()) as *const u8), (1616 as i32), (*(rules)).ep) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad parms ep=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after_v2\0".as_ptr()) as *const u8), (1616 as i32), (*(rules)).ep);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad parms ep=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after_v2\0".as_ptr()) as *const u8), (1616 as i32), (*(rules)).ep);
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
        if (__ipa_add_flt_get_ep_idx((*(rules)).ep, (((&raw mut (ipa_ep_idx))) as *mut i32))) != 0 {
            result = ((22 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        if ((((((ipa_ep_idx) as u32)) >= (ipa3_get_max_num_pipes()))) || (((ipa_ep_idx) < ((0 as i32))))) {
            {
                { static mut _rs__2: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"ipa3_add_flt_rule_after_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d invalid ipa_ep_idx=%u\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after_v2\0".as_ptr()) as *const u8), (1629 as i32), ipa_ep_idx) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid ipa_ep_idx=%u\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after_v2\0".as_ptr()) as *const u8), (1629 as i32), ipa_ep_idx);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid ipa_ep_idx=%u\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after_v2\0".as_ptr()) as *const u8), (1629 as i32), ipa_ep_idx);
                        }
                    }
                }
            }
            result = ((22 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        tbl = (((((((((((&raw mut (*(ipa3_ctx)).flt_tbl)) as *mut [ipa3_flt_tbl; 2])).wrapping_offset((ipa_ep_idx) as isize))) as *mut ipa3_flt_tbl)).wrapping_offset(((*(rules)).ip) as isize))) as *mut ipa3_flt_tbl);
        entry = ((ipa3_id_find((*(rules)).add_after_hdl)) as *mut ipa3_flt_entry);
        if ((entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_flt_entry))) {
            {
                { static mut _rs__3: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__3))) as *mut ratelimit_state), ((b"ipa3_add_flt_rule_after_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d lookup failed\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after_v2\0".as_ptr()) as *const u8), (1638 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d lookup failed\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after_v2\0".as_ptr()) as *const u8), (1638 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d lookup failed\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after_v2\0".as_ptr()) as *const u8), (1638 as i32));
                        }
                    }
                }
            }
            result = ((22 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        if (((*(entry)).cookie) != ((((1468208646 as i32)) as u32))) {
            {
                { static mut _rs__4: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__4))) as *mut ratelimit_state), ((b"ipa3_add_flt_rule_after_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Invalid cookie value =  %u flt hdl id = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after_v2\0".as_ptr()) as *const u8), (1645 as i32), (*(entry)).cookie, (*(rules)).add_after_hdl) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Invalid cookie value =  %u flt hdl id = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after_v2\0".as_ptr()) as *const u8), (1645 as i32), (*(entry)).cookie, (*(rules)).add_after_hdl);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Invalid cookie value =  %u flt hdl id = %d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after_v2\0".as_ptr()) as *const u8), (1645 as i32), (*(entry)).cookie, (*(rules)).add_after_hdl);
                        }
                    }
                }
            }
            result = ((22 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        if (((*(entry)).tbl) != (tbl)) {
            {
                { static mut _rs__5: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__5))) as *mut ratelimit_state), ((b"ipa3_add_flt_rule_after_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d given entry does not match the table\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after_v2\0".as_ptr()) as *const u8), (1651 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d given entry does not match the table\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after_v2\0".as_ptr()) as *const u8), (1651 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d given entry does not match the table\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after_v2\0".as_ptr()) as *const u8), (1651 as i32));
                        }
                    }
                }
            }
            result = ((22 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        if (*(tbl)).sticky_rear {
            if (((((&raw mut (*(entry)).link)) as *mut list_head)) == (((*(tbl)).head_flt_rule_list).prev)) {
                {
                    { static mut _rs__6: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__6))) as *mut ratelimit_state), ((b"ipa3_add_flt_rule_after_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d cannot add rule at end of a sticky table\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after_v2\0".as_ptr()) as *const u8), (1658 as i32)) };
}
 };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d cannot add rule at end of a sticky table\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after_v2\0".as_ptr()) as *const u8), (1658 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d cannot add rule at end of a sticky table\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after_v2\0".as_ptr()) as *const u8), (1658 as i32));
                            }
                        }
                    }
                }
                result = ((22 as i32)).wrapping_neg();
                break '__lbl_bail;
            }
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d add ep flt rule ip=%d ep=%d after hdl %d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after_v2\0".as_ptr()) as *const u8), (1664 as i32), (*(rules)).ip, (*(rules)).ep, (*(rules)).add_after_hdl);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d add ep flt rule ip=%d ep=%d after hdl %d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after_v2\0".as_ptr()) as *const u8), (1664 as i32), (*(rules)).ip, (*(rules)).ep, (*(rules)).add_after_hdl);
                    }
                }
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(rules)).num_rules) as i32)))) { break '__kf_loop_1; }
                if (*(ipa3_ctx)).ipa_fltrt_not_hashable {
                    (((*((((*(rules)).rules) as *mut ipa_flt_rule_add_i)).wrapping_offset((i) as isize))).rule).hashable = (0 as u8);
                }
                result = __ipa_add_flt_rule_after(tbl, (((((&raw mut ((*((((*(rules)).rules) as *mut ipa_flt_rule_add_i)).wrapping_offset((i) as isize))).rule)) as *mut ipa_flt_rule_i)) as *const ipa_flt_rule_i), (((&raw mut ((*((((*(rules)).rules) as *mut ipa_flt_rule_add_i)).wrapping_offset((i) as isize))).flt_rule_hdl)) as *mut u32), (*(rules)).ip, (((&raw mut (entry))) as *mut *mut ipa3_flt_entry));
                if (result) != 0 {
                    {
                        { static mut _rs__7: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__7))) as *mut ratelimit_state), ((b"ipa3_add_flt_rule_after_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d failed to add flt rule %d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after_v2\0".as_ptr()) as *const u8), (1685 as i32), i) };
}
 };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to add flt rule %d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after_v2\0".as_ptr()) as *const u8), (1685 as i32), i);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to add flt rule %d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after_v2\0".as_ptr()) as *const u8), (1685 as i32), i);
                                }
                            }
                        }
                    }
                    ((*((((*(rules)).rules) as *mut ipa_flt_rule_add_i)).wrapping_offset((i) as isize))).status = ((1 as i32)).wrapping_neg();
                } else {
                    ((*((((*(rules)).rules) as *mut ipa_flt_rule_add_i)).wrapping_offset((i) as isize))).status = (0 as i32);
                }
            }
        }
        if ((*(rules)).commit) != 0 {
            if ((((*((*(ipa3_ctx)).ctrl)).ipa3_commit_flt).unwrap_unchecked())((*(rules)).ip)) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d failed to commit flt rules\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after_v2\0".as_ptr()) as *const u8), (1696 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to commit flt rules\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after_v2\0".as_ptr()) as *const u8), (1696 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to commit flt rules\n\0".as_ptr()) as *const u8), ((b"ipa3_add_flt_rule_after_v2\0".as_ptr()) as *const u8), (1696 as i32));
                            }
                        }
                    }
                }
                result = ((1 as i32)).wrapping_neg();
                break '__lbl_bail;
            }
        }
        result = (0 as i32);
    } // label: bail
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    return result;
    0 as i32
}

// source line 1715
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_del_flt_rule(mut hdls: *mut ipa_ioc_del_flt_rule) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut result: i32 = 0 as i32;
    '__lbl_bail: {
        if ((((((hdls) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_del_flt_rule)))) || ((((((*(hdls)).num_hdls) as i32)) == ((0 as i32)))))) || ((((*(hdls)).ip) >= ((((2 as i32)) as u32))))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_del_flt_rule\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d bad param\n\0".as_ptr()) as *const u8), ((b"ipa3_del_flt_rule\0".as_ptr()) as *const u8), (1721 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad param\n\0".as_ptr()) as *const u8), ((b"ipa3_del_flt_rule\0".as_ptr()) as *const u8), (1721 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad param\n\0".as_ptr()) as *const u8), ((b"ipa3_del_flt_rule\0".as_ptr()) as *const u8), (1721 as i32));
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(hdls)).num_hdls) as i32)))) { break '__kf_loop_1; }
                if (__ipa_del_flt_rule(((*((((&raw mut (*(hdls)).hdl)) as *mut ipa_flt_rule_del)).wrapping_offset((i) as isize))).hdl)) != 0 {
                    {
                        { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"ipa3_del_flt_rule\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d failed to del flt rule %i\n\0".as_ptr()) as *const u8), ((b"ipa3_del_flt_rule\0".as_ptr()) as *const u8), (1728 as i32), i) };
}
 };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to del flt rule %i\n\0".as_ptr()) as *const u8), ((b"ipa3_del_flt_rule\0".as_ptr()) as *const u8), (1728 as i32), i);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to del flt rule %i\n\0".as_ptr()) as *const u8), ((b"ipa3_del_flt_rule\0".as_ptr()) as *const u8), (1728 as i32), i);
                                }
                            }
                        }
                    }
                    ((*((((&raw mut (*(hdls)).hdl)) as *mut ipa_flt_rule_del)).wrapping_offset((i) as isize))).status = ((1 as i32)).wrapping_neg();
                } else {
                    ((*((((&raw mut (*(hdls)).hdl)) as *mut ipa_flt_rule_del)).wrapping_offset((i) as isize))).status = (0 as i32);
                }
            }
        }
        if ((*(hdls)).commit) != 0 {
            if ((((*((*(ipa3_ctx)).ctrl)).ipa3_commit_flt).unwrap_unchecked())((*(hdls)).ip)) != 0 {
                result = ((1 as i32)).wrapping_neg();
                break '__lbl_bail;
            }
        }
        result = (0 as i32);
    } // label: bail
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    return result;
    0 as i32
}

// source line 1755
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_mdfy_flt_rule(mut hdls: *mut ipa_ioc_mdfy_flt_rule) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut result: i32 = 0 as i32;
    let mut rule: ipa_flt_rule_mdfy_i = core::mem::zeroed::<ipa_flt_rule_mdfy_i>();
    '__lbl_bail: {
        if ((((((hdls) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_mdfy_flt_rule)))) || ((((((*(hdls)).num_rules) as i32)) == ((0 as i32)))))) || ((((*(hdls)).ip) >= ((((2 as i32)) as u32))))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_mdfy_flt_rule\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d bad parm\n\0".as_ptr()) as *const u8), ((b"ipa3_mdfy_flt_rule\0".as_ptr()) as *const u8), (1762 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad parm\n\0".as_ptr()) as *const u8), ((b"ipa3_mdfy_flt_rule\0".as_ptr()) as *const u8), (1762 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad parm\n\0".as_ptr()) as *const u8), ((b"ipa3_mdfy_flt_rule\0".as_ptr()) as *const u8), (1762 as i32));
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(hdls)).num_rules) as i32)))) { break '__kf_loop_1; }
                if (*(ipa3_ctx)).ipa_fltrt_not_hashable {
                    (((*((((&raw mut (*(hdls)).rules)) as *mut ipa_flt_rule_mdfy)).wrapping_offset((i) as isize))).rule).hashable = (0 as u8);
                }
                __ipa_convert_flt_mdfy_in((*((((&raw mut (*(hdls)).rules)) as *mut ipa_flt_rule_mdfy)).wrapping_offset((i) as isize)), (((&raw mut (rule))) as *mut ipa_flt_rule_mdfy_i));
                result = __ipa_mdfy_flt_rule((((&raw mut (rule))) as *mut ipa_flt_rule_mdfy_i), (*(hdls)).ip);
                __ipa_convert_flt_mdfy_out(rule, (((((((&raw mut (*(hdls)).rules)) as *mut ipa_flt_rule_mdfy)).wrapping_offset((i) as isize))) as *mut ipa_flt_rule_mdfy));
                if (result) != 0 {
                    {
                        { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"ipa3_mdfy_flt_rule\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d failed to mdfy flt rule %d\n\0".as_ptr()) as *const u8), ((b"ipa3_mdfy_flt_rule\0".as_ptr()) as *const u8), (1780 as i32), i) };
}
 };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to mdfy flt rule %d\n\0".as_ptr()) as *const u8), ((b"ipa3_mdfy_flt_rule\0".as_ptr()) as *const u8), (1780 as i32), i);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to mdfy flt rule %d\n\0".as_ptr()) as *const u8), ((b"ipa3_mdfy_flt_rule\0".as_ptr()) as *const u8), (1780 as i32), i);
                                }
                            }
                        }
                    }
                    ((*((((&raw mut (*(hdls)).rules)) as *mut ipa_flt_rule_mdfy)).wrapping_offset((i) as isize))).status = ((1 as i32)).wrapping_neg();
                } else {
                    ((*((((&raw mut (*(hdls)).rules)) as *mut ipa_flt_rule_mdfy)).wrapping_offset((i) as isize))).status = (0 as i32);
                }
            }
        }
        if ((*(hdls)).commit) != 0 {
            if ((((*((*(ipa3_ctx)).ctrl)).ipa3_commit_flt).unwrap_unchecked())((*(hdls)).ip)) != 0 {
                result = ((1 as i32)).wrapping_neg();
                break '__lbl_bail;
            }
        }
        result = (0 as i32);
    } // label: bail
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    return result;
    0 as i32
}

// source line 1807
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_mdfy_flt_rule_v2(mut hdls: *mut ipa_ioc_mdfy_flt_rule_v2) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut result: i32 = 0 as i32;
    '__lbl_bail: {
        if ((((((hdls) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_mdfy_flt_rule_v2)))) || ((((((*(hdls)).num_rules) as i32)) == ((0 as i32)))))) || ((((*(hdls)).ip) >= ((((2 as i32)) as u32))))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_mdfy_flt_rule_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d bad parm\n\0".as_ptr()) as *const u8), ((b"ipa3_mdfy_flt_rule_v2\0".as_ptr()) as *const u8), (1813 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad parm\n\0".as_ptr()) as *const u8), ((b"ipa3_mdfy_flt_rule_v2\0".as_ptr()) as *const u8), (1813 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad parm\n\0".as_ptr()) as *const u8), ((b"ipa3_mdfy_flt_rule_v2\0".as_ptr()) as *const u8), (1813 as i32));
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(hdls)).num_rules) as i32)))) { break '__kf_loop_1; }
                if (*(ipa3_ctx)).ipa_fltrt_not_hashable {
                    (((*((((*(hdls)).rules) as *mut ipa_flt_rule_mdfy_i)).wrapping_offset((i) as isize))).rule).hashable = (0 as u8);
                }
                if (__ipa_mdfy_flt_rule((((((((*(hdls)).rules) as *mut ipa_flt_rule_mdfy_i)).wrapping_offset((i) as isize))) as *mut ipa_flt_rule_mdfy_i), (*(hdls)).ip)) != 0 {
                    {
                        { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"ipa3_mdfy_flt_rule_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d failed to mdfy flt rule %i\n\0".as_ptr()) as *const u8), ((b"ipa3_mdfy_flt_rule_v2\0".as_ptr()) as *const u8), (1825 as i32), i) };
}
 };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to mdfy flt rule %i\n\0".as_ptr()) as *const u8), ((b"ipa3_mdfy_flt_rule_v2\0".as_ptr()) as *const u8), (1825 as i32), i);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to mdfy flt rule %i\n\0".as_ptr()) as *const u8), ((b"ipa3_mdfy_flt_rule_v2\0".as_ptr()) as *const u8), (1825 as i32), i);
                                }
                            }
                        }
                    }
                    ((*((((*(hdls)).rules) as *mut ipa_flt_rule_mdfy_i)).wrapping_offset((i) as isize))).status = ((1 as i32)).wrapping_neg();
                } else {
                    ((*((((*(hdls)).rules) as *mut ipa_flt_rule_mdfy_i)).wrapping_offset((i) as isize))).status = (0 as i32);
                }
            }
        }
        if ((*(hdls)).commit) != 0 {
            if ((((*((*(ipa3_ctx)).ctrl)).ipa3_commit_flt).unwrap_unchecked())((*(hdls)).ip)) != 0 {
                result = ((1 as i32)).wrapping_neg();
                break '__lbl_bail;
            }
        }
        result = (0 as i32);
    } // label: bail
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    return result;
    0 as i32
}

// source line 1855
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_commit_flt(mut ip: u32) -> i32 {
    let mut result: i32 = 0 as i32;
    '__lbl_bail: {
        if ((ip) >= ((((2 as i32)) as u32))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_commit_flt\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d bad param\n\0".as_ptr()) as *const u8), ((b"ipa3_commit_flt\0".as_ptr()) as *const u8), (1860 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad param\n\0".as_ptr()) as *const u8), ((b"ipa3_commit_flt\0".as_ptr()) as *const u8), (1860 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad param\n\0".as_ptr()) as *const u8), ((b"ipa3_commit_flt\0".as_ptr()) as *const u8), (1860 as i32));
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
        if ((((*((*(ipa3_ctx)).ctrl)).ipa3_commit_flt).unwrap_unchecked())(ip)) != 0 {
            result = ((1 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        result = (0 as i32);
    } // label: bail
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    return result;
    0 as i32
}

// source line 1888
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_reset_flt(mut ip: u32, mut user_only: bool) -> i32 {
    let mut tbl: *mut ipa3_flt_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_flt_tbl);
    let mut entry: *mut ipa3_flt_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_flt_entry);
    let mut next: *mut ipa3_flt_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_flt_entry);
    let mut i: i32 = 0 as i32;
    let mut id: i32 = 0 as i32;
    let mut rule_id: i32 = 0 as i32;
    if ((ip) >= ((((2 as i32)) as u32))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_reset_flt\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d bad parm\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_flt\0".as_ptr()) as *const u8), (1898 as i32)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad parm\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_flt\0".as_ptr()) as *const u8), (1898 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad parm\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_flt\0".as_ptr()) as *const u8), (1898 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(ipa3_ctx)).ipa_num_pipes))) { break '__kf_loop_1; }
            if (!(ipa_is_ep_support_flt(i))) {
                continue '__kf_loop_1;
            }
            tbl = (((((((((((&raw mut (*(ipa3_ctx)).flt_tbl)) as *mut [ipa3_flt_tbl; 2])).wrapping_offset((i) as isize))) as *mut ipa3_flt_tbl)).wrapping_offset((ip) as isize))) as *mut ipa3_flt_tbl);
            {
                { { let __v: *mut ipa3_flt_entry = { {
}
((((((((*((((&raw mut (*(tbl)).head_flt_rule_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_flt_entry) }; entry = __v; __v }; { let __v: *mut ipa3_flt_entry = { {
}
(((((((((*(entry)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_flt_entry) }; next = __v; __v } };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut ipa3_flt_entry = next; entry = __v; __v }; { let __v: *mut ipa3_flt_entry = { {
}
(((((((((*(next)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_flt_entry) }; next = __v; __v } }; }
                    if !((!((list_is_head((((((&raw mut (*(entry)).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*(tbl)).head_flt_rule_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                    if ((ipa3_id_find((((*(entry)).id) as u32))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
                        (0 as i32);
                        mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
                        return ((14 as i32)).wrapping_neg();
                    }
                    if (((!(user_only))) || (((((*(entry)).ipacm_installed) as i32)) != 0)) {
                        list_del((((&raw mut (*(entry)).link)) as *mut list_head));
                        { let __lp = ((&raw mut (*((*(entry)).tbl)).rule_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                        if ((!((*(entry)).rt_tbl).is_null()) && ((!(ipa3_check_idr_if_freed((((*(entry)).rt_tbl) as *mut core::ffi::c_void)))))) {
                            { let __lp = ((&raw mut (*((*(entry)).rt_tbl)).ref_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                        }
                        rule_id = (((*(entry)).rule_id) as i32);
                        id = (*(entry)).id;
                        if ((((((rule_id) as u32)) < (ipahal_get_rule_id_hi_bit()))) && (((((rule_id) as u32)) >= (ipahal_get_low_rule_id())))) {
                            idr_remove((*((*(entry)).tbl)).rule_ids, ((rule_id) as u64));
                        }
                        (*(entry)).cookie = (0 as u32);
                        kmem_cache_free((*(ipa3_ctx)).flt_rule_cache, ((entry) as *mut core::ffi::c_void));
                        ipa3_id_remove(((id) as u32));
                    }
                }
            }
        }
    }
    if ((((((*((*(ipa3_ctx)).ctrl)).ipa3_commit_flt).unwrap_unchecked())((0 as u32))) != 0) || (((((*((*(ipa3_ctx)).ctrl)).ipa3_commit_flt).unwrap_unchecked())((((1 as i32)) as u32))) != 0)) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d fail to commit flt-rule\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_flt\0".as_ptr()) as *const u8), (1944 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to commit flt-rule\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_flt\0".as_ptr()) as *const u8), (1944 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to commit flt-rule\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_flt\0".as_ptr()) as *const u8), (1944 as i32));
                    }
                }
            }
        }
        (0 as i32);
        mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
        return ((1 as i32)).wrapping_neg();
    }
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    return (0 as i32);
}

// source line 1953
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_install_dflt_flt_rules(mut ipa_ep_idx: u32) {
    let mut tbl: *mut ipa3_flt_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_flt_tbl);
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut rule: ipa_flt_rule_i = core::mem::zeroed::<ipa_flt_rule_i>();
    if ((ipa_ep_idx) >= (ipa3_get_max_num_pipes())) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d invalid ipa_ep_idx=%u\n\0".as_ptr()) as *const u8), ((b"ipa3_install_dflt_flt_rules\0".as_ptr()) as *const u8), (1960 as i32), ipa_ep_idx) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid ipa_ep_idx=%u\n\0".as_ptr()) as *const u8), ((b"ipa3_install_dflt_flt_rules\0".as_ptr()) as *const u8), (1960 as i32), ipa_ep_idx);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid ipa_ep_idx=%u\n\0".as_ptr()) as *const u8), ((b"ipa3_install_dflt_flt_rules\0".as_ptr()) as *const u8), (1960 as i32), ipa_ep_idx);
                    }
                }
            }
        }
        ipa_assert();
        return;
    }
    ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx) as isize))) as *mut ipa3_ep_context);
    if (!(ipa_is_ep_support_flt(((ipa_ep_idx) as i32)))) {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d cannot add flt rules to non filtering pipe num %d\n\0".as_ptr()) as *const u8), ((b"ipa3_install_dflt_flt_rules\0".as_ptr()) as *const u8), (1969 as i32), ipa_ep_idx);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d cannot add flt rules to non filtering pipe num %d\n\0".as_ptr()) as *const u8), ((b"ipa3_install_dflt_flt_rules\0".as_ptr()) as *const u8), (1969 as i32), ipa_ep_idx);
                    }
                }
            }
        }
        return;
    }
    memset((((((&raw mut (rule))) as *mut ipa_flt_rule_i)) as *mut core::ffi::c_void), (0 as i32), (368u64));
    mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    tbl = (((((((((((&raw mut (*(ipa3_ctx)).flt_tbl)) as *mut [ipa3_flt_tbl; 2])).wrapping_offset((ipa_ep_idx) as isize))) as *mut ipa3_flt_tbl)).wrapping_offset(((0 as i32)) as isize))) as *mut ipa3_flt_tbl);
    (rule).action = (((3 as i32)) as u32);
    __ipa_add_flt_rule(tbl, (0 as u32), (((((&raw mut (rule))) as *mut ipa_flt_rule_i)) as *const ipa_flt_rule_i), (((1 as i32)) as u8), (((&raw mut (*(ep)).dflt_flt4_rule_hdl)) as *mut u32), ((0 as i32)) != 0);
    (((*((*(ipa3_ctx)).ctrl)).ipa3_commit_flt).unwrap_unchecked())((0 as u32));
    (*(tbl)).sticky_rear = ((1 as i32)) != 0;
    tbl = (((((((((((&raw mut (*(ipa3_ctx)).flt_tbl)) as *mut [ipa3_flt_tbl; 2])).wrapping_offset((ipa_ep_idx) as isize))) as *mut ipa3_flt_tbl)).wrapping_offset(((1 as i32)) as isize))) as *mut ipa3_flt_tbl);
    (rule).action = (((3 as i32)) as u32);
    __ipa_add_flt_rule(tbl, (((1 as i32)) as u32), (((((&raw mut (rule))) as *mut ipa_flt_rule_i)) as *const ipa_flt_rule_i), (((1 as i32)) as u8), (((&raw mut (*(ep)).dflt_flt6_rule_hdl)) as *mut u32), ((0 as i32)) != 0);
    (((*((*(ipa3_ctx)).ctrl)).ipa3_commit_flt).unwrap_unchecked())((((1 as i32)) as u32));
    (*(tbl)).sticky_rear = ((1 as i32)) != 0;
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
}

// source line 1992
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_delete_dflt_flt_rules(mut ipa_ep_idx: u32) {
    let mut ep: *mut ipa3_ep_context = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx) as isize))) as *mut ipa3_ep_context);
    let mut tbl: *mut ipa3_flt_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_flt_tbl);
    mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    if ((*(ep)).dflt_flt4_rule_hdl) != 0 {
        tbl = (((((((((((&raw mut (*(ipa3_ctx)).flt_tbl)) as *mut [ipa3_flt_tbl; 2])).wrapping_offset((ipa_ep_idx) as isize))) as *mut ipa3_flt_tbl)).wrapping_offset(((0 as i32)) as isize))) as *mut ipa3_flt_tbl);
        __ipa_del_flt_rule((*(ep)).dflt_flt4_rule_hdl);
        (((*((*(ipa3_ctx)).ctrl)).ipa3_commit_flt).unwrap_unchecked())((0 as u32));
        (*(tbl)).sticky_rear = ((0 as i32)) != 0;
        (*(ep)).dflt_flt4_rule_hdl = (0 as u32);
    }
    if ((*(ep)).dflt_flt6_rule_hdl) != 0 {
        tbl = (((((((((((&raw mut (*(ipa3_ctx)).flt_tbl)) as *mut [ipa3_flt_tbl; 2])).wrapping_offset((ipa_ep_idx) as isize))) as *mut ipa3_flt_tbl)).wrapping_offset(((1 as i32)) as isize))) as *mut ipa3_flt_tbl);
        __ipa_del_flt_rule((*(ep)).dflt_flt6_rule_hdl);
        (((*((*(ipa3_ctx)).ctrl)).ipa3_commit_flt).unwrap_unchecked())((((1 as i32)) as u32));
        (*(tbl)).sticky_rear = ((0 as i32)) != 0;
        (*(ep)).dflt_flt6_rule_hdl = (0 as u32);
    }
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
}

// source line 2017
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_install_dl_opt_wdi_dpath_flt_rules(mut ipa_ep_idx: u32, mut rt_tbl_idx: u32) {
    let mut tbl: *mut ipa3_flt_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_flt_tbl);
    let mut ep: *mut ipa3_ep_context = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_ep_context);
    let mut rule: ipa_flt_rule_i = core::mem::zeroed::<ipa_flt_rule_i>();
    if ((ipa_ep_idx) >= (ipa3_get_max_num_pipes())) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d invalid ipa_ep_idx=%u\n\0".as_ptr()) as *const u8), ((b"ipa3_install_dl_opt_wdi_dpath_flt_rules\0".as_ptr()) as *const u8), (2024 as i32), ipa_ep_idx) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid ipa_ep_idx=%u\n\0".as_ptr()) as *const u8), ((b"ipa3_install_dl_opt_wdi_dpath_flt_rules\0".as_ptr()) as *const u8), (2024 as i32), ipa_ep_idx);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid ipa_ep_idx=%u\n\0".as_ptr()) as *const u8), ((b"ipa3_install_dl_opt_wdi_dpath_flt_rules\0".as_ptr()) as *const u8), (2024 as i32), ipa_ep_idx);
                    }
                }
            }
        }
        ipa_assert();
        return;
    }
    ep = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx) as isize))) as *mut ipa3_ep_context);
    if (!(ipa_is_ep_support_flt(((ipa_ep_idx) as i32)))) {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d cannot add flt rules to non filtering pipe num %d\n\0".as_ptr()) as *const u8), ((b"ipa3_install_dl_opt_wdi_dpath_flt_rules\0".as_ptr()) as *const u8), (2033 as i32), ipa_ep_idx);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d cannot add flt rules to non filtering pipe num %d\n\0".as_ptr()) as *const u8), ((b"ipa3_install_dl_opt_wdi_dpath_flt_rules\0".as_ptr()) as *const u8), (2033 as i32), ipa_ep_idx);
                    }
                }
            }
        }
        return;
    }
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ipa ep idx: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_install_dl_opt_wdi_dpath_flt_rules\0".as_ptr()) as *const u8), (2037 as i32), ipa_ep_idx);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ipa ep idx: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_install_dl_opt_wdi_dpath_flt_rules\0".as_ptr()) as *const u8), (2037 as i32), ipa_ep_idx);
                }
            }
        }
    }
    if (*(ipa3_ctx)).ipa_wdi_opt_dpath {
        let mut log_buffer: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
        let mut ret: i32 = 0 as i32;
        snprintf((((&raw mut (log_buffer))) as *mut u8), (256u64), ((b"ipa-event-log %s:%d ipa ep idx: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_install_dl_opt_wdi_dpath_flt_rules\0".as_ptr()) as *const u8), (2039 as i32), ipa_ep_idx);
        ret = ipa3_send_opt_log_msg((((((&raw mut (log_buffer))) as *mut u8)) as *const u8));
    }
    memset((((((&raw mut (rule))) as *mut ipa_flt_rule_i)) as *mut core::ffi::c_void), (0 as i32), (368u64));
    mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    if (!(((*(ep)).dl_flt4_rule_hdl) != 0)) {
        tbl = (((((((((((&raw mut (*(ipa3_ctx)).flt_tbl)) as *mut [ipa3_flt_tbl; 2])).wrapping_offset((ipa_ep_idx) as isize))) as *mut ipa3_flt_tbl)).wrapping_offset(((0 as i32)) as isize))) as *mut ipa3_flt_tbl);
        (rule).eq_attrib_type = (((1 as i32)) as u8);
        ((rule).eq_attrib).rule_eq_bitmap = (((32 as i32)) as u16);
        ((rule).eq_attrib).num_offset_meq_32 = (((1 as i32)) as u8);
        (rule).action = (0 as u32);
        (rule).rt_tbl_idx = rt_tbl_idx;
        __ipa_add_flt_rule(tbl, (0 as u32), (((((&raw mut (rule))) as *mut ipa_flt_rule_i)) as *const ipa_flt_rule_i), (0 as u8), (((&raw mut (*(ep)).dl_flt4_rule_hdl)) as *mut u32), ((0 as i32)) != 0);
        (((*((*(ipa3_ctx)).ctrl)).ipa3_commit_flt).unwrap_unchecked())((0 as u32));
    }
    if (!(((*(ep)).dl_flt6_rule_hdl) != 0)) {
        tbl = (((((((((((&raw mut (*(ipa3_ctx)).flt_tbl)) as *mut [ipa3_flt_tbl; 2])).wrapping_offset((ipa_ep_idx) as isize))) as *mut ipa3_flt_tbl)).wrapping_offset(((1 as i32)) as isize))) as *mut ipa3_flt_tbl);
        (rule).eq_attrib_type = (((1 as i32)) as u8);
        ((rule).eq_attrib).rule_eq_bitmap = (((32 as i32)) as u16);
        ((rule).eq_attrib).num_offset_meq_32 = (((1 as i32)) as u8);
        (rule).action = (0 as u32);
        (rule).rt_tbl_idx = rt_tbl_idx;
        __ipa_add_flt_rule(tbl, (((1 as i32)) as u32), (((((&raw mut (rule))) as *mut ipa_flt_rule_i)) as *const ipa_flt_rule_i), (0 as u8), (((&raw mut (*(ep)).dl_flt6_rule_hdl)) as *mut u32), ((0 as i32)) != 0);
        (((*((*(ipa3_ctx)).ctrl)).ipa3_commit_flt).unwrap_unchecked())((((1 as i32)) as u32));
    }
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
}

// source line 2069
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_delete_dl_opt_wdi_dpath_flt_rules(mut ipa_ep_idx: u32) {
    let mut ep: *mut ipa3_ep_context = (((((((&raw mut (*(ipa3_ctx)).ep)) as *mut ipa3_ep_context)).wrapping_offset((ipa_ep_idx) as isize))) as *mut ipa3_ep_context);
    let mut tbl: *mut ipa3_flt_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_flt_tbl);
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d ipa3_delete_dl_opt_wdi_dpath_flt_rules: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_delete_dl_opt_wdi_dpath_flt_rules\0".as_ptr()) as *const u8), (2074 as i32), ipa_ep_idx);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d ipa3_delete_dl_opt_wdi_dpath_flt_rules: %d\n\0".as_ptr()) as *const u8), ((b"ipa3_delete_dl_opt_wdi_dpath_flt_rules\0".as_ptr()) as *const u8), (2074 as i32), ipa_ep_idx);
                }
            }
        }
    }
    mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    if ((*(ep)).dl_flt4_rule_hdl) != 0 {
        tbl = (((((((((((&raw mut (*(ipa3_ctx)).flt_tbl)) as *mut [ipa3_flt_tbl; 2])).wrapping_offset((ipa_ep_idx) as isize))) as *mut ipa3_flt_tbl)).wrapping_offset(((0 as i32)) as isize))) as *mut ipa3_flt_tbl);
        __ipa_del_flt_rule((*(ep)).dl_flt4_rule_hdl);
        (((*((*(ipa3_ctx)).ctrl)).ipa3_commit_flt).unwrap_unchecked())((0 as u32));
        (*(ep)).dl_flt4_rule_hdl = (0 as u32);
    }
    if ((*(ep)).dl_flt6_rule_hdl) != 0 {
        tbl = (((((((((((&raw mut (*(ipa3_ctx)).flt_tbl)) as *mut [ipa3_flt_tbl; 2])).wrapping_offset((ipa_ep_idx) as isize))) as *mut ipa3_flt_tbl)).wrapping_offset(((1 as i32)) as isize))) as *mut ipa3_flt_tbl);
        __ipa_del_flt_rule((*(ep)).dl_flt6_rule_hdl);
        (((*((*(ipa3_ctx)).ctrl)).ipa3_commit_flt).unwrap_unchecked())((((1 as i32)) as u32));
        (*(ep)).dl_flt6_rule_hdl = (0 as u32);
    }
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
}

// source line 2102
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_set_flt_tuple_mask(mut pipe_idx: i32, mut tuple: *mut ipahal_reg_hash_tuple) -> i32 {
    if (!(!(tuple).is_null())) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_set_flt_tuple_mask\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d bad tuple\n\0".as_ptr()) as *const u8), ((b"ipa3_set_flt_tuple_mask\0".as_ptr()) as *const u8), (2105 as i32)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad tuple\n\0".as_ptr()) as *const u8), ((b"ipa3_set_flt_tuple_mask\0".as_ptr()) as *const u8), (2105 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad tuple\n\0".as_ptr()) as *const u8), ((b"ipa3_set_flt_tuple_mask\0".as_ptr()) as *const u8), (2105 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((((((pipe_idx) as u32)) >= ((*(ipa3_ctx)).ipa_num_pipes))) || (((pipe_idx) < ((0 as i32))))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d bad pipe index!\n\0".as_ptr()) as *const u8), ((b"ipa3_set_flt_tuple_mask\0".as_ptr()) as *const u8), (2110 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad pipe index!\n\0".as_ptr()) as *const u8), ((b"ipa3_set_flt_tuple_mask\0".as_ptr()) as *const u8), (2110 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad pipe index!\n\0".as_ptr()) as *const u8), ((b"ipa3_set_flt_tuple_mask\0".as_ptr()) as *const u8), (2110 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (!(ipa_is_ep_support_flt(pipe_idx))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d pipe %d not filtering pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_set_flt_tuple_mask\0".as_ptr()) as *const u8), (2115 as i32), pipe_idx) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d pipe %d not filtering pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_set_flt_tuple_mask\0".as_ptr()) as *const u8), (2115 as i32), pipe_idx);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d pipe %d not filtering pipe\n\0".as_ptr()) as *const u8), ((b"ipa3_set_flt_tuple_mask\0".as_ptr()) as *const u8), (2115 as i32), pipe_idx);
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ipa_is_modem_pipe(pipe_idx) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d modem pipe tuple is not configured by AP\n\0".as_ptr()) as *const u8), ((b"ipa3_set_flt_tuple_mask\0".as_ptr()) as *const u8), (2120 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d modem pipe tuple is not configured by AP\n\0".as_ptr()) as *const u8), ((b"ipa3_set_flt_tuple_mask\0".as_ptr()) as *const u8), (2120 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d modem pipe tuple is not configured by AP\n\0".as_ptr()) as *const u8), ((b"ipa3_set_flt_tuple_mask\0".as_ptr()) as *const u8), (2120 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(ipa3_ctx)).ipa_hw_type) >= ((((21 as i32)) as u32))) {
        let mut cache_tuple: ipahal_reg_fltrt_cache_tuple = core::mem::zeroed::<ipahal_reg_fltrt_cache_tuple>();
        ipahal_read_reg_n_fields((((141 as i32)) as u32), ((pipe_idx) as u32), (((((&raw mut (cache_tuple))) as *mut ipahal_reg_fltrt_cache_tuple)) as *mut core::ffi::c_void));
        (cache_tuple).tuple = (*(tuple));
        ipahal_write_reg_n_fields((((141 as i32)) as u32), ((pipe_idx) as u32), (((((&raw mut (cache_tuple))) as *mut ipahal_reg_fltrt_cache_tuple)) as *const core::ffi::c_void));
    } else {
        let mut hash_tuple: ipahal_reg_fltrt_hash_tuple = core::mem::zeroed::<ipahal_reg_fltrt_hash_tuple>();
        ipahal_read_reg_n_fields((((75 as i32)) as u32), ((pipe_idx) as u32), (((((&raw mut (hash_tuple))) as *mut ipahal_reg_fltrt_hash_tuple)) as *mut core::ffi::c_void));
        (hash_tuple).flt = (*(tuple));
        ipahal_write_reg_n_fields((((75 as i32)) as u32), ((pipe_idx) as u32), (((((&raw mut (hash_tuple))) as *mut ipahal_reg_fltrt_hash_tuple)) as *const core::ffi::c_void));
    }
    return (0 as i32);
}

// source line 2162
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_flt_read_tbl_from_hw(mut pipe_idx: u32, mut ip_type: u32, mut hashable: bool, mut entry: *mut ipahal_flt_rule_entry, mut num_entry: *mut i32) -> i32 {
    let mut ipa_sram_mmio: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut hdr_base_ofst: u64 = 0 as u64;
    let mut tbl_entry_idx: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut res: i32 = 0 as i32;
    let mut tbl_addr: u64 = 0 as u64;
    let mut is_sys: bool = false;
    let mut rule_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut sys_tbl_mem: *mut ipa_mem_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_mem_buffer);
    let mut rule_idx: i32 = 0 as i32;
    let mut flt_tbl_ptr: *mut ipa3_flt_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_flt_tbl);
    '__lbl_bail: {
        res = (0 as i32);
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d pipe_idx=%d ip=%d hashable=%d entry=0x%pK num_entry=0x%pK\n\0".as_ptr()) as *const u8), ((b"ipa3_flt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2178 as i32), pipe_idx, ip_type, ((hashable) as i32), entry, num_entry);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d pipe_idx=%d ip=%d hashable=%d entry=0x%pK num_entry=0x%pK\n\0".as_ptr()) as *const u8), ((b"ipa3_flt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2178 as i32), pipe_idx, ip_type, ((hashable) as i32), entry, num_entry);
                    }
                }
            }
        }
        if (((((hashable) as i32)) != 0) && (((((*(ipa3_ctx)).ipa_fltrt_not_hashable) as i32)) != 0)) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_flt_read_tbl_from_hw\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Reading hashable rules not supported\n\0".as_ptr()) as *const u8), ((b"ipa3_flt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2185 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Reading hashable rules not supported\n\0".as_ptr()) as *const u8), ((b"ipa3_flt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2185 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Reading hashable rules not supported\n\0".as_ptr()) as *const u8), ((b"ipa3_flt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2185 as i32));
                        }
                    }
                }
            }
            (*(num_entry)) = (0 as i32);
            return (0 as i32);
        }
        if ((((((((((pipe_idx) >= ((*(ipa3_ctx)).ipa_num_pipes))) || (((pipe_idx) >= (ipa3_get_max_num_pipes()))))) || (((ip_type) >= ((((2 as i32)) as u32)))))) || ((!(!(entry).is_null()))))) || ((!(!(num_entry).is_null())))) {
            {
                { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"ipa3_flt_read_tbl_from_hw\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Invalid pipe_idx=%u\n\0".as_ptr()) as *const u8), ((b"ipa3_flt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2193 as i32), pipe_idx) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Invalid pipe_idx=%u\n\0".as_ptr()) as *const u8), ((b"ipa3_flt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2193 as i32), pipe_idx);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Invalid pipe_idx=%u\n\0".as_ptr()) as *const u8), ((b"ipa3_flt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2193 as i32), pipe_idx);
                        }
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        if (!(ipa_is_ep_support_flt(((pipe_idx) as i32)))) {
            {
                { static mut _rs__2: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"ipa3_flt_read_tbl_from_hw\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d pipe %d does not support filtering\n\0".as_ptr()) as *const u8), ((b"ipa3_flt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2198 as i32), pipe_idx) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d pipe %d does not support filtering\n\0".as_ptr()) as *const u8), ((b"ipa3_flt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2198 as i32), pipe_idx);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d pipe %d does not support filtering\n\0".as_ptr()) as *const u8), ((b"ipa3_flt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2198 as i32), pipe_idx);
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        flt_tbl_ptr = (((((((((((&raw mut (*(ipa3_ctx)).flt_tbl)) as *mut [ipa3_flt_tbl; 2])).wrapping_offset((pipe_idx) as isize))) as *mut ipa3_flt_tbl)).wrapping_offset((ip_type) as isize))) as *mut ipa3_flt_tbl);
        ipa_sram_mmio = __ioremap_prot((((((((*(ipa3_ctx)).ipa_wrapper_base).wrapping_add((*((*(ipa3_ctx)).ctrl)).ipa_reg_base_ofst))).wrapping_add(ipahal_get_reg_n_ofst((((64 as i32)) as u32), (({ let __a: i32 = (((*(ipa3_ctx)).smem_restricted_bytes) as i32); let __b: i32 = (4 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32))))) as u64), (((*(ipa3_ctx)).smem_sz) as u64), { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (((((((((((((((3 as u64)) | ((if (((arm64_use_ng_mappings) as i32)) != 0 { (2048 as u64) } else { (0 as u64) })))) | ((768 as u64)))) | ((1024 as u64)))) | ((9007199254740992 as u64)))) | ((18014398509481984 as u64)))) | ((2251799813685248 as u64)))) | ((16 as u64)));
__init });
        if (!(!(ipa_sram_mmio).is_null())) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d fail to ioremap IPA SRAM\n\0".as_ptr()) as *const u8), ((b"ipa3_flt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2210 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to ioremap IPA SRAM\n\0".as_ptr()) as *const u8), ((b"ipa3_flt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2210 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to ioremap IPA SRAM\n\0".as_ptr()) as *const u8), ((b"ipa3_flt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2210 as i32));
                        }
                    }
                }
            }
            return ((12 as i32)).wrapping_neg();
        }
        memset(((entry) as *mut core::ffi::c_void), (0 as i32), (((384u64)).wrapping_mul((((*(num_entry))) as u64))));
        if hashable {
            if ((ip_type) == ((0 as u32))) {
                hdr_base_ofst = (((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v4_flt_hash_ofst) as u64);
            } else {
                hdr_base_ofst = (((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v6_flt_hash_ofst) as u64);
            }
        } else {
            if ((ip_type) == ((0 as u32))) {
                hdr_base_ofst = (((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v4_flt_nhash_ofst) as u64);
            } else {
                hdr_base_ofst = (((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v6_flt_nhash_ofst) as u64);
            }
        }
        tbl_entry_idx = (1 as i32);
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (pipe_idx))) { break '__kf_loop_1; }
                if ((((*(ipa3_ctx)).ep_flt_bitmap) & ((((((1 as i32)) << ((i) as u32))) as u64)))) != 0 {
                    { let __old = tbl_entry_idx; let __nv = (__old).wrapping_add(1); tbl_entry_idx = __nv; __old };
                }
            }
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d hdr_base_ofst=0x%llx tbl_entry_idx=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_flt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2238 as i32), hdr_base_ofst, tbl_entry_idx);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d hdr_base_ofst=0x%llx tbl_entry_idx=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_flt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2238 as i32), hdr_base_ofst, tbl_entry_idx);
                    }
                }
            }
        }
        res = ipahal_fltrt_read_addr_from_hdr((((ipa_sram_mmio) as *mut u8).wrapping_offset((hdr_base_ofst) as isize) as *mut core::ffi::c_void), ((tbl_entry_idx) as u32), (((&raw mut (tbl_addr))) as *mut u64), (((&raw mut (is_sys))) as *mut bool));
        if (res) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d failed to read table address from header structure\n\0".as_ptr()) as *const u8), ((b"ipa3_flt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2243 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to read table address from header structure\n\0".as_ptr()) as *const u8), ((b"ipa3_flt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2243 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to read table address from header structure\n\0".as_ptr()) as *const u8), ((b"ipa3_flt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2243 as i32));
                        }
                    }
                }
            }
            break '__lbl_bail;
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d flt tbl ep=%d: tbl_addr=0x%llx is_sys=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_flt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2247 as i32), pipe_idx, tbl_addr, ((is_sys) as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d flt tbl ep=%d: tbl_addr=0x%llx is_sys=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_flt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2247 as i32), pipe_idx, tbl_addr, ((is_sys) as i32));
                    }
                }
            }
        }
        if (!((tbl_addr) != 0)) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d invalid flt tbl addr\n\0".as_ptr()) as *const u8), ((b"ipa3_flt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2249 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid flt tbl addr\n\0".as_ptr()) as *const u8), ((b"ipa3_flt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2249 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid flt tbl addr\n\0".as_ptr()) as *const u8), ((b"ipa3_flt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2249 as i32));
                        }
                    }
                }
            }
            res = ((14 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        if is_sys {
            sys_tbl_mem = (((((((&raw mut (*(flt_tbl_ptr)).curr_mem)) as *mut ipa_mem_buffer)).wrapping_offset(((if (((hashable) as i32)) != 0 { (0 as i32) } else { (1 as i32) })) as isize))) as *mut ipa_mem_buffer);
            if ((((*(sys_tbl_mem)).phys_base) != 0) && ((((*(sys_tbl_mem)).phys_base) != (tbl_addr)))) {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d mismatch addr: parsed=%llx sw=%pad\n\0".as_ptr()) as *const u8), ((b"ipa3_flt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2262 as i32), tbl_addr, (((&raw mut (*(sys_tbl_mem)).phys_base)) as *mut u64)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d mismatch addr: parsed=%llx sw=%pad\n\0".as_ptr()) as *const u8), ((b"ipa3_flt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2262 as i32), tbl_addr, (((&raw mut (*(sys_tbl_mem)).phys_base)) as *mut u64));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d mismatch addr: parsed=%llx sw=%pad\n\0".as_ptr()) as *const u8), ((b"ipa3_flt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2262 as i32), tbl_addr, (((&raw mut (*(sys_tbl_mem)).phys_base)) as *mut u64));
                            }
                        }
                    }
                }
            }
            if ((*(sys_tbl_mem)).phys_base) != 0 {
                rule_addr = (((*(sys_tbl_mem)).base) as *mut u8);
            } else {
                rule_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            }
        } else {
            rule_addr = ((((((((ipa_sram_mmio) as *mut u8).wrapping_offset((hdr_base_ofst) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((tbl_addr) as isize) as *mut core::ffi::c_void)) as *mut u8);
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d First rule addr 0x%pK\n\0".as_ptr()) as *const u8), ((b"ipa3_flt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2272 as i32), rule_addr);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d First rule addr 0x%pK\n\0".as_ptr()) as *const u8), ((b"ipa3_flt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2272 as i32), rule_addr);
                    }
                }
            }
        }
        if (!(!(rule_addr).is_null())) {
            (*(num_entry)) = (0 as i32);
            break '__lbl_bail;
        }
        rule_idx = (0 as i32);
        '__kf_loop_2: while ((rule_idx) < ((*(num_entry)))) {
            res = ipahal_flt_parse_hw_rule(rule_addr, ((((entry).wrapping_offset((rule_idx) as isize))) as *mut ipahal_flt_rule_entry));
            if (res) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d failed parsing flt rule\n\0".as_ptr()) as *const u8), ((b"ipa3_flt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2284 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed parsing flt rule\n\0".as_ptr()) as *const u8), ((b"ipa3_flt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2284 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed parsing flt rule\n\0".as_ptr()) as *const u8), ((b"ipa3_flt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2284 as i32));
                            }
                        }
                    }
                }
                break '__lbl_bail;
            }
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rule_size=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_flt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2288 as i32), ((*(entry).wrapping_offset((rule_idx) as isize))).rule_size);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rule_size=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_flt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2288 as i32), ((*(entry).wrapping_offset((rule_idx) as isize))).rule_size);
                        }
                    }
                }
            }
            if (!((((*(entry).wrapping_offset((rule_idx) as isize))).rule_size) != 0)) {
                break '__kf_loop_2;
            }
            { let __old = rule_addr; let __nv = __old.wrapping_offset((((*(entry).wrapping_offset((rule_idx) as isize))).rule_size) as isize); rule_addr = __nv; __nv };
            { let __old = rule_idx; let __nv = (__old).wrapping_add(1); rule_idx = __nv; __old };
        }
        (*(num_entry)) = rule_idx;
    } // label: bail
    iounmap(((ipa_sram_mmio) as *mut core::ffi::c_void));
    return (0 as i32);
    0 as i32
}

// source line 2301
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_flt_sram_set_client_prio_high(mut client: u32) -> i32 {
    let mut ipa_ep_idx: i32 = ((1 as i32)).wrapping_neg();
    let mut ip: u32 = 0 as u32;
    if (!(((((((((client) == (((ipa_get_ep_mapping((((48 as i32)) as u32))) as u32)))) || (((client) == (((ipa_get_ep_mapping((((116 as i32)) as u32))) as u32)))))) || (((client) == (((ipa_get_ep_mapping((((102 as i32)) as u32))) as u32)))))) || (((client) == (((ipa_get_ep_mapping((((108 as i32)) as u32))) as u32))))))) {
        {
            { {
}
_printk(((b"\x013ipa %s:%d Operation not permitted for non ETH clients\n\0".as_ptr()) as *const u8), ((b"ipa_flt_sram_set_client_prio_high\0".as_ptr()) as *const u8), (2308 as i32)) };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Operation not permitted for non ETH clients\n\0".as_ptr()) as *const u8), ((b"ipa_flt_sram_set_client_prio_high\0".as_ptr()) as *const u8), (2308 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Operation not permitted for non ETH clients\n\0".as_ptr()) as *const u8), ((b"ipa_flt_sram_set_client_prio_high\0".as_ptr()) as *const u8), (2308 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    ipa_ep_idx = ipa_get_ep_mapping(client);
    if ((ipa_ep_idx) == (((1 as i32)).wrapping_neg())) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!(ipa_is_ep_support_flt(ipa_ep_idx))) {
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    {
        ip = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = ip; let __nv = (__old).wrapping_add(1); ip = __nv; __old }; }
            if !(((ip) < ((((2 as i32)) as u32)))) { break '__kf_loop_1; }
            let mut lcl_tbl: *mut ipa3_flt_tbl_nhash_lcl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_flt_tbl_nhash_lcl);
            let mut tmp: *mut ipa3_flt_tbl_nhash_lcl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_flt_tbl_nhash_lcl);
            let mut flt_tbl: *mut ipa3_flt_tbl = (((((((((((&raw mut (*(ipa3_ctx)).flt_tbl)) as *mut [ipa3_flt_tbl; 2])).wrapping_offset((ipa_ep_idx) as isize))) as *mut ipa3_flt_tbl)).wrapping_offset((ip) as isize))) as *mut ipa3_flt_tbl);
            {
                { { let __v: *mut ipa3_flt_tbl_nhash_lcl = { {
}
((((((((*((((((((&raw mut (*(ipa3_ctx)).flt_tbl_nhash_lcl_list)) as *mut list_head)).wrapping_offset((ip) as isize))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_flt_tbl_nhash_lcl) }; lcl_tbl = __v; __v }; { let __v: *mut ipa3_flt_tbl_nhash_lcl = { {
}
(((((((((*(lcl_tbl)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_flt_tbl_nhash_lcl) }; tmp = __v; __v } };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut ipa3_flt_tbl_nhash_lcl = tmp; lcl_tbl = __v; __v }; { let __v: *mut ipa3_flt_tbl_nhash_lcl = { {
}
(((((((((*(tmp)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_flt_tbl_nhash_lcl) }; tmp = __v; __v } }; }
                    if !((!((list_is_head((((((&raw mut (*(lcl_tbl)).link)) as *mut list_head)) as *const list_head), (((((((((&raw mut (*(ipa3_ctx)).flt_tbl_nhash_lcl_list)) as *mut list_head)).wrapping_offset((ip) as isize))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                    if (((*(lcl_tbl)).tbl) == (flt_tbl)) {
                        list_del((((&raw mut (*(lcl_tbl)).link)) as *mut list_head));
                        list_add_tail((((&raw mut (*(lcl_tbl)).link)) as *mut list_head), (((((((&raw mut (*(ipa3_ctx)).flt_tbl_nhash_lcl_list)) as *mut list_head)).wrapping_offset((ip) as isize))) as *mut list_head));
                        break '__kf_loop_2;
                    }
                }
            }
        }
    }
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    return (0 as i32);
}

