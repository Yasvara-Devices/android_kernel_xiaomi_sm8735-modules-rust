// ===========================================================================
// LAYER 1: Module Core Logic — cam_sensor_qup_i2c
// Source: qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_sensor_io/cam_sensor_qup_i2c.c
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
    pub static mut i2c_lookahead_en: i32 = (1 as i32);
    pub static __param_str_i2c_lookahead_en: [u8; 17] = [105u8, 50u8, 99u8, 95u8, 108u8, 111u8, 111u8, 107u8, 97u8, 104u8, 101u8, 97u8, 100u8, 95u8, 101u8, 110u8, 0u8];
    #[unsafe(link_section = "__param")]
    #[used(compiler)]
    pub static __param_i2c_lookahead_en: kernel_param = unsafe { { let mut __init: kernel_param = core::mem::zeroed();
__init.name = (((&raw const (__param_str_i2c_lookahead_en))) as *const u8);
__init.r#mod = (((&raw mut (__this_module))) as *mut module);
__init.ops = (((&raw const (param_ops_uint))) as *const kernel_param_ops);
__init.perm = (((420 as i32)) as u16);
__init.level = ((((1 as i32)).wrapping_neg()) as i8);
__init.flags = (0 as u8);
__init.arg = (((((&raw mut (i2c_lookahead_en))) as *mut i32)) as *mut core::ffi::c_void);
__init } };
}
use __globals::i2c_lookahead_en;
use __globals::__param_str_i2c_lookahead_en;
use __globals::__param_i2c_lookahead_en;

// source line 19
unsafe extern "C" fn cam_qup_i2c_rxdata(mut dev_client: *mut i2c_client, mut rxdata: *mut u8, mut addr_type: u32, mut data_length: i32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut saddr: u16 = (((((((*(dev_client)).addr) as i32)) >> (((1 as i32)) as u32))) as u16);
    let mut i2c_msg_size: i32 = (2 as i32);
    let mut msgs: [i2c_msg; 2] = { let mut __init: [i2c_msg; 2] = core::mem::zeroed();
__init[0].addr = saddr;
__init[0].flags = (0 as u16);
__init[0].len = ((addr_type) as u16);
__init[0].buf = rxdata;
__init[1].addr = saddr;
__init[1].flags = (((1 as i32)) as u16);
__init[1].len = ((data_length) as u16);
__init[1].buf = rxdata;
__init };
    rc = i2c_transfer((*(dev_client)).adapter, (((&raw mut (msgs))) as *mut i2c_msg), i2c_msg_size);
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"cam_qup_i2c_rxdata\0".as_ptr()) as *const u8), (43 as i32), ((b"failed 0x%x\0".as_ptr()) as *const u8), ((saddr) as i32));
 };
        return rc;
    }
    if ((rc) == (i2c_msg_size)) {
        rc = (0 as i32);
    } else {
        { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"cam_qup_i2c_rxdata\0".as_ptr()) as *const u8), (51 as i32), ((b"i2c transfer failed, i2c_msg_size:%d rc:%d\0".as_ptr()) as *const u8), i2c_msg_size, rc);
 };
        rc = ((5 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 58
#[inline(always)]
unsafe extern "C" fn cam_qup_i2c_txdata_fill(mut dev_client: *mut camera_io_master, mut txdata: *mut u8, mut length: u16, mut msgs: *mut i2c_msg, mut curr_mindx: i32) {
    ((*(msgs).wrapping_offset((curr_mindx) as isize))).addr = (((((((*((*((*(dev_client)).qup_client)).i2c_client)).addr) as i32)) >> (((1 as i32)) as u32))) as u16);
    ((*(msgs).wrapping_offset((curr_mindx) as isize))).flags = (0 as u16);
    ((*(msgs).wrapping_offset((curr_mindx) as isize))).len = length;
    ((*(msgs).wrapping_offset((curr_mindx) as isize))).buf = txdata;
}

// source line 68
unsafe extern "C" fn cam_qup_i2c_txdata(mut dev_client: *mut camera_io_master, mut txdata: *mut u8, mut length: u16) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut saddr: u16 = (((((((*((*((*(dev_client)).qup_client)).i2c_client)).addr) as i32)) >> (((1 as i32)) as u32))) as u16);
    let mut i2c_msg_size: i32 = (1 as i32);
    let mut msg: [i2c_msg; 1] = { let mut __init: [i2c_msg; 1] = core::mem::zeroed();
__init[0].addr = saddr;
__init[0].flags = (0 as u16);
__init[0].len = length;
__init[0].buf = txdata;
__init };
    rc = i2c_transfer((*((*((*(dev_client)).qup_client)).i2c_client)).adapter, (((&raw mut (msg))) as *mut i2c_msg), i2c_msg_size);
    if ((rc) == (i2c_msg_size)) {
        rc = (0 as i32);
    } else {
        { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"cam_qup_i2c_txdata\0".as_ptr()) as *const u8), (89 as i32), ((b"i2c transfer failed, i2c_msg_size:%d rc:%d\0".as_ptr()) as *const u8), i2c_msg_size, rc);
 };
        rc = ((5 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 96
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_qup_i2c_read(mut client: *mut i2c_client, mut addr: u32, mut data: *mut u32, mut addr_type: u32, mut data_type: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_read_fail: {
        rc = ((22 as i32)).wrapping_neg();
        buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        if ((((((((addr_type) <= ((0 as u32)))) || (((addr_type) >= ((((5 as i32)) as u32)))))) || (((data_type) <= ((0 as u32)))))) || (((data_type) >= ((((5 as i32)) as u32))))) {
            { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"cam_qup_i2c_read\0".as_ptr()) as *const u8), (108 as i32), ((b"Failed with addr/data_type verification\0".as_ptr()) as *const u8));
 };
            return rc;
        }
        buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((((addr_type).wrapping_add(data_type))) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((((addr_type).wrapping_add(data_type))) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (!(!(buf).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        if ((addr_type) == ((((1 as i32)) as u32))) {
            (*(buf).wrapping_offset(((0 as i32)) as isize)) = ((addr) as u8);
        } else {
            if ((addr_type) == ((((2 as i32)) as u32))) {
                (*(buf).wrapping_offset(((0 as i32)) as isize)) = ((((addr) >> (((8 as i32)) as u32))) as u8);
                (*(buf).wrapping_offset(((1 as i32)) as isize)) = ((addr) as u8);
            } else {
                if ((addr_type) == ((((3 as i32)) as u32))) {
                    (*(buf).wrapping_offset(((0 as i32)) as isize)) = ((((addr) >> (((16 as i32)) as u32))) as u8);
                    (*(buf).wrapping_offset(((1 as i32)) as isize)) = ((((addr) >> (((8 as i32)) as u32))) as u8);
                    (*(buf).wrapping_offset(((2 as i32)) as isize)) = ((addr) as u8);
                } else {
                    (*(buf).wrapping_offset(((0 as i32)) as isize)) = ((((addr) >> (((24 as i32)) as u32))) as u8);
                    (*(buf).wrapping_offset(((1 as i32)) as isize)) = ((((addr) >> (((16 as i32)) as u32))) as u8);
                    (*(buf).wrapping_offset(((2 as i32)) as isize)) = ((((addr) >> (((8 as i32)) as u32))) as u8);
                    (*(buf).wrapping_offset(((3 as i32)) as isize)) = ((addr) as u8);
                }
            }
        }
        rc = cam_qup_i2c_rxdata(client, buf, addr_type, ((data_type) as i32));
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_qup_i2c_read\0".as_ptr()) as *const u8), (138 as i32), ((b"failed read! saddr:0x%x reg addr:0x%x size:%d rc: %d\0".as_ptr()) as *const u8), (((((*(client)).addr) as i32)) >> (((1 as i32)) as u32)), addr, data_type, rc);
 };
            break '__lbl_read_fail;
        }
        if ((data_type) == ((((1 as i32)) as u32))) {
            (*(data)) = (((*(buf).wrapping_offset(((0 as i32)) as isize))) as u32);
        } else {
            if ((data_type) == ((((2 as i32)) as u32))) {
                (*(data)) = (((((((((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))) | ((((*(buf).wrapping_offset(((1 as i32)) as isize))) as i32)))) as u32);
            } else {
                if ((data_type) == ((((3 as i32)) as u32))) {
                    (*(data)) = (((((((((((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))) | ((((((*(buf).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((*(buf).wrapping_offset(((2 as i32)) as isize))) as i32)))) as u32);
                } else {
                    (*(data)) = (((((((((((((*(buf).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((((((*(buf).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))) | ((((((*(buf).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((*(buf).wrapping_offset(((3 as i32)) as isize))) as i32)))) as u32);
                }
            }
        }
        { if core::hint::unlikely((((((debug_mdl) & ((549755813888 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (39 as i32), (4 as i32), ((b"cam_qup_i2c_read\0".as_ptr()) as *const u8), (153 as i32), ((b"addr = 0x%x data: 0x%x\0".as_ptr()) as *const u8), addr, (*(data)));
 };
}
 };
    } // label: read_fail
    kfree(((buf) as *const core::ffi::c_void));
    buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    return rc;
    0 as i32
}

// source line 160
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_qup_i2c_read_seq(mut client: *mut i2c_client, mut addr: u32, mut data: *mut u8, mut addr_type: u32, mut num_byte: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut i: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_read_seq_fail: {
        rc = ((14 as i32)).wrapping_neg();
        buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        if ((((addr_type) <= ((0 as u32)))) || (((addr_type) >= ((((5 as i32)) as u32))))) {
            { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"cam_qup_i2c_read_seq\0".as_ptr()) as *const u8), (171 as i32), ((b"Failed with addr_type verification\0".as_ptr()) as *const u8));
 };
            return rc;
        }
        if ((((num_byte) == ((0 as u32)))) || (((num_byte) > ((((20480 as i32)) as u32))))) {
            { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"cam_qup_i2c_read_seq\0".as_ptr()) as *const u8), (177 as i32), ((b"num_byte:0x%x max supported:0x%x\0".as_ptr()) as *const u8), num_byte, (20480 as i32));
 };
            return rc;
        }
        buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(((((addr_type).wrapping_add(num_byte))) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(((((addr_type).wrapping_add(num_byte))) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (!(!(buf).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        if ((addr_type) == ((((1 as i32)) as u32))) {
            (*(buf).wrapping_offset(((0 as i32)) as isize)) = ((addr) as u8);
        } else {
            if ((addr_type) == ((((2 as i32)) as u32))) {
                (*(buf).wrapping_offset(((0 as i32)) as isize)) = ((((addr) >> (((8 as i32)) as u32))) as u8);
                (*(buf).wrapping_offset(((1 as i32)) as isize)) = ((addr) as u8);
            } else {
                if ((addr_type) == ((((3 as i32)) as u32))) {
                    (*(buf).wrapping_offset(((0 as i32)) as isize)) = ((((addr) >> (((16 as i32)) as u32))) as u8);
                    (*(buf).wrapping_offset(((1 as i32)) as isize)) = ((((addr) >> (((8 as i32)) as u32))) as u8);
                    (*(buf).wrapping_offset(((2 as i32)) as isize)) = ((addr) as u8);
                } else {
                    (*(buf).wrapping_offset(((0 as i32)) as isize)) = ((((addr) >> (((24 as i32)) as u32))) as u8);
                    (*(buf).wrapping_offset(((1 as i32)) as isize)) = ((((addr) >> (((16 as i32)) as u32))) as u8);
                    (*(buf).wrapping_offset(((2 as i32)) as isize)) = ((((addr) >> (((8 as i32)) as u32))) as u8);
                    (*(buf).wrapping_offset(((3 as i32)) as isize)) = ((addr) as u8);
                }
            }
        }
        rc = cam_qup_i2c_rxdata(client, buf, addr_type, ((num_byte) as i32));
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_qup_i2c_read_seq\0".as_ptr()) as *const u8), (206 as i32), ((b"failed read! saddr:0x%x reg addr:0x%x num_byte:%d rc: %d\0".as_ptr()) as *const u8), (((((*(client)).addr) as i32)) >> (((1 as i32)) as u32)), addr, num_byte, rc);
 };
            break '__lbl_read_seq_fail;
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (num_byte))) { break '__kf_loop_1; }
                (*(data).wrapping_offset((i) as isize)) = (*(buf).wrapping_offset((i) as isize));
            }
        }
    } // label: read_seq_fail
    kfree(((buf) as *const core::ffi::c_void));
    buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    return rc;
    0 as i32
}

// source line 220
unsafe extern "C" fn cam_qup_i2c_compare(mut client: *mut i2c_client, mut addr: u32, mut data: u32, mut data_mask: u16, mut data_type: u32, mut addr_type: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut reg_data: u32 = (0 as u32);
    rc = cam_qup_i2c_read(client, addr, (((&raw mut (reg_data))) as *mut u32), addr_type, data_type);
    if ((rc) < ((0 as i32))) {
        return rc;
    }
    reg_data = ((reg_data) & ((((65535 as i32)) as u32)));
    if ((data) != (((reg_data) & ((((!(((data_mask) as i32)))) as u32))))) {
        return (1 as i32);
    }
    return (0 as i32);
}

// source line 240
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_qup_i2c_poll(mut client: *mut i2c_client, mut addr: u32, mut data: u16, mut data_mask: u16, mut addr_type: u32, mut data_type: u32, mut delay_ms: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    if ((((delay_ms) > ((((100 as i32)) as u32)))) || (((delay_ms) == ((0 as u32))))) {
        { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"cam_qup_i2c_poll\0".as_ptr()) as *const u8), (251 as i32), ((b"invalid delay = %d max_delay = %d\0".as_ptr()) as *const u8), delay_ms, (100 as i32));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((((((((addr_type) <= ((0 as u32)))) || (((addr_type) >= ((((5 as i32)) as u32)))))) || (((data_type) <= ((0 as u32)))))) || (((data_type) >= ((((5 as i32)) as u32))))) {
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (delay_ms))) { break '__kf_loop_1; }
            rc = cam_qup_i2c_compare(client, addr, ((data) as u32), data_mask, data_type, addr_type);
            if ((rc) == ((0 as i32))) {
                return rc;
            }
            usleep_range((((1000 as i32)) as u64), (((1010 as i32)) as u64));
        }
    }
    if ((rc) == ((1 as i32))) {
        { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"cam_qup_i2c_poll\0".as_ptr()) as *const u8), (271 as i32), ((b"poll failed rc=%d(non-fatal)\0".as_ptr()) as *const u8), rc);
 };
    }
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"cam_qup_i2c_poll\0".as_ptr()) as *const u8), (273 as i32), ((b"poll failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
    }
    return rc;
}

// source line 278
#[inline(always)]
unsafe extern "C" fn cam_qup_i2c_write_optimized(mut client: *mut camera_io_master, mut write_setting: *mut cam_sensor_i2c_reg_setting, mut msgs: *mut i2c_msg, mut buf: *mut u8) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut len: u16 = (0 as u16);
    let mut reg_setting_previous: *mut cam_sensor_i2c_reg_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_i2c_reg_array);
    let mut offset: u16 = (0 as u16);
    let mut reg_setting: *mut cam_sensor_i2c_reg_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_i2c_reg_array);
    let mut addr_type: u32 = 0 as u32;
    let mut data_type: u32 = 0 as u32;
    let mut isLookAhead: bool = ((0 as i32)) != 0;
    let mut curr_mindx: i32 = (0 as i32);
    let mut i: i32 = (0 as i32);
    if (((((!(!(client).is_null()))) || ((!(!(write_setting).is_null()))))) || ((!(!((*(client)).qup_client).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    reg_setting = (*(write_setting)).reg_setting;
    addr_type = (*(write_setting)).addr_type;
    data_type = (*(write_setting)).data_type;
    '__kf_loop_1: while ((((i) as u32)) < ((*(write_setting)).size)) {
        { if core::hint::unlikely((((((debug_mdl) & ((549755813888 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (39 as i32), (4 as i32), ((b"cam_qup_i2c_write_optimized\0".as_ptr()) as *const u8), (303 as i32), ((b"reg addr = 0x%x data type: %d\0".as_ptr()) as *const u8), (*(reg_setting)).reg_addr, data_type);
 };
}
 };
        if ((addr_type) == ((((1 as i32)) as u32))) {
            (*(buf).wrapping_offset((offset) as isize)) = (((*(reg_setting)).reg_addr) as u8);
            { if core::hint::unlikely((((((debug_mdl) & ((549755813888 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (39 as i32), (4 as i32), ((b"cam_qup_i2c_write_optimized\0".as_ptr()) as *const u8), (307 as i32), ((b"byte %d: 0x%x\0".as_ptr()) as *const u8), ((len) as i32), (((*(buf).wrapping_offset((offset) as isize))) as i32));
 };
}
 };
            { let __old = offset; let __nv = __old.wrapping_add((((1 as i32)) as u16)); offset = __nv; __nv };
            len = (((1 as i32)) as u16);
        } else {
            if ((addr_type) == ((((2 as i32)) as u32))) {
                (*(buf).wrapping_offset((offset) as isize)) = (((((*(reg_setting)).reg_addr) >> (((8 as i32)) as u32))) as u8);
                (*(buf).wrapping_offset((((((offset) as i32)).wrapping_add((1 as i32)))) as isize)) = (((*(reg_setting)).reg_addr) as u8);
                { if core::hint::unlikely((((((debug_mdl) & ((549755813888 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (39 as i32), (4 as i32), ((b"cam_qup_i2c_write_optimized\0".as_ptr()) as *const u8), (313 as i32), ((b"byte %d: 0x%x\0".as_ptr()) as *const u8), ((len) as i32), (((*(buf).wrapping_offset((offset) as isize))) as i32));
 };
}
 };
                { if core::hint::unlikely((((((debug_mdl) & ((549755813888 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (39 as i32), (4 as i32), ((b"cam_qup_i2c_write_optimized\0".as_ptr()) as *const u8), (314 as i32), ((b"byte %d: 0x%x\0".as_ptr()) as *const u8), ((((len) as i32)).wrapping_add((1 as i32))), (((*(buf).wrapping_offset((((((offset) as i32)).wrapping_add((1 as i32)))) as isize))) as i32));
 };
}
 };
                { let __old = offset; let __nv = __old.wrapping_add((((2 as i32)) as u16)); offset = __nv; __nv };
                len = (((2 as i32)) as u16);
            } else {
                if ((addr_type) == ((((3 as i32)) as u32))) {
                    (*(buf).wrapping_offset((offset) as isize)) = (((((*(reg_setting)).reg_addr) >> (((16 as i32)) as u32))) as u8);
                    (*(buf).wrapping_offset((((((offset) as i32)).wrapping_add((1 as i32)))) as isize)) = (((((*(reg_setting)).reg_addr) >> (((8 as i32)) as u32))) as u8);
                    (*(buf).wrapping_offset((((((offset) as i32)).wrapping_add((2 as i32)))) as isize)) = (((*(reg_setting)).reg_addr) as u8);
                    { let __old = offset; let __nv = __old.wrapping_add((((3 as i32)) as u16)); offset = __nv; __nv };
                    len = (((3 as i32)) as u16);
                } else {
                    if ((addr_type) == ((((4 as i32)) as u32))) {
                        (*(buf).wrapping_offset((offset) as isize)) = (((((*(reg_setting)).reg_addr) >> (((24 as i32)) as u32))) as u8);
                        (*(buf).wrapping_offset((((((offset) as i32)).wrapping_add((1 as i32)))) as isize)) = (((((*(reg_setting)).reg_addr) >> (((16 as i32)) as u32))) as u8);
                        (*(buf).wrapping_offset((((((offset) as i32)).wrapping_add((2 as i32)))) as isize)) = (((((*(reg_setting)).reg_addr) >> (((8 as i32)) as u32))) as u8);
                        (*(buf).wrapping_offset((((((offset) as i32)).wrapping_add((3 as i32)))) as isize)) = (((*(reg_setting)).reg_addr) as u8);
                        { let __old = offset; let __nv = __old.wrapping_add((((4 as i32)) as u16)); offset = __nv; __nv };
                        len = (((4 as i32)) as u16);
                    } else {
                        { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"cam_qup_i2c_write_optimized\0".as_ptr()) as *const u8), (331 as i32), ((b"Invalid I2C addr type\0".as_ptr()) as *const u8));
 };
                        rc = ((22 as i32)).wrapping_neg();
                        return rc;
                    }
                }
            }
        }
        '__kf_loop_2: loop {
            '__kf_dw_2: {
                { if core::hint::unlikely((((((debug_mdl) & ((32 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (5 as i32), (4 as i32), ((b"cam_qup_i2c_write_optimized\0".as_ptr()) as *const u8), (340 as i32), ((b"[saddr 0x%x] reg addr: 0x%x Data: 0x%x(bits: %d)\0".as_ptr()) as *const u8), (((((*((*((*(client)).qup_client)).i2c_client)).addr) as i32)) >> (((1 as i32)) as u32)), (*(reg_setting)).reg_addr, (*(reg_setting)).reg_data, data_type);
 };
}
 };
                if ((data_type) == ((((1 as i32)) as u32))) {
                    (*(buf).wrapping_offset((offset) as isize)) = (((*(reg_setting)).reg_data) as u8);
                    { if core::hint::unlikely((((((debug_mdl) & ((549755813888 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (39 as i32), (4 as i32), ((b"cam_qup_i2c_write_optimized\0".as_ptr()) as *const u8), (344 as i32), ((b"Byte %d: 0x%x\0".as_ptr()) as *const u8), ((len) as i32), (((*(buf).wrapping_offset((offset) as isize))) as i32));
 };
}
 };
                    { let __old = offset; let __nv = __old.wrapping_add((((1 as i32)) as u16)); offset = __nv; __nv };
                    { let __old = len; let __nv = __old.wrapping_add((((1 as i32)) as u16)); len = __nv; __nv };
                } else {
                    if ((data_type) == ((((2 as i32)) as u32))) {
                        (*(buf).wrapping_offset((offset) as isize)) = (((((*(reg_setting)).reg_data) >> (((8 as i32)) as u32))) as u8);
                        (*(buf).wrapping_offset((((((offset) as i32)).wrapping_add((1 as i32)))) as isize)) = (((*(reg_setting)).reg_data) as u8);
                        { if core::hint::unlikely((((((debug_mdl) & ((549755813888 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (39 as i32), (4 as i32), ((b"cam_qup_i2c_write_optimized\0".as_ptr()) as *const u8), (350 as i32), ((b"Byte %d: 0x%x\0".as_ptr()) as *const u8), ((len) as i32), (((*(buf).wrapping_offset((offset) as isize))) as i32));
 };
}
 };
                        { if core::hint::unlikely((((((debug_mdl) & ((549755813888 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (39 as i32), (4 as i32), ((b"cam_qup_i2c_write_optimized\0".as_ptr()) as *const u8), (351 as i32), ((b"Byte %d: 0x%x\0".as_ptr()) as *const u8), ((((len) as i32)).wrapping_add((1 as i32))), (((*(buf).wrapping_offset((((((offset) as i32)).wrapping_add((1 as i32)))) as isize))) as i32));
 };
}
 };
                        { let __old = offset; let __nv = __old.wrapping_add((((2 as i32)) as u16)); offset = __nv; __nv };
                        { let __old = len; let __nv = __old.wrapping_add((((2 as i32)) as u16)); len = __nv; __nv };
                    } else {
                        if ((data_type) == ((((3 as i32)) as u32))) {
                            (*(buf).wrapping_offset((offset) as isize)) = (((((*(reg_setting)).reg_data) >> (((16 as i32)) as u32))) as u8);
                            (*(buf).wrapping_offset((((((offset) as i32)).wrapping_add((1 as i32)))) as isize)) = (((((*(reg_setting)).reg_data) >> (((8 as i32)) as u32))) as u8);
                            (*(buf).wrapping_offset((((((offset) as i32)).wrapping_add((2 as i32)))) as isize)) = (((*(reg_setting)).reg_data) as u8);
                            { if core::hint::unlikely((((((debug_mdl) & ((549755813888 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (39 as i32), (4 as i32), ((b"cam_qup_i2c_write_optimized\0".as_ptr()) as *const u8), (358 as i32), ((b"Byte %d: 0x%x\0".as_ptr()) as *const u8), ((len) as i32), (((*(buf).wrapping_offset((offset) as isize))) as i32));
 };
}
 };
                            { if core::hint::unlikely((((((debug_mdl) & ((549755813888 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (39 as i32), (4 as i32), ((b"cam_qup_i2c_write_optimized\0".as_ptr()) as *const u8), (359 as i32), ((b"Byte %d: 0x%x\0".as_ptr()) as *const u8), ((((len) as i32)).wrapping_add((1 as i32))), (((*(buf).wrapping_offset((((((offset) as i32)).wrapping_add((1 as i32)))) as isize))) as i32));
 };
}
 };
                            { if core::hint::unlikely((((((debug_mdl) & ((549755813888 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (39 as i32), (4 as i32), ((b"cam_qup_i2c_write_optimized\0".as_ptr()) as *const u8), (360 as i32), ((b"Byte %d: 0x%x\0".as_ptr()) as *const u8), ((((len) as i32)).wrapping_add((2 as i32))), (((*(buf).wrapping_offset((((((offset) as i32)).wrapping_add((2 as i32)))) as isize))) as i32));
 };
}
 };
                            { let __old = offset; let __nv = __old.wrapping_add((((3 as i32)) as u16)); offset = __nv; __nv };
                            { let __old = len; let __nv = __old.wrapping_add((((3 as i32)) as u16)); len = __nv; __nv };
                        } else {
                            if ((data_type) == ((((4 as i32)) as u32))) {
                                (*(buf).wrapping_offset((offset) as isize)) = (((((*(reg_setting)).reg_data) >> (((24 as i32)) as u32))) as u8);
                                (*(buf).wrapping_offset((((((offset) as i32)).wrapping_add((1 as i32)))) as isize)) = (((((*(reg_setting)).reg_data) >> (((16 as i32)) as u32))) as u8);
                                (*(buf).wrapping_offset((((((offset) as i32)).wrapping_add((2 as i32)))) as isize)) = (((((*(reg_setting)).reg_data) >> (((8 as i32)) as u32))) as u8);
                                (*(buf).wrapping_offset((((((offset) as i32)).wrapping_add((3 as i32)))) as isize)) = (((*(reg_setting)).reg_data) as u8);
                                { if core::hint::unlikely((((((debug_mdl) & ((549755813888 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (39 as i32), (4 as i32), ((b"cam_qup_i2c_write_optimized\0".as_ptr()) as *const u8), (368 as i32), ((b"Byte %d: 0x%x\0".as_ptr()) as *const u8), ((len) as i32), (((*(buf).wrapping_offset((offset) as isize))) as i32));
 };
}
 };
                                { if core::hint::unlikely((((((debug_mdl) & ((549755813888 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (39 as i32), (4 as i32), ((b"cam_qup_i2c_write_optimized\0".as_ptr()) as *const u8), (369 as i32), ((b"Byte %d: 0x%x\0".as_ptr()) as *const u8), ((((len) as i32)).wrapping_add((1 as i32))), (((*(buf).wrapping_offset((((((offset) as i32)).wrapping_add((1 as i32)))) as isize))) as i32));
 };
}
 };
                                { if core::hint::unlikely((((((debug_mdl) & ((549755813888 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (39 as i32), (4 as i32), ((b"cam_qup_i2c_write_optimized\0".as_ptr()) as *const u8), (370 as i32), ((b"Byte %d: 0x%x\0".as_ptr()) as *const u8), ((((len) as i32)).wrapping_add((2 as i32))), (((*(buf).wrapping_offset((((((offset) as i32)).wrapping_add((2 as i32)))) as isize))) as i32));
 };
}
 };
                                { if core::hint::unlikely((((((debug_mdl) & ((549755813888 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (39 as i32), (4 as i32), ((b"cam_qup_i2c_write_optimized\0".as_ptr()) as *const u8), (371 as i32), ((b"Byte %d: 0x%x\0".as_ptr()) as *const u8), ((((len) as i32)).wrapping_add((3 as i32))), (((*(buf).wrapping_offset((((((offset) as i32)).wrapping_add((3 as i32)))) as isize))) as i32));
 };
}
 };
                                { let __old = offset; let __nv = __old.wrapping_add((((4 as i32)) as u16)); offset = __nv; __nv };
                                { let __old = len; let __nv = __old.wrapping_add((((4 as i32)) as u16)); len = __nv; __nv };
                            } else {
                                { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"cam_qup_i2c_write_optimized\0".as_ptr()) as *const u8), (375 as i32), ((b"Invalid Data Type\0".as_ptr()) as *const u8));
 };
                                rc = ((22 as i32)).wrapping_neg();
                                return rc;
                            }
                        }
                    }
                }
                reg_setting_previous = reg_setting;
                { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                if ((((i) as u32)) < ((*(write_setting)).size)) {
                    { let __old = reg_setting; let __nv = (__old).wrapping_offset(1); reg_setting = __nv; __old };
                    isLookAhead = ((if (((((*(reg_setting_previous)).reg_addr).wrapping_add(((((data_type) as i32)) as u32)))) == ((*(reg_setting)).reg_addr)) { (1 as i32) } else { (0 as i32) })) != 0;
                } else {
                    break '__kf_loop_2;
                }
                if ((i2c_lookahead_en) == ((0 as i32))) {
                    isLookAhead = ((0 as i32)) != 0;
                }
            }
            if !(isLookAhead) { break '__kf_loop_2; }
        }
        { if core::hint::unlikely((((((debug_mdl) & ((549755813888 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (39 as i32), (4 as i32), ((b"cam_qup_i2c_write_optimized\0".as_ptr()) as *const u8), (398 as i32), ((b"offset: %d len: %d curr_mindx: %d\0".as_ptr()) as *const u8), ((offset) as i32), ((len) as i32), curr_mindx);
 };
}
 };
        cam_qup_i2c_txdata_fill(client, ((((buf).wrapping_offset((((((offset) as i32)).wrapping_sub(((len) as i32)))) as isize))) as *mut u8), len, msgs, curr_mindx);
        len = (0 as u16);
        { let __old = curr_mindx; let __nv = (__old).wrapping_add(1); curr_mindx = __nv; __old };
    }
    { if core::hint::unlikely((((((debug_mdl) & ((549755813888 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (39 as i32), (4 as i32), ((b"cam_qup_i2c_write_optimized\0".as_ptr()) as *const u8), (406 as i32), ((b"Original reg writes: %d optimized Writes: %d\0".as_ptr()) as *const u8), (*(write_setting)).size, curr_mindx);
 };
}
 };
    return curr_mindx;
}

// source line 410
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_qup_i2c_write_table(mut client: *mut camera_io_master, mut write_setting: *mut cam_sensor_i2c_reg_setting) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut msgs: *mut i2c_msg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_msg);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut i2c_msg_size: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_deallocate_buffer: {
        rc = ((22 as i32)).wrapping_neg();
        msgs = (core::ptr::null_mut::<core::ffi::c_void>() as *mut i2c_msg);
        buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        i2c_msg_size = (0 as i32);
        i = (0 as i32);
        if (((((!(!(client).is_null()))) || ((!(!(write_setting).is_null()))))) || ((!(!((*(client)).qup_client).is_null())))) {
            return rc;
        }
        msgs = (((if (((mem_trace_en) as i32)) != 0 { (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((((((*(write_setting)).size) as u64)).wrapping_mul((16u64))), (3264 as u32), ((b"cam_qup_i2c_write_table\0".as_ptr()) as *const u8), (424 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((((((*(write_setting)).size) as u64)).wrapping_mul((16u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((((((*(write_setting)).size) as u64)).wrapping_mul((16u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } }) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kvmalloc_array_node_noprof((((*(write_setting)).size) as u64), (16u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kvmalloc_array_node_noprof((((*(write_setting)).size) as u64), (16u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } } })) as *mut i2c_msg);
        if (!(!(msgs).is_null())) {
            { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"cam_qup_i2c_write_table\0".as_ptr()) as *const u8), (426 as i32), ((b"Message Buffer memory allocation failed\0".as_ptr()) as *const u8));
 };
            return ((12 as i32)).wrapping_neg();
        }
        buf = (({ { let mut _res__3: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = _kzalloc_noprof((((((*(write_setting)).size).wrapping_mul((((8 as i32)) as u32)))) as u64), (3265 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__3 = _kzalloc_noprof((((((*(write_setting)).size).wrapping_mul((((8 as i32)) as u32)))) as u64), (3265 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__3 } }) as *mut u8);
        if (!(!(buf).is_null())) {
            { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"cam_qup_i2c_write_table\0".as_ptr()) as *const u8), (432 as i32), ((b"Buffer memory allocation failed\0".as_ptr()) as *const u8));
 };
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((msgs) as *const core::ffi::c_void)); } } else { { kvfree(((msgs) as *const core::ffi::c_void)); } });
            return ((12 as i32)).wrapping_neg();
        }
        if (((((((*(write_setting)).addr_type) <= ((0 as u32)))) || ((((*(write_setting)).addr_type) >= ((((5 as i32)) as u32)))))) || ((((((*(write_setting)).data_type) <= ((0 as u32)))) || ((((*(write_setting)).data_type) >= ((((5 as i32)) as u32))))))) {
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_deallocate_buffer;
        }
        i2c_msg_size = cam_qup_i2c_write_optimized(client, write_setting, msgs, buf);
        if ((i2c_msg_size) < ((0 as i32))) {
            rc = i2c_msg_size;
            break '__lbl_deallocate_buffer;
        }
        rc = i2c_transfer((*((*((*(client)).qup_client)).i2c_client)).adapter, msgs, i2c_msg_size);
        if (((((*(write_setting)).delay) as i32)) > ((20 as i32))) {
            msleep((((*(write_setting)).delay) as u32));
        } else {
            if ((*(write_setting)).delay) != 0 {
                usleep_range((((((((*(write_setting)).delay) as i32)).wrapping_mul((1000 as i32)))) as u64), (((((((((*(write_setting)).delay) as i32)).wrapping_mul((1000 as i32)))).wrapping_add((1000 as i32)))) as u64));
            }
        }
        if ((rc) == (i2c_msg_size)) {
            rc = (0 as i32);
        } else {
            { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"cam_qup_i2c_write_table\0".as_ptr()) as *const u8), (462 as i32), ((b"i2c transfer failed, i2c_msg_size:%d rc:%d\0".as_ptr()) as *const u8), i2c_msg_size, rc);
 };
            {  };
            { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_qup_i2c_write_table\0".as_ptr()) as *const u8), (468 as i32), ((b"i2c(saddr:0x%x) transfer failed list:\0".as_ptr()) as *const u8), (((((*((*((*(client)).qup_client)).i2c_client)).addr) as i32)) >> (((1 as i32)) as u32)));
 };
            {
                i = (0 as i32);
                let mut __kf_first_1: bool = true;
                '__kf_loop_1: loop {
                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((((i) as u32)) < ((*(write_setting)).size))) && (((i) < ((10 as i32)))))) { break '__kf_loop_1; }
                    { cam_print_log((3 as i32), (5 as i32), (1 as i32), ((b"cam_qup_i2c_write_table\0".as_ptr()) as *const u8), (472 as i32), ((b"index:%d reg addr:0x%x data:0x%x\0".as_ptr()) as *const u8), i, ((*((*(write_setting)).reg_setting).wrapping_offset((i) as isize))).reg_addr, ((*((*(write_setting)).reg_setting).wrapping_offset((i) as isize))).reg_data);
 };
                }
            }
            rc = ((5 as i32)).wrapping_neg();
        }
    } // label: deallocate_buffer
    kfree(((buf) as *const core::ffi::c_void));
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((msgs) as *const core::ffi::c_void)); } } else { { kvfree(((msgs) as *const core::ffi::c_void)); } });
    return rc;
    0 as i32
}

// source line 485
unsafe extern "C" fn cam_qup_i2c_write_burst(mut client: *mut camera_io_master, mut write_setting: *mut cam_sensor_i2c_reg_setting) -> i32 {
    let mut i: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut len: u16 = 0 as u16;
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut reg_setting: *mut cam_sensor_i2c_reg_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_i2c_reg_array);
    let mut addr_type: u32 = 0 as u32;
    let mut data_type: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_free_res: {
        rc = (0 as i32);
        len = (0 as u16);
        buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        if (!(!((*(client)).qup_client).is_null())) {
            { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"cam_qup_i2c_write_burst\0".as_ptr()) as *const u8), (497 as i32), ((b"qup_client is NULL\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((((*(write_setting)).addr_type).wrapping_add((((*(write_setting)).size).wrapping_mul((*(write_setting)).data_type))))) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((((*(write_setting)).addr_type).wrapping_add((((*(write_setting)).size).wrapping_mul((*(write_setting)).data_type))))) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if (!(!(buf).is_null())) {
            { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"cam_qup_i2c_write_burst\0".as_ptr()) as *const u8), (506 as i32), ((b"BUF is NULL\0".as_ptr()) as *const u8));
 };
            return ((12 as i32)).wrapping_neg();
        }
        reg_setting = (*(write_setting)).reg_setting;
        addr_type = (*(write_setting)).addr_type;
        data_type = (*(write_setting)).data_type;
        { if core::hint::unlikely((((((debug_mdl) & ((549755813888 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (39 as i32), (4 as i32), ((b"cam_qup_i2c_write_burst\0".as_ptr()) as *const u8), (515 as i32), ((b"reg addr = 0x%x data type: %d\0".as_ptr()) as *const u8), (*(reg_setting)).reg_addr, data_type);
 };
}
 };
        if ((addr_type) == ((((1 as i32)) as u32))) {
            (*(buf).wrapping_offset(((0 as i32)) as isize)) = (((*(reg_setting)).reg_addr) as u8);
            { if core::hint::unlikely((((((debug_mdl) & ((549755813888 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (39 as i32), (4 as i32), ((b"cam_qup_i2c_write_burst\0".as_ptr()) as *const u8), (518 as i32), ((b"byte %d: 0x%x\0".as_ptr()) as *const u8), ((len) as i32), (((*(buf).wrapping_offset((len) as isize))) as i32));
 };
}
 };
            len = (((1 as i32)) as u16);
        } else {
            if ((addr_type) == ((((2 as i32)) as u32))) {
                (*(buf).wrapping_offset(((0 as i32)) as isize)) = (((((*(reg_setting)).reg_addr) >> (((8 as i32)) as u32))) as u8);
                (*(buf).wrapping_offset(((1 as i32)) as isize)) = (((*(reg_setting)).reg_addr) as u8);
                { if core::hint::unlikely((((((debug_mdl) & ((549755813888 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (39 as i32), (4 as i32), ((b"cam_qup_i2c_write_burst\0".as_ptr()) as *const u8), (523 as i32), ((b"byte %d: 0x%x\0".as_ptr()) as *const u8), ((len) as i32), (((*(buf).wrapping_offset((len) as isize))) as i32));
 };
}
 };
                { if core::hint::unlikely((((((debug_mdl) & ((549755813888 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (39 as i32), (4 as i32), ((b"cam_qup_i2c_write_burst\0".as_ptr()) as *const u8), (524 as i32), ((b"byte %d: 0x%x\0".as_ptr()) as *const u8), ((((len) as i32)).wrapping_add((1 as i32))), (((*(buf).wrapping_offset((((((len) as i32)).wrapping_add((1 as i32)))) as isize))) as i32));
 };
}
 };
                len = (((2 as i32)) as u16);
            } else {
                if ((addr_type) == ((((3 as i32)) as u32))) {
                    (*(buf).wrapping_offset(((0 as i32)) as isize)) = (((((*(reg_setting)).reg_addr) >> (((16 as i32)) as u32))) as u8);
                    (*(buf).wrapping_offset(((1 as i32)) as isize)) = (((((*(reg_setting)).reg_addr) >> (((8 as i32)) as u32))) as u8);
                    (*(buf).wrapping_offset(((2 as i32)) as isize)) = (((*(reg_setting)).reg_addr) as u8);
                    len = (((3 as i32)) as u16);
                } else {
                    if ((addr_type) == ((((4 as i32)) as u32))) {
                        (*(buf).wrapping_offset(((0 as i32)) as isize)) = (((((*(reg_setting)).reg_addr) >> (((24 as i32)) as u32))) as u8);
                        (*(buf).wrapping_offset(((1 as i32)) as isize)) = (((((*(reg_setting)).reg_addr) >> (((16 as i32)) as u32))) as u8);
                        (*(buf).wrapping_offset(((2 as i32)) as isize)) = (((((*(reg_setting)).reg_addr) >> (((8 as i32)) as u32))) as u8);
                        (*(buf).wrapping_offset(((3 as i32)) as isize)) = (((*(reg_setting)).reg_addr) as u8);
                        len = (((4 as i32)) as u16);
                    } else {
                        { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"cam_qup_i2c_write_burst\0".as_ptr()) as *const u8), (538 as i32), ((b"Invalid I2C addr type\0".as_ptr()) as *const u8));
 };
                        rc = ((22 as i32)).wrapping_neg();
                        break '__lbl_free_res;
                    }
                }
            }
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(write_setting)).size))) { break '__kf_loop_1; }
                if ((data_type) == ((((1 as i32)) as u32))) {
                    (*(buf).wrapping_offset((len) as isize)) = (((*(reg_setting)).reg_data) as u8);
                    { if core::hint::unlikely((((((debug_mdl) & ((549755813888 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (39 as i32), (4 as i32), ((b"cam_qup_i2c_write_burst\0".as_ptr()) as *const u8), (547 as i32), ((b"Byte %d: 0x%x\0".as_ptr()) as *const u8), ((len) as i32), (((*(buf).wrapping_offset((len) as isize))) as i32));
 };
}
 };
                    { let __old = len; let __nv = __old.wrapping_add((((1 as i32)) as u16)); len = __nv; __nv };
                } else {
                    if ((data_type) == ((((2 as i32)) as u32))) {
                        (*(buf).wrapping_offset((len) as isize)) = (((((*(reg_setting)).reg_data) >> (((8 as i32)) as u32))) as u8);
                        (*(buf).wrapping_offset((((((len) as i32)).wrapping_add((1 as i32)))) as isize)) = (((*(reg_setting)).reg_data) as u8);
                        { if core::hint::unlikely((((((debug_mdl) & ((549755813888 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (39 as i32), (4 as i32), ((b"cam_qup_i2c_write_burst\0".as_ptr()) as *const u8), (553 as i32), ((b"Byte %d: 0x%x\0".as_ptr()) as *const u8), ((len) as i32), (((*(buf).wrapping_offset((len) as isize))) as i32));
 };
}
 };
                        { if core::hint::unlikely((((((debug_mdl) & ((549755813888 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (39 as i32), (4 as i32), ((b"cam_qup_i2c_write_burst\0".as_ptr()) as *const u8), (555 as i32), ((b"Byte %d: 0x%x\0".as_ptr()) as *const u8), ((((len) as i32)).wrapping_add((1 as i32))), (((*(buf).wrapping_offset((((((len) as i32)).wrapping_add((1 as i32)))) as isize))) as i32));
 };
}
 };
                        { let __old = len; let __nv = __old.wrapping_add((((2 as i32)) as u16)); len = __nv; __nv };
                    } else {
                        if ((data_type) == ((((3 as i32)) as u32))) {
                            (*(buf).wrapping_offset((len) as isize)) = (((((*(reg_setting)).reg_data) >> (((16 as i32)) as u32))) as u8);
                            (*(buf).wrapping_offset((((((len) as i32)).wrapping_add((1 as i32)))) as isize)) = (((((*(reg_setting)).reg_data) >> (((8 as i32)) as u32))) as u8);
                            (*(buf).wrapping_offset((((((len) as i32)).wrapping_add((2 as i32)))) as isize)) = (((*(reg_setting)).reg_data) as u8);
                            { if core::hint::unlikely((((((debug_mdl) & ((549755813888 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (39 as i32), (4 as i32), ((b"cam_qup_i2c_write_burst\0".as_ptr()) as *const u8), (562 as i32), ((b"Byte %d: 0x%x\0".as_ptr()) as *const u8), ((len) as i32), (((*(buf).wrapping_offset((len) as isize))) as i32));
 };
}
 };
                            { if core::hint::unlikely((((((debug_mdl) & ((549755813888 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (39 as i32), (4 as i32), ((b"cam_qup_i2c_write_burst\0".as_ptr()) as *const u8), (564 as i32), ((b"Byte %d: 0x%x\0".as_ptr()) as *const u8), ((((len) as i32)).wrapping_add((1 as i32))), (((*(buf).wrapping_offset((((((len) as i32)).wrapping_add((1 as i32)))) as isize))) as i32));
 };
}
 };
                            { if core::hint::unlikely((((((debug_mdl) & ((549755813888 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (39 as i32), (4 as i32), ((b"cam_qup_i2c_write_burst\0".as_ptr()) as *const u8), (566 as i32), ((b"Byte %d: 0x%x\0".as_ptr()) as *const u8), ((((len) as i32)).wrapping_add((2 as i32))), (((*(buf).wrapping_offset((((((len) as i32)).wrapping_add((2 as i32)))) as isize))) as i32));
 };
}
 };
                            { let __old = len; let __nv = __old.wrapping_add((((3 as i32)) as u16)); len = __nv; __nv };
                        } else {
                            if ((data_type) == ((((4 as i32)) as u32))) {
                                (*(buf).wrapping_offset((len) as isize)) = (((((*(reg_setting)).reg_data) >> (((24 as i32)) as u32))) as u8);
                                (*(buf).wrapping_offset((((((len) as i32)).wrapping_add((1 as i32)))) as isize)) = (((((*(reg_setting)).reg_data) >> (((16 as i32)) as u32))) as u8);
                                (*(buf).wrapping_offset((((((len) as i32)).wrapping_add((2 as i32)))) as isize)) = (((((*(reg_setting)).reg_data) >> (((8 as i32)) as u32))) as u8);
                                (*(buf).wrapping_offset((((((len) as i32)).wrapping_add((3 as i32)))) as isize)) = (((*(reg_setting)).reg_data) as u8);
                                { if core::hint::unlikely((((((debug_mdl) & ((549755813888 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (39 as i32), (4 as i32), ((b"cam_qup_i2c_write_burst\0".as_ptr()) as *const u8), (574 as i32), ((b"Byte %d: 0x%x\0".as_ptr()) as *const u8), ((len) as i32), (((*(buf).wrapping_offset((len) as isize))) as i32));
 };
}
 };
                                { if core::hint::unlikely((((((debug_mdl) & ((549755813888 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (39 as i32), (4 as i32), ((b"cam_qup_i2c_write_burst\0".as_ptr()) as *const u8), (576 as i32), ((b"Byte %d: 0x%x\0".as_ptr()) as *const u8), ((((len) as i32)).wrapping_add((1 as i32))), (((*(buf).wrapping_offset((((((len) as i32)).wrapping_add((1 as i32)))) as isize))) as i32));
 };
}
 };
                                { if core::hint::unlikely((((((debug_mdl) & ((549755813888 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (39 as i32), (4 as i32), ((b"cam_qup_i2c_write_burst\0".as_ptr()) as *const u8), (578 as i32), ((b"Byte %d: 0x%x\0".as_ptr()) as *const u8), ((((len) as i32)).wrapping_add((2 as i32))), (((*(buf).wrapping_offset((((((len) as i32)).wrapping_add((2 as i32)))) as isize))) as i32));
 };
}
 };
                                { if core::hint::unlikely((((((debug_mdl) & ((549755813888 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (39 as i32), (4 as i32), ((b"cam_qup_i2c_write_burst\0".as_ptr()) as *const u8), (580 as i32), ((b"Byte %d: 0x%x\0".as_ptr()) as *const u8), ((((len) as i32)).wrapping_add((3 as i32))), (((*(buf).wrapping_offset((((((len) as i32)).wrapping_add((3 as i32)))) as isize))) as i32));
 };
}
 };
                                { let __old = len; let __nv = __old.wrapping_add((((4 as i32)) as u16)); len = __nv; __nv };
                            } else {
                                { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"cam_qup_i2c_write_burst\0".as_ptr()) as *const u8), (583 as i32), ((b"Invalid Data Type\0".as_ptr()) as *const u8));
 };
                                rc = ((22 as i32)).wrapping_neg();
                                break '__lbl_free_res;
                            }
                        }
                    }
                }
                { let __old = reg_setting; let __nv = (__old).wrapping_offset(1); reg_setting = __nv; __old };
            }
        }
        if ((((len) as u32)) > ((((*(write_setting)).addr_type).wrapping_add((((*(write_setting)).size).wrapping_mul((*(write_setting)).data_type)))))) {
            { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"cam_qup_i2c_write_burst\0".as_ptr()) as *const u8), (594 as i32), ((b"Invalid Length: %u | Expected length: %u\0".as_ptr()) as *const u8), ((len) as i32), (((*(write_setting)).addr_type).wrapping_add((((*(write_setting)).size).wrapping_mul((*(write_setting)).data_type)))));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_free_res;
        }
        rc = cam_qup_i2c_txdata(client, buf, len);
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"cam_qup_i2c_write_burst\0".as_ptr()) as *const u8), (601 as i32), ((b"failed rc: %d\0".as_ptr()) as *const u8), rc);
 };
        }
    } // label: free_res
    kfree(((buf) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 608
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_qup_i2c_write_continuous_table(mut client: *mut camera_io_master, mut write_settings: *mut cam_sensor_i2c_reg_setting, mut cam_sensor_i2c_write_flag: u8) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((!(!(client).is_null()))) || ((!(!(write_settings).is_null())))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((((((*(write_settings)).addr_type) <= ((0 as u32)))) || ((((*(write_settings)).addr_type) >= ((((5 as i32)) as u32)))))) || ((((((*(write_settings)).data_type) <= ((0 as u32)))) || ((((*(write_settings)).data_type) >= ((((5 as i32)) as u32))))))) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((((cam_sensor_i2c_write_flag) as i32)) == ((1 as i32))) {
        rc = cam_qup_i2c_write_burst(client, write_settings);
    } else {
        if ((((cam_sensor_i2c_write_flag) as i32)) == ((2 as i32))) {
            rc = cam_qup_i2c_write_burst(client, write_settings);
        }
    }
    return rc;
}

