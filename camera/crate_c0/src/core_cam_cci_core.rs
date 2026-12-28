// ===========================================================================
// LAYER 1: Module Core Logic — cam_cci_core
// Source: qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_cci/cam_cci_core.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_camera_c0_t112_trace_cam_cci_burst"]
    fn trace_cam_cci_burst(idx: i32, m: i32, q: i32, msg: *const u8, val: u32);
}

core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_cci_dump_registers: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_cci_dump_registers ; .previous");

// source line 16
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cci_cmds_dump(mut cci_dev: *mut cci_device, mut master: u32, mut queue: u32) {
    let mut read_val: u32 = 0 as u32;
    let mut reg_offset: u32 = 0 as u32;
    let mut start: u32 = 0 as u32;
    let mut end: u32 = 0 as u32;
    let mut idx: u32 = 0 as u32;
    start = ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).cci_write_cmds_pos_start;
    end = { let __a: u32 = ((((((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).cci_write_cmds_pos_current).wrapping_add((((128 as i32)) as u32)))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((128 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
    end = (if ((start) < (end)) { end } else { ((end).wrapping_add((((128 as i32)) as u32))) });
    reg_offset = ((((master).wrapping_mul((((512 as i32)) as u32)))).wrapping_add(((queue).wrapping_mul((((256 as i32)) as u32)))));
    read_val = cam_io_r_mb(((((((((*((((&raw mut ((*(cci_dev)).soc_info).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base) as *mut u8).wrapping_offset(((776 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((reg_offset) as isize) as *mut core::ffi::c_void));
    { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_cmds_dump\0".as_ptr()) as *const u8), (35 as i32), ((b"CCI error on cmd 0x%x\0".as_ptr()) as *const u8), read_val);
 };
    {
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = start; let __nv = (__old).wrapping_add(1); start = __nv; __old }; }
            if !(((start) <= (end))) { break '__kf_loop_1; }
            idx = { let __a: u32 = start; let __b: u32 = (((128 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
            { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_cmds_dump\0".as_ptr()) as *const u8), (40 as i32), ((b"cmd snapshot idx[%d] cmd = 0x%x\0".as_ptr()) as *const u8), idx, (*(((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).cci_write_cmds).wrapping_offset((idx) as isize)));
 };
            (*(((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).cci_write_cmds).wrapping_offset((idx) as isize)) = (0 as u32);
        }
    }
}

// source line 45
#[inline(always)]
unsafe extern "C" fn cam_cci_cmds_dump_update_pos(mut cci_dev: *mut cci_device, mut master: u32) {
    ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).cci_write_cmds_pos_start = ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).cci_write_cmds_pos_current;
}

// source line 52
unsafe extern "C" fn cam_cci_cmds_snapshot(mut cci_dev: *mut cci_device, mut cmd: u32, mut master: u32) {
    let mut current_write_pos: *mut u32 = (((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).cci_write_cmds_pos_current)) as *mut u32);
    { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_cmds_snapshot\0".as_ptr()) as *const u8), (58 as i32), ((b"current_write_pos = %d, current val = 0x%x\0".as_ptr()) as *const u8), (*(current_write_pos)), cmd);
 };
}
 };
    (*(((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).cci_write_cmds).wrapping_offset(((*(current_write_pos))) as isize)) = cmd;
    (*(current_write_pos)) = { let __a: u32 = (((*(current_write_pos))).wrapping_add((((1 as i32)) as u32))); let __b: u32 = (((128 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a % __b };
}

// source line 67
unsafe extern "C" fn cam_cci_convert_type_to_num_bytes(mut r#type: u32) -> i32 {
    let mut num_bytes: i32 = 0 as i32;
    match ((r#type) as i128) {
        1 => '__kf_sw_1: {
            num_bytes = (1 as i32);
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            num_bytes = (2 as i32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            num_bytes = (3 as i32);
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            num_bytes = (4 as i32);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_convert_type_to_num_bytes\0".as_ptr()) as *const u8), (86 as i32), ((b"Wrong Sensor I2c Type: %d\0".as_ptr()) as *const u8), r#type);
 };
            num_bytes = (0 as i32);
            break '__kf_sw_1;
        },
    }
    return num_bytes;
}

// source line 93
unsafe extern "C" fn cam_cci_flush_queue(mut cci_dev: *mut cci_device, mut master: u32) {
    let mut rc: i32 = (0 as i32);
    let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*(cci_dev)).soc_info)) as *mut cam_hw_soc_info);
    let mut base: *mut core::ffi::c_void = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    cam_io_w_mb((((((1 as i32)) << ((master) as u32))) as u32), (((base) as *mut u8).wrapping_offset(((52 as i32)) as isize) as *mut core::ffi::c_void));
    if (!((((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).status) != 0)) {
        reinit_completion((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).reset_complete)) as *mut completion));
    }
    if (!((cam_common_wait_for_completion_timeout((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).reset_complete)) as *mut completion), msecs_to_jiffies((((1500 as i32)) as u32)))) != 0)) {
        { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_flush_queue\0".as_ptr()) as *const u8), (110 as i32), ((b"CCI%d_I2C_M%d wait timeout for reset complete\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master);
 };
}
 };
        ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).reset_pending = (((1 as i32)) as u8);
        ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).status = (0 as i32);
        if ((master) == ((0 as u32))) {
            cam_io_w_mb((((1009 as i32)) as u32), (((base) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void));
        } else {
            cam_io_w_mb((((258049 as i32)) as u32), (((base) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void));
        }
        if (!((cam_common_wait_for_completion_timeout((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).reset_complete)) as *mut completion), msecs_to_jiffies((((1500 as i32)) as u32)))) != 0)) {
            rc = ((22 as i32)).wrapping_neg();
            { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_flush_queue\0".as_ptr()) as *const u8), (131 as i32), ((b"CCI%d_I2C_M%d Retry:: wait timeout for reset complete\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master);
 };
        }
        ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).status = (0 as i32);
    }
    if (!((rc) != 0)) {
        { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_flush_queue\0".as_ptr()) as *const u8), (139 as i32), ((b"CCI%d_I2C_M%d Success: Reset complete\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master);
 };
}
 };
    }
}

// source line 142
unsafe extern "C" fn cam_cci_validate_queue(mut cci_dev: *mut cci_device, mut len: u32, mut master: u32, mut queue: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut read_val: u32 = (0 as u32);
    let mut reg_offset: u32 = ((((master).wrapping_mul((((512 as i32)) as u32)))).wrapping_add(((queue).wrapping_mul((((256 as i32)) as u32)))));
    let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*(cci_dev)).soc_info)) as *mut cam_hw_soc_info);
    let mut base: *mut core::ffi::c_void = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    let mut flags: u64 = 0 as u64;
    read_val = cam_io_r_mb(((((((base) as *mut u8).wrapping_offset(((772 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((reg_offset) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_validate_queue\0".as_ptr()) as *const u8), (160 as i32), ((b"CCI%d_I2C_M%d_Q%d_CUR_WORD_CNT_ADDR %d len %d max %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, read_val, len, ((*((((((((&raw mut (*(cci_dev)).cci_i2c_queue_info)) as *mut [cam_cci_i2c_queue_info; 2])).wrapping_offset((master) as isize))) as *mut cam_cci_i2c_queue_info)).wrapping_offset((queue) as isize))).max_queue_size);
 };
}
 };
    if ((((((read_val).wrapping_add(len))).wrapping_add((((1 as i32)) as u32)))) > (((*((((((((&raw mut (*(cci_dev)).cci_i2c_queue_info)) as *mut [cam_cci_i2c_queue_info; 2])).wrapping_offset((master) as isize))) as *mut cam_cci_i2c_queue_info)).wrapping_offset((queue) as isize))).max_queue_size)) {
        let mut reg_val: u32 = (0 as u32);
        let mut report_id: u32 = ((*((((((((&raw mut (*(cci_dev)).cci_i2c_queue_info)) as *mut [cam_cci_i2c_queue_info; 2])).wrapping_offset((master) as isize))) as *mut cam_cci_i2c_queue_info)).wrapping_offset((queue) as isize))).report_id;
        let mut report_val: u32 = (((((776 as i32)) as u32)) | (((report_id) << (((4 as i32)) as u32))));
        { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_validate_queue\0".as_ptr()) as *const u8), (170 as i32), ((b"CCI%d_I2C_M%d_Q%d_REPORT_CMD\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue);
 };
}
 };
        cam_io_w_mb(report_val, ((((((base) as *mut u8).wrapping_offset(((784 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((reg_offset) as isize) as *mut core::ffi::c_void));
        { let __old = read_val; let __nv = (__old).wrapping_add(1); read_val = __nv; __old };
        { let __lp = ((&raw mut ((*((((((((&raw mut (*(cci_dev)).cci_i2c_queue_info)) as *mut [cam_cci_i2c_queue_info; 2])).wrapping_offset((master) as isize))) as *mut cam_cci_i2c_queue_info)).wrapping_offset((queue) as isize))).report_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        if ((((*((((((((&raw mut (*(cci_dev)).cci_i2c_queue_info)) as *mut [cam_cci_i2c_queue_info; 2])).wrapping_offset((master) as isize))) as *mut cam_cci_i2c_queue_info)).wrapping_offset((queue) as isize))).report_id) == ((((16 as i32)) as u32))) {
            ((*((((((((&raw mut (*(cci_dev)).cci_i2c_queue_info)) as *mut [cam_cci_i2c_queue_info; 2])).wrapping_offset((master) as isize))) as *mut cam_cci_i2c_queue_info)).wrapping_offset((queue) as isize))).report_id = (0 as u32);
        }
        { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_validate_queue\0".as_ptr()) as *const u8), (181 as i32), ((b"CCI%d_I2C_M%d_Q%d_EXEC_WORD_CNT_ADDR %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, read_val);
 };
}
 };
        cam_io_w_mb(read_val, ((((((base) as *mut u8).wrapping_offset(((768 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((reg_offset) as isize) as *mut core::ffi::c_void));
        reg_val = (((((1 as i32)) << ((((((master).wrapping_mul((((2 as i32)) as u32)))).wrapping_add(queue))) as u32))) as u32);
        { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_validate_queue\0".as_ptr()) as *const u8), (185 as i32), ((b"CCI%d_I2C_M%d_Q%d_START_ADDR\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue);
 };
}
 };
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).lock_q)) as *mut spinlock)).wrapping_offset((queue) as isize))) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        atomic_set((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).done_pending)) as *mut atomic_t)).wrapping_offset((queue) as isize))) as *mut atomic_t), (1 as i32));
        cam_io_w_mb(reg_val, (((base) as *mut u8).wrapping_offset(((8 as i32)) as isize) as *mut core::ffi::c_void));
        atomic_set((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).q_free)) as *mut atomic_t)).wrapping_offset((queue) as isize))) as *mut atomic_t), (1 as i32));
        spin_unlock_irqrestore((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).lock_q)) as *mut spinlock)).wrapping_offset((queue) as isize))) as *mut spinlock), flags);
        if (!((cam_common_wait_for_completion_timeout((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).report_q)) as *mut completion)).wrapping_offset((queue) as isize))) as *mut completion), msecs_to_jiffies((((1500 as i32)) as u32)))) != 0)) {
            { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_validate_queue\0".as_ptr()) as *const u8), (200 as i32), ((b"CCI%d_I2C_M%d_Q%d wait timeout, rc:%d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, rc);
 };
            cam_cci_cmds_dump(cci_dev, master, queue);
            cam_cci_cmds_dump_update_pos(cci_dev, master);
            cam_cci_flush_queue(cci_dev, master);
            return ((22 as i32)).wrapping_neg();
        }
        cam_cci_cmds_dump_update_pos(cci_dev, master);
        rc = ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).status;
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_validate_queue\0".as_ptr()) as *const u8), (214 as i32), ((b"CCI%d_I2C_M%d_Q%d is in error state\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue);
 };
            ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).status = (0 as i32);
        }
    }
    return rc;
}

// source line 222
unsafe extern "C" fn cam_cci_write_i2c_queue(mut cci_dev: *mut cci_device, mut val: u32, mut master: u32, mut queue: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut reg_offset: u32 = ((((master).wrapping_mul((((512 as i32)) as u32)))).wrapping_add(((queue).wrapping_mul((((256 as i32)) as u32)))));
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    if (!(!(cci_dev).is_null())) {
        { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_write_i2c_queue\0".as_ptr()) as *const u8), (233 as i32), ((b"cci_dev NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    soc_info = (((&raw mut (*(cci_dev)).soc_info)) as *mut cam_hw_soc_info);
    base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    rc = cam_cci_validate_queue(cci_dev, (((1 as i32)) as u32), master, queue);
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_write_i2c_queue\0".as_ptr()) as *const u8), (244 as i32), ((b"CCI%d_I2C_M%d_Q%d Failed to validate:: rc: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, rc);
 };
        return rc;
    }
    { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_write_i2c_queue\0".as_ptr()) as *const u8), (250 as i32), ((b"CCI%d_I2C_M%d_Q%d_LOAD_DATA_ADDR:val 0x%x:0x%x \0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, (((((784 as i32)) as u32)).wrapping_add(reg_offset)), val);
 };
}
 };
    cam_io_w_mb(val, ((((((base) as *mut u8).wrapping_offset(((784 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((reg_offset) as isize) as *mut core::ffi::c_void));
    return rc;
}

// source line 257
unsafe extern "C" fn cam_cci_lock_queue(mut cci_dev: *mut cci_device, mut master: u32, mut queue: u32, mut en: u32) {
    let mut val: u32 = (0 as u32);
    let mut read_val: u32 = (0 as u32);
    let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*(cci_dev)).soc_info)) as *mut cam_hw_soc_info);
    let mut base: *mut core::ffi::c_void = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    let mut reg_offset: u32 = ((((master).wrapping_mul((((512 as i32)) as u32)))).wrapping_add(((queue).wrapping_mul((((256 as i32)) as u32)))));
    if ((queue) != ((0 as u32))) {
        return;
    }
    val = (((if (en) != 0 { (6 as i32) } else { (7 as i32) })) as u32);
    { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_lock_queue\0".as_ptr()) as *const u8), (278 as i32), ((b"CCI%d_I2C_M%d_Q%d_LOAD_DATA_ADDR:val 0x%x:0x%x \0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, (((((784 as i32)) as u32)).wrapping_add(reg_offset)), val);
 };
}
 };
    cam_io_w_mb(val, ((((((base) as *mut u8).wrapping_offset(((784 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((reg_offset) as isize) as *mut core::ffi::c_void));
    if (((((*((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).is_burst_enable)) as *mut bool)).wrapping_offset((queue) as isize))) as i32)) == ((1 as i32))) {
        { let __lp = ((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).num_words_exec)) as *mut u32)).wrapping_offset((queue) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        read_val = (*((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).num_words_exec)) as *mut u32)).wrapping_offset((queue) as isize));
    } else {
        read_val = cam_io_r_mb(((((((base) as *mut u8).wrapping_offset(((772 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((reg_offset) as isize) as *mut core::ffi::c_void));
    }
    { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_lock_queue\0".as_ptr()) as *const u8), (291 as i32), ((b"CCI%d_I2C_M%d_Q%d_EXEC_WORD_CNT_ADDR %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, read_val);
 };
}
 };
    cam_io_w_mb(read_val, ((((((base) as *mut u8).wrapping_offset(((768 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((reg_offset) as isize) as *mut core::ffi::c_void));
}

// source line 296
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cci_dump_registers(mut cci_dev: *mut cci_device, mut master: u32, mut queue: u32) {
    let mut dump_en: u32 = (0 as u32);
    let mut read_val: u32 = (0 as u32);
    let mut i: u32 = (0 as u32);
    let mut reg_offset: u32 = (0 as u32);
    let mut base: *mut core::ffi::c_void = ((*((((&raw mut ((*(cci_dev)).soc_info).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    dump_en = (((*(cci_dev)).dump_en) as u32);
    if (((!((((((dump_en) as u64)) & ((2 as u64)))) != 0))) && ((!((((((dump_en) as u64)) & ((4 as u64)))) != 0)))) {
        { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_dump_registers\0".as_ptr()) as *const u8), (310 as i32), ((b"CCI%d_I2C_M%d_Q%d Nack and Timeout dump is not enabled\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue);
 };
}
 };
        return;
    }
    { cam_print_log((3 as i32), (14 as i32), (3 as i32), ((b"cam_cci_dump_registers\0".as_ptr()) as *const u8), (315 as i32), ((b"**** CCI%d_I2C_M%d_Q%d register dump ****\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue);
 };
    { cam_print_log((3 as i32), (14 as i32), (3 as i32), ((b"cam_cci_dump_registers\0".as_ptr()) as *const u8), (318 as i32), ((b"**** CCI TOP Registers ****\0".as_ptr()) as *const u8));
 };
    {
        i = (0 as u32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((14 as i32)) as u32)))) { break '__kf_loop_1; }
            reg_offset = (((0 as u32)).wrapping_add(((i).wrapping_mul((((4 as i32)) as u32)))));
            read_val = cam_io_r_mb((((base) as *mut u8).wrapping_offset((reg_offset) as isize) as *mut core::ffi::c_void));
            { cam_print_log((3 as i32), (14 as i32), (3 as i32), ((b"cam_cci_dump_registers\0".as_ptr()) as *const u8), (323 as i32), ((b"offset = 0x%X value = 0x%X\0".as_ptr()) as *const u8), reg_offset, read_val);
 };
        }
    }
    { cam_print_log((3 as i32), (14 as i32), (3 as i32), ((b"cam_cci_dump_registers\0".as_ptr()) as *const u8), (328 as i32), ((b"**** CCI%d_I2C_M%d Registers ****\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master);
 };
    {
        i = (0 as u32);
        let mut __kf_first_2: bool = true;
        '__kf_loop_2: loop {
            if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((9 as i32)) as u32)))) { break '__kf_loop_2; }
            if ((((i).wrapping_mul((((4 as i32)) as u32)))) == ((((24 as i32)) as u32))) {
                continue '__kf_loop_2;
            }
            reg_offset = (((((((256 as i32)) as u32)).wrapping_add(((master).wrapping_mul((((256 as i32)) as u32)))))).wrapping_add(((i).wrapping_mul((((4 as i32)) as u32)))));
            read_val = cam_io_r_mb((((base) as *mut u8).wrapping_offset((reg_offset) as isize) as *mut core::ffi::c_void));
            { cam_print_log((3 as i32), (14 as i32), (3 as i32), ((b"cam_cci_dump_registers\0".as_ptr()) as *const u8), (336 as i32), ((b"offset = 0x%X value = 0x%X\0".as_ptr()) as *const u8), reg_offset, read_val);
 };
        }
    }
    { cam_print_log((3 as i32), (14 as i32), (3 as i32), ((b"cam_cci_dump_registers\0".as_ptr()) as *const u8), (341 as i32), ((b" **** CCI%d_I2C_M%d_Q%d Registers ****\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue);
 };
    {
        i = (0 as u32);
        let mut __kf_first_3: bool = true;
        '__kf_loop_3: loop {
            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((7 as i32)) as u32)))) { break '__kf_loop_3; }
            reg_offset = (((((((((768 as i32)) as u32)).wrapping_add(((master).wrapping_mul((((512 as i32)) as u32)))))).wrapping_add(((queue).wrapping_mul((((256 as i32)) as u32)))))).wrapping_add(((i).wrapping_mul((((4 as i32)) as u32)))));
            read_val = cam_io_r_mb((((base) as *mut u8).wrapping_offset((reg_offset) as isize) as *mut core::ffi::c_void));
            { cam_print_log((3 as i32), (14 as i32), (3 as i32), ((b"cam_cci_dump_registers\0".as_ptr()) as *const u8), (347 as i32), ((b"offset = 0x%X value = 0x%X\0".as_ptr()) as *const u8), reg_offset, read_val);
 };
        }
    }
    { cam_print_log((3 as i32), (14 as i32), (3 as i32), ((b"cam_cci_dump_registers\0".as_ptr()) as *const u8), (351 as i32), ((b" ****CCI Interrupt Registers****\0".as_ptr()) as *const u8));
 };
    {
        i = (0 as u32);
        let mut __kf_first_4: bool = true;
        '__kf_loop_4: loop {
            if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((((7 as i32)) as u32)))) { break '__kf_loop_4; }
            reg_offset = (((((3072 as i32)) as u32)).wrapping_add(((i).wrapping_mul((((4 as i32)) as u32)))));
            read_val = cam_io_r_mb((((base) as *mut u8).wrapping_offset((reg_offset) as isize) as *mut core::ffi::c_void));
            { cam_print_log((3 as i32), (14 as i32), (3 as i32), ((b"cam_cci_dump_registers\0".as_ptr()) as *const u8), (356 as i32), ((b"offset = 0x%X value = 0x%X\0".as_ptr()) as *const u8), reg_offset, read_val);
 };
        }
    }
}

// source line 361
unsafe extern "C" fn cam_cci_wait(mut cci_dev: *mut cci_device, mut master: u32, mut queue: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(cci_dev).is_null())) {
        { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_wait\0".as_ptr()) as *const u8), (368 as i32), ((b"cci_dev pointer is NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!((cam_common_wait_for_completion_timeout((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).report_q)) as *mut completion)).wrapping_offset((queue) as isize))) as *mut completion), msecs_to_jiffies((((1500 as i32)) as u32)))) != 0)) {
        cam_cci_dump_registers(cci_dev, master, queue);
        { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_wait\0".as_ptr()) as *const u8), (379 as i32), ((b"CCI%d_I2C_M%d_Q%d wait timeout, rc: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, rc);
 };
        rc = ((110 as i32)).wrapping_neg();
        cam_cci_cmds_dump(cci_dev, master, queue);
        cam_cci_cmds_dump_update_pos(cci_dev, master);
        cam_cci_flush_queue(cci_dev, master);
        { cam_print_log((3 as i32), (14 as i32), (3 as i32), ((b"cam_cci_wait\0".as_ptr()) as *const u8), (390 as i32), ((b"CCI%d_I2C_M%d_Q%d dump register after reset\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue);
 };
        cam_cci_dump_registers(cci_dev, master, queue);
        return rc;
    }
    cam_cci_cmds_dump_update_pos(cci_dev, master);
    rc = ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).status;
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_wait\0".as_ptr()) as *const u8), (401 as i32), ((b"CCI%d_I2C_M%d_Q% is in error state\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue);
 };
        ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).status = (0 as i32);
        return rc;
    }
    return (0 as i32);
}

// source line 409
unsafe extern "C" fn cam_cci_load_report_cmd(mut cci_dev: *mut cci_device, mut master: u32, mut queue: u32) {
    let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*(cci_dev)).soc_info)) as *mut cam_hw_soc_info);
    let mut base: *mut core::ffi::c_void = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    let mut reg_offset: u32 = ((((master).wrapping_mul((((512 as i32)) as u32)))).wrapping_add(((queue).wrapping_mul((((256 as i32)) as u32)))));
    let mut read_val: u32 = cam_io_r_mb(((((((base) as *mut u8).wrapping_offset(((772 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((reg_offset) as isize) as *mut core::ffi::c_void));
    let mut report_id: u32 = ((*((((((((&raw mut (*(cci_dev)).cci_i2c_queue_info)) as *mut [cam_cci_i2c_queue_info; 2])).wrapping_offset((master) as isize))) as *mut cam_cci_i2c_queue_info)).wrapping_offset((queue) as isize))).report_id;
    let mut report_val: u32 = (((((776 as i32)) as u32)) | (((report_id) << (((4 as i32)) as u32))));
    { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_load_report_cmd\0".as_ptr()) as *const u8), (427 as i32), ((b"CCI%d_I2C_M%d_Q%d_REPORT_CMD curr_w_cnt: %d report_id %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, read_val, report_id);
 };
}
 };
    cam_io_w_mb(report_val, ((((((base) as *mut u8).wrapping_offset(((784 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((reg_offset) as isize) as *mut core::ffi::c_void));
    if (((((*((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).is_burst_enable)) as *mut bool)).wrapping_offset((queue) as isize))) as i32)) == ((1 as i32))) {
        { let __lp = ((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).num_words_exec)) as *mut u32)).wrapping_offset((queue) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        read_val = (*((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).num_words_exec)) as *mut u32)).wrapping_offset((queue) as isize));
    } else {
        { let __old = read_val; let __nv = (__old).wrapping_add(1); read_val = __nv; __old };
    }
    { let __lp = ((&raw mut ((*((((((((&raw mut (*(cci_dev)).cci_i2c_queue_info)) as *mut [cam_cci_i2c_queue_info; 2])).wrapping_offset((master) as isize))) as *mut cam_cci_i2c_queue_info)).wrapping_offset((queue) as isize))).report_id)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    if ((((*((((((((&raw mut (*(cci_dev)).cci_i2c_queue_info)) as *mut [cam_cci_i2c_queue_info; 2])).wrapping_offset((master) as isize))) as *mut cam_cci_i2c_queue_info)).wrapping_offset((queue) as isize))).report_id) == ((((16 as i32)) as u32))) {
        ((*((((((((&raw mut (*(cci_dev)).cci_i2c_queue_info)) as *mut [cam_cci_i2c_queue_info; 2])).wrapping_offset((master) as isize))) as *mut cam_cci_i2c_queue_info)).wrapping_offset((queue) as isize))).report_id = (0 as u32);
    }
    { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_load_report_cmd\0".as_ptr()) as *const u8), (443 as i32), ((b"CCI%d_I2C_M%d_Q%d_EXEC_WORD_CNT_ADDR %d (ReadValue: %u)\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, read_val, cam_io_r_mb(((((((base) as *mut u8).wrapping_offset(((768 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((reg_offset) as isize) as *mut core::ffi::c_void)));
 };
}
 };
    cam_io_w_mb(read_val, ((((((base) as *mut u8).wrapping_offset(((768 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((reg_offset) as isize) as *mut core::ffi::c_void));
}

// source line 448
unsafe extern "C" fn cam_cci_wait_report_cmd(mut cci_dev: *mut cci_device, mut master: u32, mut queue: u32) -> i32 {
    let mut flags: u64 = 0 as u64;
    let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*(cci_dev)).soc_info)) as *mut cam_hw_soc_info);
    let mut base: *mut core::ffi::c_void = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    let mut reg_val: u32 = (((((1 as i32)) << ((((((master).wrapping_mul((((2 as i32)) as u32)))).wrapping_add(queue))) as u32))) as u32);
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).lock_q)) as *mut spinlock)).wrapping_offset((queue) as isize))) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    atomic_set((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).q_free)) as *mut atomic_t)).wrapping_offset((queue) as isize))) as *mut atomic_t), (1 as i32));
    atomic_set((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).done_pending)) as *mut atomic_t)).wrapping_offset((queue) as isize))) as *mut atomic_t), (1 as i32));
    spin_unlock_irqrestore((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).lock_q)) as *mut spinlock)).wrapping_offset((queue) as isize))) as *mut spinlock), flags);
    cam_io_w_mb(reg_val, (((base) as *mut u8).wrapping_offset(((8 as i32)) as isize) as *mut core::ffi::c_void));
    return cam_cci_wait(cci_dev, master, queue);
}

// source line 470
unsafe extern "C" fn cam_cci_transfer_end(mut cci_dev: *mut cci_device, mut master: u32, mut queue: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut flags: u64 = 0 as u64;
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).lock_q)) as *mut spinlock)).wrapping_offset((queue) as isize))) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if ((atomic_read((((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).q_free)) as *mut atomic_t)).wrapping_offset((queue) as isize))) as *mut atomic_t)) as *const atomic_t))) == ((0 as i32))) {
        spin_unlock_irqrestore((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).lock_q)) as *mut spinlock)).wrapping_offset((queue) as isize))) as *mut spinlock), flags);
        cam_cci_load_report_cmd(cci_dev, master, queue);
        cam_cci_lock_queue(cci_dev, master, queue, (0 as u32));
        rc = cam_cci_wait_report_cmd(cci_dev, master, queue);
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_transfer_end\0".as_ptr()) as *const u8), (489 as i32), ((b"CCI%d_I2C_M%d_Q%d Failed for wait_report_cmd for rc: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, rc);
 };
            return rc;
        }
    } else {
        atomic_set((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).done_pending)) as *mut atomic_t)).wrapping_offset((queue) as isize))) as *mut atomic_t), (1 as i32));
        spin_unlock_irqrestore((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).lock_q)) as *mut spinlock)).wrapping_offset((queue) as isize))) as *mut spinlock), flags);
        rc = cam_cci_wait(cci_dev, master, queue);
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_transfer_end\0".as_ptr()) as *const u8), (502 as i32), ((b"CCI%d_I2C_M%d_Q%d Failed with cci_wait for rc: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, rc);
 };
            return rc;
        }
        cam_cci_load_report_cmd(cci_dev, master, queue);
        cam_cci_lock_queue(cci_dev, master, queue, (0 as u32));
        rc = cam_cci_wait_report_cmd(cci_dev, master, queue);
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_transfer_end\0".as_ptr()) as *const u8), (512 as i32), ((b"CCI%d_I2C_M%d_Q%d Failed in wait_report_cmd for rc: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, rc);
 };
            return rc;
        }
    }
    return rc;
}

// source line 520
unsafe extern "C" fn cam_cci_get_queue_free_size(mut cci_dev: *mut cci_device, mut master: u32, mut queue: u32) -> i32 {
    let mut read_val: u32 = (0 as u32);
    let mut reg_offset: u32 = ((((master).wrapping_mul((((512 as i32)) as u32)))).wrapping_add(((queue).wrapping_mul((((256 as i32)) as u32)))));
    let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*(cci_dev)).soc_info)) as *mut cam_hw_soc_info);
    let mut base: *mut core::ffi::c_void = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    read_val = cam_io_r_mb(((((((base) as *mut u8).wrapping_offset(((772 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((reg_offset) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_get_queue_free_size\0".as_ptr()) as *const u8), (534 as i32), ((b"CCI%d_I2C_M%d_Q%d_CUR_WORD_CNT_ADDR %d max %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, read_val, ((*((((((((&raw mut (*(cci_dev)).cci_i2c_queue_info)) as *mut [cam_cci_i2c_queue_info; 2])).wrapping_offset((master) as isize))) as *mut cam_cci_i2c_queue_info)).wrapping_offset((queue) as isize))).max_queue_size);
 };
}
 };
    return ((((((*((((((((&raw mut (*(cci_dev)).cci_i2c_queue_info)) as *mut [cam_cci_i2c_queue_info; 2])).wrapping_offset((master) as isize))) as *mut cam_cci_i2c_queue_info)).wrapping_offset((queue) as isize))).max_queue_size).wrapping_sub(read_val))) as i32);
}

// source line 539
unsafe extern "C" fn cam_cci_process_half_q(mut cci_dev: *mut cci_device, mut master: u32, mut queue: u32) {
    let mut flags: u64 = 0 as u64;
    let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*(cci_dev)).soc_info)) as *mut cam_hw_soc_info);
    let mut base: *mut core::ffi::c_void = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    let mut reg_val: u32 = (((((1 as i32)) << ((((((master).wrapping_mul((((2 as i32)) as u32)))).wrapping_add(queue))) as u32))) as u32);
    { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_process_half_q\0".as_ptr()) as *const u8), (549 as i32), ((b"CCI%d_I2C_M%d_Q%d ENTER\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue);
 };
}
 };
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).lock_q)) as *mut spinlock)).wrapping_offset((queue) as isize))) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if ((atomic_read((((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).q_free)) as *mut atomic_t)).wrapping_offset((queue) as isize))) as *mut atomic_t)) as *const atomic_t))) == ((0 as i32))) {
        { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_process_half_q\0".as_ptr()) as *const u8), (554 as i32), ((b"CCI%d_I2C_M%d_Q%d is free\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue);
 };
}
 };
        cam_cci_load_report_cmd(cci_dev, master, queue);
        atomic_set((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).q_free)) as *mut atomic_t)).wrapping_offset((queue) as isize))) as *mut atomic_t), (1 as i32));
        cam_io_w_mb(reg_val, (((base) as *mut u8).wrapping_offset(((8 as i32)) as isize) as *mut core::ffi::c_void));
    }
    spin_unlock_irqrestore((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).lock_q)) as *mut spinlock)).wrapping_offset((queue) as isize))) as *mut spinlock), flags);
}

// source line 564
unsafe extern "C" fn cam_cci_process_full_q(mut cci_dev: *mut cci_device, mut master: u32, mut queue: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut flags: u64 = 0 as u64;
    { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_process_full_q\0".as_ptr()) as *const u8), (571 as i32), ((b"CCI%d_I2C_M%d_Q%d ENTER\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue);
 };
}
 };
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).lock_q)) as *mut spinlock)).wrapping_offset((queue) as isize))) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if ((atomic_read((((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).q_free)) as *mut atomic_t)).wrapping_offset((queue) as isize))) as *mut atomic_t)) as *const atomic_t))) == ((1 as i32))) {
        atomic_set((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).done_pending)) as *mut atomic_t)).wrapping_offset((queue) as isize))) as *mut atomic_t), (1 as i32));
        spin_unlock_irqrestore((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).lock_q)) as *mut spinlock)).wrapping_offset((queue) as isize))) as *mut spinlock), flags);
        { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_process_full_q\0".as_ptr()) as *const u8), (580 as i32), ((b"CCI%d_I2C_M%d_Q%d is set to 1\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue);
 };
}
 };
        rc = cam_cci_wait(cci_dev, master, queue);
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_process_full_q\0".as_ptr()) as *const u8), (585 as i32), ((b"CCI%d_I2C_M%d_Q%d cci_wait failed for rc: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, rc);
 };
            return rc;
        }
    } else {
        spin_unlock_irqrestore((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).lock_q)) as *mut spinlock)).wrapping_offset((queue) as isize))) as *mut spinlock), flags);
        { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_process_full_q\0".as_ptr()) as *const u8), (591 as i32), ((b"CCI%d_I2C_M%d_Q%d is set to 0\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue);
 };
}
 };
        cam_cci_load_report_cmd(cci_dev, master, queue);
        rc = cam_cci_wait_report_cmd(cci_dev, master, queue);
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_process_full_q\0".as_ptr()) as *const u8), (597 as i32), ((b"CCI%d_I2C_M%d_Q%d Failed in wait_report for rc: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, rc);
 };
            return rc;
        }
    }
    { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_process_full_q\0".as_ptr()) as *const u8), (602 as i32), ((b"CCI%d_I2C_M%d_Q%d EXIT\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue);
 };
}
 };
    return rc;
}

// source line 607
unsafe extern "C" fn cam_cci_calc_cmd_len(mut cci_dev: *mut cci_device, mut c_ctrl: *mut cam_cci_ctrl, mut cmd_size: u32, mut i2c_cmd: *mut cam_sensor_i2c_reg_array, mut pack: *mut u32) -> i32 {
    let mut i: u8 = 0 as u8;
    let mut len: u32 = (0 as u32);
    let mut data_len: u8 = (0 as u8);
    let mut addr_len: u8 = (0 as u8);
    let mut pack_max_len: u8 = 0 as u8;
    let mut msg: *mut cam_sensor_i2c_reg_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_i2c_reg_setting);
    let mut cmd: *mut cam_sensor_i2c_reg_array = i2c_cmd;
    let mut size: u32 = cmd_size;
    if (((!(!(cci_dev).is_null()))) || ((!(!(c_ctrl).is_null())))) {
        { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_calc_cmd_len\0".as_ptr()) as *const u8), (621 as i32), ((b"Invalid arguments cci_dev:%p, c_ctrl:%p\0".as_ptr()) as *const u8), cci_dev, c_ctrl);
 };
        return ((22 as i32)).wrapping_neg();
    }
    msg = (((&raw mut ((*(c_ctrl)).cfg).cci_i2c_write_cfg)) as *mut cam_sensor_i2c_reg_setting);
    (*(pack)) = (0 as u32);
    if (((((*(c_ctrl)).cmd) == ((((7 as i32)) as u32)))) || ((((*(c_ctrl)).cmd) == ((((8 as i32)) as u32))))) {
        addr_len = ((cam_cci_convert_type_to_num_bytes((*(msg)).addr_type)) as u8);
        len = (if ((((size).wrapping_add(((addr_len) as u32)))) <= ((((*(cci_dev)).payload_size) as u32))) { ((size).wrapping_add(((addr_len) as u32))) } else { (((*(cci_dev)).payload_size) as u32) });
    } else {
        addr_len = ((cam_cci_convert_type_to_num_bytes((*(msg)).addr_type)) as u8);
        data_len = ((cam_cci_convert_type_to_num_bytes((*(msg)).data_type)) as u8);
        len = ((((((data_len) as i32)).wrapping_add(((addr_len) as i32)))) as u32);
        pack_max_len = (((if ((size) < ((((((*(cci_dev)).payload_size) as u32)).wrapping_sub(len)))) { size } else { (((((*(cci_dev)).payload_size) as u32)).wrapping_sub(len)) })) as u8);
        {
            i = (0 as u8);
            '__kf_loop_1: while ((((i) as i32)) < (((pack_max_len) as i32))) {
                if ((((*(cmd)).delay) != 0) || (((((((((cmd) as usize as isize).wrapping_sub((i2c_cmd) as usize as isize)) / (core::mem::size_of::<cam_sensor_i2c_reg_array>().max(1) as isize))) as i64)) >= (((((cmd_size).wrapping_sub((((1 as i32)) as u32)))) as i64))))) {
                    break '__kf_loop_1;
                }
                if (((((*(cmd)).reg_addr).wrapping_add((((1 as i32)) as u32)))) == ((*((cmd).wrapping_offset(((1 as i32)) as isize))).reg_addr)) {
                    { let __old = len; let __nv = __old.wrapping_add(((data_len) as u32)); len = __nv; __nv };
                    if ((len) > ((((*(cci_dev)).payload_size) as u32))) {
                        len = ((len).wrapping_sub(((data_len) as u32)));
                        break '__kf_loop_1;
                    }
                    { let __lp = (pack) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                } else {
                    break '__kf_loop_1;
                }
                { let __old = i; let __nv = __old.wrapping_add(((((data_len) as i32)) as u8)); i = __nv; __nv };
                { let __old = cmd; let __nv = (__old).wrapping_offset(1); cmd = __nv; __old };
            }
        }
    }
    if ((len) > ((((*(cci_dev)).payload_size) as u32))) {
        { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_calc_cmd_len\0".as_ptr()) as *const u8), (660 as i32), ((b"Len error: len: %u expected_len: %u\0".as_ptr()) as *const u8), len, (((*(cci_dev)).payload_size) as i32));
 };
        return ((22 as i32)).wrapping_neg();
    }
    { let __old = len; let __nv = __old.wrapping_add((((1 as i32)) as u32)); len = __nv; __nv };
    len = (({ let __a: u32 = len; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((((1 as i32)) as u32)));
    return ((len) as i32);
}

// source line 670
unsafe extern "C" fn cam_cci_cycles_per_ms(mut clk: u64) -> u32 {
    let mut cycles_per_us: u32 = 0 as u32;
    if (clk) != 0 {
        cycles_per_us = (({ let __a: u64 = (({ let __a: u64 = clk; let __b: u64 = (((1000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul((((256 as i32)) as u64))); let __b: u64 = (((1000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    } else {
        { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_cycles_per_ms\0".as_ptr()) as *const u8), (678 as i32), ((b"Failed: Can use default: %d\0".as_ptr()) as *const u8), (4915 as i32));
 };
        cycles_per_us = (((4915 as i32)) as u32);
    }
    return cycles_per_us;
}

// source line 685
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cci_get_clk_rates(mut cci_dev: *mut cci_device, mut c_ctrl: *mut cam_cci_ctrl) {
    let mut src_clk_idx: i32 = 0 as i32;
    let mut j: i32 = 0 as i32;
    let mut cci_clk_src: u32 = 0 as u32;
    let mut clk: u64 = 0 as u64;
    let mut clk_params: *mut cam_cci_clk_params_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cci_clk_params_t);
    let mut i2c_freq_mode: u32 = (*((*(c_ctrl)).cci_info)).i2c_freq_mode;
    let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*(cci_dev)).soc_info)) as *mut cam_hw_soc_info);
    if ((((i2c_freq_mode) >= ((((4 as i32)) as u32)))) || (((i2c_freq_mode) < ((0 as u32))))) {
        { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_get_clk_rates\0".as_ptr()) as *const u8), (700 as i32), ((b"Invalid frequency mode: %d\0".as_ptr()) as *const u8), ((i2c_freq_mode) as i32));
 };
        (*(cci_dev)).clk_level_index = ((1 as i32)).wrapping_neg();
        return;
    }
    clk_params = (((((((&raw mut (*(cci_dev)).cci_clk_params)) as *mut cam_cci_clk_params_t)).wrapping_offset((i2c_freq_mode) as isize))) as *mut cam_cci_clk_params_t);
    cci_clk_src = (*(clk_params)).cci_clk_src;
    src_clk_idx = (*(soc_info)).src_clk_idx;
    if ((src_clk_idx) < ((0 as i32))) {
        (*(cci_dev)).cycles_per_us = (((4915 as i32)) as u32);
        (*(cci_dev)).clk_level_index = (0 as i32);
        return;
    }
    if ((cci_clk_src) == ((0 as u32))) {
        clk = (((*((((((((&raw mut (*(soc_info)).clk_rate)) as *mut [i32; 32])).wrapping_offset(((0 as i32)) as isize))) as *mut i32)).wrapping_offset((src_clk_idx) as isize))) as u64);
        (*(cci_dev)).cycles_per_us = cam_cci_cycles_per_ms(clk);
        (*(cci_dev)).clk_level_index = (0 as i32);
        return;
    }
    {
        j = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
            if !(((j) < ((9 as i32)))) { break '__kf_loop_1; }
            clk = (((*((((((((&raw mut (*(soc_info)).clk_rate)) as *mut [i32; 32])).wrapping_offset((j) as isize))) as *mut i32)).wrapping_offset((src_clk_idx) as isize))) as u64);
            if ((clk) == (((cci_clk_src) as u64))) {
                (*(cci_dev)).cycles_per_us = cam_cci_cycles_per_ms(clk);
                (*(cci_dev)).clk_level_index = j;
                return;
            }
        }
    }
}

// source line 733
unsafe extern "C" fn cam_cci_set_clk_param(mut cci_dev: *mut cci_device, mut c_ctrl: *mut cam_cci_ctrl) -> i32 {
    let mut clk_params: *mut cam_cci_clk_params_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cci_clk_params_t);
    let mut master: u32 = (*((*(c_ctrl)).cci_info)).cci_i2c_master;
    let mut i2c_freq_mode: u32 = (*((*(c_ctrl)).cci_info)).i2c_freq_mode;
    let mut base: *mut core::ffi::c_void = ((*((((&raw mut ((*(cci_dev)).soc_info).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    let mut cci_master: *mut cam_cci_master_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cci_master_info);
    if ((master) >= ((((2 as i32)) as u32))) {
        { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_set_clk_param\0".as_ptr()) as *const u8), (744 as i32), ((b"CCI%d Invalid I2C master: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master);
 };
        return ((22 as i32)).wrapping_neg();
    }
    cci_master = (((((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))) as *mut cam_cci_master_info);
    if ((((i2c_freq_mode) >= ((((4 as i32)) as u32)))) || (((i2c_freq_mode) < ((0 as u32))))) {
        { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_set_clk_param\0".as_ptr()) as *const u8), (751 as i32), ((b"CCI%d_I2C_M%d invalid i2c_freq_mode = %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, i2c_freq_mode);
 };
        return ((22 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(cci_master)).mutex)) as *mut mutex));
    if ((i2c_freq_mode) == ((*((((&raw mut (*(cci_dev)).i2c_freq_mode)) as *mut u32)).wrapping_offset((master) as isize)))) {
        { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_set_clk_param\0".as_ptr()) as *const u8), (763 as i32), ((b"CCI%d_I2C_M%d, curr_freq: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, i2c_freq_mode);
 };
}
 };
        mutex_lock((((&raw mut (*(cci_master)).freq_cnt_lock)) as *mut mutex));
        if (((((*(cci_master)).freq_ref_cnt) as i32)) == ((0 as i32))) {
            down((((&raw mut (*(cci_master)).master_sem)) as *mut semaphore));
        }
        { let __lp = ((&raw mut (*(cci_master)).freq_ref_cnt)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        mutex_unlock((((&raw mut (*(cci_master)).freq_cnt_lock)) as *mut mutex));
        mutex_unlock((((&raw mut (*(cci_master)).mutex)) as *mut mutex));
        return (0 as i32);
    }
    { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_set_clk_param\0".as_ptr()) as *const u8), (773 as i32), ((b"CCI%d_I2C_M%d, curr_freq: %d, req_freq: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, (*((((&raw mut (*(cci_dev)).i2c_freq_mode)) as *mut u32)).wrapping_offset((master) as isize)), i2c_freq_mode);
 };
}
 };
    down((((&raw mut (*(cci_master)).master_sem)) as *mut semaphore));
    mutex_lock((((&raw mut (*(cci_master)).freq_cnt_lock)) as *mut mutex));
    { let __lp = ((&raw mut (*(cci_master)).freq_ref_cnt)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    mutex_unlock((((&raw mut (*(cci_master)).freq_cnt_lock)) as *mut mutex));
    clk_params = (((((((&raw mut (*(cci_dev)).cci_clk_params)) as *mut cam_cci_clk_params_t)).wrapping_offset((i2c_freq_mode) as isize))) as *mut cam_cci_clk_params_t);
    if ((master) == ((0 as u32))) {
        cam_io_w_mb((((((((((*(clk_params)).hw_thigh) as i32)) << (((16 as i32)) as u32))) | ((((*(clk_params)).hw_tlow) as i32)))) as u32), (((base) as *mut u8).wrapping_offset(((256 as i32)) as isize) as *mut core::ffi::c_void));
        cam_io_w_mb((((((((((*(clk_params)).hw_tsu_sto) as i32)) << (((16 as i32)) as u32))) | ((((*(clk_params)).hw_tsu_sta) as i32)))) as u32), (((base) as *mut u8).wrapping_offset(((260 as i32)) as isize) as *mut core::ffi::c_void));
        cam_io_w_mb((((((((((*(clk_params)).hw_thd_dat) as i32)) << (((16 as i32)) as u32))) | ((((*(clk_params)).hw_thd_sta) as i32)))) as u32), (((base) as *mut u8).wrapping_offset(((264 as i32)) as isize) as *mut core::ffi::c_void));
        cam_io_w_mb((((*(clk_params)).hw_tbuf) as u32), (((base) as *mut u8).wrapping_offset(((268 as i32)) as isize) as *mut core::ffi::c_void));
        cam_io_w_mb((((((((((((*(clk_params)).hw_scl_stretch_en) as i32)) << (((8 as i32)) as u32))) | ((((((*(clk_params)).hw_trdhld) as i32)) << (((4 as i32)) as u32))))) | ((((*(clk_params)).hw_tsp) as i32)))) as u32), (((base) as *mut u8).wrapping_offset(((272 as i32)) as isize) as *mut core::ffi::c_void));
    } else {
        if ((master) == ((((1 as i32)) as u32))) {
            cam_io_w_mb((((((((((*(clk_params)).hw_thigh) as i32)) << (((16 as i32)) as u32))) | ((((*(clk_params)).hw_tlow) as i32)))) as u32), (((base) as *mut u8).wrapping_offset(((512 as i32)) as isize) as *mut core::ffi::c_void));
            cam_io_w_mb((((((((((*(clk_params)).hw_tsu_sto) as i32)) << (((16 as i32)) as u32))) | ((((*(clk_params)).hw_tsu_sta) as i32)))) as u32), (((base) as *mut u8).wrapping_offset(((516 as i32)) as isize) as *mut core::ffi::c_void));
            cam_io_w_mb((((((((((*(clk_params)).hw_thd_dat) as i32)) << (((16 as i32)) as u32))) | ((((*(clk_params)).hw_thd_sta) as i32)))) as u32), (((base) as *mut u8).wrapping_offset(((520 as i32)) as isize) as *mut core::ffi::c_void));
            cam_io_w_mb((((*(clk_params)).hw_tbuf) as u32), (((base) as *mut u8).wrapping_offset(((524 as i32)) as isize) as *mut core::ffi::c_void));
            cam_io_w_mb((((((((((((*(clk_params)).hw_scl_stretch_en) as i32)) << (((8 as i32)) as u32))) | ((((((*(clk_params)).hw_trdhld) as i32)) << (((4 as i32)) as u32))))) | ((((*(clk_params)).hw_tsp) as i32)))) as u32), (((base) as *mut u8).wrapping_offset(((528 as i32)) as isize) as *mut core::ffi::c_void));
        }
    }
    (*((((&raw mut (*(cci_dev)).i2c_freq_mode)) as *mut u32)).wrapping_offset((master) as isize)) = i2c_freq_mode;
    mutex_unlock((((&raw mut (*(cci_master)).mutex)) as *mut mutex));
    return (0 as i32);
}

// source line 819
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cci_data_queue_burst_apply(mut cci_dev: *mut cci_device, mut master: u32, mut queue: u32, mut triggerHalfQueue: u32) -> i32 {
    let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*(cci_dev)).soc_info)) as *mut cam_hw_soc_info);
    let mut base: *mut core::ffi::c_void = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    let mut reg_val: u32 = (((((1 as i32)) << ((((((master).wrapping_mul((((2 as i32)) as u32)))).wrapping_add(queue))) as u32))) as u32);
    let mut iterate: u32 = (0 as u32);
    let mut numBytes: u32 = (0 as u32);
    let mut condition: bool = ((0 as i32)) != 0;
    let mut num_word_written_to_queue: u32 = (0 as u32);
    let mut data_queue: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut index: u32 = (0 as u32);
    let mut reg_offset: u32 = 0 as u32;
    let mut queue_size: u32 = ((*((((((((&raw mut (*(cci_dev)).cci_i2c_queue_info)) as *mut [cam_cci_i2c_queue_info; 2])).wrapping_offset((master) as isize))) as *mut cam_cci_i2c_queue_info)).wrapping_offset((queue) as isize))).max_queue_size;
    let mut numWordsInQueue: u32 = (0 as u32);
    let mut queueStartThreshold: u32 = (0 as u32);
    reg_offset = ((((master).wrapping_mul((((512 as i32)) as u32)))).wrapping_add(((queue).wrapping_mul((((256 as i32)) as u32)))));
    data_queue = (*((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).data_queue)) as *mut *mut u32)).wrapping_offset((queue) as isize));
    num_word_written_to_queue = (*((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).num_words_in_data_queue)) as *mut u32)).wrapping_offset((queue) as isize));
    index = (((*((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).data_queue_start_index)) as *mut i32)).wrapping_offset((queue) as isize))) as u32);
    queueStartThreshold = (((*((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).half_queue_mark)) as *mut i32)).wrapping_offset((queue) as isize))) as u32);
    if ((data_queue) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u32))) {
        { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_data_queue_burst_apply\0".as_ptr()) as *const u8), (845 as i32), ((b"CCI%d_I2C_M%d_Q%d data_queue is NULL\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((triggerHalfQueue) == ((((1 as i32)) as u32))) {
        trace_cam_cci_burst(((((*(cci_dev)).soc_info).index) as i32), ((master) as i32), ((queue) as i32), ((b"thirq raised Buflvl\0".as_ptr()) as *const u8), (*((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).th_irq_ref_cnt)) as *mut u32)).wrapping_offset((queue) as isize)));
        { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_data_queue_burst_apply\0".as_ptr()) as *const u8), (861 as i32), ((b"CCI%d_I2C_M%d_Q%d Threshold IRQ Raised, BufferLevel: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, cam_io_r_mb(((((((base) as *mut u8).wrapping_offset(((772 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((reg_offset) as isize) as *mut core::ffi::c_void)));
 };
}
 };
    } else {
        numWordsInQueue = cam_io_r_mb(((((((base) as *mut u8).wrapping_offset(((772 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((reg_offset) as isize) as *mut core::ffi::c_void));
    }
    '__kf_loop_1: while ((index) < (num_word_written_to_queue)) {
        numBytes = (((((*(data_queue).wrapping_offset((index) as isize))) & ((((240 as i32)) as u32)))) >> (((4 as i32)) as u32));
        if ((((numBytes) == ((((15 as i32)) as u32)))) || (((numBytes) == ((((14 as i32)) as u32))))) {
            iterate = (((3 as i32)) as u32);
        } else {
            numBytes = ((((numBytes).wrapping_add((((4 as i32)) as u32)))) & ((((!((3 as i32)))) as u32)));
            iterate = { let __a: u32 = numBytes; let __b: u32 = (((4 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        }
        if ((numBytes) == ((((14 as i32)) as u32))) {
            { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_data_queue_burst_apply\0".as_ptr()) as *const u8), (880 as i32), ((b"CCI%d_I2C_M%d_Q%d THRESHOLD IRQ Enabled; data_queue[%d]: 0x%x refcnt: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, index, (*(data_queue).wrapping_offset((index) as isize)), (*((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).th_irq_ref_cnt)) as *mut u32)).wrapping_offset((queue) as isize)));
 };
}
 };
        }
        if ((triggerHalfQueue) == ((0 as u32))) {
            condition = ((((((numWordsInQueue).wrapping_add(iterate))).wrapping_add((((1 as i32)) as u32)))) > (queue_size));
        } else {
            condition = ((if (((*((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).th_irq_ref_cnt)) as *mut u32)).wrapping_offset((queue) as isize))) > ((0 as u32))) { ((((numWordsInQueue) >= (queueStartThreshold))) as i32) } else { (0 as i32) })) != 0;
        }
        if ((((condition) as i32)) == ((1 as i32))) {
            { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_data_queue_burst_apply\0".as_ptr()) as *const u8), (891 as i32), ((b"CCI%d_I2C_M%d_Q%d CUR_WORD_CNT_ADDR %d len %d max %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, numWordsInQueue, iterate, queue_size);
 };
}
 };
            if (((*((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).th_irq_ref_cnt)) as *mut u32)).wrapping_offset((queue) as isize))) > ((0 as u32))) {
                cam_io_w_mb(numWordsInQueue, ((((((base) as *mut u8).wrapping_offset(((768 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((reg_offset) as isize) as *mut core::ffi::c_void));
                cam_io_w_mb(reg_val, (((base) as *mut u8).wrapping_offset(((8 as i32)) as isize) as *mut core::ffi::c_void));
                triggerHalfQueue = (((1 as i32)) as u32);
                numWordsInQueue = (0 as u32);
                { cam_print_log((3 as i32), (14 as i32), (3 as i32), ((b"cam_cci_data_queue_burst_apply\0".as_ptr()) as *const u8), (902 as i32), ((b"CCI%d_I2C_M%d_Q%d Issued QUEUE_START, wait for Threshold_IRQ, th_irq_ref_cnt[%d]:%d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, queue, (*((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).th_irq_ref_cnt)) as *mut u32)).wrapping_offset((queue) as isize)));
 };
                trace_cam_cci_burst(((((*(cci_dev)).soc_info).index) as i32), ((master) as i32), ((queue) as i32), ((b"Q_START thirq_cnt\0".as_ptr()) as *const u8), (*((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).th_irq_ref_cnt)) as *mut u32)).wrapping_offset((queue) as isize)));
                return (0 as i32);
            }
        } else {
            '__kf_loop_2: while ((iterate) > ((0 as u32))) {
                cam_io_w_mb((*(data_queue).wrapping_offset((index) as isize)), (((((((((base) as *mut u8).wrapping_offset(((784 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((master).wrapping_mul((((512 as i32)) as u32)))) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((queue).wrapping_mul((((256 as i32)) as u32)))) as isize) as *mut core::ffi::c_void));
                { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_data_queue_burst_apply\0".as_ptr()) as *const u8), (919 as i32), ((b"CCI%d_I2C_M%d_Q%d LOAD_DATA_ADDR 0x%x, index: %d trig: %d numWordsInQueue: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, (*(data_queue).wrapping_offset((index) as isize)), ((index).wrapping_add((((1 as i32)) as u32))), triggerHalfQueue, ((numWordsInQueue).wrapping_add((((1 as i32)) as u32))));
 };
}
 };
                { let __old = numWordsInQueue; let __nv = (__old).wrapping_add(1); numWordsInQueue = __nv; __old };
                { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
                (*((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).data_queue_start_index)) as *mut i32)).wrapping_offset((queue) as isize)) = ((index) as i32);
                { let __old = iterate; let __nv = (__old).wrapping_sub(1); iterate = __nv; __old };
            }
        }
    }
    if ((((numWordsInQueue) > ((0 as u32)))) && ((((*((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).th_irq_ref_cnt)) as *mut u32)).wrapping_offset((queue) as isize))) > ((0 as u32))))) {
        cam_io_w_mb(numWordsInQueue, ((((((base) as *mut u8).wrapping_offset(((768 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((reg_offset) as isize) as *mut core::ffi::c_void));
        cam_io_w_mb(reg_val, (((base) as *mut u8).wrapping_offset(((8 as i32)) as isize) as *mut core::ffi::c_void));
        { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_data_queue_burst_apply\0".as_ptr()) as *const u8), (936 as i32), ((b"CCI%d_I2C_M%d_Q%d Issued ****** FINAL QUEUE_START********, numWordsInQueue: %d, th_irq_ref_cnt[%d]:%d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, queue, numWordsInQueue, (*((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).th_irq_ref_cnt)) as *mut u32)).wrapping_offset((queue) as isize)));
 };
}
 };
        numWordsInQueue = (0 as u32);
    }
    return (0 as i32);
}

// source line 943
unsafe extern "C" fn cam_cci_data_queue_burst(mut cci_dev: *mut cci_device, mut c_ctrl: *mut cam_cci_ctrl, mut queue: u32, mut sync_en: u32) -> i32 {
    let mut i: u16 = 0 as u16;
    let mut j: u16 = 0 as u16;
    let mut len: u16 = 0 as u16;
    let mut rc: i32 = 0 as i32;
    let mut en_seq_write: i32 = 0 as i32;
    let mut i2c_msg: *mut cam_sensor_i2c_reg_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_i2c_reg_setting);
    let mut i2c_cmd: *mut cam_sensor_i2c_reg_array = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_i2c_reg_array);
    let mut master: u32 = 0 as u32;
    let mut reg_addr: u16 = 0 as u16;
    let mut cmd_size: u16 = 0 as u16;
    let mut reg_offset: u32 = 0 as u32;
    let mut val: u32 = 0 as u32;
    let mut delay: u32 = 0 as u32;
    let mut max_queue_size: u32 = 0 as u32;
    let mut queue_size: u32 = 0 as u32;
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut flags: u64 = 0 as u64;
    let mut next_position: u8 = 0 as u8;
    let mut half_queue_mark: u32 = 0 as u32;
    let mut full_queue_mark: u32 = 0 as u32;
    let mut num_payload: u32 = 0 as u32;
    let mut num_word_written_to_queue: u32 = 0 as u32;
    let mut data_queue: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut data_len: u8 = 0 as u8;
    let mut addr_len: u8 = 0 as u8;
    let mut index: u32 = 0 as u32;
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut last_i2c_full_payload: u32 = 0 as u32;
    let mut trigger_half_queue: u32 = 0 as u32;
    let mut queue_start_threshold: u32 = 0 as u32;
    let mut en_threshold_irq: u32 = 0 as u32;
    let mut cci_enable_th_irq: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_ERROR: {
        i = (0 as u16);
        j = (0 as u16);
        len = (0 as u16);
        rc = (0 as i32);
        en_seq_write = (0 as i32);
        i2c_msg = (((&raw mut ((*(c_ctrl)).cfg).cci_i2c_write_cfg)) as *mut cam_sensor_i2c_reg_setting);
        i2c_cmd = (*(i2c_msg)).reg_setting;
        master = (*((*(c_ctrl)).cci_info)).cci_i2c_master;
        reg_addr = (0 as u16);
        cmd_size = (((*(i2c_msg)).size) as u16);
        delay = (0 as u32);
        queue_size = (0 as u32);
        soc_info = (((&raw mut (*(cci_dev)).soc_info)) as *mut cam_hw_soc_info);
        base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
        next_position = (((*(i2c_msg)).data_type) as u8);
        half_queue_mark = (0 as u32);
        full_queue_mark = (0 as u32);
        num_payload = (0 as u32);
        num_word_written_to_queue = (0 as u32);
        data_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
        data_len = (0 as u8);
        addr_len = (0 as u8);
        index = (0 as u32);
        buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        last_i2c_full_payload = (0 as u32);
        trigger_half_queue = (0 as u32);
        queue_start_threshold = (0 as u32);
        en_threshold_irq = (0 as u32);
        cci_enable_th_irq = (0 as u32);
        if ((i2c_cmd) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_i2c_reg_array))) {
            { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_data_queue_burst\0".as_ptr()) as *const u8), (973 as i32), ((b"CCI%d_I2C_M%d_Q%d Failed: i2c cmd is NULL\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue);
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (((!((cmd_size) != 0))) || (((((cmd_size) as i32)) > ((20480 as i32))))) {
            { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_data_queue_burst\0".as_ptr()) as *const u8), (979 as i32), ((b"CCI%d_I2C_M%d_Q%d failed: invalid cmd_size %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, ((cmd_size) as i32));
 };
            return ((22 as i32)).wrapping_neg();
        }
        { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_data_queue_burst\0".as_ptr()) as *const u8), (984 as i32), ((b"CCI%d_I2C_M%d_Q%d addr type %d data type %d cmd_size %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, (*(i2c_msg)).addr_type, (*(i2c_msg)).data_type, ((cmd_size) as i32));
 };
}
 };
        if (((*(i2c_msg)).addr_type) >= ((((5 as i32)) as u32))) {
            { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_data_queue_burst\0".as_ptr()) as *const u8), (988 as i32), ((b"CCI%d_I2C_M%d_Q%d failed: invalid addr_type 0x%X\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, (*(i2c_msg)).addr_type);
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (((*(i2c_msg)).data_type) >= ((((5 as i32)) as u32))) {
            { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_data_queue_burst\0".as_ptr()) as *const u8), (993 as i32), ((b"CCI%d_I2C_M%d_Q%d failed: invalid data_type 0x%X\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, (*(i2c_msg)).data_type);
 };
            return ((22 as i32)).wrapping_neg();
        }
        trace_cam_cci_burst(((((*(cci_dev)).soc_info).index) as i32), ((master) as i32), ((queue) as i32), ((b"cci burst write START for sid\0".as_ptr()) as *const u8), (((*((*(c_ctrl)).cci_info)).sid) as u32));
        { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_data_queue_burst\0".as_ptr()) as *const u8), (1001 as i32), ((b"CCI%d_I2C_M%d_Q%d : START for sid: 0x%x size: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, (((*((*(c_ctrl)).cci_info)).sid) as i32), (*(i2c_msg)).size);
 };
}
 };
        (*((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).is_burst_enable)) as *mut bool)).wrapping_offset((queue) as isize)) = ((0 as i32)) != 0;
        (*((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).num_words_exec)) as *mut u32)).wrapping_offset((queue) as isize)) = (0 as u32);
        addr_len = ((cam_cci_convert_type_to_num_bytes((*(i2c_msg)).addr_type)) as u8);
        data_len = ((cam_cci_convert_type_to_num_bytes((*(i2c_msg)).data_type)) as u8);
        len = ((((((((cmd_size) as i32)).wrapping_mul(((data_len) as i32)))).wrapping_add(((addr_len) as i32)))) as u16);
        last_i2c_full_payload = (({ let __a: i32 = ((len) as i32); let __b: i32 = (11 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32);
        len = ((((((((len) as i32)).wrapping_add({ let __a: i32 = ((len) as i32); let __b: i32 = (11 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }))).wrapping_add((if (({ let __a: i32 = ((len) as i32); let __b: i32 = (11 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) == ((0 as i32))) { (0 as i32) } else { (1 as i32) })))) as u16);
        if ({ let __a: i32 = ((len) as i32); let __b: i32 = (4 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b }) != 0 {
            len = (((({ let __a: i32 = ((len) as i32); let __b: i32 = (4 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((1 as i32)))) as u16);
        } else {
            len = (({ let __a: i32 = ((len) as i32); let __b: i32 = (4 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u16);
        }
        len = ((((((len) as i32)).wrapping_add((8 as i32)))) as u16);
        data_queue = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc(((((len) as u64)).wrapping_mul((4u64))), (3264 as u32), ((b"cam_cci_data_queue_burst\0".as_ptr()) as *const u8), (1028 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof(((((len) as u64)).wrapping_mul((4u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof(((((len) as u64)).wrapping_mul((4u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut u32);
        if (!(!(data_queue).is_null())) {
            { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_data_queue_burst\0".as_ptr()) as *const u8), (1030 as i32), ((b"Unable to allocate memory, BUF is NULL\0".as_ptr()) as *const u8));
 };
            return ((12 as i32)).wrapping_neg();
        }
        reg_offset = ((((master).wrapping_mul((((512 as i32)) as u32)))).wrapping_add(((queue).wrapping_mul((((256 as i32)) as u32)))));
        cam_io_w_mb(((((*(cci_dev)).cci_wait_sync_cfg).cid) as u32), ((((((base) as *mut u8).wrapping_offset(((16 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((((((*(cci_dev)).cci_wait_sync_cfg).csid) as i32)).wrapping_mul((4 as i32)))) as isize) as *mut core::ffi::c_void));
        (*((*(c_ctrl)).cci_info)).retries = (0 as u16);
        val = (((((((((1 as i32)) | ((((((*((*(c_ctrl)).cci_info)).sid) as i32)) << (((4 as i32)) as u32))))) | ((((((*((*(c_ctrl)).cci_info)).retries) as i32)) << (((16 as i32)) as u32))))) | ((((((*((*(c_ctrl)).cci_info)).id_map) as i32)) << (((18 as i32)) as u32))))) as u32);
        { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_data_queue_burst\0".as_ptr()) as *const u8), (1055 as i32), ((b"CCI%d_I2C_M%d_Q%d_LOAD_DATA_ADDR:val 0x%x:0x%x\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, (((((784 as i32)) as u32)).wrapping_add(reg_offset)), val);
 };
}
 };
        cam_io_w_mb(val, ((((((base) as *mut u8).wrapping_offset(((784 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((reg_offset) as isize) as *mut core::ffi::c_void));
        { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).lock_q)) as *mut spinlock)).wrapping_offset((queue) as isize))) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        atomic_set((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).q_free)) as *mut atomic_t)).wrapping_offset((queue) as isize))) as *mut atomic_t), (0 as i32));
        reinit_completion((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).th_burst_complete)) as *mut completion)).wrapping_offset((queue) as isize))) as *mut completion));
        spin_unlock_irqrestore((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).lock_q)) as *mut spinlock)).wrapping_offset((queue) as isize))) as *mut spinlock), flags);
        (*((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).th_irq_ref_cnt)) as *mut u32)).wrapping_offset((queue) as isize)) = (0 as u32);
        max_queue_size = ((*((((((((&raw mut (*(cci_dev)).cci_i2c_queue_info)) as *mut [cam_cci_i2c_queue_info; 2])).wrapping_offset((master) as isize))) as *mut cam_cci_i2c_queue_info)).wrapping_offset((queue) as isize))).max_queue_size;
        if (((((*(c_ctrl)).cmd) == ((((7 as i32)) as u32)))) || ((((*(c_ctrl)).cmd) == ((((8 as i32)) as u32))))) {
            queue_size = max_queue_size;
        } else {
            queue_size = { let __a: u32 = max_queue_size; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        }
        reg_addr = (((*(i2c_cmd)).reg_addr) as u16);
        if ((((len) as u32)) < (queue_size)) {
            { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_data_queue_burst\0".as_ptr()) as *const u8), (1087 as i32), ((b"CCI%d_I2C_M%d_Q%d: len: %d < QueueSize: %d No need of threshold IRQ\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, ((len) as i32), queue_size);
 };
}
 };
            cci_enable_th_irq = (0 as u32);
        } else {
            cci_enable_th_irq = (((1 as i32)) as u32);
        }
        if ((((((sync_en) == ((((1 as i32)) as u32)))) && (((((*(cci_dev)).valid_sync) as i32)) != 0))) && (((((cmd_size) as u32)) < (max_queue_size)))) {
            val = (((((3 as i32)) | (((((((*(cci_dev)).cci_wait_sync_cfg).line) as i32)) << (((4 as i32)) as u32))))) as u32);
            cam_io_w_mb(val, ((((((base) as *mut u8).wrapping_offset(((784 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((reg_offset) as isize) as *mut core::ffi::c_void));
            { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
        }
        cam_cci_lock_queue(cci_dev, master, queue, (((1 as i32)) as u32));
        { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
        full_queue_mark = { let __a: u32 = ((((queue_size).wrapping_sub(index))).wrapping_sub((((1 as i32)) as u32))); let __b: u32 = (((3 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        half_queue_mark = { let __a: u32 = full_queue_mark; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_data_queue_burst\0".as_ptr()) as *const u8), (1114 as i32), ((b"CCI%d_I2C_M%d_Q%d queue_size: %d full_queue_mark: %d half_queue_mark: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, queue_size, full_queue_mark, half_queue_mark);
 };
}
 };
        index = (0 as u32);
        buf = ((((((data_queue).wrapping_offset((index) as isize))) as *mut u32)) as *mut u8);
        '__kf_loop_1: while (cmd_size) != 0 {
            delay = (*(i2c_cmd)).delay;
            i = (0 as u16);
            (*(buf).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (((9 as i32)) as u8);
            if ((en_seq_write) == ((0 as i32))) {
                {
                    j = (0 as u16);
                    let mut __kf_first_2: bool = true;
                    '__kf_loop_2: loop {
                        if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((j) as u32)) < ((*(i2c_msg)).addr_type))) { break '__kf_loop_2; }
                        (*(buf).wrapping_offset(((((*(i2c_msg)).addr_type).wrapping_sub(((j) as u32)))) as isize)) = ((((((((reg_addr) as i32)) >> ((((((j) as i32)).wrapping_mul((8 as i32)))) as u32))) & ((255 as i32)))) as u8);
                        { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                    }
                }
            }
            '__kf_loop_3: loop {
                '__kf_dw_3: {
                    if (((*(i2c_msg)).data_type) == ((((1 as i32)) as u32))) {
                        (*(buf).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (((*(i2c_cmd)).reg_data) as u8);
                        if (((((*(c_ctrl)).cmd) == ((((7 as i32)) as u32)))) || ((((*(c_ctrl)).cmd) == ((((8 as i32)) as u32))))) {
                            { let __old = reg_addr; let __nv = (__old).wrapping_add(1); reg_addr = __nv; __old };
                        }
                    } else {
                        if ((((i) as i32)) <= ((((*(cci_dev)).payload_size) as i32))) {
                            if ((((next_position) as i32)) >= ((4 as i32))) {
                                (*(buf).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (((((((*(i2c_cmd)).reg_data) & ((4278190080 as u32)))) >> (((24 as i32)) as u32))) as u8);
                                if ((((((i) as i32)).wrapping_sub((1 as i32)))) == ((11 as i32))) {
                                    next_position = (((3 as i32)) as u8);
                                    break '__kf_loop_3;
                                }
                            }
                            if ((((next_position) as i32)) >= ((3 as i32))) {
                                (*(buf).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (((((((*(i2c_cmd)).reg_data) & ((((16711680 as i32)) as u32)))) >> (((16 as i32)) as u32))) as u8);
                                if ((((((i) as i32)).wrapping_sub((1 as i32)))) == ((11 as i32))) {
                                    next_position = (((2 as i32)) as u8);
                                    break '__kf_loop_3;
                                }
                            }
                            if ((((next_position) as i32)) >= ((2 as i32))) {
                                (*(buf).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (((((((*(i2c_cmd)).reg_data) & ((((65280 as i32)) as u32)))) >> (((8 as i32)) as u32))) as u8);
                                if ((((((i) as i32)).wrapping_sub((1 as i32)))) == ((11 as i32))) {
                                    next_position = (((1 as i32)) as u8);
                                    break '__kf_loop_3;
                                }
                            }
                            (*(buf).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (((((*(i2c_cmd)).reg_data) & ((((255 as i32)) as u32)))) as u8);
                            next_position = (((*(i2c_msg)).data_type) as u8);
                            if (((((*(c_ctrl)).cmd) == ((((7 as i32)) as u32)))) || ((((*(c_ctrl)).cmd) == ((((8 as i32)) as u32))))) {
                                { let __old = reg_addr; let __nv = __old.wrapping_add((((*(i2c_msg)).data_type) as u16)); reg_addr = __nv; __nv };
                            }
                        }
                    }
                    if ((((next_position) as u32)) == ((*(i2c_msg)).data_type)) {
                        { let __old = i2c_cmd; let __nv = (__old).wrapping_offset(1); i2c_cmd = __nv; __old };
                        { let __old = cmd_size; let __nv = (__old).wrapping_sub(1); cmd_size = __nv; __nv };
                    }
                }
                if !(((((((cmd_size) as i32)) > ((0 as i32)))) && (((((i) as i32)) <= ((((*(cci_dev)).payload_size) as i32)))))) { break '__kf_loop_3; }
            }
            { let __old = num_payload; let __nv = (__old).wrapping_add(1); num_payload = __nv; __old };
            en_threshold_irq = (((((cci_enable_th_irq) != 0) && ((((({ let __a: u32 = num_payload; let __b: u32 = half_queue_mark; if __b == 0 { core::hint::unreachable_unchecked() } __a % __b }) == ((0 as u32)))) || (((num_payload) == (last_i2c_full_payload))))))) as u32);
            if ((((cmd_size) as i32)) > ((0 as i32))) {
                if (en_threshold_irq) != 0 {
                    { let __lp = (((buf).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | ((((224 as i32)) as u8))); *__lp = __nv; __nv };
                    { let __lp = ((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).th_irq_ref_cnt)) as *mut u32)).wrapping_offset((queue) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                    { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_data_queue_burst\0".as_ptr()) as *const u8), (1206 as i32), ((b"CCI%d_I2C_M%d_Q%d Th IRQ enabled for index: %d num_payld: %d th_irq_ref_cnt: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, num_word_written_to_queue, num_payload, (*((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).th_irq_ref_cnt)) as *mut u32)).wrapping_offset((queue) as isize)));
 };
}
 };
                } else {
                    { let __lp = (((buf).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | ((((240 as i32)) as u8))); *__lp = __nv; __nv };
                }
            } else {
                { let __lp = (((buf).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((((i) as i32)).wrapping_sub((1 as i32)))) << (((4 as i32)) as u32))) as u8))); *__lp = __nv; __nv };
                { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_data_queue_burst\0".as_ptr()) as *const u8), (1212 as i32), ((b"End of register Write............ \0".as_ptr()) as *const u8));
 };
}
 };
            }
            en_seq_write = (1 as i32);
            len = (((({ let __a: i32 = ((((i) as i32)).wrapping_sub((1 as i32))); let __b: i32 = (4 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((1 as i32)))) as u16);
            buf = (buf).wrapping_offset((((((((i) as i32)).wrapping_add((3 as i32)))) & ((!((3 as i32)))))) as isize);
            { let __old = num_word_written_to_queue; let __nv = __old.wrapping_add(((len) as u32)); num_word_written_to_queue = __nv; __nv };
        }
        { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_data_queue_burst\0".as_ptr()) as *const u8), (1223 as i32), ((b"CCI%d_I2C_M%d_Q%d num words to Queue: %d th_irq_ref_cnt: %d cci_dev: %p\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, num_word_written_to_queue, (*((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).th_irq_ref_cnt)) as *mut u32)).wrapping_offset((queue) as isize)), cci_dev);
 };
}
 };
        trace_cam_cci_burst(((((*(cci_dev)).soc_info).index) as i32), ((master) as i32), ((queue) as i32), ((b"thirq_cnt\0".as_ptr()) as *const u8), (*((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).th_irq_ref_cnt)) as *mut u32)).wrapping_offset((queue) as isize)));
        index = (0 as u32);
        queue_start_threshold = ((half_queue_mark).wrapping_mul((((3 as i32)) as u32)));
        (*((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).data_queue)) as *mut *mut u32)).wrapping_offset((queue) as isize)) = data_queue;
        (*((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).num_words_in_data_queue)) as *mut u32)).wrapping_offset((queue) as isize)) = num_word_written_to_queue;
        (*((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).data_queue_start_index)) as *mut i32)).wrapping_offset((queue) as isize)) = ((index) as i32);
        (*((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).half_queue_mark)) as *mut i32)).wrapping_offset((queue) as isize)) = ((queue_start_threshold) as i32);
        cam_cci_data_queue_burst_apply(cci_dev, master, queue, trigger_half_queue);
        '__kf_loop_4: while (((*((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).th_irq_ref_cnt)) as *mut u32)).wrapping_offset((queue) as isize))) > ((0 as u32))) {
            if (!((cam_common_wait_for_completion_timeout((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).th_burst_complete)) as *mut completion)).wrapping_offset((queue) as isize))) as *mut completion), msecs_to_jiffies((((1500 as i32)) as u32)))) != 0)) {
                cam_cci_dump_registers(cci_dev, master, queue);
                { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_data_queue_burst\0".as_ptr()) as *const u8), (1247 as i32), ((b"CCI%d_I2C_M%d_Q%d wait timeout, rc: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, rc);
 };
                rc = ((110 as i32)).wrapping_neg();
                cam_cci_flush_queue(cci_dev, master);
                { cam_print_log((3 as i32), (14 as i32), (3 as i32), ((b"cam_cci_data_queue_burst\0".as_ptr()) as *const u8), (1252 as i32), ((b"CCI%d_I2C_M%d_Q%d dump register after reset\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue);
 };
                cam_cci_dump_registers(cci_dev, master, queue);
                break '__lbl_ERROR;
            }
            { let __lp = ((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).th_irq_ref_cnt)) as *mut u32)).wrapping_offset((queue) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_data_queue_burst\0".as_ptr()) as *const u8), (1260 as i32), ((b"CCI%d_I2C_M%d_Q%d Threshold IRQ Raised, BufferLevel: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, cam_io_r_mb(((((((base) as *mut u8).wrapping_offset(((772 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((reg_offset) as isize) as *mut core::ffi::c_void)));
 };
}
 };
        }
        if (((*((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).th_irq_ref_cnt)) as *mut u32)).wrapping_offset((queue) as isize))) > ((0 as u32))) {
            (*((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).is_burst_enable)) as *mut bool)).wrapping_offset((queue) as isize)) = ((1 as i32)) != 0;
            (*((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).num_words_exec)) as *mut u32)).wrapping_offset((queue) as isize)) = (0 as u32);
        }
        rc = cam_cci_transfer_end(cci_dev, master, queue);
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_data_queue_burst\0".as_ptr()) as *const u8), (1271 as i32), ((b"CCI%d_I2C_M%d_Q%d Slave: 0x%x failed rc %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, (((((*((*(c_ctrl)).cci_info)).sid) as i32)) << (((1 as i32)) as u32)), rc);
 };
            break '__lbl_ERROR;
        }
        trace_cam_cci_burst(((((*(cci_dev)).soc_info).index) as i32), ((master) as i32), ((queue) as i32), ((b"cci burst write Done for sid\0".as_ptr()) as *const u8), (((*((*(c_ctrl)).cci_info)).sid) as u32));
        { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_data_queue_burst\0".as_ptr()) as *const u8), (1278 as i32), ((b"CCI%d_I2C_M%d_Q%d : completed ....for sid: 0x%x size: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, (((*((*(c_ctrl)).cci_info)).sid) as i32), (*(i2c_msg)).size);
 };
}
 };
    } // label: ERROR
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((data_queue) as *const core::ffi::c_void)); } } else { { kvfree(((data_queue) as *const core::ffi::c_void)); } });
    (*((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).data_queue)) as *mut *mut u32)).wrapping_offset((queue) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    return rc;
    0 as i32
}

// source line 1286
unsafe extern "C" fn cam_cci_data_queue(mut cci_dev: *mut cci_device, mut c_ctrl: *mut cam_cci_ctrl, mut queue: u32, mut sync_en: u32) -> i32 {
    let mut i: u16 = (0 as u16);
    let mut j: u16 = (0 as u16);
    let mut k: u16 = (0 as u16);
    let mut h: u16 = (0 as u16);
    let mut len: u16 = (0 as u16);
    let mut rc: i32 = (0 as i32);
    let mut free_size: i32 = (0 as i32);
    let mut en_seq_write: i32 = (0 as i32);
    let mut write_data: [u8; 12] = { let mut __init: [u8; 12] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
    let mut i2c_msg: *mut cam_sensor_i2c_reg_setting = (((&raw mut ((*(c_ctrl)).cfg).cci_i2c_write_cfg)) as *mut cam_sensor_i2c_reg_setting);
    let mut i2c_cmd: *mut cam_sensor_i2c_reg_array = (*(i2c_msg)).reg_setting;
    let mut master: u32 = (*((*(c_ctrl)).cci_info)).cci_i2c_master;
    let mut reg_addr: u16 = (0 as u16);
    let mut cmd_size: u16 = (((*(i2c_msg)).size) as u16);
    let mut read_val: u32 = (0 as u32);
    let mut reg_offset: u32 = 0 as u32;
    let mut val: u32 = 0 as u32;
    let mut delay: u32 = (0 as u32);
    let mut max_queue_size: u32 = 0 as u32;
    let mut queue_size: u32 = (0 as u32);
    let mut cmd: u32 = (0 as u32);
    let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*(cci_dev)).soc_info)) as *mut cam_hw_soc_info);
    let mut base: *mut core::ffi::c_void = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    let mut flags: u64 = 0 as u64;
    let mut next_position: u8 = (((*(i2c_msg)).data_type) as u8);
    if ((i2c_cmd) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_i2c_reg_array))) {
        { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_data_queue\0".as_ptr()) as *const u8), (1308 as i32), ((b"CCI%d_I2C_M%d_Q%d Failed: i2c cmd is NULL\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((!((cmd_size) != 0))) || (((((cmd_size) as i32)) > ((20480 as i32))))) {
        { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_data_queue\0".as_ptr()) as *const u8), (1314 as i32), ((b"CCI%d_I2C_M%d_Q%d failed: invalid cmd_size %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, ((cmd_size) as i32));
 };
        return ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_data_queue\0".as_ptr()) as *const u8), (1319 as i32), ((b"CCI%d_I2C_M%d_Q%d addr type %d data type %d cmd_size %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, (*(i2c_msg)).addr_type, (*(i2c_msg)).data_type, ((cmd_size) as i32));
 };
}
 };
    if (((*(i2c_msg)).addr_type) >= ((((5 as i32)) as u32))) {
        { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_data_queue\0".as_ptr()) as *const u8), (1323 as i32), ((b"CCI%d_I2C_M%d_Q%d failed: invalid addr_type 0x%X\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, (*(i2c_msg)).addr_type);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(i2c_msg)).data_type) >= ((((5 as i32)) as u32))) {
        { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_data_queue\0".as_ptr()) as *const u8), (1328 as i32), ((b"CCI%d_I2C_M%d_Q%d failed: invalid data_type 0x%X\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, (*(i2c_msg)).data_type);
 };
        return ((22 as i32)).wrapping_neg();
    }
    reg_offset = ((((master).wrapping_mul((((512 as i32)) as u32)))).wrapping_add(((queue).wrapping_mul((((256 as i32)) as u32)))));
    (*((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).is_burst_enable)) as *mut bool)).wrapping_offset((queue) as isize)) = ((0 as i32)) != 0;
    (*((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).num_words_exec)) as *mut u32)).wrapping_offset((queue) as isize)) = (0 as u32);
    cam_io_w_mb(((((*(cci_dev)).cci_wait_sync_cfg).cid) as u32), ((((((base) as *mut u8).wrapping_offset(((16 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((((((*(cci_dev)).cci_wait_sync_cfg).csid) as i32)).wrapping_mul((4 as i32)))) as isize) as *mut core::ffi::c_void));
    cam_cci_lock_queue(cci_dev, master, queue, (((1 as i32)) as u32));
    val = (((((((((1 as i32)) | ((((((*((*(c_ctrl)).cci_info)).sid) as i32)) << (((4 as i32)) as u32))))) | ((((((*((*(c_ctrl)).cci_info)).retries) as i32)) << (((16 as i32)) as u32))))) | ((((((*((*(c_ctrl)).cci_info)).id_map) as i32)) << (((18 as i32)) as u32))))) as u32);
    { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_data_queue\0".as_ptr()) as *const u8), (1348 as i32), ((b"CCI%d_I2C_M%d_Q%d_LOAD_DATA_ADDR:val 0x%x:0x%x\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, (((((784 as i32)) as u32)).wrapping_add(reg_offset)), val);
 };
}
 };
    cam_cci_cmds_snapshot(cci_dev, val, master);
    cam_io_w_mb(val, ((((((base) as *mut u8).wrapping_offset(((784 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((reg_offset) as isize) as *mut core::ffi::c_void));
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).lock_q)) as *mut spinlock)).wrapping_offset((queue) as isize))) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    atomic_set((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).q_free)) as *mut atomic_t)).wrapping_offset((queue) as isize))) as *mut atomic_t), (0 as i32));
    spin_unlock_irqrestore((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).lock_q)) as *mut spinlock)).wrapping_offset((queue) as isize))) as *mut spinlock), flags);
    max_queue_size = ((*((((((((&raw mut (*(cci_dev)).cci_i2c_queue_info)) as *mut [cam_cci_i2c_queue_info; 2])).wrapping_offset((master) as isize))) as *mut cam_cci_i2c_queue_info)).wrapping_offset((queue) as isize))).max_queue_size;
    if (((((*(c_ctrl)).cmd) == ((((7 as i32)) as u32)))) || ((((*(c_ctrl)).cmd) == ((((8 as i32)) as u32))))) {
        queue_size = max_queue_size;
    } else {
        queue_size = { let __a: u32 = max_queue_size; let __b: u32 = (((2 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
    }
    reg_addr = (((*(i2c_cmd)).reg_addr) as u16);
    if ((((((sync_en) == ((((1 as i32)) as u32)))) && (((((*(cci_dev)).valid_sync) as i32)) != 0))) && (((((cmd_size) as u32)) < (max_queue_size)))) {
        val = (((((3 as i32)) | (((((((*(cci_dev)).cci_wait_sync_cfg).line) as i32)) << (((4 as i32)) as u32))))) as u32);
        cam_io_w_mb(val, ((((((base) as *mut u8).wrapping_offset(((784 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((reg_offset) as isize) as *mut core::ffi::c_void));
    }
    '__kf_loop_1: while (cmd_size) != 0 {
        let mut pack: u32 = (0 as u32);
        len = ((cam_cci_calc_cmd_len(cci_dev, c_ctrl, ((cmd_size) as u32), i2c_cmd, (((&raw mut (pack))) as *mut u32))) as u16);
        if ((((len) as i32)) <= ((0 as i32))) {
            { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_data_queue\0".as_ptr()) as *const u8), (1388 as i32), ((b"CCI%d_I2C_M%d_Q%d Calculate command len failed, len: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, ((len) as i32));
 };
            return ((22 as i32)).wrapping_neg();
        }
        read_val = cam_io_r_mb(((((((base) as *mut u8).wrapping_offset(((772 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((reg_offset) as isize) as *mut core::ffi::c_void));
        { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_data_queue\0".as_ptr()) as *const u8), (1395 as i32), ((b"CCI%d_I2C_M%d_Q%d CUR_WORD_CNT_ADDR %d len %d max %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, read_val, ((len) as i32), max_queue_size);
 };
}
 };
        if ((((((read_val).wrapping_add(((len) as u32)))).wrapping_add((((2 as i32)) as u32)))) > (queue_size)) {
            if ((((((read_val).wrapping_add(((len) as u32)))).wrapping_add((((2 as i32)) as u32)))) > (max_queue_size)) {
                rc = cam_cci_process_full_q(cci_dev, master, queue);
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_data_queue\0".as_ptr()) as *const u8), (1404 as i32), ((b"CCI%d_I2C_M%d_Q%d Failed to process full queue rc: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, rc);
 };
                    return rc;
                }
                continue '__kf_loop_1;
            }
            cam_cci_process_half_q(cci_dev, master, queue);
        }
        { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_data_queue\0".as_ptr()) as *const u8), (1413 as i32), ((b"CCI%d_I2C_M%d_Q%d cmd_size %d addr 0x%x data 0x%x\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, ((cmd_size) as i32), (*(i2c_cmd)).reg_addr, (*(i2c_cmd)).reg_data);
 };
}
 };
        delay = (*(i2c_cmd)).delay;
        i = (0 as u16);
        (*((((&raw mut (write_data))) as *mut u8)).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (((9 as i32)) as u8);
        if (((((((((*(c_ctrl)).cmd) == ((((6 as i32)) as u32)))) || ((((*(c_ctrl)).cmd) == ((((9 as i32)) as u32)))))) || ((((*(c_ctrl)).cmd) == ((((11 as i32)) as u32)))))) || ((((*(c_ctrl)).cmd) == ((((12 as i32)) as u32))))) {
            reg_addr = (((*(i2c_cmd)).reg_addr) as u16);
        }
        if ((en_seq_write) == ((0 as i32))) {
            {
                j = (0 as u16);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                    if !(((((j) as u32)) < ((*(i2c_msg)).addr_type))) { break '__kf_loop_2; }
                    (*((((&raw mut (write_data))) as *mut u8)).wrapping_offset(((((*(i2c_msg)).addr_type).wrapping_sub(((j) as u32)))) as isize)) = ((((((((reg_addr) as i32)) >> ((((((j) as i32)).wrapping_mul((8 as i32)))) as u32))) & ((255 as i32)))) as u8);
                    { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old };
                }
            }
        }
        '__kf_loop_3: loop {
            '__kf_dw_3: {
                if (((*(i2c_msg)).data_type) == ((((1 as i32)) as u32))) {
                    (*((((&raw mut (write_data))) as *mut u8)).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (((*(i2c_cmd)).reg_data) as u8);
                    if (((*(c_ctrl)).cmd) == ((((7 as i32)) as u32))) {
                        { let __old = reg_addr; let __nv = (__old).wrapping_add(1); reg_addr = __nv; __old };
                    }
                } else {
                    if ((((i) as i32)) <= ((((*(cci_dev)).payload_size) as i32))) {
                        if ((((next_position) as i32)) >= ((4 as i32))) {
                            (*((((&raw mut (write_data))) as *mut u8)).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (((((((*(i2c_cmd)).reg_data) & ((4278190080 as u32)))) >> (((24 as i32)) as u32))) as u8);
                            if ((((((i) as i32)).wrapping_sub((1 as i32)))) == ((11 as i32))) {
                                next_position = (((3 as i32)) as u8);
                                break '__kf_loop_3;
                            }
                        }
                        if ((((next_position) as i32)) >= ((3 as i32))) {
                            (*((((&raw mut (write_data))) as *mut u8)).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (((((((*(i2c_cmd)).reg_data) & ((((16711680 as i32)) as u32)))) >> (((16 as i32)) as u32))) as u8);
                            if ((((((i) as i32)).wrapping_sub((1 as i32)))) == ((11 as i32))) {
                                next_position = (((2 as i32)) as u8);
                                break '__kf_loop_3;
                            }
                        }
                        if ((((next_position) as i32)) >= ((2 as i32))) {
                            (*((((&raw mut (write_data))) as *mut u8)).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (((((((*(i2c_cmd)).reg_data) & ((((65280 as i32)) as u32)))) >> (((8 as i32)) as u32))) as u8);
                            if ((((((i) as i32)).wrapping_sub((1 as i32)))) == ((11 as i32))) {
                                next_position = (((1 as i32)) as u8);
                                break '__kf_loop_3;
                            }
                        }
                        (*((((&raw mut (write_data))) as *mut u8)).wrapping_offset(({ let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }) as isize)) = (((((*(i2c_cmd)).reg_data) & ((((255 as i32)) as u32)))) as u8);
                        next_position = (((*(i2c_msg)).data_type) as u8);
                        if (((*(c_ctrl)).cmd) == ((((7 as i32)) as u32))) {
                            { let __old = reg_addr; let __nv = __old.wrapping_add((((*(i2c_msg)).data_type) as u16)); reg_addr = __nv; __nv };
                        }
                    }
                }
                if ((((next_position) as u32)) == ((*(i2c_msg)).data_type)) {
                    { let __old = i2c_cmd; let __nv = (__old).wrapping_offset(1); i2c_cmd = __nv; __old };
                    { let __old = cmd_size; let __nv = (__old).wrapping_sub(1); cmd_size = __nv; __nv };
                }
            }
            if !((((((((((((*(c_ctrl)).cmd) == ((((7 as i32)) as u32)))) || ((((*(c_ctrl)).cmd) == ((((8 as i32)) as u32)))))) || (({ let __old = pack; let __nv = (__old).wrapping_sub(1); pack = __nv; __old }) != 0))) && (((((cmd_size) as i32)) > ((0 as i32)))))) && (((((i) as i32)) <= ((((*(cci_dev)).payload_size) as i32)))))) { break '__kf_loop_3; }
        }
        free_size = cam_cci_get_queue_free_size(cci_dev, master, queue);
        if (((((((((((((*(c_ctrl)).cmd) == ((((7 as i32)) as u32)))) || ((((*(c_ctrl)).cmd) == ((((8 as i32)) as u32)))))) && (((((((i) as i32)).wrapping_sub((1 as i32)))) == ((11 as i32)))))) && (((((*(cci_dev)).support_seq_write) as i32)) != 0))) && (((((cmd_size) as i32)) > ((0 as i32)))))) && (((free_size) > ((8 as i32))))) {
            { let __lp = ((((((&raw mut (write_data))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | ((((240 as i32)) as u8))); *__lp = __nv; __nv };
            en_seq_write = (1 as i32);
        } else {
            { let __lp = ((((((&raw mut (write_data))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8; let __old = *__lp; let __nv = (__old | (((((((((i) as i32)).wrapping_sub((1 as i32)))) << (((4 as i32)) as u32))) as u8))); *__lp = __nv; __nv };
            en_seq_write = (0 as i32);
        }
        len = (((({ let __a: i32 = ((((i) as i32)).wrapping_sub((1 as i32))); let __b: i32 = (4 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((1 as i32)))) as u16);
        { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_data_queue\0".as_ptr()) as *const u8), (1512 as i32), ((b"free_size %d, en_seq_write %d i: %d len: %d \0".as_ptr()) as *const u8), free_size, en_seq_write, ((i) as i32), ((len) as i32));
 };
}
 };
        read_val = cam_io_r_mb(((((((base) as *mut u8).wrapping_offset(((772 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((reg_offset) as isize) as *mut core::ffi::c_void));
        {
            { { let __v: u16 = (0 as u16); h = __v; __v }; { let __v: u16 = (0 as u16); k = __v; __v } };
            let mut __kf_first_4: bool = true;
            '__kf_loop_4: loop {
                if __kf_first_4 { __kf_first_4 = false; } else { { let __old = h; let __nv = (__old).wrapping_add(1); h = __nv; __old }; }
                if !(((((h) as i32)) < (((len) as i32)))) { break '__kf_loop_4; }
                cmd = (0 as u32);
                {
                    j = (0 as u16);
                    let mut __kf_first_5: bool = true;
                    '__kf_loop_5: loop {
                        if __kf_first_5 { __kf_first_5 = false; } else { { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old }; }
                        if !(((((((j) as i32)) < ((4 as i32)))) && (((((k) as i32)) < (((i) as i32)))))) { break '__kf_loop_5; }
                        { let __old = cmd; let __nv = (__old | ((((((((*((((&raw mut (write_data))) as *mut u8)).wrapping_offset(({ let __old = k; let __nv = (__old).wrapping_add(1); k = __nv; __old }) as isize))) as i32)) << ((((((j) as i32)).wrapping_mul((8 as i32)))) as u32))) as u32))); cmd = __nv; __nv };
                    }
                }
                { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_data_queue\0".as_ptr()) as *const u8), (1521 as i32), ((b"CCI%d_I2C_M%d_Q%d LOAD_DATA_ADDR 0x%x, len:%d, cnt: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, cmd, ((len) as i32), read_val);
 };
}
 };
                cam_cci_cmds_snapshot(cci_dev, cmd, master);
                cam_io_w_mb(cmd, (((((((((base) as *mut u8).wrapping_offset(((784 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((master).wrapping_mul((((512 as i32)) as u32)))) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((queue).wrapping_mul((((256 as i32)) as u32)))) as isize) as *mut core::ffi::c_void));
                { let __old = read_val; let __nv = __old.wrapping_add((((1 as i32)) as u32)); read_val = __nv; __nv };
            }
        }
        cam_io_w_mb(read_val, ((((((base) as *mut u8).wrapping_offset(((768 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((reg_offset) as isize) as *mut core::ffi::c_void));
        if ((((((delay) > ((0 as u32)))) && (((delay) < ((((1000000 as i32)) as u32)))))) && (((en_seq_write) == ((0 as i32))))) {
            cmd = { let __a: u32 = ((delay).wrapping_mul((*(cci_dev)).cycles_per_us)); let __b: u32 = (((256 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
            { let __old = cmd; let __nv = (__old << (((4 as i32)) as u32)); cmd = __nv; __nv };
            { let __old = cmd; let __nv = (__old | ((((2 as i32)) as u32))); cmd = __nv; __nv };
            { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_data_queue\0".as_ptr()) as *const u8), (1544 as i32), ((b"CCI%d_I2C_M%d_Q%d_LOAD_DATA_ADDR 0x%x\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, cmd);
 };
}
 };
            cam_cci_cmds_snapshot(cci_dev, val, master);
            cam_io_w_mb(cmd, (((((((((base) as *mut u8).wrapping_offset(((784 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((master).wrapping_mul((((512 as i32)) as u32)))) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((queue).wrapping_mul((((256 as i32)) as u32)))) as isize) as *mut core::ffi::c_void));
            { let __old = read_val; let __nv = __old.wrapping_add((((1 as i32)) as u32)); read_val = __nv; __nv };
            cam_io_w_mb(read_val, ((((((base) as *mut u8).wrapping_offset(((768 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((reg_offset) as isize) as *mut core::ffi::c_void));
        }
    }
    rc = cam_cci_transfer_end(cci_dev, master, queue);
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_data_queue\0".as_ptr()) as *const u8), (1560 as i32), ((b"CCI%d_I2C_M%d_Q%d Slave: 0x%x failed rc %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, (((((*((*(c_ctrl)).cci_info)).sid) as i32)) << (((1 as i32)) as u32)), rc);
 };
        return rc;
    }
    return rc;
}

// source line 1567
unsafe extern "C" fn cam_cci_burst_read(mut sd: *mut v4l2_subdev, mut c_ctrl: *mut cam_cci_ctrl) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut val: u32 = 0 as u32;
    let mut i: u32 = 0 as u32;
    let mut j: u32 = 0 as u32;
    let mut irq_mask_update: u32 = 0 as u32;
    let mut rem_jiffies: u64 = 0 as u64;
    let mut flags: u64 = 0 as u64;
    let mut read_words: i32 = 0 as i32;
    let mut exp_words: i32 = 0 as i32;
    let mut index: i32 = 0 as i32;
    let mut first_byte: i32 = 0 as i32;
    let mut total_read_words: i32 = 0 as i32;
    let mut master: u32 = 0 as u32;
    let mut queue: u32 = 0 as u32;
    let mut cci_dev: *mut cci_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cci_device);
    let mut read_cfg: *mut cam_cci_read_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cci_read_cfg);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut __kforge_lbl: i32 = 0;
    '__kforge_sm: loop {
        match __kforge_lbl {
            0 => {
                rc = (0 as i32);
                val = (0 as u32);
                i = (0 as u32);
                j = (0 as u32);
                irq_mask_update = (0 as u32);
                read_words = (0 as i32);
                exp_words = (0 as i32);
                index = (0 as i32);
                first_byte = (0 as i32);
                total_read_words = (0 as i32);
                queue = (((1 as i32)) as u32);
                cci_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cci_device);
                read_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cci_read_cfg);
                soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
                base = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                cci_dev = ((v4l2_get_subdevdata(((sd) as *const v4l2_subdev))) as *mut cci_device);
                if (!(!(cci_dev).is_null())) {
                    { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_burst_read\0".as_ptr()) as *const u8), (1584 as i32), ((b"cci_dev NULL\0".as_ptr()) as *const u8));
 };
                    return ((22 as i32)).wrapping_neg();
                }
                master = (*((*(c_ctrl)).cci_info)).cci_i2c_master;
                read_cfg = (((&raw mut ((*(c_ctrl)).cfg).cci_i2c_read_cfg)) as *mut cam_cci_read_cfg);
                if (((((*((*(c_ctrl)).cci_info)).cci_i2c_master) >= ((((2 as i32)) as u32)))) || ((((*((*(c_ctrl)).cci_info)).cci_i2c_master) < ((0 as u32))))) {
                    { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_burst_read\0".as_ptr()) as *const u8), (1593 as i32), ((b"CCI%d_I2C_M%d_Q%d Invalid I2C master addr\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue);
 };
                    return ((22 as i32)).wrapping_neg();
                }
                rc = cam_cci_set_clk_param(cci_dev, c_ctrl);
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_burst_read\0".as_ptr()) as *const u8), (1601 as i32), ((b"CCI%d_I2C_M%d_Q%d cam_cci_set_clk_param failed rc: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, rc);
 };
                    return rc;
                }
                mutex_lock((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).mutex_q)) as *mut mutex)).wrapping_offset((queue) as isize))) as *mut mutex));
                (*((((&raw mut (*(cci_dev)).is_burst_read)) as *mut bool)).wrapping_offset((master) as isize)) = ((1 as i32)) != 0;
                reinit_completion((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).report_q)) as *mut completion)).wrapping_offset((queue) as isize))) as *mut completion));
                soc_info = (((&raw mut (*(cci_dev)).soc_info)) as *mut cam_hw_soc_info);
                base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
                rc = cam_cci_validate_queue(cci_dev, ((((*((((((((&raw mut (*(cci_dev)).cci_i2c_queue_info)) as *mut [cam_cci_i2c_queue_info; 2])).wrapping_offset((master) as isize))) as *mut cam_cci_i2c_queue_info)).wrapping_offset((queue) as isize))).max_queue_size).wrapping_sub((((1 as i32)) as u32))), master, queue);
                if ((rc) < ((0 as i32))) {
                    { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_burst_read\0".as_ptr()) as *const u8), (1622 as i32), ((b"CCI%d_I2C_M%d_Q%d Initial validataion failed rc:%d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, rc);
 };
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                if (((((*((*(c_ctrl)).cci_info)).retries) as i32)) > ((3 as i32))) {
                    { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_burst_read\0".as_ptr()) as *const u8), (1629 as i32), ((b"CCI%d_I2C_M%d_Q%d Invalid read retries info retries from slave: %d, max retries: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, (((*((*(c_ctrl)).cci_info)).retries) as i32), (3 as i32));
 };
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                if (((*(read_cfg)).data) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
                    { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_burst_read\0".as_ptr()) as *const u8), (1635 as i32), ((b"CCI%d_I2C_M%d_Q%d Data ptr is NULL\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue);
 };
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                if (((((*(read_cfg)).addr_type) as i32)) >= ((5 as i32))) {
                    { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_burst_read\0".as_ptr()) as *const u8), (1641 as i32), ((b"CCI%d_I2C_M%d_Q%d failed : Invalid addr type: %u\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, (((*(read_cfg)).addr_type) as i32));
 };
                    rc = ((22 as i32)).wrapping_neg();
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                val = (((6 as i32)) as u32);
                rc = cam_cci_write_i2c_queue(cci_dev, val, master, queue);
                if ((rc) < ((0 as i32))) {
                    { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_burst_read\0".as_ptr()) as *const u8), (1651 as i32), ((b"CCI%d_I2C_M%d_Q%d failed to write lock_cmd for rc: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, rc);
 };
}
 };
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_burst_read\0".as_ptr()) as *const u8), (1658 as i32), ((b"CCI%d_I2C_M%d_Q%d set param sid 0x%x retries %d id_map %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, (((*((*(c_ctrl)).cci_info)).sid) as i32), (((*((*(c_ctrl)).cci_info)).retries) as i32), (((*((*(c_ctrl)).cci_info)).id_map) as i32));
 };
}
 };
                val = (((((((((1 as i32)) | ((((((*((*(c_ctrl)).cci_info)).sid) as i32)) << (((4 as i32)) as u32))))) | ((((((*((*(c_ctrl)).cci_info)).retries) as i32)) << (((16 as i32)) as u32))))) | ((((((*((*(c_ctrl)).cci_info)).id_map) as i32)) << (((18 as i32)) as u32))))) as u32);
                cam_cci_cmds_snapshot(cci_dev, val, master);
                rc = cam_cci_write_i2c_queue(cci_dev, val, master, queue);
                if ((rc) < ((0 as i32))) {
                    { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_burst_read\0".as_ptr()) as *const u8), (1669 as i32), ((b"CCI%d_I2C_M%d_Q%d Failed to write param_cmd for rc: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, rc);
 };
}
 };
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                val = (((((11 as i32)) | ((((((*(read_cfg)).addr_type) as i32)) << (((4 as i32)) as u32))))) as u32);
                {
                    i = (0 as u32);
                    let mut __kf_first_1: bool = true;
                    '__kf_loop_1: loop {
                        if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                        if !(((i) < ((((*(read_cfg)).addr_type) as u32)))) { break '__kf_loop_1; }
                        { let __old = val; let __nv = (__old | ((((((((*(read_cfg)).addr) >> ((((i) << (((3 as i32)) as u32))) as u32))) & ((((255 as i32)) as u32)))) << (((((((((*(read_cfg)).addr_type) as u32)).wrapping_sub(i))) << (((3 as i32)) as u32))) as u32)))); val = __nv; __nv };
                    }
                }
                cam_cci_cmds_snapshot(cci_dev, val, master);
                rc = cam_cci_write_i2c_queue(cci_dev, val, master, queue);
                if ((rc) < ((0 as i32))) {
                    { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_burst_read\0".as_ptr()) as *const u8), (1686 as i32), ((b"CCI%d_I2C_M%d_Q%d Failed to write disable cmd for rc: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, rc);
 };
}
 };
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                val = (((((10 as i32)) | ((((((*(read_cfg)).num_byte) as i32)) << (((4 as i32)) as u32))))) as u32);
                cam_cci_cmds_snapshot(cci_dev, val, master);
                rc = cam_cci_write_i2c_queue(cci_dev, val, master, queue);
                if ((rc) < ((0 as i32))) {
                    { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_burst_read\0".as_ptr()) as *const u8), (1698 as i32), ((b"CCI%d_I2C_M%d_Q%d Failed to write read_cmd for rc: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, rc);
 };
}
 };
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                val = (((7 as i32)) as u32);
                rc = cam_cci_write_i2c_queue(cci_dev, val, master, queue);
                if ((rc) < ((0 as i32))) {
                    { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_burst_read\0".as_ptr()) as *const u8), (1707 as i32), ((b"CCI%d_I2C_M%d_Q%d failed to write unlock_cmd for rc: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, rc);
 };
}
 };
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                val = cam_io_r_mb((((((((((base) as *mut u8).wrapping_offset(((772 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((master).wrapping_mul((((512 as i32)) as u32)))) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((queue).wrapping_mul((((256 as i32)) as u32)))) as isize) as *mut core::ffi::c_void));
                { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_burst_read\0".as_ptr()) as *const u8), (1714 as i32), ((b"CCI%d_I2C_M%d_Q%d cur word cnt 0x%x\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, val);
 };
}
 };
                cam_io_w_mb(val, (((((((((base) as *mut u8).wrapping_offset(((768 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((master).wrapping_mul((((512 as i32)) as u32)))) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((queue).wrapping_mul((((256 as i32)) as u32)))) as isize) as *mut core::ffi::c_void));
                val = (((((1 as i32)) << ((((((master).wrapping_mul((((2 as i32)) as u32)))).wrapping_add(queue))) as u32))) as u32);
                cam_io_w_mb(val, (((base) as *mut u8).wrapping_offset(((8 as i32)) as isize) as *mut core::ffi::c_void));
                exp_words = (({ let __a: i32 = (((*(read_cfg)).num_byte) as i32); let __b: i32 = (4 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((1 as i32)));
                { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_burst_read\0".as_ptr()) as *const u8), (1723 as i32), ((b"CCI%d_I2C_M%d_Q%d waiting for threshold [exp_words %d]\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, exp_words);
 };
}
 };
                __kforge_lbl = 1;
                continue '__kforge_sm;
            }
            // label: __kf_wcond_0
            1 => {
                if (!(((total_read_words) != (exp_words)))) {
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                rem_jiffies = cam_common_wait_for_completion_timeout((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).th_complete)) as *mut completion), msecs_to_jiffies((((1500 as i32)) as u32)));
                if (!((rem_jiffies) != 0)) {
                    rc = ((110 as i32)).wrapping_neg();
                    val = cam_io_r_mb(((((((base) as *mut u8).wrapping_offset(((284 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((master).wrapping_mul((((256 as i32)) as u32)))) as isize) as *mut core::ffi::c_void));
                    { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_burst_read\0".as_ptr()) as *const u8), (1736 as i32), ((b"CCI%d_I2C_M%d_Q%d wait timeout for th_complete, FIFO buf_lvl:0x%x, rc: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, val, rc);
 };
                    cam_cci_cmds_dump(cci_dev, master, queue);
                    cam_cci_cmds_dump_update_pos(cci_dev, master);
                    cam_cci_dump_registers(cci_dev, master, queue);
                    cam_cci_flush_queue(cci_dev, master);
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                cam_cci_cmds_dump_update_pos(cci_dev, master);
                if (((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).status) != 0 {
                    { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_burst_read\0".as_ptr()) as *const u8), (1753 as i32), ((b"CCI%d_I2C_M%d_Q%d Error with Slave: 0x%x\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, (((((*((*(c_ctrl)).cci_info)).sid) as i32)) << (((1 as i32)) as u32)));
 };
                    rc = ((22 as i32)).wrapping_neg();
                    ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).status = (0 as i32);
                    __kforge_lbl = 5; continue '__kforge_sm;
                }
                read_words = ((cam_io_r_mb(((((((base) as *mut u8).wrapping_offset(((284 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((master).wrapping_mul((((256 as i32)) as u32)))) as isize) as *mut core::ffi::c_void))) as i32);
                if ((read_words) <= ((0 as i32))) {
                    { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_burst_read\0".as_ptr()) as *const u8), (1763 as i32), ((b"CCI%d_I2C_M%d_Q%d FIFO Buffer lvl is 0\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue);
 };
}
 };
                    __kforge_lbl = 3; continue '__kforge_sm;
                }
                __kforge_lbl = 2;
                continue '__kforge_sm;
            }
            // label: read_again
            2 => {
                { let __old = j; let __nv = (__old).wrapping_add(1); j = __nv; __old };
                { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_burst_read\0".as_ptr()) as *const u8), (1770 as i32), ((b"CCI%d_I2C_M%d_Q%d Iteration: %u read_words %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, j, read_words);
 };
}
 };
                { let __old = total_read_words; let __nv = __old.wrapping_add(read_words); total_read_words = __nv; __nv };
                '__kf_loop_2: while ((read_words) > ((0 as i32))) {
                    val = cam_io_r(((((((base) as *mut u8).wrapping_offset(((280 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((master).wrapping_mul((((256 as i32)) as u32)))) as isize) as *mut core::ffi::c_void));
                    {
                        i = (0 as u32);
                        let mut __kf_first_3: bool = true;
                        '__kf_loop_3: loop {
                            if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                            if !(((((i) < ((((4 as i32)) as u32)))) && (((index) < ((((*(read_cfg)).num_byte) as i32)))))) { break '__kf_loop_3; }
                            { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_burst_read\0".as_ptr()) as *const u8), (1779 as i32), ((b"CCI%d_I2C_M%d_Q%d i:%d index:%d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, i, index);
 };
}
 };
                            if (!((first_byte) != 0)) {
                                { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_burst_read\0".as_ptr()) as *const u8), (1782 as i32), ((b"CCI%d_I2C_M%d_Q%d sid 0x%x\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, ((val) & ((((255 as i32)) as u32))));
 };
}
 };
                                { let __old = first_byte; let __nv = (__old).wrapping_add(1); first_byte = __nv; __old };
                            } else {
                                (*((*(read_cfg)).data).wrapping_offset((index) as isize)) = ((((((val) >> ((((i).wrapping_mul((((8 as i32)) as u32)))) as u32))) & ((((255 as i32)) as u32)))) as u8);
                                { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_burst_read\0".as_ptr()) as *const u8), (1789 as i32), ((b"CCI%d_I2C_M%d_Q%d data[%d] 0x%x\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, index, (((*((*(read_cfg)).data).wrapping_offset((index) as isize))) as i32));
 };
}
 };
                                { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
                            }
                        }
                    }
                    { let __old = read_words; let __nv = (__old).wrapping_sub(1); read_words = __nv; __old };
                }
                { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_burst_read\0".as_ptr()) as *const u8), (1797 as i32), ((b"CCI%d_I2C_M%d_Q%d Iteration:%u total_read_words %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, j, total_read_words);
 };
}
 };
                read_words = ((cam_io_r_mb(((((((base) as *mut u8).wrapping_offset(((284 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((master).wrapping_mul((((256 as i32)) as u32)))) as isize) as *mut core::ffi::c_void))) as i32);
                if ((read_words) > ((0 as i32))) {
                    { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_burst_read\0".as_ptr()) as *const u8), (1802 as i32), ((b"FIFO Buffer lvl is %d\0".as_ptr()) as *const u8), read_words);
 };
}
 };
                    __kforge_lbl = 2; continue '__kforge_sm;
                }
                __kforge_lbl = 3;
                continue '__kforge_sm;
            }
            // label: enable_irq
            3 => {
                {
                    {
                        (1 as i32);
                        flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(cci_dev)).lock_status)) as *mut spinlock)));
                    }
                    {
                    }
                    {
                    }
                }
                if ((*(cci_dev)).irqs_disabled) != 0 {
                    irq_mask_update = cam_io_r_mb((((base) as *mut u8).wrapping_offset(((3088 as i32)) as isize) as *mut core::ffi::c_void));
                    if ((((master) == ((0 as u32)))) && (((((*(cci_dev)).irqs_disabled) & ((((65536 as i32)) as u32)))) != 0)) {
                        { let __old = irq_mask_update; let __nv = (__old | ((((65536 as i32)) as u32))); irq_mask_update = __nv; __nv };
                    } else {
                        if ((((master) == ((((1 as i32)) as u32)))) && (((((*(cci_dev)).irqs_disabled) & ((((1048576 as i32)) as u32)))) != 0)) {
                            { let __old = irq_mask_update; let __nv = (__old | ((((1048576 as i32)) as u32))); irq_mask_update = __nv; __nv };
                        }
                    }
                    cam_io_w_mb(irq_mask_update, (((base) as *mut u8).wrapping_offset(((3088 as i32)) as isize) as *mut core::ffi::c_void));
                }
                spin_unlock_irqrestore((((&raw mut (*(cci_dev)).lock_status)) as *mut spinlock), flags);
                if ((total_read_words) == (exp_words)) {
                    rem_jiffies = cam_common_wait_for_completion_timeout((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).rd_done)) as *mut completion), msecs_to_jiffies((((1500 as i32)) as u32)));
                    if (!((rem_jiffies) != 0)) {
                        rc = ((110 as i32)).wrapping_neg();
                        val = cam_io_r_mb(((((((base) as *mut u8).wrapping_offset(((284 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((master).wrapping_mul((((256 as i32)) as u32)))) as isize) as *mut core::ffi::c_void));
                        { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_burst_read\0".as_ptr()) as *const u8), (1844 as i32), ((b"CCI%d_I2C_M%d_Q%d wait timeout for RD_DONE irq for rc = %d FIFO buf_lvl:0x%x, rc: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, val, rc);
 };
                        cam_cci_cmds_dump(cci_dev, master, queue);
                        cam_cci_cmds_dump_update_pos(cci_dev, master);
                        cam_cci_dump_registers(cci_dev, master, queue);
                        cam_cci_flush_queue(cci_dev, master);
                        __kforge_lbl = 5; continue '__kforge_sm;
                    }
                    cam_cci_cmds_dump_update_pos(cci_dev, master);
                    if (((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).status) != 0 {
                        { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_burst_read\0".as_ptr()) as *const u8), (1861 as i32), ((b"CCI%d_I2C_M%d_Q%d Error with Slave 0x%x\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, (((((*((*(c_ctrl)).cci_info)).sid) as i32)) << (((1 as i32)) as u32)));
 };
                        rc = ((22 as i32)).wrapping_neg();
                        ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).status = (0 as i32);
                        __kforge_lbl = 5; continue '__kforge_sm;
                    }
                    __kforge_lbl = 4; continue '__kforge_sm;
                }
                __kforge_lbl = 1; continue '__kforge_sm;
                __kforge_lbl = 4;
                continue '__kforge_sm;
            }
            // label: __kf_wend_0
            4 => {
                { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_burst_read\0".as_ptr()) as *const u8), (1871 as i32), ((b"CCI%d_I2C_M%d_Q%d Burst read successful words_read %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, total_read_words);
 };
}
 };
                __kforge_lbl = 5;
                continue '__kforge_sm;
            }
            // label: rel_mutex_q
            5 => {
                mutex_unlock((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).mutex_q)) as *mut mutex)).wrapping_offset((queue) as isize))) as *mut mutex));
                mutex_lock((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).freq_cnt_lock)) as *mut mutex));
                if (((({ let __lp = ((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).freq_ref_cnt)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv }) as i32)) == ((0 as i32))) {
                    up((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).master_sem)) as *mut semaphore));
                }
                mutex_unlock((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).freq_cnt_lock)) as *mut mutex));
                return rc;
                break '__kforge_sm;
            }
            _ => break '__kforge_sm,
        }
    }
    0 as i32
}

// source line 1883
unsafe extern "C" fn cam_cci_read(mut sd: *mut v4l2_subdev, mut c_ctrl: *mut cam_cci_ctrl) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut val: u32 = 0 as u32;
    let mut read_data_byte: [u8; 12] = core::mem::zeroed::<[u8; 12]>();
    let mut reg_addr: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut read_words: i32 = 0 as i32;
    let mut exp_words: i32 = 0 as i32;
    let mut index: i32 = 0 as i32;
    let mut first_byte: i32 = 0 as i32;
    let mut i: u32 = 0 as u32;
    let mut master: u32 = 0 as u32;
    let mut queue: u32 = 0 as u32;
    let mut cci_dev: *mut cci_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cci_device);
    let mut read_cfg: *mut cam_cci_read_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cci_read_cfg);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut base: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_rel_mutex_q: {
        rc = (0 as i32);
        val = (0 as u32);
        read_data_byte = { let mut __init: [u8; 12] = core::mem::zeroed();
__init[0] = (0 as u8);
__init };
        read_words = (0 as i32);
        exp_words = (0 as i32);
        index = (0 as i32);
        first_byte = (0 as i32);
        i = (0 as u32);
        queue = (((1 as i32)) as u32);
        cci_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cci_device);
        read_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cci_read_cfg);
        soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
        base = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        cci_dev = ((v4l2_get_subdevdata(((sd) as *const v4l2_subdev))) as *mut cci_device);
        if (!(!(cci_dev).is_null())) {
            { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_read\0".as_ptr()) as *const u8), (1902 as i32), ((b"cci_dev NULL\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        master = (*((*(c_ctrl)).cci_info)).cci_i2c_master;
        read_cfg = (((&raw mut ((*(c_ctrl)).cfg).cci_i2c_read_cfg)) as *mut cam_cci_read_cfg);
        if (((((*((*(c_ctrl)).cci_info)).cci_i2c_master) >= ((((2 as i32)) as u32)))) || ((((*((*(c_ctrl)).cci_info)).cci_i2c_master) < ((0 as u32))))) {
            { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_read\0".as_ptr()) as *const u8), (1911 as i32), ((b"CCI%d_I2C_M%d_Q%d Invalid I2C master addr:%d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, (*((*(c_ctrl)).cci_info)).cci_i2c_master);
 };
            return ((22 as i32)).wrapping_neg();
        }
        rc = cam_cci_set_clk_param(cci_dev, c_ctrl);
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_read\0".as_ptr()) as *const u8), (1918 as i32), ((b"cam_cci_set_clk_param failed rc = %d\0".as_ptr()) as *const u8), rc);
 };
            return rc;
        }
        mutex_lock((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).mutex_q)) as *mut mutex)).wrapping_offset((queue) as isize))) as *mut mutex));
        (*((((&raw mut (*(cci_dev)).is_burst_read)) as *mut bool)).wrapping_offset((master) as isize)) = ((0 as i32)) != 0;
        reinit_completion((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).report_q)) as *mut completion)).wrapping_offset((queue) as isize))) as *mut completion));
        soc_info = (((&raw mut (*(cci_dev)).soc_info)) as *mut cam_hw_soc_info);
        base = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
        rc = cam_cci_validate_queue(cci_dev, ((((*((((((((&raw mut (*(cci_dev)).cci_i2c_queue_info)) as *mut [cam_cci_i2c_queue_info; 2])).wrapping_offset((master) as isize))) as *mut cam_cci_i2c_queue_info)).wrapping_offset((queue) as isize))).max_queue_size).wrapping_sub((((1 as i32)) as u32))), master, queue);
        if ((rc) < ((0 as i32))) {
            val = cam_io_r_mb((((((((((base) as *mut u8).wrapping_offset(((776 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((master).wrapping_mul((((512 as i32)) as u32)))) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((queue).wrapping_mul((((256 as i32)) as u32)))) as isize) as *mut core::ffi::c_void));
            { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_read\0".as_ptr()) as *const u8), (1942 as i32), ((b"CCI%d_I2C_M%d_Q%d Initial validataion failed rc: %d, CUR_CMD:0x%x\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, rc, val);
 };
            break '__lbl_rel_mutex_q;
        }
        if (((((*((*(c_ctrl)).cci_info)).retries) as i32)) > ((3 as i32))) {
            { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_read\0".as_ptr()) as *const u8), (1949 as i32), ((b"CCI%d_I2C_M%d_Q%d Invalid read retries info retries from slave: %d, max retries: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, (((*((*(c_ctrl)).cci_info)).retries) as i32), (3 as i32));
 };
            break '__lbl_rel_mutex_q;
        }
        if (((*(read_cfg)).data) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut u8))) {
            { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_read\0".as_ptr()) as *const u8), (1955 as i32), ((b"CCI%d_I2C_M%d_Q%d Data ptr is NULL\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue);
 };
            break '__lbl_rel_mutex_q;
        }
        val = (((6 as i32)) as u32);
        rc = cam_cci_write_i2c_queue(cci_dev, val, master, queue);
        if ((rc) < ((0 as i32))) {
            { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_read\0".as_ptr()) as *const u8), (1964 as i32), ((b"CCI%d_I2C_M%d_Q%d failed to write lock_cmd for rc: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, rc);
 };
}
 };
            break '__lbl_rel_mutex_q;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_read\0".as_ptr()) as *const u8), (1971 as i32), ((b"CCI%d_I2C_M%d_Q%d set param sid 0x%x retries %d id_map %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, (((*((*(c_ctrl)).cci_info)).sid) as i32), (((*((*(c_ctrl)).cci_info)).retries) as i32), (((*((*(c_ctrl)).cci_info)).id_map) as i32));
 };
}
 };
        val = (((((((((1 as i32)) | ((((((*((*(c_ctrl)).cci_info)).sid) as i32)) << (((4 as i32)) as u32))))) | ((((((*((*(c_ctrl)).cci_info)).retries) as i32)) << (((16 as i32)) as u32))))) | ((((((*((*(c_ctrl)).cci_info)).id_map) as i32)) << (((18 as i32)) as u32))))) as u32);
        cam_cci_cmds_snapshot(cci_dev, val, master);
        rc = cam_cci_write_i2c_queue(cci_dev, val, master, queue);
        if ((rc) < ((0 as i32))) {
            { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_read\0".as_ptr()) as *const u8), (1982 as i32), ((b"CCI%d_I2C_M%d_Q%d Failed to write param_cmd for rc: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, rc);
 };
}
 };
            break '__lbl_rel_mutex_q;
        }
        if (((((*(read_cfg)).addr_type) as i32)) >= ((5 as i32))) {
            { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_read\0".as_ptr()) as *const u8), (1988 as i32), ((b"CCI%d_I2C_M%d_Q%d Failed : Invalid addr type: %u\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, (((*(read_cfg)).addr_type) as i32));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_rel_mutex_q;
        }
        (*((((&raw mut (read_data_byte))) as *mut u8)).wrapping_offset(((0 as i32)) as isize)) = (((((11 as i32)) | ((((((*(read_cfg)).addr_type) as i32)) << (((4 as i32)) as u32))))) as u8);
        {
            i = (0 as u32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((((*(read_cfg)).addr_type) as u32)))) { break '__kf_loop_1; }
                (*((((&raw mut (read_data_byte))) as *mut u8)).wrapping_offset(((((((*(read_cfg)).addr_type) as u32)).wrapping_sub(i))) as isize)) = (((((((*(read_cfg)).addr) >> ((((i).wrapping_mul((((8 as i32)) as u32)))) as u32))) & ((((255 as i32)) as u32)))) as u8);
            }
        }
        reg_addr = (((((((((&raw mut (read_data_byte))) as *mut u8)).wrapping_offset(((0 as i32)) as isize))) as *mut u8)) as *mut u32);
        read_words = { let __a: i32 = (((((((((*(read_cfg)).addr_type) as i32)).wrapping_add((1 as i32)))).wrapping_add((4 as i32)))).wrapping_sub((1 as i32))); let __b: i32 = (4 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
        {
            i = (0 as u32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < (((read_words) as u32)))) { break '__kf_loop_2; }
                cam_cci_cmds_snapshot(cci_dev, (*(reg_addr)), master);
                rc = cam_cci_write_i2c_queue(cci_dev, (*(reg_addr)), master, queue);
                if ((rc) < ((0 as i32))) {
                    { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_read\0".as_ptr()) as *const u8), (2009 as i32), ((b"CCI%d_I2C_M%d_Q%d Failed to write disable_cmd for rc: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, rc);
 };
}
 };
                    break '__lbl_rel_mutex_q;
                }
                { let __old = reg_addr; let __nv = (__old).wrapping_offset(1); reg_addr = __nv; __old };
            }
        }
        val = (((((10 as i32)) | ((((((*(read_cfg)).num_byte) as i32)) << (((4 as i32)) as u32))))) as u32);
        cam_cci_cmds_snapshot(cci_dev, val, master);
        rc = cam_cci_write_i2c_queue(cci_dev, val, master, queue);
        if ((rc) < ((0 as i32))) {
            { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_read\0".as_ptr()) as *const u8), (2023 as i32), ((b"CCI%d_I2C_M%d_Q%d Failed to write read_cmd for rc: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, rc);
 };
}
 };
            break '__lbl_rel_mutex_q;
        }
        val = (((7 as i32)) as u32);
        rc = cam_cci_write_i2c_queue(cci_dev, val, master, queue);
        if ((rc) < ((0 as i32))) {
            { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_read\0".as_ptr()) as *const u8), (2032 as i32), ((b"CCI%d_I2C_M%d_Q%d failed to write unlock_cmd for rc: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, rc);
 };
}
 };
            break '__lbl_rel_mutex_q;
        }
        val = cam_io_r_mb((((((((((base) as *mut u8).wrapping_offset(((772 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((master).wrapping_mul((((512 as i32)) as u32)))) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((queue).wrapping_mul((((256 as i32)) as u32)))) as isize) as *mut core::ffi::c_void));
        { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_read\0".as_ptr()) as *const u8), (2039 as i32), ((b"CCI%d_I2C_M%d_Q%d_CUR_WORD_CNT 0x%x\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, val);
 };
}
 };
        cam_io_w_mb(val, (((((((((base) as *mut u8).wrapping_offset(((768 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((master).wrapping_mul((((512 as i32)) as u32)))) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((queue).wrapping_mul((((256 as i32)) as u32)))) as isize) as *mut core::ffi::c_void));
        val = (((((1 as i32)) << ((((((master).wrapping_mul((((2 as i32)) as u32)))).wrapping_add(queue))) as u32))) as u32);
        cam_io_w_mb(val, (((base) as *mut u8).wrapping_offset(((8 as i32)) as isize) as *mut core::ffi::c_void));
        { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_read\0".as_ptr()) as *const u8), (2046 as i32), ((b"CCI%d_I2C_M%d_Q%d exp_words to be read: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, (({ let __a: i32 = (((*(read_cfg)).num_byte) as i32); let __b: i32 = (4 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((1 as i32))));
 };
}
 };
        if (!((cam_common_wait_for_completion_timeout((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).rd_done)) as *mut completion), msecs_to_jiffies((((1500 as i32)) as u32)))) != 0)) {
            cam_cci_dump_registers(cci_dev, master, queue);
            rc = ((110 as i32)).wrapping_neg();
            val = cam_io_r_mb(((((((base) as *mut u8).wrapping_offset(((284 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((master).wrapping_mul((((256 as i32)) as u32)))) as isize) as *mut core::ffi::c_void));
            { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_read\0".as_ptr()) as *const u8), (2057 as i32), ((b"CCI%d_I2C_M%d_Q%d rd_done wait timeout FIFO buf_lvl: 0x%x, rc: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, val, rc);
 };
            cam_cci_cmds_dump(cci_dev, master, queue);
            cam_cci_cmds_dump_update_pos(cci_dev, master);
            cam_cci_flush_queue(cci_dev, master);
            break '__lbl_rel_mutex_q;
        }
        cam_cci_cmds_dump_update_pos(cci_dev, master);
        if (((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).status) != 0 {
            if (*(cci_dev)).is_probing {
                { cam_print_log((3 as i32), (14 as i32), (3 as i32), ((b"cam_cci_read\0".as_ptr()) as *const u8), (2075 as i32), ((b"CCI%d_I2C_M%d_Q%d ERROR with Slave 0x%x\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, (((((*((*(c_ctrl)).cci_info)).sid) as i32)) << (((1 as i32)) as u32)));
 };
            } else {
                { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_read\0".as_ptr()) as *const u8), (2079 as i32), ((b"CCI%d_I2C_M%d_Q%d ERROR with Slave 0x%x\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, (((((*((*(c_ctrl)).cci_info)).sid) as i32)) << (((1 as i32)) as u32)));
 };
            }
            rc = ((22 as i32)).wrapping_neg();
            ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).status = (0 as i32);
            break '__lbl_rel_mutex_q;
        }
        read_words = ((cam_io_r_mb(((((((base) as *mut u8).wrapping_offset(((284 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((master).wrapping_mul((((256 as i32)) as u32)))) as isize) as *mut core::ffi::c_void))) as i32);
        exp_words = (({ let __a: i32 = (((*(read_cfg)).num_byte) as i32); let __b: i32 = (4 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }).wrapping_add((1 as i32)));
        if ((read_words) != (exp_words)) {
            { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_read\0".as_ptr()) as *const u8), (2090 as i32), ((b"CCI%d_I2C_M%d_Q%d read_words: %d, exp words: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, read_words, exp_words);
 };
            memset((((*(read_cfg)).data) as *mut core::ffi::c_void), (0 as i32), (((*(read_cfg)).num_byte) as u64));
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_rel_mutex_q;
        }
        index = (0 as i32);
        { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_read\0".as_ptr()) as *const u8), (2097 as i32), ((b"CCI%d_I2C_M%d_Q%d index: %d, num_bytes: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, index, (((*(read_cfg)).num_byte) as i32));
 };
}
 };
        first_byte = (0 as i32);
        '__kf_loop_3: while ((read_words) > ((0 as i32))) {
            val = cam_io_r(((((((base) as *mut u8).wrapping_offset(((280 as i32)) as isize) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((master).wrapping_mul((((256 as i32)) as u32)))) as isize) as *mut core::ffi::c_void));
            { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_read\0".as_ptr()) as *const u8), (2103 as i32), ((b"CCI%d_I2C_M%d_Q%d read val: 0x%x\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, val);
 };
}
 };
            {
                i = (0 as u32);
                let mut __kf_first_4: bool = true;
                '__kf_loop_4: loop {
                    if __kf_first_4 { __kf_first_4 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((((i) < ((((4 as i32)) as u32)))) && (((index) < ((((*(read_cfg)).num_byte) as i32)))))) { break '__kf_loop_4; }
                    { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_read\0".as_ptr()) as *const u8), (2106 as i32), ((b"CCI%d_I2C_M%d_Q%d i: %d, index: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, i, index);
 };
}
 };
                    if (!((first_byte) != 0)) {
                        { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_read\0".as_ptr()) as *const u8), (2109 as i32), ((b"CCI%d_I2C_M%d_Q%d sid: 0x%x\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, ((val) & ((((255 as i32)) as u32))));
 };
}
 };
                        { let __old = first_byte; let __nv = (__old).wrapping_add(1); first_byte = __nv; __old };
                    } else {
                        (*((*(read_cfg)).data).wrapping_offset((index) as isize)) = ((((((val) >> ((((i).wrapping_mul((((8 as i32)) as u32)))) as u32))) & ((((255 as i32)) as u32)))) as u8);
                        { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_read\0".as_ptr()) as *const u8), (2116 as i32), ((b"CCI%d_I2C_M%d_Q%d data[%d] 0x%x\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, index, (((*((*(read_cfg)).data).wrapping_offset((index) as isize))) as i32));
 };
}
 };
                        { let __old = index; let __nv = (__old).wrapping_add(1); index = __nv; __old };
                    }
                }
            }
            { let __old = read_words; let __nv = (__old).wrapping_sub(1); read_words = __nv; __old };
        }
    } // label: rel_mutex_q
    mutex_unlock((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).mutex_q)) as *mut mutex)).wrapping_offset((queue) as isize))) as *mut mutex));
    mutex_lock((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).freq_cnt_lock)) as *mut mutex));
    if (((({ let __lp = ((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).freq_ref_cnt)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv }) as i32)) == ((0 as i32))) {
        up((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).master_sem)) as *mut semaphore));
    }
    mutex_unlock((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).freq_cnt_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 2132
unsafe extern "C" fn cam_cci_i2c_write(mut sd: *mut v4l2_subdev, mut c_ctrl: *mut cam_cci_ctrl, mut queue: u32, mut sync_en: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut cci_dev: *mut cci_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cci_device);
    let mut master: u32 = 0 as u32;
    '__lbl_ERROR: {
        rc = (0 as i32);
        cci_dev = ((v4l2_get_subdevdata(((sd) as *const v4l2_subdev))) as *mut cci_device);
        if (!(!(cci_dev).is_null())) {
            { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_i2c_write\0".as_ptr()) as *const u8), (2142 as i32), ((b"cci_dev NULL\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (((*(cci_dev)).cci_state) != ((0 as u32))) {
            { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_i2c_write\0".as_ptr()) as *const u8), (2148 as i32), ((b"invalid cci: %d state: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, (*(cci_dev)).cci_state);
 };
            return ((22 as i32)).wrapping_neg();
        }
        master = (*((*(c_ctrl)).cci_info)).cci_i2c_master;
        if ((((master) >= ((((2 as i32)) as u32)))) || (((master) < ((0 as u32))))) {
            { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_i2c_write\0".as_ptr()) as *const u8), (2155 as i32), ((b"CCI%d_I2C_M%d Invalid I2C master addr\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master);
 };
            return ((22 as i32)).wrapping_neg();
        }
        { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_i2c_write\0".as_ptr()) as *const u8), (2161 as i32), ((b"CCI%d_I2C_M%d_Q%d set param sid 0x%x retries %d id_map %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, (((*((*(c_ctrl)).cci_info)).sid) as i32), (((*((*(c_ctrl)).cci_info)).retries) as i32), (((*((*(c_ctrl)).cci_info)).id_map) as i32));
 };
}
 };
        rc = cam_cci_set_clk_param(cci_dev, c_ctrl);
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_i2c_write\0".as_ptr()) as *const u8), (2167 as i32), ((b"CCI%d_I2C_M%d_Q%d cam_cci_set_clk_param failed rc %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, rc);
 };
            return rc;
        }
        reinit_completion((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).report_q)) as *mut completion)).wrapping_offset((queue) as isize))) as *mut completion));
        reinit_completion((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).th_burst_complete)) as *mut completion)).wrapping_offset((queue) as isize))) as *mut completion));
        rc = cam_cci_validate_queue(cci_dev, ((((*((((((((&raw mut (*(cci_dev)).cci_i2c_queue_info)) as *mut [cam_cci_i2c_queue_info; 2])).wrapping_offset((master) as isize))) as *mut cam_cci_i2c_queue_info)).wrapping_offset((queue) as isize))).max_queue_size).wrapping_sub((((1 as i32)) as u32))), master, queue);
        if ((rc) < ((0 as i32))) {
            { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_i2c_write\0".as_ptr()) as *const u8), (2182 as i32), ((b"CCI%d_I2C_M%d_Q%d Initial validataion failed rc %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, rc);
 };
            break '__lbl_ERROR;
        }
        if (((((*((*(c_ctrl)).cci_info)).retries) as i32)) > ((3 as i32))) {
            { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_i2c_write\0".as_ptr()) as *const u8), (2188 as i32), ((b"CCI%d_I2C_M%d_Q%d Invalid read retries info retries from slave: %d, max retries: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, (((*((*(c_ctrl)).cci_info)).retries) as i32), (3 as i32));
 };
            break '__lbl_ERROR;
        }
        if (((*(c_ctrl)).cmd) == ((((8 as i32)) as u32))) {
            rc = cam_cci_data_queue_burst(cci_dev, c_ctrl, queue, sync_en);
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_i2c_write\0".as_ptr()) as *const u8), (2196 as i32), ((b"CCI%d_I2C_M%d_Q%d Failed in queueing i2c Burst write data for rc: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, rc);
 };
                break '__lbl_ERROR;
            }
        } else {
            rc = cam_cci_data_queue(cci_dev, c_ctrl, queue, sync_en);
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_i2c_write\0".as_ptr()) as *const u8), (2204 as i32), ((b"CCI%d_I2C_M%d_Q%d Failed in queueing the data for rc: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, queue, rc);
 };
                break '__lbl_ERROR;
            }
        }
    } // label: ERROR
    mutex_lock((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).freq_cnt_lock)) as *mut mutex));
    if (((({ let __lp = ((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).freq_ref_cnt)) as *mut u16; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __nv }) as i32)) == ((0 as i32))) {
        up((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).master_sem)) as *mut semaphore));
    }
    mutex_unlock((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).freq_cnt_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 2217
unsafe extern "C" fn cam_cci_write_async_helper(mut work: *mut work_struct) {
    let mut rc: i32 = 0 as i32;
    let mut cci_dev: *mut cci_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cci_device);
    let mut write_async: *mut cci_write_async = { {
}
(((((((work) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((88 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cci_write_async) };
    let mut master: u32 = 0 as u32;
    let mut cci_master_info: *mut cam_cci_master_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cci_master_info);
    cam_common_util_thread_switch_delay_detect(((b"cam_cci_workq\0".as_ptr()) as *mut u8), ((b"schedule\0".as_ptr()) as *const u8), ((cam_cci_write_async_helper as *const ()) as *mut core::ffi::c_void), (*(write_async)).workq_scheduled_ts, (((5 as i32)) as u32));
    cci_dev = (*(write_async)).cci_dev;
    master = (*(((*(write_async)).c_ctrl).cci_info)).cci_i2c_master;
    cci_master_info = (((((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))) as *mut cam_cci_master_info);
    mutex_lock((((((((&raw mut (*(cci_master_info)).mutex_q)) as *mut mutex)).wrapping_offset(((*(write_async)).queue) as isize))) as *mut mutex));
    rc = cam_cci_i2c_write((((&raw mut ((*(cci_dev)).v4l2_dev_str).sd)) as *mut v4l2_subdev), (((&raw mut (*(write_async)).c_ctrl)) as *mut cam_cci_ctrl), (*(write_async)).queue, (*(write_async)).sync_en);
    mutex_unlock((((((((&raw mut (*(cci_master_info)).mutex_q)) as *mut mutex)).wrapping_offset(((*(write_async)).queue) as isize))) as *mut mutex));
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_write_async_helper\0".as_ptr()) as *const u8), (2240 as i32), ((b"CCI%d_I2C_M%d_Q%d Failed rc: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, (*(write_async)).queue, rc);
 };
    }
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((((*(write_async)).c_ctrl).cfg).cci_i2c_write_cfg).reg_setting) as *const core::ffi::c_void)); } } else { { kvfree(((((((*(write_async)).c_ctrl).cfg).cci_i2c_write_cfg).reg_setting) as *const core::ffi::c_void)); } });
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((write_async) as *const core::ffi::c_void)); } } else { { kvfree(((write_async) as *const core::ffi::c_void)); } });
}

// source line 2246
unsafe extern "C" fn cam_cci_i2c_write_async(mut sd: *mut v4l2_subdev, mut c_ctrl: *mut cam_cci_ctrl, mut queue: u32, mut sync_en: u32) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut write_async: *mut cci_write_async = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cci_write_async);
    let mut cci_dev: *mut cci_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cci_device);
    let mut cci_i2c_write_cfg: *mut cam_sensor_i2c_reg_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_i2c_reg_setting);
    let mut cci_i2c_write_cfg_w: *mut cam_sensor_i2c_reg_setting = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sensor_i2c_reg_setting);
    cci_dev = ((v4l2_get_subdevdata(((sd) as *const v4l2_subdev))) as *mut cci_device);
    if (!(!(cci_dev).is_null())) {
        { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_i2c_write_async\0".as_ptr()) as *const u8), (2258 as i32), ((b"cci_dev NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    write_async = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((136u64), (3264 as u32), ((b"cam_cci_i2c_write_async\0".as_ptr()) as *const u8), (2262 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((136u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((136u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cci_write_async);
    if (!(!(write_async).is_null())) {
        { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_i2c_write_async\0".as_ptr()) as *const u8), (2265 as i32), ((b"CCI%d_I2C_M%d_Q%d Memory allocation failed for write_async\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, (*((*(c_ctrl)).cci_info)).cci_i2c_master, queue);
 };
        return ((12 as i32)).wrapping_neg();
    }
    {
        static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
        {
            __init_work((((&raw mut (*(write_async)).work)) as *mut work_struct), (0 as i32));
            (*((((&raw mut (*(write_async)).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
            INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(write_async)).work)) as *mut work_struct))).entry)) as *mut list_head));
            (*((((&raw mut (*(write_async)).work)) as *mut work_struct))).func = Some(cam_cci_write_async_helper);
        }
    }
    (*(write_async)).cci_dev = cci_dev;
    (*(write_async)).c_ctrl = (*(c_ctrl));
    (*(write_async)).queue = queue;
    (*(write_async)).sync_en = sync_en;
    cci_i2c_write_cfg = (((&raw mut ((*(c_ctrl)).cfg).cci_i2c_write_cfg)) as *mut cam_sensor_i2c_reg_setting);
    cci_i2c_write_cfg_w = (((&raw mut (((*(write_async)).c_ctrl).cfg).cci_i2c_write_cfg)) as *mut cam_sensor_i2c_reg_setting);
    if (((*(cci_i2c_write_cfg)).size) == ((0 as u32))) {
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((write_async) as *const core::ffi::c_void)); } } else { { kvfree(((write_async) as *const core::ffi::c_void)); } });
        return ((22 as i32)).wrapping_neg();
    }
    (*(cci_i2c_write_cfg_w)).reg_setting = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((((16u64)).wrapping_mul((((*(cci_i2c_write_cfg)).size) as u64))), (3264 as u32), ((b"cam_cci_i2c_write_async\0".as_ptr()) as *const u8), (2286 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((((16u64)).wrapping_mul((((*(cci_i2c_write_cfg)).size) as u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((((16u64)).wrapping_mul((((*(cci_i2c_write_cfg)).size) as u64))), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_sensor_i2c_reg_array);
    if (!(!((*(cci_i2c_write_cfg_w)).reg_setting).is_null())) {
        { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_i2c_write_async\0".as_ptr()) as *const u8), (2289 as i32), ((b"CCI%d_I2C_M%d_Q%d Couldn't allocate memory for reg_setting\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, (*((*(c_ctrl)).cci_info)).cci_i2c_master, queue);
 };
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((write_async) as *const core::ffi::c_void)); } } else { { kvfree(((write_async) as *const core::ffi::c_void)); } });
        return ((12 as i32)).wrapping_neg();
    }
    memcpy((((*(cci_i2c_write_cfg_w)).reg_setting) as *mut core::ffi::c_void), (((*(cci_i2c_write_cfg)).reg_setting) as *const core::ffi::c_void), (((16u64)).wrapping_mul((((*(cci_i2c_write_cfg)).size) as u64))));
    (*(cci_i2c_write_cfg_w)).addr_type = (*(cci_i2c_write_cfg)).addr_type;
    (*(cci_i2c_write_cfg_w)).addr_type = (*(cci_i2c_write_cfg)).addr_type;
    (*(cci_i2c_write_cfg_w)).data_type = (*(cci_i2c_write_cfg)).data_type;
    (*(cci_i2c_write_cfg_w)).size = (*(cci_i2c_write_cfg)).size;
    (*(cci_i2c_write_cfg_w)).delay = (*(cci_i2c_write_cfg)).delay;
    (*(write_async)).workq_scheduled_ts = ktime_get();
    queue_work((*((((&raw mut (*(cci_dev)).write_wq)) as *mut *mut workqueue_struct)).wrapping_offset(((*(write_async)).queue) as isize)), (((&raw mut (*(write_async)).work)) as *mut work_struct));
    return rc;
}

// source line 2310
unsafe extern "C" fn cam_cci_read_bytes_v_1_2(mut sd: *mut v4l2_subdev, mut c_ctrl: *mut cam_cci_ctrl) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut cci_dev: *mut cci_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cci_device);
    let mut master: u32 = 0 as u32;
    let mut read_cfg: *mut cam_cci_read_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cci_read_cfg);
    let mut read_bytes: u16 = 0 as u16;
    '__lbl_ERROR: {
        rc = (0 as i32);
        cci_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cci_device);
        read_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cci_read_cfg);
        read_bytes = (0 as u16);
        if (((!(!(sd).is_null()))) || ((!(!(c_ctrl).is_null())))) {
            { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_read_bytes_v_1_2\0".as_ptr()) as *const u8), (2321 as i32), ((b"sd %pK c_ctrl %pK\0".as_ptr()) as *const u8), sd, c_ctrl);
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (!(!((*(c_ctrl)).cci_info).is_null())) {
            { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_read_bytes_v_1_2\0".as_ptr()) as *const u8), (2325 as i32), ((b"cci_info NULL\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        cci_dev = ((v4l2_get_subdevdata(((sd) as *const v4l2_subdev))) as *mut cci_device);
        if (!(!(cci_dev).is_null())) {
            { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_read_bytes_v_1_2\0".as_ptr()) as *const u8), (2330 as i32), ((b"cci_dev NULL\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (((*(cci_dev)).cci_state) != ((0 as u32))) {
            { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_read_bytes_v_1_2\0".as_ptr()) as *const u8), (2335 as i32), ((b"invalid CCI:%d state %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, (*(cci_dev)).cci_state);
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (((((*((*(c_ctrl)).cci_info)).cci_i2c_master) >= ((((2 as i32)) as u32)))) || ((((*((*(c_ctrl)).cci_info)).cci_i2c_master) < ((0 as u32))))) {
            { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_read_bytes_v_1_2\0".as_ptr()) as *const u8), (2341 as i32), ((b"Invalid I2C master addr\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        master = (*((*(c_ctrl)).cci_info)).cci_i2c_master;
        read_cfg = (((&raw mut ((*(c_ctrl)).cfg).cci_i2c_read_cfg)) as *mut cam_cci_read_cfg);
        if (((!(((*(read_cfg)).num_byte) != 0))) || ((((((*(read_cfg)).num_byte) as i32)) > ((20480 as i32))))) {
            { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_read_bytes_v_1_2\0".as_ptr()) as *const u8), (2349 as i32), ((b"CCI%d_I2C_M%d read num bytes 0\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_ERROR;
        }
        reinit_completion((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).rd_done)) as *mut completion));
        read_bytes = (*(read_cfg)).num_byte;
        { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_read_bytes_v_1_2\0".as_ptr()) as *const u8), (2357 as i32), ((b"CCI%d_I2C_M%d Bytes to read %u\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, ((read_bytes) as i32));
 };
}
 };
        '__kf_loop_1: loop {
            '__kf_dw_1: {
                if ((((read_bytes) as i32)) >= ((14 as i32))) {
                    (*(read_cfg)).num_byte = (((14 as i32)) as u16);
                } else {
                    (*(read_cfg)).num_byte = read_bytes;
                }
                (*((((&raw mut (*(cci_dev)).is_burst_read)) as *mut bool)).wrapping_offset((master) as isize)) = ((0 as i32)) != 0;
                rc = cam_cci_read(sd, c_ctrl);
                if (rc) != 0 {
                    if (*(cci_dev)).is_probing {
                        { cam_print_log((3 as i32), (14 as i32), (3 as i32), ((b"cam_cci_read_bytes_v_1_2\0".as_ptr()) as *const u8), (2369 as i32), ((b"CCI%d_I2C_M%d failed to read rc: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, rc);
 };
                    } else {
                        { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_read_bytes_v_1_2\0".as_ptr()) as *const u8), (2372 as i32), ((b"CCI%d_I2C_M%d failed to read rc: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, rc);
 };
                    }
                    break '__lbl_ERROR;
                }
                if ((((read_bytes) as i32)) >= ((14 as i32))) {
                    { let __lp = ((&raw mut (*(read_cfg)).addr)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((((14 as i32)) as u32)); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (*(read_cfg)).data)) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset(((14 as i32)) as isize); *__lp = __nv; __nv };
                    { let __old = read_bytes; let __nv = __old.wrapping_sub((((14 as i32)) as u16)); read_bytes = __nv; __nv };
                } else {
                    read_bytes = (0 as u16);
                }
            }
            if !((read_bytes) != 0) { break '__kf_loop_1; }
        }
    } // label: ERROR
    return rc;
    0 as i32
}

// source line 2389
unsafe extern "C" fn cam_cci_read_bytes(mut sd: *mut v4l2_subdev, mut c_ctrl: *mut cam_cci_ctrl) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut cci_dev: *mut cci_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cci_device);
    let mut master: u32 = 0 as u32;
    let mut read_cfg: *mut cam_cci_read_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cci_read_cfg);
    let mut read_bytes: u16 = 0 as u16;
    '__lbl_ERROR: {
        rc = (0 as i32);
        cci_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cci_device);
        read_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cci_read_cfg);
        read_bytes = (0 as u16);
        if (((!(!(sd).is_null()))) || ((!(!(c_ctrl).is_null())))) {
            { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_read_bytes\0".as_ptr()) as *const u8), (2400 as i32), ((b"Invalid arg sd %pK c_ctrl %pK\0".as_ptr()) as *const u8), sd, c_ctrl);
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (!(!((*(c_ctrl)).cci_info).is_null())) {
            { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_read_bytes\0".as_ptr()) as *const u8), (2404 as i32), ((b"cci_info NULL\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        cci_dev = ((v4l2_get_subdevdata(((sd) as *const v4l2_subdev))) as *mut cci_device);
        if (!(!(cci_dev).is_null())) {
            { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_read_bytes\0".as_ptr()) as *const u8), (2409 as i32), ((b"cci_dev NULL\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (((*(cci_dev)).cci_state) != ((0 as u32))) {
            { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_read_bytes\0".as_ptr()) as *const u8), (2414 as i32), ((b"invalid CCI:%d state %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, (*(cci_dev)).cci_state);
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (((((*((*(c_ctrl)).cci_info)).cci_i2c_master) >= ((((2 as i32)) as u32)))) || ((((*((*(c_ctrl)).cci_info)).cci_i2c_master) < ((0 as u32))))) {
            { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_read_bytes\0".as_ptr()) as *const u8), (2420 as i32), ((b"Invalid I2C master addr\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        (*(cci_dev)).is_probing = (*(c_ctrl)).is_probing;
        master = (*((*(c_ctrl)).cci_info)).cci_i2c_master;
        read_cfg = (((&raw mut ((*(c_ctrl)).cfg).cci_i2c_read_cfg)) as *mut cam_cci_read_cfg);
        if (((!(((*(read_cfg)).num_byte) != 0))) || ((((((*(read_cfg)).num_byte) as i32)) > ((20480 as i32))))) {
            { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_read_bytes\0".as_ptr()) as *const u8), (2430 as i32), ((b"CCI%d_I2C_M%d read num bytes 0\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_ERROR;
        }
        read_bytes = (*(read_cfg)).num_byte;
        mutex_lock((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).mutex_q)) as *mut mutex)).wrapping_offset(((1 as i32)) as isize))) as *mut mutex));
        reinit_completion((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).rd_done)) as *mut completion));
        reinit_completion((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).th_complete)) as *mut completion));
        mutex_unlock((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).mutex_q)) as *mut mutex)).wrapping_offset(((1 as i32)) as isize))) as *mut mutex));
        { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_read_bytes\0".as_ptr()) as *const u8), (2448 as i32), ((b"CCI%d_I2C_M%d Bytes to read %u\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, ((read_bytes) as i32));
 };
}
 };
        '__kf_loop_1: loop {
            '__kf_dw_1: {
                if ((((read_bytes) as i32)) >= ((65535 as i32))) {
                    (*(read_cfg)).num_byte = (((65535 as i32)) as u16);
                } else {
                    (*(read_cfg)).num_byte = read_bytes;
                }
                if (((((*(read_cfg)).num_byte) as i32)) >= ((256 as i32))) {
                    rc = cam_cci_burst_read(sd, c_ctrl);
                } else {
                    rc = cam_cci_read(sd, c_ctrl);
                }
                if (rc) != 0 {
                    if (*(cci_dev)).is_probing {
                        { cam_print_log((3 as i32), (14 as i32), (3 as i32), ((b"cam_cci_read_bytes\0".as_ptr()) as *const u8), (2463 as i32), ((b"CCI%d_I2C_M%d Failed to read rc:%d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, rc);
 };
                    } else {
                        { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_read_bytes\0".as_ptr()) as *const u8), (2466 as i32), ((b"CCI%d_I2C_M%d Failed to read rc:%d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, rc);
 };
                    }
                    break '__lbl_ERROR;
                }
                if ((((read_bytes) as i32)) >= ((65535 as i32))) {
                    { let __lp = ((&raw mut (*(read_cfg)).addr)) as *mut u32; let __old = *__lp; let __nv = __old.wrapping_add((({ let __a: i32 = (65535 as i32); let __b: i32 = (((*(read_cfg)).data_type) as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32)); *__lp = __nv; __nv };
                    { let __lp = ((&raw mut (*(read_cfg)).data)) as *mut *mut u8; let __old = *__lp; let __nv = __old.wrapping_offset(((65535 as i32)) as isize); *__lp = __nv; __nv };
                    { let __old = read_bytes; let __nv = __old.wrapping_sub((((65535 as i32)) as u16)); read_bytes = __nv; __nv };
                } else {
                    read_bytes = (0 as u16);
                }
            }
            if !((read_bytes) != 0) { break '__kf_loop_1; }
        }
    } // label: ERROR
    return rc;
    0 as i32
}

// source line 2484
unsafe extern "C" fn cam_cci_i2c_set_sync_prms(mut sd: *mut v4l2_subdev, mut c_ctrl: *mut cam_cci_ctrl) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut cci_dev: *mut cci_device = ((v4l2_get_subdevdata(((sd) as *const v4l2_subdev))) as *mut cci_device);
    if (((!(!(cci_dev).is_null()))) || ((!(!(c_ctrl).is_null())))) {
        { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_i2c_set_sync_prms\0".as_ptr()) as *const u8), (2494 as i32), ((b"Failed: invalid params cci_dev:%pK, c_ctrl:%pK\0".as_ptr()) as *const u8), cci_dev, c_ctrl);
 };
        rc = ((22 as i32)).wrapping_neg();
        return rc;
    }
    (*(cci_dev)).cci_wait_sync_cfg = ((*(c_ctrl)).cfg).cci_wait_sync_cfg;
    (*(cci_dev)).valid_sync = (((if ((((((*(cci_dev)).cci_wait_sync_cfg).csid) as i32)) < ((0 as i32))) { (0 as i32) } else { (1 as i32) })) as u8);
    return rc;
}

// source line 2504
unsafe extern "C" fn cam_cci_release(mut sd: *mut v4l2_subdev, mut master: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut cci_dev: *mut cci_device = ((v4l2_get_subdevdata(((sd) as *const v4l2_subdev))) as *mut cci_device);
    if (!(!(cci_dev).is_null())) {
        { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_release\0".as_ptr()) as *const u8), (2512 as i32), ((b"cci_dev NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    rc = cam_cci_soc_release(cci_dev, master);
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_release\0".as_ptr()) as *const u8), (2519 as i32), ((b"CCI%d_I2C_M%d Failed in releasing the rc: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, rc);
 };
        return rc;
    }
    return rc;
}

// source line 2526
unsafe extern "C" fn cam_cci_write(mut sd: *mut v4l2_subdev, mut c_ctrl: *mut cam_cci_ctrl) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut cci_dev: *mut cci_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cci_device);
    let mut master: u32 = 0 as u32;
    let mut cci_master_info: *mut cam_cci_master_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cci_master_info);
    let mut i: u32 = 0 as u32;
    cci_dev = ((v4l2_get_subdevdata(((sd) as *const v4l2_subdev))) as *mut cci_device);
    if (((!(!(cci_dev).is_null()))) || ((!(!(c_ctrl).is_null())))) {
        { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_write\0".as_ptr()) as *const u8), (2539 as i32), ((b"Failed: invalid params cci_dev:%pK, c_ctrl:%pK\0".as_ptr()) as *const u8), cci_dev, c_ctrl);
 };
        rc = ((22 as i32)).wrapping_neg();
        return rc;
    }
    master = (*((*(c_ctrl)).cci_info)).cci_i2c_master;
    if (((((*((*(c_ctrl)).cci_info)).cci_i2c_master) >= ((((2 as i32)) as u32)))) || ((((*((*(c_ctrl)).cci_info)).cci_i2c_master) < ((0 as u32))))) {
        { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_write\0".as_ptr()) as *const u8), (2548 as i32), ((b"CCI%d_I2C_M%d Invalid I2C master addr\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master);
 };
        return ((22 as i32)).wrapping_neg();
    }
    cci_master_info = (((((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))) as *mut cam_cci_master_info);
    { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_write\0".as_ptr()) as *const u8), (2554 as i32), ((b"CCI%d_I2C_M%d ctrl_cmd = %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, (*(c_ctrl)).cmd);
 };
}
 };
    match (((*(c_ctrl)).cmd) as i128) {
        12 => '__kf_sw_1: {
            mutex_lock((((((((&raw mut (*(cci_master_info)).mutex_q)) as *mut mutex)).wrapping_offset(((1 as i32)) as isize))) as *mut mutex));
            rc = cam_cci_i2c_write(sd, c_ctrl, (((1 as i32)) as u32), (((1 as i32)) as u32));
            mutex_unlock((((((((&raw mut (*(cci_master_info)).mutex_q)) as *mut mutex)).wrapping_offset(((1 as i32)) as isize))) as *mut mutex));
            break '__kf_sw_1;
        },
        11 => '__kf_sw_1: {
            rc = cam_cci_i2c_write_async(sd, c_ctrl, (((1 as i32)) as u32), (((1 as i32)) as u32));
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            {
                i = (0 as u32);
                let mut __kf_first_2: bool = true;
                '__kf_loop_2: loop {
                    if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((((2 as i32)) as u32)))) { break '__kf_loop_2; }
                    if (mutex_trylock((((((((&raw mut (*(cci_master_info)).mutex_q)) as *mut mutex)).wrapping_offset((i) as isize))) as *mut mutex))) != 0 {
                        rc = cam_cci_i2c_write(sd, c_ctrl, i, (0 as u32));
                        mutex_unlock((((((((&raw mut (*(cci_master_info)).mutex_q)) as *mut mutex)).wrapping_offset((i) as isize))) as *mut mutex));
                        return rc;
                    }
                }
            }
            mutex_lock((((((((&raw mut (*(cci_master_info)).mutex_q)) as *mut mutex)).wrapping_offset(((0 as i32)) as isize))) as *mut mutex));
            rc = cam_cci_i2c_write(sd, c_ctrl, (0 as u32), (0 as u32));
            mutex_unlock((((((((&raw mut (*(cci_master_info)).mutex_q)) as *mut mutex)).wrapping_offset(((0 as i32)) as isize))) as *mut mutex));
            break '__kf_sw_1;
        },
        7 | 8 => '__kf_sw_1: {
            mutex_lock((((((((&raw mut (*(cci_master_info)).mutex_q)) as *mut mutex)).wrapping_offset(((0 as i32)) as isize))) as *mut mutex));
            rc = cam_cci_i2c_write(sd, c_ctrl, (0 as u32), (0 as u32));
            mutex_unlock((((((((&raw mut (*(cci_master_info)).mutex_q)) as *mut mutex)).wrapping_offset(((0 as i32)) as isize))) as *mut mutex));
            break '__kf_sw_1;
        },
        9 => '__kf_sw_1: {
            rc = cam_cci_i2c_write_async(sd, c_ctrl, (0 as u32), (0 as u32));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            rc = ((515 as i32)).wrapping_neg();
        },
    }
    return rc;
}

// source line 2599
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cci_core_cfg(mut sd: *mut v4l2_subdev, mut cci_ctrl: *mut cam_cci_ctrl) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut cci_dev: *mut cci_device = ((v4l2_get_subdevdata(((sd) as *const v4l2_subdev))) as *mut cci_device);
    let mut master: u32 = (((2 as i32)) as u32);
    if (!(!(cci_dev).is_null())) {
        { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_core_cfg\0".as_ptr()) as *const u8), (2607 as i32), ((b"CCI_DEV is null\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(cci_ctrl).is_null())) {
        { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_core_cfg\0".as_ptr()) as *const u8), (2612 as i32), ((b"CCI%d_I2C_M%d CCI_CTRL IS NULL\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master);
 };
        return ((22 as i32)).wrapping_neg();
    }
    master = (*((*(cci_ctrl)).cci_info)).cci_i2c_master;
    if ((master) >= ((((2 as i32)) as u32))) {
        { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_core_cfg\0".as_ptr()) as *const u8), (2618 as i32), ((b"INVALID MASTER: %d\0".as_ptr()) as *const u8), master);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((((((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset((master) as isize))).status) < ((0 as i32)))) && ((((*(cci_ctrl)).cmd) != ((((1 as i32)) as u32))))) {
        { cam_print_log((3 as i32), (14 as i32), (2 as i32), ((b"cam_cci_core_cfg\0".as_ptr()) as *const u8), (2623 as i32), ((b"CCI hardware is resetting\0".as_ptr()) as *const u8));
 };
        return ((11 as i32)).wrapping_neg();
    }
    (*(cci_dev)).is_probing = ((0 as i32)) != 0;
    { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_core_cfg\0".as_ptr()) as *const u8), (2627 as i32), ((b"CCI%d_I2C_M%d cmd = %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, master, (*(cci_ctrl)).cmd);
 };
}
 };
    match (((*(cci_ctrl)).cmd) as i128) {
        0 => '__kf_sw_1: {
            mutex_lock((((&raw mut (*(cci_dev)).init_mutex)) as *mut mutex));
            rc = cam_cci_init(sd, cci_ctrl);
            mutex_unlock((((&raw mut (*(cci_dev)).init_mutex)) as *mut mutex));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            mutex_lock((((&raw mut (*(cci_dev)).init_mutex)) as *mut mutex));
            rc = cam_cci_release(sd, master);
            mutex_unlock((((&raw mut (*(cci_dev)).init_mutex)) as *mut mutex));
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            if (((*(cci_dev)).hw_version) == ((((268566537 as i32)) as u32))) {
                { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_core_cfg\0".as_ptr()) as *const u8), (2646 as i32), ((b"cci-v1.2 no burst read\0".as_ptr()) as *const u8));
 };
}
 };
                rc = cam_cci_read_bytes_v_1_2(sd, cci_ctrl);
            } else {
                rc = cam_cci_read_bytes(sd, cci_ctrl);
            }
            break '__kf_sw_1;
        },
        6 | 7 | 8 | 11 | 9 | 12 => '__kf_sw_1: {
            rc = cam_cci_write(sd, cci_ctrl);
            break '__kf_sw_1;
        },
        10 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            rc = cam_cci_i2c_set_sync_prms(sd, cci_ctrl);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            rc = ((515 as i32)).wrapping_neg();
        },
    }
    (*(cci_ctrl)).status = rc;
    { if core::hint::unlikely(((rc) < ((0 as i32)))) {
    cam_debug_hw_trigger((((14 as i32)) as u32), ((rc) < ((0 as i32))));
    { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_core_cfg\0".as_ptr()) as *const u8), (2673 as i32), ((b"rc: %d\0".as_ptr()) as *const u8), rc);
 };
}
 };
    return rc;
}

// source line 2680
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cci_client_ops(mut sd: *mut v4l2_subdev, mut cmd: u32, mut cci_ctrl: *mut cam_cci_ctrl) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (!(!(sd).is_null())) {
        { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_client_ops\0".as_ptr()) as *const u8), (2686 as i32), ((b"Invalid subdev pointer\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(!(cci_ctrl).is_null())) {
        { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_client_ops\0".as_ptr()) as *const u8), (2691 as i32), ((b"Invalid cci_ctrl pointer\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    match ((cmd) as i128) {
        3225966295 => '__kf_sw_1: {
            rc = cam_cci_core_cfg(sd, cci_ctrl);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_client_ops\0".as_ptr()) as *const u8), (2700 as i32), ((b"Invalid cmd: %u\0".as_ptr()) as *const u8), cmd);
 };
            rc = ((22 as i32)).wrapping_neg();
        },
    }
    return rc;
}

