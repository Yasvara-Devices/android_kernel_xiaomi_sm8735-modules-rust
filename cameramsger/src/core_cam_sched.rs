// ===========================================================================
// LAYER 1: Module Core Logic — cam_sched
// Source: qcom/opensource/camera-kernel/drivers/cam_msger/cam_sched.c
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
    pub static mut csdata: *mut cam_sched_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sched_data);
}
use __globals::csdata;

// source line 19
unsafe extern "C" fn sched_dump() {
    let mut i: i32 = (0 as i32);
    let mut csdata_bp: *mut cam_sched_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sched_data);
    { {
}
_printk(((b"\x016struct cam_sched_data[csdata]\n\0".as_ptr()) as *const u8)) };
    if ((csdata) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sched_data))) {
        return;
    }
    rcu_read_lock();
    csdata_bp = { let mut __UNIQUE_ID_rcu_696: *mut cam_sched_data = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (csdata))) as *mut *mut cam_sched_data)) as *const *mut cam_sched_data)) as *const *mut cam_sched_data) };
{
}
__UNIQUE_ID_rcu_696 };
    { {
}
_printk(((b"\x016offset:%d\n\0".as_ptr()) as *const u8), (((*(csdata_bp)).offset) as i32)) };
    { {
}
_printk(((b"\x016ctl_cpus:%*pbl\n\0".as_ptr()) as *const u8), nr_cpu_ids, (((&raw mut (*((((&raw mut (*(csdata_bp)).ctl_cpus)) as *mut cpumask))).bits)) as *mut u64)) };
    { {
}
_printk(((b"\x016CPU-flags:\n\0".as_ptr()) as *const u8)) };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((8 as i32)))) { break '__kf_loop_1; }
            { {
}
_printk(((b"\x016cpu:%d flag:%d\n\0".as_ptr()) as *const u8), i, (((*((((&raw mut (*(csdata_bp)).flag)) as *mut u8)).wrapping_offset((i) as isize))) as i32)) };
        }
    }
    { {
}
_printk(((b"\x016The PID of the managed thread:\n\0".as_ptr()) as *const u8)) };
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((5 as i32)))) { break '__kf_loop_2; }
            if (((*((((&raw mut (*(csdata_bp)).pids)) as *mut i32)).wrapping_offset((i) as isize))) > ((0 as i32))) {
                { {
}
_printk(((b"\x016i:%d %d\n\0".as_ptr()) as *const u8), i, (*((((&raw mut (*(csdata_bp)).pids)) as *mut i32)).wrapping_offset((i) as isize))) };
            }
        }
    }
    rcu_read_unlock();
}

// source line 43
unsafe extern "C" fn clear_cam_sched_data_entity(mut item: *mut cam_sched_data) {
    if ((item) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sched_data))) {
        return;
    }
    (*(item)).offset = (0 as u8);
    cpumask_clear((((&raw mut (*(item)).ctl_cpus)) as *mut cpumask));
    memset((((((&raw mut (*(item)).pids)) as *mut [i32; 5])) as *mut core::ffi::c_void), (0 as i32), (20 as u64));
    memset((((((((((&raw mut (*(item)).flag)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (8 as u64));
}

// source line 52
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sched_ioctl(mut filp: *mut file, mut cmd: u32, mut arg: u64, mut hit: *mut u8) {
    if ((((cmd) as u64)) != ((1074023888 as u64))) {
        return;
    }
    sched_dump();
    (*(hit)) = (((1 as i32)) as u8);
}

// source line 60
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sched_w_pids(mut fp: *mut file, mut buff: *mut u8, mut length: i32, mut hit: *mut u8) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut idx: i32 = 0 as i32;
    let mut cpu: i32 = 0 as i32;
    let mut cpumask: i32 = 0 as i32;
    let mut token_len: i32 = 0 as i32;
    let mut tisot_flag: i32 = 0 as i32;
    let mut token: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rest: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut offset: u8 = 0 as u8;
    let mut pids: [i32; 5] = core::mem::zeroed::<[i32; 5]>();
    let mut pid_tmp: i32 = 0 as i32;
    let mut ctl_cpus: cpumask = core::mem::zeroed::<cpumask>();
    let mut csdata_new: *mut cam_sched_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sched_data);
    let mut csdata_bp: *mut cam_sched_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sched_data);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _r_a_p__v: u64 = 0 as u64;
    let mut __p: *mut *mut cam_sched_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut cam_sched_data);
    let mut __u: __anon_rec_4a72669e4020 = core::mem::zeroed::<__anon_rec_4a72669e4020>();
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                i = (0 as i32);
                j = (0 as i32);
                idx = (0 as i32);
                cpu = (0 as i32);
                cpumask = (0 as i32);
                token_len = (0 as i32);
                tisot_flag = (4 as i32);
                token = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                rest = buff;
                offset = (0 as u8);
                pids = { let mut __init: [i32; 5] = core::mem::zeroed();
__init[0] = (0 as i32);
__init };
                pid_tmp = ((1 as i32)).wrapping_neg();
                csdata_new = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sched_data);
                csdata_bp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sched_data);
                if ((buff) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                    return ((2000 as i32)).wrapping_neg();
                }
                if (debug((1229 as i32))) != 0 {
                    { {
}
_printk(((b"\x016[%s] buff:%s len:%d \n\0".as_ptr()) as *const u8), ((b"cam_sched_w_pids\0".as_ptr()) as *const u8), buff, length) };
                }
                (*(hit)) = (0 as u8);
                if (!((((msger_siwtches) & ((((2 as i32)) as u32)))) != 0)) {
                    return ((1 as i32)).wrapping_neg();
                }
                if ((strncmp(((buff) as *const u8), ((b"ctl\0".as_ptr()) as *const u8), (((3 as i32)) as u64))) == ((0 as i32))) {
                    (*(hit)) = (((1 as i32)) as u8);
                }
                if (!(((*(hit))) != 0)) {
                    return ((1 as i32)).wrapping_neg();
                }
                if ((length) <= ((4 as i32))) {
                    return ((2001 as i32)).wrapping_neg();
                }
                if ((length) >= ((512 as i32))) {
                    return ((2002 as i32)).wrapping_neg();
                }
                if ((strstr(((buff) as *const u8), ((b"|\0".as_ptr()) as *const u8))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                    return ((2002 as i32)).wrapping_neg();
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_wcond_0
            1 => {
                if (!((({ let __v: *mut u8 = strsep((((&raw mut (rest))) as *mut *mut u8), ((b"|\0".as_ptr()) as *const u8)); token = __v; __v }) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))))) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                if (debug((1229 as i32))) != 0 {
                    { {
}
_printk(((b"\x016[%s] idx:%d token:%s sizeof_token:%lu rest:%s \n\0".as_ptr()) as *const u8), ((b"cam_sched_w_pids\0".as_ptr()) as *const u8), idx, token, strnlen(((token) as *const u8), (((60 as i32)) as u64)), rest) };
                }
                if ((((offset) as i32)) >= ((5 as i32))) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                if ((idx) == ((1 as i32))) {
                    if (kstrtoint(((token) as *const u8), (((10 as i32)) as u32), (((&raw mut (cpumask))) as *mut i32))) != 0 {
                        return ((2003 as i32)).wrapping_neg();
                    }
                    if (debug((1229 as i32))) != 0 {
                        { {
}
_printk(((b"\x016[%s] cpumask:%d \n\0".as_ptr()) as *const u8), ((b"cam_sched_w_pids\0".as_ptr()) as *const u8), cpumask) };
                    }
                    if ((cpumask) > ((255 as i32))) {
                        return ((2003 as i32)).wrapping_neg();
                    }
                    if ((cpumask) == ((0 as i32))) {
                        __kforge_lbl = 3; continue '__kforge_sm;
                    }
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                if ((idx) == ((2 as i32))) {
                    if (debug((1229 as i32))) != 0 {
                        { {
}
_printk(((b"\x016[%s] token_len:%lu, %lu, %lu \n\0".as_ptr()) as *const u8), ((b"cam_sched_w_pids\0".as_ptr()) as *const u8), strlen(((token) as *const u8)), strlen(((b"allow\0".as_ptr()) as *const u8)), strlen(((b"neverallow\0".as_ptr()) as *const u8))) };
                    }
                    if ((((strnlen(((token) as *const u8), (((10 as i32)) as u64))) >= (strlen(((b"allow\0".as_ptr()) as *const u8))))) && (((strncmp(((token) as *const u8), ((b"allow\0".as_ptr()) as *const u8), strlen(((b"allow\0".as_ptr()) as *const u8)))) == ((0 as i32))))) {
                        tisot_flag = (2 as i32);
                        __kforge_lbl = 2; continue '__kforge_sm;
                    }
                    if ((((strnlen(((token) as *const u8), (((10 as i32)) as u64))) >= (strlen(((b"neverallow\0".as_ptr()) as *const u8))))) && (((strncmp(((token) as *const u8), ((b"neverallow\0".as_ptr()) as *const u8), strlen(((b"neverallow\0".as_ptr()) as *const u8)))) == ((0 as i32))))) {
                        tisot_flag = (4 as i32);
                        __kforge_lbl = 2; continue '__kforge_sm;
                    }
                    if (debug((1229 as i32))) != 0 {
                        { {
}
_printk(((b"\x016[%s] tisot_flag:%X\n\0".as_ptr()) as *const u8), ((b"cam_sched_w_pids\0".as_ptr()) as *const u8), tisot_flag) };
                    }
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                if ((idx) > ((2 as i32))) {
                    token_len = ((((strnlen(((token) as *const u8), (((60 as i32)) as u64))).wrapping_sub((((1 as i32)) as u64)))) as i32);
                    if ((token_len) <= ((0 as i32))) {
                        __kforge_lbl = 2; continue '__kforge_sm;
                    }
                    if (({ let __v: i32 = find_pid_cmdline(token); pid_tmp = __v; __v }) < ((0 as i32))) {
                        if (debug((1229 as i32))) != 0 {
                            { {
}
_printk(((b"\x016[%s] token:%s pid:%d \n\0".as_ptr()) as *const u8), ((b"cam_sched_w_pids\0".as_ptr()) as *const u8), token, pid_tmp) };
                        }
                        __kforge_lbl = 2; continue '__kforge_sm;
                    }
                    if (debug((1229 as i32))) != 0 {
                        { {
}
_printk(((b"\x016[%s] token:%s pid:%d \n\0".as_ptr()) as *const u8), ((b"cam_sched_w_pids\0".as_ptr()) as *const u8), token, pid_tmp) };
                    }
                    (*((((&raw mut (pids))) as *mut i32)).wrapping_offset(({ let __old = offset; let __nv = (__old).wrapping_add(1); offset = __nv; __old }) as isize)) = pid_tmp;
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: __continue__
            2 => {
                { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_wend_0
            3 => {
                if ((((offset) as i32)) != ((0 as i32))) {
                    {
                        i = (0 as i32);
                        let mut __kf_first_1: bool = true;
                        '__kf_loop_1: loop {
                            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < (((((offset) as i32)).wrapping_sub((1 as i32)))))) { break '__kf_loop_1; }
                            {
                                j = ((i).wrapping_add((1 as i32)));
                                let mut __kf_first_2: bool = true;
                                '__kf_loop_2: loop {
                                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                                    if !(((j) < (((offset) as i32)))) { break '__kf_loop_2; }
                                    if (((*((((&raw mut (pids))) as *mut i32)).wrapping_offset((i) as isize))) < ((*((((&raw mut (pids))) as *mut i32)).wrapping_offset((j) as isize)))) {
                                        { let __lp = ((((((&raw mut (pids))) as *mut i32)).wrapping_offset((i) as isize))) as *mut i32; let __old = *__lp; let __nv = (__old ^ ((*((((&raw mut (pids))) as *mut i32)).wrapping_offset((j) as isize)))); *__lp = __nv; __nv };
                                        { let __lp = ((((((&raw mut (pids))) as *mut i32)).wrapping_offset((j) as isize))) as *mut i32; let __old = *__lp; let __nv = (__old ^ ((*((((&raw mut (pids))) as *mut i32)).wrapping_offset((i) as isize)))); *__lp = __nv; __nv };
                                        { let __lp = ((((((&raw mut (pids))) as *mut i32)).wrapping_offset((i) as isize))) as *mut i32; let __old = *__lp; let __nv = (__old ^ ((*((((&raw mut (pids))) as *mut i32)).wrapping_offset((j) as isize)))); *__lp = __nv; __nv };
                                    }
                                }
                            }
                        }
                    }
                }
                csdata_new = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof((56u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof((56u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut cam_sched_data);
                if ((csdata_new) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sched_data))) {
                    return ((2004 as i32)).wrapping_neg();
                }
                clear_cam_sched_data_entity(csdata_new);
                if ((cpumask) != ((0 as i32))) {
                    {
                        cpu = (0 as i32);
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = cpu; let __nv = (__old).wrapping_add(1); cpu = __nv; __old }; }
                            if !({ { let __v: i32 = ((find_next_bit((((&raw const (*((((((&raw mut (__cpu_possible_mask))) as *mut cpumask)) as *const cpumask))).bits)) as *const u64), (((((32 as i32)) as u32)) as u64), ((cpu) as u64))) as i32); cpu = __v; __v }; ((((cpu) as u32)) < ((((32 as i32)) as u32))) }) { break '__kf_loop_3; }
                            if (((cpumask) & ((((1 as i32)) << ((cpu) as u32))))) != 0 {
                                cpumask_set_cpu(((cpu) as u32), (((&raw mut (ctl_cpus))) as *mut cpumask));
                                (*((((&raw mut (*(csdata_new)).flag)) as *mut u8)).wrapping_offset((cpu) as isize)) = ((tisot_flag) as u8);
                            }
                        }
                    }
                    memcpy((((((((((&raw mut (*(csdata_new)).pids)) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) as *mut i32)) as *mut core::ffi::c_void), (((((((((&raw mut (pids))) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) as *mut i32)) as *const core::ffi::c_void), (20 as u64));
                    (*(csdata_new)).offset = offset;
                    cpumask_copy((((&raw mut (*(csdata_new)).ctl_cpus)) as *mut cpumask), (((((&raw mut (ctl_cpus))) as *mut cpumask)) as *const cpumask));
                    if (debug((1229 as i32))) != 0 {
                        { {
}
_printk(((b"\x016[%s] ctl_cpus:%*pbl \n\0".as_ptr()) as *const u8), ((b"cam_sched_w_pids\0".as_ptr()) as *const u8), nr_cpu_ids, (((&raw mut (*((((&raw mut (ctl_cpus))) as *mut cpumask))).bits)) as *mut u64)) };
                    }
                }
                csdata_bp = csdata;
                { let mut _r_a_p__v: u64 = ((csdata_new) as u64);
{
    {
    }
    {
        let mut __p: *mut *mut cam_sched_data = (((&raw mut (csdata))) as *mut *mut cam_sched_data);
        let mut __u: __anon_rec_4a72669e4020 = { let mut __init: __anon_rec_4a72669e4020 = core::mem::zeroed();
__init.__val = ((_r_a_p__v) as *mut cam_sched_data);
__init };
        {
            {
            }
        }
        kasan_check_write(((__p) as *const core::ffi::c_void), (((8u64)) as u32));
        {
            __kabi_asm_cameramsger_cam_sched_1(((__p) as *mut (*mut core::ffi::c_void)), (*((((((&raw mut (__u).__c)) as *mut u8)) as *mut u64))));
        }
    }
}
 };
                synchronize_rcu();
                kfree(((csdata_bp) as *const core::ffi::c_void));
                return length;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 197
unsafe extern "C" fn effect_cpu_action(mut p: *mut task_struct, mut cpu: i32, mut flag: *mut u8, mut ctl_proc: *mut bool, mut offset: *mut i32) -> bool {
    let mut ret: bool = false;
    let mut i: i32 = 0 as i32;
    let mut pids_tmp: [i32; 5] = core::mem::zeroed::<[i32; 5]>();
    let mut __UNIQUE_ID_rcu_700: *mut cam_sched_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sched_data);
    let mut __UNIQUE_ID_rcu_702: *mut cam_sched_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sched_data);
    let mut __UNIQUE_ID_rcu_704: *mut cam_sched_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sched_data);
    let mut __UNIQUE_ID_rcu_706: *mut cam_sched_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sched_data);
    '__lbl___func_done__: {
        ret = ((0 as i32)) != 0;
        i = (0 as i32);
        pids_tmp = { let mut __init: [i32; 5] = core::mem::zeroed();
__init[0] = (0 as i32);
__init };
        if (((((((!(!(p).is_null()))) || ((((*(p)).mm) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut mm_struct)))))) || ((!(cpu_active(((cpu) as u32))))))) || ((((*(p)).nr_cpus_allowed) <= ((2 as i32))))) {
            return ret;
        }
        rcu_read_lock();
        if (((((*((((&raw mut (*({ let mut __UNIQUE_ID_rcu_700: *mut cam_sched_data = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (csdata))) as *mut *mut cam_sched_data)) as *const *mut cam_sched_data)) as *const *mut cam_sched_data) };
{
}
__UNIQUE_ID_rcu_700 })).flag)) as *mut u8)).wrapping_offset((cpu) as isize))) as i32)) == ((0 as i32))) {
            rcu_read_unlock();
            return ret;
        }
        (*(flag)) = (*((((&raw mut (*({ let mut __UNIQUE_ID_rcu_702: *mut cam_sched_data = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (csdata))) as *mut *mut cam_sched_data)) as *const *mut cam_sched_data)) as *const *mut cam_sched_data) };
{
}
__UNIQUE_ID_rcu_702 })).flag)) as *mut u8)).wrapping_offset((cpu) as isize));
        (*(offset)) = (((*({ let mut __UNIQUE_ID_rcu_704: *mut cam_sched_data = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (csdata))) as *mut *mut cam_sched_data)) as *const *mut cam_sched_data)) as *const *mut cam_sched_data) };
{
}
__UNIQUE_ID_rcu_704 })).offset) as i32);
        memcpy((((((((((&raw mut (pids_tmp))) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) as *mut i32)) as *mut core::ffi::c_void), (((((((((&raw mut (*({ let mut __UNIQUE_ID_rcu_706: *mut cam_sched_data = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (csdata))) as *mut *mut cam_sched_data)) as *const *mut cam_sched_data)) as *const *mut cam_sched_data) };
{
}
__UNIQUE_ID_rcu_706 })).pids)) as *mut i32)).wrapping_offset(((0 as i32)) as isize))) as *mut i32)) as *const core::ffi::c_void), (20 as u64));
        rcu_read_unlock();
        if (((*(offset))) == ((0 as i32))) {
            (*(ctl_proc)) = ((1 as i32)) != 0;
            ret = ((1 as i32)) != 0;
            break '__lbl___func_done__;
        }
        if ((((((*(flag))) as i32)) & ((4 as i32)))) != 0 {
            if (((((*(p)).tgid) > ((*((((&raw mut (pids_tmp))) as *mut i32)).wrapping_offset(((0 as i32)) as isize))))) || ((((*(p)).tgid) < ((*((((&raw mut (pids_tmp))) as *mut i32)).wrapping_offset(((((*(offset))).wrapping_sub((1 as i32)))) as isize)))))) {
                break '__lbl___func_done__;
            }
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((*(offset))))) { break '__kf_loop_1; }
                    if (((*(p)).tgid) == ((*((((&raw mut (pids_tmp))) as *mut i32)).wrapping_offset((i) as isize)))) {
                        (*(ctl_proc)) = ((1 as i32)) != 0;
                        ret = ((1 as i32)) != 0;
                        break '__lbl___func_done__;
                    }
                }
            }
        }
        if ((((((*(flag))) as i32)) & ((2 as i32)))) != 0 {
            ret = ((1 as i32)) != 0;
            if (((((*(p)).tgid) > ((*((((&raw mut (pids_tmp))) as *mut i32)).wrapping_offset(((0 as i32)) as isize))))) || ((((*(p)).tgid) < ((*((((&raw mut (pids_tmp))) as *mut i32)).wrapping_offset(((((*(offset))).wrapping_sub((1 as i32)))) as isize)))))) {
                break '__lbl___func_done__;
            }
            {
                i = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((*(offset))))) { break '__kf_loop_2; }
                    if (((*(p)).tgid) == ((*((((&raw mut (pids_tmp))) as *mut i32)).wrapping_offset((i) as isize)))) {
                        (*(ctl_proc)) = ((1 as i32)) != 0;
                        ret = ((0 as i32)) != 0;
                        break '__lbl___func_done__;
                    }
                }
            }
        }
    } // label: __func_done__
    if (debug((1229 as i32))) != 0 {
        { {
}
_printk(((b"\x016[%s] %s:%d cpu:%d ret:%d \n\0".as_ptr()) as *const u8), ((b"effect_cpu_action\0".as_ptr()) as *const u8), (((&raw mut (*(p)).comm)) as *mut u8), (*(p)).pid, cpu, ((ret) as i32)) };
    }
    return ret;
    false
}

// source line 254
unsafe extern "C" fn filter_cpu(mut p: *mut task_struct, mut prev_cpu: i32, mut cpu: *mut i32, mut ctl_proc: bool, mut flag: i32, mut offset: i32) {
    let mut cpuidx: i32 = ((1 as i32)).wrapping_neg();
    let mut is_ctl: bool = ((0 as i32)) != 0;
    let mut allowed_cpus: cpumask = core::mem::zeroed::<cpumask>();
    if ((p) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut task_struct))) {
        return;
    }
    cpumask_clear((((&raw mut (allowed_cpus))) as *mut cpumask));
    if (debug((1229 as i32))) != 0 {
        { {
}
_printk(((b"\x016[%s] %s-%d cpu:%d ctl_proc:%d flag:%d offset:%d \n\0".as_ptr()) as *const u8), ((b"filter_cpu\0".as_ptr()) as *const u8), (((&raw mut (*(p)).comm)) as *mut u8), (*(p)).pid, (*(cpu)), ((ctl_proc) as i32), flag, offset) };
    }
    rcu_read_lock();
    is_ctl = cpumask_test_cpu(prev_cpu, (((((&raw mut (*({ let mut __UNIQUE_ID_rcu_708: *mut cam_sched_data = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (csdata))) as *mut *mut cam_sched_data)) as *const *mut cam_sched_data)) as *const *mut cam_sched_data) };
{
}
__UNIQUE_ID_rcu_708 })).ctl_cpus)) as *mut cpumask)) as *const cpumask));
    cpumask_andnot((((&raw mut (allowed_cpus))) as *mut cpumask), (*(p)).cpus_ptr, (((((&raw mut (*({ let mut __UNIQUE_ID_rcu_710: *mut cam_sched_data = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (csdata))) as *mut *mut cam_sched_data)) as *const *mut cam_sched_data)) as *const *mut cam_sched_data) };
{
}
__UNIQUE_ID_rcu_710 })).ctl_cpus)) as *mut cpumask)) as *const cpumask));
    rcu_read_unlock();
    if (debug((1229 as i32))) != 0 {
        { {
}
_printk(((b"\x016[%s] %s-%d cpu:%d allowed_cpus:%*pbl\n\0".as_ptr()) as *const u8), ((b"filter_cpu\0".as_ptr()) as *const u8), (((&raw mut (*(p)).comm)) as *mut u8), (*(p)).pid, (*(cpu)), nr_cpu_ids, (((&raw mut (*((((&raw mut (allowed_cpus))) as *mut cpumask))).bits)) as *mut u64)) };
    }
    if cpumask_empty((((((&raw mut (allowed_cpus))) as *mut cpumask)) as *const cpumask)) {
        return;
    }
    cpuidx = prev_cpu;
    if is_ctl {
        cpuidx = ((cpumask_first((((((&raw mut (allowed_cpus))) as *mut cpumask)) as *const cpumask))) as i32);
    }
    if ((((((offset) == ((0 as i32)))) || (((((flag) == ((2 as i32)))) && ((!(ctl_proc))))))) || (((((flag) == ((4 as i32)))) && ((((ctl_proc) as i32)) != 0)))) {
        (*(cpu)) = cpuidx;
    }
}

// source line 289
unsafe extern "C" fn xmi_rvh_is_cpu_allowed(mut unused: *mut core::ffi::c_void, mut p: *mut task_struct, mut cpu: i32, mut allowed: *mut bool) {
    let mut flag: u8 = (0 as u8);
    let mut offset: i32 = (0 as i32);
    let mut ctl_proc: bool = ((0 as i32)) != 0;
    if (!((((msger_siwtches) & ((((2 as i32)) as u32)))) != 0)) {
        return;
    }
    if effect_cpu_action(p, cpu, (((&raw mut (flag))) as *mut u8), (((&raw mut (ctl_proc))) as *mut bool), (((&raw mut (offset))) as *mut i32)) {
        if ((offset) == ((0 as i32))) {
            (*(allowed)) = ((0 as i32)) != 0;
            return;
        }
        (*(allowed)) = ((1 as i32)) != 0;
        if ((((((((flag) as i32)) == ((2 as i32)))) && ((!(ctl_proc))))) || (((((((flag) as i32)) == ((4 as i32)))) && ((((ctl_proc) as i32)) != 0)))) {
            (*(allowed)) = ((0 as i32)) != 0;
        }
        if (debug((1229 as i32))) != 0 {
            { {
}
_printk(((b"\x016[%s] %s-%d cpu:%d allowed:%d\n\0".as_ptr()) as *const u8), ((b"xmi_rvh_is_cpu_allowed\0".as_ptr()) as *const u8), (((&raw mut (*(p)).comm)) as *mut u8), (*(p)).pid, cpu, (((*(allowed))) as i32)) };
        }
    }
}

// source line 312
unsafe extern "C" fn xmi_rvh_select_task_rq_fair(mut unused: *mut core::ffi::c_void, mut p: *mut task_struct, mut prev_cpu: i32, mut sd_flag: i32, mut wake_flags: i32, mut new_cpu: *mut i32) {
    let mut flag: u8 = (0 as u8);
    let mut offset: i32 = (0 as i32);
    let mut ctl_proc: bool = ((0 as i32)) != 0;
    if (!((((msger_siwtches) & ((((2 as i32)) as u32)))) != 0)) {
        return;
    }
    if effect_cpu_action(p, (*(new_cpu)), (((&raw mut (flag))) as *mut u8), (((&raw mut (ctl_proc))) as *mut bool), (((&raw mut (offset))) as *mut i32)) {
        if (debug((1229 as i32))) != 0 {
            { {
}
_printk(((b"\x016[%s-begin] %s-%d prev_cpu:%d new_cpu:%d\n\0".as_ptr()) as *const u8), ((b"xmi_rvh_select_task_rq_fair\0".as_ptr()) as *const u8), (((&raw mut (*(p)).comm)) as *mut u8), (*(p)).pid, prev_cpu, (*(new_cpu))) };
        }
        filter_cpu(p, prev_cpu, new_cpu, ctl_proc, ((flag) as i32), offset);
        if (((*(new_cpu))) == (((1 as i32)).wrapping_neg())) {
            (*(new_cpu)) = prev_cpu;
        }
        if (debug((1229 as i32))) != 0 {
            { {
}
_printk(((b"\x016[%s-finish] %s-%d prev_cpu:%d new_cpu:%d\n\0".as_ptr()) as *const u8), ((b"xmi_rvh_select_task_rq_fair\0".as_ptr()) as *const u8), (((&raw mut (*(p)).comm)) as *mut u8), (*(p)).pid, prev_cpu, (*(new_cpu))) };
        }
    }
}

// source line 332
unsafe extern "C" fn xmi_can_migrate_task(mut unused: *mut core::ffi::c_void, mut p: *mut task_struct, mut dst_cpu: i32, mut can_migrate: *mut i32) {
    let mut flag: u8 = 0 as u8;
    let mut offset: i32 = 0 as i32;
    let mut ctl_proc: bool = false;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                flag = (0 as u8);
                offset = (0 as i32);
                ctl_proc = ((0 as i32)) != 0;
                if (!((((msger_siwtches) & ((((2 as i32)) as u32)))) != 0)) {
                    return;
                }
                if (!(effect_cpu_action(p, dst_cpu, (((&raw mut (flag))) as *mut u8), (((&raw mut (ctl_proc))) as *mut bool), (((&raw mut (offset))) as *mut i32)))) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                if (debug((1229 as i32))) != 0 {
                    { {
}
_printk(((b"\x016[%s-begin] %s-%d dest_cpu:%d cam_migrate:%d ctl_proc:%d flag:%d\n\0".as_ptr()) as *const u8), ((b"xmi_can_migrate_task\0".as_ptr()) as *const u8), (((&raw mut (*(p)).comm)) as *mut u8), (*(p)).pid, dst_cpu, (*(can_migrate)), ((ctl_proc) as i32), ((flag) as i32)) };
                }
                if ((offset) == ((0 as i32))) {
                    (*(can_migrate)) = (0 as i32);
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                (*(can_migrate)) = (1 as i32);
                if ((((((flag) as i32)) == ((2 as i32)))) && ((!(ctl_proc)))) {
                    (*(can_migrate)) = (0 as i32);
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                if ((((((flag) as i32)) == ((4 as i32)))) && ((((ctl_proc) as i32)) != 0)) {
                    (*(can_migrate)) = (0 as i32);
                }
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __func_done_
            1 => {
                if (debug((1229 as i32))) != 0 {
                    { {
}
_printk(((b"\x016[%s-finish] %s-%d dest_cpu:%d cam_migrate:%d\n\0".as_ptr()) as *const u8), ((b"xmi_can_migrate_task\0".as_ptr()) as *const u8), (((&raw mut (*(p)).comm)) as *mut u8), (*(p)).pid, dst_cpu, (*(can_migrate))) };
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: __kf_if_end_0
            2 => {
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
}

// source line 365
unsafe extern "C" fn xmi_sched_newidle_balance(mut unused: *mut core::ffi::c_void, mut this_rq: *mut rq, mut rf: *mut rq_flags, mut pulled_task: *mut i32, mut done: *mut i32) {
    let mut this_cpu: u32 = { {
    __preempt_count_add((1 as i32));
    core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
}
(*(((get_current()) as *mut thread_info))).cpu };
    {
        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
        if core::hint::unlikely(__preempt_count_dec_and_test()) {
            preempt_schedule();
        }
    }
    if (!((((msger_siwtches) & ((((2 as i32)) as u32)))) != 0)) {
        return;
    }
    if (((*(pulled_task))) == ((1 as i32))) {
        return;
    }
    rcu_read_lock();
    if (((((*((((&raw mut (*({ let mut __UNIQUE_ID_rcu_712: *mut cam_sched_data = { {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut (csdata))) as *mut *mut cam_sched_data)) as *const *mut cam_sched_data)) as *const *mut cam_sched_data) };
{
}
__UNIQUE_ID_rcu_712 })).flag)) as *mut u8)).wrapping_offset((this_cpu) as isize))) as i32)) == ((0 as i32))) {
        rcu_read_unlock();
        return;
    }
    (*(done)) = (1 as i32);
    rcu_read_unlock();
    if (debug((1229 as i32))) != 0 {
        { {
}
_printk(((b"\x016[%s] this-cpu:%d done:%d pulled_task:%d \n\0".as_ptr()) as *const u8), ((b"xmi_sched_newidle_balance\0".as_ptr()) as *const u8), this_cpu, (*(done)), (*(pulled_task))) };
    }
}

// source line 387
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sched_init() {
    csdata = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kmalloc_noprof((56u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kmalloc_noprof((56u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut cam_sched_data);
    if ((csdata) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sched_data))) {
        if (debug((1229 as i32))) != 0 {
            { {
}
_printk(((b"\x016[%s] struct xmi_cam_sched init failed.\n\0".as_ptr()) as *const u8), ((b"cam_sched_init\0".as_ptr()) as *const u8)) };
        }
        return;
    }
    clear_cam_sched_data_entity(csdata);
    register_trace_android_rvh_is_cpu_allowed(Some(xmi_rvh_is_cpu_allowed), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    register_trace_android_rvh_can_migrate_task(Some(xmi_can_migrate_task), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    register_trace_android_rvh_select_task_rq_fair(Some(xmi_rvh_select_task_rq_fair), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    register_trace_android_rvh_sched_newidle_balance(Some(xmi_sched_newidle_balance), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (debug((1229 as i32))) != 0 {
        { {
}
_printk(((b"\x016 %s finish. \n\0".as_ptr()) as *const u8), ((b"cam_sched_init\0".as_ptr()) as *const u8)) };
    }
}

