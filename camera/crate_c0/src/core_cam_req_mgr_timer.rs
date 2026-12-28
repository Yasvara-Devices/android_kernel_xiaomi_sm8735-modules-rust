// ===========================================================================
// LAYER 1: Module Core Logic — cam_req_mgr_timer
// Source: qcom/opensource/camera-kernel/drivers/cam_req_mgr/cam_req_mgr_timer.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

// source line 12
#[unsafe(no_mangle)]
pub unsafe extern "C" fn crm_timer_reset(mut crm_timer: *mut cam_req_mgr_timer) {
    if (!(!(crm_timer).is_null())) {
        return;
    }
    cam_common_modify_timer((((&raw mut (*(crm_timer)).sys_timer)) as *mut timer_list), (*(crm_timer)).expires);
}

// source line 21
#[unsafe(no_mangle)]
pub unsafe extern "C" fn crm_timer_callback(mut timer_data: *mut timer_list) {
    let mut timer: *mut cam_req_mgr_timer = { {
}
(((((((timer_data) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut cam_req_mgr_timer) };
    if (!(!(timer).is_null())) {
        { cam_print_log((3 as i32), (4 as i32), (1 as i32), ((b"crm_timer_callback\0".as_ptr()) as *const u8), (26 as i32), ((b"NULL timer\0".as_ptr()) as *const u8));
 };
        return;
    }
    { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"crm_timer_callback\0".as_ptr()) as *const u8), (29 as i32), ((b"timer %pK parent %pK\0".as_ptr()) as *const u8), timer, (*(timer)).parent);
 };
}
 };
    crm_timer_reset(timer);
}

// source line 33
#[unsafe(no_mangle)]
pub unsafe extern "C" fn crm_timer_modify(mut crm_timer: *mut cam_req_mgr_timer, mut expires: i32) {
    { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"crm_timer_modify\0".as_ptr()) as *const u8), (36 as i32), ((b"new time %d\0".as_ptr()) as *const u8), expires);
 };
}
 };
    if !(crm_timer).is_null() {
        (*(crm_timer)).expires = expires;
        crm_timer_reset(crm_timer);
    }
}

// source line 43
#[unsafe(no_mangle)]
pub unsafe extern "C" fn crm_timer_init(mut timer: *mut *mut cam_req_mgr_timer, mut expires: i32, mut parent: *mut core::ffi::c_void, mut timer_cb: Option<unsafe extern "C" fn(*mut timer_list)>) -> i32 {
    let mut ret: i32 = 0 as i32;
    let mut crm_timer: *mut cam_req_mgr_timer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_timer);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    '__lbl_end: {
        ret = (0 as i32);
        crm_timer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_timer);
        { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"crm_timer_init\0".as_ptr()) as *const u8), (49 as i32), ((b"init timer %d %pK\0".as_ptr()) as *const u8), expires, (*(timer)));
 };
}
 };
        if (((*(timer))) == ((core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_timer))) {
            if !(g_cam_req_mgr_timer_cachep).is_null() {
                crm_timer = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = kmem_cache_alloc_noprof(g_cam_req_mgr_timer_cachep, (3520 as u32));
    {
    }
} else {
    _res = kmem_cache_alloc_noprof(g_cam_req_mgr_timer_cachep, (3520 as u32));
}
_res } }) as *mut cam_req_mgr_timer);
                if (!(!(crm_timer).is_null())) {
                    ret = ((12 as i32)).wrapping_neg();
                    break '__lbl_end;
                }
            } else {
                ret = ((12 as i32)).wrapping_neg();
                break '__lbl_end;
            }
            if ((((match (timer_cb) { Some(__f) => __f as usize, None => 0usize }) as u64)) != ((0 as u64))) {
                (*(crm_timer)).timer_cb = timer_cb;
            } else {
                (*(crm_timer)).timer_cb = Some(crm_timer_callback);
            }
            (*(crm_timer)).expires = expires;
            (*(crm_timer)).parent = parent;
            timer_init_key((((&raw mut (*(crm_timer)).sys_timer)) as *mut timer_list), (*(crm_timer)).timer_cb, (0 as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
            crm_timer_reset(crm_timer);
            (*(timer)) = crm_timer;
        } else {
            { cam_print_log((3 as i32), (4 as i32), (2 as i32), ((b"crm_timer_init\0".as_ptr()) as *const u8), (77 as i32), ((b"Timer already exists!!\0".as_ptr()) as *const u8));
 };
            ret = ((22 as i32)).wrapping_neg();
        }
    } // label: end
    return ret;
    0 as i32
}

// source line 83
#[unsafe(no_mangle)]
pub unsafe extern "C" fn crm_timer_exit(mut crm_timer: *mut *mut cam_req_mgr_timer) {
    { if core::hint::unlikely((((((debug_mdl) & ((16 as u64)))) != 0) && ((((0 as u32)) >= (debug_priority))))) {
    { cam_print_log((3 as i32), (4 as i32), (4 as i32), ((b"crm_timer_exit\0".as_ptr()) as *const u8), (85 as i32), ((b"destroy timer %pK @ %pK\0".as_ptr()) as *const u8), (*(crm_timer)), crm_timer);
 };
}
 };
    if !((*(crm_timer))).is_null() {
        timer_delete_sync((((&raw mut (*((*(crm_timer)))).sys_timer)) as *mut timer_list));
        if !(g_cam_req_mgr_timer_cachep).is_null() {
            kmem_cache_free(g_cam_req_mgr_timer_cachep, (((*(crm_timer))) as *mut core::ffi::c_void));
        }
        (*(crm_timer)) = (core::ptr::null_mut::<core::ffi::c_void>() as *mut cam_req_mgr_timer);
    }
}

