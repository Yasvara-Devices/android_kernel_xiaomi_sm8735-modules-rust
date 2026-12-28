// ===========================================================================
// LAYER 1: Module Core Logic — cam_req_mgr_dev
// Source: qcom/opensource/camera-kernel/drivers/cam_req_mgr/cam_req_mgr_dev.c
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
    pub static mut g_dev: cam_req_mgr_device = unsafe { core::mem::zeroed() };
    #[unsafe(no_mangle)]
    pub static mut g_cam_req_mgr_timer_cachep: *mut kmem_cache = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kmem_cache);
    pub static mut cam_req_mgr_ordered_sd_list: list_head = unsafe { core::mem::zeroed() };
    #[unsafe(no_mangle)]
    pub static mut rwsem_lock: rw_semaphore = unsafe { { let mut __init: rw_semaphore = core::mem::zeroed();
__init.count.counter = (0 as i64);
__init.owner.counter = (0 as i64);
__init.osq.tail.counter = (0 as i32);
__init.wait_lock.raw_lock.val.counter = (0 as i32);
__init.first_waiter = (core::ptr::null_mut::<core::ffi::c_void>() as *mut rwsem_waiter);
__init } };
    pub static mut camera_debug_sysfs_attr: device_attribute = unsafe { { let mut __init: device_attribute = core::mem::zeroed();
__init.attr.name = ((b"debug_node\0".as_ptr()) as *const u8);
__init.attr.mode = (((384 as i32)) as u16);
__init.show = (Option::<unsafe extern "C" fn(*mut device, *mut device_attribute, *mut u8) -> i64>::None);
__init.store = Some(cam_debug_sysfs_node_store);
__init } };
    pub static cam_sensor_module_dt_match: [of_device_id; 6] = unsafe { { let mut __init: [of_device_id; 6] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 99u8;
__init[0].compatible[6] = 97u8;
__init[0].compatible[7] = 109u8;
__init[0].compatible[8] = 45u8;
__init[0].compatible[9] = 115u8;
__init[0].compatible[10] = 101u8;
__init[0].compatible[11] = 110u8;
__init[0].compatible[12] = 115u8;
__init[0].compatible[13] = 111u8;
__init[0].compatible[14] = 114u8;
__init[1].compatible[0] = 113u8;
__init[1].compatible[1] = 99u8;
__init[1].compatible[2] = 111u8;
__init[1].compatible[3] = 109u8;
__init[1].compatible[4] = 44u8;
__init[1].compatible[5] = 101u8;
__init[1].compatible[6] = 101u8;
__init[1].compatible[7] = 112u8;
__init[1].compatible[8] = 114u8;
__init[1].compatible[9] = 111u8;
__init[1].compatible[10] = 109u8;
__init[2].compatible[0] = 113u8;
__init[2].compatible[1] = 99u8;
__init[2].compatible[2] = 111u8;
__init[2].compatible[3] = 109u8;
__init[2].compatible[4] = 44u8;
__init[2].compatible[5] = 97u8;
__init[2].compatible[6] = 99u8;
__init[2].compatible[7] = 116u8;
__init[2].compatible[8] = 117u8;
__init[2].compatible[9] = 97u8;
__init[2].compatible[10] = 116u8;
__init[2].compatible[11] = 111u8;
__init[2].compatible[12] = 114u8;
__init[3].compatible[0] = 113u8;
__init[3].compatible[1] = 99u8;
__init[3].compatible[2] = 111u8;
__init[3].compatible[3] = 109u8;
__init[3].compatible[4] = 44u8;
__init[3].compatible[5] = 111u8;
__init[3].compatible[6] = 105u8;
__init[3].compatible[7] = 115u8;
__init[4].compatible[0] = 113u8;
__init[4].compatible[1] = 99u8;
__init[4].compatible[2] = 111u8;
__init[4].compatible[3] = 109u8;
__init[4].compatible[4] = 44u8;
__init[4].compatible[5] = 99u8;
__init[4].compatible[6] = 97u8;
__init[4].compatible[7] = 109u8;
__init[4].compatible[8] = 101u8;
__init[4].compatible[9] = 114u8;
__init[4].compatible[10] = 97u8;
__init[4].compatible[11] = 45u8;
__init[4].compatible[12] = 102u8;
__init[4].compatible[13] = 108u8;
__init[4].compatible[14] = 97u8;
__init[4].compatible[15] = 115u8;
__init[4].compatible[16] = 104u8;
__init[4].data = (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void);
__init } };
    pub static mut g_cam_fops: v4l2_file_operations = unsafe { { let mut __init: v4l2_file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(cam_req_mgr_open);
__init.poll = Some(cam_req_mgr_poll);
__init.release = Some(cam_req_mgr_close);
__init.unlocked_ioctl = Some(video_ioctl2);
__init } };
    pub static mut g_cam_v4l2_ops: v4l2_subscribed_event_ops = unsafe { { let mut __init: v4l2_subscribed_event_ops = core::mem::zeroed();
__init.merge = Some(cam_v4l2_event_queue_notify_error);
__init } };
    pub static g_cam_ioctl_ops: v4l2_ioctl_ops = unsafe { { let mut __init: v4l2_ioctl_ops = core::mem::zeroed();
__init.vidioc_subscribe_event = Some(cam_subscribe_event);
__init.vidioc_unsubscribe_event = Some(cam_unsubscribe_event);
__init.vidioc_default = Some(cam_private_ioctl);
__init } };
    pub static cam_req_mgr_component_master_ops: component_master_ops = unsafe { { let mut __init: component_master_ops = core::mem::zeroed();
__init.bind = Some(cam_req_mgr_component_master_bind);
__init.unbind = Some(cam_req_mgr_component_master_unbind);
__init } };
    pub static mut cam_component_i2c_drivers: [*mut i2c_driver; 5] = unsafe { { let mut __init: [*mut i2c_driver; 5] = core::mem::zeroed();
__init[0] = (((&raw mut (cam_actuator_i2c_driver))) as *mut i2c_driver);
__init[1] = (((&raw mut (cam_flash_i2c_driver))) as *mut i2c_driver);
__init[2] = (((&raw mut (cam_ois_i2c_driver))) as *mut i2c_driver);
__init[3] = (((&raw mut (cam_eeprom_i2c_driver))) as *mut i2c_driver);
__init[4] = (((&raw mut (cam_sensor_i2c_driver))) as *mut i2c_driver);
__init } };
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static cam_req_mgr_dt_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
__init[0].compatible[0] = 113u8;
__init[0].compatible[1] = 99u8;
__init[0].compatible[2] = 111u8;
__init[0].compatible[3] = 109u8;
__init[0].compatible[4] = 44u8;
__init[0].compatible[5] = 99u8;
__init[0].compatible[6] = 97u8;
__init[0].compatible[7] = 109u8;
__init[0].compatible[8] = 45u8;
__init[0].compatible[9] = 114u8;
__init[0].compatible[10] = 101u8;
__init[0].compatible[11] = 113u8;
__init[0].compatible[12] = 45u8;
__init[0].compatible[13] = 109u8;
__init[0].compatible[14] = 103u8;
__init[0].compatible[15] = 114u8;
__init } };
    #[unsafe(no_mangle)]
    pub static mut cam_req_mgr_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(cam_req_mgr_probe);
__init.remove = Some(cam_req_mgr_remove);
__init.driver.name = ((b"cam_req_mgr\0".as_ptr()) as *const u8);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.driver.of_match_table = (((&raw const (cam_req_mgr_dt_match))) as *const of_device_id);
__init.driver.suppress_bind_attrs = ((1 as i32)) != 0;
__init } };
}
use __globals::g_dev;
pub use __globals::g_cam_req_mgr_timer_cachep;
use __globals::cam_req_mgr_ordered_sd_list;
pub use __globals::rwsem_lock;
use __globals::camera_debug_sysfs_attr;
use __globals::cam_sensor_module_dt_match;
use __globals::g_cam_fops;
use __globals::g_cam_v4l2_ops;
use __globals::g_cam_ioctl_ops;
use __globals::cam_req_mgr_component_master_ops;
use __globals::cam_component_i2c_drivers;
use __globals::cam_req_mgr_dt_match;
pub use __globals::cam_req_mgr_driver;

core::arch::global_asm!(".globl __mod_device_table__kmod_camera__of__cam_req_mgr_dt_match\n.set __mod_device_table__kmod_camera__of__cam_req_mgr_dt_match, cam_req_mgr_dt_match\n.type __mod_device_table__kmod_camera__of__cam_req_mgr_dt_match, %object\n.size __mod_device_table__kmod_camera__of__cam_req_mgr_dt_match, 400");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_record_bind_latency: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_record_bind_latency ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_req_mgr_get_id_subscribed: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_req_mgr_get_id_subscribed ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_req_mgr_notify_message: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_req_mgr_notify_message ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_subdev_notify_message: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_subdev_notify_message ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_req_mgr_is_open: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_req_mgr_is_open ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_req_mgr_is_shutdown: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_req_mgr_is_shutdown ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_register_subdev: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_register_subdev ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_unregister_subdev: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_unregister_subdev ; .previous");
core::arch::global_asm!(".section \".export_symbol\",\"a\" ; __export_symbol_cam_req_mgr_init: ; .asciz \"\" ; .ascii \"\" \"\\0\" ; .balign 8 ; .quad cam_req_mgr_init ; .previous");

// source line 60
unsafe extern "C" fn cam_media_device_setup(mut dev: *mut device) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_mdev_fail: {
        '__lbl_media_fail: {
            (*((g_dev).v4l2_dev)).mdev = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((664u64), (3264 as u32), ((b"cam_media_device_setup\0".as_ptr()) as *const u8), (65 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((664u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((664u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut media_device);
            if (!(!((*((g_dev).v4l2_dev)).mdev).is_null())) {
                rc = ((12 as i32)).wrapping_neg();
                break '__lbl_mdev_fail;
            }
            media_device_init((*((g_dev).v4l2_dev)).mdev);
            (*((*((g_dev).v4l2_dev)).mdev)).dev = dev;
            sized_strscpy((((&raw mut (*((*((g_dev).v4l2_dev)).mdev)).model)) as *mut u8), ((b"cam-req-mgr-devnode\0".as_ptr()) as *const u8), (32 as u64));
            rc = __media_device_register((*((g_dev).v4l2_dev)).mdev, (((&raw mut (__this_module))) as *mut module));
            if (rc) != 0 {
                break '__lbl_media_fail;
            }
            return rc;
        } // label: media_fail
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*((g_dev).v4l2_dev)).mdev) as *const core::ffi::c_void)); } } else { { kvfree((((*((g_dev).v4l2_dev)).mdev) as *const core::ffi::c_void)); } });
        (*((g_dev).v4l2_dev)).mdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut media_device);
    } // label: mdev_fail
    return rc;
    0 as i32
}

// source line 89
unsafe extern "C" fn cam_media_device_cleanup() {
    media_device_unregister((*((g_dev).v4l2_dev)).mdev);
    media_device_cleanup((*((g_dev).v4l2_dev)).mdev);
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*((g_dev).v4l2_dev)).mdev) as *const core::ffi::c_void)); } } else { { kvfree((((*((g_dev).v4l2_dev)).mdev) as *const core::ffi::c_void)); } });
    (*((g_dev).v4l2_dev)).mdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut media_device);
}

// source line 97
unsafe extern "C" fn cam_v4l2_device_setup(mut dev: *mut device) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_reg_fail: {
        (g_dev).v4l2_dev = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((120u64), (3264 as u32), ((b"cam_v4l2_device_setup\0".as_ptr()) as *const u8), (102 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((120u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((120u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut v4l2_device);
        if (!(!((g_dev).v4l2_dev).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        rc = v4l2_device_register(dev, (g_dev).v4l2_dev);
        if (rc) != 0 {
            break '__lbl_reg_fail;
        }
        return rc;
    } // label: reg_fail
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((g_dev).v4l2_dev) as *const core::ffi::c_void)); } } else { { kvfree((((g_dev).v4l2_dev) as *const core::ffi::c_void)); } });
    (g_dev).v4l2_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_device);
    return rc;
    0 as i32
}

// source line 118
unsafe extern "C" fn cam_v4l2_device_cleanup() {
    v4l2_device_unregister((g_dev).v4l2_dev);
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((g_dev).v4l2_dev) as *const core::ffi::c_void)); } } else { { kvfree((((g_dev).v4l2_dev) as *const core::ffi::c_void)); } });
    (g_dev).v4l2_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_device);
}

// source line 125
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_record_bind_latency(mut driver_name: *const u8, mut time_in_usec: u64) {
    cam_req_mgr_debug_record_bind_latency(driver_name, time_in_usec);
}

// source line 131
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_req_mgr_rwsem_read_op(mut lock: u32) {
    if ((lock) == ((((1 as i32)) as u32))) {
        down_read((((&raw mut (rwsem_lock))) as *mut rw_semaphore));
    } else {
        if ((lock) == ((((2 as i32)) as u32))) {
            up_read((((&raw mut (rwsem_lock))) as *mut rw_semaphore));
        }
    }
}

// source line 139
unsafe extern "C" fn cam_req_mgr_rwsem_write_op(mut lock: u32) {
    if ((lock) == ((((1 as i32)) as u32))) {
        down_write((((&raw mut (rwsem_lock))) as *mut rw_semaphore));
    } else {
        if ((lock) == ((((2 as i32)) as u32))) {
            up_write((((&raw mut (rwsem_lock))) as *mut rw_semaphore));
        }
    }
}

// source line 147
unsafe extern "C" fn cam_req_mgr_open(mut filep: *mut file) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_end: {
        '__lbl_mem_mgr_init_fail: {
            cam_req_mgr_rwsem_write_op((((1 as i32)) as u32));
            mutex_lock((((&raw mut (g_dev).cam_lock)) as *mut mutex));
            if (((g_dev).open_cnt) >= ((1 as i32))) {
                rc = ((114 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            rc = v4l2_fh_open(filep);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_open\0".as_ptr()) as *const u8), (161 as i32), ((b"v4l2_fh_open failed: %d\0".as_ptr()) as *const u8), rc);
 };
                break '__lbl_end;
            }
            spin_lock_bh((((&raw mut (g_dev).cam_eventq_lock)) as *mut spinlock));
            (g_dev).cam_eventq = (((*(filep)).private_data) as *mut v4l2_fh);
            spin_unlock_bh((((&raw mut (g_dev).cam_eventq_lock)) as *mut spinlock));
            { let __lp = ((&raw mut (g_dev).open_cnt)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            rc = cam_mem_mgr_init();
            if (rc) != 0 {
                { let __lp = ((&raw mut (g_dev).open_cnt)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
                { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_open\0".as_ptr()) as *const u8), (173 as i32), ((b"mem mgr init failed\0".as_ptr()) as *const u8));
 };
                break '__lbl_mem_mgr_init_fail;
            }
            mutex_unlock((((&raw mut (g_dev).cam_lock)) as *mut mutex));
            cam_req_mgr_rwsem_write_op((((2 as i32)) as u32));
            return rc;
        } // label: mem_mgr_init_fail
        v4l2_fh_release(filep);
    } // label: end
    mutex_unlock((((&raw mut (g_dev).cam_lock)) as *mut mutex));
    cam_req_mgr_rwsem_write_op((((2 as i32)) as u32));
    return rc;
    0 as i32
}

// source line 189
unsafe extern "C" fn cam_req_mgr_poll(mut f: *mut file, mut pll_table: *mut poll_table_struct) -> u32 {
    let mut masks: u32 = (0 as u32);
    let mut eventq: *mut v4l2_fh = (((*(f)).private_data) as *mut v4l2_fh);
    if (!(!(eventq).is_null())) {
        { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_poll\0".as_ptr()) as *const u8), (196 as i32), ((b"v4l2_fh_poll with unexpected input eventq\0".as_ptr()) as *const u8));
 };
        return masks;
    }
    poll_wait(f, (((&raw mut (*(eventq)).wait)) as *mut wait_queue_head), pll_table);
    if (v4l2_event_pending(eventq)) != 0 {
        { let __old = masks; let __nv = (__old | ((((2 as i32)) as u32))); masks = __nv; __nv };
    }
    return masks;
}

// source line 207
unsafe extern "C" fn cam_req_mgr_close(mut filep: *mut file) -> i32 {
    let mut sd: *mut v4l2_subdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_subdev);
    let mut csd: *mut cam_subdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_subdev);
    let mut vfh: *mut v4l2_fh = (((*(filep)).private_data) as *mut v4l2_fh);
    let mut subdev_fh: *mut v4l2_subdev_fh = { {
}
(((((((vfh) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut v4l2_subdev_fh) };
    cam_req_mgr_rwsem_write_op((((1 as i32)) as u32));
    mutex_lock((((&raw mut (g_dev).cam_lock)) as *mut mutex));
    { cam_print_log((3 as i32), (4 as i32), (2 as i32), ((b"cam_req_mgr_close\0".as_ptr()) as *const u8), (220 as i32), ((b"release invoked associated userspace process has died, open_cnt: %d\0".as_ptr()) as *const u8), (g_dev).open_cnt);
 };
    if (((g_dev).open_cnt) <= ((0 as i32))) {
        mutex_unlock((((&raw mut (g_dev).cam_lock)) as *mut mutex));
        cam_req_mgr_rwsem_write_op((((2 as i32)) as u32));
        return ((22 as i32)).wrapping_neg();
    }
    cam_req_mgr_handle_core_shutdown();
    (g_dev).shutdown_state = ((1 as i32)) != 0;
    {
        csd = { {
}
((((((((*((((&raw mut (cam_req_mgr_ordered_sd_list))) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((448 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_subdev) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut cam_subdev = { {
}
(((((((((*(csd)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((448 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_subdev) }; csd = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(csd)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (cam_req_mgr_ordered_sd_list))) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            sd = (((&raw mut (*(csd)).sd)) as *mut v4l2_subdev);
            if (!(((((*(sd)).flags) & ((4 as u32)))) != 0)) {
                continue '__kf_loop_1;
            }
            if !((*(sd)).internal_ops).is_null() {
                { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_req_mgr_close\0".as_ptr()) as *const u8), (237 as i32), ((b"Invoke subdev close for device %s\0".as_ptr()) as *const u8), (((&raw mut (*(sd)).name)) as *mut u8));
 };
}
 };
                { let mut __sd: *mut v4l2_subdev = sd;
let mut __result: i32 = 0 as i32;
if (!(!(__sd).is_null())) {
    __result = ((19 as i32)).wrapping_neg();
} else {
    if (!(!((*((*(__sd)).ops)).core).is_null())) {
        __result = ((515 as i32)).wrapping_neg();
    } else {
        if ((!((v4l2_subdev_call_wrappers).core).is_null()) && (((*((v4l2_subdev_call_wrappers).core)).ioctl).is_some())) {
            __result = (((((*((v4l2_subdev_call_wrappers).core)).ioctl).unwrap_unchecked())(__sd, (((263 as i32)) as u32), ((subdev_fh) as *mut core::ffi::c_void))) as i32);
        } else {
            if ((*((*((*(__sd)).ops)).core)).ioctl).is_some() {
                __result = (((((*((*((*(__sd)).ops)).core)).ioctl).unwrap_unchecked())(__sd, (((263 as i32)) as u32), ((subdev_fh) as *mut core::ffi::c_void))) as i32);
            } else {
                __result = ((515 as i32)).wrapping_neg();
            }
        }
    }
}
__result };
            }
        }
    }
    { let __lp = ((&raw mut (g_dev).open_cnt)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    (g_dev).shutdown_state = ((0 as i32)) != 0;
    v4l2_fh_release(filep);
    spin_lock_bh((((&raw mut (g_dev).cam_eventq_lock)) as *mut spinlock));
    (g_dev).cam_eventq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_fh);
    spin_unlock_bh((((&raw mut (g_dev).cam_eventq_lock)) as *mut spinlock));
    cam_req_mgr_util_free_hdls();
    cam_mem_mgr_deinit();
    mutex_unlock((((&raw mut (g_dev).cam_lock)) as *mut mutex));
    cam_req_mgr_rwsem_write_op((((2 as i32)) as u32));
    return (0 as i32);
}

// source line 271
unsafe extern "C" fn cam_v4l2_event_queue_notify_error(mut old: *const v4l2_event, mut new: *mut v4l2_event) {
    let mut ev_header: *mut cam_req_mgr_message = (((((((&raw const (((*(old))).u).data)) as *const u8)) as *mut u8)) as *mut cam_req_mgr_message);
    match (((*(old)).id) as i128) {
        0 | 2 | 5 => '__kf_sw_1: {
            if ((((*(ev_header)).u).frame_msg).request_id) != 0 {
                { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_v4l2_event_queue_notify_error\0".as_ptr()) as *const u8), (293 as i32), ((b"Failed to notify %s Sess %X FrameId %lld FrameMeta %d ReqId %lld link %X\0".as_ptr()) as *const u8), (if (((*(old)).id) == ((0 as u32))) { ((b"SOF_TS\0".as_ptr()) as *mut u8) } else { (if (((*(old)).id) == ((((2 as i32)) as u32))) { ((b"BOOT_TS\0".as_ptr()) as *mut u8) } else { ((b"UNIFIED_TS\0".as_ptr()) as *mut u8) }) }), (*(ev_header)).session_hdl, (((*(ev_header)).u).frame_msg).frame_id, (((*(ev_header)).u).frame_msg).frame_id_meta, (((*(ev_header)).u).frame_msg).request_id, (((*(ev_header)).u).frame_msg).link_hdl);
 };
            } else {
                { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (5 as i32);
__init.burst = (1 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_v4l2_event_queue_notify_error\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (4 as i32), (2 as i32), ((b"cam_v4l2_event_queue_notify_error\0".as_ptr()) as *const u8), (304 as i32), ((b"Failed to notify %s Sess %X FrameId %lld FrameMeta %d ReqId %lld link %X\0".as_ptr()) as *const u8), (if (((*(old)).id) == ((0 as u32))) { ((b"SOF_TS\0".as_ptr()) as *mut u8) } else { (if (((*(old)).id) == ((((2 as i32)) as u32))) { ((b"BOOT_TS\0".as_ptr()) as *mut u8) } else { ((b"UNIFIED_TS\0".as_ptr()) as *mut u8) }) }), (*(ev_header)).session_hdl, (((*(ev_header)).u).frame_msg).frame_id, (((*(ev_header)).u).frame_msg).frame_id_meta, (((*(ev_header)).u).frame_msg).request_id, (((*(ev_header)).u).frame_msg).link_hdl);
 };
 };
            }
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_v4l2_event_queue_notify_error\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (4 as i32), (1 as i32), ((b"cam_v4l2_event_queue_notify_error\0".as_ptr()) as *const u8), (313 as i32), ((b"Failed to notify ERROR Sess %X ReqId %d Link %X Type %d ERR_code: %u\0".as_ptr()) as *const u8), (*(ev_header)).session_hdl, (((*(ev_header)).u).err_msg).request_id, (((*(ev_header)).u).err_msg).link_hdl, (((*(ev_header)).u).err_msg).error_type, (((*(ev_header)).u).err_msg).error_code);
 };
 };
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_v4l2_event_queue_notify_error\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (4 as i32), (1 as i32), ((b"cam_v4l2_event_queue_notify_error\0".as_ptr()) as *const u8), (323 as i32), ((b"Failed to notify node event. Sess 0x%x ReqId %d Lnk 0x%x dev_hdl: %d evt_type: %u evt_cause: %u\0".as_ptr()) as *const u8), (*(ev_header)).session_hdl, (((*(ev_header)).u).node_msg).request_id, (((*(ev_header)).u).node_msg).link_hdl, (((*(ev_header)).u).node_msg).device_hdl, (((*(ev_header)).u).node_msg).event_type, (((*(ev_header)).u).node_msg).event_cause);
 };
 };
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_v4l2_event_queue_notify_error\0".as_ptr()) as *const u8), (327 as i32), ((b"Failed to notify crm event id %d\0".as_ptr()) as *const u8), (*(old)).id);
 };
        },
    }
}

// source line 335
unsafe extern "C" fn cam_subscribe_event(mut fh: *mut v4l2_fh, mut sub: *const v4l2_event_subscription) -> i32 {
    { let __lp = ((&raw mut (g_dev).v4l2_sub_ids)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((((1 as i32)) << (((*(sub)).id) as u32))) as u32))); *__lp = __nv; __nv };
    return v4l2_event_subscribe(fh, sub, (((200 as i32)) as u32), (((((&raw mut (g_cam_v4l2_ops))) as *mut v4l2_subscribed_event_ops)) as *const v4l2_subscribed_event_ops));
}

// source line 343
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_req_mgr_get_id_subscribed() -> u32 {
    return (g_dev).v4l2_sub_ids;
}

// source line 349
unsafe extern "C" fn cam_unsubscribe_event(mut fh: *mut v4l2_fh, mut sub: *const v4l2_event_subscription) -> i32 {
    { let __lp = ((&raw mut (g_dev).v4l2_sub_ids)) as *mut u32; let __old = *__lp; let __nv = (__old & ((((!((((1 as i32)) << (((*(sub)).id) as u32))))) as u32))); *__lp = __nv; __nv };
    return v4l2_event_unsubscribe(fh, sub);
}

// source line 356
unsafe extern "C" fn cam_private_ioctl(mut file: *mut file, mut fh: *mut core::ffi::c_void, mut valid_prio: bool, mut cmd: u32, mut arg: *mut core::ffi::c_void) -> i64 {
    let mut rc: i32 = (0 as i32);
    let mut k_ioctl: *mut cam_control = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_control);
    if (((!(!(arg).is_null()))) || (((((cmd) as u64)) != ((3222820544 as u64))))) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    k_ioctl = ((arg) as *mut cam_control);
    if (!(((*(k_ioctl)).handle) != 0)) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    match (((*(k_ioctl)).op_code) as i128) {
        268 => '__kf_sw_1: {
            {
                let mut ses_info: cam_req_mgr_session_info = core::mem::zeroed::<cam_req_mgr_session_info>();
                if (((((*(k_ioctl)).size) as u64)) != ((8u64))) {
                    return ((((22 as i32)).wrapping_neg()) as i64);
                }
                if (copy_from_user((((((&raw mut (ses_info))) as *mut cam_req_mgr_session_info)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(k_ioctl)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (8u64))) != 0 {
                    return ((((14 as i32)).wrapping_neg()) as i64);
                }
                rc = cam_req_mgr_create_session((((&raw mut (ses_info))) as *mut cam_req_mgr_session_info));
                if (!((rc) != 0)) {
                    if (copy_to_user({ (1 as i32);
(((*(k_ioctl)).handle) as *mut core::ffi::c_void) }, (((((&raw mut (ses_info))) as *mut cam_req_mgr_session_info)) as *const core::ffi::c_void), (8u64))) != 0 {
                        rc = ((14 as i32)).wrapping_neg();
                    }
                }
            }
            break '__kf_sw_1;
        },
        269 => '__kf_sw_1: {
            {
                let mut ses_info: cam_req_mgr_session_info = core::mem::zeroed::<cam_req_mgr_session_info>();
                if (((((*(k_ioctl)).size) as u64)) != ((8u64))) {
                    return ((((22 as i32)).wrapping_neg()) as i64);
                }
                if (copy_from_user((((((&raw mut (ses_info))) as *mut cam_req_mgr_session_info)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(k_ioctl)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (8u64))) != 0 {
                    return ((((14 as i32)).wrapping_neg()) as i64);
                }
                rc = cam_req_mgr_destroy_session((((&raw mut (ses_info))) as *mut cam_req_mgr_session_info), ((0 as i32)) != 0);
            }
            break '__kf_sw_1;
        },
        270 => '__kf_sw_1: {
            {
                let mut ver_info: cam_req_mgr_ver_info = core::mem::zeroed::<cam_req_mgr_ver_info>();
                if (((((*(k_ioctl)).size) as u64)) != ((268u64))) {
                    return ((((22 as i32)).wrapping_neg()) as i64);
                }
                if (copy_from_user((((((&raw mut ((ver_info).u).link_info_v1)) as *mut cam_req_mgr_link_info)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(k_ioctl)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (268u64))) != 0 {
                    return ((((14 as i32)).wrapping_neg()) as i64);
                }
                (ver_info).version = (((1 as i32)) as u32);
                rc = cam_req_mgr_link((((&raw mut (ver_info))) as *mut cam_req_mgr_ver_info));
                if (!((rc) != 0)) {
                    if (copy_to_user({ (1 as i32);
(((*(k_ioctl)).handle) as *mut core::ffi::c_void) }, (((((&raw mut ((ver_info).u).link_info_v1)) as *mut cam_req_mgr_link_info)) as *const core::ffi::c_void), (268u64))) != 0 {
                        rc = ((14 as i32)).wrapping_neg();
                    }
                }
            }
            break '__kf_sw_1;
        },
        280 => '__kf_sw_1: {
            {
                let mut ver_info: cam_req_mgr_ver_info = core::mem::zeroed::<cam_req_mgr_ver_info>();
                if (((((*(k_ioctl)).size) as u64)) != ((1036u64))) {
                    return ((((22 as i32)).wrapping_neg()) as i64);
                }
                if (copy_from_user((((((&raw mut ((ver_info).u).link_info_v2)) as *mut cam_req_mgr_link_info_v2)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(k_ioctl)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (1036u64))) != 0 {
                    return ((((14 as i32)).wrapping_neg()) as i64);
                }
                (ver_info).version = (((2 as i32)) as u32);
                rc = cam_req_mgr_link_v2((((&raw mut (ver_info))) as *mut cam_req_mgr_ver_info));
                if (!((rc) != 0)) {
                    if (copy_to_user({ (1 as i32);
(((*(k_ioctl)).handle) as *mut core::ffi::c_void) }, (((((&raw mut ((ver_info).u).link_info_v2)) as *mut cam_req_mgr_link_info_v2)) as *const core::ffi::c_void), (1036u64))) != 0 {
                        rc = ((14 as i32)).wrapping_neg();
                    }
                }
            }
            break '__kf_sw_1;
        },
        271 => '__kf_sw_1: {
            {
                let mut unlink_info: cam_req_mgr_unlink_info = core::mem::zeroed::<cam_req_mgr_unlink_info>();
                if (((((*(k_ioctl)).size) as u64)) != ((8u64))) {
                    return ((((22 as i32)).wrapping_neg()) as i64);
                }
                if (copy_from_user((((((&raw mut (unlink_info))) as *mut cam_req_mgr_unlink_info)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(k_ioctl)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (8u64))) != 0 {
                    return ((((14 as i32)).wrapping_neg()) as i64);
                }
                rc = cam_req_mgr_unlink((((&raw mut (unlink_info))) as *mut cam_req_mgr_unlink_info));
            }
            break '__kf_sw_1;
        },
        272 => '__kf_sw_1: {
            {
                let mut sched_req: cam_req_mgr_sched_request = core::mem::zeroed::<cam_req_mgr_sched_request>();
                if (((((*(k_ioctl)).size) as u64)) != ((32u64))) {
                    return ((((22 as i32)).wrapping_neg()) as i64);
                }
                if (copy_from_user((((((&raw mut (sched_req))) as *mut cam_req_mgr_sched_request)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(k_ioctl)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (32u64))) != 0 {
                    return ((((14 as i32)).wrapping_neg()) as i64);
                }
                rc = cam_req_mgr_schedule_request((((&raw mut (sched_req))) as *mut cam_req_mgr_sched_request));
            }
            break '__kf_sw_1;
        },
        282 => '__kf_sw_1: {
            {
                let mut sched_req: cam_req_mgr_sched_request_v2 = core::mem::zeroed::<cam_req_mgr_sched_request_v2>();
                if (((((*(k_ioctl)).size) as u64)) != ((72u64))) {
                    return ((((22 as i32)).wrapping_neg()) as i64);
                }
                if (copy_from_user((((((&raw mut (sched_req))) as *mut cam_req_mgr_sched_request_v2)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(k_ioctl)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (72u64))) != 0 {
                    return ((((14 as i32)).wrapping_neg()) as i64);
                }
                rc = cam_req_mgr_schedule_request_v2((((&raw mut (sched_req))) as *mut cam_req_mgr_sched_request_v2));
            }
            break '__kf_sw_1;
        },
        288 => '__kf_sw_1: {
            {
                let mut sched_req: *mut cam_req_mgr_sched_request_v3 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_sched_request_v3);
                let mut crm_sched_req: cam_req_mgr_sched_request_v3 = core::mem::zeroed::<cam_req_mgr_sched_request_v3>();
                let mut sched_req_size: i32 = 0 as i32;
                let mut num_links: i32 = (0 as i32);
                if (copy_from_user((((((&raw mut (crm_sched_req))) as *mut cam_req_mgr_sched_request_v3)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(k_ioctl)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (64u64))) != 0 {
                    return ((((14 as i32)).wrapping_neg()) as i64);
                }
                num_links = (crm_sched_req).num_links;
                if ((((num_links) > ((4 as i32)))) || (((num_links) < ((0 as i32))))) {
                    return ((((22 as i32)).wrapping_neg()) as i64);
                }
                sched_req_size = (((((64u64)).wrapping_add(((((num_links) as u64)).wrapping_mul((4u64)))))) as i32);
                if (((*(k_ioctl)).size) != (((sched_req_size) as u32))) {
                    return ((((22 as i32)).wrapping_neg()) as i64);
                }
                sched_req = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc(((sched_req_size) as u64), (3264 as u32), ((b"cam_private_ioctl\0".as_ptr()) as *const u8), (526 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof(((sched_req_size) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof(((sched_req_size) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_req_mgr_sched_request_v3);
                if (!(!(sched_req).is_null())) {
                    return ((((12 as i32)).wrapping_neg()) as i64);
                }
                if (copy_from_user(((sched_req) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(k_ioctl)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), ((sched_req_size) as u64))) != 0 {
                    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((sched_req) as *const core::ffi::c_void)); } } else { { kvfree(((sched_req) as *const core::ffi::c_void)); } });
                    sched_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_sched_request_v3);
                    return ((((14 as i32)).wrapping_neg()) as i64);
                }
                if (((*(sched_req)).num_links) != (num_links)) {
                    { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_private_ioctl\0".as_ptr()) as *const u8), (541 as i32), ((b"num_links mismatch: hdr:%d body:%d\0".as_ptr()) as *const u8), num_links, (*(sched_req)).num_links);
 };
                    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((sched_req) as *const core::ffi::c_void)); } } else { { kvfree(((sched_req) as *const core::ffi::c_void)); } });
                    sched_req = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_sched_request_v3);
                    return ((((22 as i32)).wrapping_neg()) as i64);
                }
                rc = cam_req_mgr_schedule_request_v3(sched_req);
                (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((sched_req) as *const core::ffi::c_void)); } } else { { kvfree(((sched_req) as *const core::ffi::c_void)); } });
            }
            break '__kf_sw_1;
        },
        273 => '__kf_sw_1: {
            {
                let mut flush_info: cam_req_mgr_flush_info = core::mem::zeroed::<cam_req_mgr_flush_info>();
                if (((((*(k_ioctl)).size) as u64)) != ((24u64))) {
                    return ((((22 as i32)).wrapping_neg()) as i64);
                }
                if (copy_from_user((((((&raw mut (flush_info))) as *mut cam_req_mgr_flush_info)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(k_ioctl)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (24u64))) != 0 {
                    return ((((14 as i32)).wrapping_neg()) as i64);
                }
                rc = cam_req_mgr_flush_requests((((&raw mut (flush_info))) as *mut cam_req_mgr_flush_info));
            }
            break '__kf_sw_1;
        },
        274 => '__kf_sw_1: {
            {
                let mut sync_info: cam_req_mgr_sync_mode = core::mem::zeroed::<cam_req_mgr_sync_mode>();
                if (((((*(k_ioctl)).size) as u64)) != ((28u64))) {
                    return ((((22 as i32)).wrapping_neg()) as i64);
                }
                if (copy_from_user((((((&raw mut (sync_info))) as *mut cam_req_mgr_sync_mode)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(k_ioctl)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (28u64))) != 0 {
                    return ((((14 as i32)).wrapping_neg()) as i64);
                }
                rc = cam_req_mgr_sync_config((((&raw mut (sync_info))) as *mut cam_req_mgr_sync_mode));
            }
            break '__kf_sw_1;
        },
        275 => '__kf_sw_1: {
            {
                let mut cmd: cam_mem_mgr_alloc_cmd = core::mem::zeroed::<cam_mem_mgr_alloc_cmd>();
                let mut cmd_v2: cam_mem_mgr_alloc_cmd_v2 = { let mut __init: cam_mem_mgr_alloc_cmd_v2 = core::mem::zeroed();
__init.version = (0 as u32);
__init };
                if (((((*(k_ioctl)).size) as u64)) != ((104u64))) {
                    return ((((22 as i32)).wrapping_neg()) as i64);
                }
                if (copy_from_user((((((&raw mut (cmd))) as *mut cam_mem_mgr_alloc_cmd)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(k_ioctl)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (104u64))) != 0 {
                    rc = ((14 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                sized_strscpy((((&raw mut (cmd_v2).buf_name)) as *mut u8), ((b"UNKNOWN\0".as_ptr()) as *const u8), (((128 as i32)) as u64));
                memcpy((((((&raw mut (cmd_v2).mmu_hdls)) as *mut i32)) as *mut core::ffi::c_void), (((((&raw mut (cmd).mmu_hdls)) as *mut i32)) as *const core::ffi::c_void), (64 as u64));
                (cmd_v2).num_hdl = (cmd).num_hdl;
                (cmd_v2).flags = (cmd).flags;
                (cmd_v2).len = (cmd).len;
                (cmd_v2).align = (cmd).align;
                rc = cam_mem_mgr_alloc_and_map((((&raw mut (cmd_v2))) as *mut cam_mem_mgr_alloc_cmd_v2));
                memcpy((((((&raw mut (cmd).out)) as *mut cam_mem_alloc_out_params)) as *mut core::ffi::c_void), (((((&raw mut (cmd_v2).out)) as *mut cam_mem_alloc_out_params)) as *const core::ffi::c_void), (16u64));
                if (!((rc) != 0)) {
                    if (copy_to_user({ (1 as i32);
(((*(k_ioctl)).handle) as *mut core::ffi::c_void) }, (((((&raw mut (cmd))) as *mut cam_mem_mgr_alloc_cmd)) as *const core::ffi::c_void), (104u64))) != 0 {
                        rc = ((14 as i32)).wrapping_neg();
                        break '__kf_sw_1;
                    }
                }
            }
            break '__kf_sw_1;
        },
        284 => '__kf_sw_1: {
            {
                let mut cmd: cam_mem_mgr_alloc_cmd_v2 = core::mem::zeroed::<cam_mem_mgr_alloc_cmd_v2>();
                if (((((*(k_ioctl)).size) as u64)) != ((272u64))) {
                    return ((((22 as i32)).wrapping_neg()) as i64);
                }
                if (copy_from_user((((((&raw mut (cmd))) as *mut cam_mem_mgr_alloc_cmd_v2)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(k_ioctl)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (272u64))) != 0 {
                    rc = ((14 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                rc = cam_mem_mgr_alloc_and_map((((&raw mut (cmd))) as *mut cam_mem_mgr_alloc_cmd_v2));
                if (!((rc) != 0)) {
                    if (copy_to_user({ (1 as i32);
(((*(k_ioctl)).handle) as *mut core::ffi::c_void) }, (((((&raw mut (cmd))) as *mut cam_mem_mgr_alloc_cmd_v2)) as *const core::ffi::c_void), (272u64))) != 0 {
                        rc = ((14 as i32)).wrapping_neg();
                        break '__kf_sw_1;
                    }
                }
            }
            break '__kf_sw_1;
        },
        276 => '__kf_sw_1: {
            {
                let mut cmd: cam_mem_mgr_map_cmd = core::mem::zeroed::<cam_mem_mgr_map_cmd>();
                let mut cmd_v2: cam_mem_mgr_map_cmd_v2 = { let mut __init: cam_mem_mgr_map_cmd_v2 = core::mem::zeroed();
__init.version = (0 as u32);
__init };
                if (((((*(k_ioctl)).size) as u64)) != ((96u64))) {
                    return ((((22 as i32)).wrapping_neg()) as i64);
                }
                if (copy_from_user((((((&raw mut (cmd))) as *mut cam_mem_mgr_map_cmd)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(k_ioctl)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (96u64))) != 0 {
                    rc = ((14 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                sized_strscpy((((&raw mut (cmd_v2).buf_name)) as *mut u8), ((b"UNKNOWN\0".as_ptr()) as *const u8), (((128 as i32)) as u64));
                memcpy((((((&raw mut (cmd_v2).mmu_hdls)) as *mut i32)) as *mut core::ffi::c_void), (((((&raw mut (cmd).mmu_hdls)) as *mut i32)) as *const core::ffi::c_void), (64 as u64));
                (cmd_v2).num_hdl = (cmd).num_hdl;
                (cmd_v2).flags = (cmd).flags;
                (cmd_v2).fd = (cmd).fd;
                rc = cam_mem_mgr_map((((&raw mut (cmd_v2))) as *mut cam_mem_mgr_map_cmd_v2));
                memcpy((((((&raw mut (cmd).out)) as *mut cam_mem_map_out_params)) as *mut core::ffi::c_void), (((((&raw mut (cmd_v2).out)) as *mut cam_mem_map_out_params)) as *const core::ffi::c_void), (16u64));
                if (!((rc) != 0)) {
                    if (copy_to_user({ (1 as i32);
(((*(k_ioctl)).handle) as *mut core::ffi::c_void) }, (((((&raw mut (cmd))) as *mut cam_mem_mgr_map_cmd)) as *const core::ffi::c_void), (96u64))) != 0 {
                        rc = ((14 as i32)).wrapping_neg();
                        break '__kf_sw_1;
                    }
                }
            }
            break '__kf_sw_1;
        },
        285 => '__kf_sw_1: {
            {
                let mut cmd: cam_mem_mgr_map_cmd_v2 = core::mem::zeroed::<cam_mem_mgr_map_cmd_v2>();
                if (((((*(k_ioctl)).size) as u64)) != ((256u64))) {
                    return ((((22 as i32)).wrapping_neg()) as i64);
                }
                if (copy_from_user((((((&raw mut (cmd))) as *mut cam_mem_mgr_map_cmd_v2)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(k_ioctl)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (256u64))) != 0 {
                    rc = ((14 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                rc = cam_mem_mgr_map((((&raw mut (cmd))) as *mut cam_mem_mgr_map_cmd_v2));
                if (!((rc) != 0)) {
                    if (copy_to_user({ (1 as i32);
(((*(k_ioctl)).handle) as *mut core::ffi::c_void) }, (((((&raw mut (cmd))) as *mut cam_mem_mgr_map_cmd_v2)) as *const core::ffi::c_void), (256u64))) != 0 {
                        rc = ((14 as i32)).wrapping_neg();
                        break '__kf_sw_1;
                    }
                }
            }
            break '__kf_sw_1;
        },
        277 => '__kf_sw_1: {
            {
                let mut cmd: cam_mem_mgr_release_cmd = core::mem::zeroed::<cam_mem_mgr_release_cmd>();
                if (((((*(k_ioctl)).size) as u64)) != ((8u64))) {
                    return ((((22 as i32)).wrapping_neg()) as i64);
                }
                if (copy_from_user((((((&raw mut (cmd))) as *mut cam_mem_mgr_release_cmd)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(k_ioctl)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (8u64))) != 0 {
                    rc = ((14 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                rc = cam_mem_mgr_release((((&raw mut (cmd))) as *mut cam_mem_mgr_release_cmd));
            }
            break '__kf_sw_1;
        },
        278 => '__kf_sw_1: {
            {
                let mut cmd: cam_mem_cache_ops_cmd = core::mem::zeroed::<cam_mem_cache_ops_cmd>();
                if (((((*(k_ioctl)).size) as u64)) != ((8u64))) {
                    return ((((22 as i32)).wrapping_neg()) as i64);
                }
                if (copy_from_user((((((&raw mut (cmd))) as *mut cam_mem_cache_ops_cmd)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(k_ioctl)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (8u64))) != 0 {
                    rc = ((14 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                rc = cam_mem_mgr_cache_ops((((&raw mut (cmd))) as *mut cam_mem_cache_ops_cmd));
            }
            break '__kf_sw_1;
        },
        286 => '__kf_sw_1: {
            {
                let mut cmd: cam_mem_cpu_access_op = core::mem::zeroed::<cam_mem_cpu_access_op>();
                if (((((*(k_ioctl)).size) as u64)) != ((40u64))) {
                    return ((((22 as i32)).wrapping_neg()) as i64);
                }
                if (copy_from_user((((((&raw mut (cmd))) as *mut cam_mem_cpu_access_op)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(k_ioctl)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (40u64))) != 0 {
                    rc = ((14 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                rc = cam_mem_mgr_cpu_access_op((((&raw mut (cmd))) as *mut cam_mem_cpu_access_op));
                if (rc) != 0 {
                    rc = ((22 as i32)).wrapping_neg();
                }
            }
            break '__kf_sw_1;
        },
        279 => '__kf_sw_1: {
            {
                let mut cmd: cam_req_mgr_link_control = core::mem::zeroed::<cam_req_mgr_link_control>();
                if (((((*(k_ioctl)).size) as u64)) != ((32u64))) {
                    return ((((22 as i32)).wrapping_neg()) as i64);
                }
                if (copy_from_user((((((&raw mut (cmd))) as *mut cam_req_mgr_link_control)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(k_ioctl)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (32u64))) != 0 {
                    rc = ((14 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                rc = cam_req_mgr_link_control((((&raw mut (cmd))) as *mut cam_req_mgr_link_control));
                if (rc) != 0 {
                    rc = ((22 as i32)).wrapping_neg();
                }
            }
            break '__kf_sw_1;
        },
        281 => '__kf_sw_1: {
            {
                let mut cmd: cam_dump_req_cmd = core::mem::zeroed::<cam_dump_req_cmd>();
                if (!(cam_debugfs_available())) {
                    { if core::hint::unlikely((((((debug_mdl) & ((2 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (1 as i32), (4 as i32), ((b"cam_private_ioctl\0".as_ptr()) as *const u8), (767 as i32), ((b"Dump request disabled\0".as_ptr()) as *const u8));
 };
}
 };
                    return (0 as i64);
                }
                if (((((*(k_ioctl)).size) as u64)) != ((40u64))) {
                    return ((((22 as i32)).wrapping_neg()) as i64);
                }
                if (copy_from_user((((((&raw mut (cmd))) as *mut cam_dump_req_cmd)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(k_ioctl)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (40u64))) != 0 {
                    rc = ((14 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                rc = cam_req_mgr_dump_request((((&raw mut (cmd))) as *mut cam_dump_req_cmd));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_private_ioctl\0".as_ptr()) as *const u8), (783 as i32), ((b"dump fail for dev %d req %llu rc %d\0".as_ptr()) as *const u8), (cmd).dev_handle, (cmd).issue_req_id, rc);
 };
                    break '__kf_sw_1;
                }
                if (copy_to_user({ (1 as i32);
(((*(k_ioctl)).handle) as *mut core::ffi::c_void) }, (((((&raw mut (cmd))) as *mut cam_dump_req_cmd)) as *const core::ffi::c_void), (40u64))) != 0 {
                    rc = ((14 as i32)).wrapping_neg();
                }
            }
            break '__kf_sw_1;
        },
        283 => '__kf_sw_1: {
            {
                let mut cmd: cam_req_mgr_link_properties = core::mem::zeroed::<cam_req_mgr_link_properties>();
                if (((((*(k_ioctl)).size) as u64)) != ((48u64))) {
                    return ((((22 as i32)).wrapping_neg()) as i64);
                }
                if (copy_from_user((((((&raw mut (cmd))) as *mut cam_req_mgr_link_properties)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(k_ioctl)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (48u64))) != 0 {
                    rc = ((14 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                rc = cam_req_mgr_link_properties((((&raw mut (cmd))) as *mut cam_req_mgr_link_properties));
            }
            break '__kf_sw_1;
        },
        287 => '__kf_sw_1: {
            {
                let mut cmd: cam_req_mgr_query_cap = core::mem::zeroed::<cam_req_mgr_query_cap>();
                if (((((*(k_ioctl)).size) as u64)) != ((48u64))) {
                    return ((((22 as i32)).wrapping_neg()) as i64);
                }
                if (copy_from_user((((((&raw mut (cmd))) as *mut cam_req_mgr_query_cap)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(k_ioctl)).handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (48u64))) != 0 {
                    rc = ((14 as i32)).wrapping_neg();
                    break '__kf_sw_1;
                }
                (cmd).feature_mask = (0 as u64);
                rc = cam_mem_mgr_check_for_supported_heaps((((&raw mut (cmd).feature_mask)) as *mut u64));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_private_ioctl\0".as_ptr()) as *const u8), (825 as i32), ((b"Failed to retrieve heap capability rc: %d\0".as_ptr()) as *const u8), rc);
 };
                    break '__kf_sw_1;
                }
                if (copy_to_user({ (1 as i32);
(((*(k_ioctl)).handle) as *mut core::ffi::c_void) }, (((((&raw mut (cmd))) as *mut cam_req_mgr_query_cap)) as *const core::ffi::c_void), (48u64))) != 0 {
                    rc = ((14 as i32)).wrapping_neg();
                }
            }
            break '__kf_sw_1;
        },
        289 => '__kf_sw_1: {
            {
                let mut __loc_cam_key_buffer: *mut cam_debug_record_key_message_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_debug_record_key_message_buffer);
                let mut __loc_cam_io_record_buffer: *mut cam_io_data_record = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_io_data_record);
                let mut __loc_cam_power_record_buffer: *mut cam_power_info_record = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_power_info_record);
                if (((((*(k_ioctl)).size) as u64)) == ((24040u64))) {
                    __loc_cam_key_buffer = cam_get_key_msg_buffer();
                    if ((__loc_cam_key_buffer) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_debug_record_key_message_buffer))) {
                        rc = ((14 as i32)).wrapping_neg();
                    } else {
                        if (copy_to_user({ (1 as i32);
(((*(k_ioctl)).handle) as *mut core::ffi::c_void) }, ((__loc_cam_key_buffer) as *const core::ffi::c_void), (24040u64))) != 0 {
                            rc = ((14 as i32)).wrapping_neg();
                        }
                    }
                } else {
                    if (((((*(k_ioctl)).size) as u64)) == ((6416u64))) {
                        __loc_cam_power_record_buffer = cam_get_power_msg_buffer();
                        if ((__loc_cam_power_record_buffer) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_power_info_record))) {
                            rc = ((14 as i32)).wrapping_neg();
                        } else {
                            if (copy_to_user({ (1 as i32);
(((*(k_ioctl)).handle) as *mut core::ffi::c_void) }, ((__loc_cam_power_record_buffer) as *const core::ffi::c_void), (6416u64))) != 0 {
                                rc = ((14 as i32)).wrapping_neg();
                            }
                        }
                    } else {
                        if (((((*(k_ioctl)).size) as u64)) == ((63536u64))) {
                            __loc_cam_io_record_buffer = cam_get_io_msg_buffer();
                            if ((__loc_cam_io_record_buffer) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_io_data_record))) {
                                rc = ((14 as i32)).wrapping_neg();
                            } else {
                                if (copy_to_user({ (1 as i32);
(((*(k_ioctl)).handle) as *mut core::ffi::c_void) }, ((__loc_cam_io_record_buffer) as *const core::ffi::c_void), (63536u64))) != 0 {
                                    rc = ((14 as i32)).wrapping_neg();
                                }
                            }
                        } else {
                            return ((((22 as i32)).wrapping_neg()) as i64);
                        }
                    }
                }
            }
            break '__kf_sw_1;
        },
        290 => '__kf_sw_1: {
            {
                dump_sensor_setting();
            }
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_private_ioctl\0".as_ptr()) as *const u8), (894 as i32), ((b"Invalid Opcode %d\0".as_ptr()) as *const u8), (*(k_ioctl)).op_code);
 };
            rc = ((515 as i32)).wrapping_neg();
        },
    }
    return ((rc) as i64);
}

// source line 907
unsafe extern "C" fn cam_video_device_setup() -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_video_fail: {
        '__lbl_v4l2_fail: {
            '__lbl_entity_fail: {
                (g_dev).video = video_device_alloc();
                if (!(!((g_dev).video).is_null())) {
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_video_fail;
                }
                (*((g_dev).video)).v4l2_dev = (g_dev).v4l2_dev;
                sized_strscpy((((&raw mut (*((g_dev).video)).name)) as *mut u8), ((b"cam-req-mgr\0".as_ptr()) as *const u8), (64 as u64));
                (*((g_dev).video)).release = Some(video_device_release_empty);
                (*((g_dev).video)).fops = (((((&raw mut (g_cam_fops))) as *mut v4l2_file_operations)) as *const v4l2_file_operations);
                (*((g_dev).video)).ioctl_ops = (((&raw const (g_cam_ioctl_ops))) as *const v4l2_ioctl_ops);
                (*((g_dev).video)).minor = ((1 as i32)).wrapping_neg();
                (*((g_dev).video)).vfl_type = (0 as u32);
                { let __lp = ((&raw mut (*((g_dev).video)).device_caps)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
                rc = video_register_device((g_dev).video, (0 as u32), ((1 as i32)).wrapping_neg());
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_video_device_setup\0".as_ptr()) as *const u8), (931 as i32), ((b"video device registration failure rc = %d, name = %s, device_caps = %d\0".as_ptr()) as *const u8), rc, (((&raw mut (*((g_dev).video)).name)) as *mut u8), (*((g_dev).video)).device_caps);
 };
                    break '__lbl_v4l2_fail;
                }
                rc = media_entity_pads_init((((&raw mut (*((g_dev).video)).entity)) as *mut media_entity), (0 as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut media_pad));
                if (rc) != 0 {
                    break '__lbl_entity_fail;
                }
                ((*((g_dev).video)).entity).function = (((65536 as i32)) as u32);
                ((*((g_dev).video)).entity).name = video_device_node_name((g_dev).video);
                return rc;
            } // label: entity_fail
            video_unregister_device((g_dev).video);
        } // label: v4l2_fail
        video_device_release((g_dev).video);
        (g_dev).video = (core::ptr::null_mut::<core::ffi::c_void>() as *mut video_device);
    } // label: video_fail
    return rc;
    0 as i32
}

// source line 953
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_req_mgr_notify_message(mut msg: *mut cam_req_mgr_message, mut id: u32, mut r#type: u32) -> i32 {
    let mut event: v4l2_event = core::mem::zeroed::<v4l2_event>();
    let mut ev_header: *mut cam_req_mgr_message = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_message);
    if (!(!(msg).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    if ((id) == ((((1 as i32)) as u32))) {
        cam_req_mgr_dump_linked_devices_on_err((((*(msg)).u).err_msg).link_hdl);
    }
    if ((id) == ((((6 as i32)) as u32))) {
        cam_req_mgr_dump_linked_devices_on_err((((*(msg)).u).pf_err_msg).link_hdl);
    }
    (event).id = id;
    (event).r#type = r#type;
    ev_header = (((((&raw mut ((event).u).data)) as *mut u8)) as *mut cam_req_mgr_message);
    memcpy(((ev_header) as *mut core::ffi::c_void), ((msg) as *const core::ffi::c_void), (64u64));
    v4l2_event_queue((g_dev).video, (((((&raw mut (event))) as *mut v4l2_event)) as *const v4l2_event));
    return (0 as i32);
}

// source line 981
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_video_device_cleanup() {
    media_entity_cleanup((((&raw mut (*((g_dev).video)).entity)) as *mut media_entity));
    video_unregister_device((g_dev).video);
    video_device_release((g_dev).video);
    (g_dev).video = (core::ptr::null_mut::<core::ffi::c_void>() as *mut video_device);
}

// source line 989
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_subdev_notify_message(mut subdev_type: u32, mut message_type: u32, mut data: *mut core::ffi::c_void) {
    let mut sd: *mut v4l2_subdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_subdev);
    let mut csd: *mut cam_subdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_subdev);
    {
        sd = { {
}
((((((((*((((&raw mut (*((g_dev).v4l2_dev)).subdevs)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((120 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut v4l2_subdev) };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut v4l2_subdev = { {
}
(((((((((*(sd)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((120 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut v4l2_subdev) }; sd = __v; __v }; }
            if !((!((list_is_head((((((&raw mut (*(sd)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*((g_dev).v4l2_dev)).subdevs)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if ((((*(sd)).entity).function) == (subdev_type)) {
                csd = { {
}
(((((((sd) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_subdev) };
                if ((((match ((*(csd)).msg_cb) { Some(__f) => __f as usize, None => 0usize }) as u64)) != ((0 as u64))) {
                    (((*(csd)).msg_cb).unwrap_unchecked())(sd, message_type, data);
                }
            }
        }
    }
}

// source line 1006
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_req_mgr_is_open() -> bool {
    let mut crm_status: bool = ((0 as i32)) != 0;
    mutex_lock((((&raw mut (g_dev).cam_lock)) as *mut mutex));
    crm_status = ((if ((g_dev).open_cnt) != 0 { (1 as i32) } else { (0 as i32) })) != 0;
    mutex_unlock((((&raw mut (g_dev).cam_lock)) as *mut mutex));
    return crm_status;
}

// source line 1018
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_req_mgr_is_shutdown() -> bool {
    return (g_dev).shutdown_state;
}

// source line 1024
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_register_subdev(mut csd: *mut cam_subdev) -> i32 {
    let mut sd: *mut v4l2_subdev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_subdev);
    let mut rc: i32 = 0 as i32;
    '__lbl_reg_fail: {
        if (!((g_dev).state)) {
            { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_register_subdev\0".as_ptr()) as *const u8), (1030 as i32), ((b"camera root device not ready yet\0".as_ptr()) as *const u8));
 };
}
 };
            return ((517 as i32)).wrapping_neg();
        }
        if (((!(!(csd).is_null()))) || ((!(!((*(csd)).name).is_null())))) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_register_subdev\0".as_ptr()) as *const u8), (1035 as i32), ((b"invalid arguments\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        mutex_lock((((&raw mut (g_dev).dev_lock)) as *mut mutex));
        sd = (((&raw mut (*(csd)).sd)) as *mut v4l2_subdev);
        v4l2_subdev_init(sd, (*(csd)).ops);
        (*(sd)).internal_ops = (*(csd)).internal_ops;
        snprintf((((&raw mut (*(sd)).name)) as *mut u8), (((32 as i32)) as u64), ((b"%s\0".as_ptr()) as *const u8), (*(csd)).name);
        v4l2_set_subdevdata(sd, (*(csd)).token);
        (*(sd)).flags = (*(csd)).sd_flags;
        ((*(sd)).entity).num_pads = (0 as u16);
        ((*(sd)).entity).pads = (core::ptr::null_mut::<core::ffi::c_void>() as *mut media_pad);
        ((*(sd)).entity).function = (*(csd)).ent_function;
        list_add((((&raw mut (*(csd)).list)) as *mut list_head), (((&raw mut (cam_req_mgr_ordered_sd_list))) as *mut list_head));
        list_sort((core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void), (((&raw mut (cam_req_mgr_ordered_sd_list))) as *mut list_head), Some(cam_req_mgr_ordered_list_cmp));
        rc = __v4l2_device_register_subdev((g_dev).v4l2_dev, sd, (((&raw mut (__this_module))) as *mut module));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_register_subdev\0".as_ptr()) as *const u8), (1058 as i32), ((b"register subdev failed\0".as_ptr()) as *const u8));
 };
            break '__lbl_reg_fail;
        }
        rc = v4l2_device_register_subdev_nodes((g_dev).v4l2_dev);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_register_subdev\0".as_ptr()) as *const u8), (1065 as i32), ((b"Failed to register subdev node: %s, rc: %d\0".as_ptr()) as *const u8), (((&raw mut (*(sd)).name)) as *mut u8), rc);
 };
            break '__lbl_reg_fail;
        }
        if ((((*(sd)).flags) & ((4 as u32)))) != 0 {
            ((*(sd)).entity).name = video_device_node_name((*(sd)).devnode);
            { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_register_subdev\0".as_ptr()) as *const u8), (1071 as i32), ((b"created node :%s\0".as_ptr()) as *const u8), ((*(sd)).entity).name);
 };
}
 };
        }
        { let __lp = ((&raw mut (g_dev).count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
    } // label: reg_fail
    mutex_unlock((((&raw mut (g_dev).dev_lock)) as *mut mutex));
    return rc;
    0 as i32
}

// source line 1082
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_unregister_subdev(mut csd: *mut cam_subdev) -> i32 {
    if (!((g_dev).state)) {
        { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_unregister_subdev\0".as_ptr()) as *const u8), (1085 as i32), ((b"camera root device not ready yet\0".as_ptr()) as *const u8));
 };
        return ((19 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (g_dev).dev_lock)) as *mut mutex));
    v4l2_device_unregister_subdev((((&raw mut (*(csd)).sd)) as *mut v4l2_subdev));
    { let __lp = ((&raw mut (g_dev).count)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    mutex_unlock((((&raw mut (g_dev).dev_lock)) as *mut mutex));
    return (0 as i32);
}

// source line 1098
#[inline(always)]
unsafe extern "C" fn cam_req_mgr_destroy_timer_slab() {
    kmem_cache_destroy(g_cam_req_mgr_timer_cachep);
    g_cam_req_mgr_timer_cachep = (core::ptr::null_mut::<core::ffi::c_void>() as *mut kmem_cache);
}

// source line 1104
unsafe extern "C" fn cam_req_mgr_component_master_bind(mut dev: *mut device) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut ts_start: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts_end: timespec64 = core::mem::zeroed::<timespec64>();
    let mut microsec: i64 = 0 as i64;
    let mut __kforge_lcl_0: kmem_cache_args = core::mem::zeroed::<kmem_cache_args>();
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__1: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_media_setup_fail: {
        '__lbl_video_setup_fail: {
            '__lbl_req_mgr_util_fail: {
                '__lbl_req_mgr_core_fail: {
                    '__lbl_req_mgr_device_deinit: {
                        '__lbl_sysfs_fail: {
                            rc = (0 as i32);
                            microsec = (0 as i64);
                            ktime_get_real_ts64((((&raw mut (ts_start))) as *mut timespec64));
                            { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_req_mgr_component_master_bind\0".as_ptr()) as *const u8), (1112 as i32), ((b"Master bind called\0".as_ptr()) as *const u8));
 };
}
 };
                            rc = cam_v4l2_device_setup(dev);
                            if (rc) != 0 {
                                return rc;
                            }
                            rc = cam_media_device_setup(dev);
                            if (rc) != 0 {
                                break '__lbl_media_setup_fail;
                            }
                            rc = cam_video_device_setup();
                            if (rc) != 0 {
                                break '__lbl_video_setup_fail;
                            }
                            (g_dev).open_cnt = (0 as i32);
                            (g_dev).shutdown_state = ((0 as i32)) != 0;
                            {
                                __mutex_init((((&raw mut (g_dev).cam_lock)) as *mut mutex), ((b"&g_dev.cam_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                            }
                            {
                                spinlock_check((((&raw mut (g_dev).cam_eventq_lock)) as *mut spinlock));
                                (*((((&raw mut (g_dev).cam_eventq_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
                            }
                            {
                                __mutex_init((((&raw mut (g_dev).dev_lock)) as *mut mutex), ((b"&g_dev.dev_lock\0".as_ptr()) as *const u8), (((&raw mut (__key__1))) as *mut lock_class_key));
                            }
                            rc = cam_req_mgr_util_init();
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_component_master_bind\0".as_ptr()) as *const u8), (1133 as i32), ((b"cam req mgr util init is failed\0".as_ptr()) as *const u8));
 };
                                break '__lbl_req_mgr_util_fail;
                            }
                            rc = cam_req_mgr_core_device_init();
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_component_master_bind\0".as_ptr()) as *const u8), (1139 as i32), ((b"core device setup failed\0".as_ptr()) as *const u8));
 };
                                break '__lbl_req_mgr_core_fail;
                            }
                            INIT_LIST_HEAD((((&raw mut (cam_req_mgr_ordered_sd_list))) as *mut list_head));
                            if ((g_cam_req_mgr_timer_cachep) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut kmem_cache))) {
                                g_cam_req_mgr_timer_cachep = __kmem_cache_create_args(((b"cam_req_mgr_timer\0".as_ptr()) as *const u8), (((72u64)) as u32), { __kforge_lcl_0 = { let mut __init: kmem_cache_args = core::mem::zeroed();
__init.align = (((8u64)) as u32);
__init };
(((&raw mut (__kforge_lcl_0))) as *mut kmem_cache_args) }, (0 as u32));
                                if (!(!(g_cam_req_mgr_timer_cachep).is_null())) {
                                    { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_component_master_bind\0".as_ptr()) as *const u8), (1149 as i32), ((b"Failed to create kmem_cache for crm_timer\0".as_ptr()) as *const u8));
 };
                                } else {
                                    { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_req_mgr_component_master_bind\0".as_ptr()) as *const u8), (1151 as i32), ((b"Name : cam_req_mgr_timer\0".as_ptr()) as *const u8));
 };
}
 };
                                }
                            }
                            { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_req_mgr_component_master_bind\0".as_ptr()) as *const u8), (1154 as i32), ((b"All probes done, binding slave components\0".as_ptr()) as *const u8));
 };
}
 };
                            (g_dev).state = ((1 as i32)) != 0;
                            rc = component_bind_all(dev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_component_master_bind\0".as_ptr()) as *const u8), (1160 as i32), ((b"Error in binding all components rc: %d, Camera initialization failed!\0".as_ptr()) as *const u8), rc);
 };
                                break '__lbl_req_mgr_device_deinit;
                            }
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
                            cam_req_mgr_debug_record_bind_time(((microsec) as u64));
                            { cam_print_log((3 as i32), (4 as i32), (3 as i32), ((b"cam_req_mgr_component_master_bind\0".as_ptr()) as *const u8), (1171 as i32), ((b"All components bound successfully, Spectra camera driver initialized, Time taken(usec): %lu\0".as_ptr()) as *const u8), microsec);
 };
                            rc = cam_vmrm_populate_io_resource_info();
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_component_master_bind\0".as_ptr()) as *const u8), (1177 as i32), ((b"Error in populate io resource in rm rc: %d, Camera initialization failed!\0".as_ptr()) as *const u8), rc);
 };
                                break '__lbl_req_mgr_device_deinit;
                            }
                            rc = cam_vmrm_register_gh_callback();
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_component_master_bind\0".as_ptr()) as *const u8), (1185 as i32), ((b"Error in register gh callback in rm rc: %d, Camera initialization failed!\0".as_ptr()) as *const u8), rc);
 };
                                break '__lbl_req_mgr_device_deinit;
                            }
                            rc = sysfs_create_file((((&raw mut (*(dev)).kobj)) as *mut kobject), (((((&raw mut (camera_debug_sysfs_attr).attr)) as *mut attribute)) as *const attribute));
                            if ((rc) < ((0 as i32))) {
                                { cam_print_log((3 as i32), (2 as i32), (1 as i32), ((b"cam_req_mgr_component_master_bind\0".as_ptr()) as *const u8), (1192 as i32), ((b"Failed to create debug attribute, rc=%d\n\0".as_ptr()) as *const u8), rc);
 };
                                break '__lbl_sysfs_fail;
                            }
                            return rc;
                        } // label: sysfs_fail
                        sysfs_remove_file((((&raw mut (*(dev)).kobj)) as *mut kobject), (((((&raw mut (camera_debug_sysfs_attr).attr)) as *mut attribute)) as *const attribute));
                    } // label: req_mgr_device_deinit
                    cam_req_mgr_destroy_timer_slab();
                    cam_req_mgr_core_device_deinit();
                } // label: req_mgr_core_fail
                cam_req_mgr_util_deinit();
            } // label: req_mgr_util_fail
            mutex_destroy((((&raw mut (g_dev).dev_lock)) as *mut mutex));
            mutex_destroy((((&raw mut (g_dev).cam_lock)) as *mut mutex));
            cam_video_device_cleanup();
        } // label: video_setup_fail
        cam_media_device_cleanup();
    } // label: media_setup_fail
    cam_v4l2_device_cleanup();
    (g_dev).state = ((0 as i32)) != 0;
    return rc;
    0 as i32
}

// source line 1217
unsafe extern "C" fn cam_req_mgr_component_master_unbind(mut dev: *mut device) {
    let mut rc: i32 = (0 as i32);
    rc = cam_vmrm_unregister_gh_callback();
    if (rc) != 0 {
        { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_component_master_unbind\0".as_ptr()) as *const u8), (1224 as i32), ((b"Error in unregister gh callback in rm rc: %d\0".as_ptr()) as *const u8), rc);
 };
        return;
    }
    component_unbind_all(dev, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    sysfs_remove_file((((&raw mut (*(dev)).kobj)) as *mut kobject), (((((&raw mut (camera_debug_sysfs_attr).attr)) as *mut attribute)) as *const attribute));
    cam_req_mgr_core_device_deinit();
    cam_req_mgr_util_deinit();
    cam_media_device_cleanup();
    cam_video_device_cleanup();
    cam_v4l2_device_cleanup();
    cam_req_mgr_destroy_timer_slab();
    mutex_destroy((((&raw mut (g_dev).dev_lock)) as *mut mutex));
    cam_req_mgr_debug_bind_latency_cleanup();
    (g_dev).state = ((0 as i32)) != 0;
}

// source line 1249
unsafe extern "C" fn cam_req_mgr_remove(mut pdev: *mut platform_device) {
    component_master_del((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (cam_req_mgr_component_master_ops))) as *const component_master_ops));
}

// source line 1254
unsafe extern "C" fn cam_req_mgr_probe(mut pdev: *mut platform_device) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut match_list: *mut component_match = (core::ptr::null_mut::<core::ffi::c_void>() as *mut component_match);
    let mut dev: *mut device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device);
    let mut np: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    let mut cam_bypass_driver: u32 = 0 as u32;
    let mut of_node: *mut device_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
    '__lbl_end: {
        rc = (0 as i32);
        match_list = (core::ptr::null_mut::<core::ffi::c_void>() as *mut component_match);
        dev = (((&raw mut (*(pdev)).dev)) as *mut device);
        np = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
        cam_bypass_driver = (0 as u32);
        of_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
        cam_mem_trace_init();
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u64)) < ((5 as u64)))) { break '__kf_loop_1; }
                '__kf_loop_2: while !({ let __v: *mut device_node = of_find_compatible_node(np, (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (((&raw const (*(((*((*((((&raw mut (cam_component_i2c_drivers))) as *const *mut i2c_driver)).wrapping_offset((i) as isize)))).driver).of_match_table)).compatible)) as *const u8)); np = __v; __v }).is_null() {
                    if (((((of_device_is_available(((np) as *const device_node))) as i32)) != 0) && ((!(!(of_find_i2c_device_by_node(np)).is_null())))) {
                        { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_req_mgr_probe\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (4 as i32), (3 as i32), ((b"cam_req_mgr_probe\0".as_ptr()) as *const u8), (1275 as i32), ((b"I2C device: %s not available, deferring probe\0".as_ptr()) as *const u8), (*(np)).full_name);
 };
 };
                        rc = ((517 as i32)).wrapping_neg();
                        break '__lbl_end;
                    }
                }
            }
        }
        np = (core::ptr::null_mut::<core::ffi::c_void>() as *mut device_node);
        '__kf_loop_3: while !({ let __v: *mut device_node = of_find_compatible_node(np, (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), ((b"qcom,geni-i3c\0".as_ptr()) as *const u8)); np = __v; __v }).is_null() {
            rc = of_platform_populate(np, (((&raw const (cam_sensor_module_dt_match))) as *const of_device_id), (core::ptr::null_mut::<core::ffi::c_void>() as *const of_dev_auxdata), (core::ptr::null_mut::<core::ffi::c_void>() as *mut device));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_probe\0".as_ptr()) as *const u8), (1288 as i32), ((b"Failed to populate child nodes as platform devices for parent: %s, rc=%d\0".as_ptr()) as *const u8), (*(np)).full_name, rc);
 };
                break '__lbl_end;
            }
        }
        rc = camera_component_match_add_drivers(dev, (((&raw mut (match_list))) as *mut *mut component_match));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_probe\0".as_ptr()) as *const u8), (1297 as i32), ((b"Unable to match components, probe failed rc: %d\0".as_ptr()) as *const u8), rc);
 };
            break '__lbl_end;
        }
        rc = component_master_add_with_match(dev, (((&raw const (cam_req_mgr_component_master_ops))) as *const component_master_ops), match_list);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_probe\0".as_ptr()) as *const u8), (1307 as i32), ((b"Unable to add master, probe failed rc: %d\0".as_ptr()) as *const u8), rc);
 };
            break '__lbl_end;
        }
        of_node = (*(dev)).of_node;
        rc = of_property_read_u32(((of_node) as *const device_node), ((b"cam-bypass-driver\0".as_ptr()) as *const u8), (((&raw mut (cam_bypass_driver))) as *mut u32));
        if (!((rc) != 0)) {
            cam_soc_util_set_bypass_drivers(cam_bypass_driver);
        } else {
            { cam_print_log((3 as i32), (4 as i32), (3 as i32), ((b"cam_req_mgr_probe\0".as_ptr()) as *const u8), (1317 as i32), ((b"bypass driver parameter not found\0".as_ptr()) as *const u8));
 };
            rc = (0 as i32);
        }
    } // label: end
    of_node_put(np);
    return rc;
    0 as i32
}

// source line 1366
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_req_mgr_init() -> i32 {
    return __platform_driver_register((((&raw mut (cam_req_mgr_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"camera\0".as_ptr()) as *const u8));
}

// source line 1372
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_req_mgr_exit() {
    platform_driver_unregister((((&raw mut (cam_req_mgr_driver))) as *mut platform_driver));
}

