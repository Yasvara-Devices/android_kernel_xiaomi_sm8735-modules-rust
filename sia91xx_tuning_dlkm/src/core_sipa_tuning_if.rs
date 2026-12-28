// ===========================================================================
// LAYER 1: Module Core Logic — sipa_tuning_if
// Source: qcom/opensource/audio-kernel/asoc/codecs/sia91xx/sipa_tuning_if.c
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
    pub static mut sipa_turning_cmd_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.unlocked_ioctl = Some(sipa_tuning_cmd_unlocked_ioctl);
__init.compat_ioctl = Some(sipa_tuning_cmd_unlocked_ioctl);
__init } };
    #[unsafe(no_mangle)]
    pub static mut sipa_turning_tool_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(sipa_tuning_tool_open);
__init.unlocked_ioctl = Some(sipa_tuning_tool_unlocked_ioctl);
__init.compat_ioctl = Some(sipa_tuning_tool_unlocked_ioctl);
__init } };
}
pub use __globals::sipa_turning_cmd_fops;
pub use __globals::sipa_turning_tool_fops;

// source line 32
unsafe extern "C" fn myCircularQueueCreate(mut obj: *mut sipa_sync_t) {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((10 as i32)))) { break '__kf_loop_1; }
            memset((((((&raw mut ((*((((&raw mut (*(obj)).q)) as *mut myqueue)).wrapping_offset((i) as isize))).data)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((1024 as i32)) as u64));
            ((*((((&raw mut (*(obj)).q)) as *mut myqueue)).wrapping_offset((i) as isize))).flag = ((0 as i32)) != 0;
            ((*((((&raw mut (*(obj)).q)) as *mut myqueue)).wrapping_offset((i) as isize))).len = (0 as u32);
        }
    }
    (*(obj)).head = (0 as u8);
    (*(obj)).tail = (0 as u8);
    (*(obj)).k = (((10 as i32)) as u8);
    mutex_unlock((((&raw mut (*(obj)).lock)) as *mut mutex));
    return;
}

// source line 50
unsafe extern "C" fn myCircularQueueEnQueue(mut obj: *mut sipa_sync_t, mut arg: *mut core::ffi::c_void, mut len: u32) -> bool {
    if (((((((*(obj)).head) as i32)) == ((0 as i32)))) && ((((((((*(obj)).tail) as i32)).wrapping_add((1 as i32)))) == ((10 as i32))))) {
        return (((1 as i32)).wrapping_neg()) != 0;
    } else {
        if (({ let __a: i32 = (((((*(obj)).tail) as i32)).wrapping_add((1 as i32))); let __b: i32 = (10 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) == ((((*(obj)).head) as i32))) {
            return (((1 as i32)).wrapping_neg()) != 0;
        }
    }
    if (copy_from_user((((((&raw mut ((*((((&raw mut (*(obj)).q)) as *mut myqueue)).wrapping_offset(((*(obj)).tail) as isize))).data)) as *mut u8)) as *mut core::ffi::c_void), ((arg) as *const core::ffi::c_void), ((len) as u64))) != 0 {
        return ((14 as i32)) != 0;
    }
    ((*((((&raw mut (*(obj)).q)) as *mut myqueue)).wrapping_offset(((*(obj)).tail) as isize))).len = len;
    ((*((((&raw mut (*(obj)).q)) as *mut myqueue)).wrapping_offset(((*(obj)).tail) as isize))).flag = ((1 as i32)) != 0;
    { let __lp = ((&raw mut (*(obj)).tail)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    if (((((*(obj)).tail) as i32)) == ((((*(obj)).k) as i32))) {
        (*(obj)).tail = (0 as u8);
    }
    return ((0 as i32)) != 0;
}

// source line 74
unsafe extern "C" fn myCircularQueueDeQueue(mut arg: *mut core::ffi::c_void, mut obj: *mut sipa_sync_t) -> bool {
    mutex_lock((((&raw mut (*(obj)).lock)) as *mut mutex));
    if (((((*(obj)).head) as i32)) == ((((*(obj)).tail) as i32))) {
        mutex_unlock((((&raw mut (*(obj)).lock)) as *mut mutex));
        return (((1 as i32)).wrapping_neg()) != 0;
    }
    if (copy_to_user(arg, (((((&raw mut ((*((((&raw mut (*(obj)).q)) as *mut myqueue)).wrapping_offset(((*(obj)).head) as isize))).data)) as *mut u8)) as *const core::ffi::c_void), ((((*((((&raw mut (*(obj)).q)) as *mut myqueue)).wrapping_offset(((*(obj)).head) as isize))).len) as u64))) != 0 {
        mutex_unlock((((&raw mut (*(obj)).lock)) as *mut mutex));
        return ((14 as i32)) != 0;
    }
    memset((((((&raw mut ((*((((&raw mut (*(obj)).q)) as *mut myqueue)).wrapping_offset(((*(obj)).head) as isize))).data)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), ((((*((((&raw mut (*(obj)).q)) as *mut myqueue)).wrapping_offset(((*(obj)).head) as isize))).len) as u64));
    ((*((((&raw mut (*(obj)).q)) as *mut myqueue)).wrapping_offset(((*(obj)).head) as isize))).flag = ((0 as i32)) != 0;
    { let __lp = ((&raw mut (*(obj)).head)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    if (((((*(obj)).head) as i32)) == ((((*(obj)).k) as i32))) {
        (*(obj)).head = (0 as u8);
    }
    mutex_unlock((((&raw mut (*(obj)).lock)) as *mut mutex));
    return ((0 as i32)) != 0;
}

// source line 98
unsafe extern "C" fn sipa_tuning_write(mut arg: *mut core::ffi::c_void, mut pdata: *mut sipa_sync_t) -> i32 {
    let mut data: [u8; 1024] = core::mem::zeroed::<[u8; 1024]>();
    let mut len: u32 = 0 as u32;
    let mut msg: *mut dev_comm_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dev_comm_data);
    mutex_lock((((&raw mut (*(pdata)).lock)) as *mut mutex));
    if (copy_from_user((((((&raw mut (data))) as *mut u8)) as *mut core::ffi::c_void), ((arg) as *const core::ffi::c_void), (16u64))) != 0 {
        mutex_unlock((((&raw mut (*(pdata)).lock)) as *mut mutex));
        return ((14 as i32)).wrapping_neg();
    }
    msg = (((((&raw mut (data))) as *mut u8)) as *mut dev_comm_data);
    len = (((((16u64)) as u32)).wrapping_add(core::ptr::read_unaligned(((&raw mut (*(msg)).payload_size)) as *const u32)));
    if myCircularQueueEnQueue(pdata, arg, len) {
        { {
}
_printk(((b"\x013[ err] %s: enqueue fail\n\0".as_ptr()) as *const u8), ((b"sipa_tuning_write\0".as_ptr()) as *const u8)) };
        mutex_unlock((((&raw mut (*(pdata)).lock)) as *mut mutex));
        return ((14 as i32)).wrapping_neg();
    }
    __wake_up((((&raw mut (*(pdata)).wq)) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    mutex_unlock((((&raw mut (*(pdata)).lock)) as *mut mutex));
    { {
}
_printk(((b"\x016[ info] %s: datalen:%d payload len:%d\n\0".as_ptr()) as *const u8), ((b"sipa_tuning_write\0".as_ptr()) as *const u8), len, core::ptr::read_unaligned(((&raw mut (*(msg)).payload_size)) as *const u32)) };
    return (0 as i32);
}

// source line 124
unsafe extern "C" fn sipa_tuning_read(mut arg: *mut core::ffi::c_void, mut pdata: *mut sipa_sync_t) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut __ret: i32 = 0 as i32;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__1: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                ret = (0 as i32);
                ret = { let mut __ret: i32 = (0 as i32);
{
    {
    }
}
if (!(((*((((&raw mut (*(pdata)).q)) as *mut myqueue)).wrapping_offset(((*(pdata)).head) as isize))).flag)) {
    __ret = (({ let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__1: i64 = 0 as i64;
let mut __int: i64 = 0 as i64;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__1 = (0 as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_201: loop {
        __int = prepare_to_wait_event((((&raw mut (*(pdata)).wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if ((*((((&raw mut (*(pdata)).q)) as *mut myqueue)).wrapping_offset(((*(pdata)).head) as isize))).flag {
            break '__kf_loop_201;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int) != 0)) {
            __ret__1 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        schedule();
        if ((*((((&raw mut (*(pdata)).q)) as *mut myqueue)).wrapping_offset(((*(pdata)).head) as isize))).flag {
            break '__kf_loop_201;
        }
    }
}
finish_wait((((&raw mut (*(pdata)).wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__1 }) as i32);
}
__ret };
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013[ err] %s: wait_event return\n\0".as_ptr()) as *const u8), ((b"sipa_tuning_read\0".as_ptr()) as *const u8)) };
                    return ((85 as i32)).wrapping_neg();
                }
                if myCircularQueueDeQueue(arg, pdata) {
                    { {
}
_printk(((b"\x013[ err] %s: dequeue fail\n\0".as_ptr()) as *const u8), ((b"sipa_tuning_read\0".as_ptr()) as *const u8)) };
                    return ((14 as i32)).wrapping_neg();
                }
                return (0 as i32);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 140
unsafe extern "C" fn sipa_tuning_read_unblock(mut arg: *mut core::ffi::c_void, mut pdata: *mut sipa_sync_t) -> i32 {
    let mut cnt: i32 = (0 as i32);
    '__kf_loop_1: while ((((((*((((&raw mut (*(pdata)).q)) as *mut myqueue)).wrapping_offset(((*(pdata)).head) as isize))).flag) as i32)) == ((0 as i32))) {
        { let __old = cnt; let __nv = (__old).wrapping_add(1); cnt = __nv; __old };
        usleep_range((((1000 as i32)) as u64), (((2000 as i32)) as u64));
        if ((cnt) == ((300 as i32))) {
            { {
}
_printk(((b"\x013[  err] %s: wait reply event timeout !! \n\0".as_ptr()) as *const u8), ((b"sipa_tuning_read_unblock\0".as_ptr()) as *const u8)) };
            return ((1 as i32)).wrapping_neg();
        }
    }
    if myCircularQueueDeQueue(arg, pdata) {
        return ((14 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 160
unsafe extern "C" fn sipa_tuning_comm_ioctl(mut cmd: u32, mut arg: u64, mut up: *mut sipa_sync_t, mut down: *mut sipa_sync_t) -> i64 {
    let mut ret: i32 = (0 as i32);
    match ((cmd) as i128) {
        1074794720 => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x016[ info] %s: up write cmd\n\0".as_ptr()) as *const u8), ((b"sipa_tuning_comm_ioctl\0".as_ptr()) as *const u8)) };
                ret = sipa_tuning_write(((arg) as *mut core::ffi::c_void), up);
            }
            break '__kf_sw_1;
        },
        2148536545 => '__kf_sw_1: {
            {
                ret = sipa_tuning_read(((arg) as *mut core::ffi::c_void), up);
                { {
}
_printk(((b"\x016[ info] %s: up read cmd, ret:%d \n\0".as_ptr()) as *const u8), ((b"sipa_tuning_comm_ioctl\0".as_ptr()) as *const u8), ret) };
            }
            break '__kf_sw_1;
        },
        1074794722 => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x016[ info] %s: down write cmd\n\0".as_ptr()) as *const u8), ((b"sipa_tuning_comm_ioctl\0".as_ptr()) as *const u8)) };
                ret = sipa_tuning_write(((arg) as *mut core::ffi::c_void), down);
            }
            break '__kf_sw_1;
        },
        2148536547 => '__kf_sw_1: {
            {
                ret = sipa_tuning_read_unblock(((arg) as *mut core::ffi::c_void), down);
                { {
}
_printk(((b"\x016[ info] %s: down read cmd, ret:%d \n\0".as_ptr()) as *const u8), ((b"sipa_tuning_comm_ioctl\0".as_ptr()) as *const u8), ret) };
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x016[ info] %s: unsuport cmd:0x%x\n\0".as_ptr()) as *const u8), ((b"sipa_tuning_comm_ioctl\0".as_ptr()) as *const u8), cmd) };
                ret = ((14 as i32)).wrapping_neg();
                break '__kf_sw_1;
            }
        },
    }
    return ((ret) as i64);
}

// source line 192
unsafe extern "C" fn sipa_tuning_cmd_unlocked_ioctl(mut fp: *mut file, mut cmd: u32, mut arg: u64) -> i64 {
    let mut r#priv: *mut sipa_turning_t = g_sipa_turning;
    let mut ret: i32 = (0 as i32);
    { {
}
_printk(((b"\x016[ info] %s: enter cmd:0x%x\n\0".as_ptr()) as *const u8), ((b"sipa_tuning_cmd_unlocked_ioctl\0".as_ptr()) as *const u8), cmd) };
    match ((cmd) as i128) {
        1074794720 | 2148536545 | 1074794722 | 2148536547 => '__kf_sw_1: {
            {
                ret = ((sipa_tuning_comm_ioctl(cmd, arg, (((&raw mut (*(r#priv)).cmdup)) as *mut sipa_sync_t), (((&raw mut (*(r#priv)).cmddown)) as *mut sipa_sync_t))) as i32);
                break '__kf_sw_1;
            }
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013%s: not support ioctl:0x%x\n\0".as_ptr()) as *const u8), ((b"sipa_tuning_cmd_unlocked_ioctl\0".as_ptr()) as *const u8), cmd) };
                break '__kf_sw_1;
            }
        },
    }
    return ((ret) as i64);
}

// source line 274
unsafe extern "C" fn sipa_tuning_tool_open(mut inode: *mut inode, mut fp: *mut file) -> i32 {
    let mut r#priv: *mut sipa_turning_t = g_sipa_turning;
    { {
}
_printk(((b"\x016[ info] %s: run !! \n\0".as_ptr()) as *const u8), ((b"sipa_tuning_tool_open\0".as_ptr()) as *const u8)) };
    myCircularQueueCreate((((&raw mut (*(r#priv)).toolup)) as *mut sipa_sync_t));
    myCircularQueueCreate((((&raw mut (*(r#priv)).tooldown)) as *mut sipa_sync_t));
    myCircularQueueCreate((((&raw mut (*(r#priv)).cmdup)) as *mut sipa_sync_t));
    myCircularQueueCreate((((&raw mut (*(r#priv)).cmddown)) as *mut sipa_sync_t));
    return (0 as i32);
}

// source line 288
unsafe extern "C" fn sipa_tuning_tool_unlocked_ioctl(mut fp: *mut file, mut cmd: u32, mut arg: u64) -> i64 {
    let mut r#priv: *mut sipa_turning_t = g_sipa_turning;
    { {
}
_printk(((b"\x016[ info] %s: enter cmd:0x%x\n\0".as_ptr()) as *const u8), ((b"sipa_tuning_tool_unlocked_ioctl\0".as_ptr()) as *const u8), cmd) };
    return sipa_tuning_comm_ioctl(cmd, arg, (((&raw mut (*(r#priv)).toolup)) as *mut sipa_sync_t), (((&raw mut (*(r#priv)).tooldown)) as *mut sipa_sync_t));
}

