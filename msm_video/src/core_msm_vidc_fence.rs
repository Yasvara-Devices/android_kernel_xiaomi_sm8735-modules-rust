// ===========================================================================
// LAYER 1: Module Core Logic — msm_vidc_fence
// Source: qcom/opensource/video-driver/driver/vidc/src/msm_vidc_fence.c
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
    pub static msm_vidc_dma_fence_ops: dma_fence_ops = unsafe { { let mut __init: dma_fence_ops = core::mem::zeroed();
__init.get_driver_name = Some(msm_vidc_dma_fence_get_driver_name);
__init.get_timeline_name = Some(msm_vidc_dma_fence_get_timeline_name);
__init.release = Some(msm_vidc_dma_fence_release);
__init } };
    pub static msm_dma_fence_ops: msm_vidc_fence_ops = unsafe { { let mut __init: msm_vidc_fence_ops = core::mem::zeroed();
__init.fence_create = Some(msm_vidc_fence_create);
__init.fence_destroy = Some(msm_vidc_fence_destroy);
__init.fence_signal = Some(msm_vidc_fence_signal);
__init.fence_create_fd = Some(msm_vidc_dma_fence_create_fd);
__init } };
}
use __globals::msm_vidc_dma_fence_ops;
use __globals::msm_dma_fence_ops;

// source line 12
unsafe extern "C" fn msm_vidc_dma_fence_get_driver_name(mut df: *mut dma_fence) -> *const u8 {
    let mut fence: *mut msm_vidc_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_fence);
    if !(df).is_null() {
        fence = { {
}
(((((((df) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_fence) };
        return (((((&raw mut (*(fence)).name)) as *mut u8)) as *const u8);
    }
    return ((b"msm_vidc_dma_fence_get_driver_name: invalid fence\0".as_ptr()) as *const u8);
}

// source line 23
unsafe extern "C" fn msm_vidc_dma_fence_get_timeline_name(mut df: *mut dma_fence) -> *const u8 {
    let mut fence: *mut msm_vidc_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_fence);
    if !(df).is_null() {
        fence = { {
}
(((((((df) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_fence) };
        return (((((&raw mut (*(fence)).name)) as *mut u8)) as *const u8);
    }
    return ((b"msm_vidc_dma_fence_get_timeline_name: invalid fence\0".as_ptr()) as *const u8);
}

// source line 34
unsafe extern "C" fn msm_vidc_dma_fence_release(mut df: *mut dma_fence) {
    let mut fence: *mut msm_vidc_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_fence);
    if !(df).is_null() {
        fence = { {
}
(((((((df) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((16 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_fence) };
        {
            if (((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: name %s\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_dma_fence_release\0".as_ptr()) as *const u8), (((&raw mut (*(fence)).name)) as *mut u8)) };
            }
        }
        vfree(((fence) as *const core::ffi::c_void));
    } else {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid fence\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_dma_fence_release\0".as_ptr()) as *const u8)) };
            }
        }
    }
}

// source line 53
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_fence_create(mut inst: *mut msm_vidc_inst) -> *mut msm_vidc_fence {
    let mut fence: *mut msm_vidc_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_fence);
    fence = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vzalloc_noprof((248u64));
    {
    }
} else {
    _res = vzalloc_noprof((248u64));
}
_res } }) as *mut msm_vidc_fence);
    if (!(!(fence).is_null())) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: allocation failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_fence_create\0".as_ptr()) as *const u8)) };
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_fence);
    }
    (*(fence)).fd = ((1 as i32)).wrapping_neg();
    {
        spinlock_check((((&raw mut (*(fence)).lock)) as *mut spinlock));
        (*((((&raw mut (*(fence)).lock)) as *mut spinlock))) = { let mut __init: spinlock = core::mem::zeroed();
__init.rlock.raw_lock.val.counter = (0 as i32);
__init };
    }
    dma_fence_init((((&raw mut (*(fence)).dma_fence)) as *mut dma_fence), (((&raw const (msm_vidc_dma_fence_ops))) as *const dma_fence_ops), (((&raw mut (*(fence)).lock)) as *mut spinlock), ((*(inst)).fence_context).ctx_num, { let __lp = ((&raw mut ((*(inst)).fence_context).seq_num)) as *mut u64; let __old = *__lp; let __nv = (__old).wrapping_add(1); *__lp = __nv; __nv });
    snprintf((((&raw mut (*(fence)).name)) as *mut u8), (128u64), ((b"%s: %llu\0".as_ptr()) as *const u8), (((&raw mut ((*(inst)).fence_context).name)) as *mut u8), ((*(inst)).fence_context).seq_num);
    if ((((*(inst)).fence_context).seq_num) >= ((((((2147483647 as u32)) as i32)) as u64))) {
        ((*(inst)).fence_context).seq_num = (0 as u64);
    }
    (*(fence)).fence_id = ((*(fence)).dma_fence).seqno;
    INIT_LIST_HEAD((((&raw mut (*(fence)).list)) as *mut list_head));
    list_add_tail((((&raw mut (*(fence)).list)) as *mut list_head), (((&raw mut (*(inst)).fence_list)) as *mut list_head));
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: created %s\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_fence_create\0".as_ptr()) as *const u8), (((&raw mut (*(fence)).name)) as *mut u8)) };
        }
    }
    return fence;
}

// source line 84
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_dma_fence_create_fd(mut inst: *mut msm_vidc_inst, mut fence: *mut msm_vidc_fence) -> i32 {
    let mut rc: i32 = 0 as i32;
    '__lbl_err_fd: {
        '__lbl_err_sync_file: {
            rc = (0 as i32);
            (*(fence)).fd = get_unused_fd_flags((0 as u32));
            if (((*(fence)).fd) < ((0 as i32))) {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: getting fd (%d) failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_dma_fence_create_fd\0".as_ptr()) as *const u8), (*(fence)).fd) };
                    }
                }
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_err_fd;
            }
            (*(fence)).sync_file = sync_file_create((((&raw mut (*(fence)).dma_fence)) as *mut dma_fence));
            if (!(!((*(fence)).sync_file).is_null())) {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: sync_file_create failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_dma_fence_create_fd\0".as_ptr()) as *const u8)) };
                    }
                }
                rc = ((22 as i32)).wrapping_neg();
                break '__lbl_err_sync_file;
            }
            fd_install((((*(fence)).fd) as u32), (*((*(fence)).sync_file)).file);
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: created fd %d for fence %s\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_dma_fence_create_fd\0".as_ptr()) as *const u8), (*(fence)).fd, (((&raw mut (*(fence)).name)) as *mut u8)) };
                }
            }
            return (0 as i32);
        } // label: err_sync_file
        put_unused_fd((((*(fence)).fd) as u32));
    } // label: err_fd
    return rc;
    0 as i32
}

// source line 116
unsafe extern "C" fn msm_vidc_get_dma_fence_from_id(mut inst: *mut msm_vidc_inst, mut fence_id: u64) -> *mut msm_vidc_fence {
    let mut fence: *mut msm_vidc_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_fence);
    let mut dummy_fence: *mut msm_vidc_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_fence);
    let mut found: bool = ((0 as i32)) != 0;
    {
        { { let __v: *mut msm_vidc_fence = { {
}
((((((((*((((&raw mut (*(inst)).fence_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_fence) }; fence = __v; __v }; { let __v: *mut msm_vidc_fence = { {
}
(((((((((*(fence)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_fence) }; dummy_fence = __v; __v } };
        let mut __kf_first_1: bool = true;
        '__kf_loop_1: loop {
            if __kf_first_1 { __kf_first_1 = false; } else { { { let __v: *mut msm_vidc_fence = dummy_fence; fence = __v; __v }; { let __v: *mut msm_vidc_fence = { {
}
(((((((((*(dummy_fence)).list).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((0 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_fence) }; dummy_fence = __v; __v } }; }
            if !((!((list_is_head((((((&raw mut (*(fence)).list)) as *mut list_head)) as *const list_head), (((((&raw mut (*(inst)).fence_list)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
            if (((*(fence)).fence_id) == (fence_id)) {
                found = ((1 as i32)) != 0;
                break '__kf_loop_1;
            }
        }
    }
    if (!(found)) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: no fence available for id: %llu\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_get_dma_fence_from_id\0".as_ptr()) as *const u8), fence_id) };
            }
        }
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_fence);
    }
    return fence;
}

// source line 137
unsafe extern "C" fn msm_vidc_fence_signal(mut inst: *mut msm_vidc_inst, mut fence_id: u64) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut fence: *mut msm_vidc_fence = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_fence);
    '__lbl_exit: {
        rc = (0 as i32);
        fence = msm_vidc_get_dma_fence_from_id(inst, fence_id);
        if (!(!(fence).is_null())) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: no fence available to signal with id: %llu\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_fence_signal\0".as_ptr()) as *const u8), fence_id) };
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: fence %s\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_fence_signal\0".as_ptr()) as *const u8), (((&raw mut (*(fence)).name)) as *mut u8)) };
            }
        }
        list_del_init((((&raw mut (*(fence)).list)) as *mut list_head));
        dma_fence_signal((((&raw mut (*(fence)).dma_fence)) as *mut dma_fence));
        dma_fence_put((((&raw mut (*(fence)).dma_fence)) as *mut dma_fence));
    } // label: exit
    return rc;
    0 as i32
}

// source line 159
unsafe extern "C" fn msm_vidc_fence_destroy(mut inst: *mut msm_vidc_inst, mut fence_id: u64) {
    let mut fence: *mut msm_vidc_fence = msm_vidc_get_dma_fence_from_id(inst, fence_id);
    if (!(!(fence).is_null())) {
        return;
    }
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: fence %s\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_fence_destroy\0".as_ptr()) as *const u8), (((&raw mut (*(fence)).name)) as *mut u8)) };
        }
    }
    list_del_init((((&raw mut (*(fence)).list)) as *mut list_head));
    dma_fence_set_error((((&raw mut (*(fence)).dma_fence)) as *mut dma_fence), ((22 as i32)).wrapping_neg());
    dma_fence_signal((((&raw mut (*(fence)).dma_fence)) as *mut dma_fence));
    dma_fence_put((((&raw mut (*(fence)).dma_fence)) as *mut dma_fence));
}

// source line 174
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_fence_init(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    ((*(inst)).fence_context).ctx_num = dma_fence_context_alloc((((1 as i32)) as u32));
    snprintf((((&raw mut ((*(inst)).fence_context).name)) as *mut u8), (128u64), ((b"msm_vidc_fence: %s: %llu\0".as_ptr()) as *const u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((*(inst)).fence_context).ctx_num);
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: %s\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_fence_init\0".as_ptr()) as *const u8), (((&raw mut ((*(inst)).fence_context).name)) as *mut u8)) };
        }
    }
    return rc;
}

// source line 187
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_fence_deinit(mut inst: *mut msm_vidc_inst) {
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: %s\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_fence_deinit\0".as_ptr()) as *const u8), (((&raw mut ((*(inst)).fence_context).name)) as *mut u8)) };
        }
    }
    ((*(inst)).fence_context).ctx_num = (0 as u64);
    snprintf((((&raw mut ((*(inst)).fence_context).name)) as *mut u8), (128u64), ((b"%s\0".as_ptr()) as *const u8), ((b"\0".as_ptr()) as *mut u8));
}

// source line 202
#[unsafe(no_mangle)]
pub unsafe extern "C" fn get_dma_fence_ops() -> *const msm_vidc_fence_ops {
    return (((&raw const (msm_dma_fence_ops))) as *const msm_vidc_fence_ops);
}

