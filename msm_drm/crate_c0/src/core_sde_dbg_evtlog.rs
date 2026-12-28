// ===========================================================================
// LAYER 1: Module Core Logic — sde_dbg_evtlog
// Source: qcom/opensource/display-drivers/msm/sde_dbg_evtlog.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_drm_c0_t52_trace_sde_evtlog"]
    fn trace_sde_evtlog(tag: *const u8, tag_id: u32, cnt: u32, data: *mut u32);
}

// source line 29
unsafe extern "C" fn _sde_evtlog_is_filtered_no_lock(mut evtlog: *mut sde_dbg_evtlog, mut str: *const u8) -> bool {
    let mut filter_node: *mut sde_evtlog_filter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_evtlog_filter);
    let mut len: u64 = 0 as u64;
    let mut rc: bool = false;
    if (!(!(str).is_null())) {
        return ((1 as i32)) != 0;
    }
    len = strlen(str);
    rc = (!((list_empty((((((&raw mut (*(evtlog)).filter_list)) as *mut list_head)) as *const list_head))) != 0));
    {
        filter_node = { {
}
((((((((*((((&raw mut (*(evtlog)).filter_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_evtlog_filter) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut sde_evtlog_filter = { {
}
(((((((((*(filter_node)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_evtlog_filter) }; filter_node = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(filter_node)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(evtlog)).filter_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if !(strnstr(str, (((((&raw mut (*(filter_node)).filter)) as *mut u8)) as *const u8), len)).is_null() {
                rc = ((0 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    return rc;
}

// source line 55
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_evtlog_is_enabled(mut evtlog: *mut sde_dbg_evtlog, mut flag: u32) -> bool {
    return ((!(evtlog).is_null()) && (((((*(evtlog)).enable) & (flag))) != 0));
}

// source line 60
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_evtlog_log(mut evtlog: *mut sde_dbg_evtlog, mut name: *const u8, mut line: i32, mut flag: i32, mut __kforge_va: ...) {
    let mut i: i32 = 0 as i32;
    let mut val: i32 = (0 as i32);
    let mut args: __va_list = core::mem::zeroed::<__va_list>();
    let mut log: *mut sde_dbg_evtlog_log = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dbg_evtlog_log);
    let mut index: u32 = 0 as u32;
    if (((((!(!(evtlog).is_null()))) || ((!(sde_evtlog_is_enabled(evtlog, ((flag) as u32))))))) || ((((_sde_evtlog_is_filtered_no_lock(evtlog, name)) as i32)) != 0)) {
        return;
    }
    index = (({ let mut __x: i32 = { let __a: i32 = atomic_inc_return((((&raw mut (*(evtlog)).curr)) as *mut atomic_t)); let __b: i32 = (8192 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b };
(if ((__x) < ((0 as i32))) { (__x).wrapping_neg() } else { __x }) }) as u32);
    log = (((((((&raw mut (*(evtlog)).logs)) as *mut sde_dbg_evtlog_log)).wrapping_offset((index) as isize))) as *mut sde_dbg_evtlog_log);
    (*(log)).time = ((local_clock()) as i64);
    (*(log)).name = name;
    (*(log)).line = line;
    (*(log)).data_cnt = (0 as u32);
    (*(log)).pid = (*(get_current())).pid;
    (*(log)).cpu = (((*(((get_current()) as *mut thread_info))).cpu) as u8);
    { let __dst = ((&raw mut (args))) as *mut u8; let __sz = core::mem::size_of::<__va_list>(); if core::mem::size_of_val(&__kforge_va) == __sz { core::ptr::copy_nonoverlapping((&raw const __kforge_va) as *const u8, __dst, __sz); } else { let __src = *((&raw const __kforge_va) as *const *const u8); core::ptr::copy_nonoverlapping(__src, __dst, __sz); } };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((15 as i32)))) { break '__kf_loop_1; }
            val = { let __ap_ptr = ((&raw mut (args))) as *mut u8; if core::mem::size_of::<core::ffi::VaList<'_>>() == core::mem::size_of::<*mut u8>() { let mut __vl: core::ffi::VaList<'_> = core::mem::transmute_copy(&__ap_ptr); __vl.arg::<i32>() } else { let __vl: &mut core::ffi::VaList<'_> = &mut *(__ap_ptr as *mut core::ffi::VaList<'_>); __vl.arg::<i32>() } };
            if ((((val) as u32)) == ((3235823343 as u32))) {
                break '__kf_loop_1;
            }
            (*((((&raw mut (*(log)).data)) as *mut u32)).wrapping_offset((i) as isize)) = ((val) as u32);
        }
    }
    ();
    (*(log)).data_cnt = ((i) as u32);
    atomic_inc_return((((&raw mut (*(evtlog)).last)) as *mut atomic_t));
    trace_sde_evtlog(name, ((line) as u32), (*(log)).data_cnt, (((&raw mut (*(log)).data)) as *mut u32));
}

// source line 98
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_reglog_log(mut blk_id: u8, mut val: u32, mut addr: u32) {
    let mut log: *mut sde_dbg_reglog_log = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dbg_reglog_log);
    let mut reglog: *mut sde_dbg_reglog = sde_dbg_base_reglog;
    let mut index: i32 = 0 as i32;
    if (((!(!(reglog).is_null()))) || ((!(((*(reglog)).enable) != 0)))) {
        return;
    }
    index = (({ let mut __x: i64 = { let __a: i64 = atomic64_inc_return((((&raw mut (*(reglog)).curr)) as *mut atomic64_t)); let __b: i64 = (((1024 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b };
(if ((__x) < ((0 as i64))) { (__x).wrapping_neg() } else { __x }) }) as i32);
    log = (((((((&raw mut (*(reglog)).logs)) as *mut sde_dbg_reglog_log)).wrapping_offset((index) as isize))) as *mut sde_dbg_reglog_log);
    (*(log)).blk_id = blk_id;
    (*(log)).val = val;
    (*(log)).addr = addr;
    (*(log)).time = ((local_clock()) as i64);
    (*(log)).pid = (((*(get_current())).pid) as u32);
    atomic64_inc((((&raw mut (*(reglog)).last)) as *mut atomic64_t));
}

// source line 119
unsafe extern "C" fn _sde_evtlog_dump_calc_range(mut evtlog: *mut sde_dbg_evtlog, mut update_last_entry: bool, mut full_dump: bool) -> bool {
    let mut max_entries: i32 = (if (((full_dump) as i32)) != 0 { (8192 as i32) } else { (256 as i32) });
    if (!(!(evtlog).is_null())) {
        return ((0 as i32)) != 0;
    }
    (*(evtlog)).first = (*(evtlog)).next;
    if update_last_entry {
        (*(evtlog)).last_dump = ((atomic_read((((((&raw mut (*(evtlog)).last)) as *mut atomic_t)) as *const atomic_t))) as u32);
    }
    if (((*(evtlog)).last_dump) == ((*(evtlog)).first)) {
        return ((0 as i32)) != 0;
    }
    if (((*(evtlog)).last_dump) < ((*(evtlog)).first)) {
        { let __lp = ((&raw mut (*(evtlog)).first)) as *mut u32; let __old = *__lp; let __nv = { let __b: u32 = (((8192 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __old % __b }; *__lp = __nv; __nv };
        if (((*(evtlog)).last_dump) < ((*(evtlog)).first)) {
            { let __lp = ((&raw mut (*(evtlog)).last_dump)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((8192 as i32)) as u32)); *__lp = __nv; __nv };
        }
    }
    if (((((*(evtlog)).last_dump).wrapping_sub((*(evtlog)).first))) > (((max_entries) as u32))) {
        { {
}
_printk(((b"\x016sde_dbg:[%s] evtlog skipping %d entries, last=%d\n\0".as_ptr()) as *const u8), ((b"_sde_evtlog_dump_calc_range\0".as_ptr()) as *const u8), (((((*(evtlog)).last_dump).wrapping_sub((*(evtlog)).first))).wrapping_sub(((max_entries) as u32))), (((*(evtlog)).last_dump).wrapping_sub((((1 as i32)) as u32)))) };
        (*(evtlog)).first = (((*(evtlog)).last_dump).wrapping_sub(((max_entries) as u32)));
    }
    (*(evtlog)).next = (((*(evtlog)).first).wrapping_add((((1 as i32)) as u32)));
    return ((1 as i32)) != 0;
}

// source line 152
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_evtlog_dump_to_buffer(mut evtlog: *mut sde_dbg_evtlog, mut evtlog_buf: *mut u8, mut evtlog_buf_size: i64, mut update_last_entry: bool, mut full_dump: bool) -> i64 {
    let mut i: i32 = 0 as i32;
    let mut off: i64 = 0 as i64;
    let mut log: *mut sde_dbg_evtlog_log = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dbg_evtlog_log);
    let mut prev_log: *mut sde_dbg_evtlog_log = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dbg_evtlog_log);
    let mut flags: u64 = 0 as u64;
    '__lbl_exit: {
        off = (0 as i64);
        if (((!(!(evtlog).is_null()))) || ((!(!(evtlog_buf).is_null())))) {
            return (0 as i64);
        }
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(evtlog)).spin_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        if (!(_sde_evtlog_dump_calc_range(evtlog, update_last_entry, full_dump))) {
            break '__lbl_exit;
        }
        log = (((((((&raw mut (*(evtlog)).logs)) as *mut sde_dbg_evtlog_log)).wrapping_offset(({ let __a: u32 = (*(evtlog)).first; let __b: u32 = (((8192 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut sde_dbg_evtlog_log);
        prev_log = (((((((&raw mut (*(evtlog)).logs)) as *mut sde_dbg_evtlog_log)).wrapping_offset(({ let __a: u32 = (((*(evtlog)).first).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((8192 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as isize))) as *mut sde_dbg_evtlog_log);
        off = ((snprintf((evtlog_buf).wrapping_offset((off) as isize), ((((evtlog_buf_size).wrapping_sub(off))) as u64), ((b"%s:%-4d\0".as_ptr()) as *const u8), (*(log)).name, (*(log)).line)) as i64);
        if ((off) < ((((32 as i32)) as i64))) {
            memset((((evtlog_buf).wrapping_offset((off) as isize)) as *mut core::ffi::c_void), (32 as i32), (((((((32 as i32)) as i64)).wrapping_sub(off))) as u64));
            off = (((32 as i32)) as i64);
        }
        { let __old = off; let __nv = __old.wrapping_add(((snprintf((evtlog_buf).wrapping_offset((off) as isize), ((((evtlog_buf_size).wrapping_sub(off))) as u64), ((b"=>[%-8d:%-11llu:%9llu][%-4d]:[%-4d]:\0".as_ptr()) as *const u8), (*(evtlog)).first, (*(log)).time, (((*(log)).time).wrapping_sub((*(prev_log)).time)), (*(log)).pid, (((*(log)).cpu) as i32))) as i64)); off = __nv; __nv };
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(log)).data_cnt))) { break '__kf_loop_1; }
                { let __old = off; let __nv = __old.wrapping_add(((snprintf((evtlog_buf).wrapping_offset((off) as isize), ((((evtlog_buf_size).wrapping_sub(off))) as u64), ((b"%x \0".as_ptr()) as *const u8), (*((((&raw mut (*(log)).data)) as *mut u32)).wrapping_offset((i) as isize)))) as i64)); off = __nv; __nv };
            }
        }
        { let __old = off; let __nv = __old.wrapping_add(((snprintf((evtlog_buf).wrapping_offset((off) as isize), ((((evtlog_buf_size).wrapping_sub(off))) as u64), ((b"\n\0".as_ptr()) as *const u8))) as i64)); off = __nv; __nv };
    } // label: exit
    spin_unlock_irqrestore((((&raw mut (*(evtlog)).spin_lock)) as *mut spinlock), flags);
    return off;
    0 as i64
}

// source line 197
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_evtlog_count(mut evtlog: *mut sde_dbg_evtlog) -> u32 {
    let mut first: u32 = 0 as u32;
    let mut next: u32 = 0 as u32;
    let mut last: u32 = 0 as u32;
    let mut last_dump: u32 = 0 as u32;
    if (!(!(evtlog).is_null())) {
        return (0 as u32);
    }
    first = (*(evtlog)).first;
    next = (*(evtlog)).next;
    last = ((atomic_read((((((&raw mut (*(evtlog)).last)) as *mut atomic_t)) as *const atomic_t))) as u32);
    last_dump = (*(evtlog)).last_dump;
    first = next;
    last_dump = last;
    if ((last_dump) == (first)) {
        return (0 as u32);
    }
    if ((last_dump) < (first)) {
        { let __old = first; let __nv = { let __b: u32 = (((8192 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __old % __b }; first = __nv; __nv };
        if ((last_dump) < (first)) {
            { let __old = last_dump; let __nv = __old.wrapping_add((((8192 as i32)) as u32)); last_dump = __nv; __nv };
        }
    }
    if ((((last_dump).wrapping_sub(first))) > ((((8192 as i32)) as u32))) {
        return (((8192 as i32)) as u32);
    }
    return ((last_dump).wrapping_sub(first));
}

// source line 227
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_evtlog_init() -> *mut sde_dbg_evtlog {
    let mut evtlog: *mut sde_dbg_evtlog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dbg_evtlog);
    evtlog = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vzalloc_noprof((786496u64));
    {
    }
} else {
    _res = vzalloc_noprof((786496u64));
}
_res } }) as *mut sde_dbg_evtlog);
    if (!(!(evtlog).is_null())) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_dbg_evtlog);
    }
    {
        spinlock_check((((&raw mut (*(evtlog)).spin_lock)) as *mut spinlock));
        (*((((&raw mut (*(evtlog)).spin_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    atomic_set((((&raw mut (*(evtlog)).curr)) as *mut atomic_t), (0 as i32));
    (*(evtlog)).enable = (((11 as i32)) as u32);
    (*(evtlog)).dump_mode = (((2 as i32)) as u32);
    INIT_LIST_HEAD((((&raw mut (*(evtlog)).filter_list)) as *mut list_head));
    return evtlog;
}

// source line 245
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_reglog_init() -> *mut sde_dbg_reglog {
    let mut reglog: *mut sde_dbg_reglog = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_dbg_reglog);
    reglog = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vzalloc_noprof((24624u64));
    {
    }
} else {
    _res = vzalloc_noprof((24624u64));
}
_res } }) as *mut sde_dbg_reglog);
    if (!(!(reglog).is_null())) {
        return ((__kforge_err_ptr((((((12 as i32)).wrapping_neg()) as i64)) as i64)) as *mut sde_dbg_reglog);
    }
    atomic64_set((((&raw mut (*(reglog)).curr)) as *mut atomic64_t), (0 as i64));
    atomic64_set((((&raw mut (*(reglog)).last)) as *mut atomic64_t), (0 as i64));
    (*(reglog)).enable = (((1 as i32)) as u32);
    return reglog;
}

// source line 264
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_evtlog_get_filter(mut evtlog: *mut sde_dbg_evtlog, mut index: i32, mut buf: *mut u8, mut bufsz: u64) -> i32 {
    let mut filter_node: *mut sde_evtlog_filter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_evtlog_filter);
    let mut flags: u64 = 0 as u64;
    let mut rc: i32 = ((14 as i32)).wrapping_neg();
    if (((((((!(!(evtlog).is_null()))) || ((!(!(buf).is_null()))))) || ((!((bufsz) != 0))))) || (((index) < ((0 as i32))))) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(evtlog)).spin_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    {
        filter_node = { {
}
((((((((*((((&raw mut (*(evtlog)).filter_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_evtlog_filter) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut sde_evtlog_filter = { {
}
(((((((((*(filter_node)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_evtlog_filter) }; filter_node = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(filter_node)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(evtlog)).filter_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ({ let __old = index; let __nv = (__old).wrapping_sub(1); index = __nv; __old }) != 0 {
                continue '__kf_loop_1;
            }
            sized_strscpy(buf, (((((&raw mut (*(filter_node)).filter)) as *mut u8)) as *const u8), bufsz);
            rc = (0 as i32);
            break '__kf_loop_1;
        }
    }
    spin_unlock_irqrestore((((&raw mut (*(evtlog)).spin_lock)) as *mut spinlock), flags);
    return rc;
}

// source line 289
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_evtlog_set_filter(mut evtlog: *mut sde_dbg_evtlog, mut filter: *mut u8) {
    let mut filter_node: *mut sde_evtlog_filter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_evtlog_filter);
    let mut tmp: *mut sde_evtlog_filter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_evtlog_filter);
    let mut free_list: list_head = core::mem::zeroed::<list_head>();
    let mut flags: u64 = 0 as u64;
    let mut flt: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if (!(!(evtlog).is_null())) {
        return;
    }
    INIT_LIST_HEAD((((&raw mut (free_list))) as *mut list_head));
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(evtlog)).spin_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    {
        { { let __v: *mut sde_evtlog_filter = { {
}
((((((((*((((&raw mut (*(evtlog)).filter_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_evtlog_filter) }; filter_node = __v; __v }; { let __v: *mut sde_evtlog_filter = { {
}
(((((((((*(filter_node)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_evtlog_filter) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut sde_evtlog_filter = tmp; filter_node = __v; __v }; { let __v: *mut sde_evtlog_filter = { {
}
(((((((((*(tmp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_evtlog_filter) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(filter_node)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(evtlog)).filter_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            list_del_init((((&raw mut (*(filter_node)).list)) as *mut list_head));
            list_add_tail((((&raw mut (*(filter_node)).list)) as *mut list_head), (((&raw mut (free_list))) as *mut list_head));
        }
    }
    spin_unlock_irqrestore((((&raw mut (*(evtlog)).spin_lock)) as *mut spinlock), flags);
    '__kf_loop_2: while ((!(filter).is_null()) && ((({ let __v: *mut u8 = strsep((((&raw mut (filter))) as *mut *mut u8), ((b"|\r\n\t \0".as_ptr()) as *const u8)); flt = __v; __v }) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))))) {
        if (!(((*(flt))) != 0)) {
            continue '__kf_loop_2;
        }
        if (list_empty((((((&raw mut (free_list))) as *mut list_head)) as *const list_head))) != 0 {
            filter_node = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((80u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((80u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut sde_evtlog_filter);
            if (!(!(filter_node).is_null())) {
                break '__kf_loop_2;
            }
            INIT_LIST_HEAD((((&raw mut (*(filter_node)).list)) as *mut list_head));
        } else {
            filter_node = { {
}
((((((((*((((&raw mut (free_list))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_evtlog_filter) };
            list_del_init((((&raw mut (*(filter_node)).list)) as *mut list_head));
        }
        sized_strscpy((((&raw mut (*(filter_node)).filter)) as *mut u8), ((flt) as *const u8), (((64 as i32)) as u64));
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(evtlog)).spin_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        list_add_tail((((&raw mut (*(filter_node)).list)) as *mut list_head), (((&raw mut (*(evtlog)).filter_list)) as *mut list_head));
        spin_unlock_irqrestore((((&raw mut (*(evtlog)).spin_lock)) as *mut spinlock), flags);
    }
    {
        { { let __v: *mut sde_evtlog_filter = { {
}
((((((((*((((&raw mut (free_list))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_evtlog_filter) }; filter_node = __v; __v }; { let __v: *mut sde_evtlog_filter = { {
}
(((((((((*(filter_node)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_evtlog_filter) }; tmp = __v; __v } };
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { { let __v: *mut sde_evtlog_filter = tmp; filter_node = __v; __v }; { let __v: *mut sde_evtlog_filter = { {
}
(((((((((*(tmp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_evtlog_filter) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(filter_node)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (free_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_3; }
            list_del((((&raw mut (*(filter_node)).list)) as *mut list_head));
            kfree(((filter_node) as *const core::ffi::c_void));
        }
    }
}

// source line 352
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_evtlog_destroy(mut evtlog: *mut sde_dbg_evtlog) {
    let mut filter_node: *mut sde_evtlog_filter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_evtlog_filter);
    let mut tmp: *mut sde_evtlog_filter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sde_evtlog_filter);
    if (!(!(evtlog).is_null())) {
        return;
    }
    {
        { { let __v: *mut sde_evtlog_filter = { {
}
((((((((*((((&raw mut (*(evtlog)).filter_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_evtlog_filter) }; filter_node = __v; __v }; { let __v: *mut sde_evtlog_filter = { {
}
(((((((((*(filter_node)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_evtlog_filter) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut sde_evtlog_filter = tmp; filter_node = __v; __v }; { let __v: *mut sde_evtlog_filter = { {
}
(((((((((*(tmp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sde_evtlog_filter) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(filter_node)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(evtlog)).filter_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            list_del((((&raw mut (*(filter_node)).list)) as *mut list_head));
            kfree(((filter_node) as *const core::ffi::c_void));
        }
    }
    vfree(((evtlog) as *const core::ffi::c_void));
}

// source line 366
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sde_reglog_destroy(mut reglog: *mut sde_dbg_reglog) {
    if (!(!(reglog).is_null())) {
        return;
    }
    vfree(((reglog) as *const core::ffi::c_void));
}

