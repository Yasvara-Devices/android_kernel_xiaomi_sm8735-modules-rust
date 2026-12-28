// ===========================================================================
// LAYER 1: Module Core Logic — cam_sync
// Source: qcom/opensource/camera-kernel/drivers/cam_sync/cam_sync.c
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
    pub static mut sync_dev: *mut sync_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_device);
    pub static mut trigger_cb_without_switch: bool = false;
    #[unsafe(no_mangle)]
    pub static mut cam_sync_monitor_mask: u64 = 0 as u64;
    pub static mut cam_sync_v4l2_ops: v4l2_subscribed_event_ops = unsafe { { let mut __init: v4l2_subscribed_event_ops = core::mem::zeroed();
__init.merge = Some(cam_sync_event_queue_notify_error);
__init } };
    pub static g_cam_sync_ioctl_ops: v4l2_ioctl_ops = unsafe { { let mut __init: v4l2_ioctl_ops = core::mem::zeroed();
__init.vidioc_subscribe_event = Some(cam_sync_subscribe_event);
__init.vidioc_unsubscribe_event = Some(cam_sync_unsubscribe_event);
__init.vidioc_default = Some(cam_sync_dev_ioctl);
__init } };
    pub static mut cam_sync_v4l2_fops: v4l2_file_operations = unsafe { { let mut __init: v4l2_file_operations = core::mem::zeroed();
__init.owner = (((&raw mut (__this_module))) as *mut module);
__init.open = Some(cam_sync_open);
__init.release = Some(cam_sync_close);
__init.poll = Some(cam_sync_poll);
__init.unlocked_ioctl = Some(video_ioctl2);
__init } };
    pub static cam_sync_component_ops: component_ops = unsafe { { let mut __init: component_ops = core::mem::zeroed();
__init.bind = Some(cam_sync_component_bind);
__init.unbind = Some(cam_sync_component_unbind);
__init } };
    #[unsafe(no_mangle)]
    #[used(compiler)]
    pub static cam_sync_dt_match: [of_device_id; 2] = unsafe { { let mut __init: [of_device_id; 2] = core::mem::zeroed();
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
__init[0].compatible[10] = 121u8;
__init[0].compatible[11] = 110u8;
__init[0].compatible[12] = 99u8;
__init } };
    #[unsafe(no_mangle)]
    pub static mut cam_sync_driver: platform_driver = unsafe { { let mut __init: platform_driver = core::mem::zeroed();
__init.probe = Some(cam_sync_probe);
__init.remove = Some(cam_sync_remove);
__init.driver.name = ((b"cam_sync\0".as_ptr()) as *const u8);
__init.driver.owner = (((&raw mut (__this_module))) as *mut module);
__init.driver.of_match_table = (((&raw const (cam_sync_dt_match))) as *const of_device_id);
__init.driver.suppress_bind_attrs = ((1 as i32)) != 0;
__init } };
}
pub use __globals::sync_dev;
use __globals::trigger_cb_without_switch;
pub use __globals::cam_sync_monitor_mask;
use __globals::cam_sync_v4l2_ops;
use __globals::g_cam_sync_ioctl_ops;
use __globals::cam_sync_v4l2_fops;
use __globals::cam_sync_component_ops;
use __globals::cam_sync_dt_match;
pub use __globals::cam_sync_driver;

core::arch::global_asm!(".globl __mod_device_table__kmod_camera__of__cam_sync_dt_match\n.set __mod_device_table__kmod_camera__of__cam_sync_dt_match, cam_sync_dt_match\n.type __mod_device_table__kmod_camera__of__cam_sync_dt_match, %object\n.size __mod_device_table__kmod_camera__of__cam_sync_dt_match, 400");

// source line 35
unsafe extern "C" fn cam_sync_print_fence_table() {
    let mut idx: i32 = 0 as i32;
    {
        idx = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
            if !(((idx) < ((2048 as i32)))) { break '__kf_loop_1; }
            spin_lock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((idx) as isize))) as *mut spinlock));
            { cam_print_log((3 as i32), (7 as i32), (3 as i32), ((b"cam_sync_print_fence_table\0".as_ptr()) as *const u8), (48 as i32), ((b"index[%u]: sync_id=%d, name=%s, type=%d, state=%d, ref_cnt=%d\0".as_ptr()) as *const u8), idx, ((*((*(sync_dev)).sync_table).wrapping_offset((idx) as isize))).sync_id, (((&raw mut ((*((*(sync_dev)).sync_table).wrapping_offset((idx) as isize))).name)) as *mut u8), ((*((*(sync_dev)).sync_table).wrapping_offset((idx) as isize))).r#type, ((*((*(sync_dev)).sync_table).wrapping_offset((idx) as isize))).state, atomic_read((((((&raw mut ((*((*(sync_dev)).sync_table).wrapping_offset((idx) as isize))).ref_cnt)) as *mut atomic_t)) as *const atomic_t)));
 };
            spin_unlock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((idx) as isize))) as *mut spinlock));
        }
    }
}

// source line 53
unsafe extern "C" fn cam_sync_create_util(mut sync_obj: *mut i32, mut name: *const u8, mut dma_sync_create_info: *mut cam_dma_fence_create_sync_obj_payload, mut synx_obj_sync_create_info: *mut sync_synx_obj_info) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut idx: i64 = 0 as i64;
    let mut bit: bool = false;
    let mut row: *mut sync_table_row = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_table_row);
    '__lbl_end: {
        row = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_table_row);
        '__kf_loop_1: loop {
            '__kf_dw_1: {
                idx = ((find_first_zero_bit((((((&raw mut (*(sync_dev)).bitmap)) as *mut u64)) as *const u64), (((2048 as i32)) as u64))) as i64);
                if ((idx) >= ((((2048 as i32)) as i64))) {
                    { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_create_util\0".as_ptr()) as *const u8), (68 as i32), ((b"Error: Unable to create sync idx = %d sync name = %s reached max!\0".as_ptr()) as *const u8), idx, name);
 };
                    cam_sync_print_fence_table();
                    return ((12 as i32)).wrapping_neg();
                }
                { if core::hint::unlikely((((((debug_mdl) & ((128 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (7 as i32), (4 as i32), ((b"cam_sync_create_util\0".as_ptr()) as *const u8), (73 as i32), ((b"Index location available at idx: %ld\0".as_ptr()) as *const u8), idx);
 };
}
 };
                bit = test_and_set_bit(idx, (((((&raw mut (*(sync_dev)).bitmap)) as *mut u64)) as *mut u64));
            }
            if !(bit) { break '__kf_loop_1; }
        }
        spin_lock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((idx) as isize))) as *mut spinlock));
        rc = cam_sync_init_row((*(sync_dev)).sync_table, ((idx) as u32), name, (0 as u32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_create_util\0".as_ptr()) as *const u8), (83 as i32), ((b"Error: Unable to init row at idx = %ld\0".as_ptr()) as *const u8), idx);
 };
            clear_bit(idx, (((((&raw mut (*(sync_dev)).bitmap)) as *mut u64)) as *mut u64));
            spin_unlock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((idx) as isize))) as *mut spinlock));
            return ((22 as i32)).wrapping_neg();
        }
        (*(sync_obj)) = ((idx) as i32);
        if !(synx_obj_sync_create_info).is_null() {
            row = ((*(sync_dev)).sync_table).wrapping_offset((idx) as isize);
            ((*(row)).synx_obj_info).synx_obj_row_idx = (*(synx_obj_sync_create_info)).synx_obj_row_idx;
            ((*(row)).synx_obj_info).sync_created_with_synx = (*(synx_obj_sync_create_info)).sync_created_with_synx;
            ((*(row)).synx_obj_info).synx_obj = (*(synx_obj_sync_create_info)).synx_obj;
            set_bit((((3 as i32)) as i64), (((((&raw mut (*(row)).ext_fence_mask)) as *mut u64)) as *mut u64));
            { if core::hint::unlikely((((((debug_mdl) & ((128 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (7 as i32), (4 as i32), ((b"cam_sync_create_util\0".as_ptr()) as *const u8), (103 as i32), ((b"sync_obj: %s[%d] associated with synx_obj: %d\0".as_ptr()) as *const u8), name, (*(sync_obj)), ((*(row)).synx_obj_info).synx_obj);
 };
}
 };
        }
        if !(dma_sync_create_info).is_null() {
            row = ((*(sync_dev)).sync_table).wrapping_offset((idx) as isize);
            ((*(row)).dma_fence_info).dma_fence_fd = (*(dma_sync_create_info)).fd;
            ((*(row)).dma_fence_info).dma_fence_row_idx = (*(dma_sync_create_info)).dma_fence_row_idx;
            ((*(row)).dma_fence_info).sync_created_with_dma = (*(dma_sync_create_info)).sync_created_with_dma;
            set_bit((((2 as i32)) as i64), (((((&raw mut (*(row)).ext_fence_mask)) as *mut u64)) as *mut u64));
            if (*(dma_sync_create_info)).sync_created_with_dma {
                rc = cam_dma_fence_get_put_ref(((1 as i32)) != 0, ((*(row)).dma_fence_info).dma_fence_row_idx, (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_create_util\0".as_ptr()) as *const u8), (124 as i32), ((b"Failed to getref on dma fence idx: %u fd: %d sync_obj: %d rc: %d\0".as_ptr()) as *const u8), ((*(row)).dma_fence_info).dma_fence_row_idx, ((*(row)).dma_fence_info).dma_fence_fd, (*(sync_obj)), rc);
 };
                }
                break '__lbl_end;
            }
            { if core::hint::unlikely((((((debug_mdl) & ((128 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (7 as i32), (4 as i32), ((b"cam_sync_create_util\0".as_ptr()) as *const u8), (129 as i32), ((b"sync_obj: %s[%d] associated with dma fence fd: %d\0".as_ptr()) as *const u8), name, (*(sync_obj)), (*(dma_sync_create_info)).fd);
 };
}
 };
            break '__lbl_end;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((128 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (7 as i32), (4 as i32), ((b"cam_sync_create_util\0".as_ptr()) as *const u8), (133 as i32), ((b"sync_obj: %s[%i]\0".as_ptr()) as *const u8), name, (*(sync_obj)));
 };
}
 };
    } // label: end
    spin_unlock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((idx) as isize))) as *mut spinlock));
    return rc;
    0 as i32
}

// source line 140
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sync_create(mut sync_obj: *mut i32, mut name: *const u8) -> i32 {
    return cam_sync_create_util(sync_obj, name, (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_dma_fence_create_sync_obj_payload), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_synx_obj_info));
}

// source line 145
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sync_register_callback(mut cb_func: Option<unsafe extern "C" fn(i32, i32, *mut core::ffi::c_void)>, mut userdata: *mut core::ffi::c_void, mut sync_obj: i32) -> i32 {
    let mut sync_cb: *mut sync_callback_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_callback_info);
    let mut row: *mut sync_table_row = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_table_row);
    let mut status: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__1: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_monitor_dump: {
        row = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_table_row);
        status = (0 as i32);
        rc = (0 as i32);
        if ((((((sync_obj) >= ((2048 as i32)))) || (((sync_obj) <= ((0 as i32)))))) || ((!((cb_func).is_some())))) {
            return ((22 as i32)).wrapping_neg();
        }
        spin_lock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((sync_obj) as isize))) as *mut spinlock));
        row = ((*(sync_dev)).sync_table).wrapping_offset((sync_obj) as isize);
        if (((*(row)).state) == ((0 as u32))) {
            { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_register_callback\0".as_ptr()) as *const u8), (161 as i32), ((b"Error: accessing an uninitialized sync obj %s[%d]\0".as_ptr()) as *const u8), (((&raw mut (*(row)).name)) as *mut u8), sync_obj);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_monitor_dump;
        }
        sync_cb = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((80u64), (2080 as u32), ((b"cam_sync_register_callback\0".as_ptr()) as *const u8), (166 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((80u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (2336 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((80u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (2336 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut sync_callback_info);
        if (!(!(sync_cb).is_null())) {
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_monitor_dump;
        }
        if (((((((((*(row)).state) == ((((2 as i32)) as u32)))) || ((((*(row)).state) == ((((3 as i32)) as u32)))))) || ((((*(row)).state) == ((((4 as i32)) as u32)))))) && ((!(((*(row)).remaining) != 0)))) {
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) })) != 0 {
                cam_generic_fence_update_monitor_array(sync_obj, (((&raw mut (*(sync_dev)).table_lock)) as *mut mutex), (*(sync_dev)).mon_data, (((2 as i32)) as u32));
            }
            if trigger_cb_without_switch {
                { if core::hint::unlikely((((((debug_mdl) & ((128 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (7 as i32), (4 as i32), ((b"cam_sync_register_callback\0".as_ptr()) as *const u8), (185 as i32), ((b"Invoke callback for sync object:%s[%d]\0".as_ptr()) as *const u8), (((&raw mut (*(row)).name)) as *mut u8), sync_obj);
 };
}
 };
                status = (((*(row)).state) as i32);
                (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((sync_cb) as *const core::ffi::c_void)); } } else { { kvfree(((sync_cb) as *const core::ffi::c_void)); } });
                spin_unlock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((sync_obj) as isize))) as *mut spinlock));
                ((cb_func).unwrap_unchecked())(sync_obj, status, userdata);
            } else {
                (*(sync_cb)).callback_func = cb_func;
                (*(sync_cb)).cb_data = userdata;
                (*(sync_cb)).sync_obj = sync_obj;
                {
                    {
                        __init_work((((&raw mut (*(sync_cb)).cb_dispatch_work)) as *mut work_struct), (0 as i32));
                        (*((((&raw mut (*(sync_cb)).cb_dispatch_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                        INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(sync_cb)).cb_dispatch_work)) as *mut work_struct))).entry)) as *mut list_head));
                        (*((((&raw mut (*(sync_cb)).cb_dispatch_work)) as *mut work_struct))).func = Some(cam_sync_util_cb_dispatch);
                    }
                }
                (*(sync_cb)).status = (((*(row)).state) as i32);
                { if core::hint::unlikely((((((debug_mdl) & ((128 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (7 as i32), (4 as i32), ((b"cam_sync_register_callback\0".as_ptr()) as *const u8), (199 as i32), ((b"Enqueue callback for sync object:%s[%d]\0".as_ptr()) as *const u8), (((&raw mut (*(row)).name)) as *mut u8), (*(sync_cb)).sync_obj);
 };
}
 };
                (*(sync_cb)).workq_scheduled_ts = ktime_get();
                queue_work((*(sync_dev)).work_queue, (((&raw mut (*(sync_cb)).cb_dispatch_work)) as *mut work_struct));
                spin_unlock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((sync_obj) as isize))) as *mut spinlock));
            }
            return (0 as i32);
        }
        (*(sync_cb)).callback_func = cb_func;
        (*(sync_cb)).cb_data = userdata;
        (*(sync_cb)).sync_obj = sync_obj;
        {
            {
                __init_work((((&raw mut (*(sync_cb)).cb_dispatch_work)) as *mut work_struct), (0 as i32));
                (*((((&raw mut (*(sync_cb)).cb_dispatch_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(sync_cb)).cb_dispatch_work)) as *mut work_struct))).entry)) as *mut list_head));
                (*((((&raw mut (*(sync_cb)).cb_dispatch_work)) as *mut work_struct))).func = Some(cam_sync_util_cb_dispatch);
            }
        }
        list_add_tail((((&raw mut (*(sync_cb)).list)) as *mut list_head), (((&raw mut (*(row)).callback_list)) as *mut list_head));
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) })) != 0 {
            cam_generic_fence_update_monitor_array(sync_obj, (((&raw mut (*(sync_dev)).table_lock)) as *mut mutex), (*(sync_dev)).mon_data, (((1 as i32)) as u32));
        }
        spin_unlock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((sync_obj) as isize))) as *mut spinlock));
        return (0 as i32);
    } // label: monitor_dump
    cam_sync_dump_monitor_array(row);
    spin_unlock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((sync_obj) as isize))) as *mut spinlock));
    return rc;
    0 as i32
}

// source line 230
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sync_deregister_callback(mut cb_func: Option<unsafe extern "C" fn(i32, i32, *mut core::ffi::c_void)>, mut userdata: *mut core::ffi::c_void, mut sync_obj: i32) -> i32 {
    let mut row: *mut sync_table_row = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_table_row);
    let mut sync_cb: *mut sync_callback_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_callback_info);
    let mut temp: *mut sync_callback_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_callback_info);
    let mut found: bool = false;
    let mut rc: i32 = 0 as i32;
    '__lbl_monitor_dump: {
        row = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_table_row);
        found = ((0 as i32)) != 0;
        rc = (0 as i32);
        if ((((sync_obj) >= ((2048 as i32)))) || (((sync_obj) <= ((0 as i32))))) {
            return ((22 as i32)).wrapping_neg();
        }
        spin_lock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((sync_obj) as isize))) as *mut spinlock));
        row = ((*(sync_dev)).sync_table).wrapping_offset((sync_obj) as isize);
        if (((*(row)).state) == ((0 as u32))) {
            { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_deregister_callback\0".as_ptr()) as *const u8), (247 as i32), ((b"Error: accessing an uninitialized sync obj = %s[%d]\0".as_ptr()) as *const u8), (((&raw mut (*(row)).name)) as *mut u8), sync_obj);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_monitor_dump;
        }
        { if core::hint::unlikely((((((debug_mdl) & ((128 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (7 as i32), (4 as i32), ((b"cam_sync_deregister_callback\0".as_ptr()) as *const u8), (253 as i32), ((b"deregistered callback for sync object:%s[%d]\0".as_ptr()) as *const u8), (((&raw mut (*(row)).name)) as *mut u8), sync_obj);
 };
}
 };
        {
            { { let __v: *mut sync_callback_info = { {
}
((((((((*((((&raw mut (*(row)).callback_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sync_callback_info) }; sync_cb = __v; __v }; { let __v: *mut sync_callback_info = { {
}
(((((((((*(sync_cb)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sync_callback_info) }; temp = __v; __v } };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut sync_callback_info = temp; sync_cb = __v; __v }; { let __v: *mut sync_callback_info = { {
}
(((((((((*(temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sync_callback_info) }; temp = __v; __v } }; }
                if !((!((list_is_head((((((&raw mut (*(sync_cb)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(row)).callback_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                if ((((((match ((*(sync_cb)).callback_func) { Some(__f) => __f as usize, None => 0usize }) as u64)) == (((match (cb_func) { Some(__f) => __f as usize, None => 0usize }) as u64)))) && ((((*(sync_cb)).cb_data) == (userdata)))) {
                    list_del_init((((&raw mut (*(sync_cb)).list)) as *mut list_head));
                    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((sync_cb) as *const core::ffi::c_void)); } } else { { kvfree(((sync_cb) as *const core::ffi::c_void)); } });
                    found = ((1 as i32)) != 0;
                }
            }
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) })) != 0 {
            if found {
                cam_generic_fence_update_monitor_array(sync_obj, (((&raw mut (*(sync_dev)).table_lock)) as *mut mutex), (*(sync_dev)).mon_data, (((6 as i32)) as u32));
            } else {
                { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_deregister_callback\0".as_ptr()) as *const u8), (271 as i32), ((b"Error: Callback not found sync obj = %s[%d] : sync_id %d, state %d\0".as_ptr()) as *const u8), (((&raw mut (*(row)).name)) as *mut u8), sync_obj, (*(row)).sync_id, (*(row)).state);
 };
                cam_sync_dump_monitor_array(row);
            }
        }
        spin_unlock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((sync_obj) as isize))) as *mut spinlock));
        return (if (((found) as i32)) != 0 { (0 as i32) } else { ((2 as i32)).wrapping_neg() });
    } // label: monitor_dump
    cam_sync_dump_monitor_array(row);
    spin_unlock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((sync_obj) as isize))) as *mut spinlock));
    return rc;
    0 as i32
}

// source line 286
#[inline(always)]
unsafe extern "C" fn cam_sync_signal_dma_fence_util(mut row: *mut sync_table_row, mut status: u32) -> i32 {
    let mut signal_dma_fence: cam_dma_fence_signal = core::mem::zeroed::<cam_dma_fence_signal>();
    (signal_dma_fence).dma_fence_fd = ((*(row)).dma_fence_info).dma_fence_fd;
    match ((status) as i128) {
        2 => '__kf_sw_1: {
            (signal_dma_fence).status = (0 as i32);
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            (signal_dma_fence).status = ((68 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            (signal_dma_fence).status = ((125 as i32)).wrapping_neg();
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_signal_dma_fence_util\0".as_ptr()) as *const u8), (307 as i32), ((b"Signaling undefined status: %d for sync obj: %d\0".as_ptr()) as *const u8), status, (*(row)).sync_id);
 };
            return ((22 as i32)).wrapping_neg();
        },
    }
    return cam_dma_fence_internal_signal(((*(row)).dma_fence_info).dma_fence_row_idx, (((&raw mut (signal_dma_fence))) as *mut cam_dma_fence_signal));
}

// source line 315
unsafe extern "C" fn cam_sync_signal_parent_util(mut status: i32, mut event_cause: u32, mut parents_list: *mut list_head) {
    let mut rc: i32 = 0 as i32;
    let mut parent_row: *mut sync_table_row = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_table_row);
    let mut parent_info: *mut sync_parent_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_parent_info);
    let mut temp_parent_info: *mut sync_parent_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_parent_info);
    {
        { { let __v: *mut sync_parent_info = { {
}
((((((((*(parents_list)).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sync_parent_info) }; parent_info = __v; __v }; { let __v: *mut sync_parent_info = { {
}
(((((((((*(parent_info)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sync_parent_info) }; temp_parent_info = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut sync_parent_info = temp_parent_info; parent_info = __v; __v }; { let __v: *mut sync_parent_info = { {
}
(((((((((*(temp_parent_info)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sync_parent_info) }; temp_parent_info = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(parent_info)).list)) as *mut list_head)) as *const list_head), ((parents_list) as *const list_head))) != 0))) { break '__kf_loop_1; }
            parent_row = ((*(sync_dev)).sync_table).wrapping_offset(((*(parent_info)).sync_id) as isize);
            spin_lock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset(((*(parent_info)).sync_id) as isize))) as *mut spinlock));
            { let __lp = ((&raw mut (*(parent_row)).remaining)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
            rc = cam_sync_util_update_parent_state(parent_row, status);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_signal_parent_util\0".as_ptr()) as *const u8), (337 as i32), ((b"Invalid parent state %d\0".as_ptr()) as *const u8), (*(parent_row)).state);
 };
                spin_unlock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset(((*(parent_info)).sync_id) as isize))) as *mut spinlock));
                (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((parent_info) as *const core::ffi::c_void)); } } else { { kvfree(((parent_info) as *const core::ffi::c_void)); } });
                continue '__kf_loop_1;
            }
            if (!(((*(parent_row)).remaining) != 0)) {
                cam_sync_util_dispatch_signaled_cb((*(parent_info)).sync_id, (*(parent_row)).state, event_cause);
            }
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) })) != 0 {
                cam_generic_fence_update_monitor_array((*(parent_info)).sync_id, (((&raw mut (*(sync_dev)).table_lock)) as *mut mutex), (*(sync_dev)).mon_data, (((4 as i32)) as u32));
            }
            spin_unlock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset(((*(parent_info)).sync_id) as isize))) as *mut spinlock));
            list_del_init((((&raw mut (*(parent_info)).list)) as *mut list_head));
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((parent_info) as *const core::ffi::c_void)); } } else { { kvfree(((parent_info) as *const core::ffi::c_void)); } });
        }
    }
}

// source line 361
unsafe extern "C" fn cam_sync_signal_validate_util(mut sync_obj: i32, mut status: i32) -> i32 {
    let mut row: *mut sync_table_row = ((*(sync_dev)).sync_table).wrapping_offset((sync_obj) as isize);
    if (((*(row)).state) == ((0 as u32))) {
        { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_signal_validate_util\0".as_ptr()) as *const u8), (369 as i32), ((b"Error: accessing an uninitialized sync obj = %s[%d]\0".as_ptr()) as *const u8), (((&raw mut (*(row)).name)) as *mut u8), sync_obj);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(row)).r#type) == ((((1 as i32)) as u32))) {
        { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_signal_validate_util\0".as_ptr()) as *const u8), (376 as i32), ((b"Error: Signaling a GROUP sync object = %s[%d]\0".as_ptr()) as *const u8), (((&raw mut (*(row)).name)) as *mut u8), sync_obj);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(row)).state) != ((((1 as i32)) as u32))) {
        { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_signal_validate_util\0".as_ptr()) as *const u8), (383 as i32), ((b"Error: Sync object already signaled sync_obj = %s[%d]\0".as_ptr()) as *const u8), (((&raw mut (*(row)).name)) as *mut u8), sync_obj);
 };
        return ((114 as i32)).wrapping_neg();
    }
    if ((((((status) != ((2 as i32)))) && (((status) != ((3 as i32)))))) && (((status) != ((4 as i32))))) {
        { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_signal_validate_util\0".as_ptr()) as *const u8), (391 as i32), ((b"Error: signaling with undefined status = %d\0".as_ptr()) as *const u8), status);
 };
        return ((22 as i32)).wrapping_neg();
    }
    return (0 as i32);
}

// source line 398
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sync_signal(mut sync_obj: i32, mut status: u32, mut event_cause: u32) -> i32 {
    let mut row: *mut sync_table_row = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_table_row);
    let mut parents_list: list_head = core::mem::zeroed::<list_head>();
    let mut rc: i32 = 0 as i32;
    let mut synx_row_idx: u32 = 0 as u32;
    let mut signal_synx_obj: cam_synx_obj_signal = core::mem::zeroed::<cam_synx_obj_signal>();
    '__lbl_monitor_dump: {
        row = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_table_row);
        rc = (0 as i32);
        if ((((sync_obj) >= ((2048 as i32)))) || (((sync_obj) <= ((0 as i32))))) {
            { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_signal\0".as_ptr()) as *const u8), (410 as i32), ((b"Error: Out of range sync obj (0 <= %d < %d)\0".as_ptr()) as *const u8), sync_obj, (2048 as i32));
 };
            return ((22 as i32)).wrapping_neg();
        }
        spin_lock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((sync_obj) as isize))) as *mut spinlock));
        row = ((*(sync_dev)).sync_table).wrapping_offset((sync_obj) as isize);
        rc = cam_sync_signal_validate_util(sync_obj, ((status) as i32));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_signal\0".as_ptr()) as *const u8), (421 as i32), ((b"Error: Failed to validate signal info for sync_obj = %s[%d] with status = %d rc = %d\0".as_ptr()) as *const u8), (((&raw mut (*(row)).name)) as *mut u8), sync_obj, status, rc);
 };
            break '__lbl_monitor_dump;
        }
        if (!(atomic_dec_and_test((((&raw mut (*(row)).ref_cnt)) as *mut atomic_t)))) {
            spin_unlock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((sync_obj) as isize))) as *mut spinlock));
            return (0 as i32);
        }
        (*(row)).state = status;
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(row)).ext_fence_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(row)).ext_fence_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(row)).ext_fence_mask)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            rc = cam_sync_signal_dma_fence_util(row, status);
            if (rc) != 0 {
                { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_signal\0".as_ptr()) as *const u8), (440 as i32), ((b"Error: Failed to signal associated dma fencefd = %d for sync_obj = %s[%d]\0".as_ptr()) as *const u8), ((*(row)).dma_fence_info).dma_fence_fd, (((&raw mut (*(row)).name)) as *mut u8), sync_obj);
 };
                cam_sync_dump_monitor_array(row);
            }
        }
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(row)).ext_fence_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (*(row)).ext_fence_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (*(row)).ext_fence_mask)) as *mut u64)) as *const u64))) as i32) })) != 0 {
            (signal_synx_obj).status = status;
            (signal_synx_obj).synx_obj = ((*(row)).synx_obj_info).synx_obj;
            synx_row_idx = ((((*(row)).synx_obj_info).synx_obj_row_idx) as u32);
            spin_unlock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((sync_obj) as isize))) as *mut spinlock));
            rc = cam_synx_obj_internal_signal(((synx_row_idx) as i32), (((&raw mut (signal_synx_obj))) as *mut cam_synx_obj_signal));
            spin_lock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((sync_obj) as isize))) as *mut spinlock));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_signal\0".as_ptr()) as *const u8), (461 as i32), ((b"Error: Failed to signal associated synx obj = %d for sync_obj = %d\0".as_ptr()) as *const u8), (signal_synx_obj).synx_obj, sync_obj);
 };
                cam_sync_dump_monitor_array(row);
            }
        }
        cam_sync_util_dispatch_signaled_cb(sync_obj, status, event_cause);
        INIT_LIST_HEAD((((&raw mut (parents_list))) as *mut list_head));
        list_splice_init((((&raw mut (*(row)).parents_list)) as *mut list_head), (((&raw mut (parents_list))) as *mut list_head));
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) })) != 0 {
            cam_generic_fence_update_monitor_array(sync_obj, (((&raw mut (*(sync_dev)).table_lock)) as *mut mutex), (*(sync_dev)).mon_data, (((4 as i32)) as u32));
        }
        spin_unlock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((sync_obj) as isize))) as *mut spinlock));
        if (list_empty((((((&raw mut (parents_list))) as *mut list_head)) as *const list_head))) != 0 {
            return (0 as i32);
        }
        cam_sync_signal_parent_util(((status) as i32), event_cause, (((&raw mut (parents_list))) as *mut list_head));
        return (0 as i32);
    } // label: monitor_dump
    cam_sync_dump_monitor_array(row);
    spin_unlock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((sync_obj) as isize))) as *mut spinlock));
    return rc;
    0 as i32
}

// source line 492
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sync_merge(mut sync_obj: *mut i32, mut num_objs: u32, mut merged_obj: *mut i32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut idx: i64 = (0 as i64);
    let mut bit: bool = false;
    if (((!(!(sync_obj).is_null()))) || ((!(!(merged_obj).is_null())))) {
        { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_merge\0".as_ptr()) as *const u8), (499 as i32), ((b"Invalid pointer(s)\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((num_objs) <= ((((1 as i32)) as u32))) {
        { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_merge\0".as_ptr()) as *const u8), (504 as i32), ((b"Single object merge is not allowed\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if ((cam_common_util_remove_duplicate_arr(sync_obj, num_objs)) != (num_objs)) {
        { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_merge\0".as_ptr()) as *const u8), (510 as i32), ((b"The obj list has duplicate fence\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < (num_objs))) { break '__kf_loop_1; }
            rc = cam_sync_check_valid((*(sync_obj).wrapping_offset((i) as isize)));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_merge\0".as_ptr()) as *const u8), (518 as i32), ((b"Sync_obj[%d] %d valid check fail\0".as_ptr()) as *const u8), i, (*(sync_obj).wrapping_offset((i) as isize)));
 };
                return rc;
            }
        }
    }
    '__kf_loop_2: loop {
        '__kf_dw_2: {
            idx = ((find_first_zero_bit((((((&raw mut (*(sync_dev)).bitmap)) as *mut u64)) as *const u64), (((2048 as i32)) as u64))) as i64);
            if ((idx) >= ((((2048 as i32)) as i64))) {
                return ((12 as i32)).wrapping_neg();
            }
            bit = test_and_set_bit(idx, (((((&raw mut (*(sync_dev)).bitmap)) as *mut u64)) as *mut u64));
        }
        if !(bit) { break '__kf_loop_2; }
    }
    spin_lock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((idx) as isize))) as *mut spinlock));
    rc = cam_sync_init_group_object((*(sync_dev)).sync_table, ((idx) as u32), ((sync_obj) as *mut u32), num_objs);
    if ((rc) < ((0 as i32))) {
        { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_merge\0".as_ptr()) as *const u8), (534 as i32), ((b"Error: Unable to init row at idx = %ld\0".as_ptr()) as *const u8), idx);
 };
        clear_bit(idx, (((((&raw mut (*(sync_dev)).bitmap)) as *mut u64)) as *mut u64));
        return ((22 as i32)).wrapping_neg();
    }
    { if core::hint::unlikely((((((debug_mdl) & ((128 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (7 as i32), (4 as i32), ((b"cam_sync_merge\0".as_ptr()) as *const u8), (538 as i32), ((b"Init row at idx:%ld to merge objects\0".as_ptr()) as *const u8), idx);
 };
}
 };
    (*(merged_obj)) = ((idx) as i32);
    spin_unlock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((idx) as isize))) as *mut spinlock));
    return (0 as i32);
}

// source line 545
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sync_get_obj_ref(mut sync_obj: i32) -> i32 {
    let mut row: *mut sync_table_row = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_table_row);
    let mut rc: i32 = 0 as i32;
    '__lbl_monitor_dump: {
        row = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_table_row);
        if ((((sync_obj) >= ((2048 as i32)))) || (((sync_obj) <= ((0 as i32))))) {
            return ((22 as i32)).wrapping_neg();
        }
        spin_lock((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((sync_obj) as isize))) as *mut spinlock));
        row = ((*(sync_dev)).sync_table).wrapping_offset((sync_obj) as isize);
        if (((*(row)).state) != ((((1 as i32)) as u32))) {
            { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_get_obj_ref\0".as_ptr()) as *const u8), (559 as i32), ((b"Error: accessing an uninitialized sync obj = %s[%d]\0".as_ptr()) as *const u8), (((&raw mut (*(row)).name)) as *mut u8), sync_obj);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_monitor_dump;
        }
        atomic_inc((((&raw mut (*(row)).ref_cnt)) as *mut atomic_t));
        spin_unlock((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((sync_obj) as isize))) as *mut spinlock));
        { if core::hint::unlikely((((((debug_mdl) & ((128 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (7 as i32), (4 as i32), ((b"cam_sync_get_obj_ref\0".as_ptr()) as *const u8), (566 as i32), ((b"get ref for obj %d\0".as_ptr()) as *const u8), sync_obj);
 };
}
 };
        return (0 as i32);
    } // label: monitor_dump
    cam_sync_dump_monitor_array(row);
    spin_unlock((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((sync_obj) as isize))) as *mut spinlock));
    return rc;
    0 as i32
}

// source line 576
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sync_put_obj_ref(mut sync_obj: i32) -> i32 {
    let mut row: *mut sync_table_row = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_table_row);
    if ((((sync_obj) >= ((2048 as i32)))) || (((sync_obj) <= ((0 as i32))))) {
        return ((22 as i32)).wrapping_neg();
    }
    row = ((*(sync_dev)).sync_table).wrapping_offset((sync_obj) as isize);
    atomic_dec((((&raw mut (*(row)).ref_cnt)) as *mut atomic_t));
    { if core::hint::unlikely((((((debug_mdl) & ((128 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (7 as i32), (4 as i32), ((b"cam_sync_put_obj_ref\0".as_ptr()) as *const u8), (585 as i32), ((b"put ref for obj %d\0".as_ptr()) as *const u8), sync_obj);
 };
}
 };
    return (0 as i32);
}

// source line 590
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sync_destroy(mut sync_obj: i32) -> i32 {
    return cam_sync_deinit_object((*(sync_dev)).sync_table, ((sync_obj) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sync_check_for_dma_release), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sync_check_for_synx_release));
}

// source line 595
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sync_check_valid(mut sync_obj: i32) -> i32 {
    let mut row: *mut sync_table_row = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_table_row);
    let mut rc: i32 = 0 as i32;
    '__lbl_monitor_dump: {
        row = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_table_row);
        if ((((sync_obj) >= ((2048 as i32)))) || (((sync_obj) <= ((0 as i32))))) {
            return ((22 as i32)).wrapping_neg();
        }
        spin_lock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((sync_obj) as isize))) as *mut spinlock));
        row = ((*(sync_dev)).sync_table).wrapping_offset((sync_obj) as isize);
        if (!((((generic_test_bit(((sync_obj) as u64), (((((&raw mut (*(sync_dev)).bitmap)) as *mut u64)) as *const u64))) as i32)) != 0)) {
            { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_check_valid\0".as_ptr()) as *const u8), (608 as i32), ((b"Error: Released sync obj received %s[%d]\0".as_ptr()) as *const u8), (((&raw mut (*(row)).name)) as *mut u8), sync_obj);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_monitor_dump;
        }
        if (((*(row)).state) == ((0 as u32))) {
            { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_check_valid\0".as_ptr()) as *const u8), (616 as i32), ((b"Error: accessing an uninitialized sync obj = %s[%d]\0".as_ptr()) as *const u8), (((&raw mut (*(row)).name)) as *mut u8), sync_obj);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_monitor_dump;
        }
        spin_unlock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((sync_obj) as isize))) as *mut spinlock));
        return (0 as i32);
    } // label: monitor_dump
    cam_sync_dump_monitor_array(row);
    spin_unlock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((sync_obj) as isize))) as *mut spinlock));
    return rc;
    0 as i32
}

// source line 629
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sync_wait(mut sync_obj: i32, mut timeout_ms: u64) -> i32 {
    let mut timeleft: u64 = 0 as u64;
    let mut rc: i32 = 0 as i32;
    let mut row: *mut sync_table_row = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_table_row);
    '__lbl_monitor_dump: {
        row = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_table_row);
        if ((((sync_obj) >= ((2048 as i32)))) || (((sync_obj) <= ((0 as i32))))) {
            return ((22 as i32)).wrapping_neg();
        }
        row = ((*(sync_dev)).sync_table).wrapping_offset((sync_obj) as isize);
        if (((*(row)).state) == ((0 as u32))) {
            { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_wait\0".as_ptr()) as *const u8), (643 as i32), ((b"Error: accessing an uninitialized sync obj = %s[%d]\0".as_ptr()) as *const u8), (((&raw mut (*(row)).name)) as *mut u8), sync_obj);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_monitor_dump;
        }
        timeleft = cam_common_wait_for_completion_timeout((((&raw mut (*(row)).signaled)) as *mut completion), msecs_to_jiffies(((timeout_ms) as u32)));
        if (!((timeleft) != 0)) {
            { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_wait\0".as_ptr()) as *const u8), (653 as i32), ((b"Error: timed out for sync obj = %s[%d]\0".as_ptr()) as *const u8), (((&raw mut (*(row)).name)) as *mut u8), sync_obj);
 };
            rc = ((110 as i32)).wrapping_neg();
            break '__lbl_monitor_dump;
        } else {
            match (((*(row)).state) as i128) {
                0 | 1 | 3 | 4 => '__kf_sw_1: {
                    { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_wait\0".as_ptr()) as *const u8), (664 as i32), ((b"Error: Wait on invalid state = %d, obj = %d, name = %s\0".as_ptr()) as *const u8), (*(row)).state, sync_obj, (((&raw mut (*(row)).name)) as *mut u8));
 };
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_monitor_dump;
                },
                2 => '__kf_sw_1: {
                    rc = (0 as i32);
                    break '__kf_sw_1;
                },
                _ => '__kf_sw_1: {
                    rc = ((22 as i32)).wrapping_neg();
                    break '__lbl_monitor_dump;
                },
            }
        }
        return rc;
    } // label: monitor_dump
    cam_sync_dump_monitor_array(row);
    return rc;
    0 as i32
}

// source line 683
unsafe extern "C" fn cam_sync_handle_create(mut k_ioctl: *mut cam_private_ioctl_arg) -> i32 {
    let mut sync_create: cam_sync_info = core::mem::zeroed::<cam_sync_info>();
    let mut result: i32 = 0 as i32;
    if (((((*(k_ioctl)).size) as u64)) != ((68u64))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((*(k_ioctl)).ioctl_ptr) != 0)) {
        return ((22 as i32)).wrapping_neg();
    }
    if (copy_from_user((((((&raw mut (sync_create))) as *mut cam_sync_info)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(k_ioctl)).ioctl_ptr) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (((*(k_ioctl)).size) as u64))) != 0 {
        return ((14 as i32)).wrapping_neg();
    }
    (*((((&raw mut (sync_create).name)) as *mut u8)).wrapping_offset(((63 as i32)) as isize)) = (0 as u8);
    result = cam_sync_create((((&raw mut (sync_create).sync_obj)) as *mut i32), (((((&raw mut (sync_create).name)) as *mut u8)) as *const u8));
    if (!((result) != 0)) {
        if (copy_to_user({ (1 as i32);
(((*(k_ioctl)).ioctl_ptr) as *mut core::ffi::c_void) }, (((((&raw mut (sync_create))) as *mut cam_sync_info)) as *const core::ffi::c_void), (((*(k_ioctl)).size) as u64))) != 0 {
            return ((14 as i32)).wrapping_neg();
        }
    }
    return result;
}

// source line 712
unsafe extern "C" fn cam_sync_handle_signal(mut k_ioctl: *mut cam_private_ioctl_arg) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut sync_signal: cam_sync_signal = core::mem::zeroed::<cam_sync_signal>();
    if (((((*(k_ioctl)).size) as u64)) != ((8u64))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((*(k_ioctl)).ioctl_ptr) != 0)) {
        return ((22 as i32)).wrapping_neg();
    }
    if (copy_from_user((((((&raw mut (sync_signal))) as *mut cam_sync_signal)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(k_ioctl)).ioctl_ptr) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (((*(k_ioctl)).size) as u64))) != 0 {
        return ((14 as i32)).wrapping_neg();
    }
    rc = cam_sync_get_obj_ref((sync_signal).sync_obj);
    if (rc) != 0 {
        { if core::hint::unlikely((((((debug_mdl) & ((128 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (7 as i32), (4 as i32), ((b"cam_sync_handle_signal\0".as_ptr()) as *const u8), (732 as i32), ((b"Error: cannot signal an uninitialized sync obj = %d\0".as_ptr()) as *const u8), (sync_signal).sync_obj);
 };
}
 };
        return rc;
    }
    return cam_sync_signal((sync_signal).sync_obj, (sync_signal).sync_state, (((6 as i32)) as u32));
}

// source line 741
unsafe extern "C" fn cam_sync_handle_merge(mut k_ioctl: *mut cam_private_ioctl_arg) -> i32 {
    let mut sync_merge: cam_sync_merge = core::mem::zeroed::<cam_sync_merge>();
    let mut sync_objs: *mut u32 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u32);
    let mut num_objs: u32 = 0 as u32;
    let mut size: u32 = 0 as u32;
    let mut result: i32 = 0 as i32;
    if (((((*(k_ioctl)).size) as u64)) != ((16u64))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((*(k_ioctl)).ioctl_ptr) != 0)) {
        return ((22 as i32)).wrapping_neg();
    }
    if (copy_from_user((((((&raw mut (sync_merge))) as *mut cam_sync_merge)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(k_ioctl)).ioctl_ptr) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (((*(k_ioctl)).size) as u64))) != 0 {
        return ((14 as i32)).wrapping_neg();
    }
    if (((sync_merge).num_objs) >= ((((2048 as i32)) as u32))) {
        return ((22 as i32)).wrapping_neg();
    }
    size = (((((4u64)).wrapping_mul((((sync_merge).num_objs) as u64)))) as u32);
    sync_objs = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc(((size) as u64), (2080 as u32), ((b"cam_sync_handle_merge\0".as_ptr()) as *const u8), (763 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof(((size) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (2336 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof(((size) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (2336 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut u32);
    if (!(!(sync_objs).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    if (copy_from_user(((sync_objs) as *mut core::ffi::c_void), (({ (1 as i32);
(((sync_merge).sync_objs) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (((4u64)).wrapping_mul((((sync_merge).num_objs) as u64))))) != 0 {
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((sync_objs) as *const core::ffi::c_void)); } } else { { kvfree(((sync_objs) as *const core::ffi::c_void)); } });
        return ((14 as i32)).wrapping_neg();
    }
    num_objs = (sync_merge).num_objs;
    result = cam_sync_merge(((sync_objs) as *mut i32), num_objs, (((&raw mut (sync_merge).merged)) as *mut i32));
    if (!((result) != 0)) {
        if (copy_to_user({ (1 as i32);
(((*(k_ioctl)).ioctl_ptr) as *mut core::ffi::c_void) }, (((((&raw mut (sync_merge))) as *mut cam_sync_merge)) as *const core::ffi::c_void), (((*(k_ioctl)).size) as u64))) != 0 {
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((sync_objs) as *const core::ffi::c_void)); } } else { { kvfree(((sync_objs) as *const core::ffi::c_void)); } });
            return ((14 as i32)).wrapping_neg();
        }
    }
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((sync_objs) as *const core::ffi::c_void)); } } else { { kvfree(((sync_objs) as *const core::ffi::c_void)); } });
    return result;
}

// source line 793
unsafe extern "C" fn cam_sync_handle_wait(mut k_ioctl: *mut cam_private_ioctl_arg) -> i32 {
    let mut sync_wait: cam_sync_wait = core::mem::zeroed::<cam_sync_wait>();
    if (((((*(k_ioctl)).size) as u64)) != ((16u64))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((*(k_ioctl)).ioctl_ptr) != 0)) {
        return ((22 as i32)).wrapping_neg();
    }
    if (copy_from_user((((((&raw mut (sync_wait))) as *mut cam_sync_wait)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(k_ioctl)).ioctl_ptr) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (((*(k_ioctl)).size) as u64))) != 0 {
        return ((14 as i32)).wrapping_neg();
    }
    (*(k_ioctl)).result = ((cam_sync_wait((sync_wait).sync_obj, (sync_wait).timeout_ms)) as u32);
    return (0 as i32);
}

// source line 813
unsafe extern "C" fn cam_sync_handle_destroy(mut k_ioctl: *mut cam_private_ioctl_arg) -> i32 {
    let mut sync_create: cam_sync_info = core::mem::zeroed::<cam_sync_info>();
    if (((((*(k_ioctl)).size) as u64)) != ((68u64))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((*(k_ioctl)).ioctl_ptr) != 0)) {
        return ((22 as i32)).wrapping_neg();
    }
    if (copy_from_user((((((&raw mut (sync_create))) as *mut cam_sync_info)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(k_ioctl)).ioctl_ptr) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (((*(k_ioctl)).size) as u64))) != 0 {
        return ((14 as i32)).wrapping_neg();
    }
    return cam_sync_destroy((sync_create).sync_obj);
}

// source line 830
unsafe extern "C" fn cam_sync_handle_register_user_payload(mut k_ioctl: *mut cam_private_ioctl_arg) -> i32 {
    let mut userpayload_info: cam_sync_userpayload_info = core::mem::zeroed::<cam_sync_userpayload_info>();
    let mut user_payload_kernel: *mut sync_user_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_user_payload);
    let mut user_payload_iter: *mut sync_user_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_user_payload);
    let mut temp_upayload_kernel: *mut sync_user_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_user_payload);
    let mut sync_obj: u32 = 0 as u32;
    let mut row: *mut sync_table_row = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_table_row);
    if (((((*(k_ioctl)).size) as u64)) != ((24u64))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((*(k_ioctl)).ioctl_ptr) != 0)) {
        return ((22 as i32)).wrapping_neg();
    }
    if (copy_from_user((((((&raw mut (userpayload_info))) as *mut cam_sync_userpayload_info)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(k_ioctl)).ioctl_ptr) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (((*(k_ioctl)).size) as u64))) != 0 {
        return ((14 as i32)).wrapping_neg();
    }
    sync_obj = (((userpayload_info).sync_obj) as u32);
    if ((((sync_obj) >= ((((2048 as i32)) as u32)))) || (((sync_obj) <= ((0 as u32))))) {
        return ((22 as i32)).wrapping_neg();
    }
    user_payload_kernel = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((32u64), (3264 as u32), ((b"cam_sync_handle_register_user_payload\0".as_ptr()) as *const u8), (855 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((32u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((32u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut sync_user_payload);
    if (!(!(user_payload_kernel).is_null())) {
        return ((12 as i32)).wrapping_neg();
    }
    memcpy((((((&raw mut (*(user_payload_kernel)).payload_data)) as *mut u64)) as *mut core::ffi::c_void), (((((&raw mut (userpayload_info).payload)) as *mut u64)) as *const core::ffi::c_void), (16 as u64));
    spin_lock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((sync_obj) as isize))) as *mut spinlock));
    row = ((*(sync_dev)).sync_table).wrapping_offset((sync_obj) as isize);
    if (((*(row)).state) == ((0 as u32))) {
        { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_handle_register_user_payload\0".as_ptr()) as *const u8), (869 as i32), ((b"Error: accessing an uninitialized sync obj = %s[%d]\0".as_ptr()) as *const u8), (((&raw mut (*(row)).name)) as *mut u8), sync_obj);
 };
        spin_unlock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((sync_obj) as isize))) as *mut spinlock));
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((user_payload_kernel) as *const core::ffi::c_void)); } } else { { kvfree(((user_payload_kernel) as *const core::ffi::c_void)); } });
        return ((22 as i32)).wrapping_neg();
    }
    if (((((((*(row)).state) == ((((2 as i32)) as u32)))) || ((((*(row)).state) == ((((3 as i32)) as u32)))))) || ((((*(row)).state) == ((((4 as i32)) as u32))))) {
        if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) })) != 0 {
            cam_generic_fence_update_monitor_array(((sync_obj) as i32), (((&raw mut (*(sync_dev)).table_lock)) as *mut mutex), (*(sync_dev)).mon_data, (((2 as i32)) as u32));
        }
        cam_sync_util_send_v4l2_event((0 as u32), sync_obj, (((*(row)).state) as i32), (((((&raw mut (*(user_payload_kernel)).payload_data)) as *mut u64)) as *mut core::ffi::c_void), (((16 as u64)) as i32), (((5 as i32)) as u32));
        spin_unlock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((sync_obj) as isize))) as *mut spinlock));
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((user_payload_kernel) as *const core::ffi::c_void)); } } else { { kvfree(((user_payload_kernel) as *const core::ffi::c_void)); } });
        return (0 as i32);
    }
    {
        { { let __v: *mut sync_user_payload = { {
}
((((((((*((((&raw mut (*(row)).user_payload_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sync_user_payload) }; user_payload_iter = __v; __v }; { let __v: *mut sync_user_payload = { {
}
(((((((((*(user_payload_iter)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sync_user_payload) }; temp_upayload_kernel = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut sync_user_payload = temp_upayload_kernel; user_payload_iter = __v; __v }; { let __v: *mut sync_user_payload = { {
}
(((((((((*(temp_upayload_kernel)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sync_user_payload) }; temp_upayload_kernel = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(user_payload_iter)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(row)).user_payload_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((*((((&raw mut (*(user_payload_iter)).payload_data)) as *mut u64)).wrapping_offset(((0 as i32)) as isize))) == ((*((((&raw mut (*(user_payload_kernel)).payload_data)) as *mut u64)).wrapping_offset(((0 as i32)) as isize))))) && ((((*((((&raw mut (*(user_payload_iter)).payload_data)) as *mut u64)).wrapping_offset(((1 as i32)) as isize))) == ((*((((&raw mut (*(user_payload_kernel)).payload_data)) as *mut u64)).wrapping_offset(((1 as i32)) as isize)))))) {
                if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) })) != 0 {
                    cam_generic_fence_update_monitor_array(((sync_obj) as i32), (((&raw mut (*(sync_dev)).table_lock)) as *mut mutex), (*(sync_dev)).mon_data, (((3 as i32)) as u32));
                }
                spin_unlock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((sync_obj) as isize))) as *mut spinlock));
                (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((user_payload_kernel) as *const core::ffi::c_void)); } } else { { kvfree(((user_payload_kernel) as *const core::ffi::c_void)); } });
                return ((114 as i32)).wrapping_neg();
            }
        }
    }
    list_add_tail((((&raw mut (*(user_payload_kernel)).list)) as *mut list_head), (((&raw mut (*(row)).user_payload_list)) as *mut list_head));
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        cam_generic_fence_update_monitor_array(((sync_obj) as i32), (((&raw mut (*(sync_dev)).table_lock)) as *mut mutex), (*(sync_dev)).mon_data, (((1 as i32)) as u32));
    }
    spin_unlock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((sync_obj) as isize))) as *mut spinlock));
    return (0 as i32);
}

// source line 925
unsafe extern "C" fn cam_sync_handle_deregister_user_payload(mut k_ioctl: *mut cam_private_ioctl_arg) -> i32 {
    let mut userpayload_info: cam_sync_userpayload_info = core::mem::zeroed::<cam_sync_userpayload_info>();
    let mut user_payload_kernel: *mut sync_user_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_user_payload);
    let mut temp: *mut sync_user_payload = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_user_payload);
    let mut sync_obj: u32 = 0 as u32;
    let mut row: *mut sync_table_row = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_table_row);
    if (((((*(k_ioctl)).size) as u64)) != ((24u64))) {
        { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_handle_deregister_user_payload\0".as_ptr()) as *const u8), (934 as i32), ((b"Incorrect ioctl size\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (!(((*(k_ioctl)).ioctl_ptr) != 0)) {
        { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_handle_deregister_user_payload\0".as_ptr()) as *const u8), (939 as i32), ((b"Invalid embedded ioctl ptr\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (copy_from_user((((((&raw mut (userpayload_info))) as *mut cam_sync_userpayload_info)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(k_ioctl)).ioctl_ptr) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (((*(k_ioctl)).size) as u64))) != 0 {
        return ((14 as i32)).wrapping_neg();
    }
    sync_obj = (((userpayload_info).sync_obj) as u32);
    if ((((sync_obj) >= ((((2048 as i32)) as u32)))) || (((sync_obj) <= ((0 as u32))))) {
        return ((22 as i32)).wrapping_neg();
    }
    spin_lock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((sync_obj) as isize))) as *mut spinlock));
    row = ((*(sync_dev)).sync_table).wrapping_offset((sync_obj) as isize);
    if (((*(row)).state) == ((0 as u32))) {
        { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_handle_deregister_user_payload\0".as_ptr()) as *const u8), (958 as i32), ((b"Error: accessing an uninitialized sync obj = %s[%d]\0".as_ptr()) as *const u8), (((&raw mut (*(row)).name)) as *mut u8), sync_obj);
 };
        spin_unlock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((sync_obj) as isize))) as *mut spinlock));
        return ((22 as i32)).wrapping_neg();
    }
    {
        { { let __v: *mut sync_user_payload = { {
}
((((((((*((((&raw mut (*(row)).user_payload_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sync_user_payload) }; user_payload_kernel = __v; __v }; { let __v: *mut sync_user_payload = { {
}
(((((((((*(user_payload_kernel)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sync_user_payload) }; temp = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut sync_user_payload = temp; user_payload_kernel = __v; __v }; { let __v: *mut sync_user_payload = { {
}
(((((((((*(temp)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut sync_user_payload) }; temp = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(user_payload_kernel)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(row)).user_payload_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((((*((((&raw mut (*(user_payload_kernel)).payload_data)) as *mut u64)).wrapping_offset(((0 as i32)) as isize))) == ((*((((&raw mut (userpayload_info).payload)) as *mut u64)).wrapping_offset(((0 as i32)) as isize))))) && ((((*((((&raw mut (*(user_payload_kernel)).payload_data)) as *mut u64)).wrapping_offset(((1 as i32)) as isize))) == ((*((((&raw mut (userpayload_info).payload)) as *mut u64)).wrapping_offset(((1 as i32)) as isize)))))) {
                list_del_init((((&raw mut (*(user_payload_kernel)).list)) as *mut list_head));
                (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((user_payload_kernel) as *const core::ffi::c_void)); } } else { { kvfree(((user_payload_kernel) as *const core::ffi::c_void)); } });
                if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) })) != 0 {
                    cam_generic_fence_update_monitor_array(((sync_obj) as i32), (((&raw mut (*(sync_dev)).table_lock)) as *mut mutex), (*(sync_dev)).mon_data, (((6 as i32)) as u32));
                }
            }
        }
    }
    spin_unlock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((sync_obj) as isize))) as *mut spinlock));
    return (0 as i32);
}

// source line 984
unsafe extern "C" fn cam_sync_dma_fence_cb(mut sync_obj: i32, mut signal_sync_obj: *mut cam_dma_fence_signal_sync_obj) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut status: i32 = 0 as i32;
    let mut row: *mut sync_table_row = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_table_row);
    let mut parents_list: list_head = core::mem::zeroed::<list_head>();
    '__lbl_end: {
        status = (2 as i32);
        if (!(!(signal_sync_obj).is_null())) {
            { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_dma_fence_cb\0".as_ptr()) as *const u8), (993 as i32), ((b"Invalid signal info args\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (!(((((sync_obj) > ((0 as i32)))) && (((sync_obj) < ((2048 as i32))))))) {
            { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_dma_fence_cb\0".as_ptr()) as *const u8), (999 as i32), ((b"Invalid sync obj: %d\0".as_ptr()) as *const u8), sync_obj);
 };
            return ((22 as i32)).wrapping_neg();
        }
        spin_lock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((sync_obj) as isize))) as *mut spinlock));
        row = ((*(sync_dev)).sync_table).wrapping_offset((sync_obj) as isize);
        if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(row)).ext_fence_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (*(row)).ext_fence_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (*(row)).ext_fence_mask)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_dma_fence_cb\0".as_ptr()) as *const u8), (1010 as i32), ((b"sync obj = %d[%s] has no associated dma fence ext_fence_mask = 0x%x\0".as_ptr()) as *const u8), sync_obj, (((&raw mut (*(row)).name)) as *mut u8), (*(row)).ext_fence_mask);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if ((((*(row)).dma_fence_info).dma_fence_fd) != ((*(signal_sync_obj)).fd)) {
            { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_dma_fence_cb\0".as_ptr()) as *const u8), (1019 as i32), ((b"sync obj: %d[%s] is associated with a different fd: %d, signaling for fd: %d\0".as_ptr()) as *const u8), sync_obj, (((&raw mut (*(row)).name)) as *mut u8), ((*(row)).dma_fence_info).dma_fence_fd, (*(signal_sync_obj)).fd);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if (((*(signal_sync_obj)).status) < ((0 as i32))) {
            if (((*(signal_sync_obj)).status) == (((125 as i32)).wrapping_neg())) {
                status = (4 as i32);
            } else {
                status = (3 as i32);
            }
        }
        rc = cam_sync_signal_validate_util(sync_obj, status);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_dma_fence_cb\0".as_ptr()) as *const u8), (1036 as i32), ((b"Error: Failed to validate signal info for sync_obj = %d[%s] with status = %d rc = %d\0".as_ptr()) as *const u8), sync_obj, (((&raw mut (*(row)).name)) as *mut u8), status, rc);
 };
            break '__lbl_end;
        }
        atomic_inc((((&raw mut (*(row)).ref_cnt)) as *mut atomic_t));
        if (!(atomic_dec_and_test((((&raw mut (*(row)).ref_cnt)) as *mut atomic_t)))) {
            break '__lbl_end;
        }
        (*(row)).state = ((status) as u32);
        cam_sync_util_dispatch_signaled_cb(sync_obj, ((status) as u32), (0 as u32));
        INIT_LIST_HEAD((((&raw mut (parents_list))) as *mut list_head));
        list_splice_init((((&raw mut (*(row)).parents_list)) as *mut list_head), (((&raw mut (parents_list))) as *mut list_head));
        spin_unlock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((sync_obj) as isize))) as *mut spinlock));
        if (list_empty((((((&raw mut (parents_list))) as *mut list_head)) as *const list_head))) != 0 {
            return (0 as i32);
        }
        cam_sync_signal_parent_util(status, (0 as u32), (((&raw mut (parents_list))) as *mut list_head));
        return (0 as i32);
    } // label: end
    spin_unlock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((sync_obj) as isize))) as *mut spinlock));
    return rc;
    0 as i32
}

// source line 1066
unsafe extern "C" fn cam_sync_synx_obj_cb(mut sync_obj: i32, mut signal_sync_obj: *mut cam_synx_obj_signal_sync_obj) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut row: *mut sync_table_row = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_table_row);
    let mut parents_list: list_head = core::mem::zeroed::<list_head>();
    '__lbl_end: {
        if (!(!(signal_sync_obj).is_null())) {
            { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_synx_obj_cb\0".as_ptr()) as *const u8), (1074 as i32), ((b"Invalid signal info args\0".as_ptr()) as *const u8));
 };
            return ((22 as i32)).wrapping_neg();
        }
        if (!(((((sync_obj) > ((0 as i32)))) && (((sync_obj) < ((2048 as i32))))))) {
            { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_synx_obj_cb\0".as_ptr()) as *const u8), (1080 as i32), ((b"Invalid sync obj: %d\0".as_ptr()) as *const u8), sync_obj);
 };
            return ((22 as i32)).wrapping_neg();
        }
        spin_lock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((sync_obj) as isize))) as *mut spinlock));
        row = ((*(sync_dev)).sync_table).wrapping_offset((sync_obj) as isize);
        if (!(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(row)).ext_fence_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (*(row)).ext_fence_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (*(row)).ext_fence_mask)) as *mut u64)) as *const u64))) as i32) })) != 0)) {
            { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_synx_obj_cb\0".as_ptr()) as *const u8), (1091 as i32), ((b"sync obj = %d[%s] has no associated synx obj ext_fence_mask = 0x%x\0".as_ptr()) as *const u8), sync_obj, (((&raw mut (*(row)).name)) as *mut u8), (*(row)).ext_fence_mask);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        if ((((*(row)).synx_obj_info).synx_obj) != ((((*(signal_sync_obj)).synx_obj) as u32))) {
            { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_synx_obj_cb\0".as_ptr()) as *const u8), (1101 as i32), ((b"sync obj: %d[%s] is associated with a different synx obj: %d, signaling for synx obj: %d\0".as_ptr()) as *const u8), sync_obj, (((&raw mut (*(row)).name)) as *mut u8), ((*(row)).synx_obj_info).synx_obj, (*(signal_sync_obj)).synx_obj);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        rc = cam_sync_signal_validate_util(sync_obj, (*(signal_sync_obj)).status);
        if (rc) != 0 {
            { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_synx_obj_cb\0".as_ptr()) as *const u8), (1110 as i32), ((b"Error: Failed to validate signal info for sync_obj = %d[%s] with status = %d rc = %d\0".as_ptr()) as *const u8), sync_obj, (((&raw mut (*(row)).name)) as *mut u8), (*(signal_sync_obj)).status, rc);
 };
            break '__lbl_end;
        }
        atomic_inc((((&raw mut (*(row)).ref_cnt)) as *mut atomic_t));
        if (!(atomic_dec_and_test((((&raw mut (*(row)).ref_cnt)) as *mut atomic_t)))) {
            { if core::hint::unlikely((((((debug_mdl) & ((128 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (7 as i32), (4 as i32), ((b"cam_sync_synx_obj_cb\0".as_ptr()) as *const u8), (1118 as i32), ((b"Sync = %d[%s] fence still has references, synx_hdl = %d\0".as_ptr()) as *const u8), sync_obj, (((&raw mut (*(row)).name)) as *mut u8), (*(signal_sync_obj)).synx_obj);
 };
}
 };
            break '__lbl_end;
        }
        (*(row)).state = (((*(signal_sync_obj)).status) as u32);
        cam_sync_util_dispatch_signaled_cb(sync_obj, (((*(signal_sync_obj)).status) as u32), (0 as u32));
        INIT_LIST_HEAD((((&raw mut (parents_list))) as *mut list_head));
        list_splice_init((((&raw mut (*(row)).parents_list)) as *mut list_head), (((&raw mut (parents_list))) as *mut list_head));
        spin_unlock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((sync_obj) as isize))) as *mut spinlock));
        if (list_empty((((((&raw mut (parents_list))) as *mut list_head)) as *const list_head))) != 0 {
            return (0 as i32);
        }
        cam_sync_signal_parent_util((*(signal_sync_obj)).status, (0 as u32), (((&raw mut (parents_list))) as *mut list_head));
        { if core::hint::unlikely((((((debug_mdl) & ((128 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (7 as i32), (4 as i32), ((b"cam_sync_synx_obj_cb\0".as_ptr()) as *const u8), (1136 as i32), ((b"Successfully signaled sync obj = %d with status = %d via synx obj = %d signal callback\0".as_ptr()) as *const u8), sync_obj, (*(signal_sync_obj)).status, (*(signal_sync_obj)).synx_obj);
 };
}
 };
        return (0 as i32);
    } // label: end
    spin_unlock_bh((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((sync_obj) as isize))) as *mut spinlock));
    return rc;
    0 as i32
}

// source line 1146
unsafe extern "C" fn cam_generic_fence_alloc_validate_input_info_util(mut fence_cmd_args: *mut cam_generic_fence_cmd_args, mut fence_input_info: *mut *mut cam_generic_fence_input_info) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut fence_input: *mut cam_generic_fence_input_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_generic_fence_input_info);
    let mut num_fences: u32 = 0 as u32;
    let mut expected_size: u64 = 0 as u64;
    '__lbl_free_mem: {
        rc = (0 as i32);
        fence_input = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_generic_fence_input_info);
        (*(fence_input_info)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_generic_fence_input_info);
        if (((((*(fence_cmd_args)).input_data_size) as u64)) < ((144u64))) {
            { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_generic_fence_alloc_validate_input_info_util\0".as_ptr()) as *const u8), (1161 as i32), ((b"Size is invalid expected: 0x%llx actual: 0x%llx\0".as_ptr()) as *const u8), (144u64), (*(fence_cmd_args)).input_data_size);
 };
            return ((22 as i32)).wrapping_neg();
        }
        fence_input = (((if (((mem_trace_en) as i32)) != 0 { memdup_user_trace((({ (1 as i32);
(((*(fence_cmd_args)).input_handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (((*(fence_cmd_args)).input_data_size) as u64), ((b"cam_generic_fence_alloc_validate_input_info_util\0".as_ptr()) as *const u8), (1166 as i32)) } else { memdup_user((({ (1 as i32);
(((*(fence_cmd_args)).input_handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (((*(fence_cmd_args)).input_data_size) as u64)) })) as *mut cam_generic_fence_input_info);
        if IS_ERR_OR_NULL(((fence_input) as *const core::ffi::c_void)) {
            { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_generic_fence_alloc_validate_input_info_util\0".as_ptr()) as *const u8), (1169 as i32), ((b"memdup failed for hdl: %d size: 0x%x\0".as_ptr()) as *const u8), (*(fence_cmd_args)).input_handle, (*(fence_cmd_args)).input_data_size);
 };
            return ((12 as i32)).wrapping_neg();
        }
        num_fences = (*(fence_input)).num_fences_requested;
        if ((((num_fences) == ((0 as u32)))) || (((num_fences) > ((((10 as i32)) as u32))))) {
            { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_generic_fence_alloc_validate_input_info_util\0".as_ptr()) as *const u8), (1177 as i32), ((b"Invalid number of fences: %u for batching\0".as_ptr()) as *const u8), num_fences);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_free_mem;
        }
        expected_size = (((144u64)).wrapping_add(((((((num_fences).wrapping_sub((((1 as i32)) as u32)))) as u64)).wrapping_mul((112u64)))));
        if ((((expected_size) as u32)) != ((*(fence_cmd_args)).input_data_size)) {
            { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_generic_fence_alloc_validate_input_info_util\0".as_ptr()) as *const u8), (1187 as i32), ((b"Invalid input size expected: 0x%x actual: 0x%x for fences: %u\0".as_ptr()) as *const u8), expected_size, (*(fence_cmd_args)).input_data_size, num_fences);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_free_mem;
        }
        (*(fence_input_info)) = fence_input;
        return rc;
    } // label: free_mem
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((fence_input) as *const core::ffi::c_void)); } } else { { kvfree(((fence_input) as *const core::ffi::c_void)); } });
    return rc;
    0 as i32
}

// source line 1200
unsafe extern "C" fn cam_generic_fence_free_input_info_util(mut fence_input_info: *mut *mut cam_generic_fence_input_info) {
    let mut fence_input: *mut cam_generic_fence_input_info = (*(fence_input_info));
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((fence_input) as *const core::ffi::c_void)); } } else { { kvfree(((fence_input) as *const core::ffi::c_void)); } });
    (*(fence_input_info)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_generic_fence_input_info);
}

// source line 1209
unsafe extern "C" fn cam_generic_fence_handle_dma_create(mut fence_cmd_args: *mut cam_generic_fence_cmd_args) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut dma_fence_row_idx: i32 = 0 as i32;
    let mut fence_input_info: *mut cam_generic_fence_input_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_generic_fence_input_info);
    let mut fence_cfg: *mut cam_generic_fence_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_generic_fence_config);
    '__lbl_out_copy: {
        fence_input_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_generic_fence_input_info);
        fence_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_generic_fence_config);
        rc = cam_generic_fence_alloc_validate_input_info_util(fence_cmd_args, (((&raw mut (fence_input_info))) as *mut *mut cam_generic_fence_input_info));
        if (((rc) != 0) || ((!(!(fence_input_info).is_null())))) {
            { cam_print_log((3 as i32), (34 as i32), (1 as i32), ((b"cam_generic_fence_handle_dma_create\0".as_ptr()) as *const u8), (1220 as i32), ((b"Fence input info validation failed rc: %d fence_input_info: %pK\0".as_ptr()) as *const u8), rc, fence_input_info);
 };
            return ((22 as i32)).wrapping_neg();
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(fence_input_info)).num_fences_requested))) { break '__kf_loop_1; }
                fence_cfg = (((((((&raw mut (*(fence_input_info)).fence_cfg_flex)) as *mut cam_generic_fence_config)).wrapping_offset((i) as isize))) as *mut cam_generic_fence_config);
                { let __lp = ((&raw mut (*(fence_input_info)).num_fences_processed)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                (*(fence_cfg)).reason_code = (0 as i32);
                rc = cam_dma_fence_create_fd((((&raw mut (*(fence_cfg)).dma_fence_fd)) as *mut i32), (((&raw mut (dma_fence_row_idx))) as *mut i32), (((((&raw mut (*(fence_cfg)).name)) as *mut u8)) as *const u8));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (34 as i32), (1 as i32), ((b"cam_generic_fence_handle_dma_create\0".as_ptr()) as *const u8), (1235 as i32), ((b"Failed to create dma fence at index: %d rc: %d num fences [requested: %u processed: %u]\0".as_ptr()) as *const u8), i, rc, (*(fence_input_info)).num_fences_requested, (*(fence_input_info)).num_fences_processed);
 };
                    (*(fence_cfg)).reason_code = rc;
                    break '__lbl_out_copy;
                }
                { if core::hint::unlikely((((((debug_mdl) & ((17179869184 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (34 as i32), (4 as i32), ((b"cam_generic_fence_handle_dma_create\0".as_ptr()) as *const u8), (1244 as i32), ((b"Created dma_fence @ i: %d fence fd: %d[%s] num fences [requested: %u processed: %u] \0".as_ptr()) as *const u8), i, (*(fence_cfg)).dma_fence_fd, (((&raw mut (*(fence_cfg)).name)) as *mut u8), (*(fence_input_info)).num_fences_requested, (*(fence_input_info)).num_fences_processed);
 };
}
 };
            }
        }
    } // label: out_copy
    if (copy_to_user({ (1 as i32);
(((*(fence_cmd_args)).input_handle) as *mut core::ffi::c_void) }, ((fence_input_info) as *const core::ffi::c_void), (((*(fence_cmd_args)).input_data_size) as u64))) != 0 {
        { cam_print_log((3 as i32), (34 as i32), (1 as i32), ((b"cam_generic_fence_handle_dma_create\0".as_ptr()) as *const u8), (1251 as i32), ((b"copy to user failed hdl: %d size: 0x%x\0".as_ptr()) as *const u8), (*(fence_cmd_args)).input_handle, (*(fence_cmd_args)).input_data_size);
 };
        rc = ((14 as i32)).wrapping_neg();
    }
    cam_generic_fence_free_input_info_util((((&raw mut (fence_input_info))) as *mut *mut cam_generic_fence_input_info));
    return rc;
    0 as i32
}

// source line 1259
unsafe extern "C" fn cam_generic_fence_handle_dma_release(mut fence_cmd_args: *mut cam_generic_fence_cmd_args) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut failed: bool = ((0 as i32)) != 0;
    let mut release_params: cam_dma_fence_release_params = core::mem::zeroed::<cam_dma_fence_release_params>();
    let mut fence_input_info: *mut cam_generic_fence_input_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_generic_fence_input_info);
    let mut fence_cfg: *mut cam_generic_fence_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_generic_fence_config);
    rc = cam_generic_fence_alloc_validate_input_info_util(fence_cmd_args, (((&raw mut (fence_input_info))) as *mut *mut cam_generic_fence_input_info));
    if (((rc) != 0) || ((!(!(fence_input_info).is_null())))) {
        { cam_print_log((3 as i32), (34 as i32), (1 as i32), ((b"cam_generic_fence_handle_dma_release\0".as_ptr()) as *const u8), (1272 as i32), ((b"Fence input info validation failed rc: %d fence_input_info: %pK\0".as_ptr()) as *const u8), rc, fence_input_info);
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(fence_input_info)).num_fences_requested))) { break '__kf_loop_1; }
            fence_cfg = (((((((&raw mut (*(fence_input_info)).fence_cfg_flex)) as *mut cam_generic_fence_config)).wrapping_offset((i) as isize))) as *mut cam_generic_fence_config);
            { let __lp = ((&raw mut (*(fence_input_info)).num_fences_processed)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            (*(fence_cfg)).reason_code = (0 as i32);
            (release_params).use_row_idx = ((0 as i32)) != 0;
            ((release_params).u).dma_fence_fd = (*(fence_cfg)).dma_fence_fd;
            rc = cam_dma_fence_release((((&raw mut (release_params))) as *mut cam_dma_fence_release_params));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (34 as i32), (1 as i32), ((b"cam_generic_fence_handle_dma_release\0".as_ptr()) as *const u8), (1289 as i32), ((b"Failed to destroy dma fence at index: %d fd: %d rc: %d num fences [requested: %u processed: %u]\0".as_ptr()) as *const u8), i, (*(fence_cfg)).dma_fence_fd, rc, (*(fence_input_info)).num_fences_requested, (*(fence_input_info)).num_fences_processed);
 };
                (*(fence_cfg)).reason_code = rc;
                failed = ((1 as i32)) != 0;
                continue '__kf_loop_1;
            }
            { if core::hint::unlikely((((((debug_mdl) & ((17179869184 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (34 as i32), (4 as i32), ((b"cam_generic_fence_handle_dma_release\0".as_ptr()) as *const u8), (1300 as i32), ((b"Released dma_fence @ i: %d fd: %d num fences [requested: %u processed: %u]\0".as_ptr()) as *const u8), i, (*(fence_cfg)).dma_fence_fd, (*(fence_input_info)).num_fences_requested, (*(fence_input_info)).num_fences_processed);
 };
}
 };
        }
    }
    if failed {
        rc = ((42 as i32)).wrapping_neg();
    }
    if (copy_to_user({ (1 as i32);
(((*(fence_cmd_args)).input_handle) as *mut core::ffi::c_void) }, ((fence_input_info) as *const core::ffi::c_void), (((*(fence_cmd_args)).input_data_size) as u64))) != 0 {
        { cam_print_log((3 as i32), (34 as i32), (1 as i32), ((b"cam_generic_fence_handle_dma_release\0".as_ptr()) as *const u8), (1309 as i32), ((b"copy to user failed hdl: %d size: 0x%x\0".as_ptr()) as *const u8), (*(fence_cmd_args)).input_handle, (*(fence_cmd_args)).input_data_size);
 };
        rc = ((14 as i32)).wrapping_neg();
    }
    cam_generic_fence_free_input_info_util((((&raw mut (fence_input_info))) as *mut *mut cam_generic_fence_input_info));
    return rc;
}

// source line 1317
unsafe extern "C" fn cam_generic_fence_handle_dma_import(mut fence_cmd_args: *mut cam_generic_fence_cmd_args) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut dma_fence_row_idx: i32 = 0 as i32;
    let mut fence: *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    let mut dma_sync_create: cam_dma_fence_create_sync_obj_payload = core::mem::zeroed::<cam_dma_fence_create_sync_obj_payload>();
    let mut fence_input_info: *mut cam_generic_fence_input_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_generic_fence_input_info);
    let mut fence_cfg: *mut cam_generic_fence_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_generic_fence_config);
    '__lbl_out_copy: {
        fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
        fence_input_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_generic_fence_input_info);
        fence_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_generic_fence_config);
        rc = cam_generic_fence_alloc_validate_input_info_util(fence_cmd_args, (((&raw mut (fence_input_info))) as *mut *mut cam_generic_fence_input_info));
        if (((rc) != 0) || ((!(!(fence_input_info).is_null())))) {
            { cam_print_log((3 as i32), (34 as i32), (1 as i32), ((b"cam_generic_fence_handle_dma_import\0".as_ptr()) as *const u8), (1330 as i32), ((b"Fence input info validation failed rc: %d fence_input_info: %pK\0".as_ptr()) as *const u8), rc, fence_input_info);
 };
            return ((22 as i32)).wrapping_neg();
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(fence_input_info)).num_fences_requested))) { break '__kf_loop_1; }
                fence_cfg = (((((((&raw mut (*(fence_input_info)).fence_cfg_flex)) as *mut cam_generic_fence_config)).wrapping_offset((i) as isize))) as *mut cam_generic_fence_config);
                { let __lp = ((&raw mut (*(fence_input_info)).num_fences_processed)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                (*(fence_cfg)).reason_code = (0 as i32);
                fence = cam_dma_fence_get_fence_from_fd((*(fence_cfg)).dma_fence_fd, (((&raw mut (dma_fence_row_idx))) as *mut i32));
                if IS_ERR_OR_NULL(((fence) as *const core::ffi::c_void)) {
                    { cam_print_log((3 as i32), (34 as i32), (1 as i32), ((b"cam_generic_fence_handle_dma_import\0".as_ptr()) as *const u8), (1344 as i32), ((b"Invalid dma fence for fd: %d\0".as_ptr()) as *const u8), (*(fence_cfg)).dma_fence_fd);
 };
                    (*(fence_cfg)).reason_code = ((22 as i32)).wrapping_neg();
                    break '__lbl_out_copy;
                }
                (dma_sync_create).dma_fence_row_idx = dma_fence_row_idx;
                (dma_sync_create).fd = (*(fence_cfg)).dma_fence_fd;
                (dma_sync_create).sync_created_with_dma = ((1 as i32)) != 0;
                rc = cam_sync_create_util((((&raw mut (*(fence_cfg)).sync_obj)) as *mut i32), (((((&raw mut (*(fence_cfg)).name)) as *mut u8)) as *const u8), (((&raw mut (dma_sync_create))) as *mut cam_dma_fence_create_sync_obj_payload), (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_synx_obj_info));
                if (rc) != 0 {
                    (*(fence_cfg)).reason_code = rc;
                    cam_dma_fence_get_put_ref(((0 as i32)) != 0, dma_fence_row_idx, fence);
                    break '__lbl_out_copy;
                }
                rc = cam_dma_fence_register_cb((((&raw mut (*(fence_cfg)).sync_obj)) as *mut i32), (((&raw mut (dma_fence_row_idx))) as *mut i32), Some(cam_sync_dma_fence_cb));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (34 as i32), (1 as i32), ((b"cam_generic_fence_handle_dma_import\0".as_ptr()) as *const u8), (1370 as i32), ((b"Failed to register cb for dma fence fd: %d sync_obj: %d rc: %d\0".as_ptr()) as *const u8), (*(fence_cfg)).dma_fence_fd, (*(fence_cfg)).sync_obj, rc);
 };
                    cam_sync_deinit_object((*(sync_dev)).sync_table, (((*(fence_cfg)).sync_obj) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sync_check_for_dma_release), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sync_check_for_synx_release));
                    (*(fence_cfg)).reason_code = rc;
                    break '__lbl_out_copy;
                }
                { if core::hint::unlikely((((((debug_mdl) & ((17179869184 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (34 as i32), (4 as i32), ((b"cam_generic_fence_handle_dma_import\0".as_ptr()) as *const u8), (1381 as i32), ((b"dma fence fd = %d imported for sync_obj = %d[%s] num fences [requested: %u processed: %u]\0".as_ptr()) as *const u8), (*(fence_cfg)).dma_fence_fd, (*(fence_cfg)).sync_obj, (((&raw mut (*(fence_cfg)).name)) as *mut u8), (*(fence_input_info)).num_fences_requested, (*(fence_input_info)).num_fences_processed);
 };
}
 };
            }
        }
    } // label: out_copy
    if (copy_to_user({ (1 as i32);
(((*(fence_cmd_args)).input_handle) as *mut core::ffi::c_void) }, ((fence_input_info) as *const core::ffi::c_void), (((*(fence_cmd_args)).input_data_size) as u64))) != 0 {
        rc = ((14 as i32)).wrapping_neg();
        { cam_print_log((3 as i32), (34 as i32), (1 as i32), ((b"cam_generic_fence_handle_dma_import\0".as_ptr()) as *const u8), (1389 as i32), ((b"copy to user failed hdl: %d size: 0x%x\0".as_ptr()) as *const u8), (*(fence_cmd_args)).input_handle, (*(fence_cmd_args)).input_data_size);
 };
    }
    cam_generic_fence_free_input_info_util((((&raw mut (fence_input_info))) as *mut *mut cam_generic_fence_input_info));
    return rc;
    0 as i32
}

// source line 1396
unsafe extern "C" fn cam_generic_fence_handle_dma_signal(mut fence_cmd_args: *mut cam_generic_fence_cmd_args) -> i32 {
    let mut signal_dma_fence: cam_dma_fence_signal = core::mem::zeroed::<cam_dma_fence_signal>();
    if (((((*(fence_cmd_args)).input_data_size) as u64)) != ((32u64))) {
        { cam_print_log((3 as i32), (34 as i32), (1 as i32), ((b"cam_generic_fence_handle_dma_signal\0".as_ptr()) as *const u8), (1404 as i32), ((b"Size is invalid expected: 0x%llx actual: 0x%llx\0".as_ptr()) as *const u8), (32u64), (*(fence_cmd_args)).input_data_size);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (copy_from_user((((((&raw mut (signal_dma_fence))) as *mut cam_dma_fence_signal)) as *mut core::ffi::c_void), (((((*(fence_cmd_args)).input_handle) as *mut core::ffi::c_void)) as *const core::ffi::c_void), (((*(fence_cmd_args)).input_data_size) as u64))) != 0 {
        return ((14 as i32)).wrapping_neg();
    }
    return cam_dma_fence_signal_fd((((&raw mut (signal_dma_fence))) as *mut cam_dma_fence_signal));
}

// source line 1415
unsafe extern "C" fn cam_generic_fence_process_dma_fence_cmd(mut id: u32, mut fence_cmd_args: *mut cam_generic_fence_cmd_args) -> i32 {
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    match ((id) as i128) {
        11 => '__kf_sw_1: {
            rc = cam_generic_fence_handle_dma_create(fence_cmd_args);
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            rc = cam_generic_fence_handle_dma_release(fence_cmd_args);
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            rc = cam_generic_fence_handle_dma_import(fence_cmd_args);
            break '__kf_sw_1;
        },
        14 => '__kf_sw_1: {
            rc = cam_generic_fence_handle_dma_signal(fence_cmd_args);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (34 as i32), (1 as i32), ((b"cam_generic_fence_process_dma_fence_cmd\0".as_ptr()) as *const u8), (1435 as i32), ((b"IOCTL cmd: %u not supported for dma fence\0".as_ptr()) as *const u8), id);
 };
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 1442
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sync_synx_core_recovery(mut core_id: u32) -> i32 {
    let mut rc: i32 = ((95 as i32)).wrapping_neg();
    rc = cam_synx_core_recovery(core_id);
    return rc;
}

// source line 1455
unsafe extern "C" fn cam_generic_fence_validate_signal_input_info_util(mut fence_type: i32, mut fence_cmd_args: *mut cam_generic_fence_cmd_args, mut fence_signal_info: *mut *mut cam_generic_fence_signal_info, mut fence_signal_data: *mut *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut signal_info: *mut cam_generic_fence_signal_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_generic_fence_signal_info);
    let mut signal_data: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut num_fences: u32 = 0 as u32;
    let mut expected_size: u64 = 0 as u64;
    '__lbl_free_mem: {
        rc = (0 as i32);
        signal_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_generic_fence_signal_info);
        (*(fence_signal_info)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_generic_fence_signal_info);
        (*(fence_signal_data)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        if (((((*(fence_cmd_args)).input_data_size) as u64)) != ((56u64))) {
            { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_generic_fence_validate_signal_input_info_util\0".as_ptr()) as *const u8), (1474 as i32), ((b"Size is invalid expected: 0x%llx actual: 0x%llx\0".as_ptr()) as *const u8), (56u64), (*(fence_cmd_args)).input_data_size);
 };
            return ((22 as i32)).wrapping_neg();
        }
        signal_info = (((if (((mem_trace_en) as i32)) != 0 { memdup_user_trace((({ (1 as i32);
(((*(fence_cmd_args)).input_handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (((*(fence_cmd_args)).input_data_size) as u64), ((b"cam_generic_fence_validate_signal_input_info_util\0".as_ptr()) as *const u8), (1479 as i32)) } else { memdup_user((({ (1 as i32);
(((*(fence_cmd_args)).input_handle) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (((*(fence_cmd_args)).input_data_size) as u64)) })) as *mut cam_generic_fence_signal_info);
        if IS_ERR_OR_NULL(((signal_info) as *const core::ffi::c_void)) {
            { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_generic_fence_validate_signal_input_info_util\0".as_ptr()) as *const u8), (1482 as i32), ((b"memdup failed for hdl: %d size: 0x%x\0".as_ptr()) as *const u8), (*(fence_cmd_args)).input_handle, (*(fence_cmd_args)).input_data_size);
 };
            return ((12 as i32)).wrapping_neg();
        }
        num_fences = (*(signal_info)).num_fences_requested;
        if ((((num_fences) == ((0 as u32)))) || (((num_fences) > ((((10 as i32)) as u32))))) {
            { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_generic_fence_validate_signal_input_info_util\0".as_ptr()) as *const u8), (1490 as i32), ((b"Invalid number of fences: %u for batching\0".as_ptr()) as *const u8), num_fences);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_free_mem;
        }
        if (((*(signal_info)).fence_handle_type) != ((((1 as i32)) as u32))) {
            { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_generic_fence_validate_signal_input_info_util\0".as_ptr()) as *const u8), (1497 as i32), ((b"Invalid signal handle type: %d\0".as_ptr()) as *const u8), (*(signal_info)).fence_handle_type);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_free_mem;
        }
        match ((fence_type) as i128) {
            1 => '__kf_sw_1: {
                expected_size = (8u64);
                break '__kf_sw_1;
            },
            3 => '__kf_sw_1: {
                expected_size = (40u64);
                break '__kf_sw_1;
            },
            2 => '__kf_sw_1: {
                expected_size = (32u64);
                break '__kf_sw_1;
            },
            _ => '__kf_sw_1: {
                { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_generic_fence_validate_signal_input_info_util\0".as_ptr()) as *const u8), (1514 as i32), ((b"Unsupported fence type: %u\0".as_ptr()) as *const u8), fence_type);
 };
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_free_mem;
            },
        }
        if (((((*(signal_info)).fence_data_size) as u64)) != (((expected_size).wrapping_mul(((num_fences) as u64))))) {
            { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_generic_fence_validate_signal_input_info_util\0".as_ptr()) as *const u8), (1521 as i32), ((b"Invalid input size expected: 0x%x actual: 0x%x for fences: %u\0".as_ptr()) as *const u8), ((expected_size).wrapping_mul(((num_fences) as u64))), (*(signal_info)).fence_data_size, num_fences);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_free_mem;
        }
        signal_data = (if (((mem_trace_en) as i32)) != 0 { memdup_user_trace((({ (1 as i32);
(((*(signal_info)).fence_info_hdl) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (((*(signal_info)).fence_data_size) as u64), ((b"cam_generic_fence_validate_signal_input_info_util\0".as_ptr()) as *const u8), (1527 as i32)) } else { memdup_user((({ (1 as i32);
(((*(signal_info)).fence_info_hdl) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (((*(signal_info)).fence_data_size) as u64)) });
        if IS_ERR_OR_NULL(((signal_data) as *const core::ffi::c_void)) {
            { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_generic_fence_validate_signal_input_info_util\0".as_ptr()) as *const u8), (1530 as i32), ((b"memdup failed for hdl: %d size: 0x%x\0".as_ptr()) as *const u8), (*(signal_info)).fence_info_hdl, (*(signal_info)).fence_data_size);
 };
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_free_mem;
        }
        (*(fence_signal_info)) = signal_info;
        (*(fence_signal_data)) = signal_data;
        return rc;
    } // label: free_mem
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((signal_info) as *const core::ffi::c_void)); } } else { { kvfree(((signal_info) as *const core::ffi::c_void)); } });
    return rc;
    0 as i32
}

// source line 1544
unsafe extern "C" fn cam_generic_fence_free_signal_input_info_util(mut fence_signal_info: *mut *mut cam_generic_fence_signal_info, mut fence_signal_data: *mut *mut core::ffi::c_void) {
    let mut signal_data: *mut core::ffi::c_void = (*(fence_signal_data));
    let mut fence_input: *mut cam_generic_fence_signal_info = (*(fence_signal_info));
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((signal_data) as *const core::ffi::c_void)); } } else { { kvfree(((signal_data) as *const core::ffi::c_void)); } });
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((fence_input) as *const core::ffi::c_void)); } } else { { kvfree(((fence_input) as *const core::ffi::c_void)); } });
    (*(fence_signal_info)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_generic_fence_signal_info);
    (*(fence_signal_data)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
}

// source line 1558
unsafe extern "C" fn cam_generic_fence_config_parse_params(mut fence_cfg: *mut cam_generic_fence_config, mut requested_param_mask: i32, mut result: *mut i32) -> i32 {
    let mut index: u32 = (0 as u32);
    let mut num_entries: u32 = 0 as u32;
    if (!(!(result).is_null())) {
        { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_generic_fence_config_parse_params\0".as_ptr()) as *const u8), (1565 as i32), ((b"Invalid result hdl : %p\0".as_ptr()) as *const u8), result);
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*(result)) = (0 as i32);
    if (((!(((*(fence_cfg)).num_valid_params) != 0))) || ((!((requested_param_mask) != 0)))) {
        { if core::hint::unlikely((((((debug_mdl) & ((128 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (7 as i32), (4 as i32), ((b"cam_generic_fence_config_parse_params\0".as_ptr()) as *const u8), (1575 as i32), ((b"No params configured num_valid = %d requested_mask = 0x%x\0".as_ptr()) as *const u8), (*(fence_cfg)).num_valid_params, requested_param_mask);
 };
}
 };
        return (0 as i32);
    }
    if (!(((((*(fence_cfg)).valid_param_mask) & (((requested_param_mask) as u32)))) != 0)) {
        { if core::hint::unlikely((((((debug_mdl) & ((128 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (7 as i32), (4 as i32), ((b"cam_generic_fence_config_parse_params\0".as_ptr()) as *const u8), (1582 as i32), ((b"Requested parameter not set in additional param mask expecting: 0x%x actual: 0x%x\0".as_ptr()) as *const u8), requested_param_mask, (*(fence_cfg)).valid_param_mask);
 };
}
 };
        return (0 as i32);
    }
    index = (((({ let __v = (requested_param_mask) as u32; if __v == 0 { 0i32 } else { (__v.trailing_zeros() + 1) as i32 } }).wrapping_sub((1 as i32)))) as u32);
    num_entries = (((4 as u64)) as u32);
    if ((index) >= (num_entries)) {
        { if core::hint::unlikely((((((debug_mdl) & ((128 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (7 as i32), (4 as i32), ((b"cam_generic_fence_config_parse_params\0".as_ptr()) as *const u8), (1591 as i32), ((b"Obtained index %u from mask: 0x%x num_param_entries: %u, index exceeding max\0".as_ptr()) as *const u8), index, requested_param_mask, num_entries);
 };
}
 };
        return (0 as i32);
    }
    (*(result)) = (((*((((&raw mut (*(fence_cfg)).params)) as *mut u32)).wrapping_offset((index) as isize))) as i32);
    return (0 as i32);
}

// source line 1599
unsafe extern "C" fn cam_generic_fence_handle_synx_create(mut fence_cmd_args: *mut cam_generic_fence_cmd_args) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut row_idx: i32 = 0 as i32;
    let mut fence_flag: i32 = 0 as i32;
    let mut fence_input_info: *mut cam_generic_fence_input_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_generic_fence_input_info);
    let mut fence_cfg: *mut cam_generic_fence_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_generic_fence_config);
    '__lbl_out_copy: {
        fence_input_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_generic_fence_input_info);
        fence_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_generic_fence_config);
        rc = cam_generic_fence_alloc_validate_input_info_util(fence_cmd_args, (((&raw mut (fence_input_info))) as *mut *mut cam_generic_fence_input_info));
        if (((rc) != 0) || ((!(!(fence_input_info).is_null())))) {
            { cam_print_log((3 as i32), (36 as i32), (1 as i32), ((b"cam_generic_fence_handle_synx_create\0".as_ptr()) as *const u8), (1611 as i32), ((b"Fence input info validation failed rc: %d fence_input_info: %pK\0".as_ptr()) as *const u8), rc, fence_input_info);
 };
            return ((22 as i32)).wrapping_neg();
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(fence_input_info)).num_fences_requested))) { break '__kf_loop_1; }
                fence_cfg = (((((((&raw mut (*(fence_input_info)).fence_cfg_flex)) as *mut cam_generic_fence_config)).wrapping_offset((i) as isize))) as *mut cam_generic_fence_config);
                { let __lp = ((&raw mut (*(fence_input_info)).num_fences_processed)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                (*(fence_cfg)).reason_code = (0 as i32);
                fence_flag = (0 as i32);
                cam_generic_fence_config_parse_params(fence_cfg, (((1 as u64)) as i32), (((&raw mut (fence_flag))) as *mut i32));
                rc = cam_synx_obj_create((((((&raw mut (*(fence_cfg)).name)) as *mut u8)) as *const u8), ((fence_flag) as u32), (((((&raw mut (*(fence_cfg)).synx_obj)) as *mut i32)) as *mut u32), (((&raw mut (row_idx))) as *mut i32));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (36 as i32), (1 as i32), ((b"cam_generic_fence_handle_synx_create\0".as_ptr()) as *const u8), (1630 as i32), ((b"Failed to create synx fence at index: %d rc: %d num fences [requested: %u processed: %u]\0".as_ptr()) as *const u8), i, rc, (*(fence_input_info)).num_fences_requested, (*(fence_input_info)).num_fences_processed);
 };
                    (*(fence_cfg)).reason_code = rc;
                    break '__lbl_out_copy;
                }
                { if core::hint::unlikely((((((debug_mdl) & ((68719476736 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (36 as i32), (4 as i32), ((b"cam_generic_fence_handle_synx_create\0".as_ptr()) as *const u8), (1639 as i32), ((b"Created synx fence @ i: %d synx_obj: %d[%s] num fences [requested: %u processed: %u] \0".as_ptr()) as *const u8), i, (*(fence_cfg)).synx_obj, (((&raw mut (*(fence_cfg)).name)) as *mut u8), (*(fence_input_info)).num_fences_requested, (*(fence_input_info)).num_fences_processed);
 };
}
 };
            }
        }
    } // label: out_copy
    if (copy_to_user({ (1 as i32);
(((*(fence_cmd_args)).input_handle) as *mut core::ffi::c_void) }, ((fence_input_info) as *const core::ffi::c_void), (((*(fence_cmd_args)).input_data_size) as u64))) != 0 {
        { cam_print_log((3 as i32), (36 as i32), (1 as i32), ((b"cam_generic_fence_handle_synx_create\0".as_ptr()) as *const u8), (1646 as i32), ((b"copy to user failed hdl: %d size: 0x%x\0".as_ptr()) as *const u8), (*(fence_cmd_args)).input_handle, (*(fence_cmd_args)).input_data_size);
 };
        rc = ((14 as i32)).wrapping_neg();
    }
    cam_generic_fence_free_input_info_util((((&raw mut (fence_input_info))) as *mut *mut cam_generic_fence_input_info));
    return rc;
    0 as i32
}

// source line 1654
unsafe extern "C" fn cam_generic_fence_handle_synx_release(mut fence_cmd_args: *mut cam_generic_fence_cmd_args) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut failed: bool = ((0 as i32)) != 0;
    let mut fence_input_info: *mut cam_generic_fence_input_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_generic_fence_input_info);
    let mut fence_cfg: *mut cam_generic_fence_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_generic_fence_config);
    let mut synx_release_params: cam_synx_obj_release_params = core::mem::zeroed::<cam_synx_obj_release_params>();
    rc = cam_generic_fence_alloc_validate_input_info_util(fence_cmd_args, (((&raw mut (fence_input_info))) as *mut *mut cam_generic_fence_input_info));
    if (((rc) != 0) || ((!(!(fence_input_info).is_null())))) {
        { cam_print_log((3 as i32), (36 as i32), (1 as i32), ((b"cam_generic_fence_handle_synx_release\0".as_ptr()) as *const u8), (1667 as i32), ((b"Fence input info validation failed rc: %d fence_input_info: %pK\0".as_ptr()) as *const u8), rc, fence_input_info);
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(fence_input_info)).num_fences_requested))) { break '__kf_loop_1; }
            fence_cfg = (((((((&raw mut (*(fence_input_info)).fence_cfg_flex)) as *mut cam_generic_fence_config)).wrapping_offset((i) as isize))) as *mut cam_generic_fence_config);
            { let __lp = ((&raw mut (*(fence_input_info)).num_fences_processed)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            (*(fence_cfg)).reason_code = (0 as i32);
            (synx_release_params).use_row_idx = ((0 as i32)) != 0;
            ((synx_release_params).u).synx_obj = (((*(fence_cfg)).synx_obj) as u32);
            rc = cam_synx_obj_release((((&raw mut (synx_release_params))) as *mut cam_synx_obj_release_params));
            if (rc) != 0 {
                { cam_print_log((3 as i32), (36 as i32), (1 as i32), ((b"cam_generic_fence_handle_synx_release\0".as_ptr()) as *const u8), (1684 as i32), ((b"Failed to release synx object at index: %d rc: %d num fences [requested: %u processed: %u]\0".as_ptr()) as *const u8), i, rc, (*(fence_input_info)).num_fences_requested, (*(fence_input_info)).num_fences_processed);
 };
                (*(fence_cfg)).reason_code = rc;
                failed = ((1 as i32)) != 0;
                continue '__kf_loop_1;
            }
            { if core::hint::unlikely((((((debug_mdl) & ((68719476736 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (36 as i32), (4 as i32), ((b"cam_generic_fence_handle_synx_release\0".as_ptr()) as *const u8), (1695 as i32), ((b"Released synx object @ i: %d handle: %d num fences [requested: %u processed: %u]\0".as_ptr()) as *const u8), i, (*(fence_cfg)).synx_obj, (*(fence_input_info)).num_fences_requested, (*(fence_input_info)).num_fences_processed);
 };
}
 };
        }
    }
    if failed {
        rc = ((42 as i32)).wrapping_neg();
    }
    if (copy_to_user({ (1 as i32);
(((*(fence_cmd_args)).input_handle) as *mut core::ffi::c_void) }, ((fence_input_info) as *const core::ffi::c_void), (((*(fence_cmd_args)).input_data_size) as u64))) != 0 {
        { cam_print_log((3 as i32), (36 as i32), (1 as i32), ((b"cam_generic_fence_handle_synx_release\0".as_ptr()) as *const u8), (1704 as i32), ((b"copy to user failed hdl: %d size: 0x%x\0".as_ptr()) as *const u8), (*(fence_cmd_args)).input_handle, (*(fence_cmd_args)).input_data_size);
 };
        rc = ((14 as i32)).wrapping_neg();
    }
    cam_generic_fence_free_input_info_util((((&raw mut (fence_input_info))) as *mut *mut cam_generic_fence_input_info));
    return rc;
}

// source line 1712
unsafe extern "C" fn cam_sync_synx_associate_obj(mut sync_obj: i32, mut synx_obj: u32, mut synx_obj_row_idx: i32, mut is_sync_obj_signaled: *mut bool) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut row: *mut sync_table_row = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_table_row);
    let mut signal_synx_obj: cam_synx_obj_signal = core::mem::zeroed::<cam_synx_obj_signal>();
    '__lbl_signal_synx: {
        rc = cam_sync_check_valid(sync_obj);
        if (rc) != 0 {
            return rc;
        }
        row = ((*(sync_dev)).sync_table).wrapping_offset((sync_obj) as isize);
        spin_lock((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((sync_obj) as isize))) as *mut spinlock));
        if core::hint::unlikely(((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (*(row)).ext_fence_mask)) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (*(row)).ext_fence_mask)) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (*(row)).ext_fence_mask)) as *mut u64)) as *const u64))) as i32) })) != 0) {
            { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_synx_associate_obj\0".as_ptr()) as *const u8), (1730 as i32), ((b"sync_obj: %s[%d] has already been associated with a synx_hdl: 0x%x\0".as_ptr()) as *const u8), (((&raw mut (*(row)).name)) as *mut u8), sync_obj, ((*(row)).synx_obj_info).synx_obj);
 };
            rc = ((22 as i32)).wrapping_neg();
        } else {
            if (((*(row)).state) != ((((1 as i32)) as u32))) {
                (signal_synx_obj).status = (*(row)).state;
                (signal_synx_obj).synx_obj = synx_obj;
                (*(is_sync_obj_signaled)) = ((1 as i32)) != 0;
                break '__lbl_signal_synx;
            } else {
                ((*(row)).synx_obj_info).synx_obj_row_idx = synx_obj_row_idx;
                ((*(row)).synx_obj_info).sync_created_with_synx = ((1 as i32)) != 0;
                ((*(row)).synx_obj_info).synx_obj = synx_obj;
                set_bit((((3 as i32)) as i64), (((((&raw mut (*(row)).ext_fence_mask)) as *mut u64)) as *mut u64));
                { if core::hint::unlikely((((((debug_mdl) & ((68719476736 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (36 as i32), (4 as i32), ((b"cam_sync_synx_associate_obj\0".as_ptr()) as *const u8), (1743 as i32), ((b"sync_obj: %s[%d] associated with synx_obj: %d\0".as_ptr()) as *const u8), (((&raw mut (*(row)).name)) as *mut u8), sync_obj, ((*(row)).synx_obj_info).synx_obj);
 };
}
 };
            }
        }
        spin_unlock((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((sync_obj) as isize))) as *mut spinlock));
        return rc;
    } // label: signal_synx
    spin_unlock((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((sync_obj) as isize))) as *mut spinlock));
    return cam_synx_obj_signal_obj((((&raw mut (signal_synx_obj))) as *mut cam_synx_obj_signal));
    0 as i32
}

// source line 1754
unsafe extern "C" fn cam_generic_fence_handle_synx_import(mut fence_cmd_args: *mut cam_generic_fence_cmd_args) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut synx_obj_row_idx: i32 = 0 as i32;
    let mut synx_sync_create: sync_synx_obj_info = core::mem::zeroed::<sync_synx_obj_info>();
    let mut fence_input_info: *mut cam_generic_fence_input_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_generic_fence_input_info);
    let mut fence_cfg: *mut cam_generic_fence_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_generic_fence_config);
    let mut is_sync_obj_signaled: bool = false;
    let mut is_sync_obj_created: bool = false;
    '__lbl_out_copy: {
        fence_input_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_generic_fence_input_info);
        fence_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_generic_fence_config);
        is_sync_obj_signaled = ((0 as i32)) != 0;
        is_sync_obj_created = ((0 as i32)) != 0;
        rc = cam_generic_fence_alloc_validate_input_info_util(fence_cmd_args, (((&raw mut (fence_input_info))) as *mut *mut cam_generic_fence_input_info));
        if (((rc) != 0) || ((!(!(fence_input_info).is_null())))) {
            { cam_print_log((3 as i32), (36 as i32), (1 as i32), ((b"cam_generic_fence_handle_synx_import\0".as_ptr()) as *const u8), (1768 as i32), ((b"Fence input info validation failed rc: %d fence_input_info: %pK\0".as_ptr()) as *const u8), rc, fence_input_info);
 };
            return ((22 as i32)).wrapping_neg();
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(fence_input_info)).num_fences_requested))) { break '__kf_loop_1; }
                fence_cfg = (((((((&raw mut (*(fence_input_info)).fence_cfg_flex)) as *mut cam_generic_fence_config)).wrapping_offset((i) as isize))) as *mut cam_generic_fence_config);
                { let __lp = ((&raw mut (*(fence_input_info)).num_fences_processed)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                (*(fence_cfg)).reason_code = (0 as i32);
                is_sync_obj_signaled = ((0 as i32)) != 0;
                is_sync_obj_created = ((0 as i32)) != 0;
                rc = cam_synx_obj_find_obj_in_table((((*(fence_cfg)).synx_obj) as u32), (((&raw mut (synx_obj_row_idx))) as *mut i32));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (36 as i32), (1 as i32), ((b"cam_generic_fence_handle_synx_import\0".as_ptr()) as *const u8), (1784 as i32), ((b"Invalid synx obj for handle: %d\0".as_ptr()) as *const u8), (*(fence_cfg)).synx_obj);
 };
                    (*(fence_cfg)).reason_code = ((22 as i32)).wrapping_neg();
                    break '__lbl_out_copy;
                }
                if (((((*(fence_cfg)).sync_obj) > ((0 as i32)))) && ((((*(fence_cfg)).sync_obj) < ((2048 as i32))))) {
                    rc = cam_sync_synx_associate_obj((*(fence_cfg)).sync_obj, (((*(fence_cfg)).synx_obj) as u32), synx_obj_row_idx, (((&raw mut (is_sync_obj_signaled))) as *mut bool));
                } else {
                    (synx_sync_create).sync_created_with_synx = ((1 as i32)) != 0;
                    (synx_sync_create).synx_obj = (((*(fence_cfg)).synx_obj) as u32);
                    (synx_sync_create).synx_obj_row_idx = synx_obj_row_idx;
                    rc = cam_sync_create_util((((&raw mut (*(fence_cfg)).sync_obj)) as *mut i32), (((((&raw mut (*(fence_cfg)).name)) as *mut u8)) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_dma_fence_create_sync_obj_payload), (((&raw mut (synx_sync_create))) as *mut sync_synx_obj_info));
                    is_sync_obj_created = ((1 as i32)) != 0;
                }
                if (rc) != 0 {
                    (*(fence_cfg)).reason_code = rc;
                    break '__lbl_out_copy;
                }
                if (!(is_sync_obj_signaled)) {
                    rc = cam_synx_obj_register_cb((((&raw mut (*(fence_cfg)).sync_obj)) as *mut i32), synx_obj_row_idx, Some(cam_sync_synx_obj_cb));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (36 as i32), (1 as i32), ((b"cam_generic_fence_handle_synx_import\0".as_ptr()) as *const u8), (1817 as i32), ((b"Failed to register cb for synx_obj: %d sync_obj: %d rc: %d\0".as_ptr()) as *const u8), (*(fence_cfg)).synx_obj, (*(fence_cfg)).sync_obj, rc);
 };
                        if is_sync_obj_created {
                            cam_sync_deinit_object((*(sync_dev)).sync_table, (((*(fence_cfg)).sync_obj) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sync_check_for_dma_release), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sync_check_for_synx_release));
                        }
                        (*(fence_cfg)).reason_code = rc;
                        break '__lbl_out_copy;
                    }
                }
                { if core::hint::unlikely((((((debug_mdl) & ((68719476736 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (36 as i32), (4 as i32), ((b"cam_generic_fence_handle_synx_import\0".as_ptr()) as *const u8), (1831 as i32), ((b"synx_obj handle = %d imported for dma fence fd: %d sync_obj = %d[%s] num fences [requested: %u processed: %u]\0".as_ptr()) as *const u8), (*(fence_cfg)).synx_obj, (*(fence_cfg)).dma_fence_fd, (*(fence_cfg)).sync_obj, (((&raw mut (*(fence_cfg)).name)) as *mut u8), (*(fence_input_info)).num_fences_requested, (*(fence_input_info)).num_fences_processed);
 };
}
 };
            }
        }
    } // label: out_copy
    if (copy_to_user({ (1 as i32);
(((*(fence_cmd_args)).input_handle) as *mut core::ffi::c_void) }, ((fence_input_info) as *const core::ffi::c_void), (((*(fence_cmd_args)).input_data_size) as u64))) != 0 {
        rc = ((14 as i32)).wrapping_neg();
        { cam_print_log((3 as i32), (36 as i32), (1 as i32), ((b"cam_generic_fence_handle_synx_import\0".as_ptr()) as *const u8), (1839 as i32), ((b"copy to user failed hdl: %d size: 0x%x\0".as_ptr()) as *const u8), (*(fence_cmd_args)).input_handle, (*(fence_cmd_args)).input_data_size);
 };
    }
    cam_generic_fence_free_input_info_util((((&raw mut (fence_input_info))) as *mut *mut cam_generic_fence_input_info));
    return rc;
    0 as i32
}

// source line 1846
unsafe extern "C" fn cam_generic_fence_handle_synx_signal(mut fence_cmd_args: *mut cam_generic_fence_cmd_args) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut fence_signal_info: *mut cam_generic_fence_signal_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_generic_fence_signal_info);
    let mut synx_signal_info: *mut cam_synx_obj_signal = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_synx_obj_signal);
    '__lbl_end: {
        rc = cam_generic_fence_validate_signal_input_info_util((3 as i32), fence_cmd_args, (((&raw mut (fence_signal_info))) as *mut *mut cam_generic_fence_signal_info), (((((&raw mut (synx_signal_info))) as *mut *mut cam_synx_obj_signal)) as *mut *mut core::ffi::c_void));
        if (((((rc) != 0) || ((!(!(fence_signal_info).is_null()))))) || ((!(!(synx_signal_info).is_null())))) {
            { cam_print_log((3 as i32), (36 as i32), (1 as i32), ((b"cam_generic_fence_handle_synx_signal\0".as_ptr()) as *const u8), (1859 as i32), ((b"Fence input signal info validation failed rc: %d fence_input_info: %pK synx_signal_info: %pK\0".as_ptr()) as *const u8), rc, fence_signal_info, synx_signal_info);
 };
            return ((22 as i32)).wrapping_neg();
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(fence_signal_info)).num_fences_requested))) { break '__kf_loop_1; }
                { let __lp = ((&raw mut (*(fence_signal_info)).num_fences_processed)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                rc = cam_synx_obj_signal_obj(((((synx_signal_info).wrapping_offset((i) as isize))) as *mut cam_synx_obj_signal));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (36 as i32), (1 as i32), ((b"cam_generic_fence_handle_synx_signal\0".as_ptr()) as *const u8), (1871 as i32), ((b"Failed to signal for synx_obj: %d, rc: %d, status : %d\0".as_ptr()) as *const u8), ((*(synx_signal_info).wrapping_offset((i) as isize))).synx_obj, rc, ((*(synx_signal_info).wrapping_offset((i) as isize))).status);
 };
                }
                ((*(synx_signal_info).wrapping_offset((i) as isize))).reason_code = rc;
            }
        }
        if (copy_to_user({ (1 as i32);
(((*(fence_signal_info)).fence_info_hdl) as *mut core::ffi::c_void) }, ((synx_signal_info) as *const core::ffi::c_void), (((*(fence_signal_info)).fence_data_size) as u64))) != 0 {
            rc = ((14 as i32)).wrapping_neg();
            { cam_print_log((3 as i32), (36 as i32), (1 as i32), ((b"cam_generic_fence_handle_synx_signal\0".as_ptr()) as *const u8), (1883 as i32), ((b"copy to user for signal data failed hdl: %d size: 0x%x\0".as_ptr()) as *const u8), (*(fence_cmd_args)).input_handle, (((40u64)).wrapping_mul((((*(fence_signal_info)).num_fences_requested) as u64))));
 };
            break '__lbl_end;
        }
        if (copy_to_user({ (1 as i32);
(((*(fence_cmd_args)).input_handle) as *mut core::ffi::c_void) }, ((fence_signal_info) as *const core::ffi::c_void), (56u64))) != 0 {
            rc = ((14 as i32)).wrapping_neg();
            { cam_print_log((3 as i32), (36 as i32), (1 as i32), ((b"cam_generic_fence_handle_synx_signal\0".as_ptr()) as *const u8), (1892 as i32), ((b"copy to user failed hdl: %d size: 0x%x\0".as_ptr()) as *const u8), (*(fence_cmd_args)).input_handle, (56u64));
 };
        }
    } // label: end
    cam_generic_fence_free_signal_input_info_util((((&raw mut (fence_signal_info))) as *mut *mut cam_generic_fence_signal_info), (((((&raw mut (synx_signal_info))) as *mut *mut cam_synx_obj_signal)) as *mut *mut core::ffi::c_void));
    return rc;
    0 as i32
}

// source line 1901
unsafe extern "C" fn cam_generic_fence_process_synx_obj_cmd(mut id: u32, mut fence_cmd_args: *mut cam_generic_fence_cmd_args) -> i32 {
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    match ((id) as i128) {
        11 => '__kf_sw_1: {
            rc = cam_generic_fence_handle_synx_create(fence_cmd_args);
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            rc = cam_generic_fence_handle_synx_release(fence_cmd_args);
            break '__kf_sw_1;
        },
        13 => '__kf_sw_1: {
            rc = cam_generic_fence_handle_synx_import(fence_cmd_args);
            break '__kf_sw_1;
        },
        14 => '__kf_sw_1: {
            rc = cam_generic_fence_handle_synx_signal(fence_cmd_args);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (36 as i32), (1 as i32), ((b"cam_generic_fence_process_synx_obj_cmd\0".as_ptr()) as *const u8), (1921 as i32), ((b"IOCTL cmd: %u not supported for synx object\0".as_ptr()) as *const u8), id);
 };
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 1929
unsafe extern "C" fn cam_generic_fence_handle_sync_create(mut fence_cmd_args: *mut cam_generic_fence_cmd_args) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut dma_fence_row_idx: i32 = 0 as i32;
    let mut dma_fence_created: bool = false;
    let mut fence_sel_mask: u64 = 0 as u64;
    let mut release_params: cam_dma_fence_release_params = core::mem::zeroed::<cam_dma_fence_release_params>();
    let mut dma_sync_create: cam_dma_fence_create_sync_obj_payload = core::mem::zeroed::<cam_dma_fence_create_sync_obj_payload>();
    let mut fence_input_info: *mut cam_generic_fence_input_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_generic_fence_input_info);
    let mut fence_cfg: *mut cam_generic_fence_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_generic_fence_config);
    let mut synx_obj_created: bool = false;
    let mut synx_obj_create: sync_synx_obj_info = core::mem::zeroed::<sync_synx_obj_info>();
    let mut fence_flag: i32 = 0 as i32;
    let mut synx_obj_row_idx: i32 = 0 as i32;
    let mut synx_release_params: cam_synx_obj_release_params = core::mem::zeroed::<cam_synx_obj_release_params>();
    let mut dma_fence_ptr: *mut dma_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dma_fence);
    '__lbl_out_copy: {
        fence_input_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_generic_fence_input_info);
        fence_cfg = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_generic_fence_config);
        synx_obj_created = ((0 as i32)) != 0;
        synx_obj_row_idx = (0 as i32);
        rc = cam_generic_fence_alloc_validate_input_info_util(fence_cmd_args, (((&raw mut (fence_input_info))) as *mut *mut cam_generic_fence_input_info));
        if (((rc) != 0) || ((!(!(fence_input_info).is_null())))) {
            { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_generic_fence_handle_sync_create\0".as_ptr()) as *const u8), (1952 as i32), ((b"Fence input info validation failed rc: %d fence_input_info: %pK\0".as_ptr()) as *const u8), rc, fence_input_info);
 };
            return ((22 as i32)).wrapping_neg();
        }
        {
            i = (0 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((((i) as u32)) < ((*(fence_input_info)).num_fences_requested))) { break '__kf_loop_1; }
                fence_cfg = (((((((&raw mut (*(fence_input_info)).fence_cfg_flex)) as *mut cam_generic_fence_config)).wrapping_offset((i) as isize))) as *mut cam_generic_fence_config);
                { let __lp = ((&raw mut (*(fence_input_info)).num_fences_processed)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
                (*(fence_cfg)).reason_code = (0 as i32);
                dma_fence_created = ((0 as i32)) != 0;
                synx_obj_created = ((0 as i32)) != 0;
                fence_sel_mask = (((*(fence_cfg)).fence_sel_mask) as u64);
                if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (fence_sel_mask))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (fence_sel_mask))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (fence_sel_mask))) as *mut u64)) as *const u64))) as i32) })) != 0 {
                    rc = cam_dma_fence_create_fd((((&raw mut (*(fence_cfg)).dma_fence_fd)) as *mut i32), (((&raw mut (dma_fence_row_idx))) as *mut i32), (((((&raw mut (*(fence_cfg)).name)) as *mut u8)) as *const u8));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_generic_fence_handle_sync_create\0".as_ptr()) as *const u8), (1972 as i32), ((b"Failed to create dma fence at index: %d rc: %d num_fences: %u\0".as_ptr()) as *const u8), i, rc, (*(fence_input_info)).num_fences_requested);
 };
                        (*(fence_cfg)).reason_code = rc;
                        break '__lbl_out_copy;
                    }
                    (dma_sync_create).dma_fence_row_idx = dma_fence_row_idx;
                    (dma_sync_create).fd = (*(fence_cfg)).dma_fence_fd;
                    (dma_sync_create).sync_created_with_dma = ((1 as i32)) != 0;
                    dma_fence_created = ((1 as i32)) != 0;
                }
                if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (fence_sel_mask))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (fence_sel_mask))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (fence_sel_mask))) as *mut u64)) as *const u64))) as i32) })) != 0 {
                    if dma_fence_created {
                        dma_fence_ptr = cam_dma_fence_get_fence_from_fd((dma_sync_create).fd, (((&raw mut (dma_fence_row_idx))) as *mut i32));
                        rc = cam_synx_obj_import_dma_fence((((((&raw mut (*(fence_cfg)).name)) as *mut u8)) as *const u8), (*((((&raw mut (*(fence_cfg)).params)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), ((dma_fence_ptr) as *mut core::ffi::c_void), (((((&raw mut (*(fence_cfg)).synx_obj)) as *mut i32)) as *mut u32), (((&raw mut (synx_obj_row_idx))) as *mut i32));
                    } else {
                        cam_generic_fence_config_parse_params(fence_cfg, (((1 as u64)) as i32), (((&raw mut (fence_flag))) as *mut i32));
                        rc = cam_synx_obj_create((((((&raw mut (*(fence_cfg)).name)) as *mut u8)) as *const u8), ((fence_flag) as u32), (((((&raw mut (*(fence_cfg)).synx_obj)) as *mut i32)) as *mut u32), (((&raw mut (synx_obj_row_idx))) as *mut i32));
                    }
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_generic_fence_handle_sync_create\0".as_ptr()) as *const u8), (2003 as i32), ((b"Failed to create/import synx obj at index: %d rc: %d num_fences: %u\0".as_ptr()) as *const u8), i, rc, (*(fence_input_info)).num_fences_requested);
 };
                        if dma_fence_created {
                            (release_params).use_row_idx = ((1 as i32)) != 0;
                            ((release_params).u).dma_row_idx = dma_fence_row_idx;
                            cam_dma_fence_release((((&raw mut (release_params))) as *mut cam_dma_fence_release_params));
                        }
                        break '__lbl_out_copy;
                    }
                    (synx_obj_create).sync_created_with_synx = ((1 as i32)) != 0;
                    (synx_obj_create).synx_obj = (((*(fence_cfg)).synx_obj) as u32);
                    (synx_obj_create).synx_obj_row_idx = synx_obj_row_idx;
                    synx_obj_created = ((1 as i32)) != 0;
                }
                rc = cam_sync_create_util((((&raw mut (*(fence_cfg)).sync_obj)) as *mut i32), (((((&raw mut (*(fence_cfg)).name)) as *mut u8)) as *const u8), (if (((dma_fence_created) as i32)) != 0 { (((&raw mut (dma_sync_create))) as *mut cam_dma_fence_create_sync_obj_payload) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_dma_fence_create_sync_obj_payload) }), (if (((synx_obj_created) as i32)) != 0 { (((&raw mut (synx_obj_create))) as *mut sync_synx_obj_info) } else { (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_synx_obj_info) }));
                if (rc) != 0 {
                    (*(fence_cfg)).reason_code = rc;
                    { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_generic_fence_handle_sync_create\0".as_ptr()) as *const u8), (2029 as i32), ((b"Failed to create sync obj at index: %d rc: %d num_fences: %u\0".as_ptr()) as *const u8), i, rc, (*(fence_input_info)).num_fences_requested);
 };
                    if dma_fence_created {
                        (release_params).use_row_idx = ((1 as i32)) != 0;
                        ((release_params).u).dma_row_idx = dma_fence_row_idx;
                        cam_dma_fence_release((((&raw mut (release_params))) as *mut cam_dma_fence_release_params));
                    }
                    if synx_obj_created {
                        (synx_release_params).use_row_idx = ((1 as i32)) != 0;
                        ((synx_release_params).u).synx_row_idx = synx_obj_row_idx;
                        cam_synx_obj_release((((&raw mut (synx_release_params))) as *mut cam_synx_obj_release_params));
                    }
                    break '__lbl_out_copy;
                }
                if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (fence_sel_mask))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (fence_sel_mask))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (fence_sel_mask))) as *mut u64)) as *const u64))) as i32) })) != 0 {
                    rc = cam_dma_fence_register_cb((((&raw mut (*(fence_cfg)).sync_obj)) as *mut i32), (((&raw mut (dma_fence_row_idx))) as *mut i32), Some(cam_sync_dma_fence_cb));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_generic_fence_handle_sync_create\0".as_ptr()) as *const u8), (2056 as i32), ((b"Failed to register cb for dma fence fd: %d sync_obj: %d rc: %d\0".as_ptr()) as *const u8), (*(fence_cfg)).dma_fence_fd, (*(fence_cfg)).sync_obj, rc);
 };
                        (*(fence_cfg)).reason_code = rc;
                        cam_sync_deinit_object((*(sync_dev)).sync_table, (((*(fence_cfg)).sync_obj) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sync_check_for_dma_release), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sync_check_for_synx_release));
                        if dma_fence_created {
                            (release_params).use_row_idx = ((1 as i32)) != 0;
                            ((release_params).u).dma_row_idx = dma_fence_row_idx;
                            cam_dma_fence_release((((&raw mut (release_params))) as *mut cam_dma_fence_release_params));
                        }
                        if synx_obj_created {
                            (synx_release_params).use_row_idx = ((1 as i32)) != 0;
                            ((synx_release_params).u).synx_row_idx = synx_obj_row_idx;
                            cam_synx_obj_release((((&raw mut (synx_release_params))) as *mut cam_synx_obj_release_params));
                        }
                        break '__lbl_out_copy;
                    }
                }
                if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (fence_sel_mask))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (fence_sel_mask))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (fence_sel_mask))) as *mut u64)) as *const u64))) as i32) })) != 0 {
                    rc = cam_synx_obj_register_cb((((&raw mut (*(fence_cfg)).sync_obj)) as *mut i32), synx_obj_row_idx, Some(cam_sync_synx_obj_cb));
                    if (rc) != 0 {
                        { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_generic_fence_handle_sync_create\0".as_ptr()) as *const u8), (2089 as i32), ((b"Failed to register cb for synx_obj: %d sync_obj: %d rc: %d\0".as_ptr()) as *const u8), (*(fence_cfg)).synx_obj, (*(fence_cfg)).sync_obj, rc);
 };
                        (*(fence_cfg)).reason_code = rc;
                        cam_sync_deinit_object((*(sync_dev)).sync_table, (((*(fence_cfg)).sync_obj) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sync_check_for_dma_release), (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_sync_check_for_synx_release));
                        if dma_fence_created {
                            (release_params).use_row_idx = ((1 as i32)) != 0;
                            ((release_params).u).dma_row_idx = dma_fence_row_idx;
                            cam_dma_fence_release((((&raw mut (release_params))) as *mut cam_dma_fence_release_params));
                        }
                        if synx_obj_created {
                            (synx_release_params).use_row_idx = ((1 as i32)) != 0;
                            ((synx_release_params).u).synx_row_idx = synx_obj_row_idx;
                            cam_synx_obj_release((((&raw mut (synx_release_params))) as *mut cam_synx_obj_release_params));
                        }
                        break '__lbl_out_copy;
                    }
                }
                { if core::hint::unlikely((((((debug_mdl) & ((128 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (7 as i32), (4 as i32), ((b"cam_generic_fence_handle_sync_create\0".as_ptr()) as *const u8), (2119 as i32), ((b"Created sync_obj = %d[%s] with fence_sel_mask: 0x%x dma_fence_fd: %d num fences [requested: %u processed: %u]\0".as_ptr()) as *const u8), (*(fence_cfg)).sync_obj, (((&raw mut (*(fence_cfg)).name)) as *mut u8), (*(fence_cfg)).fence_sel_mask, (*(fence_cfg)).dma_fence_fd, (*(fence_input_info)).num_fences_requested, (*(fence_input_info)).num_fences_processed);
 };
}
 };
            }
        }
    } // label: out_copy
    if (copy_to_user({ (1 as i32);
(((*(fence_cmd_args)).input_handle) as *mut core::ffi::c_void) }, ((fence_input_info) as *const core::ffi::c_void), (((*(fence_cmd_args)).input_data_size) as u64))) != 0 {
        rc = ((14 as i32)).wrapping_neg();
        { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_generic_fence_handle_sync_create\0".as_ptr()) as *const u8), (2127 as i32), ((b"copy to user failed hdl: %d size: 0x%x\0".as_ptr()) as *const u8), (*(fence_cmd_args)).input_handle, (*(fence_cmd_args)).input_data_size);
 };
    }
    cam_generic_fence_free_input_info_util((((&raw mut (fence_input_info))) as *mut *mut cam_generic_fence_input_info));
    return rc;
    0 as i32
}

// source line 2134
unsafe extern "C" fn cam_generic_fence_handle_sync_release(mut fence_cmd_args: *mut cam_generic_fence_cmd_args) -> i32 {
    let mut failed: bool = ((0 as i32)) != 0;
    let mut rc: i32 = 0 as i32;
    let mut i: i32 = 0 as i32;
    let mut fence_sel_mask: u64 = 0 as u64;
    let mut check_for_dma_release: cam_sync_check_for_dma_release = core::mem::zeroed::<cam_sync_check_for_dma_release>();
    let mut release_params: cam_dma_fence_release_params = core::mem::zeroed::<cam_dma_fence_release_params>();
    let mut fence_input_info: *mut cam_generic_fence_input_info = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_generic_fence_input_info);
    let mut fence_cfg: *mut cam_generic_fence_config = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_generic_fence_config);
    let mut check_for_synx_release: cam_sync_check_for_synx_release = core::mem::zeroed::<cam_sync_check_for_synx_release>();
    let mut synx_release_params: cam_synx_obj_release_params = core::mem::zeroed::<cam_synx_obj_release_params>();
    rc = cam_generic_fence_alloc_validate_input_info_util(fence_cmd_args, (((&raw mut (fence_input_info))) as *mut *mut cam_generic_fence_input_info));
    if (((rc) != 0) || ((!(!(fence_input_info).is_null())))) {
        { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_generic_fence_handle_sync_release\0".as_ptr()) as *const u8), (2153 as i32), ((b"Fence input info validation failed rc: %d fence_input_info: %pK\0".as_ptr()) as *const u8), rc, fence_input_info);
 };
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((((i) as u32)) < ((*(fence_input_info)).num_fences_requested))) { break '__kf_loop_1; }
            fence_cfg = (((((((&raw mut (*(fence_input_info)).fence_cfg_flex)) as *mut cam_generic_fence_config)).wrapping_offset((i) as isize))) as *mut cam_generic_fence_config);
            { let __lp = ((&raw mut (*(fence_input_info)).num_fences_processed)) as *mut u32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
            (*(fence_cfg)).reason_code = (0 as i32);
            (check_for_dma_release).sync_created_with_dma = ((0 as i32)) != 0;
            (check_for_dma_release).dma_fence_fd = (*(fence_cfg)).dma_fence_fd;
            (check_for_synx_release).sync_created_with_synx = ((0 as i32)) != 0;
            (check_for_synx_release).synx_obj = (*(fence_cfg)).synx_obj;
            rc = cam_sync_deinit_object((*(sync_dev)).sync_table, (((*(fence_cfg)).sync_obj) as u32), (((&raw mut (check_for_dma_release))) as *mut cam_sync_check_for_dma_release), (((&raw mut (check_for_synx_release))) as *mut cam_sync_check_for_synx_release));
            if (rc) != 0 {
                (*(fence_cfg)).reason_code = rc;
                failed = ((1 as i32)) != 0;
                { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_generic_fence_handle_sync_release\0".as_ptr()) as *const u8), (2175 as i32), ((b"Failed to release sync obj at index: %d rc: %d num_fences [requested: %u processed: %u]\0".as_ptr()) as *const u8), i, rc, (*(fence_input_info)).num_fences_requested, (*(fence_input_info)).num_fences_processed);
 };
            }
            fence_sel_mask = (((*(fence_cfg)).fence_sel_mask) as u64);
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (fence_sel_mask))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((2 as i32)) as u64), (((((&raw mut (fence_sel_mask))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((2 as i32)) as u64), (((((&raw mut (fence_sel_mask))) as *mut u64)) as *const u64))) as i32) })) != 0 {
                if (!((check_for_dma_release).sync_created_with_dma)) {
                    { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_generic_fence_handle_sync_release\0".as_ptr()) as *const u8), (2183 as i32), ((b"Failed to release dma fence fd: %d with sync_obj: %d, not created together\0".as_ptr()) as *const u8), (*(fence_cfg)).dma_fence_fd, (*(fence_cfg)).sync_obj);
 };
                    failed = ((1 as i32)) != 0;
                    (*(fence_cfg)).reason_code = ((1 as i32)).wrapping_neg();
                    continue '__kf_loop_1;
                }
                (release_params).use_row_idx = ((1 as i32)) != 0;
                ((release_params).u).dma_row_idx = (check_for_dma_release).dma_fence_row_idx;
                rc = cam_dma_fence_release((((&raw mut (release_params))) as *mut cam_dma_fence_release_params));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_generic_fence_handle_sync_release\0".as_ptr()) as *const u8), (2196 as i32), ((b"Failed to destroy dma fence at index: %d rc: %d num fences [requested: %u processed: %u]\0".as_ptr()) as *const u8), i, rc, (*(fence_input_info)).num_fences_requested, (*(fence_input_info)).num_fences_processed);
 };
                    (*(fence_cfg)).reason_code = rc;
                    failed = ((1 as i32)) != 0;
                    continue '__kf_loop_1;
                }
            }
            if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (fence_sel_mask))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((3 as i32)) as u64), (((((&raw mut (fence_sel_mask))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((3 as i32)) as u64), (((((&raw mut (fence_sel_mask))) as *mut u64)) as *const u64))) as i32) })) != 0 {
                if (!((check_for_synx_release).sync_created_with_synx)) {
                    { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_generic_fence_handle_sync_release\0".as_ptr()) as *const u8), (2209 as i32), ((b"Failed to release synx_obj: %d with sync_obj: %d, not created together\0".as_ptr()) as *const u8), (*(fence_cfg)).synx_obj, (*(fence_cfg)).sync_obj);
 };
                    failed = ((1 as i32)) != 0;
                    (*(fence_cfg)).reason_code = ((1 as i32)).wrapping_neg();
                    continue '__kf_loop_1;
                }
                (synx_release_params).use_row_idx = ((1 as i32)) != 0;
                ((synx_release_params).u).synx_row_idx = (check_for_synx_release).synx_obj_row_idx;
                rc = cam_synx_obj_release((((&raw mut (synx_release_params))) as *mut cam_synx_obj_release_params));
                if (rc) != 0 {
                    { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_generic_fence_handle_sync_release\0".as_ptr()) as *const u8), (2223 as i32), ((b"Failed to destroy synx_obj at index: %d rc: %d num fences [requested: %u processed: %u]\0".as_ptr()) as *const u8), i, rc, (*(fence_input_info)).num_fences_requested, (*(fence_input_info)).num_fences_processed);
 };
                    (*(fence_cfg)).reason_code = rc;
                    failed = ((1 as i32)) != 0;
                    continue '__kf_loop_1;
                }
            }
            { if core::hint::unlikely((((((debug_mdl) & ((128 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (7 as i32), (4 as i32), ((b"cam_generic_fence_handle_sync_release\0".as_ptr()) as *const u8), (2236 as i32), ((b"Released sync_obj = %d[%s] with fence_sel_mask: 0x%x dma_fence_fd: %d synx_obj: %d num fences [requested: %u processed: %u]\0".as_ptr()) as *const u8), (*(fence_cfg)).sync_obj, (((&raw mut (*(fence_cfg)).name)) as *mut u8), (*(fence_cfg)).fence_sel_mask, (*(fence_cfg)).dma_fence_fd, (*(fence_cfg)).synx_obj, (*(fence_input_info)).num_fences_requested, (*(fence_input_info)).num_fences_processed);
 };
}
 };
        }
    }
    if failed {
        rc = ((42 as i32)).wrapping_neg();
    }
    if (copy_to_user({ (1 as i32);
(((*(fence_cmd_args)).input_handle) as *mut core::ffi::c_void) }, ((fence_input_info) as *const core::ffi::c_void), (((*(fence_cmd_args)).input_data_size) as u64))) != 0 {
        rc = ((14 as i32)).wrapping_neg();
        { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_generic_fence_handle_sync_release\0".as_ptr()) as *const u8), (2246 as i32), ((b"copy to user failed hdl: %d size: 0x%x\0".as_ptr()) as *const u8), (*(fence_cmd_args)).input_handle, (*(fence_cmd_args)).input_data_size);
 };
    }
    cam_generic_fence_free_input_info_util((((&raw mut (fence_input_info))) as *mut *mut cam_generic_fence_input_info));
    return rc;
}

// source line 2253
unsafe extern "C" fn cam_generic_fence_process_sync_obj_cmd(mut id: u32, mut fence_cmd_args: *mut cam_generic_fence_cmd_args) -> i32 {
    let mut rc: i32 = ((22 as i32)).wrapping_neg();
    match ((id) as i128) {
        11 => '__kf_sw_1: {
            rc = cam_generic_fence_handle_sync_create(fence_cmd_args);
            break '__kf_sw_1;
        },
        12 => '__kf_sw_1: {
            rc = cam_generic_fence_handle_sync_release(fence_cmd_args);
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_generic_fence_process_sync_obj_cmd\0".as_ptr()) as *const u8), (2267 as i32), ((b"IOCTL cmd: %u not supported for sync object\0".as_ptr()) as *const u8), id);
 };
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 2274
unsafe extern "C" fn cam_generic_fence_parser(mut k_ioctl: *mut cam_private_ioctl_arg) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut fence_cmd_args: cam_generic_fence_cmd_args = core::mem::zeroed::<cam_generic_fence_cmd_args>();
    if (!(((*(k_ioctl)).ioctl_ptr) != 0)) {
        { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_generic_fence_parser\0".as_ptr()) as *const u8), (2282 as i32), ((b"Invalid args input ptr: %p\0".as_ptr()) as *const u8), (*(k_ioctl)).ioctl_ptr);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (((((*(k_ioctl)).size) as u64)) != ((56u64))) {
        { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_generic_fence_parser\0".as_ptr()) as *const u8), (2288 as i32), ((b"Size mismatch expected: 0x%llx actual: 0x%llx\0".as_ptr()) as *const u8), (56u64), (*(k_ioctl)).size);
 };
        return ((22 as i32)).wrapping_neg();
    }
    if (copy_from_user((((((&raw mut (fence_cmd_args))) as *mut cam_generic_fence_cmd_args)) as *mut core::ffi::c_void), (({ (1 as i32);
(((*(k_ioctl)).ioctl_ptr) as *mut core::ffi::c_void) }) as *const core::ffi::c_void), (56u64))) != 0 {
        { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_generic_fence_parser\0".as_ptr()) as *const u8), (2295 as i32), ((b"copy from user failed for input ptr: %pK\0".as_ptr()) as *const u8), (*(k_ioctl)).ioctl_ptr);
 };
        return ((14 as i32)).wrapping_neg();
    }
    if (((fence_cmd_args).input_handle_type) != ((((1 as i32)) as u32))) {
        { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_generic_fence_parser\0".as_ptr()) as *const u8), (2301 as i32), ((b"Invalid handle type: %u\0".as_ptr()) as *const u8), (fence_cmd_args).input_handle_type);
 };
        return ((22 as i32)).wrapping_neg();
    }
    match (((fence_cmd_args).fence_type) as i128) {
        1 => '__kf_sw_1: {
            rc = cam_generic_fence_process_sync_obj_cmd((*(k_ioctl)).id, (((&raw mut (fence_cmd_args))) as *mut cam_generic_fence_cmd_args));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            rc = cam_generic_fence_process_dma_fence_cmd((*(k_ioctl)).id, (((&raw mut (fence_cmd_args))) as *mut cam_generic_fence_cmd_args));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            rc = cam_generic_fence_process_synx_obj_cmd((*(k_ioctl)).id, (((&raw mut (fence_cmd_args))) as *mut cam_generic_fence_cmd_args));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            rc = ((22 as i32)).wrapping_neg();
            { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_generic_fence_parser\0".as_ptr()) as *const u8), (2320 as i32), ((b"fence type: 0x%x handling not supported\0".as_ptr()) as *const u8), (fence_cmd_args).fence_type);
 };
            break '__kf_sw_1;
        },
    }
    return rc;
}

// source line 2327
unsafe extern "C" fn cam_sync_dev_ioctl(mut filep: *mut file, mut fh: *mut core::ffi::c_void, mut valid_prio: bool, mut cmd: u32, mut arg: *mut core::ffi::c_void) -> i64 {
    let mut rc: i32 = 0 as i32;
    let mut __loc_sync_dev: *mut sync_device = ((video_drvdata(filep)) as *mut sync_device);
    let mut k_ioctl: cam_private_ioctl_arg = core::mem::zeroed::<cam_private_ioctl_arg>();
    if (!(!(__loc_sync_dev).is_null())) {
        { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_dev_ioctl\0".as_ptr()) as *const u8), (2335 as i32), ((b"sync_dev NULL\0".as_ptr()) as *const u8));
 };
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if (!(!(arg).is_null())) {
        return ((((22 as i32)).wrapping_neg()) as i64);
    }
    if ((((cmd) as u64)) != ((3222820544 as u64))) {
        return ((((515 as i32)).wrapping_neg()) as i64);
    }
    k_ioctl = (*(((arg) as *mut cam_private_ioctl_arg)));
    match (((k_ioctl).id) as i128) {
        0 => '__kf_sw_1: {
            rc = cam_sync_handle_create((((&raw mut (k_ioctl))) as *mut cam_private_ioctl_arg));
            break '__kf_sw_1;
        },
        1 => '__kf_sw_1: {
            rc = cam_sync_handle_destroy((((&raw mut (k_ioctl))) as *mut cam_private_ioctl_arg));
            break '__kf_sw_1;
        },
        4 => '__kf_sw_1: {
            rc = cam_sync_handle_register_user_payload((((&raw mut (k_ioctl))) as *mut cam_private_ioctl_arg));
            break '__kf_sw_1;
        },
        5 => '__kf_sw_1: {
            rc = cam_sync_handle_deregister_user_payload((((&raw mut (k_ioctl))) as *mut cam_private_ioctl_arg));
            break '__kf_sw_1;
        },
        2 => '__kf_sw_1: {
            rc = cam_sync_handle_signal((((&raw mut (k_ioctl))) as *mut cam_private_ioctl_arg));
            break '__kf_sw_1;
        },
        3 => '__kf_sw_1: {
            rc = cam_sync_handle_merge((((&raw mut (k_ioctl))) as *mut cam_private_ioctl_arg));
            break '__kf_sw_1;
        },
        6 => '__kf_sw_1: {
            rc = cam_sync_handle_wait((((&raw mut (k_ioctl))) as *mut cam_private_ioctl_arg));
            (*(((arg) as *mut cam_private_ioctl_arg))).result = (k_ioctl).result;
            break '__kf_sw_1;
        },
        11 | 12 | 13 | 14 => '__kf_sw_1: {
            rc = cam_generic_fence_parser((((&raw mut (k_ioctl))) as *mut cam_private_ioctl_arg));
            break '__kf_sw_1;
        },
        _ => '__kf_sw_1: {
            rc = ((515 as i32)).wrapping_neg();
        },
    }
    return ((rc) as i64);
}

// source line 2386
unsafe extern "C" fn cam_sync_poll(mut f: *mut file, mut pll_table: *mut poll_table_struct) -> u32 {
    let mut masks: u32 = (0 as u32);
    let mut eventq: *mut v4l2_fh = (((*(f)).private_data) as *mut v4l2_fh);
    if (!(!(eventq).is_null())) {
        { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_poll\0".as_ptr()) as *const u8), (2393 as i32), ((b"v4l2_fh_poll with unexpected input eventq\0".as_ptr()) as *const u8));
 };
        return masks;
    }
    poll_wait(f, (((&raw mut (*(eventq)).wait)) as *mut wait_queue_head), pll_table);
    if (v4l2_event_pending(eventq)) != 0 {
        { let __old = masks; let __nv = (__old | ((((2 as i32)) as u32))); masks = __nv; __nv };
    }
    return masks;
}

// source line 2404
unsafe extern "C" fn cam_sync_open(mut filep: *mut file) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut __loc_sync_dev: *mut sync_device = ((video_drvdata(filep)) as *mut sync_device);
    if (!(!(__loc_sync_dev).is_null())) {
        { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_open\0".as_ptr()) as *const u8), (2410 as i32), ((b"Sync device NULL\0".as_ptr()) as *const u8));
 };
        return ((19 as i32)).wrapping_neg();
    }
    mutex_lock((((&raw mut (*(__loc_sync_dev)).table_lock)) as *mut mutex));
    if (((*(__loc_sync_dev)).open_cnt) >= ((1 as i32))) {
        mutex_unlock((((&raw mut (*(__loc_sync_dev)).table_lock)) as *mut mutex));
        return ((114 as i32)).wrapping_neg();
    }
    rc = v4l2_fh_open(filep);
    if (!((rc) != 0)) {
        { let __lp = ((&raw mut (*(__loc_sync_dev)).open_cnt)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __old };
        cam_synx_obj_open();
        cam_dma_fence_open();
        spin_lock_bh((((&raw mut (*(__loc_sync_dev)).cam_sync_eventq_lock)) as *mut spinlock));
        (*(__loc_sync_dev)).cam_sync_eventq = (((*(filep)).private_data) as *mut v4l2_fh);
        spin_unlock_bh((((&raw mut (*(__loc_sync_dev)).cam_sync_eventq_lock)) as *mut spinlock));
    } else {
        { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_open\0".as_ptr()) as *const u8), (2431 as i32), ((b"v4l2_fh_open failed : %d\0".as_ptr()) as *const u8), rc);
 };
    }
    if ((if ((((((((1 as i32)) != 0) && (((0 as i32)) != 0))) && ((((((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as u64)) != ((0 as u64)))))) && (((0 as i32)) != 0)) { ((const_test_bit((((1 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) } else { ((generic_test_bit((((1 as i32)) as u64), (((((&raw mut (cam_sync_monitor_mask))) as *mut u64)) as *const u64))) as i32) })) != 0 {
        (*(__loc_sync_dev)).mon_data = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((128 as u64), (3264 as u32), ((b"cam_sync_open\0".as_ptr()) as *const u8), (2437 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((128 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((128 as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut *mut cam_generic_fence_monitor_data);
        if (!(!((*(__loc_sync_dev)).mon_data).is_null())) {
            { cam_print_log((3 as i32), (7 as i32), (2 as i32), ((b"cam_sync_open\0".as_ptr()) as *const u8), (2441 as i32), ((b"Failed to allocate memory %d\0".as_ptr()) as *const u8), (128 as u64));
 };
        }
    }
    mutex_unlock((((&raw mut (*(__loc_sync_dev)).table_lock)) as *mut mutex));
    return rc;
}

// source line 2450
unsafe extern "C" fn cam_sync_close(mut filep: *mut file) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut i: i32 = 0 as i32;
    let mut __loc_sync_dev: *mut sync_device = ((video_drvdata(filep)) as *mut sync_device);
    if (!(!(__loc_sync_dev).is_null())) {
        { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_close\0".as_ptr()) as *const u8), (2456 as i32), ((b"Sync device NULL\0".as_ptr()) as *const u8));
 };
        rc = ((19 as i32)).wrapping_neg();
        return rc;
    }
    mutex_lock((((&raw mut (*(__loc_sync_dev)).table_lock)) as *mut mutex));
    { let __lp = ((&raw mut (*(__loc_sync_dev)).open_cnt)) as *mut i32; let __old = *__lp; let __nv = (__old).wrapping_sub(1); *__lp = __nv; __old };
    if (!(((*(__loc_sync_dev)).open_cnt) != 0)) {
        {
            i = (1 as i32);
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((2048 as i32)))) { break '__kf_loop_1; }
                let mut row: *mut sync_table_row = ((*(__loc_sync_dev)).sync_table).wrapping_offset((i) as isize);
                if (((*(row)).state) == ((((1 as i32)) as u32))) {
                    rc = cam_sync_signal(i, (((3 as i32)) as u32), (((7 as i32)) as u32));
                    if ((rc) < ((0 as i32))) {
                        { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_close\0".as_ptr()) as *const u8), (2479 as i32), ((b"Cleanup signal fail idx:%d\0".as_ptr()) as *const u8), i);
 };
                    }
                }
            }
        }
        { let mut _wq: *mut workqueue_struct = (*(__loc_sync_dev)).work_queue;
__flush_workqueue(_wq);
 };
        {
            i = (1 as i32);
            let mut __kf_first_2: bool = true;
            '__kf_loop_2: loop {
                if __kf_first_2 { __kf_first_2 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                if !(((i) < ((2048 as i32)))) { break '__kf_loop_2; }
                let mut row: *mut sync_table_row = ((*(__loc_sync_dev)).sync_table).wrapping_offset((i) as isize);
                if (((*(row)).state) != ((0 as u32))) {
                    rc = cam_sync_destroy(i);
                    if ((rc) < ((0 as i32))) {
                        { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_close\0".as_ptr()) as *const u8), (2501 as i32), ((b"Cleanup destroy fail:idx:%d\n\0".as_ptr()) as *const u8), i);
 };
                    }
                }
            }
        }
        if !((*(__loc_sync_dev)).mon_data).is_null() {
            {
                i = (0 as i32);
                let mut __kf_first_3: bool = true;
                '__kf_loop_3: loop {
                    if __kf_first_3 { __kf_first_3 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                    if !(((i) < ((16 as i32)))) { break '__kf_loop_3; }
                    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*((*(__loc_sync_dev)).mon_data).wrapping_offset((i) as isize))) as *const core::ffi::c_void)); } } else { { kvfree((((*((*(__loc_sync_dev)).mon_data).wrapping_offset((i) as isize))) as *const core::ffi::c_void)); } });
                    (*((*(__loc_sync_dev)).mon_data).wrapping_offset((i) as isize)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_generic_fence_monitor_data);
                }
            }
        }
        (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(__loc_sync_dev)).mon_data) as *const core::ffi::c_void)); } } else { { kvfree((((*(__loc_sync_dev)).mon_data) as *const core::ffi::c_void)); } });
        (*(__loc_sync_dev)).mon_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut *mut cam_generic_fence_monitor_data);
    }
    cam_dma_fence_close();
    cam_synx_obj_close();
    mutex_unlock((((&raw mut (*(__loc_sync_dev)).table_lock)) as *mut mutex));
    spin_lock_bh((((&raw mut (*(__loc_sync_dev)).cam_sync_eventq_lock)) as *mut spinlock));
    (*(__loc_sync_dev)).cam_sync_eventq = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_fh);
    spin_unlock_bh((((&raw mut (*(__loc_sync_dev)).cam_sync_eventq_lock)) as *mut spinlock));
    v4l2_fh_release(filep);
    return rc;
}

// source line 2531
unsafe extern "C" fn cam_sync_event_queue_notify_error(mut old: *const v4l2_event, mut new: *mut v4l2_event) {
    if (((*(sync_dev)).version) == ((((134217729 as i32)) as u32))) {
        let mut ev_header: *mut cam_sync_ev_header_v2 = (((((&raw const (((*(old))).u).data)) as *const u8)) as *mut cam_sync_ev_header_v2);
        { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_sync_event_queue_notify_error\0".as_ptr()) as *const u8), (2542 as i32), ((b"Failed to notify event id %d fence %d statue %d reason %u %u %u %u\0".as_ptr()) as *const u8), (*(old)).id, (*(ev_header)).sync_obj, (*(ev_header)).status, (*((((&raw mut (*(ev_header)).evt_param)) as *mut u32)).wrapping_offset(((0 as i32)) as isize)), (*((((&raw mut (*(ev_header)).evt_param)) as *mut u32)).wrapping_offset(((1 as i32)) as isize)), (*((((&raw mut (*(ev_header)).evt_param)) as *mut u32)).wrapping_offset(((2 as i32)) as isize)), (*((((&raw mut (*(ev_header)).evt_param)) as *mut u32)).wrapping_offset(((3 as i32)) as isize)));
 };
    } else {
        let mut ev_header: *mut cam_sync_ev_header = (((((&raw const (((*(old))).u).data)) as *const u8)) as *mut cam_sync_ev_header);
        { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_sync_event_queue_notify_error\0".as_ptr()) as *const u8), (2550 as i32), ((b"Failed to notify event id %d fence %d statue %d\0".as_ptr()) as *const u8), (*(old)).id, (*(ev_header)).sync_obj, (*(ev_header)).status);
 };
    }
}

// source line 2558
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sync_subscribe_event(mut fh: *mut v4l2_fh, mut sub: *const v4l2_event_subscription) -> i32 {
    if (!((((((*(sub)).r#type) == ((((134217728 as i32)) as u32)))) || ((((*(sub)).r#type) == ((((134217729 as i32)) as u32))))))) {
        { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_subscribe_event\0".as_ptr()) as *const u8), (2563 as i32), ((b"Non supported event type 0x%x\0".as_ptr()) as *const u8), (*(sub)).r#type);
 };
        return ((22 as i32)).wrapping_neg();
    }
    (*(sync_dev)).version = (*(sub)).r#type;
    { if core::hint::unlikely((((((debug_mdl) & ((128 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (7 as i32), (4 as i32), ((b"cam_sync_subscribe_event\0".as_ptr()) as *const u8), (2568 as i32), ((b"Sync event verion type 0x%x\0".as_ptr()) as *const u8), (*(sync_dev)).version);
 };
}
 };
    return v4l2_event_subscribe(fh, sub, (((250 as i32)) as u32), (((((&raw mut (cam_sync_v4l2_ops))) as *mut v4l2_subscribed_event_ops)) as *const v4l2_subscribed_event_ops));
}

// source line 2573
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sync_unsubscribe_event(mut fh: *mut v4l2_fh, mut sub: *const v4l2_event_subscription) -> i32 {
    if (!((((((*(sub)).r#type) == ((((134217728 as i32)) as u32)))) || ((((*(sub)).r#type) == ((((134217729 as i32)) as u32))))))) {
        { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_unsubscribe_event\0".as_ptr()) as *const u8), (2578 as i32), ((b"Non supported event type 0x%x\0".as_ptr()) as *const u8), (*(sub)).r#type);
 };
        return ((22 as i32)).wrapping_neg();
    }
    return v4l2_event_unsubscribe(fh, sub);
}

// source line 2603
unsafe extern "C" fn cam_sync_media_controller_init(mut __loc_sync_dev: *mut sync_device, mut pdev: *mut platform_device) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_register_fail: {
        '__lbl_entity_fail: {
            ((*(__loc_sync_dev)).v4l2_dev).mdev = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((664u64), (3264 as u32), ((b"cam_sync_media_controller_init\0".as_ptr()) as *const u8), (2609 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((664u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((664u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut media_device);
            if (!(!(((*(__loc_sync_dev)).v4l2_dev).mdev).is_null())) {
                return ((12 as i32)).wrapping_neg();
            }
            media_device_init(((*(__loc_sync_dev)).v4l2_dev).mdev);
            sized_strscpy((((&raw mut (*(((*(__loc_sync_dev)).v4l2_dev).mdev)).model)) as *mut u8), ((b"cam_sync_device\0".as_ptr()) as *const u8), (32 as u64));
            (*(((*(__loc_sync_dev)).v4l2_dev).mdev)).dev = (((&raw mut (*(pdev)).dev)) as *mut device);
            rc = __media_device_register(((*(__loc_sync_dev)).v4l2_dev).mdev, (((&raw mut (__this_module))) as *mut module));
            if ((rc) < ((0 as i32))) {
                break '__lbl_register_fail;
            }
            rc = media_entity_pads_init((((&raw mut (*((*(__loc_sync_dev)).vdev)).entity)) as *mut media_entity), (0 as u16), (core::ptr::null_mut::<core::ffi::c_void>() as *mut media_pad));
            if ((rc) < ((0 as i32))) {
                break '__lbl_entity_fail;
            }
            return (0 as i32);
        } // label: entity_fail
        media_device_unregister(((*(__loc_sync_dev)).v4l2_dev).mdev);
    } // label: register_fail
    media_device_cleanup(((*(__loc_sync_dev)).v4l2_dev).mdev);
    return rc;
    0 as i32
}

// source line 2635
unsafe extern "C" fn cam_sync_media_controller_cleanup(mut __loc_sync_dev: *mut sync_device) {
    media_entity_cleanup((((&raw mut (*((*(__loc_sync_dev)).vdev)).entity)) as *mut media_entity));
    media_device_unregister(((*(__loc_sync_dev)).v4l2_dev).mdev);
    media_device_cleanup(((*(__loc_sync_dev)).v4l2_dev).mdev);
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((((*(__loc_sync_dev)).v4l2_dev).mdev) as *const core::ffi::c_void)); } } else { { kvfree(((((*(__loc_sync_dev)).v4l2_dev).mdev) as *const core::ffi::c_void)); } });
}

// source line 2643
unsafe extern "C" fn cam_sync_init_entity(mut __loc_sync_dev: *mut sync_device) {
    ((*((*(__loc_sync_dev)).vdev)).entity).function = (((65536 as i32)) as u32);
    ((*((*(__loc_sync_dev)).vdev)).entity).name = video_device_node_name((*(__loc_sync_dev)).vdev);
}

// source line 2665
unsafe extern "C" fn cam_sync_create_debugfs() -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut dbgfileptr: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    '__lbl_end: {
        dbgfileptr = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
        if (!(cam_debugfs_available())) {
            return (0 as i32);
        }
        rc = cam_debugfs_create_subdir(((b"sync\0".as_ptr()) as *const u8), (((&raw mut (dbgfileptr))) as *mut *mut dentry));
        if (rc) != 0 {
            { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_create_debugfs\0".as_ptr()) as *const u8), (2674 as i32), ((b"DebugFS could not create directory!\0".as_ptr()) as *const u8));
 };
            rc = ((2 as i32)).wrapping_neg();
            break '__lbl_end;
        }
        (*(sync_dev)).dentry = dbgfileptr;
        debugfs_create_bool(((b"trigger_cb_without_switch\0".as_ptr()) as *const u8), (((420 as i32)) as u16), (*(sync_dev)).dentry, (((&raw mut (trigger_cb_without_switch))) as *mut bool));
        debugfs_create_ulong(((b"cam_sync_monitor_mask\0".as_ptr()) as *const u8), (((420 as i32)) as u16), (*(sync_dev)).dentry, (((&raw mut (cam_sync_monitor_mask))) as *mut u64));
    } // label: end
    return rc;
    0 as i32
}

// source line 2773
unsafe extern "C" fn cam_sync_component_bind(mut dev: *mut device, mut master_dev: *mut device, mut data: *mut core::ffi::c_void) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut idx: i32 = 0 as i32;
    let mut pdev: *mut platform_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut platform_device);
    let mut ts_start: timespec64 = core::mem::zeroed::<timespec64>();
    let mut ts_end: timespec64 = core::mem::zeroed::<timespec64>();
    let mut microsec: i64 = 0 as i64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_vdev_fail: {
        '__lbl_mcinit_fail: {
            '__lbl_register_fail: {
                '__lbl_v4l2_fail: {
                    '__lbl_workq_destroy: {
                        '__lbl_dma_driver_deinit: {
                            pdev = { {
}
(((((((dev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut platform_device) };
                            microsec = (0 as i64);
                            ktime_get_real_ts64((((&raw mut (ts_start))) as *mut timespec64));
                            sync_dev = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((8664u64), (3264 as u32), ((b"cam_sync_component_bind\0".as_ptr()) as *const u8), (2782 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((8664u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((8664u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut sync_device);
                            if (!(!(sync_dev).is_null())) {
                                return ((12 as i32)).wrapping_neg();
                            }
                            (*(sync_dev)).sync_table = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = vzalloc_noprof((442368 as u64));
    {
    }
} else {
    _res__1 = vzalloc_noprof((442368 as u64));
}
_res__1 } }) as *mut sync_table_row);
                            if (!(!((*(sync_dev)).sync_table).is_null())) {
                                { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_component_bind\0".as_ptr()) as *const u8), (2788 as i32), ((b"Mem Allocation failed for sync table\0".as_ptr()) as *const u8));
 };
                                (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((sync_dev) as *const core::ffi::c_void)); } } else { { kvfree(((sync_dev) as *const core::ffi::c_void)); } });
                                return ((12 as i32)).wrapping_neg();
                            }
                            {
                                __mutex_init((((&raw mut (*(sync_dev)).table_lock)) as *mut mutex), ((b"&sync_dev->table_lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                            }
                            {
                                spinlock_check((((&raw mut (*(sync_dev)).cam_sync_eventq_lock)) as *mut spinlock));
                                (*((((&raw mut (*(sync_dev)).cam_sync_eventq_lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
                            }
                            {
                                idx = (0 as i32);
                                let mut __kf_first_1: bool = true;
                                '__kf_loop_1: loop {
                                    if __kf_first_1 { __kf_first_1 = false; } else { { let __old = idx; let __nv = (__old).wrapping_add(1); idx = __nv; __old }; }
                                    if !(((idx) < ((2048 as i32)))) { break '__kf_loop_1; }
                                    spinlock_check((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((idx) as isize))) as *mut spinlock));
                                    (*((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((idx) as isize))) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
                                }
                            }
                            (*(sync_dev)).vdev = video_device_alloc();
                            if (!(!((*(sync_dev)).vdev).is_null())) {
                                rc = ((12 as i32)).wrapping_neg();
                                break '__lbl_vdev_fail;
                            }
                            rc = cam_sync_media_controller_init(sync_dev, pdev);
                            if ((rc) < ((0 as i32))) {
                                break '__lbl_mcinit_fail;
                            }
                            (*((*(sync_dev)).vdev)).v4l2_dev = (((&raw mut (*(sync_dev)).v4l2_dev)) as *mut v4l2_device);
                            rc = v4l2_device_register((((&raw mut (*(pdev)).dev)) as *mut device), (*((*(sync_dev)).vdev)).v4l2_dev);
                            if ((rc) < ((0 as i32))) {
                                break '__lbl_register_fail;
                            }
                            sized_strscpy((((&raw mut (*((*(sync_dev)).vdev)).name)) as *mut u8), ((b"cam_sync\0".as_ptr()) as *const u8), (64 as u64));
                            (*((*(sync_dev)).vdev)).release = Some(video_device_release_empty);
                            (*((*(sync_dev)).vdev)).fops = (((((&raw mut (cam_sync_v4l2_fops))) as *mut v4l2_file_operations)) as *const v4l2_file_operations);
                            (*((*(sync_dev)).vdev)).ioctl_ops = (((&raw const (g_cam_sync_ioctl_ops))) as *const v4l2_ioctl_ops);
                            (*((*(sync_dev)).vdev)).minor = ((1 as i32)).wrapping_neg();
                            { let __lp = ((&raw mut (*((*(sync_dev)).vdev)).device_caps)) as *mut u32; let __old = *__lp; let __nv = (__old | ((((1 as i32)) as u32))); *__lp = __nv; __nv };
                            (*((*(sync_dev)).vdev)).vfl_type = (0 as u32);
                            rc = video_register_device((*(sync_dev)).vdev, (0 as u32), ((1 as i32)).wrapping_neg());
                            if ((rc) < ((0 as i32))) {
                                { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_component_bind\0".as_ptr()) as *const u8), (2827 as i32), ((b"video device registration failure rc = %d, name = %s, device_caps = %d\0".as_ptr()) as *const u8), rc, (((&raw mut (*((*(sync_dev)).vdev)).name)) as *mut u8), (*((*(sync_dev)).vdev)).device_caps);
 };
                                break '__lbl_v4l2_fail;
                            }
                            cam_sync_init_entity(sync_dev);
                            video_set_drvdata((*(sync_dev)).vdev, ((sync_dev) as *mut core::ffi::c_void));
                            bitmap_zero((((&raw mut (*(sync_dev)).bitmap)) as *mut u64), (((2048 as i32)) as u32));
                            set_bit((0 as i64), (((((&raw mut (*(sync_dev)).bitmap)) as *mut u64)) as *mut u64));
                            (*(sync_dev)).work_queue = { { let mut _res__3: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = alloc_workqueue_noprof(((b"HIPRIO_SYNC_WORK_QUEUE\0".as_ptr()) as *const u8), (((18 as i32)) as u32), (1 as i32));
    {
    }
} else {
    _res__3 = alloc_workqueue_noprof(((b"HIPRIO_SYNC_WORK_QUEUE\0".as_ptr()) as *const u8), (((18 as i32)) as u32), (1 as i32));
}
_res__3 } };
                            if (!(!((*(sync_dev)).work_queue).is_null())) {
                                { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_component_bind\0".as_ptr()) as *const u8), (2846 as i32), ((b"Error: high priority work queue creation failed\0".as_ptr()) as *const u8));
 };
                                rc = ((12 as i32)).wrapping_neg();
                                break '__lbl_v4l2_fail;
                            }
                            rc = cam_dma_fence_driver_init();
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_component_bind\0".as_ptr()) as *const u8), (2855 as i32), ((b"DMA fence driver initialization failed rc: %d\0".as_ptr()) as *const u8), rc);
 };
                                break '__lbl_workq_destroy;
                            }
                            trigger_cb_without_switch = ((0 as i32)) != 0;
                            cam_sync_monitor_mask = (0 as u64);
                            cam_sync_create_debugfs();
                            rc = cam_synx_obj_driver_init();
                            if (rc) != 0 {
                                { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_component_bind\0".as_ptr()) as *const u8), (2867 as i32), ((b"Synx obj driver initialization failed rc: %d\0".as_ptr()) as *const u8), rc);
 };
                                break '__lbl_dma_driver_deinit;
                            }
                            { if core::hint::unlikely((((((debug_mdl) & ((128 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (7 as i32), (4 as i32), ((b"cam_sync_component_bind\0".as_ptr()) as *const u8), (2877 as i32), ((b"Component bound successfully\0".as_ptr()) as *const u8));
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
                        } // label: dma_driver_deinit
                        cam_dma_fence_driver_deinit();
                    } // label: workq_destroy
                    destroy_workqueue((*(sync_dev)).work_queue);
                } // label: v4l2_fail
                v4l2_device_unregister((*((*(sync_dev)).vdev)).v4l2_dev);
            } // label: register_fail
            cam_sync_media_controller_cleanup(sync_dev);
        } // label: mcinit_fail
        video_unregister_device((*(sync_dev)).vdev);
        video_device_release((*(sync_dev)).vdev);
    } // label: vdev_fail
    vfree((((*(sync_dev)).sync_table) as *const core::ffi::c_void));
    mutex_destroy((((&raw mut (*(sync_dev)).table_lock)) as *mut mutex));
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((sync_dev) as *const core::ffi::c_void)); } } else { { kvfree(((sync_dev) as *const core::ffi::c_void)); } });
    return rc;
    0 as i32
}

// source line 2904
unsafe extern "C" fn cam_sync_component_unbind(mut dev: *mut device, mut master_dev: *mut device, mut data: *mut core::ffi::c_void) {
    let mut i: i32 = 0 as i32;
    v4l2_device_unregister((*((*(sync_dev)).vdev)).v4l2_dev);
    cam_sync_media_controller_cleanup(sync_dev);
    cam_synx_obj_driver_deinit();
    video_unregister_device((*(sync_dev)).vdev);
    video_device_release((*(sync_dev)).vdev);
    (*(sync_dev)).dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    cam_dma_fence_driver_deinit();
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((2048 as i32)))) { break '__kf_loop_1; }
            spinlock_check((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((i) as isize))) as *mut spinlock));
            (*((((((((&raw mut (*(sync_dev)).row_spinlocks)) as *mut spinlock)).wrapping_offset((i) as isize))) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
        }
    }
    vfree((((*(sync_dev)).sync_table) as *const core::ffi::c_void));
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((sync_dev) as *const core::ffi::c_void)); } } else { { kvfree(((sync_dev) as *const core::ffi::c_void)); } });
    sync_dev = (core::ptr::null_mut::<core::ffi::c_void>() as *mut sync_device);
}

// source line 2934
unsafe extern "C" fn cam_sync_probe(mut pdev: *mut platform_device) -> i32 {
    let mut rc: i32 = 0 as i32;
    { if core::hint::unlikely((((((debug_mdl) & ((128 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (7 as i32), (4 as i32), ((b"cam_sync_probe\0".as_ptr()) as *const u8), (2938 as i32), ((b"Adding Sync component\0".as_ptr()) as *const u8));
 };
}
 };
    rc = component_add((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (cam_sync_component_ops))) as *const component_ops));
    if (rc) != 0 {
        { cam_print_log((3 as i32), (7 as i32), (1 as i32), ((b"cam_sync_probe\0".as_ptr()) as *const u8), (2941 as i32), ((b"failed to add component rc: %d\0".as_ptr()) as *const u8), rc);
 };
    }
    return rc;
}

// source line 2946
unsafe extern "C" fn cam_sync_remove(mut pdev: *mut platform_device) {
    component_del((((&raw mut (*(pdev)).dev)) as *mut device), (((&raw const (cam_sync_component_ops))) as *const component_ops));
}

// source line 2969
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sync_init() -> i32 {
    return __platform_driver_register((((&raw mut (cam_sync_driver))) as *mut platform_driver), (((&raw mut (__this_module))) as *mut module), ((b"camera\0".as_ptr()) as *const u8));
}

// source line 2974
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_sync_exit() {
    platform_driver_unregister((((&raw mut (cam_sync_driver))) as *mut platform_driver));
}

