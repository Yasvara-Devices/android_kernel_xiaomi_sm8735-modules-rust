// ===========================================================================
// LAYER 1: Module Core Logic — cam_req_mgr_util
// Source: qcom/opensource/camera-kernel/drivers/cam_req_mgr/cam_req_mgr_util.c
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
    pub static mut hdl_tbl: *mut cam_req_mgr_util_hdl_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_util_hdl_tbl);
    pub static mut hdl_tbl_lock: spinlock = unsafe { { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init } };
}
use __globals::hdl_tbl;
use __globals::hdl_tbl_lock;

// source line 24
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_req_mgr_util_init() -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut bitmap_size: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut hdl_tbl_local: *mut cam_req_mgr_util_hdl_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_util_hdl_tbl);
    '__lbl_hdl_tbl_check_failed: {
        '__lbl_hdl_tbl_alloc_failed: {
            '__lbl_bitmap_alloc_fail: {
                rc = (0 as i32);
                if !(hdl_tbl).is_null() {
                    rc = ((22 as i32)).wrapping_neg();
                    { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_util_init\0".as_ptr()) as *const u8), (32 as i32), ((b"Hdl_tbl is already present\0".as_ptr()) as *const u8));
 };
                    break '__lbl_hdl_tbl_check_failed;
                }
                hdl_tbl_local = (((if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc((10256u64), (3264 as u32), ((b"cam_req_mgr_util_init\0".as_ptr()) as *const u8), (36 as i32)) } else { { { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = __kvmalloc_node_noprof((10256u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res = __kvmalloc_node_noprof((10256u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res } } })) as *mut cam_req_mgr_util_hdl_tbl);
                if (!(!(hdl_tbl_local).is_null())) {
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_hdl_tbl_alloc_failed;
                }
                bitmap_size = (((32 as u64)) as i32);
                (*(hdl_tbl_local)).bitmap = (if (((mem_trace_en) as i32)) != 0 { cam_mem_trace_alloc(((bitmap_size) as u64), (3264 as u32), ((b"cam_req_mgr_util_init\0".as_ptr()) as *const u8), (42 as i32)) } else { { { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = __kvmalloc_node_noprof(((bitmap_size) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
    {
    }
} else {
    _res__1 = __kvmalloc_node_noprof(((bitmap_size) as u64), (core::ptr::null_mut::<core::ffi::c_void>() as *mut [*mut kmem_cache; 14]), (((1 as i32)) as u64), (3520 as u32), ((1 as i32)).wrapping_neg());
}
_res__1 } } });
                if (!(!((*(hdl_tbl_local)).bitmap).is_null())) {
                    rc = ((12 as i32)).wrapping_neg();
                    break '__lbl_bitmap_alloc_fail;
                }
                (*(hdl_tbl_local)).bits = ((((bitmap_size).wrapping_mul((8 as i32)))) as u64);
                spin_lock_bh((((&raw mut (hdl_tbl_lock))) as *mut spinlock));
                if !(hdl_tbl).is_null() {
                    spin_unlock_bh((((&raw mut (hdl_tbl_lock))) as *mut spinlock));
                    rc = ((17 as i32)).wrapping_neg();
                    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(hdl_tbl_local)).bitmap) as *const core::ffi::c_void)); } } else { { kvfree((((*(hdl_tbl_local)).bitmap) as *const core::ffi::c_void)); } });
                    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((hdl_tbl_local) as *const core::ffi::c_void)); } } else { { kvfree(((hdl_tbl_local) as *const core::ffi::c_void)); } });
                    break '__lbl_hdl_tbl_check_failed;
                }
                hdl_tbl = hdl_tbl_local;
                spin_unlock_bh((((&raw mut (hdl_tbl_lock))) as *mut spinlock));
                return rc;
            } // label: bitmap_alloc_fail
            (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((hdl_tbl_local) as *const core::ffi::c_void)); } } else { { kvfree(((hdl_tbl_local) as *const core::ffi::c_void)); } });
            spin_lock_bh((((&raw mut (hdl_tbl_lock))) as *mut spinlock));
            hdl_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_util_hdl_tbl);
            spin_unlock_bh((((&raw mut (hdl_tbl_lock))) as *mut spinlock));
        } // label: hdl_tbl_alloc_failed
    } // label: hdl_tbl_check_failed
    return rc;
    0 as i32
}

// source line 72
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_req_mgr_util_deinit() -> i32 {
    spin_lock_bh((((&raw mut (hdl_tbl_lock))) as *mut spinlock));
    if (!(!(hdl_tbl).is_null())) {
        { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_util_deinit\0".as_ptr()) as *const u8), (76 as i32), ((b"Hdl tbl is NULL\0".as_ptr()) as *const u8));
 };
        spin_unlock_bh((((&raw mut (hdl_tbl_lock))) as *mut spinlock));
        return ((22 as i32)).wrapping_neg();
    }
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free((((*(hdl_tbl)).bitmap) as *const core::ffi::c_void)); } } else { { kvfree((((*(hdl_tbl)).bitmap) as *const core::ffi::c_void)); } });
    (*(hdl_tbl)).bitmap = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (if (((mem_trace_en) as i32)) != 0 { { cam_mem_trace_free(((hdl_tbl) as *const core::ffi::c_void)); } } else { { kvfree(((hdl_tbl) as *const core::ffi::c_void)); } });
    hdl_tbl = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_util_hdl_tbl);
    spin_unlock_bh((((&raw mut (hdl_tbl_lock))) as *mut spinlock));
    return (0 as i32);
}

// source line 90
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_handle_validate(mut session_hdl: i32, mut handle: i32) -> i32 {
    let mut idx: i32 = 0 as i32;
    let mut rc: i32 = 0 as i32;
    '__lbl_out: {
        rc = (0 as i32);
        spin_lock_bh((((&raw mut (hdl_tbl_lock))) as *mut spinlock));
        if (!(!(hdl_tbl).is_null())) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_handle_validate\0".as_ptr()) as *const u8), (96 as i32), ((b"Hdl tbl is NULL\0".as_ptr()) as *const u8));
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        idx = ((handle) & ((255 as i32)));
        if ((((idx) < ((0 as i32)))) || (((idx) >= ((256 as i32))))) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_handle_validate\0".as_ptr()) as *const u8), (103 as i32), ((b"Invalid index:%d for handle: 0x%x\0".as_ptr()) as *const u8), idx, handle);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        if ((((*((((&raw mut (*(hdl_tbl)).hdl)) as *mut handle)).wrapping_offset((idx) as isize))).state) != ((((1 as i32)) as u32))) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_handle_validate\0".as_ptr()) as *const u8), (109 as i32), ((b"Invalid state:%d\0".as_ptr()) as *const u8), ((*((((&raw mut (*(hdl_tbl)).hdl)) as *mut handle)).wrapping_offset((idx) as isize))).state);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
        if ((((((*((((&raw mut (*(hdl_tbl)).hdl)) as *mut handle)).wrapping_offset((idx) as isize))).session_hdl) != (session_hdl))) || (((((*((((&raw mut (*(hdl_tbl)).hdl)) as *mut handle)).wrapping_offset((idx) as isize))).hdl_value) != (((handle) as u32))))) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_handle_validate\0".as_ptr()) as *const u8), (118 as i32), ((b"Exp ses_hdl: 0x%x ses_hdl: 0x%x Exp hdl: 0x%x hdl: 0x%x\0".as_ptr()) as *const u8), ((*((((&raw mut (*(hdl_tbl)).hdl)) as *mut handle)).wrapping_offset((idx) as isize))).session_hdl, session_hdl, ((*((((&raw mut (*(hdl_tbl)).hdl)) as *mut handle)).wrapping_offset((idx) as isize))).hdl_value, handle);
 };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_out;
        }
    } // label: out
    spin_unlock_bh((((&raw mut (hdl_tbl_lock))) as *mut spinlock));
    return rc;
    0 as i32
}

// source line 128
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_req_mgr_util_free_hdls() -> i32 {
    let mut i: i32 = (0 as i32);
    spin_lock_bh((((&raw mut (hdl_tbl_lock))) as *mut spinlock));
    if (!(!(hdl_tbl).is_null())) {
        { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_req_mgr_util_free_hdls\0".as_ptr()) as *const u8), (134 as i32), ((b"Hdl tbl is NULL\0".as_ptr()) as *const u8));
 };
        spin_unlock_bh((((&raw mut (hdl_tbl_lock))) as *mut spinlock));
        return ((22 as i32)).wrapping_neg();
    }
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((256 as i32)))) { break '__kf_loop_1; }
            if ((((*((((&raw mut (*(hdl_tbl)).hdl)) as *mut handle)).wrapping_offset((i) as isize))).state) == ((((1 as i32)) as u32))) {
                { cam_print_log((3 as i32), (4 as i32), (2 as i32), ((b"cam_req_mgr_util_free_hdls\0".as_ptr()) as *const u8), (143 as i32), ((b"Dev handle = %x session_handle = %x\0".as_ptr()) as *const u8), ((*((((&raw mut (*(hdl_tbl)).hdl)) as *mut handle)).wrapping_offset((i) as isize))).hdl_value, ((*((((&raw mut (*(hdl_tbl)).hdl)) as *mut handle)).wrapping_offset((i) as isize))).session_hdl);
 };
                ((*((((&raw mut (*(hdl_tbl)).hdl)) as *mut handle)).wrapping_offset((i) as isize))).state = (0 as u32);
                clear_bit(((i) as i64), (((*(hdl_tbl)).bitmap) as *mut u64));
            }
        }
    }
    bitmap_zero((((*(hdl_tbl)).bitmap) as *mut u64), (((256 as i32)) as u32));
    spin_unlock_bh((((&raw mut (hdl_tbl_lock))) as *mut spinlock));
    return (0 as i32);
}

// source line 154
unsafe extern "C" fn cam_get_free_handle_index() -> i32 {
    let mut idx: i32 = ((find_first_zero_bit((((*(hdl_tbl)).bitmap) as *const u64), (*(hdl_tbl)).bits)) as i32);
    if ((((idx) >= ((256 as i32)))) || (((idx) < ((0 as i32))))) {
        { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_get_free_handle_index\0".as_ptr()) as *const u8), (161 as i32), ((b"No free index found idx: %d\0".as_ptr()) as *const u8), idx);
 };
        return ((63 as i32)).wrapping_neg();
    }
    set_bit(((idx) as i64), (((*(hdl_tbl)).bitmap) as *mut u64));
    return idx;
}

// source line 170
unsafe extern "C" fn cam_dump_tbl_info() {
    let mut i: i32 = 0 as i32;
    {
        i = (0 as i32);
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
            if !(((i) < ((256 as i32)))) { break '__kf_loop_1; }
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (5 as i32);
__init.burst = (256 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_dump_tbl_info\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (4 as i32), (3 as i32), ((b"cam_dump_tbl_info\0".as_ptr()) as *const u8), (179 as i32), ((b"session_hdl=%x hdl_value=%x type=%d state=%d dev_id=%lld\0".as_ptr()) as *const u8), ((*((((&raw mut (*(hdl_tbl)).hdl)) as *mut handle)).wrapping_offset((i) as isize))).session_hdl, ((*((((&raw mut (*(hdl_tbl)).hdl)) as *mut handle)).wrapping_offset((i) as isize))).hdl_value, ((*((((&raw mut (*(hdl_tbl)).hdl)) as *mut handle)).wrapping_offset((i) as isize))).r#type, ((*((((&raw mut (*(hdl_tbl)).hdl)) as *mut handle)).wrapping_offset((i) as isize))).state, ((*((((&raw mut (*(hdl_tbl)).hdl)) as *mut handle)).wrapping_offset((i) as isize))).dev_id);
 };
 };
        }
    }
}

// source line 182
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_create_session_hdl(mut r#priv: *mut core::ffi::c_void) -> i32 {
    let mut idx: i32 = 0 as i32;
    let mut rand: i32 = (0 as i32);
    let mut handle: i32 = (0 as i32);
    spin_lock_bh((((&raw mut (hdl_tbl_lock))) as *mut spinlock));
    if (!(!(hdl_tbl).is_null())) {
        { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_create_session_hdl\0".as_ptr()) as *const u8), (190 as i32), ((b"Hdl tbl is NULL\0".as_ptr()) as *const u8));
 };
        spin_unlock_bh((((&raw mut (hdl_tbl_lock))) as *mut spinlock));
        return ((22 as i32)).wrapping_neg();
    }
    idx = cam_get_free_handle_index();
    if ((idx) < ((0 as i32))) {
        { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_create_session_hdl\0".as_ptr()) as *const u8), (197 as i32), ((b"Unable to create session handle(idx = %d)\0".as_ptr()) as *const u8), idx);
 };
        cam_dump_tbl_info();
        spin_unlock_bh((((&raw mut (hdl_tbl_lock))) as *mut spinlock));
        return idx;
    }
    get_random_bytes((((((&raw mut (rand))) as *mut i32)) as *mut core::ffi::c_void), (((1 as i32)) as u64));
    handle = ((((((rand) << (((16 as i32)) as u32))) | ((512 as i32)))) | (idx));
    ((*((((&raw mut (*(hdl_tbl)).hdl)) as *mut handle)).wrapping_offset((idx) as isize))).session_hdl = handle;
    ((*((((&raw mut (*(hdl_tbl)).hdl)) as *mut handle)).wrapping_offset((idx) as isize))).hdl_value = ((handle) as u32);
    ((*((((&raw mut (*(hdl_tbl)).hdl)) as *mut handle)).wrapping_offset((idx) as isize))).r#type = (((2 as i32)) as u32);
    ((*((((&raw mut (*(hdl_tbl)).hdl)) as *mut handle)).wrapping_offset((idx) as isize))).state = (((1 as i32)) as u32);
    ((*((((&raw mut (*(hdl_tbl)).hdl)) as *mut handle)).wrapping_offset((idx) as isize))).r#priv = r#priv;
    ((*((((&raw mut (*(hdl_tbl)).hdl)) as *mut handle)).wrapping_offset((idx) as isize))).ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    ((*((((&raw mut (*(hdl_tbl)).hdl)) as *mut handle)).wrapping_offset((idx) as isize))).dev_id = (((4 as i32)) as u64);
    spin_unlock_bh((((&raw mut (hdl_tbl_lock))) as *mut spinlock));
    return handle;
}

// source line 217
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_create_device_hdl(mut hdl_data: *mut cam_create_dev_hdl) -> i32 {
    let mut idx: i32 = 0 as i32;
    let mut rand: i32 = (0 as i32);
    let mut handle: i32 = 0 as i32;
    let mut crm_active: bool = cam_req_mgr_is_open();
    if (!(crm_active)) {
        { cam_print_log((3 as i32), (8 as i32), (1 as i32), ((b"cam_create_device_hdl\0".as_ptr()) as *const u8), (226 as i32), ((b"CRM is not ACTIVE\0".as_ptr()) as *const u8));
 };
        return ((22 as i32)).wrapping_neg();
    }
    spin_lock_bh((((&raw mut (hdl_tbl_lock))) as *mut spinlock));
    if (!(!(hdl_tbl).is_null())) {
        { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_create_device_hdl\0".as_ptr()) as *const u8), (232 as i32), ((b"Hdl tbl is NULL\0".as_ptr()) as *const u8));
 };
        spin_unlock_bh((((&raw mut (hdl_tbl_lock))) as *mut spinlock));
        return ((22 as i32)).wrapping_neg();
    }
    idx = cam_get_free_handle_index();
    if ((idx) < ((0 as i32))) {
        { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_create_device_hdl\0".as_ptr()) as *const u8), (239 as i32), ((b"Unable to create device handle(idx= %d)\0".as_ptr()) as *const u8), idx);
 };
        cam_dump_tbl_info();
        spin_unlock_bh((((&raw mut (hdl_tbl_lock))) as *mut spinlock));
        return idx;
    }
    get_random_bytes((((((&raw mut (rand))) as *mut i32)) as *mut core::ffi::c_void), (((1 as i32)) as u64));
    handle = ((((((rand) << (((16 as i32)) as u32))) | ((256 as i32)))) | (idx));
    ((*((((&raw mut (*(hdl_tbl)).hdl)) as *mut handle)).wrapping_offset((idx) as isize))).session_hdl = (*(hdl_data)).session_hdl;
    ((*((((&raw mut (*(hdl_tbl)).hdl)) as *mut handle)).wrapping_offset((idx) as isize))).hdl_value = ((handle) as u32);
    ((*((((&raw mut (*(hdl_tbl)).hdl)) as *mut handle)).wrapping_offset((idx) as isize))).r#type = (((1 as i32)) as u32);
    ((*((((&raw mut (*(hdl_tbl)).hdl)) as *mut handle)).wrapping_offset((idx) as isize))).state = (((1 as i32)) as u32);
    ((*((((&raw mut (*(hdl_tbl)).hdl)) as *mut handle)).wrapping_offset((idx) as isize))).r#priv = (*(hdl_data)).r#priv;
    ((*((((&raw mut (*(hdl_tbl)).hdl)) as *mut handle)).wrapping_offset((idx) as isize))).ops = (*(hdl_data)).ops;
    ((*((((&raw mut (*(hdl_tbl)).hdl)) as *mut handle)).wrapping_offset((idx) as isize))).dev_id = (*(hdl_data)).dev_id;
    spin_unlock_bh((((&raw mut (hdl_tbl_lock))) as *mut spinlock));
    (0 as i32);
    return handle;
}

// source line 260
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_create_link_hdl(mut hdl_data: *mut cam_create_dev_hdl) -> i32 {
    let mut idx: i32 = 0 as i32;
    let mut rand: i32 = (0 as i32);
    let mut handle: i32 = 0 as i32;
    spin_lock_bh((((&raw mut (hdl_tbl_lock))) as *mut spinlock));
    if (!(!(hdl_tbl).is_null())) {
        { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_create_link_hdl\0".as_ptr()) as *const u8), (268 as i32), ((b"Hdl tbl is NULL\0".as_ptr()) as *const u8));
 };
        spin_unlock_bh((((&raw mut (hdl_tbl_lock))) as *mut spinlock));
        return ((22 as i32)).wrapping_neg();
    }
    idx = cam_get_free_handle_index();
    if ((idx) < ((0 as i32))) {
        { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_create_link_hdl\0".as_ptr()) as *const u8), (275 as i32), ((b"Unable to create link handle(idx = %d)\0".as_ptr()) as *const u8), idx);
 };
        cam_dump_tbl_info();
        spin_unlock_bh((((&raw mut (hdl_tbl_lock))) as *mut spinlock));
        return idx;
    }
    get_random_bytes((((((&raw mut (rand))) as *mut i32)) as *mut core::ffi::c_void), (((1 as i32)) as u64));
    handle = ((((((rand) << (((16 as i32)) as u32))) | ((768 as i32)))) | (idx));
    ((*((((&raw mut (*(hdl_tbl)).hdl)) as *mut handle)).wrapping_offset((idx) as isize))).session_hdl = (*(hdl_data)).session_hdl;
    ((*((((&raw mut (*(hdl_tbl)).hdl)) as *mut handle)).wrapping_offset((idx) as isize))).hdl_value = ((handle) as u32);
    ((*((((&raw mut (*(hdl_tbl)).hdl)) as *mut handle)).wrapping_offset((idx) as isize))).r#type = (((3 as i32)) as u32);
    ((*((((&raw mut (*(hdl_tbl)).hdl)) as *mut handle)).wrapping_offset((idx) as isize))).state = (((1 as i32)) as u32);
    ((*((((&raw mut (*(hdl_tbl)).hdl)) as *mut handle)).wrapping_offset((idx) as isize))).r#priv = (*(hdl_data)).r#priv;
    ((*((((&raw mut (*(hdl_tbl)).hdl)) as *mut handle)).wrapping_offset((idx) as isize))).ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    ((*((((&raw mut (*(hdl_tbl)).hdl)) as *mut handle)).wrapping_offset((idx) as isize))).dev_id = (*(hdl_data)).dev_id;
    spin_unlock_bh((((&raw mut (hdl_tbl_lock))) as *mut spinlock));
    { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_create_link_hdl\0".as_ptr()) as *const u8), (292 as i32), ((b"handle = %x\0".as_ptr()) as *const u8), handle);
 };
}
 };
    return handle;
}

// source line 296
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_get_priv(mut dev_hdl: i32, mut handle_type: i32) -> *mut core::ffi::c_void {
    let mut idx: i32 = 0 as i32;
    let mut r#type: i32 = 0 as i32;
    let mut r#priv: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_device_priv_fail: {
        spin_lock_bh((((&raw mut (hdl_tbl_lock))) as *mut spinlock));
        if (!(!(hdl_tbl).is_null())) {
            { static mut _rs: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs))) as *mut ratelimit_state), ((b"cam_get_priv\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (4 as i32), (1 as i32), ((b"cam_get_priv\0".as_ptr()) as *const u8), (304 as i32), ((b"Hdl tbl is NULL\0".as_ptr()) as *const u8));
 };
 };
            break '__lbl_device_priv_fail;
        }
        idx = ((dev_hdl) & ((255 as i32)));
        if ((idx) >= ((256 as i32))) {
            { static mut _rs__1: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs__1))) as *mut ratelimit_state), ((b"cam_get_priv\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (4 as i32), (1 as i32), ((b"cam_get_priv\0".as_ptr()) as *const u8), (310 as i32), ((b"Invalid idx:%d\0".as_ptr()) as *const u8), idx);
 };
 };
            break '__lbl_device_priv_fail;
        }
        if ((((*((((&raw mut (*(hdl_tbl)).hdl)) as *mut handle)).wrapping_offset((idx) as isize))).hdl_value) != (((dev_hdl) as u32))) {
            { static mut _rs__2: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs__2))) as *mut ratelimit_state), ((b"cam_get_priv\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (4 as i32), (1 as i32), ((b"cam_get_priv\0".as_ptr()) as *const u8), (316 as i32), ((b"Invalid hdl [%d] [%d]\0".as_ptr()) as *const u8), dev_hdl, ((*((((&raw mut (*(hdl_tbl)).hdl)) as *mut handle)).wrapping_offset((idx) as isize))).hdl_value);
 };
 };
            break '__lbl_device_priv_fail;
        }
        if ((((*((((&raw mut (*(hdl_tbl)).hdl)) as *mut handle)).wrapping_offset((idx) as isize))).state) != ((((1 as i32)) as u32))) {
            { static mut _rs__3: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs__3))) as *mut ratelimit_state), ((b"cam_get_priv\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (4 as i32), (1 as i32), ((b"cam_get_priv\0".as_ptr()) as *const u8), (322 as i32), ((b"Invalid state:%d\0".as_ptr()) as *const u8), ((*((((&raw mut (*(hdl_tbl)).hdl)) as *mut handle)).wrapping_offset((idx) as isize))).state);
 };
 };
            break '__lbl_device_priv_fail;
        }
        r#type = ((((dev_hdl) >> (((8 as i32)) as u32))) & ((15 as i32)));
        if ((r#type) != (handle_type)) {
            { static mut _rs__4: ratelimit_state = unsafe { { let mut __init: ratelimit_state = core::mem::zeroed();
__init.lock.raw_lock.val.counter = (0 as i32);
__init.interval = (1500 as i32);
__init.burst = (10 as i32);
__init.flags = (0 as u32);
__init } };
{ cam_print_log((if (___ratelimit((((&raw mut (_rs__4))) as *mut ratelimit_state), ((b"cam_get_priv\0".as_ptr()) as *const u8))) != 0 { (3 as i32) } else { (2 as i32) }), (4 as i32), (1 as i32), ((b"cam_get_priv\0".as_ptr()) as *const u8), (328 as i32), ((b"Invalid type:%d\0".as_ptr()) as *const u8), r#type);
 };
 };
            break '__lbl_device_priv_fail;
        }
        r#priv = ((*((((&raw mut (*(hdl_tbl)).hdl)) as *mut handle)).wrapping_offset((idx) as isize))).r#priv;
        spin_unlock_bh((((&raw mut (hdl_tbl_lock))) as *mut spinlock));
        return r#priv;
    } // label: device_priv_fail
    spin_unlock_bh((((&raw mut (hdl_tbl_lock))) as *mut spinlock));
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)
}

// source line 342
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_get_device_priv(mut dev_hdl: i32) -> *mut core::ffi::c_void {
    let mut r#priv: *mut core::ffi::c_void = cam_get_priv(dev_hdl, (1 as i32));
    return r#priv;
}

// source line 350
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_get_session_priv(mut dev_hdl: i32) -> *mut cam_req_mgr_core_session {
    let mut r#priv: *mut cam_req_mgr_core_session = ((cam_get_priv(dev_hdl, (2 as i32))) as *mut cam_req_mgr_core_session);
    return r#priv;
}

// source line 360
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_get_link_priv(mut dev_hdl: i32) -> *mut cam_req_mgr_core_link {
    let mut r#priv: *mut cam_req_mgr_core_link = ((cam_get_priv(dev_hdl, (3 as i32))) as *mut cam_req_mgr_core_link);
    return r#priv;
}

// source line 370
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_get_device_ops(mut dev_hdl: i32) -> *mut core::ffi::c_void {
    let mut idx: i32 = 0 as i32;
    let mut r#type: i32 = 0 as i32;
    let mut ops: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    '__lbl_device_ops_fail: {
        spin_lock_bh((((&raw mut (hdl_tbl_lock))) as *mut spinlock));
        if (!(!(hdl_tbl).is_null())) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_get_device_ops\0".as_ptr()) as *const u8), (378 as i32), ((b"Hdl tbl is NULL\0".as_ptr()) as *const u8));
 };
            break '__lbl_device_ops_fail;
        }
        idx = ((dev_hdl) & ((255 as i32)));
        if ((idx) >= ((256 as i32))) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_get_device_ops\0".as_ptr()) as *const u8), (384 as i32), ((b"Invalid idx\0".as_ptr()) as *const u8));
 };
            break '__lbl_device_ops_fail;
        }
        if ((((*((((&raw mut (*(hdl_tbl)).hdl)) as *mut handle)).wrapping_offset((idx) as isize))).state) != ((((1 as i32)) as u32))) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_get_device_ops\0".as_ptr()) as *const u8), (389 as i32), ((b"Invalid state\0".as_ptr()) as *const u8));
 };
            break '__lbl_device_ops_fail;
        }
        r#type = ((((dev_hdl) >> (((8 as i32)) as u32))) & ((15 as i32)));
        if (((((((1 as i32)) != (r#type))) && ((((2 as i32)) != (r#type))))) && ((((3 as i32)) != (r#type)))) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_get_device_ops\0".as_ptr()) as *const u8), (395 as i32), ((b"Invalid type\0".as_ptr()) as *const u8));
 };
            break '__lbl_device_ops_fail;
        }
        if ((((*((((&raw mut (*(hdl_tbl)).hdl)) as *mut handle)).wrapping_offset((idx) as isize))).hdl_value) != (((dev_hdl) as u32))) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_get_device_ops\0".as_ptr()) as *const u8), (400 as i32), ((b"Invalid hdl\0".as_ptr()) as *const u8));
 };
            break '__lbl_device_ops_fail;
        }
        ops = ((*((((&raw mut (*(hdl_tbl)).hdl)) as *mut handle)).wrapping_offset((idx) as isize))).ops;
        spin_unlock_bh((((&raw mut (hdl_tbl_lock))) as *mut spinlock));
        return ops;
    } // label: device_ops_fail
    spin_unlock_bh((((&raw mut (hdl_tbl_lock))) as *mut spinlock));
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)
}

// source line 414
unsafe extern "C" fn cam_destroy_hdl(mut dev_hdl: i32, mut dev_hdl_type: i32) -> i32 {
    let mut idx: i32 = 0 as i32;
    let mut r#type: i32 = 0 as i32;
    '__lbl_destroy_hdl_fail: {
        spin_lock_bh((((&raw mut (hdl_tbl_lock))) as *mut spinlock));
        if (!(!(hdl_tbl).is_null())) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_destroy_hdl\0".as_ptr()) as *const u8), (421 as i32), ((b"Hdl tbl is NULL\0".as_ptr()) as *const u8));
 };
            break '__lbl_destroy_hdl_fail;
        }
        idx = ((dev_hdl) & ((255 as i32)));
        if ((idx) >= ((256 as i32))) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_destroy_hdl\0".as_ptr()) as *const u8), (427 as i32), ((b"Invalid idx %d\0".as_ptr()) as *const u8), idx);
 };
            break '__lbl_destroy_hdl_fail;
        }
        if ((((*((((&raw mut (*(hdl_tbl)).hdl)) as *mut handle)).wrapping_offset((idx) as isize))).state) != ((((1 as i32)) as u32))) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_destroy_hdl\0".as_ptr()) as *const u8), (432 as i32), ((b"Invalid state\0".as_ptr()) as *const u8));
 };
            break '__lbl_destroy_hdl_fail;
        }
        r#type = ((((dev_hdl) >> (((8 as i32)) as u32))) & ((15 as i32)));
        if ((r#type) != (dev_hdl_type)) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_destroy_hdl\0".as_ptr()) as *const u8), (438 as i32), ((b"Invalid type %d, %d\0".as_ptr()) as *const u8), r#type, dev_hdl_type);
 };
            break '__lbl_destroy_hdl_fail;
        }
        if ((((*((((&raw mut (*(hdl_tbl)).hdl)) as *mut handle)).wrapping_offset((idx) as isize))).hdl_value) != (((dev_hdl) as u32))) {
            { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"cam_destroy_hdl\0".as_ptr()) as *const u8), (443 as i32), ((b"Invalid hdl\0".as_ptr()) as *const u8));
 };
            break '__lbl_destroy_hdl_fail;
        }
        ((*((((&raw mut (*(hdl_tbl)).hdl)) as *mut handle)).wrapping_offset((idx) as isize))).state = (0 as u32);
        ((*((((&raw mut (*(hdl_tbl)).hdl)) as *mut handle)).wrapping_offset((idx) as isize))).ops = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        ((*((((&raw mut (*(hdl_tbl)).hdl)) as *mut handle)).wrapping_offset((idx) as isize))).r#priv = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
        clear_bit(((idx) as i64), (((*(hdl_tbl)).bitmap) as *mut u64));
        spin_unlock_bh((((&raw mut (hdl_tbl_lock))) as *mut spinlock));
        return (0 as i32);
    } // label: destroy_hdl_fail
    spin_unlock_bh((((&raw mut (hdl_tbl_lock))) as *mut spinlock));
    return ((22 as i32)).wrapping_neg();
    0 as i32
}

// source line 460
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_destroy_device_hdl(mut dev_hdl: i32) -> i32 {
    return cam_destroy_hdl(dev_hdl, (1 as i32));
}

// source line 465
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_destroy_link_hdl(mut dev_hdl: i32) -> i32 {
    { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"cam_destroy_link_hdl\0".as_ptr()) as *const u8), (467 as i32), ((b"handle = %x\0".as_ptr()) as *const u8), dev_hdl);
 };
}
 };
    return cam_destroy_hdl(dev_hdl, (3 as i32));
}

// source line 471
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cam_destroy_session_hdl(mut dev_hdl: i32) -> i32 {
    return cam_destroy_hdl(dev_hdl, (2 as i32));
}

