// ===========================================================================
// LAYER 1: Module Core Logic — msm_vidc
// Source: qcom/opensource/video-driver/driver/vidc/src/msm_vidc.c
// ===========================================================================
#![allow(unused_imports)]
use crate::types::*;
use crate::kabi::*;
use crate::__exports::*;

extern "C" {
    #[link_name = "__kabi_wrap_msm_video_t18_init_completion"]
    fn init_completion(x: *mut completion);
}

// source line 32
#[inline(always)]
unsafe extern "C" fn valid_v4l2_buffer(mut b: *mut v4l2_buffer, mut inst: *mut msm_vidc_inst) -> bool {
    if (((((*(b)).r#type) == ((((10 as i32)) as u32)))) || ((((*(b)).r#type) == ((((9 as i32)) as u32))))) {
        return (((*(b)).length) > ((0 as u32)));
    } else {
        if (((((*(b)).r#type) == ((((14 as i32)) as u32)))) || ((((*(b)).r#type) == ((((13 as i32)) as u32))))) {
            return ((1 as i32)) != 0;
        }
    }
    return ((0 as i32)) != 0;
}

// source line 43
unsafe extern "C" fn get_poll_flags(mut inst: *mut msm_vidc_inst, mut port: u32) -> i32 {
    let mut poll: i32 = (0 as i32);
    let mut q: *mut vb2_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vb2_queue);
    let mut vb: *mut vb2_buffer = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vb2_buffer);
    let mut flags: u64 = (0 as u64);
    if ((port) >= ((((5 as i32)) as u32))) {
        {
            if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params, inst %pK, port %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"get_poll_flags\0".as_ptr()) as *const u8), inst, port) };
            }
        }
        return poll;
    }
    q = ((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset((port) as isize))).vb2q;
    {
        {
            (1 as i32);
            flags = _raw_spin_lock_irqsave(spinlock_check((((&raw mut (*(q)).done_lock)) as *mut spinlock)));
        }
        {
        }
        {
        }
    }
    if (!((list_empty((((((&raw mut (*(q)).done_list)) as *mut list_head)) as *const list_head))) != 0)) {
        vb = { {
}
((((((((*((((&raw mut (*(q)).done_list)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((568 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut vb2_buffer) };
    }
    if ((!(vb).is_null()) && ((((((*(vb)).state) == ((((5 as i32)) as u32)))) || ((((*(vb)).state) == ((((6 as i32)) as u32))))))) {
        if ((((port) == ((((1 as i32)) as u32)))) || (((port) == ((((3 as i32)) as u32))))) {
            { let __old = poll; let __nv = (__old | ((65 as i32))); poll = __nv; __nv };
        } else {
            if ((((port) == ((0 as u32)))) || (((port) == ((((2 as i32)) as u32))))) {
                { let __old = poll; let __nv = (__old | ((260 as i32))); poll = __nv; __nv };
            }
        }
    }
    spin_unlock_irqrestore((((&raw mut (*(q)).done_lock)) as *mut spinlock), flags);
    return poll;
}

// source line 73
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_poll(mut inst: *mut msm_vidc_inst, mut filp: *mut file, mut wait: *mut poll_table_struct) -> i32 {
    let mut poll: i32 = (0 as i32);
    poll_wait(filp, (((&raw mut ((*(inst)).fh).wait)) as *mut wait_queue_head), wait);
    poll_wait(filp, (((&raw mut (*(((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((2 as i32)) as isize))).vb2q)).done_wq)) as *mut wait_queue_head), wait);
    poll_wait(filp, (((&raw mut (*(((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((3 as i32)) as isize))).vb2q)).done_wq)) as *mut wait_queue_head), wait);
    poll_wait(filp, (((&raw mut (*(((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((0 as i32)) as isize))).vb2q)).done_wq)) as *mut wait_queue_head), wait);
    poll_wait(filp, (((&raw mut (*(((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset(((1 as i32)) as isize))).vb2q)).done_wq)) as *mut wait_queue_head), wait);
    if (v4l2_event_pending((((&raw mut (*(inst)).fh)) as *mut v4l2_fh))) != 0 {
        { let __old = poll; let __nv = (__old | ((2 as i32))); poll = __nv; __nv };
    }
    { let __old = poll; let __nv = (__old | (get_poll_flags(inst, (((2 as i32)) as u32)))); poll = __nv; __nv };
    { let __old = poll; let __nv = (__old | (get_poll_flags(inst, (((3 as i32)) as u32)))); poll = __nv; __nv };
    { let __old = poll; let __nv = (__old | (get_poll_flags(inst, (0 as u32)))); poll = __nv; __nv };
    { let __old = poll; let __nv = (__old | (get_poll_flags(inst, (((1 as i32)) as u32)))); poll = __nv; __nv };
    return poll;
}

// source line 95
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_querycap(mut inst: *mut msm_vidc_inst, mut cap: *mut v4l2_capability) -> i32 {
    sized_strscpy((((&raw mut (*(cap)).driver)) as *mut u8), ((b"msm_vidc_driver\0".as_ptr()) as *const u8), (16 as u64));
    sized_strscpy((((&raw mut (*(cap)).bus_info)) as *mut u8), ((b"platform:msm_vidc_bus\0".as_ptr()) as *const u8), (32 as u64));
    (*(cap)).version = (((330240 as i32)) as u32);
    memset((((((&raw mut (*(cap)).reserved)) as *mut u32)) as *mut core::ffi::c_void), (0 as i32), (12u64));
    if is_decode_session(inst) {
        sized_strscpy((((&raw mut (*(cap)).card)) as *mut u8), ((b"msm_vidc_decoder\0".as_ptr()) as *const u8), (32 as u64));
    } else {
        if is_encode_session(inst) {
            sized_strscpy((((&raw mut (*(cap)).card)) as *mut u8), ((b"msm_vidc_encoder\0".as_ptr()) as *const u8), (32 as u64));
        } else {
            return ((22 as i32)).wrapping_neg();
        }
    }
    return (0 as i32);
}

// source line 113
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_enum_fmt(mut inst: *mut msm_vidc_inst, mut f: *mut v4l2_fmtdesc) -> i32 {
    if is_decode_session(inst) {
        return msm_vdec_enum_fmt(inst, f);
    }
    if is_encode_session(inst) {
        return msm_venc_enum_fmt(inst, f);
    }
    return ((22 as i32)).wrapping_neg();
}

// source line 123
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_query_ctrl(mut inst: *mut msm_vidc_inst, mut q_ctrl: *mut v4l2_queryctrl) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut ctrl: *mut v4l2_ctrl = v4l2_ctrl_find((((&raw mut (*(inst)).ctrl_handler)) as *mut v4l2_ctrl_handler), (*(q_ctrl)).id);
    if (!(!(ctrl).is_null())) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: get_ctrl failed for id %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_query_ctrl\0".as_ptr()) as *const u8), (*(q_ctrl)).id) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    (*(q_ctrl)).minimum = (((*(ctrl)).minimum) as i32);
    (*(q_ctrl)).maximum = (((*(ctrl)).maximum) as i32);
    (*(q_ctrl)).default_value = (((*(ctrl)).default_value) as i32);
    (*(q_ctrl)).flags = (0 as u32);
    (*(q_ctrl)).step = (((*(ctrl)).step) as i32);
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: query ctrl: %s: min %d, max %d, default %d step %d flags %#x\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), (*(ctrl)).name, (*(q_ctrl)).minimum, (*(q_ctrl)).maximum, (*(q_ctrl)).default_value, (*(q_ctrl)).step, (*(q_ctrl)).flags) };
        }
    }
    return rc;
}

// source line 146
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_query_menu(mut inst: *mut msm_vidc_inst, mut qmenu: *mut v4l2_querymenu) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut ctrl: *mut v4l2_ctrl = v4l2_ctrl_find((((&raw mut (*(inst)).ctrl_handler)) as *mut v4l2_ctrl_handler), core::ptr::read_unaligned(((&raw mut (*(qmenu)).id)) as *const u32));
    if (!(!(ctrl).is_null())) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: get_ctrl failed for id %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_query_menu\0".as_ptr()) as *const u8), core::ptr::read_unaligned(((&raw mut (*(qmenu)).id)) as *const u32)) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if (((*(ctrl)).r#type) != ((((3 as i32)) as u32))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: ctrl: %s: type (%d) is not MENU type\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_query_menu\0".as_ptr()) as *const u8), (*(ctrl)).name, (*(ctrl)).r#type) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if ((((((core::ptr::read_unaligned(((&raw mut (*(qmenu)).index)) as *const u32)) as i64)) < ((*(ctrl)).minimum))) || (((((core::ptr::read_unaligned(((&raw mut (*(qmenu)).index)) as *const u32)) as i64)) > ((*(ctrl)).maximum)))) {
        return ((22 as i32)).wrapping_neg();
    }
    if (((v4l2_ctrl::__fld_get_menu_skip_mask(((ctrl) as *const v4l2_ctrl))) & ((((((1 as i32)) << ((core::ptr::read_unaligned(((&raw mut (*(qmenu)).index)) as *const u32)) as u32))) as u64)))) != 0 {
        rc = ((22 as i32)).wrapping_neg();
    }
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: ctrl: %s: min %lld, max %lld, menu_skip_mask %lld, qmenu: id %u, index %d, %s\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_query_menu\0".as_ptr()) as *const u8), (*(ctrl)).name, (*(ctrl)).minimum, (*(ctrl)).maximum, v4l2_ctrl::__fld_get_menu_skip_mask(((ctrl) as *const v4l2_ctrl)), core::ptr::read_unaligned(((&raw mut (*(qmenu)).id)) as *const u32), core::ptr::read_unaligned(((&raw mut (*(qmenu)).index)) as *const u32), (if (rc) != 0 { ((b"not supported\0".as_ptr()) as *mut u8) } else { ((b"supported\0".as_ptr()) as *mut u8) })) };
        }
    }
    return rc;
}

// source line 176
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_try_fmt(mut inst: *mut msm_vidc_inst, mut f: *mut v4l2_format) -> i32 {
    let mut rc: i32 = (0 as i32);
    if is_decode_session(inst) {
        rc = msm_vdec_try_fmt(inst, f);
    }
    if is_encode_session(inst) {
        rc = msm_venc_try_fmt(inst, f);
    }
    if (rc) != 0 {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: try_fmt(%d) failed %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_try_fmt\0".as_ptr()) as *const u8), (*(f)).r#type, rc) };
        }
    }
    return rc;
}

// source line 191
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_s_fmt(mut inst: *mut msm_vidc_inst, mut f: *mut v4l2_format) -> i32 {
    let mut rc: i32 = (0 as i32);
    if is_decode_session(inst) {
        rc = msm_vdec_s_fmt(inst, f);
    }
    if is_encode_session(inst) {
        rc = msm_venc_s_fmt(inst, f);
    }
    if (rc) != 0 {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: s_fmt(%d) failed %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_s_fmt\0".as_ptr()) as *const u8), (*(f)).r#type, rc) };
        }
    }
    return rc;
}

// source line 206
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_g_fmt(mut inst: *mut msm_vidc_inst, mut f: *mut v4l2_format) -> i32 {
    let mut rc: i32 = (0 as i32);
    if is_decode_session(inst) {
        rc = msm_vdec_g_fmt(inst, f);
    }
    if is_encode_session(inst) {
        rc = msm_venc_g_fmt(inst, f);
    }
    if (rc) != 0 {
        return rc;
    }
    if (((((*(f)).r#type) == ((((10 as i32)) as u32)))) || ((((*(f)).r#type) == ((((9 as i32)) as u32))))) {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: type %s format %s width %d height %d size %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_g_fmt\0".as_ptr()) as *const u8), v4l2_type_name((*(f)).r#type), v4l2_pixelfmt_name(inst, core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).pixelformat)) as *const u32)), core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).width)) as *const u32), core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).pix_mp).height)) as *const u32), core::ptr::read_unaligned(((&raw mut ((*((((&raw mut (((*(f)).fmt).pix_mp).plane_fmt)) as *mut v4l2_plane_pix_format)).wrapping_offset(((0 as i32)) as isize))).sizeimage)) as *const u32)) };
        }
    } else {
        if (((((*(f)).r#type) == ((((14 as i32)) as u32)))) || ((((*(f)).r#type) == ((((13 as i32)) as u32))))) {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: type %s size %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_g_fmt\0".as_ptr()) as *const u8), v4l2_type_name((*(f)).r#type), core::ptr::read_unaligned(((&raw mut (((*(f)).fmt).meta).buffersize)) as *const u32)) };
            }
        }
    }
    return (0 as i32);
}

// source line 230
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_s_selection(mut inst: *mut msm_vidc_inst, mut s: *mut v4l2_selection) -> i32 {
    let mut rc: i32 = (0 as i32);
    if is_decode_session(inst) {
        rc = msm_vdec_s_selection(inst, s);
    }
    if is_encode_session(inst) {
        rc = msm_venc_s_selection(inst, s);
    }
    return rc;
}

// source line 242
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_g_selection(mut inst: *mut msm_vidc_inst, mut s: *mut v4l2_selection) -> i32 {
    let mut rc: i32 = (0 as i32);
    if is_decode_session(inst) {
        rc = msm_vdec_g_selection(inst, s);
    }
    if is_encode_session(inst) {
        rc = msm_venc_g_selection(inst, s);
    }
    return rc;
}

// source line 254
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_s_param(mut inst: *mut msm_vidc_inst, mut param: *mut v4l2_streamparm) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((((*(param)).r#type) != ((((9 as i32)) as u32)))) && ((((*(param)).r#type) != ((((10 as i32)) as u32))))) {
        return ((22 as i32)).wrapping_neg();
    }
    if is_encode_session(inst) {
        rc = msm_venc_s_param(inst, param);
    } else {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid domain %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_s_param\0".as_ptr()) as *const u8), (*(inst)).domain) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 273
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_g_param(mut inst: *mut msm_vidc_inst, mut param: *mut v4l2_streamparm) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((((*(param)).r#type) != ((((9 as i32)) as u32)))) && ((((*(param)).r#type) != ((((10 as i32)) as u32))))) {
        return ((22 as i32)).wrapping_neg();
    }
    if is_encode_session(inst) {
        rc = msm_venc_g_param(inst, param);
    } else {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid domain %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_g_param\0".as_ptr()) as *const u8), (*(inst)).domain) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    return rc;
}

// source line 292
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_reqbufs(mut inst: *mut msm_vidc_inst, mut b: *mut v4l2_requestbuffers) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut port: i32 = 0 as i32;
    '__lbl_exit: {
        rc = (0 as i32);
        port = v4l2_type_to_driver_port(inst, (*(b)).r#type, ((b"msm_vidc_reqbufs\0".as_ptr()) as *const u8));
        if ((port) < ((0 as i32))) {
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        rc = vb2_reqbufs(((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset((port) as isize))).vb2q, b);
        if (rc) != 0 {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: vb2_reqbufs(%d) failed, %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_reqbufs\0".as_ptr()) as *const u8), (*(b)).r#type, rc) };
                }
            }
            break '__lbl_exit;
        }
    } // label: exit
    return rc;
    0 as i32
}

// source line 314
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_querybuf(mut inst: *mut msm_vidc_inst, mut b: *mut v4l2_buffer) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut port: i32 = 0 as i32;
    '__lbl_exit: {
        rc = (0 as i32);
        port = v4l2_type_to_driver_port(inst, (*(b)).r#type, ((b"msm_vidc_querybuf\0".as_ptr()) as *const u8));
        if ((port) < ((0 as i32))) {
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        rc = vb2_querybuf(((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset((port) as isize))).vb2q, b);
        if (rc) != 0 {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: vb2_querybuf(%d) failed, %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_querybuf\0".as_ptr()) as *const u8), (*(b)).r#type, rc) };
                }
            }
            break '__lbl_exit;
        }
    } // label: exit
    return rc;
    0 as i32
}

// source line 336
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_create_bufs(mut inst: *mut msm_vidc_inst, mut b: *mut v4l2_create_buffers) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut port: i32 = 0 as i32;
    let mut f: *mut v4l2_format = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_format);
    '__lbl_exit: {
        rc = (0 as i32);
        f = (((&raw mut (*(b)).format)) as *mut v4l2_format);
        port = v4l2_type_to_driver_port(inst, (*(f)).r#type, ((b"msm_vidc_create_bufs\0".as_ptr()) as *const u8));
        if ((port) < ((0 as i32))) {
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        rc = vb2_create_bufs(((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset((port) as isize))).vb2q, b);
        if (rc) != 0 {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: vb2_create_bufs(%d) failed, %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_create_bufs\0".as_ptr()) as *const u8), (*(f)).r#type, rc) };
                }
            }
            break '__lbl_exit;
        }
    } // label: exit
    return rc;
    0 as i32
}

// source line 360
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_prepare_buf(mut inst: *mut msm_vidc_inst, mut mdev: *mut media_device, mut b: *mut v4l2_buffer) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut q: *mut vb2_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vb2_queue);
    '__lbl_exit: {
        rc = (0 as i32);
        if (!(valid_v4l2_buffer(b, inst))) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params %pK %pK\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_prepare_buf\0".as_ptr()) as *const u8), inst, b) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        q = msm_vidc_get_vb2q(inst, (*(b)).r#type, ((b"msm_vidc_prepare_buf\0".as_ptr()) as *const u8));
        if (!(!(q).is_null())) {
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        rc = vb2_prepare_buf(q, mdev, b);
        if (rc) != 0 {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: failed with %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_prepare_buf\0".as_ptr()) as *const u8), rc) };
                }
            }
            break '__lbl_exit;
        }
    } // label: exit
    return rc;
    0 as i32
}

// source line 387
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_qbuf(mut inst: *mut msm_vidc_inst, mut mdev: *mut media_device, mut b: *mut v4l2_buffer) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut q: *mut vb2_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vb2_queue);
    '__lbl_exit: {
        rc = (0 as i32);
        if (!(valid_v4l2_buffer(b, inst))) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params %pK %pK\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_qbuf\0".as_ptr()) as *const u8), inst, b) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        q = msm_vidc_get_vb2q(inst, (*(b)).r#type, ((b"msm_vidc_qbuf\0".as_ptr()) as *const u8));
        if (!(!(q).is_null())) {
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        rc = vb2_qbuf(q, mdev, b);
        if (rc) != 0 {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: failed with %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_qbuf\0".as_ptr()) as *const u8), rc) };
            }
        }
    } // label: exit
    return rc;
    0 as i32
}

// source line 412
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_dqbuf(mut inst: *mut msm_vidc_inst, mut b: *mut v4l2_buffer) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut q: *mut vb2_queue = (core::ptr::null_mut::<core::ffi::c_void>() as *mut vb2_queue);
    '__lbl_exit: {
        rc = (0 as i32);
        if (!(valid_v4l2_buffer(b, inst))) {
            {
                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid params %pK %pK\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_dqbuf\0".as_ptr()) as *const u8), inst, b) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
        q = msm_vidc_get_vb2q(inst, (*(b)).r#type, ((b"msm_vidc_dqbuf\0".as_ptr()) as *const u8));
        if (!(!(q).is_null())) {
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        rc = vb2_dqbuf(q, b, ((1 as i32)) != 0);
        if ((rc) == (((11 as i32)).wrapping_neg())) {
            break '__lbl_exit;
        } else {
            if (rc) != 0 {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((4 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: failed with %d\n\0".as_ptr()) as *const u8), ((b"low \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_dqbuf\0".as_ptr()) as *const u8), rc) };
                    }
                }
                break '__lbl_exit;
            }
        }
    } // label: exit
    return rc;
    0 as i32
}

// source line 440
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_streamon(mut inst: *mut msm_vidc_inst, mut r#type: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut port: i32 = 0 as i32;
    '__lbl_exit: {
        rc = (0 as i32);
        port = v4l2_type_to_driver_port(inst, r#type, ((b"msm_vidc_streamon\0".as_ptr()) as *const u8));
        if ((port) < ((0 as i32))) {
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        rc = vb2_streamon(((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset((port) as isize))).vb2q, r#type);
        if (rc) != 0 {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: vb2_streamon(%d) failed, %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_streamon\0".as_ptr()) as *const u8), r#type, rc) };
                }
            }
            break '__lbl_exit;
        }
    } // label: exit
    return rc;
    0 as i32
}

// source line 462
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_streamoff(mut inst: *mut msm_vidc_inst, mut r#type: u32) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut port: i32 = 0 as i32;
    '__lbl_exit: {
        rc = (0 as i32);
        port = v4l2_type_to_driver_port(inst, r#type, ((b"msm_vidc_streamoff\0".as_ptr()) as *const u8));
        if ((port) < ((0 as i32))) {
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_exit;
        }
        rc = vb2_streamoff(((*((((&raw mut (*(inst)).bufq)) as *mut buf_queue)).wrapping_offset((port) as isize))).vb2q, r#type);
        if (rc) != 0 {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: vb2_streamoff(%d) failed, %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_streamoff\0".as_ptr()) as *const u8), r#type, rc) };
                }
            }
            break '__lbl_exit;
        }
    } // label: exit
    return rc;
    0 as i32
}

// source line 484
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_try_cmd(mut inst: *mut msm_vidc_inst, mut cmd: *mut msm_v4l2_cmd) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut dec: *mut v4l2_decoder_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_decoder_cmd);
    let mut enc: *mut v4l2_encoder_cmd = (core::ptr::null_mut::<core::ffi::c_void>() as *mut v4l2_encoder_cmd);
    if is_decode_session(inst) {
        dec = ((cmd) as *mut v4l2_decoder_cmd);
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: cmd %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_try_cmd\0".as_ptr()) as *const u8), (*(dec)).cmd) };
            }
        }
        if (((((*(dec)).cmd) != ((((1 as i32)) as u32)))) && ((((*(dec)).cmd) != ((0 as u32))))) {
            return ((22 as i32)).wrapping_neg();
        }
        (*(dec)).flags = (0 as u32);
        if (((*(dec)).cmd) == ((((1 as i32)) as u32))) {
            ((*(dec)).stop).pts = (0 as u64);
        } else {
            if (((*(dec)).cmd) == ((0 as u32))) {
                core::ptr::write_unaligned(((&raw mut (*((v4l2_decoder_cmd::__fld_ptr_start(((dec) as *mut v4l2_decoder_cmd))) as *mut __anon_rec_74950dc0ceef)).speed)) as *mut i32, (0 as i32));
                core::ptr::write_unaligned(((&raw mut (*((v4l2_decoder_cmd::__fld_ptr_start(((dec) as *mut v4l2_decoder_cmd))) as *mut __anon_rec_74950dc0ceef)).format)) as *mut u32, (0 as u32));
            }
        }
    } else {
        if is_encode_session(inst) {
            enc = ((cmd) as *mut v4l2_encoder_cmd);
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: cmd %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_try_cmd\0".as_ptr()) as *const u8), (*(enc)).cmd) };
                }
            }
            if (((((*(enc)).cmd) != ((((1 as i32)) as u32)))) && ((((*(enc)).cmd) != ((0 as u32))))) {
                return ((22 as i32)).wrapping_neg();
            }
            (*(enc)).flags = (0 as u32);
        }
    }
    return rc;
}

// source line 513
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_start_cmd(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((!(is_decode_session(inst)))) && ((!(is_encode_session(inst))))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid session %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_start_cmd\0".as_ptr()) as *const u8), (*(inst)).domain) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if is_decode_session(inst) {
        rc = msm_vdec_start_cmd(inst);
        if (rc) != 0 {
            return rc;
        }
    } else {
        if is_encode_session(inst) {
            rc = msm_venc_start_cmd(inst);
            if (rc) != 0 {
                return rc;
            }
        }
    }
    return rc;
}

// source line 535
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_stop_cmd(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    if (((!(is_decode_session(inst)))) && ((!(is_encode_session(inst))))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: invalid session %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_stop_cmd\0".as_ptr()) as *const u8), (*(inst)).domain) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    if is_decode_session(inst) {
        rc = msm_vdec_stop_cmd(inst);
        if (rc) != 0 {
            return rc;
        }
    } else {
        if is_encode_session(inst) {
            rc = msm_venc_stop_cmd(inst);
            if (rc) != 0 {
                return rc;
            }
        }
    }
    return rc;
}

// source line 557
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_enum_framesizes(mut inst: *mut msm_vidc_inst, mut fsize: *mut v4l2_frmsizeenum) -> i32 {
    let mut colorfmt: u32 = 0 as u32;
    let mut codec: u32 = 0 as u32;
    let mut meta_fmt: u32 = 0 as u32;
    if ((*(fsize)).index) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    meta_fmt = v4l2_colorformat_from_driver(inst, (2147483648 as u32), ((b"msm_vidc_enum_framesizes\0".as_ptr()) as *const u8));
    if (((*(fsize)).pixel_format) != (meta_fmt)) {
        codec = v4l2_codec_to_driver(inst, (*(fsize)).pixel_format, ((b"msm_vidc_enum_framesizes\0".as_ptr()) as *const u8));
        if (!((codec) != 0)) {
            colorfmt = v4l2_colorformat_to_driver(inst, (*(fsize)).pixel_format, ((b"msm_vidc_enum_framesizes\0".as_ptr()) as *const u8));
            if ((colorfmt) == ((0 as u32))) {
                {
                    if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                        { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: unsupported pix fmt %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_enum_framesizes\0".as_ptr()) as *const u8), (*(fsize)).pixel_format) };
                    }
                }
                return ((22 as i32)).wrapping_neg();
            }
        }
    }
    (*(fsize)).r#type = (((3 as i32)) as u32);
    ((*(fsize)).stepwise).min_width = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((70 as i32)) as isize))).min) as u32);
    ((*(fsize)).stepwise).max_width = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((70 as i32)) as isize))).max) as u32);
    ((*(fsize)).stepwise).step_width = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((70 as i32)) as isize))).step_or_mask) as u32);
    ((*(fsize)).stepwise).min_height = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((73 as i32)) as isize))).min) as u32);
    ((*(fsize)).stepwise).max_height = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((73 as i32)) as isize))).max) as u32);
    ((*(fsize)).stepwise).step_height = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((73 as i32)) as isize))).step_or_mask) as u32);
    return (0 as i32);
}

// source line 595
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_enum_frameintervals(mut inst: *mut msm_vidc_inst, mut fival: *mut v4l2_frmivalenum) -> i32 {
    let mut core: *mut msm_vidc_core = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_core);
    let mut colorfmt: u32 = 0 as u32;
    let mut fps: u32 = 0 as u32;
    let mut mbpf: u32 = 0 as u32;
    let mut meta_fmt: u32 = 0 as u32;
    if is_decode_session(inst) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: not supported by decoder\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_enum_frameintervals\0".as_ptr()) as *const u8)) };
            }
        }
        return ((25 as i32)).wrapping_neg();
    }
    core = (((*(inst)).core) as *mut msm_vidc_core);
    if ((*(fival)).index) != 0 {
        return ((22 as i32)).wrapping_neg();
    }
    meta_fmt = v4l2_colorformat_from_driver(inst, (2147483648 as u32), ((b"msm_vidc_enum_frameintervals\0".as_ptr()) as *const u8));
    if (((*(fival)).pixel_format) != (meta_fmt)) {
        colorfmt = v4l2_colorformat_to_driver(inst, (*(fival)).pixel_format, ((b"msm_vidc_enum_frameintervals\0".as_ptr()) as *const u8));
        if ((colorfmt) == ((0 as u32))) {
            {
                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: unsupported pix fmt %#x\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_enum_frameintervals\0".as_ptr()) as *const u8), (*(fival)).pixel_format) };
                }
            }
            return ((22 as i32)).wrapping_neg();
        }
    }
    if (((((((((((*(fival)).width) as i64)) > (((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((70 as i32)) as isize))).max))) || ((((((*(fival)).width) as i64)) < (((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((70 as i32)) as isize))).min))))) || ((((((*(fival)).height) as i64)) > (((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((73 as i32)) as isize))).max))))) || ((((((*(fival)).height) as i64)) < (((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((73 as i32)) as isize))).min)))) {
        {
            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: unsupported resolution %u x %u\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_enum_frameintervals\0".as_ptr()) as *const u8), (*(fival)).width, (*(fival)).height) };
            }
        }
        return ((22 as i32)).wrapping_neg();
    }
    mbpf = (({ let __a: u32 = (((((*(fival)).height).wrapping_add((15 as u32)))) & ((!((15 as u32))))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }).wrapping_mul({ let __a: u32 = (((((*(fival)).width).wrapping_add((15 as u32)))) & ((!((15 as u32))))); let __b: u32 = (((16 as i32)) as u32); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b }));
    fps = (({ let __a: i64 = ((*((((&raw mut (*(core)).capabilities)) as *mut msm_vidc_core_capability)).wrapping_offset(((12 as i32)) as isize))).value; let __b: i64 = ((mbpf) as i64); if __b == 0 || (__a == i64::MIN && __b == -1) { core::hint::unreachable_unchecked() } __a / __b }) as u32);
    (*(fival)).r#type = (((3 as i32)) as u32);
    (((*(fival)).stepwise).min).numerator = (((1 as i32)) as u32);
    (((*(fival)).stepwise).min).denominator = { let mut __UNIQUE_ID_x__690: u32 = fps;
let mut __UNIQUE_ID_y__691: u32 = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((84 as i32)) as isize))).max) as u32);
(if ((__UNIQUE_ID_x__690) < (__UNIQUE_ID_y__691)) { __UNIQUE_ID_x__690 } else { __UNIQUE_ID_y__691 }) };
    (((*(fival)).stepwise).max).numerator = (((1 as i32)) as u32);
    (((*(fival)).stepwise).max).denominator = (((1 as i32)) as u32);
    (((*(fival)).stepwise).step).numerator = (((1 as i32)) as u32);
    (((*(fival)).stepwise).step).denominator = ((((*((((&raw mut (*(inst)).capabilities)) as *mut msm_vidc_inst_cap)).wrapping_offset(((84 as i32)) as isize))).max) as u32);
    return (0 as i32);
}

// source line 651
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_subscribe_event(mut inst: *mut msm_vidc_inst, mut sub: *const v4l2_event_subscription) -> i32 {
    let mut rc: i32 = (0 as i32);
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: type %d id %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_subscribe_event\0".as_ptr()) as *const u8), (*(sub)).r#type, (*(sub)).id) };
        }
    }
    if is_decode_session(inst) {
        rc = msm_vdec_subscribe_event(inst, sub);
    }
    if is_encode_session(inst) {
        rc = msm_venc_subscribe_event(inst, sub);
    }
    return rc;
}

// source line 666
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_unsubscribe_event(mut inst: *mut msm_vidc_inst, mut sub: *const v4l2_event_subscription) -> i32 {
    let mut rc: i32 = (0 as i32);
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: type %d id %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_unsubscribe_event\0".as_ptr()) as *const u8), (*(sub)).r#type, (*(sub)).id) };
        }
    }
    rc = v4l2_event_unsubscribe((((&raw mut (*(inst)).fh)) as *mut v4l2_fh), sub);
    if (rc) != 0 {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: failed, type %d id %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_unsubscribe_event\0".as_ptr()) as *const u8), (*(sub)).r#type, (*(sub)).id) };
        }
    }
    return rc;
}

// source line 679
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_dqevent(mut inst: *mut msm_vidc_inst, mut event: *mut v4l2_event) -> i32 {
    let mut rc: i32 = (0 as i32);
    rc = v4l2_event_dequeue((((&raw mut (*(inst)).fh)) as *mut v4l2_fh), event, (0 as i32));
    if (rc) != 0 {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: fialed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_dqevent\0".as_ptr()) as *const u8)) };
        }
    }
    return rc;
}

// source line 689
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_open(mut core: *mut msm_vidc_core, mut session_type: u32) -> *mut core::ffi::c_void {
    let mut rc: i32 = 0 as i32;
    let mut inst: *mut msm_vidc_inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
    let mut i: i32 = 0 as i32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__3: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__1: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__2: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__5: lock_class_key = unsafe { core::mem::zeroed() };
    static mut __key__6: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_fail_add_session: {
        '__lbl_fail_pools_init: {
            '__lbl_fail_set_crc: {
                '__lbl_fail_create_workq: {
                    '__lbl_fail_eventq_init: {
                        '__lbl_fail_vb2q_init: {
                            '__lbl_fail_inst_init: {
                                '__lbl_fail_fence_init: {
                                    '__lbl_fail_session_open: {
                                        rc = (0 as i32);
                                        inst = (core::ptr::null_mut::<core::ffi::c_void>() as *mut msm_vidc_inst);
                                        i = (0 as i32);
                                        {
                                            if (((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0 {
                                                { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_open\0".as_ptr()) as *const u8)) };
                                            }
                                        }
                                        if ((((session_type) != ((((2 as i32)) as u32)))) && (((session_type) != ((((1 as i32)) as u32))))) {
                                            {
                                                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                                                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: invalid session_type %d\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_open\0".as_ptr()) as *const u8), session_type) };
                                                }
                                            }
                                            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                                        }
                                        rc = msm_vidc_core_init(core);
                                        if (rc) != 0 {
                                            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                                        }
                                        rc = msm_vidc_core_init_wait(core);
                                        if (rc) != 0 {
                                            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                                        }
                                        inst = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = vzalloc_noprof((35328u64));
    {
    }
} else {
    _res = vzalloc_noprof((35328u64));
}
_res } }) as *mut msm_vidc_inst);
                                        if (!(!(inst).is_null())) {
                                            {
                                                if (((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0 {
                                                    { {
}
_printk(((b"\x016msm_vidc: %4s: %08x: %s: %s: allocation failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), ((((1 as i32)).wrapping_neg()) as u32), ((b"codec\0".as_ptr()) as *mut u8), ((b"msm_vidc_open\0".as_ptr()) as *const u8)) };
                                                }
                                            }
                                            return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
                                        }
                                        (*(inst)).core = ((core) as *mut core::ffi::c_void);
                                        (*(inst)).domain = session_type;
                                        (*(inst)).session_id = hash32_ptr(((inst) as *const core::ffi::c_void));
                                        msm_vidc_update_state(inst, (0 as u32), ((b"msm_vidc_open\0".as_ptr()) as *const u8));
                                        (*(inst)).sub_state = (0 as u32);
                                        sized_strscpy((((&raw mut (*(inst)).sub_state_name)) as *mut u8), ((b"SUB_STATE_NONE\0".as_ptr()) as *const u8), (128 as u64));
                                        (*(inst)).active = ((1 as i32)) != 0;
                                        (*(inst)).request = ((0 as i32)) != 0;
                                        (*(inst)).ipsc_properties_set = ((0 as i32)) != 0;
                                        (*(inst)).opsc_properties_set = ((0 as i32)) != 0;
                                        (*(inst)).caps_list_prepared = ((0 as i32)) != 0;
                                        (*(inst)).has_bframe = ((0 as i32)) != 0;
                                        (*(inst)).iframe = ((0 as i32)) != 0;
                                        (*(inst)).auto_framerate = (((1966080 as i32)) as u32);
                                        (*(inst)).initial_time_us = { let __a: u64 = ktime_get_ns(); let __b: u64 = (((1000 as i32)) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
                                        kref_init((((&raw mut (*(inst)).kref)) as *mut kref));
                                        {
                                            __mutex_init((((&raw mut (*(inst)).lock)) as *mut mutex), ((b"&inst->lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
                                        }
                                        {
                                            __mutex_init((((&raw mut (*(inst)).ctx_q_lock)) as *mut mutex), ((b"&inst->ctx_q_lock\0".as_ptr()) as *const u8), (((&raw mut (__key__1))) as *mut lock_class_key));
                                        }
                                        {
                                            __mutex_init((((&raw mut (*(inst)).client_lock)) as *mut mutex), ((b"&inst->client_lock\0".as_ptr()) as *const u8), (((&raw mut (__key__2))) as *mut lock_class_key));
                                        }
                                        msm_vidc_update_debug_str(inst);
                                        {
                                            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                                                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: Opening video instance: %d\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), session_type) };
                                            }
                                        }
                                        rc = msm_vidc_add_session(inst);
                                        if (rc) != 0 {
                                            {
                                                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                                                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: failed to add session\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_open\0".as_ptr()) as *const u8)) };
                                                }
                                            }
                                            break '__lbl_fail_add_session;
                                        }
                                        rc = msm_vidc_set_crc(core);
                                        if (rc) != 0 {
                                            {
                                                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                                                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: failed to set crc\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_open\0".as_ptr()) as *const u8)) };
                                                }
                                            }
                                            break '__lbl_fail_set_crc;
                                        }
                                        rc = msm_vidc_pools_init(inst);
                                        if (rc) != 0 {
                                            {
                                                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                                                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: failed to init pool buffers\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_open\0".as_ptr()) as *const u8)) };
                                                }
                                            }
                                            break '__lbl_fail_pools_init;
                                        }
                                        INIT_LIST_HEAD((((&raw mut (*(inst)).caps_list)) as *mut list_head));
                                        INIT_LIST_HEAD((((&raw mut ((*(inst)).timestamps).list)) as *mut list_head));
                                        INIT_LIST_HEAD((((&raw mut ((*(inst)).ts_reorder).list)) as *mut list_head));
                                        INIT_LIST_HEAD((((&raw mut (((*(inst)).buffers).input).list)) as *mut list_head));
                                        INIT_LIST_HEAD((((&raw mut (((*(inst)).buffers).input_meta).list)) as *mut list_head));
                                        INIT_LIST_HEAD((((&raw mut (((*(inst)).buffers).output).list)) as *mut list_head));
                                        INIT_LIST_HEAD((((&raw mut (((*(inst)).buffers).output_meta).list)) as *mut list_head));
                                        INIT_LIST_HEAD((((&raw mut (((*(inst)).buffers).read_only).list)) as *mut list_head));
                                        INIT_LIST_HEAD((((&raw mut (((*(inst)).buffers).bin).list)) as *mut list_head));
                                        INIT_LIST_HEAD((((&raw mut (((*(inst)).buffers).arp).list)) as *mut list_head));
                                        INIT_LIST_HEAD((((&raw mut (((*(inst)).buffers).comv).list)) as *mut list_head));
                                        INIT_LIST_HEAD((((&raw mut (((*(inst)).buffers).non_comv).list)) as *mut list_head));
                                        INIT_LIST_HEAD((((&raw mut (((*(inst)).buffers).line).list)) as *mut list_head));
                                        INIT_LIST_HEAD((((&raw mut (((*(inst)).buffers).dpb).list)) as *mut list_head));
                                        INIT_LIST_HEAD((((&raw mut (((*(inst)).buffers).persist).list)) as *mut list_head));
                                        INIT_LIST_HEAD((((&raw mut (((*(inst)).buffers).vpss).list)) as *mut list_head));
                                        INIT_LIST_HEAD((((&raw mut (((*(inst)).buffers).partial_data).list)) as *mut list_head));
                                        INIT_LIST_HEAD((((&raw mut (((*(inst)).mem_info).bin).list)) as *mut list_head));
                                        INIT_LIST_HEAD((((&raw mut (((*(inst)).mem_info).arp).list)) as *mut list_head));
                                        INIT_LIST_HEAD((((&raw mut (((*(inst)).mem_info).comv).list)) as *mut list_head));
                                        INIT_LIST_HEAD((((&raw mut (((*(inst)).mem_info).non_comv).list)) as *mut list_head));
                                        INIT_LIST_HEAD((((&raw mut (((*(inst)).mem_info).line).list)) as *mut list_head));
                                        INIT_LIST_HEAD((((&raw mut (((*(inst)).mem_info).dpb).list)) as *mut list_head));
                                        INIT_LIST_HEAD((((&raw mut (((*(inst)).mem_info).persist).list)) as *mut list_head));
                                        INIT_LIST_HEAD((((&raw mut (((*(inst)).mem_info).vpss).list)) as *mut list_head));
                                        INIT_LIST_HEAD((((&raw mut (((*(inst)).mem_info).partial_data).list)) as *mut list_head));
                                        INIT_LIST_HEAD((((&raw mut (*(inst)).children_list)) as *mut list_head));
                                        INIT_LIST_HEAD((((&raw mut (*(inst)).firmware_list)) as *mut list_head));
                                        INIT_LIST_HEAD((((&raw mut (*(inst)).enc_input_crs)) as *mut list_head));
                                        INIT_LIST_HEAD((((&raw mut (*(inst)).dmabuf_tracker)) as *mut list_head));
                                        INIT_LIST_HEAD((((&raw mut (*(inst)).input_timer_list)) as *mut list_head));
                                        INIT_LIST_HEAD((((&raw mut (*(inst)).pending_pkts)) as *mut list_head));
                                        INIT_LIST_HEAD((((&raw mut (*(inst)).fence_list)) as *mut list_head));
                                        INIT_LIST_HEAD((((&raw mut (*(inst)).buffer_stats_list)) as *mut list_head));
                                        {
                                            i = (0 as i32);
                                            let mut __kf_first_1: bool = true;
                                            '__kf_loop_1: loop {
                                                if __kf_first_1 { __kf_first_1 = false; } else { { let __old = i; let __nv = (__old).wrapping_add(1); i = __nv; __old }; }
                                                if !(((i) < ((3 as i32)))) { break '__kf_loop_1; }
                                                init_completion((((((((&raw mut (*(inst)).completions)) as *mut completion)).wrapping_offset((i) as isize))) as *mut completion));
                                            }
                                        }
                                        (*(inst)).workq = { { let mut _res__3: *mut workqueue_struct = (core::ptr::null_mut::<core::ffi::c_void>() as *mut workqueue_struct);
if mem_alloc_profiling_enabled() {
    let mut _old__4: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__3 = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), ((b"workq\0".as_ptr()) as *mut u8));
    {
    }
} else {
    _res__3 = alloc_workqueue_noprof(((b"%s\0".as_ptr()) as *const u8), (((393226 as i32)) as u32), (1 as i32), ((b"workq\0".as_ptr()) as *mut u8));
}
_res__3 } };
                                        if (!(!((*(inst)).workq).is_null())) {
                                            {
                                                if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((1 as i32)) as u32)))) != 0)) {
                                                    { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: create workq failed\n\0".as_ptr()) as *const u8), ((b"err \0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_open\0".as_ptr()) as *const u8)) };
                                                }
                                            }
                                            break '__lbl_fail_create_workq;
                                        }
                                        {
                                            {
                                                {
                                                    __init_work((((&raw mut (*((((&raw mut (*(inst)).stats_work)) as *mut delayed_work))).work)) as *mut work_struct), (0 as i32));
                                                    (*((((&raw mut (*((((&raw mut (*(inst)).stats_work)) as *mut delayed_work))).work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                                                    INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*((((&raw mut (*(inst)).stats_work)) as *mut delayed_work))).work)) as *mut work_struct))).entry)) as *mut list_head));
                                                    (*((((&raw mut (*((((&raw mut (*(inst)).stats_work)) as *mut delayed_work))).work)) as *mut work_struct))).func = Some(msm_vidc_stats_handler);
                                                }
                                            }
                                            timer_init_key((((&raw mut (*((((&raw mut (*(inst)).stats_work)) as *mut delayed_work))).timer)) as *mut timer_list), Some(delayed_work_timer_fn), (((2097152 as i32)) as u32), (core::ptr::null_mut::<core::ffi::c_void>() as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut lock_class_key));
                                        }
                                        {
                                            {
                                                __init_work((((&raw mut (*(inst)).stability_work)) as *mut work_struct), (0 as i32));
                                                (*((((&raw mut (*(inst)).stability_work)) as *mut work_struct))).data = { let mut __init: atomic64_t = core::mem::zeroed();
__init.counter = (((4503599625273344 as u64)) as i64);
__init };
                                                INIT_LIST_HEAD((((&raw mut (*((((&raw mut (*(inst)).stability_work)) as *mut work_struct))).entry)) as *mut list_head));
                                                (*((((&raw mut (*(inst)).stability_work)) as *mut work_struct))).func = Some(msm_vidc_stability_handler);
                                            }
                                        }
                                        rc = msm_vidc_v4l2_fh_init(inst);
                                        if (rc) != 0 {
                                            break '__lbl_fail_eventq_init;
                                        }
                                        rc = msm_vidc_vb2_queue_init(inst);
                                        if (rc) != 0 {
                                            break '__lbl_fail_vb2q_init;
                                        }
                                        if is_decode_session(inst) {
                                            rc = msm_vdec_inst_init(inst);
                                        } else {
                                            if is_encode_session(inst) {
                                                rc = msm_venc_inst_init(inst);
                                            }
                                        }
                                        if (rc) != 0 {
                                            break '__lbl_fail_inst_init;
                                        }
                                        rc = msm_vidc_fence_init(inst);
                                        if (rc) != 0 {
                                            break '__lbl_fail_fence_init;
                                        }
                                        msm_vidc_reset_residency_stats(core);
                                        msm_vidc_scale_power(inst, ((1 as i32)) != 0);
                                        rc = msm_vidc_session_open(inst);
                                        if (rc) != 0 {
                                            msm_vidc_core_deinit(core, ((1 as i32)) != 0);
                                            break '__lbl_fail_session_open;
                                        }
                                        (*(inst)).debugfs_root = msm_vidc_debugfs_init_inst(inst, (*(core)).debugfs_root);
                                        if (!(!((*(inst)).debugfs_root).is_null())) {
                                            if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
                                                { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s: debugfs not available\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_open\0".as_ptr()) as *const u8)) };
                                            }
                                        }
                                        return ((inst) as *mut core::ffi::c_void);
                                    } // label: fail_session_open
                                    msm_vidc_fence_deinit(inst);
                                } // label: fail_fence_init
                                if is_decode_session(inst) {
                                    msm_vdec_inst_deinit(inst);
                                } else {
                                    if is_encode_session(inst) {
                                        msm_venc_inst_deinit(inst);
                                    }
                                }
                            } // label: fail_inst_init
                            msm_vidc_vb2_queue_deinit(inst);
                        } // label: fail_vb2q_init
                        msm_vidc_v4l2_fh_deinit(inst);
                    } // label: fail_eventq_init
                    destroy_workqueue((*(inst)).workq);
                } // label: fail_create_workq
                msm_vidc_pools_deinit(inst);
            } // label: fail_set_crc
        } // label: fail_pools_init
        msm_vidc_remove_session(inst);
        msm_vidc_remove_dangling_session(inst);
    } // label: fail_add_session
    mutex_destroy((((&raw mut (*(inst)).client_lock)) as *mut mutex));
    mutex_destroy((((&raw mut (*(inst)).ctx_q_lock)) as *mut mutex));
    mutex_destroy((((&raw mut (*(inst)).lock)) as *mut mutex));
    vfree(((inst) as *const core::ffi::c_void));
    return (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void)
}

// source line 867
#[unsafe(no_mangle)]
pub unsafe extern "C" fn msm_vidc_close(mut inst: *mut msm_vidc_inst) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut core: *mut msm_vidc_core = (((*(inst)).core) as *mut msm_vidc_core);
    {
        if ((!(inst).is_null()) && ((((msm_vidc_debug) & ((((2 as i32)) as u32)))) != 0)) {
            { {
}
_printk(((b"\x016msm_vidc: %4s: %s: %s()\n\0".as_ptr()) as *const u8), ((b"high\0".as_ptr()) as *mut u8), (((&raw mut (*(inst)).debug_str)) as *mut u8), ((b"msm_vidc_close\0".as_ptr()) as *const u8)) };
        }
    }
    client_lock(inst, ((b"msm_vidc_close\0".as_ptr()) as *const u8));
    inst_lock(inst, ((b"msm_vidc_close\0".as_ptr()) as *const u8));
    msm_vidc_print_stats(inst);
    msm_vidc_print_memory_stats(inst);
    msm_vidc_print_residency_stats(core);
    msm_vidc_session_close(inst);
    msm_vidc_change_state(inst, (((4 as i32)) as u32), ((b"msm_vidc_close\0".as_ptr()) as *const u8));
    (*(inst)).sub_state = (0 as u32);
    sized_strscpy((((&raw mut (*(inst)).sub_state_name)) as *mut u8), ((b"SUB_STATE_NONE\0".as_ptr()) as *const u8), (128 as u64));
    (*(inst)).active = ((0 as i32)) != 0;
    (*(inst)).max_rate = (0 as u32);
    (*(inst)).max_input_data_size = (0 as u32);
    msm_vidc_scale_clocks(inst);
    msm_vidc_scale_buses(inst);
    inst_unlock(inst, ((b"msm_vidc_close\0".as_ptr()) as *const u8));
    client_unlock(inst, ((b"msm_vidc_close\0".as_ptr()) as *const u8));
    cancel_stability_work_sync(inst);
    cancel_stats_work_sync(inst);
    msm_vidc_show_stats(inst);
    put_inst(inst);
    msm_vidc_schedule_core_deinit(core);
    return rc;
}

