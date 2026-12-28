// ===========================================================================
// LAYER 1: Module Core Logic — ipa_rt
// Source: qcom/opensource/dataipa/drivers/platform/msm/ipa/ipa_v3/ipa_rt.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_add_rt_rule: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_add_rt_rule ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_add_rt_rule_v2: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_add_rt_rule_v2 ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_add_rt_rule_usr: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_add_rt_rule_usr ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_add_rt_rule_usr_v2: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_add_rt_rule_usr_v2 ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_add_rt_rule_ext: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_add_rt_rule_ext ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_add_rt_rule_ext_v2: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_add_rt_rule_ext_v2 ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_add_rt_rule_after: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_add_rt_rule_after ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_add_rt_rule_after_v2: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_add_rt_rule_after_v2 ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa3_get_rt_tbl: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa3_get_rt_tbl ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_ipa_put_rt_tbl: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad ipa_put_rt_tbl ; .previous");

// source line 45
unsafe extern "C" fn ipa_generate_rt_hw_rule(mut ip: u32, mut entry: *mut ipa3_rt_entry, mut buf: *mut u8) -> i32 {
    let mut gen_params: ipahal_rt_rule_gen_params = core::mem::zeroed::<ipahal_rt_rule_gen_params>();
    let mut hdr_entry: *mut ipa3_hdr_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_entry);
    let mut hdr_proc_entry: *mut ipa3_hdr_proc_ctx_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_proc_ctx_entry);
    let mut res: i32 = (0 as i32);
    memset((((((&raw mut (gen_params))) as *mut ipahal_rt_rule_gen_params)) as *mut core::ffi::c_void), (0 as i32), (40u64));
    if (((((((*(entry)).rule).hashable) as i32)) != 0) && (((((((((*(entry)).rule).attrib).attrib_mask) as u64)) & ((134217728 as u64)))) != 0)) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_generate_rt_hw_rule\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d PURE_ACK rule atrb used with hash rule\n\0".as_ptr()) as *const u8), ((b"ipa_generate_rt_hw_rule\0".as_ptr()) as *const u8), (57 as i32)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d PURE_ACK rule atrb used with hash rule\n\0".as_ptr()) as *const u8), ((b"ipa_generate_rt_hw_rule\0".as_ptr()) as *const u8), (57 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d PURE_ACK rule atrb used with hash rule\n\0".as_ptr()) as *const u8), ((b"ipa_generate_rt_hw_rule\0".as_ptr()) as *const u8), (57 as i32));
                    }
                }
            }
        }
        (0 as i32);
        return ((1 as i32)).wrapping_neg();
    }
    (gen_params).ipt = ip;
    (gen_params).dst_pipe_idx = ipa_get_ep_mapping(((*(entry)).rule).dst);
    if (((gen_params).dst_pipe_idx) == (((1 as i32)).wrapping_neg())) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_generate_rt_hw_rule\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Wrong destination pipe specified in RT rule\n\0".as_ptr()) as *const u8), ((b"ipa_generate_rt_hw_rule\0".as_ptr()) as *const u8), (65 as i32)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Wrong destination pipe specified in RT rule\n\0".as_ptr()) as *const u8), ((b"ipa_generate_rt_hw_rule\0".as_ptr()) as *const u8), (65 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Wrong destination pipe specified in RT rule\n\0".as_ptr()) as *const u8), ((b"ipa_generate_rt_hw_rule\0".as_ptr()) as *const u8), (65 as i32));
                    }
                }
            }
        }
        (0 as i32);
        return ((1 as i32)).wrapping_neg();
    }
    if (!(((((((*(entry)).rule).dst) < ((((134 as i32)) as u32)))) && (((((((*(entry)).rule).dst) & ((((1 as i32)) as u32)))) == ((((1 as i32)) as u32))))))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_generate_rt_hw_rule\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d No RT rule on IPA_client_producer pipe.\n\0".as_ptr()) as *const u8), ((b"ipa_generate_rt_hw_rule\0".as_ptr()) as *const u8), (70 as i32)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d No RT rule on IPA_client_producer pipe.\n\0".as_ptr()) as *const u8), ((b"ipa_generate_rt_hw_rule\0".as_ptr()) as *const u8), (70 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d No RT rule on IPA_client_producer pipe.\n\0".as_ptr()) as *const u8), ((b"ipa_generate_rt_hw_rule\0".as_ptr()) as *const u8), (70 as i32));
                    }
                }
            }
        }
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_generate_rt_hw_rule\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d pipe_idx: %d dst_pipe: %d\n\0".as_ptr()) as *const u8), ((b"ipa_generate_rt_hw_rule\0".as_ptr()) as *const u8), (72 as i32), (gen_params).dst_pipe_idx, ((*(entry)).rule).dst) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d pipe_idx: %d dst_pipe: %d\n\0".as_ptr()) as *const u8), ((b"ipa_generate_rt_hw_rule\0".as_ptr()) as *const u8), (72 as i32), (gen_params).dst_pipe_idx, ((*(entry)).rule).dst);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d pipe_idx: %d dst_pipe: %d\n\0".as_ptr()) as *const u8), ((b"ipa_generate_rt_hw_rule\0".as_ptr()) as *const u8), (72 as i32), (gen_params).dst_pipe_idx, ((*(entry)).rule).dst);
                    }
                }
            }
        }
        (0 as i32);
        return ((1 as i32)).wrapping_neg();
    }
    if !((*(entry)).hdr).is_null() {
        hdr_entry = ((ipa3_id_find(((*(entry)).rule).hdr_hdl)) as *mut ipa3_hdr_entry);
        if (((((!(!(hdr_entry).is_null()))) || ((((*(hdr_entry)).cookie) != ((((1468208647 as i32)) as u32)))))) || ((((ipa3_check_idr_if_freed((((*(entry)).hdr) as *mut core::ffi::c_void))) as i32)) != 0)) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_generate_rt_hw_rule\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Header entry already deleted\n\0".as_ptr()) as *const u8), ((b"ipa_generate_rt_hw_rule\0".as_ptr()) as *const u8), (85 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Header entry already deleted\n\0".as_ptr()) as *const u8), ((b"ipa_generate_rt_hw_rule\0".as_ptr()) as *const u8), (85 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Header entry already deleted\n\0".as_ptr()) as *const u8), ((b"ipa_generate_rt_hw_rule\0".as_ptr()) as *const u8), (85 as i32));
                        }
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
    } else {
        if !((*(entry)).proc_ctx).is_null() {
            hdr_proc_entry = ((ipa3_id_find(((*(entry)).rule).hdr_proc_ctx_hdl)) as *mut ipa3_hdr_proc_ctx_entry);
            if (((((!(!(hdr_proc_entry).is_null()))) || ((((*(hdr_proc_entry)).cookie) != ((((1468208648 as i32)) as u32)))))) || ((((ipa3_check_idr_if_freed((((*(entry)).proc_ctx) as *mut core::ffi::c_void))) as i32)) != 0)) {
                {
                    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_generate_rt_hw_rule\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Proc header entry already deleted\n\0".as_ptr()) as *const u8), ((b"ipa_generate_rt_hw_rule\0".as_ptr()) as *const u8), (93 as i32)) };
}
 };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Proc header entry already deleted\n\0".as_ptr()) as *const u8), ((b"ipa_generate_rt_hw_rule\0".as_ptr()) as *const u8), (93 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Proc header entry already deleted\n\0".as_ptr()) as *const u8), ((b"ipa_generate_rt_hw_rule\0".as_ptr()) as *const u8), (93 as i32));
                            }
                        }
                    }
                }
                return ((1 as i32)).wrapping_neg();
            }
        }
    }
    if !((*(entry)).proc_ctx).is_null() {
        let mut proc_ctx: *mut ipa3_hdr_proc_ctx_entry = { let __kf_elvis = (*(entry)).proc_ctx; if !(__kf_elvis).is_null() { __kf_elvis } else { (*((*(entry)).hdr)).proc_ctx } };
        if ((((((proc_ctx) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_proc_ctx_entry)))) || ((((ipa3_check_idr_if_freed(((proc_ctx) as *mut core::ffi::c_void))) as i32)) != 0))) || ((((*(proc_ctx)).cookie) != ((((1468208648 as i32)) as u32))))) {
            (gen_params).hdr_type = (0 as u32);
            (gen_params).hdr_ofst = (0 as u32);
        } else {
            (gen_params).hdr_lcl = (*(ipa3_ctx)).hdr_proc_ctx_tbl_lcl;
            (gen_params).hdr_type = (((2 as i32)) as u32);
            (gen_params).hdr_ofst = (((*((*(proc_ctx)).offset_entry)).offset).wrapping_add(((*(ipa3_ctx)).hdr_proc_ctx_tbl).start_offset));
        }
    } else {
        if (((((*(entry)).hdr) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_entry)))) && ((((*((*(entry)).hdr)).cookie) == ((((1468208647 as i32)) as u32))))) {
            (gen_params).hdr_type = (((1 as i32)) as u32);
            (gen_params).hdr_ofst = (*((*((*(entry)).hdr)).offset_entry)).offset;
            { let __lp = ((&raw mut (gen_params).hdr_ofst)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((if ((((*((*(entry)).hdr)).is_lcl) as i32)) != 0 { (*((*((*(ipa3_ctx)).ctrl)).mem_partition)).modem_hdr_size } else { (0 as u32) })); *__lp = __nv; __nv };
            (gen_params).hdr_lcl = (*((*(entry)).hdr)).is_lcl;
        } else {
            (gen_params).hdr_type = (0 as u32);
            (gen_params).hdr_ofst = (0 as u32);
        }
    }
    (gen_params).priority = (((*(entry)).prio) as u32);
    (gen_params).id = (((*(entry)).rule_id) as u32);
    (gen_params).rule = (((((&raw mut (*(entry)).rule)) as *mut ipa_rt_rule_i)) as *const ipa_rt_rule_i);
    (gen_params).cnt_idx = (*(entry)).cnt_idx;
    res = ipahal_rt_generate_hw_rule((((&raw mut (gen_params))) as *mut ipahal_rt_rule_gen_params), (((&raw mut (*(entry)).hw_len)) as *mut u32), buf);
    if (res) != 0 {
        { {
}
_printk(((b"\x013ipa %s:%d failed to generate rt h/w rule\n\0".as_ptr()) as *const u8), ((b"ipa_generate_rt_hw_rule\0".as_ptr()) as *const u8), (131 as i32)) };
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to generate rt h/w rule\n\0".as_ptr()) as *const u8), ((b"ipa_generate_rt_hw_rule\0".as_ptr()) as *const u8), (131 as i32));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to generate rt h/w rule\n\0".as_ptr()) as *const u8), ((b"ipa_generate_rt_hw_rule\0".as_ptr()) as *const u8), (131 as i32));
                }
            }
        }
    }
    return res;
}

// source line 152
unsafe extern "C" fn ipa_translate_rt_tbl_to_hw_fmt(mut ip: u32, mut rlt: u32, mut base: *mut u8, mut hdr: *mut u8, mut body_ofst: u32, mut apps_start_idx: u32) -> i32 {
    let mut set: *mut ipa3_rt_tbl_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_tbl_set);
    let mut tbl: *mut ipa3_rt_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_tbl);
    let mut tbl_mem: ipa_mem_buffer = core::mem::zeroed::<ipa_mem_buffer>();
    let mut tbl_mem_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut entry: *mut ipa3_rt_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_entry);
    let mut res: i32 = 0 as i32;
    let mut offset: u64 = 0 as u64;
    let mut body_i: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut __ret_warn_on: i32 = 0 as i32;
    '__lbl_err: {
        '__lbl_hdr_update_fail: {
            set = (((((((&raw mut (*(ipa3_ctx)).rt_tbl_set)) as *mut ipa3_rt_tbl_set)).wrapping_offset((ip) as isize))) as *mut ipa3_rt_tbl_set);
            body_i = base;
            {
                tbl = { {
}
((((((((*((((&raw mut (*(set)).head_rt_tbl_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_rt_tbl) };
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut ipa3_rt_tbl = { {
}
(((((((((*(tbl)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_rt_tbl) }; tbl = __v; __v }; }
                    if !((!((list_is_head((((((&raw mut (*(tbl)).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*(set)).head_rt_tbl_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                    if (((*((((&raw mut (*(tbl)).sz)) as *mut u32)).wrapping_offset((rlt) as isize))) == ((0 as u32))) {
                        continue '__kf_loop_1;
                    }
                    if (*((((&raw mut (*(tbl)).in_sys)) as *mut bool)).wrapping_offset((rlt) as isize)) {
                        (tbl_mem).size = (((*((((&raw mut (*(tbl)).sz)) as *mut u32)).wrapping_offset((rlt) as isize))).wrapping_sub(ipahal_get_hw_tbl_hdr_width()));
                        { let __lp = ((&raw mut (tbl_mem).size)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add(ipahal_get_hw_prefetch_buf_size()); *__lp = __nv; __nv };
                        if (ipahal_fltrt_allocate_hw_sys_tbl((((&raw mut (tbl_mem))) as *mut ipa_mem_buffer))) != 0 {
                            {
                                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_translate_rt_tbl_to_hw_fmt\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d fail to alloc sys tbl of size %d\n\0".as_ptr()) as *const u8), ((b"ipa_translate_rt_tbl_to_hw_fmt\0".as_ptr()) as *const u8), (179 as i32), (tbl_mem).size) };
}
 };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to alloc sys tbl of size %d\n\0".as_ptr()) as *const u8), ((b"ipa_translate_rt_tbl_to_hw_fmt\0".as_ptr()) as *const u8), (179 as i32), (tbl_mem).size);
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to alloc sys tbl of size %d\n\0".as_ptr()) as *const u8), ((b"ipa_translate_rt_tbl_to_hw_fmt\0".as_ptr()) as *const u8), (179 as i32), (tbl_mem).size);
                                        }
                                    }
                                }
                            }
                            break '__lbl_err;
                        }
                        if (ipahal_fltrt_write_addr_to_hdr((tbl_mem).phys_base, ((hdr) as *mut core::ffi::c_void), (((*(tbl)).idx).wrapping_sub(apps_start_idx)), ((1 as i32)) != 0)) != 0 {
                            {
                                { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"ipa_translate_rt_tbl_to_hw_fmt\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d fail to wrt sys tbl addr to hdr\n\0".as_ptr()) as *const u8), ((b"ipa_translate_rt_tbl_to_hw_fmt\0".as_ptr()) as *const u8), (185 as i32)) };
}
 };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to wrt sys tbl addr to hdr\n\0".as_ptr()) as *const u8), ((b"ipa_translate_rt_tbl_to_hw_fmt\0".as_ptr()) as *const u8), (185 as i32));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to wrt sys tbl addr to hdr\n\0".as_ptr()) as *const u8), ((b"ipa_translate_rt_tbl_to_hw_fmt\0".as_ptr()) as *const u8), (185 as i32));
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
((((((((*((((&raw mut (*(tbl)).head_rt_rule_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_rt_entry) };
                            let mut __kf_first_2: bool = true;
                            '__kf_loop_2: loop {
                                if __kf_first_2 { __kf_first_2 = false; } else { { let __v: *mut ipa3_rt_entry = { {
}
(((((((((*(entry)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_rt_entry) }; entry = __v; __v }; }
                                if !((!((list_is_head((((((&raw mut (*(entry)).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*(tbl)).head_rt_rule_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                                if (((((if (((((*(entry)).rule).hashable) as i32)) != 0 { (0 as i32) } else { (1 as i32) })) as u32)) != (rlt)) {
                                    continue '__kf_loop_2;
                                }
                                res = ipa_generate_rt_hw_rule(ip, entry, tbl_mem_buf);
                                if (res) != 0 {
                                    {
                                        { static mut _rs__2: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"ipa_translate_rt_tbl_to_hw_fmt\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d failed to gen HW RT rule\n\0".as_ptr()) as *const u8), ((b"ipa_translate_rt_tbl_to_hw_fmt\0".as_ptr()) as *const u8), (199 as i32)) };
}
 };
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to gen HW RT rule\n\0".as_ptr()) as *const u8), ((b"ipa_translate_rt_tbl_to_hw_fmt\0".as_ptr()) as *const u8), (199 as i32));
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to gen HW RT rule\n\0".as_ptr()) as *const u8), ((b"ipa_translate_rt_tbl_to_hw_fmt\0".as_ptr()) as *const u8), (199 as i32));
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
    __kabi_asm_ipam_ipa_rt_20();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                            (*((((&raw mut (*(tbl)).prev_mem)) as *mut ipa_mem_buffer)).wrapping_offset((rlt) as isize)) = (*((((&raw mut (*(tbl)).curr_mem)) as *mut ipa_mem_buffer)).wrapping_offset((rlt) as isize));
                        }
                        (*((((&raw mut (*(tbl)).curr_mem)) as *mut ipa_mem_buffer)).wrapping_offset((rlt) as isize)) = tbl_mem;
                    } else {
                        offset = ((((((((((body_i) as usize as isize).wrapping_sub((base) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)).wrapping_add(((body_ofst) as i64)))) as u64);
                        if (ipahal_fltrt_write_addr_to_hdr(offset, ((hdr) as *mut core::ffi::c_void), (*(tbl)).idx, ((0 as i32)) != 0)) != 0 {
                            {
                                { static mut _rs__3: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__3))) as *mut ratelimit_state), ((b"ipa_translate_rt_tbl_to_hw_fmt\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d fail to wrt lcl tbl ofst to hdr\n\0".as_ptr()) as *const u8), ((b"ipa_translate_rt_tbl_to_hw_fmt\0".as_ptr()) as *const u8), (216 as i32)) };
}
 };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to wrt lcl tbl ofst to hdr\n\0".as_ptr()) as *const u8), ((b"ipa_translate_rt_tbl_to_hw_fmt\0".as_ptr()) as *const u8), (216 as i32));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to wrt lcl tbl ofst to hdr\n\0".as_ptr()) as *const u8), ((b"ipa_translate_rt_tbl_to_hw_fmt\0".as_ptr()) as *const u8), (216 as i32));
                                        }
                                    }
                                }
                            }
                            break '__lbl_hdr_update_fail;
                        }
                        {
                            entry = { {
}
((((((((*((((&raw mut (*(tbl)).head_rt_rule_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_rt_entry) };
                            let mut __kf_first_3: bool = true;
                            '__kf_loop_3: loop {
                                if __kf_first_3 { __kf_first_3 = false; } else { { let __v: *mut ipa3_rt_entry = { {
}
(((((((((*(entry)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_rt_entry) }; entry = __v; __v }; }
                                if !((!((list_is_head((((((&raw mut (*(entry)).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*(tbl)).head_rt_rule_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
                                if (((((if (((((*(entry)).rule).hashable) as i32)) != 0 { (0 as i32) } else { (1 as i32) })) as u32)) != (rlt)) {
                                    continue '__kf_loop_3;
                                }
                                res = ipa_generate_rt_hw_rule(ip, entry, body_i);
                                if (res) != 0 {
                                    {
                                        { static mut _rs__4: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__4))) as *mut ratelimit_state), ((b"ipa_translate_rt_tbl_to_hw_fmt\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d failed to gen HW RT rule\n\0".as_ptr()) as *const u8), ((b"ipa_translate_rt_tbl_to_hw_fmt\0".as_ptr()) as *const u8), (228 as i32)) };
}
 };
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to gen HW RT rule\n\0".as_ptr()) as *const u8), ((b"ipa_translate_rt_tbl_to_hw_fmt\0".as_ptr()) as *const u8), (228 as i32));
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to gen HW RT rule\n\0".as_ptr()) as *const u8), ((b"ipa_translate_rt_tbl_to_hw_fmt\0".as_ptr()) as *const u8), (228 as i32));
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
                }
            }
            return (0 as i32);
        } // label: hdr_update_fail
        ipahal_free_dma_mem((((&raw mut (tbl_mem))) as *mut ipa_mem_buffer));
    } // label: err
    return ((1 as i32)).wrapping_neg();
    0 as i32
}

// source line 253
unsafe extern "C" fn __ipa_reap_sys_rt_tbls(mut ip: u32) {
    let mut tbl: *mut ipa3_rt_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_tbl);
    let mut next: *mut ipa3_rt_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_tbl);
    let mut set: *mut ipa3_rt_tbl_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_tbl_set);
    let mut i: i32 = 0 as i32;
    set = (((((((&raw mut (*(ipa3_ctx)).rt_tbl_set)) as *mut ipa3_rt_tbl_set)).wrapping_offset((ip) as isize))) as *mut ipa3_rt_tbl_set);
    {
        tbl = { {
}
((((((((*((((&raw mut (*(set)).head_rt_tbl_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_rt_tbl) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut ipa3_rt_tbl = { {
}
(((((((((*(tbl)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_rt_tbl) }; tbl = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(tbl)).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*(set)).head_rt_tbl_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((2 as i32)))) { break '__kf_loop_2; }
                    if (((*((((&raw mut (*(tbl)).prev_mem)) as *mut ipa_mem_buffer)).wrapping_offset((i) as isize))).phys_base) != 0 {
                        {
                            (0 as i32);
                            if !(ipa3_ctx).is_null() {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d reaping sys rt tbl name=%s ip=%d rlt=%d\n\0".as_ptr()) as *const u8), ((b"__ipa_reap_sys_rt_tbls\0".as_ptr()) as *const u8), (266 as i32), (((&raw mut (*(tbl)).name)) as *mut u8), ip, i);
                                }
                            }
                        }
                        ipahal_free_dma_mem((((((((&raw mut (*(tbl)).prev_mem)) as *mut ipa_mem_buffer)).wrapping_offset((i) as isize))) as *mut ipa_mem_buffer));
                        memset((((((((((&raw mut (*(tbl)).prev_mem)) as *mut ipa_mem_buffer)).wrapping_offset((i) as isize))) as *mut ipa_mem_buffer)) as *mut core::ffi::c_void), (0 as i32), (24u64));
                    }
                }
            }
        }
    }
    set = (((((((&raw mut (*(ipa3_ctx)).reap_rt_tbl_set)) as *mut ipa3_rt_tbl_set)).wrapping_offset((ip) as isize))) as *mut ipa3_rt_tbl_set);
    {
        { { let __v: *mut ipa3_rt_tbl = { {
}
((((((((*((((&raw mut (*(set)).head_rt_tbl_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_rt_tbl) }; tbl = __v; __v }; { let __v: *mut ipa3_rt_tbl = { {
}
(((((((((*(tbl)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_rt_tbl) }; next = __v; __v } };
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { { let __v: *mut ipa3_rt_tbl = next; tbl = __v; __v }; { let __v: *mut ipa3_rt_tbl = { {
}
(((((((((*(next)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_rt_tbl) }; next = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(tbl)).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*(set)).head_rt_tbl_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
            {
                i = (0 as i32);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((2 as i32)))) { break '__kf_loop_4; }
                    { let mut __ret_warn_on: i32 = (((!((!(((((*((((&raw mut (*(tbl)).prev_mem)) as *mut ipa_mem_buffer)).wrapping_offset((i) as isize))).phys_base) != ((0 as u64)))))))) as i32);
if core::hint::unlikely((__ret_warn_on) != 0) {
    __kabi_asm_ipam_ipa_rt_21();
}
((core::hint::unlikely((__ret_warn_on) != 0)) as i64) };
                    if (((*((((&raw mut (*(tbl)).curr_mem)) as *mut ipa_mem_buffer)).wrapping_offset((i) as isize))).phys_base) != 0 {
                        {
                            (0 as i32);
                            if !(ipa3_ctx).is_null() {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d reaping sys rt tbl name=%s ip=%d rlt=%d\n\0".as_ptr()) as *const u8), ((b"__ipa_reap_sys_rt_tbls\0".as_ptr()) as *const u8), (281 as i32), (((&raw mut (*(tbl)).name)) as *mut u8), ip, i);
                                }
                            }
                        }
                        ipahal_free_dma_mem((((((((&raw mut (*(tbl)).curr_mem)) as *mut ipa_mem_buffer)).wrapping_offset((i) as isize))) as *mut ipa_mem_buffer));
                    }
                }
            }
            list_del((((&raw mut (*(tbl)).link)) as *mut list_head));
            kmem_cache_free((*(ipa3_ctx)).rt_tbl_cache, ((tbl) as *mut core::ffi::c_void));
        }
    }
}

// source line 299
unsafe extern "C" fn ipa_prep_rt_tbl_for_cmt(mut ip: u32, mut tbl: *mut ipa3_rt_tbl) -> i32 {
    let mut entry: *mut ipa3_rt_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_entry);
    let mut prio_i: i32 = 0 as i32;
    let mut res: i32 = 0 as i32;
    let mut max_prio: i32 = 0 as i32;
    let mut hdr_width: u32 = 0 as u32;
    (*((((&raw mut (*(tbl)).sz)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = (0 as u32);
    (*((((&raw mut (*(tbl)).sz)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)) = (0 as u32);
    max_prio = ipahal_get_rule_max_priority();
    prio_i = max_prio;
    {
        entry = { {
}
((((((((*((((&raw mut (*(tbl)).head_rt_rule_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_rt_entry) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut ipa3_rt_entry = { {
}
(((((((((*(entry)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_rt_entry) }; entry = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*(tbl)).head_rt_rule_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(entry)).rule).max_prio) != 0 {
                (*(entry)).prio = ((max_prio) as u16);
            } else {
                if (ipahal_rule_decrease_priority((((&raw mut (prio_i))) as *mut i32))) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d cannot rule decrease priority - %d\n\0".as_ptr()) as *const u8), ((b"ipa_prep_rt_tbl_for_cmt\0".as_ptr()) as *const u8), (321 as i32), prio_i) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d cannot rule decrease priority - %d\n\0".as_ptr()) as *const u8), ((b"ipa_prep_rt_tbl_for_cmt\0".as_ptr()) as *const u8), (321 as i32), prio_i);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d cannot rule decrease priority - %d\n\0".as_ptr()) as *const u8), ((b"ipa_prep_rt_tbl_for_cmt\0".as_ptr()) as *const u8), (321 as i32), prio_i);
                                }
                            }
                        }
                    }
                    return ((1 as i32)).wrapping_neg();
                }
                (*(entry)).prio = ((prio_i) as u16);
            }
            res = ipa_generate_rt_hw_rule(ip, entry, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8));
            if (res) != 0 {
                {
                    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_prep_rt_tbl_for_cmt\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d failed to calculate HW RT rule size\n\0".as_ptr()) as *const u8), ((b"ipa_prep_rt_tbl_for_cmt\0".as_ptr()) as *const u8), (329 as i32)) };
}
 };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to calculate HW RT rule size\n\0".as_ptr()) as *const u8), ((b"ipa_prep_rt_tbl_for_cmt\0".as_ptr()) as *const u8), (329 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to calculate HW RT rule size\n\0".as_ptr()) as *const u8), ((b"ipa_prep_rt_tbl_for_cmt\0".as_ptr()) as *const u8), (329 as i32));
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
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d RT rule id (handle) %d hw_len %u priority %u\n\0".as_ptr()) as *const u8), ((b"ipa_prep_rt_tbl_for_cmt\0".as_ptr()) as *const u8), (334 as i32), (*(entry)).id, (*(entry)).hw_len, (((*(entry)).prio) as i32));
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
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_prep_rt_tbl_for_cmt\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d rt tbl %s is with zero total size\n\0".as_ptr()) as *const u8), ((b"ipa_prep_rt_tbl_for_cmt\0".as_ptr()) as *const u8), (344 as i32), (((&raw mut (*(tbl)).name)) as *mut u8)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rt tbl %s is with zero total size\n\0".as_ptr()) as *const u8), ((b"ipa_prep_rt_tbl_for_cmt\0".as_ptr()) as *const u8), (344 as i32), (((&raw mut (*(tbl)).name)) as *mut u8));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rt tbl %s is with zero total size\n\0".as_ptr()) as *const u8), ((b"ipa_prep_rt_tbl_for_cmt\0".as_ptr()) as *const u8), (344 as i32), (((&raw mut (*(tbl)).name)) as *mut u8));
                    }
                }
            }
        }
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
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d RT tbl index %u hash_sz %u non-hash sz %u\n\0".as_ptr()) as *const u8), ((b"ipa_prep_rt_tbl_for_cmt\0".as_ptr()) as *const u8), (355 as i32), (*(tbl)).idx, (*((((&raw mut (*(tbl)).sz)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(tbl)).sz)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d RT tbl index %u hash_sz %u non-hash sz %u\n\0".as_ptr()) as *const u8), ((b"ipa_prep_rt_tbl_for_cmt\0".as_ptr()) as *const u8), (355 as i32), (*(tbl)).idx, (*((((&raw mut (*(tbl)).sz)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(tbl)).sz)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
                }
            }
        }
    }
    return (0 as i32);
}

// source line 371
unsafe extern "C" fn ipa_generate_rt_hw_tbl_img(mut ip: u32, mut alloc_params: *mut ipahal_fltrt_alloc_imgs_params) -> i32 {
    let mut hash_bdy_start_ofst: u32 = 0 as u32;
    let mut nhash_bdy_start_ofst: u32 = 0 as u32;
    let mut apps_start_idx: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    '__lbl_allocate_fail: {
        '__lbl_translate_fail: {
            rc = (0 as i32);
            if ((ip) == ((0 as u32))) {
                nhash_bdy_start_ofst = (((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).apps_v4_rt_nhash_ofst).wrapping_sub((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v4_rt_nhash_ofst));
                hash_bdy_start_ofst = (((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).apps_v4_rt_hash_ofst).wrapping_sub((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v4_rt_hash_ofst));
                apps_start_idx = (*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v4_apps_rt_index_lo;
            } else {
                nhash_bdy_start_ofst = (((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).apps_v6_rt_nhash_ofst).wrapping_sub((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v6_rt_nhash_ofst));
                hash_bdy_start_ofst = (((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).apps_v6_rt_hash_ofst).wrapping_sub((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v6_rt_hash_ofst));
                apps_start_idx = (*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v6_apps_rt_index_lo;
            }
            if (ipahal_fltrt_allocate_hw_tbl_imgs(alloc_params)) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d fail to allocate RT HW TBL images. IP %d\n\0".as_ptr()) as *const u8), ((b"ipa_generate_rt_hw_tbl_img\0".as_ptr()) as *const u8), (393 as i32), ip) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to allocate RT HW TBL images. IP %d\n\0".as_ptr()) as *const u8), ((b"ipa_generate_rt_hw_tbl_img\0".as_ptr()) as *const u8), (393 as i32), ip);
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to allocate RT HW TBL images. IP %d\n\0".as_ptr()) as *const u8), ((b"ipa_generate_rt_hw_tbl_img\0".as_ptr()) as *const u8), (393 as i32), ip);
                            }
                        }
                    }
                }
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_allocate_fail;
            }
            if (ipa_translate_rt_tbl_to_hw_fmt(ip, (0 as u32), ((((*(alloc_params)).hash_bdy).base) as *mut u8), ((((*(alloc_params)).hash_hdr).base) as *mut u8), hash_bdy_start_ofst, apps_start_idx)) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d fail to translate hashable rt tbls to hw format\n\0".as_ptr()) as *const u8), ((b"ipa_generate_rt_hw_tbl_img\0".as_ptr()) as *const u8), (401 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to translate hashable rt tbls to hw format\n\0".as_ptr()) as *const u8), ((b"ipa_generate_rt_hw_tbl_img\0".as_ptr()) as *const u8), (401 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to translate hashable rt tbls to hw format\n\0".as_ptr()) as *const u8), ((b"ipa_generate_rt_hw_tbl_img\0".as_ptr()) as *const u8), (401 as i32));
                            }
                        }
                    }
                }
                rc = ((1 as i32)).wrapping_neg();
                break '__lbl_translate_fail;
            }
            if (ipa_translate_rt_tbl_to_hw_fmt(ip, (((1 as i32)) as u32), ((((*(alloc_params)).nhash_bdy).base) as *mut u8), ((((*(alloc_params)).nhash_hdr).base) as *mut u8), nhash_bdy_start_ofst, apps_start_idx)) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d fail to translate non-hashable rt tbls to hw format\n\0".as_ptr()) as *const u8), ((b"ipa_generate_rt_hw_tbl_img\0".as_ptr()) as *const u8), (408 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to translate non-hashable rt tbls to hw format\n\0".as_ptr()) as *const u8), ((b"ipa_generate_rt_hw_tbl_img\0".as_ptr()) as *const u8), (408 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to translate non-hashable rt tbls to hw format\n\0".as_ptr()) as *const u8), ((b"ipa_generate_rt_hw_tbl_img\0".as_ptr()) as *const u8), (408 as i32));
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
    } // label: allocate_fail
    return rc;
    0 as i32
}

// source line 435
unsafe extern "C" fn ipa_rt_valid_lcl_tbl_size(mut ipt: u32, mut rlt: u32, mut bdy: *mut ipa_mem_buffer) -> bool {
    let mut avail: u16 = 0 as u16;
    if ((ipt) == ((0 as u32))) {
        avail = (((if ((rlt) == ((0 as u32))) { (*((*((*(ipa3_ctx)).ctrl)).mem_partition)).apps_v4_rt_hash_size } else { (*((*((*(ipa3_ctx)).ctrl)).mem_partition)).apps_v4_rt_nhash_size })) as u16);
    } else {
        avail = (((if ((rlt) == ((0 as u32))) { (*((*((*(ipa3_ctx)).ctrl)).mem_partition)).apps_v6_rt_hash_size } else { (*((*((*(ipa3_ctx)).ctrl)).mem_partition)).apps_v6_rt_nhash_size })) as u16);
    }
    if (((*(bdy)).size) <= (((avail) as u32))) {
        return ((1 as i32)) != 0;
    }
    {
        { {
}
_printk(((b"\x013ipa %s:%d tbl too big, needed %d avail %d ipt %d rlt %d\n\0".as_ptr()) as *const u8), ((b"ipa_rt_valid_lcl_tbl_size\0".as_ptr()) as *const u8), (453 as i32), (*(bdy)).size, ((avail) as i32), ipt, rlt) };
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d tbl too big, needed %d avail %d ipt %d rlt %d\n\0".as_ptr()) as *const u8), ((b"ipa_rt_valid_lcl_tbl_size\0".as_ptr()) as *const u8), (453 as i32), (*(bdy)).size, ((avail) as i32), ipt, rlt);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d tbl too big, needed %d avail %d ipt %d rlt %d\n\0".as_ptr()) as *const u8), ((b"ipa_rt_valid_lcl_tbl_size\0".as_ptr()) as *const u8), (453 as i32), (*(bdy)).size, ((avail) as i32), ipt, rlt);
                }
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 464
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __ipa_commit_rt_v3(mut ip: u32) -> i32 {
    let mut desc: [ipa3_desc; 6] = core::mem::zeroed::<[ipa3_desc; 6]>();
    let mut reg_write_cmd: ipahal_imm_cmd_register_write = core::mem::zeroed::<ipahal_imm_cmd_register_write>();
    let mut mem_cmd: ipahal_imm_cmd_dma_shared_mem = core::mem::zeroed::<ipahal_imm_cmd_dma_shared_mem>();
    let mut cmd_pyld: [*mut ipahal_imm_cmd_pyld; 6] = core::mem::zeroed::<[*mut ipahal_imm_cmd_pyld; 6]>();
    let mut num_cmd: i32 = 0 as i32;
    let mut alloc_params: ipahal_fltrt_alloc_imgs_params = core::mem::zeroed::<ipahal_fltrt_alloc_imgs_params>();
    let mut num_modem_rt_index: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut lcl_hash_hdr: u32 = 0 as u32;
    let mut lcl_nhash_hdr: u32 = 0 as u32;
    let mut lcl_hash_bdy: u32 = 0 as u32;
    let mut lcl_nhash_bdy: u32 = 0 as u32;
    let mut lcl_hash: bool = false;
    let mut lcl_nhash: bool = false;
    let mut valmask: ipahal_reg_valmask = core::mem::zeroed::<ipahal_reg_valmask>();
    let mut i: i32 = 0 as i32;
    let mut set: *mut ipa3_rt_tbl_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_tbl_set);
    let mut tbl: *mut ipa3_rt_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_tbl);
    let mut tbl_hdr_width: u32 = 0 as u32;
    let mut reg_write_coal_close: ipahal_imm_cmd_register_write = core::mem::zeroed::<ipahal_imm_cmd_register_write>();
    let mut offset: u32 = 0 as u32;
    let mut flush_cache: ipahal_reg_fltrt_cache_flush = core::mem::zeroed::<ipahal_reg_fltrt_cache_flush>();
    let mut flush_hash: ipahal_reg_fltrt_hash_flush = core::mem::zeroed::<ipahal_reg_fltrt_hash_flush>();
    '__lbl_no_rt_tbls: {
        '__lbl_fail_size_valid: {
            '__lbl_fail_imm_cmd_construct: {
                reg_write_cmd = { let mut __init: ipahal_imm_cmd_register_write = core::mem::zeroed();
__init.offset = (0 as u32);
__init };
                mem_cmd = { let mut __init: ipahal_imm_cmd_dma_shared_mem = core::mem::zeroed();
__init.system_addr = (0 as u64);
__init };
                num_cmd = (0 as i32);
                rc = (0 as i32);
                tbl_hdr_width = ipahal_get_hw_tbl_hdr_width();
                memset((((((&raw mut (desc))) as *mut ipa3_desc)) as *mut core::ffi::c_void), (0 as i32), (624u64));
                memset((((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)) as *mut core::ffi::c_void), (0 as i32), (48u64));
                memset((((((&raw mut (alloc_params))) as *mut ipahal_fltrt_alloc_imgs_params)) as *mut core::ffi::c_void), (0 as i32), (120u64));
                (alloc_params).ipt = ip;
                if ((ip) == ((0 as u32))) {
                    num_modem_rt_index = (((((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v4_modem_rt_index_hi).wrapping_sub((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v4_modem_rt_index_lo))).wrapping_add((((1 as i32)) as u32)));
                    lcl_hash_hdr = (((((((*(ipa3_ctx)).smem_restricted_bytes) as u32)).wrapping_add((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v4_rt_hash_ofst))).wrapping_add(((num_modem_rt_index).wrapping_mul(tbl_hdr_width))));
                    lcl_nhash_hdr = (((((((*(ipa3_ctx)).smem_restricted_bytes) as u32)).wrapping_add((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v4_rt_nhash_ofst))).wrapping_add(((num_modem_rt_index).wrapping_mul(tbl_hdr_width))));
                    lcl_hash_bdy = (((((*(ipa3_ctx)).smem_restricted_bytes) as u32)).wrapping_add((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).apps_v4_rt_hash_ofst));
                    lcl_nhash_bdy = (((((*(ipa3_ctx)).smem_restricted_bytes) as u32)).wrapping_add((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).apps_v4_rt_nhash_ofst));
                    lcl_hash = (*((((&raw mut (*(ipa3_ctx)).rt_tbl_hash_lcl)) as *mut bool)).wrapping_offset(((0 as i32)) as isize));
                    lcl_nhash = (*((((&raw mut (*(ipa3_ctx)).rt_tbl_nhash_lcl)) as *mut bool)).wrapping_offset(((0 as i32)) as isize));
                    (alloc_params).tbls_num = (((((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v4_apps_rt_index_hi).wrapping_sub((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v4_apps_rt_index_lo))).wrapping_add((((1 as i32)) as u32)));
                } else {
                    num_modem_rt_index = (((((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v6_modem_rt_index_hi).wrapping_sub((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v6_modem_rt_index_lo))).wrapping_add((((1 as i32)) as u32)));
                    lcl_hash_hdr = (((((((*(ipa3_ctx)).smem_restricted_bytes) as u32)).wrapping_add((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v6_rt_hash_ofst))).wrapping_add(((num_modem_rt_index).wrapping_mul(tbl_hdr_width))));
                    lcl_nhash_hdr = (((((((*(ipa3_ctx)).smem_restricted_bytes) as u32)).wrapping_add((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v6_rt_nhash_ofst))).wrapping_add(((num_modem_rt_index).wrapping_mul(tbl_hdr_width))));
                    lcl_hash_bdy = (((((*(ipa3_ctx)).smem_restricted_bytes) as u32)).wrapping_add((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).apps_v6_rt_hash_ofst));
                    lcl_nhash_bdy = (((((*(ipa3_ctx)).smem_restricted_bytes) as u32)).wrapping_add((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).apps_v6_rt_nhash_ofst));
                    lcl_hash = (*((((&raw mut (*(ipa3_ctx)).rt_tbl_hash_lcl)) as *mut bool)).wrapping_offset(((1 as i32)) as isize));
                    lcl_nhash = (*((((&raw mut (*(ipa3_ctx)).rt_tbl_nhash_lcl)) as *mut bool)).wrapping_offset(((1 as i32)) as isize));
                    (alloc_params).tbls_num = (((((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v6_apps_rt_index_hi).wrapping_sub((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v6_apps_rt_index_lo))).wrapping_add((((1 as i32)) as u32)));
                }
                if (!(((*((((&raw mut (*(ipa3_ctx)).rt_idx_bitmap)) as *mut u64)).wrapping_offset((ip) as isize))) != 0)) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d no rt tbls present\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_rt_v3\0".as_ptr()) as *const u8), (530 as i32)) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d no rt tbls present\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_rt_v3\0".as_ptr()) as *const u8), (530 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d no rt tbls present\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_rt_v3\0".as_ptr()) as *const u8), (530 as i32));
                                }
                            }
                        }
                    }
                    rc = ((1 as i32)).wrapping_neg();
                    break '__lbl_no_rt_tbls;
                }
                set = (((((((&raw mut (*(ipa3_ctx)).rt_tbl_set)) as *mut ipa3_rt_tbl_set)).wrapping_offset((ip) as isize))) as *mut ipa3_rt_tbl_set);
                {
                    tbl = { {
}
((((((((*((((&raw mut (*(set)).head_rt_tbl_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_rt_tbl) };
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut ipa3_rt_tbl = { {
}
(((((((((*(tbl)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_rt_tbl) }; tbl = __v; __v }; }
                        if !((!((list_is_head((((((&raw mut (*(tbl)).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*(set)).head_rt_tbl_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                        if (ipa_prep_rt_tbl_for_cmt(ip, tbl)) != 0 {
                            rc = ((1 as i32)).wrapping_neg();
                            break '__lbl_no_rt_tbls;
                        }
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
                if (ipa_generate_rt_hw_tbl_img(ip, (((&raw mut (alloc_params))) as *mut ipahal_fltrt_alloc_imgs_params))) != 0 {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d fail to generate RT HW TBL images. IP %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_rt_v3\0".as_ptr()) as *const u8), (558 as i32), ip) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to generate RT HW TBL images. IP %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_rt_v3\0".as_ptr()) as *const u8), (558 as i32), ip);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to generate RT HW TBL images. IP %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_rt_v3\0".as_ptr()) as *const u8), (558 as i32), ip);
                                }
                            }
                        }
                    }
                    rc = ((14 as i32)).wrapping_neg();
                    break '__lbl_no_rt_tbls;
                }
                if (!(ipa_rt_valid_lcl_tbl_size(ip, (0 as u32), (((&raw mut (alloc_params).hash_bdy)) as *mut ipa_mem_buffer)))) {
                    rc = ((14 as i32)).wrapping_neg();
                    break '__lbl_fail_size_valid;
                }
                if (!(ipa_rt_valid_lcl_tbl_size(ip, (((1 as i32)) as u32), (((&raw mut (alloc_params).nhash_bdy)) as *mut ipa_mem_buffer)))) {
                    rc = ((14 as i32)).wrapping_neg();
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
                    (*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize)) = ipahal_construct_imm_cmd((((7 as i32)) as u32), (((((&raw mut (reg_write_coal_close))) as *mut ipahal_imm_cmd_register_write)) as *const core::ffi::c_void), ((0 as i32)) != 0);
                    if (!(!((*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize))).is_null())) {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d failed to construct coal close IC\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_rt_v3\0".as_ptr()) as *const u8), (596 as i32)) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to construct coal close IC\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_rt_v3\0".as_ptr()) as *const u8), (596 as i32));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to construct coal close IC\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_rt_v3\0".as_ptr()) as *const u8), (596 as i32));
                                    }
                                }
                            }
                        }
                        break '__lbl_fail_size_valid;
                    }
                    ipa3_init_imm_cmd_desc((((((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))) as *mut ipa3_desc), (*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize)));
                    { let __old = num_cmd; let __nv = (__old).wrapping_add(1); num_cmd = __nv; __nv };
                }
                if (!((*(ipa3_ctx)).ipa_fltrt_not_hashable)) {
                    if (((*(ipa3_ctx)).ipa_hw_type) >= ((((21 as i32)) as u32))) {
                        memset((((((&raw mut (flush_cache))) as *mut ipahal_reg_fltrt_cache_flush)) as *mut core::ffi::c_void), (0 as i32), (2u64));
                        (flush_cache).rt = ((1 as i32)) != 0;
                        ipahal_get_fltrt_cache_flush_valmask((((&raw mut (flush_cache))) as *mut ipahal_reg_fltrt_cache_flush), (((&raw mut (valmask))) as *mut ipahal_reg_valmask));
                        (reg_write_cmd).offset = ipahal_get_reg_ofst((((140 as i32)) as u32));
                    } else {
                        memset((((((&raw mut (flush_hash))) as *mut ipahal_reg_fltrt_hash_flush)) as *mut core::ffi::c_void), (0 as i32), (4u64));
                        if ((ip) == ((0 as u32))) {
                            (flush_hash).v4_rt = ((1 as i32)) != 0;
                        } else {
                            (flush_hash).v6_rt = ((1 as i32)) != 0;
                        }
                        ipahal_get_fltrt_hash_flush_valmask((((&raw mut (flush_hash))) as *mut ipahal_reg_fltrt_hash_flush), (((&raw mut (valmask))) as *mut ipahal_reg_valmask));
                        (reg_write_cmd).offset = ipahal_get_reg_ofst((((67 as i32)) as u32));
                    }
                    (reg_write_cmd).skip_pipeline_clear = ((0 as i32)) != 0;
                    (reg_write_cmd).pipeline_clear_options = (0 as u32);
                    (reg_write_cmd).value = (valmask).val;
                    (reg_write_cmd).value_mask = (valmask).mask;
                    (*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize)) = ipahal_construct_imm_cmd((((7 as i32)) as u32), (((((&raw mut (reg_write_cmd))) as *mut ipahal_imm_cmd_register_write)) as *const core::ffi::c_void), ((0 as i32)) != 0);
                    if (!(!((*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize))).is_null())) {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d fail construct register_write imm cmd. IP %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_rt_v3\0".as_ptr()) as *const u8), (640 as i32), ip) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail construct register_write imm cmd. IP %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_rt_v3\0".as_ptr()) as *const u8), (640 as i32), ip);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail construct register_write imm cmd. IP %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_rt_v3\0".as_ptr()) as *const u8), (640 as i32), ip);
                                    }
                                }
                            }
                        }
                        break '__lbl_fail_imm_cmd_construct;
                    }
                    ipa3_init_imm_cmd_desc((((((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))) as *mut ipa3_desc), (*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize)));
                    { let __old = num_cmd; let __nv = (__old).wrapping_add(1); num_cmd = __nv; __old };
                }
                (mem_cmd).is_read = ((0 as i32)) != 0;
                (mem_cmd).skip_pipeline_clear = ((0 as i32)) != 0;
                (mem_cmd).pipeline_clear_options = (0 as u32);
                (mem_cmd).size = ((alloc_params).nhash_hdr).size;
                (mem_cmd).system_addr = ((alloc_params).nhash_hdr).phys_base;
                (mem_cmd).local_addr = lcl_nhash_hdr;
                (*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize)) = ipahal_construct_imm_cmd((((11 as i32)) as u32), (((((&raw mut (mem_cmd))) as *mut ipahal_imm_cmd_dma_shared_mem)) as *const core::ffi::c_void), ((0 as i32)) != 0);
                if (!(!((*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize))).is_null())) {
                    {
                        { {
}
_printk(((b"\x013ipa %s:%d fail construct dma_shared_mem imm cmd. IP %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_rt_v3\0".as_ptr()) as *const u8), (656 as i32), ip) };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail construct dma_shared_mem imm cmd. IP %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_rt_v3\0".as_ptr()) as *const u8), (656 as i32), ip);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail construct dma_shared_mem imm cmd. IP %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_rt_v3\0".as_ptr()) as *const u8), (656 as i32), ip);
                                }
                            }
                        }
                    }
                    break '__lbl_fail_imm_cmd_construct;
                }
                ipa3_init_imm_cmd_desc((((((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))) as *mut ipa3_desc), (*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize)));
                { let __old = num_cmd; let __nv = (__old).wrapping_add(1); num_cmd = __nv; __old };
                if (!((*(ipa3_ctx)).ipa_fltrt_not_hashable)) {
                    (mem_cmd).is_read = ((0 as i32)) != 0;
                    (mem_cmd).skip_pipeline_clear = ((0 as i32)) != 0;
                    (mem_cmd).pipeline_clear_options = (0 as u32);
                    (mem_cmd).size = ((alloc_params).hash_hdr).size;
                    (mem_cmd).system_addr = ((alloc_params).hash_hdr).phys_base;
                    (mem_cmd).local_addr = lcl_hash_hdr;
                    (*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize)) = ipahal_construct_imm_cmd((((11 as i32)) as u32), (((((&raw mut (mem_cmd))) as *mut ipahal_imm_cmd_dma_shared_mem)) as *const core::ffi::c_void), ((0 as i32)) != 0);
                    if (!(!((*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize))).is_null())) {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d fail construct dma_shared_mem imm cmd. IP %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_rt_v3\0".as_ptr()) as *const u8), (677 as i32), ip) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail construct dma_shared_mem imm cmd. IP %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_rt_v3\0".as_ptr()) as *const u8), (677 as i32), ip);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail construct dma_shared_mem imm cmd. IP %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_rt_v3\0".as_ptr()) as *const u8), (677 as i32), ip);
                                    }
                                }
                            }
                        }
                        break '__lbl_fail_imm_cmd_construct;
                    }
                    ipa3_init_imm_cmd_desc((((((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))) as *mut ipa3_desc), (*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize)));
                    { let __old = num_cmd; let __nv = (__old).wrapping_add(1); num_cmd = __nv; __old };
                }
                if lcl_nhash {
                    if ((num_cmd) >= ((6 as i32))) {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d number of commands is out of range: IP = %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_rt_v3\0".as_ptr()) as *const u8), (687 as i32), ip) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d number of commands is out of range: IP = %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_rt_v3\0".as_ptr()) as *const u8), (687 as i32), ip);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d number of commands is out of range: IP = %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_rt_v3\0".as_ptr()) as *const u8), (687 as i32), ip);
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
                    (*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize)) = ipahal_construct_imm_cmd((((11 as i32)) as u32), (((((&raw mut (mem_cmd))) as *mut ipahal_imm_cmd_dma_shared_mem)) as *const core::ffi::c_void), ((0 as i32)) != 0);
                    if (!(!((*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize))).is_null())) {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d fail construct dma_shared_mem cmd. IP %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_rt_v3\0".as_ptr()) as *const u8), (702 as i32), ip) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail construct dma_shared_mem cmd. IP %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_rt_v3\0".as_ptr()) as *const u8), (702 as i32), ip);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail construct dma_shared_mem cmd. IP %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_rt_v3\0".as_ptr()) as *const u8), (702 as i32), ip);
                                    }
                                }
                            }
                        }
                        break '__lbl_fail_imm_cmd_construct;
                    }
                    ipa3_init_imm_cmd_desc((((((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))) as *mut ipa3_desc), (*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize)));
                    { let __old = num_cmd; let __nv = (__old).wrapping_add(1); num_cmd = __nv; __old };
                }
                if lcl_hash {
                    if ((num_cmd) >= ((6 as i32))) {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d number of commands is out of range: IP = %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_rt_v3\0".as_ptr()) as *const u8), (711 as i32), ip) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d number of commands is out of range: IP = %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_rt_v3\0".as_ptr()) as *const u8), (711 as i32), ip);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d number of commands is out of range: IP = %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_rt_v3\0".as_ptr()) as *const u8), (711 as i32), ip);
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
                    (*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize)) = ipahal_construct_imm_cmd((((11 as i32)) as u32), (((((&raw mut (mem_cmd))) as *mut ipahal_imm_cmd_dma_shared_mem)) as *const core::ffi::c_void), ((0 as i32)) != 0);
                    if (!(!((*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize))).is_null())) {
                        {
                            { {
}
_printk(((b"\x013ipa %s:%d fail construct dma_shared_mem cmd. IP %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_rt_v3\0".as_ptr()) as *const u8), (726 as i32), ip) };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail construct dma_shared_mem cmd. IP %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_rt_v3\0".as_ptr()) as *const u8), (726 as i32), ip);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail construct dma_shared_mem cmd. IP %d\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_rt_v3\0".as_ptr()) as *const u8), (726 as i32), ip);
                                    }
                                }
                            }
                        }
                        break '__lbl_fail_imm_cmd_construct;
                    }
                    ipa3_init_imm_cmd_desc((((((((&raw mut (desc))) as *mut ipa3_desc)).wrapping_offset((num_cmd) as isize))) as *mut ipa3_desc), (*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((num_cmd) as isize)));
                    { let __old = num_cmd; let __nv = (__old).wrapping_add(1); num_cmd = __nv; __old };
                }
                if (ipa3_send_cmd(((num_cmd) as u16), (((&raw mut (desc))) as *mut ipa3_desc))) != 0 {
                    {
                        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__ipa_commit_rt_v3\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d fail to send immediate command\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_rt_v3\0".as_ptr()) as *const u8), (734 as i32)) };
}
 };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to send immediate command\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_rt_v3\0".as_ptr()) as *const u8), (734 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to send immediate command\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_rt_v3\0".as_ptr()) as *const u8), (734 as i32));
                                }
                            }
                        }
                    }
                    rc = ((14 as i32)).wrapping_neg();
                    break '__lbl_fail_imm_cmd_construct;
                }
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Hashable HEAD\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_rt_v3\0".as_ptr()) as *const u8), (739 as i32));
                        }
                    }
                }
                {
                    (0 as i32);
                    if !(ipa3_ctx).is_null() {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Non-Hashable HEAD\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_rt_v3\0".as_ptr()) as *const u8), (743 as i32));
                        }
                    }
                }
                if (((alloc_params).hash_bdy).size) != 0 {
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Hashable BODY\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_rt_v3\0".as_ptr()) as *const u8), (748 as i32));
                            }
                        }
                    }
                }
                if (((alloc_params).nhash_bdy).size) != 0 {
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Non-Hashable BODY\n\0".as_ptr()) as *const u8), ((b"__ipa_commit_rt_v3\0".as_ptr()) as *const u8), (755 as i32));
                            }
                        }
                    }
                }
                __ipa_reap_sys_rt_tbls(ip);
            } // label: fail_imm_cmd_construct
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < (num_cmd))) { break '__kf_loop_2; }
                    ipahal_destroy_imm_cmd((*((((&raw mut (cmd_pyld))) as *mut *mut ipahal_imm_cmd_pyld)).wrapping_offset((i) as isize)));
                }
            }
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
    } // label: no_rt_tbls
    return rc;
    0 as i32
}

// source line 788
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __ipa3_find_rt_tbl(mut ip: u32, mut name: *const u8) -> *mut ipa3_rt_tbl {
    let mut entry: *mut ipa3_rt_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_tbl);
    let mut set: *mut ipa3_rt_tbl_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_tbl_set);
    if ((strnlen(name, (((32 as i32)) as u64))) == ((((32 as i32)) as u64))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__ipa3_find_rt_tbl\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Name too long: %s\n\0".as_ptr()) as *const u8), ((b"__ipa3_find_rt_tbl\0".as_ptr()) as *const u8), (794 as i32), name) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Name too long: %s\n\0".as_ptr()) as *const u8), ((b"__ipa3_find_rt_tbl\0".as_ptr()) as *const u8), (794 as i32), name);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Name too long: %s\n\0".as_ptr()) as *const u8), ((b"__ipa3_find_rt_tbl\0".as_ptr()) as *const u8), (794 as i32), name);
                    }
                }
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_tbl);
    }
    set = (((((((&raw mut (*(ipa3_ctx)).rt_tbl_set)) as *mut ipa3_rt_tbl_set)).wrapping_offset((ip) as isize))) as *mut ipa3_rt_tbl_set);
    {
        entry = { {
}
((((((((*((((&raw mut (*(set)).head_rt_tbl_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_rt_tbl) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut ipa3_rt_tbl = { {
}
(((((((((*(entry)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_rt_tbl) }; entry = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*(set)).head_rt_tbl_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((!(ipa3_check_idr_if_freed(((entry) as *mut core::ffi::c_void))))) && ((!((strcmp(name, (((((&raw mut (*(entry)).name)) as *mut u8)) as *const u8))) != 0)))) {
                return entry;
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_tbl);
}

// source line 816
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_query_rt_index(mut r#in: *mut ipa_ioc_get_rt_tbl_indx) -> i32 {
    let mut entry: *mut ipa3_rt_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_tbl);
    if (((*(r#in)).ip) >= ((((2 as i32)) as u32))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_query_rt_index\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d bad param\n\0".as_ptr()) as *const u8), ((b"ipa3_query_rt_index\0".as_ptr()) as *const u8), (821 as i32)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad param\n\0".as_ptr()) as *const u8), ((b"ipa3_query_rt_index\0".as_ptr()) as *const u8), (821 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad param\n\0".as_ptr()) as *const u8), ((b"ipa3_query_rt_index\0".as_ptr()) as *const u8), (821 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    (*((((&raw mut (*(r#in)).name)) as *mut u8)).wrapping_offset(((31 as i32)) as isize)) = (0 as u8);
    entry = __ipa3_find_rt_tbl((*(r#in)).ip, (((((&raw mut (*(r#in)).name)) as *mut u8)) as *const u8));
    if (!(!(entry).is_null())) {
        mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
        return ((14 as i32)).wrapping_neg();
    }
    (*(r#in)).idx = (*(entry)).idx;
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    return (0 as i32);
}

// source line 838
unsafe extern "C" fn __ipa_add_rt_tbl(mut ip: u32, mut name: *const u8) -> *mut ipa3_rt_tbl {
    let mut entry: *mut ipa3_rt_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_tbl);
    let mut set: *mut ipa3_rt_tbl_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_tbl_set);
    let mut i: i32 = 0 as i32;
    let mut id: i32 = 0 as i32;
    let mut max_tbl_indx: i32 = 0 as i32;
    let mut __UNIQUE_ID_x__921: u32 = 0 as u32;
    let mut __UNIQUE_ID_y__922: u32 = 0 as u32;
    let mut __UNIQUE_ID_x__924: u32 = 0 as u32;
    let mut __UNIQUE_ID_y__925: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_error: {
        '__lbl_fail_rt_idx_alloc: {
            '__lbl_ipa_insert_failed: {
                if ((name) == ((core::ptr::null_mut::<core::ffi::c_void>() as *const u8))) {
                    {
                        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__ipa_add_rt_tbl\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d no tbl name\n\0".as_ptr()) as *const u8), ((b"__ipa_add_rt_tbl\0".as_ptr()) as *const u8), (848 as i32)) };
}
 };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d no tbl name\n\0".as_ptr()) as *const u8), ((b"__ipa_add_rt_tbl\0".as_ptr()) as *const u8), (848 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d no tbl name\n\0".as_ptr()) as *const u8), ((b"__ipa_add_rt_tbl\0".as_ptr()) as *const u8), (848 as i32));
                                }
                            }
                        }
                    }
                    break '__lbl_error;
                }
                if ((ip) == ((0 as u32))) {
                    max_tbl_indx = (({ let mut __UNIQUE_ID_x__921: u32 = (*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v4_modem_rt_index_hi;
let mut __UNIQUE_ID_y__922: u32 = (*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v4_apps_rt_index_hi;
{
    {
    }
}
(if ((__UNIQUE_ID_x__921) > (__UNIQUE_ID_y__922)) { __UNIQUE_ID_x__921 } else { __UNIQUE_ID_y__922 }) }) as i32);
                } else {
                    if ((ip) == ((((1 as i32)) as u32))) {
                        max_tbl_indx = (({ let mut __UNIQUE_ID_x__924: u32 = (*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v6_modem_rt_index_hi;
let mut __UNIQUE_ID_y__925: u32 = (*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v6_apps_rt_index_hi;
{
    {
    }
}
(if ((__UNIQUE_ID_x__924) > (__UNIQUE_ID_y__925)) { __UNIQUE_ID_x__924 } else { __UNIQUE_ID_y__925 }) }) as i32);
                    } else {
                        {
                            { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"__ipa_add_rt_tbl\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d bad ip family type\n\0".as_ptr()) as *const u8), ((b"__ipa_add_rt_tbl\0".as_ptr()) as *const u8), (861 as i32)) };
}
 };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad ip family type\n\0".as_ptr()) as *const u8), ((b"__ipa_add_rt_tbl\0".as_ptr()) as *const u8), (861 as i32));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad ip family type\n\0".as_ptr()) as *const u8), ((b"__ipa_add_rt_tbl\0".as_ptr()) as *const u8), (861 as i32));
                                    }
                                }
                            }
                        }
                        break '__lbl_error;
                    }
                }
                set = (((((((&raw mut (*(ipa3_ctx)).rt_tbl_set)) as *mut ipa3_rt_tbl_set)).wrapping_offset((ip) as isize))) as *mut ipa3_rt_tbl_set);
                entry = __ipa3_find_rt_tbl(ip, name);
                if (!(!(entry).is_null())) {
                    entry = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = kmem_cache_alloc_noprof((*(ipa3_ctx)).rt_tbl_cache, (3520 as u32));
    {
    }
} else {
    _res = kmem_cache_alloc_noprof((*(ipa3_ctx)).rt_tbl_cache, (3520 as u32));
}
_res } }) as *mut ipa3_rt_tbl);
                    if (!(!(entry).is_null())) {
                        break '__lbl_error;
                    }
                    {
                        i = (0 as i32);
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < ((32 as i32)))) { break '__kf_loop_1; }
                            if (!((((generic_test_bit(((i) as u64), (((((((((&raw mut (*(ipa3_ctx)).rt_idx_bitmap)) as *mut u64)).wrapping_offset((ip) as isize))) as *mut u64)) as *const u64))) as i32)) != 0)) {
                                (*(entry)).idx = ((i) as u32);
                                set_bit(((i) as i64), (((((((((&raw mut (*(ipa3_ctx)).rt_idx_bitmap)) as *mut u64)).wrapping_offset((ip) as isize))) as *mut u64)) as *mut u64));
                                break '__kf_loop_1;
                            }
                        }
                    }
                    if ((i) == ((32 as i32))) {
                        {
                            { static mut _rs__2: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"__ipa_add_rt_tbl\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d not free RT tbl indices left\n\0".as_ptr()) as *const u8), ((b"__ipa_add_rt_tbl\0".as_ptr()) as *const u8), (882 as i32)) };
}
 };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d not free RT tbl indices left\n\0".as_ptr()) as *const u8), ((b"__ipa_add_rt_tbl\0".as_ptr()) as *const u8), (882 as i32));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d not free RT tbl indices left\n\0".as_ptr()) as *const u8), ((b"__ipa_add_rt_tbl\0".as_ptr()) as *const u8), (882 as i32));
                                    }
                                }
                            }
                        }
                        break '__lbl_fail_rt_idx_alloc;
                    }
                    if ((i) > (max_tbl_indx)) {
                        {
                            { static mut _rs__3: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__3))) as *mut ratelimit_state), ((b"__ipa_add_rt_tbl\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d rt tbl index is above max\n\0".as_ptr()) as *const u8), ((b"__ipa_add_rt_tbl\0".as_ptr()) as *const u8), (886 as i32)) };
}
 };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rt tbl index is above max\n\0".as_ptr()) as *const u8), ((b"__ipa_add_rt_tbl\0".as_ptr()) as *const u8), (886 as i32));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rt tbl index is above max\n\0".as_ptr()) as *const u8), ((b"__ipa_add_rt_tbl\0".as_ptr()) as *const u8), (886 as i32));
                                    }
                                }
                            }
                        }
                        break '__lbl_fail_rt_idx_alloc;
                    }
                    INIT_LIST_HEAD((((&raw mut (*(entry)).head_rt_rule_list)) as *mut list_head));
                    INIT_LIST_HEAD((((&raw mut (*(entry)).link)) as *mut list_head));
                    sized_strscpy((((&raw mut (*(entry)).name)) as *mut u8), name, (((32 as i32)) as u64));
                    (*(entry)).set = set;
                    (*(entry)).cookie = (((1468208645 as i32)) as u32);
                    (*((((&raw mut (*(entry)).in_sys)) as *mut bool)).wrapping_offset(((0 as i32)) as isize)) = (!((*((((&raw mut (*(ipa3_ctx)).rt_tbl_hash_lcl)) as *mut bool)).wrapping_offset((ip) as isize))));
                    (*((((&raw mut (*(entry)).in_sys)) as *mut bool)).wrapping_offset(((1 as i32)) as isize)) = (!((*((((&raw mut (*(ipa3_ctx)).rt_tbl_nhash_lcl)) as *mut bool)).wrapping_offset((ip) as isize))));
                    { let __lp = ((&raw mut (*(set)).tbl_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    (*(entry)).rule_ids = (((&raw mut (*(set)).rule_ids)) as *mut idr);
                    list_add((((&raw mut (*(entry)).link)) as *mut list_head), (((&raw mut (*(set)).head_rt_tbl_list)) as *mut list_head));
                    {
                        (0 as i32);
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d add rt tbl idx=%d tbl_cnt=%d ip=%d\n\0".as_ptr()) as *const u8), ((b"__ipa_add_rt_tbl\0".as_ptr()) as *const u8), (902 as i32), (*(entry)).idx, (*(set)).tbl_cnt, ip);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d add rt tbl idx=%d tbl_cnt=%d ip=%d\n\0".as_ptr()) as *const u8), ((b"__ipa_add_rt_tbl\0".as_ptr()) as *const u8), (902 as i32), (*(entry)).idx, (*(set)).tbl_cnt, ip);
                                }
                            }
                        }
                    }
                    id = ipa3_id_alloc(((entry) as *mut core::ffi::c_void));
                    if ((id) < ((0 as i32))) {
                        {
                            { static mut _rs__4: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__4))) as *mut ratelimit_state), ((b"__ipa_add_rt_tbl\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d failed to add to tree\n\0".as_ptr()) as *const u8), ((b"__ipa_add_rt_tbl\0".as_ptr()) as *const u8), (906 as i32)) };
}
 };
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to add to tree\n\0".as_ptr()) as *const u8), ((b"__ipa_add_rt_tbl\0".as_ptr()) as *const u8), (906 as i32));
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to add to tree\n\0".as_ptr()) as *const u8), ((b"__ipa_add_rt_tbl\0".as_ptr()) as *const u8), (906 as i32));
                                    }
                                }
                            }
                        }
                        (0 as i32);
                        break '__lbl_ipa_insert_failed;
                    }
                    (*(entry)).id = id;
                }
                return entry;
            } // label: ipa_insert_failed
            { let __lp = ((&raw mut (*(set)).tbl_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            list_del((((&raw mut (*(entry)).link)) as *mut list_head));
            idr_destroy((*(entry)).rule_ids);
        } // label: fail_rt_idx_alloc
        (*(entry)).cookie = (0 as u32);
        kmem_cache_free((*(ipa3_ctx)).rt_tbl_cache, ((entry) as *mut core::ffi::c_void));
    } // label: error
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_tbl);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_tbl)
}

// source line 925
unsafe extern "C" fn __ipa_del_rt_tbl(mut entry: *mut ipa3_rt_tbl) -> i32 {
    let mut ip: u32 = (((2 as i32)) as u32);
    let mut id: u32 = 0 as u32;
    let mut rset: *mut ipa3_rt_tbl_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_tbl_set);
    if ((((entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_tbl)))) || ((((*(entry)).cookie) != ((((1468208645 as i32)) as u32))))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__ipa_del_rt_tbl\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d bad params\n\0".as_ptr()) as *const u8), ((b"__ipa_del_rt_tbl\0".as_ptr()) as *const u8), (932 as i32)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad params\n\0".as_ptr()) as *const u8), ((b"__ipa_del_rt_tbl\0".as_ptr()) as *const u8), (932 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad params\n\0".as_ptr()) as *const u8), ((b"__ipa_del_rt_tbl\0".as_ptr()) as *const u8), (932 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    id = (((*(entry)).id) as u32);
    if ((ipa3_id_find(id)) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__ipa_del_rt_tbl\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d lookup failed\n\0".as_ptr()) as *const u8), ((b"__ipa_del_rt_tbl\0".as_ptr()) as *const u8), (937 as i32)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d lookup failed\n\0".as_ptr()) as *const u8), ((b"__ipa_del_rt_tbl\0".as_ptr()) as *const u8), (937 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d lookup failed\n\0".as_ptr()) as *const u8), ((b"__ipa_del_rt_tbl\0".as_ptr()) as *const u8), (937 as i32));
                    }
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    if (((*(entry)).set) == ((((((((&raw mut (*(ipa3_ctx)).rt_tbl_set)) as *mut ipa3_rt_tbl_set)).wrapping_offset(((0 as i32)) as isize))) as *mut ipa3_rt_tbl_set))) {
        ip = (0 as u32);
    } else {
        if (((*(entry)).set) == ((((((((&raw mut (*(ipa3_ctx)).rt_tbl_set)) as *mut ipa3_rt_tbl_set)).wrapping_offset(((1 as i32)) as isize))) as *mut ipa3_rt_tbl_set))) {
            ip = (((1 as i32)) as u32);
        } else {
            (0 as i32);
            return ((1 as i32)).wrapping_neg();
        }
    }
    rset = (((((((&raw mut (*(ipa3_ctx)).reap_rt_tbl_set)) as *mut ipa3_rt_tbl_set)).wrapping_offset((ip) as isize))) as *mut ipa3_rt_tbl_set);
    (*(entry)).rule_ids = (core::ptr::null_mut::<core::ffi::c_void>() as *mut idr);
    if ((((((*((((&raw mut (*(entry)).in_sys)) as *mut bool)).wrapping_offset(((0 as i32)) as isize))) as i32)) != 0) || (((((*((((&raw mut (*(entry)).in_sys)) as *mut bool)).wrapping_offset(((1 as i32)) as isize))) as i32)) != 0)) {
        list_move((((&raw mut (*(entry)).link)) as *mut list_head), (((&raw mut (*(rset)).head_rt_tbl_list)) as *mut list_head));
        clear_bit((((*(entry)).idx) as i64), (((((((((&raw mut (*(ipa3_ctx)).rt_idx_bitmap)) as *mut u64)).wrapping_offset((ip) as isize))) as *mut u64)) as *mut u64));
        { let __lp = ((&raw mut (*((*(entry)).set)).tbl_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d del sys rt tbl_idx=%d tbl_cnt=%d ip=%d\n\0".as_ptr()) as *const u8), ((b"__ipa_del_rt_tbl\0".as_ptr()) as *const u8), (959 as i32), (*(entry)).idx, (*((*(entry)).set)).tbl_cnt, ip);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d del sys rt tbl_idx=%d tbl_cnt=%d ip=%d\n\0".as_ptr()) as *const u8), ((b"__ipa_del_rt_tbl\0".as_ptr()) as *const u8), (959 as i32), (*(entry)).idx, (*((*(entry)).set)).tbl_cnt, ip);
                    }
                }
            }
        }
    } else {
        list_del((((&raw mut (*(entry)).link)) as *mut list_head));
        clear_bit((((*(entry)).idx) as i64), (((((((((&raw mut (*(ipa3_ctx)).rt_idx_bitmap)) as *mut u64)).wrapping_offset((ip) as isize))) as *mut u64)) as *mut u64));
        { let __lp = ((&raw mut (*((*(entry)).set)).tbl_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d del rt tbl_idx=%d tbl_cnt=%d ip=%d\n\0".as_ptr()) as *const u8), ((b"__ipa_del_rt_tbl\0".as_ptr()) as *const u8), (965 as i32), (*(entry)).idx, (*((*(entry)).set)).tbl_cnt, ip);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d del rt tbl_idx=%d tbl_cnt=%d ip=%d\n\0".as_ptr()) as *const u8), ((b"__ipa_del_rt_tbl\0".as_ptr()) as *const u8), (965 as i32), (*(entry)).idx, (*((*(entry)).set)).tbl_cnt, ip);
                    }
                }
            }
        }
        kmem_cache_free((*(ipa3_ctx)).rt_tbl_cache, ((entry) as *mut core::ffi::c_void));
    }
    ipa3_id_remove(id);
    return (0 as i32);
}

// source line 974
unsafe extern "C" fn __ipa_rt_validate_rule_id(mut rule_id: u16) -> i32 {
    if (!((rule_id) != 0)) {
        return (0 as i32);
    }
    if ((((((rule_id) as u32)) < (ipahal_get_rule_id_hi_bit()))) || (((((rule_id) as u32)) >= (((((ipahal_get_rule_id_hi_bit()) << (((1 as i32)) as u32))).wrapping_sub((((1 as i32)) as u32))))))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__ipa_rt_validate_rule_id\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Invalid rule_id provided 0x%x\n\0".as_ptr()) as *const u8), ((b"__ipa_rt_validate_rule_id\0".as_ptr()) as *const u8), (982 as i32), ((rule_id) as i32)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Invalid rule_id provided 0x%x\n\0".as_ptr()) as *const u8), ((b"__ipa_rt_validate_rule_id\0".as_ptr()) as *const u8), (982 as i32), ((rule_id) as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Invalid rule_id provided 0x%x\n\0".as_ptr()) as *const u8), ((b"__ipa_rt_validate_rule_id\0".as_ptr()) as *const u8), (982 as i32), ((rule_id) as i32));
                    }
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 988
unsafe extern "C" fn __ipa_rt_validate_hndls(mut rule: *const ipa_rt_rule_i, mut hdr: *mut *mut ipa3_hdr_entry, mut proc_ctx: *mut *mut ipa3_hdr_proc_ctx_entry) -> i32 {
    let mut index: i32 = 0 as i32;
    if ((((*(rule)).hdr_hdl) != 0) && (((*(rule)).hdr_proc_ctx_hdl) != 0)) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__ipa_rt_validate_hndls\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d rule contains both hdr_hdl and hdr_proc_ctx_hdl\n\0".as_ptr()) as *const u8), ((b"__ipa_rt_validate_hndls\0".as_ptr()) as *const u8), (995 as i32)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rule contains both hdr_hdl and hdr_proc_ctx_hdl\n\0".as_ptr()) as *const u8), ((b"__ipa_rt_validate_hndls\0".as_ptr()) as *const u8), (995 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rule contains both hdr_hdl and hdr_proc_ctx_hdl\n\0".as_ptr()) as *const u8), ((b"__ipa_rt_validate_hndls\0".as_ptr()) as *const u8), (995 as i32));
                    }
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    if ((*(rule)).hdr_hdl) != 0 {
        (*(hdr)) = ((ipa3_id_find((*(rule)).hdr_hdl)) as *mut ipa3_hdr_entry);
        if (((((*(hdr))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_entry)))) || ((((*((*(hdr)))).cookie) != ((((1468208647 as i32)) as u32))))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__ipa_rt_validate_hndls\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d rt rule does not point to valid hdr\n\0".as_ptr()) as *const u8), ((b"__ipa_rt_validate_hndls\0".as_ptr()) as *const u8), (1002 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rt rule does not point to valid hdr\n\0".as_ptr()) as *const u8), ((b"__ipa_rt_validate_hndls\0".as_ptr()) as *const u8), (1002 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rt rule does not point to valid hdr\n\0".as_ptr()) as *const u8), ((b"__ipa_rt_validate_hndls\0".as_ptr()) as *const u8), (1002 as i32));
                        }
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
    } else {
        if ((*(rule)).hdr_proc_ctx_hdl) != 0 {
            (*(proc_ctx)) = ((ipa3_id_find((*(rule)).hdr_proc_ctx_hdl)) as *mut ipa3_hdr_proc_ctx_entry);
            if (((((*(proc_ctx))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_proc_ctx_entry)))) || ((((*((*(proc_ctx)))).cookie) != ((((1468208648 as i32)) as u32))))) {
                {
                    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__ipa_rt_validate_hndls\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d rt rule does not point to valid proc ctx\n\0".as_ptr()) as *const u8), ((b"__ipa_rt_validate_hndls\0".as_ptr()) as *const u8), (1010 as i32)) };
}
 };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rt rule does not point to valid proc ctx\n\0".as_ptr()) as *const u8), ((b"__ipa_rt_validate_hndls\0".as_ptr()) as *const u8), (1010 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rt rule does not point to valid proc ctx\n\0".as_ptr()) as *const u8), ((b"__ipa_rt_validate_hndls\0".as_ptr()) as *const u8), (1010 as i32));
                            }
                        }
                    }
                }
                return ((1 as i32)).wrapping_neg();
            }
        }
    }
    if (((((*(ipa3_ctx)).ipa_hw_type) < ((((17 as i32)) as u32)))) && (((((*(rule)).coalesce) as i32)) != 0)) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__ipa_rt_validate_hndls\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d rt rule should not allow coalescing\n\0".as_ptr()) as *const u8), ((b"__ipa_rt_validate_hndls\0".as_ptr()) as *const u8), (1016 as i32)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rt rule should not allow coalescing\n\0".as_ptr()) as *const u8), ((b"__ipa_rt_validate_hndls\0".as_ptr()) as *const u8), (1016 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rt rule should not allow coalescing\n\0".as_ptr()) as *const u8), ((b"__ipa_rt_validate_hndls\0".as_ptr()) as *const u8), (1016 as i32));
                    }
                }
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    if (((*(ipa3_ctx)).ipa_hw_type) >= ((((17 as i32)) as u32))) {
        if ((((((*(rule)).enable_stats) as i32)) != 0) && (((((*(rule)).cnt_idx) as i32)) != 0)) {
            if (!(ipahal_is_rule_cnt_id_valid((*(rule)).cnt_idx))) {
                {
                    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__ipa_rt_validate_hndls\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d invalid cnt_idx %hhu out of range\n\0".as_ptr()) as *const u8), ((b"__ipa_rt_validate_hndls\0".as_ptr()) as *const u8), (1025 as i32), (((*(rule)).cnt_idx) as i32)) };
}
 };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid cnt_idx %hhu out of range\n\0".as_ptr()) as *const u8), ((b"__ipa_rt_validate_hndls\0".as_ptr()) as *const u8), (1025 as i32), (((*(rule)).cnt_idx) as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid cnt_idx %hhu out of range\n\0".as_ptr()) as *const u8), ((b"__ipa_rt_validate_hndls\0".as_ptr()) as *const u8), (1025 as i32), (((*(rule)).cnt_idx) as i32));
                            }
                        }
                    }
                }
                return ((1 as i32)).wrapping_neg();
            }
            index = (((((*(rule)).cnt_idx) as i32)).wrapping_sub((1 as i32)));
            if (!((*((((&raw mut ((*(ipa3_ctx)).flt_rt_counters).used_hw)) as *mut bool)).wrapping_offset((index) as isize)))) {
                {
                    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__ipa_rt_validate_hndls\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d invalid cnt_idx %hhu not alloc by driver\n\0".as_ptr()) as *const u8), ((b"__ipa_rt_validate_hndls\0".as_ptr()) as *const u8), (1032 as i32), (((*(rule)).cnt_idx) as i32)) };
}
 };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid cnt_idx %hhu not alloc by driver\n\0".as_ptr()) as *const u8), ((b"__ipa_rt_validate_hndls\0".as_ptr()) as *const u8), (1032 as i32), (((*(rule)).cnt_idx) as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid cnt_idx %hhu not alloc by driver\n\0".as_ptr()) as *const u8), ((b"__ipa_rt_validate_hndls\0".as_ptr()) as *const u8), (1032 as i32), (((*(rule)).cnt_idx) as i32));
                            }
                        }
                    }
                }
                return ((1 as i32)).wrapping_neg();
            }
        }
    } else {
        if ((*(rule)).enable_stats) != 0 {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__ipa_rt_validate_hndls\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d enable_stats won't support on ipa_hw_type %d\n\0".as_ptr()) as *const u8), ((b"__ipa_rt_validate_hndls\0".as_ptr()) as *const u8), (1040 as i32), (*(ipa3_ctx)).ipa_hw_type) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d enable_stats won't support on ipa_hw_type %d\n\0".as_ptr()) as *const u8), ((b"__ipa_rt_validate_hndls\0".as_ptr()) as *const u8), (1040 as i32), (*(ipa3_ctx)).ipa_hw_type);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d enable_stats won't support on ipa_hw_type %d\n\0".as_ptr()) as *const u8), ((b"__ipa_rt_validate_hndls\0".as_ptr()) as *const u8), (1040 as i32), (*(ipa3_ctx)).ipa_hw_type);
                        }
                    }
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
    }
    return (0 as i32);
}

// source line 1047
unsafe extern "C" fn __ipa_create_rt_entry(mut entry: *mut *mut ipa3_rt_entry, mut rule: *const ipa_rt_rule_i, mut tbl: *mut ipa3_rt_tbl, mut hdr: *mut ipa3_hdr_entry, mut proc_ctx: *mut ipa3_hdr_proc_ctx_entry, mut rule_id: u16, mut user: bool) -> i32 {
    let mut id: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut unused: i32 = 0 as i32;
    '__lbl_error: {
        '__lbl_alloc_rule_id_fail: {
            (*(entry)) = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = kmem_cache_alloc_noprof((*(ipa3_ctx)).rt_rule_cache, (3520 as u32));
    {
    }
} else {
    _res = kmem_cache_alloc_noprof((*(ipa3_ctx)).rt_rule_cache, (3520 as u32));
}
_res } }) as *mut ipa3_rt_entry);
            if (!(!((*(entry))).is_null())) {
                break '__lbl_error;
            }
            INIT_LIST_HEAD((((&raw mut (*((*(entry)))).link)) as *mut list_head));
            (*((*(entry)))).cookie = (((1468208644 as i32)) as u32);
            (*((*(entry)))).rule = (*(rule));
            (*((*(entry)))).tbl = tbl;
            (*((*(entry)))).hdr = hdr;
            (*((*(entry)))).proc_ctx = proc_ctx;
            if (rule_id) != 0 {
                id = ((rule_id) as i32);
                (*((*(entry)))).rule_id_valid = (((1 as i32)) as u16);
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
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__ipa_create_rt_entry\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d failed to allocate rule id\n\0".as_ptr()) as *const u8), ((b"__ipa_create_rt_entry\0".as_ptr()) as *const u8), (1071 as i32)) };
}
 };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to allocate rule id\n\0".as_ptr()) as *const u8), ((b"__ipa_create_rt_entry\0".as_ptr()) as *const u8), (1071 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to allocate rule id\n\0".as_ptr()) as *const u8), ((b"__ipa_create_rt_entry\0".as_ptr()) as *const u8), (1071 as i32));
                                }
                            }
                        }
                    }
                    (0 as i32);
                    break '__lbl_alloc_rule_id_fail;
                }
            }
            (*((*(entry)))).rule_id = ((id) as u16);
            (*((*(entry)))).ipacm_installed = user;
            if (((((((*((*(entry)))).rule).coalesce) as i32)) != 0) && (((((((*((*(entry)))).rule).dst) == ((((33 as i32)) as u32)))) || (((((*((*(entry)))).rule).dst) == ((((35 as i32)) as u32))))))) {
                if ((((*((*(entry)))).rule).dst) == ((((33 as i32)) as u32))) {
                    if (({ let __v: i32 = ipa_get_ep_mapping((((127 as i32)) as u32)); unused = __v; __v }) != (((1 as i32)).wrapping_neg())) {
                        ((*((*(entry)))).rule).dst = (((127 as i32)) as u32);
                    }
                } else {
                    if (({ let __v: i32 = ipa_get_ep_mapping((((95 as i32)) as u32)); unused = __v; __v }) != (((1 as i32)).wrapping_neg())) {
                        ((*((*(entry)))).rule).dst = (((95 as i32)) as u32);
                    }
                }
            }
            if ((*(rule)).enable_stats) != 0 {
                (*((*(entry)))).cnt_idx = (*(rule)).cnt_idx;
            } else {
                (*((*(entry)))).cnt_idx = (0 as u8);
            }
            return (0 as i32);
        } // label: alloc_rule_id_fail
        kmem_cache_free((*(ipa3_ctx)).rt_rule_cache, (((*(entry))) as *mut core::ffi::c_void));
    } // label: error
    return ((1 as i32)).wrapping_neg();
    0 as i32
}

// source line 1105
unsafe extern "C" fn __ipa_finish_rt_rule_add(mut entry: *mut ipa3_rt_entry, mut rule_hdl: *mut u32, mut tbl: *mut ipa3_rt_tbl) -> i32 {
    let mut id: i32 = 0 as i32;
    let mut res: i32 = 0 as i32;
    '__lbl_failed: {
        '__lbl_ipa_insert_failed: {
            res = (0 as i32);
            if (((*(tbl)).rule_cnt) < ((((512 as i32)) as u32))) {
                { let __lp = ((&raw mut (*(tbl)).rule_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            } else {
                res = ((22 as i32)).wrapping_neg();
                break '__lbl_failed;
            }
            if !((*(entry)).hdr).is_null() {
                { let __lp = ((&raw mut (*((*(entry)).hdr)).ref_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            } else {
                if !((*(entry)).proc_ctx).is_null() {
                    { let __lp = ((&raw mut (*((*(entry)).proc_ctx)).ref_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                }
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
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__ipa_finish_rt_rule_add\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d failed to add to tree\n\0".as_ptr()) as *const u8), ((b"__ipa_finish_rt_rule_add\0".as_ptr()) as *const u8), (1122 as i32)) };
}
 };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to add to tree\n\0".as_ptr()) as *const u8), ((b"__ipa_finish_rt_rule_add\0".as_ptr()) as *const u8), (1122 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to add to tree\n\0".as_ptr()) as *const u8), ((b"__ipa_finish_rt_rule_add\0".as_ptr()) as *const u8), (1122 as i32));
                            }
                        }
                    }
                }
                (0 as i32);
                res = ((1 as i32)).wrapping_neg();
                break '__lbl_ipa_insert_failed;
            }
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d add rt rule tbl_idx=%d rule_cnt=%d rule_id=%d\n\0".as_ptr()) as *const u8), ((b"__ipa_finish_rt_rule_add\0".as_ptr()) as *const u8), (1128 as i32), (*(tbl)).idx, (*(tbl)).rule_cnt, (((*(entry)).rule_id) as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d add rt rule tbl_idx=%d rule_cnt=%d rule_id=%d\n\0".as_ptr()) as *const u8), ((b"__ipa_finish_rt_rule_add\0".as_ptr()) as *const u8), (1128 as i32), (*(tbl)).idx, (*(tbl)).rule_cnt, (((*(entry)).rule_id) as i32));
                        }
                    }
                }
            }
            (*(rule_hdl)) = ((id) as u32);
            (*(entry)).id = id;
            return (0 as i32);
        } // label: ipa_insert_failed
        if !((*(entry)).hdr).is_null() {
            { let __lp = ((&raw mut (*((*(entry)).hdr)).ref_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        } else {
            if !((*(entry)).proc_ctx).is_null() {
                { let __lp = ((&raw mut (*((*(entry)).proc_ctx)).ref_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            }
        }
    } // label: failed
    idr_remove((*(tbl)).rule_ids, (((*(entry)).rule_id) as u64));
    list_del((((&raw mut (*(entry)).link)) as *mut list_head));
    kmem_cache_free((*(ipa3_ctx)).rt_rule_cache, ((entry) as *mut core::ffi::c_void));
    return res;
    0 as i32
}

// source line 1146
unsafe extern "C" fn __ipa_add_rt_rule(mut ip: u32, mut name: *const u8, mut rule: *const ipa_rt_rule_i, mut at_rear: u8, mut rule_hdl: *mut u32, mut rule_id: u16, mut user: bool) -> i32 {
    let mut tbl: *mut ipa3_rt_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_tbl);
    let mut entry: *mut ipa3_rt_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_entry);
    let mut hdr: *mut ipa3_hdr_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_entry);
    let mut proc_ctx: *mut ipa3_hdr_proc_ctx_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_proc_ctx_entry);
    '__lbl_error: {
        hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_entry);
        proc_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_proc_ctx_entry);
        if (__ipa_rt_validate_hndls(rule, (((&raw mut (hdr))) as *mut *mut ipa3_hdr_entry), (((&raw mut (proc_ctx))) as *mut *mut ipa3_hdr_proc_ctx_entry))) != 0 {
            break '__lbl_error;
        }
        if (__ipa_rt_validate_rule_id(rule_id)) != 0 {
            break '__lbl_error;
        }
        tbl = __ipa_add_rt_tbl(ip, name);
        if ((((tbl) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_tbl)))) || ((((*(tbl)).cookie) != ((((1468208645 as i32)) as u32))))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__ipa_add_rt_rule\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d failed adding rt tbl name = %s\n\0".as_ptr()) as *const u8), ((b"__ipa_add_rt_rule\0".as_ptr()) as *const u8), (1164 as i32), (if !(name).is_null() { name } else { ((b"\0".as_ptr()) as *const u8) })) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed adding rt tbl name = %s\n\0".as_ptr()) as *const u8), ((b"__ipa_add_rt_rule\0".as_ptr()) as *const u8), (1164 as i32), (if !(name).is_null() { name } else { ((b"\0".as_ptr()) as *const u8) }));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed adding rt tbl name = %s\n\0".as_ptr()) as *const u8), ((b"__ipa_add_rt_rule\0".as_ptr()) as *const u8), (1164 as i32), (if !(name).is_null() { name } else { ((b"\0".as_ptr()) as *const u8) }));
                        }
                    }
                }
            }
            break '__lbl_error;
        }
        if (((!((strcmp((((((&raw mut (*(tbl)).name)) as *mut u8)) as *const u8), ((b"ipa_dflt_rt\0".as_ptr()) as *const u8))) != 0))) && ((((*(tbl)).rule_cnt) > ((0 as u32))))) {
            {
                { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"__ipa_add_rt_rule\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d cannot add rules to default rt table\n\0".as_ptr()) as *const u8), ((b"__ipa_add_rt_rule\0".as_ptr()) as *const u8), (1173 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d cannot add rules to default rt table\n\0".as_ptr()) as *const u8), ((b"__ipa_add_rt_rule\0".as_ptr()) as *const u8), (1173 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d cannot add rules to default rt table\n\0".as_ptr()) as *const u8), ((b"__ipa_add_rt_rule\0".as_ptr()) as *const u8), (1173 as i32));
                        }
                    }
                }
            }
            break '__lbl_error;
        }
        if (__ipa_create_rt_entry((((&raw mut (entry))) as *mut *mut ipa3_rt_entry), rule, tbl, hdr, proc_ctx, rule_id, user)) != 0 {
            break '__lbl_error;
        }
        if (at_rear) != 0 {
            list_add_tail((((&raw mut (*(entry)).link)) as *mut list_head), (((&raw mut (*(tbl)).head_rt_rule_list)) as *mut list_head));
        } else {
            list_add((((&raw mut (*(entry)).link)) as *mut list_head), (((&raw mut (*(tbl)).head_rt_rule_list)) as *mut list_head));
        }
        if (__ipa_finish_rt_rule_add(entry, rule_hdl, tbl)) != 0 {
            break '__lbl_error;
        }
        return (0 as i32);
    } // label: error
    return ((1 as i32)).wrapping_neg();
    0 as i32
}

// source line 1195
unsafe extern "C" fn __ipa_add_rt_rule_after(mut tbl: *mut ipa3_rt_tbl, mut rule: *const ipa_rt_rule_i, mut rule_hdl: *mut u32, mut add_after_entry: *mut *mut ipa3_rt_entry) -> i32 {
    let mut entry: *mut ipa3_rt_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_entry);
    let mut hdr: *mut ipa3_hdr_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_entry);
    let mut proc_ctx: *mut ipa3_hdr_proc_ctx_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_proc_ctx_entry);
    '__lbl_error: {
        hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_entry);
        proc_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_proc_ctx_entry);
        if (!(!((*(add_after_entry))).is_null())) {
            break '__lbl_error;
        }
        if (__ipa_rt_validate_hndls(rule, (((&raw mut (hdr))) as *mut *mut ipa3_hdr_entry), (((&raw mut (proc_ctx))) as *mut *mut ipa3_hdr_proc_ctx_entry))) != 0 {
            break '__lbl_error;
        }
        if (__ipa_create_rt_entry((((&raw mut (entry))) as *mut *mut ipa3_rt_entry), rule, tbl, hdr, proc_ctx, (0 as u16), ((1 as i32)) != 0)) != 0 {
            break '__lbl_error;
        }
        list_add((((&raw mut (*(entry)).link)) as *mut list_head), (((&raw mut (*((*(add_after_entry)))).link)) as *mut list_head));
        if (__ipa_finish_rt_rule_add(entry, rule_hdl, tbl)) != 0 {
            break '__lbl_error;
        }
        (*(add_after_entry)) = entry;
        return (0 as i32);
    } // label: error
    (*(add_after_entry)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_entry);
    return ((1 as i32)).wrapping_neg();
    0 as i32
}

// source line 1229
unsafe extern "C" fn __ipa_convert_rt_rule_in(mut rule_in: ipa_rt_rule, mut rule_out: *mut ipa_rt_rule_i) {
    memset(((rule_out) as *mut core::ffi::c_void), (0 as i32), (176u64));
    memcpy(((rule_out) as *mut core::ffi::c_void), (((((&raw mut (rule_in))) as *mut ipa_rt_rule)) as *const core::ffi::c_void), (168u64));
}

// source line 1243
unsafe extern "C" fn __ipa_convert_rt_rule_out(mut rule_in: ipa_rt_rule_i, mut rule_out: *mut ipa_rt_rule) {
    memset(((rule_out) as *mut core::ffi::c_void), (0 as i32), (168u64));
    memcpy(((rule_out) as *mut core::ffi::c_void), (((((&raw mut (rule_in))) as *mut ipa_rt_rule_i)) as *const core::ffi::c_void), (168u64));
}

// source line 1257
unsafe extern "C" fn __ipa_convert_rt_mdfy_in(mut rule_in: ipa_rt_rule_mdfy, mut rule_out: *mut ipa_rt_rule_mdfy_i) {
    memset(((rule_out) as *mut core::ffi::c_void), (0 as i32), (184u64));
    memcpy((((((&raw mut (*(rule_out)).rule)) as *mut ipa_rt_rule_i)) as *mut core::ffi::c_void), (((((&raw mut (rule_in).rule)) as *mut ipa_rt_rule)) as *const core::ffi::c_void), (168u64));
    (*(rule_out)).rt_rule_hdl = (rule_in).rt_rule_hdl;
    (*(rule_out)).status = (rule_in).status;
}

// source line 1274
unsafe extern "C" fn __ipa_convert_rt_mdfy_out(mut rule_in: ipa_rt_rule_mdfy_i, mut rule_out: *mut ipa_rt_rule_mdfy) {
    memset(((rule_out) as *mut core::ffi::c_void), (0 as i32), (176u64));
    memcpy((((((&raw mut (*(rule_out)).rule)) as *mut ipa_rt_rule)) as *mut core::ffi::c_void), (((((&raw mut (rule_in).rule)) as *mut ipa_rt_rule_i)) as *const core::ffi::c_void), (168u64));
    (*(rule_out)).rt_rule_hdl = (rule_in).rt_rule_hdl;
    (*(rule_out)).status = (rule_in).status;
}

// source line 1301
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_add_rt_rule(mut rules: *mut ipa_ioc_add_rt_rule) -> i32 {
    return ipa3_add_rt_rule_usr(rules, ((0 as i32)) != 0);
}

// source line 1317
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_add_rt_rule_v2(mut rules: *mut ipa_ioc_add_rt_rule_v2) -> i32 {
    return ipa3_add_rt_rule_usr_v2(rules, ((0 as i32)) != 0);
}

// source line 1334
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_add_rt_rule_usr(mut rules: *mut ipa_ioc_add_rt_rule, mut user_only: bool) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut rule: ipa_rt_rule_i = core::mem::zeroed::<ipa_rt_rule_i>();
    '__lbl_bail: {
        if ((((((rules) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_add_rt_rule)))) || ((((((*(rules)).num_rules) as i32)) == ((0 as i32)))))) || ((((*(rules)).ip) >= ((((2 as i32)) as u32))))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_add_rt_rule_usr\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d bad param\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_usr\0".as_ptr()) as *const u8), (1341 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad param\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_usr\0".as_ptr()) as *const u8), (1341 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad param\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_usr\0".as_ptr()) as *const u8), (1341 as i32));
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
                (*((((&raw mut (*(rules)).rt_tbl_name)) as *mut u8)).wrapping_offset(((31 as i32)) as isize)) = (0 as u8);
                if (*(ipa3_ctx)).ipa_fltrt_not_hashable {
                    (((*((((&raw mut (*(rules)).rules)) as *mut ipa_rt_rule_add)).wrapping_offset((i) as isize))).rule).hashable = (0 as u8);
                }
                __ipa_convert_rt_rule_in(((*((((&raw mut (*(rules)).rules)) as *mut ipa_rt_rule_add)).wrapping_offset((i) as isize))).rule, (((&raw mut (rule))) as *mut ipa_rt_rule_i));
                if (__ipa_add_rt_rule((*(rules)).ip, (((((&raw mut (*(rules)).rt_tbl_name)) as *mut u8)) as *const u8), (((((&raw mut (rule))) as *mut ipa_rt_rule_i)) as *const ipa_rt_rule_i), ((*((((&raw mut (*(rules)).rules)) as *mut ipa_rt_rule_add)).wrapping_offset((i) as isize))).at_rear, (((&raw mut ((*((((&raw mut (*(rules)).rules)) as *mut ipa_rt_rule_add)).wrapping_offset((i) as isize))).rt_rule_hdl)) as *mut u32), (0 as u16), user_only)) != 0 {
                    {
                        { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"ipa3_add_rt_rule_usr\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d failed to add rt rule %d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_usr\0".as_ptr()) as *const u8), (1358 as i32), i) };
}
 };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to add rt rule %d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_usr\0".as_ptr()) as *const u8), (1358 as i32), i);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to add rt rule %d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_usr\0".as_ptr()) as *const u8), (1358 as i32), i);
                                }
                            }
                        }
                    }
                    ((*((((&raw mut (*(rules)).rules)) as *mut ipa_rt_rule_add)).wrapping_offset((i) as isize))).status = ((1 as i32)).wrapping_neg();
                } else {
                    __ipa_convert_rt_rule_out(rule, (((&raw mut ((*((((&raw mut (*(rules)).rules)) as *mut ipa_rt_rule_add)).wrapping_offset((i) as isize))).rule)) as *mut ipa_rt_rule));
                    ((*((((&raw mut (*(rules)).rules)) as *mut ipa_rt_rule_add)).wrapping_offset((i) as isize))).status = (0 as i32);
                }
            }
        }
        if ((*(rules)).commit) != 0 {
            if ((((*((*(ipa3_ctx)).ctrl)).ipa3_commit_rt).unwrap_unchecked())((*(rules)).ip)) != 0 {
                ret = ((1 as i32)).wrapping_neg();
                break '__lbl_bail;
            }
        }
        ret = (0 as i32);
    } // label: bail
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 1390
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_add_rt_rule_usr_v2(mut rules: *mut ipa_ioc_add_rt_rule_v2, mut user_only: bool) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    '__lbl_bail: {
        if ((((((rules) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_add_rt_rule_v2)))) || ((((((*(rules)).num_rules) as i32)) == ((0 as i32)))))) || ((((*(rules)).ip) >= ((((2 as i32)) as u32))))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_add_rt_rule_usr_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d bad param\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_usr_v2\0".as_ptr()) as *const u8), (1397 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad param\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_usr_v2\0".as_ptr()) as *const u8), (1397 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad param\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_usr_v2\0".as_ptr()) as *const u8), (1397 as i32));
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
                (*((((&raw mut (*(rules)).rt_tbl_name)) as *mut u8)).wrapping_offset(((31 as i32)) as isize)) = (0 as u8);
                if (*(ipa3_ctx)).ipa_fltrt_not_hashable {
                    (((*((((*(rules)).rules) as *mut ipa_rt_rule_add_i)).wrapping_offset((i) as isize))).rule).hashable = (0 as u8);
                }
                if (__ipa_add_rt_rule((*(rules)).ip, (((((&raw mut (*(rules)).rt_tbl_name)) as *mut u8)) as *const u8), (((((&raw mut ((*((((*(rules)).rules) as *mut ipa_rt_rule_add_i)).wrapping_offset((i) as isize))).rule)) as *mut ipa_rt_rule_i)) as *const ipa_rt_rule_i), ((*((((*(rules)).rules) as *mut ipa_rt_rule_add_i)).wrapping_offset((i) as isize))).at_rear, (((&raw mut ((*((((*(rules)).rules) as *mut ipa_rt_rule_add_i)).wrapping_offset((i) as isize))).rt_rule_hdl)) as *mut u32), (0 as u16), user_only)) != 0 {
                    {
                        { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"ipa3_add_rt_rule_usr_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d failed to add rt rule %d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_usr_v2\0".as_ptr()) as *const u8), (1417 as i32), i) };
}
 };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to add rt rule %d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_usr_v2\0".as_ptr()) as *const u8), (1417 as i32), i);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to add rt rule %d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_usr_v2\0".as_ptr()) as *const u8), (1417 as i32), i);
                                }
                            }
                        }
                    }
                    ((*((((*(rules)).rules) as *mut ipa_rt_rule_add_i)).wrapping_offset((i) as isize))).status = ((1 as i32)).wrapping_neg();
                } else {
                    ((*((((*(rules)).rules) as *mut ipa_rt_rule_add_i)).wrapping_offset((i) as isize))).status = (0 as i32);
                }
            }
        }
        if ((*(rules)).commit) != 0 {
            if ((((*((*(ipa3_ctx)).ctrl)).ipa3_commit_rt).unwrap_unchecked())((*(rules)).ip)) != 0 {
                ret = ((1 as i32)).wrapping_neg();
                break '__lbl_bail;
            }
        }
        ret = (0 as i32);
    } // label: bail
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 1449
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_add_rt_rule_ext(mut rules: *mut ipa_ioc_add_rt_rule_ext) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut rule: ipa_rt_rule_i = core::mem::zeroed::<ipa_rt_rule_i>();
    '__lbl_bail: {
        if ((((((rules) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_add_rt_rule_ext)))) || ((((((*(rules)).num_rules) as i32)) == ((0 as i32)))))) || ((((*(rules)).ip) >= ((((2 as i32)) as u32))))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_add_rt_rule_ext\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d bad param\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_ext\0".as_ptr()) as *const u8), (1456 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad param\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_ext\0".as_ptr()) as *const u8), (1456 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad param\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_ext\0".as_ptr()) as *const u8), (1456 as i32));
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
                if (*(ipa3_ctx)).ipa_fltrt_not_hashable {
                    (((*((((&raw mut (*(rules)).rules)) as *mut ipa_rt_rule_add_ext)).wrapping_offset((i) as isize))).rule).hashable = (0 as u8);
                }
                __ipa_convert_rt_rule_in(((*((((&raw mut (*(rules)).rules)) as *mut ipa_rt_rule_add_ext)).wrapping_offset((i) as isize))).rule, (((&raw mut (rule))) as *mut ipa_rt_rule_i));
                if (__ipa_add_rt_rule((*(rules)).ip, (((((&raw mut (*(rules)).rt_tbl_name)) as *mut u8)) as *const u8), (((((&raw mut (rule))) as *mut ipa_rt_rule_i)) as *const ipa_rt_rule_i), ((*((((&raw mut (*(rules)).rules)) as *mut ipa_rt_rule_add_ext)).wrapping_offset((i) as isize))).at_rear, (((&raw mut ((*((((&raw mut (*(rules)).rules)) as *mut ipa_rt_rule_add_ext)).wrapping_offset((i) as isize))).rt_rule_hdl)) as *mut u32), ((*((((&raw mut (*(rules)).rules)) as *mut ipa_rt_rule_add_ext)).wrapping_offset((i) as isize))).rule_id, ((1 as i32)) != 0)) != 0 {
                    {
                        { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"ipa3_add_rt_rule_ext\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d failed to add rt rule %d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_ext\0".as_ptr()) as *const u8), (1472 as i32), i) };
}
 };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to add rt rule %d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_ext\0".as_ptr()) as *const u8), (1472 as i32), i);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to add rt rule %d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_ext\0".as_ptr()) as *const u8), (1472 as i32), i);
                                }
                            }
                        }
                    }
                    ((*((((&raw mut (*(rules)).rules)) as *mut ipa_rt_rule_add_ext)).wrapping_offset((i) as isize))).status = ((1 as i32)).wrapping_neg();
                } else {
                    __ipa_convert_rt_rule_out(rule, (((&raw mut ((*((((&raw mut (*(rules)).rules)) as *mut ipa_rt_rule_add_ext)).wrapping_offset((i) as isize))).rule)) as *mut ipa_rt_rule));
                    ((*((((&raw mut (*(rules)).rules)) as *mut ipa_rt_rule_add_ext)).wrapping_offset((i) as isize))).status = (0 as i32);
                }
            }
        }
        if ((*(rules)).commit) != 0 {
            if ((((*((*(ipa3_ctx)).ctrl)).ipa3_commit_rt).unwrap_unchecked())((*(rules)).ip)) != 0 {
                ret = ((1 as i32)).wrapping_neg();
                break '__lbl_bail;
            }
        }
        ret = (0 as i32);
    } // label: bail
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 1503
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_add_rt_rule_ext_v2(mut rules: *mut ipa_ioc_add_rt_rule_ext_v2, mut user: bool) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    '__lbl_bail: {
        if ((((((rules) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_add_rt_rule_ext_v2)))) || ((((((*(rules)).num_rules) as i32)) == ((0 as i32)))))) || ((((*(rules)).ip) >= ((((2 as i32)) as u32))))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_add_rt_rule_ext_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d bad param\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_ext_v2\0".as_ptr()) as *const u8), (1510 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad param\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_ext_v2\0".as_ptr()) as *const u8), (1510 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad param\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_ext_v2\0".as_ptr()) as *const u8), (1510 as i32));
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
                if (*(ipa3_ctx)).ipa_fltrt_not_hashable {
                    (((*((((*(rules)).rules) as *mut ipa_rt_rule_add_ext_i)).wrapping_offset((i) as isize))).rule).hashable = (0 as u8);
                }
                if (__ipa_add_rt_rule((*(rules)).ip, (((((&raw mut (*(rules)).rt_tbl_name)) as *mut u8)) as *const u8), (((((&raw mut ((*((((*(rules)).rules) as *mut ipa_rt_rule_add_ext_i)).wrapping_offset((i) as isize))).rule)) as *mut ipa_rt_rule_i)) as *const ipa_rt_rule_i), ((*((((*(rules)).rules) as *mut ipa_rt_rule_add_ext_i)).wrapping_offset((i) as isize))).at_rear, (((&raw mut ((*((((*(rules)).rules) as *mut ipa_rt_rule_add_ext_i)).wrapping_offset((i) as isize))).rt_rule_hdl)) as *mut u32), ((*((((*(rules)).rules) as *mut ipa_rt_rule_add_ext_i)).wrapping_offset((i) as isize))).rule_id, user)) != 0 {
                    {
                        { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"ipa3_add_rt_rule_ext_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d failed to add rt rule %d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_ext_v2\0".as_ptr()) as *const u8), (1529 as i32), i) };
}
 };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to add rt rule %d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_ext_v2\0".as_ptr()) as *const u8), (1529 as i32), i);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to add rt rule %d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_ext_v2\0".as_ptr()) as *const u8), (1529 as i32), i);
                                }
                            }
                        }
                    }
                    ((*((((*(rules)).rules) as *mut ipa_rt_rule_add_ext_i)).wrapping_offset((i) as isize))).status = ((1 as i32)).wrapping_neg();
                } else {
                    ((*((((*(rules)).rules) as *mut ipa_rt_rule_add_ext_i)).wrapping_offset((i) as isize))).status = (0 as i32);
                }
            }
        }
        if ((*(rules)).commit) != 0 {
            if ((((*((*(ipa3_ctx)).ctrl)).ipa3_commit_rt).unwrap_unchecked())((*(rules)).ip)) != 0 {
                ret = ((1 as i32)).wrapping_neg();
                break '__lbl_bail;
            }
        }
        ret = (0 as i32);
    } // label: bail
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 1560
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_add_rt_rule_after(mut rules: *mut ipa_ioc_add_rt_rule_after) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut tbl: *mut ipa3_rt_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_tbl);
    let mut entry: *mut ipa3_rt_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_entry);
    let mut rule: ipa_rt_rule_i = core::mem::zeroed::<ipa_rt_rule_i>();
    '__lbl_bail: {
        ret = (0 as i32);
        tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_tbl);
        entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_entry);
        if ((((((rules) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_add_rt_rule_after)))) || ((((((*(rules)).num_rules) as i32)) == ((0 as i32)))))) || ((((*(rules)).ip) >= ((((2 as i32)) as u32))))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_add_rt_rule_after\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d bad param\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_after\0".as_ptr()) as *const u8), (1569 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad param\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_after\0".as_ptr()) as *const u8), (1569 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad param\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_after\0".as_ptr()) as *const u8), (1569 as i32));
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
        (*((((&raw mut (*(rules)).rt_tbl_name)) as *mut u8)).wrapping_offset(((31 as i32)) as isize)) = (0 as u8);
        tbl = __ipa3_find_rt_tbl((*(rules)).ip, (((((&raw mut (*(rules)).rt_tbl_name)) as *mut u8)) as *const u8));
        if ((((tbl) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_tbl)))) || ((((*(tbl)).cookie) != ((((1468208645 as i32)) as u32))))) {
            {
                { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"ipa3_add_rt_rule_after\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d failed finding rt tbl name = %s\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_after\0".as_ptr()) as *const u8), (1578 as i32), (((&raw mut (*(rules)).rt_tbl_name)) as *mut u8)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed finding rt tbl name = %s\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_after\0".as_ptr()) as *const u8), (1578 as i32), (((&raw mut (*(rules)).rt_tbl_name)) as *mut u8));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed finding rt tbl name = %s\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_after\0".as_ptr()) as *const u8), (1578 as i32), (((&raw mut (*(rules)).rt_tbl_name)) as *mut u8));
                        }
                    }
                }
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        if (!(((*(tbl)).rule_cnt) != 0)) {
            {
                { static mut _rs__2: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"ipa3_add_rt_rule_after\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d tbl->rule_cnt == 0\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_after\0".as_ptr()) as *const u8), (1584 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d tbl->rule_cnt == 0\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_after\0".as_ptr()) as *const u8), (1584 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d tbl->rule_cnt == 0\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_after\0".as_ptr()) as *const u8), (1584 as i32));
                        }
                    }
                }
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        entry = ((ipa3_id_find((*(rules)).add_after_hdl)) as *mut ipa3_rt_entry);
        if (!(!(entry).is_null())) {
            {
                { static mut _rs__3: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__3))) as *mut ratelimit_state), ((b"ipa3_add_rt_rule_after\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d failed finding rule %d in rt tbls\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_after\0".as_ptr()) as *const u8), (1592 as i32), (*(rules)).add_after_hdl) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed finding rule %d in rt tbls\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_after\0".as_ptr()) as *const u8), (1592 as i32), (*(rules)).add_after_hdl);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed finding rule %d in rt tbls\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_after\0".as_ptr()) as *const u8), (1592 as i32), (*(rules)).add_after_hdl);
                        }
                    }
                }
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        if (((*(entry)).cookie) != ((((1468208644 as i32)) as u32))) {
            {
                { static mut _rs__4: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__4))) as *mut ratelimit_state), ((b"ipa3_add_rt_rule_after\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Invalid cookie value =  %u rule %d in rt tbls\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_after\0".as_ptr()) as *const u8), (1599 as i32), (*(entry)).cookie, (*(rules)).add_after_hdl) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Invalid cookie value =  %u rule %d in rt tbls\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_after\0".as_ptr()) as *const u8), (1599 as i32), (*(entry)).cookie, (*(rules)).add_after_hdl);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Invalid cookie value =  %u rule %d in rt tbls\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_after\0".as_ptr()) as *const u8), (1599 as i32), (*(entry)).cookie, (*(rules)).add_after_hdl);
                        }
                    }
                }
            }
            ret = ((22 as i32)).wrapping_neg();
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
if (___ratelimit((((&raw mut (_rs__5))) as *mut ratelimit_state), ((b"ipa3_add_rt_rule_after\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d given rt rule does not match the table\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_after\0".as_ptr()) as *const u8), (1605 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d given rt rule does not match the table\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_after\0".as_ptr()) as *const u8), (1605 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d given rt rule does not match the table\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_after\0".as_ptr()) as *const u8), (1605 as i32));
                        }
                    }
                }
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        if (((!((strcmp((((((&raw mut (*(tbl)).name)) as *mut u8)) as *const u8), ((b"ipa_dflt_rt\0".as_ptr()) as *const u8))) != 0))) && ((((*(tbl)).rule_cnt) > ((0 as u32))))) {
            {
                { static mut _rs__6: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__6))) as *mut ratelimit_state), ((b"ipa3_add_rt_rule_after\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d cannot add rules to default rt table\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_after\0".as_ptr()) as *const u8), (1616 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d cannot add rules to default rt table\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_after\0".as_ptr()) as *const u8), (1616 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d cannot add rules to default rt table\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_after\0".as_ptr()) as *const u8), (1616 as i32));
                        }
                    }
                }
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(rules)).num_rules) as i32)))) { break '__kf_loop_1; }
                if (*(ipa3_ctx)).ipa_fltrt_not_hashable {
                    (((*((((&raw mut (*(rules)).rules)) as *mut ipa_rt_rule_add)).wrapping_offset((i) as isize))).rule).hashable = (0 as u8);
                }
                __ipa_convert_rt_rule_in(((*((((&raw mut (*(rules)).rules)) as *mut ipa_rt_rule_add)).wrapping_offset((i) as isize))).rule, (((&raw mut (rule))) as *mut ipa_rt_rule_i));
                if (__ipa_add_rt_rule_after(tbl, (((((&raw mut (rule))) as *mut ipa_rt_rule_i)) as *const ipa_rt_rule_i), (((&raw mut ((*((((&raw mut (*(rules)).rules)) as *mut ipa_rt_rule_add)).wrapping_offset((i) as isize))).rt_rule_hdl)) as *mut u32), (((&raw mut (entry))) as *mut *mut ipa3_rt_entry))) != 0 {
                    {
                        { static mut _rs__7: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__7))) as *mut ratelimit_state), ((b"ipa3_add_rt_rule_after\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d failed to add rt rule %d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_after\0".as_ptr()) as *const u8), (1637 as i32), i) };
}
 };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to add rt rule %d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_after\0".as_ptr()) as *const u8), (1637 as i32), i);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to add rt rule %d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_after\0".as_ptr()) as *const u8), (1637 as i32), i);
                                }
                            }
                        }
                    }
                    ((*((((&raw mut (*(rules)).rules)) as *mut ipa_rt_rule_add)).wrapping_offset((i) as isize))).status = ((1 as i32)).wrapping_neg();
                } else {
                    ((*((((&raw mut (*(rules)).rules)) as *mut ipa_rt_rule_add)).wrapping_offset((i) as isize))).status = (0 as i32);
                    __ipa_convert_rt_rule_out(rule, (((&raw mut ((*((((&raw mut (*(rules)).rules)) as *mut ipa_rt_rule_add)).wrapping_offset((i) as isize))).rule)) as *mut ipa_rt_rule));
                }
            }
        }
        if ((*(rules)).commit) != 0 {
            if ((((*((*(ipa3_ctx)).ctrl)).ipa3_commit_rt).unwrap_unchecked())((*(rules)).ip)) != 0 {
                {
                    { static mut _rs__8: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__8))) as *mut ratelimit_state), ((b"ipa3_add_rt_rule_after\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d failed to commit\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_after\0".as_ptr()) as *const u8), (1647 as i32)) };
}
 };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to commit\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_after\0".as_ptr()) as *const u8), (1647 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to commit\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_after\0".as_ptr()) as *const u8), (1647 as i32));
                            }
                        }
                    }
                }
                ret = ((1 as i32)).wrapping_neg();
                break '__lbl_bail;
            }
        }
        ret = (0 as i32);
        break '__lbl_bail;
    } // label: bail
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 1671
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_add_rt_rule_after_v2(mut rules: *mut ipa_ioc_add_rt_rule_after_v2) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut tbl: *mut ipa3_rt_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_tbl);
    let mut entry: *mut ipa3_rt_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_entry);
    '__lbl_bail: {
        ret = (0 as i32);
        tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_tbl);
        entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_entry);
        if ((((((rules) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_add_rt_rule_after_v2)))) || ((((((*(rules)).num_rules) as i32)) == ((0 as i32)))))) || ((((*(rules)).ip) >= ((((2 as i32)) as u32))))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_add_rt_rule_after_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d bad param\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_after_v2\0".as_ptr()) as *const u8), (1680 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad param\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_after_v2\0".as_ptr()) as *const u8), (1680 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad param\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_after_v2\0".as_ptr()) as *const u8), (1680 as i32));
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
        (*((((&raw mut (*(rules)).rt_tbl_name)) as *mut u8)).wrapping_offset(((31 as i32)) as isize)) = (0 as u8);
        tbl = __ipa3_find_rt_tbl((*(rules)).ip, (((((&raw mut (*(rules)).rt_tbl_name)) as *mut u8)) as *const u8));
        if ((((tbl) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_tbl)))) || ((((*(tbl)).cookie) != ((((1468208645 as i32)) as u32))))) {
            {
                { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"ipa3_add_rt_rule_after_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d failed finding rt tbl name = %s\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_after_v2\0".as_ptr()) as *const u8), (1689 as i32), (((&raw mut (*(rules)).rt_tbl_name)) as *mut u8)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed finding rt tbl name = %s\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_after_v2\0".as_ptr()) as *const u8), (1689 as i32), (((&raw mut (*(rules)).rt_tbl_name)) as *mut u8));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed finding rt tbl name = %s\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_after_v2\0".as_ptr()) as *const u8), (1689 as i32), (((&raw mut (*(rules)).rt_tbl_name)) as *mut u8));
                        }
                    }
                }
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        if (!(((*(tbl)).rule_cnt) != 0)) {
            {
                { static mut _rs__2: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"ipa3_add_rt_rule_after_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d tbl->rule_cnt == 0\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_after_v2\0".as_ptr()) as *const u8), (1695 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d tbl->rule_cnt == 0\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_after_v2\0".as_ptr()) as *const u8), (1695 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d tbl->rule_cnt == 0\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_after_v2\0".as_ptr()) as *const u8), (1695 as i32));
                        }
                    }
                }
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        entry = ((ipa3_id_find((*(rules)).add_after_hdl)) as *mut ipa3_rt_entry);
        if (!(!(entry).is_null())) {
            {
                { static mut _rs__3: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__3))) as *mut ratelimit_state), ((b"ipa3_add_rt_rule_after_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d failed finding rule %d in rt tbls\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_after_v2\0".as_ptr()) as *const u8), (1703 as i32), (*(rules)).add_after_hdl) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed finding rule %d in rt tbls\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_after_v2\0".as_ptr()) as *const u8), (1703 as i32), (*(rules)).add_after_hdl);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed finding rule %d in rt tbls\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_after_v2\0".as_ptr()) as *const u8), (1703 as i32), (*(rules)).add_after_hdl);
                        }
                    }
                }
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        if (((*(entry)).cookie) != ((((1468208644 as i32)) as u32))) {
            {
                { static mut _rs__4: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__4))) as *mut ratelimit_state), ((b"ipa3_add_rt_rule_after_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Invalid cookie value =  %u rule %d in rt tbls\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_after_v2\0".as_ptr()) as *const u8), (1710 as i32), (*(entry)).cookie, (*(rules)).add_after_hdl) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Invalid cookie value =  %u rule %d in rt tbls\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_after_v2\0".as_ptr()) as *const u8), (1710 as i32), (*(entry)).cookie, (*(rules)).add_after_hdl);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Invalid cookie value =  %u rule %d in rt tbls\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_after_v2\0".as_ptr()) as *const u8), (1710 as i32), (*(entry)).cookie, (*(rules)).add_after_hdl);
                        }
                    }
                }
            }
            ret = ((22 as i32)).wrapping_neg();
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
if (___ratelimit((((&raw mut (_rs__5))) as *mut ratelimit_state), ((b"ipa3_add_rt_rule_after_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d given rt rule does not match the table\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_after_v2\0".as_ptr()) as *const u8), (1716 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d given rt rule does not match the table\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_after_v2\0".as_ptr()) as *const u8), (1716 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d given rt rule does not match the table\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_after_v2\0".as_ptr()) as *const u8), (1716 as i32));
                        }
                    }
                }
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        if (((!((strcmp((((((&raw mut (*(tbl)).name)) as *mut u8)) as *const u8), ((b"ipa_dflt_rt\0".as_ptr()) as *const u8))) != 0))) && ((((*(tbl)).rule_cnt) > ((0 as u32))))) {
            {
                { static mut _rs__6: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__6))) as *mut ratelimit_state), ((b"ipa3_add_rt_rule_after_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d cannot add rules to default rt table\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_after_v2\0".as_ptr()) as *const u8), (1727 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d cannot add rules to default rt table\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_after_v2\0".as_ptr()) as *const u8), (1727 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d cannot add rules to default rt table\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_after_v2\0".as_ptr()) as *const u8), (1727 as i32));
                        }
                    }
                }
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(rules)).num_rules) as i32)))) { break '__kf_loop_1; }
                if (*(ipa3_ctx)).ipa_fltrt_not_hashable {
                    (((*((((*(rules)).rules) as *mut ipa_rt_rule_add_i)).wrapping_offset((i) as isize))).rule).hashable = (0 as u8);
                }
                if (__ipa_add_rt_rule_after(tbl, (((((&raw mut ((*((((*(rules)).rules) as *mut ipa_rt_rule_add_i)).wrapping_offset((i) as isize))).rule)) as *mut ipa_rt_rule_i)) as *const ipa_rt_rule_i), (((&raw mut ((*((((*(rules)).rules) as *mut ipa_rt_rule_add_i)).wrapping_offset((i) as isize))).rt_rule_hdl)) as *mut u32), (((&raw mut (entry))) as *mut *mut ipa3_rt_entry))) != 0 {
                    {
                        { static mut _rs__7: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__7))) as *mut ratelimit_state), ((b"ipa3_add_rt_rule_after_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d failed to add rt rule %d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_after_v2\0".as_ptr()) as *const u8), (1749 as i32), i) };
}
 };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to add rt rule %d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_after_v2\0".as_ptr()) as *const u8), (1749 as i32), i);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to add rt rule %d\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_after_v2\0".as_ptr()) as *const u8), (1749 as i32), i);
                                }
                            }
                        }
                    }
                    ((*((((*(rules)).rules) as *mut ipa_rt_rule_add_i)).wrapping_offset((i) as isize))).status = ((1 as i32)).wrapping_neg();
                } else {
                    ((*((((*(rules)).rules) as *mut ipa_rt_rule_add_i)).wrapping_offset((i) as isize))).status = (0 as i32);
                }
            }
        }
        if ((*(rules)).commit) != 0 {
            if ((((*((*(ipa3_ctx)).ctrl)).ipa3_commit_rt).unwrap_unchecked())((*(rules)).ip)) != 0 {
                {
                    { static mut _rs__8: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__8))) as *mut ratelimit_state), ((b"ipa3_add_rt_rule_after_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d failed to commit\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_after_v2\0".as_ptr()) as *const u8), (1760 as i32)) };
}
 };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to commit\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_after_v2\0".as_ptr()) as *const u8), (1760 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to commit\n\0".as_ptr()) as *const u8), ((b"ipa3_add_rt_rule_after_v2\0".as_ptr()) as *const u8), (1760 as i32));
                            }
                        }
                    }
                }
                ret = ((1 as i32)).wrapping_neg();
                break '__lbl_bail;
            }
        }
        ret = (0 as i32);
        break '__lbl_bail;
    } // label: bail
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 1774
#[unsafe(no_mangle)]
pub unsafe extern "C" fn __ipa3_del_rt_rule(mut rule_hdl: u32) -> i32 {
    let mut entry: *mut ipa3_rt_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_entry);
    let mut id: i32 = 0 as i32;
    let mut hdr_entry: *mut ipa3_hdr_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_entry);
    let mut hdr_proc_entry: *mut ipa3_hdr_proc_ctx_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_proc_ctx_entry);
    entry = ((ipa3_id_find(rule_hdl)) as *mut ipa3_rt_entry);
    if ((entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_entry))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__ipa3_del_rt_rule\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d lookup failed\n\0".as_ptr()) as *const u8), ((b"__ipa3_del_rt_rule\0".as_ptr()) as *const u8), (1784 as i32)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d lookup failed\n\0".as_ptr()) as *const u8), ((b"__ipa3_del_rt_rule\0".as_ptr()) as *const u8), (1784 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d lookup failed\n\0".as_ptr()) as *const u8), ((b"__ipa3_del_rt_rule\0".as_ptr()) as *const u8), (1784 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(entry)).cookie) != ((((1468208644 as i32)) as u32))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__ipa3_del_rt_rule\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d bad params\n\0".as_ptr()) as *const u8), ((b"__ipa3_del_rt_rule\0".as_ptr()) as *const u8), (1789 as i32)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad params\n\0".as_ptr()) as *const u8), ((b"__ipa3_del_rt_rule\0".as_ptr()) as *const u8), (1789 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad params\n\0".as_ptr()) as *const u8), ((b"__ipa3_del_rt_rule\0".as_ptr()) as *const u8), (1789 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((!(ipa3_check_idr_if_freed(((entry) as *mut core::ffi::c_void))))) && ((!((strcmp((((((&raw mut (*((*(entry)).tbl)).name)) as *mut u8)) as *const u8), ((b"ipa_dflt_rt\0".as_ptr()) as *const u8))) != 0)))) {
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Deleting rule from default rt table idx=%u\n\0".as_ptr()) as *const u8), ((b"__ipa3_del_rt_rule\0".as_ptr()) as *const u8), (1796 as i32), (*((*(entry)).tbl)).idx);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Deleting rule from default rt table idx=%u\n\0".as_ptr()) as *const u8), ((b"__ipa3_del_rt_rule\0".as_ptr()) as *const u8), (1796 as i32), (*((*(entry)).tbl)).idx);
                    }
                }
            }
        }
        if (((((*((*(entry)).tbl)).rule_cnt) == ((((1 as i32)) as u32)))) && ((!((*(ipa3_ctx)).deepsleep)))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__ipa3_del_rt_rule\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Default tbl last rule cannot be deleted\n\0".as_ptr()) as *const u8), ((b"__ipa3_del_rt_rule\0".as_ptr()) as *const u8), (1798 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Default tbl last rule cannot be deleted\n\0".as_ptr()) as *const u8), ((b"__ipa3_del_rt_rule\0".as_ptr()) as *const u8), (1798 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Default tbl last rule cannot be deleted\n\0".as_ptr()) as *const u8), ((b"__ipa3_del_rt_rule\0".as_ptr()) as *const u8), (1798 as i32));
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
    }
    if !((*(entry)).hdr).is_null() {
        hdr_entry = ((ipa3_id_find(((*(entry)).rule).hdr_hdl)) as *mut ipa3_hdr_entry);
        if (((!(!(hdr_entry).is_null()))) || ((((*(hdr_entry)).cookie) != ((((1468208647 as i32)) as u32))))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__ipa3_del_rt_rule\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Header entry already deleted\n\0".as_ptr()) as *const u8), ((b"__ipa3_del_rt_rule\0".as_ptr()) as *const u8), (1810 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Header entry already deleted\n\0".as_ptr()) as *const u8), ((b"__ipa3_del_rt_rule\0".as_ptr()) as *const u8), (1810 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Header entry already deleted\n\0".as_ptr()) as *const u8), ((b"__ipa3_del_rt_rule\0".as_ptr()) as *const u8), (1810 as i32));
                        }
                    }
                }
            }
            (*(entry)).hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_entry);
        }
    } else {
        if !((*(entry)).proc_ctx).is_null() {
            hdr_proc_entry = ((ipa3_id_find(((*(entry)).rule).hdr_proc_ctx_hdl)) as *mut ipa3_hdr_proc_ctx_entry);
            if (((!(!(hdr_proc_entry).is_null()))) || ((((*(hdr_proc_entry)).cookie) != ((((1468208648 as i32)) as u32))))) {
                {
                    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__ipa3_del_rt_rule\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Proc header entry already deleted\n\0".as_ptr()) as *const u8), ((b"__ipa3_del_rt_rule\0".as_ptr()) as *const u8), (1817 as i32)) };
}
 };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Proc header entry already deleted\n\0".as_ptr()) as *const u8), ((b"__ipa3_del_rt_rule\0".as_ptr()) as *const u8), (1817 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Proc header entry already deleted\n\0".as_ptr()) as *const u8), ((b"__ipa3_del_rt_rule\0".as_ptr()) as *const u8), (1817 as i32));
                            }
                        }
                    }
                }
                (*(entry)).proc_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_proc_ctx_entry);
            }
        }
    }
    if ((!((*(entry)).hdr).is_null()) && ((!(ipa3_check_idr_if_freed((((*(entry)).hdr) as *mut core::ffi::c_void)))))) {
        __ipa3_release_hdr((((*((*(entry)).hdr)).id) as u32));
    } else {
        if ((!((*(entry)).proc_ctx).is_null()) && ((!(ipa3_check_idr_if_freed((((*(entry)).proc_ctx) as *mut core::ffi::c_void)))))) {
            __ipa3_release_hdr_proc_ctx((((*((*(entry)).proc_ctx)).id) as u32));
        }
    }
    list_del((((&raw mut (*(entry)).link)) as *mut list_head));
    { let __lp = ((&raw mut (*((*(entry)).tbl)).rule_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d del rt rule tbl_idx=%d rule_cnt=%d rule_id=%d\n ref_cnt=%u\0".as_ptr()) as *const u8), ((b"__ipa3_del_rt_rule\0".as_ptr()) as *const u8), (1832 as i32), (*((*(entry)).tbl)).idx, (*((*(entry)).tbl)).rule_cnt, (((*(entry)).rule_id) as i32), (*((*(entry)).tbl)).ref_cnt);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d del rt rule tbl_idx=%d rule_cnt=%d rule_id=%d\n ref_cnt=%u\0".as_ptr()) as *const u8), ((b"__ipa3_del_rt_rule\0".as_ptr()) as *const u8), (1832 as i32), (*((*(entry)).tbl)).idx, (*((*(entry)).tbl)).rule_cnt, (((*(entry)).rule_id) as i32), (*((*(entry)).tbl)).ref_cnt);
                }
            }
        }
    }
    if (!(((*(entry)).rule_id_valid) != 0)) {
        idr_remove((*((*(entry)).tbl)).rule_ids, (((*(entry)).rule_id) as u64));
    }
    if (((((*((*(entry)).tbl)).rule_cnt) == ((0 as u32)))) && ((((*((*(entry)).tbl)).ref_cnt) == ((0 as u32))))) {
        if (__ipa_del_rt_tbl((*(entry)).tbl)) != 0 {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__ipa3_del_rt_rule\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d fail to del RT tbl\n\0".as_ptr()) as *const u8), ((b"__ipa3_del_rt_rule\0".as_ptr()) as *const u8), (1838 as i32)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to del RT tbl\n\0".as_ptr()) as *const u8), ((b"__ipa3_del_rt_rule\0".as_ptr()) as *const u8), (1838 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to del RT tbl\n\0".as_ptr()) as *const u8), ((b"__ipa3_del_rt_rule\0".as_ptr()) as *const u8), (1838 as i32));
                    }
                }
            }
        }
    }
    (*(entry)).cookie = (0 as u32);
    id = (*(entry)).id;
    kmem_cache_free((*(ipa3_ctx)).rt_rule_cache, ((entry) as *mut core::ffi::c_void));
    ipa3_id_remove(((id) as u32));
    return (0 as i32);
}

// source line 1859
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_del_rt_rule(mut hdls: *mut ipa_ioc_del_rt_rule) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    '__lbl_bail: {
        if ((((((hdls) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_del_rt_rule)))) || ((((((*(hdls)).num_hdls) as i32)) == ((0 as i32)))))) || ((((*(hdls)).ip) >= ((((2 as i32)) as u32))))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_del_rt_rule\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d bad param\n\0".as_ptr()) as *const u8), ((b"ipa3_del_rt_rule\0".as_ptr()) as *const u8), (1865 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad param\n\0".as_ptr()) as *const u8), ((b"ipa3_del_rt_rule\0".as_ptr()) as *const u8), (1865 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad param\n\0".as_ptr()) as *const u8), ((b"ipa3_del_rt_rule\0".as_ptr()) as *const u8), (1865 as i32));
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
                if (__ipa3_del_rt_rule(((*((((&raw mut (*(hdls)).hdl)) as *mut ipa_rt_rule_del)).wrapping_offset((i) as isize))).hdl)) != 0 {
                    {
                        { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"ipa3_del_rt_rule\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d failed to del rt rule %i\n\0".as_ptr()) as *const u8), ((b"ipa3_del_rt_rule\0".as_ptr()) as *const u8), (1872 as i32), i) };
}
 };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to del rt rule %i\n\0".as_ptr()) as *const u8), ((b"ipa3_del_rt_rule\0".as_ptr()) as *const u8), (1872 as i32), i);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to del rt rule %i\n\0".as_ptr()) as *const u8), ((b"ipa3_del_rt_rule\0".as_ptr()) as *const u8), (1872 as i32), i);
                                }
                            }
                        }
                    }
                    ((*((((&raw mut (*(hdls)).hdl)) as *mut ipa_rt_rule_del)).wrapping_offset((i) as isize))).status = ((1 as i32)).wrapping_neg();
                } else {
                    ((*((((&raw mut (*(hdls)).hdl)) as *mut ipa_rt_rule_del)).wrapping_offset((i) as isize))).status = (0 as i32);
                }
            }
        }
        if ((*(hdls)).commit) != 0 {
            if ((((*((*(ipa3_ctx)).ctrl)).ipa3_commit_rt).unwrap_unchecked())((*(hdls)).ip)) != 0 {
                ret = ((1 as i32)).wrapping_neg();
                break '__lbl_bail;
            }
        }
        ret = (0 as i32);
    } // label: bail
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 1900
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_commit_rt(mut ip: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    '__lbl_bail: {
        if ((ip) >= ((((2 as i32)) as u32))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_commit_rt\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d bad param\n\0".as_ptr()) as *const u8), ((b"ipa3_commit_rt\0".as_ptr()) as *const u8), (1905 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad param\n\0".as_ptr()) as *const u8), ((b"ipa3_commit_rt\0".as_ptr()) as *const u8), (1905 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad param\n\0".as_ptr()) as *const u8), ((b"ipa3_commit_rt\0".as_ptr()) as *const u8), (1905 as i32));
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        if (ipa3_commit_flt(ip)) != 0 {
            return ((1 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
        if ((((*((*(ipa3_ctx)).ctrl)).ipa3_commit_rt).unwrap_unchecked())(ip)) != 0 {
            ret = ((1 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        ret = (0 as i32);
    } // label: bail
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 1938
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_reset_rt(mut ip: u32, mut user_only: bool) -> i32 {
    let mut tbl: *mut ipa3_rt_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_tbl);
    let mut tbl_next: *mut ipa3_rt_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_tbl);
    let mut set: *mut ipa3_rt_tbl_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_tbl_set);
    let mut rule: *mut ipa3_rt_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_entry);
    let mut rule_next: *mut ipa3_rt_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_entry);
    let mut rset: *mut ipa3_rt_tbl_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_tbl_set);
    let mut hdr_entry: *mut ipa3_hdr_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_entry);
    let mut hdr_proc_entry: *mut ipa3_hdr_proc_ctx_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_proc_ctx_entry);
    let mut apps_start_idx: u32 = 0 as u32;
    let mut id: i32 = 0 as i32;
    let mut tbl_user: bool = ((0 as i32)) != 0;
    if ((ip) >= ((((2 as i32)) as u32))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_reset_rt\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d bad param\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_rt\0".as_ptr()) as *const u8), (1953 as i32)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad param\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_rt\0".as_ptr()) as *const u8), (1953 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad param\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_rt\0".as_ptr()) as *const u8), (1953 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((ip) == ((0 as u32))) {
        apps_start_idx = (*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v4_apps_rt_index_lo;
    } else {
        apps_start_idx = (*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v6_apps_rt_index_lo;
    }
    if (ipa3_reset_flt(ip, user_only)) != 0 {
        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_reset_rt\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d fail to reset flt ip=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_rt\0".as_ptr()) as *const u8), (1969 as i32), ip) };
}
 };
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to reset flt ip=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_rt\0".as_ptr()) as *const u8), (1969 as i32), ip);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to reset flt ip=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_rt\0".as_ptr()) as *const u8), (1969 as i32), ip);
                }
            }
        }
    }
    set = (((((((&raw mut (*(ipa3_ctx)).rt_tbl_set)) as *mut ipa3_rt_tbl_set)).wrapping_offset((ip) as isize))) as *mut ipa3_rt_tbl_set);
    rset = (((((((&raw mut (*(ipa3_ctx)).reap_rt_tbl_set)) as *mut ipa3_rt_tbl_set)).wrapping_offset((ip) as isize))) as *mut ipa3_rt_tbl_set);
    mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    {
        (0 as i32);
        if !(ipa3_ctx).is_null() {
            {
                if !((*(ipa3_ctx)).logbuf).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d reset rt ip=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_rt\0".as_ptr()) as *const u8), (1974 as i32), ip);
                }
            }
            {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d reset rt ip=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_rt\0".as_ptr()) as *const u8), (1974 as i32), ip);
                }
            }
        }
    }
    {
        { { let __v: *mut ipa3_rt_tbl = { {
}
((((((((*((((&raw mut (*(set)).head_rt_tbl_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_rt_tbl) }; tbl = __v; __v }; { let __v: *mut ipa3_rt_tbl = { {
}
(((((((((*(tbl)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_rt_tbl) }; tbl_next = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut ipa3_rt_tbl = tbl_next; tbl = __v; __v }; { let __v: *mut ipa3_rt_tbl = { {
}
(((((((((*(tbl_next)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_rt_tbl) }; tbl_next = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(tbl)).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*(set)).head_rt_tbl_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            tbl_user = ((0 as i32)) != 0;
            {
                { { let __v: *mut ipa3_rt_entry = { {
}
((((((((*((((&raw mut (*(tbl)).head_rt_rule_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_rt_entry) }; rule = __v; __v }; { let __v: *mut ipa3_rt_entry = { {
}
(((((((((*(rule)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_rt_entry) }; rule_next = __v; __v } };
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { { let __v: *mut ipa3_rt_entry = rule_next; rule = __v; __v }; { let __v: *mut ipa3_rt_entry = { {
}
(((((((((*(rule_next)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_rt_entry) }; rule_next = __v; __v } }; }
                    if !((!((list_is_head((((((&raw mut (*(rule)).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*(tbl)).head_rt_rule_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_2; }
                    if ((ipa3_id_find((((*(rule)).id) as u32))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
                        (0 as i32);
                        mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
                        return ((14 as i32)).wrapping_neg();
                    }
                    if (*(rule)).ipacm_installed {
                        {
                            (0 as i32);
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d tbl_user %d, tbl-index %d\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_rt\0".as_ptr()) as *const u8), (1988 as i32), ((tbl_user) as i32), (*(tbl)).id);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d tbl_user %d, tbl-index %d\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_rt\0".as_ptr()) as *const u8), (1988 as i32), ((tbl_user) as i32), (*(tbl)).id);
                                    }
                                }
                            }
                        }
                        tbl_user = ((1 as i32)) != 0;
                    }
                    if (((((*(tbl)).idx) == (apps_start_idx))) && ((((*(tbl)).rule_cnt) == ((((1 as i32)) as u32))))) {
                        continue '__kf_loop_2;
                    }
                    if (((!(user_only))) || (((((*(rule)).ipacm_installed) as i32)) != 0)) {
                        if !((*(rule)).hdr).is_null() {
                            hdr_entry = ((ipa3_id_find(((*(rule)).rule).hdr_hdl)) as *mut ipa3_hdr_entry);
                            if (((!(!(hdr_entry).is_null()))) || ((((*(hdr_entry)).cookie) != ((((1468208647 as i32)) as u32))))) {
                                {
                                    { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_reset_rt\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Header already deleted\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_rt\0".as_ptr()) as *const u8), (2006 as i32)) };
}
 };
                                    if !(ipa3_ctx).is_null() {
                                        {
                                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Header already deleted\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_rt\0".as_ptr()) as *const u8), (2006 as i32));
                                            }
                                        }
                                        {
                                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Header already deleted\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_rt\0".as_ptr()) as *const u8), (2006 as i32));
                                            }
                                        }
                                    }
                                }
                                (*(rule)).hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_entry);
                            }
                        } else {
                            if !((*(rule)).proc_ctx).is_null() {
                                hdr_proc_entry = ((ipa3_id_find(((*(rule)).rule).hdr_proc_ctx_hdl)) as *mut ipa3_hdr_proc_ctx_entry);
                                if (((!(!(hdr_proc_entry).is_null()))) || ((((*(hdr_proc_entry)).cookie) != ((((1468208648 as i32)) as u32))))) {
                                    {
                                        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_reset_rt\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Proc entry already deleted\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_rt\0".as_ptr()) as *const u8), (2017 as i32)) };
}
 };
                                        if !(ipa3_ctx).is_null() {
                                            {
                                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Proc entry already deleted\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_rt\0".as_ptr()) as *const u8), (2017 as i32));
                                                }
                                            }
                                            {
                                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Proc entry already deleted\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_rt\0".as_ptr()) as *const u8), (2017 as i32));
                                                }
                                            }
                                        }
                                    }
                                    (*(rule)).proc_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_proc_ctx_entry);
                                }
                            }
                        }
                        { let __lp = ((&raw mut (*(tbl)).rule_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                        list_del((((&raw mut (*(rule)).link)) as *mut list_head));
                        if ((!((*(rule)).hdr).is_null()) && ((!(ipa3_check_idr_if_freed((((*(rule)).hdr) as *mut core::ffi::c_void)))))) {
                            __ipa3_release_hdr((((*((*(rule)).hdr)).id) as u32));
                        } else {
                            if ((!((*(rule)).proc_ctx).is_null()) && ((!(ipa3_check_idr_if_freed((((*(rule)).proc_ctx) as *mut core::ffi::c_void)))))) {
                                __ipa3_release_hdr_proc_ctx((((*((*(rule)).proc_ctx)).id) as u32));
                            }
                        }
                        (*(rule)).cookie = (0 as u32);
                        if (!(((*(rule)).rule_id_valid) != 0)) {
                            idr_remove((*(tbl)).rule_ids, (((*(rule)).rule_id) as u64));
                        }
                        id = (*(rule)).id;
                        kmem_cache_free((*(ipa3_ctx)).rt_rule_cache, ((rule) as *mut core::ffi::c_void));
                        ipa3_id_remove(((id) as u32));
                    }
                }
            }
            if ((ipa3_id_find((((*(tbl)).id) as u32))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
                (0 as i32);
                mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
                return ((14 as i32)).wrapping_neg();
            }
            id = (*(tbl)).id;
            if (((*(tbl)).idx) != (apps_start_idx)) {
                if (((!(user_only))) || ((((tbl_user) as i32)) != 0)) {
                    (*(tbl)).rule_ids = (core::ptr::null_mut::<core::ffi::c_void>() as *mut idr);
                    if ((((((*((((&raw mut (*(tbl)).in_sys)) as *mut bool)).wrapping_offset(((0 as i32)) as isize))) as i32)) != 0) || (((((*((((&raw mut (*(tbl)).in_sys)) as *mut bool)).wrapping_offset(((1 as i32)) as isize))) as i32)) != 0)) {
                        list_move((((&raw mut (*(tbl)).link)) as *mut list_head), (((&raw mut (*(rset)).head_rt_tbl_list)) as *mut list_head));
                        clear_bit((((*(tbl)).idx) as i64), (((((((((&raw mut (*(ipa3_ctx)).rt_idx_bitmap)) as *mut u64)).wrapping_offset((ip) as isize))) as *mut u64)) as *mut u64));
                        { let __lp = ((&raw mut (*(set)).tbl_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                        {
                            (0 as i32);
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rst tbl_idx=%d cnt=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_rt\0".as_ptr()) as *const u8), (2063 as i32), (*(tbl)).idx, (*(set)).tbl_cnt);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rst tbl_idx=%d cnt=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_rt\0".as_ptr()) as *const u8), (2063 as i32), (*(tbl)).idx, (*(set)).tbl_cnt);
                                    }
                                }
                            }
                        }
                    } else {
                        list_del((((&raw mut (*(tbl)).link)) as *mut list_head));
                        { let __lp = ((&raw mut (*(set)).tbl_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                        clear_bit((((*(tbl)).idx) as i64), (((((((((&raw mut (*(ipa3_ctx)).rt_idx_bitmap)) as *mut u64)).wrapping_offset((ip) as isize))) as *mut u64)) as *mut u64));
                        {
                            (0 as i32);
                            if !(ipa3_ctx).is_null() {
                                {
                                    if !((*(ipa3_ctx)).logbuf).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d rst rt tbl_idx=%d tbl_cnt=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_rt\0".as_ptr()) as *const u8), (2070 as i32), (*(tbl)).idx, (*(set)).tbl_cnt);
                                    }
                                }
                                {
                                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rst rt tbl_idx=%d tbl_cnt=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_rt\0".as_ptr()) as *const u8), (2070 as i32), (*(tbl)).idx, (*(set)).tbl_cnt);
                                    }
                                }
                            }
                        }
                        kmem_cache_free((*(ipa3_ctx)).rt_tbl_cache, ((tbl) as *mut core::ffi::c_void));
                    }
                    ipa3_id_remove(((id) as u32));
                }
            }
        }
    }
    if ((((((*((*(ipa3_ctx)).ctrl)).ipa3_commit_rt).unwrap_unchecked())((0 as u32))) != 0) || (((((*((*(ipa3_ctx)).ctrl)).ipa3_commit_rt).unwrap_unchecked())((((1 as i32)) as u32))) != 0)) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_reset_rt\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d fail to commit rt-rule\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_rt\0".as_ptr()) as *const u8), (2083 as i32)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to commit rt-rule\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_rt\0".as_ptr()) as *const u8), (2083 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to commit rt-rule\n\0".as_ptr()) as *const u8), ((b"ipa3_reset_rt\0".as_ptr()) as *const u8), (2083 as i32));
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

// source line 2103
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_get_rt_tbl(mut lookup: *mut ipa_ioc_get_rt_tbl) -> i32 {
    let mut entry: *mut ipa3_rt_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_tbl);
    let mut result: i32 = 0 as i32;
    '__lbl_ret: {
        result = ((14 as i32)).wrapping_neg();
        if ((((lookup) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_get_rt_tbl)))) || ((((*(lookup)).ip) >= ((((2 as i32)) as u32))))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_get_rt_tbl\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d bad param\n\0".as_ptr()) as *const u8), ((b"ipa3_get_rt_tbl\0".as_ptr()) as *const u8), (2109 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad param\n\0".as_ptr()) as *const u8), ((b"ipa3_get_rt_tbl\0".as_ptr()) as *const u8), (2109 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad param\n\0".as_ptr()) as *const u8), ((b"ipa3_get_rt_tbl\0".as_ptr()) as *const u8), (2109 as i32));
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
        (*((((&raw mut (*(lookup)).name)) as *mut u8)).wrapping_offset(((31 as i32)) as isize)) = (0 as u8);
        entry = __ipa3_find_rt_tbl((*(lookup)).ip, (((((&raw mut (*(lookup)).name)) as *mut u8)) as *const u8));
        if ((!(entry).is_null()) && ((((*(entry)).cookie) == ((((1468208645 as i32)) as u32))))) {
            if (((*(entry)).ref_cnt) == ((!((0 as u32))))) {
                {
                    { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"ipa3_get_rt_tbl\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d fail: ref count crossed limit\n\0".as_ptr()) as *const u8), ((b"ipa3_get_rt_tbl\0".as_ptr()) as *const u8), (2117 as i32)) };
}
 };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail: ref count crossed limit\n\0".as_ptr()) as *const u8), ((b"ipa3_get_rt_tbl\0".as_ptr()) as *const u8), (2117 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail: ref count crossed limit\n\0".as_ptr()) as *const u8), ((b"ipa3_get_rt_tbl\0".as_ptr()) as *const u8), (2117 as i32));
                            }
                        }
                    }
                }
                break '__lbl_ret;
            }
            { let __lp = ((&raw mut (*(entry)).ref_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            (*(lookup)).hdl = (((*(entry)).id) as u32);
            if ((((*((*(ipa3_ctx)).ctrl)).ipa3_commit_rt).unwrap_unchecked())((*(lookup)).ip)) != 0 {
                { static mut _rs__2: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"ipa3_get_rt_tbl\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d fail to commit RT tbl\n\0".as_ptr()) as *const u8), ((b"ipa3_get_rt_tbl\0".as_ptr()) as *const u8), (2125 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to commit RT tbl\n\0".as_ptr()) as *const u8), ((b"ipa3_get_rt_tbl\0".as_ptr()) as *const u8), (2125 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to commit RT tbl\n\0".as_ptr()) as *const u8), ((b"ipa3_get_rt_tbl\0".as_ptr()) as *const u8), (2125 as i32));
                        }
                    }
                }
            }
            result = (0 as i32);
        }
    } // label: ret
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    return result;
    0 as i32
}

// source line 2145
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa_put_rt_tbl(mut rt_tbl_hdl: u32) -> i32 {
    let mut entry: *mut ipa3_rt_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_tbl);
    let mut ip: u32 = 0 as u32;
    let mut result: i32 = 0 as i32;
    '__lbl_ret: {
        ip = (((2 as i32)) as u32);
        result = (0 as i32);
        mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
        entry = ((ipa3_id_find(rt_tbl_hdl)) as *mut ipa3_rt_tbl);
        if ((entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_tbl))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa_put_rt_tbl\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d lookup failed\n\0".as_ptr()) as *const u8), ((b"ipa_put_rt_tbl\0".as_ptr()) as *const u8), (2154 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d lookup failed\n\0".as_ptr()) as *const u8), ((b"ipa_put_rt_tbl\0".as_ptr()) as *const u8), (2154 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d lookup failed\n\0".as_ptr()) as *const u8), ((b"ipa_put_rt_tbl\0".as_ptr()) as *const u8), (2154 as i32));
                        }
                    }
                }
            }
            result = ((22 as i32)).wrapping_neg();
            break '__lbl_ret;
        }
        if (((((*(entry)).cookie) != ((((1468208645 as i32)) as u32)))) || ((((*(entry)).ref_cnt) == ((0 as u32))))) {
            {
                { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"ipa_put_rt_tbl\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d bad params\n\0".as_ptr()) as *const u8), ((b"ipa_put_rt_tbl\0".as_ptr()) as *const u8), (2160 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad params\n\0".as_ptr()) as *const u8), ((b"ipa_put_rt_tbl\0".as_ptr()) as *const u8), (2160 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad params\n\0".as_ptr()) as *const u8), ((b"ipa_put_rt_tbl\0".as_ptr()) as *const u8), (2160 as i32));
                        }
                    }
                }
            }
            result = ((22 as i32)).wrapping_neg();
            break '__lbl_ret;
        }
        if (((*(entry)).set) == ((((((((&raw mut (*(ipa3_ctx)).rt_tbl_set)) as *mut ipa3_rt_tbl_set)).wrapping_offset(((0 as i32)) as isize))) as *mut ipa3_rt_tbl_set))) {
            ip = (0 as u32);
        } else {
            if (((*(entry)).set) == ((((((((&raw mut (*(ipa3_ctx)).rt_tbl_set)) as *mut ipa3_rt_tbl_set)).wrapping_offset(((1 as i32)) as isize))) as *mut ipa3_rt_tbl_set))) {
                ip = (((1 as i32)) as u32);
            } else {
                (0 as i32);
                result = ((22 as i32)).wrapping_neg();
                break '__lbl_ret;
            }
        }
        { let __lp = ((&raw mut (*(entry)).ref_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        if (((((*(entry)).ref_cnt) == ((0 as u32)))) && ((((*(entry)).rule_cnt) == ((0 as u32))))) {
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d zero ref_cnt, delete rt tbl (idx=%u)\n\0".as_ptr()) as *const u8), ((b"ipa_put_rt_tbl\0".as_ptr()) as *const u8), (2178 as i32), (*(entry)).idx);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d zero ref_cnt, delete rt tbl (idx=%u)\n\0".as_ptr()) as *const u8), ((b"ipa_put_rt_tbl\0".as_ptr()) as *const u8), (2178 as i32), (*(entry)).idx);
                        }
                    }
                }
            }
            if (__ipa_del_rt_tbl(entry)) != 0 {
                { static mut _rs__2: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"ipa_put_rt_tbl\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d fail to del RT tbl\n\0".as_ptr()) as *const u8), ((b"ipa_put_rt_tbl\0".as_ptr()) as *const u8), (2180 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to del RT tbl\n\0".as_ptr()) as *const u8), ((b"ipa_put_rt_tbl\0".as_ptr()) as *const u8), (2180 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to del RT tbl\n\0".as_ptr()) as *const u8), ((b"ipa_put_rt_tbl\0".as_ptr()) as *const u8), (2180 as i32));
                        }
                    }
                }
            }
            if ((((*((*(ipa3_ctx)).ctrl)).ipa3_commit_rt).unwrap_unchecked())(ip)) != 0 {
                { static mut _rs__3: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__3))) as *mut ratelimit_state), ((b"ipa_put_rt_tbl\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d fail to commit RT tbl\n\0".as_ptr()) as *const u8), ((b"ipa_put_rt_tbl\0".as_ptr()) as *const u8), (2183 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to commit RT tbl\n\0".as_ptr()) as *const u8), ((b"ipa_put_rt_tbl\0".as_ptr()) as *const u8), (2183 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to commit RT tbl\n\0".as_ptr()) as *const u8), ((b"ipa_put_rt_tbl\0".as_ptr()) as *const u8), (2183 as i32));
                        }
                    }
                }
            }
        }
        result = (0 as i32);
    } // label: ret
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    return result;
    0 as i32
}

// source line 2195
unsafe extern "C" fn __ipa_mdfy_rt_rule(mut rtrule: *mut ipa_rt_rule_mdfy_i) -> i32 {
    let mut entry: *mut ipa3_rt_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_entry);
    let mut hdr: *mut ipa3_hdr_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_entry);
    let mut proc_ctx: *mut ipa3_hdr_proc_ctx_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_proc_ctx_entry);
    let mut hdr_entry: *mut ipa3_hdr_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_entry);
    let mut hdr_proc_entry: *mut ipa3_hdr_proc_ctx_entry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_proc_ctx_entry);
    '__lbl_error: {
        hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_entry);
        proc_ctx = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_hdr_proc_ctx_entry);
        if (__ipa_rt_validate_hndls((((((&raw mut (*(rtrule)).rule)) as *mut ipa_rt_rule_i)) as *const ipa_rt_rule_i), (((&raw mut (hdr))) as *mut *mut ipa3_hdr_entry), (((&raw mut (proc_ctx))) as *mut *mut ipa3_hdr_proc_ctx_entry))) != 0 {
            break '__lbl_error;
        }
        entry = ((ipa3_id_find((*(rtrule)).rt_rule_hdl)) as *mut ipa3_rt_entry);
        if ((entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_entry))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"__ipa_mdfy_rt_rule\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d lookup failed\n\0".as_ptr()) as *const u8), ((b"__ipa_mdfy_rt_rule\0".as_ptr()) as *const u8), (2208 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d lookup failed\n\0".as_ptr()) as *const u8), ((b"__ipa_mdfy_rt_rule\0".as_ptr()) as *const u8), (2208 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d lookup failed\n\0".as_ptr()) as *const u8), ((b"__ipa_mdfy_rt_rule\0".as_ptr()) as *const u8), (2208 as i32));
                        }
                    }
                }
            }
            break '__lbl_error;
        }
        if (((*(entry)).cookie) != ((((1468208644 as i32)) as u32))) {
            {
                { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"__ipa_mdfy_rt_rule\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d bad params\n\0".as_ptr()) as *const u8), ((b"__ipa_mdfy_rt_rule\0".as_ptr()) as *const u8), (2213 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad params\n\0".as_ptr()) as *const u8), ((b"__ipa_mdfy_rt_rule\0".as_ptr()) as *const u8), (2213 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad params\n\0".as_ptr()) as *const u8), ((b"__ipa_mdfy_rt_rule\0".as_ptr()) as *const u8), (2213 as i32));
                        }
                    }
                }
            }
            break '__lbl_error;
        }
        if (((!(ipa3_check_idr_if_freed(((entry) as *mut core::ffi::c_void))))) && ((!((strcmp((((((&raw mut (*((*(entry)).tbl)).name)) as *mut u8)) as *const u8), ((b"ipa_dflt_rt\0".as_ptr()) as *const u8))) != 0)))) {
            {
                { static mut _rs__2: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"__ipa_mdfy_rt_rule\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Default tbl rule cannot be modified\n\0".as_ptr()) as *const u8), ((b"__ipa_mdfy_rt_rule\0".as_ptr()) as *const u8), (2219 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Default tbl rule cannot be modified\n\0".as_ptr()) as *const u8), ((b"__ipa_mdfy_rt_rule\0".as_ptr()) as *const u8), (2219 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Default tbl rule cannot be modified\n\0".as_ptr()) as *const u8), ((b"__ipa_mdfy_rt_rule\0".as_ptr()) as *const u8), (2219 as i32));
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        if !((*(entry)).hdr).is_null() {
            hdr_entry = ((ipa3_id_find(((*(entry)).rule).hdr_hdl)) as *mut ipa3_hdr_entry);
            if (((((!(!(hdr_entry).is_null()))) || ((((*(hdr_entry)).cookie) != ((((1468208647 as i32)) as u32)))))) || ((((ipa3_check_idr_if_freed((((*(entry)).hdr) as *mut core::ffi::c_void))) as i32)) != 0)) {
                {
                    { static mut _rs__3: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__3))) as *mut ratelimit_state), ((b"__ipa_mdfy_rt_rule\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Header entry already deleted\n\0".as_ptr()) as *const u8), ((b"__ipa_mdfy_rt_rule\0".as_ptr()) as *const u8), (2230 as i32)) };
}
 };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Header entry already deleted\n\0".as_ptr()) as *const u8), ((b"__ipa_mdfy_rt_rule\0".as_ptr()) as *const u8), (2230 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Header entry already deleted\n\0".as_ptr()) as *const u8), ((b"__ipa_mdfy_rt_rule\0".as_ptr()) as *const u8), (2230 as i32));
                            }
                        }
                    }
                }
                return ((1 as i32)).wrapping_neg();
            }
        } else {
            if !((*(entry)).proc_ctx).is_null() {
                hdr_proc_entry = ((ipa3_id_find(((*(entry)).rule).hdr_proc_ctx_hdl)) as *mut ipa3_hdr_proc_ctx_entry);
                if (((((!(!(hdr_proc_entry).is_null()))) || ((((*(hdr_proc_entry)).cookie) != ((((1468208648 as i32)) as u32)))))) || ((((ipa3_check_idr_if_freed((((*(entry)).proc_ctx) as *mut core::ffi::c_void))) as i32)) != 0)) {
                    {
                        { static mut _rs__4: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__4))) as *mut ratelimit_state), ((b"__ipa_mdfy_rt_rule\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Proc header entry already deleted\n\0".as_ptr()) as *const u8), ((b"__ipa_mdfy_rt_rule\0".as_ptr()) as *const u8), (2238 as i32)) };
}
 };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Proc header entry already deleted\n\0".as_ptr()) as *const u8), ((b"__ipa_mdfy_rt_rule\0".as_ptr()) as *const u8), (2238 as i32));
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Proc header entry already deleted\n\0".as_ptr()) as *const u8), ((b"__ipa_mdfy_rt_rule\0".as_ptr()) as *const u8), (2238 as i32));
                                }
                            }
                        }
                    }
                    return ((1 as i32)).wrapping_neg();
                }
            }
        }
        if !((*(entry)).hdr).is_null() {
            { let __lp = ((&raw mut (*((*(entry)).hdr)).ref_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        } else {
            if !((*(entry)).proc_ctx).is_null() {
                { let __lp = ((&raw mut (*((*(entry)).proc_ctx)).ref_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            }
        }
        (*(entry)).rule = (*(rtrule)).rule;
        (*(entry)).hdr = hdr;
        (*(entry)).proc_ctx = proc_ctx;
        if !((*(entry)).hdr).is_null() {
            { let __lp = ((&raw mut (*((*(entry)).hdr)).ref_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
        if !((*(entry)).proc_ctx).is_null() {
            { let __lp = ((&raw mut (*((*(entry)).proc_ctx)).ref_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        }
        (*(entry)).hw_len = (0 as u32);
        (*(entry)).prio = (0 as u16);
        if (((*(rtrule)).rule).enable_stats) != 0 {
            (*(entry)).cnt_idx = ((*(rtrule)).rule).cnt_idx;
        } else {
            (*(entry)).cnt_idx = (0 as u8);
        }
        return (0 as i32);
    } // label: error
    return ((1 as i32)).wrapping_neg();
    0 as i32
}

// source line 2277
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_mdfy_rt_rule(mut hdls: *mut ipa_ioc_mdfy_rt_rule) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut result: i32 = 0 as i32;
    let mut rule: ipa_rt_rule_mdfy_i = core::mem::zeroed::<ipa_rt_rule_mdfy_i>();
    '__lbl_bail: {
        if ((((((hdls) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_mdfy_rt_rule)))) || ((((((*(hdls)).num_rules) as i32)) == ((0 as i32)))))) || ((((*(hdls)).ip) >= ((((2 as i32)) as u32))))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_mdfy_rt_rule\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d bad param\n\0".as_ptr()) as *const u8), ((b"ipa3_mdfy_rt_rule\0".as_ptr()) as *const u8), (2284 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad param\n\0".as_ptr()) as *const u8), ((b"ipa3_mdfy_rt_rule\0".as_ptr()) as *const u8), (2284 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad param\n\0".as_ptr()) as *const u8), ((b"ipa3_mdfy_rt_rule\0".as_ptr()) as *const u8), (2284 as i32));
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
                    (((*((((&raw mut (*(hdls)).rules)) as *mut ipa_rt_rule_mdfy)).wrapping_offset((i) as isize))).rule).hashable = (0 as u8);
                }
                __ipa_convert_rt_mdfy_in((*((((&raw mut (*(hdls)).rules)) as *mut ipa_rt_rule_mdfy)).wrapping_offset((i) as isize)), (((&raw mut (rule))) as *mut ipa_rt_rule_mdfy_i));
                if (__ipa_mdfy_rt_rule((((&raw mut (rule))) as *mut ipa_rt_rule_mdfy_i))) != 0 {
                    {
                        { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"ipa3_mdfy_rt_rule\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d failed to mdfy rt rule %i\n\0".as_ptr()) as *const u8), ((b"ipa3_mdfy_rt_rule\0".as_ptr()) as *const u8), (2295 as i32), i) };
}
 };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to mdfy rt rule %i\n\0".as_ptr()) as *const u8), ((b"ipa3_mdfy_rt_rule\0".as_ptr()) as *const u8), (2295 as i32), i);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to mdfy rt rule %i\n\0".as_ptr()) as *const u8), ((b"ipa3_mdfy_rt_rule\0".as_ptr()) as *const u8), (2295 as i32), i);
                                }
                            }
                        }
                    }
                    ((*((((&raw mut (*(hdls)).rules)) as *mut ipa_rt_rule_mdfy)).wrapping_offset((i) as isize))).status = ((1 as i32)).wrapping_neg();
                } else {
                    ((*((((&raw mut (*(hdls)).rules)) as *mut ipa_rt_rule_mdfy)).wrapping_offset((i) as isize))).status = (0 as i32);
                    __ipa_convert_rt_mdfy_out(rule, (((((((&raw mut (*(hdls)).rules)) as *mut ipa_rt_rule_mdfy)).wrapping_offset((i) as isize))) as *mut ipa_rt_rule_mdfy));
                }
            }
        }
        if ((*(hdls)).commit) != 0 {
            if ((((*((*(ipa3_ctx)).ctrl)).ipa3_commit_rt).unwrap_unchecked())((*(hdls)).ip)) != 0 {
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

// source line 2323
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_mdfy_rt_rule_v2(mut hdls: *mut ipa_ioc_mdfy_rt_rule_v2) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut result: i32 = 0 as i32;
    '__lbl_bail: {
        if ((((((hdls) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_ioc_mdfy_rt_rule_v2)))) || ((((((*(hdls)).num_rules) as i32)) == ((0 as i32)))))) || ((((*(hdls)).ip) >= ((((2 as i32)) as u32))))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_mdfy_rt_rule_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d bad param\n\0".as_ptr()) as *const u8), ((b"ipa3_mdfy_rt_rule_v2\0".as_ptr()) as *const u8), (2329 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad param\n\0".as_ptr()) as *const u8), ((b"ipa3_mdfy_rt_rule_v2\0".as_ptr()) as *const u8), (2329 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad param\n\0".as_ptr()) as *const u8), ((b"ipa3_mdfy_rt_rule_v2\0".as_ptr()) as *const u8), (2329 as i32));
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
                    (((*((((*(hdls)).rules) as *mut ipa_rt_rule_mdfy_i)).wrapping_offset((i) as isize))).rule).hashable = (0 as u8);
                }
                if (__ipa_mdfy_rt_rule((((((((*(hdls)).rules) as *mut ipa_rt_rule_mdfy_i)).wrapping_offset((i) as isize))) as *mut ipa_rt_rule_mdfy_i))) != 0 {
                    {
                        { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"ipa3_mdfy_rt_rule_v2\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d failed to mdfy rt rule %i\n\0".as_ptr()) as *const u8), ((b"ipa3_mdfy_rt_rule_v2\0".as_ptr()) as *const u8), (2341 as i32), i) };
}
 };
                        if !(ipa3_ctx).is_null() {
                            {
                                if !((*(ipa3_ctx)).logbuf).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to mdfy rt rule %i\n\0".as_ptr()) as *const u8), ((b"ipa3_mdfy_rt_rule_v2\0".as_ptr()) as *const u8), (2341 as i32), i);
                                }
                            }
                            {
                                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to mdfy rt rule %i\n\0".as_ptr()) as *const u8), ((b"ipa3_mdfy_rt_rule_v2\0".as_ptr()) as *const u8), (2341 as i32), i);
                                }
                            }
                        }
                    }
                    ((*((((*(hdls)).rules) as *mut ipa_rt_rule_mdfy_i)).wrapping_offset((i) as isize))).status = ((1 as i32)).wrapping_neg();
                } else {
                    ((*((((*(hdls)).rules) as *mut ipa_rt_rule_mdfy_i)).wrapping_offset((i) as isize))).status = (0 as i32);
                }
            }
        }
        if ((*(hdls)).commit) != 0 {
            if ((((*((*(ipa3_ctx)).ctrl)).ipa3_commit_rt).unwrap_unchecked())((*(hdls)).ip)) != 0 {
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

// source line 2372
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_set_rt_tuple_mask(mut tbl_idx: i32, mut tuple: *mut ipahal_reg_hash_tuple) -> i32 {
    if (!(!(tuple).is_null())) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_set_rt_tuple_mask\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d bad tuple\n\0".as_ptr()) as *const u8), ((b"ipa3_set_rt_tuple_mask\0".as_ptr()) as *const u8), (2375 as i32)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad tuple\n\0".as_ptr()) as *const u8), ((b"ipa3_set_rt_tuple_mask\0".as_ptr()) as *const u8), (2375 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad tuple\n\0".as_ptr()) as *const u8), ((b"ipa3_set_rt_tuple_mask\0".as_ptr()) as *const u8), (2375 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((((((tbl_idx) as u32)) >= ({ let mut __UNIQUE_ID_x__937: u32 = (*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v6_rt_num_index;
let mut __UNIQUE_ID_y__938: u32 = (*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v4_rt_num_index;
{
    {
    }
}
(if ((__UNIQUE_ID_x__937) > (__UNIQUE_ID_y__938)) { __UNIQUE_ID_x__937 } else { __UNIQUE_ID_y__938 }) }))) || (((tbl_idx) < ((0 as i32))))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_set_rt_tuple_mask\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d bad table index\n\0".as_ptr()) as *const u8), ((b"ipa3_set_rt_tuple_mask\0".as_ptr()) as *const u8), (2383 as i32)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad table index\n\0".as_ptr()) as *const u8), ((b"ipa3_set_rt_tuple_mask\0".as_ptr()) as *const u8), (2383 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad table index\n\0".as_ptr()) as *const u8), ((b"ipa3_set_rt_tuple_mask\0".as_ptr()) as *const u8), (2383 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((((((tbl_idx) as u32)) >= ((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v4_modem_rt_index_lo))) && (((((tbl_idx) as u32)) <= ((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v4_modem_rt_index_hi)))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_set_rt_tuple_mask\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d cannot configure modem v4 rt tuple by AP\n\0".as_ptr()) as *const u8), ((b"ipa3_set_rt_tuple_mask\0".as_ptr()) as *const u8), (2389 as i32)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d cannot configure modem v4 rt tuple by AP\n\0".as_ptr()) as *const u8), ((b"ipa3_set_rt_tuple_mask\0".as_ptr()) as *const u8), (2389 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d cannot configure modem v4 rt tuple by AP\n\0".as_ptr()) as *const u8), ((b"ipa3_set_rt_tuple_mask\0".as_ptr()) as *const u8), (2389 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((((((tbl_idx) as u32)) >= ((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v6_modem_rt_index_lo))) && (((((tbl_idx) as u32)) <= ((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v6_modem_rt_index_hi)))) {
        {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_set_rt_tuple_mask\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d cannot configure modem v6 rt tuple by AP\n\0".as_ptr()) as *const u8), ((b"ipa3_set_rt_tuple_mask\0".as_ptr()) as *const u8), (2395 as i32)) };
}
 };
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d cannot configure modem v6 rt tuple by AP\n\0".as_ptr()) as *const u8), ((b"ipa3_set_rt_tuple_mask\0".as_ptr()) as *const u8), (2395 as i32));
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d cannot configure modem v6 rt tuple by AP\n\0".as_ptr()) as *const u8), ((b"ipa3_set_rt_tuple_mask\0".as_ptr()) as *const u8), (2395 as i32));
                    }
                }
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(ipa3_ctx)).ipa_hw_type) >= ((((21 as i32)) as u32))) {
        let mut cache_tuple: ipahal_reg_fltrt_cache_tuple = core::mem::zeroed::<ipahal_reg_fltrt_cache_tuple>();
        ipahal_read_reg_n_fields((((142 as i32)) as u32), ((tbl_idx) as u32), (((((&raw mut (cache_tuple))) as *mut ipahal_reg_fltrt_cache_tuple)) as *mut core::ffi::c_void));
        (cache_tuple).tuple = (*(tuple));
        ipahal_write_reg_n_fields((((142 as i32)) as u32), ((tbl_idx) as u32), (((((&raw mut (cache_tuple))) as *mut ipahal_reg_fltrt_cache_tuple)) as *const core::ffi::c_void));
    } else {
        let mut hash_tuple: ipahal_reg_fltrt_hash_tuple = core::mem::zeroed::<ipahal_reg_fltrt_hash_tuple>();
        ipahal_read_reg_n_fields((((75 as i32)) as u32), ((tbl_idx) as u32), (((((&raw mut (hash_tuple))) as *mut ipahal_reg_fltrt_hash_tuple)) as *mut core::ffi::c_void));
        (hash_tuple).rt = (*(tuple));
        ipahal_write_reg_n_fields((((75 as i32)) as u32), ((tbl_idx) as u32), (((((&raw mut (hash_tuple))) as *mut ipahal_reg_fltrt_hash_tuple)) as *const core::ffi::c_void));
    }
    return (0 as i32);
}

// source line 2437
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_rt_read_tbl_from_hw(mut tbl_idx: u32, mut ip_type: u32, mut hashable: bool, mut entry: *mut ipahal_rt_rule_entry, mut num_entry: *mut i32) -> i32 {
    let mut ipa_sram_mmio: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut hdr_base_ofst: u64 = 0 as u64;
    let mut res: i32 = 0 as i32;
    let mut tbl_addr: u64 = 0 as u64;
    let mut is_sys: bool = false;
    let mut sys_tbl_mem: *mut ipa_mem_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa_mem_buffer);
    let mut rule_addr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rule_idx: i32 = 0 as i32;
    let mut set: *mut ipa3_rt_tbl_set = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_tbl_set);
    let mut tbl: *mut ipa3_rt_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_tbl);
    '__lbl_bail: {
        res = (0 as i32);
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d tbl_idx=%d ip_t=%d hash=%d entry=0x%pK num_entry=0x%pK\n\0".as_ptr()) as *const u8), ((b"ipa3_rt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2450 as i32), tbl_idx, ip_type, ((hashable) as i32), entry, num_entry);
                }
            }
        }
        if (((((hashable) as i32)) != 0) && (((((*(ipa3_ctx)).ipa_fltrt_not_hashable) as i32)) != 0)) {
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Reading hashable rules not supported\n\0".as_ptr()) as *const u8), ((b"ipa3_rt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2457 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Reading hashable rules not supported\n\0".as_ptr()) as *const u8), ((b"ipa3_rt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2457 as i32));
                        }
                    }
                }
            }
            (*(num_entry)) = (0 as i32);
            return (0 as i32);
        }
        if ((((ip_type) == ((0 as u32)))) && (((tbl_idx) >= ((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v4_rt_num_index)))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_rt_read_tbl_from_hw\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Invalid params\n\0".as_ptr()) as *const u8), ((b"ipa3_rt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2463 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Invalid params\n\0".as_ptr()) as *const u8), ((b"ipa3_rt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2463 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Invalid params\n\0".as_ptr()) as *const u8), ((b"ipa3_rt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2463 as i32));
                        }
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        if ((((ip_type) == ((((1 as i32)) as u32)))) && (((tbl_idx) >= ((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v6_rt_num_index)))) {
            {
                { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"ipa3_rt_read_tbl_from_hw\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d Invalid params\n\0".as_ptr()) as *const u8), ((b"ipa3_rt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2468 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Invalid params\n\0".as_ptr()) as *const u8), ((b"ipa3_rt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2468 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Invalid params\n\0".as_ptr()) as *const u8), ((b"ipa3_rt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2468 as i32));
                        }
                    }
                }
            }
            return ((14 as i32)).wrapping_neg();
        }
        ipa_sram_mmio = __ioremap_prot((((((((*(ipa3_ctx)).ipa_wrapper_base).wrapping_add((*((*(ipa3_ctx)).ctrl)).ipa_reg_base_ofst))).wrapping_add(ipahal_get_reg_n_ofst((((64 as i32)) as u32), (({ let __a: i32 = (((*(ipa3_ctx)).smem_restricted_bytes) as i32); let __b: i32 = (4 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32))))) as u64), (((*(ipa3_ctx)).smem_sz) as u64), { let mut __init: pgprot_t = core::mem::zeroed();
__init.pgprot = (((((((((((((((3 as u64)) | ((if (((arm64_use_ng_mappings) as i32)) != 0 { (2048 as u64) } else { (0 as u64) })))) | ((768 as u64)))) | ((1024 as u64)))) | ((9007199254740992 as u64)))) | ((18014398509481984 as u64)))) | ((2251799813685248 as u64)))) | ((16 as u64)));
__init });
        if (!(!(ipa_sram_mmio).is_null())) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d fail to ioremap IPA SRAM\n\0".as_ptr()) as *const u8), ((b"ipa3_rt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2479 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d fail to ioremap IPA SRAM\n\0".as_ptr()) as *const u8), ((b"ipa3_rt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2479 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d fail to ioremap IPA SRAM\n\0".as_ptr()) as *const u8), ((b"ipa3_rt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2479 as i32));
                        }
                    }
                }
            }
            return ((12 as i32)).wrapping_neg();
        }
        memset(((entry) as *mut core::ffi::c_void), (0 as i32), (((224u64)).wrapping_mul((((*(num_entry))) as u64))));
        if hashable {
            if ((ip_type) == ((0 as u32))) {
                hdr_base_ofst = (((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v4_rt_hash_ofst) as u64);
            } else {
                hdr_base_ofst = (((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v6_rt_hash_ofst) as u64);
            }
        } else {
            if ((ip_type) == ((0 as u32))) {
                hdr_base_ofst = (((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v4_rt_nhash_ofst) as u64);
            } else {
                hdr_base_ofst = (((*((*((*(ipa3_ctx)).ctrl)).mem_partition)).v6_rt_nhash_ofst) as u64);
            }
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d hdr_base_ofst=0x%llx\n\0".as_ptr()) as *const u8), ((b"ipa3_rt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2500 as i32), hdr_base_ofst);
                }
            }
        }
        res = ipahal_fltrt_read_addr_from_hdr((((ipa_sram_mmio) as *mut u8).wrapping_offset((hdr_base_ofst) as isize) as *mut core::ffi::c_void), tbl_idx, (((&raw mut (tbl_addr))) as *mut u64), (((&raw mut (is_sys))) as *mut bool));
        if (res) != 0 {
            {
                { {
}
_printk(((b"\x013ipa %s:%d failed to read table address from header structure\n\0".as_ptr()) as *const u8), ((b"ipa3_rt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2505 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed to read table address from header structure\n\0".as_ptr()) as *const u8), ((b"ipa3_rt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2505 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed to read table address from header structure\n\0".as_ptr()) as *const u8), ((b"ipa3_rt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2505 as i32));
                        }
                    }
                }
            }
            break '__lbl_bail;
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rt tbl %d: tbl_addr=0x%llx is_sys=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_rt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2509 as i32), tbl_idx, tbl_addr, ((is_sys) as i32));
                }
            }
        }
        if (!((tbl_addr) != 0)) {
            {
                { {
}
_printk(((b"\x013ipa %s:%d invalid rt tbl addr\n\0".as_ptr()) as *const u8), ((b"ipa3_rt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2511 as i32)) };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d invalid rt tbl addr\n\0".as_ptr()) as *const u8), ((b"ipa3_rt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2511 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d invalid rt tbl addr\n\0".as_ptr()) as *const u8), ((b"ipa3_rt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2511 as i32));
                        }
                    }
                }
            }
            res = ((14 as i32)).wrapping_neg();
            break '__lbl_bail;
        }
        if is_sys {
            set = (((((((&raw mut (*(ipa3_ctx)).rt_tbl_set)) as *mut ipa3_rt_tbl_set)).wrapping_offset((ip_type) as isize))) as *mut ipa3_rt_tbl_set);
            rule_addr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
            {
                tbl = { {
}
((((((((*((((&raw mut (*(set)).head_rt_tbl_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_rt_tbl) };
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut ipa3_rt_tbl = { {
}
(((((((((*(tbl)).link).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut ipa3_rt_tbl) }; tbl = __v; __v }; }
                    if !((!((list_is_head((((((&raw mut (*(tbl)).link)) as *mut list_head)) as *const list_head), (((((&raw mut (*(set)).head_rt_tbl_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                    if (((*(tbl)).idx) == (tbl_idx)) {
                        sys_tbl_mem = (((((((&raw mut (*(tbl)).curr_mem)) as *mut ipa_mem_buffer)).wrapping_offset(((if (((hashable) as i32)) != 0 { (0 as i32) } else { (1 as i32) })) as isize))) as *mut ipa_mem_buffer);
                        if ((((*(sys_tbl_mem)).phys_base) != 0) && ((((*(sys_tbl_mem)).phys_base) != (tbl_addr)))) {
                            {
                                { {
}
_printk(((b"\x013ipa %s:%d mismatch:parsed=%llx sw=%pad\n\0".as_ptr()) as *const u8), ((b"ipa3_rt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2532 as i32), tbl_addr, (((&raw mut (*(sys_tbl_mem)).phys_base)) as *mut u64)) };
                                if !(ipa3_ctx).is_null() {
                                    {
                                        if !((*(ipa3_ctx)).logbuf).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d mismatch:parsed=%llx sw=%pad\n\0".as_ptr()) as *const u8), ((b"ipa3_rt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2532 as i32), tbl_addr, (((&raw mut (*(sys_tbl_mem)).phys_base)) as *mut u64));
                                        }
                                    }
                                    {
                                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d mismatch:parsed=%llx sw=%pad\n\0".as_ptr()) as *const u8), ((b"ipa3_rt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2532 as i32), tbl_addr, (((&raw mut (*(sys_tbl_mem)).phys_base)) as *mut u64));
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
                    }
                }
            }
        } else {
            rule_addr = ((((((((ipa_sram_mmio) as *mut u8).wrapping_offset((hdr_base_ofst) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((tbl_addr) as isize) as *mut core::ffi::c_void)) as *mut u8);
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                if !((*(ipa3_ctx)).logbuf_low).is_null() {
                    ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d First rule addr 0x%pK\n\0".as_ptr()) as *const u8), ((b"ipa3_rt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2544 as i32), rule_addr);
                }
            }
        }
        if (!(!(rule_addr).is_null())) {
            (*(num_entry)) = (0 as i32);
            break '__lbl_bail;
        }
        rule_idx = (0 as i32);
        '__kf_loop_2: while ((rule_idx) < ((*(num_entry)))) {
            res = ipahal_rt_parse_hw_rule(rule_addr, ((((entry).wrapping_offset((rule_idx) as isize))) as *mut ipahal_rt_rule_entry));
            if (res) != 0 {
                {
                    { {
}
_printk(((b"\x013ipa %s:%d failed parsing rt rule\n\0".as_ptr()) as *const u8), ((b"ipa3_rt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2556 as i32)) };
                    if !(ipa3_ctx).is_null() {
                        {
                            if !((*(ipa3_ctx)).logbuf).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d failed parsing rt rule\n\0".as_ptr()) as *const u8), ((b"ipa3_rt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2556 as i32));
                            }
                        }
                        {
                            if !((*(ipa3_ctx)).logbuf_low).is_null() {
                                ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d failed parsing rt rule\n\0".as_ptr()) as *const u8), ((b"ipa3_rt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2556 as i32));
                            }
                        }
                    }
                }
                break '__lbl_bail;
            }
            {
                (0 as i32);
                if !(ipa3_ctx).is_null() {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d rule_size=%d\n\0".as_ptr()) as *const u8), ((b"ipa3_rt_read_tbl_from_hw\0".as_ptr()) as *const u8), (2560 as i32), ((*(entry).wrapping_offset((rule_idx) as isize))).rule_size);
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
    return res;
    0 as i32
}

// source line 2581
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ipa3_set_nat_conn_track_exc_rt_tbl(mut rt_tbl_hdl: u32, mut ip: u32) -> i32 {
    let mut entry: *mut ipa3_rt_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_tbl);
    let mut result: i32 = 0 as i32;
    '__lbl_ret: {
        result = (0 as i32);
        if ((((((ip) != ((0 as u32)))) && (((ip) != ((((1 as i32)) as u32)))))) || ((((*(ipa3_ctx)).ipa_hw_type) < ((((24 as i32)) as u32))))) {
            {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"ipa3_set_nat_conn_track_exc_rt_tbl\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d bad params: %d,\n\0".as_ptr()) as *const u8), ((b"ipa3_set_nat_conn_track_exc_rt_tbl\0".as_ptr()) as *const u8), (2588 as i32), ip) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad params: %d,\n\0".as_ptr()) as *const u8), ((b"ipa3_set_nat_conn_track_exc_rt_tbl\0".as_ptr()) as *const u8), (2588 as i32), ip);
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad params: %d,\n\0".as_ptr()) as *const u8), ((b"ipa3_set_nat_conn_track_exc_rt_tbl\0".as_ptr()) as *const u8), (2588 as i32), ip);
                        }
                    }
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
        entry = ((ipa3_id_find(rt_tbl_hdl)) as *mut ipa3_rt_tbl);
        if ((entry) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ipa3_rt_tbl))) {
            {
                { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"ipa3_set_nat_conn_track_exc_rt_tbl\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d lookup failed\n\0".as_ptr()) as *const u8), ((b"ipa3_set_nat_conn_track_exc_rt_tbl\0".as_ptr()) as *const u8), (2595 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d lookup failed\n\0".as_ptr()) as *const u8), ((b"ipa3_set_nat_conn_track_exc_rt_tbl\0".as_ptr()) as *const u8), (2595 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d lookup failed\n\0".as_ptr()) as *const u8), ((b"ipa3_set_nat_conn_track_exc_rt_tbl\0".as_ptr()) as *const u8), (2595 as i32));
                        }
                    }
                }
            }
            result = ((22 as i32)).wrapping_neg();
            break '__lbl_ret;
        }
        if (((((*(entry)).cookie) != ((((1468208645 as i32)) as u32)))) || ((((*(entry)).ref_cnt) == ((0 as u32))))) {
            {
                { static mut _rs__2: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"ipa3_set_nat_conn_track_exc_rt_tbl\0".as_ptr()) as *const u8))) != 0 {
    { {
}
_printk(((b"\x013ipa %s:%d bad params\n\0".as_ptr()) as *const u8), ((b"ipa3_set_nat_conn_track_exc_rt_tbl\0".as_ptr()) as *const u8), (2601 as i32)) };
}
 };
                if !(ipa3_ctx).is_null() {
                    {
                        if !((*(ipa3_ctx)).logbuf).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d bad params\n\0".as_ptr()) as *const u8), ((b"ipa3_set_nat_conn_track_exc_rt_tbl\0".as_ptr()) as *const u8), (2601 as i32));
                        }
                    }
                    {
                        if !((*(ipa3_ctx)).logbuf_low).is_null() {
                            ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d bad params\n\0".as_ptr()) as *const u8), ((b"ipa3_set_nat_conn_track_exc_rt_tbl\0".as_ptr()) as *const u8), (2601 as i32));
                        }
                    }
                }
            }
            result = ((22 as i32)).wrapping_neg();
            break '__lbl_ret;
        }
        if ((ip) == ((0 as u32))) {
            ipahal_write_reg_mn((((164 as i32)) as u32), (0 as u32), (0 as u32), (*(entry)).idx);
        } else {
            ipahal_write_reg_mn((((165 as i32)) as u32), (0 as u32), (0 as u32), (*(entry)).idx);
        }
        {
            (0 as i32);
            if !(ipa3_ctx).is_null() {
                {
                    if !((*(ipa3_ctx)).logbuf).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf, ((b"ipa %s:%d Set exception routing table for %d, ID: %d\0".as_ptr()) as *const u8), ((b"ipa3_set_nat_conn_track_exc_rt_tbl\0".as_ptr()) as *const u8), (2613 as i32), ip, (*(entry)).idx);
                    }
                }
                {
                    if !((*(ipa3_ctx)).logbuf_low).is_null() {
                        ipc_log_string((*(ipa3_ctx)).logbuf_low, ((b"ipa %s:%d Set exception routing table for %d, ID: %d\0".as_ptr()) as *const u8), ((b"ipa3_set_nat_conn_track_exc_rt_tbl\0".as_ptr()) as *const u8), (2613 as i32), ip, (*(entry)).idx);
                    }
                }
            }
        }
        result = (0 as i32);
    } // label: ret
    mutex_unlock((((&raw mut (*(ipa3_ctx)).lock)) as *mut mutex));
    return result;
    0 as i32
}

