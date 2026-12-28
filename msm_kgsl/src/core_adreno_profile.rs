// ===========================================================================
// LAYER 1: Module Core Logic — adreno_profile
// Source: qcom/opensource/graphics-kernel/adreno_profile.c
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
    pub static profile_groups_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(profile_groups_open);
__init.read = Some(seq_read);
__init.llseek = Some(seq_lseek);
__init.release = Some(single_release);
__init } };
    pub static profile_pipe_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(simple_open);
__init.read = Some(profile_pipe_print);
__init.llseek = Some(noop_llseek);
__init } };
    pub static profile_assignments_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(simple_open);
__init.read = Some(profile_assignments_read);
__init.write = Some(profile_assignments_write);
__init.llseek = Some(noop_llseek);
__init } };
    pub static profile_enable_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(profile_enable_fops_open);
__init.release = Some(simple_attr_release);
__init.read = Some(debugfs_attr_read);
__init.write = Some(debugfs_attr_write);
__init } };
}
use __globals::profile_groups_fops;
use __globals::profile_pipe_fops;
use __globals::profile_assignments_fops;
use __globals::profile_enable_fops;

// source line 70
#[inline(always)]
unsafe extern "C" fn _ib_cmd_mem_write(mut adreno_dev: *mut adreno_device, mut cmds: *mut u32, mut gpuaddr: u64, mut val: u32, mut off: *mut u32) -> u32 {
    let mut start: *mut u32 = cmds;
    (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = cp_mem_packet(adreno_dev, (61 as i32), (((2 as i32)) as u32), (((1 as i32)) as u32));
    { let __old = cmds; let __nv = __old.wrapping_offset((cp_gpuaddr(adreno_dev, cmds, gpuaddr)) as isize); cmds = __nv; __nv };
    (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = val;
    { let __lp = (off) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((4u64)) as u32)); *__lp = __nv; __nv };
    return ((((((((cmds) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u32>().max(1) as isize))) as i64)) as u32);
}

// source line 83
#[inline(always)]
unsafe extern "C" fn _ib_cmd_reg_to_mem(mut adreno_dev: *mut adreno_device, mut cmds: *mut u32, mut gpuaddr: u64, mut val: u32, mut off: *mut u32) -> u32 {
    let mut start: *mut u32 = cmds;
    (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = cp_mem_packet(adreno_dev, (62 as i32), (((2 as i32)) as u32), (((1 as i32)) as u32));
    (*({ let __old = cmds; let __nv = (__old).wrapping_offset(1); cmds = __nv; __old })) = val;
    { let __old = cmds; let __nv = __old.wrapping_offset((cp_gpuaddr(adreno_dev, cmds, gpuaddr)) as isize); cmds = __nv; __nv };
    { let __lp = (off) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((4u64)) as u32)); *__lp = __nv; __nv };
    return ((((((((cmds) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u32>().max(1) as isize))) as i64)) as u32);
}

// source line 96
unsafe extern "C" fn _build_pre_ib_cmds(mut adreno_dev: *mut adreno_device, mut profile: *mut adreno_profile, mut head: u32, mut timestamp: u32, mut drawctxt: *mut adreno_context, mut dwords: *mut u32) -> u64 {
    let mut entry: *mut adreno_profile_assigns_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_profile_assigns_list);
    let mut start: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut ibcmds: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut count: u32 = (*(profile)).assignment_count;
    let mut gpuaddr: u64 = (*((*(profile)).shared_buffer)).gpuaddr;
    let mut ib_offset: u32 = ((head).wrapping_add((((((6 as i32)) as u32)).wrapping_add(((count).wrapping_mul((((5 as i32)) as u32)))))));
    let mut data_offset: u32 = ((((((head) as u64)).wrapping_mul((4u64)))) as u32);
    ibcmds = ((((*((*(profile)).shared_buffer)).hostptr) as *mut u32)).wrapping_offset((ib_offset) as isize);
    start = ibcmds;
    { let __old = ibcmds; let __nv = __old.wrapping_offset((cp_identifier(adreno_dev, ibcmds, (((770682337 as i32)) as u32))) as isize); ibcmds = __nv; __nv };
    { let __old = ibcmds; let __nv = __old.wrapping_offset((_ib_cmd_mem_write(adreno_dev, ibcmds, ((gpuaddr).wrapping_add(((data_offset) as u64))), timestamp, (((&raw mut (data_offset))) as *mut u32))) as isize); ibcmds = __nv; __nv };
    { let __old = ibcmds; let __nv = __old.wrapping_offset((_ib_cmd_mem_write(adreno_dev, ibcmds, ((gpuaddr).wrapping_add(((data_offset) as u64))), (*(profile)).assignment_count, (((&raw mut (data_offset))) as *mut u32))) as isize); ibcmds = __nv; __nv };
    { let __old = ibcmds; let __nv = __old.wrapping_offset((_ib_cmd_mem_write(adreno_dev, ibcmds, ((gpuaddr).wrapping_add(((data_offset) as u64))), ((*(drawctxt)).base).id, (((&raw mut (data_offset))) as *mut u32))) as isize); ibcmds = __nv; __nv };
    { let __old = ibcmds; let __nv = __old.wrapping_offset((_ib_cmd_mem_write(adreno_dev, ibcmds, ((gpuaddr).wrapping_add(((data_offset) as u64))), ((pid_nr((*(((*(drawctxt)).base).proc_priv)).pid)) as u32), (((&raw mut (data_offset))) as *mut u32))) as isize); ibcmds = __nv; __nv };
    { let __old = ibcmds; let __nv = __old.wrapping_offset((_ib_cmd_mem_write(adreno_dev, ibcmds, ((gpuaddr).wrapping_add(((data_offset) as u64))), ((((*(drawctxt)).base).tid) as u32), (((&raw mut (data_offset))) as *mut u32))) as isize); ibcmds = __nv; __nv };
    { let __old = ibcmds; let __nv = __old.wrapping_offset((_ib_cmd_mem_write(adreno_dev, ibcmds, ((gpuaddr).wrapping_add(((data_offset) as u64))), (*(drawctxt)).r#type, (((&raw mut (data_offset))) as *mut u32))) as isize); ibcmds = __nv; __nv };
    {
        entry = { {
}
((((((((*((((&raw mut (*(profile)).assignments_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_profile_assigns_list) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut adreno_profile_assigns_list = { {
}
(((((((((*(entry)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_profile_assigns_list) }; entry = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(profile)).assignments_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            { let __old = ibcmds; let __nv = __old.wrapping_offset((_ib_cmd_mem_write(adreno_dev, ibcmds, ((gpuaddr).wrapping_add(((data_offset) as u64))), (*(entry)).offset, (((&raw mut (data_offset))) as *mut u32))) as isize); ibcmds = __nv; __nv };
            { let __old = ibcmds; let __nv = __old.wrapping_offset((_ib_cmd_reg_to_mem(adreno_dev, ibcmds, ((gpuaddr).wrapping_add(((data_offset) as u64))), (*(entry)).offset, (((&raw mut (data_offset))) as *mut u32))) as isize); ibcmds = __nv; __nv };
            { let __old = ibcmds; let __nv = __old.wrapping_offset((_ib_cmd_reg_to_mem(adreno_dev, ibcmds, ((gpuaddr).wrapping_add(((data_offset) as u64))), (*(entry)).offset_hi, (((&raw mut (data_offset))) as *mut u32))) as isize); ibcmds = __nv; __nv };
            { let __old = data_offset; let __nv = __old.wrapping_add((((8 as u64)) as u32)); data_offset = __nv; __nv };
        }
    }
    { let __old = ibcmds; let __nv = __old.wrapping_offset((cp_identifier(adreno_dev, ibcmds, (((770682338 as i32)) as u32))) as isize); ibcmds = __nv; __nv };
    (*(dwords)) = ((((((((ibcmds) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u32>().max(1) as isize))) as i64)) as u32);
    return (((*((*(profile)).shared_buffer)).gpuaddr).wrapping_add(((((ib_offset) as u64)).wrapping_mul((4u64)))));
}

// source line 154
unsafe extern "C" fn _build_post_ib_cmds(mut adreno_dev: *mut adreno_device, mut profile: *mut adreno_profile, mut head: u32, mut dwords: *mut u32) -> u64 {
    let mut entry: *mut adreno_profile_assigns_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_profile_assigns_list);
    let mut start: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut ibcmds: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut count: u32 = (*(profile)).assignment_count;
    let mut gpuaddr: u64 = (*((*(profile)).shared_buffer)).gpuaddr;
    let mut ib_offset: u32 = ((((head).wrapping_add((((((6 as i32)) as u32)).wrapping_add(((count).wrapping_mul((((5 as i32)) as u32)))))))).wrapping_add((((((28 as i32)) as u32)).wrapping_add(((count).wrapping_mul((((12 as i32)) as u32)))))));
    let mut data_offset: u32 = ((((((head) as u64)).wrapping_mul((4u64)))) as u32);
    ibcmds = ((((*((*(profile)).shared_buffer)).hostptr) as *mut u32)).wrapping_offset((ib_offset) as isize);
    start = ibcmds;
    { let __old = ibcmds; let __nv = __old.wrapping_offset((cp_identifier(adreno_dev, ibcmds, (((770682337 as i32)) as u32))) as isize); ibcmds = __nv; __nv };
    { let __old = data_offset; let __nv = __old.wrapping_add((((24 as u64)) as u32)); data_offset = __nv; __nv };
    {
        entry = { {
}
((((((((*((((&raw mut (*(profile)).assignments_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_profile_assigns_list) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut adreno_profile_assigns_list = { {
}
(((((((((*(entry)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_profile_assigns_list) }; entry = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(profile)).assignments_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            { let __old = data_offset; let __nv = __old.wrapping_add((((12 as u64)) as u32)); data_offset = __nv; __nv };
            { let __old = ibcmds; let __nv = __old.wrapping_offset((_ib_cmd_reg_to_mem(adreno_dev, ibcmds, ((gpuaddr).wrapping_add(((data_offset) as u64))), (*(entry)).offset, (((&raw mut (data_offset))) as *mut u32))) as isize); ibcmds = __nv; __nv };
            { let __old = ibcmds; let __nv = __old.wrapping_offset((_ib_cmd_reg_to_mem(adreno_dev, ibcmds, ((gpuaddr).wrapping_add(((data_offset) as u64))), (*(entry)).offset_hi, (((&raw mut (data_offset))) as *mut u32))) as isize); ibcmds = __nv; __nv };
        }
    }
    { let __old = ibcmds; let __nv = __old.wrapping_offset((cp_identifier(adreno_dev, ibcmds, (((770682338 as i32)) as u32))) as isize); ibcmds = __nv; __nv };
    (*(dwords)) = ((((((((ibcmds) as usize as isize).wrapping_sub((start) as usize as isize)) / (core::mem::size_of::<u32>().max(1) as isize))) as i64)) as u32);
    return (((*((*(profile)).shared_buffer)).gpuaddr).wrapping_add(((((ib_offset) as u64)).wrapping_mul((4u64)))));
}

// source line 193
unsafe extern "C" fn shared_buf_empty(mut profile: *mut adreno_profile) -> bool {
    if (((((*((*(profile)).shared_buffer)).hostptr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)))) || ((((*((*(profile)).shared_buffer)).size) == ((0 as u64))))) {
        return ((1 as i32)) != 0;
    }
    if (((*(profile)).shared_head) == ((*(profile)).shared_tail)) {
        return ((1 as i32)) != 0;
    }
    return ((0 as i32)) != 0;
}

// source line 205
#[inline(always)]
unsafe extern "C" fn shared_buf_inc(mut max_size: u32, mut offset: *mut u32, mut inc: u64) {
    (*(offset)) = (({ let __a: u64 = (((((*(offset))) as u64)).wrapping_add(inc)); let __b: u64 = ((max_size) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
}

// source line 211
#[inline(always)]
unsafe extern "C" fn log_buf_wrapcnt(mut cnt: u32, mut off: *mut u64) {
    (*(off)) = { let __a: u64 = (((*(off))).wrapping_add(((cnt) as u64))); let __b: u64 = (235520 as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
}

// source line 216
#[inline(always)]
unsafe extern "C" fn log_buf_wrapinc_len(mut profile_log_buffer: *mut u32, mut ptr: *mut *mut u32, mut len: u32) {
    { let __lp = (ptr) as *mut *mut u32; let __old = *__lp; let __nv = __old.wrapping_offset((len) as isize); *__lp = __nv; __nv };
    if (((*(ptr))) >= ((profile_log_buffer).wrapping_offset(((235520 as u64)) as isize))) {
        { let __lp = (ptr) as *mut *mut u32; let __old = *__lp; let __nv = __old.wrapping_offset((((235520 as u64)) as isize).wrapping_neg()); *__lp = __nv; __nv };
    }
}

// source line 225
#[inline(always)]
unsafe extern "C" fn log_buf_wrapinc(mut profile_log_buffer: *mut u32, mut ptr: *mut *mut u32) {
    log_buf_wrapinc_len(profile_log_buffer, ptr, (((1 as i32)) as u32));
}

// source line 231
#[inline(always)]
unsafe extern "C" fn log_buf_available(mut profile: *mut adreno_profile, mut head_ptr: *mut u32) -> u32 {
    let mut tail: u64 = 0 as u64;
    let mut head: u64 = 0 as u64;
    tail = (((((*(profile)).log_tail) as u64)).wrapping_sub((((*(profile)).log_buffer) as u64)));
    head = ((((head_ptr) as u64)).wrapping_sub((((*(profile)).log_buffer) as u64)));
    if ((tail) > (head)) {
        return (({ let __a: u64 = ((tail).wrapping_sub(head)); let __b: u64 = (8u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    } else {
        return (((((235520 as u64)).wrapping_sub({ let __a: u64 = ((head).wrapping_sub(tail)); let __b: u64 = (8u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }))) as u32);
    }
    0 as u32
}

// source line 246
#[inline(always)]
unsafe extern "C" fn shared_buf_available(mut profile: *mut adreno_profile) -> u32 {
    if (((*(profile)).shared_tail) > ((*(profile)).shared_head)) {
        return (((*(profile)).shared_tail).wrapping_sub((*(profile)).shared_head));
    } else {
        return (((*(profile)).shared_size).wrapping_sub((((*(profile)).shared_head).wrapping_sub((*(profile)).shared_tail))));
    }
    0 as u32
}

// source line 255
unsafe extern "C" fn _find_assignment_by_offset(mut profile: *mut adreno_profile, mut offset: u32) -> *mut adreno_profile_assigns_list {
    let mut entry: *mut adreno_profile_assigns_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_profile_assigns_list);
    {
        entry = { {
}
((((((((*((((&raw mut (*(profile)).assignments_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_profile_assigns_list) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut adreno_profile_assigns_list = { {
}
(((((((((*(entry)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_profile_assigns_list) }; entry = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(profile)).assignments_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(entry)).offset) == (offset)) {
                return entry;
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_profile_assigns_list);
}

// source line 268
unsafe extern "C" fn _in_assignments_list(mut profile: *mut adreno_profile, mut groupid: u32, mut countable: u32) -> bool {
    let mut entry: *mut adreno_profile_assigns_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_profile_assigns_list);
    {
        entry = { {
}
((((((((*((((&raw mut (*(profile)).assignments_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_profile_assigns_list) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut adreno_profile_assigns_list = { {
}
(((((((((*(entry)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_profile_assigns_list) }; entry = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(profile)).assignments_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((*(entry)).groupid) == (groupid))) && ((((*(entry)).countable) == (countable)))) {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 282
unsafe extern "C" fn _add_to_assignments_list(mut profile: *mut adreno_profile, mut str: *const u8, mut groupid: u32, mut countable: u32, mut offset: u32, mut offset_hi: u32) -> bool {
    let mut entry: *mut adreno_profile_assigns_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_profile_assigns_list);
    entry = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof((64u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof((64u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut adreno_profile_assigns_list);
    if (!(!(entry).is_null())) {
        return ((0 as i32)) != 0;
    }
    list_add_tail((((&raw mut (*(entry)).list)) as *mut list_head), (((&raw mut (*(profile)).assignments_list)) as *mut list_head));
    (*(entry)).countable = countable;
    (*(entry)).groupid = groupid;
    (*(entry)).offset = offset;
    (*(entry)).offset_hi = offset_hi;
    sized_strscpy((((&raw mut (*(entry)).name)) as *mut u8), str, (25 as u64));
    { let __lp = ((&raw mut (*(profile)).assignment_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    return ((1 as i32)) != 0;
}

// source line 307
unsafe extern "C" fn results_available(mut adreno_dev: *mut adreno_device, mut profile: *mut adreno_profile, mut shared_buf_tail: *mut u32) -> bool {
    let mut global_eop: u32 = 0 as u32;
    let mut off: u32 = (*(profile)).shared_tail;
    let mut shared_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut ts: u32 = 0 as u32;
    let mut cnt: u32 = 0 as u32;
    let mut ts_cmp: i32 = 0 as i32;
    if __kforge_is_err((((*(profile)).shared_buffer) as *const core::ffi::c_void)) {
        return ((0 as i32)) != 0;
    }
    if shared_buf_empty(profile) {
        return ((0 as i32)) != 0;
    }
    shared_ptr = (((*((*(profile)).shared_buffer)).hostptr) as *mut u32);
    if (adreno_rb_readtimestamp(adreno_dev, (((*(adreno_dev)).cur_rb) as *mut core::ffi::c_void), (((2 as i32)) as u32), (((&raw mut (global_eop))) as *mut u32))) != 0 {
        return ((0 as i32)) != 0;
    }
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            cnt = (*(((shared_ptr).wrapping_offset((off) as isize)).wrapping_offset(((1 as i32)) as isize)));
            if ((cnt) == ((0 as u32))) {
                return ((0 as i32)) != 0;
            }
            ts = (*((shared_ptr).wrapping_offset((off) as isize)));
            ts_cmp = timestamp_cmp(ts, global_eop);
            if ((ts_cmp) >= ((0 as i32))) {
                (*(shared_buf_tail)) = off;
                if ((off) == ((*(profile)).shared_tail)) {
                    return ((0 as i32)) != 0;
                } else {
                    return ((1 as i32)) != 0;
                }
            }
            shared_buf_inc((*(profile)).shared_size, (((&raw mut (off))) as *mut u32), (((((((((((6 as i32)) as u32)).wrapping_add(((cnt).wrapping_mul((((5 as i32)) as u32)))))).wrapping_add((((((28 as i32)) as u32)).wrapping_add(((cnt).wrapping_mul((((12 as i32)) as u32)))))))).wrapping_add((((((4 as i32)) as u32)).wrapping_add(((cnt).wrapping_mul((((8 as i32)) as u32)))))))) as u64));
        }
        if !(((off) != ((*(profile)).shared_head))) { break '__kf_loop_1; }
    }
    (*(shared_buf_tail)) = (*(profile)).shared_head;
    return ((1 as i32)) != 0;
}

// source line 354
unsafe extern "C" fn transfer_results(mut profile: *mut adreno_profile, mut shared_buf_tail: u32) {
    let mut buf_off: u32 = 0 as u32;
    let mut ts: u32 = 0 as u32;
    let mut cnt: u32 = 0 as u32;
    let mut ctxt_id: u32 = 0 as u32;
    let mut pid: u32 = 0 as u32;
    let mut tid: u32 = 0 as u32;
    let mut client_type: u32 = 0 as u32;
    let mut ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut log_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut log_base: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut assigns_list: *mut adreno_profile_assigns_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_profile_assigns_list);
    let mut i: i32 = 0 as i32;
    let mut tmp_tail: i32 = 0 as i32;
    let mut size_tail: u32 = 0 as u32;
    let mut boff: u64 = 0 as u64;
    '__lbl_err: {
        ptr = (((*((*(profile)).shared_buffer)).hostptr) as *mut u32);
        log_ptr = (*(profile)).log_head;
        log_base = (*(profile)).log_buffer;
        if ((log_ptr) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) {
            return;
        }
        '__kf_loop_1: while (((*(profile)).shared_tail) != (shared_buf_tail)) {
            buf_off = (*(profile)).shared_tail;
            ts = (*((ptr).wrapping_offset(({ let __old = buf_off; let __nv = (__old).wrapping_add(1); buf_off = __nv; __old }) as isize)));
            cnt = (*((ptr).wrapping_offset(({ let __old = buf_off; let __nv = (__old).wrapping_add(1); buf_off = __nv; __old }) as isize)));
            ctxt_id = (*((ptr).wrapping_offset(({ let __old = buf_off; let __nv = (__old).wrapping_add(1); buf_off = __nv; __old }) as isize)));
            pid = (*((ptr).wrapping_offset(({ let __old = buf_off; let __nv = (__old).wrapping_add(1); buf_off = __nv; __old }) as isize)));
            tid = (*((ptr).wrapping_offset(({ let __old = buf_off; let __nv = (__old).wrapping_add(1); buf_off = __nv; __old }) as isize)));
            client_type = (*((ptr).wrapping_offset(({ let __old = buf_off; let __nv = (__old).wrapping_add(1); buf_off = __nv; __old }) as isize)));
            '__kf_loop_2: while ((log_buf_available(profile, log_ptr)) <= ((((((6 as i32)) as u32)).wrapping_add(((cnt).wrapping_mul((((5 as i32)) as u32))))))) {
                size_tail = (((((6 as i32)) as u32)).wrapping_add((((((((65535 as i32)) as u32)) & ((*((*(profile)).log_tail))))).wrapping_mul((((5 as i32)) as u32)))));
                boff = { let __a: u64 = (((((*(profile)).log_tail) as u64)).wrapping_sub(((log_base) as u64))); let __b: u64 = (8u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                log_buf_wrapcnt(size_tail, (((&raw mut (boff))) as *mut u64));
                (*(profile)).log_tail = (log_base).wrapping_offset((boff) as isize);
            }
            (*(log_ptr)) = cnt;
            log_buf_wrapinc(log_base, (((&raw mut (log_ptr))) as *mut *mut u32));
            (*(log_ptr)) = client_type;
            log_buf_wrapinc(log_base, (((&raw mut (log_ptr))) as *mut *mut u32));
            (*(log_ptr)) = pid;
            log_buf_wrapinc(log_base, (((&raw mut (log_ptr))) as *mut *mut u32));
            (*(log_ptr)) = tid;
            log_buf_wrapinc(log_base, (((&raw mut (log_ptr))) as *mut *mut u32));
            (*(log_ptr)) = ctxt_id;
            log_buf_wrapinc(log_base, (((&raw mut (log_ptr))) as *mut *mut u32));
            (*(log_ptr)) = ts;
            log_buf_wrapinc(log_base, (((&raw mut (log_ptr))) as *mut *mut u32));
            {
                i = (0 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u32)) < (cnt))) { break '__kf_loop_3; }
                    assigns_list = _find_assignment_by_offset(profile, (*((ptr).wrapping_offset(({ let __old = buf_off; let __nv = (__old).wrapping_add(1); buf_off = __nv; __old }) as isize))));
                    if ((assigns_list) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_profile_assigns_list))) {
                        (*(log_ptr)) = ((((1 as i32)).wrapping_neg()) as u32);
                        shared_buf_inc((*(profile)).shared_size, (((&raw mut (*(profile)).shared_tail)) as *mut u32), (((((((((((6 as i32)) as u32)).wrapping_add(((cnt).wrapping_mul((((5 as i32)) as u32)))))).wrapping_add((((((28 as i32)) as u32)).wrapping_add(((cnt).wrapping_mul((((12 as i32)) as u32)))))))).wrapping_add((((((4 as i32)) as u32)).wrapping_add(((cnt).wrapping_mul((((8 as i32)) as u32)))))))) as u64));
                        break '__lbl_err;
                    } else {
                        (*(log_ptr)) = (((((*(assigns_list)).groupid) << (((16 as i32)) as u32))) | ((((*(assigns_list)).countable) & ((((65535 as i32)) as u32)))));
                    }
                    log_buf_wrapinc(log_base, (((&raw mut (log_ptr))) as *mut *mut u32));
                    (*(log_ptr)) = (*((ptr).wrapping_offset(({ let __old = buf_off; let __nv = (__old).wrapping_add(1); buf_off = __nv; __old }) as isize)));
                    log_buf_wrapinc(log_base, (((&raw mut (log_ptr))) as *mut *mut u32));
                    (*(log_ptr)) = (*((ptr).wrapping_offset(({ let __old = buf_off; let __nv = (__old).wrapping_add(1); buf_off = __nv; __old }) as isize)));
                    log_buf_wrapinc(log_base, (((&raw mut (log_ptr))) as *mut *mut u32));
                    (*(log_ptr)) = (*((ptr).wrapping_offset(({ let __old = buf_off; let __nv = (__old).wrapping_add(1); buf_off = __nv; __old }) as isize)));
                    log_buf_wrapinc(log_base, (((&raw mut (log_ptr))) as *mut *mut u32));
                    (*(log_ptr)) = (*((ptr).wrapping_offset(({ let __old = buf_off; let __nv = (__old).wrapping_add(1); buf_off = __nv; __old }) as isize)));
                    log_buf_wrapinc(log_base, (((&raw mut (log_ptr))) as *mut *mut u32));
                }
            }
            tmp_tail = (((*(profile)).shared_tail) as i32);
            shared_buf_inc((*(profile)).shared_size, (((&raw mut (*(profile)).shared_tail)) as *mut u32), (((((((((((6 as i32)) as u32)).wrapping_add(((cnt).wrapping_mul((((5 as i32)) as u32)))))).wrapping_add((((((28 as i32)) as u32)).wrapping_add(((cnt).wrapping_mul((((12 as i32)) as u32)))))))).wrapping_add((((((4 as i32)) as u32)).wrapping_add(((cnt).wrapping_mul((((8 as i32)) as u32)))))))) as u64));
            if (((*(profile)).shared_tail) < (((tmp_tail) as u32))) {
                (*(profile)).shared_size = (((49152 as u64)) as u32);
            }
        }
        (*(profile)).log_head = log_ptr;
        return;
    } // label: err
    (*(profile)).log_head = (*(profile)).log_tail;
}

// source line 464
unsafe extern "C" fn profile_enable_get(mut data: *mut core::ffi::c_void, mut val: *mut u64) -> i32 {
    let mut device: *mut kgsl_device = ((data) as *mut kgsl_device);
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
    (*(val)) = ((adreno_profile_enabled((((&raw mut (*(adreno_dev)).profile)) as *mut adreno_profile))) as u64);
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
    return (0 as i32);
}

// source line 476
unsafe extern "C" fn profile_enable_set(mut data: *mut core::ffi::c_void, mut val: u64) -> i32 {
    let mut device: *mut kgsl_device = ((data) as *mut kgsl_device);
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut profile: *mut adreno_profile = (((&raw mut (*(adreno_dev)).profile)) as *mut adreno_profile);
    mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
    if (((val) != 0) && ((((*(profile)).log_buffer) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))))) {
        (*(profile)).log_buffer = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vmalloc_noprof((((942080 as i32)) as u64));
    {
    }
} else {
    _res = vmalloc_noprof((((942080 as i32)) as u64));
}
_res } }) as *mut u32);
        if (((*(profile)).log_buffer) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) {
            mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
            return ((12 as i32)).wrapping_neg();
        }
        (*(profile)).log_tail = (*(profile)).log_buffer;
        (*(profile)).log_head = (*(profile)).log_buffer;
    }
    (*(profile)).enabled = (val) != 0;
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
    return (0 as i32);
}

// source line 502
unsafe extern "C" fn profile_assignments_read(mut filep: *mut file, mut ubuf: *mut u8, mut max: u64, mut ppos: *mut i64) -> i64 {
    let mut device: *mut kgsl_device = (((*(filep)).private_data) as *mut kgsl_device);
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut profile: *mut adreno_profile = (((&raw mut (*(adreno_dev)).profile)) as *mut adreno_profile);
    let mut entry: *mut adreno_profile_assigns_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_profile_assigns_list);
    let mut len: i32 = (0 as i32);
    let mut max_size: i32 = (((4096 as u64)) as i32);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut pos: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut size: i64 = (0 as i64);
    mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
    if (((*(profile)).assignment_count) == ((0 as u32))) {
        mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
        return (0 as i64);
    }
    buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((max_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((max_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (!(!(buf).is_null())) {
        mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
        return ((((12 as i32)).wrapping_neg()) as i64);
    }
    pos = buf;
    {
        entry = { {
}
((((((((*((((&raw mut (*(profile)).assignments_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_profile_assigns_list) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut adreno_profile_assigns_list = { {
}
(((((((((*(entry)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_profile_assigns_list) }; entry = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(profile)).assignments_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            len = scnprintf(pos, ((max_size) as u64), ((b"%.8s:%u \0".as_ptr()) as *const u8), (((&raw mut (*(entry)).name)) as *mut u8), (*(entry)).countable);
            { let __old = max_size; let __nv = __old.wrapping_sub(len); max_size = __nv; __nv };
            { let __old = pos; let __nv = __old.wrapping_offset((len) as isize); pos = __nv; __nv };
        }
    }
    size = simple_read_from_buffer(((ubuf) as *mut core::ffi::c_void), max, ppos, ((buf) as *const core::ffi::c_void), ((((((((pos) as usize as isize).wrapping_sub((buf) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64));
    kfree(((buf) as *const core::ffi::c_void));
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
    return size;
}

// source line 546
unsafe extern "C" fn _remove_assignment(mut adreno_dev: *mut adreno_device, mut groupid: u32, mut countable: u32) {
    let mut profile: *mut adreno_profile = (((&raw mut (*(adreno_dev)).profile)) as *mut adreno_profile);
    let mut entry: *mut adreno_profile_assigns_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_profile_assigns_list);
    let mut tmp: *mut adreno_profile_assigns_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_profile_assigns_list);
    {
        { { let __v: *mut adreno_profile_assigns_list = { {
}
((((((((*((((&raw mut (*(profile)).assignments_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_profile_assigns_list) }; entry = __v; __v }; { let __v: *mut adreno_profile_assigns_list = { {
}
(((((((((*(entry)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_profile_assigns_list) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut adreno_profile_assigns_list = tmp; entry = __v; __v }; { let __v: *mut adreno_profile_assigns_list = { {
}
(((((((((*(tmp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_profile_assigns_list) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(profile)).assignments_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((*(entry)).groupid) == (groupid))) && ((((*(entry)).countable) == (countable)))) {
                list_del((((&raw mut (*(entry)).list)) as *mut list_head));
                { let __lp = ((&raw mut (*(profile)).assignment_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                kfree(((entry) as *const core::ffi::c_void));
                adreno_perfcounter_put(adreno_dev, groupid, countable, (((1 as i32)) as u32));
            }
        }
    }
}

// source line 568
unsafe extern "C" fn _add_assignment(mut adreno_dev: *mut adreno_device, mut groupid: u32, mut countable: u32) {
    let mut profile: *mut adreno_profile = (((&raw mut (*(adreno_dev)).profile)) as *mut adreno_profile);
    let mut offset: u32 = 0 as u32;
    let mut offset_hi: u32 = 0 as u32;
    let mut name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    name = adreno_perfcounter_get_name(adreno_dev, groupid);
    if (!(!(name).is_null())) {
        return;
    }
    if _in_assignments_list(profile, groupid, countable) {
        return;
    }
    if (adreno_perfcounter_get(adreno_dev, groupid, countable, (((&raw mut (offset))) as *mut u32), (((&raw mut (offset_hi))) as *mut u32), (0 as u32))) != 0 {
        return;
    }
    if (!(_add_to_assignments_list(profile, name, groupid, countable, offset, offset_hi))) {
        adreno_perfcounter_put(adreno_dev, groupid, countable, (((1 as i32)) as u32));
    }
}

// source line 595
unsafe extern "C" fn _parse_next_assignment(mut adreno_dev: *mut adreno_device, mut str: *mut u8, mut groupid: *mut i32, mut countable: *mut i32, mut remove: *mut bool) -> *mut u8 {
    let mut groupid_str: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut countable_str: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut next_str: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: i32 = 0 as i32;
    (*(groupid)) = ((22 as i32)).wrapping_neg();
    (*(countable)) = ((22 as i32)).wrapping_neg();
    (*(remove)) = ((0 as i32)) != 0;
    '__kf_loop_1: while (((((*(str))) as i32)) == ((32 as i32))) {
        { let __old = str; let __nv = (__old).wrapping_offset(1); str = __nv; __old };
    }
    if (((((*(str))) as i32)) == ((45 as i32))) {
        (*(remove)) = ((1 as i32)) != 0;
        { let __old = str; let __nv = (__old).wrapping_offset(1); str = __nv; __old };
    }
    groupid_str = str;
    '__kf_loop_2: while (((((*(str))) as i32)) != ((58 as i32))) {
        if (((((*(str))) as i32)) == ((0 as i32))) {
            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        }
        (*(str)) = __tolower((*(str)));
        { let __old = str; let __nv = (__old).wrapping_offset(1); str = __nv; __old };
    }
    if ((groupid_str) == (str)) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    (*(str)) = (0 as u8);
    { let __old = str; let __nv = (__old).wrapping_offset(1); str = __nv; __old };
    countable_str = str;
    '__kf_loop_3: while (((((((*(str))) as i32)) != ((32 as i32)))) && ((((((*(str))) as i32)) != ((0 as i32))))) {
        { let __old = str; let __nv = (__old).wrapping_offset(1); str = __nv; __old };
    }
    if ((countable_str) == (str)) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    if (((((*(str))) as i32)) != ((0 as i32))) {
        (*(str)) = (0 as u8);
        next_str = (str).wrapping_offset(((1 as i32)) as isize);
    }
    (*(groupid)) = adreno_perfcounter_get_groupid(adreno_dev, ((groupid_str) as *const u8));
    if (((*(groupid))) < ((0 as i32))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    ret = kstrtou32(((countable_str) as *const u8), (((10 as i32)) as u32), ((countable) as *mut u32));
    if (ret) != 0 {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    return next_str;
}

// source line 658
unsafe extern "C" fn profile_assignments_write(mut filep: *mut file, mut user_buf: *const u8, mut len: u64, mut off: *mut i64) -> i64 {
    let mut device: *mut kgsl_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kgsl_device);
    let mut adreno_dev: *mut adreno_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_device);
    let mut profile: *mut adreno_profile = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_profile);
    let mut size: u64 = 0 as u64;
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut pbuf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut remove_assignment: bool = false;
    let mut groupid: i32 = 0 as i32;
    let mut countable: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_error_free: {
        '__lbl_error_unlock: {
            '__lbl_error_put: {
                device = (((*(filep)).private_data) as *mut kgsl_device);
                adreno_dev = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
                profile = (((&raw mut (*(adreno_dev)).profile)) as *mut adreno_profile);
                size = (0 as u64);
                remove_assignment = ((0 as i32)) != 0;
                if ((((len) >= ((4096 as u64)))) || (((len) == ((0 as u64))))) {
                    return ((((22 as i32)).wrapping_neg()) as i64);
                }
                buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof(((len).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof(((len).wrapping_add((((1 as i32)) as u64))), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
                if ((buf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                    return ((((12 as i32)).wrapping_neg()) as i64);
                }
                if (copy_from_user(((buf) as *mut core::ffi::c_void), ((user_buf) as *const core::ffi::c_void), len)) != 0 {
                    size = ((((14 as i32)).wrapping_neg()) as u64);
                    break '__lbl_error_free;
                }
                mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
                if adreno_profile_enabled(profile) {
                    size = ((((22 as i32)).wrapping_neg()) as u64);
                    break '__lbl_error_unlock;
                }
                ret = adreno_perfcntr_active_oob_get(adreno_dev);
                if (ret) != 0 {
                    size = ((ret) as u64);
                    break '__lbl_error_unlock;
                }
                ret = adreno_idle(device);
                if (ret) != 0 {
                    size = ((((110 as i32)).wrapping_neg()) as u64);
                    break '__lbl_error_put;
                }
                adreno_profile_process_results(adreno_dev);
                pbuf = buf;
                if (((*(profile)).log_buffer) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) {
                    (*(profile)).log_head = (*(profile)).log_buffer;
                    (*(profile)).log_tail = (*(profile)).log_buffer;
                }
                (*(buf).wrapping_offset((len) as isize)) = (0 as u8);
                '__kf_loop_1: while !(pbuf).is_null() {
                    pbuf = _parse_next_assignment(adreno_dev, pbuf, (((&raw mut (groupid))) as *mut i32), (((&raw mut (countable))) as *mut i32), (((&raw mut (remove_assignment))) as *mut bool));
                    if ((((groupid) < ((0 as i32)))) || (((countable) < ((0 as i32))))) {
                        break '__kf_loop_1;
                    }
                    if remove_assignment {
                        _remove_assignment(adreno_dev, ((groupid) as u32), ((countable) as u32));
                    } else {
                        _add_assignment(adreno_dev, ((groupid) as u32), ((countable) as u32));
                    }
                }
                size = len;
            } // label: error_put
            adreno_perfcntr_active_oob_put(adreno_dev);
        } // label: error_unlock
        mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
    } // label: error_free
    kfree(((buf) as *const core::ffi::c_void));
    return ((size) as i64);
    0 as i64
}

// source line 744
unsafe extern "C" fn _pipe_print_pending(mut ubuf: *mut u8, mut max: u64) -> i32 {
    let mut unused: i64 = (0 as i64);
    let mut str: [u8; 23] = [79u8, 112u8, 101u8, 114u8, 97u8, 116u8, 105u8, 111u8, 110u8, 32u8, 87u8, 111u8, 117u8, 108u8, 100u8, 32u8, 66u8, 108u8, 111u8, 99u8, 107u8, 33u8, 0u8];
    return ((simple_read_from_buffer(((ubuf) as *mut core::ffi::c_void), max, (((&raw mut (unused))) as *mut i64), (((((&raw mut (str))) as *mut u8)) as *const core::ffi::c_void), strlen((((((&raw mut (str))) as *mut u8)) as *const u8)))) as i32);
}

// source line 753
unsafe extern "C" fn _pipe_print_results(mut adreno_dev: *mut adreno_device, mut ubuf: *mut u8, mut max: u64) -> i32 {
    let mut profile: *mut adreno_profile = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_profile);
    let mut grp_name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut usr_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut log_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut tmp_log_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut len: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut status: i32 = 0 as i32;
    let mut size: i64 = 0 as i64;
    let mut total_size: i64 = 0 as i64;
    let mut cnt: u32 = 0 as u32;
    let mut api_type: u32 = 0 as u32;
    let mut ctxt_id: u32 = 0 as u32;
    let mut pid: u32 = 0 as u32;
    let mut tid: u32 = 0 as u32;
    let mut ts: u32 = 0 as u32;
    let mut cnt_reg: u32 = 0 as u32;
    let mut pc_start: u64 = 0 as u64;
    let mut pc_end: u64 = 0 as u64;
    let mut api_str: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut format_space: u8 = 0 as u8;
    let mut unused: i64 = 0 as i64;
    let mut pipe_hdr_buf: [u8; 51] = core::mem::zeroed::<[u8; 51]>();
    let mut pipe_cntr_buf: [u8; 63] = core::mem::zeroed::<[u8; 63]>();
    let mut start_lo: u32 = 0 as u32;
    let mut start_hi: u32 = 0 as u32;
    let mut end_lo: u32 = 0 as u32;
    let mut end_hi: u32 = 0 as u32;
    '__lbl_done: {
        profile = (((&raw mut (*(adreno_dev)).profile)) as *mut adreno_profile);
        usr_buf = ubuf;
        log_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        tmp_log_ptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        status = (0 as i32);
        total_size = (0 as i64);
        unused = (0 as i64);
        log_ptr = (*(profile)).log_tail;
        '__kf_loop_1: loop {
            '__kf_dw_1: {
                tmp_log_ptr = log_ptr;
                cnt = (*(log_ptr));
                log_buf_wrapinc((*(profile)).log_buffer, (((&raw mut (log_ptr))) as *mut *mut u32));
                if (((((((((50 as i32)) as u32)).wrapping_add(((cnt).wrapping_mul((((62 as i32)) as u32)))))) as u64)) > (max)) {
                    log_buf_wrapinc_len((*(profile)).log_buffer, (((&raw mut (tmp_log_ptr))) as *mut *mut u32), (((((50 as i32)) as u32)).wrapping_add(((cnt).wrapping_mul((((62 as i32)) as u32))))));
                    log_ptr = tmp_log_ptr;
                    break '__lbl_done;
                }
                if ((((max).wrapping_sub(((((((((usr_buf) as usize as isize).wrapping_sub((ubuf) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64)))) < ((((((((50 as i32)) as u32)).wrapping_add(((cnt).wrapping_mul((((62 as i32)) as u32)))))) as u64))) {
                    log_ptr = tmp_log_ptr;
                    break '__lbl_done;
                }
                api_type = (*(log_ptr));
                api_str = kgsl_context_type(((api_type) as i32));
                log_buf_wrapinc((*(profile)).log_buffer, (((&raw mut (log_ptr))) as *mut *mut u32));
                pid = (*(log_ptr));
                log_buf_wrapinc((*(profile)).log_buffer, (((&raw mut (log_ptr))) as *mut *mut u32));
                tid = (*(log_ptr));
                log_buf_wrapinc((*(profile)).log_buffer, (((&raw mut (log_ptr))) as *mut *mut u32));
                ctxt_id = (*(log_ptr));
                log_buf_wrapinc((*(profile)).log_buffer, (((&raw mut (log_ptr))) as *mut *mut u32));
                ts = (*(log_ptr));
                log_buf_wrapinc((*(profile)).log_buffer, (((&raw mut (log_ptr))) as *mut *mut u32));
                len = scnprintf((((&raw mut (pipe_hdr_buf))) as *mut u8), (50 as u64), ((b"%u %u %u %.5s %u \0".as_ptr()) as *const u8), pid, tid, ctxt_id, api_str, ts);
                size = simple_read_from_buffer(((usr_buf) as *mut core::ffi::c_void), ((max).wrapping_sub(((((((((usr_buf) as usize as isize).wrapping_sub((ubuf) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64))), (((&raw mut (unused))) as *mut i64), (((((&raw mut (pipe_hdr_buf))) as *mut u8)) as *const core::ffi::c_void), ((len) as u64));
                if ((size) < ((0 as i64))) {
                    log_buf_wrapinc_len((*(profile)).log_buffer, (((&raw mut (tmp_log_ptr))) as *mut *mut u32), (((((50 as i32)) as u32)).wrapping_add(((cnt).wrapping_mul((((62 as i32)) as u32))))));
                    log_ptr = tmp_log_ptr;
                    break '__lbl_done;
                }
                unused = (0 as i64);
                { let __old = usr_buf; let __nv = __old.wrapping_offset((size) as isize); usr_buf = __nv; __nv };
                { let __old = total_size; let __nv = __old.wrapping_add(size); total_size = __nv; __nv };
                {
                    i = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((((i) as u32)) < (cnt))) { break '__kf_loop_2; }
                        grp_name = adreno_perfcounter_get_name(adreno_dev, (((((*(log_ptr))) >> (((16 as i32)) as u32))) & ((((65535 as i32)) as u32))));
                        if ((grp_name) == ((core::ptr::null_mut::<core::ffi::c_void>() as *const u8))) {
                            log_buf_wrapinc_len((*(profile)).log_buffer, (((&raw mut (tmp_log_ptr))) as *mut *mut u32), (((((50 as i32)) as u32)).wrapping_add(((cnt).wrapping_mul((((62 as i32)) as u32))))));
                            log_ptr = tmp_log_ptr;
                            break '__lbl_done;
                        }
                        if ((((i) as u32)) == (((cnt).wrapping_sub((((1 as i32)) as u32))))) {
                            format_space = (((10 as i32)) as u8);
                        } else {
                            format_space = (((32 as i32)) as u8);
                        }
                        cnt_reg = (((*(log_ptr))) & ((((65535 as i32)) as u32)));
                        log_buf_wrapinc((*(profile)).log_buffer, (((&raw mut (log_ptr))) as *mut *mut u32));
                        start_lo = (*(log_ptr));
                        log_buf_wrapinc((*(profile)).log_buffer, (((&raw mut (log_ptr))) as *mut *mut u32));
                        start_hi = (*(log_ptr));
                        log_buf_wrapinc((*(profile)).log_buffer, (((&raw mut (log_ptr))) as *mut *mut u32));
                        end_lo = (*(log_ptr));
                        log_buf_wrapinc((*(profile)).log_buffer, (((&raw mut (log_ptr))) as *mut *mut u32));
                        end_hi = (*(log_ptr));
                        log_buf_wrapinc((*(profile)).log_buffer, (((&raw mut (log_ptr))) as *mut *mut u32));
                        pc_start = ((((((start_hi) as u64)) << (((32 as i32)) as u32))) | (((start_lo) as u64)));
                        pc_end = ((((((end_hi) as u64)) << (((32 as i32)) as u32))) | (((end_lo) as u64)));
                        len = scnprintf((((&raw mut (pipe_cntr_buf))) as *mut u8), (62 as u64), ((b"%.8s:%u %llu %llu%c\0".as_ptr()) as *const u8), grp_name, cnt_reg, pc_start, pc_end, ((format_space) as i32));
                        size = simple_read_from_buffer(((usr_buf) as *mut core::ffi::c_void), ((max).wrapping_sub(((((((((usr_buf) as usize as isize).wrapping_sub((ubuf) as usize as isize)) / (core::mem::size_of::<u8>().max(1) as isize))) as i64)) as u64))), (((&raw mut (unused))) as *mut i64), (((((&raw mut (pipe_cntr_buf))) as *mut u8)) as *const core::ffi::c_void), ((len) as u64));
                        if ((size) < ((0 as i64))) {
                            log_buf_wrapinc_len((*(profile)).log_buffer, (((&raw mut (tmp_log_ptr))) as *mut *mut u32), (((((50 as i32)) as u32)).wrapping_add(((cnt).wrapping_mul((((62 as i32)) as u32))))));
                            log_ptr = tmp_log_ptr;
                            break '__lbl_done;
                        }
                        unused = (0 as i64);
                        { let __old = usr_buf; let __nv = __old.wrapping_offset((size) as isize); usr_buf = __nv; __nv };
                        { let __old = total_size; let __nv = __old.wrapping_add(size); total_size = __nv; __nv };
                    }
                }
            }
            if !(((log_ptr) != ((*(profile)).log_head))) { break '__kf_loop_1; }
        }
    } // label: done
    status = ((total_size) as i32);
    (*(profile)).log_tail = log_ptr;
    return status;
    0 as i32
}

// source line 892
unsafe extern "C" fn profile_pipe_print(mut filep: *mut file, mut ubuf: *mut u8, mut max: u64, mut ppos: *mut i64) -> i64 {
    let mut device: *mut kgsl_device = (((*(filep)).private_data) as *mut kgsl_device);
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut profile: *mut adreno_profile = (((&raw mut (*(adreno_dev)).profile)) as *mut adreno_profile);
    let mut usr_buf: *mut u8 = ubuf;
    let mut status: i32 = (0 as i32);
    mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
    '__kf_loop_1: while ((1 as i32)) != 0 {
        status = adreno_profile_process_results(adreno_dev);
        if ((status) > ((0 as i32))) {
            status = _pipe_print_results(adreno_dev, usr_buf, max);
            break '__kf_loop_1;
        }
        if ((((*(filep)).f_flags) & ((((2048 as i32)) as u32)))) != 0 {
            if (((*(profile)).shared_tail) != ((*(profile)).shared_head)) {
                status = _pipe_print_pending(usr_buf, max);
                break '__kf_loop_1;
            }
            status = (0 as i32);
            break '__kf_loop_1;
        }
        mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
        {
            {
            }
            {
                if ({ let mut branch: bool = arch_static_branch((((&raw mut (*((((&raw mut (__tracepoint_sched_set_state_tp).key)) as *mut static_key_false))).key)) as *mut static_key), ((0 as i32)) != 0);
((core::hint::unlikely(branch)) as i64) }) != 0 {
                    __trace_set_current_state((1 as i32));
                }
            }
            {
                {
                }
                {
                    {
                        {
                            {
                            }
                        }
                        {
                            core::ptr::write_volatile(((((((&raw mut (*(get_current())).__state)) as *mut u32)) as *mut u32)) as *mut u32, (((1 as i32)) as u32));
                        }
                    }
                    core::arch::asm!("dmb ish", options(nostack));
                }
            }
        }
        schedule_timeout(((msecs_to_jiffies((((100 as i32)) as u32))) as i64));
        mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
        if (signal_pending(get_current())) != 0 {
            status = (0 as i32);
            break '__kf_loop_1;
        }
    }
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
    return ((status) as i64);
}

// source line 948
unsafe extern "C" fn profile_groups_show(mut s: *mut seq_file, mut unused: *mut core::ffi::c_void) -> i32 {
    let mut device: *mut kgsl_device = (((*(s)).private) as *mut kgsl_device);
    let mut adreno_dev: *mut adreno_device = { {
}
(((((((device) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_device) };
    let mut counters: *const adreno_perfcounters = (*((*(adreno_dev)).gpucore)).perfcounters;
    let mut group: *const adreno_perfcount_group = (core::ptr::null_mut::<core::ffi::c_void>() as *const adreno_perfcount_group);
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut used: i32 = 0 as i32;
    mutex_lock((((&raw mut (*(device)).mutex)) as *mut mutex));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((((i) as u32)) < ((*(counters)).group_count))) { break '__kf_loop_1; }
            group = (((((*(counters)).groups).wrapping_offset((i) as isize))) as *const adreno_perfcount_group);
            used = (0 as i32);
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < ((*(group)).reg_count))) { break '__kf_loop_2; }
                    if ((((*((*(group)).regs).wrapping_offset((j) as isize))).countable) != ((4294967295 as u32))) {
                        { let __old = used; let __nv = (__old).wrapping_add(1); used = __nv; __old };
                    }
                }
            }
            seq_printf(s, ((b"%s %d %d\n\0".as_ptr()) as *const u8), (*(group)).name, (*(group)).reg_count, used);
        }
    }
    mutex_unlock((((&raw mut (*(device)).mutex)) as *mut mutex));
    return (0 as i32);
}

// source line 58
unsafe extern "C" fn profile_groups_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    return single_open(file, Some(profile_groups_show), (*(inode)).i_private);
}

// source line 62
unsafe extern "C" fn profile_enable_fops_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    __simple_attr_check_format(((b"%llu\n\0".as_ptr()) as *const u8), (0 as u64));
    return simple_attr_open(inode, file, Some(profile_enable_get), Some(profile_enable_set), ((b"%llu\n\0".as_ptr()) as *const u8));
}

// source line 999
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_profile_init(mut adreno_dev: *mut adreno_device) {
    let mut device: *mut kgsl_device = (((&raw mut (*(adreno_dev)).dev)) as *mut kgsl_device);
    let mut profile: *mut adreno_profile = (((&raw mut (*(adreno_dev)).profile)) as *mut adreno_profile);
    let mut profile_dir: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    (*(profile)).enabled = ((0 as i32)) != 0;
    if (*(adreno_dev)).hwsched_enabled {
        return;
    }
    (*(profile)).shared_size = (((49152 as u64)) as u32);
    (*(profile)).shared_buffer = kgsl_allocate_global(device, (((((*(profile)).shared_size) as u64)).wrapping_mul((4u64))), (0 as u32), (0 as u64), (0 as u32), ((b"profile\0".as_ptr()) as *const u8));
    if __kforge_is_err((((*(profile)).shared_buffer) as *const core::ffi::c_void)) {
        (*(profile)).shared_size = (0 as u32);
        return;
    }
    INIT_LIST_HEAD((((&raw mut (*(profile)).assignments_list)) as *mut list_head));
    profile_dir = debugfs_create_dir(((b"profiling\0".as_ptr()) as *const u8), (*(device)).d_debugfs);
    if __kforge_is_err(((profile_dir) as *const core::ffi::c_void)) {
        return;
    }
    debugfs_create_file_full(((b"enable\0".as_ptr()) as *const u8), (((420 as i32)) as u16), profile_dir, ((device) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (profile_enable_fops))) as *const file_operations));
    debugfs_create_file_full(((b"blocks\0".as_ptr()) as *const u8), (((292 as i32)) as u16), profile_dir, ((device) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (profile_groups_fops))) as *const file_operations));
    debugfs_create_file_full(((b"pipe\0".as_ptr()) as *const u8), (((292 as i32)) as u16), profile_dir, ((device) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (profile_pipe_fops))) as *const file_operations));
    debugfs_create_file_full(((b"assignments\0".as_ptr()) as *const u8), (((420 as i32)) as u16), profile_dir, ((device) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (profile_assignments_fops))) as *const file_operations));
}

// source line 1037
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_profile_close(mut adreno_dev: *mut adreno_device) {
    let mut profile: *mut adreno_profile = (((&raw mut (*(adreno_dev)).profile)) as *mut adreno_profile);
    let mut entry: *mut adreno_profile_assigns_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_profile_assigns_list);
    let mut tmp: *mut adreno_profile_assigns_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut adreno_profile_assigns_list);
    if (*(adreno_dev)).hwsched_enabled {
        return;
    }
    (*(profile)).enabled = ((0 as i32)) != 0;
    vfree((((*(profile)).log_buffer) as *const core::ffi::c_void));
    (*(profile)).log_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    (*(profile)).log_head = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    (*(profile)).log_tail = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    (*(profile)).shared_head = (0 as u32);
    (*(profile)).shared_tail = (0 as u32);
    (*(profile)).shared_size = (0 as u32);
    (*(profile)).assignment_count = (0 as u32);
    if (!(!(((*(profile)).assignments_list).next).is_null())) {
        return;
    }
    {
        { { let __v: *mut adreno_profile_assigns_list = { {
}
((((((((*((((&raw mut (*(profile)).assignments_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_profile_assigns_list) }; entry = __v; __v }; { let __v: *mut adreno_profile_assigns_list = { {
}
(((((((((*(entry)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_profile_assigns_list) }; tmp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut adreno_profile_assigns_list = tmp; entry = __v; __v }; { let __v: *mut adreno_profile_assigns_list = { {
}
(((((((((*(tmp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut adreno_profile_assigns_list) }; tmp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(entry)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(profile)).assignments_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            list_del((((&raw mut (*(entry)).list)) as *mut list_head));
            kfree(((entry) as *const core::ffi::c_void));
        }
    }
}

// source line 1066
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_profile_process_results(mut adreno_dev: *mut adreno_device) -> i32 {
    let mut profile: *mut adreno_profile = (((&raw mut (*(adreno_dev)).profile)) as *mut adreno_profile);
    let mut shared_buf_tail: u32 = (*(profile)).shared_tail;
    if (*(adreno_dev)).hwsched_enabled {
        return (0 as i32);
    }
    if (!(results_available(adreno_dev, profile, (((&raw mut (shared_buf_tail))) as *mut u32)))) {
        return (0 as i32);
    }
    transfer_results(profile, shared_buf_tail);
    return (1 as i32);
}

// source line 1086
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_profile_preib_processing(mut adreno_dev: *mut adreno_device, mut drawctxt: *mut adreno_context, mut dwords: *mut u32) -> u64 {
    let mut profile: *mut adreno_profile = (((&raw mut (*(adreno_dev)).profile)) as *mut adreno_profile);
    let mut count: i32 = (((*(profile)).assignment_count) as i32);
    let mut entry_head: u32 = (*(profile)).shared_head;
    let mut shared_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut rb: *mut adreno_ringbuffer = (*(adreno_dev)).cur_rb;
    if (*(adreno_dev)).hwsched_enabled {
        return (0 as u64);
    }
    if (((!(!(drawctxt).is_null()))) || ((!(adreno_profile_assignments_ready(profile))))) {
        return (0 as u64);
    }
    if (((((((((((6 as i32)).wrapping_add(((count).wrapping_mul((5 as i32)))))).wrapping_add((((28 as i32)).wrapping_add(((count).wrapping_mul((12 as i32)))))))).wrapping_add((((4 as i32)).wrapping_add(((count).wrapping_mul((8 as i32)))))))) as u32)) >= (shared_buf_available(profile))) {
        return (0 as u64);
    }
    if ((((entry_head).wrapping_add((((((((((6 as i32)).wrapping_add(((count).wrapping_mul((5 as i32)))))).wrapping_add((((28 as i32)).wrapping_add(((count).wrapping_mul((12 as i32)))))))).wrapping_add((((4 as i32)).wrapping_add(((count).wrapping_mul((8 as i32)))))))) as u32)))) >= ((*(profile)).shared_size)) {
        entry_head = (0 as u32);
        (*(profile)).shared_size = (*(profile)).shared_head;
        (*(profile)).shared_head = (0 as u32);
        if (((((((((((6 as i32)).wrapping_add(((count).wrapping_mul((5 as i32)))))).wrapping_add((((28 as i32)).wrapping_add(((count).wrapping_mul((12 as i32)))))))).wrapping_add((((4 as i32)).wrapping_add(((count).wrapping_mul((8 as i32)))))))) as u32)) >= (shared_buf_available(profile))) {
            return (0 as u64);
        }
    }
    shared_ptr = ((((*((*(profile)).shared_buffer)).hostptr) as *mut u32)).wrapping_offset((entry_head) as isize);
    memset(((shared_ptr) as *mut core::ffi::c_void), (0 as i32), (((((((((((6 as i32)).wrapping_add(((count).wrapping_mul((5 as i32)))))).wrapping_add((((28 as i32)).wrapping_add(((count).wrapping_mul((12 as i32)))))))).wrapping_add((((4 as i32)).wrapping_add(((count).wrapping_mul((8 as i32)))))))) as u64)).wrapping_mul((4u64))));
    shared_buf_inc((*(profile)).shared_size, (((&raw mut (*(profile)).shared_head)) as *mut u32), (((((((((6 as i32)).wrapping_add(((count).wrapping_mul((5 as i32)))))).wrapping_add((((28 as i32)).wrapping_add(((count).wrapping_mul((12 as i32)))))))).wrapping_add((((4 as i32)).wrapping_add(((count).wrapping_mul((8 as i32)))))))) as u64));
    return _build_pre_ib_cmds(adreno_dev, profile, entry_head, (((*(rb)).timestamp).wrapping_add((((1 as i32)) as u32))), drawctxt, dwords);
}

// source line 1134
#[unsafe(no_mangle)]
pub unsafe extern "C" fn adreno_profile_postib_processing(mut adreno_dev: *mut adreno_device, mut drawctxt: *mut adreno_context, mut dwords: *mut u32) -> u64 {
    let mut profile: *mut adreno_profile = (((&raw mut (*(adreno_dev)).profile)) as *mut adreno_profile);
    let mut count: i32 = (((*(profile)).assignment_count) as i32);
    let mut entry_head: u32 = (((*(profile)).shared_head).wrapping_sub((((((((((6 as i32)).wrapping_add(((count).wrapping_mul((5 as i32)))))).wrapping_add((((28 as i32)).wrapping_add(((count).wrapping_mul((12 as i32)))))))).wrapping_add((((4 as i32)).wrapping_add(((count).wrapping_mul((8 as i32)))))))) as u32)));
    if (*(adreno_dev)).hwsched_enabled {
        return (0 as u64);
    }
    if (((!(!(drawctxt).is_null()))) || ((!(adreno_profile_assignments_ready(profile))))) {
        return (0 as u64);
    }
    return _build_post_ib_cmds(adreno_dev, profile, entry_head, dwords);
}

