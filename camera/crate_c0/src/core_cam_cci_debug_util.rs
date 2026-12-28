// ===========================================================================
// LAYER 1: Module Core Logic — cam_cci_debug_util
// Source: qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_cci/cam_cci_debug_util.c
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
    pub static cam_cci_debug_str_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(cam_cci_debug_str_open);
__init.read = Some(seq_read);
__init.llseek = Some(seq_lseek);
__init.release = Some(single_release);
__init } };
    pub static cam_cci_debug_val_readonly: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(cam_cci_debug_val_readonly_open);
__init.release = Some(simple_attr_release);
__init.read = Some(debugfs_attr_read);
__init.write = Some(debugfs_attr_write);
__init } };
    pub static cam_cci_debug_val: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(cam_cci_debug_val_open);
__init.release = Some(simple_attr_release);
__init.read = Some(debugfs_attr_read);
__init.write = Some(debugfs_attr_write);
__init } };
    pub static cam_cci_debug_addr_type: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(cam_cci_debug_addr_type_open);
__init.release = Some(simple_attr_release);
__init.read = Some(debugfs_attr_read);
__init.write = Some(debugfs_attr_write);
__init } };
    pub static cam_cci_debug_data_type: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(cam_cci_debug_data_type_open);
__init.release = Some(simple_attr_release);
__init.read = Some(debugfs_attr_read);
__init.write = Some(debugfs_attr_write);
__init } };
    pub static cam_cci_debug_range: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.read = Some(cam_cci_debug_range_read);
__init.write = Some(cam_cci_debug_range_write);
__init.llseek = Some(default_llseek);
__init } };
    pub static cam_cci_debug_monitor: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.read = Some(cam_cci_debug_monitor_read);
__init.llseek = Some(default_llseek);
__init } };
    pub static cam_cci_debug_regs: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.read = Some(cam_cci_debug_regs_read);
__init.write = Some(cam_cci_debug_regs_write);
__init.llseek = Some(default_llseek);
__init } };
}
use __globals::cam_cci_debug_str_fops;
use __globals::cam_cci_debug_val_readonly;
use __globals::cam_cci_debug_val;
use __globals::cam_cci_debug_addr_type;
use __globals::cam_cci_debug_data_type;
use __globals::cam_cci_debug_range;
use __globals::cam_cci_debug_monitor;
use __globals::cam_cci_debug_regs;

// source line 8
unsafe extern "C" fn cam_cci_debug_str_show(mut s: *mut seq_file, mut ignored: *mut core::ffi::c_void) -> i32 {
    let mut str: *mut u8 = (((*(s)).private) as *mut u8);
    if (!(!(str).is_null())) {
        seq_printf(s, ((b"Not Assigned\n\0".as_ptr()) as *const u8));
    } else {
        seq_printf(s, ((b"%s\n\0".as_ptr()) as *const u8), str);
    }
    return (0 as i32);
}

// source line 26
unsafe extern "C" fn cam_cci_debug_str_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    return single_open(file, Some(cam_cci_debug_str_show), (*(inode)).i_private);
}

// source line 22
unsafe extern "C" fn cam_cci_debug_get_val(mut data: *mut core::ffi::c_void, mut val: *mut u64) -> i32 {
    if (!(!(data).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(val)) = (((*(((data) as *mut u32)))) as u64);
    return (0 as i32);
}

// source line 30
unsafe extern "C" fn cam_cci_debug_val_readonly_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    __simple_attr_check_format(((b"%llu\n\0".as_ptr()) as *const u8), (0 as u64));
    return simple_attr_open(inode, file, Some(cam_cci_debug_get_val), (Option::<unsafe extern "C" fn(*mut core::ffi::c_void, u64) -> i32>::None), ((b"%llu\n\0".as_ptr()) as *const u8));
}

// source line 35
unsafe extern "C" fn cam_cci_debug_set_val(mut data: *mut core::ffi::c_void, mut val: u64) -> i32 {
    if (!(!(data).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    (*(((data) as *mut u32))) = ((val) as u32);
    return (0 as i32);
}

// source line 32
unsafe extern "C" fn cam_cci_debug_val_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    __simple_attr_check_format(((b"%llu\n\0".as_ptr()) as *const u8), (0 as u64));
    return simple_attr_open(inode, file, Some(cam_cci_debug_get_val), Some(cam_cci_debug_set_val), ((b"%llu\n\0".as_ptr()) as *const u8));
}

// source line 48
unsafe extern "C" fn cam_cci_debug_set_addr_type(mut data: *mut core::ffi::c_void, mut val: u64) -> i32 {
    let mut cci_dbg: *mut cam_cci_debug = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cci_debug);
    if (!(!(data).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    cci_dbg = { {
}
(((((data) as *mut u8).wrapping_offset((((72 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_cci_debug) };
    if ((val) == ((((1 as i32)) as u64))) {
        (*(((data) as *mut u32))) = ((val) as u32);
        if (((*(cci_dbg)).min_reg_addr) > ((((255 as i32)) as u32))) {
            (*(cci_dbg)).min_reg_addr = (((255 as i32)) as u32);
        }
        if (((*(cci_dbg)).max_reg_addr) > ((((255 as i32)) as u32))) {
            (*(cci_dbg)).max_reg_addr = (((255 as i32)) as u32);
        }
    } else {
        if ((val) == ((((2 as i32)) as u64))) {
            (*(((data) as *mut u32))) = ((val) as u32);
            if (((*(cci_dbg)).min_reg_addr) > ((((65535 as i32)) as u32))) {
                (*(cci_dbg)).min_reg_addr = (((65535 as i32)) as u32);
            }
            if (((*(cci_dbg)).max_reg_addr) > ((((65535 as i32)) as u32))) {
                (*(cci_dbg)).max_reg_addr = (((65535 as i32)) as u32);
            }
        } else {
            if ((((val) == ((((3 as i32)) as u64)))) || (((val) == ((((4 as i32)) as u64))))) {
                { cam_print_log((3 as i32), (62 as i32), (1 as i32), ((b"cam_cci_debug_set_addr_type\0".as_ptr()) as *const u8), (75 as i32), ((b"Unsupported register addr type\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            } else {
                { cam_print_log((3 as i32), (62 as i32), (1 as i32), ((b"cam_cci_debug_set_addr_type\0".as_ptr()) as *const u8), (78 as i32), ((b"Invalid register addr type\0".as_ptr()) as *const u8));
 };
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    return (0 as i32);
}

// source line 37
unsafe extern "C" fn cam_cci_debug_addr_type_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    __simple_attr_check_format(((b"%llu\n\0".as_ptr()) as *const u8), (0 as u64));
    return simple_attr_open(inode, file, Some(cam_cci_debug_get_val), Some(cam_cci_debug_set_addr_type), ((b"%llu\n\0".as_ptr()) as *const u8));
}

// source line 88
unsafe extern "C" fn cam_cci_debug_set_data_type(mut data: *mut core::ffi::c_void, mut val: u64) -> i32 {
    let mut cci_dbg: *mut cam_cci_debug = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cci_debug);
    if (!(!(data).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    cci_dbg = { {
}
(((((data) as *mut u8).wrapping_offset((((76 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_cci_debug) };
    if (!(!(cci_dbg).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((val) == ((((1 as i32)) as u64))) {
        (*(((data) as *mut u32))) = ((val) as u32);
    } else {
        if ((((((val) == ((((2 as i32)) as u64)))) || (((val) == ((((3 as i32)) as u64)))))) || (((val) == ((((4 as i32)) as u64))))) {
            { cam_print_log((3 as i32), (62 as i32), (1 as i32), ((b"cam_cci_debug_set_data_type\0".as_ptr()) as *const u8), (106 as i32), ((b"Unsupported register addr type\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        } else {
            { cam_print_log((3 as i32), (62 as i32), (1 as i32), ((b"cam_cci_debug_set_data_type\0".as_ptr()) as *const u8), (109 as i32), ((b"Invalid register addr type\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
    }
    return (0 as i32);
}

// source line 42
unsafe extern "C" fn cam_cci_debug_data_type_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    __simple_attr_check_format(((b"%llu\n\0".as_ptr()) as *const u8), (0 as u64));
    return simple_attr_open(inode, file, Some(cam_cci_debug_get_val), Some(cam_cci_debug_set_data_type), ((b"%llu\n\0".as_ptr()) as *const u8));
}

// source line 119
unsafe extern "C" fn cam_cci_debug_range_read(mut file: *mut file, mut user_buf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut rc: i64 = 0 as i64;
    let mut cci_dbg: *mut cam_cci_debug = (((*(file)).private_data) as *mut cam_cci_debug);
    if (!(!(cci_dbg).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(count, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(count, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
    if (!(!(buf).is_null())) {
        return ((((12 as i32)).wrapping_neg()) as i64);
    }
    rc = ((snprintf(buf, count, ((b"0x%.*x - 0x%.*x\n\0".as_ptr()) as *const u8), (((*(cci_dbg)).reg_addr_type).wrapping_mul((((2 as i32)) as u32))), (*(cci_dbg)).min_reg_addr, (((*(cci_dbg)).reg_addr_type).wrapping_mul((((2 as i32)) as u32))), (*(cci_dbg)).max_reg_addr)) as i64);
    rc = simple_read_from_buffer(((user_buf) as *mut core::ffi::c_void), count, ppos, ((buf) as *const core::ffi::c_void), ((rc) as u64));
    kfree(((buf) as *const core::ffi::c_void));
    return rc;
}

// source line 145
unsafe extern "C" fn __check_data_range(mut data: *mut u64, mut r#type: u32) {
    if ((((r#type) == ((((2 as i32)) as u32)))) && ((((*(data))) > ((((65535 as i32)) as u64))))) {
        { cam_print_log((3 as i32), (62 as i32), (2 as i32), ((b"__check_data_range\0".as_ptr()) as *const u8), (152 as i32), ((b"Start address exceeds upper limit then modified to: %d\0".as_ptr()) as *const u8), (255 as i32));
 };
        (*(data)) = (((65535 as i32)) as u64);
    } else {
        if ((((r#type) == ((((1 as i32)) as u32)))) && ((((*(data))) > ((((255 as i32)) as u64))))) {
            { cam_print_log((3 as i32), (62 as i32), (2 as i32), ((b"__check_data_range\0".as_ptr()) as *const u8), (159 as i32), ((b"Start address exceeds upper limit then modified to: %d\0".as_ptr()) as *const u8), (255 as i32));
 };
            (*(data)) = (((255 as i32)) as u64);
        }
    }
}

// source line 164
unsafe extern "C" fn cam_cci_debug_range_write(mut file: *mut file, mut user_buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut buf: [u8; 128] = core::mem::zeroed::<[u8; 128]>();
    let mut start: *mut u8 = (((&raw mut (buf))) as *mut u8);
    let mut buf_size: u64 = 0 as u64;
    let mut reg_start: u64 = 0 as u64;
    let mut reg_end: u64 = 0 as u64;
    let mut cci_dbg: *mut cam_cci_debug = (((*(file)).private_data) as *mut cam_cci_debug);
    if (!(!(cci_dbg).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    buf_size = { let mut __UNIQUE_ID_x__740: u64 = count;
let mut __UNIQUE_ID_y__741: u64 = (127 as u64);
{
    {
    }
}
(if ((__UNIQUE_ID_x__740) < (__UNIQUE_ID_y__741)) { __UNIQUE_ID_x__740 } else { __UNIQUE_ID_y__741 }) };
    if (copy_from_user((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), ((user_buf) as *const core::ffi::c_void), buf_size)) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((buf_size) as isize)) = (0 as u8);
    '__kf_loop_1: while (((((*(start))) as i32)) == ((32 as i32))) {
        { let __old = start; let __nv = (__old).wrapping_offset(1); start = __nv; __old };
    }
    reg_start = simple_strtoul(((start) as *const u8), (((&raw mut (start))) as *mut *mut u8), (((16 as i32)) as u32));
    __check_data_range((((&raw mut (reg_start))) as *mut u64), (*(cci_dbg)).reg_addr_type);
    (*(cci_dbg)).min_reg_addr = ((reg_start) as u32);
    '__kf_loop_2: while (((((*(start))) as i32)) == ((32 as i32))) {
        { let __old = start; let __nv = (__old).wrapping_offset(1); start = __nv; __old };
    }
    if (kstrtoul(((start) as *const u8), (((16 as i32)) as u32), (((&raw mut (reg_end))) as *mut u64))) != 0 {
        { cam_print_log((3 as i32), (62 as i32), (3 as i32), ((b"cam_cci_debug_range_write\0".as_ptr()) as *const u8), (195 as i32), ((b"Set to single register read: %d\0".as_ptr()) as *const u8), reg_start);
 };
        (*(cci_dbg)).max_reg_addr = ((reg_start) as u32);
        return ((buf_size) as i64);
    }
    if ((reg_end) < (reg_start)) {
        { cam_print_log((3 as i32), (62 as i32), (2 as i32), ((b"cam_cci_debug_range_write\0".as_ptr()) as *const u8), (204 as i32), ((b"End address is lower than start address then modified to: %d\0".as_ptr()) as *const u8), reg_start);
 };
        reg_end = reg_start;
    }
    __check_data_range((((&raw mut (reg_end))) as *mut u64), (*(cci_dbg)).reg_addr_type);
    (*(cci_dbg)).max_reg_addr = ((reg_end) as u32);
    { if core::hint::unlikely((((((debug_mdl) & ((4611686018427387904 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (62 as i32), (4 as i32), ((b"cam_cci_debug_range_write\0".as_ptr()) as *const u8), (212 as i32), ((b"Register read range set to: %d - %d\0".as_ptr()) as *const u8), reg_start, reg_end);
 };
}
 };
    return ((buf_size) as i64);
}

// source line 224
unsafe extern "C" fn __cam_cci_debug_cci_read_seq(mut io_master_info: *mut camera_io_master, mut data: *mut u8, mut start: u32, mut end: u32, mut addr_type: u32, mut data_type: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    { if core::hint::unlikely((((((debug_mdl) & ((4611686018427387904 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (62 as i32), (4 as i32), ((b"__cam_cci_debug_cci_read_seq\0".as_ptr()) as *const u8), (232 as i32), ((b"Try cci sequential read in cci debugfs\0".as_ptr()) as *const u8));
 };
}
 };
    rc = camera_io_init(io_master_info);
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (62 as i32), (1 as i32), ((b"__cam_cci_debug_cci_read_seq\0".as_ptr()) as *const u8), (237 as i32), ((b"Init cci master%d failed\0".as_ptr()) as *const u8), (*((*(io_master_info)).cci_client)).cci_i2c_master);
 };
        return rc;
    }
    rc = camera_io_dev_read_seq(io_master_info, start, data, addr_type, data_type, ((((((end).wrapping_sub(start))).wrapping_add((((1 as i32)) as u32)))) as i32));
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (62 as i32), (1 as i32), ((b"__cam_cci_debug_cci_read_seq\0".as_ptr()) as *const u8), (245 as i32), ((b"Sequential read from cci master%d failed\0".as_ptr()) as *const u8), (*((*(io_master_info)).cci_client)).cci_i2c_master);
 };
        return rc;
    }
    camera_io_release(io_master_info);
    return rc;
}

// source line 254
unsafe extern "C" fn cam_cci_debug_monitor_read(mut file: *mut file, mut user_buf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut cci_dbg: *mut cam_cci_debug = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cci_debug);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut buf_pos: u64 = 0 as u64;
    let mut rc: i64 = 0 as i64;
    let mut data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut i: u32 = 0 as u32;
    let mut start: u32 = 0 as u32;
    let mut end: u32 = 0 as u32;
    let mut hrs: u64 = 0 as u64;
    let mut min: u64 = 0 as u64;
    let mut sec: u64 = 0 as u64;
    let mut ms: u64 = 0 as u64;
    let mut timestamp: timespec64 = core::mem::zeroed::<timespec64>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut tmp: u64 = 0 as u64;
    let mut __base: u32 = 0 as u32;
    let mut __rem: u32 = 0 as u32;
    let mut __base__3: u32 = 0 as u32;
    let mut __rem__4: u32 = 0 as u32;
    let mut __base__5: u32 = 0 as u32;
    let mut __rem__6: u32 = 0 as u32;
    '__lbl_exit: {
        cci_dbg = (((*(file)).private_data) as *mut cam_cci_debug);
        buf_pos = (0 as u64);
        rc = (0 as i64);
        if (((!(!(cci_dbg).is_null()))) || ((!(!((*(cci_dbg)).io_master_info).is_null())))) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        start = (*(cci_dbg)).min_reg_addr;
        end = (*(cci_dbg)).max_reg_addr;
        { if core::hint::unlikely((((((debug_mdl) & ((4611686018427387904 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (62 as i32), (4 as i32), ((b"cam_cci_debug_monitor_read\0".as_ptr()) as *const u8), (275 as i32), ((b"Monitor registers from 0x%x to 0x%x\0".as_ptr()) as *const u8), start, end);
 };
}
 };
        if ((((((end).wrapping_sub(start))).wrapping_add((((1 as i32)) as u32)))) > ((((10 as i32)) as u32))) {
            end = ((((start).wrapping_add((((10 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)));
            { cam_print_log((3 as i32), (62 as i32), (2 as i32), ((b"cam_cci_debug_monitor_read\0".as_ptr()) as *const u8), (282 as i32), ((b"Max monitor regs count is %d, reset regs to 0x%x - 0x%x\0".as_ptr()) as *const u8), (10 as i32), start, end);
 };
        }
        data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vzalloc_noprof(((((((end).wrapping_sub(start))).wrapping_add((((1 as i32)) as u32)))) as u64));
    {
    }
} else {
    _res = vzalloc_noprof(((((((end).wrapping_sub(start))).wrapping_add((((1 as i32)) as u32)))) as u64));
}
_res } }) as *mut u8);
        if (!(!(data).is_null())) {
            return ((((12 as i32)).wrapping_neg()) as i64);
        }
        rc = ((__cam_cci_debug_cci_read_seq((*(cci_dbg)).io_master_info, data, start, end, (*(cci_dbg)).reg_addr_type, (*(cci_dbg)).reg_data_type)) as i64);
        if (rc) != 0 {
            break '__lbl_exit;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((4611686018427387904 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (62 as i32), (4 as i32), ((b"cam_cci_debug_monitor_read\0".as_ptr()) as *const u8), (297 as i32), ((b"Sequential read from cci master%d done\0".as_ptr()) as *const u8), (*((*((*(cci_dbg)).io_master_info)).cci_client)).cci_i2c_master);
 };
}
 };
        buf = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof(count, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof(count, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut u8);
        if (!(!(buf).is_null())) {
            rc = ((((12 as i32)).wrapping_neg()) as i64);
            break '__lbl_exit;
        }
        ktime_get_real_ts64((((&raw mut (timestamp))) as *mut timespec64));
        { let mut tmp: u64 = (((timestamp).tv_sec) as u64);
ms = (({ let __a: i64 = (timestamp).tv_nsec; let __b: i64 = (((1000000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u64);
sec = (({ let mut __base: u32 = (((60 as i32)) as u32);
let mut __rem: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem }) as u64);
min = (({ let mut __base__3: u32 = (((60 as i32)) as u32);
let mut __rem__4: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base__3) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base__3) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem__4 }) as u64);
{ let __v: u64 = (({ let mut __base__5: u32 = (((24 as i32)) as u32);
let mut __rem__6: u32 = (({ let __a: u64 = tmp; let __b: u64 = ((__base__5) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) as u32);
tmp = { let __a: u64 = tmp; let __b: u64 = ((__base__5) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
__rem__6 }) as u64); hrs = __v; __v } };
        hrs = ((hrs).wrapping_add((((8 as i32)) as u64)));
        snprintf((buf).wrapping_offset((buf_pos) as isize), ((count).wrapping_sub(buf_pos)), ((b"--- %.*llu:%.*llu:%.*llu.%.*llu\n\0".as_ptr()) as *const u8), (2 as i32), hrs, (2 as i32), min, (2 as i32), sec, (2 as i32), ms);
        { let __old = buf_pos; let __nv = __old.wrapping_add((((17 as i32)) as u64)); buf_pos = __nv; __nv };
        {
            i = start;
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) <= (end))) { break '__kf_loop_1; }
                if ((((((((((buf_pos).wrapping_add((((((*(cci_dbg)).reg_addr_type).wrapping_mul((((2 as i32)) as u32)))) as u64)))).wrapping_add((((4 as i32)) as u64)))).wrapping_add((((((*(cci_dbg)).reg_data_type).wrapping_mul((((2 as i32)) as u32)))) as u64)))).wrapping_add((((1 as i32)) as u64)))) > (count)) {
                    break '__kf_loop_1;
                }
                snprintf((buf).wrapping_offset((buf_pos) as isize), ((count).wrapping_sub(buf_pos)), ((b"0x%.*x: \0".as_ptr()) as *const u8), (((*(cci_dbg)).reg_addr_type).wrapping_mul((((2 as i32)) as u32))), i);
                { let __old = buf_pos; let __nv = __old.wrapping_add((((((((*(cci_dbg)).reg_addr_type).wrapping_mul((((2 as i32)) as u32)))).wrapping_add((((4 as i32)) as u32)))) as u64)); buf_pos = __nv; __nv };
                snprintf((buf).wrapping_offset((buf_pos) as isize), ((count).wrapping_sub(buf_pos)), ((b"%.*x\0".as_ptr()) as *const u8), (((*(cci_dbg)).reg_data_type).wrapping_mul((((2 as i32)) as u32))), (((*(data).wrapping_offset((((i).wrapping_sub((*(cci_dbg)).min_reg_addr))) as isize))) as i32));
                { let __old = buf_pos; let __nv = __old.wrapping_add((((((*(cci_dbg)).reg_data_type).wrapping_mul((((2 as i32)) as u32)))) as u64)); buf_pos = __nv; __nv };
                (*(buf).wrapping_offset(({ let __old = buf_pos; let __nv = (__old).wrapping_add(1); buf_pos = __nv; __old }) as isize)) = (((10 as i32)) as u8);
                { if core::hint::unlikely((((((debug_mdl) & ((4611686018427387904 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (62 as i32), (4 as i32), ((b"cam_cci_debug_monitor_read\0".as_ptr()) as *const u8), (334 as i32), ((b"CCI debug read register 0x%x data 0x%x\0".as_ptr()) as *const u8), i, (((*(data).wrapping_offset((((i).wrapping_sub((*(cci_dbg)).min_reg_addr))) as isize))) as i32));
 };
}
 };
            }
        }
        if (copy_to_user(((user_buf) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), buf_pos)) != 0 {
            kfree(((buf) as *const core::ffi::c_void));
            vfree((((*(cci_dbg)).read_data) as *const core::ffi::c_void));
            return ((((14 as i32)).wrapping_neg()) as i64);
        }
        rc = ((buf_pos) as i64);
        (*(ppos)) = (0 as i64);
        usleep_range((((((*(cci_dbg)).interval_ms).wrapping_mul((((1000 as i32)) as u32)))) as u64), (((((((*(cci_dbg)).interval_ms).wrapping_mul((((1000 as i32)) as u32)))).wrapping_add((((10 as i32)) as u32)))) as u64));
        kfree(((buf) as *const core::ffi::c_void));
    } // label: exit
    vfree(((data) as *const core::ffi::c_void));
    return rc;
    0 as i64
}

// source line 361
unsafe extern "C" fn cam_cci_debug_regs_read(mut file: *mut file, mut user_buf: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut cci_dbg: *mut cam_cci_debug = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cci_debug);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut buf_pos: u64 = 0 as u64;
    let mut rc: i64 = 0 as i64;
    let mut data: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut i: u32 = 0 as u32;
    let mut start: u32 = 0 as u32;
    let mut end: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut current_pos: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit: {
        cci_dbg = (((*(file)).private_data) as *mut cam_cci_debug);
        buf_pos = (0 as u64);
        rc = (0 as i64);
        if (((!(!(cci_dbg).is_null()))) || ((!(!((*(cci_dbg)).io_master_info).is_null())))) {
            return ((((22 as i32)).wrapping_neg()) as i64);
        }
        start = (*(cci_dbg)).min_reg_addr;
        end = (((&raw mut (*(cci_dbg)).max_reg_addr)) as *mut u32);
        current_pos = (((&raw mut (*(cci_dbg)).current_pos)) as *mut u32);
        { if core::hint::unlikely((((((debug_mdl) & ((4611686018427387904 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (62 as i32), (4 as i32), ((b"cam_cci_debug_regs_read\0".as_ptr()) as *const u8), (385 as i32), ((b"Read registers from 0x%x to 0x%x, current output position start from %d\0".as_ptr()) as *const u8), start, (*(end)), (*(current_pos)));
 };
}
 };
        if (((((((*(end))).wrapping_sub(start))).wrapping_add((((1 as i32)) as u32)))) > ((((20480 as i32)) as u32))) {
            (*(end)) = ((((start).wrapping_add((((20480 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32)));
            { cam_print_log((3 as i32), (62 as i32), (2 as i32), ((b"cam_cci_debug_regs_read\0".as_ptr()) as *const u8), (392 as i32), ((b"Registers count exceeds the maximum limit, reset register end to 0x%x\0".as_ptr()) as *const u8), (*(end)));
 };
        }
        if (!(((*(ppos))) != 0)) {
            (*(cci_dbg)).read_data = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vzalloc_noprof((((((((*(end))).wrapping_sub(start))).wrapping_add((((1 as i32)) as u32)))) as u64));
    {
    }
} else {
    _res = vzalloc_noprof((((((((*(end))).wrapping_sub(start))).wrapping_add((((1 as i32)) as u32)))) as u64));
}
_res } }) as *mut u8);
            if (!(!((*(cci_dbg)).read_data).is_null())) {
                return ((((12 as i32)).wrapping_neg()) as i64);
            }
            data = (*(cci_dbg)).read_data;
            rc = ((__cam_cci_debug_cci_read_seq((*(cci_dbg)).io_master_info, data, start, (*(end)), (*(cci_dbg)).reg_addr_type, (*(cci_dbg)).reg_data_type)) as i64);
            if (rc) != 0 {
                break '__lbl_exit;
            }
            { if core::hint::unlikely((((((debug_mdl) & ((4611686018427387904 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (62 as i32), (4 as i32), ((b"cam_cci_debug_regs_read\0".as_ptr()) as *const u8), (411 as i32), ((b"Sequential read from cci master%d done\0".as_ptr()) as *const u8), (*((*((*(cci_dbg)).io_master_info)).cci_client)).cci_i2c_master);
 };
}
 };
        } else {
            start = (*(current_pos));
            if ((start) > ((*(end)))) {
                (*(current_pos)) = (*(cci_dbg)).min_reg_addr;
                rc = (0 as i64);
                break '__lbl_exit;
            }
            data = (*(cci_dbg)).read_data;
        }
        buf = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof(count, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof(count, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut u8);
        if (!(!(buf).is_null())) {
            rc = ((((12 as i32)).wrapping_neg()) as i64);
            break '__lbl_exit;
        }
        {
            i = start;
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) <= ((*(end))))) { break '__kf_loop_1; }
                if ((((((((((buf_pos).wrapping_add((((((*(cci_dbg)).reg_addr_type).wrapping_mul((((2 as i32)) as u32)))) as u64)))).wrapping_add((((4 as i32)) as u64)))).wrapping_add((((((*(cci_dbg)).reg_data_type).wrapping_mul((((2 as i32)) as u32)))) as u64)))).wrapping_add((((1 as i32)) as u64)))) > (count)) {
                    break '__kf_loop_1;
                }
                snprintf((buf).wrapping_offset((buf_pos) as isize), ((count).wrapping_sub(buf_pos)), ((b"0x%.*x: \0".as_ptr()) as *const u8), (((*(cci_dbg)).reg_addr_type).wrapping_mul((((2 as i32)) as u32))), i);
                { let __old = buf_pos; let __nv = __old.wrapping_add((((((((*(cci_dbg)).reg_addr_type).wrapping_mul((((2 as i32)) as u32)))).wrapping_add((((4 as i32)) as u32)))) as u64)); buf_pos = __nv; __nv };
                snprintf((buf).wrapping_offset((buf_pos) as isize), ((count).wrapping_sub(buf_pos)), ((b"%.*x\0".as_ptr()) as *const u8), (((*(cci_dbg)).reg_data_type).wrapping_mul((((2 as i32)) as u32))), (((*(data).wrapping_offset((((i).wrapping_sub((*(cci_dbg)).min_reg_addr))) as isize))) as i32));
                { let __old = buf_pos; let __nv = __old.wrapping_add((((((*(cci_dbg)).reg_data_type).wrapping_mul((((2 as i32)) as u32)))) as u64)); buf_pos = __nv; __nv };
                (*(buf).wrapping_offset(({ let __old = buf_pos; let __nv = (__old).wrapping_add(1); buf_pos = __nv; __old }) as isize)) = (((10 as i32)) as u8);
                { if core::hint::unlikely((((((debug_mdl) & ((4611686018427387904 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (62 as i32), (4 as i32), ((b"cam_cci_debug_regs_read\0".as_ptr()) as *const u8), (448 as i32), ((b"CCI debug read register 0x%x data 0x%x\0".as_ptr()) as *const u8), i, (((*(data).wrapping_offset((((i).wrapping_sub((*(cci_dbg)).min_reg_addr))) as isize))) as i32));
 };
}
 };
            }
        }
        rc = ((buf_pos) as i64);
        (*(current_pos)) = i;
        if (copy_to_user(((user_buf) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), buf_pos)) != 0 {
            kfree(((buf) as *const core::ffi::c_void));
            vfree((((*(cci_dbg)).read_data) as *const core::ffi::c_void));
            return ((((14 as i32)).wrapping_neg()) as i64);
        }
        { let __lp = (ppos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((buf_pos) as i64)); *__lp = __nv; __nv };
        kfree(((buf) as *const core::ffi::c_void));
        return rc;
    } // label: exit
    vfree((((*(cci_dbg)).read_data) as *const core::ffi::c_void));
    return rc;
    0 as i64
}

// source line 469
unsafe extern "C" fn __cam_cci_debug_cci_write(mut io_master_info: *mut camera_io_master, mut reg: u32, mut val: u32, mut addr_type: u32, mut data_type: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut write_setting: *mut cam_sensor_i2c_reg_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_i2c_reg_setting);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_exit: {
        '__lbl_out: {
            rc = (0 as i32);
            { if core::hint::unlikely((((((debug_mdl) & ((4611686018427387904 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (62 as i32), (4 as i32), ((b"__cam_cci_debug_cci_write\0".as_ptr()) as *const u8), (477 as i32), ((b"Try cci write in cci debugfs\0".as_ptr()) as *const u8));
 };
}
 };
            write_setting = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((40u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut cam_sensor_i2c_reg_setting);
            if (!(!(write_setting).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            (*(write_setting)).reg_setting = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = vzalloc_noprof((16u64));
    {
    }
} else {
    _res__1 = vzalloc_noprof((16u64));
}
_res__1 } }) as *mut cam_sensor_i2c_reg_array);
            if (!(!((*(write_setting)).reg_setting).is_null())) {
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_exit;
            }
            rc = camera_io_init(io_master_info);
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (62 as i32), (1 as i32), ((b"__cam_cci_debug_cci_write\0".as_ptr()) as *const u8), (494 as i32), ((b"Init cci master%d failed\0".as_ptr()) as *const u8), (*((*(io_master_info)).cci_client)).cci_i2c_master);
 };
                break '__lbl_out;
            }
            (*(write_setting)).size = (((1 as i32)) as u32);
            (*(write_setting)).addr_type = addr_type;
            (*(write_setting)).data_type = data_type;
            ((*((*(write_setting)).reg_setting).wrapping_offset(((0 as i32)) as isize))).reg_addr = reg;
            ((*((*(write_setting)).reg_setting).wrapping_offset(((0 as i32)) as isize))).reg_data = val;
            ((*((*(write_setting)).reg_setting).wrapping_offset(((0 as i32)) as isize))).data_mask = (0 as u32);
            rc = camera_io_dev_write(io_master_info, write_setting);
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (62 as i32), (1 as i32), ((b"__cam_cci_debug_cci_write\0".as_ptr()) as *const u8), (507 as i32), ((b"CCI write to master%d client failed\0".as_ptr()) as *const u8), (*((*(io_master_info)).cci_client)).cci_i2c_master);
 };
            }
            camera_io_release(io_master_info);
        } // label: out
        vfree((((*(write_setting)).reg_setting) as *const core::ffi::c_void));
    } // label: exit
    kfree(((write_setting) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 519
unsafe extern "C" fn cam_cci_debug_regs_write(mut file: *mut file, mut user_buf: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut rc: i32 = 0 as i32;
    let mut buf: [u8; 128] = core::mem::zeroed::<[u8; 128]>();
    let mut start: *mut u8 = (((&raw mut (buf))) as *mut u8);
    let mut buf_size: u64 = 0 as u64;
    let mut reg: u64 = 0 as u64;
    let mut val: u64 = 0 as u64;
    let mut cci_dbg: *mut cam_cci_debug = (((*(file)).private_data) as *mut cam_cci_debug);
    if (((!(!(cci_dbg).is_null()))) || ((!(!((*(cci_dbg)).io_master_info).is_null())))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    buf_size = { let mut __UNIQUE_ID_x__743: u64 = count;
let mut __UNIQUE_ID_y__744: u64 = (127 as u64);
{
    {
    }
}
(if ((__UNIQUE_ID_x__743) < (__UNIQUE_ID_y__744)) { __UNIQUE_ID_x__743 } else { __UNIQUE_ID_y__744 }) };
    if (copy_from_user((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), ((user_buf) as *const core::ffi::c_void), buf_size)) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((buf_size) as isize)) = (0 as u8);
    '__kf_loop_1: while (((((*(start))) as i32)) == ((32 as i32))) {
        { let __old = start; let __nv = (__old).wrapping_offset(1); start = __nv; __old };
    }
    reg = simple_strtoul(((start) as *const u8), (((&raw mut (start))) as *mut *mut u8), (((16 as i32)) as u32));
    if (((((((*(cci_dbg)).reg_addr_type) == ((((2 as i32)) as u32)))) && (((reg) > ((((65535 as i32)) as u64)))))) || (((((reg) > ((((255 as i32)) as u64)))) && ((((*(cci_dbg)).reg_addr_type) == ((((1 as i32)) as u32))))))) {
        { cam_print_log((3 as i32), (62 as i32), (1 as i32), ((b"cam_cci_debug_regs_write\0".as_ptr()) as *const u8), (547 as i32), ((b"Assigned address exceeds upper limit\0".as_ptr()) as *const u8));
 };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    '__kf_loop_2: while (((((*(start))) as i32)) == ((32 as i32))) {
        { let __old = start; let __nv = (__old).wrapping_offset(1); start = __nv; __old };
    }
    if (kstrtoul(((start) as *const u8), (((16 as i32)) as u32), (((&raw mut (val))) as *mut u64))) != 0 {
        { cam_print_log((3 as i32), (62 as i32), (1 as i32), ((b"cam_cci_debug_regs_write\0".as_ptr()) as *const u8), (554 as i32), ((b"Data to write is invalid\0".as_ptr()) as *const u8));
 };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (((((((*(cci_dbg)).reg_data_type) == ((((2 as i32)) as u32)))) && (((val) > ((((65535 as i32)) as u64)))))) || (((((val) > ((((255 as i32)) as u64)))) && ((((*(cci_dbg)).reg_data_type) == ((((1 as i32)) as u32))))))) {
        { cam_print_log((3 as i32), (62 as i32), (1 as i32), ((b"cam_cci_debug_regs_write\0".as_ptr()) as *const u8), (561 as i32), ((b"Assigned data exceeds upper limit\0".as_ptr()) as *const u8));
 };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    { cam_print_log((3 as i32), (62 as i32), (3 as i32), ((b"cam_cci_debug_regs_write\0".as_ptr()) as *const u8), (566 as i32), ((b"Set value 0x%x to register 0x%x via cci debugfs\0".as_ptr()) as *const u8), val, reg);
 };
    rc = __cam_cci_debug_cci_write((*(cci_dbg)).io_master_info, ((reg) as u32), ((val) as u32), (*(cci_dbg)).reg_addr_type, (*(cci_dbg)).reg_data_type);
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (62 as i32), (1 as i32), ((b"cam_cci_debug_regs_write\0".as_ptr()) as *const u8), (573 as i32), ((b"Write to cci master%d client failed\0".as_ptr()) as *const u8), (*((*((*(cci_dbg)).io_master_info)).cci_client)).cci_i2c_master);
 };
        return ((rc) as i64);
    }
    return ((buf_size) as i64);
}

// source line 587
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cci_dev_rename_debugfs_entry(mut cci_debug: *mut core::ffi::c_void, mut device_name: *mut u8) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut dbgfileptr: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    let mut cci_dbg: *mut cam_cci_debug = ((cci_debug) as *mut cam_cci_debug);
    if (((((!(!(cci_dbg).is_null()))) || ((!(!((*(cci_dbg)).parent_entry).is_null()))))) || ((!(!((*(cci_dbg)).entry).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    rc = debugfs_change_name((*(cci_dbg)).entry, ((b"%s\0".as_ptr()) as *const u8), device_name);
    if (rc) != 0 {
        { cam_print_log((3 as i32), (62 as i32), (2 as i32), ((b"cam_cci_dev_rename_debugfs_entry\0".as_ptr()) as *const u8), (599 as i32), ((b"%s: debugfs directory rename failed (%d)\0".as_ptr()) as *const u8), device_name, rc);
 };
        return rc;
    }
    dbgfileptr;
    { if core::hint::unlikely((((((debug_mdl) & ((4611686018427387904 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (62 as i32), (4 as i32), ((b"cam_cci_dev_rename_debugfs_entry\0".as_ptr()) as *const u8), (604 as i32), ((b"%s: success to rename debugfs entry\0".as_ptr()) as *const u8), device_name);
 };
}
 };
    return rc;
}

// source line 608
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cci_dev_create_debugfs_entry(mut dev_name: *mut u8, mut dev_index: u32, mut dev_type: *mut u8, mut io_master_info: *mut camera_io_master, mut cci_i2c_master: u32, mut cci_debug: *mut *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut dbgfileptr: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    let mut debugfs_device: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    let mut debugfs_prop: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    let mut cci_dbg: *mut cam_cci_debug = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cci_debug);
    let mut debugfs_name: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        rc = (0 as i32);
        dbgfileptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
        debugfs_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
        debugfs_prop = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
        cci_dbg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cci_debug);
        { if core::hint::unlikely((((((debug_mdl) & ((4611686018427387904 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (62 as i32), (4 as i32), ((b"cam_cci_dev_create_debugfs_entry\0".as_ptr()) as *const u8), (622 as i32), ((b"start to create debugfs for %s%u\0".as_ptr()) as *const u8), dev_type, dev_index);
 };
}
 };
        cci_dbg = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((80u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((80u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut cam_cci_debug);
        if (!(!(cci_dbg).is_null())) {
            { cam_print_log((3 as i32), (62 as i32), (1 as i32), ((b"cam_cci_dev_create_debugfs_entry\0".as_ptr()) as *const u8), (627 as i32), ((b"%s: debugfs struct creation failed\0".as_ptr()) as *const u8), dev_type);
 };
            return ((12 as i32)).wrapping_neg();
        }
        (*(cci_dbg)).name = dev_name;
        (*(cci_dbg)).index = dev_index;
        (*(cci_dbg)).r#type = dev_type;
        (*(cci_dbg)).io_master_info = io_master_info;
        (*(cci_dbg)).min_reg_addr = (0 as u32);
        (*(cci_dbg)).max_reg_addr = (((65535 as i32)) as u32);
        (*(cci_dbg)).current_pos = (0 as u32);
        (*(cci_dbg)).interval_ms = (((100 as i32)) as u32);
        (*(cci_dbg)).reg_addr_type = (((2 as i32)) as u32);
        (*(cci_dbg)).reg_data_type = (((1 as i32)) as u32);
        dbgfileptr = debugfs_lookup(((b"camera\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry));
        if (!(!(dbgfileptr).is_null())) {
            { cam_print_log((3 as i32), (62 as i32), (1 as i32), ((b"cam_cci_dev_create_debugfs_entry\0".as_ptr()) as *const u8), (645 as i32), ((b"%s: camera root debugfs dir lookup failed\0".as_ptr()) as *const u8), dev_type);
 };
            rc = ((2 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        dbgfileptr = debugfs_lookup(((b"cci\0".as_ptr()) as *const u8), dbgfileptr);
        if (!(!(dbgfileptr).is_null())) {
            { cam_print_log((3 as i32), (62 as i32), (1 as i32), ((b"cam_cci_dev_create_debugfs_entry\0".as_ptr()) as *const u8), (653 as i32), ((b"%s: cci root debugfs dir lookup failed\0".as_ptr()) as *const u8), dev_type);
 };
            rc = ((2 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if !((*(io_master_info)).cci_client).is_null() {
            snprintf((((&raw mut (debugfs_name))) as *mut u8), (((32 as i32)) as u64), ((b"cci%d\0".as_ptr()) as *const u8), (((*((*(io_master_info)).cci_client)).cci_device) as i32));
            dbgfileptr = debugfs_lookup((((((&raw mut (debugfs_name))) as *mut u8)) as *const u8), dbgfileptr);
            if (!(!(dbgfileptr).is_null())) {
                { cam_print_log((3 as i32), (62 as i32), (1 as i32), ((b"cam_cci_dev_create_debugfs_entry\0".as_ptr()) as *const u8), (664 as i32), ((b"%s: cci master debugfs dir lookup failed\0".as_ptr()) as *const u8));
 };
                rc = ((2 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            (*(cci_dbg)).parent_entry = dbgfileptr;
            snprintf((((&raw mut (debugfs_name))) as *mut u8), (((32 as i32)) as u64), ((b"%s%u\0".as_ptr()) as *const u8), dev_type, dev_index);
            dbgfileptr = debugfs_create_dir((((((&raw mut (debugfs_name))) as *mut u8)) as *const u8), dbgfileptr);
            if (!(!(dbgfileptr).is_null())) {
                { cam_print_log((3 as i32), (62 as i32), (1 as i32), ((b"cam_cci_dev_create_debugfs_entry\0".as_ptr()) as *const u8), (676 as i32), ((b"%s: cci device debugfs dir creation fail\0".as_ptr()) as *const u8), dev_type);
 };
                rc = ((2 as i32)).wrapping_neg();
                break '__lbl_end;
            }
        } else {
            if !((*(io_master_info)).qup_client).is_null() {
                snprintf((((&raw mut (debugfs_name))) as *mut u8), (((32 as i32)) as u64), ((b"qup\0".as_ptr()) as *const u8));
                dbgfileptr = debugfs_lookup((((((&raw mut (debugfs_name))) as *mut u8)) as *const u8), dbgfileptr);
                if (!(!(dbgfileptr).is_null())) {
                    { cam_print_log((3 as i32), (62 as i32), (1 as i32), ((b"cam_cci_dev_create_debugfs_entry\0".as_ptr()) as *const u8), (685 as i32), ((b"%s: qup master debugfs dir lookup failed\0".as_ptr()) as *const u8));
 };
                    rc = ((2 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
                (*(cci_dbg)).parent_entry = dbgfileptr;
                snprintf((((&raw mut (debugfs_name))) as *mut u8), (((32 as i32)) as u64), ((b"%s%u\0".as_ptr()) as *const u8), dev_type, dev_index);
                dbgfileptr = debugfs_create_dir((((((&raw mut (debugfs_name))) as *mut u8)) as *const u8), dbgfileptr);
                if (!(!(dbgfileptr).is_null())) {
                    { cam_print_log((3 as i32), (62 as i32), (1 as i32), ((b"cam_cci_dev_create_debugfs_entry\0".as_ptr()) as *const u8), (697 as i32), ((b"%s: qup device debugfs dir creation fail\0".as_ptr()) as *const u8), dev_type);
 };
                    rc = ((2 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
            } else {
                { cam_print_log((3 as i32), (62 as i32), (2 as i32), ((b"cam_cci_dev_create_debugfs_entry\0".as_ptr()) as *const u8), (705 as i32), ((b"%s: invaild i2c devices type debugfs dir creation fail\0".as_ptr()) as *const u8), dev_type);
 };
                rc = ((2 as i32)).wrapping_neg();
                break '__lbl_end;
            }
        }
        debugfs_device = dbgfileptr;
        (*(cci_dbg)).entry = debugfs_device;
        dbgfileptr = debugfs_create_file_full(((b"name\0".as_ptr()) as *const u8), (((256 as i32)) as u16), debugfs_device, (((*(cci_dbg)).name) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (cam_cci_debug_str_fops))) as *const file_operations));
        dbgfileptr = debugfs_create_file_full(((b"range\0".as_ptr()) as *const u8), (((384 as i32)) as u16), debugfs_device, ((cci_dbg) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (cam_cci_debug_range))) as *const file_operations));
        dbgfileptr = debugfs_create_file_full(((b"registers_func\0".as_ptr()) as *const u8), (((384 as i32)) as u16), debugfs_device, ((cci_dbg) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (cam_cci_debug_regs))) as *const file_operations));
        dbgfileptr = debugfs_create_file_full(((b"monitor_func\0".as_ptr()) as *const u8), (((256 as i32)) as u16), debugfs_device, ((cci_dbg) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (cam_cci_debug_monitor))) as *const file_operations));
        snprintf((((&raw mut (debugfs_name))) as *mut u8), (((32 as i32)) as u64), ((b"property\0".as_ptr()) as *const u8));
        dbgfileptr = debugfs_create_dir((((((&raw mut (debugfs_name))) as *mut u8)) as *const u8), debugfs_device);
        if (!(!(dbgfileptr).is_null())) {
            { cam_print_log((3 as i32), (62 as i32), (1 as i32), ((b"cam_cci_dev_create_debugfs_entry\0".as_ptr()) as *const u8), (731 as i32), ((b"%s: cci device property debugfs dir creation fail\0".as_ptr()) as *const u8), dev_type);
 };
            rc = ((2 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        debugfs_prop = dbgfileptr;
        dbgfileptr = debugfs_create_file_full(((b"index\0".as_ptr()) as *const u8), (((256 as i32)) as u16), debugfs_prop, (((((&raw mut (*(cci_dbg)).index)) as *mut u32)) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (cam_cci_debug_val_readonly))) as *const file_operations));
        dbgfileptr = debugfs_create_file_full(((b"type\0".as_ptr()) as *const u8), (((256 as i32)) as u16), debugfs_prop, (((*(cci_dbg)).r#type) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (cam_cci_debug_str_fops))) as *const file_operations));
        dbgfileptr = debugfs_create_file_full(((b"reg_addr_type\0".as_ptr()) as *const u8), (((384 as i32)) as u16), debugfs_prop, (((((&raw mut (*(cci_dbg)).reg_addr_type)) as *mut u32)) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (cam_cci_debug_addr_type))) as *const file_operations));
        dbgfileptr = debugfs_create_file_full(((b"reg_data_type\0".as_ptr()) as *const u8), (((384 as i32)) as u16), debugfs_prop, (((((&raw mut (*(cci_dbg)).reg_data_type)) as *mut u32)) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (cam_cci_debug_data_type))) as *const file_operations));
        dbgfileptr = debugfs_create_file_full(((b"monitor_interval_ms\0".as_ptr()) as *const u8), (((384 as i32)) as u16), debugfs_prop, (((((&raw mut (*(cci_dbg)).interval_ms)) as *mut u32)) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (cam_cci_debug_val))) as *const file_operations));
        if __kforge_is_err(((dbgfileptr) as *const core::ffi::c_void)) {
            if ((__kforge_ptr_err(((dbgfileptr) as *const core::ffi::c_void))) == (((((19 as i32)).wrapping_neg()) as i64))) {
                { cam_print_log((3 as i32), (62 as i32), (1 as i32), ((b"cam_cci_dev_create_debugfs_entry\0".as_ptr()) as *const u8), (759 as i32), ((b"DebugFS not enabled\0".as_ptr()) as *const u8));
 };
            } else {
                rc = ((__kforge_ptr_err(((dbgfileptr) as *const core::ffi::c_void))) as i32);
                break '__lbl_end;
            }
        }
        (*(cci_debug)) = ((cci_dbg) as *mut core::ffi::c_void);
        { if core::hint::unlikely((((((debug_mdl) & ((4611686018427387904 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (62 as i32), (4 as i32), ((b"cam_cci_dev_create_debugfs_entry\0".as_ptr()) as *const u8), (769 as i32), ((b"success to create debugfs for %s%u\0".as_ptr()) as *const u8), dev_type, dev_index);
 };
}
 };
        return rc;
    } // label: end
    kfree(((cci_dbg) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 776
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cci_dev_remove_debugfs_entry(mut cci_debug: *mut core::ffi::c_void) {
    let mut cci_dbg: *mut cam_cci_debug = ((cci_debug) as *mut cam_cci_debug);
    debugfs_remove((*(cci_dbg)).entry);
    kfree(((cci_dbg) as *const core::ffi::c_void));
}

