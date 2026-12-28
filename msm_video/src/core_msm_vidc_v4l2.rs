// ===========================================================================
// LAYER 1: Module Core Logic — msm_vidc_v4l2
// Source: qcom/opensource/video-driver/driver/vidc/src/msm_vidc_v4l2.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_video_t16_trace_msm_v4l2_vidc_close"]
    fn trace_msm_v4l2_vidc_close(dummy: *mut u8, inst: *mut msm_vidc_inst);
    #[link_name = "__kabi_wrap_msm_video_t16_trace_msm_v4l2_vidc_open"]
    fn trace_msm_v4l2_vidc_open(dummy: *mut u8, inst: *mut msm_vidc_inst);
}

// source line 18
unsafe extern "C" fn get_vidc_inst(mut filp: *mut file, mut fh: *mut core::ffi::c_void) -> *mut msm_vidc_inst {
    if (((!(!(filp).is_null()))) || ((!(!((*(filp)).private_data).is_null())))) {
        return (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    }
    return { {
}
((((((*(filp)).private_data) as *mut u8).wrapping_offset((((1544 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) };
}

// source line 26
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_v4l2_poll(mut filp: *mut file, mut pt: *mut poll_table_struct) -> u32 {
    let mut poll: i32 = 0 as i32;
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    '__lbl_exit: {
        poll = (0 as i32);
        inst = get_vidc_inst(filp, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        inst = get_inst_ref(g_core, inst);
        if (!(!(inst).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid instance\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_poll\0".as_ptr()) as *const u8)) };
                }
            }
            return (((8 as i32)) as u32);
        }
        if is_session_error(inst) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: inst in error state\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_v4l2_poll\0".as_ptr()) as *const u8)) };
                }
            }
            poll = (8 as i32);
            break '__lbl_exit;
        }
        poll = msm_vidc_poll(((((inst) as *mut core::ffi::c_void)) as *mut msm_vidc_inst), filp, pt);
        if (poll) != 0 {
            break '__lbl_exit;
        }
    } // label: exit
    put_inst(inst);
    return ((poll) as u32);
    0 as u32
}

// source line 50
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_v4l2_open(mut filp: *mut file) -> i32 {
    let mut vdev: *mut video_device = video_devdata(filp);
    let mut vid_dev: *mut msm_video_device = { {
}
(((((((vdev) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((8 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_video_device) };
    let mut core: *mut msm_vidc_core = ((video_drvdata(filp)) as *mut msm_vidc_core);
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    trace_msm_v4l2_vidc_open(((b"START\0".as_ptr()) as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst));
    inst = ((msm_vidc_open(core, (*(vid_dev)).r#type)) as *mut msm_vidc_inst);
    if (!(!(inst).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: Failed to create instance, type = %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), (*(vid_dev)).r#type) };
            }
        }
        trace_msm_v4l2_vidc_open(((b"END\0".as_ptr()) as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst));
        return ((12 as i32)).wrapping_neg();
    }
    (*(inst)).filp = filp;
    v4l2_fh_add((((&raw mut (*(inst)).fh)) as *mut v4l2_fh), filp);
    trace_msm_v4l2_vidc_open(((b"END\0".as_ptr()) as *mut u8), inst);
    return (0 as i32);
}

// source line 72
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_v4l2_close(mut filp: *mut file) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut inst: *mut msm_vidc_inst = get_vidc_inst(filp, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
    if (!(!(inst).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid instance\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_close\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    trace_msm_v4l2_vidc_close(((b"START\0".as_ptr()) as *mut u8), inst);
    rc = msm_vidc_close(inst);
    (*(filp)).private_data = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    trace_msm_v4l2_vidc_close(((b"END\0".as_ptr()) as *mut u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst));
    return rc;
}

// source line 91
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_v4l2_querycap(mut filp: *mut file, mut fh: *mut core::ffi::c_void, mut cap: *mut v4l2_capability) -> i32 {
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut rc: i32 = 0 as i32;
    '__lbl_unlock: {
        inst = get_vidc_inst(filp, fh);
        rc = (0 as i32);
        if (!(!(cap).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_querycap\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        inst = get_inst_ref(g_core, inst);
        if (!(!(inst).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid instance\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_querycap\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        client_lock(inst, ((b"msm_v4l2_querycap\0".as_ptr()) as *const u8));
        inst_lock(inst, ((b"msm_v4l2_querycap\0".as_ptr()) as *const u8));
        if is_session_error(inst) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: inst in error state\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_v4l2_querycap\0".as_ptr()) as *const u8)) };
                }
            }
            rc = ((16 as i32)).wrapping_neg();
            break '__lbl_unlock;
        }
        rc = msm_vidc_querycap(((((inst) as *mut core::ffi::c_void)) as *mut msm_vidc_inst), cap);
        if (rc) != 0 {
            break '__lbl_unlock;
        }
    } // label: unlock
    inst_unlock(inst, ((b"msm_v4l2_querycap\0".as_ptr()) as *const u8));
    client_unlock(inst, ((b"msm_v4l2_querycap\0".as_ptr()) as *const u8));
    put_inst(inst);
    return rc;
    0 as i32
}

// source line 126
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_v4l2_enum_fmt(mut filp: *mut file, mut fh: *mut core::ffi::c_void, mut f: *mut v4l2_fmtdesc) -> i32 {
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut rc: i32 = 0 as i32;
    '__lbl_unlock: {
        inst = get_vidc_inst(filp, fh);
        rc = (0 as i32);
        if (!(!(f).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_enum_fmt\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        inst = get_inst_ref(g_core, inst);
        if (!(!(inst).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid instance\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_enum_fmt\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        client_lock(inst, ((b"msm_v4l2_enum_fmt\0".as_ptr()) as *const u8));
        inst_lock(inst, ((b"msm_v4l2_enum_fmt\0".as_ptr()) as *const u8));
        if is_session_error(inst) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: inst in error state\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_v4l2_enum_fmt\0".as_ptr()) as *const u8)) };
                }
            }
            rc = ((16 as i32)).wrapping_neg();
            break '__lbl_unlock;
        }
        rc = msm_vidc_enum_fmt(((((inst) as *mut core::ffi::c_void)) as *mut msm_vidc_inst), f);
        if (rc) != 0 {
            break '__lbl_unlock;
        }
    } // label: unlock
    inst_unlock(inst, ((b"msm_v4l2_enum_fmt\0".as_ptr()) as *const u8));
    client_unlock(inst, ((b"msm_v4l2_enum_fmt\0".as_ptr()) as *const u8));
    put_inst(inst);
    return rc;
    0 as i32
}

// source line 161
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_v4l2_try_fmt(mut filp: *mut file, mut fh: *mut core::ffi::c_void, mut f: *mut v4l2_format) -> i32 {
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut rc: i32 = 0 as i32;
    '__lbl_unlock: {
        inst = get_vidc_inst(filp, fh);
        rc = (0 as i32);
        if (!(!(f).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_try_fmt\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        inst = get_inst_ref(g_core, inst);
        if (!(!(inst).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid instance\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_try_fmt\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        client_lock(inst, ((b"msm_v4l2_try_fmt\0".as_ptr()) as *const u8));
        inst_lock(inst, ((b"msm_v4l2_try_fmt\0".as_ptr()) as *const u8));
        if is_session_error(inst) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: inst in error state\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_v4l2_try_fmt\0".as_ptr()) as *const u8)) };
                }
            }
            rc = ((16 as i32)).wrapping_neg();
            break '__lbl_unlock;
        }
        rc = (((*(inst)).event_handle).unwrap_unchecked())(inst, (0 as u32), ((f) as *mut core::ffi::c_void));
        if (rc) != 0 {
            break '__lbl_unlock;
        }
    } // label: unlock
    inst_unlock(inst, ((b"msm_v4l2_try_fmt\0".as_ptr()) as *const u8));
    client_unlock(inst, ((b"msm_v4l2_try_fmt\0".as_ptr()) as *const u8));
    put_inst(inst);
    return rc;
    0 as i32
}

// source line 195
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_v4l2_s_fmt(mut filp: *mut file, mut fh: *mut core::ffi::c_void, mut f: *mut v4l2_format) -> i32 {
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut rc: i32 = 0 as i32;
    '__lbl_unlock: {
        inst = get_vidc_inst(filp, fh);
        rc = (0 as i32);
        if (!(!(f).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_s_fmt\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        inst = get_inst_ref(g_core, inst);
        if (!(!(inst).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid instance\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_s_fmt\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        client_lock(inst, ((b"msm_v4l2_s_fmt\0".as_ptr()) as *const u8));
        inst_lock(inst, ((b"msm_v4l2_s_fmt\0".as_ptr()) as *const u8));
        if is_session_error(inst) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: inst in error state\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_v4l2_s_fmt\0".as_ptr()) as *const u8)) };
                }
            }
            rc = ((16 as i32)).wrapping_neg();
            break '__lbl_unlock;
        }
        rc = (((*(inst)).event_handle).unwrap_unchecked())(inst, (((1 as i32)) as u32), ((f) as *mut core::ffi::c_void));
        if (rc) != 0 {
            break '__lbl_unlock;
        }
    } // label: unlock
    inst_unlock(inst, ((b"msm_v4l2_s_fmt\0".as_ptr()) as *const u8));
    client_unlock(inst, ((b"msm_v4l2_s_fmt\0".as_ptr()) as *const u8));
    put_inst(inst);
    return rc;
    0 as i32
}

// source line 230
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_v4l2_g_fmt(mut filp: *mut file, mut fh: *mut core::ffi::c_void, mut f: *mut v4l2_format) -> i32 {
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut rc: i32 = 0 as i32;
    '__lbl_unlock: {
        inst = get_vidc_inst(filp, fh);
        rc = (0 as i32);
        if (!(!(f).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_g_fmt\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        inst = get_inst_ref(g_core, inst);
        if (!(!(inst).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid instance\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_g_fmt\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        client_lock(inst, ((b"msm_v4l2_g_fmt\0".as_ptr()) as *const u8));
        inst_lock(inst, ((b"msm_v4l2_g_fmt\0".as_ptr()) as *const u8));
        if is_session_error(inst) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: inst in error state\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_v4l2_g_fmt\0".as_ptr()) as *const u8)) };
                }
            }
            rc = ((16 as i32)).wrapping_neg();
            break '__lbl_unlock;
        }
        rc = msm_vidc_g_fmt(((((inst) as *mut core::ffi::c_void)) as *mut msm_vidc_inst), f);
        if (rc) != 0 {
            break '__lbl_unlock;
        }
    } // label: unlock
    inst_unlock(inst, ((b"msm_v4l2_g_fmt\0".as_ptr()) as *const u8));
    client_unlock(inst, ((b"msm_v4l2_g_fmt\0".as_ptr()) as *const u8));
    put_inst(inst);
    return rc;
    0 as i32
}

// source line 265
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_v4l2_s_selection(mut filp: *mut file, mut fh: *mut core::ffi::c_void, mut s: *mut v4l2_selection) -> i32 {
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut rc: i32 = 0 as i32;
    '__lbl_unlock: {
        inst = get_vidc_inst(filp, fh);
        rc = (0 as i32);
        if (!(!(s).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_s_selection\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        inst = get_inst_ref(g_core, inst);
        if (!(!(inst).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid instance\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_s_selection\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        client_lock(inst, ((b"msm_v4l2_s_selection\0".as_ptr()) as *const u8));
        inst_lock(inst, ((b"msm_v4l2_s_selection\0".as_ptr()) as *const u8));
        if is_session_error(inst) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: inst in error state\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_v4l2_s_selection\0".as_ptr()) as *const u8)) };
                }
            }
            rc = ((16 as i32)).wrapping_neg();
            break '__lbl_unlock;
        }
        rc = msm_vidc_s_selection(((((inst) as *mut core::ffi::c_void)) as *mut msm_vidc_inst), s);
        if (rc) != 0 {
            break '__lbl_unlock;
        }
    } // label: unlock
    inst_unlock(inst, ((b"msm_v4l2_s_selection\0".as_ptr()) as *const u8));
    client_unlock(inst, ((b"msm_v4l2_s_selection\0".as_ptr()) as *const u8));
    put_inst(inst);
    return rc;
    0 as i32
}

// source line 300
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_v4l2_g_selection(mut filp: *mut file, mut fh: *mut core::ffi::c_void, mut s: *mut v4l2_selection) -> i32 {
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut rc: i32 = 0 as i32;
    '__lbl_unlock: {
        inst = get_vidc_inst(filp, fh);
        rc = (0 as i32);
        if (!(!(s).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_g_selection\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        inst = get_inst_ref(g_core, inst);
        if (!(!(inst).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid instance\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_g_selection\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        client_lock(inst, ((b"msm_v4l2_g_selection\0".as_ptr()) as *const u8));
        inst_lock(inst, ((b"msm_v4l2_g_selection\0".as_ptr()) as *const u8));
        if is_session_error(inst) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: inst in error state\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_v4l2_g_selection\0".as_ptr()) as *const u8)) };
                }
            }
            rc = ((16 as i32)).wrapping_neg();
            break '__lbl_unlock;
        }
        rc = msm_vidc_g_selection(((((inst) as *mut core::ffi::c_void)) as *mut msm_vidc_inst), s);
        if (rc) != 0 {
            break '__lbl_unlock;
        }
    } // label: unlock
    inst_unlock(inst, ((b"msm_v4l2_g_selection\0".as_ptr()) as *const u8));
    client_unlock(inst, ((b"msm_v4l2_g_selection\0".as_ptr()) as *const u8));
    put_inst(inst);
    return rc;
    0 as i32
}

// source line 335
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_v4l2_s_parm(mut filp: *mut file, mut fh: *mut core::ffi::c_void, mut a: *mut v4l2_streamparm) -> i32 {
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut rc: i32 = 0 as i32;
    '__lbl_unlock: {
        inst = get_vidc_inst(filp, fh);
        rc = (0 as i32);
        if (!(!(a).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_s_parm\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        inst = get_inst_ref(g_core, inst);
        if (!(!(inst).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid instance\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_s_parm\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        client_lock(inst, ((b"msm_v4l2_s_parm\0".as_ptr()) as *const u8));
        inst_lock(inst, ((b"msm_v4l2_s_parm\0".as_ptr()) as *const u8));
        if is_session_error(inst) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: inst in error state\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_v4l2_s_parm\0".as_ptr()) as *const u8)) };
                }
            }
            rc = ((16 as i32)).wrapping_neg();
            break '__lbl_unlock;
        }
        rc = msm_vidc_s_param(((((inst) as *mut core::ffi::c_void)) as *mut msm_vidc_inst), a);
        if (rc) != 0 {
            break '__lbl_unlock;
        }
    } // label: unlock
    inst_unlock(inst, ((b"msm_v4l2_s_parm\0".as_ptr()) as *const u8));
    client_unlock(inst, ((b"msm_v4l2_s_parm\0".as_ptr()) as *const u8));
    put_inst(inst);
    return rc;
    0 as i32
}

// source line 370
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_v4l2_g_parm(mut filp: *mut file, mut fh: *mut core::ffi::c_void, mut a: *mut v4l2_streamparm) -> i32 {
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut rc: i32 = 0 as i32;
    '__lbl_unlock: {
        inst = get_vidc_inst(filp, fh);
        rc = (0 as i32);
        if (!(!(a).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_g_parm\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        inst = get_inst_ref(g_core, inst);
        if (!(!(inst).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid instance\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_g_parm\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        client_lock(inst, ((b"msm_v4l2_g_parm\0".as_ptr()) as *const u8));
        inst_lock(inst, ((b"msm_v4l2_g_parm\0".as_ptr()) as *const u8));
        if is_session_error(inst) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: inst in error state\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_v4l2_g_parm\0".as_ptr()) as *const u8)) };
                }
            }
            rc = ((16 as i32)).wrapping_neg();
            break '__lbl_unlock;
        }
        rc = msm_vidc_g_param(((((inst) as *mut core::ffi::c_void)) as *mut msm_vidc_inst), a);
        if (rc) != 0 {
            break '__lbl_unlock;
        }
    } // label: unlock
    inst_unlock(inst, ((b"msm_v4l2_g_parm\0".as_ptr()) as *const u8));
    client_unlock(inst, ((b"msm_v4l2_g_parm\0".as_ptr()) as *const u8));
    put_inst(inst);
    return rc;
    0 as i32
}

// source line 405
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_v4l2_reqbufs(mut filp: *mut file, mut fh: *mut core::ffi::c_void, mut b: *mut v4l2_requestbuffers) -> i32 {
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut rc: i32 = 0 as i32;
    '__lbl_unlock: {
        inst = get_vidc_inst(filp, fh);
        rc = (0 as i32);
        if (!(!(b).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_reqbufs\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        inst = get_inst_ref(g_core, inst);
        if (!(!(inst).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid instance\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_reqbufs\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        client_lock(inst, ((b"msm_v4l2_reqbufs\0".as_ptr()) as *const u8));
        inst_lock(inst, ((b"msm_v4l2_reqbufs\0".as_ptr()) as *const u8));
        if is_session_error(inst) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: inst in error state\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_v4l2_reqbufs\0".as_ptr()) as *const u8)) };
                }
            }
            rc = ((16 as i32)).wrapping_neg();
            break '__lbl_unlock;
        }
        rc = (((*(inst)).event_handle).unwrap_unchecked())(inst, (((2 as i32)) as u32), ((b) as *mut core::ffi::c_void));
        if (rc) != 0 {
            break '__lbl_unlock;
        }
    } // label: unlock
    inst_unlock(inst, ((b"msm_v4l2_reqbufs\0".as_ptr()) as *const u8));
    client_unlock(inst, ((b"msm_v4l2_reqbufs\0".as_ptr()) as *const u8));
    put_inst(inst);
    return rc;
    0 as i32
}

// source line 440
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_v4l2_querybuf(mut filp: *mut file, mut fh: *mut core::ffi::c_void, mut b: *mut v4l2_buffer) -> i32 {
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut rc: i32 = 0 as i32;
    '__lbl_unlock: {
        inst = get_vidc_inst(filp, fh);
        rc = (0 as i32);
        if (!(!(b).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_querybuf\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        inst = get_inst_ref(g_core, inst);
        if (!(!(inst).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid instance\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_querybuf\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        client_lock(inst, ((b"msm_v4l2_querybuf\0".as_ptr()) as *const u8));
        inst_lock(inst, ((b"msm_v4l2_querybuf\0".as_ptr()) as *const u8));
        if is_session_error(inst) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: inst in error state\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_v4l2_querybuf\0".as_ptr()) as *const u8)) };
                }
            }
            rc = ((16 as i32)).wrapping_neg();
            break '__lbl_unlock;
        }
        rc = msm_vidc_querybuf(((((inst) as *mut core::ffi::c_void)) as *mut msm_vidc_inst), b);
        if (rc) != 0 {
            break '__lbl_unlock;
        }
    } // label: unlock
    inst_unlock(inst, ((b"msm_v4l2_querybuf\0".as_ptr()) as *const u8));
    client_unlock(inst, ((b"msm_v4l2_querybuf\0".as_ptr()) as *const u8));
    put_inst(inst);
    return rc;
    0 as i32
}

// source line 475
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_v4l2_create_bufs(mut filp: *mut file, mut fh: *mut core::ffi::c_void, mut b: *mut v4l2_create_buffers) -> i32 {
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut rc: i32 = 0 as i32;
    '__lbl_unlock: {
        inst = get_vidc_inst(filp, fh);
        rc = (0 as i32);
        if (!(!(b).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_create_bufs\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        inst = get_inst_ref(g_core, inst);
        if (!(!(inst).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid instance\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_create_bufs\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        client_lock(inst, ((b"msm_v4l2_create_bufs\0".as_ptr()) as *const u8));
        inst_lock(inst, ((b"msm_v4l2_create_bufs\0".as_ptr()) as *const u8));
        if is_session_error(inst) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: inst in error state\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_v4l2_create_bufs\0".as_ptr()) as *const u8)) };
                }
            }
            rc = ((16 as i32)).wrapping_neg();
            break '__lbl_unlock;
        }
        rc = msm_vidc_create_bufs(((((inst) as *mut core::ffi::c_void)) as *mut msm_vidc_inst), b);
        if (rc) != 0 {
            break '__lbl_unlock;
        }
    } // label: unlock
    inst_unlock(inst, ((b"msm_v4l2_create_bufs\0".as_ptr()) as *const u8));
    client_unlock(inst, ((b"msm_v4l2_create_bufs\0".as_ptr()) as *const u8));
    put_inst(inst);
    return rc;
    0 as i32
}

// source line 510
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_v4l2_prepare_buf(mut filp: *mut file, mut fh: *mut core::ffi::c_void, mut b: *mut v4l2_buffer) -> i32 {
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut vdev: *mut video_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut video_device);
    let mut rc: i32 = 0 as i32;
    '__lbl_unlock: {
        inst = get_vidc_inst(filp, fh);
        vdev = video_devdata(filp);
        rc = (0 as i32);
        if (!(!(b).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_prepare_buf\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        inst = get_inst_ref(g_core, inst);
        if (!(!(inst).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid instance\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_prepare_buf\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        client_lock(inst, ((b"msm_v4l2_prepare_buf\0".as_ptr()) as *const u8));
        inst_lock(inst, ((b"msm_v4l2_prepare_buf\0".as_ptr()) as *const u8));
        if is_session_error(inst) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: inst in error state\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_v4l2_prepare_buf\0".as_ptr()) as *const u8)) };
                }
            }
            rc = ((16 as i32)).wrapping_neg();
            break '__lbl_unlock;
        }
        rc = msm_vidc_prepare_buf(((((inst) as *mut core::ffi::c_void)) as *mut msm_vidc_inst), (*((*(vdev)).v4l2_dev)).mdev, b);
        if (rc) != 0 {
            break '__lbl_unlock;
        }
    } // label: unlock
    inst_unlock(inst, ((b"msm_v4l2_prepare_buf\0".as_ptr()) as *const u8));
    client_unlock(inst, ((b"msm_v4l2_prepare_buf\0".as_ptr()) as *const u8));
    put_inst(inst);
    return rc;
    0 as i32
}

// source line 546
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_v4l2_qbuf(mut filp: *mut file, mut fh: *mut core::ffi::c_void, mut b: *mut v4l2_buffer) -> i32 {
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut vdev: *mut video_device = (core::ptr::null_mut::<core::ffi::c_void>() as *mut video_device);
    let mut rc: i32 = 0 as i32;
    '__lbl_exit: {
        inst = get_vidc_inst(filp, fh);
        vdev = video_devdata(filp);
        rc = (0 as i32);
        if (!(!(b).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_qbuf\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        inst = get_inst_ref(g_core, inst);
        if (!(!(inst).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid instance\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_qbuf\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        client_lock(inst, ((b"msm_v4l2_qbuf\0".as_ptr()) as *const u8));
        inst_lock(inst, ((b"msm_v4l2_qbuf\0".as_ptr()) as *const u8));
        if is_session_error(inst) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: inst in error state\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_v4l2_qbuf\0".as_ptr()) as *const u8)) };
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        rc = msm_vidc_qbuf(inst, (*((*(vdev)).v4l2_dev)).mdev, b);
        if (rc) != 0 {
            break '__lbl_exit;
        }
    } // label: exit
    inst_unlock(inst, ((b"msm_v4l2_qbuf\0".as_ptr()) as *const u8));
    client_unlock(inst, ((b"msm_v4l2_qbuf\0".as_ptr()) as *const u8));
    put_inst(inst);
    return rc;
    0 as i32
}

// source line 596
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_v4l2_dqbuf(mut filp: *mut file, mut fh: *mut core::ffi::c_void, mut b: *mut v4l2_buffer) -> i32 {
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut rc: i32 = 0 as i32;
    '__lbl_unlock: {
        inst = get_vidc_inst(filp, fh);
        rc = (0 as i32);
        if (!(!(b).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_dqbuf\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        inst = get_inst_ref(g_core, inst);
        if (!(!(inst).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid instance\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_dqbuf\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        client_lock(inst, ((b"msm_v4l2_dqbuf\0".as_ptr()) as *const u8));
        inst_lock(inst, ((b"msm_v4l2_dqbuf\0".as_ptr()) as *const u8));
        rc = msm_vidc_dqbuf(inst, b);
        if (rc) != 0 {
            break '__lbl_unlock;
        }
    } // label: unlock
    inst_unlock(inst, ((b"msm_v4l2_dqbuf\0".as_ptr()) as *const u8));
    client_unlock(inst, ((b"msm_v4l2_dqbuf\0".as_ptr()) as *const u8));
    put_inst(inst);
    return rc;
    0 as i32
}

// source line 626
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_v4l2_streamon(mut filp: *mut file, mut fh: *mut core::ffi::c_void, mut i: u32) -> i32 {
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut rc: i32 = 0 as i32;
    '__lbl_exit: {
        inst = get_vidc_inst(filp, fh);
        rc = (0 as i32);
        inst = get_inst_ref(g_core, inst);
        if (!(!(inst).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid instance\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_streamon\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        client_lock(inst, ((b"msm_v4l2_streamon\0".as_ptr()) as *const u8));
        inst_lock(inst, ((b"msm_v4l2_streamon\0".as_ptr()) as *const u8));
        if is_session_error(inst) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: inst in error state\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_v4l2_streamon\0".as_ptr()) as *const u8)) };
                }
            }
            rc = ((16 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        rc = msm_vidc_streamon(((((inst) as *mut core::ffi::c_void)) as *mut msm_vidc_inst), i);
        if (rc) != 0 {
            break '__lbl_exit;
        }
    } // label: exit
    inst_unlock(inst, ((b"msm_v4l2_streamon\0".as_ptr()) as *const u8));
    client_unlock(inst, ((b"msm_v4l2_streamon\0".as_ptr()) as *const u8));
    put_inst(inst);
    return rc;
    0 as i32
}

// source line 658
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_v4l2_streamoff(mut filp: *mut file, mut fh: *mut core::ffi::c_void, mut i: u32) -> i32 {
    let mut inst: *mut msm_vidc_inst = get_vidc_inst(filp, fh);
    let mut rc: i32 = (0 as i32);
    inst = get_inst_ref(g_core, inst);
    if (!(!(inst).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid instance\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_streamoff\0".as_ptr()) as *const u8)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    client_lock(inst, ((b"msm_v4l2_streamoff\0".as_ptr()) as *const u8));
    inst_lock(inst, ((b"msm_v4l2_streamoff\0".as_ptr()) as *const u8));
    rc = msm_vidc_streamoff(((((inst) as *mut core::ffi::c_void)) as *mut msm_vidc_inst), i);
    if (rc) != 0 {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: msm_vidc_stramoff failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_v4l2_streamoff\0".as_ptr()) as *const u8)) };
        }
    }
    inst_unlock(inst, ((b"msm_v4l2_streamoff\0".as_ptr()) as *const u8));
    client_unlock(inst, ((b"msm_v4l2_streamoff\0".as_ptr()) as *const u8));
    put_inst(inst);
    return rc;
}

// source line 683
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_v4l2_subscribe_event(mut fh: *mut v4l2_fh, mut sub: *const v4l2_event_subscription) -> i32 {
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut rc: i32 = 0 as i32;
    '__lbl_unlock: {
        rc = (0 as i32);
        if (!(!(sub).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_subscribe_event\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        inst = { {
}
(((((((fh) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1544 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) };
        inst = get_inst_ref(g_core, inst);
        if (!(!(inst).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid instance\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_subscribe_event\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        client_lock(inst, ((b"msm_v4l2_subscribe_event\0".as_ptr()) as *const u8));
        inst_lock(inst, ((b"msm_v4l2_subscribe_event\0".as_ptr()) as *const u8));
        if is_session_error(inst) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: inst in error state\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_v4l2_subscribe_event\0".as_ptr()) as *const u8)) };
                }
            }
            rc = ((16 as i32)).wrapping_neg();
            break '__lbl_unlock;
        }
        rc = msm_vidc_subscribe_event(((((inst) as *mut core::ffi::c_void)) as *mut msm_vidc_inst), sub);
        if (rc) != 0 {
            break '__lbl_unlock;
        }
    } // label: unlock
    inst_unlock(inst, ((b"msm_v4l2_subscribe_event\0".as_ptr()) as *const u8));
    client_unlock(inst, ((b"msm_v4l2_subscribe_event\0".as_ptr()) as *const u8));
    put_inst(inst);
    return rc;
    0 as i32
}

// source line 719
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_v4l2_unsubscribe_event(mut fh: *mut v4l2_fh, mut sub: *const v4l2_event_subscription) -> i32 {
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut rc: i32 = 0 as i32;
    '__lbl_unlock: {
        rc = (0 as i32);
        if (!(!(sub).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_unsubscribe_event\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        inst = { {
}
(((((((fh) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((1544 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut msm_vidc_inst) };
        inst = get_inst_ref(g_core, inst);
        if (!(!(inst).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid instance\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_unsubscribe_event\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        client_lock(inst, ((b"msm_v4l2_unsubscribe_event\0".as_ptr()) as *const u8));
        inst_lock(inst, ((b"msm_v4l2_unsubscribe_event\0".as_ptr()) as *const u8));
        rc = msm_vidc_unsubscribe_event(((((inst) as *mut core::ffi::c_void)) as *mut msm_vidc_inst), sub);
        if (rc) != 0 {
            break '__lbl_unlock;
        }
    } // label: unlock
    inst_unlock(inst, ((b"msm_v4l2_unsubscribe_event\0".as_ptr()) as *const u8));
    client_unlock(inst, ((b"msm_v4l2_unsubscribe_event\0".as_ptr()) as *const u8));
    put_inst(inst);
    return rc;
    0 as i32
}

// source line 750
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_v4l2_try_decoder_cmd(mut filp: *mut file, mut fh: *mut core::ffi::c_void, mut dec: *mut v4l2_decoder_cmd) -> i32 {
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut rc: i32 = 0 as i32;
    '__lbl_unlock: {
        inst = get_vidc_inst(filp, fh);
        rc = (0 as i32);
        if (!(!(dec).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_try_decoder_cmd\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        inst = get_inst_ref(g_core, inst);
        if (!(!(inst).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid instance\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_try_decoder_cmd\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        client_lock(inst, ((b"msm_v4l2_try_decoder_cmd\0".as_ptr()) as *const u8));
        inst_lock(inst, ((b"msm_v4l2_try_decoder_cmd\0".as_ptr()) as *const u8));
        if is_session_error(inst) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: inst in error state\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_v4l2_try_decoder_cmd\0".as_ptr()) as *const u8)) };
                }
            }
            rc = ((16 as i32)).wrapping_neg();
            break '__lbl_unlock;
        }
        rc = msm_vidc_try_cmd(inst, ((dec) as *mut msm_v4l2_cmd));
        if (rc) != 0 {
            break '__lbl_unlock;
        }
    } // label: unlock
    inst_unlock(inst, ((b"msm_v4l2_try_decoder_cmd\0".as_ptr()) as *const u8));
    client_unlock(inst, ((b"msm_v4l2_try_decoder_cmd\0".as_ptr()) as *const u8));
    put_inst(inst);
    return rc;
    0 as i32
}

// source line 785
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_v4l2_decoder_cmd(mut filp: *mut file, mut fh: *mut core::ffi::c_void, mut dec: *mut v4l2_decoder_cmd) -> i32 {
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut event: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    '__lbl_unlock: {
        inst = get_vidc_inst(filp, fh);
        rc = (0 as i32);
        inst = get_inst_ref(g_core, inst);
        if (!(!(inst).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid instance\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_decoder_cmd\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        client_lock(inst, ((b"msm_v4l2_decoder_cmd\0".as_ptr()) as *const u8));
        inst_lock(inst, ((b"msm_v4l2_decoder_cmd\0".as_ptr()) as *const u8));
        if is_session_error(inst) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: inst in error state\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_v4l2_decoder_cmd\0".as_ptr()) as *const u8)) };
                }
            }
            rc = ((16 as i32)).wrapping_neg();
            break '__lbl_unlock;
        }
        if (!(!(dec).is_null())) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_v4l2_decoder_cmd\0".as_ptr()) as *const u8)) };
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_unlock;
        }
        if (((((*(dec)).cmd) != ((0 as u32)))) && ((((*(dec)).cmd) != ((((1 as i32)) as u32))))) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid cmd %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_v4l2_decoder_cmd\0".as_ptr()) as *const u8), (*(dec)).cmd) };
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_unlock;
        }
        event = (((if (((*(dec)).cmd) == ((0 as u32))) { (6 as i32) } else { (7 as i32) })) as u32);
        rc = (((*(inst)).event_handle).unwrap_unchecked())(inst, event, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        if (rc) != 0 {
            break '__lbl_unlock;
        }
    } // label: unlock
    inst_unlock(inst, ((b"msm_v4l2_decoder_cmd\0".as_ptr()) as *const u8));
    client_unlock(inst, ((b"msm_v4l2_decoder_cmd\0".as_ptr()) as *const u8));
    put_inst(inst);
    return rc;
    0 as i32
}

// source line 829
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_v4l2_try_encoder_cmd(mut filp: *mut file, mut fh: *mut core::ffi::c_void, mut enc: *mut v4l2_encoder_cmd) -> i32 {
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut rc: i32 = 0 as i32;
    '__lbl_unlock: {
        inst = get_vidc_inst(filp, fh);
        rc = (0 as i32);
        if (!(!(enc).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_try_encoder_cmd\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        inst = get_inst_ref(g_core, inst);
        if (!(!(inst).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid instance\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_try_encoder_cmd\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        client_lock(inst, ((b"msm_v4l2_try_encoder_cmd\0".as_ptr()) as *const u8));
        inst_lock(inst, ((b"msm_v4l2_try_encoder_cmd\0".as_ptr()) as *const u8));
        if is_session_error(inst) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: inst in error state\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_v4l2_try_encoder_cmd\0".as_ptr()) as *const u8)) };
                }
            }
            rc = ((16 as i32)).wrapping_neg();
            break '__lbl_unlock;
        }
        rc = msm_vidc_try_cmd(inst, ((enc) as *mut msm_v4l2_cmd));
        if (rc) != 0 {
            break '__lbl_unlock;
        }
    } // label: unlock
    inst_unlock(inst, ((b"msm_v4l2_try_encoder_cmd\0".as_ptr()) as *const u8));
    client_unlock(inst, ((b"msm_v4l2_try_encoder_cmd\0".as_ptr()) as *const u8));
    put_inst(inst);
    return rc;
    0 as i32
}

// source line 864
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_v4l2_encoder_cmd(mut filp: *mut file, mut fh: *mut core::ffi::c_void, mut enc: *mut v4l2_encoder_cmd) -> i32 {
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut event: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    '__lbl_unlock: {
        inst = get_vidc_inst(filp, fh);
        rc = (0 as i32);
        inst = get_inst_ref(g_core, inst);
        if (!(!(inst).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid instance\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_encoder_cmd\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        client_lock(inst, ((b"msm_v4l2_encoder_cmd\0".as_ptr()) as *const u8));
        inst_lock(inst, ((b"msm_v4l2_encoder_cmd\0".as_ptr()) as *const u8));
        if is_session_error(inst) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: inst in error state\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_v4l2_encoder_cmd\0".as_ptr()) as *const u8)) };
                }
            }
            rc = ((16 as i32)).wrapping_neg();
            break '__lbl_unlock;
        }
        if (!(!(enc).is_null())) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_v4l2_encoder_cmd\0".as_ptr()) as *const u8)) };
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_unlock;
        }
        if (((((*(enc)).cmd) != ((0 as u32)))) && ((((*(enc)).cmd) != ((((1 as i32)) as u32))))) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid cmd %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_v4l2_encoder_cmd\0".as_ptr()) as *const u8), (*(enc)).cmd) };
                }
            }
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_unlock;
        }
        event = (((if (((*(enc)).cmd) == ((0 as u32))) { (6 as i32) } else { (7 as i32) })) as u32);
        rc = (((*(inst)).event_handle).unwrap_unchecked())(inst, event, (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void));
        if (rc) != 0 {
            break '__lbl_unlock;
        }
    } // label: unlock
    inst_unlock(inst, ((b"msm_v4l2_encoder_cmd\0".as_ptr()) as *const u8));
    client_unlock(inst, ((b"msm_v4l2_encoder_cmd\0".as_ptr()) as *const u8));
    put_inst(inst);
    return rc;
    0 as i32
}

// source line 908
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_v4l2_enum_framesizes(mut filp: *mut file, mut fh: *mut core::ffi::c_void, mut fsize: *mut v4l2_frmsizeenum) -> i32 {
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut rc: i32 = 0 as i32;
    '__lbl_unlock: {
        inst = get_vidc_inst(filp, fh);
        rc = (0 as i32);
        if (!(!(fsize).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_enum_framesizes\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        inst = get_inst_ref(g_core, inst);
        if (!(!(inst).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params: %pK %pK\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_enum_framesizes\0".as_ptr()) as *const u8), inst, fsize) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        client_lock(inst, ((b"msm_v4l2_enum_framesizes\0".as_ptr()) as *const u8));
        inst_lock(inst, ((b"msm_v4l2_enum_framesizes\0".as_ptr()) as *const u8));
        if is_session_error(inst) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: inst in error state\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_v4l2_enum_framesizes\0".as_ptr()) as *const u8)) };
                }
            }
            rc = ((16 as i32)).wrapping_neg();
            break '__lbl_unlock;
        }
        rc = msm_vidc_enum_framesizes(((((inst) as *mut core::ffi::c_void)) as *mut msm_vidc_inst), fsize);
        if (rc) != 0 {
            break '__lbl_unlock;
        }
    } // label: unlock
    inst_unlock(inst, ((b"msm_v4l2_enum_framesizes\0".as_ptr()) as *const u8));
    client_unlock(inst, ((b"msm_v4l2_enum_framesizes\0".as_ptr()) as *const u8));
    put_inst(inst);
    return rc;
    0 as i32
}

// source line 944
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_v4l2_enum_frameintervals(mut filp: *mut file, mut fh: *mut core::ffi::c_void, mut fival: *mut v4l2_frmivalenum) -> i32 {
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut rc: i32 = 0 as i32;
    '__lbl_unlock: {
        inst = get_vidc_inst(filp, fh);
        rc = (0 as i32);
        if (!(!(fival).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_enum_frameintervals\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        inst = get_inst_ref(g_core, inst);
        if (!(!(inst).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid inst\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_enum_frameintervals\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        client_lock(inst, ((b"msm_v4l2_enum_frameintervals\0".as_ptr()) as *const u8));
        inst_lock(inst, ((b"msm_v4l2_enum_frameintervals\0".as_ptr()) as *const u8));
        if is_session_error(inst) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: inst in error state\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_v4l2_enum_frameintervals\0".as_ptr()) as *const u8)) };
                }
            }
            rc = ((16 as i32)).wrapping_neg();
            break '__lbl_unlock;
        }
        rc = msm_vidc_enum_frameintervals(((((inst) as *mut core::ffi::c_void)) as *mut msm_vidc_inst), fival);
        if (rc) != 0 {
            break '__lbl_unlock;
        }
    } // label: unlock
    inst_unlock(inst, ((b"msm_v4l2_enum_frameintervals\0".as_ptr()) as *const u8));
    client_unlock(inst, ((b"msm_v4l2_enum_frameintervals\0".as_ptr()) as *const u8));
    put_inst(inst);
    return rc;
    0 as i32
}

// source line 979
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_v4l2_queryctrl(mut filp: *mut file, mut fh: *mut core::ffi::c_void, mut ctrl: *mut v4l2_queryctrl) -> i32 {
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut rc: i32 = 0 as i32;
    '__lbl_unlock: {
        inst = get_vidc_inst(filp, fh);
        rc = (0 as i32);
        if (!(!(ctrl).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_queryctrl\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        inst = get_inst_ref(g_core, inst);
        if (!(!(inst).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid instance\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_queryctrl\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        client_lock(inst, ((b"msm_v4l2_queryctrl\0".as_ptr()) as *const u8));
        inst_lock(inst, ((b"msm_v4l2_queryctrl\0".as_ptr()) as *const u8));
        if is_session_error(inst) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: inst in error state\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_v4l2_queryctrl\0".as_ptr()) as *const u8)) };
                }
            }
            rc = ((16 as i32)).wrapping_neg();
            break '__lbl_unlock;
        }
        rc = msm_vidc_query_ctrl(((((inst) as *mut core::ffi::c_void)) as *mut msm_vidc_inst), ctrl);
        if (rc) != 0 {
            break '__lbl_unlock;
        }
    } // label: unlock
    inst_unlock(inst, ((b"msm_v4l2_queryctrl\0".as_ptr()) as *const u8));
    client_unlock(inst, ((b"msm_v4l2_queryctrl\0".as_ptr()) as *const u8));
    put_inst(inst);
    return rc;
    0 as i32
}

// source line 1014
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_v4l2_querymenu(mut filp: *mut file, mut fh: *mut core::ffi::c_void, mut qmenu: *mut v4l2_querymenu) -> i32 {
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut rc: i32 = 0 as i32;
    '__lbl_unlock: {
        inst = get_vidc_inst(filp, fh);
        rc = (0 as i32);
        if (!(!(qmenu).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_querymenu\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        inst = get_inst_ref(g_core, inst);
        if (!(!(inst).is_null())) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid inst\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_querymenu\0".as_ptr()) as *const u8)) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        client_lock(inst, ((b"msm_v4l2_querymenu\0".as_ptr()) as *const u8));
        inst_lock(inst, ((b"msm_v4l2_querymenu\0".as_ptr()) as *const u8));
        if is_session_error(inst) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: inst in error state\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_v4l2_querymenu\0".as_ptr()) as *const u8)) };
                }
            }
            rc = ((16 as i32)).wrapping_neg();
            break '__lbl_unlock;
        }
        rc = msm_vidc_query_menu(((((inst) as *mut core::ffi::c_void)) as *mut msm_vidc_inst), qmenu);
        if (rc) != 0 {
            break '__lbl_unlock;
        }
    } // label: unlock
    inst_unlock(inst, ((b"msm_v4l2_querymenu\0".as_ptr()) as *const u8));
    client_unlock(inst, ((b"msm_v4l2_querymenu\0".as_ptr()) as *const u8));
    put_inst(inst);
    return rc;
    0 as i32
}

// source line 1049
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_v4l2_request_validate(mut req: *mut media_request) -> i32 {
    {
        if (((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s()\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_request_validate\0".as_ptr()) as *const u8)) };
        }
    }
    return vb2_request_validate(req);
}

// source line 1055
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_v4l2_request_queue(mut req: *mut media_request) {
    {
        if (((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s()\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_request_queue\0".as_ptr()) as *const u8)) };
        }
    }
    v4l2_m2m_request_queue(req);
}

// source line 1061
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_v4l2_m2m_device_run(mut r#priv: *mut core::ffi::c_void) {
    {
        if (((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0 {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s()\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_m2m_device_run\0".as_ptr()) as *const u8)) };
        }
    }
}

// source line 1066
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_v4l2_m2m_job_abort(mut r#priv: *mut core::ffi::c_void) {
    let mut inst: *mut msm_vidc_inst = ((r#priv) as *mut msm_vidc_inst);
    if (!(!(inst).is_null())) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_v4l2_m2m_job_abort\0".as_ptr()) as *const u8)) };
            }
        }
        return;
    }
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: m2m job aborted\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_v4l2_m2m_job_abort\0".as_ptr()) as *const u8)) };
        }
    }
    v4l2_m2m_job_finish((*(inst)).m2m_dev, (*(inst)).m2m_ctx);
}

