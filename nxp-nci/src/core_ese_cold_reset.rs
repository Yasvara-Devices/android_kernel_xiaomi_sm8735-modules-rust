// ===========================================================================
// LAYER 1: Module Core Logic — ese_cold_reset
// Source: nxp/opensource/driver/nfc/ese_cold_reset.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 22
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nfc_ese_pwr(mut nfc_dev: *mut nfc_dev, mut arg: u64) -> i32 {
    let mut ret: i32 = (0 as i32);
    if ((arg) == ((0 as u64))) {
        (*(nfc_dev)).nfc_ven_enabled = (gpio_get_value((((*(nfc_dev)).configs).gpio).ven)) != 0;
        if (!((*(nfc_dev)).nfc_ven_enabled)) {
            (0 as i32);
            gpio_set_ven(nfc_dev, (1 as i32));
        } else {
            (0 as i32);
        }
        (*(nfc_dev)).is_ese_session_active = ((1 as i32)) != 0;
    } else {
        if ((arg) == ((((1 as i32)) as u64))) {
            if (!((*(nfc_dev)).nfc_ven_enabled)) {
                (0 as i32);
                gpio_set_ven(nfc_dev, (0 as i32));
            } else {
                (0 as i32);
            }
            (*(nfc_dev)).is_ese_session_active = ((0 as i32)) != 0;
        } else {
            if ((arg) == ((((2 as i32)) as u64))) {
                ret = gpio_get_value((((*(nfc_dev)).configs).gpio).ven);
            } else {
                { {
}
_printk(((b"\x013%s bad arg %lu\n\0".as_ptr()) as *const u8), ((b"nfc_ese_pwr\0".as_ptr()) as *const u8), arg) };
                ret = ((515 as i32)).wrapping_neg();
            }
        }
    }
    return ret;
}

// source line 72
unsafe extern "C" fn send_ese_cmd(mut nfc_dev: *mut nfc_dev) -> i32 {
    let mut ret: i32 = 0 as i32;
    if (((((*(nfc_dev)).nfc_state) as i32)) == ((1 as i32))) {
        { {
}
_dev_err((((*(nfc_dev)).nfc_device) as *const device), ((b"cannot send ese cmd as FW download is in-progress\n\0".as_ptr()) as *const u8));
 };
        return ((16 as i32)).wrapping_neg();
    }
    if (!((gpio_get_value((((*(nfc_dev)).configs).gpio).ven)) != 0)) {
        { {
}
_dev_err((((*(nfc_dev)).nfc_device) as *const device), ((b"cannot send ese cmd as NFCC powered off\n\0".as_ptr()) as *const u8));
 };
        return ((19 as i32)).wrapping_neg();
    }
    if ((((*(nfc_dev)).cold_reset).cmd_buf) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
        return ((14 as i32)).wrapping_neg();
    }
    ret = (((*(nfc_dev)).nfc_write).unwrap_unchecked())(nfc_dev, ((((*(nfc_dev)).cold_reset).cmd_buf) as *const u8), ((((*(nfc_dev)).cold_reset).cmd_len) as u64), (3 as i32));
    if ((ret) <= ((0 as i32))) {
        { {
}
_dev_err((((*(nfc_dev)).nfc_device) as *const device), ((b"%s: write failed after max retry, ret %d\n\0".as_ptr()) as *const u8), ((b"send_ese_cmd\0".as_ptr()) as *const u8), ret);
 };
    }
    return ret;
}

// source line 107
#[unsafe(no_mangle)]
pub unsafe extern "C" fn read_cold_reset_rsp(mut nfc_dev: *mut nfc_dev, mut header: *mut u8) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut cold_rst: *mut cold_reset = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cold_reset);
    let mut rsp_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_error: {
        ret = ((1 as i32)).wrapping_neg();
        cold_rst = (((&raw mut (*(nfc_dev)).cold_reset)) as *mut cold_reset);
        rsp_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        if (((((*(cold_rst)).rsp_len) as i32)) < ((4 as i32))) {
            { {
}
_dev_err((((*(nfc_dev)).nfc_device) as *const device), ((b"%s: received cold reset rsp buffer length is invalid \n\0".as_ptr()) as *const u8), ((b"read_cold_reset_rsp\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        rsp_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((*(cold_rst)).rsp_len) as u64), (3265 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((*(cold_rst)).rsp_len) as u64), (3265 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (!(!(rsp_buf).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        if (((!((*(cold_rst)).is_nfc_enabled))) && ((((((*(nfc_dev)).interface) as i32)) == ((0 as i32))))) {
            ret = i2c_master_recv(((((*(nfc_dev)).i2c_dev).client) as *const i2c_client), rsp_buf, (3 as i32));
            if ((ret) <= ((0 as i32))) {
                { {
}
_dev_err((((*(nfc_dev)).nfc_device) as *const device), ((b"%s: failure to read cold reset rsp header\n\0".as_ptr()) as *const u8), ((b"read_cold_reset_rsp\0".as_ptr()) as *const u8));
 };
                ret = ((5 as i32)).wrapping_neg();
                break '__lbl_error;
            }
            if (((((!(((((((*(rsp_buf).wrapping_offset(((0 as i32)) as isize))) as i32)) & ((64 as i32)))) != 0))) || ((!(!((*(cold_rst)).cmd_buf).is_null()))))) || ((((((*(rsp_buf).wrapping_offset(((1 as i32)) as isize))) as i32)) != ((((*((*(cold_rst)).cmd_buf).wrapping_offset(((1 as i32)) as isize))) as i32))))) {
                { {
}
_dev_err((((*(nfc_dev)).nfc_device) as *const device), ((b"%s: - invalid cold reset response 0x%x 0x%x\n\0".as_ptr()) as *const u8), ((b"read_cold_reset_rsp\0".as_ptr()) as *const u8), (((*(rsp_buf).wrapping_offset(((0 as i32)) as isize))) as i32), (((*(rsp_buf).wrapping_offset(((1 as i32)) as isize))) as i32));
 };
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_error;
            }
        } else {
            if !(header).is_null() {
                memcpy(((rsp_buf) as *mut core::ffi::c_void), ((header) as *const core::ffi::c_void), (((3 as i32)) as u64));
            } else {
                { {
}
_dev_err((((*(nfc_dev)).nfc_device) as *const device), ((b"%s: - invalid or NULL header\n\0".as_ptr()) as *const u8), ((b"read_cold_reset_rsp\0".as_ptr()) as *const u8));
 };
                ret = ((22 as i32)).wrapping_neg();
                break '__lbl_error;
            }
        }
        if (((((3 as i32)).wrapping_add((((*(rsp_buf).wrapping_offset(((2 as i32)) as isize))) as i32)))) > ((((*(cold_rst)).rsp_len) as i32))) {
            { {
}
_dev_err((((*(nfc_dev)).nfc_device) as *const device), ((b"%s: - no space for cold_reset resp\n\0".as_ptr()) as *const u8), ((b"read_cold_reset_rsp\0".as_ptr()) as *const u8));
 };
            ret = ((12 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        if (((((*(nfc_dev)).interface) as i32)) == ((0 as i32))) {
            ret = (((*(nfc_dev)).nfc_read).unwrap_unchecked())(nfc_dev, ((((rsp_buf).wrapping_offset(((3 as i32)) as isize))) as *mut u8), (((*(rsp_buf).wrapping_offset(((2 as i32)) as isize))) as u64), (2000 as i32));
            if ((ret) <= ((0 as i32))) {
                { {
}
_dev_err((((*(nfc_dev)).nfc_device) as *const device), ((b"%s: failure to read cold reset rsp payload\n\0".as_ptr()) as *const u8), ((b"read_cold_reset_rsp\0".as_ptr()) as *const u8));
 };
                ret = ((5 as i32)).wrapping_neg();
                break '__lbl_error;
            }
            ret = (({ let __lp = ((&raw mut (*(cold_rst)).status)) as *mut u8; let __v: u8 = (*(rsp_buf).wrapping_offset(((3 as i32)) as isize)); *__lp = __v; __v }) as i32);
            (0 as i32);
        }
    } // label: error
    kfree(((rsp_buf) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 203
#[unsafe(no_mangle)]
pub unsafe extern "C" fn ese_cold_reset_ioctl(mut nfc_dev: *mut nfc_dev, mut arg: u64) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut ioctl_arg: ese_ioctl_arg = core::mem::zeroed::<ese_ioctl_arg>();
    let mut cold_reset_arg: *mut ese_cold_reset_arg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ese_cold_reset_arg);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut __ret: i32 = 0 as i32;
    let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__5: i64 = 0 as i64;
    let mut __int: i64 = 0 as i64;
    let mut __ret__6: i32 = 0 as i32;
    let mut __wq_entry__7: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
    let mut __ret__8: i64 = 0 as i64;
    let mut __int__9: i64 = 0 as i64;
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                cold_reset_arg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ese_cold_reset_arg);
                if (!((arg) != 0)) {
                    { {
}
_dev_err((((*(nfc_dev)).nfc_device) as *const device), ((b"arg is invalid\n\0".as_ptr()) as *const u8));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                ret = ((copy_from_user((((((&raw mut (ioctl_arg))) as *mut ese_ioctl_arg)) as *mut core::ffi::c_void), ((arg) as *const core::ffi::c_void), (16u64))) as i32);
                if (ret) != 0 {
                    { {
}
_dev_err((((*(nfc_dev)).nfc_device) as *const device), ((b"ese ioctl arg copy from user failed\n\0".as_ptr()) as *const u8));
 };
                    return ((14 as i32)).wrapping_neg();
                }
                cold_reset_arg = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((4u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut ese_cold_reset_arg);
                if (!(!(cold_reset_arg).is_null())) {
                    return ((12 as i32)).wrapping_neg();
                }
                mutex_lock((((&raw mut (*(nfc_dev)).write_mutex)) as *mut mutex));
                ret = copy_struct_from_user(((cold_reset_arg) as *mut core::ffi::c_void), (4u64), (({ (1 as i32);
(((ioctl_arg).buf) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (4u64));
                if (ret) != 0 {
                    { {
}
_dev_err((((*(nfc_dev)).nfc_device) as *const device), ((b"ese ioctl arg buffer copy from user failed\n\0".as_ptr()) as *const u8));
 };
                    ret = ((14 as i32)).wrapping_neg();
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                let __kf_sw_s_1: usize = match (((((*(cold_reset_arg)).sub_cmd) as i32)) as i128) {
                    0 => 0,
                    1 => 1,
                    2 => 2,
                    _ => 3,
                };
                '__kf_sw_1: {
                    if __kf_sw_s_1 <= 0 {
                        if (((((((*(nfc_dev)).cold_reset).is_crp_en) as i32)) != 0) && ((((((*(cold_reset_arg)).src) as i32)) != (((((*(nfc_dev)).cold_reset).last_src_ese_prot) as i32))))) {
                            { {
}
_dev_err((((*(nfc_dev)).nfc_device) as *const device), ((b"cold reset from %d denied, protection is on\n\0".as_ptr()) as *const u8), (((*(cold_reset_arg)).src) as i32));
 };
                            ret = ((13 as i32)).wrapping_neg();
                            __kforge_lbl = 1; continue '__kforge_sm;
                        }
                        ((*(nfc_dev)).cold_reset).cmd_buf = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof((((3 as i32)) as u64), (3265 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof((((3 as i32)) as u64), (3265 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut u8);
                        if (!(!(((*(nfc_dev)).cold_reset).cmd_buf).is_null())) {
                            ret = ((12 as i32)).wrapping_neg();
                            __kforge_lbl = 1; continue '__kforge_sm;
                        }
                        (*(((*(nfc_dev)).cold_reset).cmd_buf).wrapping_offset(((0 as i32)) as isize)) = (((47 as i32)) as u8);
                        (*(((*(nfc_dev)).cold_reset).cmd_buf).wrapping_offset(((1 as i32)) as isize)) = (((30 as i32)) as u8);
                        (*(((*(nfc_dev)).cold_reset).cmd_buf).wrapping_offset(((2 as i32)) as isize)) = (0 as u8);
                        ((*(nfc_dev)).cold_reset).cmd_len = (((3 as i32)) as u16);
                        ((*(nfc_dev)).cold_reset).rsp_len = (((4 as i32)) as u16);
                        break '__kf_sw_1;
                    }
                    if __kf_sw_s_1 <= 1 {
                        if ((*(nfc_dev)).cold_reset).is_crp_en {
                            if (((((*(cold_reset_arg)).src) as i32)) != (((((*(nfc_dev)).cold_reset).last_src_ese_prot) as i32))) {
                                { {
}
_dev_err((((*(nfc_dev)).nfc_device) as *const device), ((b"ese protection enable denied\n\0".as_ptr()) as *const u8));
 };
                                ret = ((13 as i32)).wrapping_neg();
                                __kforge_lbl = 1; continue '__kforge_sm;
                            }
                            { {
}
_printk(((b"\x014ese protection already enabled\n\0".as_ptr()) as *const u8)) };
                            ret = (0 as i32);
                            __kforge_lbl = 1; continue '__kforge_sm;
                        }
                    }
                    if __kf_sw_s_1 <= 2 {
                        if (((((((*(nfc_dev)).cold_reset).is_crp_en) as i32)) != 0) && ((((((*(cold_reset_arg)).src) as i32)) != (((((*(nfc_dev)).cold_reset).last_src_ese_prot) as i32))))) {
                            { {
}
_printk(((b"\x013ese cold reset protection disable denied\n\0".as_ptr()) as *const u8)) };
                            ret = ((13 as i32)).wrapping_neg();
                            __kforge_lbl = 1; continue '__kforge_sm;
                        }
                        ((*(nfc_dev)).cold_reset).cmd_buf = (({ { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = _kzalloc_noprof((((4 as i32)) as u64), (3265 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__3 = _kzalloc_noprof((((4 as i32)) as u64), (3265 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__3 } }) as *mut u8);
                        if (!(!(((*(nfc_dev)).cold_reset).cmd_buf).is_null())) {
                            ret = ((12 as i32)).wrapping_neg();
                            __kforge_lbl = 1; continue '__kforge_sm;
                        }
                        (*(((*(nfc_dev)).cold_reset).cmd_buf).wrapping_offset(((0 as i32)) as isize)) = (((47 as i32)) as u8);
                        (*(((*(nfc_dev)).cold_reset).cmd_buf).wrapping_offset(((1 as i32)) as isize)) = (((31 as i32)) as u8);
                        (*(((*(nfc_dev)).cold_reset).cmd_buf).wrapping_offset(((2 as i32)) as isize)) = (((1 as i32)) as u8);
                        ((*(nfc_dev)).cold_reset).cmd_len = (((4 as i32)) as u16);
                        ((*(nfc_dev)).cold_reset).rsp_len = (((4 as i32)) as u16);
                        if (((((*(cold_reset_arg)).sub_cmd) as i32)) == ((1 as i32))) {
                            (*(((*(nfc_dev)).cold_reset).cmd_buf).wrapping_offset(((3 as i32)) as isize)) = (((1 as i32)) as u8);
                        } else {
                            (*(((*(nfc_dev)).cold_reset).cmd_buf).wrapping_offset(((3 as i32)) as isize)) = (0 as u8);
                        }
                        break '__kf_sw_1;
                    }
                    if __kf_sw_s_1 <= 3 {
                        { {
}
_printk(((b"\x013%s invalid ese ioctl sub cmd %d\n\0".as_ptr()) as *const u8), ((b"ese_cold_reset_ioctl\0".as_ptr()) as *const u8), (((*(cold_reset_arg)).sub_cmd) as i32)) };
                        ret = ((515 as i32)).wrapping_neg();
                        __kforge_lbl = 1; continue '__kforge_sm;
                    }
                }
                (0 as i32);
                ret = send_ese_cmd(nfc_dev);
                if ((ret) <= ((0 as i32))) {
                    { {
}
_printk(((b"\x013failed to send ese command\n\0".as_ptr()) as *const u8)) };
                    __kforge_lbl = 1; continue '__kforge_sm;
                }
                ((*(nfc_dev)).cold_reset).rsp_pending = ((1 as i32)) != 0;
                if ((*(nfc_dev)).cold_reset).is_nfc_enabled {
                    { let mut __ret: i32 = (0 as i32);
{
    {
    }
}
if (!((!(((*(nfc_dev)).cold_reset).rsp_pending)))) {
    __ret = (({ let mut __wq_entry: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__5: i64 = 0 as i64;
let mut __int: i64 = 0 as i64;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__5 = (0 as i64);
init_wait_entry((((&raw mut (__wq_entry))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_202: loop {
        __int = prepare_to_wait_event((((&raw mut ((*(nfc_dev)).cold_reset).read_wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry), (1 as i32));
        if (!(((*(nfc_dev)).cold_reset).rsp_pending)) {
            break '__kf_loop_202;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int) != 0)) {
            __ret__5 = __int;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        schedule();
        if (!(((*(nfc_dev)).cold_reset).rsp_pending)) {
            break '__kf_loop_202;
        }
    }
}
finish_wait((((&raw mut ((*(nfc_dev)).cold_reset).read_wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__5 }) as i32);
}
__ret };
                } else {
                    if (((((*(nfc_dev)).interface) as i32)) == ((0 as i32))) {
                        ret = is_nfc_data_available_for_read(nfc_dev);
                        if ((ret) <= ((0 as i32))) {
                            (((*(nfc_dev)).nfc_disable_intr).unwrap_unchecked())(nfc_dev);
                            ((*(nfc_dev)).cold_reset).rsp_pending = ((0 as i32)) != 0;
                            __kforge_lbl = 1; continue '__kforge_sm;
                        }
                        ret = read_cold_reset_rsp(nfc_dev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8));
                        ((*(nfc_dev)).cold_reset).rsp_pending = ((0 as i32)) != 0;
                        if ((ret) < ((0 as i32))) {
                            { {
}
_printk(((b"\x013%s rsp read err\n\0".as_ptr()) as *const u8), ((b"ese_cold_reset_ioctl\0".as_ptr()) as *const u8)) };
                            __kforge_lbl = 1; continue '__kforge_sm;
                        }
                    } else {
                        (((*(nfc_dev)).nfc_enable_intr).unwrap_unchecked())(nfc_dev);
                        { let mut __ret__6: i32 = (0 as i32);
{
    {
    }
}
if (!((!(((*(nfc_dev)).cold_reset).rsp_pending)))) {
    __ret__6 = (({ let mut __wq_entry__7: wait_queue_entry = core::mem::zeroed::<wait_queue_entry>();
let mut __ret__8: i64 = 0 as i64;
let mut __int__9: i64 = 0 as i64;
let mut __kforge_lbl_2: i32 = 0;
'__kforge_sm_2: loop { match __kforge_lbl_2 {
0 => {
{
}
__ret__8 = (0 as i64);
init_wait_entry((((&raw mut (__wq_entry__7))) as *mut wait_queue_entry), (0 as i32));
{
    '__kf_loop_202: loop {
        __int__9 = prepare_to_wait_event((((&raw mut ((*(nfc_dev)).cold_reset).read_wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry__7))) as *mut wait_queue_entry), (1 as i32));
        if (!(((*(nfc_dev)).cold_reset).rsp_pending)) {
            break '__kf_loop_202;
        }
        if ((((false) || (((1 as i32)) != 0))) && ((__int__9) != 0)) {
            __ret__8 = __int__9;
            __kforge_lbl_2 = 1; continue '__kforge_sm_2;
        }
        schedule();
        if (!(((*(nfc_dev)).cold_reset).rsp_pending)) {
            break '__kf_loop_202;
        }
    }
}
finish_wait((((&raw mut ((*(nfc_dev)).cold_reset).read_wq)) as *mut wait_queue_head), (((&raw mut (__wq_entry__7))) as *mut wait_queue_entry));
__kforge_lbl_2 = 1; continue '__kforge_sm_2;
}
1 => {
break '__kforge_sm_2;
}
_ => break '__kforge_sm_2,
} }
__ret__8 }) as i32);
}
__ret__6 };
                    }
                    (((*(nfc_dev)).nfc_disable_intr).unwrap_unchecked())(nfc_dev);
                }
                if (((((*(cold_reset_arg)).sub_cmd) as i32)) == ((1 as i32))) {
                    ((*(nfc_dev)).cold_reset).is_crp_en = ((1 as i32)) != 0;
                    ((*(nfc_dev)).cold_reset).last_src_ese_prot = (*(cold_reset_arg)).src;
                } else {
                    if (((((*(cold_reset_arg)).sub_cmd) as i32)) == ((2 as i32))) {
                        ((*(nfc_dev)).cold_reset).is_crp_en = ((0 as i32)) != 0;
                        ((*(nfc_dev)).cold_reset).last_src_ese_prot = (((255 as i32)) as u8);
                    } else {
                        (0 as i32);
                    }
                }
                ret = ((((*(nfc_dev)).cold_reset).status) as i32);
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: err
            1 => {
                if ((((*(nfc_dev)).cold_reset).cmd_buf) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                    kfree(((((*(nfc_dev)).cold_reset).cmd_buf) as *const core::ffi::c_void));
                    ((*(nfc_dev)).cold_reset).cmd_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
                }
                if ((cold_reset_arg) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut ese_cold_reset_arg))) {
                    kfree(((cold_reset_arg) as *const core::ffi::c_void));
                    cold_reset_arg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ese_cold_reset_arg);
                }
                mutex_unlock((((&raw mut (*(nfc_dev)).write_mutex)) as *mut mutex));
                return ret;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

