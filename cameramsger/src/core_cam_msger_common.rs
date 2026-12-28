// ===========================================================================
// LAYER 1: Module Core Logic — cam_msger_common
// Source: qcom/opensource/camera-kernel/drivers/cam_msger/cam_msger_common.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 8
#[unsafe(no_mangle)]
pub unsafe extern "C" fn find_pid_cmdline(mut cmdline: *mut u8) -> i32 {
    let mut task: *mut task_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut task_struct);
    let mut ret_pid: i32 = ((1 as i32)).wrapping_neg();
    let mut idx: i32 = (0 as i32);
    let mut cmdline_len: i32 = (0 as i32);
    let mut pids: [i32; 10] = { let mut __init: [i32; 10] = core::mem::zeroed();
__init[0] = ((1 as i32)).wrapping_neg();
__init };
    let mut tmp_cmdline: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if ((cmdline) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        return ret_pid;
    }
    cmdline_len = ((((strnlen(((cmdline) as *const u8), (((60 as i32)) as u64))).wrapping_sub((((1 as i32)) as u64)))) as i32);
    if ((cmdline_len) <= ((0 as i32))) {
        return ret_pid;
    }
    if (debug((1228 as i32))) != 0 {
        { {
}
_printk(((b"\x016[%s] cmdline:%s cmdline_len:%d\n\0".as_ptr()) as *const u8), ((b"find_pid_cmdline\0".as_ptr()) as *const u8), cmdline, cmdline_len) };
    }
    if (list_empty((((((&raw mut (init_task).tasks)) as *mut list_head)) as *const list_head))) != 0 {
        return ret_pid;
    }
    rcu_read_lock();
    {
        task = (((&raw mut (init_task))) as *mut task_struct);
        '__kf_loop_1: while (({ let __v: *mut task_struct = { {
}
((((((({ {
    {
    }
}
core::ptr::read_volatile(((((((&raw mut ((*(task)).tasks).next)) as *mut *mut list_head)) as *const *mut list_head)) as *const *mut list_head) }) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1136 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut task_struct) }; task = __v; __v }) != ((((&raw mut (init_task))) as *mut task_struct))) {
            if ((((((task) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut task_struct)))) || (((((*(task)).tasks).next) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut list_head)))))) || ((list_empty((((((&raw mut (*(task)).tasks)) as *mut list_head)) as *const list_head))) != 0)) {
                break '__kf_loop_1;
            }
            if (((*(task)).pid) != ((*(task)).tgid)) {
                continue '__kf_loop_1;
            }
            if ((((cmdline_len) < ((16 as i32)))) && (((strnlen((((((&raw mut (*(task)).comm)) as *mut u8)) as *const u8), (((16 as i32)) as u64))) > (((cmdline_len) as u64))))) {
                continue '__kf_loop_1;
            }
            if ((idx) >= ((10 as i32))) {
                break '__kf_loop_1;
            }
            if ((strstr(((cmdline) as *const u8), (((((&raw mut (*(task)).comm)) as *mut u8)) as *const u8))) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                (*((((&raw mut (pids))) as *mut i32)).wrapping_offset(({ let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }) as isize)) = (*(task)).tgid;
                if (debug((1228 as i32))) != 0 {
                    { {
}
_printk(((b"\x016[%s] cmdline:%s idx:%d pid:%d\n\0".as_ptr()) as *const u8), ((b"find_pid_cmdline\0".as_ptr()) as *const u8), (((&raw mut (*(task)).comm)) as *mut u8), ((idx).wrapping_sub((1 as i32))), (*((((&raw mut (pids))) as *mut i32)).wrapping_offset((((idx).wrapping_sub((1 as i32)))) as isize))) };
                }
            }
        }
    }
    rcu_read_unlock();
    if (debug((1228 as i32))) != 0 {
        { {
}
_printk(((b"\x016[%s] cmdline_len:%d idx:%d\n\0".as_ptr()) as *const u8), ((b"find_pid_cmdline\0".as_ptr()) as *const u8), cmdline_len, idx) };
    }
    {
        idx = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((idx) < ((10 as i32)))) { break '__kf_loop_2; }
            if (((*((((&raw mut (pids))) as *mut i32)).wrapping_offset((idx) as isize))) > ((0 as i32))) {
                task = get_pid_task(find_vpid((*((((&raw mut (pids))) as *mut i32)).wrapping_offset((idx) as isize))), (0 as u32));
                if (!(!(task).is_null())) {
                    continue '__kf_loop_2;
                }
                tmp_cmdline = kstrdup_quotable_cmdline(task, (3264 as u32));
                if (debug((1228 as i32))) != 0 {
                    { {
}
_printk(((b"\x016[%s] tm_cmdline:%s cmdline:%s camdline_len:%d strncmp:%d\n\0".as_ptr()) as *const u8), ((b"find_pid_cmdline\0".as_ptr()) as *const u8), tmp_cmdline, cmdline, cmdline_len, strncmp(((tmp_cmdline) as *const u8), ((cmdline) as *const u8), ((cmdline_len) as u64))) };
                }
                if ((strncmp(((tmp_cmdline) as *const u8), ((cmdline) as *const u8), ((cmdline_len) as u64))) == ((0 as i32))) {
                    ret_pid = (*(task)).tgid;
                    kfree(((tmp_cmdline) as *const core::ffi::c_void));
                    put_task_struct(task);
                    break '__kf_loop_2;
                }
                kfree(((tmp_cmdline) as *const core::ffi::c_void));
                put_task_struct(task);
            }
        }
    }
    return ret_pid;
}

