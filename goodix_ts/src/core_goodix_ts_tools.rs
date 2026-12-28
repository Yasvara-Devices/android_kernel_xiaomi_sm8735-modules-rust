// ===========================================================================
// LAYER 1: Module Core Logic — goodix_ts_tools
// Source: qcom/opensource/touch-drivers/goodix_berlin_driver/goodix_ts_tools.c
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
    pub static goodix_tools_ver: u16 = (((256 as i32)) as u16);
    #[unsafe(no_mangle)]
    pub static mut goodix_tools_dev: *mut goodix_tools_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut goodix_tools_dev);
    pub static goodix_tools_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(goodix_tools_open);
__init.release = Some(goodix_tools_release);
__init.unlocked_ioctl = Some(goodix_tools_ioctl);
__init } };
    pub static mut goodix_tools_miscdev: miscdevice = unsafe { { let mut __init: miscdevice = core::mem::zeroed();
__init.minor = (255 as i32);
__init.name = ((b"gtp_tools\0".as_ptr()) as *const u8);
__init.fops = (((&raw const (goodix_tools_fops))) as *const file_operations);
__init } };
    pub static mut goodix_tools_module_funcs: goodix_ext_module_funcs = unsafe { { let mut __init: goodix_ext_module_funcs = core::mem::zeroed();
__init.init = Some(goodix_tools_module_init);
__init.exit = Some(goodix_tools_module_exit);
__init } };
}
use __globals::goodix_tools_ver;
pub use __globals::goodix_tools_dev;
use __globals::goodix_tools_fops;
use __globals::goodix_tools_miscdev;
use __globals::goodix_tools_module_funcs;

// source line 80
unsafe extern "C" fn async_read(mut dev: *mut goodix_tools_dev, mut arg: *mut core::ffi::c_void) -> i32 {
    let mut databuf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: i32 = 0 as i32;
    let mut reg_addr: u32 = 0 as u32;
    let mut length: u32 = 0 as u32;
    let mut i2c_msg_head: [u8; 20] = core::mem::zeroed::<[u8; 20]>();
    let mut hw_ops: *const goodix_ts_hw_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *const goodix_ts_hw_ops);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err_out: {
        databuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        ret = (0 as i32);
        hw_ops = (((*((*(dev)).ts_core)).hw_ops) as *const goodix_ts_hw_ops);
        ret = ((copy_from_user((((((&raw mut (i2c_msg_head))) as *mut [u8; 20])) as *mut core::ffi::c_void), ((arg) as *const core::ffi::c_void), (((20 as i32)) as u64))) as i32);
        if (ret) != 0 {
            return ((14 as i32)).wrapping_neg();
        }
        reg_addr = (((((((((((*((((&raw mut (i2c_msg_head))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)).wrapping_add((((((*((((&raw mut (i2c_msg_head))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))).wrapping_add((((((*((((&raw mut (i2c_msg_head))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))).wrapping_add((((((*((((&raw mut (i2c_msg_head))) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))))) as u32);
        length = (((((((((((*((((&raw mut (i2c_msg_head))) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)).wrapping_add((((((*((((&raw mut (i2c_msg_head))) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))).wrapping_add((((((*((((&raw mut (i2c_msg_head))) as *mut u8)).wrapping_offset(((6 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))).wrapping_add((((((*((((&raw mut (i2c_msg_head))) as *mut u8)).wrapping_offset(((7 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))))) as u32);
        if ((length) > ((((16384 as i32)) as u32))) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] buffer too long:%d > %d\n\0".as_ptr()) as *const u8), ((b"async_read\0".as_ptr()) as *const u8), (97 as i32), length, (16384 as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        databuf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((length) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((length) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (!(!(databuf).is_null())) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Alloc memory failed\n\0".as_ptr()) as *const u8), ((b"async_read\0".as_ptr()) as *const u8), (102 as i32)) };
            return ((12 as i32)).wrapping_neg();
        }
        if ((((*(hw_ops)).read).unwrap_unchecked())((*(dev)).ts_core, reg_addr, databuf, length)) != 0 {
            ret = ((16 as i32)).wrapping_neg();
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Read i2c failed\n\0".as_ptr()) as *const u8), ((b"async_read\0".as_ptr()) as *const u8), (108 as i32)) };
            break '__lbl_err_out;
        }
        ret = ((copy_to_user((((((arg) as *mut u8)).wrapping_offset(((20 as i32)) as isize)) as *mut core::ffi::c_void), ((databuf) as *const core::ffi::c_void), ((length) as u64))) as i32);
        if (ret) != 0 {
            ret = ((14 as i32)).wrapping_neg();
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Copy_to_user failed\n\0".as_ptr()) as *const u8), ((b"async_read\0".as_ptr()) as *const u8), (114 as i32)) };
            break '__lbl_err_out;
        }
        ret = ((length) as i32);
    } // label: err_out
    kfree(((databuf) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 124
unsafe extern "C" fn read_config_data(mut ts_core: *mut goodix_ts_core, mut arg: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut reg_addr: u32 = 0 as u32;
    let mut length: u32 = 0 as u32;
    let mut i2c_msg_head: [u8; 20] = core::mem::zeroed::<[u8; 20]>();
    let mut tmp_buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err_out: {
        ret = (0 as i32);
        ret = ((copy_from_user((((((&raw mut (i2c_msg_head))) as *mut [u8; 20])) as *mut core::ffi::c_void), ((arg) as *const core::ffi::c_void), (((20 as i32)) as u64))) as i32);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Copy data from user failed\n\0".as_ptr()) as *const u8), ((b"read_config_data\0".as_ptr()) as *const u8), (133 as i32)) };
            return ((14 as i32)).wrapping_neg();
        }
        reg_addr = (((((((((((*((((&raw mut (i2c_msg_head))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)).wrapping_add((((((*((((&raw mut (i2c_msg_head))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))).wrapping_add((((((*((((&raw mut (i2c_msg_head))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))).wrapping_add((((((*((((&raw mut (i2c_msg_head))) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))))) as u32);
        length = (((((((((((*((((&raw mut (i2c_msg_head))) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)).wrapping_add((((((*((((&raw mut (i2c_msg_head))) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))).wrapping_add((((((*((((&raw mut (i2c_msg_head))) as *mut u8)).wrapping_offset(((6 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))).wrapping_add((((((*((((&raw mut (i2c_msg_head))) as *mut u8)).wrapping_offset(((7 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))))) as u32);
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] read config,reg_addr=0x%x, length=%d\n\0".as_ptr()) as *const u8), ((b"read_config_data\0".as_ptr()) as *const u8), (140 as i32), reg_addr, length) };
        if ((length) > ((((16384 as i32)) as u32))) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] buffer too long:%d > %d\n\0".as_ptr()) as *const u8), ((b"read_config_data\0".as_ptr()) as *const u8), (142 as i32), length, (16384 as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        tmp_buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((length) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((length) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (!(!(tmp_buf).is_null())) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed alloc memory\n\0".as_ptr()) as *const u8), ((b"read_config_data\0".as_ptr()) as *const u8), (147 as i32)) };
            return ((12 as i32)).wrapping_neg();
        }
        if (!((reg_addr) != 0)) {
            if ((*((*(ts_core)).hw_ops)).read_config).is_some() {
                ret = (((*((*(ts_core)).hw_ops)).read_config).unwrap_unchecked())(ts_core, tmp_buf, ((length) as i32));
            } else {
                ret = ((22 as i32)).wrapping_neg();
            }
        } else {
            ret = (((*((*(ts_core)).hw_ops)).read).unwrap_unchecked())(ts_core, reg_addr, tmp_buf, length);
            if (!((ret) != 0)) {
                ret = ((length) as i32);
            }
        }
        if ((ret) <= ((0 as i32))) {
            break '__lbl_err_out;
        }
        if (copy_to_user((((((arg) as *mut u8)).wrapping_offset(((20 as i32)) as isize)) as *mut core::ffi::c_void), ((tmp_buf) as *const core::ffi::c_void), ((ret) as u64))) != 0 {
            ret = ((14 as i32)).wrapping_neg();
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Copy_to_user failed\n\0".as_ptr()) as *const u8), ((b"read_config_data\0".as_ptr()) as *const u8), (166 as i32)) };
        }
    } // label: err_out
    kfree(((tmp_buf) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 177
unsafe extern "C" fn async_write(mut dev: *mut goodix_tools_dev, mut arg: *mut core::ffi::c_void) -> i32 {
    let mut databuf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut ret: i32 = 0 as i32;
    let mut reg_addr: u32 = 0 as u32;
    let mut length: u32 = 0 as u32;
    let mut i2c_msg_head: [u8; 20] = core::mem::zeroed::<[u8; 20]>();
    let mut ts_core: *mut goodix_ts_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut goodix_ts_core);
    let mut hw_ops: *const goodix_ts_hw_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *const goodix_ts_hw_ops);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err_out: {
        ret = (0 as i32);
        ts_core = (*(dev)).ts_core;
        hw_ops = (((*(ts_core)).hw_ops) as *const goodix_ts_hw_ops);
        ret = ((copy_from_user((((((&raw mut (i2c_msg_head))) as *mut [u8; 20])) as *mut core::ffi::c_void), ((arg) as *const core::ffi::c_void), (((20 as i32)) as u64))) as i32);
        if (ret) != 0 {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Copy data from user failed\n\0".as_ptr()) as *const u8), ((b"async_write\0".as_ptr()) as *const u8), (188 as i32)) };
            return ((14 as i32)).wrapping_neg();
        }
        reg_addr = (((((((((((*((((&raw mut (i2c_msg_head))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)).wrapping_add((((((*((((&raw mut (i2c_msg_head))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))).wrapping_add((((((*((((&raw mut (i2c_msg_head))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))).wrapping_add((((((*((((&raw mut (i2c_msg_head))) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))))) as u32);
        length = (((((((((((*((((&raw mut (i2c_msg_head))) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)).wrapping_add((((((*((((&raw mut (i2c_msg_head))) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))).wrapping_add((((((*((((&raw mut (i2c_msg_head))) as *mut u8)).wrapping_offset(((6 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))).wrapping_add((((((*((((&raw mut (i2c_msg_head))) as *mut u8)).wrapping_offset(((7 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))))) as u32);
        if ((length) > ((((16384 as i32)) as u32))) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] buffer too long:%d > %d\n\0".as_ptr()) as *const u8), ((b"async_write\0".as_ptr()) as *const u8), (196 as i32), length, (16384 as i32)) };
            return ((22 as i32)).wrapping_neg();
        }
        databuf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((length) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((length) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (!(!(databuf).is_null())) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Alloc memory failed\n\0".as_ptr()) as *const u8), ((b"async_write\0".as_ptr()) as *const u8), (202 as i32)) };
            return ((12 as i32)).wrapping_neg();
        }
        ret = ((copy_from_user(((databuf) as *mut core::ffi::c_void), (((((arg) as *mut u8)).wrapping_offset(((20 as i32)) as isize)) as *const core::ffi::c_void), ((length) as u64))) as i32);
        if (ret) != 0 {
            ret = ((14 as i32)).wrapping_neg();
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Copy data from user failed\n\0".as_ptr()) as *const u8), ((b"async_write\0".as_ptr()) as *const u8), (208 as i32)) };
            break '__lbl_err_out;
        }
        if ((((*(hw_ops)).write).unwrap_unchecked())(ts_core, reg_addr, databuf, length)) != 0 {
            ret = ((16 as i32)).wrapping_neg();
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Write data to device failed\n\0".as_ptr()) as *const u8), ((b"async_write\0".as_ptr()) as *const u8), (214 as i32)) };
        } else {
            ret = ((length) as i32);
        }
    } // label: err_out
    kfree(((databuf) as *const core::ffi::c_void));
    return ret;
    0 as i32
}

// source line 224
unsafe extern "C" fn init_cfg_data(mut cfg: *mut goodix_ic_config, mut arg: *mut core::ffi::c_void) -> i32 {
    let mut ret: i32 = (0 as i32);
    let mut length: u32 = 0 as u32;
    let mut i2c_msg_head: [u8; 20] = { let mut __init: [u8; 20] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    ret = ((copy_from_user((((((&raw mut (i2c_msg_head))) as *mut [u8; 20])) as *mut core::ffi::c_void), ((arg) as *const core::ffi::c_void), (((20 as i32)) as u64))) as i32);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Copy data from user failed\n\0".as_ptr()) as *const u8), ((b"init_cfg_data\0".as_ptr()) as *const u8), (232 as i32)) };
        return ((14 as i32)).wrapping_neg();
    }
    length = (((((((((((*((((&raw mut (i2c_msg_head))) as *mut u8)).wrapping_offset(((4 as i32)) as isize))) as i32)).wrapping_add((((((*((((&raw mut (i2c_msg_head))) as *mut u8)).wrapping_offset(((5 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))).wrapping_add((((((*((((&raw mut (i2c_msg_head))) as *mut u8)).wrapping_offset(((6 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))).wrapping_add((((((*((((&raw mut (i2c_msg_head))) as *mut u8)).wrapping_offset(((7 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))))) as u32);
    if ((length) > ((((4096 as i32)) as u32))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] buffer too long:%d > %d\n\0".as_ptr()) as *const u8), ((b"init_cfg_data\0".as_ptr()) as *const u8), (239 as i32), length, (16384 as i32)) };
        return ((22 as i32)).wrapping_neg();
    }
    ret = ((copy_from_user((((((&raw mut (*(cfg)).data)) as *mut u8)) as *mut core::ffi::c_void), (((((arg) as *mut u8)).wrapping_offset(((20 as i32)) as isize)) as *const core::ffi::c_void), ((length) as u64))) as i32);
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Copy data from user failed\n\0".as_ptr()) as *const u8), ((b"init_cfg_data\0".as_ptr()) as *const u8), (244 as i32)) };
        return ((14 as i32)).wrapping_neg();
    }
    (*(cfg)).len = ((length) as i32);
    return (0 as i32);
}

// source line 259
unsafe extern "C" fn goodix_tools_ioctl(mut filp: *mut file, mut cmd: u32, mut arg: u64) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut dev: *mut goodix_tools_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut goodix_tools_dev);
    let mut ts_core: *mut goodix_ts_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut goodix_ts_core);
    let mut hw_ops: *const goodix_ts_hw_ops = (core::ptr::null_mut::<core::ffi::c_void>() as *const goodix_ts_hw_ops);
    let mut temp_cfg: *mut goodix_ic_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut goodix_ic_config);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err_out: {
        ret = (0 as i32);
        dev = (((*(filp)).private_data) as *mut goodix_tools_dev);
        temp_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut goodix_ic_config);
        if (!(!((*(dev)).ts_core).is_null())) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Tools module not register\n\0".as_ptr()) as *const u8), ((b"goodix_tools_ioctl\0".as_ptr()) as *const u8), (269 as i32)) };
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        ts_core = (*(dev)).ts_core;
        hw_ops = (((*(ts_core)).hw_ops) as *const goodix_ts_hw_ops);
        if ((((((cmd) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) != ((((71 as i32)) as u32))) {
            { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Bad magic num:%c\n\0".as_ptr()) as *const u8), ((b"goodix_tools_ioctl\0".as_ptr()) as *const u8), (276 as i32), ((((cmd) >> (((8 as i32)) as u32))) & ((((255 as i32)) as u32)))) };
            return ((((25 as i32)).wrapping_neg()) as i64);
        }
        match ((((cmd) & ((((!((1073676288 as i32)))) as u32)))) as i128) {
            18176 => '__kf_sw_1: {
                if ((arg) == ((((1 as i32)) as u64))) {
                    (((*(hw_ops)).irq_enable).unwrap_unchecked())(ts_core, ((1 as i32)) != 0);
                    mutex_lock((((&raw mut (*(dev)).mutex)) as *mut mutex));
                    { let __lp = ((&raw mut (*(dev)).ops_mode)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as i32)) as u32))); *__lp = __nv; __nv };
                    mutex_unlock((((&raw mut (*(dev)).mutex)) as *mut mutex));
                    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] IRQ enabled\n\0".as_ptr()) as *const u8), ((b"goodix_tools_ioctl\0".as_ptr()) as *const u8), (287 as i32)) };
                } else {
                    if ((arg) == ((0 as u64))) {
                        (((*(hw_ops)).irq_enable).unwrap_unchecked())(ts_core, ((0 as i32)) != 0);
                        mutex_lock((((&raw mut (*(dev)).mutex)) as *mut mutex));
                        { let __lp = ((&raw mut (*(dev)).ops_mode)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((4 as i32)))) as u32))); *__lp = __nv; __nv };
                        mutex_unlock((((&raw mut (*(dev)).mutex)) as *mut mutex));
                        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] IRQ disabled\n\0".as_ptr()) as *const u8), ((b"goodix_tools_ioctl\0".as_ptr()) as *const u8), (293 as i32)) };
                    } else {
                        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] Irq aready set with, arg = %ld\n\0".as_ptr()) as *const u8), ((b"goodix_tools_ioctl\0".as_ptr()) as *const u8), (295 as i32), arg) };
                    }
                }
                ret = (0 as i32);
                break '__kf_sw_1;
            },
            18184 => '__kf_sw_1: {
                if ((arg) == ((0 as u64))) {
                    goodix_ts_blocking_notify((((5 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                } else {
                    goodix_ts_blocking_notify((((6 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                }
                break '__kf_sw_1;
            },
            18177 => '__kf_sw_1: {
                (((*(hw_ops)).reset).unwrap_unchecked())(ts_core, (100 as i32));
                break '__kf_sw_1;
            },
            1073760002 => '__kf_sw_1: {
                { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] the GTP_SEND_COMMAND function has been removed\n\0".as_ptr()) as *const u8), ((b"goodix_tools_ioctl\0".as_ptr()) as *const u8), (310 as i32)) };
                ret = ((22 as i32)).wrapping_neg();
                break '__kf_sw_1;
            },
            1073760003 => '__kf_sw_1: {
                temp_cfg = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((4100u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((4100u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut goodix_ic_config);
                if (!(!(temp_cfg).is_null())) {
                    { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Memory allco err\n\0".as_ptr()) as *const u8), ((b"goodix_tools_ioctl\0".as_ptr()) as *const u8), (316 as i32)) };
                    ret = ((12 as i32)).wrapping_neg();
                    break '__lbl_err_out;
                }
                ret = init_cfg_data(temp_cfg, ((arg) as *mut core::ffi::c_void));
                if (((!((ret) != 0))) && (((*(hw_ops)).send_config).is_some())) {
                    ret = (((*(hw_ops)).send_config).unwrap_unchecked())(ts_core, (((&raw mut (*(temp_cfg)).data)) as *mut u8), (*(temp_cfg)).len);
                    if (ret) != 0 {
                        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Failed send config\n\0".as_ptr()) as *const u8), ((b"goodix_tools_ioctl\0".as_ptr()) as *const u8), (325 as i32)) };
                        ret = ((11 as i32)).wrapping_neg();
                    } else {
                        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] Send config success\n\0".as_ptr()) as *const u8), ((b"goodix_tools_ioctl\0".as_ptr()) as *const u8), (328 as i32)) };
                        ret = (0 as i32);
                    }
                }
                kfree(((temp_cfg) as *const core::ffi::c_void));
                temp_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut goodix_ic_config);
                break '__kf_sw_1;
            },
            1073760007 => '__kf_sw_1: {
                ret = read_config_data(ts_core, ((arg) as *mut core::ffi::c_void));
                if ((ret) > ((0 as i32))) {
                    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] success read config:len=%d\n\0".as_ptr()) as *const u8), ((b"goodix_tools_ioctl\0".as_ptr()) as *const u8), (338 as i32), ret) };
                } else {
                    { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed read config:ret=0x%x\n\0".as_ptr()) as *const u8), ((b"goodix_tools_ioctl\0".as_ptr()) as *const u8), (340 as i32), ret) };
                }
                break '__kf_sw_1;
            },
            2147501828 => '__kf_sw_1: {
                ret = async_read(dev, ((arg) as *mut core::ffi::c_void));
                if ((ret) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Async data read failed\n\0".as_ptr()) as *const u8), ((b"goodix_tools_ioctl\0".as_ptr()) as *const u8), (345 as i32)) };
                }
                break '__kf_sw_1;
            },
            2147501829 => '__kf_sw_1: {
                { {
}
_printk(((b"\x016[GTP-INF][%s:%d] unsupport sync read\n\0".as_ptr()) as *const u8), ((b"goodix_tools_ioctl\0".as_ptr()) as *const u8), (348 as i32)) };
                break '__kf_sw_1;
            },
            1073760006 => '__kf_sw_1: {
                ret = async_write(dev, ((arg) as *mut core::ffi::c_void));
                if ((ret) < ((0 as i32))) {
                    { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Async data write failed\n\0".as_ptr()) as *const u8), ((b"goodix_tools_ioctl\0".as_ptr()) as *const u8), (353 as i32)) };
                }
                break '__kf_sw_1;
            },
            2147501833 => '__kf_sw_1: {
                ret = ((copy_to_user(((((arg) as *mut u8)) as *mut core::ffi::c_void), (((((&raw const (goodix_tools_ver))) as *const u16)) as *const core::ffi::c_void), (2u64))) as i32);
                if (ret) != 0 {
                    { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] failed copy driver version info to user\n\0".as_ptr()) as *const u8), ((b"goodix_tools_ioctl\0".as_ptr()) as *const u8), (358 as i32)) };
                }
                break '__kf_sw_1;
            },
            1073760010 => '__kf_sw_1: {
                (*(ts_core)).tools_ctrl_sync = (!((!((arg) != 0))));
                { {
}
_printk(((b"\x016[GTP-INF][%s:%d] set tools ctrl sync %d\n\0".as_ptr()) as *const u8), ((b"goodix_tools_ioctl\0".as_ptr()) as *const u8), (362 as i32), (((*(ts_core)).tools_ctrl_sync) as i32)) };
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                { {
}
_printk(((b"\x016[GTP-INF][%s:%d] Invalid cmd\n\0".as_ptr()) as *const u8), ((b"goodix_tools_ioctl\0".as_ptr()) as *const u8), (365 as i32)) };
                ret = ((25 as i32)).wrapping_neg();
                break '__kf_sw_1;
            },
        }
    } // label: err_out
    return ((ret) as i64);
    0 as i64
}

// source line 386
unsafe extern "C" fn goodix_tools_open(mut inode: *mut inode, mut filp: *mut file) -> i32 {
    let mut ret: i32 = (0 as i32);
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] try open tool\n\0".as_ptr()) as *const u8), ((b"goodix_tools_open\0".as_ptr()) as *const u8), (390 as i32)) };
    ret = goodix_register_ext_module_no_wait((((&raw mut (*(goodix_tools_dev)).module)) as *mut goodix_ext_module));
    if (ret) != 0 {
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] failed register to core module\n\0".as_ptr()) as *const u8), ((b"goodix_tools_open\0".as_ptr()) as *const u8), (394 as i32)) };
        return ((14 as i32)).wrapping_neg();
    }
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] success open tools\n\0".as_ptr()) as *const u8), ((b"goodix_tools_open\0".as_ptr()) as *const u8), (397 as i32)) };
    goodix_ts_blocking_notify((((5 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    (*(filp)).private_data = ((goodix_tools_dev) as *mut core::ffi::c_void);
    atomic_set((((&raw mut (*(goodix_tools_dev)).in_use)) as *mut atomic_t), (1 as i32));
    return (0 as i32);
}

// source line 404
unsafe extern "C" fn goodix_tools_release(mut inode: *mut inode, mut filp: *mut file) -> i32 {
    let mut ret: i32 = (0 as i32);
    (*((*(goodix_tools_dev)).ts_core)).tools_ctrl_sync = ((0 as i32)) != 0;
    atomic_set((((&raw mut (*(goodix_tools_dev)).in_use)) as *mut atomic_t), (0 as i32));
    goodix_ts_blocking_notify((((6 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    ret = goodix_unregister_ext_module((((&raw mut (*(goodix_tools_dev)).module)) as *mut goodix_ext_module));
    return ret;
}

// source line 416
unsafe extern "C" fn goodix_tools_module_init(mut core_data: *mut goodix_ts_core, mut module: *mut goodix_ext_module) -> i32 {
    let mut tools_dev: *mut goodix_tools_dev = (((*(module)).priv_data) as *mut goodix_tools_dev);
    if !(core_data).is_null() {
        (*(tools_dev)).ts_core = core_data;
    } else {
        return ((19 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 429
unsafe extern "C" fn goodix_tools_module_exit(mut core_data: *mut goodix_ts_core, mut module: *mut goodix_ext_module) -> i32 {
    let mut tools_dev: *mut goodix_tools_dev = (((*(module)).priv_data) as *mut goodix_tools_dev);
    {
        if debug_log_flag {
            { {
}
_printk(((b"\x016[GTP-DBG][%s:%d] tools module unregister\n\0".as_ptr()) as *const u8), ((b"goodix_tools_module_exit\0".as_ptr()) as *const u8), (433 as i32)) };
        }
    }
    if (atomic_read((((((&raw mut (*(tools_dev)).in_use)) as *mut atomic_t)) as *const atomic_t))) != 0 {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] tools module busy, please close it then retry\n\0".as_ptr()) as *const u8), ((b"goodix_tools_module_exit\0".as_ptr()) as *const u8), (435 as i32)) };
        return ((16 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 467
#[unsafe(no_mangle)]
pub unsafe extern "C" fn goodix_tools_init() -> i32 {
    let mut ret: i32 = 0 as i32;
    goodix_tools_dev = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((264u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((264u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut goodix_tools_dev);
    if ((goodix_tools_dev) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut goodix_tools_dev))) {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Memory allco err\n\0".as_ptr()) as *const u8), ((b"goodix_tools_init\0".as_ptr()) as *const u8), (473 as i32)) };
        return ((12 as i32)).wrapping_neg();
    }
    INIT_LIST_HEAD((((&raw mut (*(goodix_tools_dev)).head)) as *mut list_head));
    (*(goodix_tools_dev)).ops_mode = (0 as u32);
    { let __lp = ((&raw mut (*(goodix_tools_dev)).ops_mode)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((4 as i32)) as u32))); *__lp = __nv; __nv };
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __init_waitqueue_head((((&raw mut (*(goodix_tools_dev)).wq)) as *mut wait_queue_head), ((b"&goodix_tools_dev->wq\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        __mutex_init((((&raw mut (*(goodix_tools_dev)).mutex)) as *mut mutex), ((b"&goodix_tools_dev->mutex\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
    }
    atomic_set((((&raw mut (*(goodix_tools_dev)).in_use)) as *mut atomic_t), (0 as i32));
    ((*(goodix_tools_dev)).module).funcs = (((((&raw mut (goodix_tools_module_funcs))) as *mut goodix_ext_module_funcs)) as *const goodix_ext_module_funcs);
    ((*(goodix_tools_dev)).module).name = ((b"gtp_tools\0".as_ptr()) as *mut u8);
    ((*(goodix_tools_dev)).module).priv_data = ((goodix_tools_dev) as *mut core::ffi::c_void);
    ((*(goodix_tools_dev)).module).priority = (((4 as i32)) as u32);
    ret = misc_register((((&raw mut (goodix_tools_miscdev))) as *mut miscdevice));
    if (ret) != 0 {
        { {
}
_printk(((b"\x013[GTP-ERR][%s:%d] Debug tools miscdev register failed\n\0".as_ptr()) as *const u8), ((b"goodix_tools_init\0".as_ptr()) as *const u8), (491 as i32)) };
    } else {
        { {
}
_printk(((b"\x016[GTP-INF][%s:%d] Debug tools miscdev register success\n\0".as_ptr()) as *const u8), ((b"goodix_tools_init\0".as_ptr()) as *const u8), (493 as i32)) };
    }
    return ret;
}

// source line 498
#[unsafe(no_mangle)]
pub unsafe extern "C" fn goodix_tools_exit() {
    misc_deregister((((&raw mut (goodix_tools_miscdev))) as *mut miscdevice));
    kfree(((goodix_tools_dev) as *const core::ffi::c_void));
    { {
}
_printk(((b"\x016[GTP-INF][%s:%d] Debug tools miscdev exit\n\0".as_ptr()) as *const u8), ((b"goodix_tools_exit\0".as_ptr()) as *const u8), (502 as i32)) };
}

