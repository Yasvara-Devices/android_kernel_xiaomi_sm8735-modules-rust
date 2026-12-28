// ===========================================================================
// LAYER 1: Module Core Logic — xiaomi_touch_proc
// Source: qcom/opensource/touch-drivers/xiaomi/xiaomi_touch_proc.c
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
    pub static mut tp_pde: [[*mut proc_dir_entry; 4]; 2] = [[(core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry); 4]; 2];
    pub static mut self_test_result: [i32; 2] = [0 as i32; 2];
    pub static proc_tp_ops: proc_ops = unsafe { { let mut __init: proc_ops = core::mem::zeroed();
__init.proc_open = Some(proc_open);
__init.proc_release = Some(proc_release);
__init.proc_read = Some(proc_tp_read);
__init.proc_write = Some(proc_tp_write);
__init.proc_lseek = Some(default_llseek);
__init } };
}
use __globals::tp_pde;
use __globals::self_test_result;
use __globals::proc_tp_ops;

// source line 38
unsafe extern "C" fn proc_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    let mut xiaomi_touch_driver_param: *mut xiaomi_touch_driver_param = ((pde_data(((inode) as *const inode))) as *mut xiaomi_touch_driver_param);
    let mut name: *mut u8 = (((&raw mut ((*(((*(file)).f_path).dentry)).d_shortname).string)) as *mut u8);
    let mut touch_id: i8 = ((((1 as i32)).wrapping_neg()) as i8);
    let mut xiaomi_touch_proc_data: *mut xiaomi_touch_proc_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut xiaomi_touch_proc_data);
    if (!(!(xiaomi_touch_driver_param).is_null())) {
        return ((14 as i32)).wrapping_neg();
    }
    touch_id = (*(xiaomi_touch_driver_param)).touch_id;
    if ((((((touch_id) as i32)) < ((0 as i32)))) || (((((touch_id) as i32)) >= ((2 as i32))))) {
        return ((14 as i32)).wrapping_neg();
    }
    xiaomi_touch_proc_data = ((kvzalloc_retry((24u64), (3 as i32))) as *mut xiaomi_touch_proc_data);
    if (!(!(xiaomi_touch_proc_data).is_null())) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: alloc tp proc data memory error\0".as_ptr()) as *const u8), ((b"proc_open\0".as_ptr()) as *const u8), (56 as i32)) };
            }
        }
        return ((14 as i32)).wrapping_neg();
    }
    (*(xiaomi_touch_proc_data)).xiaomi_touch_driver_param = xiaomi_touch_driver_param;
    (*(xiaomi_touch_proc_data)).tp_proc_result_length = (0 as i64);
    (*(file)).private_data = ((xiaomi_touch_proc_data) as *mut core::ffi::c_void);
    if (!((strncmp(((b"tp_data_dump\0".as_ptr()) as *const u8), ((name) as *const u8), (((12 as i32)) as u64))) != 0)) {
        {
            if ((current_log_level) >= ((((4 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_D][%s:%d]: alloc dump data memory\0".as_ptr()) as *const u8), ((b"proc_open\0".as_ptr()) as *const u8), (67 as i32)) };
            }
        }
        (*(xiaomi_touch_proc_data)).tp_proc_result_buf = ((kvzalloc_retry((12288 as u64), (3 as i32))) as *mut u8);
        if (!(!((*(xiaomi_touch_proc_data)).tp_proc_result_buf).is_null())) {
            {
                if ((current_log_level) >= ((((1 as i32)) as u32))) {
                    { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: alloc tp proc dump memory error\0".as_ptr()) as *const u8), ((b"proc_open\0".as_ptr()) as *const u8), (71 as i32)) };
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
    } else {
        {
            if ((current_log_level) >= ((((4 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_D][%s:%d]: alloc proc data memory\0".as_ptr()) as *const u8), ((b"proc_open\0".as_ptr()) as *const u8), (75 as i32)) };
            }
        }
        (*(xiaomi_touch_proc_data)).tp_proc_result_buf = ((kvzalloc_retry((((256 as i32)) as u64), (3 as i32))) as *mut u8);
        if (!(!((*(xiaomi_touch_proc_data)).tp_proc_result_buf).is_null())) {
            {
                if ((current_log_level) >= ((((1 as i32)) as u32))) {
                    { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: alloc tp proc data memory error\0".as_ptr()) as *const u8), ((b"proc_open\0".as_ptr()) as *const u8), (79 as i32)) };
                }
            }
            return ((1 as i32)).wrapping_neg();
        }
    }
    {
        if ((current_log_level) >= ((((4 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_D][%s:%d]: open %s\0".as_ptr()) as *const u8), ((b"proc_open\0".as_ptr()) as *const u8), (84 as i32), name) };
        }
    }
    return (0 as i32);
}

// source line 88
unsafe extern "C" fn proc_release(mut inode: *mut inode, mut file: *mut file) -> i32 {
    let mut xiaomi_touch_proc_data: *mut xiaomi_touch_proc_data = (((*(file)).private_data) as *mut xiaomi_touch_proc_data);
    let mut xiaomi_touch_driver_param: *mut xiaomi_touch_driver_param = (*(xiaomi_touch_proc_data)).xiaomi_touch_driver_param;
    let mut name: *mut u8 = (((&raw mut ((*(((*(file)).f_path).dentry)).d_shortname).string)) as *mut u8);
    let mut touch_id: i8 = ((((1 as i32)).wrapping_neg()) as i8);
    if (!(!(xiaomi_touch_driver_param).is_null())) {
        return ((14 as i32)).wrapping_neg();
    }
    touch_id = (*(xiaomi_touch_driver_param)).touch_id;
    if ((((((touch_id) as i32)) < ((0 as i32)))) || (((((touch_id) as i32)) >= ((2 as i32))))) {
        return ((14 as i32)).wrapping_neg();
    }
    if !((*(xiaomi_touch_proc_data)).tp_proc_result_buf).is_null() {
        {
            if ((current_log_level) >= ((((4 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_D][%s:%d]: free proc data buf memory\0".as_ptr()) as *const u8), ((b"proc_release\0".as_ptr()) as *const u8), (105 as i32)) };
            }
        }
        kvzalloc_free((((*(xiaomi_touch_proc_data)).tp_proc_result_buf) as *mut core::ffi::c_void));
        (*(xiaomi_touch_proc_data)).tp_proc_result_buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    if !(xiaomi_touch_proc_data).is_null() {
        {
            if ((current_log_level) >= ((((4 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_D][%s:%d]: free proc data buf memory\0".as_ptr()) as *const u8), ((b"proc_release\0".as_ptr()) as *const u8), (111 as i32)) };
            }
        }
        kvzalloc_free((((*(xiaomi_touch_proc_data)).tp_proc_result_buf) as *mut core::ffi::c_void));
        xiaomi_touch_proc_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut xiaomi_touch_proc_data);
    }
    {
        if ((current_log_level) >= ((((4 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_D][%s:%d]: release %s\0".as_ptr()) as *const u8), ((b"proc_release\0".as_ptr()) as *const u8), (116 as i32), name) };
        }
    }
    return (0 as i32);
}

// source line 120
unsafe extern "C" fn proc_tp_read(mut file: *mut file, mut buf: *mut u8, mut count: u64, mut pos: *mut i64) -> i64 {
    let mut xiaomi_touch_proc_data: *mut xiaomi_touch_proc_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut xiaomi_touch_proc_data);
    let mut xiaomi_touch_driver_param: *mut xiaomi_touch_driver_param = (core::ptr::null_mut::<core::ffi::c_void>() as *mut xiaomi_touch_driver_param);
    let mut name: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut valid_length: i32 = 0 as i32;
    let mut touch_id: i8 = 0 as i8;
    let mut ret: i32 = 0 as i32;
    let mut n: i32 = 0 as i32;
    let mut lockdown_info: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    '__lbl_copy_data_to_user: {
        xiaomi_touch_proc_data = (((*(file)).private_data) as *mut xiaomi_touch_proc_data);
        xiaomi_touch_driver_param = (*(xiaomi_touch_proc_data)).xiaomi_touch_driver_param;
        name = (((&raw mut ((*(((*(file)).f_path).dentry)).d_shortname).string)) as *mut u8);
        touch_id = ((((1 as i32)).wrapping_neg()) as i8);
        ret = (0 as i32);
        n = (0 as i32);
        if (!(!(xiaomi_touch_driver_param).is_null())) {
            return ((((14 as i32)).wrapping_neg()) as i64);
        }
        touch_id = (*(xiaomi_touch_driver_param)).touch_id;
        if ((((((touch_id) as i32)) < ((0 as i32)))) || (((((touch_id) as i32)) >= ((2 as i32))))) {
            return ((((14 as i32)).wrapping_neg()) as i64);
        }
        {
            if ((current_log_level) >= ((((4 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_D][%s:%d]: *pos is %lld\0".as_ptr()) as *const u8), ((b"proc_tp_read\0".as_ptr()) as *const u8), (140 as i32), (*(pos))) };
            }
        }
        if ((((*(pos))) != 0) && ((((*(pos))) >= ((*(xiaomi_touch_proc_data)).tp_proc_result_length)))) {
            return (0 as i64);
        }
        if ((*(pos))) != 0 {
            break '__lbl_copy_data_to_user;
        }
        {
            if ((current_log_level) >= ((((4 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_D][%s:%d]: open proc tp node name is %s\0".as_ptr()) as *const u8), ((b"proc_tp_read\0".as_ptr()) as *const u8), (149 as i32), name) };
            }
        }
        if (!((strncmp(((b"tp_fw_version\0".as_ptr()) as *const u8), ((name) as *const u8), (((10 as i32)) as u64))) != 0)) {
            {
                if ((current_log_level) >= ((((4 as i32)) as u32))) {
                    { {
}
_printk(((b"\x016[MI_TP_D][%s:%d]: read tp_fw_version\0".as_ptr()) as *const u8), ((b"proc_tp_read\0".as_ptr()) as *const u8), (151 as i32)) };
                }
            }
            if (((*(xiaomi_touch_driver_param)).hardware_operation).ic_get_fw_version).is_some() {
                ((((*(xiaomi_touch_driver_param)).hardware_operation).ic_get_fw_version).unwrap_unchecked())((((&raw mut ((*(xiaomi_touch_driver_param)).hardware_param).fw_version)) as *mut u8));
            }
            { let __old = n; let __nv = __old.wrapping_add(snprintf(((*(xiaomi_touch_proc_data)).tp_proc_result_buf).wrapping_offset((n) as isize), (((((256 as i32)).wrapping_sub(n))) as u64), ((b"fw version: %s\n\0".as_ptr()) as *const u8), (((&raw mut ((*(xiaomi_touch_driver_param)).hardware_param).fw_version)) as *mut u8))); n = __nv; __nv };
            { let __old = n; let __nv = __old.wrapping_add(snprintf(((*(xiaomi_touch_proc_data)).tp_proc_result_buf).wrapping_offset((n) as isize), (((((256 as i32)).wrapping_sub(n))) as u64), ((b"driver version: %s\n\0".as_ptr()) as *const u8), (((&raw mut ((*(xiaomi_touch_driver_param)).hardware_param).driver_version)) as *mut u8))); n = __nv; __nv };
            { let __old = n; let __nv = __old.wrapping_add(snprintf(((*(xiaomi_touch_proc_data)).tp_proc_result_buf).wrapping_offset((n) as isize), (((((256 as i32)).wrapping_sub(n))) as u64), ((b"hal version: %s\n\0".as_ptr()) as *const u8), (((&raw mut (*(xiaomi_touch_driver_param)).hal_version)) as *mut u8))); n = __nv; __nv };
            { let __old = n; let __nv = __old.wrapping_add(snprintf(((*(xiaomi_touch_proc_data)).tp_proc_result_buf).wrapping_offset((n) as isize), (((((256 as i32)).wrapping_sub(n))) as u64), ((b"xiaomi-touch version: %s\n\0".as_ptr()) as *const u8), ((b"2024.08.30-01\0".as_ptr()) as *mut u8))); n = __nv; __nv };
            (*(xiaomi_touch_proc_data)).tp_proc_result_length = ((n) as i64);
        } else {
            if (!((strncmp(((b"tp_lockdown_info\0".as_ptr()) as *const u8), ((name) as *const u8), (((16 as i32)) as u64))) != 0)) {
                lockdown_info = (((&raw mut ((*(xiaomi_touch_driver_param)).hardware_param).lockdown_info)) as *mut u8);
                {
                    if ((current_log_level) >= ((((4 as i32)) as u32))) {
                        { {
}
_printk(((b"\x016[MI_TP_D][%s:%d]: read tp_lockdown_info\0".as_ptr()) as *const u8), ((b"proc_tp_read\0".as_ptr()) as *const u8), (177 as i32)) };
                    }
                }
                if (((*(xiaomi_touch_driver_param)).hardware_operation).ic_get_lockdown_info).is_some() {
                    ret = ((((*(xiaomi_touch_driver_param)).hardware_operation).ic_get_lockdown_info).unwrap_unchecked())(lockdown_info);
                    if ((ret) < ((0 as i32))) {
                        if ((current_log_level) >= ((((1 as i32)) as u32))) {
                            { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: read tp_lockdown_info error\0".as_ptr()) as *const u8), ((b"proc_tp_read\0".as_ptr()) as *const u8), (183 as i32)) };
                        }
                    }
                    n = snprintf(((*(xiaomi_touch_proc_data)).tp_proc_result_buf).wrapping_offset((n) as isize), (((((256 as i32)).wrapping_sub(n))) as u64), ((b"0x%02X,0x%02X,0x%02X,0x%02X,0x%02X,0x%02X,0x%02X,0x%02X\n\0".as_ptr()) as *const u8), (((*(lockdown_info).wrapping_offset(((0 as i32)) as isize))) as i32), (((*(lockdown_info).wrapping_offset(((1 as i32)) as isize))) as i32), (((*(lockdown_info).wrapping_offset(((2 as i32)) as isize))) as i32), (((*(lockdown_info).wrapping_offset(((3 as i32)) as isize))) as i32), (((*(lockdown_info).wrapping_offset(((4 as i32)) as isize))) as i32), (((*(lockdown_info).wrapping_offset(((5 as i32)) as isize))) as i32), (((*(lockdown_info).wrapping_offset(((6 as i32)) as isize))) as i32), (((*(lockdown_info).wrapping_offset(((7 as i32)) as isize))) as i32));
                } else {
                    n = snprintf(((*(xiaomi_touch_proc_data)).tp_proc_result_buf).wrapping_offset((n) as isize), (((((256 as i32)).wrapping_sub(n))) as u64), ((b"null\0".as_ptr()) as *const u8));
                }
                (*(xiaomi_touch_proc_data)).tp_proc_result_length = ((n) as i64);
            } else {
                if (!((strncmp(((b"tp_selftest\0".as_ptr()) as *const u8), ((name) as *const u8), (((11 as i32)) as u64))) != 0)) {
                    {
                        if ((current_log_level) >= ((((4 as i32)) as u32))) {
                            { {
}
_printk(((b"\x016[MI_TP_D][%s:%d]: read tp_selftest result %d\0".as_ptr()) as *const u8), ((b"proc_tp_read\0".as_ptr()) as *const u8), (200 as i32), (*((((&raw mut (self_test_result))) as *mut i32)).wrapping_offset((touch_id) as isize))) };
                        }
                    }
                    n = snprintf(((*(xiaomi_touch_proc_data)).tp_proc_result_buf).wrapping_offset((n) as isize), (((((256 as i32)).wrapping_sub(n))) as u64), ((b"%d\n\0".as_ptr()) as *const u8), (*((((&raw mut (self_test_result))) as *mut i32)).wrapping_offset((touch_id) as isize)));
                    (*(xiaomi_touch_proc_data)).tp_proc_result_length = ((n) as i64);
                } else {
                    if (!((strncmp(((b"tp_data_dump\0".as_ptr()) as *const u8), ((name) as *const u8), (((12 as i32)) as u64))) != 0)) {
                        {
                            if ((current_log_level) >= ((((4 as i32)) as u32))) {
                                { {
}
_printk(((b"\x016[MI_TP_D][%s:%d]: read tp_data_dump\0".as_ptr()) as *const u8), ((b"proc_tp_read\0".as_ptr()) as *const u8), (206 as i32)) };
                            }
                        }
                        if (((*(xiaomi_touch_driver_param)).hardware_operation).ic_data_collect).is_some() {
                            ((((*(xiaomi_touch_driver_param)).hardware_operation).ic_data_collect).unwrap_unchecked())((*(xiaomi_touch_proc_data)).tp_proc_result_buf, (((&raw mut (n))) as *mut i32));
                        }
                        (*(xiaomi_touch_proc_data)).tp_proc_result_length = ((n) as i64);
                    }
                }
            }
        }
    } // label: copy_data_to_user
    valid_length = (((((*(xiaomi_touch_proc_data)).tp_proc_result_length).wrapping_sub((*(pos))))) as i32);
    valid_length = (((if ((((valid_length) as u64)) < (count)) { ((valid_length) as u64) } else { count })) as i32);
    {
        if ((current_log_level) >= ((((4 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_D][%s:%d]: result length %ld, valid length %d, count %zu\0".as_ptr()) as *const u8), ((b"proc_tp_read\0".as_ptr()) as *const u8), (222 as i32), (*(xiaomi_touch_proc_data)).tp_proc_result_length, valid_length, count) };
        }
    }
    if (((valid_length) != 0) && (({ let __v: i32 = ((copy_to_user(((buf) as *mut core::ffi::c_void), ((((*(xiaomi_touch_proc_data)).tp_proc_result_buf).wrapping_offset(((*(pos))) as isize)) as *const core::ffi::c_void), ((valid_length) as u64))) as i32); ret = __v; __v }) != 0)) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: copy result to user failed, result is %d\0".as_ptr()) as *const u8), ((b"proc_tp_read\0".as_ptr()) as *const u8), (227 as i32), ret) };
            }
        }
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    { let __lp = (pos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((valid_length) as i64)); *__lp = __nv; __nv };
    return ((valid_length) as i64);
    0 as i64
}

// source line 234
unsafe extern "C" fn proc_tp_write(mut file: *mut file, mut buf: *const u8, mut count: u64, mut pos: *mut i64) -> i64 {
    let mut xiaomi_touch_proc_data: *mut xiaomi_touch_proc_data = (((*(file)).private_data) as *mut xiaomi_touch_proc_data);
    let mut xiaomi_touch_driver_param: *mut xiaomi_touch_driver_param = (*(xiaomi_touch_proc_data)).xiaomi_touch_driver_param;
    let mut name: *mut u8 = (((&raw mut ((*(((*(file)).f_path).dentry)).d_shortname).string)) as *mut u8);
    let mut touch_id: i8 = ((((1 as i32)).wrapping_neg()) as i8);
    if (!(!(xiaomi_touch_driver_param).is_null())) {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    touch_id = (*(xiaomi_touch_driver_param)).touch_id;
    if ((((((touch_id) as i32)) < ((0 as i32)))) || (((((touch_id) as i32)) >= ((2 as i32))))) {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    {
        if ((current_log_level) >= ((((4 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_D][%s:%d]: open proc tp node name is %s\0".as_ptr()) as *const u8), ((b"proc_tp_write\0".as_ptr()) as *const u8), (249 as i32), name) };
        }
    }
    if (!((strncmp(((b"tp_fw_version\0".as_ptr()) as *const u8), ((name) as *const u8), (((10 as i32)) as u64))) != 0)) {
        let mut temp_count: u64 = count;
        memset((((((&raw mut (*(xiaomi_touch_driver_param)).hal_version)) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((128 as i32)) as u64));
        if ((temp_count) >= ((((128 as i32)) as u64))) {
            {
                if ((current_log_level) >= ((((1 as i32)) as u32))) {
                    { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: write hal version length too long, current length is %zu\0".as_ptr()) as *const u8), ((b"proc_tp_write\0".as_ptr()) as *const u8), (258 as i32), temp_count) };
                }
            }
            temp_count = (((127 as i32)) as u64);
        }
        if (copy_from_user((((((&raw mut (*(xiaomi_touch_driver_param)).hal_version)) as *mut u8)) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), temp_count)) != 0 {
            {
                if ((current_log_level) >= ((((1 as i32)) as u32))) {
                    { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: copy hal version to buf has error\0".as_ptr()) as *const u8), ((b"proc_tp_write\0".as_ptr()) as *const u8), (263 as i32)) };
                }
            }
            return ((((14 as i32)).wrapping_neg()) as i64);
        }
        {
            if ((current_log_level) >= ((((3 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: hal version is %s\0".as_ptr()) as *const u8), ((b"proc_tp_write\0".as_ptr()) as *const u8), (267 as i32), (((&raw mut (*(xiaomi_touch_driver_param)).hal_version)) as *mut u8)) };
            }
        }
        {
            if ((current_log_level) >= ((((3 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: fw version is %s\0".as_ptr()) as *const u8), ((b"proc_tp_write\0".as_ptr()) as *const u8), (269 as i32), (((&raw mut ((*(xiaomi_touch_driver_param)).hardware_param).fw_version)) as *mut u8)) };
            }
        }
        {
            if ((current_log_level) >= ((((3 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: driver version is %s\0".as_ptr()) as *const u8), ((b"proc_tp_write\0".as_ptr()) as *const u8), (272 as i32), (((&raw mut ((*(xiaomi_touch_driver_param)).hardware_param).driver_version)) as *mut u8)) };
            }
        }
        {
            if ((current_log_level) >= ((((3 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_I][%s:%d]: xiaomi-touch version is %s\0".as_ptr()) as *const u8), ((b"proc_tp_write\0".as_ptr()) as *const u8), (273 as i32), ((b"2024.08.30-01\0".as_ptr()) as *mut u8)) };
            }
        }
    } else {
        if (!((strncmp(((b"tp_selftest\0".as_ptr()) as *const u8), ((name) as *const u8), (((11 as i32)) as u64))) != 0)) {
            static mut self_test_cmd: [u8; 64] = [0 as u8; 64];
            let mut temp_count: u64 = count;
            memset((((((&raw mut (self_test_cmd))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((64 as i32)) as u64));
            if ((temp_count) >= ((((64 as i32)) as u64))) {
                {
                    if ((current_log_level) >= ((((1 as i32)) as u32))) {
                        { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: write self test cmd length too long, current length is %zu\0".as_ptr()) as *const u8), ((b"proc_tp_write\0".as_ptr()) as *const u8), (281 as i32), temp_count) };
                    }
                }
                temp_count = (((63 as i32)) as u64);
            }
            if (copy_from_user((((((&raw mut (self_test_cmd))) as *mut u8)) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), temp_count)) != 0 {
                {
                    if ((current_log_level) >= ((((1 as i32)) as u32))) {
                        { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: copy self test has error\0".as_ptr()) as *const u8), ((b"proc_tp_write\0".as_ptr()) as *const u8), (285 as i32)) };
                    }
                }
                return ((((14 as i32)).wrapping_neg()) as i64);
            }
            if (((*(xiaomi_touch_driver_param)).hardware_operation).ic_self_test).is_some() {
                ((((*(xiaomi_touch_driver_param)).hardware_operation).ic_self_test).unwrap_unchecked())((((&raw mut (self_test_cmd))) as *mut u8), (((((((&raw mut (self_test_result))) as *mut i32)).wrapping_offset((touch_id) as isize))) as *mut i32));
            }
            {
                if ((current_log_level) >= ((((1 as i32)) as u32))) {
                    { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: start self test cmd: %s\0".as_ptr()) as *const u8), ((b"proc_tp_write\0".as_ptr()) as *const u8), (292 as i32), (((&raw mut (self_test_cmd))) as *mut u8)) };
                }
            }
        }
    }
    return ((count) as i64);
}

// source line 307
unsafe extern "C" fn create_proc_node(mut name: *mut u8, mut proc_ops: *const proc_ops, mut xiaomi_touch_driver_param: *mut xiaomi_touch_driver_param) -> *mut proc_dir_entry {
    let mut pde: *mut proc_dir_entry = proc_create_data(((name) as *const u8), (((420 as i32)) as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry), proc_ops, ((xiaomi_touch_driver_param) as *mut core::ffi::c_void));
    let mut uid: kuid_t = core::mem::zeroed::<kuid_t>();
    let mut gid: kgid_t = core::mem::zeroed::<kgid_t>();
    if (!(!(pde).is_null())) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: proc_create_data has error, exit!\0".as_ptr()) as *const u8), ((b"create_proc_node\0".as_ptr()) as *const u8), (316 as i32)) };
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
    }
    uid = make_kuid(current_user_ns(), (((1000 as i32)) as u32));
    if (!(uid_valid(uid))) {
        uid = { let mut __init: kuid_t = core::mem::zeroed();
__init.val = (((1000 as i32)) as u32);
__init };
    }
    gid = make_kgid(current_user_ns(), (((1000 as i32)) as u32));
    if (!(gid_valid(gid))) {
        gid = { let mut __init: kgid_t = core::mem::zeroed();
__init.val = (((1000 as i32)) as u32);
__init };
    }
    proc_set_user(pde, uid, gid);
    return pde;
}

// source line 331
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xiaomi_touch_create_proc(mut xiaomi_touch_driver_param: *mut xiaomi_touch_driver_param) -> i32 {
    let mut touch_id: i8 = ((((1 as i32)).wrapping_neg()) as i8);
    let mut proc_name: [u8; 64] = core::mem::zeroed::<[u8; 64]>();
    let mut name_suffix: [u8; 10] = core::mem::zeroed::<[u8; 10]>();
    if (!(!(xiaomi_touch_driver_param).is_null())) {
        return ((1 as i32)).wrapping_neg();
    }
    touch_id = (*(xiaomi_touch_driver_param)).touch_id;
    {
        if ((current_log_level) >= ((((4 as i32)) as u32))) {
            { {
}
_printk(((b"\x016[MI_TP_D][%s:%d]: touch id is %d\0".as_ptr()) as *const u8), ((b"xiaomi_touch_create_proc\0".as_ptr()) as *const u8), (342 as i32), ((touch_id) as i32)) };
        }
    }
    if ((((((touch_id) as i32)) < ((0 as i32)))) || (((((touch_id) as i32)) >= ((2 as i32))))) {
        {
            if ((current_log_level) >= ((((4 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_D][%s:%d]: invalid touch id %d\0".as_ptr()) as *const u8), ((b"xiaomi_touch_create_proc\0".as_ptr()) as *const u8), (344 as i32), ((touch_id) as i32)) };
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    memset((((((&raw mut (name_suffix))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((10 as i32)) as u64));
    if ((((touch_id) as i32)) > ((0 as i32))) {
        snprintf((((&raw mut (name_suffix))) as *mut u8), (((10 as i32)) as u64), ((b"_%d\0".as_ptr()) as *const u8), ((touch_id) as i32));
    }
    memset((((((&raw mut (proc_name))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((64 as i32)) as u64));
    snprintf((((&raw mut (proc_name))) as *mut u8), (((64 as i32)) as u64), ((b"tp_fw_version%s\0".as_ptr()) as *const u8), (((&raw mut (name_suffix))) as *mut u8));
    (*((((((((&raw mut (tp_pde))) as *mut [*mut proc_dir_entry; 4])).wrapping_offset((touch_id) as isize))) as *mut *mut proc_dir_entry)).wrapping_offset(((0 as i32)) as isize)) = create_proc_node((((&raw mut (proc_name))) as *mut u8), (((&raw const (proc_tp_ops))) as *const proc_ops), xiaomi_touch_driver_param);
    memset((((((&raw mut (proc_name))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((64 as i32)) as u64));
    snprintf((((&raw mut (proc_name))) as *mut u8), (((64 as i32)) as u64), ((b"tp_lockdown_info%s\0".as_ptr()) as *const u8), (((&raw mut (name_suffix))) as *mut u8));
    (*((((((((&raw mut (tp_pde))) as *mut [*mut proc_dir_entry; 4])).wrapping_offset((touch_id) as isize))) as *mut *mut proc_dir_entry)).wrapping_offset(((1 as i32)) as isize)) = create_proc_node((((&raw mut (proc_name))) as *mut u8), (((&raw const (proc_tp_ops))) as *const proc_ops), xiaomi_touch_driver_param);
    memset((((((&raw mut (proc_name))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((64 as i32)) as u64));
    snprintf((((&raw mut (proc_name))) as *mut u8), (((64 as i32)) as u64), ((b"tp_selftest%s\0".as_ptr()) as *const u8), (((&raw mut (name_suffix))) as *mut u8));
    (*((((((((&raw mut (tp_pde))) as *mut [*mut proc_dir_entry; 4])).wrapping_offset((touch_id) as isize))) as *mut *mut proc_dir_entry)).wrapping_offset(((2 as i32)) as isize)) = create_proc_node((((&raw mut (proc_name))) as *mut u8), (((&raw const (proc_tp_ops))) as *const proc_ops), xiaomi_touch_driver_param);
    memset((((((&raw mut (proc_name))) as *mut u8)) as *mut core::ffi::c_void), (0 as i32), (((64 as i32)) as u64));
    snprintf((((&raw mut (proc_name))) as *mut u8), (((64 as i32)) as u64), ((b"tp_data_dump%s\0".as_ptr()) as *const u8), (((&raw mut (name_suffix))) as *mut u8));
    (*((((((((&raw mut (tp_pde))) as *mut [*mut proc_dir_entry; 4])).wrapping_offset((touch_id) as isize))) as *mut *mut proc_dir_entry)).wrapping_offset(((3 as i32)) as isize)) = create_proc_node((((&raw mut (proc_name))) as *mut u8), (((&raw const (proc_tp_ops))) as *const proc_ops), xiaomi_touch_driver_param);
    return (0 as i32);
}

// source line 376
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xiaomi_touch_remove_proc(mut touch_id: i8) -> i32 {
    let mut i: i32 = (0 as i32);
    if ((((((touch_id) as i32)) < ((0 as i32)))) || (((((touch_id) as i32)) >= ((2 as i32))))) {
        {
            if ((current_log_level) >= ((((1 as i32)) as u32))) {
                { {
}
_printk(((b"\x016[MI_TP_E][%s:%d]: touch id is invalid, return!\0".as_ptr()) as *const u8), ((b"xiaomi_touch_remove_proc\0".as_ptr()) as *const u8), (381 as i32)) };
            }
        }
        return ((1 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((4 as i32)))) { break '__kf_loop_1; }
            if (!(!((*((((((((&raw mut (tp_pde))) as *mut [*mut proc_dir_entry; 4])).wrapping_offset((touch_id) as isize))) as *mut *mut proc_dir_entry)).wrapping_offset((i) as isize))).is_null())) {
                continue '__kf_loop_1;
            }
            {
                if ((current_log_level) >= ((((4 as i32)) as u32))) {
                    { {
}
_printk(((b"\x016[MI_TP_D][%s:%d]: remove proc node %p\0".as_ptr()) as *const u8), ((b"xiaomi_touch_remove_proc\0".as_ptr()) as *const u8), (388 as i32), (*((((((((&raw mut (tp_pde))) as *mut [*mut proc_dir_entry; 4])).wrapping_offset((touch_id) as isize))) as *mut *mut proc_dir_entry)).wrapping_offset((i) as isize))) };
                }
            }
            proc_remove((*((((((((&raw mut (tp_pde))) as *mut [*mut proc_dir_entry; 4])).wrapping_offset((touch_id) as isize))) as *mut *mut proc_dir_entry)).wrapping_offset((i) as isize)));
            (*((((((((&raw mut (tp_pde))) as *mut [*mut proc_dir_entry; 4])).wrapping_offset((touch_id) as isize))) as *mut *mut proc_dir_entry)).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry);
        }
    }
    return (0 as i32);
}

