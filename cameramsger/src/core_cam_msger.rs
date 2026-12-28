// ===========================================================================
// LAYER 1: Module Core Logic — cam_msger
// Source: qcom/opensource/camera-kernel/drivers/cam_msger/cam_msger.c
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
    #[unsafe(no_mangle)]
    pub static mut msger_siwtches: u32 = (((1 as i32)) as u32);
    pub static mut c_msger_dev: cammsger_dev = unsafe { core::mem::zeroed() };
    pub static mut submodules: [submodule; 2] = unsafe { { let mut __init: [submodule; 2] = core::mem::zeroed();
__init[0].init = Some(cam_sched_init);
__init[0].write = Some(cam_sched_w_pids);
__init[0].read = (Option::<unsafe extern "C" fn(*mut file, *mut u8, i32, *mut u8) -> i32>::None);
__init[0].poll = (Option::<unsafe extern "C" fn(*mut file, *mut poll_table_struct, *mut u8) -> u32>::None);
__init[0].ioctl = Some(cam_sched_ioctl);
__init[0].release = (Option::<unsafe extern "C" fn(*mut inode, *mut file)>::None);
__init[1].init = (Option::<unsafe extern "C" fn()>::None);
__init[1].write = Some(get_tgid_by_cmdline);
__init[1].read = (Option::<unsafe extern "C" fn(*mut file, *mut u8, i32, *mut u8) -> i32>::None);
__init[1].poll = (Option::<unsafe extern "C" fn(*mut file, *mut poll_table_struct, *mut u8) -> u32>::None);
__init[1].ioctl = (Option::<unsafe extern "C" fn(*mut file, u32, u64, *mut u8)>::None);
__init[1].release = (Option::<unsafe extern "C" fn(*mut inode, *mut file)>::None);
__init } };
}
pub use __globals::msger_siwtches;
use __globals::c_msger_dev;
use __globals::submodules;

core::arch::global_asm!(".globl init_module\n.set init_module, cameramsger_init");

// source line 45
#[unsafe(no_mangle)]
pub unsafe extern "C" fn debug(mut log_type: i32) -> u8 {
    return ((((log_type) == ((c_msger_dev).debug))) as u8);
}

// source line 50
unsafe extern "C" fn dump() {
    let mut j: i32 = (0 as i32);
    let mut idx: i32 = (0 as i32);
    mutex_lock((((&raw mut (c_msger_dev).g_lock)) as *mut mutex));
    { {
}
_printk(((b"\x016Reader count%d debug:%d\n\0".as_ptr()) as *const u8), (c_msger_dev).r_entity_count, (c_msger_dev).debug) };
    {
        idx = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((idx) < ((7 as i32)))) { break '__kf_loop_1; }
            if (!((((*((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((idx) as isize))).used) != 0)) {
                continue '__kf_loop_1;
            }
            { {
}
_printk(((b"\x016Reader %s:\n\0".as_ptr()) as *const u8), (((&raw mut ((*((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((idx) as isize))).name)) as *mut u8)) };
            { {
}
_printk(((b"\x016   used:%d pid:%d tid:%d fp:%p name:%s:\n\0".as_ptr()) as *const u8), ((*((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((idx) as isize))).used, ((*((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((idx) as isize))).tgid, ((*((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((idx) as isize))).pid, ((*((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((idx) as isize))).fp, (((&raw mut ((*((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((idx) as isize))).name)) as *mut u8)) };
            { {
}
_printk(((b"\x016    front:%d rear:%d Messages:\n\0".as_ptr()) as *const u8), ((*((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((idx) as isize))).front, ((*((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((idx) as isize))).rear) };
            { {
}
_printk(((b"\x016Message List:\n\0".as_ptr()) as *const u8)) };
            {
                j = (0 as i32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((j) < ((16 as i32)))) { break '__kf_loop_2; }
                    { {
}
_printk(((b"\x016    %d:from:%s to:%s [%s]\n\0".as_ptr()) as *const u8), j, (((&raw mut ((*((((&raw mut ((*((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((idx) as isize))).msgs)) as *mut m_item)).wrapping_offset((j) as isize))).from)) as *mut u8), (((&raw mut ((*((((&raw mut ((*((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((idx) as isize))).msgs)) as *mut m_item)).wrapping_offset((j) as isize))).to)) as *mut u8), (((&raw mut ((*((((&raw mut ((*((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((idx) as isize))).msgs)) as *mut m_item)).wrapping_offset((j) as isize))).data)) as *mut u8)) };
                }
            }
        }
    }
    mutex_unlock((((&raw mut (c_msger_dev).g_lock)) as *mut mutex));
}

// source line 81
unsafe extern "C" fn clear_r_entity(mut idx: i32) {
    if ((((idx) < ((0 as i32)))) || (((idx) >= ((7 as i32))))) {
        return;
    }
    mutex_lock((((&raw mut (c_msger_dev).g_lock)) as *mut mutex));
    ((*((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((idx) as isize))).pid = (0 as i32);
    ((*((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((idx) as isize))).tgid = (0 as i32);
    ((*((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((idx) as isize))).used = (0 as i32);
    ((*((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((idx) as isize))).rear = (0 as i32);
    ((*((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((idx) as isize))).front = (0 as i32);
    ((*((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((idx) as isize))).fp = (core::ptr::null_mut::<core::ffi::c_void>() as *mut file);
    memset((((((&raw mut ((*((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((idx) as isize))).name)) as *mut [u8; 60])) as *mut core::ffi::c_void), (0 as i32), (60 as u64));
    memset((((((&raw mut ((*((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((idx) as isize))).msgs)) as *mut [m_item; 16])) as *mut core::ffi::c_void), (0 as i32), (34752 as u64));
    { let __lp = ((&raw mut (c_msger_dev).r_entity_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    mutex_unlock((((&raw mut (c_msger_dev).g_lock)) as *mut mutex));
    __wake_up((((&raw mut ((*((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((idx) as isize))).wait_queue)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
}

// source line 102
unsafe extern "C" fn find_reader_by_fp(mut filp: *mut file) -> i32 {
    let mut idx: i32 = (0 as i32);
    if ((filp) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut file))) {
        return idx;
    }
    {
        idx = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((idx) < ((7 as i32)))) { break '__kf_loop_1; }
            if (!((((*((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((idx) as isize))).used) != 0)) {
                continue '__kf_loop_1;
            }
            if ((((*((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((idx) as isize))).fp) == (filp)) {
                return idx;
            }
        }
    }
    return idx;
}

// source line 115
unsafe extern "C" fn find_reader_by_name_or_tgid(mut name: *mut u8, mut tgid: i32) -> i32 {
    let mut idx: i32 = (0 as i32);
    {
        idx = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((idx) < ((7 as i32)))) { break '__kf_loop_1; }
            if (!((((*((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((idx) as isize))).used) != 0)) {
                continue '__kf_loop_1;
            }
            if ((((name) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)))) && (((strcmp(((name) as *const u8), (((((&raw mut ((*((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((idx) as isize))).name)) as *mut u8)) as *const u8))) == ((0 as i32))))) {
                return idx;
            }
            if ((((tgid) > ((0 as i32)))) && (((((*((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((idx) as isize))).tgid) == (tgid)))) {
                return idx;
            }
        }
    }
    return idx;
}

// source line 130
unsafe extern "C" fn find_new_reader_idx() -> i32 {
    let mut idx: i32 = (0 as i32);
    if (debug((1228 as i32))) != 0 {
        { {
}
_printk(((b"\x016find_new_reader_idx \n\0".as_ptr()) as *const u8)) };
    }
    {
        idx = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((idx) < ((7 as i32)))) { break '__kf_loop_1; }
            if (!((((*((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((idx) as isize))).used) != 0)) {
                return idx;
            }
        }
    }
    return idx;
}

// source line 141
unsafe extern "C" fn cameramsger_open(mut inode: *mut inode, mut filp: *mut file) -> i32 {
    if (debug((1228 as i32))) != 0 {
        { {
}
_printk(((b"\x016cameramsger_open, thread:%d file:%p\n\0".as_ptr()) as *const u8), (*(get_current())).pid, filp) };
    }
    return (0 as i32);
}

// source line 147
unsafe extern "C" fn cameramsger_poll(mut file: *mut file, mut poll_table: *mut poll_table_struct) -> u32 {
    let mut mask: u32 = (0 as u32);
    let mut hit: u8 = (0 as u8);
    let mut idx: i32 = (0 as i32);
    let mut len_submodules: i32 = (0 as i32);
    if (((msger_siwtches) & ((((1 as i32)) as u32)))) != 0 {
        if (debug((1228 as i32))) != 0 {
            { {
}
_printk(((b"\x016cameramsger_poll pid:%d tid:%d file:%p\n\0".as_ptr()) as *const u8), (*(get_current())).tgid, (*(get_current())).pid, file) };
        }
        mutex_lock((((&raw mut (c_msger_dev).g_lock)) as *mut mutex));
        {
            idx = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                if !(((idx) < ((7 as i32)))) { break '__kf_loop_1; }
                if (!((((*((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((idx) as isize))).used) != 0)) {
                    continue '__kf_loop_1;
                }
                if ((((*((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((idx) as isize))).fp) != (file)) {
                    continue '__kf_loop_1;
                }
                if (((*(get_current())).tgid) != (((*((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((idx) as isize))).tgid)) {
                    continue '__kf_loop_1;
                }
                break '__kf_loop_1;
            }
        }
        mutex_unlock((((&raw mut (c_msger_dev).g_lock)) as *mut mutex));
        if ((idx) < ((7 as i32))) {
            if ((((*((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((idx) as isize))).front) != (((*((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((idx) as isize))).rear)) {
                mask = (((65 as i32)) as u32);
                if (debug((1228 as i32))) != 0 {
                    { {
}
_printk(((b"\x016cameramsger_poll tid:%d have messages.\n\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                }
                return mask;
            }
            if (debug((1228 as i32))) != 0 {
                { {
}
_printk(((b"\x016cameramsger_poll poll_wait_begin.\n\0".as_ptr()) as *const u8)) };
            }
            poll_wait(file, (((&raw mut ((*((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((idx) as isize))).wait_queue)) as *mut wait_queue_head), poll_table);
            if (debug((1228 as i32))) != 0 {
                { {
}
_printk(((b"\x016cameramsger_poll poll_wait_end.\n\0".as_ptr()) as *const u8)) };
            }
            if ((((*((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((idx) as isize))).front) == (((*((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((idx) as isize))).rear)) {
                mask = (0 as u32);
                return mask;
            }
            mask = (((65 as i32)) as u32);
            if (debug((1228 as i32))) != 0 {
                { {
}
_printk(((b"\x016cameramsger_poll reader pid:%d tid:%d fp:%p have messages.\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(get_current())).tgid, file) };
            }
            return mask;
        }
    }
    len_submodules = (((2 as u64)) as i32);
    {
        idx = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((idx) < (len_submodules))) { break '__kf_loop_2; }
            if ((((match (((*((((&raw mut (submodules))) as *mut submodule)).wrapping_offset((idx) as isize))).poll) { Some(__f) => __f as usize, None => 0usize }) as u64)) != ((0 as u64))) {
                mask = ((((*((((&raw mut (submodules))) as *mut submodule)).wrapping_offset((idx) as isize))).poll).unwrap_unchecked())(file, poll_table, (((&raw mut (hit))) as *mut u8));
                if (hit) != 0 {
                    return mask;
                }
            }
        }
    }
    return mask;
}

// source line 207
unsafe extern "C" fn cameramsger_read(mut fp: *mut file, mut buff: *mut u8, mut length: u64, mut ppos: *mut i64) -> i64 {
    let mut hit: u8 = 0 as u8;
    let mut idx: i32 = 0 as i32;
    let mut len: i32 = 0 as i32;
    let mut len_submodules: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut reader: *mut r_entity = (core::ptr::null_mut::<core::ffi::c_void>() as *mut r_entity);
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                hit = (0 as u8);
                idx = (0 as i32);
                len = (0 as i32);
                len_submodules = (0 as i32);
                ret = ((1016 as i32)).wrapping_neg();
                reader = (core::ptr::null_mut::<core::ffi::c_void>() as *mut r_entity);
                if (!((((msger_siwtches) & ((((1 as i32)) as u32)))) != 0)) {
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                mutex_lock((((&raw mut (c_msger_dev).g_lock)) as *mut mutex));
                {
                    idx = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                        if !(((idx) < ((7 as i32)))) { break '__kf_loop_1; }
                        reader = (((((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((idx) as isize))) as *mut r_entity);
                        if (!(((*(reader)).used) != 0)) {
                            continue '__kf_loop_1;
                        }
                        if (((*(reader)).fp) != (fp)) {
                            continue '__kf_loop_1;
                        }
                        if (((*(get_current())).tgid) != ((*(reader)).tgid)) {
                            continue '__kf_loop_1;
                        }
                        break '__kf_loop_1;
                    }
                }
                if (!(((idx) < ((7 as i32))))) {
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                if (((*(reader)).front) == ((*(reader)).rear)) {
                    ret = ((1016 as i32)).wrapping_neg();
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                if (debug((1228 as i32))) != 0 {
                    { {
}
_printk(((b"\x016cameramsger_read find message curr-tid:%d c_msger_dev.readers[idx]_info pid:%d file:%p.\n\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(reader)).tgid, (*(reader)).fp) };
                }
                len = (((if ((length) < ((((2048 as i32)) as u64))) { length } else { (((2048 as i32)) as u64) })) as i32);
                ret = ((copy_to_user(((buff) as *mut core::ffi::c_void), (((((&raw mut ((*((((&raw mut (*(reader)).msgs)) as *mut m_item)).wrapping_offset(((*(reader)).front) as isize))).data)) as *mut [u8; 2048])) as *const core::ffi::c_void), ((len) as u64))) as i32);
                if ((ret) == ((0 as i32))) {
                    ret = ((strnlen((((((((((&raw mut ((*((((&raw mut (*(reader)).msgs)) as *mut m_item)).wrapping_offset(((*(reader)).front) as isize))).data)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const u8), ((len) as u64))) as i32);
                } else {
                    if ((ret) > ((0 as i32))) {
                        ret = ((1017 as i32)).wrapping_neg();
                    }
                }
                if (debug((1228 as i32))) != 0 {
                    { {
}
_printk(((b"\x016cameramsger_read message(msg-idx:%d) read finish, mssage:%s, len:%d, ret:%d, message_len:%lu\n\0".as_ptr()) as *const u8), (*(reader)).front, (((((((&raw mut ((*((((&raw mut (*(reader)).msgs)) as *mut m_item)).wrapping_offset(((*(reader)).front) as isize))).data)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), len, ret, strnlen((((((((((&raw mut ((*((((&raw mut (*(reader)).msgs)) as *mut m_item)).wrapping_offset(((*(reader)).front) as isize))).data)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const u8), ((len) as u64))) };
                }
                (*(reader)).front = { let __a: i32 = (((*(reader)).front).wrapping_add((1 as i32))); let __b: i32 = (16 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b };
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: _func_done
            1 => {
                mutex_unlock((((&raw mut (c_msger_dev).g_lock)) as *mut mutex));
                return ((ret) as i64);
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: __kf_if_end_1
            2 => {
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: __kf_if_end_0
            3 => {
                len_submodules = (((2 as u64)) as i32);
                {
                    idx = (0 as i32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                        if !(((idx) < (len_submodules))) { break '__kf_loop_2; }
                        if ((((match (((*((((&raw mut (submodules))) as *mut submodule)).wrapping_offset((idx) as isize))).read) { Some(__f) => __f as usize, None => 0usize }) as u64)) != ((0 as u64))) {
                            ret = ((((*((((&raw mut (submodules))) as *mut submodule)).wrapping_offset((idx) as isize))).read).unwrap_unchecked())(fp, buff, ((length) as i32), (((&raw mut (hit))) as *mut u8));
                            if (hit) != 0 {
                                return ((ret) as i64);
                            }
                        }
                    }
                }
                return ((ret) as i64);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i64
}

// source line 276
unsafe extern "C" fn switch_update(mut fp: *mut file, mut buff: *mut u8, mut length: i32) -> i32 {
    let mut idx: i32 = (0 as i32);
    let mut v_swh: i32 = (0 as i32);
    let mut token: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rest: *mut u8 = buff;
    if (((((*(buff).wrapping_offset(((3 as i32)) as isize))) as i32)) != ((124 as i32))) {
        return ((1010 as i32)).wrapping_neg();
    }
    '__kf_loop_1: while (({ let __v: *mut u8 = strsep((((&raw mut (rest))) as *mut *mut u8), ((b"|\0".as_ptr()) as *const u8)); token = __v; __v }) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        if ((idx) > ((1 as i32))) {
            break '__kf_loop_1;
        }
        if ((((idx) == ((1 as i32)))) && ((!((kstrtoint(((token) as *const u8), (((10 as i32)) as u32), (((&raw mut (v_swh))) as *mut i32))) != 0)))) {
            if (debug((1228 as i32))) != 0 {
                { {
}
_printk(((b"\x016%s v_swh:%d msger_siwtches_0x%x\n\0".as_ptr()) as *const u8), ((b"switch_update\0".as_ptr()) as *const u8), v_swh, msger_siwtches) };
            }
            { let __old = msger_siwtches; let __nv = (__old | (((v_swh) as u32))); msger_siwtches = __nv; __nv };
            { let __old = msger_siwtches; let __nv = (__old & (((v_swh) as u32))); msger_siwtches = __nv; __nv };
            if (debug((1228 as i32))) != 0 {
                { {
}
_printk(((b"\x016%s v_swh:%d v_swh_0x%x msger_siwtches_0x%x\n\0".as_ptr()) as *const u8), ((b"switch_update\0".as_ptr()) as *const u8), v_swh, v_swh, msger_siwtches) };
            }
        }
        { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old };
    }
    return length;
}

// source line 303
unsafe extern "C" fn reg_reader(mut fp: *mut file, mut buff: *mut u8, mut length: i32) -> i32 {
    let mut reader_idx: i32 = ((1 as i32)).wrapping_neg();
    let mut reader: *mut r_entity = (core::ptr::null_mut::<core::ffi::c_void>() as *mut r_entity);
    if (debug((1228 as i32))) != 0 {
        { {
}
_printk(((b"\x016%s\n\0".as_ptr()) as *const u8), ((b"reg_reader\0".as_ptr()) as *const u8)) };
    }
    if ((length) < ((5 as i32))) {
        return ((1013 as i32)).wrapping_neg();
    }
    if (((((*(buff).wrapping_offset(((3 as i32)) as isize))) as i32)) != ((124 as i32))) {
        return ((1010 as i32)).wrapping_neg();
    }
    if ((strlen(((((((buff).wrapping_offset(((4 as i32)) as isize))) as *mut u8)) as *const u8))) < ((((1 as i32)) as u64))) {
        return ((1010 as i32)).wrapping_neg();
    }
    if ((strlen(((((((buff).wrapping_offset(((4 as i32)) as isize))) as *mut u8)) as *const u8))) >= ((((60 as i32)) as u64))) {
        return ((1004 as i32)).wrapping_neg();
    }
    if (debug((1228 as i32))) != 0 {
        { {
}
_printk(((b"\x016%s data:%s reader_name:%s\n\0".as_ptr()) as *const u8), ((b"reg_reader\0".as_ptr()) as *const u8), buff, ((((buff).wrapping_offset(((4 as i32)) as isize))) as *mut u8)) };
    }
    reader_idx = find_reader_by_name_or_tgid(((((buff).wrapping_offset(((4 as i32)) as isize))) as *mut u8), (*(get_current())).tgid);
    if (debug((1228 as i32))) != 0 {
        { {
}
_printk(((b"\x016%s reader_already_registed reader_idx:%d\n\0".as_ptr()) as *const u8), ((b"reg_reader\0".as_ptr()) as *const u8), reader_idx) };
    }
    if (((reader_idx) != 0) && (((reader_idx) < ((7 as i32))))) {
        return ((1002 as i32)).wrapping_neg();
    }
    reader_idx = find_new_reader_idx();
    if (((reader_idx) != 0) && (((reader_idx) >= ((7 as i32))))) {
        return ((1003 as i32)).wrapping_neg();
    }
    reader = (((((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((reader_idx) as isize))) as *mut r_entity);
    (*(reader)).fp = fp;
    (*(reader)).used = (1 as i32);
    (*(reader)).pid = (*(get_current())).pid;
    (*(reader)).tgid = (*(get_current())).tgid;
    { let __lp = ((&raw mut (c_msger_dev).r_entity_count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    snprintf((((&raw mut (*(reader)).name)) as *mut u8), (((60 as i32)) as u64), ((b"%s\0".as_ptr()) as *const u8), ((((buff).wrapping_offset(((4 as i32)) as isize))) as *mut u8));
    if (debug((1228 as i32))) != 0 {
        { {
}
_printk(((b"\x016reader reg success! tid:%d, pid:%d, name:%s, fp:%p \n\0".as_ptr()) as *const u8), (*(reader)).pid, (*(reader)).tgid, (((&raw mut (*(reader)).name)) as *mut u8), (*(reader)).fp) };
    }
    return length;
}

// source line 349
unsafe extern "C" fn add_message(mut reader_idx: i32, mut item: *mut m_item) -> i32 {
    let mut rear: i32 = (0 as i32);
    let mut reader: *mut r_entity = (core::ptr::null_mut::<core::ffi::c_void>() as *mut r_entity);
    if ((((reader_idx) < ((0 as i32)))) || (((reader_idx) >= ((7 as i32))))) {
        return ((1012 as i32)).wrapping_neg();
    }
    reader = (((((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((reader_idx) as isize))) as *mut r_entity);
    rear = { let __a: i32 = (((*(reader)).rear).wrapping_add((1 as i32))); let __b: i32 = (16 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b };
    if ((rear) == ((*(reader)).front)) {
        (*(reader)).front = { let __a: i32 = (((*(reader)).front).wrapping_add((1 as i32))); let __b: i32 = (16 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b };
    }
    memcpy((((((((((&raw mut (*(reader)).msgs)) as *mut m_item)).wrapping_offset(((*(reader)).rear) as isize))) as *mut m_item)) as *mut core::ffi::c_void), ((item) as *const core::ffi::c_void), (2172u64));
    (*(reader)).rear = rear;
    __wake_up((((&raw mut (*(reader)).wait_queue)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (debug((1228 as i32))) != 0 {
        { {
}
_printk(((b"\x016%s add message to %d success\n\0".as_ptr()) as *const u8), ((b"add_message\0".as_ptr()) as *const u8), (*(reader)).pid) };
    }
    return (0 as i32);
}

// source line 373
unsafe extern "C" fn snd_message(mut buff: *mut u8, mut length: i32) -> i32 {
    let mut i: i32 = (0 as i32);
    let mut j: i32 = (0 as i32);
    let mut reader_idx: i32 = ((1 as i32)).wrapping_neg();
    let mut at_pos: [i32; 3] = { let mut __init: [i32; 3] = core::mem::zeroed();
__init[0] = ((1 as i32)).wrapping_neg();
__init[1] = ((1 as i32)).wrapping_neg();
__init[2] = ((1 as i32)).wrapping_neg();
__init };
    let mut item: m_item = core::mem::zeroed::<m_item>();
    let mut msg: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut sender: [u8; 60] = core::mem::zeroed::<[u8; 60]>();
    let mut recever: [u8; 60] = core::mem::zeroed::<[u8; 60]>();
    memset((((((&raw mut (sender))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((60 as i32)) as u64));
    memset((((((&raw mut (recever))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((60 as i32)) as u64));
    memset((((((&raw mut (item))) as *mut m_item)) as *mut core::ffi::c_void), (0 as i32), (2172u64));
    if ((length) <= ((7 as i32))) {
        return ((1010 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (length))) { break '__kf_loop_1; }
            if (((((*(buff).wrapping_offset((i) as isize))) as i32)) == ((124 as i32))) {
                (*((((&raw mut (at_pos))) as *mut i32)).wrapping_offset(({ let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }) as isize)) = i;
            }
            if ((j) > ((2 as i32))) {
                break '__kf_loop_1;
            }
        }
    }
    if (debug((1228 as i32))) != 0 {
        { {
}
_printk(((b"\x016%s at position:%d - %d - %d\n\0".as_ptr()) as *const u8), ((b"snd_message\0".as_ptr()) as *const u8), (*((((&raw mut (at_pos))) as *mut i32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (at_pos))) as *mut i32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (at_pos))) as *mut i32)).wrapping_offset(((2 as i32)) as isize))) };
    }
    if (((((((*((((&raw mut (at_pos))) as *mut i32)).wrapping_offset(((1 as i32)) as isize))).wrapping_sub((*((((&raw mut (at_pos))) as *mut i32)).wrapping_offset(((0 as i32)) as isize))))) <= ((1 as i32)))) || ((((((*((((&raw mut (at_pos))) as *mut i32)).wrapping_offset(((2 as i32)) as isize))).wrapping_sub((*((((&raw mut (at_pos))) as *mut i32)).wrapping_offset(((1 as i32)) as isize))))) <= ((1 as i32))))) {
        return ((1010 as i32)).wrapping_neg();
    }
    i = (0 as i32);
    {
        j = (((*((((&raw mut (at_pos))) as *mut i32)).wrapping_offset(((0 as i32)) as isize))).wrapping_add((1 as i32)));
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((j) < ((*((((&raw mut (at_pos))) as *mut i32)).wrapping_offset(((1 as i32)) as isize))))) { break '__kf_loop_2; }
            (*((((&raw mut (recever))) as *mut u8)).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (*(buff).wrapping_offset((j) as isize));
        }
    }
    i = (0 as i32);
    {
        j = (((*((((&raw mut (at_pos))) as *mut i32)).wrapping_offset(((1 as i32)) as isize))).wrapping_add((1 as i32)));
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((j) < ((*((((&raw mut (at_pos))) as *mut i32)).wrapping_offset(((2 as i32)) as isize))))) { break '__kf_loop_3; }
            (*((((&raw mut (sender))) as *mut u8)).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (*(buff).wrapping_offset((j) as isize));
        }
    }
    msg = ((((buff).wrapping_offset(((((*((((&raw mut (at_pos))) as *mut i32)).wrapping_offset(((1 as i32)) as isize))).wrapping_add((1 as i32)))) as isize))) as *mut u8);
    if (debug((1228 as i32))) != 0 {
        { {
}
_printk(((b"\x016%s sender:%s recever:%s msg:%s\n\0".as_ptr()) as *const u8), ((b"snd_message\0".as_ptr()) as *const u8), (((&raw mut (sender))) as *mut u8), (((&raw mut (recever))) as *mut u8), msg) };
    }
    reader_idx = find_reader_by_name_or_tgid((((&raw mut (recever))) as *mut u8), ((1 as i32)).wrapping_neg());
    if (((reader_idx) != 0) && (((reader_idx) >= ((7 as i32))))) {
        return ((1011 as i32)).wrapping_neg();
    }
    memcpy((((((&raw mut (item).from)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (sender))) as *mut u8)) as *const core::ffi::c_void), (((60 as i32)) as u64));
    memcpy((((((&raw mut (item).to)) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (recever))) as *mut u8)) as *const core::ffi::c_void), (((60 as i32)) as u64));
    memcpy((((((&raw mut (item).data)) as *mut u8)) as *mut core::ffi::c_void), ((msg) as *const core::ffi::c_void), ((((length).wrapping_sub((((*((((&raw mut (at_pos))) as *mut i32)).wrapping_offset(((1 as i32)) as isize))).wrapping_add((1 as i32)))))) as u64));
    if ((add_message(reader_idx, (((&raw mut (item))) as *mut m_item))) == ((0 as i32))) {
        return length;
    }
    return (0 as i32);
}

// source line 428
unsafe extern "C" fn cameramsger_write(mut fp: *mut file, mut buff: *const u8, mut length: u64, mut ppos: *mut i64) -> i64 {
    let mut hit: u8 = 0 as u8;
    let mut cpy_len: i32 = 0 as i32;
    let mut len_submodules: i32 = 0 as i32;
    let mut idx: i32 = 0 as i32;
    let mut retv: i32 = 0 as i32;
    '__lbl___func_done: {
        hit = (0 as u8);
        cpy_len = ((1 as i32)).wrapping_neg();
        len_submodules = (0 as i32);
        idx = ((1 as i32)).wrapping_neg();
        retv = ((1008 as i32)).wrapping_neg();
        if (debug((1228 as i32))) != 0 {
            { {
}
_printk(((b"\x016%s len:%zu\0".as_ptr()) as *const u8), ((b"cameramsger_write\0".as_ptr()) as *const u8), length) };
        }
        if ((length) <= ((((4 as i32)) as u64))) {
            return ((((1013 as i32)).wrapping_neg()) as i64);
        }
        if ((buff) == ((core::ptr::null_mut::<core::ffi::c_void>() as *const u8))) {
            return ((((1009 as i32)).wrapping_neg()) as i64);
        }
        if (debug((1228 as i32))) != 0 {
            { {
}
_printk(((b"\x016%s current thread tid:%d uid:%d\n\0".as_ptr()) as *const u8), ((b"cameramsger_write\0".as_ptr()) as *const u8), (*(get_current())).pid, from_kuid(current_user_ns(), { (*((*(get_current())).cred)).uid })) };
        }
        if ((from_kuid(current_user_ns(), { (*((*(get_current())).cred)).uid })) >= ((((10000 as i32)) as u32))) {
            return ((((1018 as i32)).wrapping_neg()) as i64);
        }
        mutex_lock((((&raw mut (c_msger_dev).g_lock)) as *mut mutex));
        memset((((((&raw mut (c_msger_dev).d_cache)) as *mut [u8; 2048])) as *mut core::ffi::c_void), (0 as i32), (2048 as u64));
        cpy_len = ((copy_from_user((((((((((&raw mut (c_msger_dev).d_cache)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut core::ffi::c_void), ((buff) as *const core::ffi::c_void), length)) as i32);
        if (debug((1228 as i32))) != 0 {
            { {
}
_printk(((b"\x016%s: copy after:%s len:%zu cpy_len:%d\0".as_ptr()) as *const u8), ((b"cameramsger_write\0".as_ptr()) as *const u8), (((((((&raw mut (c_msger_dev).d_cache)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), length, cpy_len) };
        }
        if ((strncmp((((((((((&raw mut (c_msger_dev).d_cache)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const u8), ((b"swh\0".as_ptr()) as *const u8), (((3 as i32)) as u64))) == ((0 as i32))) {
            retv = switch_update(fp, (((((((&raw mut (c_msger_dev).d_cache)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), ((length) as i32));
            break '__lbl___func_done;
        }
        if (((msger_siwtches) & ((((1 as i32)) as u32)))) != 0 {
            if ((strncmp((((((((((&raw mut (c_msger_dev).d_cache)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const u8), ((b"reg\0".as_ptr()) as *const u8), (((3 as i32)) as u64))) == ((0 as i32))) {
                retv = reg_reader(fp, (((((((&raw mut (c_msger_dev).d_cache)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), ((length) as i32));
                break '__lbl___func_done;
            }
            if ((strncmp((((((((((&raw mut (c_msger_dev).d_cache)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const u8), ((b"snd\0".as_ptr()) as *const u8), (((3 as i32)) as u64))) == ((0 as i32))) {
                retv = snd_message((((((((&raw mut (c_msger_dev).d_cache)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), ((length) as i32));
                break '__lbl___func_done;
            }
        }
        len_submodules = (((2 as u64)) as i32);
        {
            idx = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                if !(((idx) < (len_submodules))) { break '__kf_loop_1; }
                if ((((match (((*((((&raw mut (submodules))) as *mut submodule)).wrapping_offset((idx) as isize))).write) { Some(__f) => __f as usize, None => 0usize }) as u64)) != ((0 as u64))) {
                    retv = ((((*((((&raw mut (submodules))) as *mut submodule)).wrapping_offset((idx) as isize))).write).unwrap_unchecked())(fp, (((((((&raw mut (c_msger_dev).d_cache)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), ((length) as i32), (((&raw mut (hit))) as *mut u8));
                    if (debug((1228 as i32))) != 0 {
                        { {
}
_printk(((b"\x016%s submodules[%d].write:%p hit:%d retv:%d\0".as_ptr()) as *const u8), ((b"cameramsger_write\0".as_ptr()) as *const u8), idx, ((*((((&raw mut (submodules))) as *mut submodule)).wrapping_offset((idx) as isize))).write, ((hit) as i32), retv) };
                    }
                    if (hit) != 0 {
                        break '__kf_loop_1;
                    }
                }
            }
        }
    } // label: __func_done
    mutex_unlock((((&raw mut (c_msger_dev).g_lock)) as *mut mutex));
    return ((retv) as i64);
    0 as i64
}

// source line 491
unsafe extern "C" fn cameramsger_release(mut inode: *mut inode, mut filp: *mut file) -> i32 {
    let mut idx: i32 = (0 as i32);
    let mut rl_pid: i32 = (0 as i32);
    let mut reader_idx: i32 = (0 as i32);
    let mut len_submodules: i32 = (0 as i32);
    let mut is_rl_task_die: bool = ((0 as i32)) != 0;
    let mut rl_task: *mut task_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut task_struct);
    if (((((preempt_count()) as u64)) & ((4278255360 as u64)))) != 0 {
        return (0 as i32);
    }
    if ((filp) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut file))) {
        return ((1006 as i32)).wrapping_neg();
    }
    if (((msger_siwtches) & ((((1 as i32)) as u32)))) != 0 {
        mutex_lock((((&raw mut (c_msger_dev).g_lock)) as *mut mutex));
        reader_idx = find_reader_by_fp(filp);
        if (((reader_idx) != 0) && (((reader_idx) < ((7 as i32))))) {
            if (debug((1228 as i32))) != 0 {
                { {
}
_printk(((b"\x016cameramsger_release find reader:pid:%d tid:%d fp:%p name:%s:\n\0".as_ptr()) as *const u8), ((*((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((reader_idx) as isize))).tgid, ((*((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((reader_idx) as isize))).pid, ((*((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((reader_idx) as isize))).fp, (((&raw mut ((*((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((reader_idx) as isize))).name)) as *mut u8)) };
            }
            rl_pid = ((*((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((reader_idx) as isize))).tgid;
            mutex_unlock((((&raw mut (c_msger_dev).g_lock)) as *mut mutex));
            rl_task = get_pid_task(find_vpid(rl_pid), (0 as u32));
            if ((rl_task) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut task_struct))) {
                is_rl_task_die = ((1 as i32)) != 0;
            } else {
                is_rl_task_die = (!((pid_alive(((rl_task) as *const task_struct))) != 0));
                if (debug((1228 as i32))) != 0 {
                    { {
}
_printk(((b"\x016[%s] pid_alive:%d\0".as_ptr()) as *const u8), ((b"cameramsger_release\0".as_ptr()) as *const u8), pid_alive(((rl_task) as *const task_struct))) };
                }
                if (((!(is_rl_task_die))) && ((((((((((*(rl_task)).__state) == ((((128 as i32)) as u32)))) || ((((*(rl_task)).exit_state) == ((16 as i32)))))) || ((((*(rl_task)).exit_state) == ((32 as i32)))))) || ((((*(rl_task)).files) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut files_struct))))))) {
                    is_rl_task_die = ((1 as i32)) != 0;
                }
                if (debug((1228 as i32))) != 0 {
                    { {
}
_printk(((b"\x016[%s] other state check result: task_die:%d\0".as_ptr()) as *const u8), ((b"cameramsger_release\0".as_ptr()) as *const u8), ((is_rl_task_die) as i32)) };
                }
                put_task_struct(rl_task);
            }
            mutex_lock((((&raw mut (c_msger_dev).g_lock)) as *mut mutex));
            if is_rl_task_die {
                {
                    idx = (0 as i32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                        if !(((idx) < ((7 as i32)))) { break '__kf_loop_1; }
                        if (((!((((*((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((idx) as isize))).used) != 0))) || (((idx) == (reader_idx)))) {
                            continue '__kf_loop_1;
                        }
                        memset((((((&raw mut (c_msger_dev).d_cache)) as *mut [u8; 2048])) as *mut core::ffi::c_void), (0 as i32), (2048 as u64));
                        snprintf((((&raw mut (c_msger_dev).d_cache)) as *mut u8), (((2048 as i32)) as u64), ((b"snd|%s|%d|{\"id\":5, \"what\":%d, \"time\":%llu, \"replay\":0, \"data\":{\"tid\":%d, \"pid\":%d, \"name\":%s}}\0".as_ptr()) as *const u8), (((((((&raw mut ((*((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((idx) as isize))).name)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), (1015 as i32), (1015 as i32), ktime_to_ns(ktime_get()), ((*((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((reader_idx) as isize))).pid, ((*((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((reader_idx) as isize))).tgid, (((&raw mut ((*((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((reader_idx) as isize))).name)) as *mut u8));
                        snd_message((((((((&raw mut (c_msger_dev).d_cache)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8), ((strlen((((((((((&raw mut (c_msger_dev).d_cache)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *const u8))) as i32));
                        if (debug((1228 as i32))) != 0 {
                            { {
}
_printk(((b"\x016[%s] notify pid:%d that proc-%d is death.\n\0".as_ptr()) as *const u8), ((b"cameramsger_release\0".as_ptr()) as *const u8), ((*((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((idx) as isize))).tgid, ((*((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((reader_idx) as isize))).tgid) };
                        }
                    }
                }
            }
            mutex_unlock((((&raw mut (c_msger_dev).g_lock)) as *mut mutex));
            clear_r_entity(reader_idx);
        } else {
            mutex_unlock((((&raw mut (c_msger_dev).g_lock)) as *mut mutex));
        }
    }
    len_submodules = (((2 as u64)) as i32);
    {
        idx = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((idx) < (len_submodules))) { break '__kf_loop_2; }
            if ((((match (((*((((&raw mut (submodules))) as *mut submodule)).wrapping_offset((idx) as isize))).release) { Some(__f) => __f as usize, None => 0usize }) as u64)) != ((0 as u64))) {
                ((((*((((&raw mut (submodules))) as *mut submodule)).wrapping_offset((idx) as isize))).release).unwrap_unchecked())(inode, filp);
            }
        }
    }
    return (0 as i32);
}

// source line 590
unsafe extern "C" fn cameramsger_ioctl(mut filp: *mut file, mut cmd: u32, mut arg: u64) -> i64 {
    let mut hit: u8 = (0 as u8);
    let mut idx: i32 = (0 as i32);
    let mut len_submodules: i32 = (0 as i32);
    if (debug((1228 as i32))) != 0 {
        { {
}
_printk(((b"\x016%s: %u %lu\n\0".as_ptr()) as *const u8), ((b"cameramsger_ioctl\0".as_ptr()) as *const u8), cmd, arg) };
    }
    match ((cmd) as i128) {
        1074023883 => '__kf_sw_1: {
            mutex_lock((((&raw mut (c_msger_dev).g_lock)) as *mut mutex));
            (c_msger_dev).debug = (1227 as i32);
            mutex_unlock((((&raw mut (c_msger_dev).g_lock)) as *mut mutex));
            return (0 as i64);
        },
        1074023884 => '__kf_sw_1: {
            mutex_lock((((&raw mut (c_msger_dev).g_lock)) as *mut mutex));
            (c_msger_dev).debug = (1228 as i32);
            mutex_unlock((((&raw mut (c_msger_dev).g_lock)) as *mut mutex));
            return (0 as i64);
        },
        1074023885 => '__kf_sw_1: {
            mutex_lock((((&raw mut (c_msger_dev).g_lock)) as *mut mutex));
            (c_msger_dev).debug = (1229 as i32);
            mutex_unlock((((&raw mut (c_msger_dev).g_lock)) as *mut mutex));
            return (0 as i64);
        },
        1074023886 => '__kf_sw_1: {
            mutex_lock((((&raw mut (c_msger_dev).g_lock)) as *mut mutex));
            (c_msger_dev).debug = (0 as i32);
            mutex_unlock((((&raw mut (c_msger_dev).g_lock)) as *mut mutex));
            return (0 as i64);
        },
        1074023889 => '__kf_sw_1: {
            { {
}
_printk(((b"\x016[%s] msger_siwtches:%x\n\0".as_ptr()) as *const u8), ((b"cameramsger_ioctl\0".as_ptr()) as *const u8), msger_siwtches) };
            return (0 as i64);
        },
        1074023887 => '__kf_sw_1: {
            dump();
            return (0 as i64);
        },
        _ => {}
    }
    len_submodules = (((2 as u64)) as i32);
    {
        idx = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((idx) < (len_submodules))) { break '__kf_loop_2; }
            if ((((match (((*((((&raw mut (submodules))) as *mut submodule)).wrapping_offset((idx) as isize))).ioctl) { Some(__f) => __f as usize, None => 0usize }) as u64)) != ((0 as u64))) {
                ((((*((((&raw mut (submodules))) as *mut submodule)).wrapping_offset((idx) as isize))).ioctl).unwrap_unchecked())(filp, cmd, arg, (((&raw mut (hit))) as *mut u8));
                if (debug((1228 as i32))) != 0 {
                    { {
}
_printk(((b"\x016%s: submodules[%d].ioctl:%p hit:%d.\n\0".as_ptr()) as *const u8), ((b"cameramsger_ioctl\0".as_ptr()) as *const u8), idx, ((*((((&raw mut (submodules))) as *mut submodule)).wrapping_offset((idx) as isize))).ioctl, ((hit) as i32)) };
                }
                if (hit) != 0 {
                    break '__kf_loop_2;
                }
            }
        }
    }
    if (!((hit) != 0)) {
        return ((((25 as i32)).wrapping_neg()) as i64);
    }
    return (0 as i64);
}

// source line 641
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn cameramsger_init() -> i32 {
    let mut idx: i32 = (0 as i32);
    let mut len_submodules: i32 = (0 as i32);
    if (debug((1228 as i32))) != 0 {
        { {
}
_printk(((b"\x016mode init cameramsger_init begin\n\0".as_ptr()) as *const u8)) };
    }
    strcpy((((&raw mut (c_msger_dev).name)) as *mut u8), ((b"cam_msger\0".as_ptr()) as *const u8));
    strcpy((((&raw mut (c_msger_dev).version)) as *mut u8), ((b"2.0\0".as_ptr()) as *const u8));
    { { { { { { { { let __lp = ((&raw mut ((c_msger_dev).dev_fops).owner)) as *mut *mut module; let __v: *mut module = (((&raw mut (__this_module))) as *mut module); *__lp = __v; __v }; { let __lp = ((&raw mut ((c_msger_dev).dev_fops).open)) as *mut Option<unsafe extern "C" fn(*mut inode, *mut file) -> i32>; let __v: Option<unsafe extern "C" fn(*mut inode, *mut file) -> i32> = Some(cameramsger_open); *__lp = __v; __v } }; { let __lp = ((&raw mut ((c_msger_dev).dev_fops).poll)) as *mut Option<unsafe extern "C" fn(*mut file, *mut poll_table_struct) -> u32>; let __v: Option<unsafe extern "C" fn(*mut file, *mut poll_table_struct) -> u32> = Some(cameramsger_poll); *__lp = __v; __v } }; { let __lp = ((&raw mut ((c_msger_dev).dev_fops).read)) as *mut Option<unsafe extern "C" fn(*mut file, *mut u8, u64, *mut i64) -> i64>; let __v: Option<unsafe extern "C" fn(*mut file, *mut u8, u64, *mut i64) -> i64> = Some(cameramsger_read); *__lp = __v; __v } }; { let __lp = ((&raw mut ((c_msger_dev).dev_fops).write)) as *mut Option<unsafe extern "C" fn(*mut file, *const u8, u64, *mut i64) -> i64>; let __v: Option<unsafe extern "C" fn(*mut file, *const u8, u64, *mut i64) -> i64> = Some(cameramsger_write); *__lp = __v; __v } }; { let __lp = ((&raw mut ((c_msger_dev).dev_fops).release)) as *mut Option<unsafe extern "C" fn(*mut inode, *mut file) -> i32>; let __v: Option<unsafe extern "C" fn(*mut inode, *mut file) -> i32> = Some(cameramsger_release); *__lp = __v; __v } }; { let __lp = ((&raw mut ((c_msger_dev).dev_fops).unlocked_ioctl)) as *mut Option<unsafe extern "C" fn(*mut file, u32, u64) -> i64>; let __v: Option<unsafe extern "C" fn(*mut file, u32, u64) -> i64> = Some(cameramsger_ioctl); *__lp = __v; __v } }; { let __lp = ((&raw mut (c_msger_dev).cammsger_major)) as *mut u32; let __v: u32 = ((register_chrdev((0 as u32), (((((&raw mut (c_msger_dev).name)) as *mut u8)) as *const u8), (((((&raw mut (c_msger_dev).dev_fops)) as *mut file_operations)) as *const file_operations))) as u32); *__lp = __v; __v } };
    (c_msger_dev).cammsger_class = class_create((((((&raw mut (c_msger_dev).name)) as *mut u8)) as *const u8));
    if __kforge_is_err((((c_msger_dev).cammsger_class) as *const core::ffi::c_void)) {
        unregister_chrdev((c_msger_dev).cammsger_major, (((((&raw mut (c_msger_dev).name)) as *mut u8)) as *const u8));
        { {
}
_printk(((b"\x014Failed to create class.\n\0".as_ptr()) as *const u8)) };
        return ((__kforge_ptr_err((((c_msger_dev).cammsger_class) as *const core::ffi::c_void))) as i32);
    }
    (c_msger_dev).devt = (((c_msger_dev).cammsger_major) << (((20 as i32)) as u32));
    (c_msger_dev).device = device_create((((c_msger_dev).cammsger_class) as *const class), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device), (c_msger_dev).devt, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((((&raw mut (c_msger_dev).name)) as *mut u8)) as *const u8));
    (c_msger_dev).debug = (0 as i32);
    (c_msger_dev).r_entity_count = (0 as i32);
    memset((((((&raw mut (c_msger_dev).d_cache)) as *mut [u8; 2048])) as *mut core::ffi::c_void), (0 as i32), (2048 as u64));
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (c_msger_dev).g_lock)) as *mut mutex), ((b"&c_msger_dev.g_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    {
        idx = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((idx) < ((7 as i32)))) { break '__kf_loop_1; }
            ((*((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((idx) as isize))).pid = (0 as i32);
            ((*((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((idx) as isize))).tgid = (0 as i32);
            ((*((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((idx) as isize))).used = (0 as i32);
            ((*((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((idx) as isize))).rear = (0 as i32);
            ((*((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((idx) as isize))).front = (0 as i32);
            memset((((((&raw mut ((*((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((idx) as isize))).name)) as *mut [u8; 60])) as *mut core::ffi::c_void), (0 as i32), (60 as u64));
            memset((((((&raw mut ((*((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((idx) as isize))).msgs)) as *mut [m_item; 16])) as *mut core::ffi::c_void), (0 as i32), (34752 as u64));
            {
                static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
                __init_waitqueue_head((((&raw mut ((*((((&raw mut (c_msger_dev).readers)) as *mut r_entity)).wrapping_offset((idx) as isize))).wait_queue)) as *mut wait_queue_head), ((b"&(c_msger_dev.readers[idx].wait_queue)\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
            }
        }
    }
    if __kforge_is_err((((c_msger_dev).device) as *const core::ffi::c_void)) {
        { {
}
_printk(((b"\x013error while trying to create %s\n\0".as_ptr()) as *const u8), (((&raw mut (c_msger_dev).name)) as *mut u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    len_submodules = (((2 as u64)) as i32);
    {
        idx = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((idx) < (len_submodules))) { break '__kf_loop_2; }
            if ((((match (((*((((&raw mut (submodules))) as *mut submodule)).wrapping_offset((idx) as isize))).init) { Some(__f) => __f as usize, None => 0usize }) as u64)) != ((0 as u64))) {
                ((((*((((&raw mut (submodules))) as *mut submodule)).wrapping_offset((idx) as isize))).init).unwrap_unchecked())();
            }
        }
    }
    if (debug((1228 as i32))) != 0 {
        { {
}
_printk(((b"\x016mode init sucesss\n\0".as_ptr()) as *const u8)) };
    }
    return (0 as i32);
}

