// ===========================================================================
// LAYER 1: Module Core Logic — spcom
// Source: qcom/opensource/spu-kernel/drivers/spcom.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;

extern "C" {
    #[link_name = "__kabi_wrap_spcom_t0_init_completion"]
    fn init_completion(x: *mut completion);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    #[unsafe(no_mangle)]
    pub static mut spcom_control_channel_info: spcom_control_channel_info = unsafe { core::mem::zeroed() };
    pub static mut spcom_dev: *mut spcom_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spcom_device);
    pub static mut spcom_ipc_log_context: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    pub static fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.read = Some(spcom_device_read);
__init.write = Some(spcom_device_write);
__init.open = Some(spcom_device_open);
__init.release = Some(spcom_device_release);
__init.unlocked_ioctl = Some(spcom_device_ioctl);
__init } };
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static spcom_match_table: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 115u8;
__init[0].compatible[6] = 112u8;
__init[0].compatible[7] = 99u8;
__init[0].compatible[8] = 111u8;
__init[0].compatible[9] = 109u8;
__init } };
    pub static mut spcom_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(spcom_probe);
__init.remove = Some(spcom_remove);
__init.driver.name = ((b"spcom\0".as_ptr()) as *const u8);
__init.driver.of_match_table = (((&raw const (spcom_match_table))) as *const of_device_id);
__init } };
}
pub use __globals::spcom_control_channel_info;
use __globals::spcom_dev;
use __globals::spcom_ipc_log_context;
use __globals::fops;
use __globals::spcom_match_table;
use __globals::spcom_driver;

core::arch::global_asm!(".globl __mod_device_table__kmod_spcom__of__spcom_match_table\n.set __mod_device_table__kmod_spcom__of__spcom_match_table, spcom_match_table\n.type __mod_device_table__kmod_spcom__of__spcom_match_table, %object\n.size __mod_device_table__kmod_spcom__of__spcom_match_table, 400");
core::arch::global_asm!(".globl init_module\n.set init_module, spcom_driver_init");
core::arch::global_asm!(".globl cleanup_module\n.set cleanup_module, spcom_driver_exit");

// source line 352
#[inline(always)]
unsafe extern "C" fn spcom_is_channel_open(mut ch: *mut spcom_channel) -> bool {
    return (((*(ch)).rpdrv) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut rpmsg_driver)));
}

// source line 360
#[inline(always)]
unsafe extern "C" fn spcom_is_channel_connected(mut ch: *mut spcom_channel) -> bool {
    if (!(spcom_is_channel_open(ch))) {
        return ((0 as i32)) != 0;
    }
    return (((*(ch)).rpdev) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut rpmsg_device)));
}

// source line 376
unsafe extern "C" fn spcom_create_predefined_channels_chardev() -> i32 {
    let mut i: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    static mut is_predefined_created: bool = false;
    '__lbl_destroy_channels: {
        if is_predefined_created {
            return (0 as i32);
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((32 as i32)))) { break '__kf_loop_1; }
                name = (((((((((&raw mut (*(spcom_dev)).predefined_ch_name)) as *mut [u8; 32])).wrapping_offset((i) as isize))) as *mut u8)) as *const u8);
                if (((((*(name).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((0 as i32))) {
                    break '__kf_loop_1;
                }
                mutex_lock((((&raw mut (*(spcom_dev)).chdev_count_lock)) as *mut mutex));
                ret = spcom_create_channel_chardev(name, ((0 as i32)) != 0);
                mutex_unlock((((&raw mut (*(spcom_dev)).chdev_count_lock)) as *mut mutex));
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013spcom:%s: fail to create chardev [%s], ret [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_create_predefined_channels_chardev\0".as_ptr()) as *const u8), name, ret) };
                        ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: fail to create chardev [%s], ret [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_create_predefined_channels_chardev\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), name, ret);
                    }
                    break '__lbl_destroy_channels;
                }
            }
        }
        is_predefined_created = ((1 as i32)) != 0;
        return (0 as i32);
    } // label: destroy_channels
    {
        j = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((j) < (i))) { break '__kf_loop_2; }
            name = (((((((((&raw mut (*(spcom_dev)).predefined_ch_name)) as *mut [u8; 32])).wrapping_offset((j) as isize))) as *mut u8)) as *const u8);
            if (((((*(name).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((0 as i32))) {
                break '__kf_loop_2;
            }
            rc = spcom_destroy_channel_chardev(name);
            if (rc) != 0 {
                {
                    { {
}
_printk(((b"\x013spcom:%s: fail to destroy chardev [%s], ret [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_create_predefined_channels_chardev\0".as_ptr()) as *const u8), name, rc) };
                    ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: fail to destroy chardev [%s], ret [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_create_predefined_channels_chardev\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), name, rc);
                }
            }
        }
    }
    return ret;
    0 as i32
}

// source line 435
unsafe extern "C" fn spcom_init_channel(mut ch: *mut spcom_channel, mut is_sharable: bool, mut name: *const u8) -> i32 {
    if (((((!(!(ch).is_null()))) || ((!(!(name).is_null()))))) || ((!(((*(name).wrapping_offset(((0 as i32)) as isize))) != 0)))) {
        {
            { {
}
_printk(((b"\x013spcom:%s: invalid parameters\n\0".as_ptr()) as *const u8), ((b"spcom_init_channel\0".as_ptr()) as *const u8)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: invalid parameters\n\0".as_ptr()) as *const u8), ((b"spcom_init_channel\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ((22 as i32)).wrapping_neg();
    }
    sized_strscpy((((&raw mut (*(ch)).name)) as *mut u8), name, (((32 as i32)) as u64));
    init_completion((((&raw mut (*(ch)).rx_done)) as *mut completion));
    init_completion((((&raw mut (*(ch)).connect)) as *mut completion));
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(ch)).lock)) as *mut mutex), ((b"&ch->lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    (*(ch)).rpdrv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rpmsg_driver);
    (*(ch)).rpdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rpmsg_device);
    (*(ch)).actual_rx_size = (0 as u64);
    (*(ch)).is_busy = ((0 as i32)) != 0;
    (*(ch)).txn_id = (((305419896 as i32)) as u32);
    (*(ch)).rx_buf_txn_id = (*(ch)).txn_id;
    memset((((((&raw mut (*(ch)).pid)) as *mut u32)) as *mut core::ffi::c_void), (0 as i32), (20u64));
    (*(ch)).rpmsg_abort = ((0 as i32)) != 0;
    (*(ch)).rpmsg_rx_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (*(ch)).comm_role_undefined = ((1 as i32)) != 0;
    (*(ch)).is_sharable = is_sharable;
    (*(ch)).max_clients = (((if (((is_sharable) as i32)) != 0 { (5 as i32) } else { (1 as i32) })) as u32);
    (*(ch)).active_pid = (0 as u32);
    (*(ch)).num_clients = (0 as u8);
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(ch)).shared_sync_lock)) as *mut mutex), ((b"&ch->shared_sync_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    return (0 as i32);
}

// source line 475
unsafe extern "C" fn spcom_find_channel_by_name(mut name: *const u8) -> *mut spcom_channel {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((32 as u64)))) { break '__kf_loop_1; }
            let mut ch: *mut spcom_channel = (((((((&raw mut (*(spcom_dev)).channels)) as *mut spcom_channel)).wrapping_offset((i) as isize))) as *mut spcom_channel);
            if ((strcmp((((((&raw mut (*(ch)).name)) as *mut u8)) as *const u8), name)) == ((0 as i32))) {
                return ch;
            }
        }
    }
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut spcom_channel);
}

// source line 499
unsafe extern "C" fn spcom_rx(mut ch: *mut spcom_channel, mut buf: *mut core::ffi::c_void, mut size: u32, mut timeout_msec: u32) -> i32 {
    let mut jiffies: u64 = 0 as u64;
    let mut timeleft: i64 = 0 as i64;
    let mut ret: i32 = 0 as i32;
    let mut __UNIQUE_ID_x__541: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__542: u64 = 0 as u64;
    '__lbl_exit_err: {
        jiffies = msecs_to_jiffies(timeout_msec);
        timeleft = (((1 as i32)) as i64);
        ret = (0 as i32);
        mutex_lock((((&raw mut (*(ch)).lock)) as *mut mutex));
        if (((*(ch)).rx_buf_txn_id) != ((*(ch)).txn_id)) {
            {
                (0 as i32);
                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ch[%s]:ch->rx_buf_txn_id=%d is updated in a different session\n\0".as_ptr()) as *const u8), ((b"spcom_rx\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(ch)).name)) as *mut u8), (*(ch)).rx_buf_txn_id);
            }
            if !((*(ch)).rpmsg_rx_buf).is_null() {
                memset((*(ch)).rpmsg_rx_buf, (0 as i32), (*(ch)).actual_rx_size);
                kfree((((*(ch)).rpmsg_rx_buf) as *const core::ffi::c_void));
                (*(ch)).rpmsg_rx_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                (*(ch)).actual_rx_size = (0 as u64);
            }
        }
        if (!(((*(ch)).actual_rx_size) != 0)) {
            reinit_completion((((&raw mut (*(ch)).rx_done)) as *mut completion));
            mutex_unlock((((&raw mut (*(ch)).lock)) as *mut mutex));
            if (timeout_msec) != 0 {
                timeleft = wait_for_completion_killable_timeout((((&raw mut (*(ch)).rx_done)) as *mut completion), jiffies);
            } else {
                ret = wait_for_completion_killable((((&raw mut (*(ch)).rx_done)) as *mut completion));
            }
            mutex_lock((((&raw mut (*(ch)).lock)) as *mut mutex));
            if (((timeout_msec) != 0) && (((timeleft) == ((0 as i64))))) {
                {
                    { {
}
_printk(((b"\x013spcom:%s: ch[%s]: timeout expired %d ms, set txn_id=%d\n\0".as_ptr()) as *const u8), ((b"spcom_rx\0".as_ptr()) as *const u8), (((&raw mut (*(ch)).name)) as *mut u8), timeout_msec, (*(ch)).txn_id) };
                    ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ch[%s]: timeout expired %d ms, set txn_id=%d\n\0".as_ptr()) as *const u8), ((b"spcom_rx\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(ch)).name)) as *mut u8), timeout_msec, (*(ch)).txn_id);
                }
                { let __lp = ((&raw mut (*(ch)).txn_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                ret = ((110 as i32)).wrapping_neg();
                break '__lbl_exit_err;
            } else {
                if (*(ch)).rpmsg_abort {
                    {
                        { {
}
_printk(((b"\x014spcom:%s: rpmsg channel is closing\n\0".as_ptr()) as *const u8), ((b"spcom_rx\0".as_ptr()) as *const u8)) };
                        ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: rpmsg channel is closing\n\0".as_ptr()) as *const u8), ((b"spcom_rx\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
                    }
                    ret = ((85 as i32)).wrapping_neg();
                    break '__lbl_exit_err;
                } else {
                    if ((((ret) < ((0 as i32)))) || (((timeleft) < ((0 as i64))))) {
                        {
                            { {
}
_printk(((b"\x013spcom:%s: rx wait was interrupted! PID: %d\0".as_ptr()) as *const u8), ((b"spcom_rx\0".as_ptr()) as *const u8), (((*(get_current())).tgid) as u32)) };
                            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: rx wait was interrupted! PID: %d\0".as_ptr()) as *const u8), ((b"spcom_rx\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((*(get_current())).tgid) as u32));
                        }
                        ret = ((4 as i32)).wrapping_neg();
                        break '__lbl_exit_err;
                    } else {
                        if ((*(ch)).actual_rx_size) != 0 {
                            {
                                (0 as i32);
                                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ch[%s]:actual_rx_size is [%zu], txn_id %d\n\0".as_ptr()) as *const u8), ((b"spcom_rx\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(ch)).name)) as *mut u8), (*(ch)).actual_rx_size, (*(ch)).txn_id);
                            }
                        } else {
                            {
                                { {
}
_printk(((b"\x013spcom:%s: ch[%s]:actual_rx_size==0\n\0".as_ptr()) as *const u8), ((b"spcom_rx\0".as_ptr()) as *const u8), (((&raw mut (*(ch)).name)) as *mut u8)) };
                                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ch[%s]:actual_rx_size==0\n\0".as_ptr()) as *const u8), ((b"spcom_rx\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(ch)).name)) as *mut u8));
                            }
                            ret = ((14 as i32)).wrapping_neg();
                            break '__lbl_exit_err;
                        }
                    }
                }
            }
        } else {
            {
                (0 as i32);
                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ch[%s]:rx data size [%zu], txn_id:%d\n\0".as_ptr()) as *const u8), ((b"spcom_rx\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(ch)).name)) as *mut u8), (*(ch)).actual_rx_size, (*(ch)).txn_id);
            }
        }
        if (!(!((*(ch)).rpmsg_rx_buf).is_null())) {
            {
                { {
}
_printk(((b"\x013spcom:%s: ch[%s]:invalid rpmsg_rx_buf\n\0".as_ptr()) as *const u8), ((b"spcom_rx\0".as_ptr()) as *const u8), (((&raw mut (*(ch)).name)) as *mut u8)) };
                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ch[%s]:invalid rpmsg_rx_buf\n\0".as_ptr()) as *const u8), ((b"spcom_rx\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(ch)).name)) as *mut u8));
            }
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_exit_err;
        }
        size = (({ let mut __UNIQUE_ID_x__541: u64 = (*(ch)).actual_rx_size;
let mut __UNIQUE_ID_y__542: u64 = ((size) as u64);
(if ((__UNIQUE_ID_x__541) < (__UNIQUE_ID_y__542)) { __UNIQUE_ID_x__541 } else { __UNIQUE_ID_y__542 }) }) as u32);
        memcpy(buf, (((*(ch)).rpmsg_rx_buf) as *const core::ffi::c_void), ((size) as u64));
        memset((*(ch)).rpmsg_rx_buf, (0 as i32), (*(ch)).actual_rx_size);
        kfree((((*(ch)).rpmsg_rx_buf) as *const core::ffi::c_void));
        (*(ch)).rpmsg_rx_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        (*(ch)).actual_rx_size = (0 as u64);
        mutex_unlock((((&raw mut (*(ch)).lock)) as *mut mutex));
        return ((size) as i32);
    } // label: exit_err
    mutex_unlock((((&raw mut (*(ch)).lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 595
unsafe extern "C" fn spcom_get_next_request_size(mut ch: *mut spcom_channel) -> i32 {
    let mut size: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    '__lbl_exit_error: {
        '__lbl_exit_ready: {
            size = ((1 as i32)).wrapping_neg();
            ret = (0 as i32);
            mutex_lock((((&raw mut (*(ch)).lock)) as *mut mutex));
            if (*(ch)).comm_role_undefined {
                {
                    (0 as i32);
                    ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: server [%s] reading it's first request\n\0".as_ptr()) as *const u8), ((b"spcom_get_next_request_size\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(ch)).name)) as *mut u8));
                }
                (*(ch)).comm_role_undefined = ((0 as i32)) != 0;
                (*(ch)).is_server = ((1 as i32)) != 0;
            }
            reinit_completion((((&raw mut (*(ch)).rx_done)) as *mut completion));
            if ((*(ch)).actual_rx_size) != 0 {
                {
                    (0 as i32);
                    ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: next-req-size already ready ch [%s] size [%zu]\n\0".as_ptr()) as *const u8), ((b"spcom_get_next_request_size\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(ch)).name)) as *mut u8), (*(ch)).actual_rx_size);
                }
                break '__lbl_exit_ready;
            }
            mutex_unlock((((&raw mut (*(ch)).lock)) as *mut mutex));
            ret = wait_for_completion_interruptible((((&raw mut (*(ch)).rx_done)) as *mut completion));
            if ((ret) < ((0 as i32))) {
                {
                    (0 as i32);
                    ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ch [%s]:interrupted wait ret=%d\n\0".as_ptr()) as *const u8), ((b"spcom_get_next_request_size\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(ch)).name)) as *mut u8), ret);
                }
                break '__lbl_exit_error;
            }
            mutex_lock((((&raw mut (*(ch)).lock)) as *mut mutex));
            if (((*(ch)).actual_rx_size) == ((0 as u64))) {
                {
                    { {
}
_printk(((b"\x013spcom:%s: invalid rx size [%zu] ch [%s]\n\0".as_ptr()) as *const u8), ((b"spcom_get_next_request_size\0".as_ptr()) as *const u8), (*(ch)).actual_rx_size, (((&raw mut (*(ch)).name)) as *mut u8)) };
                    ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: invalid rx size [%zu] ch [%s]\n\0".as_ptr()) as *const u8), ((b"spcom_get_next_request_size\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(ch)).actual_rx_size, (((&raw mut (*(ch)).name)) as *mut u8));
                }
                mutex_unlock((((&raw mut (*(ch)).lock)) as *mut mutex));
                ret = ((14 as i32)).wrapping_neg();
                break '__lbl_exit_error;
            }
        } // label: exit_ready
        size = (((*(ch)).actual_rx_size) as i32);
        if ((((size) as u64)) > ((8u64))) {
            { let __old = size; let __nv = __old.wrapping_sub((((8u64)) as i32)); size = __nv; __nv };
        } else {
            {
                { {
}
_printk(((b"\x013spcom:%s: rx size [%d] too small\n\0".as_ptr()) as *const u8), ((b"spcom_get_next_request_size\0".as_ptr()) as *const u8), size) };
                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: rx size [%d] too small\n\0".as_ptr()) as *const u8), ((b"spcom_get_next_request_size\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), size);
            }
            ret = ((14 as i32)).wrapping_neg();
            mutex_unlock((((&raw mut (*(ch)).lock)) as *mut mutex));
            break '__lbl_exit_error;
        }
        mutex_unlock((((&raw mut (*(ch)).lock)) as *mut mutex));
        return size;
    } // label: exit_error
    return ret;
    0 as i32
}

// source line 669
unsafe extern "C" fn spcom_handle_create_channel_command(mut cmd_buf: *mut core::ffi::c_void, mut cmd_size: i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut cmd: *mut spcom_user_create_channel_command = ((cmd_buf) as *mut spcom_user_create_channel_command);
    if ((((cmd_size) as u64)) != ((37u64))) {
        {
            { {
}
_printk(((b"\x013spcom:%s: cmd_size [%d] , expected [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_handle_create_channel_command\0".as_ptr()) as *const u8), cmd_size, (((37u64)) as i32)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: cmd_size [%d] , expected [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_handle_create_channel_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), cmd_size, (((37u64)) as i32));
        }
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(spcom_dev)).chdev_count_lock)) as *mut mutex));
    ret = spcom_create_channel_chardev((((((&raw mut (*(cmd)).ch_name)) as *mut u8)) as *const u8), core::ptr::read_unaligned(((&raw mut (*(cmd)).is_sharable)) as *const bool));
    mutex_unlock((((&raw mut (*(spcom_dev)).chdev_count_lock)) as *mut mutex));
    if (ret) != 0 {
        if ((((22 as i32)).wrapping_neg()) == (ret)) {
            { {
}
_printk(((b"\x013spcom:%s: failed to create channel, ret [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_handle_create_channel_command\0".as_ptr()) as *const u8), ret) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: failed to create channel, ret [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_handle_create_channel_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
        } else {
            { {
}
_printk(((b"\x013spcom:%s: failed to create ch[%s], ret [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_handle_create_channel_command\0".as_ptr()) as *const u8), (((&raw mut (*(cmd)).ch_name)) as *mut u8), ret) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: failed to create ch[%s], ret [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_handle_create_channel_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(cmd)).ch_name)) as *mut u8), ret);
        }
    }
    return ret;
}

// source line 702
unsafe extern "C" fn spcom_handle_restart_sp_command(mut cmd_buf: *mut core::ffi::c_void, mut cmd_size: i32) -> i32 {
    let mut cmd: *mut spcom_user_restart_sp_command = ((cmd_buf) as *mut spcom_user_restart_sp_command);
    let mut ret: i32 = 0 as i32;
    if (!(!(cmd).is_null())) {
        {
            { {
}
_printk(((b"\x013spcom:%s: NULL cmd_buf\n\0".as_ptr()) as *const u8), ((b"spcom_handle_restart_sp_command\0".as_ptr()) as *const u8)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: NULL cmd_buf\n\0".as_ptr()) as *const u8), ((b"spcom_handle_restart_sp_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((((cmd_size) as u64)) != ((12u64))) {
        {
            { {
}
_printk(((b"\x013spcom:%s: cmd_size [%d] , expected [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_handle_restart_sp_command\0".as_ptr()) as *const u8), cmd_size, (((12u64)) as i32)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: cmd_size [%d] , expected [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_handle_restart_sp_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), cmd_size, (((12u64)) as i32));
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*(spcom_dev)).spss_rproc = rproc_get_by_phandle(__be32_to_cpup((((*((*(spcom_dev)).rproc_prop)).value) as *const u32)));
    if (!(!((*(spcom_dev)).spss_rproc).is_null())) {
        { {
}
_printk(((b"\x013spcom:%s: rproc device not found\n\0".as_ptr()) as *const u8), ((b"spcom_handle_restart_sp_command\0".as_ptr()) as *const u8)) };
        return ((19 as i32)).wrapping_neg();
    }
    ret = rproc_boot((*(spcom_dev)).spss_rproc);
    if ((ret) == (((110 as i32)).wrapping_neg())) {
        {
            { {
}
_printk(((b"\x013spcom:%s: FW loading process timeout\n\0".as_ptr()) as *const u8), ((b"spcom_handle_restart_sp_command\0".as_ptr()) as *const u8)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: FW loading process timeout\n\0".as_ptr()) as *const u8), ((b"spcom_handle_restart_sp_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
    } else {
        if (ret) != 0 {
            (*(spcom_dev)).rmb_error = ((ret) as u32);
            {
                { {
}
_printk(((b"\x013spcom:%s: spss crashed during device bootup rmb_error[0x%x]\n\0".as_ptr()) as *const u8), ((b"spcom_handle_restart_sp_command\0".as_ptr()) as *const u8), (*(spcom_dev)).rmb_error) };
                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: spss crashed during device bootup rmb_error[0x%x]\n\0".as_ptr()) as *const u8), ((b"spcom_handle_restart_sp_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(spcom_dev)).rmb_error);
            }
            ret = ((19 as i32)).wrapping_neg();
        } else {
            {
                { {
}
_printk(((b"\x016spcom:%s: FW loading process is complete\n\0".as_ptr()) as *const u8), ((b"spcom_handle_restart_sp_command\0".as_ptr()) as *const u8)) };
                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: FW loading process is complete\n\0".as_ptr()) as *const u8), ((b"spcom_handle_restart_sp_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
            }
        }
    }
    return ret;
}

// source line 754
unsafe extern "C" fn spcom_handle_send_command(mut ch: *mut spcom_channel, mut cmd_buf: *mut core::ffi::c_void, mut size: i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut cmd: *mut spcom_send_command = ((cmd_buf) as *mut spcom_send_command);
    let mut buf_size: u32 = 0 as u32;
    let mut buf: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut hdr: *mut spcom_msg_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spcom_msg_hdr);
    let mut tx_buf: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut tx_buf_size: i32 = 0 as i32;
    let mut timeout_msec: u32 = 0 as u32;
    let mut time_msec: i32 = (0 as i32);
    {
        (0 as i32);
        ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: send req/resp ch [%s] size [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_handle_send_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(ch)).name)) as *mut u8), size);
    }
    if ((((size) as u64)) < ((12u64))) {
        {
            { {
}
_printk(((b"\x013spcom:%s: ch [%s] invalid cmd buf\n\0".as_ptr()) as *const u8), ((b"spcom_handle_send_command\0".as_ptr()) as *const u8), (((&raw mut (*(ch)).name)) as *mut u8)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ch [%s] invalid cmd buf\n\0".as_ptr()) as *const u8), ((b"spcom_handle_send_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(ch)).name)) as *mut u8));
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (!(spcom_is_channel_connected(ch))) {
        {
            { {
}
_printk(((b"\x013spcom:%s: ch [%s] remote side not connect\n\0".as_ptr()) as *const u8), ((b"spcom_handle_send_command\0".as_ptr()) as *const u8), (((&raw mut (*(ch)).name)) as *mut u8)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ch [%s] remote side not connect\n\0".as_ptr()) as *const u8), ((b"spcom_handle_send_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(ch)).name)) as *mut u8));
        }
        return ((107 as i32)).wrapping_neg();
    }
    buf = (((((&raw mut (*(cmd)).buf)) as *mut [u8; 0])) as *mut core::ffi::c_void);
    buf_size = core::ptr::read_unaligned(((&raw mut (*(cmd)).buf_size)) as *const u32);
    timeout_msec = core::ptr::read_unaligned(((&raw mut (*(cmd)).timeout_msec)) as *const u32);
    if ((buf_size) > ((((268 as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013spcom:%s: ch [%s] invalid buf size [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_handle_send_command\0".as_ptr()) as *const u8), (((&raw mut (*(ch)).name)) as *mut u8), buf_size) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ch [%s] invalid buf size [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_handle_send_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(ch)).name)) as *mut u8), buf_size);
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((((size) as u64)) != ((((12u64)).wrapping_add(((buf_size) as u64))))) {
        {
            { {
}
_printk(((b"\x013spcom:%s: ch [%s] invalid cmd size [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_handle_send_command\0".as_ptr()) as *const u8), (((&raw mut (*(ch)).name)) as *mut u8), size) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ch [%s] invalid cmd size [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_handle_send_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(ch)).name)) as *mut u8), size);
        }
        return ((22 as i32)).wrapping_neg();
    }
    tx_buf_size = (((((8u64)).wrapping_add(((buf_size) as u64)))) as i32);
    tx_buf = { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((tx_buf_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((tx_buf_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } };
    if (!(!(tx_buf).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    hdr = ((tx_buf) as *mut spcom_msg_hdr);
    mutex_lock((((&raw mut (*(ch)).lock)) as *mut mutex));
    if (*(ch)).comm_role_undefined {
        {
            (0 as i32);
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ch [%s] send first -> it is client\n\0".as_ptr()) as *const u8), ((b"spcom_handle_send_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(ch)).name)) as *mut u8));
        }
        (*(ch)).comm_role_undefined = ((0 as i32)) != 0;
        (*(ch)).is_server = ((0 as i32)) != 0;
    }
    if (!((*(ch)).is_server)) {
        { let __lp = ((&raw mut (*(ch)).txn_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        (*(ch)).response_timeout_msec = timeout_msec;
    }
    core::ptr::write_unaligned(((&raw mut (*(hdr)).txn_id)) as *mut u32, (*(ch)).txn_id);
    memcpy((((((&raw mut (*(hdr)).buf)) as *mut u8)) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), ((buf_size) as u64));
    time_msec = (0 as i32);
    '__kf_loop_1: loop {
        '__kf_dw_1: {
            if (*(ch)).rpmsg_abort {
                {
                    { {
}
_printk(((b"\x013spcom:%s: ch [%s] aborted\n\0".as_ptr()) as *const u8), ((b"spcom_handle_send_command\0".as_ptr()) as *const u8), (((&raw mut (*(ch)).name)) as *mut u8)) };
                    ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ch [%s] aborted\n\0".as_ptr()) as *const u8), ((b"spcom_handle_send_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(ch)).name)) as *mut u8));
                }
                ret = ((125 as i32)).wrapping_neg();
                break '__kf_loop_1;
            }
            ret = rpmsg_trysend((*((*(ch)).rpdev)).ept, ((tx_buf) as *const core::ffi::c_void), tx_buf_size);
            if ((ret) == ((0 as i32))) {
                {
                    (0 as i32);
                    ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ch[%s]: successfully sent txn_id=%d\n\0".as_ptr()) as *const u8), ((b"spcom_handle_send_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(ch)).name)) as *mut u8), (*(ch)).txn_id);
                }
                break '__kf_loop_1;
            }
            { let __old = time_msec; let __nv = __old.wrapping_add((100 as i32)); time_msec = __nv; __nv };
            mutex_unlock((((&raw mut (*(ch)).lock)) as *mut mutex));
            msleep((((100 as i32)) as u32));
            mutex_lock((((&raw mut (*(ch)).lock)) as *mut mutex));
        }
        if !(((((((ret) == (((16 as i32)).wrapping_neg()))) || (((ret) == (((11 as i32)).wrapping_neg()))))) && (((((time_msec) as u32)) < (timeout_msec))))) { break '__kf_loop_1; }
    }
    if (ret) != 0 {
        { {
}
_printk(((b"\x013spcom:%s: ch [%s] rpmsg_trysend() error (%d), timeout_msec=%d\n\0".as_ptr()) as *const u8), ((b"spcom_handle_send_command\0".as_ptr()) as *const u8), (((&raw mut (*(ch)).name)) as *mut u8), ret, timeout_msec) };
        ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ch [%s] rpmsg_trysend() error (%d), timeout_msec=%d\n\0".as_ptr()) as *const u8), ((b"spcom_handle_send_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(ch)).name)) as *mut u8), ret, timeout_msec);
    }
    if (*(ch)).is_server {
        __pm_relax((*(spcom_dev)).ws);
        {
            (0 as i32);
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ch[%s]:pm_relax() called for server, after tx\n\0".as_ptr()) as *const u8), ((b"spcom_handle_send_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(ch)).name)) as *mut u8));
        }
    }
    mutex_unlock((((&raw mut (*(ch)).lock)) as *mut mutex));
    kfree(((tx_buf) as *const core::ffi::c_void));
    return ret;
}

// source line 871
unsafe extern "C" fn modify_dma_buf_addr(mut ch: *mut spcom_channel, mut buf: *mut core::ffi::c_void, mut buf_size: u32, mut info: *mut spcom_dma_buf_info) -> i32 {
    let mut dma_buf: *mut dma_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
    let mut attach: *mut dma_buf_attachment = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment);
    let mut sg: *mut sg_table = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
    let mut ptr: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut phy_addr: u64 = 0 as u64;
    let mut buf_offset: u32 = 0 as u32;
    let mut fd: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut found_handle: bool = false;
    '__lbl_mem_map_table_failed: {
        '__lbl_mem_map_sg_failed: {
            dma_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
            attach = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment);
            sg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
            ptr = ((buf) as *mut u8);
            phy_addr = (0 as u64);
            buf_offset = (0 as u32);
            ret = (0 as i32);
            i = (0 as i32);
            found_handle = ((0 as i32)) != 0;
            fd = core::ptr::read_unaligned(((&raw mut (*(info)).fd)) as *const i32);
            buf_offset = core::ptr::read_unaligned(((&raw mut (*(info)).offset)) as *const u32);
            { let __old = ptr; let __nv = __old.wrapping_offset((buf_offset) as isize); ptr = __nv; __nv };
            if ((fd) < ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x013spcom:%s: invalid fd [%d]\n\0".as_ptr()) as *const u8), ((b"modify_dma_buf_addr\0".as_ptr()) as *const u8), fd) };
                    ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: invalid fd [%d]\n\0".as_ptr()) as *const u8), ((b"modify_dma_buf_addr\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), fd);
                }
                return ((19 as i32)).wrapping_neg();
            }
            if ((((buf_size) as u64)) < ((8u64))) {
                {
                    { {
}
_printk(((b"\x013spcom:%s: buf size too small [%d]\n\0".as_ptr()) as *const u8), ((b"modify_dma_buf_addr\0".as_ptr()) as *const u8), buf_size) };
                    ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: buf size too small [%d]\n\0".as_ptr()) as *const u8), ((b"modify_dma_buf_addr\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), buf_size);
                }
                return ((19 as i32)).wrapping_neg();
            }
            if ({ let __a: u64 = ((buf_offset) as u64); let __b: u64 = (8u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) != 0 {
                (0 as i32);
                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: offset [%d] is NOT 64-bit aligned\n\0".as_ptr()) as *const u8), ((b"modify_dma_buf_addr\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), buf_offset);
            } else {
                (0 as i32);
                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: offset [%d] is 64-bit aligned\n\0".as_ptr()) as *const u8), ((b"modify_dma_buf_addr\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), buf_offset);
            }
            if ((((buf_offset) as u64)) > (((((buf_size) as u64)).wrapping_sub((8u64))))) {
                {
                    { {
}
_printk(((b"\x013spcom:%s: invalid buf_offset [%d]\n\0".as_ptr()) as *const u8), ((b"modify_dma_buf_addr\0".as_ptr()) as *const u8), buf_offset) };
                    ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: invalid buf_offset [%d]\n\0".as_ptr()) as *const u8), ((b"modify_dma_buf_addr\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), buf_offset);
                }
                return ((19 as i32)).wrapping_neg();
            }
            dma_buf = dma_buf_get(fd);
            if IS_ERR_OR_NULL(((dma_buf) as *const core::ffi::c_void)) {
                {
                    { {
}
_printk(((b"\x013spcom:%s: fail to get dma buf handle\n\0".as_ptr()) as *const u8), ((b"modify_dma_buf_addr\0".as_ptr()) as *const u8)) };
                    ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: fail to get dma buf handle\n\0".as_ptr()) as *const u8), ((b"modify_dma_buf_addr\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
                }
                return ((22 as i32)).wrapping_neg();
            }
            attach = dma_buf_attach(dma_buf, (((&raw mut (*((*(spcom_dev)).pdev)).dev)) as *mut device));
            if IS_ERR_OR_NULL(((attach) as *const core::ffi::c_void)) {
                ret = ((__kforge_ptr_err(((attach) as *const core::ffi::c_void))) as i32);
                {
                    { {
}
_printk(((b"\x013spcom:%s: fail to attach dma buf %d\n\0".as_ptr()) as *const u8), ((b"modify_dma_buf_addr\0".as_ptr()) as *const u8), ret) };
                    ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: fail to attach dma buf %d\n\0".as_ptr()) as *const u8), ((b"modify_dma_buf_addr\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                }
                dma_buf_put(dma_buf);
                return ret;
            }
            sg = dma_buf_map_attachment_unlocked(attach, (0 as u32));
            if IS_ERR_OR_NULL(((sg) as *const core::ffi::c_void)) {
                ret = ((__kforge_ptr_err(((sg) as *const core::ffi::c_void))) as i32);
                {
                    { {
}
_printk(((b"\x013spcom:%s: fail to get sg table of dma buf %d\n\0".as_ptr()) as *const u8), ((b"modify_dma_buf_addr\0".as_ptr()) as *const u8), ret) };
                    ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: fail to get sg table of dma buf %d\n\0".as_ptr()) as *const u8), ((b"modify_dma_buf_addr\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                }
                break '__lbl_mem_map_table_failed;
            }
            if !((*(sg)).sgl).is_null() {
                phy_addr = (*((*(sg)).sgl)).dma_address;
            } else {
                {
                    { {
}
_printk(((b"\x013spcom:%s: sgl is NULL\n\0".as_ptr()) as *const u8), ((b"modify_dma_buf_addr\0".as_ptr()) as *const u8)) };
                    ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: sgl is NULL\n\0".as_ptr()) as *const u8), ((b"modify_dma_buf_addr\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
                }
                ret = ((12 as i32)).wrapping_neg();
                break '__lbl_mem_map_sg_failed;
            }
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) as u64)) < ((36 as u64)))) { break '__kf_loop_1; }
                    if ((((*((((&raw mut (*(ch)).dmabuf_array)) as *mut dma_buf_info)).wrapping_offset((i) as isize))).handle) == (dma_buf)) {
                        if ((((*((((&raw mut (*(ch)).dmabuf_array)) as *mut dma_buf_info)).wrapping_offset((i) as isize))).attach) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment))) {
                            dma_buf_unmap_attachment(((*((((&raw mut (*(ch)).dmabuf_array)) as *mut dma_buf_info)).wrapping_offset((i) as isize))).attach, ((*((((&raw mut (*(ch)).dmabuf_array)) as *mut dma_buf_info)).wrapping_offset((i) as isize))).sg, (0 as u32));
                            dma_buf_detach(dma_buf, ((*((((&raw mut (*(ch)).dmabuf_array)) as *mut dma_buf_info)).wrapping_offset((i) as isize))).attach);
                        }
                        ((*((((&raw mut (*(ch)).dmabuf_array)) as *mut dma_buf_info)).wrapping_offset((i) as isize))).attach = attach;
                        ((*((((&raw mut (*(ch)).dmabuf_array)) as *mut dma_buf_info)).wrapping_offset((i) as isize))).sg = sg;
                        found_handle = ((1 as i32)) != 0;
                        break '__kf_loop_1;
                    }
                }
            }
            if (!(found_handle)) {
                {
                    { {
}
_printk(((b"\x013spcom:%s: ch [%s]: trying to send modified command on unlocked buffer\n\0".as_ptr()) as *const u8), ((b"modify_dma_buf_addr\0".as_ptr()) as *const u8), (((&raw mut (*(ch)).name)) as *mut u8)) };
                    ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ch [%s]: trying to send modified command on unlocked buffer\n\0".as_ptr()) as *const u8), ((b"modify_dma_buf_addr\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(ch)).name)) as *mut u8));
                }
                ret = ((1 as i32)).wrapping_neg();
                break '__lbl_mem_map_sg_failed;
            }
            {
                (0 as i32);
                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: dma phys addr = [0x%lx]\n\0".as_ptr()) as *const u8), ((b"modify_dma_buf_addr\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((phy_addr) as i64));
            }
            memcpy(((ptr) as *mut core::ffi::c_void), (((((&raw mut (phy_addr))) as *mut u64)) as *const core::ffi::c_void), (8u64));
            dma_buf_put(dma_buf);
            return (0 as i32);
        } // label: mem_map_sg_failed
        dma_buf_unmap_attachment_unlocked(attach, sg, (0 as u32));
    } // label: mem_map_table_failed
    dma_buf_detach(dma_buf, attach);
    dma_buf_put(dma_buf);
    return ret;
    0 as i32
}

// source line 993
unsafe extern "C" fn spcom_handle_send_modified_command(mut ch: *mut spcom_channel, mut cmd_buf: *mut core::ffi::c_void, mut size: i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut cmd: *mut spcom_user_send_modified_command = ((cmd_buf) as *mut spcom_user_send_modified_command);
    let mut buf_size: u32 = 0 as u32;
    let mut buf: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut hdr: *mut spcom_msg_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spcom_msg_hdr);
    let mut tx_buf: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut tx_buf_size: i32 = 0 as i32;
    let mut ion_info: [spcom_ion_info; 4] = core::mem::zeroed::<[spcom_ion_info; 4]>();
    let mut i: i32 = 0 as i32;
    let mut timeout_msec: u32 = 0 as u32;
    let mut time_msec: i32 = (0 as i32);
    let mut curr_info: spcom_dma_buf_info = { let mut __init: spcom_dma_buf_info = core::mem::zeroed();
__init.fd = (0 as i32);
__init };
    {
        (0 as i32);
        ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: send req/resp ch [%s] size [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_handle_send_modified_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(ch)).name)) as *mut u8), size);
    }
    if ((((size) as u64)) < ((44u64))) {
        {
            { {
}
_printk(((b"\x013spcom:%s: ch [%s] invalid cmd buf\n\0".as_ptr()) as *const u8), ((b"spcom_handle_send_modified_command\0".as_ptr()) as *const u8), (((&raw mut (*(ch)).name)) as *mut u8)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ch [%s] invalid cmd buf\n\0".as_ptr()) as *const u8), ((b"spcom_handle_send_modified_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(ch)).name)) as *mut u8));
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (!(spcom_is_channel_connected(ch))) {
        {
            { {
}
_printk(((b"\x013spcom:%s: ch [%s] remote side not connect\n\0".as_ptr()) as *const u8), ((b"spcom_handle_send_modified_command\0".as_ptr()) as *const u8), (((&raw mut (*(ch)).name)) as *mut u8)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ch [%s] remote side not connect\n\0".as_ptr()) as *const u8), ((b"spcom_handle_send_modified_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(ch)).name)) as *mut u8));
        }
        return ((107 as i32)).wrapping_neg();
    }
    buf = (((((&raw mut (*(cmd)).buf)) as *mut [u8; 0])) as *mut core::ffi::c_void);
    buf_size = core::ptr::read_unaligned(((&raw mut (*(cmd)).buf_size)) as *const u32);
    timeout_msec = core::ptr::read_unaligned(((&raw mut (*(cmd)).timeout_msec)) as *const u32);
    memcpy((((((&raw mut (ion_info))) as *mut spcom_ion_info)) as *mut core::ffi::c_void), (((((&raw mut (*(cmd)).ion_info)) as *mut spcom_ion_info)) as *const core::ffi::c_void), (32u64));
    if ((buf_size) > ((((268 as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013spcom:%s: ch [%s] invalid buf size [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_handle_send_modified_command\0".as_ptr()) as *const u8), (((&raw mut (*(ch)).name)) as *mut u8), buf_size) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ch [%s] invalid buf size [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_handle_send_modified_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(ch)).name)) as *mut u8), buf_size);
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((((size) as u64)) != ((((44u64)).wrapping_add(((buf_size) as u64))))) {
        {
            { {
}
_printk(((b"\x013spcom:%s: ch [%s] invalid cmd size [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_handle_send_modified_command\0".as_ptr()) as *const u8), (((&raw mut (*(ch)).name)) as *mut u8), size) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ch [%s] invalid cmd size [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_handle_send_modified_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(ch)).name)) as *mut u8), size);
        }
        return ((22 as i32)).wrapping_neg();
    }
    tx_buf_size = (((((8u64)).wrapping_add(((buf_size) as u64)))) as i32);
    tx_buf = { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((tx_buf_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((tx_buf_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } };
    if (!(!(tx_buf).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    hdr = ((tx_buf) as *mut spcom_msg_hdr);
    mutex_lock((((&raw mut (*(ch)).lock)) as *mut mutex));
    if (*(ch)).comm_role_undefined {
        {
            (0 as i32);
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ch [%s] send first -> it is client\n\0".as_ptr()) as *const u8), ((b"spcom_handle_send_modified_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(ch)).name)) as *mut u8));
        }
        (*(ch)).comm_role_undefined = ((0 as i32)) != 0;
        (*(ch)).is_server = ((0 as i32)) != 0;
    }
    if (!((*(ch)).is_server)) {
        { let __lp = ((&raw mut (*(ch)).txn_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        (*(ch)).response_timeout_msec = timeout_msec;
    }
    core::ptr::write_unaligned(((&raw mut (*(hdr)).txn_id)) as *mut u32, (*(ch)).txn_id);
    memcpy((((((&raw mut (*(hdr)).buf)) as *mut u8)) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), ((buf_size) as u64));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((4 as u64)))) { break '__kf_loop_1; }
            if ((((*((((&raw mut (ion_info))) as *mut spcom_ion_info)).wrapping_offset((i) as isize))).fd) >= ((0 as i32))) {
                core::ptr::write_unaligned(((&raw mut (curr_info).fd)) as *mut i32, ((*((((&raw mut (ion_info))) as *mut spcom_ion_info)).wrapping_offset((i) as isize))).fd);
                core::ptr::write_unaligned(((&raw mut (curr_info).offset)) as *mut u32, ((*((((&raw mut (ion_info))) as *mut spcom_ion_info)).wrapping_offset((i) as isize))).buf_offset);
                ret = modify_dma_buf_addr(ch, (((((&raw mut (*(hdr)).buf)) as *mut u8)) as *mut core::ffi::c_void), buf_size, (((&raw mut (curr_info))) as *mut spcom_dma_buf_info));
                if ((ret) < ((0 as i32))) {
                    mutex_unlock((((&raw mut (*(ch)).lock)) as *mut mutex));
                    memset(tx_buf, (0 as i32), ((tx_buf_size) as u64));
                    kfree(((tx_buf) as *const core::ffi::c_void));
                    return ((14 as i32)).wrapping_neg();
                }
            }
        }
    }
    time_msec = (0 as i32);
    '__kf_loop_2: loop {
        '__kf_dw_2: {
            if (*(ch)).rpmsg_abort {
                {
                    { {
}
_printk(((b"\x013spcom:%s: ch[%s]: aborted, txn_id=%d\n\0".as_ptr()) as *const u8), ((b"spcom_handle_send_modified_command\0".as_ptr()) as *const u8), (((&raw mut (*(ch)).name)) as *mut u8), (*(ch)).txn_id) };
                    ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ch[%s]: aborted, txn_id=%d\n\0".as_ptr()) as *const u8), ((b"spcom_handle_send_modified_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(ch)).name)) as *mut u8), (*(ch)).txn_id);
                }
                ret = ((125 as i32)).wrapping_neg();
                break '__kf_loop_2;
            }
            ret = rpmsg_trysend((*((*(ch)).rpdev)).ept, ((tx_buf) as *const core::ffi::c_void), tx_buf_size);
            if ((ret) == ((0 as i32))) {
                break '__kf_loop_2;
            }
            { let __old = time_msec; let __nv = __old.wrapping_add((100 as i32)); time_msec = __nv; __nv };
            mutex_unlock((((&raw mut (*(ch)).lock)) as *mut mutex));
            msleep((((100 as i32)) as u32));
            mutex_lock((((&raw mut (*(ch)).lock)) as *mut mutex));
        }
        if !(((((((ret) == (((16 as i32)).wrapping_neg()))) || (((ret) == (((11 as i32)).wrapping_neg()))))) && (((((time_msec) as u32)) < (timeout_msec))))) { break '__kf_loop_2; }
    }
    if (ret) != 0 {
        { {
}
_printk(((b"\x013spcom:%s: ch [%s] rpmsg_trysend() error (%d), timeout_msec=%d\n\0".as_ptr()) as *const u8), ((b"spcom_handle_send_modified_command\0".as_ptr()) as *const u8), (((&raw mut (*(ch)).name)) as *mut u8), ret, timeout_msec) };
        ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ch [%s] rpmsg_trysend() error (%d), timeout_msec=%d\n\0".as_ptr()) as *const u8), ((b"spcom_handle_send_modified_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(ch)).name)) as *mut u8), ret, timeout_msec);
    }
    if (*(ch)).is_server {
        __pm_relax((*(spcom_dev)).ws);
        {
            (0 as i32);
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ch[%s]:pm_relax() called for server, after tx\n\0".as_ptr()) as *const u8), ((b"spcom_handle_send_modified_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(ch)).name)) as *mut u8));
        }
    }
    mutex_unlock((((&raw mut (*(ch)).lock)) as *mut mutex));
    memset(tx_buf, (0 as i32), ((tx_buf_size) as u64));
    kfree(((tx_buf) as *const core::ffi::c_void));
    return ret;
}

// source line 1122
unsafe extern "C" fn spcom_handle_lock_ion_buf_command(mut ch: *mut spcom_channel, mut cmd_buf: *mut core::ffi::c_void, mut size: i32) -> i32 {
    let mut cmd: *mut spcom_user_command = ((cmd_buf) as *mut spcom_user_command);
    let mut fd: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut dma_buf: *mut dma_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
    if ((((size) as u64)) != ((8u64))) {
        {
            { {
}
_printk(((b"\x013spcom:%s: cmd size [%d] , expected [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_handle_lock_ion_buf_command\0".as_ptr()) as *const u8), size, (((8u64)) as i32)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: cmd size [%d] , expected [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_handle_lock_ion_buf_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), size, (((8u64)) as i32));
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((core::ptr::read_unaligned(((&raw mut (*(cmd)).arg)) as *const u32)) > ((((((2147483647 as u32)) as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013spcom:%s: int overflow [%u]\n\0".as_ptr()) as *const u8), ((b"spcom_handle_lock_ion_buf_command\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(cmd)).arg)) as *const u32)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: int overflow [%u]\n\0".as_ptr()) as *const u8), ((b"spcom_handle_lock_ion_buf_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), core::ptr::read_unaligned(((&raw mut (*(cmd)).arg)) as *const u32));
        }
        return ((22 as i32)).wrapping_neg();
    }
    fd = ((core::ptr::read_unaligned(((&raw mut (*(cmd)).arg)) as *const u32)) as i32);
    dma_buf = dma_buf_get(fd);
    if IS_ERR_OR_NULL(((dma_buf) as *const core::ffi::c_void)) {
        {
            { {
}
_printk(((b"\x013spcom:%s: fail to get dma buf handle\n\0".as_ptr()) as *const u8), ((b"spcom_handle_lock_ion_buf_command\0".as_ptr()) as *const u8)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: fail to get dma buf handle\n\0".as_ptr()) as *const u8), ((b"spcom_handle_lock_ion_buf_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(ch)).lock)) as *mut mutex));
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((36 as u64)))) { break '__kf_loop_1; }
            if ((((*((((&raw mut (*(ch)).dmabuf_array)) as *mut dma_buf_info)).wrapping_offset((i) as isize))).handle) == (dma_buf)) {
                {
                    (0 as i32);
                    ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: fd [%d] shared buf is already locked\n\0".as_ptr()) as *const u8), ((b"spcom_handle_lock_ion_buf_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), fd);
                }
                mutex_unlock((((&raw mut (*(ch)).lock)) as *mut mutex));
                dma_buf_put(dma_buf);
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((36 as u64)))) { break '__kf_loop_2; }
            if ((((*((((&raw mut (*(ch)).dmabuf_array)) as *mut dma_buf_info)).wrapping_offset((i) as isize))).handle) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf))) {
                ((*((((&raw mut (*(ch)).dmabuf_array)) as *mut dma_buf_info)).wrapping_offset((i) as isize))).handle = dma_buf;
                ((*((((&raw mut (*(ch)).dmabuf_array)) as *mut dma_buf_info)).wrapping_offset((i) as isize))).fd = fd;
                {
                    (0 as i32);
                    ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ch [%s] locked ion buf #%d fd [%d] dma_buf=0x%pK\n\0".as_ptr()) as *const u8), ((b"spcom_handle_lock_ion_buf_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(ch)).name)) as *mut u8), i, ((*((((&raw mut (*(ch)).dmabuf_array)) as *mut dma_buf_info)).wrapping_offset((i) as isize))).fd, ((*((((&raw mut (*(ch)).dmabuf_array)) as *mut dma_buf_info)).wrapping_offset((i) as isize))).handle);
                }
                mutex_unlock((((&raw mut (*(ch)).lock)) as *mut mutex));
                return (0 as i32);
            }
        }
    }
    mutex_unlock((((&raw mut (*(ch)).lock)) as *mut mutex));
    dma_buf_put(dma_buf);
    {
        { {
}
_printk(((b"\x013spcom:%s: no free entry to store ion handle of fd [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_handle_lock_ion_buf_command\0".as_ptr()) as *const u8), fd) };
        ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: no free entry to store ion handle of fd [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_handle_lock_ion_buf_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), fd);
    }
    return ((14 as i32)).wrapping_neg();
}

// source line 1191
unsafe extern "C" fn spcom_dmabuf_unlock(mut info: *mut dma_buf_info, mut verify_buf_owner: bool) -> i32 {
    let mut pid: u32 = (((*(get_current())).tgid) as u32);
    if ((info) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_info))) {
        {
            { {
}
_printk(((b"\x013spcom:%s: Invalid dmabuf info pointer\n\0".as_ptr()) as *const u8), ((b"spcom_dmabuf_unlock\0".as_ptr()) as *const u8)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: Invalid dmabuf info pointer\n\0".as_ptr()) as *const u8), ((b"spcom_dmabuf_unlock\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(info)).handle) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf))) {
        {
            { {
}
_printk(((b"\x013spcom:%s: DMA buffer handle is NULL\n\0".as_ptr()) as *const u8), ((b"spcom_dmabuf_unlock\0".as_ptr()) as *const u8)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: DMA buffer handle is NULL\n\0".as_ptr()) as *const u8), ((b"spcom_dmabuf_unlock\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ((22 as i32)).wrapping_neg();
    }
    if verify_buf_owner {
        if ((pid) == ((0 as u32))) {
            {
                { {
}
_printk(((b"\x013spcom:%s: Unknown PID\n\0".as_ptr()) as *const u8), ((b"spcom_dmabuf_unlock\0".as_ptr()) as *const u8)) };
                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: Unknown PID\n\0".as_ptr()) as *const u8), ((b"spcom_dmabuf_unlock\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
            }
            return ((22 as i32)).wrapping_neg();
        }
        if (((*(info)).owner_pid) != (pid)) {
            {
                { {
}
_printk(((b"\x013spcom:%s: PID [%u] is not the owner of this DMA buffer\n\0".as_ptr()) as *const u8), ((b"spcom_dmabuf_unlock\0".as_ptr()) as *const u8), pid) };
                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: PID [%u] is not the owner of this DMA buffer\n\0".as_ptr()) as *const u8), ((b"spcom_dmabuf_unlock\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), pid);
            }
            return ((1 as i32)).wrapping_neg();
        }
    }
    {
        (0 as i32);
        ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: unlock dmbuf fd [%d], PID [%u]\n\0".as_ptr()) as *const u8), ((b"spcom_dmabuf_unlock\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(info)).fd, pid);
    }
    if !((*(info)).attach).is_null() {
        dma_buf_unmap_attachment_unlocked((*(info)).attach, (*(info)).sg, (0 as u32));
        dma_buf_detach((*(info)).handle, (*(info)).attach);
        (*(info)).attach = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf_attachment);
        (*(info)).sg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sg_table);
    }
    dma_buf_put((*(info)).handle);
    (*(info)).handle = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
    (*(info)).fd = ((1 as i32)).wrapping_neg();
    (*(info)).owner_pid = (0 as u32);
    return (0 as i32);
}

// source line 1244
unsafe extern "C" fn spcom_handle_unlock_ion_buf_command(mut ch: *mut spcom_channel, mut cmd_buf: *mut core::ffi::c_void, mut size: i32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut cmd: *mut spcom_user_command = ((cmd_buf) as *mut spcom_user_command);
    let mut fd: i32 = 0 as i32;
    let mut found: bool = ((0 as i32)) != 0;
    let mut dma_buf: *mut dma_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
    if ((((size) as u64)) != ((8u64))) {
        {
            { {
}
_printk(((b"\x013spcom:%s: cmd size [%d], expected [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_handle_unlock_ion_buf_command\0".as_ptr()) as *const u8), size, (((8u64)) as i32)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: cmd size [%d], expected [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_handle_unlock_ion_buf_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), size, (((8u64)) as i32));
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((core::ptr::read_unaligned(((&raw mut (*(cmd)).arg)) as *const u32)) > ((((((2147483647 as u32)) as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013spcom:%s: int overflow [%u]\n\0".as_ptr()) as *const u8), ((b"spcom_handle_unlock_ion_buf_command\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(cmd)).arg)) as *const u32)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: int overflow [%u]\n\0".as_ptr()) as *const u8), ((b"spcom_handle_unlock_ion_buf_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), core::ptr::read_unaligned(((&raw mut (*(cmd)).arg)) as *const u32));
        }
        return ((22 as i32)).wrapping_neg();
    }
    fd = ((core::ptr::read_unaligned(((&raw mut (*(cmd)).arg)) as *const u32)) as i32);
    {
        (0 as i32);
        ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: Unlock ion buf ch [%s] fd [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_handle_unlock_ion_buf_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(ch)).name)) as *mut u8), fd);
    }
    dma_buf = dma_buf_get(fd);
    if IS_ERR_OR_NULL(((dma_buf) as *const core::ffi::c_void)) {
        {
            { {
}
_printk(((b"\x013spcom:%s: fail to get dma buf handle\n\0".as_ptr()) as *const u8), ((b"spcom_handle_unlock_ion_buf_command\0".as_ptr()) as *const u8)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: fail to get dma buf handle\n\0".as_ptr()) as *const u8), ((b"spcom_handle_unlock_ion_buf_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ((22 as i32)).wrapping_neg();
    }
    dma_buf_put(dma_buf);
    mutex_lock((((&raw mut (*(ch)).lock)) as *mut mutex));
    if ((fd) == ((65535 as i32))) {
        {
            (0 as i32);
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: unlocked ALL ion buf ch [%s]\n\0".as_ptr()) as *const u8), ((b"spcom_handle_unlock_ion_buf_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(ch)).name)) as *mut u8));
        }
        found = ((1 as i32)) != 0;
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < ((36 as u64)))) { break '__kf_loop_1; }
                spcom_dmabuf_unlock((((((((&raw mut (*(ch)).dmabuf_array)) as *mut dma_buf_info)).wrapping_offset((i) as isize))) as *mut dma_buf_info), ((1 as i32)) != 0);
            }
        }
    } else {
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < ((36 as u64)))) { break '__kf_loop_2; }
                if (!(!(((*((((&raw mut (*(ch)).dmabuf_array)) as *mut dma_buf_info)).wrapping_offset((i) as isize))).handle).is_null())) {
                    continue '__kf_loop_2;
                }
                if ((((*((((&raw mut (*(ch)).dmabuf_array)) as *mut dma_buf_info)).wrapping_offset((i) as isize))).handle) == (dma_buf)) {
                    spcom_dmabuf_unlock((((((((&raw mut (*(ch)).dmabuf_array)) as *mut dma_buf_info)).wrapping_offset((i) as isize))) as *mut dma_buf_info), ((1 as i32)) != 0);
                    found = ((1 as i32)) != 0;
                    break '__kf_loop_2;
                }
            }
        }
    }
    mutex_unlock((((&raw mut (*(ch)).lock)) as *mut mutex));
    if (!(found)) {
        {
            { {
}
_printk(((b"\x013spcom:%s: ch [%s] fd [%d] was not found\n\0".as_ptr()) as *const u8), ((b"spcom_handle_unlock_ion_buf_command\0".as_ptr()) as *const u8), (((&raw mut (*(ch)).name)) as *mut u8), fd) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ch [%s] fd [%d] was not found\n\0".as_ptr()) as *const u8), ((b"spcom_handle_unlock_ion_buf_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(ch)).name)) as *mut u8), fd);
        }
        return ((19 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 1311
unsafe extern "C" fn spcom_handle_enable_ssr_command() -> i32 {
    {
        { {
}
_printk(((b"\x016spcom:%s: TBD: SSR is enabled after FOTA\n\0".as_ptr()) as *const u8), ((b"spcom_handle_enable_ssr_command\0".as_ptr()) as *const u8)) };
        ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: TBD: SSR is enabled after FOTA\n\0".as_ptr()) as *const u8), ((b"spcom_handle_enable_ssr_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
    }
    return (0 as i32);
}

// source line 1325
unsafe extern "C" fn spcom_handle_write(mut ch: *mut spcom_channel, mut buf: *mut core::ffi::c_void, mut buf_size: i32) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut cmd: *mut spcom_user_command = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spcom_user_command);
    let mut cmd_id: i32 = (0 as i32);
    if ((((buf_size) as u64)) < ((8u64))) {
        {
            { {
}
_printk(((b"\x013spcom:%s: Command buffer size [%d] too small\n\0".as_ptr()) as *const u8), ((b"spcom_handle_write\0".as_ptr()) as *const u8), buf_size) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: Command buffer size [%d] too small\n\0".as_ptr()) as *const u8), ((b"spcom_handle_write\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), buf_size);
        }
        return ((22 as i32)).wrapping_neg();
    }
    cmd = ((buf) as *mut spcom_user_command);
    cmd_id = ((core::ptr::read_unaligned(((&raw mut (*(cmd)).cmd_id)) as *const u32)) as i32);
    {
        (0 as i32);
        ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: cmd_id [0x%x]\n\0".as_ptr()) as *const u8), ((b"spcom_handle_write\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), cmd_id);
    }
    if (((((((!(!(ch).is_null()))) && (((cmd_id) != ((1129465172 as i32)))))) && (((cmd_id) != ((1381192786 as i32)))))) && (((cmd_id) != ((1163088722 as i32))))) {
        {
            { {
}
_printk(((b"\x013spcom:%s: channel context is null\n\0".as_ptr()) as *const u8), ((b"spcom_handle_write\0".as_ptr()) as *const u8)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: channel context is null\n\0".as_ptr()) as *const u8), ((b"spcom_handle_write\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((((cmd_id) == ((1397050948 as i32)))) || (((cmd_id) == ((1397638221 as i32))))) {
        if (!(spcom_is_channel_connected(ch))) {
            { {
}
_printk(((b"\x013spcom:%s: ch [%s] remote side not connected\n\0".as_ptr()) as *const u8), ((b"spcom_handle_write\0".as_ptr()) as *const u8), (((&raw mut (*(ch)).name)) as *mut u8)) };
            return ((107 as i32)).wrapping_neg();
        }
    }
    match ((cmd_id) as i128) {
        1397050948 => '__kf_sw_1: {
            if (*(ch)).is_sharable {
                mutex_lock((((&raw mut (*(ch)).shared_sync_lock)) as *mut mutex));
                (*(ch)).active_pid = (((*(get_current())).tgid) as u32);
            }
            ret = spcom_handle_send_command(ch, buf, buf_size);
            break '__kf_sw_1;
        },
        1397638221 => '__kf_sw_1: {
            if (*(ch)).is_sharable {
                mutex_lock((((&raw mut (*(ch)).shared_sync_lock)) as *mut mutex));
                (*(ch)).active_pid = (((*(get_current())).tgid) as u32);
            }
            ret = spcom_handle_send_modified_command(ch, buf, buf_size);
            break '__kf_sw_1;
        },
        1280262987 => '__kf_sw_1: {
            ret = spcom_handle_lock_ion_buf_command(ch, buf, buf_size);
            break '__kf_sw_1;
        },
        1431061323 => '__kf_sw_1: {
            ret = spcom_handle_unlock_ion_buf_command(ch, buf, buf_size);
            break '__kf_sw_1;
        },
        1129465172 => '__kf_sw_1: {
            ret = spcom_handle_create_channel_command(buf, buf_size);
            break '__kf_sw_1;
        },
        1381192786 => '__kf_sw_1: {
            ret = spcom_handle_restart_sp_command(buf, buf_size);
            break '__kf_sw_1;
        },
        1163088722 => '__kf_sw_1: {
            ret = spcom_handle_enable_ssr_command();
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013spcom:%s: Invalid Command Id [0x%x]\n\0".as_ptr()) as *const u8), ((b"spcom_handle_write\0".as_ptr()) as *const u8), ((core::ptr::read_unaligned(((&raw mut (*(cmd)).cmd_id)) as *const u32)) as i32)) };
                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: Invalid Command Id [0x%x]\n\0".as_ptr()) as *const u8), ((b"spcom_handle_write\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((core::ptr::read_unaligned(((&raw mut (*(cmd)).cmd_id)) as *const u32)) as i32));
            }
            ret = ((22 as i32)).wrapping_neg();
        },
    }
    return ret;
}

// source line 1409
unsafe extern "C" fn spcom_handle_get_req_size(mut ch: *mut spcom_channel, mut buf: *mut core::ffi::c_void, mut size: u32) -> i32 {
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    let mut next_req_size: u32 = (0 as u32);
    if ((((size) as u64)) < ((4u64))) {
        {
            { {
}
_printk(((b"\x013spcom:%s: buf size [%d] too small\n\0".as_ptr()) as *const u8), ((b"spcom_handle_get_req_size\0".as_ptr()) as *const u8), ((size) as i32)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: buf size [%d] too small\n\0".as_ptr()) as *const u8), ((b"spcom_handle_get_req_size\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((size) as i32));
        }
        return ((22 as i32)).wrapping_neg();
    }
    ret = spcom_get_next_request_size(ch);
    if ((ret) < ((0 as i32))) {
        return ret;
    }
    next_req_size = ((ret) as u32);
    memcpy(buf, (((((&raw mut (next_req_size))) as *mut u32)) as *const core::ffi::c_void), (4u64));
    {
        (0 as i32);
        ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: next_req_size [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_handle_get_req_size\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), next_req_size);
    }
    return (((4u64)) as i32);
}

// source line 1441
unsafe extern "C" fn spcom_handle_read_req_resp(mut ch: *mut spcom_channel, mut buf: *mut core::ffi::c_void, mut size: u32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut hdr: *mut spcom_msg_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spcom_msg_hdr);
    let mut rx_buf: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut rx_buf_size: i32 = 0 as i32;
    let mut timeout_msec: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit_err: {
        timeout_msec = (0 as u32);
        if (!(spcom_is_channel_connected(ch))) {
            {
                { {
}
_printk(((b"\x013spcom:%s: ch [%s] remote side not connect\n\0".as_ptr()) as *const u8), ((b"spcom_handle_read_req_resp\0".as_ptr()) as *const u8), (((&raw mut (*(ch)).name)) as *mut u8)) };
                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ch [%s] remote side not connect\n\0".as_ptr()) as *const u8), ((b"spcom_handle_read_req_resp\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(ch)).name)) as *mut u8));
            }
            return ((107 as i32)).wrapping_neg();
        }
        if ((size) > ((((268 as i32)) as u32))) {
            {
                { {
}
_printk(((b"\x013spcom:%s: ch [%s] invalid size [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_handle_read_req_resp\0".as_ptr()) as *const u8), (((&raw mut (*(ch)).name)) as *mut u8), size) };
                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ch [%s] invalid size [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_handle_read_req_resp\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(ch)).name)) as *mut u8), size);
            }
            return ((22 as i32)).wrapping_neg();
        }
        rx_buf_size = (((((8u64)).wrapping_add(((size) as u64)))) as i32);
        rx_buf = { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((rx_buf_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((rx_buf_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } };
        if (!(!(rx_buf).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        if (!((*(ch)).is_server)) {
            timeout_msec = (*(ch)).response_timeout_msec;
            {
                (0 as i32);
                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: response_timeout_msec:%d\n\0".as_ptr()) as *const u8), ((b"spcom_handle_read_req_resp\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((timeout_msec) as i32));
            }
        }
        ret = spcom_rx(ch, rx_buf, ((rx_buf_size) as u32), timeout_msec);
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013spcom:%s: rx error %d\n\0".as_ptr()) as *const u8), ((b"spcom_handle_read_req_resp\0".as_ptr()) as *const u8), ret) };
                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: rx error %d\n\0".as_ptr()) as *const u8), ((b"spcom_handle_read_req_resp\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_exit_err;
        } else {
            size = ((ret) as u32);
        }
        hdr = ((rx_buf) as *mut spcom_msg_hdr);
        if (*(ch)).is_server {
            (*(ch)).txn_id = core::ptr::read_unaligned(((&raw mut (*(hdr)).txn_id)) as *const u32);
            {
                (0 as i32);
                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ch[%s]:request txn_id [0x%x]\n\0".as_ptr()) as *const u8), ((b"spcom_handle_read_req_resp\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(ch)).name)) as *mut u8), (*(ch)).txn_id);
            }
        }
        if ((((size) as u64)) > ((8u64))) {
            { let __old = size; let __nv = __old.wrapping_sub((((8u64)) as u32)); size = __nv; __nv };
            memcpy(buf, (((((&raw mut (*(hdr)).buf)) as *mut u8)) as *const core::ffi::c_void), ((size) as u64));
        } else {
            {
                { {
}
_printk(((b"\x013spcom:%s: rx size [%d] too small\n\0".as_ptr()) as *const u8), ((b"spcom_handle_read_req_resp\0".as_ptr()) as *const u8), size) };
                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: rx size [%d] too small\n\0".as_ptr()) as *const u8), ((b"spcom_handle_read_req_resp\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), size);
            }
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_exit_err;
        }
        kfree(((rx_buf) as *const core::ffi::c_void));
        return ((size) as i32);
    } // label: exit_err
    kfree(((rx_buf) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 1525
unsafe extern "C" fn spcom_handle_read(mut ch: *mut spcom_channel, mut buf: *mut core::ffi::c_void, mut size: u32) -> i32 {
    let mut ret: i32 = ((1 as i32)).wrapping_neg();
    if ((((size) as u64)) == ((4095 as u64))) {
        (*(ch)).is_server = ((1 as i32)) != 0;
        ret = spcom_handle_get_req_size(ch, buf, size);
    } else {
        ret = spcom_handle_read_req_resp(ch, buf, size);
    }
    mutex_lock((((&raw mut (*(ch)).lock)) as *mut mutex));
    if (!((*(ch)).is_server)) {
        __pm_relax((*(spcom_dev)).ws);
        {
            (0 as i32);
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ch[%s]:pm_relax() called for client\n\0".as_ptr()) as *const u8), ((b"spcom_handle_read\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(ch)).name)) as *mut u8));
        }
    }
    mutex_unlock((((&raw mut (*(ch)).lock)) as *mut mutex));
    return ret;
}

// source line 1562
unsafe extern "C" fn file_to_filename(mut filp: *mut file) -> *mut u8 {
    let mut dentry: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    let mut filename: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    if (((!(!(filp).is_null()))) || ((!(!(((*(filp)).f_path).dentry).is_null())))) {
        return ((b"unknown\0".as_ptr()) as *mut u8);
    }
    dentry = ((*(filp)).f_path).dentry;
    filename = (((&raw mut ((*(dentry)).d_shortname).string)) as *mut u8);
    return filename;
}

// source line 1576
#[unsafe(no_mangle)]
pub unsafe extern "C" fn is_proc_channel_owner(mut ch: *mut spcom_channel, mut pid: u32) -> bool {
    let mut i: i32 = (0 as i32);
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((((i) as u32)) < ((*(ch)).max_clients))) { break '__kf_loop_1; }
            if (((*((((&raw mut (*(ch)).pid)) as *mut u32)).wrapping_offset((i) as isize))) == (pid)) {
                return ((1 as i32)) != 0;
            }
        }
    }
    return ((0 as i32)) != 0;
}

// source line 1598
unsafe extern "C" fn spcom_device_open(mut inode: *mut inode, mut filp: *mut file) -> i32 {
    let mut ch: *mut spcom_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spcom_channel);
    let mut ret: i32 = 0 as i32;
    let mut name: *const u8 = ((file_to_filename(filp)) as *const u8);
    let mut pid: u32 = (((*(get_current())).tgid) as u32);
    let mut i: i32 = (0 as i32);
    if (atomic_read((((((&raw mut (*(spcom_dev)).remove_in_progress)) as *mut atomic_t)) as *const atomic_t))) != 0 {
        {
            { {
}
_printk(((b"\x013spcom:%s: module remove in progress\n\0".as_ptr()) as *const u8), ((b"spcom_device_open\0".as_ptr()) as *const u8)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: module remove in progress\n\0".as_ptr()) as *const u8), ((b"spcom_device_open\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ((19 as i32)).wrapping_neg();
    }
    if ((strcmp(name, ((b"unknown\0".as_ptr()) as *const u8))) == ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013spcom:%s: name is unknown\n\0".as_ptr()) as *const u8), ((b"spcom_device_open\0".as_ptr()) as *const u8)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: name is unknown\n\0".as_ptr()) as *const u8), ((b"spcom_device_open\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((strcmp(name, ((b"sp_ssr\0".as_ptr()) as *const u8))) == ((0 as i32))) {
        {
            (0 as i32);
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: sp_ssr dev node skipped\n\0".as_ptr()) as *const u8), ((b"spcom_device_open\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return (0 as i32);
    }
    if ((pid) == ((0 as u32))) {
        {
            { {
}
_printk(((b"\x013spcom:%s: unknown PID\n\0".as_ptr()) as *const u8), ((b"spcom_device_open\0".as_ptr()) as *const u8)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: unknown PID\n\0".as_ptr()) as *const u8), ((b"spcom_device_open\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((strcmp(name, ((b"spcom\0".as_ptr()) as *const u8))) == ((0 as i32))) {
        {
            (0 as i32);
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: control channel is opened by pid %u\n\0".as_ptr()) as *const u8), ((b"spcom_device_open\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), pid);
        }
        return spom_control_channel_add_client(pid);
    }
    ch = spcom_find_channel_by_name(name);
    if (!(!(ch).is_null())) {
        {
            { {
}
_printk(((b"\x013spcom:%s: ch[%s] doesn't exist, load app first\n\0".as_ptr()) as *const u8), ((b"spcom_device_open\0".as_ptr()) as *const u8), name) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ch[%s] doesn't exist, load app first\n\0".as_ptr()) as *const u8), ((b"spcom_device_open\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), name);
        }
        return ((19 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(ch)).lock)) as *mut mutex));
    if (!(spcom_is_channel_open(ch))) {
        reinit_completion((((&raw mut (*(ch)).connect)) as *mut completion));
        ret = spcom_register_rpmsg_drv(ch);
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013spcom:%s: register rpmsg driver failed %d\n\0".as_ptr()) as *const u8), ((b"spcom_device_open\0".as_ptr()) as *const u8), ret) };
                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: register rpmsg driver failed %d\n\0".as_ptr()) as *const u8), ((b"spcom_device_open\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            mutex_unlock((((&raw mut (*(ch)).lock)) as *mut mutex));
            return ret;
        }
    }
    if (*(ch)).is_busy {
        {
            { {
}
_printk(((b"\x013spcom:%s: channel [%s] is BUSY and has %d of clients, already in use\n\0".as_ptr()) as *const u8), ((b"spcom_device_open\0".as_ptr()) as *const u8), name, (((*(ch)).num_clients) as i32)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: channel [%s] is BUSY and has %d of clients, already in use\n\0".as_ptr()) as *const u8), ((b"spcom_device_open\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), name, (((*(ch)).num_clients) as i32));
        }
        mutex_unlock((((&raw mut (*(ch)).lock)) as *mut mutex));
        return ((16 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((5 as i32)))) { break '__kf_loop_1; }
            if (((*((((&raw mut (*(ch)).pid)) as *mut u32)).wrapping_offset((i) as isize))) == (pid)) {
                {
                    { {
}
_printk(((b"\x013spcom:%s: client with pid [%d] is already registered with channel[%s]\n\0".as_ptr()) as *const u8), ((b"spcom_device_open\0".as_ptr()) as *const u8), pid, name) };
                    ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: client with pid [%d] is already registered with channel[%s]\n\0".as_ptr()) as *const u8), ((b"spcom_device_open\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), pid, name);
                }
                mutex_unlock((((&raw mut (*(ch)).lock)) as *mut mutex));
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    if (*(ch)).is_sharable {
        { let __lp = ((&raw mut (*(ch)).num_clients)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        if (((((*(ch)).num_clients) as i32)) >= ((5 as i32))) {
            (*(ch)).is_busy = ((1 as i32)) != 0;
        } else {
            (*(ch)).is_busy = ((0 as i32)) != 0;
        }
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((5 as i32)))) { break '__kf_loop_2; }
                if (((*((((&raw mut (*(ch)).pid)) as *mut u32)).wrapping_offset((i) as isize))) == ((0 as u32))) {
                    (*((((&raw mut (*(ch)).pid)) as *mut u32)).wrapping_offset((i) as isize)) = pid;
                    break '__kf_loop_2;
                }
            }
        }
    } else {
        (*(ch)).num_clients = (((1 as i32)) as u8);
        (*(ch)).is_busy = ((1 as i32)) != 0;
        (*((((&raw mut (*(ch)).pid)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)) = pid;
    }
    mutex_unlock((((&raw mut (*(ch)).lock)) as *mut mutex));
    (*(filp)).private_data = ((ch) as *mut core::ffi::c_void);
    return (0 as i32);
}

// source line 1710
unsafe extern "C" fn spcom_device_release(mut inode: *mut inode, mut filp: *mut file) -> i32 {
    let mut ch: *mut spcom_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spcom_channel);
    let mut name: *const u8 = ((file_to_filename(filp)) as *const u8);
    let mut ret: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut pid: u32 = (((*(get_current())).tgid) as u32);
    if ((strcmp(name, ((b"unknown\0".as_ptr()) as *const u8))) == ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013spcom:%s: name is unknown\n\0".as_ptr()) as *const u8), ((b"spcom_device_release\0".as_ptr()) as *const u8)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: name is unknown\n\0".as_ptr()) as *const u8), ((b"spcom_device_release\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((strcmp(name, ((b"sp_ssr\0".as_ptr()) as *const u8))) == ((0 as i32))) {
        {
            (0 as i32);
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: sp_ssr dev node skipped\n\0".as_ptr()) as *const u8), ((b"spcom_device_release\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return (0 as i32);
    }
    if ((pid) == ((0 as u32))) {
        {
            { {
}
_printk(((b"\x013spcom:%s: unknown PID\n\0".as_ptr()) as *const u8), ((b"spcom_device_release\0".as_ptr()) as *const u8)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: unknown PID\n\0".as_ptr()) as *const u8), ((b"spcom_device_release\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((strcmp(name, ((b"spcom\0".as_ptr()) as *const u8))) == ((0 as i32))) {
        {
            (0 as i32);
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: PID [%d] release control channel\n\0".as_ptr()) as *const u8), ((b"spcom_device_release\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), pid);
        }
        return spom_control_channel_remove_client(pid);
    }
    ch = (((*(filp)).private_data) as *mut spcom_channel);
    if (!(!(ch).is_null())) {
        {
            (0 as i32);
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ch is NULL, file name %s\n\0".as_ptr()) as *const u8), ((b"spcom_device_release\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), file_to_filename(filp));
        }
        return ((19 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(ch)).lock)) as *mut mutex));
    if (!(spcom_is_channel_open(ch))) {
        {
            (0 as i32);
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ch [%s] already closed\n\0".as_ptr()) as *const u8), ((b"spcom_device_release\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), name);
        }
        mutex_unlock((((&raw mut (*(ch)).lock)) as *mut mutex));
        return (0 as i32);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((5 as i32)))) { break '__kf_loop_1; }
            if (((*((((&raw mut (*(ch)).pid)) as *mut u32)).wrapping_offset((i) as isize))) == (pid)) {
                {
                    (0 as i32);
                    ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: PID [%x] is releasing ch [%s]\n\0".as_ptr()) as *const u8), ((b"spcom_device_release\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), pid, name);
                }
                (*((((&raw mut (*(ch)).pid)) as *mut u32)).wrapping_offset((i) as isize)) = (0 as u32);
                break '__kf_loop_1;
            }
        }
    }
    if (((((*(ch)).num_clients) as i32)) > ((1 as i32))) {
        if (((*(ch)).active_pid) == (pid)) {
            {
                (0 as i32);
                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: active_pid [%x] is releasing ch [%s] sync lock\n\0".as_ptr()) as *const u8), ((b"spcom_device_release\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(ch)).active_pid, name);
            }
            (*(ch)).active_pid = (0 as u32);
            mutex_unlock((((&raw mut (*(ch)).shared_sync_lock)) as *mut mutex));
        }
        { let __lp = ((&raw mut (*(ch)).num_clients)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
        (*(ch)).is_busy = ((0 as i32)) != 0;
        mutex_unlock((((&raw mut (*(ch)).lock)) as *mut mutex));
        return (0 as i32);
    }
    (*(ch)).is_busy = ((0 as i32)) != 0;
    (*(ch)).num_clients = (0 as u8);
    (*(ch)).active_pid = (0 as u32);
    if !((*(ch)).rpmsg_rx_buf).is_null() {
        {
            (0 as i32);
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ch [%s] discarding unconsumed rx packet actual_rx_size=%zd\n\0".as_ptr()) as *const u8), ((b"spcom_device_release\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), name, (*(ch)).actual_rx_size);
        }
        kfree((((*(ch)).rpmsg_rx_buf) as *const core::ffi::c_void));
        (*(ch)).rpmsg_rx_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    (*(ch)).actual_rx_size = (0 as u64);
    mutex_unlock((((&raw mut (*(ch)).lock)) as *mut mutex));
    (*(filp)).private_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    return ret;
}

// source line 1803
unsafe extern "C" fn spcom_device_write(mut filp: *mut file, mut user_buff: *const u8, mut size: u64, mut f_pos: *mut i64) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ch: *mut spcom_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spcom_channel);
    let mut name: *const u8 = ((file_to_filename(filp)) as *const u8);
    let mut buf_size: i32 = (0 as i32);
    if (((((!(!(user_buff).is_null()))) || ((!(!(f_pos).is_null()))))) || ((!(!(filp).is_null())))) {
        {
            { {
}
_printk(((b"\x013spcom:%s: invalid null parameters\n\0".as_ptr()) as *const u8), ((b"spcom_device_write\0".as_ptr()) as *const u8)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: invalid null parameters\n\0".as_ptr()) as *const u8), ((b"spcom_device_write\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (atomic_read((((((&raw mut (*(spcom_dev)).remove_in_progress)) as *mut atomic_t)) as *const atomic_t))) != 0 {
        {
            { {
}
_printk(((b"\x013spcom:%s: module remove in progress\n\0".as_ptr()) as *const u8), ((b"spcom_device_write\0".as_ptr()) as *const u8)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: module remove in progress\n\0".as_ptr()) as *const u8), ((b"spcom_device_write\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ((((19 as i32)).wrapping_neg()) as i64);
    }
    if (((*(f_pos))) != ((0 as i64))) {
        {
            { {
}
_printk(((b"\x013spcom:%s: offset should be zero, no sparse buffer\n\0".as_ptr()) as *const u8), ((b"spcom_device_write\0".as_ptr()) as *const u8)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: offset should be zero, no sparse buffer\n\0".as_ptr()) as *const u8), ((b"spcom_device_write\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (!(!(name).is_null())) {
        {
            { {
}
_printk(((b"\x013spcom:%s: name is NULL\n\0".as_ptr()) as *const u8), ((b"spcom_device_write\0".as_ptr()) as *const u8)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: name is NULL\n\0".as_ptr()) as *const u8), ((b"spcom_device_write\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if ((strcmp(name, ((b"unknown\0".as_ptr()) as *const u8))) == ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013spcom:%s: name is unknown\n\0".as_ptr()) as *const u8), ((b"spcom_device_write\0".as_ptr()) as *const u8)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: name is unknown\n\0".as_ptr()) as *const u8), ((b"spcom_device_write\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if ((size) > ((4096 as u64))) {
        {
            { {
}
_printk(((b"\x013spcom:%s: size [%d] > max size [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_device_write\0".as_ptr()) as *const u8), ((size) as i32), (((4096 as u64)) as i32)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: size [%d] > max size [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_device_write\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((size) as i32), (((4096 as u64)) as i32));
        }
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    ch = (((*(filp)).private_data) as *mut spcom_channel);
    if (!(!(ch).is_null())) {
        if ((strcmp(name, ((b"spcom\0".as_ptr()) as *const u8))) != ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013spcom:%s: NULL ch, command not allowed\n\0".as_ptr()) as *const u8), ((b"spcom_device_write\0".as_ptr()) as *const u8)) };
                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: NULL ch, command not allowed\n\0".as_ptr()) as *const u8), ((b"spcom_device_write\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
            }
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
    }
    buf_size = ((size) as i32);
    buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(size, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(size, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if ((buf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        return ((((12 as i32)).wrapping_neg()) as i64);
    }
    ret = ((copy_from_user(((buf) as *mut core::ffi::c_void), ((user_buff) as *const core::ffi::c_void), size)) as i32);
    if (ret) != 0 {
        {
            { {
}
_printk(((b"\x013spcom:%s: Unable to copy from user (err %d)\n\0".as_ptr()) as *const u8), ((b"spcom_device_write\0".as_ptr()) as *const u8), ret) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: Unable to copy from user (err %d)\n\0".as_ptr()) as *const u8), ((b"spcom_device_write\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
        }
        kfree(((buf) as *const core::ffi::c_void));
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    ret = spcom_handle_write(ch, ((buf) as *mut core::ffi::c_void), buf_size);
    if (ret) != 0 {
        {
            { {
}
_printk(((b"\x013spcom:%s: handle command error [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_device_write\0".as_ptr()) as *const u8), ret) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: handle command error [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_device_write\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
        }
        kfree(((buf) as *const core::ffi::c_void));
        if ((!(ch).is_null()) && ((((*(ch)).active_pid) == ((((*(get_current())).tgid) as u32))))) {
            (*(ch)).active_pid = (0 as u32);
            mutex_unlock((((&raw mut (*(ch)).shared_sync_lock)) as *mut mutex));
        }
        return ((ret) as i64);
    }
    kfree(((buf) as *const core::ffi::c_void));
    return ((size) as i64);
}

// source line 1887
unsafe extern "C" fn spcom_device_read(mut filp: *mut file, mut user_buff: *mut u8, mut size: u64, mut f_pos: *mut i64) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut actual_size: i32 = 0 as i32;
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ch: *mut spcom_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spcom_channel);
    let mut name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut buf_size: u32 = 0 as u32;
    let mut cur_pid: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit_err: {
        ret = (0 as i32);
        actual_size = (0 as i32);
        name = ((file_to_filename(filp)) as *const u8);
        buf_size = (0 as u32);
        cur_pid = (((*(get_current())).tgid) as u32);
        {
            (0 as i32);
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: read file [%s], size = %d bytes\n\0".as_ptr()) as *const u8), ((b"spcom_device_read\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), name, ((size) as i32));
        }
        if (atomic_read((((((&raw mut (*(spcom_dev)).remove_in_progress)) as *mut atomic_t)) as *const atomic_t))) != 0 {
            {
                { {
}
_printk(((b"\x013spcom:%s: module remove in progress\n\0".as_ptr()) as *const u8), ((b"spcom_device_read\0".as_ptr()) as *const u8)) };
                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: module remove in progress\n\0".as_ptr()) as *const u8), ((b"spcom_device_read\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
            }
            return ((((19 as i32)).wrapping_neg()) as i64);
        }
        if ((strcmp(name, ((b"unknown\0".as_ptr()) as *const u8))) == ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013spcom:%s: name is unknown\n\0".as_ptr()) as *const u8), ((b"spcom_device_read\0".as_ptr()) as *const u8)) };
                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: name is unknown\n\0".as_ptr()) as *const u8), ((b"spcom_device_read\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
            }
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        if (((((((!(!(user_buff).is_null()))) || ((!(!(f_pos).is_null()))))) || (((size) == ((0 as u64)))))) || (((size) > ((4096 as u64))))) {
            {
                { {
}
_printk(((b"\x013spcom:%s: invalid parameters\n\0".as_ptr()) as *const u8), ((b"spcom_device_read\0".as_ptr()) as *const u8)) };
                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: invalid parameters\n\0".as_ptr()) as *const u8), ((b"spcom_device_read\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
            }
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        buf_size = ((size) as u32);
        ch = (((*(filp)).private_data) as *mut spcom_channel);
        if ((ch) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut spcom_channel))) {
            {
                { {
}
_printk(((b"\x013spcom:%s: invalid ch pointer, file [%s]\n\0".as_ptr()) as *const u8), ((b"spcom_device_read\0".as_ptr()) as *const u8), name) };
                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: invalid ch pointer, file [%s]\n\0".as_ptr()) as *const u8), ((b"spcom_device_read\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), name);
            }
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        if (!(spcom_is_channel_open(ch))) {
            {
                { {
}
_printk(((b"\x013spcom:%s: ch is not open, file [%s]\n\0".as_ptr()) as *const u8), ((b"spcom_device_read\0".as_ptr()) as *const u8), name) };
                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ch is not open, file [%s]\n\0".as_ptr()) as *const u8), ((b"spcom_device_read\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), name);
            }
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(size, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(size, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if ((buf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_exit_err;
        }
        ret = spcom_handle_read(ch, ((buf) as *mut core::ffi::c_void), buf_size);
        if ((ret) < ((0 as i32))) {
            if ((ret) != (((512 as i32)).wrapping_neg())) {
                { {
}
_printk(((b"\x013spcom:%s: read error [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_device_read\0".as_ptr()) as *const u8), ret) };
                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: read error [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_device_read\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_exit_err;
        }
        actual_size = ret;
        if ((((actual_size) == ((0 as i32)))) || (((((actual_size) as u64)) > (size)))) {
            {
                { {
}
_printk(((b"\x013spcom:%s: invalid actual_size [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_device_read\0".as_ptr()) as *const u8), actual_size) };
                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: invalid actual_size [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_device_read\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), actual_size);
            }
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_exit_err;
        }
        ret = ((copy_to_user(((user_buff) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), ((actual_size) as u64))) as i32);
        if (ret) != 0 {
            {
                { {
}
_printk(((b"\x013spcom:%s: Unable to copy to user, err = %d\n\0".as_ptr()) as *const u8), ((b"spcom_device_read\0".as_ptr()) as *const u8), ret) };
                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: Unable to copy to user, err = %d\n\0".as_ptr()) as *const u8), ((b"spcom_device_read\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_exit_err;
        }
        kfree(((buf) as *const core::ffi::c_void));
        if (((*(ch)).active_pid) == (cur_pid)) {
            (*(ch)).active_pid = (0 as u32);
            mutex_unlock((((&raw mut (*(ch)).shared_sync_lock)) as *mut mutex));
        }
        return ((actual_size) as i64);
    } // label: exit_err
    kfree(((buf) as *const core::ffi::c_void));
    if (((*(ch)).active_pid) == (cur_pid)) {
        (*(ch)).active_pid = (0 as u32);
        mutex_unlock((((&raw mut (*(ch)).shared_sync_lock)) as *mut mutex));
    }
    return ((ret) as i64);
    0 as i64
}

// source line 1971
#[inline(always)]
unsafe extern "C" fn handle_poll(mut file: *mut file, mut op: *mut spcom_poll_param, mut user_retval: *mut i32) -> i32 {
    let mut ch: *mut spcom_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spcom_channel);
    let mut name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut ready: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut __pu_err: i32 = 0 as i32;
    let mut __p: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut __rpu_ptr: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut __rpu_val: i32 = 0 as i32;
    let mut __pu_val: i32 = 0 as i32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                ch = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spcom_channel);
                name = ((file_to_filename(file)) as *const u8);
                ready = (0 as i32);
                ret = (0 as i32);
                match ((core::ptr::read_unaligned(((&raw mut (*(op)).cmd_id)) as *const u32)) as i128) {
                    0 => '__kf_sw_1: {
                        if core::ptr::read_unaligned(((&raw mut (*(op)).wait)) as *const bool) {
                            reinit_completion((((&raw mut (*(spcom_dev)).rpmsg_state_change)) as *mut completion));
                            ready = wait_for_completion_interruptible((((&raw mut (*(spcom_dev)).rpmsg_state_change)) as *mut completion));
                            {
                                (0 as i32);
                                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ch [%s] link state change signaled\n\0".as_ptr()) as *const u8), ((b"handle_poll\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), name);
                            }
                        }
                        core::ptr::write_unaligned(((&raw mut (*(op)).retval)) as *mut i32, ((((atomic_read((((((&raw mut (*(spcom_dev)).rpmsg_dev_count)) as *mut atomic_t)) as *const atomic_t))) > ((0 as i32)))) as i32));
                        break '__kf_sw_1;
                    },
                    1 => '__kf_sw_1: {
                        if ((strcmp(name, ((b"spcom\0".as_ptr()) as *const u8))) == ((0 as i32))) {
                            {
                                { {
}
_printk(((b"\x013spcom:%s: invalid control device: %s\n\0".as_ptr()) as *const u8), ((b"handle_poll\0".as_ptr()) as *const u8), name) };
                                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: invalid control device: %s\n\0".as_ptr()) as *const u8), ((b"handle_poll\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), name);
                            }
                            return ((22 as i32)).wrapping_neg();
                        }
                        ch = (((*(file)).private_data) as *mut spcom_channel);
                        if (!(!(ch).is_null())) {
                            {
                                { {
}
_printk(((b"\x013spcom:%s: invalid ch pointer, file [%s]\n\0".as_ptr()) as *const u8), ((b"handle_poll\0".as_ptr()) as *const u8), name) };
                                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: invalid ch pointer, file [%s]\n\0".as_ptr()) as *const u8), ((b"handle_poll\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), name);
                            }
                            ret = ((22 as i32)).wrapping_neg();
                            break '__kf_sw_1;
                        }
                        if core::ptr::read_unaligned(((&raw mut (*(op)).wait)) as *const bool) {
                            reinit_completion((((&raw mut (*(ch)).connect)) as *mut completion));
                            ready = wait_for_completion_interruptible((((&raw mut (*(ch)).connect)) as *mut completion));
                            {
                                (0 as i32);
                                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ch [%s] connect signaled\n\0".as_ptr()) as *const u8), ((b"handle_poll\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), name);
                            }
                        }
                        mutex_lock((((&raw mut (*(ch)).lock)) as *mut mutex));
                        core::ptr::write_unaligned(((&raw mut (*(op)).retval)) as *mut i32, (((((*(ch)).rpdev) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut rpmsg_device)))) as i32));
                        mutex_unlock((((&raw mut (*(ch)).lock)) as *mut mutex));
                        break '__kf_sw_1;
                    },
                    _ => '__kf_sw_1: {
                        {
                            { {
}
_printk(((b"\x013spcom:%s: ch [%s] unsupported ioctl:%u\n\0".as_ptr()) as *const u8), ((b"handle_poll\0".as_ptr()) as *const u8), name, core::ptr::read_unaligned(((&raw mut (*(op)).cmd_id)) as *const u32)) };
                            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ch [%s] unsupported ioctl:%u\n\0".as_ptr()) as *const u8), ((b"handle_poll\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), name, core::ptr::read_unaligned(((&raw mut (*(op)).cmd_id)) as *const u32));
                        }
                        ret = ((22 as i32)).wrapping_neg();
                    },
                }
                if ((ready) < ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016spcom:%s: interrupted wait retval=%d\n\0".as_ptr()) as *const u8), ((b"handle_poll\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(op)).retval)) as *const i32)) };
                        ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: interrupted wait retval=%d\n\0".as_ptr()) as *const u8), ((b"handle_poll\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), core::ptr::read_unaligned(((&raw mut (*(op)).retval)) as *const i32));
                    }
                    ret = ((4 as i32)).wrapping_neg();
                }
                if (!((ret) != 0)) {
                    ret = { let mut __pu_err: i32 = 0 as i32;
let mut __p: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
let mut __rpu_ptr: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
let mut __rpu_val: i32 = 0 as i32;
let mut __pu_val: i32 = 0 as i32;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__pu_err = (0 as i32);
{
}
__p = user_retval;
might_fault();
if (!((access_ok(((__p) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p = ((__uaccess_mask_ptr(((__p) as *const core::ffi::c_void))) as *mut i32);
{
}
__rpu_ptr = __p;
__rpu_val = core::ptr::read_unaligned(((&raw mut (*(op)).retval)) as *const i32);
(0 as i32);
uaccess_ttbr0_enable();
{
    __pu_val = __rpu_val;
    {
        match __kabi_asm_goto_spcom_spcom_1(__pu_val, ((__rpu_ptr) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
}
uaccess_ttbr0_disable();
__kforge_lbl_1 = 2; continue '__kforge_sm_1;
__kforge_lbl_1 = 1; continue '__kforge_sm_1;
}
1 => {
uaccess_ttbr0_disable();
__kforge_lbl_1 = 4; continue '__kforge_sm_1;
__kforge_lbl_1 = 2; continue '__kforge_sm_1;
}
2 => {
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
__kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
3 => {
__kforge_lbl_1 = 4; continue '__kforge_sm_1;
}
4 => {
__pu_err = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__pu_err };
                    if (ret) != 0 {
                        {
                            { {
}
_printk(((b"\x013spcom:%s: Unable to copy link state to user [%d]\n\0".as_ptr()) as *const u8), ((b"handle_poll\0".as_ptr()) as *const u8), ret) };
                            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: Unable to copy link state to user [%d]\n\0".as_ptr()) as *const u8), ((b"handle_poll\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                        }
                        ret = ((14 as i32)).wrapping_neg();
                    }
                }
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 2049
unsafe extern "C" fn spcom_register_channel(mut ch: *mut spcom_channel) -> i32 {
    let mut ch_name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut pid: u32 = (((*(get_current())).tgid) as u32);
    let mut i: u32 = (0 as u32);
    ch_name = (((((&raw mut (*(ch)).name)) as *mut u8)) as *const u8);
    mutex_lock((((&raw mut (*(ch)).lock)) as *mut mutex));
    {
        (0 as i32);
        ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: the pid name [%s] of pid [%d] try to open [%s] channel\n\0".as_ptr()) as *const u8), ((b"spcom_register_channel\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(get_current())).comm)) as *mut u8), pid, ch_name);
    }
    if (!(spcom_is_channel_open(ch))) {
        { {
}
_printk(((b"\x013spcom:%s: channel [%s] is not open\n\0".as_ptr()) as *const u8), ((b"spcom_register_channel\0".as_ptr()) as *const u8), ch_name) };
        ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: channel [%s] is not open\n\0".as_ptr()) as *const u8), ((b"spcom_register_channel\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ch_name);
    }
    if (*(ch)).is_busy {
        {
            { {
}
_printk(((b"\x013spcom:%s: channel [%s] is occupied by max num of clients [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_register_channel\0".as_ptr()) as *const u8), ch_name, (((*(ch)).num_clients) as i32)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: channel [%s] is occupied by max num of clients [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_register_channel\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ch_name, (((*(ch)).num_clients) as i32));
        }
        mutex_unlock((((&raw mut (*(ch)).lock)) as *mut mutex));
        return ((16 as i32)).wrapping_neg();
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((i) < ((*(ch)).max_clients))) { break '__kf_loop_1; }
            if (((*((((&raw mut (*(ch)).pid)) as *mut u32)).wrapping_offset((i) as isize))) == (pid)) {
                {
                    { {
}
_printk(((b"\x013spcom:%s: client with pid[%d] is already registered with channel[%s]\n\0".as_ptr()) as *const u8), ((b"spcom_register_channel\0".as_ptr()) as *const u8), pid, ch_name) };
                    ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: client with pid[%d] is already registered with channel[%s]\n\0".as_ptr()) as *const u8), ((b"spcom_register_channel\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), pid, ch_name);
                }
                mutex_unlock((((&raw mut (*(ch)).lock)) as *mut mutex));
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    if (*(ch)).is_sharable {
        {
            i = (0 as u32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
                if !(((i) < ((*(ch)).max_clients))) { break '__kf_loop_2; }
                if (((*((((&raw mut (*(ch)).pid)) as *mut u32)).wrapping_offset((i) as isize))) == ((0 as u32))) {
                    break '__kf_loop_2;
                }
            }
        }
    } else {
        i = (0 as u32);
    }
    (*((((&raw mut (*(ch)).pid)) as *mut u32)).wrapping_offset((i) as isize)) = pid;
    { let __lp = ((&raw mut (*(ch)).num_clients)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    (*(ch)).is_busy = ((if (((((*(ch)).num_clients) as u32)) == ((*(ch)).max_clients)) { (1 as i32) } else { (0 as i32) })) != 0;
    mutex_unlock((((&raw mut (*(ch)).lock)) as *mut mutex));
    return (0 as i32);
}

// source line 2110
#[inline(always)]
unsafe extern "C" fn is_valid_ch_name(mut ch_name: *const u8) -> bool {
    static maxlen: u32 = (((32 as i32)) as u32);
    return ((((!(ch_name).is_null()) && (((((*(ch_name).wrapping_offset(((0 as i32)) as isize))) as i32)) != 0))) && (((strnlen(ch_name, ((maxlen) as u64))) < (((maxlen) as u64)))));
}

// source line 2126
#[inline(always)]
unsafe extern "C" fn is_control_channel_name(mut ch_name: *const u8) -> bool {
    return (((((is_valid_ch_name(ch_name)) as i32)) != 0) && ((!((strcmp(ch_name, ((b"spcom\0".as_ptr()) as *const u8))) != 0))));
}

// source line 2140
unsafe extern "C" fn spcom_channel_deinit_locked(mut ch: *mut spcom_channel, mut pid: u32) -> i32 {
    let mut ch_name: *const u8 = (((((&raw mut (*(ch)).name)) as *mut u8)) as *const u8);
    let mut found: bool = ((0 as i32)) != 0;
    let mut i: u32 = (0 as u32);
    if (!(spcom_is_channel_open(ch))) {
        {
            (0 as i32);
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ch [%s] already closed\n\0".as_ptr()) as *const u8), ((b"spcom_channel_deinit_locked\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ch_name);
        }
        return (0 as i32);
    }
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((i) < ((*(ch)).max_clients))) { break '__kf_loop_1; }
            if (((*((((&raw mut (*(ch)).pid)) as *mut u32)).wrapping_offset((i) as isize))) == (pid)) {
                found = ((1 as i32)) != 0;
                {
                    (0 as i32);
                    ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: pid [%x] is releasing ch [%s]\n\0".as_ptr()) as *const u8), ((b"spcom_channel_deinit_locked\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), pid, ch_name);
                }
                (*((((&raw mut (*(ch)).pid)) as *mut u32)).wrapping_offset((i) as isize)) = (0 as u32);
                break '__kf_loop_1;
            }
        }
    }
    if (!(found)) {
        {
            (0 as i32);
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: pid [%d] is not a client of ch [%s]\n\0".as_ptr()) as *const u8), ((b"spcom_channel_deinit_locked\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), pid, ch_name);
        }
        return ((14 as i32)).wrapping_neg();
    }
    if (((*(ch)).active_pid) == (pid)) {
        {
            (0 as i32);
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: active_pid [%d] is releasing ch [%s] sync lock\n\0".as_ptr()) as *const u8), ((b"spcom_channel_deinit_locked\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(ch)).active_pid, ch_name);
        }
        (*(ch)).active_pid = (0 as u32);
        mutex_unlock((((&raw mut (*(ch)).shared_sync_lock)) as *mut mutex));
    }
    { let __lp = ((&raw mut (*(ch)).num_clients)) as *mut u8; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    (*(ch)).is_busy = ((0 as i32)) != 0;
    if !((*(ch)).rpmsg_rx_buf).is_null() {
        {
            (0 as i32);
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ch [%s] discarding unconsumed rx packet actual_rx_size=%zd\n\0".as_ptr()) as *const u8), ((b"spcom_channel_deinit_locked\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ch_name, (*(ch)).actual_rx_size);
        }
        kfree((((*(ch)).rpmsg_rx_buf) as *const core::ffi::c_void));
        (*(ch)).rpmsg_rx_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    }
    (*(ch)).actual_rx_size = (0 as u64);
    return (0 as i32);
}

// source line 2201
unsafe extern "C" fn spcom_channel_deinit(mut ch: *mut spcom_channel) -> i32 {
    let mut pid: u32 = (((*(get_current())).tgid) as u32);
    let mut ret: i32 = 0 as i32;
    if (!((pid) != 0)) {
        {
            { {
}
_printk(((b"\x013spcom:%s: unknown PID\n\0".as_ptr()) as *const u8), ((b"spcom_channel_deinit\0".as_ptr()) as *const u8)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: unknown PID\n\0".as_ptr()) as *const u8), ((b"spcom_channel_deinit\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(ch)).lock)) as *mut mutex));
    ret = spcom_channel_deinit_locked(ch, pid);
    mutex_unlock((((&raw mut (*(ch)).lock)) as *mut mutex));
    return ret;
}

// source line 2229
unsafe extern "C" fn spcom_send_message(mut arg: *mut core::ffi::c_void, mut buffer: *mut core::ffi::c_void, mut is_modified: bool) -> i32 {
    let mut ch: *mut spcom_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spcom_channel);
    let mut hdr: *mut spcom_msg_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spcom_msg_hdr);
    let mut usr_msg: *mut spcom_ioctl_message = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spcom_ioctl_message);
    let mut usr_mod_msg: *mut spcom_ioctl_modified_message = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spcom_ioctl_modified_message);
    let mut ch_name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut msg_buf: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut tx_buf: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut tx_buf_size: i32 = 0 as i32;
    let mut msg_buf_sz: u32 = 0 as u32;
    let mut dma_info_array_sz: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut time_msec: i32 = 0 as i32;
    let mut timeout_msec: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_send_message_err: {
        ch = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spcom_channel);
        hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spcom_msg_hdr);
        usr_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spcom_ioctl_message);
        usr_mod_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spcom_ioctl_modified_message);
        ch_name = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
        msg_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        tx_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        tx_buf_size = (0 as i32);
        msg_buf_sz = (0 as u32);
        dma_info_array_sz = (0 as u32);
        ret = (0 as i32);
        time_msec = (0 as i32);
        timeout_msec = (0 as i32);
        i = (0 as i32);
        if is_modified {
            usr_mod_msg = ((arg) as *mut spcom_ioctl_modified_message);
            msg_buf = buffer;
            msg_buf_sz = core::ptr::read_unaligned(((&raw mut (*(usr_mod_msg)).buffer_size)) as *const u32);
            timeout_msec = ((core::ptr::read_unaligned(((&raw mut (*(usr_mod_msg)).timeout_msec)) as *const u32)) as i32);
            ch_name = (((((&raw mut (*(usr_mod_msg)).ch_name)) as *mut u8)) as *const u8);
        } else {
            usr_msg = ((arg) as *mut spcom_ioctl_message);
            msg_buf = buffer;
            msg_buf_sz = core::ptr::read_unaligned(((&raw mut (*(usr_msg)).buffer_size)) as *const u32);
            timeout_msec = ((core::ptr::read_unaligned(((&raw mut (*(usr_msg)).timeout_msec)) as *const u32)) as i32);
            ch_name = (((((&raw mut (*(usr_msg)).ch_name)) as *mut u8)) as *const u8);
        }
        if (!(is_valid_ch_name(ch_name))) {
            {
                { {
}
_printk(((b"\x013spcom:%s: invalid channel name\n\0".as_ptr()) as *const u8), ((b"spcom_send_message\0".as_ptr()) as *const u8)) };
                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: invalid channel name\n\0".as_ptr()) as *const u8), ((b"spcom_send_message\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
            }
            return ((22 as i32)).wrapping_neg();
        }
        if ((msg_buf_sz) > ((((268 as i32)) as u32))) {
            {
                { {
}
_printk(((b"\x013spcom:%s: ch [%s] message size is too big [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_send_message\0".as_ptr()) as *const u8), ch_name, msg_buf_sz) };
                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ch [%s] message size is too big [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_send_message\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ch_name, msg_buf_sz);
            }
            return ((22 as i32)).wrapping_neg();
        }
        if is_control_channel_name(ch_name) {
            {
                { {
}
_printk(((b"\x013spcom:%s: cannot send message on control channel\n\0".as_ptr()) as *const u8), ((b"spcom_send_message\0".as_ptr()) as *const u8)) };
                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: cannot send message on control channel\n\0".as_ptr()) as *const u8), ((b"spcom_send_message\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
            }
            return ((14 as i32)).wrapping_neg();
        }
        ch = spcom_find_channel_by_name(ch_name);
        if (!(!(ch).is_null())) {
            return ((19 as i32)).wrapping_neg();
        }
        if (!(spcom_is_channel_connected(ch))) {
            {
                { {
}
_printk(((b"\x013spcom:%s: ch [%s] remote side not connected\n\0".as_ptr()) as *const u8), ((b"spcom_send_message\0".as_ptr()) as *const u8), ch_name) };
                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ch [%s] remote side not connected\n\0".as_ptr()) as *const u8), ((b"spcom_send_message\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ch_name);
            }
            return ((107 as i32)).wrapping_neg();
        }
        {
            (0 as i32);
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: sending message with size [%d], ch [%s]\n\0".as_ptr()) as *const u8), ((b"spcom_send_message\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), msg_buf_sz, ch_name);
        }
        tx_buf_size = (((((8u64)).wrapping_add(((msg_buf_sz) as u64)))) as i32);
        tx_buf = { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((tx_buf_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((tx_buf_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } };
        if (!(!(tx_buf).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        hdr = ((tx_buf) as *mut spcom_msg_hdr);
        if (*(ch)).is_sharable {
            mutex_lock((((&raw mut (*(ch)).shared_sync_lock)) as *mut mutex));
        }
        mutex_lock((((&raw mut (*(ch)).lock)) as *mut mutex));
        if (*(ch)).comm_role_undefined {
            {
                (0 as i32);
                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: client ch [%s] sending it's first message\n\0".as_ptr()) as *const u8), ((b"spcom_send_message\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ch_name);
            }
            (*(ch)).comm_role_undefined = ((0 as i32)) != 0;
            (*(ch)).is_server = ((0 as i32)) != 0;
        }
        if (*(ch)).is_sharable {
            if (*(ch)).is_server {
                mutex_unlock((((&raw mut (*(ch)).shared_sync_lock)) as *mut mutex));
                {
                    { {
}
_printk(((b"\x013spcom:%s: server spcom channel cannot be shared\n\0".as_ptr()) as *const u8), ((b"spcom_send_message\0".as_ptr()) as *const u8)) };
                    ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: server spcom channel cannot be shared\n\0".as_ptr()) as *const u8), ((b"spcom_send_message\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
                }
                break '__lbl_send_message_err;
            }
            (*(ch)).active_pid = (((*(get_current())).tgid) as u32);
        }
        if (!((*(ch)).is_server)) {
            { let __lp = ((&raw mut (*(ch)).txn_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            (*(ch)).response_timeout_msec = ((timeout_msec) as u32);
        }
        core::ptr::write_unaligned(((&raw mut (*(hdr)).txn_id)) as *mut u32, (*(ch)).txn_id);
        memcpy((((((&raw mut (*(hdr)).buf)) as *mut u8)) as *mut core::ffi::c_void), ((msg_buf) as *const core::ffi::c_void), ((msg_buf_sz) as u64));
        if is_modified {
            dma_info_array_sz = (((4 as u64)) as u32);
            if ((dma_info_array_sz) != ((((4 as i32)) as u32))) {
                {
                    { {
}
_printk(((b"\x013spcom:%s: invalid info array size [%d], ch[%s]\n\0".as_ptr()) as *const u8), ((b"spcom_send_message\0".as_ptr()) as *const u8), dma_info_array_sz, ch_name) };
                    ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: invalid info array size [%d], ch[%s]\n\0".as_ptr()) as *const u8), ((b"spcom_send_message\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), dma_info_array_sz, ch_name);
                }
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_send_message_err;
            }
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
                    if !(((((i) as u32)) < (dma_info_array_sz))) { break '__kf_loop_1; }
                    if ((core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (*(usr_mod_msg)).info)) as *mut spcom_dma_buf_info)).wrapping_offset((i) as isize))).fd)) as *const i32)) >= ((0 as i32))) {
                        ret = modify_dma_buf_addr(ch, (((((&raw mut (*(hdr)).buf)) as *mut u8)) as *mut core::ffi::c_void), msg_buf_sz, (((((((&raw mut (*(usr_mod_msg)).info)) as *mut spcom_dma_buf_info)).wrapping_offset((i) as isize))) as *mut spcom_dma_buf_info));
                        if (ret) != 0 {
                            ret = ((14 as i32)).wrapping_neg();
                            break '__lbl_send_message_err;
                        }
                    }
                }
            }
        }
        '__kf_loop_2: loop {
            '__kf_dw_2: {
                if (*(ch)).rpmsg_abort {
                    {
                        { {
}
_printk(((b"\x013spcom:%s: ch [%s] aborted\n\0".as_ptr()) as *const u8), ((b"spcom_send_message\0".as_ptr()) as *const u8), ch_name) };
                        ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ch [%s] aborted\n\0".as_ptr()) as *const u8), ((b"spcom_send_message\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ch_name);
                    }
                    ret = ((125 as i32)).wrapping_neg();
                    break '__kf_loop_2;
                }
                ret = rpmsg_trysend((*((*(ch)).rpdev)).ept, ((tx_buf) as *const core::ffi::c_void), tx_buf_size);
                if ((ret) == ((0 as i32))) {
                    {
                        (0 as i32);
                        ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ch[%s]: successfully sent txn_id=%d\n\0".as_ptr()) as *const u8), ((b"spcom_send_message\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ch_name, (*(ch)).txn_id);
                    }
                    break '__kf_loop_2;
                }
                { let __old = time_msec; let __nv = __old.wrapping_add((100 as i32)); time_msec = __nv; __nv };
                mutex_unlock((((&raw mut (*(ch)).lock)) as *mut mutex));
                msleep((((100 as i32)) as u32));
                mutex_lock((((&raw mut (*(ch)).lock)) as *mut mutex));
            }
            if !(((((((ret) == (((16 as i32)).wrapping_neg()))) || (((ret) == (((11 as i32)).wrapping_neg()))))) && (((time_msec) < (timeout_msec))))) { break '__kf_loop_2; }
        }
        if (ret) != 0 {
            { {
}
_printk(((b"\x013spcom:%s: Tx failed: ch [%s], err [%d], timeout [%d]ms\n\0".as_ptr()) as *const u8), ((b"spcom_send_message\0".as_ptr()) as *const u8), ch_name, ret, timeout_msec) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: Tx failed: ch [%s], err [%d], timeout [%d]ms\n\0".as_ptr()) as *const u8), ((b"spcom_send_message\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ch_name, ret, timeout_msec);
        }
        ret = ((msg_buf_sz) as i32);
    } // label: send_message_err
    if ((((((ret) < ((0 as i32)))) && (((((*(ch)).is_sharable) as i32)) != 0))) && ((((*(ch)).active_pid) == ((((*(get_current())).tgid) as u32))))) {
        (*(ch)).active_pid = (0 as u32);
        mutex_unlock((((&raw mut (*(ch)).shared_sync_lock)) as *mut mutex));
    }
    if (*(ch)).is_server {
        __pm_relax((*(spcom_dev)).ws);
        {
            (0 as i32);
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ch[%s]:pm_relax() called for server, after tx\n\0".as_ptr()) as *const u8), ((b"spcom_send_message\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(ch)).name)) as *mut u8));
        }
    }
    mutex_unlock((((&raw mut (*(ch)).lock)) as *mut mutex));
    memset(tx_buf, (0 as i32), ((tx_buf_size) as u64));
    kfree(((tx_buf) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 2419
#[inline(always)]
unsafe extern "C" fn is_control_channel(mut file: *mut file) -> bool {
    return ((if (!((strcmp(((file_to_filename(file)) as *const u8), ((b"spcom\0".as_ptr()) as *const u8))) != 0)) { (1 as i32) } else { (0 as i32) })) != 0;
}

// source line 2431
unsafe extern "C" fn spcom_ioctl_handle_restart_spu_command() -> i32 {
    let mut ret: i32 = (0 as i32);
    {
        (0 as i32);
        ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: SPSS restart command\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_restart_spu_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
    }
    (*(spcom_dev)).spss_rproc = rproc_get_by_phandle(__be32_to_cpup((((*((*(spcom_dev)).rproc_prop)).value) as *const u32)));
    if (!(!((*(spcom_dev)).spss_rproc).is_null())) {
        { {
}
_printk(((b"\x013spcom:%s: rproc device not found\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_restart_spu_command\0".as_ptr()) as *const u8)) };
        return ((19 as i32)).wrapping_neg();
    }
    ret = rproc_boot((*(spcom_dev)).spss_rproc);
    if ((ret) == (((110 as i32)).wrapping_neg())) {
        {
            { {
}
_printk(((b"\x013spcom:%s: FW loading process timeout\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_restart_spu_command\0".as_ptr()) as *const u8)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: FW loading process timeout\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_restart_spu_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
    } else {
        if (ret) != 0 {
            (*(spcom_dev)).rmb_error = ((ret) as u32);
            {
                { {
}
_printk(((b"\x013spcom:%s: spss crashed during device bootup rmb_error[0x%x]\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_restart_spu_command\0".as_ptr()) as *const u8), (*(spcom_dev)).rmb_error) };
                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: spss crashed during device bootup rmb_error[0x%x]\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_restart_spu_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (*(spcom_dev)).rmb_error);
            }
            ret = ((19 as i32)).wrapping_neg();
        } else {
            {
                { {
}
_printk(((b"\x016spcom:%s: FW loading process is complete\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_restart_spu_command\0".as_ptr()) as *const u8)) };
                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: FW loading process is complete\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_restart_spu_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
            }
        }
    }
    return ret;
}

// source line 2474
unsafe extern "C" fn spcom_create_channel(mut ch_name: *const u8, mut is_sharable: bool) -> i32 {
    let mut ch: *mut spcom_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spcom_channel);
    let mut free_ch: *mut spcom_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spcom_channel);
    let mut ret: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    if (atomic_read((((((&raw mut (*(spcom_dev)).remove_in_progress)) as *mut atomic_t)) as *const atomic_t))) != 0 {
        {
            { {
}
_printk(((b"\x013spcom:%s: module remove in progress\n\0".as_ptr()) as *const u8), ((b"spcom_create_channel\0".as_ptr()) as *const u8)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: module remove in progress\n\0".as_ptr()) as *const u8), ((b"spcom_create_channel\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        ret = ((19 as i32)).wrapping_neg();
    }
    if (!(is_valid_ch_name(ch_name))) {
        {
            { {
}
_printk(((b"\x013spcom:%s: invalid channel name\n\0".as_ptr()) as *const u8), ((b"spcom_create_channel\0".as_ptr()) as *const u8)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: invalid channel name\n\0".as_ptr()) as *const u8), ((b"spcom_create_channel\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ((22 as i32)).wrapping_neg();
    }
    if is_control_channel_name(ch_name) {
        {
            { {
}
_printk(((b"\x013spcom:%s: cannot create control channel\n\0".as_ptr()) as *const u8), ((b"spcom_create_channel\0".as_ptr()) as *const u8)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: cannot create control channel\n\0".as_ptr()) as *const u8), ((b"spcom_create_channel\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: create spcom channel, name[%s], is sharable[%d]\n\0".as_ptr()) as *const u8), ((b"spcom_create_channel\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ch_name, ((is_sharable) as i32));
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __nv }; }
            if !(((i) < ((32 as i32)))) { break '__kf_loop_1; }
            ch = (((((((&raw mut (*(spcom_dev)).channels)) as *mut spcom_channel)).wrapping_offset((i) as isize))) as *mut spcom_channel);
            if (!((strcmp((((((&raw mut (*(ch)).name)) as *mut u8)) as *const u8), ch_name)) != 0)) {
                break '__kf_loop_1;
            }
            if (((!(!(free_ch).is_null()))) && ((((((*((((&raw mut (*(ch)).name)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((0 as i32))))) {
                free_ch = ch;
            }
        }
    }
    if ((i) == ((32 as i32))) {
        if (!(!(free_ch).is_null())) {
            {
                { {
}
_printk(((b"\x013spcom:%s: no free channel\n\0".as_ptr()) as *const u8), ((b"spcom_create_channel\0".as_ptr()) as *const u8)) };
                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: no free channel\n\0".as_ptr()) as *const u8), ((b"spcom_create_channel\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
            }
            return ((19 as i32)).wrapping_neg();
        }
        ret = spcom_init_channel(free_ch, is_sharable, ch_name);
        if (ret) != 0 {
            ret = ((19 as i32)).wrapping_neg();
        }
    } else {
        if is_sharable {
            if ((*((((&raw mut (*(spcom_dev)).channels)) as *mut spcom_channel)).wrapping_offset((i) as isize))).is_sharable {
                {
                    { {
}
_printk(((b"\x013spcom:%s: already created channel as sharable\n\0".as_ptr()) as *const u8), ((b"spcom_create_channel\0".as_ptr()) as *const u8)) };
                    ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: already created channel as sharable\n\0".as_ptr()) as *const u8), ((b"spcom_create_channel\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
                }
                return (0 as i32);
            }
            {
                { {
}
_printk(((b"\x013spcom:%s: channel already exist, cannot create sharable channel\n\0".as_ptr()) as *const u8), ((b"spcom_create_channel\0".as_ptr()) as *const u8)) };
                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: channel already exist, cannot create sharable channel\n\0".as_ptr()) as *const u8), ((b"spcom_create_channel\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
            }
            ret = ((22 as i32)).wrapping_neg();
        }
    }
    if (ret) != 0 {
        { {
}
_printk(((b"\x013spcom:%s: create channel [%s] failed, ret[%d]\n\0".as_ptr()) as *const u8), ((b"spcom_create_channel\0".as_ptr()) as *const u8), ch_name, ret) };
        ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: create channel [%s] failed, ret[%d]\n\0".as_ptr()) as *const u8), ((b"spcom_create_channel\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ch_name, ret);
    } else {
        (0 as i32);
        ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: create channel [%s] is done\n\0".as_ptr()) as *const u8), ((b"spcom_create_channel\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ch_name);
    }
    return ret;
}

// source line 2555
#[inline(always)]
unsafe extern "C" fn spcom_ioctl_handle_create_shared_ch_command(mut arg: *mut spcom_ioctl_ch) -> i32 {
    let mut ret: i32 = (0 as i32);
    mutex_lock((((&raw mut (*(spcom_dev)).ch_list_lock)) as *mut mutex));
    ret = spcom_create_channel((((((&raw mut (*(arg)).ch_name)) as *mut u8)) as *const u8), ((1 as i32)) != 0);
    mutex_unlock((((&raw mut (*(spcom_dev)).ch_list_lock)) as *mut mutex));
    return ret;
}

// source line 2583
unsafe extern "C" fn spcom_ioctl_handle_channel_register_command(mut arg: *mut spcom_ioctl_ch) -> i32 {
    let mut ch: *mut spcom_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spcom_channel);
    let mut ch_name: *const u8 = (((((&raw mut (*(arg)).ch_name)) as *mut u8)) as *const u8);
    let mut ret: i32 = (0 as i32);
    if (!(((((*(get_current())).tgid) as u32)) != 0)) {
        {
            { {
}
_printk(((b"\x013spcom:%s: unknown PID\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_channel_register_command\0".as_ptr()) as *const u8)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: unknown PID\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_channel_register_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(spcom_dev)).ch_list_lock)) as *mut mutex));
    ret = spcom_create_channel(ch_name, ((0 as i32)) != 0);
    if (ret) != 0 {
        mutex_unlock((((&raw mut (*(spcom_dev)).ch_list_lock)) as *mut mutex));
        return ret;
    }
    ch = spcom_find_channel_by_name(ch_name);
    if (!(!(ch).is_null())) {
        mutex_unlock((((&raw mut (*(spcom_dev)).ch_list_lock)) as *mut mutex));
        return ((19 as i32)).wrapping_neg();
    }
    if (!(spcom_is_channel_open(ch))) {
        reinit_completion((((&raw mut (*(ch)).connect)) as *mut completion));
        ret = spcom_register_rpmsg_drv(ch);
        if ((ret) < ((0 as i32))) {
            mutex_unlock((((&raw mut (*(spcom_dev)).ch_list_lock)) as *mut mutex));
            {
                { {
}
_printk(((b"\x013spcom:%s: register rpmsg driver failed %d\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_channel_register_command\0".as_ptr()) as *const u8), ret) };
                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: register rpmsg driver failed %d\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_channel_register_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            return ret;
        }
    }
    ret = spcom_register_channel(ch);
    mutex_unlock((((&raw mut (*(spcom_dev)).ch_list_lock)) as *mut mutex));
    return ret;
}

// source line 2639
unsafe extern "C" fn spcom_ioctl_handle_channel_unregister_command(mut arg: *mut spcom_ioctl_ch) -> i32 {
    let mut ch: *mut spcom_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spcom_channel);
    let mut ch_name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut ret: i32 = (0 as i32);
    if (!(((((*(get_current())).tgid) as u32)) != 0)) {
        {
            { {
}
_printk(((b"\x013spcom:%s: unknown PID\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_channel_unregister_command\0".as_ptr()) as *const u8)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: unknown PID\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_channel_unregister_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: unregister channel cmd arg: ch_name[%s]\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_channel_unregister_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(arg)).ch_name)) as *mut u8));
    }
    ch_name = (((((&raw mut (*(arg)).ch_name)) as *mut u8)) as *const u8);
    if (!(is_valid_ch_name(ch_name))) {
        {
            { {
}
_printk(((b"\x013spcom:%s: invalid channel name\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_channel_unregister_command\0".as_ptr()) as *const u8)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: invalid channel name\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_channel_unregister_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ((22 as i32)).wrapping_neg();
    }
    if is_control_channel_name(ch_name) {
        {
            { {
}
_printk(((b"\x013spcom:%s: cannot unregister control channel\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_channel_unregister_command\0".as_ptr()) as *const u8)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: cannot unregister control channel\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_channel_unregister_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(spcom_dev)).ch_list_lock)) as *mut mutex));
    ch = spcom_find_channel_by_name(ch_name);
    if (!(!(ch).is_null())) {
        {
            { {
}
_printk(((b"\x013spcom:%s: could not find channel[%s]\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_channel_unregister_command\0".as_ptr()) as *const u8), ch_name) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: could not find channel[%s]\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_channel_unregister_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ch_name);
        }
        mutex_unlock((((&raw mut (*(spcom_dev)).ch_list_lock)) as *mut mutex));
        return ((19 as i32)).wrapping_neg();
    }
    ret = spcom_channel_deinit(ch);
    mutex_unlock((((&raw mut (*(spcom_dev)).ch_list_lock)) as *mut mutex));
    {
        (0 as i32);
        ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: spcom unregister ch[%s] is done, ret[%d]\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_channel_unregister_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ch_name, ret);
    }
    return ret;
}

// source line 2693
unsafe extern "C" fn spcom_ioctl_handle_is_channel_connected(mut arg: *mut spcom_ioctl_ch) -> i32 {
    let mut ch_name: *const u8 = (((((&raw mut (*(arg)).ch_name)) as *mut u8)) as *const u8);
    let mut ch: *mut spcom_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spcom_channel);
    let mut ret: i32 = (0 as i32);
    {
        (0 as i32);
        ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: Is channel connected cmd arg: ch_name[%s]\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_is_channel_connected\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(arg)).ch_name)) as *mut u8));
    }
    if (!(is_valid_ch_name(ch_name))) {
        {
            { {
}
_printk(((b"\x013spcom:%s: invalid channel name\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_is_channel_connected\0".as_ptr()) as *const u8)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: invalid channel name\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_is_channel_connected\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ((22 as i32)).wrapping_neg();
    }
    if is_control_channel_name(ch_name) {
        {
            { {
}
_printk(((b"\x013spcom:%s: invalid control device: %s\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_is_channel_connected\0".as_ptr()) as *const u8), ch_name) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: invalid control device: %s\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_is_channel_connected\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ch_name);
        }
        return ((22 as i32)).wrapping_neg();
    }
    ch = spcom_find_channel_by_name(ch_name);
    if (!(!(ch).is_null())) {
        {
            { {
}
_printk(((b"\x013spcom:%s: could not find channel[%s]\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_is_channel_connected\0".as_ptr()) as *const u8), ch_name) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: could not find channel[%s]\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_is_channel_connected\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ch_name);
        }
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(ch)).lock)) as *mut mutex));
    ret = (if (((*(ch)).rpdev) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut rpmsg_device))) { (1 as i32) } else { (0 as i32) });
    mutex_unlock((((&raw mut (*(ch)).lock)) as *mut mutex));
    return ret;
}

// source line 2734
unsafe extern "C" fn spcom_ioctl_handle_lock_dmabuf_command(mut arg: *mut spcom_ioctl_dmabuf_lock) -> i32 {
    let mut ch: *mut spcom_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spcom_channel);
    let mut dma_buf: *mut dma_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
    let mut ch_name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut pid: u32 = (((*(get_current())).tgid) as u32);
    let mut fd: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    {
        (0 as i32);
        ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: Lock dmabuf cmd arg: ch_name[%s], fd[%d], padding[%u], PID[%d]\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_lock_dmabuf_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(arg)).ch_name)) as *mut u8), core::ptr::read_unaligned(((&raw mut (*(arg)).fd)) as *const i32), core::ptr::read_unaligned(((&raw mut (*(arg)).padding)) as *const u32), (((*(get_current())).tgid) as u32));
    }
    ch_name = (((((&raw mut (*(arg)).ch_name)) as *mut u8)) as *const u8);
    if (!(is_valid_ch_name(ch_name))) {
        {
            { {
}
_printk(((b"\x013spcom:%s: invalid channel name\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_lock_dmabuf_command\0".as_ptr()) as *const u8)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: invalid channel name\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_lock_dmabuf_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ((22 as i32)).wrapping_neg();
    }
    fd = core::ptr::read_unaligned(((&raw mut (*(arg)).fd)) as *const i32);
    if (!((pid) != 0)) {
        {
            { {
}
_printk(((b"\x013spcom:%s: unknown PID\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_lock_dmabuf_command\0".as_ptr()) as *const u8)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: unknown PID\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_lock_dmabuf_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((((fd) as u32)) > ((((((2147483647 as u32)) as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013spcom:%s: int overflow [%u]\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_lock_dmabuf_command\0".as_ptr()) as *const u8), fd) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: int overflow [%u]\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_lock_dmabuf_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), fd);
        }
        return ((22 as i32)).wrapping_neg();
    }
    ch = spcom_find_channel_by_name(ch_name);
    if (!(!(ch).is_null())) {
        {
            { {
}
_printk(((b"\x013spcom:%s: could not find channel[%s]\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_lock_dmabuf_command\0".as_ptr()) as *const u8), ch_name) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: could not find channel[%s]\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_lock_dmabuf_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ch_name);
        }
        return ((19 as i32)).wrapping_neg();
    }
    dma_buf = dma_buf_get(fd);
    if IS_ERR_OR_NULL(((dma_buf) as *const core::ffi::c_void)) {
        {
            { {
}
_printk(((b"\x013spcom:%s: fail to get dma buf handle\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_lock_dmabuf_command\0".as_ptr()) as *const u8)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: fail to get dma buf handle\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_lock_dmabuf_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(ch)).lock)) as *mut mutex));
    if (!(spcom_is_channel_open(ch))) {
        {
            { {
}
_printk(((b"\x013spcom:%s: Channel [%s] is closed\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_lock_dmabuf_command\0".as_ptr()) as *const u8), ch_name) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: Channel [%s] is closed\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_lock_dmabuf_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ch_name);
        }
        mutex_unlock((((&raw mut (*(ch)).lock)) as *mut mutex));
        dma_buf_put(dma_buf);
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((36 as u64)))) { break '__kf_loop_1; }
            if ((((*((((&raw mut (*(ch)).dmabuf_array)) as *mut dma_buf_info)).wrapping_offset((i) as isize))).handle) == (dma_buf)) {
                {
                    (0 as i32);
                    ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: fd [%d] shared buf is already locked\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_lock_dmabuf_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), fd);
                }
                mutex_unlock((((&raw mut (*(ch)).lock)) as *mut mutex));
                dma_buf_put(dma_buf);
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    {
        i = (0 as i32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u64)) < ((36 as u64)))) { break '__kf_loop_2; }
            let mut curr_buf: *mut dma_buf_info = (((((((&raw mut (*(ch)).dmabuf_array)) as *mut dma_buf_info)).wrapping_offset((i) as isize))) as *mut dma_buf_info);
            if (((*(curr_buf)).handle) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf))) {
                (*(curr_buf)).handle = dma_buf;
                (*(curr_buf)).fd = fd;
                (*(curr_buf)).owner_pid = pid;
                {
                    (0 as i32);
                    ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ch [%s] locked dma buf #%d fd [%d] dma_buf=0x%pK pid #%d\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_lock_dmabuf_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ch_name, i, (*(curr_buf)).fd, (*(curr_buf)).handle, (*(curr_buf)).owner_pid);
                }
                mutex_unlock((((&raw mut (*(ch)).lock)) as *mut mutex));
                return (0 as i32);
            }
        }
    }
    mutex_unlock((((&raw mut (*(ch)).lock)) as *mut mutex));
    dma_buf_put(dma_buf);
    {
        { {
}
_printk(((b"\x013spcom:%s: No free entry to store dmabuf handle of fd [%d] on ch [%s]\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_lock_dmabuf_command\0".as_ptr()) as *const u8), fd, ch_name) };
        ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: No free entry to store dmabuf handle of fd [%d] on ch [%s]\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_lock_dmabuf_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), fd, ch_name);
    }
    return ((14 as i32)).wrapping_neg();
}

// source line 2834
unsafe extern "C" fn spcom_ioctl_handle_unlock_dmabuf_command(mut arg: *mut spcom_ioctl_dmabuf_lock) -> i32 {
    let mut ch: *mut spcom_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spcom_channel);
    let mut dma_buf: *mut dma_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
    let mut ch_name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut curr_handle: *mut dma_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_buf);
    let mut found: bool = ((0 as i32)) != 0;
    let mut fd: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut ret: i32 = (0 as i32);
    let mut unlock_all: bool = ((0 as i32)) != 0;
    {
        (0 as i32);
        ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: Unlock dmabuf cmd arg: ch_name[%s], fd[%d], padding[%u], PID[%d]\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_unlock_dmabuf_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(arg)).ch_name)) as *mut u8), core::ptr::read_unaligned(((&raw mut (*(arg)).fd)) as *const i32), core::ptr::read_unaligned(((&raw mut (*(arg)).padding)) as *const u32), (((*(get_current())).tgid) as u32));
    }
    ch_name = (((((&raw mut (*(arg)).ch_name)) as *mut u8)) as *const u8);
    if (!(is_valid_ch_name(ch_name))) {
        return ((22 as i32)).wrapping_neg();
    }
    fd = core::ptr::read_unaligned(((&raw mut (*(arg)).fd)) as *const i32);
    if ((((fd) as u32)) > ((((((2147483647 as u32)) as i32)) as u32))) {
        {
            { {
}
_printk(((b"\x013spcom:%s: int overflow [%u]\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_unlock_dmabuf_command\0".as_ptr()) as *const u8), fd) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: int overflow [%u]\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_unlock_dmabuf_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), fd);
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((fd) == ((65535 as i32))) {
        {
            (0 as i32);
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: unlock all FDs of PID [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_unlock_dmabuf_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((*(get_current())).tgid) as u32));
        }
        unlock_all = ((1 as i32)) != 0;
    }
    ch = spcom_find_channel_by_name(ch_name);
    if (!(!(ch).is_null())) {
        return ((19 as i32)).wrapping_neg();
    }
    dma_buf = dma_buf_get(fd);
    if IS_ERR_OR_NULL(((dma_buf) as *const core::ffi::c_void)) {
        {
            { {
}
_printk(((b"\x013spcom:%s: Failed to get dma buf handle, fd [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_unlock_dmabuf_command\0".as_ptr()) as *const u8), fd) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: Failed to get dma buf handle, fd [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_unlock_dmabuf_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), fd);
        }
        return ((22 as i32)).wrapping_neg();
    }
    dma_buf_put(dma_buf);
    mutex_lock((((&raw mut (*(ch)).lock)) as *mut mutex));
    if unlock_all {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < ((36 as u64)))) { break '__kf_loop_1; }
                if ((spcom_dmabuf_unlock((((((((&raw mut (*(ch)).dmabuf_array)) as *mut dma_buf_info)).wrapping_offset((i) as isize))) as *mut dma_buf_info), ((1 as i32)) != 0)) == ((0 as i32))) {
                    found = ((1 as i32)) != 0;
                }
            }
        }
    } else {
        {
            i = (0 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < ((36 as u64)))) { break '__kf_loop_2; }
                curr_handle = ((*((((&raw mut (*(ch)).dmabuf_array)) as *mut dma_buf_info)).wrapping_offset((i) as isize))).handle;
                if ((!(curr_handle).is_null()) && (((curr_handle) == (dma_buf)))) {
                    ret = spcom_dmabuf_unlock((((((((&raw mut (*(ch)).dmabuf_array)) as *mut dma_buf_info)).wrapping_offset((i) as isize))) as *mut dma_buf_info), ((1 as i32)) != 0);
                    found = ((1 as i32)) != 0;
                    break '__kf_loop_2;
                }
            }
        }
    }
    mutex_unlock((((&raw mut (*(ch)).lock)) as *mut mutex));
    if (!(found)) {
        {
            { {
}
_printk(((b"\x013spcom:%s: Buffer fd [%d] was not found for PID [%u] on channel [%s]\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_unlock_dmabuf_command\0".as_ptr()) as *const u8), fd, (((*(get_current())).tgid) as u32), ch_name) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: Buffer fd [%d] was not found for PID [%u] on channel [%s]\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_unlock_dmabuf_command\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), fd, (((*(get_current())).tgid) as u32), ch_name);
        }
        return ((19 as i32)).wrapping_neg();
    }
    return ret;
}

// source line 2915
unsafe extern "C" fn spcom_ioctl_handle_get_message(mut arg: *mut spcom_ioctl_message, mut user_buffer: *mut core::ffi::c_void) -> i32 {
    let mut ch: *mut spcom_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spcom_channel);
    let mut hdr: *mut spcom_msg_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spcom_msg_hdr);
    let mut ch_name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut rx_buf: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut rx_buf_size: i32 = 0 as i32;
    let mut msg_sz: u32 = 0 as u32;
    let mut timeout_msec: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_get_message_out: {
        ch = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spcom_channel);
        hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spcom_msg_hdr);
        ch_name = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
        rx_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        rx_buf_size = (0 as i32);
        msg_sz = core::ptr::read_unaligned(((&raw mut (*(arg)).buffer_size)) as *const u32);
        timeout_msec = (0 as u32);
        ret = (0 as i32);
        {
            (0 as i32);
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: Get message cmd arg: ch_name[%s], timeout_msec [%u], buffer size[%u]\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_get_message\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(arg)).ch_name)) as *mut u8), core::ptr::read_unaligned(((&raw mut (*(arg)).timeout_msec)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(arg)).buffer_size)) as *const u32));
        }
        ch_name = (((((&raw mut (*(arg)).ch_name)) as *mut u8)) as *const u8);
        if (!(is_valid_ch_name(ch_name))) {
            {
                { {
}
_printk(((b"\x013spcom:%s: invalid channel name\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_get_message\0".as_ptr()) as *const u8)) };
                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: invalid channel name\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_get_message\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
            }
            return ((22 as i32)).wrapping_neg();
        }
        if is_control_channel_name(ch_name) {
            {
                { {
}
_printk(((b"\x013spcom:%s: cannot send message on management channel %s\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_get_message\0".as_ptr()) as *const u8), ch_name) };
                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: cannot send message on management channel %s\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_get_message\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ch_name);
            }
            return ((14 as i32)).wrapping_neg();
        }
        ch = spcom_find_channel_by_name(ch_name);
        if (!(!(ch).is_null())) {
            return ((19 as i32)).wrapping_neg();
        }
        if (!(spcom_is_channel_connected(ch))) {
            {
                { {
}
_printk(((b"\x013spcom:%s: ch [%s] remote side not connect\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_get_message\0".as_ptr()) as *const u8), ch_name) };
                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ch [%s] remote side not connect\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_get_message\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ch_name);
            }
            ret = ((107 as i32)).wrapping_neg();
            break '__lbl_get_message_out;
        }
        if ((msg_sz) > ((((268 as i32)) as u32))) {
            {
                { {
}
_printk(((b"\x013spcom:%s: ch [%s] invalid size [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_get_message\0".as_ptr()) as *const u8), ch_name, msg_sz) };
                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ch [%s] invalid size [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_get_message\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ch_name, msg_sz);
            }
            ret = ((22 as i32)).wrapping_neg();
            break '__lbl_get_message_out;
        }
        {
            (0 as i32);
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: waiting for incoming message, ch[%s], size[%u]\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_get_message\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ch_name, msg_sz);
        }
        rx_buf_size = (((((8u64)).wrapping_add(((msg_sz) as u64)))) as i32);
        rx_buf = { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((rx_buf_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((rx_buf_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } };
        if (!(!(rx_buf).is_null())) {
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_get_message_out;
        }
        if (!((*(ch)).is_server)) {
            timeout_msec = (*(ch)).response_timeout_msec;
            {
                (0 as i32);
                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: response timeout_msec [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_get_message\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((timeout_msec) as i32));
            }
        }
        ret = spcom_rx(ch, rx_buf, ((rx_buf_size) as u32), timeout_msec);
        if ((ret) < ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013spcom:%s: rx error %d\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_get_message\0".as_ptr()) as *const u8), ret) };
                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: rx error %d\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_get_message\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            break '__lbl_get_message_out;
        }
        msg_sz = ((ret) as u32);
        hdr = ((rx_buf) as *mut spcom_msg_hdr);
        if (*(ch)).is_server {
            (*(ch)).txn_id = core::ptr::read_unaligned(((&raw mut (*(hdr)).txn_id)) as *const u32);
            {
                (0 as i32);
                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ch[%s]: request txn_id [0x%x]\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_get_message\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ch_name, (*(ch)).txn_id);
            }
        }
        if ((((msg_sz) as u64)) <= ((8u64))) {
            {
                { {
}
_printk(((b"\x013spcom:%s: rx size [%d] too small\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_get_message\0".as_ptr()) as *const u8), msg_sz) };
                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: rx size [%d] too small\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_get_message\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), msg_sz);
            }
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_get_message_out;
        }
        { let __old = msg_sz; let __nv = __old.wrapping_sub((((8u64)) as u32)); msg_sz = __nv; __nv };
        {
            (0 as i32);
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: copying message to user space, size: [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_get_message\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), msg_sz);
        }
        ret = ((copy_to_user(user_buffer, (((((&raw mut (*(hdr)).buf)) as *mut u8)) as *const core::ffi::c_void), ((msg_sz) as u64))) as i32);
        if (ret) != 0 {
            {
                { {
}
_printk(((b"\x013spcom:%s: failed to copy to user, ret [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_get_message\0".as_ptr()) as *const u8), ret) };
                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: failed to copy to user, ret [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_get_message\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
            }
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_get_message_out;
        }
        ret = ((msg_sz) as i32);
        {
            (0 as i32);
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: get message done, msg size[%d]\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_get_message\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), msg_sz);
        }
    } // label: get_message_out
    if (((*(ch)).active_pid) == ((((*(get_current())).tgid) as u32))) {
        (*(ch)).active_pid = (0 as u32);
        mutex_unlock((((&raw mut (*(ch)).shared_sync_lock)) as *mut mutex));
    }
    kfree(((rx_buf) as *const core::ffi::c_void));
    mutex_lock((((&raw mut (*(ch)).lock)) as *mut mutex));
    if (!((*(ch)).is_server)) {
        __pm_relax((*(spcom_dev)).ws);
        {
            (0 as i32);
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ch[%s]:pm_relax() called for server, after tx\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_get_message\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(ch)).name)) as *mut u8));
        }
    }
    mutex_unlock((((&raw mut (*(ch)).lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 3042
unsafe extern "C" fn spcom_ioctl_handle_poll_event(mut arg: *mut spcom_ioctl_poll_event, mut user_retval: *mut i32) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut link_state: u32 = 0 as u32;
    let mut __pu_err: i32 = 0 as i32;
    let mut __p: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut __rpu_ptr: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
    let mut __rpu_val: i32 = 0 as i32;
    let mut __pu_val: i32 = 0 as i32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                ret = (0 as i32);
                link_state = (0 as u32);
                {
                    (0 as i32);
                    ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: Handle poll event cmd args: event_id[%d], wait[%u], retval[%d], padding[%d]\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_poll_event\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), core::ptr::read_unaligned(((&raw mut (*(arg)).event_id)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(arg)).wait)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(arg)).retval)) as *const i32), core::ptr::read_unaligned(((&raw mut (*(arg)).padding)) as *const u32));
                }
                match ((core::ptr::read_unaligned(((&raw mut (*(arg)).event_id)) as *const u32)) as i128) {
                    100 => '__kf_sw_1: {
                        {
                            if (core::ptr::read_unaligned(((&raw mut (*(arg)).wait)) as *const u32)) != 0 {
                                reinit_completion((((&raw mut (*(spcom_dev)).rpmsg_state_change)) as *mut completion));
                                ret = wait_for_completion_interruptible((((&raw mut (*(spcom_dev)).rpmsg_state_change)) as *mut completion));
                                if (ret) != 0 {
                                    {
                                        { {
}
_printk(((b"\x016spcom:%s: Wait for link state change interrupted, ret[%d], pid: %d\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_poll_event\0".as_ptr()) as *const u8), ret, (((*(get_current())).tgid) as u32)) };
                                        ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: Wait for link state change interrupted, ret[%d], pid: %d\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_poll_event\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret, (((*(get_current())).tgid) as u32));
                                    }
                                    return ((4 as i32)).wrapping_neg();
                                }
                            }
                            if ((atomic_read((((((&raw mut (*(spcom_dev)).rpmsg_dev_count)) as *mut atomic_t)) as *const atomic_t))) > ((0 as i32))) {
                                link_state = (((1 as i32)) as u32);
                            }
                            {
                                (0 as i32);
                                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: SPCOM link state change: Signaled [%d], PID [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_poll_event\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), link_state, (((*(get_current())).tgid) as u32));
                            }
                            ret = { let mut __pu_err: i32 = 0 as i32;
let mut __p: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
let mut __rpu_ptr: *mut i32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32);
let mut __rpu_val: i32 = 0 as i32;
let mut __pu_val: i32 = 0 as i32;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__pu_err = (0 as i32);
{
}
__p = user_retval;
might_fault();
if (!((access_ok(((__p) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p = ((__uaccess_mask_ptr(((__p) as *const core::ffi::c_void))) as *mut i32);
{
}
__rpu_ptr = __p;
__rpu_val = ((link_state) as i32);
(0 as i32);
uaccess_ttbr0_enable();
{
    __pu_val = __rpu_val;
    {
        match __kabi_asm_goto_spcom_spcom_2(__pu_val, ((__rpu_ptr) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
}
uaccess_ttbr0_disable();
__kforge_lbl_1 = 2; continue '__kforge_sm_1;
__kforge_lbl_1 = 1; continue '__kforge_sm_1;
}
1 => {
uaccess_ttbr0_disable();
__kforge_lbl_1 = 4; continue '__kforge_sm_1;
__kforge_lbl_1 = 2; continue '__kforge_sm_1;
}
2 => {
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
__kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
3 => {
__kforge_lbl_1 = 4; continue '__kforge_sm_1;
}
4 => {
__pu_err = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__pu_err };
                            if (ret) != 0 {
                                {
                                    { {
}
_printk(((b"\x013spcom:%s: unable to copy link state to user [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_poll_event\0".as_ptr()) as *const u8), ret) };
                                    ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: unable to copy link state to user [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_poll_event\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                                }
                                return ((14 as i32)).wrapping_neg();
                            }
                            return (0 as i32);
                        }
                    },
                    _ => '__kf_sw_1: {
                        {
                            { {
}
_printk(((b"\x013spcom:%s: SPCOM handle poll unsupported event id [%u]\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_poll_event\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(arg)).event_id)) as *const u32)) };
                            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: SPCOM handle poll unsupported event id [%u]\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_poll_event\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), core::ptr::read_unaligned(((&raw mut (*(arg)).event_id)) as *const u32));
                        }
                        return ((22 as i32)).wrapping_neg();
                    },
                }
                return ((56 as i32)).wrapping_neg();
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 3097
unsafe extern "C" fn spcom_ioctl_handle_get_next_req_msg_size(mut arg: *mut spcom_ioctl_next_request_size, mut user_size: *mut u32) -> i32 {
    let mut ch: *mut spcom_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spcom_channel);
    let mut ch_name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut ret: i32 = 0 as i32;
    let mut __pu_err: i32 = 0 as i32;
    let mut __p: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_val: u32 = 0 as u32;
    let mut __pu_val: u32 = 0 as u32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                ch = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spcom_channel);
                ch_name = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
                ret = (0 as i32);
                {
                    (0 as i32);
                    ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: Get next request msg size cmd arg: ch_name[%s], size[%u], padding[%d]\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_get_next_req_msg_size\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(arg)).ch_name)) as *mut u8), core::ptr::read_unaligned(((&raw mut (*(arg)).size)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(arg)).padding)) as *const u32));
                }
                ch_name = (((((&raw mut (*(arg)).ch_name)) as *mut u8)) as *const u8);
                if (!(is_valid_ch_name(ch_name))) {
                    return ((22 as i32)).wrapping_neg();
                }
                ch = spcom_find_channel_by_name(ch_name);
                if (!(!(ch).is_null())) {
                    return ((19 as i32)).wrapping_neg();
                }
                ret = spcom_get_next_request_size(ch);
                if ((ret) < ((0 as i32))) {
                    return ret;
                }
                {
                    (0 as i32);
                    ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: Channel[%s], next request size[%d]\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_get_next_req_msg_size\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ch_name, ret);
                }
                ret = { let mut __pu_err: i32 = 0 as i32;
let mut __p: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_val: u32 = 0 as u32;
let mut __pu_val: u32 = 0 as u32;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__pu_err = (0 as i32);
{
}
__p = user_size;
might_fault();
if (!((access_ok(((__p) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p = ((__uaccess_mask_ptr(((__p) as *const core::ffi::c_void))) as *mut u32);
{
}
__rpu_ptr = __p;
__rpu_val = ((ret) as u32);
(0 as i32);
uaccess_ttbr0_enable();
{
    __pu_val = __rpu_val;
    {
        match __kabi_asm_goto_spcom_spcom_3(__pu_val, ((__rpu_ptr) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
}
uaccess_ttbr0_disable();
__kforge_lbl_1 = 2; continue '__kforge_sm_1;
__kforge_lbl_1 = 1; continue '__kforge_sm_1;
}
1 => {
uaccess_ttbr0_disable();
__kforge_lbl_1 = 4; continue '__kforge_sm_1;
__kforge_lbl_1 = 2; continue '__kforge_sm_1;
}
2 => {
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
__kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
3 => {
__kforge_lbl_1 = 4; continue '__kforge_sm_1;
}
4 => {
__pu_err = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__pu_err };
                if (ret) != 0 {
                    {
                        { {
}
_printk(((b"\x013spcom:%s: unable to copy to user [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_get_next_req_msg_size\0".as_ptr()) as *const u8), ret) };
                        ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: unable to copy to user [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_get_next_req_msg_size\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                    }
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

// source line 3142
unsafe extern "C" fn spcom_ioctl_handle_copy_and_send_message(mut arg: *mut core::ffi::c_void, mut user_msg_buffer: *mut core::ffi::c_void, mut is_modified: bool) -> i32 {
    let mut mod_msg: *mut spcom_ioctl_modified_message = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spcom_ioctl_modified_message);
    let mut msg: *mut spcom_ioctl_message = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spcom_ioctl_message);
    let mut msg_buffer_copy: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut buffer_size: u32 = (0 as u32);
    let mut ret: i32 = (0 as i32);
    if is_modified {
        mod_msg = ((arg) as *mut spcom_ioctl_modified_message);
        buffer_size = core::ptr::read_unaligned(((&raw mut (*(mod_msg)).buffer_size)) as *const u32);
    } else {
        msg = ((arg) as *mut spcom_ioctl_message);
        buffer_size = core::ptr::read_unaligned(((&raw mut (*(msg)).buffer_size)) as *const u32);
    }
    msg_buffer_copy = { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((buffer_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((buffer_size) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } };
    if (!(!(msg_buffer_copy).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: copying message buffer from user space, size[%u]\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_copy_and_send_message\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), buffer_size);
    }
    ret = ((copy_from_user(msg_buffer_copy, ((user_msg_buffer) as *const core::ffi::c_void), ((buffer_size) as u64))) as i32);
    if (ret) != 0 {
        {
            { {
}
_printk(((b"\x013spcom:%s: failed to copy from user, ret [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_copy_and_send_message\0".as_ptr()) as *const u8), ret) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: failed to copy from user, ret [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_handle_copy_and_send_message\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
        }
        kfree(((msg_buffer_copy) as *const core::ffi::c_void));
        return ((14 as i32)).wrapping_neg();
    }
    ret = spcom_send_message(arg, msg_buffer_copy, is_modified);
    kfree(((msg_buffer_copy) as *const core::ffi::c_void));
    return ret;
}

// source line 3188
#[inline(always)]
unsafe extern "C" fn spcom_ioctl_copy_user_arg(mut user_arg: *mut core::ffi::c_void, mut arg_copy: *mut core::ffi::c_void, mut size: u32) -> i32 {
    let mut ret: i32 = (0 as i32);
    if (!(!(user_arg).is_null())) {
        {
            { {
}
_printk(((b"\x013spcom:%s: user arg is NULL\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_copy_user_arg\0".as_ptr()) as *const u8)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: user arg is NULL\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_copy_user_arg\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ((22 as i32)).wrapping_neg();
    }
    ret = ((copy_from_user(arg_copy, ((user_arg) as *const core::ffi::c_void), ((size) as u64))) as i32);
    if (ret) != 0 {
        {
            { {
}
_printk(((b"\x013spcom:%s: copy from user failed, size [%u], ret[%d]\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_copy_user_arg\0".as_ptr()) as *const u8), size, ret) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: copy from user failed, size [%u], ret[%d]\n\0".as_ptr()) as *const u8), ((b"spcom_ioctl_copy_user_arg\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), size, ret);
        }
        return ((14 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 3206
#[unsafe(no_mangle)]
pub unsafe extern "C" fn is_arg_size_expected(mut cmd: u32, mut arg_size: u32) -> bool {
    let mut expected_size: u32 = (0 as u32);
    match ((cmd) as i128) {
        3221836545 => '__kf_sw_1: {
            expected_size = (((9u64)) as u32);
            break '__kf_sw_1;
        },
        3222295528 => '__kf_sw_1: {
            expected_size = (((16u64)) as u32);
            break '__kf_sw_1;
        },
        1076384749 | 3223868400 => '__kf_sw_1: {
            expected_size = (((40u64)) as u32);
            break '__kf_sw_1;
        },
        1078481902 => '__kf_sw_1: {
            expected_size = (((72u64)) as u32);
            break '__kf_sw_1;
        },
        3223868399 => '__kf_sw_1: {
            expected_size = (((40u64)) as u32);
            break '__kf_sw_1;
        },
        1075860457 | 1075860458 | 1075860459 | 1075860460 => '__kf_sw_1: {
            expected_size = (((32u64)) as u32);
            break '__kf_sw_1;
        },
        1076384753 | 1076384754 => '__kf_sw_1: {
            expected_size = (((40u64)) as u32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            {
                { {
}
_printk(((b"\x013spcom:%s: No userspace data for ioctl cmd[%d]\n\0".as_ptr()) as *const u8), ((b"is_arg_size_expected\0".as_ptr()) as *const u8), cmd) };
                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: No userspace data for ioctl cmd[%d]\n\0".as_ptr()) as *const u8), ((b"is_arg_size_expected\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), cmd);
            }
            return ((0 as i32)) != 0;
        },
    }
    if ((arg_size) != (expected_size)) {
        {
            { {
}
_printk(((b"\x013spcom:%s: Invalid cmd size: cmd[%d], arg size[%u], expected[%u]\n\0".as_ptr()) as *const u8), ((b"is_arg_size_expected\0".as_ptr()) as *const u8), cmd, arg_size, expected_size) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: Invalid cmd size: cmd[%d], arg size[%u], expected[%u]\n\0".as_ptr()) as *const u8), ((b"is_arg_size_expected\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), cmd, arg_size, expected_size);
        }
        return ((0 as i32)) != 0;
    }
    return ((1 as i32)) != 0;
}

// source line 3252
unsafe extern "C" fn spcom_device_ioctl(mut file: *mut file, mut cmd: u32, mut arg: u64) -> i64 {
    let mut user_arg: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut arg_copy: spcom_ioctl_arg = core::mem::zeroed::<spcom_ioctl_arg>();
    let mut arg_size: u32 = 0 as u32;
    let mut ret: i32 = 0 as i32;
    let mut __pu_err: i32 = 0 as i32;
    let mut __p: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut __rpu_val: u32 = 0 as u32;
    let mut __pu_val: u32 = 0 as u32;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                user_arg = ((arg) as *mut core::ffi::c_void);
                arg_copy = { let mut __init: spcom_ioctl_arg = core::mem::zeroed();
__init };
                arg_size = (0 as u32);
                ret = (0 as i32);
                {
                    (0 as i32);
                    ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ioctl cmd [%u], PID [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_device_ioctl\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ((cmd) & ((((255 as i32)) as u32))), (((*(get_current())).tgid) as u32));
                }
                if (atomic_read((((((&raw mut (*(spcom_dev)).remove_in_progress)) as *mut atomic_t)) as *const atomic_t))) != 0 {
                    {
                        { {
}
_printk(((b"\x013spcom:%s: module remove in progress\n\0".as_ptr()) as *const u8), ((b"spcom_device_ioctl\0".as_ptr()) as *const u8)) };
                        ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: module remove in progress\n\0".as_ptr()) as *const u8), ((b"spcom_device_ioctl\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
                    }
                    return ((((19 as i32)).wrapping_neg()) as i64);
                }
                if (((!(is_control_channel(file)))) && (((((cmd) as u64)) != ((3221836545 as u64))))) {
                    {
                        { {
}
_printk(((b"\x013spcom:%s: ioctl is supported only for control channel\n\0".as_ptr()) as *const u8), ((b"spcom_device_ioctl\0".as_ptr()) as *const u8)) };
                        ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ioctl is supported only for control channel\n\0".as_ptr()) as *const u8), ((b"spcom_device_ioctl\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
                    }
                    return ((((22 as i32)).wrapping_neg()) as i64);
                }
                if (((((((cmd) >> (((30 as i32)) as u32))) & ((((3 as i32)) as u32)))) & ((1 as u32)))) != 0 {
                    arg_size = ((((cmd) >> (((16 as i32)) as u32))) & ((((16383 as i32)) as u32)));
                    if (!(is_arg_size_expected(cmd, arg_size))) {
                        return ((((14 as i32)).wrapping_neg()) as i64);
                    }
                    ret = spcom_ioctl_copy_user_arg(user_arg, (((((&raw mut (arg_copy))) as *mut spcom_ioctl_arg)) as *mut core::ffi::c_void), arg_size);
                    if (ret) != 0 {
                        return ((ret) as i64);
                    }
                }
                match ((cmd) as i128) {
                    3221836545 => '__kf_sw_1: {
                        return ((handle_poll(file, (((&raw mut (arg_copy).poll)) as *mut spcom_poll_param), (((&raw mut (*(((user_arg) as *mut spcom_poll_param))).retval)) as *mut i32))) as i64);
                    },
                    2148029186 => '__kf_sw_1: {
                        return (({ let mut __pu_err: i32 = 0 as i32;
let mut __p: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_ptr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
let mut __rpu_val: u32 = 0 as u32;
let mut __pu_val: u32 = 0 as u32;
let mut __kforge_lbl_1: i32 = 0;
'__kforge_sm_1: loop { match __kforge_lbl_1 {
0 => {
__pu_err = (0 as i32);
{
}
__p = ((arg) as *mut u32);
might_fault();
if (!((access_ok(((__p) as *const core::ffi::c_void), (4u64))) != 0)) {
    __kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
__p = ((__uaccess_mask_ptr(((__p) as *const core::ffi::c_void))) as *mut u32);
{
}
__rpu_ptr = __p;
__rpu_val = (*(spcom_dev)).rmb_error;
(0 as i32);
uaccess_ttbr0_enable();
{
    __pu_val = __rpu_val;
    {
        match __kabi_asm_goto_spcom_spcom_4(__pu_val, ((__rpu_ptr) as *mut core::ffi::c_void)) {
            1 => { __kforge_lbl_1 = 1; continue '__kforge_sm_1; }
            _ => {}
        }
    }
}
uaccess_ttbr0_disable();
__kforge_lbl_1 = 2; continue '__kforge_sm_1;
__kforge_lbl_1 = 1; continue '__kforge_sm_1;
}
1 => {
uaccess_ttbr0_disable();
__kforge_lbl_1 = 4; continue '__kforge_sm_1;
__kforge_lbl_1 = 2; continue '__kforge_sm_1;
}
2 => {
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
__kforge_lbl_1 = 3; continue '__kforge_sm_1;
}
3 => {
__kforge_lbl_1 = 4; continue '__kforge_sm_1;
}
4 => {
__pu_err = ((14 as i32)).wrapping_neg();
__kforge_lbl_1 = 5; continue '__kforge_sm_1;
}
5 => {
break '__kforge_sm_1;
}
_ => break '__kforge_sm_1,
} }
__pu_err }) as i64);
                    },
                    3222295528 => '__kf_sw_1: {
                        return ((spcom_ioctl_handle_poll_event((((&raw mut (arg_copy).poll_event)) as *mut spcom_ioctl_poll_event), (((&raw mut (*(((user_arg) as *mut spcom_ioctl_poll_event))).retval)) as *mut i32))) as i64);
                    },
                    1076384749 => '__kf_sw_1: {
                        return ((spcom_ioctl_handle_copy_and_send_message((((((&raw mut (arg_copy).message)) as *mut spcom_ioctl_message)) as *mut core::ffi::c_void), (((((&raw mut (*(((user_arg) as *mut spcom_ioctl_message))).buffer)) as *mut u8)) as *mut core::ffi::c_void), ((0 as i32)) != 0)) as i64);
                    },
                    1078481902 => '__kf_sw_1: {
                        return ((spcom_ioctl_handle_copy_and_send_message((((((&raw mut (arg_copy).message)) as *mut spcom_ioctl_message)) as *mut core::ffi::c_void), (((((&raw mut (*(((user_arg) as *mut spcom_ioctl_modified_message))).buffer)) as *mut u8)) as *mut core::ffi::c_void), ((1 as i32)) != 0)) as i64);
                    },
                    3223868399 => '__kf_sw_1: {
                        return ((spcom_ioctl_handle_get_next_req_msg_size((((&raw mut (arg_copy).next_req_size)) as *mut spcom_ioctl_next_request_size), (((&raw mut (*(((user_arg) as *mut spcom_ioctl_next_request_size))).size)) as *mut u32))) as i64);
                    },
                    3223868400 => '__kf_sw_1: {
                        return ((spcom_ioctl_handle_get_message((((&raw mut (arg_copy).message)) as *mut spcom_ioctl_message), (((((&raw mut (*(((user_arg) as *mut spcom_ioctl_message))).buffer)) as *mut u8)) as *mut core::ffi::c_void))) as i64);
                    },
                    1075860457 => '__kf_sw_1: {
                        return ((spcom_ioctl_handle_create_shared_ch_command((((&raw mut (arg_copy).channel)) as *mut spcom_ioctl_ch))) as i64);
                    },
                    1075860458 => '__kf_sw_1: {
                        return ((spcom_ioctl_handle_channel_register_command((((&raw mut (arg_copy).channel)) as *mut spcom_ioctl_ch))) as i64);
                    },
                    1075860459 => '__kf_sw_1: {
                        return ((spcom_ioctl_handle_channel_unregister_command((((&raw mut (arg_copy).channel)) as *mut spcom_ioctl_ch))) as i64);
                    },
                    1075860460 => '__kf_sw_1: {
                        return ((spcom_ioctl_handle_is_channel_connected((((&raw mut (arg_copy).channel)) as *mut spcom_ioctl_ch))) as i64);
                    },
                    1076384753 => '__kf_sw_1: {
                        return ((spcom_ioctl_handle_lock_dmabuf_command((((&raw mut (arg_copy).dmabuf_lock)) as *mut spcom_ioctl_dmabuf_lock))) as i64);
                    },
                    1076384754 => '__kf_sw_1: {
                        return ((spcom_ioctl_handle_unlock_dmabuf_command((((&raw mut (arg_copy).dmabuf_lock)) as *mut spcom_ioctl_dmabuf_lock))) as i64);
                    },
                    21491 => '__kf_sw_1: {
                        return ((spcom_ioctl_handle_restart_spu_command()) as i64);
                    },
                    21492 => '__kf_sw_1: {
                        return ((spcom_handle_enable_ssr_command()) as i64);
                    },
                    _ => '__kf_sw_1: {
                        {
                            { {
}
_printk(((b"\x013spcom:%s: ioctl cmd[%d] is not supported\n\0".as_ptr()) as *const u8), ((b"spcom_device_ioctl\0".as_ptr()) as *const u8), cmd) };
                            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ioctl cmd[%d] is not supported\n\0".as_ptr()) as *const u8), ((b"spcom_device_ioctl\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), cmd);
                        }
                    },
                }
                return ((((515 as i32)).wrapping_neg()) as i64);
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i64
}

// source line 3354
unsafe extern "C" fn spcom_create_channel_chardev(mut name: *const u8, mut is_sharable: bool) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut ch: *mut spcom_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spcom_channel);
    let mut devt: u32 = 0 as u32;
    let mut cls: *mut class = (core::ptr::null_mut::<core::ffi::c_void>() as *mut class);
    let mut parent: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut r#priv: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut cdev: *mut cdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cdev);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit_destroy_channel: {
        '__lbl_exit_unregister_drv: {
            '__lbl_exit_free_cdev: {
                '__lbl_exit_destroy_device: {
                    cls = (*(spcom_dev)).driver_class;
                    parent = (*(spcom_dev)).class_dev;
                    if (((!(!(name).is_null()))) || (((strnlen(name, (((32 as i32)) as u64))) == ((((32 as i32)) as u64))))) {
                        {
                            { {
}
_printk(((b"\x013spcom:%s: invalid channel name\n\0".as_ptr()) as *const u8), ((b"spcom_create_channel_chardev\0".as_ptr()) as *const u8)) };
                            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: invalid channel name\n\0".as_ptr()) as *const u8), ((b"spcom_create_channel_chardev\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
                        }
                        return ((22 as i32)).wrapping_neg();
                    }
                    {
                        (0 as i32);
                        ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: creating channel [%s]\n\0".as_ptr()) as *const u8), ((b"spcom_create_channel_chardev\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), name);
                    }
                    ch = spcom_find_channel_by_name(name);
                    if !(ch).is_null() {
                        {
                            { {
}
_printk(((b"\x013spcom:%s: channel [%s] already exist\n\0".as_ptr()) as *const u8), ((b"spcom_create_channel_chardev\0".as_ptr()) as *const u8), name) };
                            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: channel [%s] already exist\n\0".as_ptr()) as *const u8), ((b"spcom_create_channel_chardev\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), name);
                        }
                        return ((16 as i32)).wrapping_neg();
                    }
                    ch = spcom_find_channel_by_name(((b"\0".as_ptr()) as *const u8));
                    if (!(!(ch).is_null())) {
                        {
                            { {
}
_printk(((b"\x013spcom:%s: no free channel\n\0".as_ptr()) as *const u8), ((b"spcom_create_channel_chardev\0".as_ptr()) as *const u8)) };
                            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: no free channel\n\0".as_ptr()) as *const u8), ((b"spcom_create_channel_chardev\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
                        }
                        return ((19 as i32)).wrapping_neg();
                    }
                    ret = spcom_init_channel(ch, is_sharable, name);
                    if ((ret) < ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x013spcom:%s: can't init channel %d\n\0".as_ptr()) as *const u8), ((b"spcom_create_channel_chardev\0".as_ptr()) as *const u8), ret) };
                            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: can't init channel %d\n\0".as_ptr()) as *const u8), ((b"spcom_create_channel_chardev\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                        }
                        return ret;
                    }
                    ret = spcom_register_rpmsg_drv(ch);
                    if ((ret) < ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x013spcom:%s: register rpmsg driver failed %d\n\0".as_ptr()) as *const u8), ((b"spcom_create_channel_chardev\0".as_ptr()) as *const u8), ret) };
                            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: register rpmsg driver failed %d\n\0".as_ptr()) as *const u8), ((b"spcom_create_channel_chardev\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                        }
                        break '__lbl_exit_destroy_channel;
                    }
                    cdev = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((104u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((104u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut cdev);
                    if (!(!(cdev).is_null())) {
                        ret = ((12 as i32)).wrapping_neg();
                        break '__lbl_exit_unregister_drv;
                    }
                    devt = (((*(spcom_dev)).device_no).wrapping_add((*(spcom_dev)).chdev_count));
                    r#priv = ((ch) as *mut core::ffi::c_void);
                    dev = device_create(((cls) as *const class), parent, devt, r#priv, ((b"%s\0".as_ptr()) as *const u8), name);
                    if __kforge_is_err(((dev) as *const core::ffi::c_void)) {
                        {
                            { {
}
_printk(((b"\x013spcom:%s: device_create failed\n\0".as_ptr()) as *const u8), ((b"spcom_create_channel_chardev\0".as_ptr()) as *const u8)) };
                            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: device_create failed\n\0".as_ptr()) as *const u8), ((b"spcom_create_channel_chardev\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
                        }
                        ret = ((19 as i32)).wrapping_neg();
                        break '__lbl_exit_free_cdev;
                    }
                    cdev_init(cdev, (((&raw const (fops))) as *const file_operations));
                    (*(cdev)).owner = (((&raw mut (__this_module))) as *mut module);
                    ret = cdev_add(cdev, devt, (((1 as i32)) as u32));
                    if ((ret) < ((0 as i32))) {
                        {
                            { {
}
_printk(((b"\x013spcom:%s: cdev_add failed %d\n\0".as_ptr()) as *const u8), ((b"spcom_create_channel_chardev\0".as_ptr()) as *const u8), ret) };
                            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: cdev_add failed %d\n\0".as_ptr()) as *const u8), ((b"spcom_create_channel_chardev\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                        }
                        ret = ((19 as i32)).wrapping_neg();
                        break '__lbl_exit_destroy_device;
                    }
                    { let __lp = ((&raw mut (*(spcom_dev)).chdev_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    mutex_lock((((&raw mut (*(ch)).lock)) as *mut mutex));
                    (*(ch)).cdev = cdev;
                    (*(ch)).dev = dev;
                    (*(ch)).devt = devt;
                    mutex_unlock((((&raw mut (*(ch)).lock)) as *mut mutex));
                    return (0 as i32);
                } // label: exit_destroy_device
                device_destroy((((*(spcom_dev)).driver_class) as *const class), devt);
            } // label: exit_free_cdev
            kfree(((cdev) as *const core::ffi::c_void));
        } // label: exit_unregister_drv
        ret = spcom_unregister_rpmsg_drv(ch);
        if ((ret) != ((0 as i32))) {
            { {
}
_printk(((b"\x013spcom:%s: can't unregister rpmsg drv %d\n\0".as_ptr()) as *const u8), ((b"spcom_create_channel_chardev\0".as_ptr()) as *const u8), ret) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: can't unregister rpmsg drv %d\n\0".as_ptr()) as *const u8), ((b"spcom_create_channel_chardev\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
        }
    } // label: exit_destroy_channel
    mutex_lock((((&raw mut (*(ch)).lock)) as *mut mutex));
    memset((((((&raw mut (*(ch)).name)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((32 as i32)) as u64));
    mutex_unlock((((&raw mut (*(ch)).lock)) as *mut mutex));
    return ret;
    0 as i32
}

// source line 3453
unsafe extern "C" fn spcom_destroy_channel_chardev(mut name: *const u8) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut ch: *mut spcom_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spcom_channel);
    {
        { {
}
_printk(((b"\x013spcom:%s: destroy channel [%s]\n\0".as_ptr()) as *const u8), ((b"spcom_destroy_channel_chardev\0".as_ptr()) as *const u8), name) };
        ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: destroy channel [%s]\n\0".as_ptr()) as *const u8), ((b"spcom_destroy_channel_chardev\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), name);
    }
    ch = spcom_find_channel_by_name(name);
    if (!(!(ch).is_null())) {
        {
            { {
}
_printk(((b"\x013spcom:%s: channel [%s] not exist\n\0".as_ptr()) as *const u8), ((b"spcom_destroy_channel_chardev\0".as_ptr()) as *const u8), name) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: channel [%s] not exist\n\0".as_ptr()) as *const u8), ((b"spcom_destroy_channel_chardev\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), name);
        }
        return ((22 as i32)).wrapping_neg();
    }
    ret = spcom_unregister_rpmsg_drv(ch);
    if ((ret) < ((0 as i32))) {
        { {
}
_printk(((b"\x013spcom:%s: unregister rpmsg driver failed %d\n\0".as_ptr()) as *const u8), ((b"spcom_destroy_channel_chardev\0".as_ptr()) as *const u8), ret) };
        ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: unregister rpmsg driver failed %d\n\0".as_ptr()) as *const u8), ((b"spcom_destroy_channel_chardev\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
    }
    mutex_lock((((&raw mut (*(ch)).lock)) as *mut mutex));
    device_destroy((((*(spcom_dev)).driver_class) as *const class), (*(ch)).devt);
    kfree((((*(ch)).cdev) as *const core::ffi::c_void));
    mutex_unlock((((&raw mut (*(ch)).lock)) as *mut mutex));
    mutex_lock((((&raw mut (*(spcom_dev)).chdev_count_lock)) as *mut mutex));
    { let __lp = ((&raw mut (*(spcom_dev)).chdev_count)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    mutex_unlock((((&raw mut (*(spcom_dev)).chdev_count_lock)) as *mut mutex));
    return (0 as i32);
}

// source line 3483
unsafe extern "C" fn spcom_register_chardev() -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut baseminor: u32 = 0 as u32;
    let mut count: u32 = 0 as u32;
    '__lbl_exit_unreg_chrdev_region: {
        '__lbl_exit_destroy_class: {
            '__lbl_exit_destroy_device: {
                baseminor = (0 as u32);
                count = (((1 as i32)) as u32);
                ret = alloc_chrdev_region((((&raw mut (*(spcom_dev)).device_no)) as *mut u32), baseminor, count, ((b"spcom\0".as_ptr()) as *const u8));
                if ((ret) < ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x013spcom:%s: alloc_chrdev_region failed %d\n\0".as_ptr()) as *const u8), ((b"spcom_register_chardev\0".as_ptr()) as *const u8), ret) };
                        ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: alloc_chrdev_region failed %d\n\0".as_ptr()) as *const u8), ((b"spcom_register_chardev\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                    }
                    return ret;
                }
                (*(spcom_dev)).driver_class = class_create(((b"spcom\0".as_ptr()) as *const u8));
                if __kforge_is_err((((*(spcom_dev)).driver_class) as *const core::ffi::c_void)) {
                    ret = ((12 as i32)).wrapping_neg();
                    {
                        { {
}
_printk(((b"\x013spcom:%s: class_create failed %d\n\0".as_ptr()) as *const u8), ((b"spcom_register_chardev\0".as_ptr()) as *const u8), ret) };
                        ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: class_create failed %d\n\0".as_ptr()) as *const u8), ((b"spcom_register_chardev\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                    }
                    break '__lbl_exit_unreg_chrdev_region;
                }
                (*(spcom_dev)).class_dev = device_create((((*(spcom_dev)).driver_class) as *const class), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device), (*(spcom_dev)).device_no, ((spcom_dev) as *mut core::ffi::c_void), ((b"spcom\0".as_ptr()) as *const u8));
                if __kforge_is_err((((*(spcom_dev)).class_dev) as *const core::ffi::c_void)) {
                    {
                        { {
}
_printk(((b"\x013spcom:%s: class_device_create failed %d\n\0".as_ptr()) as *const u8), ((b"spcom_register_chardev\0".as_ptr()) as *const u8), ret) };
                        ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: class_device_create failed %d\n\0".as_ptr()) as *const u8), ((b"spcom_register_chardev\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                    }
                    ret = ((12 as i32)).wrapping_neg();
                    break '__lbl_exit_destroy_class;
                }
                cdev_init((((&raw mut (*(spcom_dev)).cdev)) as *mut cdev), (((&raw const (fops))) as *const file_operations));
                ((*(spcom_dev)).cdev).owner = (((&raw mut (__this_module))) as *mut module);
                ret = cdev_add((((&raw mut (*(spcom_dev)).cdev)) as *mut cdev), (((((*(spcom_dev)).device_no) >> (((20 as i32)) as u32))) << (((20 as i32)) as u32)), (((32 as i32)) as u32));
                if ((ret) < ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x013spcom:%s: cdev_add failed %d\n\0".as_ptr()) as *const u8), ((b"spcom_register_chardev\0".as_ptr()) as *const u8), ret) };
                        ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: cdev_add failed %d\n\0".as_ptr()) as *const u8), ((b"spcom_register_chardev\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), ret);
                    }
                    break '__lbl_exit_destroy_device;
                }
                {
                    (0 as i32);
                    ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: char device created\n\0".as_ptr()) as *const u8), ((b"spcom_register_chardev\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
                }
                return (0 as i32);
            } // label: exit_destroy_device
            device_destroy((((*(spcom_dev)).driver_class) as *const class), (*(spcom_dev)).device_no);
        } // label: exit_destroy_class
        class_destroy((((*(spcom_dev)).driver_class) as *const class));
    } // label: exit_unreg_chrdev_region
    unregister_chrdev_region((*(spcom_dev)).device_no, (((1 as i32)) as u32));
    return ret;
    0 as i32
}

// source line 3536
unsafe extern "C" fn spcom_unregister_chrdev() {
    cdev_del((((&raw mut (*(spcom_dev)).cdev)) as *mut cdev));
    device_destroy((((*(spcom_dev)).driver_class) as *const class), (*(spcom_dev)).device_no);
    class_destroy((((*(spcom_dev)).driver_class) as *const class));
    mutex_lock((((&raw mut (*(spcom_dev)).chdev_count_lock)) as *mut mutex));
    unregister_chrdev_region((*(spcom_dev)).device_no, (*(spcom_dev)).chdev_count);
    mutex_unlock((((&raw mut (*(spcom_dev)).chdev_count_lock)) as *mut mutex));
    {
        (0 as i32);
        ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: control spcom device removed\n\0".as_ptr()) as *const u8), ((b"spcom_unregister_chrdev\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
    }
}

// source line 3549
unsafe extern "C" fn spcom_parse_dt(mut np: *mut device_node) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut propname: *const u8 = ((b"qcom,spcom-ch-names\0".as_ptr()) as *const u8);
    let mut num_ch: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    num_ch = of_property_count_strings(((np) as *const device_node), propname);
    if ((num_ch) < ((0 as i32))) {
        {
            { {
}
_printk(((b"\x013spcom:%s: wrong format of predefined channels definition [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_parse_dt\0".as_ptr()) as *const u8), num_ch) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: wrong format of predefined channels definition [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_parse_dt\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), num_ch);
        }
        return num_ch;
    }
    if ((((num_ch) as u64)) > ((32 as u64))) {
        {
            { {
}
_printk(((b"\x013spcom:%s: too many predefined channels [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_parse_dt\0".as_ptr()) as *const u8), num_ch) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: too many predefined channels [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_parse_dt\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), num_ch);
        }
        return ((22 as i32)).wrapping_neg();
    }
    {
        (0 as i32);
        ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: num of predefined channels [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_parse_dt\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), num_ch);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < (num_ch))) { break '__kf_loop_1; }
            ret = of_property_read_string_index(((np) as *const device_node), propname, i, (((&raw mut (name))) as *mut *const u8));
            if (ret) != 0 {
                {
                    { {
}
_printk(((b"\x013spcom:%s: failed to read DT ch#%d name\n\0".as_ptr()) as *const u8), ((b"spcom_parse_dt\0".as_ptr()) as *const u8), i) };
                    ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: failed to read DT ch#%d name\n\0".as_ptr()) as *const u8), ((b"spcom_parse_dt\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), i);
                }
                return ((14 as i32)).wrapping_neg();
            }
            sized_strscpy((((((((&raw mut (*(spcom_dev)).predefined_ch_name)) as *mut [u8; 32])).wrapping_offset((i) as isize))) as *mut u8), name, (32 as u64));
            {
                (0 as i32);
                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: found ch [%s]\n\0".as_ptr()) as *const u8), ((b"spcom_parse_dt\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), name);
            }
        }
    }
    return num_ch;
}

// source line 3591
unsafe extern "C" fn spcom_signal_rx_done(mut ignored: *mut work_struct) {
    let mut ch: *mut spcom_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spcom_channel);
    let mut rx_item: *mut rx_buff_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rx_buff_list);
    let mut hdr: *mut spcom_msg_hdr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spcom_msg_hdr);
    let mut flags: u64 = 0 as u64;
    '__lbl_rx_aborted: {
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(spcom_dev)).rx_lock)) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        '__kf_loop_1: while (!((list_empty((((((&raw mut (*(spcom_dev)).rx_list_head)) as *mut list_head)) as *const list_head))) != 0)) {
            rx_item = { {
}
((((((((*((((&raw mut (*(spcom_dev)).rx_list_head)) as *mut list_head))).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rx_buff_list) };
            list_del((((&raw mut (*(rx_item)).list)) as *mut list_head));
            spin_unlock_irqrestore((((&raw mut (*(spcom_dev)).rx_lock)) as *mut spinlock), flags);
            if (!(!(rx_item).is_null())) {
                {
                    { {
}
_printk(((b"\x013spcom:%s: empty entry in pending rx list\n\0".as_ptr()) as *const u8), ((b"spcom_signal_rx_done\0".as_ptr()) as *const u8)) };
                    ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: empty entry in pending rx list\n\0".as_ptr()) as *const u8), ((b"spcom_signal_rx_done\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
                }
                {
                    {
                        (1 as i32);
                        flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(spcom_dev)).rx_lock)) as *mut spinlock)));
                    }
                    {
                    }
                    {
                    }
                }
                continue '__kf_loop_1;
            }
            ch = (*(rx_item)).ch;
            hdr = (((*(rx_item)).rpmsg_rx_buf) as *mut spcom_msg_hdr);
            mutex_lock((((&raw mut (*(ch)).lock)) as *mut mutex));
            if (*(ch)).comm_role_undefined {
                (*(ch)).comm_role_undefined = ((0 as i32)) != 0;
                (*(ch)).is_server = ((1 as i32)) != 0;
                (*(ch)).txn_id = core::ptr::read_unaligned(((&raw mut (*(hdr)).txn_id)) as *const u32);
                {
                    (0 as i32);
                    ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ch [%s] first packet txn_id=%d, it is server\n\0".as_ptr()) as *const u8), ((b"spcom_signal_rx_done\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(ch)).name)) as *mut u8), (*(ch)).txn_id);
                }
            }
            if (*(ch)).rpmsg_abort {
                if !((*(ch)).rpmsg_rx_buf).is_null() {
                    {
                        (0 as i32);
                        ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ch [%s] rx aborted free %zd bytes\n\0".as_ptr()) as *const u8), ((b"spcom_signal_rx_done\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(ch)).name)) as *mut u8), (*(ch)).actual_rx_size);
                    }
                    kfree((((*(ch)).rpmsg_rx_buf) as *const core::ffi::c_void));
                    (*(ch)).actual_rx_size = (0 as u64);
                }
                break '__lbl_rx_aborted;
            }
            if !((*(ch)).rpmsg_rx_buf).is_null() {
                {
                    { {
}
_printk(((b"\x013spcom:%s: ch [%s] previous buffer not consumed %zd bytes\n\0".as_ptr()) as *const u8), ((b"spcom_signal_rx_done\0".as_ptr()) as *const u8), (((&raw mut (*(ch)).name)) as *mut u8), (*(ch)).actual_rx_size) };
                    ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ch [%s] previous buffer not consumed %zd bytes\n\0".as_ptr()) as *const u8), ((b"spcom_signal_rx_done\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(ch)).name)) as *mut u8), (*(ch)).actual_rx_size);
                }
                kfree((((*(ch)).rpmsg_rx_buf) as *const core::ffi::c_void));
                (*(ch)).rpmsg_rx_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                (*(ch)).actual_rx_size = (0 as u64);
            }
            if (((!((*(ch)).is_server))) && (((core::ptr::read_unaligned(((&raw mut (*(hdr)).txn_id)) as *const u32)) != ((*(ch)).txn_id)))) {
                {
                    { {
}
_printk(((b"\x013spcom:%s: ch [%s] client: rx dropped txn_id %d, ch->txn_id %d\n\0".as_ptr()) as *const u8), ((b"spcom_signal_rx_done\0".as_ptr()) as *const u8), (((&raw mut (*(ch)).name)) as *mut u8), core::ptr::read_unaligned(((&raw mut (*(hdr)).txn_id)) as *const u32), (*(ch)).txn_id) };
                    ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ch [%s] client: rx dropped txn_id %d, ch->txn_id %d\n\0".as_ptr()) as *const u8), ((b"spcom_signal_rx_done\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(ch)).name)) as *mut u8), core::ptr::read_unaligned(((&raw mut (*(hdr)).txn_id)) as *const u32), (*(ch)).txn_id);
                }
                break '__lbl_rx_aborted;
            }
            {
                (0 as i32);
                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ch[%s] rx txn_id %d, ch->txn_id %d, size=%d\n\0".as_ptr()) as *const u8), ((b"spcom_signal_rx_done\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(ch)).name)) as *mut u8), core::ptr::read_unaligned(((&raw mut (*(hdr)).txn_id)) as *const u32), (*(ch)).txn_id, (*(rx_item)).rx_buf_size);
            }
            (*(ch)).rpmsg_rx_buf = (*(rx_item)).rpmsg_rx_buf;
            (*(ch)).actual_rx_size = (((*(rx_item)).rx_buf_size) as u64);
            (*(ch)).rx_buf_txn_id = (*(ch)).txn_id;
            complete_all((((&raw mut (*(ch)).rx_done)) as *mut completion));
            mutex_unlock((((&raw mut (*(ch)).lock)) as *mut mutex));
            kfree(((rx_item) as *const core::ffi::c_void));
            {
                {
                    (1 as i32);
                    flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(spcom_dev)).rx_lock)) as *mut spinlock)));
                }
                {
                }
                {
                }
            }
        }
        spin_unlock_irqrestore((((&raw mut (*(spcom_dev)).rx_lock)) as *mut spinlock), flags);
        return;
    } // label: rx_aborted
    mutex_unlock((((&raw mut (*(ch)).lock)) as *mut mutex));
    kfree((((*(rx_item)).rpmsg_rx_buf) as *const core::ffi::c_void));
    kfree(((rx_item) as *const core::ffi::c_void));
}

// source line 3666
unsafe extern "C" fn spcom_rpdev_cb(mut rpdev: *mut rpmsg_device, mut data: *mut core::ffi::c_void, mut len: i32, mut r#priv: *mut core::ffi::c_void, mut src: u32) -> i32 {
    let mut ch: *mut spcom_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spcom_channel);
    static mut rpmsg_rx_consumer: work_struct = unsafe { { let mut __init: work_struct = core::mem::zeroed();
__init.data.counter = (((4503599625273344 as u64)) as i64);
__init.entry.next = (((&raw mut (rpmsg_rx_consumer).entry)) as *mut list_head);
__init.entry.prev = (((&raw mut (rpmsg_rx_consumer).entry)) as *mut list_head);
__init.func = Some(spcom_signal_rx_done);
__init } };
    let mut rx_item: *mut rx_buff_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rx_buff_list);
    let mut flags: u64 = 0 as u64;
    if (((!(!(rpdev).is_null()))) || ((!(!(data).is_null())))) {
        {
            { {
}
_printk(((b"\x013spcom:%s: rpdev or data is NULL\n\0".as_ptr()) as *const u8), ((b"spcom_rpdev_cb\0".as_ptr()) as *const u8)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: rpdev or data is NULL\n\0".as_ptr()) as *const u8), ((b"spcom_rpdev_cb\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ((22 as i32)).wrapping_neg();
    }
    ch = ((dev_get_drvdata((((((&raw mut (*(rpdev)).dev)) as *mut device)) as *const device))) as *mut spcom_channel);
    if (!(!(ch).is_null())) {
        {
            { {
}
_printk(((b"\x013spcom:%s: %s: invalid ch\n\0".as_ptr()) as *const u8), ((b"spcom_rpdev_cb\0".as_ptr()) as *const u8), (((&raw mut (*(ch)).name)) as *mut u8)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: %s: invalid ch\n\0".as_ptr()) as *const u8), ((b"spcom_rpdev_cb\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(ch)).name)) as *mut u8));
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((((len) > ((300 as i32)))) || (((len) <= ((0 as i32))))) {
        {
            { {
}
_printk(((b"\x013spcom:%s: got msg size %d, max allowed %d\n\0".as_ptr()) as *const u8), ((b"spcom_rpdev_cb\0".as_ptr()) as *const u8), len, (300 as i32)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: got msg size %d, max allowed %d\n\0".as_ptr()) as *const u8), ((b"spcom_rpdev_cb\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), len, (300 as i32));
        }
        return ((22 as i32)).wrapping_neg();
    }
    rx_item = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((40u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((40u64), (2080 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut rx_buff_list);
    if (!(!(rx_item).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(rx_item)).rpmsg_rx_buf = { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = kmemdup_noprof(((data) as *const core::ffi::c_void), ((len) as u64), (2080 as u32));
    {
    }
} else {
    _res = kmemdup_noprof(((data) as *const core::ffi::c_void), ((len) as u64), (2080 as u32));
}
_res } };
    if (!(!((*(rx_item)).rpmsg_rx_buf).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    (*(rx_item)).rx_buf_size = len;
    (*(rx_item)).ch = ch;
    pm_wakeup_ws_event((*(spcom_dev)).ws, (((2000 as i64)) as u32), ((1 as i32)) != 0);
    {
        (0 as i32);
        ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: %s:got new packet, wakeup requested\n\0".as_ptr()) as *const u8), ((b"spcom_rpdev_cb\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(ch)).name)) as *mut u8));
    }
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(spcom_dev)).rx_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    list_add((((&raw mut (*(rx_item)).list)) as *mut list_head), (((&raw mut (*(spcom_dev)).rx_list_head)) as *mut list_head));
    spin_unlock_irqrestore((((&raw mut (*(spcom_dev)).rx_lock)) as *mut spinlock), flags);
    schedule_work((((&raw mut (rpmsg_rx_consumer))) as *mut work_struct));
    return (0 as i32);
}

// source line 3712
unsafe extern "C" fn spcom_rpdev_probe(mut rpdev: *mut rpmsg_device) -> i32 {
    let mut name: *const u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *const u8);
    let mut ch: *mut spcom_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spcom_channel);
    if (!(!(rpdev).is_null())) {
        {
            { {
}
_printk(((b"\x013spcom:%s: rpdev is NULL\n\0".as_ptr()) as *const u8), ((b"spcom_rpdev_probe\0".as_ptr()) as *const u8)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: rpdev is NULL\n\0".as_ptr()) as *const u8), ((b"spcom_rpdev_probe\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ((22 as i32)).wrapping_neg();
    }
    name = (((((&raw mut ((*(rpdev)).id).name)) as *mut u8)) as *const u8);
    if (atomic_read((((((&raw mut (*(spcom_dev)).remove_in_progress)) as *mut atomic_t)) as *const atomic_t))) != 0 {
        {
            { {
}
_printk(((b"\x014spcom:%s: remove in progress, ignore rpmsg probe for ch %s\n\0".as_ptr()) as *const u8), ((b"spcom_rpdev_probe\0".as_ptr()) as *const u8), name) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: remove in progress, ignore rpmsg probe for ch %s\n\0".as_ptr()) as *const u8), ((b"spcom_rpdev_probe\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), name);
        }
        return (0 as i32);
    }
    {
        (0 as i32);
        ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: new channel %s rpmsg_device arrived\n\0".as_ptr()) as *const u8), ((b"spcom_rpdev_probe\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), name);
    }
    ch = spcom_find_channel_by_name(name);
    if (!(!(ch).is_null())) {
        {
            { {
}
_printk(((b"\x013spcom:%s: channel %s not found\n\0".as_ptr()) as *const u8), ((b"spcom_rpdev_probe\0".as_ptr()) as *const u8), name) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: channel %s not found\n\0".as_ptr()) as *const u8), ((b"spcom_rpdev_probe\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), name);
        }
        return ((19 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(ch)).lock)) as *mut mutex));
    (*(ch)).rpdev = rpdev;
    (*(ch)).rpmsg_abort = ((0 as i32)) != 0;
    (*(ch)).txn_id = (((305419896 as i32)) as u32);
    complete_all((((&raw mut (*(ch)).connect)) as *mut completion));
    mutex_unlock((((&raw mut (*(ch)).lock)) as *mut mutex));
    dev_set_drvdata((((&raw mut (*(rpdev)).dev)) as *mut device), ((ch) as *mut core::ffi::c_void));
    atomic_inc((((&raw mut (*(spcom_dev)).rpmsg_dev_count)) as *mut atomic_t));
    if ((atomic_read((((((&raw mut (*(spcom_dev)).rpmsg_dev_count)) as *mut atomic_t)) as *const atomic_t))) == ((1 as i32))) {
        {
            { {
}
_printk(((b"\x016spcom:%s: Signal link up\n\0".as_ptr()) as *const u8), ((b"spcom_rpdev_probe\0".as_ptr()) as *const u8)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: Signal link up\n\0".as_ptr()) as *const u8), ((b"spcom_rpdev_probe\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        complete_all((((&raw mut (*(spcom_dev)).rpmsg_state_change)) as *mut completion));
    }
    return (0 as i32);
}

// source line 3755
unsafe extern "C" fn spcom_rpdev_remove(mut rpdev: *mut rpmsg_device) {
    let mut ch: *mut spcom_channel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spcom_channel);
    let mut i: i32 = 0 as i32;
    if (!(!(rpdev).is_null())) {
        {
            { {
}
_printk(((b"\x013spcom:%s: rpdev is NULL\n\0".as_ptr()) as *const u8), ((b"spcom_rpdev_remove\0".as_ptr()) as *const u8)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: rpdev is NULL\n\0".as_ptr()) as *const u8), ((b"spcom_rpdev_remove\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return;
    }
    { {
}
_dev_info((((((&raw mut (*(rpdev)).dev)) as *mut device)) as *const device), ((b"rpmsg device %s removed\n\0".as_ptr()) as *const u8), (((&raw mut ((*(rpdev)).id).name)) as *mut u8));
 };
    ch = ((dev_get_drvdata((((((&raw mut (*(rpdev)).dev)) as *mut device)) as *const device))) as *mut spcom_channel);
    if (!(!(ch).is_null())) {
        {
            { {
}
_printk(((b"\x013spcom:%s: channel %s not found\n\0".as_ptr()) as *const u8), ((b"spcom_rpdev_remove\0".as_ptr()) as *const u8), (((&raw mut ((*(rpdev)).id).name)) as *mut u8)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: channel %s not found\n\0".as_ptr()) as *const u8), ((b"spcom_rpdev_remove\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut ((*(rpdev)).id).name)) as *mut u8));
        }
        return;
    }
    mutex_lock((((&raw mut (*(ch)).lock)) as *mut mutex));
    if ((strcmp((((((&raw mut (*(ch)).name)) as *mut u8)) as *const u8), ((b"sp_kernel\0".as_ptr()) as *const u8))) == ((0 as i32))) {
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < ((36 as u64)))) { break '__kf_loop_1; }
                if !(((*((((&raw mut (*(ch)).dmabuf_array)) as *mut dma_buf_info)).wrapping_offset((i) as isize))).handle).is_null() {
                    spcom_dmabuf_unlock((((((((&raw mut (*(ch)).dmabuf_array)) as *mut dma_buf_info)).wrapping_offset((i) as isize))) as *mut dma_buf_info), ((0 as i32)) != 0);
                }
            }
        }
    }
    (*(ch)).rpdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rpmsg_device);
    (*(ch)).rpmsg_abort = ((1 as i32)) != 0;
    (*(ch)).txn_id = (0 as u32);
    complete_all((((&raw mut (*(ch)).rx_done)) as *mut completion));
    mutex_unlock((((&raw mut (*(ch)).lock)) as *mut mutex));
    if atomic_dec_and_test((((&raw mut (*(spcom_dev)).rpmsg_dev_count)) as *mut atomic_t)) {
        {
            { {
}
_printk(((b"\x013spcom:%s: Signal link down\n\0".as_ptr()) as *const u8), ((b"spcom_rpdev_remove\0".as_ptr()) as *const u8)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: Signal link down\n\0".as_ptr()) as *const u8), ((b"spcom_rpdev_remove\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        complete_all((((&raw mut (*(spcom_dev)).rpmsg_state_change)) as *mut completion));
    }
}

// source line 3794
unsafe extern "C" fn spcom_register_rpmsg_drv(mut ch: *mut spcom_channel) -> i32 {
    let mut rpdrv: *mut rpmsg_driver = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rpmsg_driver);
    let mut r#match: *mut rpmsg_device_id = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rpmsg_device_id);
    let mut drv_name: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: i32 = 0 as i32;
    if !((*(ch)).rpdrv).is_null() {
        {
            { {
}
_printk(((b"\x013spcom:%s: ch:%s, rpmsg driver %s already registered\n\0".as_ptr()) as *const u8), ((b"spcom_register_rpmsg_drv\0".as_ptr()) as *const u8), (((&raw mut (*(ch)).name)) as *mut u8), (((&raw const (*((*((*(ch)).rpdrv)).id_table)).name)) as *const u8)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: ch:%s, rpmsg driver %s already registered\n\0".as_ptr()) as *const u8), ((b"spcom_register_rpmsg_drv\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(ch)).name)) as *mut u8), (((&raw const (*((*((*(ch)).rpdrv)).id_table)).name)) as *const u8));
        }
        return ((19 as i32)).wrapping_neg();
    }
    rpdrv = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((192u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((192u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut rpmsg_driver);
    if (!(!(rpdrv).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    r#match = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((80 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((80 as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut rpmsg_device_id);
    if (!(!(r#match).is_null())) {
        kfree(((rpdrv) as *const core::ffi::c_void));
        return ((12 as i32)).wrapping_neg();
    }
    snprintf((((&raw mut (*(r#match)).name)) as *mut u8), (((32 as i32)) as u64), ((b"%s\0".as_ptr()) as *const u8), (((&raw mut (*(ch)).name)) as *mut u8));
    drv_name = kasprintf((3264 as u32), ((b"%s_%s\0".as_ptr()) as *const u8), ((b"spcom_rpmsg_drv\0".as_ptr()) as *mut u8), (((&raw mut (*(ch)).name)) as *mut u8));
    if (!(!(drv_name).is_null())) {
        {
            { {
}
_printk(((b"\x013spcom:%s: can't allocate drv_name for %s\n\0".as_ptr()) as *const u8), ((b"spcom_register_rpmsg_drv\0".as_ptr()) as *const u8), (((&raw mut (*(ch)).name)) as *mut u8)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: can't allocate drv_name for %s\n\0".as_ptr()) as *const u8), ((b"spcom_register_rpmsg_drv\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(ch)).name)) as *mut u8));
        }
        kfree(((rpdrv) as *const core::ffi::c_void));
        kfree(((r#match) as *const core::ffi::c_void));
        return ((12 as i32)).wrapping_neg();
    }
    (*(rpdrv)).probe = Some(spcom_rpdev_probe);
    (*(rpdrv)).remove = Some(spcom_rpdev_remove);
    (*(rpdrv)).callback = Some(spcom_rpdev_cb);
    (*(rpdrv)).id_table = ((r#match) as *const rpmsg_device_id);
    ((*(rpdrv)).drv).name = ((drv_name) as *const u8);
    ret = __register_rpmsg_driver(rpdrv, (((&raw mut (__this_module))) as *mut module));
    if (ret) != 0 {
        {
            { {
}
_printk(((b"\x013spcom:%s: can't register rpmsg_driver for %s\n\0".as_ptr()) as *const u8), ((b"spcom_register_rpmsg_drv\0".as_ptr()) as *const u8), (((&raw mut (*(ch)).name)) as *mut u8)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: can't register rpmsg_driver for %s\n\0".as_ptr()) as *const u8), ((b"spcom_register_rpmsg_drv\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), (((&raw mut (*(ch)).name)) as *mut u8));
        }
        kfree(((rpdrv) as *const core::ffi::c_void));
        kfree(((r#match) as *const core::ffi::c_void));
        kfree(((drv_name) as *const core::ffi::c_void));
        return ret;
    }
    mutex_lock((((&raw mut (*(ch)).lock)) as *mut mutex));
    (*(ch)).rpdrv = rpdrv;
    (*(ch)).rpmsg_abort = ((0 as i32)) != 0;
    mutex_unlock((((&raw mut (*(ch)).lock)) as *mut mutex));
    return (0 as i32);
}

// source line 3848
unsafe extern "C" fn spcom_unregister_rpmsg_drv(mut ch: *mut spcom_channel) -> i32 {
    if (!(!((*(ch)).rpdrv).is_null())) {
        {
            { {
}
_printk(((b"\x013spcom:%s: rpdev is NULL, can't unregister rpmsg drv\n\0".as_ptr()) as *const u8), ((b"spcom_unregister_rpmsg_drv\0".as_ptr()) as *const u8)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: rpdev is NULL, can't unregister rpmsg drv\n\0".as_ptr()) as *const u8), ((b"spcom_unregister_rpmsg_drv\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ((19 as i32)).wrapping_neg();
    }
    unregister_rpmsg_driver((*(ch)).rpdrv);
    mutex_lock((((&raw mut (*(ch)).lock)) as *mut mutex));
    kfree(((((*((*(ch)).rpdrv)).drv).name) as *const core::ffi::c_void));
    kfree((((((*((*(ch)).rpdrv)).id_table) as *mut core::ffi::c_void)) as *const core::ffi::c_void));
    kfree((((*(ch)).rpdrv) as *const core::ffi::c_void));
    (*(ch)).rpdrv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rpmsg_driver);
    (*(ch)).rpmsg_abort = ((1 as i32)) != 0;
    mutex_unlock((((&raw mut (*(ch)).lock)) as *mut mutex));
    return (0 as i32);
}

// source line 3866
unsafe extern "C" fn spcom_probe(mut pdev: *mut platform_device) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut dev: *mut spcom_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spcom_device);
    let mut np: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut prop: *mut property = (core::ptr::null_mut::<core::ffi::c_void>() as *mut property);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__1: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_fail_while_chardev_reg: {
        '__lbl_fail_reg_chardev: {
            dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spcom_device);
            if (!(!(pdev).is_null())) {
                { {
}
_printk(((b"\x013spcom:%s: invalid pdev\n\0".as_ptr()) as *const u8), ((b"spcom_probe\0".as_ptr()) as *const u8)) };
                return ((19 as i32)).wrapping_neg();
            }
            np = ((*(pdev)).dev).of_node;
            if (!(!(np).is_null())) {
                { {
}
_printk(((b"\x013spcom:%s: invalid DT node\n\0".as_ptr()) as *const u8), ((b"spcom_probe\0".as_ptr()) as *const u8)) };
                return ((22 as i32)).wrapping_neg();
            }
            prop = of_find_property(((np) as *const device_node), ((b"qcom,rproc-handle\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32));
            if (!(!(prop).is_null())) {
                {
                    { {
}
_printk(((b"\x013spcom:%s: can't find qcom,rproc-hable property\0".as_ptr()) as *const u8), ((b"spcom_probe\0".as_ptr()) as *const u8)) };
                    ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: can't find qcom,rproc-hable property\0".as_ptr()) as *const u8), ((b"spcom_probe\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
                }
                return ((22 as i32)).wrapping_neg();
            }
            dev = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((57120u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((57120u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut spcom_device);
            if ((dev) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut spcom_device))) {
                return ((12 as i32)).wrapping_neg();
            }
            spcom_dev = dev;
            (*(spcom_dev)).pdev = pdev;
            (*(spcom_dev)).rproc_prop = prop;
            (*(spcom_dev)).chdev_count = (((1 as i32)) as u32);
            {
                __mutex_init((((&raw mut (*(spcom_dev)).chdev_count_lock)) as *mut mutex), ((b"&spcom_dev->chdev_count_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
            }
            init_completion((((&raw mut (*(spcom_dev)).rpmsg_state_change)) as *mut completion));
            atomic_set((((&raw mut (*(spcom_dev)).rpmsg_dev_count)) as *mut atomic_t), (0 as i32));
            atomic_set((((&raw mut (*(spcom_dev)).remove_in_progress)) as *mut atomic_t), (0 as i32));
            INIT_LIST_HEAD((((&raw mut (*(spcom_dev)).rx_list_head)) as *mut list_head));
            {
                spinlock_check((((&raw mut (*(spcom_dev)).rx_lock)) as *mut spinlock));
                (*((((&raw mut (*(spcom_dev)).rx_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
            }
            (*(spcom_dev)).nvm_ion_fd = ((1 as i32)).wrapping_neg();
            (*(spcom_dev)).rmb_error = (0 as u32);
            {
                __mutex_init((((&raw mut (*(spcom_dev)).ch_list_lock)) as *mut mutex), ((b"&spcom_dev->ch_list_lock\0".as_ptr()) as *const u8), (((&raw mut (__key__1))) as *mut lock_class_key));
            }
            (*(spcom_dev)).ws = wakeup_source_register((((&raw mut (*((*(spcom_dev)).pdev)).dev)) as *mut device), ((b"spcom_wakeup\0".as_ptr()) as *const u8));
            if (!(!((*(spcom_dev)).ws).is_null())) {
                { {
}
_printk(((b"\x013spcom:%s: failed to register wakeup source\n\0".as_ptr()) as *const u8), ((b"spcom_probe\0".as_ptr()) as *const u8)) };
                ret = ((12 as i32)).wrapping_neg();
                break '__lbl_fail_while_chardev_reg;
            }
            ret = spcom_register_chardev();
            if (ret) != 0 {
                { {
}
_printk(((b"\x013spcom:%s: create character device failed\n\0".as_ptr()) as *const u8), ((b"spcom_probe\0".as_ptr()) as *const u8)) };
                break '__lbl_fail_while_chardev_reg;
            }
            ret = spcom_parse_dt(np);
            if ((ret) < ((0 as i32))) {
                break '__lbl_fail_reg_chardev;
            }
            if of_property_read_bool(((np) as *const device_node), ((b"qcom,boot-enabled\0".as_ptr()) as *const u8)) {
                atomic_set((((&raw mut (*(dev)).subsys_req)) as *mut atomic_t), (1 as i32));
            }
            ret = spcom_create_predefined_channels_chardev();
            if ((ret) < ((0 as i32))) {
                { {
}
_printk(((b"\x013spcom:%s: create character device failed (%d)\n\0".as_ptr()) as *const u8), ((b"spcom_probe\0".as_ptr()) as *const u8), ret) };
                break '__lbl_fail_reg_chardev;
            }
            spcom_ipc_log_context = ipc_log_context_create((10 as i32), ((b"spcom\0".as_ptr()) as *const u8), (0 as u32));
            if (!(!(spcom_ipc_log_context).is_null())) {
                { {
}
_printk(((b"\x013spcom:%s: Unable to create IPC log context\n\0".as_ptr()) as *const u8), ((b"spcom_probe\0".as_ptr()) as *const u8)) };
            }
            {
                { {
}
_printk(((b"\x016spcom:%s: Driver Initialization completed ok\n\0".as_ptr()) as *const u8), ((b"spcom_probe\0".as_ptr()) as *const u8)) };
                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: Driver Initialization completed ok\n\0".as_ptr()) as *const u8), ((b"spcom_probe\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
            }
            return (0 as i32);
        } // label: fail_reg_chardev
        { {
}
_printk(((b"\x013spcom:%s: failed to init driver\n\0".as_ptr()) as *const u8), ((b"spcom_probe\0".as_ptr()) as *const u8)) };
        spcom_unregister_chrdev();
    } // label: fail_while_chardev_reg
    kfree(((dev) as *const core::ffi::c_void));
    spcom_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spcom_device);
    return ((19 as i32)).wrapping_neg();
    0 as i32
}

// source line 3958
unsafe extern "C" fn spcom_remove(mut pdev: *mut platform_device) {
    let mut ret: i32 = 0 as i32;
    let mut rx_item: *mut rx_buff_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rx_buff_list);
    let mut flags: u64 = 0 as u64;
    let mut i: i32 = 0 as i32;
    atomic_inc((((&raw mut (*(spcom_dev)).remove_in_progress)) as *mut atomic_t));
    if !((*(spcom_dev)).spss_rproc).is_null() {
        {
            { {
}
_printk(((b"\x016spcom:%s: shutdown spss\n\0".as_ptr()) as *const u8), ((b"spcom_remove\0".as_ptr()) as *const u8)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: shutdown spss\n\0".as_ptr()) as *const u8), ((b"spcom_remove\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        rproc_shutdown((*(spcom_dev)).spss_rproc);
        (*(spcom_dev)).spss_rproc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rproc);
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((32 as i32)))) { break '__kf_loop_1; }
            let mut name: *const u8 = (((((&raw mut ((*((((&raw mut (*(spcom_dev)).channels)) as *mut spcom_channel)).wrapping_offset((i) as isize))).name)) as *mut u8)) as *const u8);
            if (((((*(name).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((0 as i32))) {
                break '__kf_loop_1;
            }
            ret = spcom_destroy_channel_chardev(name);
            if (ret) != 0 {
                {
                    { {
}
_printk(((b"\x013spcom:%s: failed to destroy chardev [%s], ret [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_remove\0".as_ptr()) as *const u8), name, ret) };
                    ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: failed to destroy chardev [%s], ret [%d]\n\0".as_ptr()) as *const u8), ((b"spcom_remove\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), name, ret);
                }
                return;
            }
            {
                (0 as i32);
                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: destroyed channel %s\0".as_ptr()) as *const u8), ((b"spcom_remove\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), name);
            }
        }
    }
    spcom_unregister_chrdev();
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(spcom_dev)).rx_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    '__kf_loop_2: while (!((list_empty((((((&raw mut (*(spcom_dev)).rx_list_head)) as *mut list_head)) as *const list_head))) != 0)) {
        rx_item = { {
}
((((((((*((((&raw mut (*(spcom_dev)).rx_list_head)) as *mut list_head))).prev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut rx_buff_list) };
        list_del((((&raw mut (*(rx_item)).list)) as *mut list_head));
        if (!(!(rx_item).is_null())) {
            {
                { {
}
_printk(((b"\x013spcom:%s: empty entry in pending rx list\n\0".as_ptr()) as *const u8), ((b"spcom_remove\0".as_ptr()) as *const u8)) };
                ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: empty entry in pending rx list\n\0".as_ptr()) as *const u8), ((b"spcom_remove\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
            }
            {
                {
                    (1 as i32);
                    flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(spcom_dev)).rx_lock)) as *mut spinlock)));
                }
                {
                }
                {
                }
            }
            continue '__kf_loop_2;
        }
        kfree(((rx_item) as *const core::ffi::c_void));
    }
    spin_unlock_irqrestore((((&raw mut (*(spcom_dev)).rx_lock)) as *mut spinlock), flags);
    wakeup_source_unregister((*(spcom_dev)).ws);
    if !(spcom_ipc_log_context).is_null() {
        ipc_log_context_destroy(spcom_ipc_log_context);
    }
    kfree(((spcom_dev) as *const core::ffi::c_void));
    spcom_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spcom_device);
    { {
}
_printk(((b"\x016spcom:%s: successfully released all module resources\n\0".as_ptr()) as *const u8), ((b"spcom_remove\0".as_ptr()) as *const u8)) };
}

// source line 4017
unsafe extern "C" fn spcom_release_all_channels_of_process(mut pid: u32) {
    let mut i: u32 = 0 as u32;
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((32 as i32)) as u32)))) { break '__kf_loop_1; }
            let mut ch: *mut spcom_channel = (((((((&raw mut (*(spcom_dev)).channels)) as *mut spcom_channel)).wrapping_offset((i) as isize))) as *mut spcom_channel);
            if (((((*((((&raw mut (*(ch)).name)) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) != ((0 as i32))) {
                let mut j: u32 = 0 as u32;
                {
                    j = (0 as u32);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((j) < ((((5 as i32)) as u32)))) { break '__kf_loop_2; }
                        if (((*((((&raw mut (*(ch)).pid)) as *mut u32)).wrapping_offset((j) as isize))) == (pid)) {
                            mutex_lock((((&raw mut (*(ch)).lock)) as *mut mutex));
                            spcom_channel_deinit_locked(ch, pid);
                            mutex_unlock((((&raw mut (*(ch)).lock)) as *mut mutex));
                            break '__kf_loop_2;
                        }
                    }
                }
            }
        }
    }
}

// source line 4045
unsafe extern "C" fn spom_control_channel_add_client(mut pid: u32) -> i32 {
    let mut i: u32 = 0 as u32;
    let mut free_index: i32 = 0 as i32;
    let mut ch_info: *mut spcom_control_channel_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut spcom_control_channel_info);
    mutex_lock((((&raw mut (*(spcom_dev)).ch_list_lock)) as *mut mutex));
    {
        { { let __v: u32 = (0 as u32); i = __v; __v }; { let __v: i32 = ((1 as i32)).wrapping_neg(); free_index = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((32 as i32)) as u32)))) { break '__kf_loop_1; }
            ch_info = (((((((&raw mut (*(spcom_dev)).control_channels)) as *mut spcom_control_channel_info)).wrapping_offset((i) as isize))) as *mut spcom_control_channel_info);
            if (((*(ch_info)).pid) == (pid)) {
                { let __lp = ((&raw mut (*(ch_info)).ref_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                {
                    (0 as i32);
                    ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: Control channel for pid %u already exists, ref_cnt=%u\n\0".as_ptr()) as *const u8), ((b"spom_control_channel_add_client\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), pid, (*(ch_info)).ref_cnt);
                }
                mutex_unlock((((&raw mut (*(spcom_dev)).ch_list_lock)) as *mut mutex));
                return (0 as i32);
            }
            if ((((free_index) < ((0 as i32)))) && ((((*(ch_info)).pid) == ((0 as u32))))) {
                free_index = ((i) as i32);
            }
        }
    }
    if ((free_index) < ((0 as i32))) {
        mutex_unlock((((&raw mut (*(spcom_dev)).ch_list_lock)) as *mut mutex));
        {
            { {
}
_printk(((b"\x013spcom:%s: Too many open control channels\n\0".as_ptr()) as *const u8), ((b"spom_control_channel_add_client\0".as_ptr()) as *const u8)) };
            ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: Too many open control channels\n\0".as_ptr()) as *const u8), ((b"spom_control_channel_add_client\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
        }
        return ((24 as i32)).wrapping_neg();
    }
    ch_info = (((((((&raw mut (*(spcom_dev)).control_channels)) as *mut spcom_control_channel_info)).wrapping_offset((free_index) as isize))) as *mut spcom_control_channel_info);
    (*(ch_info)).pid = pid;
    (*(ch_info)).ref_cnt = (((1 as i32)) as u32);
    {
        (0 as i32);
        ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: Add pid %u at index %u\n\0".as_ptr()) as *const u8), ((b"spom_control_channel_add_client\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), pid, free_index);
    }
    mutex_unlock((((&raw mut (*(spcom_dev)).ch_list_lock)) as *mut mutex));
    return (0 as i32);
}

// source line 4089
unsafe extern "C" fn spom_control_channel_remove_client(mut pid: u32) -> i32 {
    let mut i: u32 = 0 as u32;
    let mut ret: i32 = ((3 as i32)).wrapping_neg();
    mutex_lock((((&raw mut (*(spcom_dev)).ch_list_lock)) as *mut mutex));
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((32 as i32)) as u32)))) { break '__kf_loop_1; }
            let mut ch_info: *mut spcom_control_channel_info = (((((((&raw mut (*(spcom_dev)).control_channels)) as *mut spcom_control_channel_info)).wrapping_offset((i) as isize))) as *mut spcom_control_channel_info);
            if (((*(ch_info)).pid) == (pid)) {
                { let __lp = ((&raw mut (*(ch_info)).ref_cnt)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                {
                    (0 as i32);
                    ipc_log_string(spcom_ipc_log_context, ((b"%sspcom:%s: Remove pid %u from index %u, ref_cnt=%u\n\0".as_ptr()) as *const u8), ((b"spom_control_channel_remove_client\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8), pid, i, (*(ch_info)).ref_cnt);
                }
                if (((*(ch_info)).ref_cnt) == ((0 as u32))) {
                    (*(ch_info)).pid = (0 as u32);
                    spcom_release_all_channels_of_process(pid);
                }
                ret = (0 as i32);
                break '__kf_loop_1;
            }
        }
    }
    mutex_unlock((((&raw mut (*(spcom_dev)).ch_list_lock)) as *mut mutex));
    return ret;
}

// source line 34
#[unsafe(no_mangle)]
#[unsafe(link_section = ".init.text")]
unsafe extern "C" fn spcom_driver_init() -> i32 {
    return __platform_driver_register((((&raw mut (spcom_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"spcom\0".as_ptr()) as *const u8));
}

// source line 42
#[unsafe(no_mangle)]
#[unsafe(link_section = ".exit.text")]
unsafe extern "C" fn spcom_driver_exit() {
    platform_driver_unregister((((&raw mut (spcom_driver))) as *mut platform_driver));
}

