// ===========================================================================
// LAYER 1: Module Core Logic — cam_cci_dev
// Source: qcom/opensource/camera-kernel/drivers/cam_sensor_module/cam_cci/cam_cci_dev.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_camera_c0_t111_trace_cam_cci_burst"]
    fn trace_cam_cci_burst(idx: i32, m: i32, q: i32, msg: *const u8, val: u32);
}

mod __globals {
    #![allow(unused_imports)]
    use crate::types::*;
    use crate::kabi::*;
    use super::*;
    use crate::__exports::*;
    pub static mut g_cci_subdev: [*mut v4l2_subdev; 3] = unsafe { { let mut __init: [*mut v4l2_subdev; 3] = core::mem::zeroed();
__init[0] = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_subdev);
__init } };
    pub static mut debugfs_root: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    pub static mut debugfs_qup: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    pub static mut cci_irq_queue: [cci_irq_data; 100] = unsafe { { let mut __init: [cci_irq_data; 100] = core::mem::zeroed();
__init } };
    pub static mut head: i32 = 0 as i32;
    pub static mut tail: i32 = 0 as i32;
    pub static mut cci_subdev_core_ops: v4l2_subdev_core_ops = unsafe { { let mut __init: v4l2_subdev_core_ops = core::mem::zeroed();
__init.ioctl = Some(cam_cci_subdev_ioctl);
__init.interrupt_service_routine = Some(cam_cci_irq_routine);
__init } };
    pub static cci_subdev_ops: v4l2_subdev_ops = unsafe { { let mut __init: v4l2_subdev_ops = core::mem::zeroed();
__init.core = (((((&raw mut (cci_subdev_core_ops))) as *mut v4l2_subdev_core_ops)) as *const v4l2_subdev_core_ops);
__init } };
    pub static cci_subdev_intern_ops: v4l2_subdev_internal_ops = unsafe { core::mem::zeroed() };
    pub static cam_cci_debug: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(cam_cci_debug_open);
__init.release = Some(simple_attr_release);
__init.read = Some(debugfs_attr_read);
__init.write = Some(debugfs_attr_write);
__init } };
    pub static cam_cci_component_ops: component_ops = unsafe { { let mut __init: component_ops = core::mem::zeroed();
__init.bind = Some(cam_cci_component_bind);
__init.unbind = Some(cam_cci_component_unbind);
__init } };
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static cam_cci_dt_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 99u8;
__init[0].compatible[6] = 99u8;
__init[0].compatible[7] = 105u8;
__init } };
    #[unsafe(no_mangle)]
    pub static mut cci_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(cam_cci_platform_probe);
__init.remove = Some(cam_cci_device_remove);
__init.driver.name = ((b"cam-cci-driver\0".as_ptr()) as *const u8);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.driver.of_match_table = (((&raw const (cam_cci_dt_match))) as *const of_device_id);
__init.driver.suppress_bind_attrs = ((1 as i32)) != 0;
__init } };
}
use __globals::g_cci_subdev;
use __globals::debugfs_root;
use __globals::debugfs_qup;
use __globals::cci_irq_queue;
use __globals::head;
use __globals::tail;
use __globals::cci_subdev_core_ops;
use __globals::cci_subdev_ops;
use __globals::cci_subdev_intern_ops;
use __globals::cam_cci_debug;
use __globals::cam_cci_component_ops;
use __globals::cam_cci_dt_match;
pub use __globals::cci_driver;

core::arch::global_asm!(".globl __mod_device_table__kmod_camera__of__cam_cci_dt_match\n.set __mod_device_table__kmod_camera__of__cam_cci_dt_match, cam_cci_dt_match\n.type __mod_device_table__kmod_camera__of__cam_cci_dt_match, %object\n.size __mod_device_table__kmod_camera__of__cam_cci_dt_match, 400");

// source line 39
#[inline(always)]
unsafe extern "C" fn increment_index(mut index: i32) -> i32 {
    return { let __a: i32 = ((index).wrapping_add((1 as i32))); let __b: i32 = (100 as i32); if __b == 0 || (__a == i32::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a % __b };
}

// source line 44
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cci_get_subdev(mut cci_dev_index: i32) -> *mut v4l2_subdev {
    let mut sub_device: *mut v4l2_subdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_subdev);
    if ((((cci_dev_index) < ((3 as i32)))) && ((((*((((&raw mut (g_cci_subdev))) as *mut *mut v4l2_subdev)).wrapping_offset((cci_dev_index) as isize))) != ((core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_subdev))))) {
        sub_device = (*((((&raw mut (g_cci_subdev))) as *mut *mut v4l2_subdev)).wrapping_offset((cci_dev_index) as isize));
    } else {
        { cam_print_log((3 as i32), (14 as i32), (2 as i32), ((b"cam_cci_get_subdev\0".as_ptr()) as *const u8), (52 as i32), ((b"CCI subdev not available at Index: %u, MAX_CCI : %u\0".as_ptr()) as *const u8), cci_dev_index, (3 as i32));
 };
    }
    return sub_device;
}

// source line 57
unsafe extern "C" fn cam_cci_subdev_ioctl(mut sd: *mut v4l2_subdev, mut cmd: u32, mut arg: *mut core::ffi::c_void) -> i64 {
    let mut rc: i32 = (0 as i32);
    if ((arg) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void))) {
        { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_subdev_ioctl\0".as_ptr()) as *const u8), (63 as i32), ((b"Args is Null\0".as_ptr()) as *const u8));
 };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    match ((cmd) as i128) {
        3225966295 => '__kf_sw_1: {
            rc = ((95 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
        3222820544 => '__kf_sw_1: {
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_subdev_ioctl\0".as_ptr()) as *const u8), (74 as i32), ((b"Invalid ioctl cmd: %d\0".as_ptr()) as *const u8), cmd);
 };
            rc = ((515 as i32)).wrapping_neg();
        },
    }
    return ((rc) as i64);
}

// source line 89
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cci_irq(mut irq_num: i32, mut data: *mut core::ffi::c_void) -> u32 {
    let mut irq_status0: u32 = 0 as u32;
    let mut irq_status1: u32 = 0 as u32;
    let mut reg_bmsk: u32 = 0 as u32;
    let mut irq_update_rd_done: u32 = (0 as u32);
    let mut cci_dev: *mut cci_device = ((data) as *mut cci_device);
    let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*(cci_dev)).soc_info)) as *mut cam_hw_soc_info);
    let mut base: *mut core::ffi::c_void = ((*((((&raw mut (*(soc_info)).reg_map)) as *mut cam_soc_reg_map)).wrapping_offset(((0 as i32)) as isize))).mem_base;
    let mut flags: u64 = 0 as u64;
    let mut rd_done_th_assert: bool = ((0 as i32)) != 0;
    let mut cci_master_info: *mut cam_cci_master_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cci_master_info);
    let mut rc: u32 = (((1 as i32)) as u32);
    let mut next_head: i32 = 0 as i32;
    irq_status0 = cam_io_r_mb((((base) as *mut u8).wrapping_offset(((3084 as i32)) as isize) as *mut core::ffi::c_void));
    irq_status1 = cam_io_r_mb((((base) as *mut u8).wrapping_offset(((3096 as i32)) as isize) as *mut core::ffi::c_void));
    { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_irq\0".as_ptr()) as *const u8), (107 as i32), ((b"BASE: %p, irq0:%x irq1:%x\0".as_ptr()) as *const u8), base, irq_status0, irq_status1);
 };
}
 };
    cam_io_w_mb(irq_status0, (((base) as *mut u8).wrapping_offset(((3080 as i32)) as isize) as *mut core::ffi::c_void));
    cam_io_w_mb(irq_status1, (((base) as *mut u8).wrapping_offset(((3092 as i32)) as isize) as *mut core::ffi::c_void));
    reg_bmsk = (((14483456 as i32)) as u32);
    if (((((irq_status1) & ((((1048576 as i32)) as u32)))) != 0) && ((!((((irq_status0) & ((((4096 as i32)) as u32)))) != 0)))) {
        { let __old = reg_bmsk; let __nv = (__old & ((((!((1048576 as i32)))) as u32))); reg_bmsk = __nv; __nv };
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
        { let __lp = ((&raw mut (*(cci_dev)).irqs_disabled)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1048576 as i32)) as u32))); *__lp = __nv; __nv };
        spin_unlock_irqrestore((((&raw mut (*(cci_dev)).lock_status)) as *mut spinlock), flags);
    }
    if (((((irq_status1) & ((((65536 as i32)) as u32)))) != 0) && ((!((((irq_status0) & ((((1 as i32)) as u32)))) != 0)))) {
        { let __old = reg_bmsk; let __nv = (__old & ((((!((65536 as i32)))) as u32))); reg_bmsk = __nv; __nv };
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
        { let __lp = ((&raw mut (*(cci_dev)).irqs_disabled)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((65536 as i32)) as u32))); *__lp = __nv; __nv };
        spin_unlock_irqrestore((((&raw mut (*(cci_dev)).lock_status)) as *mut spinlock), flags);
    }
    if ((reg_bmsk) != ((((14483456 as i32)) as u32))) {
        cam_io_w_mb(reg_bmsk, (((base) as *mut u8).wrapping_offset(((3088 as i32)) as isize) as *mut core::ffi::c_void));
        { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_irq\0".as_ptr()) as *const u8), (134 as i32), ((b"Updating the reg mask for irq1: 0x%x\0".as_ptr()) as *const u8), reg_bmsk);
 };
}
 };
    } else {
        if (((((irq_status0) & ((((1 as i32)) as u32)))) != 0) || ((((irq_status0) & ((((4096 as i32)) as u32)))) != 0)) {
            if (((irq_status0) & ((((1 as i32)) as u32)))) != 0 {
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
                if ((((*(cci_dev)).irqs_disabled) & ((((65536 as i32)) as u32)))) != 0 {
                    { let __old = irq_update_rd_done; let __nv = (__old | ((((65536 as i32)) as u32))); irq_update_rd_done = __nv; __nv };
                    { let __lp = ((&raw mut (*(cci_dev)).irqs_disabled)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((65536 as i32)))) as u32))); *__lp = __nv; __nv };
                }
                spin_unlock_irqrestore((((&raw mut (*(cci_dev)).lock_status)) as *mut spinlock), flags);
            }
            if (((irq_status0) & ((((4096 as i32)) as u32)))) != 0 {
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
                if ((((*(cci_dev)).irqs_disabled) & ((((1048576 as i32)) as u32)))) != 0 {
                    { let __old = irq_update_rd_done; let __nv = (__old | ((((1048576 as i32)) as u32))); irq_update_rd_done = __nv; __nv };
                    { let __lp = ((&raw mut (*(cci_dev)).irqs_disabled)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((1048576 as i32)))) as u32))); *__lp = __nv; __nv };
                }
                spin_unlock_irqrestore((((&raw mut (*(cci_dev)).lock_status)) as *mut spinlock), flags);
            }
        }
    }
    if ((irq_update_rd_done) != ((0 as u32))) {
        { let __old = irq_update_rd_done; let __nv = (__old | (cam_io_r_mb((((base) as *mut u8).wrapping_offset(((3088 as i32)) as isize) as *mut core::ffi::c_void)))); irq_update_rd_done = __nv; __nv };
        cam_io_w_mb(irq_update_rd_done, (((base) as *mut u8).wrapping_offset(((3088 as i32)) as isize) as *mut core::ffi::c_void));
    }
    cam_io_w_mb((((1 as i32)) as u32), (((base) as *mut u8).wrapping_offset(((3072 as i32)) as isize) as *mut core::ffi::c_void));
    if (((irq_status0) & ((((16777216 as i32)) as u32)))) != 0 {
        let mut cci_master_info: *mut cam_cci_master_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_cci_master_info);
        if ((((((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((0 as i32)) as isize))).reset_pending) as i32)) == ((1 as i32))) {
            cci_master_info = (((((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((0 as i32)) as isize))) as *mut cam_cci_master_info);
            ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((0 as i32)) as isize))).reset_pending = (0 as u8);
            if (!(((*(cci_master_info)).status) != 0)) {
                complete((((&raw mut (*(cci_master_info)).reset_complete)) as *mut completion));
            }
            complete_all((((&raw mut (*(cci_master_info)).rd_done)) as *mut completion));
            complete_all((((&raw mut (*(cci_master_info)).th_complete)) as *mut completion));
        }
        if ((((((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((1 as i32)) as isize))).reset_pending) as i32)) == ((1 as i32))) {
            cci_master_info = (((((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((1 as i32)) as isize))) as *mut cam_cci_master_info);
            ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((1 as i32)) as isize))).reset_pending = (0 as u8);
            if (!(((*(cci_master_info)).status) != 0)) {
                complete((((&raw mut (*(cci_master_info)).reset_complete)) as *mut completion));
            }
            complete_all((((&raw mut (*(cci_master_info)).rd_done)) as *mut completion));
            complete_all((((&raw mut (*(cci_master_info)).th_complete)) as *mut completion));
        }
    }
    if (((((irq_status0) & ((((1 as i32)) as u32)))) != 0) && ((((irq_status1) & ((((65536 as i32)) as u32)))) != 0)) {
        ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((0 as i32)) as isize))).status = (0 as i32);
        rd_done_th_assert = ((1 as i32)) != 0;
        complete((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((0 as i32)) as isize))).th_complete)) as *mut completion));
        complete((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((0 as i32)) as isize))).rd_done)) as *mut completion));
    }
    if (((((irq_status0) & ((((1 as i32)) as u32)))) != 0) && ((!(rd_done_th_assert)))) {
        ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((0 as i32)) as isize))).status = (0 as i32);
        rd_done_th_assert = ((1 as i32)) != 0;
        if (*((((&raw mut (*(cci_dev)).is_burst_read)) as *mut bool)).wrapping_offset(((0 as i32)) as isize)) {
            complete((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((0 as i32)) as isize))).th_complete)) as *mut completion));
        }
        complete((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((0 as i32)) as isize))).rd_done)) as *mut completion));
    }
    if (((((irq_status1) & ((((65536 as i32)) as u32)))) != 0) && ((!(rd_done_th_assert)))) {
        ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((0 as i32)) as isize))).status = (0 as i32);
        complete((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((0 as i32)) as isize))).th_complete)) as *mut completion));
    }
    if (((irq_status1) & ((((4194304 as i32)) as u32)))) != 0 {
        cci_master_info = (((((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((1 as i32)) as isize))) as *mut cam_cci_master_info);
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
        trace_cam_cci_burst(((((*(cci_dev)).soc_info).index) as i32), (1 as i32), (0 as i32), ((b"th_irq honoured irq1\0".as_ptr()) as *const u8), irq_status1);
        { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_irq\0".as_ptr()) as *const u8), (221 as i32), ((b"CCI%d_M1_Q0: th_irq honoured irq1: 0x%x th_irq_ref_cnt: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, irq_status1, (*((((&raw mut (*(cci_master_info)).th_irq_ref_cnt)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
 };
}
 };
        if (((*((((&raw mut (*(cci_master_info)).th_irq_ref_cnt)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) == ((((1 as i32)) as u32))) {
            complete((((((((&raw mut (*(cci_master_info)).th_burst_complete)) as *mut completion)).wrapping_offset(((0 as i32)) as isize))) as *mut completion));
        } else {
            { let __lp = ((((((&raw mut (*(cci_master_info)).th_irq_ref_cnt)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            next_head = increment_index(head);
            if ((next_head) == (tail)) {
                { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_irq\0".as_ptr()) as *const u8), (232 as i32), ((b"CCI%d_M1_Q0 CPU Scheduing Issue: Unable to process BURST\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index);
 };
                rc = (0 as u32);
            } else {
                ((*((((&raw mut (cci_irq_queue))) as *mut cci_irq_data)).wrapping_offset((head) as isize))).irq_status0 = irq_status0;
                ((*((((&raw mut (cci_irq_queue))) as *mut cci_irq_data)).wrapping_offset((head) as isize))).irq_status1 = irq_status1;
                ((*((((&raw mut (cci_irq_queue))) as *mut cci_irq_data)).wrapping_offset((head) as isize))).master = (((1 as i32)) as u32);
                ((*((((&raw mut (cci_irq_queue))) as *mut cci_irq_data)).wrapping_offset((head) as isize))).queue = (0 as u32);
                ((*((((&raw mut (cci_irq_queue))) as *mut cci_irq_data)).wrapping_offset((head) as isize))).is_valid = (1 as i32);
                head = next_head;
                rc = (((2 as i32)) as u32);
            }
        }
        spin_unlock_irqrestore((((&raw mut (*(cci_dev)).lock_status)) as *mut spinlock), flags);
    }
    if (((irq_status1) & ((((8388608 as i32)) as u32)))) != 0 {
        cci_master_info = (((((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((1 as i32)) as isize))) as *mut cam_cci_master_info);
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
        trace_cam_cci_burst(((((*(cci_dev)).soc_info).index) as i32), (1 as i32), (1 as i32), ((b"th_irq honoured irq1\0".as_ptr()) as *const u8), irq_status1);
        { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_irq\0".as_ptr()) as *const u8), (256 as i32), ((b"CCI%d_M1_Q1: th_irq honoured irq1: 0x%x th_irq_ref_cnt: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, irq_status1, (*((((&raw mut (*(cci_master_info)).th_irq_ref_cnt)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
 };
}
 };
        if (((*((((&raw mut (*(cci_master_info)).th_irq_ref_cnt)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) == ((((1 as i32)) as u32))) {
            complete((((((((&raw mut (*(cci_master_info)).th_burst_complete)) as *mut completion)).wrapping_offset(((1 as i32)) as isize))) as *mut completion));
        } else {
            { let __lp = ((((((&raw mut (*(cci_master_info)).th_irq_ref_cnt)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            next_head = increment_index(head);
            if ((next_head) == (tail)) {
                { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_irq\0".as_ptr()) as *const u8), (267 as i32), ((b"CCI%d_M1_Q0 CPU Scheduing Issue: Unable to process BURST\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index);
 };
                rc = (0 as u32);
            } else {
                ((*((((&raw mut (cci_irq_queue))) as *mut cci_irq_data)).wrapping_offset((head) as isize))).irq_status0 = irq_status0;
                ((*((((&raw mut (cci_irq_queue))) as *mut cci_irq_data)).wrapping_offset((head) as isize))).irq_status1 = irq_status1;
                ((*((((&raw mut (cci_irq_queue))) as *mut cci_irq_data)).wrapping_offset((head) as isize))).master = (((1 as i32)) as u32);
                ((*((((&raw mut (cci_irq_queue))) as *mut cci_irq_data)).wrapping_offset((head) as isize))).queue = (((1 as i32)) as u32);
                ((*((((&raw mut (cci_irq_queue))) as *mut cci_irq_data)).wrapping_offset((head) as isize))).is_valid = (1 as i32);
                head = next_head;
                rc = (((2 as i32)) as u32);
            }
        }
        spin_unlock_irqrestore((((&raw mut (*(cci_dev)).lock_status)) as *mut spinlock), flags);
    }
    if (((irq_status1) & ((((262144 as i32)) as u32)))) != 0 {
        cci_master_info = (((((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((0 as i32)) as isize))) as *mut cam_cci_master_info);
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
        trace_cam_cci_burst(((((*(cci_dev)).soc_info).index) as i32), (0 as i32), (0 as i32), ((b"th_irq honoured irq1\0".as_ptr()) as *const u8), irq_status1);
        { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_irq\0".as_ptr()) as *const u8), (291 as i32), ((b"CCI%d_M0_Q0: th_irq honoured irq1: 0x%x th_irq_ref_cnt: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, irq_status1, (*((((&raw mut (*(cci_master_info)).th_irq_ref_cnt)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)));
 };
}
 };
        if (((*((((&raw mut (*(cci_master_info)).th_irq_ref_cnt)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) == ((((1 as i32)) as u32))) {
            complete((((((((&raw mut (*(cci_master_info)).th_burst_complete)) as *mut completion)).wrapping_offset(((0 as i32)) as isize))) as *mut completion));
        } else {
            { let __lp = ((((((&raw mut (*(cci_master_info)).th_irq_ref_cnt)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            next_head = increment_index(head);
            if ((next_head) == (tail)) {
                { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_irq\0".as_ptr()) as *const u8), (302 as i32), ((b"CCI%d_M1_Q0 CPU Scheduing Issue: Unable to process BURST\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index);
 };
                rc = (0 as u32);
            } else {
                ((*((((&raw mut (cci_irq_queue))) as *mut cci_irq_data)).wrapping_offset((head) as isize))).irq_status0 = irq_status0;
                ((*((((&raw mut (cci_irq_queue))) as *mut cci_irq_data)).wrapping_offset((head) as isize))).irq_status1 = irq_status1;
                ((*((((&raw mut (cci_irq_queue))) as *mut cci_irq_data)).wrapping_offset((head) as isize))).master = (0 as u32);
                ((*((((&raw mut (cci_irq_queue))) as *mut cci_irq_data)).wrapping_offset((head) as isize))).queue = (0 as u32);
                ((*((((&raw mut (cci_irq_queue))) as *mut cci_irq_data)).wrapping_offset((head) as isize))).is_valid = (1 as i32);
                head = next_head;
                rc = (((2 as i32)) as u32);
            }
        }
        spin_unlock_irqrestore((((&raw mut (*(cci_dev)).lock_status)) as *mut spinlock), flags);
    }
    if (((irq_status1) & ((((524288 as i32)) as u32)))) != 0 {
        cci_master_info = (((((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((0 as i32)) as isize))) as *mut cam_cci_master_info);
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
        trace_cam_cci_burst(((((*(cci_dev)).soc_info).index) as i32), (0 as i32), (1 as i32), ((b"th_irq honoured irq1\0".as_ptr()) as *const u8), irq_status1);
        { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_irq\0".as_ptr()) as *const u8), (326 as i32), ((b"CCI%d_M0_Q1: th_irq honoured irq1: 0x%x th_irq_ref_cnt: %d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index, irq_status1, (*((((&raw mut (*(cci_master_info)).th_irq_ref_cnt)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)));
 };
}
 };
        if (((*((((&raw mut (*(cci_master_info)).th_irq_ref_cnt)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) == ((((1 as i32)) as u32))) {
            complete((((((((&raw mut (*(cci_master_info)).th_burst_complete)) as *mut completion)).wrapping_offset(((1 as i32)) as isize))) as *mut completion));
        } else {
            { let __lp = ((((((&raw mut (*(cci_master_info)).th_irq_ref_cnt)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            next_head = increment_index(head);
            if ((next_head) == (tail)) {
                { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_irq\0".as_ptr()) as *const u8), (337 as i32), ((b"CCI%d_M1_Q0 CPU Scheduing Issue: Unable to process BURST\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index);
 };
                rc = (0 as u32);
            } else {
                ((*((((&raw mut (cci_irq_queue))) as *mut cci_irq_data)).wrapping_offset((head) as isize))).irq_status0 = irq_status0;
                ((*((((&raw mut (cci_irq_queue))) as *mut cci_irq_data)).wrapping_offset((head) as isize))).irq_status1 = irq_status1;
                ((*((((&raw mut (cci_irq_queue))) as *mut cci_irq_data)).wrapping_offset((head) as isize))).master = (0 as u32);
                ((*((((&raw mut (cci_irq_queue))) as *mut cci_irq_data)).wrapping_offset((head) as isize))).queue = (((1 as i32)) as u32);
                ((*((((&raw mut (cci_irq_queue))) as *mut cci_irq_data)).wrapping_offset((head) as isize))).is_valid = (1 as i32);
                head = next_head;
                rc = (((2 as i32)) as u32);
            }
        }
        spin_unlock_irqrestore((((&raw mut (*(cci_dev)).lock_status)) as *mut spinlock), flags);
    }
    if (((irq_status0) & ((((16 as i32)) as u32)))) != 0 {
        let mut cci_master_info: *mut cam_cci_master_info = (((((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((0 as i32)) as isize))) as *mut cam_cci_master_info);
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((0 as i32)) as isize))).lock_q)) as *mut spinlock)).wrapping_offset(((0 as i32)) as isize))) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        atomic_set((((((((&raw mut (*(cci_master_info)).q_free)) as *mut atomic_t)).wrapping_offset(((0 as i32)) as isize))) as *mut atomic_t), (0 as i32));
        (*(cci_master_info)).status = (0 as i32);
        if ((atomic_read((((((((((&raw mut (*(cci_master_info)).done_pending)) as *mut atomic_t)).wrapping_offset(((0 as i32)) as isize))) as *mut atomic_t)) as *const atomic_t))) == ((1 as i32))) {
            complete((((((((&raw mut (*(cci_master_info)).report_q)) as *mut completion)).wrapping_offset(((0 as i32)) as isize))) as *mut completion));
            atomic_set((((((((&raw mut (*(cci_master_info)).done_pending)) as *mut atomic_t)).wrapping_offset(((0 as i32)) as isize))) as *mut atomic_t), (0 as i32));
        }
        spin_unlock_irqrestore((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((0 as i32)) as isize))).lock_q)) as *mut spinlock)).wrapping_offset(((0 as i32)) as isize))) as *mut spinlock), flags);
    }
    if (((irq_status0) & ((((256 as i32)) as u32)))) != 0 {
        let mut cci_master_info: *mut cam_cci_master_info = (((((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((0 as i32)) as isize))) as *mut cam_cci_master_info);
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((0 as i32)) as isize))).lock_q)) as *mut spinlock)).wrapping_offset(((1 as i32)) as isize))) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        atomic_set((((((((&raw mut (*(cci_master_info)).q_free)) as *mut atomic_t)).wrapping_offset(((1 as i32)) as isize))) as *mut atomic_t), (0 as i32));
        (*(cci_master_info)).status = (0 as i32);
        if ((atomic_read((((((((((&raw mut (*(cci_master_info)).done_pending)) as *mut atomic_t)).wrapping_offset(((1 as i32)) as isize))) as *mut atomic_t)) as *const atomic_t))) == ((1 as i32))) {
            complete((((((((&raw mut (*(cci_master_info)).report_q)) as *mut completion)).wrapping_offset(((1 as i32)) as isize))) as *mut completion));
            atomic_set((((((((&raw mut (*(cci_master_info)).done_pending)) as *mut atomic_t)).wrapping_offset(((1 as i32)) as isize))) as *mut atomic_t), (0 as i32));
        }
        spin_unlock_irqrestore((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((0 as i32)) as isize))).lock_q)) as *mut spinlock)).wrapping_offset(((1 as i32)) as isize))) as *mut spinlock), flags);
    }
    rd_done_th_assert = ((0 as i32)) != 0;
    if (((((irq_status0) & ((((4096 as i32)) as u32)))) != 0) && ((((irq_status1) & ((((1048576 as i32)) as u32)))) != 0)) {
        ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((1 as i32)) as isize))).status = (0 as i32);
        rd_done_th_assert = ((1 as i32)) != 0;
        complete((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((1 as i32)) as isize))).th_complete)) as *mut completion));
        complete((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((1 as i32)) as isize))).rd_done)) as *mut completion));
    }
    if (((((irq_status0) & ((((4096 as i32)) as u32)))) != 0) && ((!(rd_done_th_assert)))) {
        ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((1 as i32)) as isize))).status = (0 as i32);
        rd_done_th_assert = ((1 as i32)) != 0;
        if (*((((&raw mut (*(cci_dev)).is_burst_read)) as *mut bool)).wrapping_offset(((1 as i32)) as isize)) {
            complete((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((1 as i32)) as isize))).th_complete)) as *mut completion));
        }
        complete((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((1 as i32)) as isize))).rd_done)) as *mut completion));
    }
    if (((((irq_status1) & ((((1048576 as i32)) as u32)))) != 0) && ((!(rd_done_th_assert)))) {
        ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((1 as i32)) as isize))).status = (0 as i32);
        complete((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((1 as i32)) as isize))).th_complete)) as *mut completion));
    }
    if (((irq_status0) & ((((65536 as i32)) as u32)))) != 0 {
        let mut cci_master_info: *mut cam_cci_master_info = (((((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((1 as i32)) as isize))) as *mut cam_cci_master_info);
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((1 as i32)) as isize))).lock_q)) as *mut spinlock)).wrapping_offset(((0 as i32)) as isize))) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        atomic_set((((((((&raw mut (*(cci_master_info)).q_free)) as *mut atomic_t)).wrapping_offset(((0 as i32)) as isize))) as *mut atomic_t), (0 as i32));
        (*(cci_master_info)).status = (0 as i32);
        if ((atomic_read((((((((((&raw mut (*(cci_master_info)).done_pending)) as *mut atomic_t)).wrapping_offset(((0 as i32)) as isize))) as *mut atomic_t)) as *const atomic_t))) == ((1 as i32))) {
            complete((((((((&raw mut (*(cci_master_info)).report_q)) as *mut completion)).wrapping_offset(((0 as i32)) as isize))) as *mut completion));
            atomic_set((((((((&raw mut (*(cci_master_info)).done_pending)) as *mut atomic_t)).wrapping_offset(((0 as i32)) as isize))) as *mut atomic_t), (0 as i32));
        }
        spin_unlock_irqrestore((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((1 as i32)) as isize))).lock_q)) as *mut spinlock)).wrapping_offset(((0 as i32)) as isize))) as *mut spinlock), flags);
    }
    if (((irq_status0) & ((((1048576 as i32)) as u32)))) != 0 {
        let mut cci_master_info: *mut cam_cci_master_info = (((((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((1 as i32)) as isize))) as *mut cam_cci_master_info);
        {
            {
                (1 as i32);
                flags = _raw_spin_lock_irqsave(spinlock_check((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((1 as i32)) as isize))).lock_q)) as *mut spinlock)).wrapping_offset(((1 as i32)) as isize))) as *mut spinlock)));
            }
            {
            }
            {
            }
        }
        atomic_set((((((((&raw mut (*(cci_master_info)).q_free)) as *mut atomic_t)).wrapping_offset(((1 as i32)) as isize))) as *mut atomic_t), (0 as i32));
        (*(cci_master_info)).status = (0 as i32);
        if ((atomic_read((((((((((&raw mut (*(cci_master_info)).done_pending)) as *mut atomic_t)).wrapping_offset(((1 as i32)) as isize))) as *mut atomic_t)) as *const atomic_t))) == ((1 as i32))) {
            complete((((((((&raw mut (*(cci_master_info)).report_q)) as *mut completion)).wrapping_offset(((1 as i32)) as isize))) as *mut completion));
            atomic_set((((((((&raw mut (*(cci_master_info)).done_pending)) as *mut atomic_t)).wrapping_offset(((1 as i32)) as isize))) as *mut atomic_t), (0 as i32));
        }
        spin_unlock_irqrestore((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((1 as i32)) as isize))).lock_q)) as *mut spinlock)).wrapping_offset(((1 as i32)) as isize))) as *mut spinlock), flags);
    }
    if (((irq_status1) & ((((131072 as i32)) as u32)))) != 0 {
        { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_irq\0".as_ptr()) as *const u8), (443 as i32), ((b"RD_PAUSE ON MASTER_0\0".as_ptr()) as *const u8));
 };
}
 };
    }
    if (((irq_status1) & ((((2097152 as i32)) as u32)))) != 0 {
        { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_irq\0".as_ptr()) as *const u8), (446 as i32), ((b"RD_PAUSE ON MASTER_1\0".as_ptr()) as *const u8));
 };
}
 };
    }
    if (((irq_status0) & ((((33554432 as i32)) as u32)))) != 0 {
        ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((0 as i32)) as isize))).reset_pending = (((1 as i32)) as u8);
        cam_io_w_mb((((1009 as i32)) as u32), (((base) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void));
    }
    if (((irq_status0) & ((((67108864 as i32)) as u32)))) != 0 {
        ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((1 as i32)) as isize))).reset_pending = (((1 as i32)) as u8);
        cam_io_w_mb((((258049 as i32)) as u32), (((base) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void));
    }
    if (((irq_status0) & ((((402656998 as i32)) as u32)))) != 0 {
        ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((0 as i32)) as isize))).status = ((22 as i32)).wrapping_neg();
        if (((irq_status0) & ((((134217728 as i32)) as u32)))) != 0 {
            if (*(cci_dev)).is_probing {
                { cam_print_log((3 as i32), (14 as i32), (3 as i32), ((b"cam_cci_irq\0".as_ptr()) as *const u8), (464 as i32), ((b"Base:%pK,cci: %d, M0_Q0 NACK ERROR: 0x%x\0".as_ptr()) as *const u8), base, ((*(cci_dev)).soc_info).index, irq_status0);
 };
            } else {
                { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_irq\0".as_ptr()) as *const u8), (468 as i32), ((b"Base:%pK,cci: %d, M0_Q0 NACK ERROR: 0x%x\0".as_ptr()) as *const u8), base, ((*(cci_dev)).soc_info).index, irq_status0);
 };
                trace_cam_cci_burst(((((*(cci_dev)).soc_info).index) as i32), (0 as i32), (0 as i32), ((b"NACK_ERROR irq0\0".as_ptr()) as *const u8), irq_status0);
            }
            cam_cci_cmds_dump(cci_dev, (0 as u32), (0 as u32));
            cam_cci_dump_registers(cci_dev, (0 as u32), (0 as u32));
            if (((*((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((0 as i32)) as isize))).th_irq_ref_cnt)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) > ((0 as u32))) {
                complete_all((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((0 as i32)) as isize))).th_burst_complete)) as *mut completion)).wrapping_offset(((0 as i32)) as isize))) as *mut completion));
            }
            complete_all((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((0 as i32)) as isize))).report_q)) as *mut completion)).wrapping_offset(((0 as i32)) as isize))) as *mut completion));
        }
        if (((irq_status0) & ((((268435456 as i32)) as u32)))) != 0 {
            if (*(cci_dev)).is_probing {
                { cam_print_log((3 as i32), (14 as i32), (3 as i32), ((b"cam_cci_irq\0".as_ptr()) as *const u8), (489 as i32), ((b"Base:%pK,cci: %d, M0_Q1 NACK ERROR: 0x%x\0".as_ptr()) as *const u8), base, ((*(cci_dev)).soc_info).index, irq_status0);
 };
            } else {
                { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_irq\0".as_ptr()) as *const u8), (493 as i32), ((b"Base:%pK,cci: %d, M0_Q1 NACK ERROR: 0x%x\0".as_ptr()) as *const u8), base, ((*(cci_dev)).soc_info).index, irq_status0);
 };
                trace_cam_cci_burst(((((*(cci_dev)).soc_info).index) as i32), (0 as i32), (1 as i32), ((b"NACK_ERROR irq0\0".as_ptr()) as *const u8), irq_status0);
            }
            cam_cci_cmds_dump(cci_dev, (0 as u32), (((1 as i32)) as u32));
            cam_cci_dump_registers(cci_dev, (0 as u32), (((1 as i32)) as u32));
            if (((*((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((0 as i32)) as isize))).th_irq_ref_cnt)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) > ((0 as u32))) {
                complete_all((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((0 as i32)) as isize))).th_burst_complete)) as *mut completion)).wrapping_offset(((1 as i32)) as isize))) as *mut completion));
            }
            complete_all((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((0 as i32)) as isize))).report_q)) as *mut completion)).wrapping_offset(((1 as i32)) as isize))) as *mut completion));
        }
        if (((irq_status0) & ((((3808 as i32)) as u32)))) != 0 {
            { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_irq\0".as_ptr()) as *const u8), (512 as i32), ((b"Base:%pK, cci: %d, M0 QUEUE_OVER/UNDER_FLOW OR CMD ERR: 0x%x\0".as_ptr()) as *const u8), base, ((*(cci_dev)).soc_info).index, irq_status0);
 };
        }
        if (((irq_status0) & ((((6 as i32)) as u32)))) != 0 {
            { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_irq\0".as_ptr()) as *const u8), (516 as i32), ((b"Base: %pK, M0 RD_OVER/UNDER_FLOW ERROR: 0x%x\0".as_ptr()) as *const u8), base, irq_status0);
 };
        }
        ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((0 as i32)) as isize))).reset_pending = (((1 as i32)) as u8);
        cam_io_w_mb((((1009 as i32)) as u32), (((base) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void));
    }
    if (((irq_status0) & ((((1626234880 as i32)) as u32)))) != 0 {
        ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((1 as i32)) as isize))).status = ((22 as i32)).wrapping_neg();
        if (((irq_status0) & ((((536870912 as i32)) as u32)))) != 0 {
            if (*(cci_dev)).is_probing {
                { cam_print_log((3 as i32), (14 as i32), (3 as i32), ((b"cam_cci_irq\0".as_ptr()) as *const u8), (527 as i32), ((b"Base:%pK, cci: %d, M1_Q0 NACK ERROR: 0x%x\0".as_ptr()) as *const u8), base, ((*(cci_dev)).soc_info).index, irq_status0);
 };
            } else {
                { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_irq\0".as_ptr()) as *const u8), (531 as i32), ((b"Base:%pK, cci: %d, M1_Q0 NACK ERROR: 0x%x\0".as_ptr()) as *const u8), base, ((*(cci_dev)).soc_info).index, irq_status0);
 };
                trace_cam_cci_burst(((((*(cci_dev)).soc_info).index) as i32), (1 as i32), (0 as i32), ((b"NACK_ERROR irq0\0".as_ptr()) as *const u8), irq_status0);
            }
            cam_cci_cmds_dump(cci_dev, (((1 as i32)) as u32), (0 as u32));
            cam_cci_dump_registers(cci_dev, (((1 as i32)) as u32), (0 as u32));
            if (((*((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((1 as i32)) as isize))).th_irq_ref_cnt)) as *mut u32)).wrapping_offset(((0 as i32)) as isize))) > ((0 as u32))) {
                complete_all((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((1 as i32)) as isize))).th_burst_complete)) as *mut completion)).wrapping_offset(((0 as i32)) as isize))) as *mut completion));
            }
            complete_all((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((1 as i32)) as isize))).report_q)) as *mut completion)).wrapping_offset(((0 as i32)) as isize))) as *mut completion));
        }
        if (((irq_status0) & ((((1073741824 as i32)) as u32)))) != 0 {
            if (*(cci_dev)).is_probing {
                { cam_print_log((3 as i32), (14 as i32), (3 as i32), ((b"cam_cci_irq\0".as_ptr()) as *const u8), (551 as i32), ((b"Base:%pK, cci: %d, M1_Q1 NACK ERROR: 0x%x\0".as_ptr()) as *const u8), base, ((*(cci_dev)).soc_info).index, irq_status0);
 };
            } else {
                { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_irq\0".as_ptr()) as *const u8), (555 as i32), ((b"Base:%pK, cci: %d, M1_Q1 NACK ERROR: 0x%x\0".as_ptr()) as *const u8), base, ((*(cci_dev)).soc_info).index, irq_status0);
 };
                trace_cam_cci_burst(((((*(cci_dev)).soc_info).index) as i32), (1 as i32), (1 as i32), ((b"NACK_ERROR irq0\0".as_ptr()) as *const u8), irq_status0);
            }
            cam_cci_cmds_dump(cci_dev, (((1 as i32)) as u32), (((1 as i32)) as u32));
            cam_cci_dump_registers(cci_dev, (((1 as i32)) as u32), (((1 as i32)) as u32));
            if (((*((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((1 as i32)) as isize))).th_irq_ref_cnt)) as *mut u32)).wrapping_offset(((1 as i32)) as isize))) > ((0 as u32))) {
                complete_all((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((1 as i32)) as isize))).th_burst_complete)) as *mut completion)).wrapping_offset(((1 as i32)) as isize))) as *mut completion));
            }
            complete_all((((((((&raw mut ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((1 as i32)) as isize))).report_q)) as *mut completion)).wrapping_offset(((1 as i32)) as isize))) as *mut completion));
        }
        if (((irq_status0) & ((((15597568 as i32)) as u32)))) != 0 {
            { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_irq\0".as_ptr()) as *const u8), (574 as i32), ((b"Base:%pK, cci: %d, M1 QUEUE_OVER_UNDER_FLOW OR CMD ERROR:0x%x\0".as_ptr()) as *const u8), base, ((*(cci_dev)).soc_info).index, irq_status0);
 };
        }
        if (((irq_status0) & ((((24576 as i32)) as u32)))) != 0 {
            { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_irq\0".as_ptr()) as *const u8), (578 as i32), ((b"Base:%pK, cci: %d, M1 RD_OVER/UNDER_FLOW ERROR: 0x%x\0".as_ptr()) as *const u8), base, ((*(cci_dev)).soc_info).index, irq_status0);
 };
        }
        ((*((((&raw mut (*(cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((1 as i32)) as isize))).reset_pending = (((1 as i32)) as u8);
        cam_io_w_mb((((258049 as i32)) as u32), (((base) as *mut u8).wrapping_offset(((4 as i32)) as isize) as *mut core::ffi::c_void));
    }
    return rc;
}

// source line 587
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cci_threaded_irq(mut irq_num: i32, mut data: *mut core::ffi::c_void) -> u32 {
    let mut cci_dev: *mut cci_device = ((data) as *mut cci_device);
    let mut soc_info: *mut cam_hw_soc_info = (((&raw mut (*(cci_dev)).soc_info)) as *mut cam_hw_soc_info);
    let mut cci_data: cci_irq_data = core::mem::zeroed::<cci_irq_data>();
    let mut flags: u64 = 0 as u64;
    let mut triggerHalfQueue: u32 = (((1 as i32)) as u32);
    let mut task: *mut task_struct = get_current();
    { cam_print_log((3 as i32), (14 as i32), (3 as i32), ((b"cam_cci_threaded_irq\0".as_ptr()) as *const u8), (598 as i32), ((b"CCI%d: nice: %d rt-Priority: %d cci_dev: %p\0".as_ptr()) as *const u8), (*(soc_info)).index, task_nice(((get_current()) as *const task_struct)), (*(task)).rt_priority, cci_dev);
 };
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
    if ((tail) != (head)) {
        cci_data = (*((((&raw mut (cci_irq_queue))) as *mut cci_irq_data)).wrapping_offset((tail) as isize));
        tail = increment_index(tail);
        spin_unlock_irqrestore((((&raw mut (*(cci_dev)).lock_status)) as *mut spinlock), flags);
        cam_cci_data_queue_burst_apply(cci_dev, (cci_data).master, (cci_data).queue, triggerHalfQueue);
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
    }
    spin_unlock_irqrestore((((&raw mut (*(cci_dev)).lock_status)) as *mut spinlock), flags);
    return (((1 as i32)) as u32);
}

// source line 617
unsafe extern "C" fn cam_cci_irq_routine(mut sd: *mut v4l2_subdev, mut status: u32, mut handled: *mut bool) -> i32 {
    let mut cci_dev: *mut cci_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cci_device);
    let mut ret: u32 = 0 as u32;
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    if (!(!(sd).is_null())) {
        { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_irq_routine\0".as_ptr()) as *const u8), (625 as i32), ((b"Error No data in subdev\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    cci_dev = ((v4l2_get_subdevdata(((sd) as *const v4l2_subdev))) as *mut cci_device);
    if (!(!(cci_dev).is_null())) {
        { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_irq_routine\0".as_ptr()) as *const u8), (631 as i32), ((b"cci_dev NULL\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    soc_info = (((&raw mut (*(cci_dev)).soc_info)) as *mut cam_hw_soc_info);
    ret = cam_cci_irq((*((((&raw mut (*(soc_info)).irq_num)) as *mut i32)).wrapping_offset(((0 as i32)) as isize)), ((cci_dev) as *mut core::ffi::c_void));
    if ((ret) == ((0 as u32))) {
        { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_irq_routine\0".as_ptr()) as *const u8), (639 as i32), ((b"Interrupt was not handled properly, ret %d\0".as_ptr()) as *const u8), ret);
 };
    }
    (*(handled)) = ((1 as i32)) != 0;
    return (0 as i32);
}

// source line 659
unsafe extern "C" fn cam_cci_get_debug(mut data: *mut core::ffi::c_void, mut val: *mut u64) -> i32 {
    let mut cci_dev: *mut cci_device = ((data) as *mut cci_device);
    (*(val)) = (*(cci_dev)).dump_en;
    return (0 as i32);
}

// source line 668
unsafe extern "C" fn cam_cci_set_debug(mut data: *mut core::ffi::c_void, mut val: u64) -> i32 {
    let mut cci_dev: *mut cci_device = ((data) as *mut cci_device);
    (*(cci_dev)).dump_en = val;
    return (0 as i32);
}

// source line 156
unsafe extern "C" fn cam_cci_debug_open(mut inode: *mut inode, mut file: *mut file) -> i32 {
    __simple_attr_check_format(((b"%16llu\n\0".as_ptr()) as *const u8), (0 as u64));
    return simple_attr_open(inode, file, Some(cam_cci_get_debug), Some(cam_cci_set_debug), ((b"%16llu\n\0".as_ptr()) as *const u8));
}

// source line 681
unsafe extern "C" fn cam_cci_create_debugfs_entry(mut cci_dev: *mut cci_device) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut idx: i32 = 0 as i32;
    let mut dbgfileptr: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    static mut filename: [*mut u8; 3] = unsafe { { let mut __init: [*mut u8; 3] = core::mem::zeroed();
__init[0] = ((b"en_dump_cci0\0".as_ptr()) as *mut u8);
__init[1] = ((b"en_dump_cci1\0".as_ptr()) as *mut u8);
__init[2] = ((b"en_dump_cci2\0".as_ptr()) as *mut u8);
__init } };
    let mut debugfs_name: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    if (!(cam_debugfs_available())) {
        return (0 as i32);
    }
    if (!(!(debugfs_root).is_null())) {
        rc = cam_debugfs_create_subdir(((b"cci\0".as_ptr()) as *const u8), (((&raw mut (dbgfileptr))) as *mut *mut dentry));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_create_debugfs_entry\0".as_ptr()) as *const u8), (696 as i32), ((b"debugfs directory creation fail\0".as_ptr()) as *const u8));
 };
            return rc;
        }
        debugfs_root = dbgfileptr;
    }
    if (!(!(debugfs_qup).is_null())) {
        snprintf((((&raw mut (debugfs_name))) as *mut u8), (((32 as i32)) as u64), ((b"qup\0".as_ptr()) as *const u8));
        dbgfileptr = debugfs_create_dir((((((&raw mut (debugfs_name))) as *mut u8)) as *const u8), debugfs_root);
        if (!(!(dbgfileptr).is_null())) {
            { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_create_debugfs_entry\0".as_ptr()) as *const u8), (707 as i32), ((b"qup debugfs directory creation fail\0".as_ptr()) as *const u8));
 };
            rc = ((2 as i32)).wrapping_neg();
            return (0 as i32);
        }
        debugfs_qup = dbgfileptr;
    }
    idx = ((((*(cci_dev)).soc_info).index) as i32);
    if ((((idx) as u64)) >= ((3 as u64))) {
        { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_create_debugfs_entry\0".as_ptr()) as *const u8), (717 as i32), ((b"cci-dev %d invalid\0".as_ptr()) as *const u8), idx);
 };
        return ((19 as i32)).wrapping_neg();
    }
    debugfs_create_file_full((((*((((&raw mut (filename))) as *const *mut u8)).wrapping_offset((idx) as isize))) as *const u8), (((420 as i32)) as u16), debugfs_root, ((cci_dev) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (cam_cci_debug))) as *const file_operations));
    snprintf((((&raw mut (debugfs_name))) as *mut u8), (((32 as i32)) as u64), ((b"cci%d\0".as_ptr()) as *const u8), ((*(cci_dev)).soc_info).index);
    dbgfileptr = debugfs_create_dir((((((&raw mut (debugfs_name))) as *mut u8)) as *const u8), debugfs_root);
    if (!(!(dbgfileptr).is_null())) {
        { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_create_debugfs_entry\0".as_ptr()) as *const u8), (728 as i32), ((b"debugfs directory creation fail\0".as_ptr()) as *const u8));
 };
        rc = ((2 as i32)).wrapping_neg();
        return (0 as i32);
    }
    return (0 as i32);
}

// source line 737
unsafe extern "C" fn cam_cci_component_bind(mut dev: *mut device, mut master_dev: *mut device, mut data: *mut core::ffi::c_void) -> i32 {
    let mut cpas_parms: cam_cpas_register_params = core::mem::zeroed::<cam_cpas_register_params>();
    let mut new_cci_dev: *mut cci_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cci_device);
    let mut soc_info: *mut cam_hw_soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
    let mut rc: i32 = 0 as i32;
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut ts_start: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts_end: timespec64 = core::mem::zeroed::<timespec64>();
    let mut microsec: i64 = 0 as i64;
    let mut cci_write_cmds0: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut cci_write_cmds1: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_cci_no_resource: {
        '__lbl_cci_unregister_subdev: {
            soc_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_hw_soc_info);
            rc = (0 as i32);
            pdev = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
            microsec = (0 as i64);
            ktime_get_real_ts64((((&raw mut (ts_start))) as *mut timespec64));
            new_cci_dev = ((devm_kzalloc((((&raw mut (*(pdev)).dev)) as *mut device), (5496u64), (3264 as u32))) as *mut cci_device);
            if (!(!(new_cci_dev).is_null())) {
                { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_component_bind\0".as_ptr()) as *const u8), (755 as i32), ((b"Memory allocation failed for cci_dev\0".as_ptr()) as *const u8));
 };
                return ((12 as i32)).wrapping_neg();
            }
            soc_info = (((&raw mut (*(new_cci_dev)).soc_info)) as *mut cam_hw_soc_info);
            ((*(new_cci_dev)).v4l2_dev_str).pdev = pdev;
            (*(soc_info)).pdev = pdev;
            (*(soc_info)).dev = (((&raw mut (*(pdev)).dev)) as *mut device);
            (*(soc_info)).dev_name = (*(pdev)).name;
            rc = cam_cci_parse_dt_info(pdev, new_cci_dev);
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_component_bind\0".as_ptr()) as *const u8), (768 as i32), ((b"Resource get Failed rc:%d\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_cci_no_resource;
            }
            ((*(new_cci_dev)).v4l2_dev_str).internal_ops = (((&raw const (cci_subdev_intern_ops))) as *const v4l2_subdev_internal_ops);
            ((*(new_cci_dev)).v4l2_dev_str).ops = (((&raw const (cci_subdev_ops))) as *const v4l2_subdev_ops);
            sized_strscpy((((&raw mut (*(new_cci_dev)).device_name)) as *mut u8), ((b"cam-cci-driver\0".as_ptr()) as *const u8), (20 as u64));
            ((*(new_cci_dev)).v4l2_dev_str).name = (((&raw mut (*(new_cci_dev)).device_name)) as *mut u8);
            ((*(new_cci_dev)).v4l2_dev_str).sd_flags = (8 as u32);
            ((*(new_cci_dev)).v4l2_dev_str).ent_function = (((65546 as i32)) as u32);
            ((*(new_cci_dev)).v4l2_dev_str).token = ((new_cci_dev) as *mut core::ffi::c_void);
            rc = cam_register_subdev((((&raw mut (*(new_cci_dev)).v4l2_dev_str)) as *mut cam_subdev));
            if ((rc) < ((0 as i32))) {
                { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_component_bind\0".as_ptr()) as *const u8), (788 as i32), ((b"Fail with cam_register_subdev rc: %d\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_cci_no_resource;
            }
            platform_set_drvdata(pdev, (((((&raw mut ((*(new_cci_dev)).v4l2_dev_str).sd)) as *mut v4l2_subdev)) as *mut core::ffi::c_void));
            v4l2_set_subdevdata((((&raw mut ((*(new_cci_dev)).v4l2_dev_str).sd)) as *mut v4l2_subdev), ((new_cci_dev) as *mut core::ffi::c_void));
            if (((*(soc_info)).index) >= ((((3 as i32)) as u32))) {
                { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_component_bind\0".as_ptr()) as *const u8), (796 as i32), ((b"Invalid index: %d max supported:%d\0".as_ptr()) as *const u8), (*(soc_info)).index, (2 as i32));
 };
                break '__lbl_cci_no_resource;
            }
            (*((((&raw mut (g_cci_subdev))) as *mut *mut v4l2_subdev)).wrapping_offset(((*(soc_info)).index) as isize)) = (((&raw mut ((*(new_cci_dev)).v4l2_dev_str).sd)) as *mut v4l2_subdev);
            {
                __mutex_init((((&raw mut (*(new_cci_dev)).init_mutex)) as *mut mutex), ((b"&(new_cci_dev->init_mutex)\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
            }
            { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_component_bind\0".as_ptr()) as *const u8), (802 as i32), ((b"Device Type :%d\0".as_ptr()) as *const u8), (*(soc_info)).index);
 };
}
 };
            (cpas_parms).cam_cpas_client_cb = (Option::<unsafe extern "C" fn(u32, *mut core::ffi::c_void, *mut cam_cpas_irq_data) -> bool>::None);
            (cpas_parms).cell_index = (*(soc_info)).index;
            (cpas_parms).dev = (((&raw mut (*(pdev)).dev)) as *mut device);
            (cpas_parms).userdata = ((new_cci_dev) as *mut core::ffi::c_void);
            sized_strscpy((((&raw mut (cpas_parms).identifier)) as *mut u8), ((b"cci\0".as_ptr()) as *const u8), (((128 as i32)) as u64));
            rc = cam_cpas_register_client((((&raw mut (cpas_parms))) as *mut cam_cpas_register_params));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_component_bind\0".as_ptr()) as *const u8), (811 as i32), ((b"CPAS registration failed rc:%d\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_cci_unregister_subdev;
            }
            { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_component_bind\0".as_ptr()) as *const u8), (816 as i32), ((b"CPAS registration successful handle=%d\0".as_ptr()) as *const u8), (cpas_parms).client_handle);
 };
}
 };
            (*(new_cci_dev)).cpas_handle = (cpas_parms).client_handle;
            rc = cam_cci_create_debugfs_entry(new_cci_dev);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (14 as i32), (2 as i32), ((b"cam_cci_component_bind\0".as_ptr()) as *const u8), (821 as i32), ((b"debugfs creation failed\0".as_ptr()) as *const u8));
 };
                rc = (0 as i32);
            }
            head = (0 as i32);
            tail = (0 as i32);
            cci_write_cmds0 = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kvmalloc_array_node_noprof((((128 as i32)) as u64), (4u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kvmalloc_array_node_noprof((((128 as i32)) as u64), (4u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u32);
            if (!(!(cci_write_cmds0).is_null())) {
                { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_component_bind\0".as_ptr()) as *const u8), (831 as i32), ((b"Memory allocation failed for master0 cmds\0".as_ptr()) as *const u8));
 };
                return ((12 as i32)).wrapping_neg();
            }
            ((*((((&raw mut (*(new_cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((0 as i32)) as isize))).cci_write_cmds = cci_write_cmds0;
            cci_write_cmds1 = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kvmalloc_array_node_noprof((((128 as i32)) as u64), (4u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kvmalloc_array_node_noprof((((128 as i32)) as u64), (4u64), (3520 as u32), ((1 as i32)).wrapping_neg(), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut u32);
            if (!(!(cci_write_cmds1).is_null())) {
                { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_component_bind\0".as_ptr()) as *const u8), (840 as i32), ((b"Memory allocation failed for master1 cmds\0".as_ptr()) as *const u8));
 };
                return ((12 as i32)).wrapping_neg();
            }
            ((*((((&raw mut (*(new_cci_dev)).cci_master_info)) as *mut cam_cci_master_info)).wrapping_offset(((1 as i32)) as isize))).cci_write_cmds = cci_write_cmds1;
            { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_component_bind\0".as_ptr()) as *const u8), (847 as i32), ((b"Component bound successfully\0".as_ptr()) as *const u8));
 };
}
 };
            ktime_get_real_ts64((((&raw mut (ts_end))) as *mut timespec64));
            { microsec = (0 as i64);
if (((ts_end).tv_nsec) >= ((ts_start).tv_nsec)) {
    microsec = { let __a: i64 = (((ts_end).tv_nsec).wrapping_sub((ts_start).tv_nsec)); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = microsec; let __nv = __old.wrapping_add((((((((ts_end).tv_sec).wrapping_sub((ts_start).tv_sec))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); microsec = __nv; __nv };
} else {
    microsec = { let __a: i64 = (((ts_end).tv_nsec).wrapping_add((((((1000000000 as i32)) as i64)).wrapping_sub((ts_start).tv_nsec)))); let __b: i64 = (((1000 as i32)) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b };
    { let __old = microsec; let __nv = __old.wrapping_add((((((((((ts_end).tv_sec).wrapping_sub((ts_start).tv_sec))).wrapping_sub((((1 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))).wrapping_mul((((1000 as i32)) as i64)))); microsec = __nv; __nv };
}
 };
            cam_record_bind_latency((*(pdev)).name, ((microsec) as u64));
            return rc;
        } // label: cci_unregister_subdev
        cam_unregister_subdev((((&raw mut (*(new_cci_dev)).v4l2_dev_str)) as *mut cam_subdev));
    } // label: cci_no_resource
    devm_kfree((((&raw mut (*(pdev)).dev)) as *mut device), ((new_cci_dev) as *const core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 860
unsafe extern "C" fn cam_cci_component_unbind(mut dev: *mut device, mut master_dev: *mut device, mut data: *mut core::ffi::c_void) {
    let mut rc: i32 = (0 as i32);
    let mut pdev: *mut platform_device = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
    let mut subdev: *mut v4l2_subdev = ((platform_get_drvdata(((pdev) as *const platform_device))) as *mut v4l2_subdev);
    let mut cci_dev: *mut cci_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cci_device);
    if (!(!(subdev).is_null())) {
        { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_component_unbind\0".as_ptr()) as *const u8), (870 as i32), ((b"Error No data in subdev\0".as_ptr()) as *const u8));
 };
        return;
    }
    cci_dev = ((v4l2_get_subdevdata(((subdev) as *const v4l2_subdev))) as *mut cci_device);
    if (!(!(cci_dev).is_null())) {
        { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_component_unbind\0".as_ptr()) as *const u8), (876 as i32), ((b"Error No data in cci_dev\0".as_ptr()) as *const u8));
 };
        return;
    }
    if (!(!(cci_dev).is_null())) {
        { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_component_unbind\0".as_ptr()) as *const u8), (881 as i32), ((b"cci_dev NULL\0".as_ptr()) as *const u8));
 };
        return;
    }
    cam_cpas_unregister_client((*(cci_dev)).cpas_handle);
    debugfs_root = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    cam_cci_soc_remove(pdev, cci_dev);
    rc = cam_unregister_subdev((((&raw mut (*(cci_dev)).v4l2_dev_str)) as *mut cam_subdev));
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_component_unbind\0".as_ptr()) as *const u8), (890 as i32), ((b"Fail with cam_unregister_subdev. rc:%d\0".as_ptr()) as *const u8), rc);
 };
    }
    devm_kfree((((&raw mut (*(pdev)).dev)) as *mut device), ((cci_dev) as *const core::ffi::c_void));
}

// source line 900
unsafe extern "C" fn cam_cci_platform_probe(mut pdev: *mut platform_device) -> i32 {
    let mut rc: i32 = (0 as i32);
    { if core::hint::unlikely((((((debug_mdl) & ((16384 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (14 as i32), (4 as i32), ((b"cam_cci_platform_probe\0".as_ptr()) as *const u8), (904 as i32), ((b"Adding CCI component\0".as_ptr()) as *const u8));
 };
}
 };
    rc = component_add((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (cam_cci_component_ops))) as *const component_ops));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (14 as i32), (1 as i32), ((b"cam_cci_platform_probe\0".as_ptr()) as *const u8), (907 as i32), ((b"failed to add component rc: %d\0".as_ptr()) as *const u8), rc);
 };
    }
    return rc;
}

// source line 912
unsafe extern "C" fn cam_cci_device_remove(mut pdev: *mut platform_device) {
    component_del((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (cam_cci_component_ops))) as *const component_ops));
}

// source line 935
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cci_init_module() -> i32 {
    return __platform_driver_register((((&raw mut (cci_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"camera\0".as_ptr()) as *const u8));
}

// source line 940
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_cci_exit_module() {
    platform_driver_unregister((((&raw mut (cci_driver))) as *mut platform_driver));
}

