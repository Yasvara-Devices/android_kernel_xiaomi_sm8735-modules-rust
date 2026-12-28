// ===========================================================================
// LAYER 1: Module Core Logic — hdmi_debug
// Source: qcom/opensource/display-drivers/msm/hdmi/hdmi_debug.c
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
    pub static hdmi_debug_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.read = Some(hdmi_debug_read_info);
__init } };
    pub static edid_modes_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.read = Some(hdmi_debug_read_edid_modes);
__init.write = Some(hdmi_debug_write_edid_modes);
__init } };
    pub static edid_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.write = Some(hdmi_debug_write_edid);
__init } };
    pub static connected_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.read = Some(hdmi_debug_read_connected);
__init } };
    pub static dump_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.write = Some(hdmi_debug_write_dump);
__init.read = Some(hdmi_debug_read_dump);
__init } };
    pub static hdcp_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.write = Some(hdmi_debug_write_hdcp);
__init.read = Some(hdmi_debug_read_hdcp);
__init } };
    pub static hdmi_hdcp_state_fops: file_operations = unsafe { { let mut __init: file_operations = core::mem::zeroed();
__init.open = Some(simple_open);
__init.read = Some(hdmi_hdcp_state_read);
__init } };
}
use __globals::hdmi_debug_fops;
use __globals::edid_modes_fops;
use __globals::edid_fops;
use __globals::connected_fops;
use __globals::dump_fops;
use __globals::hdcp_fops;
use __globals::hdmi_hdcp_state_fops;

// source line 41
unsafe extern "C" fn hdmi_debug_write_edid(mut file: *mut file, mut user_buff: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut debug: *mut hdmi_debug_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_debug_private);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut buf_t: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut edid: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut char_to_nib: i32 = 0 as i32;
    let mut edid_size: u64 = 0 as u64;
    let mut size: u64 = 0 as u64;
    let mut edid_buf_index: u64 = 0 as u64;
    let mut rc: i64 = 0 as i64;
    let mut __UNIQUE_ID_x__719: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__720: u64 = 0 as u64;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut t: [u8; 3] = core::mem::zeroed::<[u8; 3]>();
    let mut d: i32 = 0 as i32;
    '__lbl_bail: {
        debug = (((*(file)).private_data) as *mut hdmi_debug_private);
        buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        buf_t = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        edid = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        char_to_nib = (2 as i32);
        edid_size = (0 as u64);
        size = (0 as u64);
        edid_buf_index = (0 as u64);
        rc = ((count) as i64);
        if (!(!(debug).is_null())) {
            return ((((19 as i32)).wrapping_neg()) as i64);
        }
        mutex_lock((((&raw mut (*(debug)).lock)) as *mut mutex));
        if ((*(ppos))) != 0 {
            break '__lbl_bail;
        }
        size = { let mut __UNIQUE_ID_x__719: u64 = count;
let mut __UNIQUE_ID_y__720: u64 = (((1024 as i32)) as u64);
(if ((__UNIQUE_ID_x__719) < (__UNIQUE_ID_y__720)) { __UNIQUE_ID_x__719 } else { __UNIQUE_ID_y__720 }) };
        buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof(size, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof(size, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if ((((buf) as u64)) <= ((((((16 as i32)) as *mut core::ffi::c_void)) as u64))) {
            rc = ((((12 as i32)).wrapping_neg()) as i64);
            break '__lbl_bail;
        }
        if (copy_from_user(((buf) as *mut core::ffi::c_void), ((user_buff) as *const core::ffi::c_void), size)) != 0 {
            break '__lbl_bail;
        }
        edid_size = { let __a: u64 = size; let __b: u64 = ((char_to_nib) as u64); if __b == 0 { core::hint::unreachable_unchecked() } __a / __b };
        buf_t = buf;
        size = edid_size;
        edid = (({ { let mut _res__1: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old__2: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res__1 = _kzalloc_noprof(size, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res__1 = _kzalloc_noprof(size, (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res__1 } }) as *mut u8);
        if (!(!(edid).is_null())) {
            break '__lbl_bail;
        }
        '__kf_loop_1: while ({ let __old = size; let __nv = (__old).wrapping_sub(1); size = __nv; __old }) != 0 {
            memcpy((((((&raw mut (t))) as *mut u8)) as *mut core::ffi::c_void), ((buf_t) as *const core::ffi::c_void), (((1u64)).wrapping_mul(((char_to_nib) as u64))));
            (*((((&raw mut (t))) as *mut u8)).wrapping_offset((char_to_nib) as isize)) = (0 as u8);
            if (kstrtoint((((((&raw mut (t))) as *mut u8)) as *const u8), (((16 as i32)) as u32), (((&raw mut (d))) as *mut i32))) != 0 {
                { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]kstrtoint error\n\0".as_ptr()) as *const u8), ((b"hdmi_debug_write_edid\0".as_ptr()) as *const u8), (*(get_current())).pid) };
                break '__lbl_bail;
            }
            (*(edid).wrapping_offset(({ let __old = edid_buf_index; let __nv = (__old).wrapping_add(1); edid_buf_index = __nv; __old }) as isize)) = ((d) as u8);
            { let __old = buf_t; let __nv = __old.wrapping_offset((char_to_nib) as isize); buf_t = __nv; __nv };
        }
    } // label: bail
    kfree(((buf) as *const core::ffi::c_void));
    kfree(((edid) as *const core::ffi::c_void));
    mutex_unlock((((&raw mut (*(debug)).lock)) as *mut mutex));
    return rc;
    0 as i64
}

// source line 102
unsafe extern "C" fn hdmi_debug_write_edid_modes(mut file: *mut file, mut user_buff: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut debug: *mut hdmi_debug_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_debug_private);
    let mut panel: *mut hdmi_panel = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_panel);
    let mut buf: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut len: u64 = 0 as u64;
    let mut hdisplay: i32 = 0 as i32;
    let mut vdisplay: i32 = 0 as i32;
    let mut vrefresh: i32 = 0 as i32;
    let mut aspect_ratio: i32 = 0 as i32;
    let mut __UNIQUE_ID_x__721: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__722: u64 = 0 as u64;
    '__lbl_end: {
        '__lbl_clear: {
            debug = (((*(file)).private_data) as *mut hdmi_debug_private);
            len = (0 as u64);
            hdisplay = (0 as i32);
            vdisplay = (0 as i32);
            vrefresh = (0 as i32);
            if (!(!(debug).is_null())) {
                return ((((19 as i32)).wrapping_neg()) as i64);
            }
            if ((*(ppos))) != 0 {
                break '__lbl_end;
            }
            panel = (*(debug)).panel;
            len = { let mut __UNIQUE_ID_x__721: u64 = count;
let mut __UNIQUE_ID_y__722: u64 = (((31 as i32)) as u64);
(if ((__UNIQUE_ID_x__721) < (__UNIQUE_ID_y__722)) { __UNIQUE_ID_x__721 } else { __UNIQUE_ID_y__722 }) };
            if (copy_from_user((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), ((user_buff) as *const core::ffi::c_void), len)) != 0 {
                break '__lbl_clear;
            }
            (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize)) = (0 as u8);
            if ((sscanf((((((&raw mut (buf))) as *mut u8)) as *const u8), ((b"%d %d %d %d\0".as_ptr()) as *const u8), (((&raw mut (hdisplay))) as *mut i32), (((&raw mut (vdisplay))) as *mut i32), (((&raw mut (vrefresh))) as *mut i32), (((&raw mut (aspect_ratio))) as *mut i32))) < ((3 as i32))) {
                break '__lbl_clear;
            }
            if (((((!((hdisplay) != 0))) || ((!((vdisplay) != 0))))) || ((!((vrefresh) != 0)))) {
                break '__lbl_clear;
            }
            (*(panel)).mode_override = ((1 as i32)) != 0;
            (*(panel)).hdisplay = hdisplay;
            (*(panel)).vdisplay = vdisplay;
            (*(panel)).vrefresh = vrefresh;
            (*(panel)).aspect_ratio = aspect_ratio;
            break '__lbl_end;
        } // label: clear
        {
            if drm_debug_enabled_raw((((2 as i32)) as u32)) {
                __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]clearing debug modes\n\0".as_ptr()) as *const u8), (*(get_current())).pid);
            } else {
                (0 as i32);
            }
        }
        (*(panel)).mode_override = ((0 as i32)) != 0;
    } // label: end
    return ((len) as i64);
    0 as i64
}

// source line 183
unsafe extern "C" fn hdmi_debug_read_connected(mut file: *mut file, mut user_buff: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut debug: *mut hdmi_debug_private = (((*(file)).private_data) as *mut hdmi_debug_private);
    let mut buf: [u8; 8] = core::mem::zeroed::<[u8; 8]>();
    let mut len: u32 = (0 as u32);
    if (!(!(debug).is_null())) {
        return ((((19 as i32)).wrapping_neg()) as i64);
    }
    if ((*(ppos))) != 0 {
        return (0 as i64);
    }
    { let __old = len; let __nv = __old.wrapping_add(((scnprintf((((&raw mut (buf))) as *mut u8), (((8 as i32)) as u64), ((b"%d\n\0".as_ptr()) as *const u8), (((*((*(debug)).display)).connected) as i32))) as u32)); len = __nv; __nv };
    len = (({ let mut __UNIQUE_ID_x__725: u64 = count;
let mut __UNIQUE_ID_y__726: u64 = ((len) as u64);
(if ((__UNIQUE_ID_x__725) < (__UNIQUE_ID_y__726)) { __UNIQUE_ID_x__725 } else { __UNIQUE_ID_y__726 }) }) as u32);
    if (copy_to_user(((user_buff) as *mut core::ffi::c_void), (((((&raw mut (buf))) as *mut u8)) as *const core::ffi::c_void), ((len) as u64))) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    { let __lp = (ppos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as i64)); *__lp = __nv; __nv };
    return ((len) as i64);
}

// source line 206
unsafe extern "C" fn hdmi_debug_write_hdcp(mut file: *mut file, mut user_buff: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut debug: *mut hdmi_debug_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_debug_private);
    let mut buf: [u8; 8] = core::mem::zeroed::<[u8; 8]>();
    let mut len: u64 = 0 as u64;
    let mut hdcp: i32 = 0 as i32;
    let mut __UNIQUE_ID_x__727: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__728: u64 = 0 as u64;
    '__lbl_end: {
        debug = (((*(file)).private_data) as *mut hdmi_debug_private);
        len = (0 as u64);
        hdcp = (0 as i32);
        if (!(!(debug).is_null())) {
            return ((((19 as i32)).wrapping_neg()) as i64);
        }
        if ((*(ppos))) != 0 {
            return (0 as i64);
        }
        len = { let mut __UNIQUE_ID_x__727: u64 = count;
let mut __UNIQUE_ID_y__728: u64 = (((7 as i32)) as u64);
(if ((__UNIQUE_ID_x__727) < (__UNIQUE_ID_y__728)) { __UNIQUE_ID_x__727 } else { __UNIQUE_ID_y__728 }) };
        if (copy_from_user((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), ((user_buff) as *const core::ffi::c_void), len)) != 0 {
            break '__lbl_end;
        }
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize)) = (0 as u8);
        if ((kstrtoint((((((&raw mut (buf))) as *mut u8)) as *const u8), (((10 as i32)) as u32), (((&raw mut (hdcp))) as *mut i32))) != ((0 as i32))) {
            break '__lbl_end;
        }
        ((*(debug)).hdmi_debug).hdcp_disabled = (!((hdcp) != 0));
    } // label: end
    return ((len) as i64);
    0 as i64
}

// source line 235
unsafe extern "C" fn hdmi_debug_read_hdcp(mut file: *mut file, mut user_buff: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut debug: *mut hdmi_debug_private = (((*(file)).private_data) as *mut hdmi_debug_private);
    let mut len: u32 = (0 as u32);
    if (!(!(debug).is_null())) {
        return ((((19 as i32)).wrapping_neg()) as i64);
    }
    if ((*(ppos))) != 0 {
        return (0 as i64);
    }
    len = (((128u64)) as u32);
    len = (({ let mut __UNIQUE_ID_x__729: u64 = count;
let mut __UNIQUE_ID_y__730: u64 = ((len) as u64);
(if ((__UNIQUE_ID_x__729) < (__UNIQUE_ID_y__730)) { __UNIQUE_ID_x__729 } else { __UNIQUE_ID_y__730 }) }) as u32);
    if (copy_to_user(((user_buff) as *mut core::ffi::c_void), (((((&raw mut ((*(debug)).hdmi_debug).hdcp_status)) as *mut u8)) as *const core::ffi::c_void), ((len) as u64))) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    { let __lp = (ppos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as i64)); *__lp = __nv; __nv };
    return ((len) as i64);
}

// source line 257
unsafe extern "C" fn hdmi_debug_check_buffer_overflow(mut rc: i32, mut max_size: *mut i32, mut len: *mut i32) -> i32 {
    if ((rc) >= ((*(max_size)))) {
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]buffer overflow\n\0".as_ptr()) as *const u8), ((b"hdmi_debug_check_buffer_overflow\0".as_ptr()) as *const u8), (*(get_current())).pid) };
        return ((22 as i32)).wrapping_neg();
    }
    { let __lp = (len) as *mut i32; let __old = *__lp; let __nv = __old.wrapping_add(rc); *__lp = __nv; __nv };
    (*(max_size)) = (((4096 as i32)).wrapping_sub((*(len))));
    return (0 as i32);
}

// source line 269
unsafe extern "C" fn hdmi_debug_read_edid_modes(mut file: *mut file, mut user_buff: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut debug: *mut hdmi_debug_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_debug_private);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u32 = 0 as u32;
    let mut ret: u32 = 0 as u32;
    let mut max_size: u32 = 0 as u32;
    let mut rc: i32 = 0 as i32;
    let mut connector: *mut drm_connector = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_connector);
    let mut mode: *mut drm_display_mode = (core::ptr::null_mut::<core::ffi::c_void>() as *mut drm_display_mode);
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut __UNIQUE_ID_x__731: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__732: u64 = 0 as u64;
    '__lbl_error: {
        debug = (((*(file)).private_data) as *mut hdmi_debug_private);
        len = (0 as u32);
        ret = (0 as u32);
        max_size = (((4096 as i32)) as u32);
        rc = (0 as i32);
        if (!(!(debug).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid data\n\0".as_ptr()) as *const u8), ((b"hdmi_debug_read_edid_modes\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            rc = ((19 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        connector = (*(debug)).connector;
        if (!(!(connector).is_null())) {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]connector is NULL\n\0".as_ptr()) as *const u8), ((b"hdmi_debug_read_edid_modes\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        if ((*(ppos))) != 0 {
            break '__lbl_error;
        }
        buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((4096 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((4096 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if ((((buf) as u64)) <= ((((((16 as i32)) as *mut core::ffi::c_void)) as u64))) {
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        mutex_lock((((&raw mut ((*((*(connector)).dev)).mode_config).mutex)) as *mut mutex));
        {
            mode = { {
}
((((((((*((((&raw mut (*(connector)).modes)) as *mut list_head))).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_display_mode) };
            let mut __kf_first_1: bool = true;
            '__kf_loop_1: loop {
                if __kf_first_1 { __kf_first_1 = false; } else { { let __v: *mut drm_display_mode = { {
}
(((((((((*(mode)).head).next) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((64 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut drm_display_mode) }; mode = __v; __v }; }
                if !((!((list_is_head((((((&raw mut (*(mode)).head)) as *mut list_head)) as *const list_head), (((((&raw mut (*(connector)).modes)) as *mut list_head)) as *const list_head))) != 0))) { break '__kf_loop_1; }
                ret = ((scnprintf((buf).wrapping_offset((len) as isize), ((max_size) as u64), ((b"%s %d %d %d %d %d %d %d %d %d %d %d 0x%x\n\0".as_ptr()) as *const u8), (((&raw mut (*(mode)).name)) as *mut u8), drm_mode_vrefresh(((mode) as *const drm_display_mode)), (*(mode)).picture_aspect_ratio, (((*(mode)).hdisplay) as i32), (((*(mode)).hsync_start) as i32), (((*(mode)).hsync_end) as i32), (((*(mode)).htotal) as i32), (((*(mode)).vdisplay) as i32), (((*(mode)).vsync_start) as i32), (((*(mode)).vsync_end) as i32), (((*(mode)).vtotal) as i32), (*(mode)).clock, (*(mode)).flags)) as u32);
                if (hdmi_debug_check_buffer_overflow(((ret) as i32), (((((&raw mut (max_size))) as *mut u32)) as *mut i32), (((((&raw mut (len))) as *mut u32)) as *mut i32))) != 0 {
                    break '__kf_loop_1;
                }
            }
        }
        mutex_unlock((((&raw mut ((*((*(connector)).dev)).mode_config).mutex)) as *mut mutex));
        len = (({ let mut __UNIQUE_ID_x__731: u64 = count;
let mut __UNIQUE_ID_y__732: u64 = ((len) as u64);
(if ((__UNIQUE_ID_x__731) < (__UNIQUE_ID_y__732)) { __UNIQUE_ID_x__731 } else { __UNIQUE_ID_y__732 }) }) as u32);
        if (copy_to_user(((user_buff) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), ((len) as u64))) != 0 {
            kfree(((buf) as *const core::ffi::c_void));
            rc = ((14 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        { let __lp = (ppos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as i64)); *__lp = __nv; __nv };
        kfree(((buf) as *const core::ffi::c_void));
        return ((len) as i64);
    } // label: error
    return ((rc) as i64);
    0 as i64
}

// source line 331
unsafe extern "C" fn hdmi_debug_read_info(mut file: *mut file, mut user_buff: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut debug: *mut hdmi_debug_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_debug_private);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u32 = 0 as u32;
    let mut rc: u32 = 0 as u32;
    let mut max_size: u32 = 0 as u32;
    let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    let mut __UNIQUE_ID_x__733: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__734: u64 = 0 as u64;
    '__lbl_error: {
        debug = (((*(file)).private_data) as *mut hdmi_debug_private);
        len = (0 as u32);
        rc = (0 as u32);
        max_size = (((4096 as i32)) as u32);
        if (!(!(debug).is_null())) {
            return ((((19 as i32)).wrapping_neg()) as i64);
        }
        if ((*(ppos))) != 0 {
            return (0 as i64);
        }
        buf = (({ { let mut _res: *mut core::ffi::c_void = (core::ptr::null_mut::<core::ffi::c_void>() as *mut core::ffi::c_void);
if mem_alloc_profiling_enabled() {
    let mut _old: *mut alloc_tag = (core::ptr::null_mut::<core::ffi::c_void>() as *mut alloc_tag);
    _res = _kzalloc_noprof((((4096 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
    {
    }
} else {
    _res = _kzalloc_noprof((((4096 as i32)) as u64), (3264 as u32), core::mem::zeroed::<kmalloc_token_t>());
}
_res } }) as *mut u8);
        if ((((buf) as u64)) <= ((((((16 as i32)) as *mut core::ffi::c_void)) as u64))) {
            return ((((12 as i32)).wrapping_neg()) as i64);
        }
        rc = ((scnprintf((buf).wrapping_offset((len) as isize), ((max_size) as u64), ((b"\tresolution=%dx%d@%dHz\n\0".as_ptr()) as *const u8), ((*((*(debug)).panel)).pinfo).h_active, ((*((*(debug)).panel)).pinfo).v_active, ((*((*(debug)).panel)).pinfo).refresh_rate)) as u32);
        if (hdmi_debug_check_buffer_overflow(((rc) as i32), (((((&raw mut (max_size))) as *mut u32)) as *mut i32), (((((&raw mut (len))) as *mut u32)) as *mut i32))) != 0 {
            break '__lbl_error;
        }
        rc = ((scnprintf((buf).wrapping_offset((len) as isize), ((max_size) as u64), ((b"\tpclock=%dKHz\n\0".as_ptr()) as *const u8), ((*((*(debug)).panel)).pinfo).pixel_clk_khz)) as u32);
        if (hdmi_debug_check_buffer_overflow(((rc) as i32), (((((&raw mut (max_size))) as *mut u32)) as *mut i32), (((((&raw mut (len))) as *mut u32)) as *mut i32))) != 0 {
            break '__lbl_error;
        }
        rc = ((scnprintf((buf).wrapping_offset((len) as isize), ((max_size) as u64), ((b"\tbpp=%d\n\0".as_ptr()) as *const u8), ((*((*(debug)).panel)).pinfo).bpp)) as u32);
        if (hdmi_debug_check_buffer_overflow(((rc) as i32), (((((&raw mut (max_size))) as *mut u32)) as *mut i32), (((((&raw mut (len))) as *mut u32)) as *mut i32))) != 0 {
            break '__lbl_error;
        }
        rc = ((scnprintf((buf).wrapping_offset((len) as isize), ((max_size) as u64), ((b"\tdisplay=%s\n\0".as_ptr()) as *const u8), (*((*(debug)).display)).name)) as u32);
        if (hdmi_debug_check_buffer_overflow(((rc) as i32), (((((&raw mut (max_size))) as *mut u32)) as *mut i32), (((((&raw mut (len))) as *mut u32)) as *mut i32))) != 0 {
            break '__lbl_error;
        }
        len = (({ let mut __UNIQUE_ID_x__733: u64 = count;
let mut __UNIQUE_ID_y__734: u64 = ((len) as u64);
(if ((__UNIQUE_ID_x__733) < (__UNIQUE_ID_y__734)) { __UNIQUE_ID_x__733 } else { __UNIQUE_ID_y__734 }) }) as u32);
        if (copy_to_user(((user_buff) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), ((len) as u64))) != 0 {
            break '__lbl_error;
        }
        { let __lp = (ppos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as i64)); *__lp = __nv; __nv };
        kfree(((buf) as *const core::ffi::c_void));
        return ((len) as i64);
    } // label: error
    kfree(((buf) as *const core::ffi::c_void));
    return ((((22 as i32)).wrapping_neg()) as i64);
    0 as i64
}

// source line 408
unsafe extern "C" fn hdmi_debug_write_dump(mut file: *mut file, mut user_buff: *const u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut debug: *mut hdmi_debug_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_debug_private);
    let mut buf: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut len: u64 = 0 as u64;
    let mut __UNIQUE_ID_x__737: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__738: u64 = 0 as u64;
    '__lbl_end: {
        debug = (((*(file)).private_data) as *mut hdmi_debug_private);
        len = (0 as u64);
        if (!(!(debug).is_null())) {
            return ((((19 as i32)).wrapping_neg()) as i64);
        }
        if ((*(ppos))) != 0 {
            return (0 as i64);
        }
        len = { let mut __UNIQUE_ID_x__737: u64 = count;
let mut __UNIQUE_ID_y__738: u64 = (((31 as i32)) as u64);
(if ((__UNIQUE_ID_x__737) < (__UNIQUE_ID_y__738)) { __UNIQUE_ID_x__737 } else { __UNIQUE_ID_y__738 }) };
        if (copy_from_user((((((&raw mut (buf))) as *mut u8)) as *mut core::ffi::c_void), ((user_buff) as *const core::ffi::c_void), len)) != 0 {
            break '__lbl_end;
        }
        (*((((&raw mut (buf))) as *mut u8)).wrapping_offset((len) as isize)) = (0 as u8);
        if ((sscanf((((((&raw mut (buf))) as *mut u8)) as *const u8), ((b"%31s\0".as_ptr()) as *const u8), (((&raw mut (*(debug)).reg_dump)) as *mut u8))) != ((1 as i32))) {
            break '__lbl_end;
        }
        if (!((strcmp((((((&raw mut (*(debug)).reg_dump)) as *mut u8)) as *const u8), ((b"qfprom_physical\0".as_ptr()) as *const u8))) != 0)) {
            sized_strscpy((((&raw mut (*(debug)).reg_dump)) as *mut u8), ((b"clear\0".as_ptr()) as *const u8), (32 as u64));
        }
    } // label: end
    return ((len) as i64);
    0 as i64
}

// source line 438
unsafe extern "C" fn hdmi_debug_read_dump(mut file: *mut file, mut user_buff: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut rc: i32 = 0 as i32;
    let mut debug: *mut hdmi_debug_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_debug_private);
    let mut buf: *mut u8 = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
    let mut len: u32 = 0 as u32;
    let mut prefix: [u8; 32] = core::mem::zeroed::<[u8; 32]>();
    let mut __UNIQUE_ID_x__739: u64 = 0 as u64;
    let mut __UNIQUE_ID_y__740: u64 = 0 as u64;
    '__lbl_end: {
        rc = (0 as i32);
        debug = (((*(file)).private_data) as *mut hdmi_debug_private);
        buf = (core::ptr::null_mut::<core::ffi::c_void>() as *mut u8);
        len = (0 as u32);
        if (!(!(debug).is_null())) {
            return ((((19 as i32)).wrapping_neg()) as i64);
        }
        if ((*(ppos))) != 0 {
            return (0 as i64);
        }
        if (rc) != 0 {
            break '__lbl_end;
        }
        scnprintf((((&raw mut (prefix))) as *mut u8), (32u64), ((b"%s: \0".as_ptr()) as *const u8), (((&raw mut (*(debug)).reg_dump)) as *mut u8));
        print_hex_dump_debug((((((&raw mut (prefix))) as *mut u8)) as *const u8), (0 as i32), (16 as i32), (4 as i32), ((buf) as *const core::ffi::c_void), ((len) as u64), ((0 as i32)) != 0);
        len = (({ let mut __UNIQUE_ID_x__739: u64 = count;
let mut __UNIQUE_ID_y__740: u64 = ((len) as u64);
(if ((__UNIQUE_ID_x__739) < (__UNIQUE_ID_y__740)) { __UNIQUE_ID_x__739 } else { __UNIQUE_ID_y__740 }) }) as u32);
        if (copy_to_user(((user_buff) as *mut core::ffi::c_void), ((buf) as *const core::ffi::c_void), ((len) as u64))) != 0 {
            return ((((14 as i32)).wrapping_neg()) as i64);
        }
        { let __lp = (ppos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as i64)); *__lp = __nv; __nv };
    } // label: end
    return ((len) as i64);
    0 as i64
}

// source line 469
unsafe extern "C" fn hdmi_hdcp_state_read(mut file: *mut file, mut buff: *mut u8, mut count: u64, mut ppos: *mut i64) -> i64 {
    let mut debug: *mut hdmi_debug_private = (((*(file)).private_data) as *mut hdmi_debug_private);
    let mut buf: [u8; 128] = core::mem::zeroed::<[u8; 128]>();
    let mut len: u32 = (0 as u32);
    if (!(!(debug).is_null())) {
        return ((((19 as i32)).wrapping_neg()) as i64);
    }
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]%s +\0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"hdmi_hdcp_state_read\0".as_ptr()) as *const u8));
        } else {
            (0 as i32);
        }
    }
    if ((*(ppos))) != 0 {
        return (0 as i64);
    }
    { let __old = len; let __nv = __old.wrapping_add(((scnprintf((((&raw mut (buf))) as *mut u8), (((((((128 as i32)) as u32)).wrapping_sub(len))) as u64), ((b"HDCP state : %s\n\0".as_ptr()) as *const u8), sde_hdcp_state_name((*(debug)).hdcp_status))) as u32)); len = __nv; __nv };
    if (copy_to_user(((buff) as *mut core::ffi::c_void), (((((&raw mut (buf))) as *mut u8)) as *const core::ffi::c_void), ((len) as u64))) != 0 {
        return ((((14 as i32)).wrapping_neg()) as i64);
    }
    { let __lp = (ppos) as *mut i64; let __old = *__lp; let __nv = __old.wrapping_add(((len) as i64)); *__lp = __nv; __nv };
    {
        if drm_debug_enabled_raw((((2 as i32)) as u32)) {
            __drm_dev_dbg((core::ptr::null_mut::<core::ffi::c_void>() as *mut _ddebug), (core::ptr::null_mut::<core::ffi::c_void>() as *const device), (0 as u32), ((b"[msm-hdmi-debug][%-4d]%s - \0".as_ptr()) as *const u8), (*(get_current())).pid, ((b"hdmi_hdcp_state_read\0".as_ptr()) as *const u8));
        } else {
            (0 as i32);
        }
    }
    return ((len) as i64);
}

// source line 542
unsafe extern "C" fn hdmi_debug_init_sink_caps(mut debug: *mut hdmi_debug_private, mut dir: *mut dentry) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut file: *mut dentry = debugfs_create_file_full(((b"edid_modes\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, ((debug) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (edid_modes_fops))) as *const file_operations));
    if IS_ERR_OR_NULL(((file) as *const core::ffi::c_void)) {
        rc = ((__kforge_ptr_err(((file) as *const core::ffi::c_void))) as i32);
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d][%s] debugfs create edid_modes failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"hdmi_debug_init_sink_caps\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).name, rc) };
        return rc;
    }
    file = debugfs_create_file_full(((b"edid\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, ((debug) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (edid_fops))) as *const file_operations));
    if IS_ERR_OR_NULL(((file) as *const core::ffi::c_void)) {
        rc = ((__kforge_ptr_err(((file) as *const core::ffi::c_void))) as i32);
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d][%s] debugfs edid failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"hdmi_debug_init_sink_caps\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).name, rc) };
        return rc;
    }
    return rc;
}

// source line 569
unsafe extern "C" fn hdmi_debug_init_status(mut debug: *mut hdmi_debug_private, mut dir: *mut dentry) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut file: *mut dentry = debugfs_create_file_full(((b"hdmi_debug\0".as_ptr()) as *const u8), (((292 as i32)) as u16), dir, ((debug) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (hdmi_debug_fops))) as *const file_operations));
    if IS_ERR_OR_NULL(((file) as *const core::ffi::c_void)) {
        rc = ((__kforge_ptr_err(((file) as *const core::ffi::c_void))) as i32);
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d][%s] debugfs create file failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"hdmi_debug_init_status\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).name, rc) };
        return rc;
    }
    file = debugfs_create_file_full(((b"connected\0".as_ptr()) as *const u8), (((292 as i32)) as u16), dir, ((debug) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (connected_fops))) as *const file_operations));
    if IS_ERR_OR_NULL(((file) as *const core::ffi::c_void)) {
        rc = ((__kforge_ptr_err(((file) as *const core::ffi::c_void))) as i32);
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d][%s] debugfs connected failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"hdmi_debug_init_status\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).name, rc) };
        return rc;
    }
    file = debugfs_create_file_full(((b"hdcp\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, ((debug) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (hdcp_fops))) as *const file_operations));
    if IS_ERR_OR_NULL(((file) as *const core::ffi::c_void)) {
        rc = ((__kforge_ptr_err(((file) as *const core::ffi::c_void))) as i32);
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d][%s] debugfs hdcp failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"hdmi_debug_init_status\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).name, rc) };
        return rc;
    }
    file = debugfs_create_file_full(((b"hdmi_hdcp_state\0".as_ptr()) as *const u8), (((256 as i32)) as u16), dir, ((debug) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (hdmi_hdcp_state_fops))) as *const file_operations));
    if IS_ERR_OR_NULL(((file) as *const core::ffi::c_void)) {
        rc = ((__kforge_ptr_err(((file) as *const core::ffi::c_void))) as i32);
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d][%s] debugfs hdcp state failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"hdmi_debug_init_status\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).name, rc) };
        return rc;
    }
    return rc;
}

// source line 613
unsafe extern "C" fn hdmi_debug_init_reg_dump(mut debug: *mut hdmi_debug_private, mut dir: *mut dentry) -> i32 {
    let mut rc: i32 = (0 as i32);
    let mut file: *mut dentry = debugfs_create_file_full(((b"dump\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, ((debug) as *mut core::ffi::c_void), (core::ptr::null_mut::<core::ffi::c_void>() as *const core::ffi::c_void), (((&raw const (dump_fops))) as *const file_operations));
    if IS_ERR_OR_NULL(((file) as *const core::ffi::c_void)) {
        rc = ((__kforge_ptr_err(((file) as *const core::ffi::c_void))) as i32);
        { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d][%s] debugfs dump failed, rc=%d\n\0".as_ptr()) as *const u8), ((b"hdmi_debug_init_reg_dump\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).name, rc) };
        return rc;
    }
    return rc;
}

// source line 631
unsafe extern "C" fn hdmi_debug_init_configs(mut debug: *mut hdmi_debug_private, mut dir: *mut dentry) -> i32 {
    debugfs_create_ulong(((b"connect_notification_delay_ms\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, (((&raw mut ((*(debug)).hdmi_debug).connect_notification_delay_ms)) as *mut u64));
    ((*(debug)).hdmi_debug).connect_notification_delay_ms = (((10 as i32)) as u64);
    debugfs_create_u32(((b"disconnect_delay_ms\0".as_ptr()) as *const u8), (((420 as i32)) as u16), dir, (((&raw mut ((*(debug)).hdmi_debug).disconnect_delay_ms)) as *mut u32));
    ((*(debug)).hdmi_debug).disconnect_delay_ms = (((10 as i32)) as u32);
    return (0 as i32);
}

// source line 650
unsafe extern "C" fn hdmi_debug_init(mut hdmi_debug: *mut hdmi_debug) -> i32 {
    let mut rc: i32 = 0 as i32;
    let mut debug: *mut hdmi_debug_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_debug_private);
    let mut dir: *mut dentry = (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry);
    '__lbl_error: {
        '__lbl_error_remove_dir: {
            rc = (0 as i32);
            debug = { {
}
(((((((hdmi_debug) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((120 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdmi_debug_private) };
            (*(debug)).name = ((of_get_property((((*((*(debug)).dev)).of_node) as *const device_node), ((b"label\0".as_ptr()) as *const u8), (core::ptr::null_mut::<core::ffi::c_void>() as *mut i32))) as *const u8);
            if (!(!((*(debug)).name).is_null())) {
                (*(debug)).name = ((b"drm_hdmi\0".as_ptr()) as *const u8);
            }
            dir = debugfs_create_dir((*(debug)).name, (core::ptr::null_mut::<core::ffi::c_void>() as *mut dentry));
            if IS_ERR_OR_NULL(((dir) as *const core::ffi::c_void)) {
                if (!(!(dir).is_null())) {
                    rc = ((22 as i32)).wrapping_neg();
                } else {
                    rc = ((__kforge_ptr_err(((dir) as *const core::ffi::c_void))) as i32);
                }
                { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d][%s] debugfs create dir failed, rc = %d\n\0".as_ptr()) as *const u8), ((b"hdmi_debug_init\0".as_ptr()) as *const u8), (*(get_current())).pid, (*(debug)).name, rc) };
                break '__lbl_error;
            }
            (*(debug)).root = dir;
            rc = hdmi_debug_init_status(debug, dir);
            if (rc) != 0 {
                break '__lbl_error_remove_dir;
            }
            rc = hdmi_debug_init_sink_caps(debug, dir);
            if (rc) != 0 {
                break '__lbl_error_remove_dir;
            }
            if (rc) != 0 {
                break '__lbl_error_remove_dir;
            }
            rc = hdmi_debug_init_reg_dump(debug, dir);
            if (rc) != 0 {
                break '__lbl_error_remove_dir;
            }
            rc = hdmi_debug_init_configs(debug, dir);
            if (rc) != 0 {
                break '__lbl_error_remove_dir;
            }
            return (0 as i32);
        } // label: error_remove_dir
        debugfs_remove(dir);
    } // label: error
    return rc;
    0 as i32
}

// source line 707
unsafe extern "C" fn hdmi_debug_abort(mut hdmi_debug: *mut hdmi_debug) {
    let mut debug: *mut hdmi_debug_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_debug_private);
    if (!(!(hdmi_debug).is_null())) {
        return;
    }
    debug = { {
}
(((((((hdmi_debug) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((120 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdmi_debug_private) };
    mutex_lock((((&raw mut (*(debug)).lock)) as *mut mutex));
    (*(debug)).hotplug = ((0 as i32)) != 0;
    mutex_unlock((((&raw mut (*(debug)).lock)) as *mut mutex));
}

// source line 722
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdmi_debug_get(mut r#in: *mut hdmi_debug_in) -> *mut hdmi_debug {
    let mut rc: i32 = 0 as i32;
    let mut debug: *mut hdmi_debug_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_debug_private);
    let mut hdmi_debug: *mut hdmi_debug = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_debug);
    static mut __key: lock_class_key = unsafe { core::mem::zeroed() };
    '__lbl_error: {
        rc = (0 as i32);
        if (((((!(!((*(r#in)).dev).is_null()))) || ((!(!((*(r#in)).panel).is_null()))))) || ((!(!((*(r#in)).pll).is_null())))) {
            { {
}
_printk(((b"\x013[drm:%s][msm-hdmi-err][%-4d]invalid input\n\0".as_ptr()) as *const u8), ((b"hdmi_debug_get\0".as_ptr()) as *const u8), (*(get_current())).pid) };
            rc = ((22 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        debug = ((devm_kzalloc((*(r#in)).dev, (352u64), (3264 as u32))) as *mut hdmi_debug_private);
        if (!(!(debug).is_null())) {
            rc = ((12 as i32)).wrapping_neg();
            break '__lbl_error;
        }
        (*(debug)).panel = (*(r#in)).panel;
        (*(debug)).dev = (*(r#in)).dev;
        (*(debug)).connector = (*(r#in)).connector;
        (*(debug)).parser = (*(r#in)).parser;
        (*(debug)).pll = (*(r#in)).pll;
        (*(debug)).display = (*(r#in)).display;
        hdmi_debug = (((&raw mut (*(debug)).hdmi_debug)) as *mut hdmi_debug);
        {
            __mutex_init((((&raw mut (*(debug)).lock)) as *mut mutex), ((b"&debug->lock\0".as_ptr()) as *const u8), (((&raw mut (__key))) as *mut lock_class_key));
        }
        rc = hdmi_debug_init(hdmi_debug);
        if (rc) != 0 {
            kfree(((debug) as *const core::ffi::c_void));
            break '__lbl_error;
        }
        (*(hdmi_debug)).abort = Some(hdmi_debug_abort);
        (*(hdmi_debug)).max_pclk_khz = (*((*(debug)).parser)).max_pclk_khz;
        return hdmi_debug;
    } // label: error
    return ((__kforge_err_ptr((((rc) as i64)) as i64)) as *mut hdmi_debug);
    (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_debug)
}

// source line 765
unsafe extern "C" fn hdmi_debug_deinit(mut hdmi_debug: *mut hdmi_debug) -> i32 {
    let mut debug: *mut hdmi_debug_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_debug_private);
    if (!(!(hdmi_debug).is_null())) {
        return ((22 as i32)).wrapping_neg();
    }
    debug = { {
}
(((((((hdmi_debug) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((120 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdmi_debug_private) };
    debugfs_remove((*(debug)).root);
    return (0 as i32);
}

// source line 780
#[unsafe(no_mangle)]
pub unsafe extern "C" fn hdmi_debug_put(mut hdmi_debug: *mut hdmi_debug) {
    let mut debug: *mut hdmi_debug_private = (core::ptr::null_mut::<core::ffi::c_void>() as *mut hdmi_debug_private);
    if (!(!(hdmi_debug).is_null())) {
        return;
    }
    debug = { {
}
(((((((hdmi_debug) as *mut core::ffi::c_void)) as *mut u8).wrapping_offset((((120 as u64)) as isize).wrapping_neg()) as *mut core::ffi::c_void)) as *mut hdmi_debug_private) };
    hdmi_debug_deinit(hdmi_debug);
    mutex_destroy((((&raw mut (*(debug)).lock)) as *mut mutex));
    kfree(((debug) as *const core::ffi::c_void));
}

