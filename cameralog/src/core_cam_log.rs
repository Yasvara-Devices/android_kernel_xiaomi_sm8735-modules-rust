// ===========================================================================
// LAYER 1: Module Core Logic — cam_log
// Source: qcom/opensource/camera-kernel/drivers/cam_log/cam_log.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    pub static mut s_read_buf: camlog_dev = unsafe { core::mem::zeroed() };
    pub static mut s_write_buf: camlog_dev = unsafe { core::mem::zeroed() };
    pub static mut camlog_message_lock: mutex = unsafe { core::mem::zeroed() };
    pub static mut camlog_is_not_empty: wait_queue_head = unsafe { core::mem::zeroed() };
    pub static mut devt: u32 = 0 as u32;
    pub static mut debugLevel: i32 = (0 as i32);
    pub static mut message_kfifo: kfifo = unsafe { core::mem::zeroed() };
    pub static mut s_last_message: [u8; 1024] = [0 as u8; 1024];
    pub static mut s_last_caller_uid: u32 = (0 as u32);
    pub static mut s_last_caller_pid: i32 = (0 as i32);
    pub static mut s_last_reader_uid: u32 = (0 as u32);
    pub static mut s_last_reader_pid: i32 = (0 as i32);
    pub static cameralog_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.unlocked_ioctl = Some(cameralog_ioctl);
__init.open = Some(cameralog_open);
__init.release = Some(cameralog_release);
__init.poll = Some(cameralog_poll);
__init.read = Some(cameralog_read);
__init.write = Some(cameralog_write);
__init } };
    pub static mut camlog_class: *mut class = (core::ptr::null_mut::<core::ffi::c_void>() as *mut class);
    pub static mut camlog_major: u32 = 0 as u32;
}
use __globals::s_read_buf;
use __globals::s_write_buf;
use __globals::camlog_message_lock;
use __globals::camlog_is_not_empty;
use __globals::devt;
use __globals::debugLevel;
use __globals::message_kfifo;
use __globals::s_last_message;
use __globals::s_last_caller_uid;
use __globals::s_last_caller_pid;
use __globals::s_last_reader_uid;
use __globals::s_last_reader_pid;
use __globals::cameralog_fops;
use __globals::camlog_class;
use __globals::camlog_major;

core::arch::global_asm!(".globl init_module\n.set init_module, cameralog_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, cameralog_exit");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_camlog_send_message: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad camlog_send_message ; .previous");

// source line 61
unsafe extern "C" fn dump() {
    let mut element: camlog_dev = core::mem::zeroed::<camlog_dev>();
    let mut message_cnt: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    { {
}
_printk(((b"\x017cameralog: ----------------- DUMP CAMERALOG START------------------------\0".as_ptr()) as *const u8)) };
    { {
}
_printk(((b"\x017cameralog: cameralog version %s\0".as_ptr()) as *const u8), ((b"2.0\0".as_ptr()) as *mut u8)) };
    { {
}
_printk(((b"\x017cameralog:  last writer uid:%u  pid:%u\0".as_ptr()) as *const u8), s_last_caller_uid, s_last_caller_pid) };
    { {
}
_printk(((b"\x017cameralog:  last reader uid:%u  pid:%u\0".as_ptr()) as *const u8), s_last_reader_uid, s_last_reader_pid) };
    { {
}
_printk(((b"\x017cameralog:  last message:%s \0".as_ptr()) as *const u8), (((&raw mut (s_last_message))) as *mut u8)) };
    message_cnt = (({ let mut __tmpl: *mut kfifo = (((&raw mut (message_kfifo))) as *mut kfifo);
((((*(__tmpl)).kfifo).r#in).wrapping_sub(((*(__tmpl)).kfifo).out)) }) as i32);
    { {
}
_printk(((b"\x017cameralog:  kfifo len:%d \0".as_ptr()) as *const u8), message_cnt) };
    if ((message_cnt) > ((0 as i32))) {
        { {
}
_printk(((b"\x017cameralog: -------fifo messages-------\0".as_ptr()) as *const u8)) };
        { {
}
_printk(((b"\x017cameralog: UID\tPID\tMESSAGE\0".as_ptr()) as *const u8)) };
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (message_cnt))) { break '__kf_loop_1; }
                ret = ((__kfifo_uint_must_check_helper({ let mut __tmp: *mut kfifo = (((&raw mut (message_kfifo))) as *mut kfifo);
let mut __buf: *mut core::ffi::c_void = (((((&raw mut (element))) as *mut camlog_dev)) as *mut core::ffi::c_void);
let mut __n: u64 = (1032u64);
let mut __recsize: u64 = (0u64);
let mut __kfifo: *mut __kfifo = (((&raw mut (*(__tmp)).kfifo)) as *mut __kfifo);
(if (__recsize) != 0 { __kfifo_out_r(__kfifo, __buf, ((__n) as u32), __recsize) } else { __kfifo_out(__kfifo, __buf, ((__n) as u32)) }) })) as i32);
                if ((((ret) as u64)) != ((1032u64))) {
                    break '__kf_loop_1;
                }
                { {
}
_printk(((b"\x017cameralog:   %u\t%u\t %s\n\0".as_ptr()) as *const u8), (element).writer_uid, (element).writer_pid, (((&raw mut (element).m_camlog_message)) as *mut u8)) };
            }
        }
        { {
}
_printk(((b"\x017cameralog: -------------------------------\0".as_ptr()) as *const u8)) };
    }
    { {
}
_printk(((b"\x017cameralog: ----------------- DUMP CAMERALOG END   ------------------------\0".as_ptr()) as *const u8)) };
}

// source line 97
unsafe extern "C" fn cameralog_ioctl(mut filp: *mut file, mut cmd: u32, mut arg: u64) -> i64 {
    { {
}
_printk(((b"\x017cameralog:  cameralog_ioctl! %u  %lu\n\0".as_ptr()) as *const u8), cmd, arg) };
    match ((cmd) as i128) {
        1074023681 => '__kf_sw_1: {
            {
                if (((0 as i32)) >= (debugLevel)) {
                    debugLevel = (1 as i32);
                } else {
                    debugLevel = (0 as i32);
                }
            }
            break '__kf_sw_1;
        },
        1074023686 => '__kf_sw_1: {
            {
                debugLevel = (1 as i32);
            }
            break '__kf_sw_1;
        },
        1074023687 => '__kf_sw_1: {
            {
                debugLevel = (0 as i32);
            }
            break '__kf_sw_1;
        },
        1074023682 => '__kf_sw_1: {
            {
                dump();
            }
            break '__kf_sw_1;
        },
        1074023683 => '__kf_sw_1: {
            {
                let mut data: i32 = 0 as i32;
                if (copy_from_user((((((&raw mut (data))) as *mut i32)) as *mut core::ffi::c_void), ((((arg) as *mut i32)) as *const core::ffi::c_void), (4u64))) != 0 {
                    return ((((14 as i32)).wrapping_neg()) as i64);
                }
                debugLevel = data;
            }
            break '__kf_sw_1;
        },
        2147765508 => '__kf_sw_1: {
            {
                let mut len: i32 = (({ let mut __tmpl: *mut kfifo = (((&raw mut (message_kfifo))) as *mut kfifo);
((((*(__tmpl)).kfifo).r#in).wrapping_sub(((*(__tmpl)).kfifo).out)) }) as i32);
                if (copy_to_user(((((arg) as *mut i32)) as *mut core::ffi::c_void), (((((&raw mut (len))) as *mut i32)) as *const core::ffi::c_void), (4u64))) != 0 {
                    return ((((14 as i32)).wrapping_neg()) as i64);
                }
            }
            break '__kf_sw_1;
        },
        2148027653 => '__kf_sw_1: {
            {
                if (copy_to_user(((((arg) as *mut u8)) as *mut core::ffi::c_void), (((((&raw mut (s_last_message))) as *mut u8)) as *const core::ffi::c_void), ((strlen((((((&raw mut (s_last_message))) as *mut u8)) as *const u8))).wrapping_add((((1 as i32)) as u64))))) != 0 {
                    return ((((14 as i32)).wrapping_neg()) as i64);
                }
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            return ((((25 as i32)).wrapping_neg()) as i64);
        },
    }
    return (0 as i64);
}

// source line 143
unsafe extern "C" fn cameralog_open(mut inode: *mut inode, mut filp: *mut file) -> i32 {
    { {
}
_printk(((b"\x017cameralog:  cameralog_open!\n\0".as_ptr()) as *const u8)) };
    return (0 as i32);
}

// source line 152
unsafe extern "C" fn cameralog_read(mut fp: *mut file, mut buff: *mut u8, mut length: u64, mut ppos: *mut i64) -> i64 {
    let mut bytes_read: i64 = (0 as i64);
    let mut ret: i32 = (0 as i32);
    let mut message_len: i32 = (0 as i32);
    let mut caller_task: *mut task_struct = get_current();
    if ((debugLevel) > ((0 as i32))) {
        { {
}
_printk(((b"\x017cameralog: cameralog_read .\0".as_ptr()) as *const u8)) };
    }
    mutex_lock((((&raw mut (camlog_message_lock))) as *mut mutex));
    memset((((((&raw mut (s_read_buf))) as *mut camlog_dev)) as *mut core::ffi::c_void), (0 as i32), (1032u64));
    if ((debugLevel) > ((0 as i32))) {
        { {
}
_printk(((b"\x017cameralog: cameralog_read  kfifo len:%lu\0".as_ptr()) as *const u8), { let __a: u64 = (({ let mut __tmpl: *mut kfifo = (((&raw mut (message_kfifo))) as *mut kfifo);
((((*(__tmpl)).kfifo).r#in).wrapping_sub(((*(__tmpl)).kfifo).out)) }) as u64); let __b: u64 = (1032u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) };
    }
    ret = ((__kfifo_uint_must_check_helper({ let mut __tmp: *mut kfifo = (((&raw mut (message_kfifo))) as *mut kfifo);
let mut __buf: *mut core::ffi::c_void = (((((&raw mut (s_read_buf))) as *mut camlog_dev)) as *mut core::ffi::c_void);
let mut __n: u64 = (1032u64);
let mut __recsize: u64 = (0u64);
let mut __kfifo: *mut __kfifo = (((&raw mut (*(__tmp)).kfifo)) as *mut __kfifo);
(if (__recsize) != 0 { __kfifo_out_r(__kfifo, __buf, ((__n) as u32), __recsize) } else { __kfifo_out(__kfifo, __buf, ((__n) as u32)) }) })) as i32);
    if ((((ret) as u64)) != ((1032u64))) {
        if ((debugLevel) > ((0 as i32))) {
            { {
}
_printk(((b"\x017cameralog: cameralog_read: not read anything from kfifo %d  expect:%lu\n\0".as_ptr()) as *const u8), ret, (1032u64)) };
        }
        mutex_unlock((((&raw mut (camlog_message_lock))) as *mut mutex));
        return (0 as i64);
    }
    message_len = ((strlen((((((&raw mut (s_read_buf).m_camlog_message)) as *mut u8)) as *const u8))) as i32);
    if ((message_len) > ((0 as i32))) {
        (*((((&raw mut (s_read_buf).m_camlog_message)) as *mut u8)).wrapping_offset((((message_len).wrapping_sub((1 as i32)))) as isize)) = (((10 as i32)) as u8);
    } else {
        mutex_unlock((((&raw mut (camlog_message_lock))) as *mut mutex));
        return (0 as i64);
    }
    if ((debugLevel) > ((0 as i32))) {
        { {
}
_printk(((b"\x017cameralog: cameralog_read message to user:%s   len:%d\0".as_ptr()) as *const u8), (((&raw mut (s_read_buf).m_camlog_message)) as *mut u8), message_len) };
    }
    ret = ((copy_to_user(((buff) as *mut core::ffi::c_void), (((((&raw mut (s_read_buf).m_camlog_message)) as *mut u8)) as *const core::ffi::c_void), ((message_len) as u64))) as i32);
    if ((ret) == ((0 as i32))) {
        bytes_read = ((message_len) as i64);
    }
    if ((debugLevel) > ((0 as i32))) {
        { {
}
_printk(((b"\x017cameralog: cameralog_read return len:%zd\0".as_ptr()) as *const u8), bytes_read) };
    }
    s_last_reader_uid = from_kuid((((&raw mut (init_user_ns))) as *mut user_namespace), (*((*(caller_task)).cred)).uid);
    s_last_reader_pid = task_pid_nr(caller_task);
    mutex_unlock((((&raw mut (camlog_message_lock))) as *mut mutex));
    return bytes_read;
}

// source line 208
#[unsafe(no_mangle)]
pub unsafe extern "C" fn camlog_send_message() {
    { {
}
_printk(((b"\x017cameralog:  camlog_send_message ss  \n\0".as_ptr()) as *const u8)) };
}

// source line 217
unsafe extern "C" fn cameralog_write(mut fp: *mut file, mut buff: *const u8, mut length: u64, mut ppos: *mut i64) -> i64 {
    let mut ret: i32 = (0 as i32);
    let mut bytes_wirte: i64 = (0 as i64);
    let mut valid_len: i32 = (0 as i32);
    let mut caller_task: *mut task_struct = get_current();
    if ((debugLevel) > ((0 as i32))) {
        { {
}
_printk(((b"\x017cameralog: cameralog_write .\0".as_ptr()) as *const u8)) };
    }
    mutex_lock((((&raw mut (camlog_message_lock))) as *mut mutex));
    memset((((((&raw mut (s_write_buf))) as *mut camlog_dev)) as *mut core::ffi::c_void), (0 as i32), (1032u64));
    valid_len = (((if ((length) >= ((((1024 as i32)) as u64))) { (((1023 as i32)) as u64) } else { length })) as i32);
    ret = ((copy_from_user((((((&raw mut (s_write_buf).m_camlog_message)) as *mut u8)) as *mut core::ffi::c_void), ((buff) as *const core::ffi::c_void), ((valid_len) as u64))) as i32);
    if (((0 as i32)) == (ret)) {
        bytes_wirte = ((strlen((((((&raw mut (s_write_buf).m_camlog_message)) as *mut u8)) as *const u8))) as i64);
    }
    if ((debugLevel) > ((0 as i32))) {
        { {
}
_printk(((b"\x017cameralog: cameralog_write  valid_len:%d  strlen:%zd.\0".as_ptr()) as *const u8), valid_len, bytes_wirte) };
    }
    if (((0 as i64)) == (bytes_wirte)) {
        mutex_unlock((((&raw mut (camlog_message_lock))) as *mut mutex));
        return (0 as i64);
    }
    if ((debugLevel) > ((0 as i32))) {
        { {
}
_printk(((b"\x017cameralog: cameralog_write  input  msg : %s\0".as_ptr()) as *const u8), (((&raw mut (s_write_buf).m_camlog_message)) as *mut u8)) };
    }
    '__kf_loop_1: while ((((__kfifo_uint_must_check_helper({ let mut __tmpq: *mut kfifo = (((&raw mut (message_kfifo))) as *mut kfifo);
let mut __recsize: u64 = (0u64);
let mut __avail: u32 = ((((((*(__tmpq)).kfifo).mask).wrapping_add((((1 as i32)) as u32)))).wrapping_sub({ let mut __tmpl: *mut kfifo = __tmpq;
((((*(__tmpl)).kfifo).r#in).wrapping_sub(((*(__tmpl)).kfifo).out)) }));
(if (__recsize) != 0 { (if ((((__avail) as u64)) <= (__recsize)) { (0 as u32) } else { __kfifo_max_r(((((((__avail) as u64)).wrapping_sub(__recsize))) as u32), __recsize) }) } else { __avail }) })) as u64)) < ((1032u64))) {
        ret = ((__kfifo_uint_must_check_helper({ let mut __tmp: *mut kfifo = (((&raw mut (message_kfifo))) as *mut kfifo);
let mut __buf: *mut core::ffi::c_void = (((((&raw mut (s_read_buf))) as *mut camlog_dev)) as *mut core::ffi::c_void);
let mut __n: u64 = (1032u64);
let mut __recsize: u64 = (0u64);
let mut __kfifo: *mut __kfifo = (((&raw mut (*(__tmp)).kfifo)) as *mut __kfifo);
(if (__recsize) != 0 { __kfifo_out_r(__kfifo, __buf, ((__n) as u32), __recsize) } else { __kfifo_out(__kfifo, __buf, ((__n) as u32)) }) })) as i32);
        if ((((ret) as u64)) != ((1032u64))) {
            {
                let mut __tmp: *mut kfifo = (((&raw mut (message_kfifo))) as *mut kfifo);
                let mut __recsize: u64 = (0u64);
                let mut __kfifo: *mut __kfifo = (((&raw mut (*(__tmp)).kfifo)) as *mut __kfifo);
                if (__recsize) != 0 {
                    __kfifo_skip_r(__kfifo, __recsize);
                } else {
                    { let __lp = ((&raw mut (*(__kfifo)).out)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((1 as i32)) as u32)); *__lp = __nv; __nv };
                }
            }
        }
    }
    ret = (({ let mut __tmp: *mut kfifo = (((&raw mut (message_kfifo))) as *mut kfifo);
let mut __buf: *const core::ffi::c_void = (((((&raw mut (s_write_buf))) as *mut camlog_dev)) as *const core::ffi::c_void);
let mut __n: u64 = (1032u64);
let mut __recsize: u64 = (0u64);
let mut __kfifo: *mut __kfifo = (((&raw mut (*(__tmp)).kfifo)) as *mut __kfifo);
(if (__recsize) != 0 { __kfifo_in_r(__kfifo, __buf, ((__n) as u32), __recsize) } else { __kfifo_in(__kfifo, __buf, ((__n) as u32)) }) }) as i32);
    if ((((ret) as u64)) != ((1032u64))) {
        if ((debugLevel) > ((0 as i32))) {
            { {
}
_printk(((b"\x017cameralog: cameralog: Failed to write to kfifo %d -  %lu\n\0".as_ptr()) as *const u8), ret, (1032u64)) };
        }
        mutex_unlock((((&raw mut (camlog_message_lock))) as *mut mutex));
        return (0 as i64);
    }
    s_last_caller_uid = from_kuid((((&raw mut (init_user_ns))) as *mut user_namespace), (*((*(caller_task)).cred)).uid);
    s_last_caller_pid = task_pid_nr(caller_task);
    sized_strscpy((((&raw mut (s_last_message))) as *mut u8), (((((&raw mut (s_write_buf).m_camlog_message)) as *mut u8)) as *const u8), { let mut __UNIQUE_ID_x__667: u64 = ((((bytes_wirte).wrapping_add((((1 as i32)) as i64)))) as u64);
let mut __UNIQUE_ID_y__668: u64 = (1024u64);
(if ((__UNIQUE_ID_x__667) < (__UNIQUE_ID_y__668)) { __UNIQUE_ID_x__667 } else { __UNIQUE_ID_y__668 }) });
    if ((debugLevel) > ((0 as i32))) {
        { {
}
_printk(((b"\x017cameralog: cameralog message kfifo   len:%d\0".as_ptr()) as *const u8), { let mut __tmpl: *mut kfifo = (((&raw mut (message_kfifo))) as *mut kfifo);
((((*(__tmpl)).kfifo).r#in).wrapping_sub(((*(__tmpl)).kfifo).out)) }) };
    }
    mutex_unlock((((&raw mut (camlog_message_lock))) as *mut mutex));
    __wake_up((((&raw mut (camlog_is_not_empty))) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return bytes_wirte;
}

// source line 281
unsafe extern "C" fn cameralog_release(mut inode: *mut inode, mut filp: *mut file) -> i32 {
    { {
}
_printk(((b"\x017cameralog:  cameralog_release!\n\0".as_ptr()) as *const u8)) };
    __wake_up((((&raw mut (camlog_is_not_empty))) as *mut wait_queue_head), (((1 as i32)) as u32), (1 as i32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    return (0 as i32);
}

// source line 287
unsafe extern "C" fn cameralog_poll(mut file: *mut file, mut poll_table: *mut poll_table_struct) -> u32 {
    let mut mask: u32 = (0 as u32);
    poll_wait(file, (((&raw mut (camlog_is_not_empty))) as *mut wait_queue_head), poll_table);
    if (({ let mut __tmpl: *mut kfifo = (((&raw mut (message_kfifo))) as *mut kfifo);
((((*(__tmpl)).kfifo).r#in).wrapping_sub(((*(__tmpl)).kfifo).out)) }) > ((0 as u32))) {
        mask = (((65 as i32)) as u32);
    }
    return mask;
}

// source line 308
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn cameralog_init() -> i32 {
    let mut device: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut ret: i32 = (0 as i32);
    ret = __kfifo_int_must_check_helper({ let mut __tmp: *mut kfifo = (((&raw mut (message_kfifo))) as *mut kfifo);
let mut __kfifo: *mut __kfifo = (((&raw mut (*(__tmp)).kfifo)) as *mut __kfifo);
__kfifo_alloc(__kfifo, (((6192 as u64)) as u32), (1u64), (3264 as u32)) });
    if (ret) != 0 {
        { {
}
_printk(((b"\x013cameralog message kfifo: Failed to allocate kfifo\n\0".as_ptr()) as *const u8)) };
        return ret;
    }
    camlog_major = ((register_chrdev((0 as u32), ((b"camlog\0".as_ptr()) as *const u8), (((&raw const (cameralog_fops))) as *const file_operations))) as u32);
    camlog_class = class_create(((b"camlog\0".as_ptr()) as *const u8));
    if __kforge_is_err(((camlog_class) as *const core::ffi::c_void)) {
        unregister_chrdev(camlog_major, ((b"camlog\0".as_ptr()) as *const u8));
        { {
}
_printk(((b"\x014cameralog: Failed to create class.\n\0".as_ptr()) as *const u8)) };
        return ((__kforge_ptr_err(((camlog_class) as *const core::ffi::c_void))) as i32);
    }
    devt = ((camlog_major) << (((20 as i32)) as u32));
    device = device_create(((camlog_class) as *const class), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device), devt, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), ((b"camlog\0".as_ptr()) as *const u8));
    if __kforge_is_err(((device) as *const core::ffi::c_void)) {
        { {
}
_printk(((b"\x013cameralog: error while trying to create %s\n\0".as_ptr()) as *const u8), ((b"camlog\0".as_ptr()) as *mut u8)) };
        return ((22 as i32)).wrapping_neg();
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (camlog_message_lock))) as *mut mutex), ((b"&camlog_message_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __init_waitqueue_head((((&raw mut (camlog_is_not_empty))) as *mut wait_queue_head), ((b"&camlog_is_not_empty\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    return (0 as i32);
}

// source line 337
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn cameralog_exit() {
    device_destroy(((camlog_class) as *const class), devt);
    class_destroy(((camlog_class) as *const class));
    unregister_chrdev(camlog_major, ((b"camlog\0".as_ptr()) as *const u8));
    { let mut __tmp: *mut kfifo = (((&raw mut (message_kfifo))) as *mut kfifo);
let mut __kfifo: *mut __kfifo = (((&raw mut (*(__tmp)).kfifo)) as *mut __kfifo);
__kfifo_free(__kfifo);
 };
}

