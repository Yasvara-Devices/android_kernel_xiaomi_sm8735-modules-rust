// ===========================================================================
// LAYER 1: Module Core Logic — cam_sensor_cci_i2c
// Source: qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_sensor_io/cam_sensor_cci_i2c.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_camera_c1_t15_trace_poll_i2c_compare"]
    fn trace_poll_i2c_compare(data: u32, reg_data: u32);
}

// source line 12
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cci_i2c_read(mut cci_client: *mut cam_sensor_cci_client, mut addr: u32, mut data: *mut u32, mut addr_type: u32, mut data_type: u32, mut is_probing: bool) -> i32 {
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    let mut buf: [u8; 4] = core::mem::zeroed::<[u8; 4]>();
    let mut cci_ctrl: cam_cci_ctrl = core::mem::zeroed::<cam_cci_ctrl>();
    if ((((((((addr_type) <= ((0 as u32)))) || (((addr_type) >= ((((5 as i32)) as u32)))))) || (((data_type) <= ((0 as u32)))))) || (((data_type) >= ((((5 as i32)) as u32))))) {
        return rc;
    }
    (cci_ctrl).is_probing = is_probing;
    (cci_ctrl).cmd = (((5 as i32)) as u32);
    (cci_ctrl).cci_info = cci_client;
    (((cci_ctrl).cfg).cci_i2c_read_cfg).addr = addr;
    (((cci_ctrl).cfg).cci_i2c_read_cfg).addr_type = ((addr_type) as u16);
    (((cci_ctrl).cfg).cci_i2c_read_cfg).data_type = ((data_type) as u16);
    (((cci_ctrl).cfg).cci_i2c_read_cfg).data = (((&raw mut (buf))) as *mut u8);
    (((cci_ctrl).cfg).cci_i2c_read_cfg).num_byte = ((data_type) as u16);
    rc = cam_cci_client_ops((*(cci_client)).cci_subdev, (((3225966295 as u64)) as u32), (((&raw mut (cci_ctrl))) as *mut cam_cci_ctrl));
    if ((rc) < ((0 as i32))) {
        if is_probing {
            { cam_print_log((3 as i32), (39 as i32), (3 as i32), ((b"cam_cci_i2c_read\0".as_ptr()) as *const u8), (40 as i32), ((b"rc = %d\0".as_ptr()) as *const u8), rc);
 };
        } else {
            { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"cam_cci_i2c_read\0".as_ptr()) as *const u8), (42 as i32), ((b"rc = %d\0".as_ptr()) as *const u8), rc);
 };
        }
        return rc;
    }
    rc = (cci_ctrl).status;
    if ((data_type) == ((((1 as i32)) as u32))) {
        (*(data)) = (((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as u32);
    } else {
        if ((data_type) == ((((2 as i32)) as u32))) {
            (*(data)) = (((((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))) | ((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)))) as u32);
        } else {
            if ((data_type) == ((((3 as i32)) as u32))) {
                (*(data)) = (((((((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))) | ((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)))) as u32);
            } else {
                (*(data)) = (((((((((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as i32)) << (((24 as i32)) as u32))) | ((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((1 as i32)) as isize))) as i32)) << (((16 as i32)) as u32))))) | ((((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((2 as i32)) as isize))) as i32)) << (((8 as i32)) as u32))))) | ((((*((((&raw mut (buf))) as *mut u8)).wrapping_offset(((3 as i32)) as isize))) as i32)))) as u32);
            }
        }
    }
    return rc;
}

// source line 60
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_camera_cci_i2c_read_seq(mut cci_client: *mut cam_sensor_cci_client, mut addr: u32, mut data: *mut u8, mut addr_type: u32, mut data_type: u32, mut num_byte: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut i: i32 = 0 as i32;
    let mut cci_ctrl: cam_cci_ctrl = core::mem::zeroed::<cam_cci_ctrl>();
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        rc = ((14 as i32)).wrapping_neg();
        buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        i = (0 as i32);
        if ((((((addr_type) >= ((((5 as i32)) as u32)))) || (((data_type) >= ((((5 as i32)) as u32)))))) || (((num_byte) > ((((20480 as i32)) as u32))))) {
            { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"cam_camera_cci_i2c_read_seq\0".as_ptr()) as *const u8), (75 as i32), ((b"addr_type %d num_byte %d\0".as_ptr()) as *const u8), addr_type, num_byte);
 };
            return rc;
        }
        buf = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc(((num_byte) as u64), (3264 as u32), ((b"cam_camera_cci_i2c_read_seq\0".as_ptr()) as *const u8), (79 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof(((num_byte) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof(((num_byte) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut u8);
        if (!(!(buf).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        (cci_ctrl).cmd = (((5 as i32)) as u32);
        (cci_ctrl).cci_info = cci_client;
        (((cci_ctrl).cfg).cci_i2c_read_cfg).addr = addr;
        (((cci_ctrl).cfg).cci_i2c_read_cfg).addr_type = ((addr_type) as u16);
        (((cci_ctrl).cfg).cci_i2c_read_cfg).data_type = ((data_type) as u16);
        (((cci_ctrl).cfg).cci_i2c_read_cfg).data = buf;
        (((cci_ctrl).cfg).cci_i2c_read_cfg).num_byte = ((num_byte) as u16);
        (cci_ctrl).status = ((14 as i32)).wrapping_neg();
        rc = cam_cci_client_ops((*(cci_client)).cci_subdev, (((3225966295 as u64)) as u32), (((&raw mut (cci_ctrl))) as *mut cam_cci_ctrl));
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"cam_camera_cci_i2c_read_seq\0".as_ptr()) as *const u8), (94 as i32), ((b"CCI config failed rc = %d\0".as_ptr()) as *const u8), rc);
 };
            break '__lbl_end;
        }
        rc = (cci_ctrl).status;
        { if core::hint::unlikely((((((debug_mdl) & ((549755813888 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (39 as i32), (4 as i32), ((b"cam_camera_cci_i2c_read_seq\0".as_ptr()) as *const u8), (98 as i32), ((b"addr = 0x%x, rc = %d\0".as_ptr()) as *const u8), addr, rc);
 };
}
 };
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < (num_byte))) { break '__kf_loop_1; }
                (*(data).wrapping_offset((i) as isize)) = (*(buf).wrapping_offset((i) as isize));
                { if core::hint::unlikely((((((debug_mdl) & ((549755813888 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (39 as i32), (4 as i32), ((b"cam_camera_cci_i2c_read_seq\0".as_ptr()) as *const u8), (101 as i32), ((b"Byte %d: Data: 0x%x\n\0".as_ptr()) as *const u8), i, (((*(data).wrapping_offset((i) as isize))) as i32));
 };
}
 };
            }
        }
    } // label: end
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((buf) as *const core::ffi::c_void)); } } else { { kvfree(((buf) as *const core::ffi::c_void)); } });
    return rc;
    0 as i32
}

// source line 109
unsafe extern "C" fn cam_cci_i2c_write_table_cmd(mut client: *mut camera_io_master, mut write_setting: *mut cam_sensor_i2c_reg_setting, mut cmd: u32) -> i32 {
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    let mut cci_ctrl: cam_cci_ctrl = core::mem::zeroed::<cam_cci_ctrl>();
    if (((!(!(client).is_null()))) || ((!(!(write_setting).is_null())))) {
        return rc;
    }
    if (((((((((*(write_setting)).addr_type) <= ((0 as u32)))) || ((((*(write_setting)).addr_type) >= ((((5 as i32)) as u32)))))) || ((((*(write_setting)).data_type) <= ((0 as u32)))))) || ((((*(write_setting)).data_type) >= ((((5 as i32)) as u32))))) {
        return rc;
    }
    (cci_ctrl).cmd = cmd;
    (cci_ctrl).cci_info = (*(client)).cci_client;
    (((cci_ctrl).cfg).cci_i2c_write_cfg).reg_setting = (*(write_setting)).reg_setting;
    (((cci_ctrl).cfg).cci_i2c_write_cfg).data_type = (*(write_setting)).data_type;
    (((cci_ctrl).cfg).cci_i2c_write_cfg).addr_type = (*(write_setting)).addr_type;
    (((cci_ctrl).cfg).cci_i2c_write_cfg).size = (*(write_setting)).size;
    rc = cam_cci_client_ops((*((*(client)).cci_client)).cci_subdev, (((3225966295 as u64)) as u32), (((&raw mut (cci_ctrl))) as *mut cam_cci_ctrl));
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"cam_cci_i2c_write_table_cmd\0".as_ptr()) as *const u8), (136 as i32), ((b"Failed rc = %d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    rc = (cci_ctrl).status;
    if (((((*(write_setting)).delay) as i32)) > ((20 as i32))) {
        msleep((((*(write_setting)).delay) as u32));
    } else {
        if ((*(write_setting)).delay) != 0 {
            usleep_range((((((((*(write_setting)).delay) as i32)).wrapping_mul((1000 as i32)))) as u64), (((((((((*(write_setting)).delay) as i32)).wrapping_mul((1000 as i32)))).wrapping_add((1000 as i32)))) as u64));
        }
    }
    return rc;
}

// source line 150
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cci_i2c_write_table(mut client: *mut camera_io_master, mut write_setting: *mut cam_sensor_i2c_reg_setting) -> i32 {
    return cam_cci_i2c_write_table_cmd(client, write_setting, (((6 as i32)) as u32));
}

// source line 158
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cci_i2c_write_continuous_table(mut client: *mut camera_io_master, mut write_setting: *mut cam_sensor_i2c_reg_setting, mut cam_sensor_i2c_write_flag: u8) -> i32 {
    let mut rc: i32 = (0 as i32);
    if ((((cam_sensor_i2c_write_flag) as i32)) == ((1 as i32))) {
        rc = cam_cci_i2c_write_table_cmd(client, write_setting, (((8 as i32)) as u32));
    } else {
        if ((((cam_sensor_i2c_write_flag) as i32)) == ((2 as i32))) {
            rc = cam_cci_i2c_write_table_cmd(client, write_setting, (((7 as i32)) as u32));
        }
    }
    return rc;
}

// source line 175
unsafe extern "C" fn cam_cci_i2c_compare(mut client: *mut cam_sensor_cci_client, mut addr: u32, mut data: u16, mut data_mask: u16, mut data_type: u32, mut addr_type: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut reg_data: u32 = (0 as u32);
    rc = cam_cci_i2c_read(client, addr, (((&raw mut (reg_data))) as *mut u32), addr_type, data_type, ((0 as i32)) != 0);
    if ((rc) < ((0 as i32))) {
        return rc;
    }
    reg_data = ((reg_data) & ((((65535 as i32)) as u32)));
    trace_poll_i2c_compare(((data) as u32), ((reg_data) & ((((!(((data_mask) as i32)))) as u32))));
    if ((((data) as u32)) == (((reg_data) & ((((!(((data_mask) as i32)))) as u32))))) {
        return (0 as i32);
    } else {
        { cam_print_log((3 as i32), (39 as i32), (2 as i32), ((b"cam_cci_i2c_compare\0".as_ptr()) as *const u8), (197 as i32), ((b"mismatch: reg_data 0x%x: data: 0x%x, data_mask: 0x%x\0".as_ptr()) as *const u8), reg_data, ((data) as i32), ((data_mask) as i32));
 };
        return (1 as i32);
    }
    0 as i32
}

// source line 202
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cci_i2c_poll(mut client: *mut cam_sensor_cci_client, mut addr: u32, mut data: u16, mut data_mask: u16, mut data_type: u32, mut addr_type: u32, mut delay_ms: u32) -> i32 {
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    let mut i: i32 = (0 as i32);
    { if core::hint::unlikely((((((debug_mdl) & ((549755813888 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (39 as i32), (4 as i32), ((b"cam_cci_i2c_poll\0".as_ptr()) as *const u8), (212 as i32), ((b"addr: 0x%x data: 0x%x dt: %d\0".as_ptr()) as *const u8), addr, ((data) as i32), data_type);
 };
}
 };
    if ((delay_ms) > ((((100 as i32)) as u32))) {
        { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"cam_cci_i2c_poll\0".as_ptr()) as *const u8), (216 as i32), ((b"invalid delay = %d max_delay = %d\0".as_ptr()) as *const u8), delay_ms, (100 as i32));
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (delay_ms))) { break '__kf_loop_1; }
            rc = cam_cci_i2c_compare(client, addr, data, data_mask, data_type, addr_type);
            if (!((rc) != 0)) {
                return rc;
            }
            usleep_range((((1000 as i32)) as u64), (((1010 as i32)) as u64));
        }
    }
    if ((rc) == ((1 as i32))) {
        { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"cam_cci_i2c_poll\0".as_ptr()) as *const u8), (230 as i32), ((b"poll failed rc=%d(non-fatal)\0".as_ptr()) as *const u8), rc);
 };
    }
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"cam_cci_i2c_poll\0".as_ptr()) as *const u8), (233 as i32), ((b"poll failed rc=%d\0".as_ptr()) as *const u8), rc);
 };
    }
    return rc;
}

// source line 238
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sensor_cci_i2c_util(mut cci_client: *mut cam_sensor_cci_client, mut cci_cmd: u16) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut cci_ctrl: cam_cci_ctrl = core::mem::zeroed::<cam_cci_ctrl>();
    (cci_ctrl).cmd = ((cci_cmd) as u32);
    (cci_ctrl).cci_info = cci_client;
    rc = cam_cci_client_ops((*(cci_client)).cci_subdev, (((3225966295 as u64)) as u32), (((&raw mut (cci_ctrl))) as *mut cam_cci_ctrl));
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (39 as i32), (1 as i32), ((b"cam_sensor_cci_i2c_util\0".as_ptr()) as *const u8), (249 as i32), ((b"Failed rc = %d\0".as_ptr()) as *const u8), rc);
 };
        return rc;
    }
    return (cci_ctrl).status;
}

