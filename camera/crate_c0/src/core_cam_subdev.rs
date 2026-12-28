// ===========================================================================
// LAYER 1: Module Core Logic — cam_subdev
// Source: qcom/opensource/camera-kernel/drivers/cam_core/cam_subdev.c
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
    #[unsafe(no_mangle)]
    pub static cam_subdev_core_ops: v4l2_subdev_core_ops = unsafe { { let mut __init: v4l2_subdev_core_ops = core::mem::zeroed();
__init.ioctl = Some(cam_subdev_ioctl);
__init.subscribe_event = Some(cam_subdev_subscribe_event);
__init.unsubscribe_event = Some(cam_subdev_unsubscribe_event);
__init } };
    pub static cam_subdev_ops: v4l2_subdev_ops = unsafe { { let mut __init: v4l2_subdev_ops = core::mem::zeroed();
__init.core = (((&raw const (cam_subdev_core_ops))) as *const v4l2_subdev_core_ops);
__init } };
}
pub use __globals::cam_subdev_core_ops;
use __globals::cam_subdev_ops;

// source line 21
unsafe extern "C" fn cam_subdev_subscribe_event(mut sd: *mut v4l2_subdev, mut fh: *mut v4l2_fh, mut sub: *mut v4l2_event_subscription) -> i32 {
    return v4l2_event_subscribe(fh, ((sub) as *const v4l2_event_subscription), (((30 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const v4l2_subscribed_event_ops));
}

// source line 37
unsafe extern "C" fn cam_subdev_unsubscribe_event(mut sd: *mut v4l2_subdev, mut fh: *mut v4l2_fh, mut sub: *mut v4l2_event_subscription) -> i32 {
    return v4l2_event_unsubscribe(fh, ((sub) as *const v4l2_event_subscription));
}

// source line 44
unsafe extern "C" fn cam_subdev_ioctl(mut sd: *mut v4l2_subdev, mut cmd: u32, mut arg: *mut core::ffi::c_void) -> i64 {
    let mut rc: i64 = 0 as i64;
    let mut node: *mut cam_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_node);
    let mut fh: *mut v4l2_subdev_fh = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_subdev_fh);
    '__lbl_end: {
        node = ((v4l2_get_subdevdata(((sd) as *const v4l2_subdev))) as *mut cam_node);
        fh = ((arg) as *mut v4l2_subdev_fh);
        if (((!(!(node).is_null()))) || ((((*(node)).state) == ((0 as u32))))) {
            rc = ((((22 as i32)).wrapping_neg()) as i64);
            break '__lbl_end;
        }
        match ((cmd) as i128) {
            3222820544 => '__kf_sw_1: {
                cam_req_mgr_rwsem_read_op((((1 as i32)) as u32));
                rc = ((cam_node_handle_ioctl(node, ((arg) as *mut cam_control))) as i64);
                cam_req_mgr_rwsem_read_op((((2 as i32)) as u32));
                break '__kf_sw_1;
            },
            263 => '__kf_sw_1: {
                if (!(cam_req_mgr_is_shutdown())) {
                    { cam_print_log((3 as i32), (1 as i32), (2 as i32), ((b"cam_subdev_ioctl\0".as_ptr()) as *const u8), (66 as i32), ((b"SD shouldn't come from user space\0".as_ptr()) as *const u8));
 };
                    return (0 as i64);
                }
                if (!(((*(node)).sd_handler).is_some())) {
                    { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_subdev_ioctl\0".as_ptr()) as *const u8), (72 as i32), ((b"No shutdown routine for %s\0".as_ptr()) as *const u8), (((&raw mut (*(node)).name)) as *mut u8));
 };
                    rc = ((((22 as i32)).wrapping_neg()) as i64);
                    break '__lbl_end;
                }
                { if core::hint::unlikely((((((debug_mdl) & ((2 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (1 as i32), (4 as i32), ((b"cam_subdev_ioctl\0".as_ptr()) as *const u8), (77 as i32), ((b"Shutdown for %s from media device\0".as_ptr()) as *const u8), (((&raw mut (*(node)).name)) as *mut u8));
 };
}
 };
                rc = (((((*(node)).sd_handler).unwrap_unchecked())(sd, fh)) as i64);
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_subdev_ioctl\0".as_ptr()) as *const u8), (82 as i32), ((b"shutdown device failed(rc = %d) for %s\0".as_ptr()) as *const u8), rc, (((&raw mut (*(node)).name)) as *mut u8));
 };
                }
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_subdev_ioctl\0".as_ptr()) as *const u8), (86 as i32), ((b"Invalid command %d for %s\0".as_ptr()) as *const u8), cmd, (((&raw mut (*(node)).name)) as *mut u8));
 };
                rc = ((((22 as i32)).wrapping_neg()) as i64);
            },
        }
    } // label: end
    return rc;
    0 as i64
}

// source line 134
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_subdev_remove(mut sd: *mut cam_subdev) -> i32 {
    if (!(!(sd).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    cam_unregister_subdev(sd);
    cam_node_deinit((((*(sd)).token) as *mut cam_node));
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(sd)).token) as *const core::ffi::c_void)); } } else { { kvfree((((*(sd)).token) as *const core::ffi::c_void)); } });
    memset(((sd) as *mut core::ffi::c_void), (0 as i32), (472u64));
    return (0 as i32);
}

// source line 147
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_subdev_probe(mut sd: *mut cam_subdev, mut pdev: *mut platform_device, mut name: *mut u8, mut dev_type: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut node: *mut cam_node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_node);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_err: {
        node = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_node);
        if (((((!(!(sd).is_null()))) || ((!(!(pdev).is_null()))))) || ((!(!(name).is_null())))) {
            return ((22 as i32)).wrapping_neg();
        }
        node = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((320u64), (3264 as u32), ((b"cam_subdev_probe\0".as_ptr()) as *const u8), (156 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((320u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((320u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_node);
        if (!(!(node).is_null())) {
            return ((12 as i32)).wrapping_neg();
        }
        (*(sd)).pdev = pdev;
        (*(sd)).name = name;
        (*(sd)).ops = (((&raw const (cam_subdev_ops))) as *const v4l2_subdev_ops);
        (*(sd)).token = ((node) as *mut core::ffi::c_void);
        (*(sd)).sd_flags = (12 as u32);
        (*(sd)).ent_function = dev_type;
        rc = cam_register_subdev(sd);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (1 as i32), (1 as i32), ((b"cam_subdev_probe\0".as_ptr()) as *const u8), (172 as i32), ((b"cam_register_subdev() failed for dev: %s\0".as_ptr()) as *const u8), (*(sd)).name);
 };
            break '__lbl_err;
        }
        platform_set_drvdata((*(sd)).pdev, ((sd) as *mut core::ffi::c_void));
        return rc;
    } // label: err
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((node) as *const core::ffi::c_void)); } } else { { kvfree(((node) as *const core::ffi::c_void)); } });
    return rc;
    0 as i32
}

