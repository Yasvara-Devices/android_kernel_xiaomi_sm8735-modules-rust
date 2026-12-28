// ===========================================================================
// LAYER 1: Module Core Logic — focaltech_ex_fun
// Source: qcom/opensource/touch-drivers/focaltech_touch/focaltech_ex_fun.c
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
    pub static mut rw_op: rwreg_operation_t = unsafe { core::mem::zeroed() };
    pub static fts_proc_fops: proc_ops = unsafe { { let mut __init: proc_ops = core::mem::zeroed();
__init.proc_read = Some(fts_debug_read);
__init.proc_write = Some(fts_debug_write);
__init } };
    pub static mut dev_attr_fts_fw_version: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"fts_fw_version\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(fts_fw_version_show);
__init.store = Some(fts_fw_version_store);
__init } };
    pub static mut dev_attr_fts_rw_reg: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"fts_rw_reg\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(fts_tprwreg_show);
__init.store = Some(fts_tprwreg_store);
__init } };
    pub static mut dev_attr_fts_driver_info: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"fts_driver_info\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(fts_driverinfo_show);
__init.store = Some(fts_driverinfo_store);
__init } };
    pub static mut dev_attr_fts_dump_reg: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"fts_dump_reg\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(fts_dumpreg_show);
__init.store = Some(fts_dumpreg_store);
__init } };
    pub static mut dev_attr_fts_hw_reset: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"fts_hw_reset\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(fts_hw_reset_show);
__init.store = Some(fts_hw_reset_store);
__init } };
    pub static mut dev_attr_fts_irq: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"fts_irq\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(fts_irq_show);
__init.store = Some(fts_irq_store);
__init } };
    pub static mut dev_attr_fts_boot_mode: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"fts_boot_mode\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(fts_bootmode_show);
__init.store = Some(fts_bootmode_store);
__init } };
    pub static mut dev_attr_fts_touch_point: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"fts_touch_point\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(fts_tpbuf_show);
__init.store = Some(fts_tpbuf_store);
__init } };
    pub static mut dev_attr_fts_log_level: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"fts_log_level\0".as_ptr()) as *const u8);
__init.attr.mode = (((420 as i32)) as u16);
__init.show = Some(fts_log_level_show);
__init.store = Some(fts_log_level_store);
__init } };
    pub static mut fts_attributes: [*mut attribute; 10] = unsafe { { let mut __init: [*mut attribute; 10] = core::mem::zeroed();
__init[0] = (((&raw mut (dev_attr_fts_fw_version).attr)) as *mut attribute);
__init[1] = (((&raw mut (dev_attr_fts_rw_reg).attr)) as *mut attribute);
__init[2] = (((&raw mut (dev_attr_fts_dump_reg).attr)) as *mut attribute);
__init[3] = (((&raw mut (dev_attr_fts_driver_info).attr)) as *mut attribute);
__init[4] = (((&raw mut (dev_attr_fts_hw_reset).attr)) as *mut attribute);
__init[5] = (((&raw mut (dev_attr_fts_irq).attr)) as *mut attribute);
__init[6] = (((&raw mut (dev_attr_fts_boot_mode).attr)) as *mut attribute);
__init[7] = (((&raw mut (dev_attr_fts_touch_point).attr)) as *mut attribute);
__init[8] = (((&raw mut (dev_attr_fts_log_level).attr)) as *mut attribute);
__init[9] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut attribute);
__init } };
    pub static mut fts_attribute_group: attribute_group = unsafe { { let mut __init: attribute_group = core::mem::zeroed();
__init.attrs = (((&raw mut (fts_attributes))) as *mut *mut attribute);
__init } };
}
use __globals::rw_op;
use __globals::fts_proc_fops;
use __globals::dev_attr_fts_fw_version;
use __globals::dev_attr_fts_rw_reg;
use __globals::dev_attr_fts_driver_info;
use __globals::dev_attr_fts_dump_reg;
use __globals::dev_attr_fts_hw_reset;
use __globals::dev_attr_fts_irq;
use __globals::dev_attr_fts_boot_mode;
use __globals::dev_attr_fts_touch_point;
use __globals::dev_attr_fts_log_level;
use __globals::fts_attributes;
use __globals::fts_attribute_group;

// source line 85
unsafe extern "C" fn fts_debug_write(mut filp: *mut file, mut buff: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut writebuf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut tmpbuf: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
    let mut buflen: i32 = 0 as i32;
    let mut writelen: i32 = 0 as i32;
    let mut ret: i32 = 0 as i32;
    let mut tmp: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
    let mut ts_data: *mut fts_ts_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fts_ts_data);
    let mut proc: *mut ftxxxx_proc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ftxxxx_proc);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_proc_write_err: {
        writebuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        tmpbuf = { let mut __init: [u8; 256] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        buflen = ((count) as i32);
        writelen = (0 as i32);
        ret = (0 as i32);
        ts_data = fts_data;
        proc = (((&raw mut (*(ts_data)).proc)) as *mut ftxxxx_proc);
        if ((((buflen) <= ((1 as i32)))) || (((((buflen) as u64)) > ((4096 as u64))))) {
            {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:apk proc wirte count(%d>%d) fail\n\0".as_ptr()) as *const u8), ((b"fts_debug_write\0".as_ptr()) as *const u8), buflen, (((4096 as u64)) as i32)) };
            }
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        if ((buflen) > ((256 as i32))) {
            writebuf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((buflen) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((buflen) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
            if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)) == (writebuf)) {
                {
                    { {
}
_printk(((b"\x013[FTS_TS/E]%s:apk proc wirte buf zalloc fail\n\0".as_ptr()) as *const u8), ((b"fts_debug_write\0".as_ptr()) as *const u8)) };
                }
                return ((((12 as i32)).wrapping_neg()) as i64);
            }
        } else {
            writebuf = (((&raw mut (tmpbuf))) as *mut u8);
        }
        if (copy_from_user(((writebuf) as *mut core::ffi::c_void), ((buff) as *const core::ffi::c_void), ((buflen) as u64))) != 0 {
            {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:[APK]: copy from user error!!\n\0".as_ptr()) as *const u8), ((b"fts_debug_write\0".as_ptr()) as *const u8)) };
            }
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_proc_write_err;
        }
        (*(proc)).opmode = (*(writebuf).wrapping_offset(((0 as i32)) as isize));
        match (((((*(proc)).opmode) as i32)) as i128) {
            8 => '__kf_sw_1: {
                if (((((*(writebuf).wrapping_offset(((1 as i32)) as isize))) as i32)) == ((0 as i32))) {
                } else {
                }
                break '__kf_sw_1;
            },
            1 => '__kf_sw_1: {
                (*((((&raw mut (*(proc)).cmd)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (*(writebuf).wrapping_offset(((1 as i32)) as isize));
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                ret = fts_write_reg((*(writebuf).wrapping_offset(((1 as i32)) as isize)), (*(writebuf).wrapping_offset(((2 as i32)) as isize)));
                if ((ret) < ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x013[FTS_TS/E]%s:PROC_WRITE_REGISTER write error\n\0".as_ptr()) as *const u8), ((b"fts_debug_write\0".as_ptr()) as *const u8)) };
                    }
                    break '__lbl_proc_write_err;
                }
                break '__kf_sw_1;
            },
            7 => '__kf_sw_1: {
                writelen = ((buflen).wrapping_sub((1 as i32)));
                if ((writelen) >= ((16 as i32))) {
                    {
                        { {
}
_printk(((b"\x013[FTS_TS/E]%s:cmd(PROC_READ_DATA) len(%d) fail\n\0".as_ptr()) as *const u8), ((b"fts_debug_write\0".as_ptr()) as *const u8), writelen) };
                    }
                    break '__lbl_proc_write_err;
                }
                memcpy((((((&raw mut (*(proc)).cmd)) as *mut u8)) as *mut core::ffi::c_void), (((writebuf).wrapping_offset(((1 as i32)) as isize)) as *const core::ffi::c_void), ((writelen) as u64));
                (*(proc)).cmd_len = ((writelen) as u8);
                ret = fts_write((writebuf).wrapping_offset(((1 as i32)) as isize), ((writelen) as u32));
                if ((ret) < ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x013[FTS_TS/E]%s:PROC_READ_DATA write error\n\0".as_ptr()) as *const u8), ((b"fts_debug_write\0".as_ptr()) as *const u8)) };
                    }
                    break '__lbl_proc_write_err;
                }
                break '__kf_sw_1;
            },
            6 => '__kf_sw_1: {
                writelen = ((buflen).wrapping_sub((1 as i32)));
                ret = fts_write((writebuf).wrapping_offset(((1 as i32)) as isize), ((writelen) as u32));
                if ((ret) < ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x013[FTS_TS/E]%s:PROC_WRITE_DATA write error\n\0".as_ptr()) as *const u8), ((b"fts_debug_write\0".as_ptr()) as *const u8)) };
                    }
                    break '__lbl_proc_write_err;
                }
                break '__kf_sw_1;
            },
            10 => '__kf_sw_1: {
                break '__kf_sw_1;
            },
            11 => '__kf_sw_1: {
                snprintf((((&raw mut (tmp))) as *mut u8), (((256 as i32)) as u64), ((b"%s\0".as_ptr()) as *const u8), (writebuf).wrapping_offset(((1 as i32)) as isize));
                (*((((&raw mut (tmp))) as *mut u8)).wrapping_offset((((buflen).wrapping_sub((1 as i32)))) as isize)) = (0 as u8);
                if ((strncmp((((((&raw mut (tmp))) as *mut u8)) as *const u8), ((b"focal_driver\0".as_ptr()) as *const u8), (((12 as i32)) as u64))) == ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x016[FTS_TS/I]%s:APK execute HW Reset\n\0".as_ptr()) as *const u8), ((b"fts_debug_write\0".as_ptr()) as *const u8)) };
                    }
                    fts_reset_proc((0 as i32));
                }
                break '__kf_sw_1;
            },
            13 => '__kf_sw_1: {
                if (((0 as i32)) == ((((*(writebuf).wrapping_offset(((1 as i32)) as isize))) as i32))) {
                    (*(ts_data)).fw_is_running = (1 as i32);
                } else {
                    (*(ts_data)).fw_is_running = (0 as i32);
                }
                break '__kf_sw_1;
            },
            14 => '__kf_sw_1: {
                if (((0 as i32)) == ((((*(writebuf).wrapping_offset(((1 as i32)) as isize))) as i32))) {
                    fts_enter_test_environment(((0 as i32)) != 0);
                } else {
                    fts_enter_test_environment(((1 as i32)) != 0);
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                break '__kf_sw_1;
            },
        }
        ret = buflen;
    } // label: proc_write_err
    if ((((buflen) > ((256 as i32)))) && (!(writebuf).is_null())) {
        kfree(((writebuf) as *const core::ffi::c_void));
        writebuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    return ((ret) as i64);
    0 as i64
}

// source line 212
unsafe extern "C" fn fts_debug_read(mut filp: *mut file, mut buff: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut ret: i32 = 0 as i32;
    let mut num_read_chars: i32 = 0 as i32;
    let mut buflen: i32 = 0 as i32;
    let mut readbuf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut tmpbuf: [u8; 256] = core::mem::zeroed::<[u8; 256]>();
    let mut ts_data: *mut fts_ts_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut fts_ts_data);
    let mut proc: *mut ftxxxx_proc = (core::ptr::null_mut::<core::ffi::c_void>() as *mut ftxxxx_proc);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_proc_read_err: {
        ret = (0 as i32);
        num_read_chars = (0 as i32);
        buflen = ((count) as i32);
        readbuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        tmpbuf = { let mut __init: [u8; 256] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        ts_data = fts_data;
        proc = (((&raw mut (*(ts_data)).proc)) as *mut ftxxxx_proc);
        if ((((buflen) <= ((0 as i32)))) || (((((buflen) as u64)) > ((4096 as u64))))) {
            {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:apk proc read count(%d>%d) fail\n\0".as_ptr()) as *const u8), ((b"fts_debug_read\0".as_ptr()) as *const u8), buflen, (((4096 as u64)) as i32)) };
            }
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        if ((buflen) > ((256 as i32))) {
            readbuf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((buflen) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((buflen) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
            if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8)) == (readbuf)) {
                {
                    { {
}
_printk(((b"\x013[FTS_TS/E]%s:apk proc wirte buf zalloc fail\n\0".as_ptr()) as *const u8), ((b"fts_debug_read\0".as_ptr()) as *const u8)) };
                }
                return ((((12 as i32)).wrapping_neg()) as i64);
            }
        } else {
            readbuf = (((&raw mut (tmpbuf))) as *mut u8);
        }
        match (((((*(proc)).opmode) as i32)) as i128) {
            1 => '__kf_sw_1: {
                num_read_chars = (1 as i32);
                ret = fts_read_reg((*((((&raw mut (*(proc)).cmd)) as *mut u8)).wrapping_offset(((0 as i32)) as isize)), ((((readbuf).wrapping_offset(((0 as i32)) as isize))) as *mut u8));
                if ((ret) < ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x013[FTS_TS/E]%s:PROC_READ_REGISTER read error\n\0".as_ptr()) as *const u8), ((b"fts_debug_read\0".as_ptr()) as *const u8)) };
                    }
                    break '__lbl_proc_read_err;
                }
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                break '__kf_sw_1;
            },
            7 => '__kf_sw_1: {
                num_read_chars = buflen;
                ret = fts_read((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8), (0 as u32), readbuf, ((num_read_chars) as u32));
                if ((ret) < ((0 as i32))) {
                    {
                        { {
}
_printk(((b"\x013[FTS_TS/E]%s:PROC_READ_DATA read error\n\0".as_ptr()) as *const u8), ((b"fts_debug_read\0".as_ptr()) as *const u8)) };
                    }
                    break '__lbl_proc_read_err;
                }
                break '__kf_sw_1;
            },
            6 => '__kf_sw_1: {
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                break '__kf_sw_1;
            },
        }
        if (copy_to_user(((buff) as *mut core::ffi::c_void), ((readbuf) as *const core::ffi::c_void), ((num_read_chars) as u64))) != 0 {
            {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:copy to user error\n\0".as_ptr()) as *const u8), ((b"fts_debug_read\0".as_ptr()) as *const u8)) };
            }
            ret = ((14 as i32)).wrapping_neg();
            break '__lbl_proc_read_err;
        }
        ret = num_read_chars;
    } // label: proc_read_err
    if ((((buflen) > ((256 as i32)))) && (!(readbuf).is_null())) {
        kfree(((readbuf) as *const core::ffi::c_void));
        readbuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    }
    return ((ret) as i64);
    0 as i64
}

// source line 501
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fts_create_apk_debug_channel(mut ts_data: *mut fts_ts_data) -> i32 {
    let mut proc: *mut ftxxxx_proc = (((&raw mut (*(ts_data)).proc)) as *mut ftxxxx_proc);
    (*(proc)).proc_entry = proc_create(((b"ftxxxx-debug\0".as_ptr()) as *const u8), (((511 as i32)) as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry), (((&raw const (fts_proc_fops))) as *const proc_ops));
    if (((core::ptr::null_mut::<core::ffi::c_void>() as *mut proc_dir_entry)) == ((*(proc)).proc_entry)) {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:create proc entry fail\n\0".as_ptr()) as *const u8), ((b"fts_create_apk_debug_channel\0".as_ptr()) as *const u8)) };
        }
        return ((12 as i32)).wrapping_neg();
    }
    {
        { {
}
_printk(((b"\x016[FTS_TS/I]%s:Create proc entry success!\n\0".as_ptr()) as *const u8), ((b"fts_create_apk_debug_channel\0".as_ptr()) as *const u8)) };
    }
    return (0 as i32);
}

// source line 525
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fts_release_apk_debug_channel(mut ts_data: *mut fts_ts_data) {
    let mut proc: *mut ftxxxx_proc = (((&raw mut (*(ts_data)).proc)) as *mut ftxxxx_proc);
    if !((*(proc)).proc_entry).is_null() {
        proc_remove((*(proc)).proc_entry);
    }
}

// source line 542
unsafe extern "C" fn fts_hw_reset_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut input_dev: *mut input_dev = (*(fts_data)).input_dev;
    let mut count: i64 = (0 as i64);
    mutex_lock((((&raw mut (*(input_dev)).mutex)) as *mut mutex));
    fts_reset_proc((0 as i32));
    count = ((snprintf(buf, (4096 as u64), ((b"hw reset executed\n\0".as_ptr()) as *const u8))) as i64);
    mutex_unlock((((&raw mut (*(input_dev)).mutex)) as *mut mutex));
    return count;
}

// source line 556
unsafe extern "C" fn fts_hw_reset_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    return ((((1 as i32)).wrapping_neg()) as i64);
}

// source line 564
unsafe extern "C" fn fts_irq_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut count: i64 = (0 as i64);
    let mut desc: *mut irq_desc = irq_to_desc((((*(fts_data)).irq) as u32));
    count = ((snprintf(buf, (4096 as u64), ((b"irq_depth:%d\n\0".as_ptr()) as *const u8), (*(desc)).depth)) as i64);
    return count;
}

// source line 575
unsafe extern "C" fn fts_irq_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut input_dev: *mut input_dev = (*(fts_data)).input_dev;
    mutex_lock((((&raw mut (*(input_dev)).mutex)) as *mut mutex));
    if (((((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((49 as i32))) {
        {
            { {
}
_printk(((b"\x016[FTS_TS/I]%s:enable irq\n\0".as_ptr()) as *const u8), ((b"fts_irq_store\0".as_ptr()) as *const u8)) };
        }
        fts_irq_enable();
    } else {
        if (((((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((48 as i32))) {
            {
                { {
}
_printk(((b"\x016[FTS_TS/I]%s:disable irq\n\0".as_ptr()) as *const u8), ((b"fts_irq_store\0".as_ptr()) as *const u8)) };
            }
            fts_irq_disable();
        }
    }
    mutex_unlock((((&raw mut (*(input_dev)).mutex)) as *mut mutex));
    return ((count) as i64);
}

// source line 594
unsafe extern "C" fn fts_bootmode_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut input_dev: *mut input_dev = (*(fts_data)).input_dev;
    mutex_lock((((&raw mut (*(input_dev)).mutex)) as *mut mutex));
    if (((((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((49 as i32))) {
        {
            { {
}
_printk(((b"\x016[FTS_TS/I]%s:[EX-FUN]set to boot mode\n\0".as_ptr()) as *const u8), ((b"fts_bootmode_store\0".as_ptr()) as *const u8)) };
        }
        (*(fts_data)).fw_is_running = (0 as i32);
    } else {
        if (((((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((48 as i32))) {
            {
                { {
}
_printk(((b"\x016[FTS_TS/I]%s:[EX-FUN]set to fw mode\n\0".as_ptr()) as *const u8), ((b"fts_bootmode_store\0".as_ptr()) as *const u8)) };
            }
            (*(fts_data)).fw_is_running = (1 as i32);
        }
    }
    mutex_unlock((((&raw mut (*(input_dev)).mutex)) as *mut mutex));
    return ((count) as i64);
}

// source line 615
unsafe extern "C" fn fts_bootmode_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut count: i64 = (0 as i64);
    let mut input_dev: *mut input_dev = (*(fts_data)).input_dev;
    mutex_lock((((&raw mut (*(input_dev)).mutex)) as *mut mutex));
    if (((1 as i32)) == ((*(fts_data)).fw_is_running)) {
        count = ((snprintf(buf, (4096 as u64), ((b"tp is in fw mode\n\0".as_ptr()) as *const u8))) as i64);
    } else {
        count = ((snprintf(buf, (4096 as u64), ((b"tp is in boot mode\n\0".as_ptr()) as *const u8))) as i64);
    }
    mutex_unlock((((&raw mut (*(input_dev)).mutex)) as *mut mutex));
    return count;
}

// source line 635
unsafe extern "C" fn fts_fw_version_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut ts_data: *mut fts_ts_data = fts_data;
    let mut input_dev: *mut input_dev = (*(ts_data)).input_dev;
    let mut num_read_chars: i64 = (0 as i64);
    let mut fwver: u8 = (0 as u8);
    mutex_lock((((&raw mut (*(input_dev)).mutex)) as *mut mutex));
    fts_read_reg((((166 as i32)) as u8), (((&raw mut (fwver))) as *mut u8));
    if ((((((fwver) as i32)) == ((255 as i32)))) || (((((fwver) as i32)) == ((0 as i32))))) {
        num_read_chars = ((snprintf(buf, (4096 as u64), ((b"get tp fw version fail!\n\0".as_ptr()) as *const u8))) as i64);
    } else {
        num_read_chars = ((snprintf(buf, (4096 as u64), ((b"%02x\n\0".as_ptr()) as *const u8), ((fwver) as i32))) as i64);
    }
    mutex_unlock((((&raw mut (*(input_dev)).mutex)) as *mut mutex));
    return num_read_chars;
}

// source line 661
unsafe extern "C" fn fts_fw_version_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    return ((((1 as i32)).wrapping_neg()) as i64);
}

// source line 669
unsafe extern "C" fn fts_tprwreg_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut count: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut input_dev: *mut input_dev = (*(fts_data)).input_dev;
    mutex_lock((((&raw mut (*(input_dev)).mutex)) as *mut mutex));
    if (((rw_op).len) < ((0 as i32))) {
        count = snprintf(buf, (4096 as u64), ((b"Invalid cmd line\n\0".as_ptr()) as *const u8));
    } else {
        if (((rw_op).len) == ((1 as i32))) {
            if (((0 as i32)) == ((rw_op).r#type)) {
                if (((rw_op).res) == ((0 as i32))) {
                    count = snprintf(buf, (4096 as u64), ((b"Read %02X: %02X\n\0".as_ptr()) as *const u8), (rw_op).reg, (rw_op).val);
                } else {
                    count = snprintf(buf, (4096 as u64), ((b"Read %02X failed, ret: %d\n\0".as_ptr()) as *const u8), (rw_op).reg, (rw_op).res);
                }
            } else {
                if (((rw_op).res) == ((0 as i32))) {
                    count = snprintf(buf, (4096 as u64), ((b"Write %02X, %02X success\n\0".as_ptr()) as *const u8), (rw_op).reg, (rw_op).val);
                } else {
                    count = snprintf(buf, (4096 as u64), ((b"Write %02X failed, ret: %d\n\0".as_ptr()) as *const u8), (rw_op).reg, (rw_op).res);
                }
            }
        } else {
            if (((0 as i32)) == ((rw_op).r#type)) {
                count = snprintf(buf, (4096 as u64), ((b"Read Reg: [%02X]-[%02X]\n\0".as_ptr()) as *const u8), (rw_op).reg, (((rw_op).reg).wrapping_add((rw_op).len)));
                { let __old = count; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"Result: \0".as_ptr()) as *const u8))); count = __nv; __nv };
                if ((rw_op).res) != 0 {
                    { let __old = count; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"failed, ret: %d\n\0".as_ptr()) as *const u8), (rw_op).res)); count = __nv; __nv };
                } else {
                    if !((rw_op).opbuf).is_null() {
                        {
                            i = (0 as i32);
                            let mut __kf_first_1: bool = true;
                            '__kf_loop_1: loop {
                                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                if !(((i) < ((rw_op).len))) { break '__kf_loop_1; }
                                { let __old = count; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"%02X \0".as_ptr()) as *const u8), (((*((rw_op).opbuf).wrapping_offset((i) as isize))) as i32))); count = __nv; __nv };
                            }
                        }
                        { let __old = count; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"\n\0".as_ptr()) as *const u8))); count = __nv; __nv };
                    }
                }
            } else {
                count = snprintf(buf, (4096 as u64), ((b"Write Reg: [%02X]-[%02X]\n\0".as_ptr()) as *const u8), (rw_op).reg, (((((rw_op).reg).wrapping_add((rw_op).len))).wrapping_sub((1 as i32))));
                { let __old = count; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"Write Data: \0".as_ptr()) as *const u8))); count = __nv; __nv };
                if !((rw_op).opbuf).is_null() {
                    {
                        i = (1 as i32);
                        let mut __kf_first_2: bool = true;
                        '__kf_loop_2: loop {
                            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((i) < ((rw_op).len))) { break '__kf_loop_2; }
                            { let __old = count; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"%02X \0".as_ptr()) as *const u8), (((*((rw_op).opbuf).wrapping_offset((i) as isize))) as i32))); count = __nv; __nv };
                        }
                    }
                    { let __old = count; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"\n\0".as_ptr()) as *const u8))); count = __nv; __nv };
                }
                if ((rw_op).res) != 0 {
                    { let __old = count; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"Result: failed, ret: %d\n\0".as_ptr()) as *const u8), (rw_op).res)); count = __nv; __nv };
                } else {
                    { let __old = count; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"Result: success\n\0".as_ptr()) as *const u8))); count = __nv; __nv };
                }
            }
        }
    }
    mutex_unlock((((&raw mut (*(input_dev)).mutex)) as *mut mutex));
    return ((count) as i64);
}

// source line 734
unsafe extern "C" fn shex_to_int(mut hex_buf: *const u8, mut size: i32) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut base: i32 = (1 as i32);
    let mut value: i32 = (0 as i32);
    let mut single: u8 = 0 as u8;
    {
        i = ((size).wrapping_sub((1 as i32)));
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_sub(1); i = __nv; __old }; }
            if !(((i) >= ((0 as i32)))) { break '__kf_loop_1; }
            single = (*(hex_buf).wrapping_offset((i) as isize));
            if ((((((single) as i32)) >= ((48 as i32)))) && (((((single) as i32)) <= ((57 as i32))))) {
                { let __old = value; let __nv = __old.wrapping_add(((((((single) as i32)).wrapping_sub((48 as i32)))).wrapping_mul(base))); value = __nv; __nv };
            } else {
                if ((((((single) as i32)) >= ((97 as i32)))) && (((((single) as i32)) <= ((122 as i32))))) {
                    { let __old = value; let __nv = __old.wrapping_add(((((((((single) as i32)).wrapping_sub((97 as i32)))).wrapping_add((10 as i32)))).wrapping_mul(base))); value = __nv; __nv };
                } else {
                    if ((((((single) as i32)) >= ((65 as i32)))) && (((((single) as i32)) <= ((90 as i32))))) {
                        { let __old = value; let __nv = __old.wrapping_add(((((((((single) as i32)).wrapping_sub((65 as i32)))).wrapping_add((10 as i32)))).wrapping_mul(base))); value = __nv; __nv };
                    } else {
                        return ((22 as i32)).wrapping_neg();
                    }
                }
            }
            { let __old = base; let __nv = __old.wrapping_mul((16 as i32)); base = __nv; __nv };
        }
    }
    return value;
}

// source line 761
unsafe extern "C" fn shex_to_u8(mut hex_buf: *const u8, mut size: i32) -> u8 {
    return ((shex_to_int(hex_buf, size)) as u8);
}

// source line 772
unsafe extern "C" fn fts_parse_buf(mut buf: *const u8, mut cmd_len: u64) -> i32 {
    let mut length: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut tmpbuf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    (rw_op).reg = ((shex_to_u8((buf).wrapping_offset(((1 as i32)) as isize), (2 as i32))) as i32);
    length = shex_to_int((buf).wrapping_offset(((3 as i32)) as isize), (2 as i32));
    if (((((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) == ((49 as i32))) {
        (rw_op).len = length;
        (rw_op).r#type = (0 as i32);
    } else {
        if ((cmd_len) < (((((((length).wrapping_mul((2 as i32)))).wrapping_add((5 as i32)))) as u64))) {
            { {
}
_printk(((b"\x013data invalided!\n\0".as_ptr()) as *const u8)) };
            return ((22 as i32)).wrapping_neg();
        }
        (rw_op).r#type = (1 as i32);
        (rw_op).len = ((length).wrapping_add((1 as i32)));
    }
    if (((rw_op).len) > ((0 as i32))) {
        tmpbuf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((rw_op).len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((rw_op).len) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (!(!(tmpbuf).is_null())) {
            {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:allocate memory failed!\n\n\0".as_ptr()) as *const u8), ((b"fts_parse_buf\0".as_ptr()) as *const u8)) };
            }
            return ((12 as i32)).wrapping_neg();
        }
        if (((1 as i32)) == ((rw_op).r#type)) {
            (*(tmpbuf).wrapping_offset(((0 as i32)) as isize)) = (((((rw_op).reg) & ((255 as i32)))) as u8);
            {
                i = (1 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((rw_op).len))) { break '__kf_loop_1; }
                    (*(tmpbuf).wrapping_offset((i) as isize)) = shex_to_u8((((buf).wrapping_offset(((5 as i32)) as isize)).wrapping_offset((((i).wrapping_mul((2 as i32)))) as isize)).wrapping_offset((((2 as i32)) as isize).wrapping_neg()), (2 as i32));
                }
            }
        }
        (rw_op).opbuf = tmpbuf;
    }
    return (rw_op).len;
}

// source line 818
unsafe extern "C" fn fts_tprwreg_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut input_dev: *mut input_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut input_dev);
    let mut cmd_length: i64 = 0 as i64;
    let mut reg: u8 = 0 as u8;
    let mut val: u8 = 0 as u8;
    let mut reg__1: u8 = 0 as u8;
    let mut reg__2: u8 = 0 as u8;
    let mut val__3: u8 = 0 as u8;
    '__lbl_exit: {
        input_dev = (*(fts_data)).input_dev;
        cmd_length = (0 as i64);
        mutex_lock((((&raw mut (*(input_dev)).mutex)) as *mut mutex));
        cmd_length = ((((count).wrapping_sub((((1 as i32)) as u64)))) as i64);
        if !((rw_op).opbuf).is_null() {
            kfree((((rw_op).opbuf) as *const core::ffi::c_void));
            (rw_op).opbuf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        }
        if (((((2 as i32)) as i64)) == (cmd_length)) {
            (rw_op).r#type = (0 as i32);
            (rw_op).len = (1 as i32);
            (rw_op).reg = shex_to_int(buf, (2 as i32));
        } else {
            if (((((4 as i32)) as i64)) == (cmd_length)) {
                (rw_op).r#type = (1 as i32);
                (rw_op).len = (1 as i32);
                (rw_op).reg = shex_to_int(buf, (2 as i32));
                (rw_op).val = shex_to_int((buf).wrapping_offset(((2 as i32)) as isize), (2 as i32));
            } else {
                if ((cmd_length) < ((((5 as i32)) as i64))) {
                    {
                        { {
}
_printk(((b"\x013[FTS_TS/E]%s:Invalid cmd buffer\n\0".as_ptr()) as *const u8), ((b"fts_tprwreg_store\0".as_ptr()) as *const u8)) };
                    }
                    mutex_unlock((((&raw mut (*(input_dev)).mutex)) as *mut mutex));
                    return ((((22 as i32)).wrapping_neg()) as i64);
                } else {
                    (rw_op).len = fts_parse_buf(buf, ((cmd_length) as u64));
                }
            }
        }
        if (((rw_op).len) < ((0 as i32))) {
            {
                { {
}
_printk(((b"\x013[FTS_TS/E]%s:cmd buffer error!\n\0".as_ptr()) as *const u8), ((b"fts_tprwreg_store\0".as_ptr()) as *const u8)) };
            }
            break '__lbl_exit;
        }
        if (((0 as i32)) == ((rw_op).r#type)) {
            if (((rw_op).len) == ((1 as i32))) {
                reg = (((((rw_op).reg) & ((255 as i32)))) as u8);
                (rw_op).res = fts_read_reg(reg, (((&raw mut (val))) as *mut u8));
                (rw_op).val = ((val) as i32);
            } else {
                reg__1 = (((((rw_op).reg) & ((255 as i32)))) as u8);
                (rw_op).res = fts_read((((&raw mut (reg__1))) as *mut u8), (((1 as i32)) as u32), (rw_op).opbuf, (((rw_op).len) as u32));
            }
            if (((rw_op).res) < ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x013[FTS_TS/E]%s:Could not read 0x%02x\n\0".as_ptr()) as *const u8), ((b"fts_tprwreg_store\0".as_ptr()) as *const u8), (rw_op).reg) };
                }
            } else {
                {
                    { {
}
_printk(((b"\x016[FTS_TS/I]%s:read 0x%02x, %d bytes successful\n\0".as_ptr()) as *const u8), ((b"fts_tprwreg_store\0".as_ptr()) as *const u8), (rw_op).reg, (rw_op).len) };
                }
                (rw_op).res = (0 as i32);
            }
        } else {
            if (((rw_op).len) == ((1 as i32))) {
                reg__2 = (((((rw_op).reg) & ((255 as i32)))) as u8);
                val__3 = (((((rw_op).val) & ((255 as i32)))) as u8);
                (rw_op).res = fts_write_reg(reg__2, val__3);
            } else {
                (rw_op).res = fts_write((rw_op).opbuf, (((rw_op).len) as u32));
            }
            if (((rw_op).res) < ((0 as i32))) {
                {
                    { {
}
_printk(((b"\x013[FTS_TS/E]%s:Could not write 0x%02x\n\0".as_ptr()) as *const u8), ((b"fts_tprwreg_store\0".as_ptr()) as *const u8), (rw_op).reg) };
                }
            } else {
                {
                    { {
}
_printk(((b"\x016[FTS_TS/I]%s:Write 0x%02x, %d bytes successful\n\0".as_ptr()) as *const u8), ((b"fts_tprwreg_store\0".as_ptr()) as *const u8), (rw_op).val, (rw_op).len) };
                }
                (rw_op).res = (0 as i32);
            }
        }
    } // label: exit
    mutex_unlock((((&raw mut (*(input_dev)).mutex)) as *mut mutex));
    return ((count) as i64);
    0 as i64
}

// source line 908
unsafe extern "C" fn fts_driverinfo_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut count: i32 = (0 as i32);
    let mut ts_data: *mut fts_ts_data = fts_data;
    let mut pdata: *mut fts_ts_platform_data = (*(ts_data)).pdata;
    let mut input_dev: *mut input_dev = (*(ts_data)).input_dev;
    mutex_lock((((&raw mut (*(input_dev)).mutex)) as *mut mutex));
    { let __old = count; let __nv = __old.wrapping_add(scnprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"Driver Ver:%s\n\0".as_ptr()) as *const u8), ((b"Focaltech V3.2 20200422\0".as_ptr()) as *mut u8))); count = __nv; __nv };
    { let __old = count; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"Resolution:(%d,%d)~(%d,%d)\n\0".as_ptr()) as *const u8), (*(pdata)).x_min, (*(pdata)).y_min, (*(pdata)).x_max, (*(pdata)).y_max)); count = __nv; __nv };
    { let __old = count; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"Max Touchs:%d\n\0".as_ptr()) as *const u8), (*(pdata)).max_touch_number)); count = __nv; __nv };
    { let __old = count; let __nv = __old.wrapping_add(scnprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"reset gpio:%d,int gpio:%d,irq:%d\n\0".as_ptr()) as *const u8), (*(pdata)).reset_gpio, (*(pdata)).irq_gpio, (*(ts_data)).irq)); count = __nv; __nv };
    { let __old = count; let __nv = __old.wrapping_add(scnprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"IC ID:0x%02x%02x\n\0".as_ptr()) as *const u8), (((((*(ts_data)).ic_info).ids).chip_idh) as i32), (((((*(ts_data)).ic_info).ids).chip_idl) as i32))); count = __nv; __nv };
    if (((*(ts_data)).bus_type) == ((1 as i32))) {
        { let __old = count; let __nv = __old.wrapping_add(scnprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"BUS:%s,addr:0x%x\n\0".as_ptr()) as *const u8), ((b"I2C\0".as_ptr()) as *mut u8), (((*((*(ts_data)).client)).addr) as i32))); count = __nv; __nv };
    } else {
        { let __old = count; let __nv = __old.wrapping_add(scnprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"BUS:%s,mode:%d,max_freq:%d\n\0".as_ptr()) as *const u8), ((b"SPI\0".as_ptr()) as *mut u8), (*((*(ts_data)).spi)).mode, (*((*(ts_data)).spi)).max_speed_hz)); count = __nv; __nv };
    }
    mutex_unlock((((&raw mut (*(input_dev)).mutex)) as *mut mutex));
    return ((count) as i64);
}

// source line 942
unsafe extern "C" fn fts_driverinfo_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    return ((((1 as i32)).wrapping_neg()) as i64);
}

// source line 949
unsafe extern "C" fn fts_dumpreg_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut count: i32 = (0 as i32);
    let mut val: u8 = (0 as u8);
    let mut input_dev: *mut input_dev = (*(fts_data)).input_dev;
    mutex_lock((((&raw mut (*(input_dev)).mutex)) as *mut mutex));
    fts_read_reg((((165 as i32)) as u8), (((&raw mut (val))) as *mut u8));
    { let __old = count; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"Power Mode:0x%02x\n\0".as_ptr()) as *const u8), ((val) as i32))); count = __nv; __nv };
    fts_read_reg((((166 as i32)) as u8), (((&raw mut (val))) as *mut u8));
    { let __old = count; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"FW Ver:0x%02x\n\0".as_ptr()) as *const u8), ((val) as i32))); count = __nv; __nv };
    fts_read_reg((((228 as i32)) as u8), (((&raw mut (val))) as *mut u8));
    { let __old = count; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"LCD Initcode Ver:0x%02x\n\0".as_ptr()) as *const u8), ((val) as i32))); count = __nv; __nv };
    fts_read_reg((((181 as i32)) as u8), (((&raw mut (val))) as *mut u8));
    { let __old = count; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"Param Ver:0x%02x\n\0".as_ptr()) as *const u8), ((val) as i32))); count = __nv; __nv };
    fts_read_reg((((182 as i32)) as u8), (((&raw mut (val))) as *mut u8));
    { let __old = count; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"Param status:0x%02x\n\0".as_ptr()) as *const u8), ((val) as i32))); count = __nv; __nv };
    fts_read_reg((((168 as i32)) as u8), (((&raw mut (val))) as *mut u8));
    { let __old = count; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"Vendor ID:0x%02x\n\0".as_ptr()) as *const u8), ((val) as i32))); count = __nv; __nv };
    fts_read_reg((((171 as i32)) as u8), (((&raw mut (val))) as *mut u8));
    { let __old = count; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"LCD Busy Number:0x%02x\n\0".as_ptr()) as *const u8), ((val) as i32))); count = __nv; __nv };
    fts_read_reg((((208 as i32)) as u8), (((&raw mut (val))) as *mut u8));
    { let __old = count; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"Gesture Mode:0x%02x\n\0".as_ptr()) as *const u8), ((val) as i32))); count = __nv; __nv };
    fts_read_reg((((139 as i32)) as u8), (((&raw mut (val))) as *mut u8));
    { let __old = count; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"charge stat:0x%02x\n\0".as_ptr()) as *const u8), ((val) as i32))); count = __nv; __nv };
    fts_read_reg((((143 as i32)) as u8), (((&raw mut (val))) as *mut u8));
    { let __old = count; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"INT count:0x%02x\n\0".as_ptr()) as *const u8), ((val) as i32))); count = __nv; __nv };
    fts_read_reg((((145 as i32)) as u8), (((&raw mut (val))) as *mut u8));
    { let __old = count; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"ESD count:0x%02x\n\0".as_ptr()) as *const u8), ((val) as i32))); count = __nv; __nv };
    mutex_unlock((((&raw mut (*(input_dev)).mutex)) as *mut mutex));
    return ((count) as i64);
}

// source line 1001
unsafe extern "C" fn fts_dumpreg_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    return ((((1 as i32)).wrapping_neg()) as i64);
}

// source line 1009
unsafe extern "C" fn fts_tpbuf_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut count: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    let mut input_dev: *mut input_dev = (*(fts_data)).input_dev;
    mutex_lock((((&raw mut (*(input_dev)).mutex)) as *mut mutex));
    { let __old = count; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"touch point buffer:\n\0".as_ptr()) as *const u8))); count = __nv; __nv };
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((*(fts_data)).pnt_buf_size))) { break '__kf_loop_1; }
            { let __old = count; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"%02x \0".as_ptr()) as *const u8), (((*((*(fts_data)).point_buf).wrapping_offset((i) as isize))) as i32))); count = __nv; __nv };
        }
    }
    { let __old = count; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"\n\0".as_ptr()) as *const u8))); count = __nv; __nv };
    mutex_unlock((((&raw mut (*(input_dev)).mutex)) as *mut mutex));
    return ((count) as i64);
}

// source line 1028
unsafe extern "C" fn fts_tpbuf_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    return ((((1 as i32)).wrapping_neg()) as i64);
}

// source line 1036
unsafe extern "C" fn fts_log_level_show(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *mut u8) -> i64 {
    let mut count: i32 = (0 as i32);
    let mut input_dev: *mut input_dev = (*(fts_data)).input_dev;
    mutex_lock((((&raw mut (*(input_dev)).mutex)) as *mut mutex));
    { let __old = count; let __nv = __old.wrapping_add(snprintf((buf).wrapping_offset((count) as isize), (4096 as u64), ((b"log level:%d\n\0".as_ptr()) as *const u8), (*(fts_data)).log_level)); count = __nv; __nv };
    mutex_unlock((((&raw mut (*(input_dev)).mutex)) as *mut mutex));
    return ((count) as i64);
}

// source line 1050
unsafe extern "C" fn fts_log_level_store(mut dev: *mut device, mut attr: *mut device_attribute, mut buf: *const u8, mut count: u64) -> i64 {
    let mut value: i32 = (0 as i32);
    let mut input_dev: *mut input_dev = (*(fts_data)).input_dev;
    mutex_lock((((&raw mut (*(input_dev)).mutex)) as *mut mutex));
    sscanf(buf, ((b"%d\0".as_ptr()) as *const u8), (((&raw mut (value))) as *mut i32));
    (*(fts_data)).log_level = value;
    mutex_unlock((((&raw mut (*(input_dev)).mutex)) as *mut mutex));
    return ((count) as i64);
}

// source line 1209
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fts_create_sysfs(mut ts_data: *mut fts_ts_data) -> i32 {
    let mut ret: i32 = (0 as i32);
    ret = sysfs_create_group((((&raw mut (*((*(ts_data)).dev)).kobj)) as *mut kobject), (((((&raw mut (fts_attribute_group))) as *mut attribute_group)) as *const attribute_group));
    if (ret) != 0 {
        {
            { {
}
_printk(((b"\x013[FTS_TS/E]%s:[EX]: sysfs_create_group() failed!!\n\0".as_ptr()) as *const u8), ((b"fts_create_sysfs\0".as_ptr()) as *const u8)) };
        }
        sysfs_remove_group((((&raw mut (*((*(ts_data)).dev)).kobj)) as *mut kobject), (((((&raw mut (fts_attribute_group))) as *mut attribute_group)) as *const attribute_group));
        return ((12 as i32)).wrapping_neg();
    } else {
        {
            { {
}
_printk(((b"\x016[FTS_TS/I]%s:[EX]: sysfs_create_group() succeeded!!\n\0".as_ptr()) as *const u8), ((b"fts_create_sysfs\0".as_ptr()) as *const u8)) };
        }
    }
    return ret;
}

// source line 1225
#[unsafe(no_mangle)]
pub unsafe extern "C" fn fts_remove_sysfs(mut ts_data: *mut fts_ts_data) -> i32 {
    sysfs_remove_group((((&raw mut (*((*(ts_data)).dev)).kobj)) as *mut kobject), (((((&raw mut (fts_attribute_group))) as *mut attribute_group)) as *const attribute_group));
    return (0 as i32);
}

